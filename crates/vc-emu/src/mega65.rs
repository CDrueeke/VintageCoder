// SPDX-License-Identifier: GPL-3.0-or-later
//! MEGA65 über den UART-Monitor: die Hardware (USB-Seriell, 2 Mbit/s) und der Emulator Xemu (`-uartmon <Socket>`) sprechen dasselbe
//! zeilenweise Textprotokoll: `r` Register, `M adr` 256 Bytes lesen, `s adr bytes…` schreiben (28-Bit-Adressen, `777xxxx` = Sicht der CPU),
//! `t1`/`t0` anhalten/laufen, `t` Einzelschritt, `b adr` Haltepunkt, `g adr` PC setzen. Jede Antwort endet mit einer Zeile `.`.
//! Einschränkungen: ein Haltepunkt; Datenhaltepunkte nur als Schreib-Beobachtung per Einzelschritt (langsam, erkennt Wertänderungen);
//! der Monitor meldet keinen Halt von selbst, der Adapter erkennt ihn am PC.
use crate::serial::{self, OpenError, Port};
use crate::{find_program, Backend, Caps, Hit, Regs, RunState, TrapCaps, WatchKind};
use std::io::{Read, Write};
use std::net::TcpStream;
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Verbindung zum Monitor: Unix-Socket (Xemu auf macOS/Linux), TCP (Xemu auf Windows: `-uartmon :Port`) oder serielle Schnittstelle (Hardware)
enum Io { #[cfg(unix)] Unix(UnixStream), Tcp(TcpStream), Serial(Box<dyn Port>) }
impl Io {
    fn write_all(&mut self, b: &[u8]) -> std::io::Result<()> { match self { #[cfg(unix)] Io::Unix(s) => s.write_all(b), Io::Tcp(s) => s.write_all(b), Io::Serial(f) => { f.write_all(b)?; f.flush() } } }
    /// Übrig gebliebene Ausgabe verwerfen (nur Sockets: nicht blockierend)
    fn drain(&mut self) {
        let mut b = [0u8; 4096];
        match self {
            #[cfg(unix)] Io::Unix(s) => { let _ = s.set_nonblocking(true); while matches!(s.read(&mut b), Ok(n) if n > 0) {} let _ = s.set_nonblocking(false); }
            Io::Tcp(s) => { let _ = s.set_nonblocking(true); while matches!(s.read(&mut b), Ok(n) if n > 0) {} let _ = s.set_nonblocking(false); }
            Io::Serial(p) => p.discard_input(),
        }
    }
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> { match self { #[cfg(unix)] Io::Unix(s) => s.read(buf), Io::Tcp(s) => s.read(buf), Io::Serial(f) => f.read(buf) } }
    /// Gegenstelle ist Xemu (Zeilenende LF); die Hardware erwartet CR
    fn is_emulator(&self) -> bool { !matches!(self, Io::Serial(_)) }
}

/// Längster `s`-Befehl auf echter Hardware: die Eingabezeile des Monitors fasst 64 Zeichen (`monitor.a65`), 16 Bytes ergeben 57;
/// mit 16 Bytes je Zeile wurde am Gerät gemessen. Xemu hat einen großen Eingabepuffer.
const HW_BLOCK: usize = 16;
const EMU_BLOCK: usize = 200;
/// Blockgröße des binären Ladens: klein, weil der Monitor beim Warten auf fehlende Bytes hängt
const FAST_BLOCK: usize = 4096;

fn open_error(dev: &str, e: OpenError) -> String {
    match e {
        OpenError::Missing => vc_i18n::t!("emu-m65-port-fehlt", dev = dev),
        OpenError::Busy => vc_i18n::t!("emu-m65-port-belegt", dev = dev),
        OpenError::Denied => vc_i18n::t!("emu-m65-port-rechte", dev = dev),
        OpenError::Configure => vc_i18n::t!("emu-dev-schnittstelle-laesst-sich-nicht-einstellen", dev = dev),
        OpenError::Other(e) => format!("{dev}: {e}"),
    }
}

/// Anfang des BASIC-65-Speichers: Programme dort startet der BASIC-Interpreter selbst (`RUN`)
const BASIC_START: u16 = 0x2001;
/// BASIC 65: Programmende (`TEXT_TOP`), Tastaturpuffer (`KEYD`) und Zahl der Zeichen darin (`NDX`), siehe `data/sys/mega65/rom_920418.asm`;
/// dieselben Adressen benutzt `m65` aus den mega65-tools
const TEXT_TOP: u32 = 0x82;
const KEYD: u32 = 0x2B0;
const NDX: u32 = 0xD0;
const RUN_TASTEN: &[u8] = b"RUN:\r";
/// So lange darf das BASIC brauchen, um `RUN` aus dem Tastaturpuffer zu holen (an `READY.` wenige Millisekunden)
const RUN_FRIST: Duration = Duration::from_millis(1500);

/// Wie ein auf die Hardware geladenes Programm beim nächsten Fortsetzen startet
#[derive(Debug, Clone, Copy)]
enum Start { /** `RUN:` in den Tastaturpuffer */ Run, /** PC setzen */ Go(u16), /** von der Speicherbelegung verdeckt */ Hidden(u16) }

/// Ist das eine Open-ROMs-ROM? Dort steht ab `$10` die Kennung `O<Datum>`, die Original-ROMs tragen ab `$16` ihre Version (`V920413`).
fn ist_open_roms(rom: &[u8]) -> bool { matches!(rom.get(0x10..0x12), Some([b'O', d]) if d.is_ascii_digit()) }

/// Startet Xemu mit dieser ROM ein geladenes Programm mit `RUN` (statt mit einem Sprung nach `entry`)? Das gilt ab `$2001`. Ausnahme Open-ROMs:
/// deren BASIC führt ein in den Speicher geschriebenes Programm nicht aus, ein Programm mit `SYS`-Zeile (`entry != load`) wird dort angesprungen.
pub fn xemu_startet_mit_run(rom: &str, load: u16, entry: u16) -> bool { load == BASIC_START && !(entry != load && std::fs::read(rom).is_ok_and(|r| ist_open_roms(&r))) }

/// Liegt `addr` in einem 8-KB-Block, den die Speicherbelegung (`MAP`) anderswohin legt? Die oberen vier Bits von `MAPL` bzw. `MAPH`
/// schalten die Blöcke ab `$0000` bzw. `$8000` um.
fn is_mapped(addr: u16, mapl: u32, maph: u32) -> bool {
    let block = (addr >> 13) as u32;
    let reg = if block < 4 { mapl } else { maph };
    reg >> (12 + block % 4) & 1 != 0
}

pub struct Mega65 { /** Sprungziel des Befehls am Haltepunkt, erst bei Bedarf gelesen */ bp_ziel: Option<Option<u16>>, /** Halt nach `run_until` in Xemu: PC-Stand nach dem Befehl am Haltepunkt */ expect_pc: Option<u16>, io: Io, child: Option<Child>, paused: bool, bp: Option<u16>, label: String, watches: Vec<Watch>, next_watch: u32, emulating: bool, hit: Option<Hit>, /** Bytes der letzten Antwort */ received: usize, /** binäres Laden (`l`), UNGEPRÜFT */ fast_load: bool, /** `VC_M65_LOG=1`: jede Zeile auf der Fehlerausgabe zeigen */ log: bool, /** Start steht noch aus (Hardware; Xemu bei `RUN`) */ pending: Option<Start>, /** Xemu läuft mit Open-ROMs */ open_roms: bool }
/// Mitschnitt (`VC_M65_LOG`): ein Dateipfad schreibt jede Zeile mit der Zeit seit dem ersten Eintrag dorthin (Fensterprogramme unter
/// Windows haben oft keine Fehlerausgabe), jeder andere Wert schreibt auf die Fehlerausgabe
fn protokoll(zeile: String) {
    use std::io::Write as _;
    static BEGINN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    let ziel = std::env::var_os("VC_M65_LOG").map(std::path::PathBuf::from).filter(|p| p.is_absolute());
    let Some(ziel) = ziel else { return eprintln!("{zeile}") };
    let ms = BEGINN.get_or_init(Instant::now).elapsed().as_millis();
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(ziel) { let _ = writeln!(f, "{ms:>8} {zeile}"); }
}

/// Beobachteter Bereich mit letztem bekannten Inhalt
struct Watch { id: u32, start: u16, end: u16, snap: Vec<u8> }

fn hex_ok(s: &str) -> Option<Vec<u8>> { (0..s.len() / 2).map(|i| u8::from_str_radix(s.get(2 * i..2 * i + 2)?, 16).ok()).collect() }

/// Warum Xemu beim Anlauf nicht bereit wurde
#[derive(Debug)]
pub enum XemuStart {
    /// Xemu hat sich ordentlich beendet (vom Nutzer geschlossen): kein Fehler
    Geschlossen(String),
    Fehler(String),
}
impl XemuStart {
    fn ende(st: std::process::ExitStatus, text: String) -> XemuStart { if st.success() { XemuStart::Geschlossen(text) } else { XemuStart::Fehler(text) } }
}

impl Mega65 {
    /// `spec`: `unix:/pfad/socket` (Xemu auf macOS/Linux), `tcp:host:port` (Xemu auf Windows, gestartet mit `-uartmon :port`),
    /// `/dev/cu.usbserial-…[@baud]` oder `serial:/dev/…[@baud]` (Hardware)
    pub fn connect(spec: &str) -> Result<Mega65, String> {
        let (io, label) = if let Some(a) = spec.strip_prefix("tcp:") {
            let s = TcpStream::connect(a).map_err(|e| format!("{a}: {e}"))?; s.set_read_timeout(Some(Duration::from_millis(300))).ok(); s.set_nodelay(true).ok();
            (Io::Tcp(s), "MEGA65 (Xemu)".to_string())
        } else if let Some(p) = spec.strip_prefix("unix:") {
            #[cfg(unix)]
            { let s = UnixStream::connect(p).map_err(|e| format!("{p}: {e}"))?; s.set_read_timeout(Some(Duration::from_millis(300))).ok(); (Io::Unix(s), "MEGA65 (Xemu)".to_string()) }
            #[cfg(not(unix))]
            { return Err(vc_i18n::t!("emu-p-unix-sockets-gibt-es-unter", p = &p)); }
        } else {
            let path = spec.strip_prefix("serial:").unwrap_or(spec); let (dev, baud) = path.split_once('@').unwrap_or((path, "2000000"));
            let rate: u32 = baud.trim().parse().map_err(|_| vc_i18n::t!("emu-m65-baud-ungueltig", baud = baud))?;
            let port = serial::open(dev, rate).map_err(|e| open_error(dev, e))?;
            return Mega65::over_serial(port, dev);
        };
        let mut m = Mega65::new(io, label);
        m.send("r", Duration::from_secs(3)).map_err(|e| vc_i18n::t!("emu-keine-antwort-des-monitors-e", e = &e))?;
        Ok(m)
    }

    fn new(io: Io, label: String) -> Mega65 {
        let m = Mega65 { bp_ziel: None, expect_pc: None, io, child: None, paused: false, bp: None, label, watches: vec![], next_watch: 1, emulating: false, hit: None, received: 0, fast_load: std::env::var_os("VC_M65_FASTLOAD").is_some_and(|v| v == "1"), log: std::env::var_os("VC_M65_LOG").is_some_and(|v| v == "1" || std::path::Path::new(&v).is_absolute()), pending: None, open_roms: false };
        if m.log { protokoll(format!("== open {}", m.label)); }
        m
    }

    /// Hardware an einer offenen Schnittstelle: prüft mit `r`, ob der Monitor antwortet (liest nur)
    fn over_serial(port: Box<dyn Port>, dev: &str) -> Result<Mega65, String> {
        let mut m = Mega65::new(Io::Serial(port), "MEGA65 (Hardware, USB)".to_string());
        match m.send("r", Duration::from_secs(3)) {
            Ok(t) if Mega65::parse_regs(&t).is_some() => Ok(m),
            _ if m.received == 0 => Err(vc_i18n::t!("emu-m65-keine-antwort", dev = dev)),
            _ => Err(vc_i18n::t!("emu-m65-antwort-unlesbar", dev = dev, n = m.received)),
        }
    }

    /// Verbindung schließen, ohne ein geladenes Programm zu starten: ein angehaltener Prozessor läuft weiter, sonst wird nichts gesendet
    pub fn detach(mut self) { self.pending = None; self.stop(); }

    /// Einen Monitorbefehl senden und die Antwort roh liefern (Gerätetest `examples/m65probe.rs`)
    pub fn command(&mut self, cmd: &str) -> Result<String, String> { self.send(cmd, Duration::from_secs(5)) }

    /// Ordner mit der ROM-Datei `MEGA65.ROM` für Xemu: `VC_XEMU_SD`, sonst `~/.config/vintagecoder/mega65/` (wenn dort eine `MEGA65.ROM` liegt)
    pub fn xemu_sd_dir() -> Option<String> {
        if let Ok(d) = std::env::var("VC_XEMU_SD") { return Some(d); }
        let has_rom = |dir: &std::path::Path| std::fs::read_dir(dir).map_or(false, |rd| rd.flatten().any(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case("mega65.rom")));
        let mut dirs = vec![];
        if let Ok(h) = std::env::var("HOME") { dirs.push(std::path::PathBuf::from(h).join(".config/vintagecoder/mega65")); }
        // Linux: XDG-Konfigurationsordner und die Daten von Xemu selbst (~/.local/share/xemu-lgb/mega65, bzw. $XDG_DATA_HOME)
        #[cfg(target_os = "linux")]
        {
            let abs = |v: &str| std::env::var_os(v).map(std::path::PathBuf::from).filter(|p| p.is_absolute());
            if let Some(x) = abs("XDG_CONFIG_HOME") { dirs.push(x.join("vintagecoder/mega65")); }
            if let Some(x) = abs("XDG_DATA_HOME") { dirs.push(x.join("xemu-lgb/mega65")); }
            if let Ok(h) = std::env::var("HOME") { dirs.push(std::path::PathBuf::from(h).join(".local/share/xemu-lgb/mega65")); }
        }
        // Windows: Daten von Xemu selbst (%APPDATA%\xemu-lgb\mega65) und eigener Ordner unter %APPDATA%
        if let Ok(a) = std::env::var("APPDATA") { dirs.push(std::path::PathBuf::from(&a).join("vintagecoder").join("mega65")); dirs.push(std::path::PathBuf::from(a).join("xemu-lgb").join("mega65")); }
        dirs.into_iter().find(|d| has_rom(d)).map(|d| d.to_string_lossy().into_owned())
    }

    fn child_status(&mut self) -> Result<Option<std::process::ExitStatus>, String> { match &mut self.child { Some(c) => c.try_wait().map_err(|e| e.to_string()), None => Ok(None) } }

    /// Pfad der ROM-Datei (`MEGA65.ROM`, Groß-/Kleinschreibung egal) im Ordner `dir`
    pub fn rom_in(dir: &str) -> Option<String> {
        std::fs::read_dir(dir).ok()?.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case("mega65.rom")).map(|e| e.path().to_string_lossy().into_owned())
    }

    /// Startet Xemu mit UART-Monitor (`sd_dir` enthält `MEGA65.ROM`) und verbindet sich.
    /// Übergibt den Xemu-Prozess an den Aufrufer (der ihn dann selbst beendet); `Drop` lässt ihn danach in Ruhe.
    pub fn take_child(&mut self) -> Option<Child> { self.child.take() }

    /// Hat sich Xemu inzwischen ordentlich beendet (Fenster geschlossen)?
    pub fn ordentlich_beendet(&mut self) -> bool { matches!(self.child_status(), Ok(Some(st)) if st.success()) }

    pub fn launch_xemu(exe: Option<&str>, sd_dir: &str) -> Result<Mega65, String> { Self::launch_xemu_with(exe, sd_dir, &[]) }

    /// Wie `launch_xemu`, mit zusätzlichen Kommandozeilenargumenten (Einstellungen des Benutzers).
    pub fn launch_xemu_with(exe: Option<&str>, sd_dir: &str, extra: &[String]) -> Result<Mega65, String> {
        let rom = Self::rom_in(sd_dir).ok_or_else(|| vc_i18n::t!("emu-sd-dir-keine-mega65-rom-gefunden", sd_dir = &sd_dir))?;
        Self::launch_xemu_rom(exe, &rom, extra)
    }

    /// Wie `launch_xemu_with`, mit der ROM-Datei selbst (aus dem ROM-Verzeichnis, `-rom <datei>`)
    pub fn launch_xemu_rom(exe: Option<&str>, rom: &str, extra: &[String]) -> Result<Mega65, String> {
        Self::launch_xemu_pruefend(exe, rom, extra).map_err(|e| match e { XemuStart::Geschlossen(t) | XemuStart::Fehler(t) => t })
    }

    /// Wie [`Mega65::launch_xemu_rom`], unterscheidet aber ein ordentliches Ende (Fenster während des Anlaufs geschlossen) von einem Fehler
    pub fn launch_xemu_pruefend(exe: Option<&str>, rom: &str, extra: &[String]) -> Result<Mega65, XemuStart> {
        let exe = exe.map(String::from).or_else(|| std::env::var("VC_XEMU").ok()).or_else(|| find_program("xmega65", &["/opt/homebrew/bin", "/usr/local/bin", "/Applications/xmega65.app/Contents/MacOS", "/Applications/Xemu"])).ok_or_else(|| XemuStart::Fehler(vc_i18n::t!("emu-xmega65-xemu-nicht-gefunden-vc-xemu").to_string()))?;
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0); let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let sock = std::env::temp_dir().join(format!("vc_xemu_{}_{n}.sock", std::process::id())); let _ = std::fs::remove_file(&sock);
        let log = std::env::temp_dir().join(format!("vc_xemu_{}_{n}.log", std::process::id()));
        let logf = std::fs::File::create(&log).map_err(|e| XemuStart::Fehler(format!("{}: {e}", log.display())))?;
        // Monitor-Anschluss: Unix-Socket (macOS/Linux) bzw. TCP-Port (Windows: Xemu kennt dort nur `-uartmon :Port` und lauscht auf allen Schnittstellen,
        // deshalb ein zufälliger freier Port je Start und nur für die Dauer der Sitzung)
        #[cfg(unix)]
        let (uart_arg, spec) = (sock.to_string_lossy().into_owned(), format!("unix:{}", sock.display()));
        #[cfg(not(unix))]
        let (uart_arg, spec) = { let port = crate::free_port(); (format!(":{port}"), format!("tcp:127.0.0.1:{port}")) };
        let mut child = Command::new(&exe).args(["-besure", "-rom", rom]).args(std::env::var("VC_XEMU_ARGS").unwrap_or_default().split_whitespace()).args(extra).arg("-uartmon").arg(&uart_arg)
            .stdin(Stdio::null()).stdout(logf.try_clone().map_err(|e| XemuStart::Fehler(e.to_string()))?).stderr(logf).spawn().map_err(|e| XemuStart::Fehler(format!("{exe}: {e}")))?;
        let tail = |log: &std::path::Path| -> String { let t = std::fs::read_to_string(log).unwrap_or_default(); let l: Vec<&str> = t.lines().collect(); l[l.len().saturating_sub(6)..].join(" | ") };
        let mut tries = 0;
        #[cfg(unix)]
        for _ in 0..300 {
            if sock.exists() { break; }
            if let Ok(Some(st)) = child.try_wait() { return Err(XemuStart::ende(st, format!("Xemu beendet sich ({st}): {} (Protokoll: {})", tail(&log), log.display()))); }
            std::thread::sleep(Duration::from_millis(100));
        }
        // Beim Start antwortet der Monitor erst verzögert: verbinden und einige Male neu versuchen
        // (Windows: der Port lauscht erst nach einigen Sekunden, ein Fehlversuch dauert dort nur Millisekunden)
        let max_tries = if cfg!(unix) { 6 } else { 80 };
        let mut m = loop {
            match Mega65::connect(&spec) {
                Ok(m) => break m,
                Err(e) => {
                    if let Ok(Some(st)) = child.try_wait() { return Err(XemuStart::ende(st, format!("Xemu beendet sich ({st}): {} (Protokoll: {})", tail(&log), log.display()))); }
                    tries += 1; if tries > max_tries { let _ = child.kill(); return Err(XemuStart::Fehler(format!("{e} – Xemu-Protokoll: {} ({})", tail(&log), log.display()))); }
                    if !cfg!(unix) { std::thread::sleep(Duration::from_millis(250)); }
                }
            }
        };
        m.child = Some(child);
        m.open_roms = std::fs::read(rom).is_ok_and(|r| ist_open_roms(&r));
        // Start (Hypervisor, ROM) abwarten: vorher stürzt Xemu bei Einzelschritten ab (die Protokolldatei wird gepuffert, taugt also nicht als Signal)
        for _ in 0..40 { if let Ok(Some(st)) = m.child_status() { return Err(XemuStart::ende(st, format!("Xemu beendet sich ({st}): {} (Protokoll: {})", tail(&log), log.display()))); } std::thread::sleep(Duration::from_millis(250)); }
        std::thread::sleep(Duration::from_secs(3));
        Ok(m)
    }

    /// Antwort lesen: bis zur Zeile `.` oder Zeitablauf
    fn send(&mut self, cmd: &str, timeout: Duration) -> Result<String, String> {
        let eol = if self.io.is_emulator() { "\n" } else { "\r" };      // Xemu: Zeilenende LF; Hardware: CR
        self.io.drain();
        self.received = 0;
        if self.log { protokoll(format!(">> {:?}", format!("{cmd}{eol}"))); }
        self.io.write_all(format!("{cmd}{eol}").as_bytes()).map_err(|e| e.to_string())?;
        let (mut out, end, mut buf) = (Vec::<u8>::new(), Instant::now() + timeout, [0u8; 4096]);
        loop {
            match self.io.read(&mut buf) { Ok(0) => {} Ok(n) => { out.extend_from_slice(&buf[..n]); self.received = out.len(); } Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {} Err(e) => return Err(e.to_string()) }
            let s = String::from_utf8_lossy(&out);
            if s.lines().any(|l| l.trim() == ".") { if self.log { protokoll(format!("<< {s:?}")); } return Ok(s.into_owned()); }
            if Instant::now() > end { if self.log { protokoll(format!("!! keine Antwort auf {cmd:?}, empfangen {s:?}")); } return Err(vc_i18n::t!("emu-keine-antwort-auf-cmd", cmd = &cmd)); }
        }
    }

    /// Programm laden (`prg` mit zwei Bytes Ladeadresse); die Maschine bleibt angehalten, gestartet wird mit `cont`.
    ///
    /// Xemu: Schreiben in die Sicht der CPU und PC auf `entry`. Ein Programm ab `$2001` wird wie auf der Hardware behandelt (Bank 0, `RUN`
    /// beim nächsten `cont`), denn in der Sicht der CPU liegt dort das ROM (Ausnahme siehe [`xemu_startet_mit_run`]).
    ///
    /// Hardware: geschrieben wird **physisch in Bank 0**, denn in der Sicht der CPU liegt bei BASIC ab `$2000` das ROM. Ein Programm ab
    /// `$2001` startet danach BASIC selbst (`RUN`, die Maschine muss dafür `READY.` zeigen), andere Ladeadressen setzen den PC auf
    /// `entry`, sofern die Speicherbelegung diese Adresse nicht verdeckt.
    pub fn load_prg(&mut self, prg: &[u8], entry: u16) -> Result<(), String> {
        if prg.len() < 3 { return Err(vc_i18n::t!("emu-prg-zu-kurz").into()); }
        let addr = u16::from_le_bytes([prg[0], prg[1]]);
        let data = &prg[2..];
        if self.io.is_emulator() {
            self.pending = None;
            self.pause()?;
            if addr == BASIC_START && !(self.open_roms && entry != addr) {
                self.write_lines(addr as u32, data)?;
                self.write_lines(TEXT_TOP, &((addr as usize + data.len()) as u16).to_le_bytes())?;
                self.pending = Some(Start::Run);
                return Ok(());
            }
            self.write_mem(addr, data)?;
            self.send(&format!("g {entry:x}"), Duration::from_secs(3))?; return Ok(());
        }
        let end = addr as usize + data.len();
        if end > 0xFFFF { return Err(vc_i18n::t!("emu-m65-prg-zu-lang").into()); }
        self.pending = None;
        self.pause()?;
        let start = if addr == BASIC_START { Start::Run } else {
            let r = self.registers()?;
            let reg = |n: &str| r.extra.iter().find(|(k, _)| k == n).map_or(0, |(_, v)| *v);
            if is_mapped(entry, reg("MAPL"), reg("MAPH")) { Start::Hidden(entry) } else { Start::Go(entry) }
        };
        self.write_phys(addr as u32, data)?;
        if addr == BASIC_START { self.write_lines(TEXT_TOP, &(end as u16).to_le_bytes())?; }
        self.pending = Some(start);
        Ok(())
    }

    /// Xemu: laden und nach `entry` springen, ohne die Maschine anzuhalten. Für macOS: dort stürzt Xemu ab, sobald nach `t1` ein `t0`
    /// folgt. Programme, die `RUN` starten soll, lädt Xemu stattdessen selbst (`-prg`).
    pub fn start_im_lauf(&mut self, prg: &[u8], entry: u16) -> Result<(), String> {
        if prg.len() < 3 { return Err(vc_i18n::t!("emu-prg-zu-kurz").into()); }
        self.write_mem(u16::from_le_bytes([prg[0], prg[1]]), &prg[2..])?;
        self.send(&format!("g {entry:x}"), Duration::from_secs(3)).map(|_| ())
    }

    /// Hardware: in den Speicher selbst schreiben (28-Bit-Adresse), unabhängig von der Speicherbelegung der CPU
    fn write_phys(&mut self, addr: u32, data: &[u8]) -> Result<(), String> {
        if !self.fast_load { return self.write_lines(addr, data); }
        self.load_binary(addr, data)?;
        let mut back = Vec::with_capacity(data.len());
        while back.len() < data.len() {
            let got = self.dump(addr + back.len() as u32)?;
            back.extend(got);
        }
        if back[..data.len()] == *data { Ok(()) } else { Err(vc_i18n::t!("emu-m65-laden-abweichung").into()) }
    }

    /// Zeilenweise schreiben; ein Block ohne Antwort wird einmal wiederholt (Schreiben ist wiederholbar)
    fn write_lines(&mut self, addr: u32, data: &[u8]) -> Result<(), String> {
        let block = if self.io.is_emulator() { EMU_BLOCK } else { HW_BLOCK };
        for (i, c) in data.chunks(block).enumerate() {
            let bytes: Vec<String> = c.iter().map(|b| format!("{b:02x}")).collect();
            let cmd = format!("s {:07x} {}", addr as usize + i * block, bytes.join(" "));
            let t = match self.send(&cmd, Duration::from_secs(5)) { Ok(t) => t, Err(_) => self.send(&cmd, Duration::from_secs(10))? };
            if t.to_lowercase().contains("error") { return Err(format!("Schreiben fehlgeschlagen: {t:?}")); }
        }
        Ok(())
    }

    /// 256 Bytes ab der 28-Bit-Adresse (`M`)
    fn dump(&mut self, addr: u32) -> Result<Vec<u8>, String> {
        let t = self.send(&format!("M {addr:07x}"), Duration::from_secs(5))?;
        let mut got = vec![];
        for l in t.lines() { if let Some(rest) = l.trim().strip_prefix(':') { if let Some((_, h)) = rest.split_once(':') { if let Some(b) = hex_ok(h.trim()) { got.extend(b); } } } }
        if got.is_empty() { return Err(vc_i18n::t!("emu-speicher-nicht-lesbar").into()); }
        Ok(got)
    }

    /// Liegt `RUN:` nach der Wartezeit noch unberührt im Tastaturpuffer? Liest nur. Gemeldet wird nur die unveränderte Anzahl, denn ein
    /// gestartetes Programm darf `$D0` selbst benutzen; ein Lesefehler gilt nicht als Befund.
    fn run_liegt_noch(&mut self) -> bool {
        let end = Instant::now() + RUN_FRIST;
        loop {
            match self.dump(NDX) { Ok(b) if b[0] as usize == RUN_TASTEN.len() => {} _ => return false }
            if Instant::now() >= end { return true; }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    fn parse_regs(text: &str) -> Option<Regs> {
        let mut it = text.lines(); let head = it.find(|l| l.trim_start().starts_with("PC "))?;
        let f: Vec<&str> = it.next()?.split_whitespace().collect(); if f.len() < 11 { return None; }
        let h = |s: &str| u32::from_str_radix(s, 16).ok();
        // Die Hardware hat eine Spalte „In“ und lässt „LAST-OP“ manchmal leer: P steht dort unmittelbar vor den Flag-Buchstaben
        let p = if head.split_whitespace().any(|c| c == "In") {
            let letters = f.iter().position(|t| t.len() == 8 && t.chars().all(|c| "NVEBDIZC.".contains(c.to_ascii_uppercase())))?;
            f.get(letters.checked_sub(1)?)?
        } else { &f[10] };
        Some(Regs { pc: h(f[0])? as u16, a: h(f[1])? as u8, x: h(f[2])? as u8, y: h(f[3])? as u8, sp: h(f[6])? as u8, flags: h(p)? as u8,
                    extra: vec![("Z".into(), h(f[4])?), ("B".into(), h(f[5])?), ("SPH".into(), h(f[6])? >> 8), ("MAPH".into(), h(f[7])?), ("MAPL".into(), h(f[8])?)] })
    }
}

/// PC nach dem Haltepunkt-Befehl bei `addr`: Xemu hält erst **nach** dem Befehl an. `jsr` und `jmp` landen am Ziel
/// (bei `jmp *` wieder auf `addr`), alle anderen Befehle liegen höchstens 4 Bytes dahinter (`None`).
pub fn pc_after(code: &[u8]) -> Option<u16> {
    match code { [0x20 | 0x4C, lo, hi, ..] => Some(*lo as u16 | (*hi as u16) << 8), _ => None }
}

/// Ziel von `jmp`, `jsr` und kurzen Verzweigungen bei `addr`: Die Hardware hält manchmal erst dort an (am Gerät 2026-12-07 bei `jmp`)
fn sprungziel(addr: u16, code: &[u8]) -> Option<u16> {
    match code { [0x10 | 0x30 | 0x50 | 0x70 | 0x80 | 0x90 | 0xB0 | 0xD0 | 0xF0, o, ..] => Some(addr.wrapping_add(2).wrapping_add(*o as i8 as u16)), _ => pc_after(code) }
}

impl Mega65 {
    /// Steht `pc` für einen Halt am Haltepunkt `bp`? Davor, kurz dahinter oder am Sprungziel
    fn am_haltepunkt(&mut self, pc: u16, bp: u16) -> bool {
        if pc.wrapping_sub(bp) <= 4 { return true; }
        let ziel = match self.bp_ziel { Some(z) => z, None => { let z = self.read_mem(bp, 3).ok().and_then(|c| sprungziel(bp, &c)); self.bp_ziel = Some(z); z } };
        ziel == Some(pc)
    }
    /// Einzelschritt: die Hardware führt ihn bei einer leeren Zeile aus (am Gerät gesehen), Xemu bei `t`
    fn step_cmd(&self) -> &'static str { if self.io.is_emulator() { "t" } else { "" } }

    /// Binäres Laden über den Monitorbefehl `l<start> <ende>` (28-Bit-Start, Ende ausschließlich, nur die unteren 16 Bit), danach folgen die
    /// Bytes roh. Syntax aus `mega65-core/src/monitor/monitor.a65` gelesen; **am Gerät UNGEPRÜFT**, deshalb nur auf ausdrücklichen Wunsch.
    /// Der Monitor kennt dabei weder Flusskontrolle noch Zeitgrenze: kommen zu wenige Bytes an, hilft nur ein Reset oder Aus- und Einschalten.
    pub fn load_binary(&mut self, addr: u32, data: &[u8]) -> Result<(), String> {
        for (i, c) in data.chunks(FAST_BLOCK).enumerate() {
            let a = addr + (i * FAST_BLOCK) as u32;
            let cmd = format!("l{a:x} {:x}", (a + c.len() as u32) & 0xFFFF);
            self.io.drain();
            if self.log { protokoll(format!(">> {:?} + {} Bytes roh", format!("{cmd}\r"), c.len())); }
            self.io.write_all(format!("{cmd}\r").as_bytes()).map_err(|e| e.to_string())?;
            // erst das Echo mit Zeilenende abwarten, dann die Rohdaten
            self.read_until(&cmd, Duration::from_secs(3), |o| o.ends_with(b"\r\n"))?;
            self.io.write_all(c).map_err(|e| e.to_string())?;
            self.read_until(&cmd, Duration::from_secs(5), |o| o.ends_with(b"."))?;
        }
        Ok(())
    }

    fn read_until(&mut self, cmd: &str, timeout: Duration, done: impl Fn(&[u8]) -> bool) -> Result<Vec<u8>, String> {
        let (mut out, end, mut buf) = (Vec::<u8>::new(), Instant::now() + timeout, [0u8; 4096]);
        loop {
            match self.io.read(&mut buf) { Ok(n) => out.extend_from_slice(&buf[..n]), Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {} Err(e) => return Err(e.to_string()) }
            if done(&out) { return Ok(out); }
            if Instant::now() > end { return Err(vc_i18n::t!("emu-keine-antwort-auf-cmd", cmd = cmd)); }
        }
    }

    /// Schreib-Beobachtung: höchstens ~40 ms lang einzelschrittweise ausführen und nach jedem Schritt die Bereiche vergleichen
    fn watch_steps(&mut self) -> RunState {
        let end = Instant::now() + Duration::from_millis(40);
        while Instant::now() < end {
            if self.send(self.step_cmd(), Duration::from_secs(8)).is_err() { self.emulating = false; self.paused = true; return RunState::Stopped; }
            for i in 0..self.watches.len() {
                let (a, n) = (self.watches[i].start, self.watches[i].end as usize - self.watches[i].start as usize + 1);
                let Ok(now) = self.read_mem(a, n) else { continue };
                if now != self.watches[i].snap { self.watches[i].snap = now; self.hit = Some(Hit::Watch(self.watches[i].id)); self.emulating = false; self.paused = true; return RunState::Stopped; }
            }
            if let Some(bp) = self.bp { if self.registers().map_or(false, |r| r.pc == bp) { self.emulating = false; self.paused = true; return RunState::Stopped; } }
        }
        RunState::Running
    }
}

impl Backend for Mega65 {
    fn name(&self) -> &str { &self.label }
    /// Der UART-Monitor setzt nur den PC (`g`) und kennt keine Zyklen: Register und Flags setzt der Vorspann der Falle
    fn trap_caps(&self) -> TrapCaps { TrapCaps { set_regs: false, cycles: false } }
    fn set_regs(&mut self, r: &Regs) -> Result<(), String> { if !self.paused { self.pause()?; } self.send(&format!("g {:x}", r.pc), Duration::from_secs(3)).map(|_| ()) }
    /// Läuft bis `addr`; Xemu meldet den Halt erst nach dem Befehl am Haltepunkt (bei `jsr` am Ziel, bei `jmp *` wieder an `addr`)
    fn run_until(&mut self, addr: u16, timeout: Duration) -> Result<bool, String> {
        // nur Xemu hält nach dem Befehl; die Hardware steht auf der Adresse selbst
        let after = if self.io.is_emulator() { self.read_mem(addr, 3).ok().and_then(|c| pc_after(&c)) } else { None };
        self.set_breakpoint(addr)?;
        self.expect_pc = after;
        let res = (|| {
            self.cont()?;
            let end = Instant::now() + timeout;
            while Instant::now() < end {
                if self.state() == RunState::Stopped { let pc = self.registers()?.pc; return Ok(match after { Some(e) => pc == e, None => self.am_haltepunkt(pc, addr) }); }
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(false)
        })();
        self.expect_pc = None;
        if res == Ok(false) { let _ = self.pause(); }
        let _ = self.clear_breakpoint(addr);
        res
    }
    fn caps(&self) -> Caps { Caps { registers: true, step: true, breakpoints: true, watch: true } }
    fn set_watch(&mut self, start: u16, end: u16, kind: WatchKind) -> Result<u32, String> {
        if kind != WatchKind::Write { return Err(vc_i18n::t!("emu-mega65-monitor-nur-schreib-haltepunkte-wertaenderung").into()); }
        if end as usize - start as usize >= 256 { return Err(vc_i18n::t!("emu-bereich-hoechstens-256-bytes").into()); }
        if self.watches.len() >= 4 { return Err(vc_i18n::t!("emu-hoechstens-4-beobachtete-bereiche").into()); }
        let snap = self.read_mem(start, end as usize - start as usize + 1)?;
        let id = self.next_watch; self.next_watch += 1; self.watches.push(Watch { id, start, end, snap }); Ok(id)
    }
    fn clear_watch(&mut self, id: u32) -> Result<(), String> { self.watches.retain(|w| w.id != id); Ok(()) }
    fn last_hit(&mut self) -> Option<Hit> { self.hit.take() }
    fn state(&mut self) -> RunState {
        if self.paused { return RunState::Stopped; }
        if self.emulating { return self.watch_steps(); }
        if let Some(bp) = self.bp {          // Halt am Haltepunkt: der PC bleibt dort stehen
            // Die Hardware hält vor dem Befehl (PC = Haltepunkt) oder bei Sprüngen erst am Ziel (am Gerät 2026-12-07), Xemu nach dem Befehl
            let expect = self.expect_pc;
            if let Ok(r) = self.registers() {
                let hier = match expect { Some(e) => r.pc == e, None => self.am_haltepunkt(r.pc, bp) };
                if hier { std::thread::sleep(Duration::from_millis(15)); if self.registers().map_or(false, |r2| r2.pc == r.pc) { self.paused = true; self.hit = Some(Hit::Exec(bp)); return RunState::Stopped; } }
            }
        }
        RunState::Running
    }
    fn registers(&mut self) -> Result<Regs, String> { let t = self.send("r", Duration::from_secs(3))?; Mega65::parse_regs(&t).ok_or_else(|| vc_i18n::t!("emu-register-nicht-lesbar-roh", raw = format!("{t:?}"))) }
    fn read_mem(&mut self, addr: u16, len: usize) -> Result<Vec<u8>, String> {
        let mut out = Vec::with_capacity(len); let mut a = addr as usize;
        while out.len() < len && a <= 0xFFFF {
            let got = self.dump(0x777_0000 + a as u32)?;
            let take = got.len().min(len - out.len()).min(0x10000 - a); out.extend_from_slice(&got[..take]); a += got.len();
        }
        Ok(out)
    }
    /// Schreibt in die Sicht der CPU: Xemu nimmt lange Zeilen an (Eingabepuffer 4 KB, ein Befehl je Bild, rund 40 ms), die echte Hardware
    /// hat eine kurze Eingabezeile (siehe `HW_BLOCK`)
    fn write_mem(&mut self, addr: u16, data: &[u8]) -> Result<(), String> { self.write_lines(0x777_0000 + addr as u32, data) }
    fn step(&mut self) -> Result<(), String> { if !self.paused { return Err("zuerst anhalten".into()); } self.send(self.step_cmd(), Duration::from_secs(8)).map(|_| ()) }
    fn cont(&mut self) -> Result<(), String> {
        // Hardware: steht der PC auf dem Haltepunkt, erst den Befehl ausführen, damit sie nicht sofort wieder dort hält
        if self.paused && self.pending.is_none() && self.watches.is_empty() && !self.io.is_emulator() {
            if let Some(bp) = self.bp { if self.registers()?.pc == bp { self.step()?; } }
        }
        let (mut hidden, mut run) = (None, false);
        match self.pending.take() {
            Some(Start::Run) => {
                run = true;
                // bei angehaltener Maschine: erst die Zeichen, dann ihre Zahl
                self.write_lines(KEYD, RUN_TASTEN)?;
                self.write_lines(NDX, &[RUN_TASTEN.len() as u8])?;
            }
            Some(Start::Go(a)) => { self.send(&format!("g {a:x}"), Duration::from_secs(3))?; }
            Some(Start::Hidden(a)) => hidden = Some(a),
            None => {}
        }
        if self.watches.is_empty() { self.send("t0", Duration::from_secs(3))?; } else { self.emulating = true; self.hit = None; }     // Beobachtung: Maschine bleibt im Einzelschritt
        self.paused = false;
        // Hardware: läuft noch ein Programm, liest niemand `RUN`; sonst sähe die IDE nur „läuft“ und hielte nie
        if run && self.watches.is_empty() && !self.io.is_emulator() && self.run_liegt_noch() { return Err(vc_i18n::t!("emu-m65-run-nicht-gelesen")); }
        match hidden { Some(a) => Err(vc_i18n::t!("emu-m65-start-verdeckt", addr = format!("{a:04X}"))), None => Ok(()) }
    }
    fn can_pause(&self) -> bool { true }
    fn pause(&mut self) -> Result<(), String> { self.emulating = false; self.send("t1", Duration::from_secs(3))?; self.paused = true; Ok(()) }
    fn set_breakpoint(&mut self, addr: u16) -> Result<(), String> { self.send(&format!("b {addr:x}"), Duration::from_secs(3))?; self.bp = Some(addr); self.bp_ziel = None; Ok(()) }
    fn clear_breakpoint(&mut self, addr: u16) -> Result<(), String> { if self.bp == Some(addr) { self.send("b ffff", Duration::from_secs(3))?; self.bp = None; } Ok(()) }
    fn breakpoints(&self) -> Vec<u16> { self.bp.into_iter().collect() }
    fn stop(&mut self) {
        if self.log { protokoll(format!("== Beenden: angehalten={}, Haltepunkt={:?}", self.paused, self.bp)); }
        if self.child.is_none() {
            // Hardware: weder angehalten noch mit gesetztem Haltepunkt zurücklassen (er hielte das Gerät später an, und niemand setzte fort); wer nur liest, sendet nichts
            let bp = self.bp.take();
            if bp.is_some() { let _ = self.send("b ffff", Duration::from_secs(1)); }
            if bp.is_some() || self.paused || self.emulating { let _ = self.send("t0", Duration::from_secs(1)); self.paused = false; self.emulating = false; }
        }
        if let Some(mut c) = self.child.take() { let _ = c.kill(); let _ = c.wait(); }
    }
}
impl Drop for Mega65 { fn drop(&mut self) { self.stop(); } }

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    /// Attrappe der Hardware: beantwortet jede mit CR beendete Zeile mit der nächsten hinterlegten Antwort, in kleinen Stücken
    struct Attrappe { sent: Arc<Mutex<Vec<u8>>>, replies: VecDeque<Vec<u8>>, rx: VecDeque<u8> }
    impl Read for Attrappe {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> { let n = b.len().min(self.rx.len()).min(7); for x in &mut b[..n] { *x = self.rx.pop_front().unwrap(); } Ok(n) }
    }
    impl Write for Attrappe {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.sent.lock().unwrap().extend_from_slice(b);
            if let Some(r) = self.replies.pop_front() { self.rx.extend(r); }
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
    }
    impl Port for Attrappe {}

    fn attrappe(replies: Vec<Vec<u8>>) -> (Box<dyn Port>, Arc<Mutex<Vec<u8>>>) {
        let sent = Arc::new(Mutex::new(vec![]));
        (Box::new(Attrappe { sent: sent.clone(), replies: replies.into(), rx: VecDeque::new() }), sent)
    }
    fn text(s: &Arc<Mutex<Vec<u8>>>) -> String { String::from_utf8_lossy(&s.lock().unwrap()).into_owned() }

    // Antworten wie am Gerät mitgeschnitten (R6, Core 0.97.2, 2026-11-29): Echo, CRLF, Ergebnis, Leerzeile, Prompt „.“ ohne Zeilenende
    const KOPF: &str = "PC   A  X  Y  Z  B  SP   MAPH MAPL LAST-OP In     P  P-FLAGS   RGP uS IO ws h RECA8LHC\r\n";
    fn regs(cmd: &str, werte: &str, dis: &str) -> Vec<u8> { format!("{cmd}\r\n\r\n{KOPF}{werte}\r\n{dis}\r\n\r\n.").into_bytes() }
    fn r_ohne_last_op() -> Vec<u8> { regs("r", "E1C5 FF 0D E8 00 00 01EE B300 E300         00     A1 N.E....C ...P 1A -  00 - ..c..l.c", ",0777E1C5  CA        DEX   ") }
    fn r_mit_last_op() -> Vec<u8> { regs("r", "E1BE FF FF 00 00 00 01EE B300 E300 DFF724  00     A0 N.E..... ...P 17 -  00 - ..c..l.c", ",0777E1BE  A2 0F     LDX   #$0F") }
    fn leer(cmd: &str) -> Vec<u8> { format!("{cmd}\r\n\r\n.").into_bytes() }

    #[test]
    fn registerzeile_mit_und_ohne_last_op() {
        for (antwort, pc, a, p) in [(r_ohne_last_op(), 0xE1C5, 0xFF, 0xA1), (r_mit_last_op(), 0xE1BE, 0xFF, 0xA0)] {
            let r = Mega65::parse_regs(&String::from_utf8(antwort).unwrap()).unwrap();
            assert_eq!((r.pc, r.a, r.sp, r.flags), (pc, a, 0x01EE_u16 as _, p));
        }
    }

    #[test]
    fn nur_lesen_sendet_nur_r_und_nichts_beim_schliessen() {
        let (port, sent) = attrappe(vec![r_ohne_last_op()]);
        drop(Mega65::over_serial(port, "COM5").unwrap());
        assert_eq!(text(&sent), "r\r");
    }

    #[test]
    fn speicher_lesen_aus_der_m_antwort() {
        let mut m256 = String::from("M 7770801\r\n");
        for i in 0..16 { m256 += &format!(":{:08X}:{}\r\n", 0x7770801 + 16 * i, if i == 0 { "A0A0A0A0A0A0A0A0A0A0A0A0A0A0A0A0".into() } else { format!("{i:02X}").repeat(16) }); }
        m256 += "\r\n.";
        let (port, _) = attrappe(vec![r_ohne_last_op(), m256.into_bytes()]);
        let mut m = Mega65::over_serial(port, "COM5").unwrap();
        let d = m.read_mem(0x0801, 20).unwrap();
        assert_eq!(&d[..18], &[[0xA0; 16].as_slice(), &[1, 1]].concat()[..]);
        m.detach();
    }

    #[test]
    fn schreiben_passt_in_die_eingabezeile() {
        let mut antworten = vec![r_ohne_last_op()];
        antworten.extend((0..3).map(|_| leer("s")));
        let (port, sent) = attrappe(antworten);
        let mut m = Mega65::over_serial(port, "COM5").unwrap();
        m.write_mem(0x2001, &[0xAB; 40]).unwrap();
        let t = text(&sent);
        let zeilen: Vec<&str> = t.split_terminator('\r').skip(1).collect();
        assert_eq!(zeilen.len(), 3);
        assert!(zeilen.iter().all(|z| z.len() < 64), "{zeilen:?}");
        assert!(zeilen[1].starts_with("s 7772011 ab"));
        m.detach();
    }

    #[test]
    fn angehalten_wird_beim_schliessen_fortgesetzt_und_leerzeile_ist_ein_schritt() {
        let (port, sent) = attrappe(vec![r_ohne_last_op(), leer("t1"), r_mit_last_op(), leer("t0")]);
        let mut m = Mega65::over_serial(port, "COM5").unwrap();
        m.pause().unwrap(); m.step().unwrap(); drop(m);
        assert_eq!(text(&sent), "r\rt1\r\rt0\r");
    }

    /// Registerzeile vom Gerät bei `READY.`: `MAPL=E300` legt `$2000`-`$7FFF` der CPU auf das ROM ab `$32000`
    fn r_basic() -> Vec<u8> { regs("r", "E1C6 FF 0A 00 14 00 01EE B300 E300 F005    00     A1 N.E....C ...P 18 -  00 - ..c..l.c", ",0777E1C6  10 F8     BPL   $E1C0") }

    fn geladen(prg: &[u8], entry: u16, antworten: usize, regs_noetig: bool) -> (Mega65, Arc<Mutex<Vec<u8>>>) {
        geladen_dann(prg, entry, antworten, regs_noetig, vec![])
    }

    /// wie [`geladen`], mit weiteren Antworten für alles nach dem Laden
    fn geladen_dann(prg: &[u8], entry: u16, antworten: usize, regs_noetig: bool, danach: Vec<Vec<u8>>) -> (Mega65, Arc<Mutex<Vec<u8>>>) {
        let mut a = vec![r_basic(), leer("t1")];
        if regs_noetig { a.push(r_basic()); }
        a.extend((0..antworten).map(|_| leer("s")));
        a.extend(danach);
        let (port, sent) = attrappe(a);
        let mut m = Mega65::over_serial(port, "COM5").unwrap();
        m.load_prg(prg, entry).unwrap();
        (m, sent)
    }

    #[test]
    fn belegung_aus_mapl_und_maph() {
        for (a, v) in [(0x0801, false), (0x1800, false), (0x2001, true), (0x7FFF, true), (0x8000, true), (0xA000, true), (0xC000, false), (0xE000, true)] {
            assert_eq!(is_mapped(a, 0xE300, 0xB300), v, "${a:04X}");
        }
    }

    #[test]
    fn programm_ab_2001_physisch_laden_und_mit_run_starten() {
        let (mut m, sent) = geladen_dann(&[0x01, 0x20, 0xAA, 0xBB, 0xCC], 0x200D, 5, false, vec![anzahl(0)]);
        m.cont().unwrap(); m.detach();
        assert_eq!(text(&sent), "r\rt1\rs 0002001 aa bb cc\rs 0000082 04 20\rs 00002b0 52 55 4e 3a 0d\rs 00000d0 05\rt0\rM 00000d0\r");
    }

    /// Antwort auf `M 00000d0`: erstes Byte ist die Anzahl der Zeichen im Tastaturpuffer
    fn anzahl(n: u8) -> Vec<u8> { format!("M 00000d0\r\n:000000D0:{n:02X}000000000000000000000000000000\r\n\r\n.").into_bytes() }

    #[test]
    fn ungelesenes_run_wird_gemeldet() {
        let (mut m, sent) = geladen_dann(&[0x01, 0x20, 0xAA], 0x200D, 5, false, (0..40).map(|_| anzahl(5)).collect());
        let e = m.cont().unwrap_err();
        m.detach();
        assert_eq!(e, vc_i18n::t!("emu-m65-run-nicht-gelesen"));
        // nur gelesen: nach `t0` folgt nichts als `M`
        let nach = text(&sent).split_once("t0\r").unwrap().1.to_string();
        assert!(!nach.is_empty() && nach.split_terminator('\r').all(|z| z == "M 00000d0"), "{nach:?}");
    }

    #[test]
    fn spaet_gelesenes_run_gilt_als_gestartet() {
        let (mut m, _) = geladen_dann(&[0x01, 0x20, 0xAA], 0x200D, 5, false, vec![anzahl(5), anzahl(2)]);
        m.cont().unwrap(); m.detach();
    }

    #[test]
    fn nur_laden_setzt_fort_ohne_zu_starten() {
        let (m, sent) = geladen(&[0x01, 0x20, 0xAA], 0x200D, 3, false);
        m.detach();
        assert_eq!(text(&sent), "r\rt1\rs 0002001 aa\rs 0000082 02 20\rt0\r");
    }

    #[test]
    fn freie_ladeadresse_setzt_den_pc() {
        let (mut m, sent) = geladen(&[0x00, 0x18, 0xA9, 0x02], 0x1800, 3, true);
        m.cont().unwrap(); m.detach();
        assert_eq!(text(&sent), "r\rt1\rr\rs 0001800 a9 02\rg 1800\rt0\r");
    }

    #[test]
    fn verdeckte_ladeadresse_meldet_statt_ins_rom_zu_springen() {
        let (mut m, sent) = geladen(&[0x00, 0x40, 0x60], 0x4000, 2, true);
        assert!(m.cont().unwrap_err().contains("4000"));
        m.detach();
        assert_eq!(text(&sent), "r\rt1\rr\rs 0004000 60\rt0\r");
    }

    #[test]
    fn binaer_laden_sendet_befehl_und_rohdaten() {
        let (port, sent) = attrappe(vec![r_ohne_last_op(), b"l50000 3\r\n".to_vec(), b".".to_vec()]);
        let mut m = Mega65::over_serial(port, "COM5").unwrap();
        m.load_binary(0x50000, b"abc").unwrap();
        assert_eq!(text(&sent), "r\rl50000 3\rabc");
        m.detach();
    }

    #[test]
    fn stumm_und_unlesbar_geben_verschiedene_meldungen() {
        let (stumm, _) = attrappe(vec![]);
        let a = Mega65::over_serial(stumm, "COM5").err().unwrap();
        let (muell, _) = attrappe(vec![vec![0xF8, 0x00, 0x7E, 0x80, 0x1F, 0xFE]]);
        let b = Mega65::over_serial(muell, "COM5").err().unwrap();
        assert!(a.contains("COM5") && b.contains("COM5") && a != b, "{a} | {b}");
    }

    #[test]
    fn haltepunkt_bleibt_beim_schliessen_nicht_im_geraet() {
        let (port, sent) = attrappe(vec![r_ohne_last_op(), leer("b 1806"), leer("b ffff"), leer("t0")]);
        let mut m = Mega65::over_serial(port, "COM5").unwrap();
        m.set_breakpoint(0x1806).unwrap();      // Maschine läuft: nicht angehalten, aber mit Haltepunkt
        drop(m);
        assert_eq!(text(&sent), "r\rb 1806\rb ffff\rt0\r");
    }

    /// Kleines Gerätemodell für die Debug-Prüfschritte: Speicher, PC, Haltepunkt (hält wie am Gerät mitgeschnitten **vor** dem Befehl; `t0` auf dem Haltepunkt führt nur diesen Befehl aus und hält wieder)
    struct Geraet { sent: Arc<Mutex<Vec<u8>>>, rx: VecDeque<u8>, mem: Vec<u8>, pc: u16, bp: u16, angehalten: bool }
    impl Geraet {
        fn befehl_ausfuehren(&mut self) {
            let (pc, lo) = (self.pc, self.mem[self.pc as usize + 1] as u16);
            let adr = lo | (self.mem[pc as usize + 2] as u16) << 8;
            self.pc = match self.mem[pc as usize] { 0x78 => pc + 1, 0xA9 => pc + 2, 0x4C => adr, 0xEE => { self.mem[adr as usize] = self.mem[adr as usize].wrapping_add(1); pc + 3 } 0x8D => { if adr == 0x1900 { self.mem[adr as usize] = 0 } pc + 3 } _ => pc + 3 };
            // gemessen: ein `jmp` am Haltepunkt wird noch ausgeführt, sonst hält das Gerät davor
            let sprung = |a: u16| self.mem[a as usize] == 0x4C;
            if (self.pc == self.bp && !sprung(self.bp)) || (pc == self.bp && sprung(pc)) { self.angehalten = true; }
        }
    }
    impl Read for Geraet { fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> { let n = b.len().min(self.rx.len()); for x in &mut b[..n] { *x = self.rx.pop_front().unwrap(); } Ok(n) } }
    impl Write for Geraet {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.sent.lock().unwrap().extend_from_slice(b);
            let z = String::from_utf8_lossy(b).trim_end_matches('\r').to_string();
            let hex = |s: &str| u32::from_str_radix(s, 16).unwrap();
            let f: Vec<&str> = z.split_whitespace().collect();
            let antwort = match f.as_slice() {
                [] => { self.befehl_ausfuehren(); self.register("") }
                ["r"] => { if !self.angehalten { for _ in 0..7 { self.befehl_ausfuehren(); if self.angehalten { break; } } } self.register("r") }
                ["M", a] => { let a = hex(a) as usize & 0xFFFF; let mut t = format!("{z}\r\n"); for i in 0..16 { t += &format!(":{:08X}:", a + 16 * i); for k in 0..16 { t += &format!("{:02X}", self.mem[(a + 16 * i + k) & 0xFFFF]); } t += "\r\n"; } (t + "\r\n.").into_bytes() }
                ["s", a, werte @ ..] => { let a = hex(a) as usize & 0xFFFF; for (i, w) in werte.iter().enumerate() { self.mem[a + i] = hex(w) as u8; } leer(&z) }
                ["b", a] => { self.bp = hex(a) as u16; leer(&z) }
                ["g", a] => { self.pc = hex(a) as u16; leer(&z) }
                ["t1"] => { self.angehalten = true; leer(&z) }
                ["t0"] => { self.angehalten = false; if self.pc == self.bp { self.befehl_ausfuehren(); self.angehalten = true; } leer(&z) }
                _ => panic!("unbekannte Zeile {z:?}"),
            };
            self.rx.extend(antwort); Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
    }
    impl Geraet { fn register(&self, cmd: &str) -> Vec<u8> { regs(cmd, &format!("{:04X} 00 00 00 00 00 01EE B300 E300 F005    00     24 ..E..I.. ...P 18 -  00 - ..c..l.c", self.pc), ",07770000  EA        NOP") } }
    impl Port for Geraet {}
    fn geraet() -> (Mega65, Arc<Mutex<Vec<u8>>>) {
        let sent = Arc::new(Mutex::new(vec![]));
        let g = Geraet { sent: sent.clone(), rx: VecDeque::new(), mem: vec![0; 0x10003], pc: 0xE1C3, bp: 0xFFFF, angehalten: false };
        (Mega65::over_serial(Box::new(g), "COM5").unwrap(), sent)
    }
    /// gesendete Zeilen ohne die Register-Abfragen
    fn zeilen(s: &Arc<Mutex<Vec<u8>>>) -> Vec<String> { text(s).split_terminator('\r').filter(|z| *z != "r").map(String::from).collect() }
    const LADEN: [&str; 3] = ["t1", "s 0001800 78 a9 00 8d 00 19 ee 00 19 ad 00 19 8d 20 d0 4c", "s 0001810 06 18"];

    #[test]
    fn pruefschritt_sicht_liest_nur_und_haelt_kurz_an() {
        let (mut m, sent) = geraet();
        crate::m65pruef::sicht(&mut m, 0x2001).unwrap(); m.detach();
        assert_eq!(text(&sent), "r\rr\rM 7772001\rM 0002001\rt1\rr\rM 7772001\rM 0002001\rt0\r");
    }

    #[test]
    fn pruefschritt_schreibsicht_stellt_wieder_her() {
        let (mut m, sent) = geraet();
        crate::m65pruef::schreibsicht(&mut m).unwrap(); m.detach();
        assert_eq!(zeilen(&sent), ["t1", "M 0001900", "s 7771900 5a", "M 7771900", "M 0001900", "s 0001900 00", "M 0001900", "t0"]);
    }

    #[test]
    fn pruefschritt_haltepunkt_weiter_und_einzelschritt() {
        let (mut m, sent) = geraet();
        crate::m65pruef::haltepunkt(&mut m).unwrap(); m.detach();
        let z = zeilen(&sent);
        assert_eq!(z[..3], LADEN);
        let rest: Vec<&str> = z[3..].iter().map(String::as_str).filter(|z| !z.starts_with("M ")).collect();
        assert_eq!(rest, ["b 1809", "g 1800", "t0", "", "t0", "", "", "", "b ffff", "t0"]);
    }

    #[test]
    fn pruefschritt_haltepunkt_auf_sprung() {
        let (mut m, sent) = geraet();
        let bericht = crate::m65pruef::sprung(&mut m).unwrap(); m.detach();
        assert!(bericht, "die Hardware hält erst am Sprungziel, der Adapter erkennt das");
        assert!(zeilen(&sent).contains(&"b 180f".to_string()));
        assert_eq!(zeilen(&sent).last().unwrap(), "t0");
    }

    #[test]
    fn pruefschritt_beobachtung() {
        let (mut m, sent) = geraet();
        crate::m65pruef::beobachtung(&mut m).unwrap(); m.detach();
        let z = zeilen(&sent);
        assert_eq!(z[..3], LADEN);
        assert_eq!(z[3..7], ["s 0001900 55", "M 7771900", "g 1800", ""]);
        assert!(!z.iter().any(|z| z.starts_with("b ")), "ohne Haltepunkt");
        assert_eq!(z.last().unwrap(), "t0");
    }

    #[test]
    fn pruefschritt_haltepunkt_im_programm_wie_die_ide() {
        let (mut m, sent) = geraet();
        crate::m65pruef::programm_haltepunkt(&mut m, &[0x00, 0x18, 0x78, 0xA9, 0x00, 0x4C, 0x01, 0x18], 0x1800, 0x1801).unwrap(); m.detach();
        let z = zeilen(&sent);
        assert_eq!(z[..4], ["t1", "s 0001800 78 a9 00 4c 01 18", "b 1801", "g 1800"]);
        assert_eq!(z[z.len() - 2..], ["b ffff", "t0"]);
    }

    #[test]
    fn open_roms_werden_erkannt() {
        let mut orig = vec![0u8; 0x20]; orig[0x16..0x1D].copy_from_slice(b"V920413");
        let mut frei = vec![0u8; 0x20]; frei[0x10..0x19].copy_from_slice(b"O21082420");
        assert!(!ist_open_roms(&orig) && ist_open_roms(&frei));
    }

    /// Xemu (Monitor als Socket): ein Programm ab `$2001` kommt in Bank 0 und startet mit `RUN`, nicht mit einem Sprung dorthin
    #[cfg(unix)]
    #[test]
    fn xemu_basic_programm_startet_mit_run() {
        use std::os::unix::net::UnixListener;
        let pfad = std::env::temp_dir().join(format!("vc_m65_run_{}.sock", std::process::id())); let _ = std::fs::remove_file(&pfad);
        let l = UnixListener::bind(&pfad).unwrap();
        let gelesen = Arc::new(Mutex::new(vec![])); let g = gelesen.clone();
        std::thread::spawn(move || {
            let (mut c, _) = l.accept().unwrap(); let mut b = [0u8; 4096]; let mut zeile = String::new();
            loop {
                let n = match c.read(&mut b) { Ok(0) | Err(_) => break, Ok(n) => n };
                zeile.push_str(&String::from_utf8_lossy(&b[..n]));
                while let Some(p) = zeile.find('\n') {
                    let z: String = zeile.drain(..=p).collect(); g.lock().unwrap().push(z.trim().to_string());
                    c.write_all(&leer(z.trim())).unwrap();
                }
            }
        });
        let mut m = Mega65::connect(&format!("unix:{}", pfad.display())).unwrap();
        m.load_prg(&[0x01, 0x20, 0x07, 0x20, 0x0A, 0x00, 0x99, 0x00, 0x00, 0x00], 0x2001).unwrap();
        m.cont().unwrap();
        let z = gelesen.lock().unwrap().clone();
        assert!(!z.iter().any(|z| z.starts_with("g ")), "{z:?}");
        assert!(z.iter().any(|z| z.starts_with("s 0002001 ")), "physisch in Bank 0: {z:?}");
        assert!(z.iter().any(|z| z == "s 0000082 09 20"), "Programmende: {z:?}");
        assert!(z.iter().any(|z| z == "s 00002b0 52 55 4e 3a 0d"), "Tastaturpuffer: {z:?}");
        assert!(z.iter().any(|z| z == "s 00000d0 05"), "{z:?}");
        assert_eq!(z.last().unwrap(), "t0");
        drop(m); let _ = std::fs::remove_file(&pfad);
    }

    #[test]
    fn halt_nach_dem_befehl_am_haltepunkt() {
        assert_eq!(pc_after(&[0x20, 0x34, 0x12]), Some(0x1234), "jsr: Ziel");
        assert_eq!(pc_after(&[0x4C, 0x00, 0x20]), Some(0x2000), "jmp * landet wieder auf der eigenen Adresse");
        assert_eq!(pc_after(&[0xA9, 0x01, 0x60]), None);
        assert_eq!(pc_after(&[0x20, 0x34]), None);
    }
}

#[cfg(all(test, unix))]
mod anlauf_tests {
    use super::*;
    #[test] fn schliessen_im_anlauf_ist_kein_fehler() {
        assert!(matches!(Mega65::launch_xemu_pruefend(Some("/usr/bin/true"), "rom", &[]), Err(XemuStart::Geschlossen(_))));
        assert!(matches!(Mega65::launch_xemu_pruefend(Some("/usr/bin/false"), "rom", &[]), Err(XemuStart::Fehler(_))));
    }
}
