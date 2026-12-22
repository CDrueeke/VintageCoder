// SPDX-License-Identifier: GPL-3.0-or-later
//! VICE-Adapter über das Binary-Monitor-Protokoll (API v2, Port frei wählbar).
use crate::streams::video::Frame;
use crate::{find_program, free_port, Backend, Caps, Cycles, Hit, PcProbe, Regs, RunState, TrapCaps, WatchKind};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type Reply = (u8, u8, Vec<u8>);

/// Rasterzeilen-Haltepunkt: ein Ausführungs-Haltepunkt über den ganzen Speicher mit Bedingung auf `RL` (und `CY`). `scharf`: Bedingung „in Zeile `line`“;
/// sonst „nicht in Zeile `line`“ (wartet darauf, dass die Zeile verlassen wird, damit nicht jeder Befehl der Zeile erneut hält).
struct RasterBp { cp: u32, line: u32, cycle: Option<u32>, scharf: bool }

/// Text der Bedingung für den Monitor (Zahlen hexadezimal, `&&` mit Klammern, so gemessen: Messwerte E0)
fn raster_bedingung(line: u32, cycle: Option<u32>, scharf: bool) -> String {
    match (scharf, cycle) {
        (false, _) => format!("RL != ${line:x}"),
        (true, None) => format!("RL == ${line:x}"),
        (true, Some(c)) => format!("(RL == ${line:x}) && (CY >= ${c:x})"),
    }
}

/// Zyklen je Zeile und Zeilen je Bild der Videonormen von VICE 3.10 (`MachineVideoStandard`), **gemessen** 2026-12-13 mit x64sc 3.10 (macOS arm64,
/// Programm `-model pal|ntsc|oldntsc|drean`): Takte je Bild (Abstand zweier Halte in derselben Zeile) PAL 19 656 = 63 × 312, NTSC 17 095 = 65 × 263,
/// altes NTSC 16 768 = 64 × 262, PAL-N 20 280 = 65 × 312; höchste Zeile mit Halt 311 / 262 / 261 / 311, höchster Zyklus mit Halt 62 / 64 / 63 / 64.
/// 1 = PAL, 2 = NTSC (6567R8), 3 = altes NTSC (6567R56A), 4 = PAL-N; sonst nicht gemessen.
pub(crate) fn raster_norm_von(videonorm: i64) -> Option<(u32, u32)> {
    match videonorm { 1 => Some((63, 312)), 2 => Some((65, 263)), 3 => Some((64, 262)), 4 => Some((65, 312)), _ => None }
}

pub struct Vice {
    child: Child,
    /// beendet VICE, wenn die Anwendung ohne `stop` endet (dev#132)
    wache: Option<crate::kinder::Wache>,
    /// Monitor-Adresse (`ip4://127.0.0.1:<port>`), eindeutig je Instanz: Kennzeichen zum Beenden aller Prozesse dieser Instanz
    marker: String,
    stream: TcpStream,
    pending: Arc<Mutex<HashMap<u32, Sender<Reply>>>>,
    running: Arc<AtomicBool>,
    stop_pc: Arc<AtomicU32>,
    last_cp: Arc<AtomicU32>,
    watches: Vec<(u32, u16, u16, WatchKind)>,
    next_id: u32,
    reg_names: HashMap<u8, (String, u8)>,
    bps: Vec<(u16, u32)>,
    /// Haltepunkte mit Bedingung ([`Backend::set_breakpoint_if`]): Nummer → Adresse; mehrere auf derselben Adresse
    bedingt: Vec<(u32, u16)>,
    /// Rasterzeilen-Haltepunkt (höchstens einer), siehe [`Backend::set_raster_break`]
    raster: Option<RasterBp>,
    banks: Option<HashMap<String, u16>>,
    /// VICE-Version (Haupt, Neben) laut Monitor; `None`, wenn VICE sie nicht meldet
    version: Option<(u8, u8)>,
    /// Programmname (`x64sc`, `x128`, …): Zyklenmessung gibt es nur für `x64sc`
    system: String,
    /// (Zyklen je Zeile, Zeilen je Bild), beim ersten Bedarf aus der Videonorm des Emulators bestimmt
    video: Option<(u32, u32)>,
    /// Bildquelle beim C128: `true` = VIC-II (Standard), `false` = VDC (80 Spalten)
    vic_source: bool,
    frame_no: u16,
    /// Größe des Verlaufspuffers (`MonitorChisLines`), beim ersten Abruf des CPU-Verlaufs gelesen: `Some(None)` = Ressource nicht lesbar
    chis_lines: Option<Option<u32>>,
    /// Wahrheit über den Zustand der Maschine: nur die Ereignisse 0x62 (angehalten) und 0x63 (fortgesetzt) des Monitors ändern es.
    /// Nach dem Verbinden wartet VICE im Monitor (Startwert `true`).
    vice_stopped: Arc<AtomicBool>,
    /// Zahl der Ereignisse 0x63: Bestätigung des Fortsetzens, auch wenn die Maschine gleich danach wieder steht
    resumes: Arc<AtomicU32>,
    /// Palette des Bildabrufs, gemerkt (Befehl 0x91 hält VICE jedes Mal an); wird alle `PALETTE_MAX_AGE` und bei Quellwechsel neu geholt
    palette: Option<(bool, Instant, Vec<[u8; 3]>)>,
    /// Mindest-Standzeit der Maschine je Bildabruf (siehe [`TEMPO_HOLD`])
    hold: Duration,
    /// ASCII-Pfade unter Windows (siehe [`crate::asciipfad`]); fällt nach `drop` weg, also nach dem Ende von VICE
    _ablage: crate::asciipfad::Ablage,
}

/// Mindest-Standzeit je Bildabruf bei laufender Maschine. Gemessen (VICE 3.10, x64sc, macOS): jedes Anhalten und Fortsetzen über den
/// Monitor lässt VICE das laufende Bild ohne Wartezeit zu Ende rechnen (der Tempobegrenzer setzt zurück), das bringt je Zyklus rund
/// 11 bis 13 ms zusätzliche Emulationszeit: bei 50 Abrufen pro Sekunde liefe der Rechner mit etwa 160 % Tempo. Hält man die Maschine
/// je Zyklus etwa 10 ms an, gleicht sich das aus (100 ± 3 %). Das Tempo bleibt damit richtig, und aufeinanderfolgende Bilder liegen
/// im Mittel ein Rechnerbild auseinander. Einstellbar mit [`Vice::set_tempo_hold`] (null = keine Kompensation).
pub const TEMPO_HOLD: Duration = Duration::from_millis(10);

/// Wie lange die gemerkte Palette gilt (der Benutzer kann sie im Emulator ändern; ein Bildabruf holt sie dann nachträglich)
const PALETTE_MAX_AGE: Duration = Duration::from_secs(2);

const MON_SIZE: usize = 12;

impl Vice {
    /// Startet `x64sc` (oder `program`), verbindet sich und lädt `prg` per Autostart. Der Emulator läuft danach.
    pub fn launch(prg: &str, program: Option<&str>) -> Result<Vice, String> { Self::launch_system("x64sc", prg, program) }

    /// Mindest-Standzeit je Bildabruf einstellen (Standard [`TEMPO_HOLD`]); `Duration::ZERO` schaltet den Tempoausgleich ab.
    pub fn set_tempo_hold(&mut self, hold: Duration) { self.hold = hold; }
    /// Aus der Umgebung (`VC_VICE_HOLD_MS`, nur Messungen): überschreibt die Mindest-Standzeit
    pub fn tempo_hold_from_env(&mut self) { if let Some(ms) = std::env::var("VC_VICE_HOLD_MS").ok().and_then(|s| s.parse::<u64>().ok()) { self.hold = Duration::from_millis(ms); } }

    /// Wie `launch`, aber mit wählbarem VICE-Programm (`x64sc`, `x128`, `xplus4`).
    pub fn launch_system(name: &str, prg: &str, program: Option<&str>) -> Result<Vice, String> { Self::launch_with(name, prg, program, &[]) }

    /// Wie `launch_system`, mit zusätzlichen Kommandozeilenargumenten (Einstellungen des Benutzers).
    pub fn launch_with(name: &str, prg: &str, program: Option<&str>, extra: &[String]) -> Result<Vice, String> {
        let exe = program.map(String::from).or_else(|| find_program(name, &["/Applications/vice-arm64-gtk3-3.10/bin", "/Applications/vice-arm64-gtk3-3.9/bin", "/opt/homebrew/bin", "/usr/local/bin"]))
            .ok_or(vc_i18n::t!("emu-name-vice-nicht-gefunden", name = &name))?;
        let port = free_port();
        // Windows: Der Autostart-Befehl des Binär-Monitors lässt VICE 3.9 abstürzen (Zugriffsverletzung, Exitcode 0xC0000005), deshalb
        // wird das Programm dort über die Kommandozeile (`-autostart`) geladen; der Monitor ist schon vor dem Programmstart verbunden.
        let cli_autostart: Vec<String> = if cfg!(windows) && !prg.is_empty() { vec!["-autostart".into(), prg.strip_prefix(r"\\?\").filter(|r| !r.starts_with("UNC\\")).unwrap_or(prg).to_string()] } else { vec![] };
        let marker = format!("ip4://127.0.0.1:{port}");
        let mut dateien = cli_autostart.clone(); dateien.extend_from_slice(extra);
        let (dateien, ablage) = crate::asciipfad::fuer_vice(&dateien);
        let mut cmd = Command::new(&exe);
        vc_core::userdirs::kind_isolieren(&mut cmd);
        let child = cmd.args(["-binarymonitor", "-binarymonitoraddress", &marker, "+confirmonexit"]).args(&dateien)
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| format!("{exe}: {e}"))?;
        let wache = crate::kinder::bewachen(&child, &marker);
        let mut stream = None;
        for _ in 0..80 { if let Ok(s) = TcpStream::connect(("127.0.0.1", port)) { stream = Some(s); break; } std::thread::sleep(Duration::from_millis(250)); }
        let Some(stream) = stream else { let mut c = child; terminate(&mut c, &marker); return Err(vc_i18n::t!("emu-vice-monitor-nicht-erreichbar").into()) };
        let mut v = Self::attach(child, marker, stream, name, ablage)?;
        v.wache = Some(wache);
        v.ping()?;
        // Version erfragen (VICE-Info 0x85: Länge, Versionsbytes Haupt/Neben/Build/…); ohne Antwort bleibt sie unbekannt
        if let Ok(b) = v.cmd(0x85, &[], Duration::from_secs(5)) { if b.len() >= 3 && b[0] >= 2 { v.version = Some((b[1], b[2])); } }
        if std::env::var("VC_VICE_TRACE").is_ok() { eprintln!("VICE-Version laut Monitor: {:?}", v.version); }
        v.load_reg_names()?;
        // Ohne Programmdatei (z. B. Steckmodul über `extra`) gibt es nichts zu laden
        if !prg.is_empty() && cli_autostart.is_empty() {
            let mut body = vec![1u8, 0, 0, prg.len() as u8];
            body.extend_from_slice(prg.as_bytes());
            v.cmd(0xDD, &body, Duration::from_secs(20))?;
            v.await_autostart_resume()?;
        }
        Ok(v)
    }

    /// Verbindung zum Monitor übernehmen: Lesefaden für Antworten und Ereignisse starten (noch kein Befehl gesendet)
    fn attach(child: Child, marker: String, stream: TcpStream, name: &str, ablage: crate::asciipfad::Ablage) -> Result<Vice, String> {
        let pending: Arc<Mutex<HashMap<u32, Sender<Reply>>>> = Arc::new(Mutex::new(HashMap::new()));
        let running = Arc::new(AtomicBool::new(true));
        let stop_pc = Arc::new(AtomicU32::new(0));
        let last_cp = Arc::new(AtomicU32::new(0));
        let vice_stopped = Arc::new(AtomicBool::new(true));
        let resumes = Arc::new(AtomicU32::new(0));
        let mut rs = stream.try_clone().map_err(|e| e.to_string())?;
        let (p2, r2, s2, c2, vs2, n2) = (pending.clone(), running.clone(), stop_pc.clone(), last_cp.clone(), vice_stopped.clone(), resumes.clone());
        let trace = std::env::var("VC_VICE_TRACE").is_ok();   // Diagnose: alle Antworten und Ereignisse des Monitors auf stderr
        std::thread::spawn(move || {
            let mut h = [0u8; MON_SIZE];
            while rs.read_exact(&mut h).is_ok() {
                let len = u32::from_le_bytes([h[2], h[3], h[4], h[5]]) as usize;
                let (rtype, err, id) = (h[6], h[7], u32::from_le_bytes([h[8], h[9], h[10], h[11]]));
                let mut body = vec![0u8; len];
                if rs.read_exact(&mut body).is_err() { break; }
                if trace { eprintln!("VICE <- Typ 0x{rtype:02X} Fehler 0x{err:02X} Id {id:#X} ({len} Bytes)"); }
                if id == 0xFFFF_FFFF {
                    match rtype { 0x62 if body.len() >= 2 => { s2.store(u16::from_le_bytes([body[0], body[1]]) as u32, Ordering::SeqCst); r2.store(false, Ordering::SeqCst); vs2.store(true, Ordering::SeqCst); } 0x63 => { c2.store(0, Ordering::SeqCst); r2.store(true, Ordering::SeqCst); vs2.store(false, Ordering::SeqCst); n2.fetch_add(1, Ordering::SeqCst); }      // Zähler zuletzt: der Zustand steht dann schon
                        0x11 if body.len() >= 5 && body[4] == 1 => c2.store(u32::from_le_bytes([body[0], body[1], body[2], body[3]]), Ordering::SeqCst),   // Haltepunkt getroffen
                        _ => {} }
                } else if let Some(tx) = p2.lock().unwrap().remove(&id) { let _ = tx.send((rtype, err, body)); }
            }
            r2.store(false, Ordering::SeqCst);
        });
        Ok(Vice { child, marker, stream, pending, running, stop_pc, last_cp, watches: vec![], next_id: 1, reg_names: HashMap::new(), bps: vec![], bedingt: vec![], raster: None, banks: None, version: None, system: name.to_string(), video: None, vic_source: true, frame_no: 0, chis_lines: None, vice_stopped, resumes, palette: None, hold: TEMPO_HOLD, _ablage: ablage, wache: None })
    }

    fn cmd(&mut self, code: u8, body: &[u8], timeout: Duration) -> Result<Vec<u8>, String> {
        let id = self.next_id;
        self.next_id += 1;
        let (tx, rx): (Sender<Reply>, Receiver<Reply>) = channel();
        self.pending.lock().unwrap().insert(id, tx);
        let mut msg = vec![2, 2];
        msg.extend((body.len() as u32).to_le_bytes());
        msg.extend(id.to_le_bytes());
        msg.push(code);
        msg.extend_from_slice(body);
        if std::env::var("VC_VICE_TRACE").is_ok() { eprintln!("VICE -> Befehl 0x{code:02X} Id {id} ({} Bytes)", body.len()); }
        self.stream.write_all(&msg).map_err(|e| e.to_string())?;
        let (_, err, b) = rx.recv_timeout(timeout).map_err(|_| vc_i18n::t!("emu-zeitueberschreitung-bei-vice-befehl-0x-code", code = format!("{:02X}", code)))?;
        if err != 0 { return Err(format!("VICE-Befehl 0x{code:02X}: Fehlercode 0x{err:02X}")); }
        Ok(b)
    }
    fn ping(&mut self) -> Result<(), String> { self.cmd(0x81, &[], Duration::from_secs(5)).map(|_| ()) }
    /// Speichersichten des Rechners (Name → Kennung), z. B. `ram`, `rom`, `io`, `cpu`
    fn load_banks(&mut self) -> Result<(), String> {
        let b = self.cmd(0x82, &[0], Duration::from_secs(5))?;
        let n = u16::from_le_bytes([b[0], b[1]]) as usize; let mut p = 2; let mut m = HashMap::new();
        for _ in 0..n { let sz = b[p] as usize; let id = u16::from_le_bytes([b[p + 1], b[p + 2]]); let nl = b[p + 3] as usize; m.insert(String::from_utf8_lossy(&b[p + 4..p + 4 + nl]).to_lowercase(), id); p += 1 + sz; }
        self.banks = Some(m); Ok(())
    }
    fn read_bank(&mut self, bank: u16, addr: u16, len: usize) -> Result<Vec<u8>, String> {
        let mut out = Vec::with_capacity(len); let mut a = addr as usize;
        while out.len() < len && a <= 0xFFFF {
            let end = (a + len - out.len() - 1).min(0xFFFF);
            let mut body = vec![0u8]; body.extend((a as u16).to_le_bytes()); body.extend((end as u16).to_le_bytes()); body.push(0); body.extend(bank.to_le_bytes());
            let b = self.cmd(0x01, &body, Duration::from_secs(5))?; let n = u16::from_le_bytes([b[0], b[1]]) as usize;
            out.extend_from_slice(&b[2..2 + n]); a = end + 1;
        }
        Ok(out)
    }

    /// Ganzzahl-Ressource des Emulators (Befehl 0x51), z. B. `MachineVideoStandard`
    pub fn resource_int(&mut self, name: &str) -> Result<i64, String> {
        let mut body = vec![name.len() as u8]; body.extend_from_slice(name.as_bytes());
        let b = self.cmd(0x51, &body, Duration::from_secs(5))?;
        if b.len() < 2 || b[0] != 1 { return Err(vc_i18n::t!("emu-ressource-name-ist-keine-zahl", name = &name)); }
        let n = (b[1] as usize).min(4);
        if b.len() < 2 + n { return Err(vc_i18n::t!("emu-ressource-name-antwort-zu-kurz", name = &name)); }
        Ok(b[2..2 + n].iter().enumerate().fold(0i64, |acc, (i, x)| acc | (*x as i64) << (8 * i)))
    }

    /// Rohbild (Befehl 0x84) und Palette (0x91, gemerkt). Der Aufrufer sorgt dafür, dass die Maschine danach wieder läuft (siehe `grab_frame`).
    fn fetch_display(&mut self) -> Result<(Vec<u8>, Vec<[u8; 3]>), String> {
        let vic = self.vic_source as u8;
        let img = self.cmd(0x84, &[vic, 0], Duration::from_secs(5))?;
        let fresh = matches!(&self.palette, Some((src, at, _)) if *src == self.vic_source && at.elapsed() < PALETTE_MAX_AGE);
        if !fresh {
            let pal = parse_palette(&self.cmd(0x91, &[vic], Duration::from_secs(5))?)?;
            self.palette = Some((self.vic_source, Instant::now(), pal));
        }
        let pal = self.palette.as_ref().map(|p| p.2.clone()).unwrap_or_default();
        Ok((img, pal))
    }

    /// Register lesen (Befehl 0x31), ohne den Laufzustand zu berühren (Aufrufer: Bildabruf mit Stichprobe)
    fn regs_lesen(&mut self) -> Result<Regs, String> {
        let b = self.cmd(0x31, &[0], Duration::from_secs(5))?;
        let n = u16::from_le_bytes([b[0], b[1]]) as usize;
        let (mut p, mut r) = (2, Regs::default());
        for _ in 0..n {
            let sz = b[p] as usize;
            let (id, val) = (b[p + 1], u16::from_le_bytes([b[p + 2], b[p + 3]]));
            match self.reg_names.get(&id).map(|(n, _)| n.as_str()) {
                Some("PC") => r.pc = val, Some("A") => r.a = val as u8, Some("X") => r.x = val as u8, Some("Y") => r.y = val as u8,
                Some("SP") => r.sp = val as u8, Some("FL") => r.flags = val as u8,
                Some(other) => r.extra.push((other.to_string(), val as u32)),
                None => {}
            }
            p += 1 + sz;
        }
        Ok(r)
    }
    /// Speicher in der Sicht der CPU lesen (Befehl 0x01), ohne den Laufzustand zu berühren
    fn mem_lesen(&mut self, addr: u16, len: usize) -> Result<Vec<u8>, String> {
        let mut out = Vec::with_capacity(len);
        let mut a = addr as usize;
        while out.len() < len && a <= 0xFFFF {
            let end = (a + len - out.len() - 1).min(0xFFFF);
            let mut body = vec![0u8];
            body.extend((a as u16).to_le_bytes()); body.extend((end as u16).to_le_bytes()); body.push(0); body.extend([0, 0]);
            let b = self.cmd(0x01, &body, Duration::from_secs(5))?;
            let n = u16::from_le_bytes([b[0], b[1]]) as usize;
            out.extend_from_slice(&b[2..2 + n]);
            a = end + 1;
        }
        Ok(out)
    }

    /// Bild holen, auf Wunsch mit Stichprobe des PC (und `len` Bytes ab dort) im selben Stillstand. Jeder Monitorbefehl hält VICE an: lief die Maschine,
    /// wird sie danach fortgesetzt (auch bei einem Fehler). Die Maschine steht nur für Abruf (und selten die Palette) und die Stichprobe (zwei kurze Befehle,
    /// sie fallen in die Mindest-Standzeit `hold`); Farbumwandlung und Kopieren geschehen nach dem Fortsetzen.
    fn bild_holen(&mut self, probe_len: Option<usize>) -> Result<(Frame, Option<PcProbe>), String> {
        let was_running = !self.vice_stopped.load(Ordering::SeqCst);
        let raw = self.fetch_display();
        let t_stop = Instant::now();      // ab hier steht die Maschine sicher
        // Stichprobe nur, wenn das Bild da ist (sonst lohnt der Stillstand nicht); ein Fehler hier lässt das Bild gelten
        let probe = match (&raw, probe_len) {
            (Ok(_), Some(n)) => self.regs_lesen().ok().map(|r| PcProbe { pc: r.pc, mem: self.mem_lesen(r.pc, n).unwrap_or_default() }),
            _ => None,
        };
        let stand = t_stop.elapsed();
        if was_running {
            // Standzeit auf `hold` auffüllen (Tempoausgleich, siehe TEMPO_HOLD)
            if let Some(left) = self.hold.checked_sub(stand) { std::thread::sleep(left); }
            self.resume()?;
        }
        let (img, pal) = raw?;
        let mut f = parse_display(&img, &pal)?;
        self.frame_no = self.frame_no.wrapping_add(1);
        f.frame_no = self.frame_no;
        Ok((f, probe))
    }

    /// Maschine fortsetzen (Monitorbefehl 0xAA) und das Fortsetzen **bestätigen lassen**: VICE meldet es mit dem Ereignis 0x63.
    /// Ursache der früheren Anlaufstörung („das erste `cont` wird verschluckt“): `cont` setzte den Zustand sofort auf „läuft“, ohne
    /// Bestätigung; ein Befehl, den VICE noch während des Anlaufs (Reset, Autostart) abarbeitete, ließ die Maschine im Monitor stehen,
    /// und alle späteren Abfragen („lief schon“) übersprangen das Fortsetzen. Jetzt gilt nur, was VICE meldet; bleibt die Bestätigung
    /// aus, wird 0xAA einmal wiederholt und danach ein Fehler gemeldet.
    /// Gezählt wird das Ereignis, nicht der Zustand abgefragt: bei kurzen Läufen folgt auf 0x63 sofort wieder 0x62 (Haltepunkt),
    /// „läuft“ ist dann nur Mikrosekunden lang zu sehen.
    fn resume(&mut self) -> Result<(), String> { self.fortsetzen(0xAA) }

    /// Wie [`Vice::resume`] mit einem anderen Befehl, der die Maschine laufen lässt (0x73: bis zum Rücksprung)
    fn fortsetzen(&mut self, befehl: u8) -> Result<(), String> {
        let was_stopped = self.vice_stopped.load(Ordering::SeqCst);
        let before = self.resumes.load(Ordering::SeqCst);
        for attempt in 0..2 {
            self.cmd(befehl, &[], Duration::from_secs(5))?;
            if !was_stopped { return Ok(()); }                       // lief schon: es kommt kein Ereignis
            let end = Instant::now() + Duration::from_millis(if attempt == 0 { 400 } else { 1500 });
            loop {
                if self.resumes.load(Ordering::SeqCst) != before { return Ok(()); }
                if Instant::now() >= end { break; }
                std::thread::sleep(Duration::from_micros(200));
            }
        }
        Err(vc_i18n::t!("diag-emu-vice-resume-lost"))
    }

    /// Wartet, bis die Maschine laut VICE angehalten (`stopped`) oder fortgesetzt ist (Zustand, kein einzelnes Ereignis)
    fn wait_state(&self, stopped: bool, max: Duration) -> bool {
        let end = Instant::now() + max;
        loop {
            if self.vice_stopped.load(Ordering::SeqCst) == stopped { return true; }
            if Instant::now() >= end { return false; }
            std::thread::sleep(Duration::from_micros(200));
        }
    }

    /// Nach dem Autostart-Befehl (0xDD) setzt VICE die Maschine selbst fort (Ereignis 0x63, kurz nach der Antwort). Erst wenn das
    /// gemeldet ist, stimmt `state()`; kommt es nicht, wird einmal selbst fortgesetzt.
    fn await_autostart_resume(&mut self) -> Result<(), String> {
        if self.wait_state(false, Duration::from_secs(3)) { return Ok(()); }
        self.resume()
    }

    fn load_reg_names(&mut self) -> Result<(), String> {
        let b = self.cmd(0x83, &[0], Duration::from_secs(5))?;
        let n = u16::from_le_bytes([b[0], b[1]]) as usize;
        let mut p = 2;
        for _ in 0..n {
            let sz = b[p] as usize;
            let (id, bits, nl) = (b[p + 1], b[p + 2], b[p + 3] as usize);
            self.reg_names.insert(id, (String::from_utf8_lossy(&b[p + 4..p + 4 + nl]).into_owned(), bits));
            p += 1 + sz;
        }
        Ok(())
    }
    /// Bedingung eines Haltepunkts setzen (Monitorbefehl 0x22: Nummer, Länge, Text); ersetzt eine frühere
    fn bedingung_setzen(&mut self, cp: u32, text: &str) -> Result<(), String> {
        let mut body = cp.to_le_bytes().to_vec(); body.push(text.len() as u8); body.extend_from_slice(text.as_bytes());
        self.cmd(0x22, &body, Duration::from_secs(5)).map(|_| ())
    }
    /// Rasterpunkt scharf (`true`) oder auf „Zeile verlassen“ (`false`) schalten
    fn raster_umschalten(&mut self, scharf: bool) -> Result<(), String> {
        let Some(r) = &self.raster else { return Ok(()) };
        let (cp, text) = (r.cp, raster_bedingung(r.line, r.cycle, scharf));
        self.bedingung_setzen(cp, &text)?;
        if let Some(r) = &mut self.raster { r.scharf = scharf; }
        Ok(())
    }
    /// Vor jedem Fortsetzen: steht die Maschine in der Zeile des scharfen Rasterpunkts (Halt dort, oder Einzelschritte danach), würde schon der nächste Befehl wieder halten;
    /// dann erst auf „Zeile verlassen“ stellen
    fn raster_vor_lauf(&mut self) {
        let Some(r) = &self.raster else { return };
        if !r.scharf || !self.vice_stopped.load(Ordering::SeqCst) { return; }
        let line = r.line;
        let lin = self.registers().ok().and_then(|g| g.extra.iter().find(|(n, _)| n == "LIN").map(|(_, v)| *v));
        if lin == Some(line) { let _ = self.raster_umschalten(false); }
    }
    /// Zyklen je Zeile und Zeilen je Bild für den Rasterzeilen-Haltepunkt (nur x64sc ab 3.10, nach `MachineVideoStandard`, siehe [`raster_norm_von`]).
    /// Messwerte E0: ab 3.10 ohne Absturz; 3.9 stürzt bei Bedingungshaltepunkten ab. Unbekannte Version: versuchen (Versionssperre weist darauf hin)
    fn raster_norm(&mut self) -> Option<(u32, u32)> {
        if self.system != "x64sc" || self.version.is_some_and(|v| v < (3, 10)) { return None; }
        raster_norm_von(self.resource_int("MachineVideoStandard").ok()?)
    }
    fn wait_stopped(&self, ms: u64) -> bool {
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end { if !self.running.load(Ordering::SeqCst) { return true; } std::thread::sleep(Duration::from_millis(10)); }
        false
    }
}

impl Backend for Vice {
    fn name(&self) -> &str { "VICE (x64sc)" }
    fn state(&mut self) -> RunState { if self.running.load(Ordering::SeqCst) { RunState::Running } else { RunState::Stopped } }
    fn registers(&mut self) -> Result<Regs, String> {
        let r = self.regs_lesen()?;
        self.running.store(false, Ordering::SeqCst);        // jeder Befehl hält VICE an
        Ok(r)
    }
    fn read_mem(&mut self, addr: u16, len: usize) -> Result<Vec<u8>, String> { self.mem_lesen(addr, len) }
    fn read_space(&mut self, space: &str, addr: u16, len: usize) -> Result<Vec<u8>, String> {
        if self.banks.is_none() { self.load_banks()?; }
        let id = self.banks.as_ref().and_then(|m| m.get(space).copied());
        match id { Some(b) => self.read_bank(b, addr, len), None => self.read_mem(addr, len) }
    }
    fn write_mem(&mut self, addr: u16, data: &[u8]) -> Result<(), String> {
        if data.is_empty() { return Ok(()); }
        let mut body = vec![0u8];
        body.extend(addr.to_le_bytes()); body.extend((addr + data.len() as u16 - 1).to_le_bytes()); body.push(0); body.extend([0, 0]);
        body.extend_from_slice(data);
        self.cmd(0x02, &body, Duration::from_secs(5)).map(|_| ())
    }
    fn step_blocked(&self) -> Option<String> { step_block_reason(cfg!(windows), self.version) }
    fn version(&self) -> Option<(u8, u8)> { self.version }
    fn komponente(&self) -> crate::Komponente { crate::Komponente::Vice }
    fn cpu_history(&mut self, n: usize) -> Result<crate::CpuVerlauf, String> {
        // gemeinsame Versionssperre: vor 3.10 gibt es 0x86 nicht (Fehler 0x83); bei unbekannter Version wird es versucht
        let v = crate::versionen::pruefen("rueckblick", crate::Komponente::Vice, self.version);
        if v.gesperrt() { return Err(v.text().unwrap_or_default()); }
        let puffer = match self.chis_lines { Some(p) => p, None => { let p = self.resource_int("MonitorChisLines").ok().filter(|v| *v > 0 && *v <= u32::MAX as i64).map(|v| v as u32); self.chis_lines = Some(p); p } };
        let menge = crate::cpuverlauf::anfrage_menge(n, puffer);
        let b = self.cmd(0x86, &crate::cpuverlauf::anfrage_koerper(menge), Duration::from_secs(10)).map_err(|e| if e.contains("0x83") { vc_i18n::t!("emu-cpuverlauf-nicht-verfuegbar").to_string() } else { e })?;
        let namen: HashMap<u8, &str> = self.reg_names.iter().map(|(id, (n, _))| (*id, n.as_str())).collect();
        let eintraege = crate::cpuverlauf::lesen(&b, &|id| namen.get(&id).map(|s| s.to_string()))?;
        self.running.store(false, Ordering::SeqCst);        // jeder Befehl hält VICE an
        Ok(crate::CpuVerlauf { eintraege, puffer: puffer.unwrap_or(crate::cpuverlauf::PUFFER_VORGABE), puffer_bekannt: puffer.is_some() })
    }
    fn step(&mut self) -> Result<(), String> {
        if let Some(why) = self.step_blocked() { return Err(why); }
        self.cmd(0x71, &[0, 1, 0], Duration::from_secs(5)).map(|_| ())
    }
    fn cont(&mut self) -> Result<(), String> { self.raster_vor_lauf(); self.resume() }
    fn can_step_out_run(&self) -> bool { true }
    fn step_out_run(&mut self) -> Result<(), String> {
        if let Some(why) = self.step_blocked() { return Err(why); }
        self.raster_vor_lauf();
        self.fortsetzen(0x73)
    }
    fn can_pause(&self) -> bool { true }
    fn pause(&mut self) -> Result<(), String> {
        self.cmd(0x81, &[], Duration::from_secs(5))?;                        // jeder Befehl hält VICE an
        if self.wait_stopped(1500) { Ok(()) } else { self.running.store(false, Ordering::SeqCst); Ok(()) }
    }
    fn set_breakpoint(&mut self, addr: u16) -> Result<(), String> {
        if self.bps.iter().any(|(a, _)| *a == addr) { return Ok(()); }
        let mut body = vec![];
        body.extend(addr.to_le_bytes()); body.extend(addr.to_le_bytes()); body.extend([1, 1, 4, 0]);     // stoppen, aktiv, exec, nicht temporär
        let b = self.cmd(0x12, &body, Duration::from_secs(5))?;
        let n = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        self.bps.push((addr, n));
        Ok(())
    }
    fn clear_breakpoint(&mut self, addr: u16) -> Result<(), String> {
        if let Some(i) = self.bps.iter().position(|(a, _)| *a == addr) {
            let n = self.bps[i].1;
            self.cmd(0x13, &n.to_le_bytes(), Duration::from_secs(5))?;
            self.bps.remove(i);
        }
        Ok(())
    }
    fn breakpoints(&self) -> Vec<u16> { self.bps.iter().map(|(a, _)| *a).collect() }
    fn set_breakpoint_if(&mut self, addr: u16, bedingung: Option<&crate::Bedingung>) -> Result<u32, String> {
        let text = bedingung.map(crate::Bedingung::vice);
        if let Some(t) = &text { if t.len() > 255 { return Err(vc_i18n::t!("emu-bedingung-zu-lang").into()); } }
        let mut body = vec![];
        body.extend(addr.to_le_bytes()); body.extend(addr.to_le_bytes()); body.extend([1, 1, 4, 0]);
        let b = self.cmd(0x12, &body, Duration::from_secs(5))?;
        let n = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        if let Some(t) = text {
            if let Err(e) = self.bedingung_setzen(n, &t) { let _ = self.cmd(0x13, &n.to_le_bytes(), Duration::from_secs(5)); return Err(e); }
        }
        self.bedingt.push((n, addr));
        Ok(n)
    }
    fn clear_breakpoint_id(&mut self, id: u32) -> Result<(), String> {
        if let Some(i) = self.bedingt.iter().position(|(n, _)| *n == id) { self.cmd(0x13, &id.to_le_bytes(), Duration::from_secs(5))?; self.bedingt.remove(i); }
        Ok(())
    }
    fn caps(&self) -> Caps { Caps { registers: true, step: true, breakpoints: true, watch: true } }
    fn trap_caps(&self) -> TrapCaps { TrapCaps { set_regs: true, cycles: self.system == "x64sc" } }
    fn set_regs(&mut self, r: &Regs) -> Result<(), String> {
        let ids: HashMap<&str, u8> = self.reg_names.iter().map(|(id, (n, _))| (n.as_str(), *id)).collect();
        let items = [("PC", r.pc), ("A", r.a as u16), ("X", r.x as u16), ("Y", r.y as u16), ("SP", r.sp as u16), ("FL", r.flags as u16)];
        let mut body = vec![0u8]; body.extend((items.len() as u16).to_le_bytes());
        for (n, v) in items { let id = *ids.get(n).ok_or_else(|| vc_i18n::t!("emu-vice-kennt-das-register-n-nicht", n = &n))?; body.extend([3, id]); body.extend(v.to_le_bytes()); }
        self.cmd(0x32, &body, Duration::from_secs(5)).map(|_| ())
    }
    /// Zeile und Zyklus aus `LIN`/`CYC`; Maße nach Videonorm (PAL 63×312; andere Videonormen sind ungeprüft)
    fn cycles(&mut self) -> Result<Cycles, String> {
        if self.system != "x64sc" { return Err(vc_i18n::t!("emu-zyklenmessung-ist-nur-fuer-x64sc-geprueft", p1 = &self.system)); }
        let (per_line, lines) = match self.video {
            Some(v) => v,
            None => {
                // VICE 3.10: 1 = PAL (gemessen). NTSC (2), altes NTSC (3) und PAL-N (4) sind nicht gemessen, deshalb keine Zahlen raten.
                let v = match self.resource_int("MachineVideoStandard")? { 1 => (63, 312), x => return Err(vc_i18n::t!("emu-zyklenmessung-nur-fuer-pal-gemessen-videonorm", x = &x)) };
                self.video = Some(v); v
            }
        };
        let r = self.registers()?;
        let get = |n: &str| r.extra.iter().find(|(k, _)| k == n).map(|(_, v)| *v);
        match (get("LIN"), get("CYC")) { (Some(line), Some(cycle)) => Ok(Cycles { line, cycle, per_line, lines }), _ => Err(vc_i18n::t!("emu-vice-meldet-lin-cyc-nicht").into()) }
    }
    fn raster_lines(&mut self) -> Option<u32> { self.raster_norm().map(|(_, lines)| lines) }
    fn raster_cycles(&mut self) -> Option<u32> { self.raster_norm().map(|(per_line, _)| per_line) }
    fn set_raster_break(&mut self, line: u32, cycle: Option<u32>) -> Result<(), String> {
        let (per_line, lines) = self.raster_norm().ok_or_else(|| vc_i18n::t!("emu-rasterhalt-adapter"))?;
        if line >= lines { return Err(vc_i18n::t!("emu-rasterhalt-zeile-ausser-bereich", line = line, max = lines - 1)); }
        if let Some(c) = cycle { if c >= per_line { return Err(vc_i18n::t!("emu-rasterhalt-zyklus-ausser-bereich", cycle = c, max = per_line - 1)); } }
        self.clear_raster_break()?;
        let mut body = vec![]; body.extend(0u16.to_le_bytes()); body.extend(0xFFFFu16.to_le_bytes()); body.extend([1, 1, 4, 0]);     // ganzer Speicher, stoppen, aktiv, exec, nicht temporär
        let b = self.cmd(0x12, &body, Duration::from_secs(5))?;
        let cp = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        if let Err(e) = self.bedingung_setzen(cp, &raster_bedingung(line, cycle, true)) { let _ = self.cmd(0x13, &cp.to_le_bytes(), Duration::from_secs(5)); return Err(e); }
        self.raster = Some(RasterBp { cp, line, cycle, scharf: true });
        Ok(())
    }
    fn clear_raster_break(&mut self) -> Result<(), String> {
        if let Some(r) = self.raster.take() { self.cmd(0x13, &r.cp.to_le_bytes(), Duration::from_secs(5))?; }
        Ok(())
    }
    fn raster_hit(&mut self) -> Result<bool, String> {
        let scharf = self.raster.as_ref().map_or(true, |r| r.scharf);
        self.raster_umschalten(!scharf)?;      // Treffer: auf „Zeile verlassen“; Verlassen gemeldet: wieder scharf
        Ok(scharf)
    }
    fn set_watch(&mut self, start: u16, end: u16, kind: WatchKind) -> Result<u32, String> {
        let op = match kind { WatchKind::Read => 1u8, WatchKind::Write => 2, WatchKind::Access => 3 };      // 1 = Laden, 2 = Speichern
        let mut body = vec![]; body.extend(start.to_le_bytes()); body.extend(end.to_le_bytes()); body.extend([1, 1, op, 0]);
        let b = self.cmd(0x12, &body, Duration::from_secs(5))?;
        let n = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        self.watches.push((n, start, end, kind));
        Ok(n)
    }
    fn clear_watch(&mut self, id: u32) -> Result<(), String> {
        if let Some(i) = self.watches.iter().position(|w| w.0 == id) { self.cmd(0x13, &id.to_le_bytes(), Duration::from_secs(5))?; self.watches.remove(i); }
        Ok(())
    }
    fn last_hit(&mut self) -> Option<Hit> {
        let n = self.last_cp.load(Ordering::SeqCst); if n == 0 { return None; }
        if self.raster.as_ref().is_some_and(|r| r.cp == n) { return Some(Hit::Raster); }
        if let Some((_, a)) = self.bedingt.iter().find(|(c, _)| *c == n) { return Some(Hit::Exec(*a)); }
        self.bps.iter().find(|(_, c)| *c == n).map(|(a, _)| Hit::Exec(*a)).or_else(|| self.watches.iter().find(|w| w.0 == n).map(|w| Hit::Watch(w.0)))
    }
    fn can_grab_frame(&self) -> bool { true }
    fn frame_sources(&self) -> Vec<&'static str> { if self.system == "x128" { vec!["VIC-II (40 Spalten)", "VDC (80 Spalten)"] } else { vec![] } }
    fn set_frame_source(&mut self, index: usize) { self.vic_source = index == 0; }
    fn grab_frame(&mut self) -> Result<Frame, String> { self.bild_holen(None).map(|r| r.0) }
    fn can_grab_pc(&self) -> bool { true }
    fn grab_frame_pc(&mut self, mem_len: usize) -> Result<(Frame, Option<PcProbe>), String> { self.bild_holen(Some(mem_len)) }
    fn frame_geometry(&mut self) -> Option<crate::FrameGeometry> {
        // gemessen nur für x64sc, PAL, VICE 3.10 (Kopf von `bildgeo.rs`); die Videonorm wird einmal erfragt und gemerkt (wie bei `cycles`)
        if self.system != "x64sc" || !self.vic_source || crate::versionen::pruefen("bild_strahl", crate::Komponente::Vice, self.version).gesperrt() || self.version.is_none() { return None; }
        if self.video.is_none() { if let Ok(1) = self.resource_int("MachineVideoStandard") { self.video = Some((63, 312)); } }
        (self.video == Some((63, 312))).then_some(crate::bildgeo::VICE_X64SC_PAL)
    }
    fn can_type_text(&self) -> bool { true }
    fn type_text(&mut self, petscii: &[u8]) -> Result<(), String> {
        if petscii.is_empty() { return Ok(()); }
        let n = petscii.len().min(255);
        let mut body = vec![n as u8]; body.extend_from_slice(&petscii[..n]);
        let was_running = self.running.load(Ordering::SeqCst);
        let r = self.cmd(0x72, &body, Duration::from_secs(5)).map(|_| ());
        if was_running { self.cont()?; }
        r
    }
    fn stop(&mut self) { terminate(&mut self.child, &self.marker); self.wache = None; }
}

/// Palette (Antwort auf 0x91): Anzahl (u16), je Eintrag Länge (3) und R, G, B
fn parse_palette(b: &[u8]) -> Result<Vec<[u8; 3]>, String> {
    if b.len() < 2 { return Err(vc_i18n::t!("emu-vice-palette-antwort-zu-kurz").into()); }
    let n = u16::from_le_bytes([b[0], b[1]]) as usize;
    let mut out = Vec::with_capacity(n); let mut p = 2;
    for _ in 0..n {
        let sz = *b.get(p).ok_or("VICE-Palette: abgeschnitten")? as usize;
        if sz < 3 || p + 1 + sz > b.len() { return Err(vc_i18n::t!("emu-vice-palette-eintrag-unvollstaendig").into()); }
        out.push([b[p + 1], b[p + 2], b[p + 3]]); p += 1 + sz;
    }
    Ok(out)
}

/// Bild (Antwort auf 0x84, Format 0 = 8 Bit je Punkt, Farbindex) mit Palette zu RGBA. Kopf: Länge des festen Teils (u32), Breite, Höhe,
/// X-/Y-Versatz und Breite/Höhe des Innenbereichs (je u16), Bits je Punkt (u8), Länge des Puffers (u32), dann die Punkte.
/// VICE 3.10 liefert den Puffer um 4 Bytes kürzer als im Kopf angegeben: der Rest (die letzten Punkte der letzten Zeile) bleibt Index 0.
fn parse_display(b: &[u8], pal: &[[u8; 3]]) -> Result<Frame, String> {
    if b.len() < 21 { return Err(vc_i18n::t!("emu-vice-bild-antwort-zu-kurz").into()); }
    let u16at = |o: usize| u16::from_le_bytes([b[o], b[o + 1]]) as usize;
    let info = u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize;
    let (w, h, bpp) = (u16at(4), u16at(6), b[16]);
    if info < 13 { return Err(vc_i18n::t!("emu-vice-bild-kopflaenge-info-unbekannt", info = &info)); }
    if bpp != 8 { return Err(vc_i18n::t!("emu-vice-bild-bpp-bit-je-punkt", bpp = &bpp)); }
    if w == 0 || h == 0 || w > 4096 || h > 4096 { return Err(vc_i18n::t!("emu-vice-bild-groesse-w-h-unplausibel", w = &w, h = &h)); }
    if pal.is_empty() { return Err(vc_i18n::t!("emu-vice-palette-ist-leer").into()); }
    let start = 4 + info + 4;
    let data = b.get(start..).ok_or(vc_i18n::t!("emu-vice-bild-puffer-fehlt"))?;
    if data.len() + 16 < w * h { return Err(vc_i18n::t!("emu-vice-bild-puffer-zu-kurz-p1", p1 = data.len(), p2 = w * h)); }
    let mut rgba = Vec::with_capacity(w * h * 4);
    for i in 0..w * h {
        let c = pal[data.get(i).copied().unwrap_or(0) as usize % pal.len()];
        rgba.extend_from_slice(&[c[0], c[1], c[2], 255]);
    }
    Ok(Frame { width: w, height: h, rgba, frame_no: 0 })
}

/// Beendet den gestarteten Prozess und alle Prozesse, die seine Kommandozeile mit `marker` tragen. Unter macOS (App-Installation) ist
/// `bin/x64sc` ein Shell-Skript, das VICE als Kindprozess startet: `Child::kill()` träfe nur das Skript und VICE liefe weiter
/// (belegt den Monitor-Port, zweiter Emulator neben dem nächsten Start).
pub(crate) fn terminate(child: &mut Child, marker: &str) {
    let _ = child.kill();
    let _ = child.wait();
    #[cfg(unix)]
    if !marker.is_empty() { let _ = Command::new("pkill").args(["-KILL", "-f", marker]).stdout(Stdio::null()).stderr(Stdio::null()).status(); }
    #[cfg(not(unix))]
    let _ = marker;
}

impl Drop for Vice { fn drop(&mut self) { self.stop(); } }

impl Vice { pub fn last_stop_pc(&self) -> u16 { self.stop_pc.load(Ordering::SeqCst) as u16 } }

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    /// Gemessene Videonormen (VICE 3.10 x64sc, 2026-12-13): Zyklen je Zeile, Zeilen je Bild und daraus die Takte je Bild laut Messung (Test gegen echtes VICE: `vice_rasterzeilen_messwerte_je_videonorm`)
    #[test] fn rasternormen_nach_messung() {
        assert_eq!(raster_norm_von(1), Some((63, 312))); assert_eq!(63 * 312, 19_656);
        assert_eq!(raster_norm_von(2), Some((65, 263))); assert_eq!(65 * 263, 17_095);
        assert_eq!(raster_norm_von(3), Some((64, 262))); assert_eq!(64 * 262, 16_768);
        assert_eq!(raster_norm_von(4), Some((65, 312))); assert_eq!(65 * 312, 20_280);
        assert_eq!(raster_norm_von(0), None); assert_eq!(raster_norm_von(5), None);
    }
    fn alive(marker: &str) -> bool { Command::new("pgrep").args(["-f", marker]).stdout(Stdio::null()).status().map_or(false, |s| s.success()) }

    /// Wie `bin/x64sc` unter macOS: ein Skript startet das eigentliche Programm als Kindprozess; `kill()` allein ließe es laufen.
    #[test]
    fn terminate_also_ends_children_of_a_launcher_script() {
        let marker = format!("vc-terminate-probe-{}", std::process::id());
        let mut child = Command::new("bash").args(["-c", "(exec -a \"$0-kind\" sleep 60) & wait", &marker]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        let end = Instant::now() + Duration::from_secs(5);
        while !alive(&marker) && Instant::now() < end { std::thread::sleep(Duration::from_millis(50)); }
        assert!(alive(&marker), "Probeprozess läuft nicht");
        terminate(&mut child, &marker);
        std::thread::sleep(Duration::from_millis(200));
        assert!(!alive(&marker), "Kindprozess des Startskripts läuft noch");
    }
}

/// Nachgebildeter Monitor: prüft die Fortsetzen-Bestätigung ohne Emulator
#[cfg(all(test, unix))]
mod resume_tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::atomic::AtomicUsize;

    fn packet(rtype: u8, id: u32, body: &[u8]) -> Vec<u8> {
        let mut m = vec![2, 2];
        m.extend((body.len() as u32).to_le_bytes()); m.extend([rtype, 0]); m.extend(id.to_le_bytes()); m.extend_from_slice(body); m
    }

    /// Monitor, der auf jedes 0xAA mit `events` (Ereignistypen) und danach der Antwort reagiert, alles in einem Stück gesendet.
    /// Die Ereignisse stehen vor der Antwort, damit der Test nicht vom Takt der Fäden abhängt.
    fn fake(events: &'static [u8]) -> (Vice, Arc<AtomicUsize>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let stream = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        let (mut s, _) = l.accept().unwrap();
        let exits = Arc::new(AtomicUsize::new(0));
        let n = exits.clone();
        std::thread::spawn(move || {
            let mut h = [0u8; 11];
            while s.read_exact(&mut h).is_ok() {
                let mut body = vec![0u8; u32::from_le_bytes([h[2], h[3], h[4], h[5]]) as usize];
                if s.read_exact(&mut body).is_err() { break; }
                let id = u32::from_le_bytes([h[6], h[7], h[8], h[9]]);
                let mut out = vec![];
                if h[10] == 0xAA {
                    n.fetch_add(1, Ordering::SeqCst);
                    for &e in events { out.extend(packet(e, 0xFFFF_FFFF, &[0x03, 0xC0])); }
                }
                out.extend(packet(h[10], id, &[]));
                if s.write_all(&out).is_err() { break; }
            }
        });
        let child = Command::new("true").spawn().unwrap();
        (Vice::attach(child, String::new(), stream, "x64sc", Default::default()).unwrap(), exits)
    }

    /// Kurzer Testlauf: der Haltepunkt trifft sofort nach dem Fortsetzen, 0x63 und 0x62 kommen unmittelbar hintereinander
    #[test]
    fn resume_followed_by_immediate_stop_counts_as_confirmed() {
        let (mut v, exits) = fake(&[0x63, 0x62]);
        assert_eq!(v.cont(), Ok(()));
        assert_eq!(exits.load(Ordering::SeqCst), 1);      // kein zweites 0xAA: das setzte vom Haltepunkt aus erneut fort
        assert_eq!(v.state(), RunState::Stopped);
    }

    #[test]
    fn missing_confirmation_is_still_an_error_after_one_retry() {
        let (mut v, exits) = fake(&[]);
        assert!(v.cont().is_err());
        assert_eq!(exits.load(Ordering::SeqCst), 2);
    }
}

/// VICE 3.9 für Windows stürzt beim Einzelschritt über den Monitor ab (Zugriffsverletzung): der Schritt wird vorher abgefangen
fn step_block_reason(windows: bool, version: Option<(u8, u8)>) -> Option<String> {
    let (a, b) = version?;
    if crate::versionen::pruefen_auf("einzelschritt", crate::Komponente::Vice, version, windows).gesperrt() { Some(vc_i18n::t!("emu-vice-a-b-stuerzt-unter-windows", a = &a, b = &b)) } else { None }
}

#[cfg(test)]
mod frame_tests {
    use super::*;
    fn display(w: u16, h: u16, px: &[u8]) -> Vec<u8> {
        let mut b = 13u32.to_le_bytes().to_vec();
        for v in [w, h, 0, 0, w, h] { b.extend(v.to_le_bytes()); }
        b.push(8); b.extend((w as u32 * h as u32).to_le_bytes()); b.extend_from_slice(px); b
    }
    #[test]
    fn palette_is_read() {
        let b = [2, 0, 3, 1, 2, 3, 3, 255, 0, 128];
        assert_eq!(parse_palette(&b).unwrap(), vec![[1, 2, 3], [255, 0, 128]]);
        assert!(parse_palette(&[2, 0, 3, 1, 2, 3]).is_err());
        assert!(parse_palette(&[]).is_err());
    }
    #[test]
    fn display_becomes_rgba() {
        let f = parse_display(&display(2, 2, &[0, 1, 1, 0]), &[[0, 0, 0], [255, 255, 255]]).unwrap();
        assert_eq!((f.width, f.height), (2, 2));
        assert_eq!(f.rgba, vec![0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 255]);
    }
    #[test]
    fn short_buffer_from_vice_is_tolerated_but_not_garbage() {
        let pal = [[9, 9, 9], [1, 1, 1]];
        let full: Vec<u8> = vec![1; 100];
        assert_eq!(parse_display(&display(10, 10, &full[..96]), &pal).unwrap().rgba.len(), 400);   // 4 Bytes fehlen wie bei VICE 3.10
        assert!(parse_display(&display(10, 10, &full[..40]), &pal).is_err());
    }
    #[test]
    fn broken_headers_are_rejected() {
        let pal = [[0, 0, 0]];
        assert!(parse_display(&[0; 5], &pal).is_err());
        let mut b = display(2, 2, &[0; 4]); b[16] = 4; assert!(parse_display(&b, &pal).unwrap_err().contains("4 Bit"));
        let mut b = display(2, 2, &[0; 4]); b[4] = 0; b[5] = 0; assert!(parse_display(&b, &pal).is_err());
        assert!(parse_display(&display(2, 2, &[0; 4]), &[]).is_err());
    }
    #[test]
    fn petscii_conversion() {
        use crate::ascii_to_petscii as p;
        assert_eq!(p("print\"vc\"\n"), b"PRINT\"VC\"\r");
        assert_eq!(p("Ab€1"), b"AB1");
        assert_eq!(p(&"x".repeat(400)).len(), 255);
    }
}

#[cfg(test)]
mod step_block_tests {
    use super::step_block_reason;
    #[test]
    fn old_vice_on_windows_cannot_step() {
        assert!(step_block_reason(true, Some((3, 9))).unwrap().contains("3.9"));
        assert!(step_block_reason(true, Some((3, 10))).is_none());
        assert!(step_block_reason(false, Some((3, 9))).is_none());
        assert!(step_block_reason(true, None).is_none());
    }
}

/// CPU-Verlauf gegen einen nachgebildeten Monitor: Größe der Anfrage, Sperre nach Version, Fehler 0x83
#[cfg(all(test, unix))]
mod history_tests {
    use super::*;
    use std::net::TcpListener;

    fn packet(rtype: u8, err: u8, id: u32, body: &[u8]) -> Vec<u8> {
        let mut m = vec![2, 2];
        m.extend((body.len() as u32).to_le_bytes()); m.extend([rtype, err]); m.extend(id.to_le_bytes()); m.extend_from_slice(body); m
    }
    /// Monitor: 0x51 (Ressource `MonitorChisLines`) liefert `puffer` (oder Fehler 0x01 bei `None`), 0x86 liefert 3 Einträge (oder Fehler `fehler`); die Anfragen von 0x86 werden mitgeschrieben
    fn fake(version: Option<(u8, u8)>, puffer: Option<u32>, fehler: u8) -> (Vice, Arc<Mutex<Vec<Vec<u8>>>>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let stream = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        let (mut s, _) = l.accept().unwrap();
        let anfragen = Arc::new(Mutex::new(vec![])); let a2 = anfragen.clone();
        std::thread::spawn(move || {
            let mut h = [0u8; 11];
            while s.read_exact(&mut h).is_ok() {
                let mut body = vec![0u8; u32::from_le_bytes([h[2], h[3], h[4], h[5]]) as usize];
                if s.read_exact(&mut body).is_err() { break; }
                let id = u32::from_le_bytes([h[6], h[7], h[8], h[9]]);
                let out = match h[10] {
                    0x51 => match puffer { Some(p) => { let mut b = vec![1u8, 4]; b.extend(p.to_le_bytes()); packet(0x51, 0, id, &b) } None => packet(0x51, 1, id, &[]) },
                    0x86 => {
                        a2.lock().unwrap().push(body.clone());
                        if fehler != 0 { packet(0x86, fehler, id, &[]) } else {
                            let mut b = 3u32.to_le_bytes().to_vec();
                            for k in 0..3u64 { b.extend([47u8, 8, 0]); for (rid, v) in [(3u8, 0x1000u16 + k as u16 * 2), (0, 1), (1, 2), (2, 3), (4, 0xF0), (5, 0x24), (6, 0xFFFF), (7, 0xFFFF)] { b.extend([3, rid]); b.extend(v.to_le_bytes()); } b.extend((500 + k * 3).to_le_bytes()); b.push(4); b.extend([0xA9, 0x01, 0xEA, 0xEA]); }
                            packet(0x86, 0, id, &b)
                        }
                    }
                    t => packet(t, 0, id, &[]),
                };
                if s.write_all(&out).is_err() { break; }
            }
        });
        let child = Command::new("true").spawn().unwrap();
        let mut v = Vice::attach(child, String::new(), stream, "x64sc", Default::default()).unwrap();
        v.version = version;
        for (i, n) in ["A", "X", "Y", "PC", "SP", "FL", "LIN", "CYC"].iter().enumerate() { v.reg_names.insert(i as u8, (n.to_string(), 16)); }
        (v, anfragen)
    }
    fn menge(b: &[u8]) -> u32 { u32::from_le_bytes([b[1], b[2], b[3], b[4]]) }

    #[test] fn anfrage_bleibt_im_puffer_und_wird_gelesen() {
        let (mut v, anf) = fake(Some((3, 10)), Some(8192), 0);
        let r = v.cpu_history(100_000).unwrap();
        assert_eq!(menge(&anf.lock().unwrap()[0]), 8192, "mehr als der Puffer wird nie angefragt");
        assert_eq!((r.puffer, r.puffer_bekannt, r.eintraege.len()), (8192, true, 3));
        assert_eq!((r.eintraege[0].pc, r.eintraege[2].pc, r.eintraege[2].takt, r.eintraege[0].bytes), (0x1000, 0x1004, 506, [0xA9, 1, 0xEA, 0xEA]));
        v.cpu_history(256).unwrap(); assert_eq!(menge(&anf.lock().unwrap()[1]), 256);
    }
    #[test] fn kleiner_puffer_und_unlesbare_ressource() {
        let (mut v, anf) = fake(Some((3, 10)), Some(1000), 0); v.cpu_history(8192).unwrap(); assert_eq!(menge(&anf.lock().unwrap()[0]), 1000);
        let (mut v, anf) = fake(Some((3, 10)), None, 0); let r = v.cpu_history(60_000).unwrap();
        assert_eq!(menge(&anf.lock().unwrap()[0]), 8192, "Puffer unbekannt: nie mehr als die Vorgabe"); assert!(!r.puffer_bekannt);
    }
    #[test] fn alte_version_wird_nicht_gefragt() {
        let (mut v, anf) = fake(Some((3, 9)), Some(8192), 0);
        let e = v.cpu_history(10).unwrap_err(); assert!(e.contains("3.10") && e.contains("3.9"), "{e}");
        assert!(anf.lock().unwrap().is_empty(), "die Sperre greift vor dem Befehl: 3.9 stürzt oder meldet 0x83");
    }
    #[test] fn unbekannte_version_versucht_es_und_fehler_83_wird_verstaendlich() {
        let (mut v, anf) = fake(None, Some(8192), 0x83); let e = v.cpu_history(10).unwrap_err();
        assert_eq!(anf.lock().unwrap().len(), 1, "unbekannte Version: nicht gesperrt, es wird versucht");
        assert!(e.contains("CPU-Verlauf") && !e.contains("0x83"), "{e}");
    }
}
