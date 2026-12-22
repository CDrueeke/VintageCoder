// SPDX-License-Identifier: GPL-3.0-or-later
//! Debug-Sitzung (E6; aus `vc-gui` übernommen, dort bleibt die bisherige Oberfläche unverändert): Arbeits-Thread: startet den Emulator über `vc_ide::debug`, nimmt Befehle entgegen und veröffentlicht Zustandsabbilder.
use std::collections::HashMap;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use vc_ide::basicdbg::{BasicDebug, Stand};
use vc_ide::debug::{default_launcher, LaunchSpec, Session};

pub enum Cmd { Chips(Vec<(u16, u16)>), Bp(u16, bool), Cont, Pause, Step(&'static str), Mem(u16), AddPoint { kind: String, start: u16, end: u16, cond: Option<String>, ignore: u32 }, DelPoint(u32), Watches(Vec<String>), Frame, FrameMode { auto: bool, slow: bool, /** Zeitlupe: den Programmzähler (und das Disassembly dahinter) je Bild mitlesen */ pc: bool }, FrameSource(usize), /** CPU-Verlauf bei jedem Halt mitlesen: `Some(n)` = so viele Einträge (0 = nur der Taktzähler am Ende), `None` = aus */ Verlauf(Option<usize>), /** Verlauf jetzt noch einmal lesen */ VerlaufNeu, Text(String), SnapDetect(String), SnapSave { det: vc_ide::snapshot::Detected, opts: vc_ide::snapshot::Opts, root: std::path::PathBuf, data: std::path::PathBuf }, /** BASIC-Haltepunkt auf einer Zeilennummer setzen oder entfernen */ BasicBp(u32, bool), /** BASIC-Haltepunkt mit Bedingung und Ignorier-Zähler setzen (vorhandener Punkt der Zeile bekommt beides neu) */ BasicPunkt { nr: u32, bed: Option<vc_ide::basicdbg::Ausdruck>, ignorieren: u32 }, /** bis zum Anfang dieser BASIC-Zeile */ BasicBis(u32), /** Schritte zeilenweise statt anweisungsweise */ BasicZeilen(bool), Stop }

#[derive(Clone, Default)]
pub struct PointInfo { pub id: u32, pub kind: String, pub start: u16, pub end: u16, pub cond: Option<String>, pub ignore: u32, /** `None`: für diesen Adapter oder Punkt nicht belegt, die Oberfläche zeigt dann keine Zahl */ pub hits: Option<u32> }

#[derive(Clone, Default)]
pub struct DisLine { pub addr: u16, pub bytes: Vec<u8>, pub text: String, pub illegal: bool,
    /// Taktzyklen laut Befehlstabelle (0 = unbekannt); `extra`: kommt bei Seitenwechsel bzw. genommenem Sprung hinzu
    pub cycles: u8, pub extra: bool }

/// Was der Adapter laut `Backend::caps()` kann
#[derive(Clone, Copy, Default)]
pub struct CapsInfo { pub registers: bool, pub step: bool, pub breakpoints: bool, pub watch: bool }

/// Stichprobe der Zeitlupe: PC und die Befehle ab dort (so wenige, wie die Disassembly-Ansicht zeigt); `seq` zählt die Stichproben
#[derive(Clone, Default)]
pub struct ZeitPc { pub pc: u16, pub disasm: Vec<DisLine>, pub seq: u64 }
/// Länge des Disassembly-Fensters der Zeitlupe in Zeilen (wie beim Halt) und die dafür gelesenen Bytes (3 je Befehl und 3 Reserve)
pub const ZEIT_ZEILEN: usize = 18;
pub const ZEIT_BYTES: usize = ZEIT_ZEILEN * 3 + 3;

/// Disassembly mit Taktangaben aus gelesenen Bytes (Zeitlupe); Aufbau wie beim Halt
pub fn dis_zeilen(cpu: &vc_target::Cpu, bytes: &[u8], addr: u16, n: usize) -> Vec<DisLine> {
    vc_asm::disassemble(cpu, bytes, addr).into_iter().take(n).map(|l| {
        let mut d = DisLine { addr: l.addr, bytes: l.bytes, text: l.text, illegal: l.illegal, cycles: 0, extra: false };
        if let Some(o) = d.bytes.first().and_then(|b| cpu.by_opcode(*b)) { d.cycles = o.cycles; d.extra = o.page_cross || o.branch || o.taken > 0; }
        d
    }).collect()
}

#[derive(Clone, Default)]
pub struct Snap {
    /// Stack (ab SP+1 aufwärts bis $01FF, höchstens 16 Bytes), nur im angehaltenen Zustand
    pub stack: Vec<u8>,
    pub starting: bool, pub ended: bool, pub error: Option<String>, pub error_seq: u32, pub step_block: Option<String>, pub version: Option<(u8, u8)>, pub running: bool, pub backend: String,
    pub pc: u16, pub a: u8, pub x: u8, pub y: u8, pub sp: u8, pub flags: u8, pub extra: Vec<(String, i64)>, pub have_regs: bool,
    pub disasm: Vec<DisLine>, pub mem_addr: u16, pub mem: Vec<u8>, pub breakpoints: Vec<u16>, pub can_pause: bool, pub stopped_at: Option<u32>, pub cond_error: Option<String>,
    /// Bild des Emulators (nur Adapter mit `grab_frame`): neuestes Bild, laufende Nummer, letzter Fehler, Bildquellen (C128: VIC-II/VDC)
    pub frame: Option<Arc<vc_emu::streams::video::Frame>>, pub frame_seq: u64, pub frame_err: Option<String>, pub can_frame: bool, pub can_text: bool, pub frame_sources: Vec<String>,
    /// Zuordnung Strahl zu Bildpunkt des Rohbildes (nur VICE x64sc PAL, siehe `vc_emu::bildgeo`); sonst `None`: Bild ohne Strahlmarkierung
    pub frame_geo: Option<vc_emu::FrameGeometry>,
    /// Rasterzeilen-Haltepunkt: Zeilen je Bild, wenn der Adapter ihn kann (VICE ab 3.10, x64sc); sonst `None`
    pub raster_lines: Option<u32>,
    /// Zyklen je Zeile dazu (Grenze für „ab Zyklus“: 0 bis n − 1)
    pub raster_cycles: Option<u32>,
    /// Strahl (Rasterzeile, Zyklus) im Augenblick des Bildabrufs; nur wenn die Maschine dabei stand und `frame_geo` gilt
    pub frame_beam: Option<(u32, u32)>,
    /// Zustand des VIC-II zum Bild (nur C64): Grundlage für „Was liegt dort?“; nur wenn die Maschine beim Abruf stand
    pub frame_vic: Option<VicStand>,
    /// Angebundene Komponente und das Ergebnis der Versionssperre je Funktion ([`vc_emu::versionen`]), beim Start bestimmt
    pub komponente: Option<vc_emu::Komponente>, pub sperren: Vec<(&'static str, vc_emu::Verfuegbar)>,
    /// CPU-Verlauf (Rückblick, Takte) vom letzten Halt: nur Adapter, die ihn liefern (VICE ab 3.10); laufende Nummer, letzter Fehler
    pub verlauf: Option<Arc<vc_emu::CpuVerlauf>>, pub verlauf_seq: u64, pub verlauf_fehler: Option<String>,
    /// Zeitlupe (dev#158): Stichprobe des Programmzählers beim letzten Bildabruf der laufenden Maschine; `None`, wenn nicht gelesen wird (Halt, Schalter aus, kein Adapter-Können)
    pub zeit: Option<Arc<ZeitPc>>,
    /// Kann der Adapter beim Bildabruf den PC lesen (und ist die Sitzung keine BASIC-Sitzung)?
    pub can_zeit: bool,
    /// Roher Fehlertext zum angezeigten (nur fürs Protokoll)
    pub error_raw: Option<String>,
    pub notes: Vec<(bool, String)>, pub detected: Option<Result<vc_ide::snapshot::Detected, String>>, pub points: Vec<PointInfo>, pub watch: Vec<(String, Result<i64, String>)>,
    pub caps: CapsInfo,
    /// BASIC-Sicht (nur bei nativem BASIC auf dem C64 mit VICE)
    pub basic: Option<Arc<Stand>>,
    /// Speicher ist auch bei laufendem Programm lesbar (Ultimate); gelesen wird dann nur nach einem Befehl, nicht laufend
    pub live: bool,
    /// vorheriger Speicherabzug derselben Adresse (für die Änderungsmarkierung)
    pub mem_prev: Vec<u8>,
    /// gelesene Chip-Fenster: (Startadresse, Bytes); nur im angehaltenen Zustand
    pub chips: Vec<(u16, Vec<u8>)>,
}

/// Was der Start eines Emulators liefert
/// Was der BASIC-Debugger beim Start braucht
pub struct BasicStart { pub data: std::path::PathBuf, pub karte: vc_ide::basicdbg::Karte, pub prg: Vec<u8>, pub quellen: HashMap<String, Vec<String>>, /** Haltepunkte nach Zeilennummer */ pub bps: Vec<u32>, /** ROM prüfen (nur die Attrappe hat keines) */ pub pruefen: bool }

impl BasicStart {
    fn anlegen(self, sess: &mut Session) -> Result<BasicDebug, String> {
        let daten = vc_ide::basicdbg::Daten::laden(&self.data, "c64")?;
        let mut b = BasicDebug::neu(&mut *sess.backend, daten, self.karte, &self.prg, self.quellen, &self.data, self.pruefen)?;
        for nr in self.bps { if b.haltbar(nr) { b.haltepunkt(&mut *sess.backend, nr, true)?; } }
        sess.basic_orte = b.orte();
        Ok(b)
    }
}

struct Launched { backend: Box<dyn vc_emu::Backend>, cpu: vc_target::Cpu, target: String, symbols: HashMap<String, i64>, autorun: bool, halt_bp: Option<u16> }

/// Zustand des VIC-II, soweit „Was liegt dort?“ ihn braucht (C64, Zustand **von jetzt**; Raster-Splits und Sprite-Multiplexer zeigt er nicht)
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct VicStand {
    /// Register `$D000`–`$D02E`
    pub regs: Vec<u8>,
    /// `$DD00` (unten die Bank des VIC: Bits 0 und 1, invertiert)
    pub cia2: u8,
    /// Anfang der VIC-Bank und Adresse der Bildschirmzeichen darin
    pub bank: u16, pub screen: u16,
    /// Bildschirmzeichen (1024 Bytes ab `screen`, die letzten 8 sind die Sprite-Zeiger) und Farb-RAM (1000 Nibbles ab `$D800`)
    pub screen_ram: Vec<u8>, pub color_ram: Vec<u8>,
    /// Daten (63 Bytes) der eingeschalteten Sprites: (Nummer, Zeiger, Adresse der Daten, Bytes)
    pub sprites: Vec<(u8, u8, u16, Vec<u8>)>,
}

/// Liest den VIC-II-Zustand für „Was liegt dort?“. Nur bei stehender Maschine aufrufen. `None`, wenn etwas nicht lesbar ist.
pub fn vic_stand(b: &mut dyn vc_emu::Backend) -> Option<VicStand> {
    let regs = b.read_mem(0xD000, 0x2F).ok().filter(|r| r.len() == 0x2F)?;
    let cia2 = *b.read_mem(0xDD00, 1).ok()?.first()?;
    let bank = (!cia2 & 3) as u16 * 0x4000;
    let screen = bank + ((regs[0x18] >> 4) as u16 & 15) * 0x400;
    // Bildschirm und Sprite-Daten sieht der VIC im RAM (nicht die Sicht der CPU mit ROM und I/O)
    let screen_ram = b.read_space("ram", screen, 1024).ok().filter(|r| r.len() == 1024)?;
    let color_ram = b.read_mem(0xD800, 1000).ok().filter(|r| r.len() == 1000).map(|v| v.iter().map(|x| x & 15).collect())?;
    let mut sprites = vec![];
    for n in 0..8u8 {
        if regs[0x15] >> n & 1 == 0 { continue; }
        let ptr = screen_ram[0x3F8 + n as usize]; let addr = bank.wrapping_add(ptr as u16 * 64);
        if let Some(d) = b.read_space("ram", addr, 63).ok().filter(|d| d.len() == 63) { sprites.push((n, ptr, addr, d)); }
    }
    Some(VicStand { regs, cia2, bank, screen, screen_ram, color_ram, sprites })
}

/// Holt das Bild des Emulators und legt es im Zustandsabbild ab (Fehler als Text); der Adapter setzt eine laufende Maschine selbst fort.
/// Steht die Maschine (`steht`), gehören Strahlposition und (beim C64) VIC-II-Zustand zum Bild; bei laufender Maschine wird nichts davon gelesen
/// (jeder Monitorbefehl hielte sie an, und der Adapter setzt sie nur beim Bildabruf selbst fort).
fn grab_and_publish(b: &mut dyn vc_emu::Backend, publish: &dyn Fn(&dyn Fn(&mut Snap)), steht: bool, c64: bool) { grab_and_publish_pc(b, publish, steht, c64, None) }

/// Wie [`grab_and_publish`]; mit `zeit` (CPU, Zahl der Disassembly-Zeilen) liest der Adapter bei **laufender** Maschine im selben Stillstand den PC und die Bytes ab dort (Zeitlupe, dev#158)
fn grab_and_publish_pc(b: &mut dyn vc_emu::Backend, publish: &dyn Fn(&dyn Fn(&mut Snap)), steht: bool, c64: bool, zeit: Option<&vc_target::Cpu>) {
    let (mut beam, mut vic) = (None, None);
    if steht {
        if let Ok(r) = b.registers() {
            let g = |n: &str| r.extra.iter().find(|(k, _)| k == n).map(|(_, v)| *v);
            beam = g("LIN").zip(g("CYC"));
        }
        if c64 { vic = vic_stand(b); }
    }
    let erg = match zeit.filter(|_| !steht && b.can_grab_pc()) {
        Some(cpu) => b.grab_frame_pc(ZEIT_BYTES).map(|(f, p)| (f, p.map(|p| ZeitPc { disasm: dis_zeilen(cpu, &p.mem, p.pc, ZEIT_ZEILEN), pc: p.pc, seq: 0 }))),
        None => b.grab_frame().map(|f| (f, None)),
    };
    match erg {
        Ok((f, z)) => { let f = Arc::new(f); publish(&|s| {
            s.frame = Some(f.clone()); s.frame_seq += 1; s.frame_err = None; s.frame_beam = beam.filter(|_| s.frame_geo.is_some()); s.frame_vic = vic.clone();
            if let Some(z) = &z { let seq = s.zeit.as_ref().map_or(0, |o| o.seq) + 1; s.zeit = Some(Arc::new(ZeitPc { seq, ..z.clone() })); }
        }); }
        Err(e) => publish(&|s| s.frame_err = Some(e.clone())),
    }
}

/// Fenster `start..start+len` ohne die Adressen aus `meiden`, als zusammenhängende Stücke
fn teilfenster(start: u16, len: u16, meiden: &[u16]) -> Vec<(u16, u16)> {
    let ende = (start as u32 + len as u32).min(0x10000);
    let (mut out, mut von) = (vec![], start as u32);
    for a in start as u32..=ende {
        if a == ende || meiden.contains(&(a as u16)) { if a > von { out.push((von as u16, (a - von) as u16)); } von = a + 1; }
    }
    out
}

/// Ist `t` ein einzelnes Zahlenwort (`$d020`, `0xd020`, `%1101`, `53280`)?
fn nackte_zahl(t: &str) -> bool {
    let t = t.trim();
    if let Some(h) = t.strip_prefix('$').or_else(|| t.strip_prefix("0x")).or_else(|| t.strip_prefix("0X")) { return !h.is_empty() && h.chars().all(|c| c.is_ascii_hexdigit()) }
    if let Some(b) = t.strip_prefix('%') { return !b.is_empty() && b.chars().all(|c| c == '0' || c == '1') }
    !t.is_empty() && t.chars().all(|c| c.is_ascii_digit())
}
/// Beobachten-Eingabe → Ausdruck für die Auswertung: **eine einzelne Zahl ist eine Adresse** und zeigt ihr Byte (`$d020` = `peek($d020)`);
/// alles andere ist ein Ausdruck (Register `a x y sp pc`, Symbole, `[$d020] + 1`, `peekw($fffe)`) und bleibt unverändert.
/// Reiner Hex ohne `$` (`d020`) wird **nicht** als Hex geraten: er wird als Symbol oder Register gesucht.
pub fn beobachten_ausdruck(eingabe: &str) -> String { let t = eingabe.trim(); if nackte_zahl(t) { format!("peek({t})") } else { t.to_string() } }
/// Verständlicher Fehlertext zur Beobachten-Eingabe mit Beispielen
pub fn beobachten_fehler(eingabe: &str, roh: &str) -> String {
    let t = eingabe.trim();
    // Kern der Meldung in der aktuellen Sprache (ohne den Namen davor)
    let kern = vc_i18n::t!("cond-unknown-symbol", name = "");
    if roh.contains(kern.trim_start_matches('\'').trim()) {
        let hex = t.len() >= 2 && t.chars().all(|c| c.is_ascii_hexdigit()) && t.chars().any(|c| c.is_ascii_alphabetic());
        let rat = if hex { format!(" {}", vc_i18n::t!("debug-meinst-du-t", t = &t)) } else { String::new() };
        return vc_i18n::t!("debug-t-ist-weder-register-noch-symbol", t = &t, rat = &rat);
    }
    let verboten = vc_i18n::t!("cond-char", ch = "");
    if roh.contains(verboten.rsplit('\'').next().unwrap_or("").trim()) || ["Anführungszeichen", "erwartet", "quotation", "expects"].iter().any(|k| roh.contains(k)) { return vc_i18n::t!("debug-t-ist-kein-gueltiger-ausdruck-roh", t = &t, roh = &roh) }
    roh.to_string()
}
/// Adresse aus einem Adressfeld (Speicher-Reiter, Haltepunkte): Hex mit oder ohne `$`/`0x` (`D020`, `$d020`, `0x0400`) oder ein Symbol der Datei aus dem Build.
/// Ein gleichnamiges Symbol hat Vorrang vor Hex ohne Vorzeichen (Label `add`); `$add` meint immer die Adresse.
/// Anders als im Beobachten-Feld ist hier **reiner Hex ausdrücklich erlaubt** (das Feld nimmt nur Adressen).
pub fn speicher_adresse(eingabe: &str, symbole: &HashMap<String, i64>) -> Result<u16, String> {
    let t = eingabe.trim();
    let symbol = || symbole.get(t).filter(|v| (0..0x10000).contains(*v)).map(|v| *v as u16);
    if let Some(a) = symbol() { return Ok(a) }
    let h = t.strip_prefix('$').or_else(|| t.strip_prefix("0x")).or_else(|| t.strip_prefix("0X")).unwrap_or(t);
    if let Ok(a) = u16::from_str_radix(h, 16) { return Ok(a) }
    Err(vc_i18n::t!("debug-t-ist-keine-adresse-beispiele-d020", t = &t))
}

/// Meint der Fehlertext einen Verbindungsabbruch zum Emulator (er wurde beendet oder ist abgestürzt)?
pub fn verbindung_verloren(e: &str) -> bool {
    let l = e.to_lowercase();
    ["broken pipe", "os error 32", "os error 104", "os error 54", "os error 57", "connection reset", "connection aborted", "connection refused", "not connected", "unexpected eof", "failed to fill whole buffer", "channel closed", "disconnected"].iter().any(|k| l.contains(k))
}
/// Verständliche Fassung eines Fehlertexts für die Anzeige; unbekannte Texte bleiben, rohe Systemmeldungen werden ersetzt
pub fn freundlich(e: &str) -> String {
    let l = e.to_lowercase();
    if verbindung_verloren(e) { vc_i18n::t!("debug-die-verbindung-zum-emulator-ist-verloren").into() }
    else if l.contains("zeitüberschreitung") || l.contains("timed out") || l.contains("os error 60") { vc_i18n::t!("debug-der-emulator-antwortet-nicht-zeitueberschreitung-versuche").into() }
    else if l.contains("os error") || l.contains("permission denied") || l.contains("no such file") { vc_i18n::t!("debug-der-emulator-meldet-einen-systemfehler-p1", p1 = e.split('(').next().unwrap_or("").trim()) }
    else { e.to_string() }
}

pub struct Debugger { tx: Sender<Cmd>, pub snap: Arc<Mutex<Snap>> }

impl Debugger {
    pub fn start(spec: LaunchSpec, cpu: vc_target::Cpu, symbols: HashMap<String, i64>, bps: Vec<u16>, basic: Option<BasicStart>) -> Debugger {
        let target = spec.target.clone();
        Self::start_with(Box::new(move || default_launcher()(&spec).map(|backend| Launched { backend, cpu, target, symbols, autorun: true, halt_bp: None })), bps, basic)
    }

    /// „Diesen Test debuggen“: Emulator mit vorbereiteter Falle, angehalten am Anfang der Falle (kein Selbstlauf); Haltepunkt am `jmp *` der Falle
    pub fn start_test(file: std::path::PathBuf, data: std::path::PathBuf, test: String) -> Debugger {
        Self::start_with(Box::new(move || {
            let p = vc_ide::tests::suite::prepare_debug(&file, &data, &test)?;
            Ok(Launched { backend: p.backend, cpu: p.cpu, target: p.target, symbols: p.symbols, autorun: false, halt_bp: Some(p.info.halt) })
        }), vec![], None)
    }

    /// Sitzung auf einem fertigen Emulator-Adapter (Prüfbrücke und Tests: Attrappe); `autorun`: das Programm läuft sofort los
    pub fn start_backend(backend: Box<dyn vc_emu::Backend>, cpu: vc_target::Cpu, target: String, symbols: HashMap<String, i64>, bps: Vec<u16>, autorun: bool, basic: Option<BasicStart>) -> Debugger {
        Self::start_with(Box::new(move || Ok(Launched { backend, cpu, target, symbols, autorun, halt_bp: None })), bps, basic)
    }

    fn start_with(make: Box<dyn FnOnce() -> Result<Launched, String> + Send>, bps: Vec<u16>, basic_start: Option<BasicStart>) -> Debugger {
        let (tx, rx) = channel::<Cmd>(); let snap = Arc::new(Mutex::new(Snap { starting: true, mem_addr: 0x0400, ..Default::default() })); let s2 = snap.clone();
        std::thread::spawn(move || {
            let publish = |f: &dyn Fn(&mut Snap)| { if let Ok(mut g) = s2.lock() { f(&mut g); } };
            // Fehler eines Befehls: verständlicher Text für die Anzeige, roher Text nur für das Protokoll; Verbindungsabbruch beendet die Sitzung
            let verloren = std::cell::Cell::new(false);
            let meld = |e: &String| { if verbindung_verloren(e) { verloren.set(true) } let (f, r) = (freundlich(e), e.clone()); publish(&|s| { s.error = Some(f.clone()); s.error_raw = Some(r.clone()); s.error_seq += 1; }); };
            let Launched { backend, cpu, target, symbols, autorun, halt_bp } = match make() { Ok(l) => l, Err(e) => { publish(&|s| { s.starting = false; s.ended = true; s.error = Some(freundlich(&e)); s.error_raw = Some(e.clone()); }); return; } };
            let cpu_t = cpu.clone(); let target_name = target.clone();
            let mut sess = Session::new(backend, cpu, target, symbols);
            let caps = sess.backend.caps();
            let step_block = sess.backend.step_blocked(); let version = sess.backend.version();
            let (live, meiden) = (sess.backend.reads_while_running(), sess.backend.destructive_reads());
            publish(&|s| s.live = live);
            let (can_frame, can_text, sources) = (sess.backend.can_grab_frame(), sess.backend.can_type_text(), sess.backend.frame_sources());
            let frame_geo = if can_frame { sess.backend.frame_geometry() } else { None };
            let c64_bild = can_frame && target_name == "c64";
            publish(&|s| { s.can_frame = can_frame; s.can_text = can_text; s.frame_sources = sources.iter().map(|x| x.to_string()).collect(); s.frame_geo = frame_geo; });
            let (mut frame_on, mut slow, mut zeit_pc) = (false, false, false);
            let komponente = sess.backend.komponente();
            let raster_lines = if version.map_or(true, |v| v >= (3, 10)) || komponente != vc_emu::Komponente::Vice { sess.backend.raster_lines() } else { None };
            let raster_cycles = if raster_lines.is_some() { sess.backend.raster_cycles() } else { None };
            publish(&|s| { s.raster_lines = raster_lines; s.raster_cycles = raster_cycles; });
            publish(&|s| { s.komponente = Some(komponente); s.sperren = vc_emu::versionen::alle(komponente, version); });
            publish(&|s| { s.version = version; s.step_block = step_block.clone(); s.caps = CapsInfo { registers: caps.registers, step: caps.step, breakpoints: caps.breakpoints, watch: caps.watch }; });
            let mut chip_wins: Vec<(u16, u16)> = vec![];
            let (mut verlauf_n, mut verlauf_neu, mut verlauf_stand): (Option<usize>, bool, Option<[u16; 6]>) = (None, false, None);
            for a in bps { let _ = sess.set_breakpoint(a, true, None, 0); }
            if let Some(a) = halt_bp { let _ = sess.set_breakpoint(a, true, None, 0); }
            let mut basic = basic_start.and_then(|s| match s.anlegen(&mut sess) { Ok(b) => Some(b), Err(e) => { meld(&e); None } });
            // Zeitlupe mit PC (dev#158): nur mit Adapter, der es kann; im BASIC-Debugger ist der PC im Interpreter nutzlos
            let zeit_kann = can_frame && sess.backend.can_grab_pc() && basic.is_none();
            publish(&|s| s.can_zeit = zeit_kann);
            // ohne Autostart (Testfall) steht die Maschine: das Abbild gleich lesen
            if let Some(b) = &mut basic { if !autorun && sess.backend.state() == vc_emu::RunState::Stopped { if let Err(e) = b.lesen(&mut *sess.backend) { meld(&e); } } }
            if let Some(b) = &basic { publish(&|s| s.basic = Some(Arc::new(b.stand().clone()))); }
            if autorun { if let Err(e) = sess.cont() { meld(&e); } else if let Some(b) = &mut basic { b.losgelaufen(); } }   // der Emulator wartet nach dem Verbinden; das Programm läuft los (Testfall: angehalten an der Falle)
            publish(&|s| s.starting = false);
            let mut watches: Vec<String> = vec![];
            let mut mem_addr = 0x0400u16; let mut last: (bool, u16, u64) = (true, 0xFFFF, 0); let mut basic_treffer = 0u64; let mut dirty = true; let mut gemeldet: Option<String> = None;
            loop {
                let warte = match &basic { Some(b) if b.laeuft() && b.schritt_offen() => 1, Some(b) if b.laeuft() => 10, _ if slow => 20, _ => 100 };
                match rx.recv_timeout(Duration::from_millis(warte)) {
                    Ok(cmd) => { dirty = true; match cmd {
                        Cmd::Bp(a, on) => { let was_running = sess.backend.state() == vc_emu::RunState::Running; if let Err(e) = sess.set_breakpoint(a, on, None, 0) { meld(&e); } else if was_running { let _ = sess.cont(); } }
                        Cmd::Cont => { let r = match &mut basic { Some(b) if b.bereit() => { sess.freigeben(); b.weiter(&mut *sess.backend) } _ => sess.cont() }; if let Err(e) = r { meld(&e); } }
                        Cmd::Pause => { let r = sess.pause().and_then(|_| match &mut basic { Some(b) if b.bereit() => b.pause(&mut *sess.backend), _ => Ok(()) }); if let Err(e) = r { meld(&e); } }
                        Cmd::Step(k) => {
                            // im BASIC gilt ein Schritt einer Anweisung, im Maschinencode einem Befehl
                            let r = match &mut basic {
                                Some(b) if b.im_basic() => { sess.freigeben(); match k { "into" => b.hinein(&mut *sess.backend), "over" => b.ueber(&mut *sess.backend), _ => b.raus(&mut *sess.backend) } }
                                Some(b) => sess.step(k).and_then(|_| if b.bereit() { b.lesen(&mut *sess.backend) } else { Ok(()) }),
                                _ => sess.step(k),
                            };
                            if let Err(e) = r { meld(&e); }
                        }
                        Cmd::BasicBp(nr, on) => { if let Some(b) = &mut basic { if let Err(e) = b.haltepunkt(&mut *sess.backend, nr, on) { meld(&e); } else { publish(&|s| s.basic = Some(Arc::new(b.stand().clone()))); } } }
                        Cmd::BasicPunkt { nr, bed, ignorieren } => { if let Some(b) = &mut basic { if let Err(e) = b.punkt_setzen(&mut *sess.backend, nr, bed, ignorieren) { meld(&e); } else { publish(&|s| s.basic = Some(Arc::new(b.stand().clone()))); } } }
                        Cmd::BasicBis(nr) => { if let Some(b) = &mut basic { sess.freigeben(); if let Err(e) = b.bis_zeile(&mut *sess.backend, nr) { meld(&e); } } }
                        Cmd::BasicZeilen(an) => { if let Some(b) = &mut basic { b.zeilenschritt_setzen(an); publish(&|s| s.basic = Some(Arc::new(b.stand().clone()))); } }
                        Cmd::Mem(a) => mem_addr = a,
                        Cmd::Chips(w) => chip_wins = w,
                        Cmd::AddPoint { kind, start, end, cond, ignore } => {
                            let r = if kind == "raster" { sess.set_raster(start as u32, (end != u16::MAX).then_some(end as u32), cond.as_deref(), ignore).map(|_| ()) } else if kind == "exec" { sess.set_breakpoint(start, true, cond.as_deref(), ignore) } else { sess.set_watch(start, end, &kind, cond.as_deref(), ignore).map(|_| ()) };
                            if let Err(e) = r { meld(&e); }
                        }
                        Cmd::SnapDetect(system) => {
                            let r = vc_ide::snapshot::detect(&system, &mut vc_ide::snapshot::BackendMem(&mut *sess.backend));
                            publish(&|s| s.detected = Some(r.clone()));
                        }
                        Cmd::SnapSave { det, opts, root, data } => {
                            let r = (|| -> Result<Vec<String>, String> {
                                let profiles = vc_media::load_profiles(&data)?;
                                let items = vc_ide::snapshot::build_media(&det, &opts, &mut vc_ide::snapshot::BackendMem(&mut *sess.backend), &profiles)?;
                                let mut names = vec![];
                                for (rel, v) in items {
                                    let out = root.join(&rel); std::fs::create_dir_all(out.parent().unwrap()).map_err(|e| e.to_string())?;
                                    vc_core::atomar::schreiben(&out, vc_media::project::format_media(&v)).map_err(|e| e.to_string())?; names.push(rel);
                                }
                                Ok(names)
                            })();
                            publish(&|s| match &r { Ok(n) => for x in n { s.notes.push((true, vc_i18n::t!("debug-momentaufnahme-gespeichert-x", x = &x))) }, Err(e) => s.notes.push((false, vc_i18n::t!("debug-momentaufnahme-e", e = &e))) });
                        }
                        Cmd::DelPoint(id) => { if let Err(e) = sess.clear_point(id) { meld(&e); } }
                        Cmd::Watches(w) => watches = w,
                        Cmd::Frame => if can_frame { let steht = sess.backend.state() == vc_emu::RunState::Stopped; grab_and_publish(&mut *sess.backend, &publish, steht, c64_bild); },
                        Cmd::Verlauf(n) => { verlauf_n = n; verlauf_neu = true; }
                        Cmd::VerlaufNeu => verlauf_neu = true,
                        Cmd::FrameMode { auto, slow: sl, pc } => { frame_on = auto && can_frame; slow = sl && can_frame; zeit_pc = pc; }
                        Cmd::FrameSource(i) => { sess.backend.set_frame_source(i); if can_frame && (frame_on || slow) { let steht = sess.backend.state() == vc_emu::RunState::Stopped; grab_and_publish(&mut *sess.backend, &publish, steht, c64_bild); } }
                        Cmd::Text(t) => { if let Err(e) = sess.backend.type_text(&vc_emu::ascii_to_petscii(&t)) { meld(&e); } }
                        Cmd::Stop => break,
                    } }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
                // Halte des BASIC-Debuggers prüfen (er lässt nicht passende weiterlaufen), bevor das Abbild gelesen wird
                if let Some(b) = &mut basic {
                    let beendet = b.stand().beendet;
                    match b.bearbeiten(&mut *sess.backend, Duration::from_millis(30)) { Ok(true) => dirty = true, Ok(false) => {} Err(e) => meld(&e) }
                    let n: u64 = b.stand().punkte.iter().map(|p| u64::from(p.hits)).sum();   // auch beim Weiterlaufen wächst die Zahl
                    if dirty || beendet != b.stand().beendet || n != basic_treffer { basic_treffer = n; dirty = true; publish(&|s| s.basic = Some(Arc::new(b.stand().clone()))); }
                }
                let st = sess.state();
                if let Some(h) = sess.take_hinweis() { publish(&|s| s.notes.push((true, h.clone()))); }
                // ein Fehler beim Abfragen (z. B. Register nicht lesbar) wird angezeigt, jeder neue einmal, statt die Anzeige still stehen zu lassen
                match st["error"].as_str() { Some(e) => { let e = e.to_string(); if verbindung_verloren(&e) || gemeldet.as_ref() != Some(&e) { meld(&e); gemeldet = Some(e) } } None => gemeldet = None }
                if verloren.get() { publish(&|s| { s.running = false; }); break }
                // während der BASIC-Debugger Halte prüft, gilt das Programm als laufend
                let running = st["state"] == "running" || basic.as_ref().is_some_and(|b| b.laeuft());
                let pc = st["regs"]["pc"].as_u64().unwrap_or(0xFFFF) as u16;
                if slow && running { grab_and_publish_pc(&mut *sess.backend, &publish, false, c64_bild, (zeit_pc && zeit_kann).then_some(&cpu_t)); }         // Zeitlupen-Live: kurz anhalten, Bild holen, fortsetzen
                // ein Punkt, der weiterlaufen lässt (Ignorieren, Bedingung), ändert nur seine Trefferzahl: auch das veröffentlichen
                let treffer: u64 = sess.points_json().iter().filter_map(|p| p["hits"].as_u64()).sum();
                if !dirty && (running, pc, treffer) == last { continue; }
                last = (running, pc, treffer); dirty = false;
                let lesbar = !running || live;
                let (dis, mem) = if !lesbar { (None, None) } else {
                    (if running || !caps.registers { None } else { sess.disasm(pc, 18).ok() }.map(|v| v["lines"].as_array().map(|a| a.iter().map(|l| DisLine { addr: l["addr"].as_u64().unwrap_or(0) as u16, bytes: l["bytes"].as_array().map(|b| b.iter().map(|x| x.as_u64().unwrap_or(0) as u8).collect()).unwrap_or_default(), text: l["text"].as_str().unwrap_or("").into(), illegal: l["illegal"].as_bool().unwrap_or(false), cycles: 0, extra: false }).map(|mut d| { if let Some(o) = d.bytes.first().and_then(|b| cpu_t.by_opcode(*b)) { d.cycles = o.cycles; d.extra = o.page_cross || o.branch || o.taken > 0; } d }).collect::<Vec<_>>()).unwrap_or_default()),
                     // Hardware über das Netz: ein gescheiterter Lesezugriff wird gemeldet, nicht verschluckt
                     { let r = sess.backend.read_mem(mem_addr, 256); if let Err(e) = &r { if live || verbindung_verloren(e) { meld(e) } } r.ok() })
                };
                let chips: Vec<(u16, Vec<u8>)> = if !lesbar { vec![] } else { chip_wins.iter().flat_map(|(a, n)| teilfenster(*a, *n, meiden)).filter_map(|(a, n)| sess.backend.read_mem(a, n as usize).ok().map(|b| (a, b))).collect() };
                let regs = &st["regs"];
                let stack: Vec<u8> = if running || !regs.is_object() { vec![] } else { let sp = regs["sp"].as_u64().unwrap_or(0xFF) as usize; let n = (0xFF - sp).min(16); if n == 0 { vec![] } else { sess.backend.read_mem((0x100 + sp + 1) as u16, n).unwrap_or_default() } };
                let points: Vec<PointInfo> = sess.points_json().iter().map(|p| PointInfo { id: p["id"].as_u64().unwrap_or(0) as u32, kind: p["kind"].as_str().unwrap_or("").into(), start: p["start"].as_u64().unwrap_or(0) as u16, end: p["end"].as_u64().unwrap_or(0) as u16, cond: p["cond"].as_str().map(String::from), ignore: p["ignore"].as_u64().unwrap_or(0) as u32, hits: p["hits"].as_u64().filter(|_| p["belegt"] == true).map(|h| h as u32) }).collect();
                let wv: Vec<(String, Result<i64, String>)> = if !lesbar { vec![] } else { watches.iter().map(|w| (w.clone(), sess.eval(&beobachten_ausdruck(w)).map_err(|e| beobachten_fehler(w, &e)))).collect() };
                publish(&|s| {
                    s.points = points.clone(); if lesbar { s.watch = wv.clone(); }
                    if !(running && slow && zeit_pc && zeit_kann) { s.zeit = None; }
                    s.running = running; s.backend = st["backend"].as_str().unwrap_or("").into(); s.can_pause = st["canPause"].as_bool().unwrap_or(false);
                    s.breakpoints = st["breakpoints"].as_array().map(|a| a.iter().filter_map(|x| x.as_u64().map(|v| v as u16)).collect()).unwrap_or_default();
                    s.stopped_at = st["stoppedAt"].as_u64().map(|v| v as u32); s.cond_error = st["condError"].as_str().map(String::from);
                    if regs.is_object() { s.have_regs = true; s.pc = pc; s.a = regs["a"].as_u64().unwrap_or(0) as u8; s.x = regs["x"].as_u64().unwrap_or(0) as u8; s.y = regs["y"].as_u64().unwrap_or(0) as u8; s.sp = regs["sp"].as_u64().unwrap_or(0) as u8; s.flags = regs["flags"].as_u64().unwrap_or(0) as u8;
                        s.extra = regs["extra"].as_array().map(|a| a.iter().map(|e| (e["name"].as_str().unwrap_or("").to_string(), e["value"].as_i64().unwrap_or(0))).collect()).unwrap_or_default(); }
                    if let Some(d) = &dis { s.disasm = d.clone(); }
                    if let Some(m) = &mem { s.mem_prev = if s.mem_addr == mem_addr && s.mem.len() == m.len() { std::mem::take(&mut s.mem) } else { vec![] }; s.mem = m.clone(); s.mem_addr = mem_addr; }
                    if lesbar { s.chips = chips.clone(); s.stack = stack.clone(); }
                });
                // CPU-Verlauf (Rückblick, Takte): nur bei Halt, nur wenn die Oberfläche ihn will, und nur wenn sich der Zustand geändert hat oder er verlangt wurde
                if !running && caps.registers {
                    if let (Some(n), true) = (verlauf_n, regs.is_object()) {
                        let r = |k: &str| regs[k].as_u64().unwrap_or(0) as u16;
                        let stand = [pc, r("a"), r("x"), r("y"), r("sp"), r("flags")];
                        if verlauf_neu || verlauf_stand != Some(stand) {
                            verlauf_neu = false; verlauf_stand = Some(stand);
                            match sess.backend.cpu_history(n.max(1)) {
                                Ok(v) => { let v = Arc::new(v); publish(&|s| { s.verlauf = Some(v.clone()); s.verlauf_seq += 1; s.verlauf_fehler = None; }); }
                                Err(e) => publish(&|s| { s.verlauf = None; s.verlauf_seq += 1; s.verlauf_fehler = Some(freundlich(&e)); }),
                            }
                        }
                    }
                } else if running { verlauf_stand = None; }
                if !running && frame_on && !slow { grab_and_publish(&mut *sess.backend, &publish, true, c64_bild); }       // Bild beim Halt
            }
            sess.backend.stop();
            publish(&|s| { s.ended = true; s.running = false; });
        });
        Debugger { tx, snap }
    }
    pub fn send(&self, c: Cmd) { let _ = self.tx.send(c); }
    pub fn snapshot(&self) -> Snap { self.snap.lock().map(|s| s.clone()).unwrap_or_default() }
    /// Beenden und höchstens `frist` warten, bis der Arbeits-Thread [`vc_emu::Backend::stop`] ausgeführt hat
    pub fn beenden_und_warten(&self, frist: Duration) {
        self.send(Cmd::Stop);
        let t0 = std::time::Instant::now();
        while !self.snapshot().ended && t0.elapsed() < frist { std::thread::sleep(Duration::from_millis(20)); }
    }
}

/// Befehlsgeber für das Beenden beim Fensterschließen
impl Drop for Debugger { fn drop(&mut self) { let _ = self.tx.send(Cmd::Stop); } }

#[cfg(test)]
mod tests {
    use super::*;

    /// Adapter, dessen `stop` eine Weile braucht und sich merkt, dass er fertig ist
    struct Zaeh(Arc<std::sync::atomic::AtomicBool>);
    impl vc_emu::Backend for Zaeh {
        fn name(&self) -> &str { "Zaeh" }
        fn state(&mut self) -> vc_emu::RunState { vc_emu::RunState::Running }
        fn registers(&mut self) -> Result<vc_emu::Regs, String> { Ok(Default::default()) }
        fn read_mem(&mut self, _a: u16, len: usize) -> Result<Vec<u8>, String> { Ok(vec![0; len]) }
        fn write_mem(&mut self, _a: u16, _d: &[u8]) -> Result<(), String> { Ok(()) }
        fn step(&mut self) -> Result<(), String> { Ok(()) }
        fn cont(&mut self) -> Result<(), String> { Ok(()) }
        fn can_pause(&self) -> bool { true }
        fn pause(&mut self) -> Result<(), String> { Ok(()) }
        fn set_breakpoint(&mut self, _a: u16) -> Result<(), String> { Ok(()) }
        fn clear_breakpoint(&mut self, _a: u16) -> Result<(), String> { Ok(()) }
        fn breakpoints(&self) -> Vec<u16> { vec![] }
        fn stop(&mut self) { std::thread::sleep(Duration::from_millis(300)); self.0.store(true, std::sync::atomic::Ordering::SeqCst); }
    }

    /// dev#158: Zeitlupe mit PC-Stichprobe: laufende Maschine liefert je Bild PC und Disassembly (getrennt vom Halt), Schalter aus oder Halt löschen sie wieder
    #[test]
    fn zeitlupe_liefert_pc_stichproben_und_raeumt_sie_weg() {
        let cpu = vc_target::load_cpu(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data"), "6510").unwrap();
        let mut f = vc_emu::fake::Fake::new(); f.with_pc = true;
        let d = Debugger::start_backend(Box::new(f), cpu, "c64".into(), Default::default(), vec![], true, None);
        let warte = |ok: &dyn Fn(&Snap) -> bool| { let t0 = std::time::Instant::now(); while t0.elapsed() < Duration::from_secs(5) { if ok(&d.snapshot()) { return true; } std::thread::sleep(Duration::from_millis(20)); } false };
        assert!(warte(&|s| !s.starting && s.can_zeit), "der Fake kann PC-Stichproben");
        assert!(d.snapshot().zeit.is_none(), "ohne Zeitlupe keine Stichprobe");
        d.send(Cmd::FrameMode { auto: false, slow: true, pc: true });
        assert!(warte(&|s| s.zeit.as_ref().is_some_and(|z| z.seq >= 3)), "mehrere Stichproben");
        let z = d.snapshot().zeit.unwrap();
        assert!((0x1000..0x1020).contains(&z.pc));
        assert_eq!(z.disasm.len(), ZEIT_ZEILEN, "Fenster ab dem PC");
        assert_eq!((z.disasm[0].addr, z.disasm[0].text.as_str()), (z.pc, "nop"));
        d.send(Cmd::FrameMode { auto: false, slow: true, pc: false });
        assert!(warte(&|s| s.zeit.is_none()), "Schalter aus: keine Stichprobe mehr");
        d.send(Cmd::FrameMode { auto: false, slow: true, pc: true });
        assert!(warte(&|s| s.zeit.is_some()));
        d.send(Cmd::Pause);
        assert!(warte(&|s| !s.running && s.zeit.is_none()), "Halt: die Stichprobe ist weg, der Halt zeigt PC und Disassembly");
        d.beenden_und_warten(Duration::from_secs(5));
    }

    /// dev#158: Ein Adapter ohne PC-Stichprobe bekommt keine (kein `can_zeit`), und das Bild kommt trotzdem
    #[test]
    fn zeitlupe_ohne_adapterkoennen_bleibt_wie_bisher() {
        let cpu = vc_target::load_cpu(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data"), "6510").unwrap();
        let d = Debugger::start_backend(Box::new(vc_emu::fake::Fake::new()), cpu, "c64".into(), Default::default(), vec![], true, None);
        let warte = |ok: &dyn Fn(&Snap) -> bool| { let t0 = std::time::Instant::now(); while t0.elapsed() < Duration::from_secs(5) { if ok(&d.snapshot()) { return true; } std::thread::sleep(Duration::from_millis(20)); } false };
        assert!(warte(&|s| !s.starting && s.can_frame));
        d.send(Cmd::FrameMode { auto: false, slow: true, pc: true });
        assert!(warte(&|s| s.frame_seq >= 3), "das Bild der Zeitlupe kommt");
        let s = d.snapshot(); assert!(!s.can_zeit && s.zeit.is_none());
        d.beenden_und_warten(Duration::from_secs(5));
    }

    /// dev#132: Beim Ende der Anwendung ist `Backend::stop` ausgeführt, bevor sie weitermacht (danach läuft kein Thread mehr)
    #[test]
    fn beenden_wartet_auf_das_ende_des_adapters() {
        let beendet = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let cpu = vc_target::load_cpu(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data"), "6510").unwrap();
        let d = Debugger::start_backend(Box::new(Zaeh(beendet.clone())), cpu, "c64".into(), Default::default(), vec![], false, None);
        d.beenden_und_warten(Duration::from_secs(5));
        assert!(beendet.load(std::sync::atomic::Ordering::SeqCst));
    }

    /// Arbeits-Thread und BASIC-Debugger gegen ein echtes VICE (nur mit `VC_EMU_TESTS=1`, öffnet ein Fenster; `HOME`/`VC_CONFIG_DIR` auf Temp setzen):
    /// Haltepunkt nach Autostart, Schritt, Pause im Lauf und Weiter.
    #[test]
    fn basic_sitzung_im_arbeitsthread_gegen_vice() {
        if std::env::var("VC_EMU_TESTS").is_err() { return; }
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let dir = std::env::temp_dir().join(format!("vc-basicsitzung-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let q = "10 A=A+1\n20 GOSUB 100\n30 GOTO 10\n100 B=B+1\n110 RETURN\n";
        let dia = vc_basic::Dialect::load(&data, "cbm_v2").unwrap();
        let r = vc_basic::compile_plain_cbm(q, &dia, &vc_basic::PlainOptions::new("a.bas", 63999), 0x0801).unwrap();
        let prg = dir.join("a.prg");
        std::fs::write(&prg, &r.prg).unwrap();
        let karte = vc_ide::basicdbg::Karte::neu(&r.zeilen, &(1..=5).map(|n| vc_basic::SourceLine::new("a.bas", n)).collect::<Vec<_>>(), &[], "a.bas", std::path::Path::new(""), &r.names);
        let start = BasicStart { data: data.clone(), karte, prg: r.prg.clone(), quellen: Default::default(), bps: vec![100], pruefen: true };
        let t = vc_target::load_target(&data, "c64").unwrap();
        let spec = LaunchSpec { artifact: prg.to_string_lossy().into_owned(), target: "c64".into(), adapter: "emulator".into(), host: None, password: None, entry: None, extra_args: vec![] };
        let d = Debugger::start(spec, vc_target::load_cpu(&data, &t.cpu).unwrap(), Default::default(), vec![], Some(start));
        let warte = |was: &str, f: &dyn Fn(&Snap) -> bool| {
            let t = std::time::Instant::now();
            loop {
                let s = d.snapshot();
                if f(&s) { return s; }
                assert!(t.elapsed() < Duration::from_secs(60), "{was}: {:?} running {} error {:?}", s.basic, s.running, s.error);
                std::thread::sleep(Duration::from_millis(20));
            }
        };
        let halt = |s: &Snap, nr: u32| !s.running && s.basic.as_ref().is_some_and(|b| b.pos.as_ref().is_some_and(|p| p.nr == nr));
        let s = warte("Haltepunkt", &|s| halt(s, 100));
        assert_eq!(s.basic.unwrap().aufruf.len(), 1);
        d.send(Cmd::Step("into"));
        warte("Schritt", &|s| halt(s, 110));
        d.send(Cmd::Cont);
        let s = warte("zweiter Halt", &|s| halt(s, 100) && s.basic.as_ref().is_some_and(|b| b.variablen.iter().any(|v| v.name == "B" && v.wert == "1")));
        assert!(!s.running);
        d.send(Cmd::BasicBp(100, false));
        d.send(Cmd::Cont);
        warte("läuft", &|s| s.running);
        std::thread::sleep(Duration::from_millis(1500));
        assert!(d.snapshot().running, "ohne Haltepunkt läuft das Programm: {:?}", d.snapshot().basic);
        d.send(Cmd::Pause);
        let s = warte("Pause", &|s| !s.running && s.basic.as_ref().is_some_and(|b| b.pos.is_some()));
        eprintln!("Pause: {:?}", s.basic.and_then(|b| b.pos.clone()));
        d.send(Cmd::BasicBp(30, true));
        d.send(Cmd::Cont);
        warte("Haltepunkt im Lauf", &|s| halt(s, 30));
        drop(d);
        std::thread::sleep(Duration::from_millis(1500));
    }
    #[test] fn rohe_systemfehler_werden_verstaendlich_und_abbruch_wird_erkannt() {
        for roh in ["broken pipe (os error 32)", "Connection reset by peer (os error 104)", "failed to fill whole buffer", "Broken pipe"] {
            assert!(verbindung_verloren(roh), "{roh}");
            let f = freundlich(roh); assert!(f.contains("Verbindung zum Emulator ist verloren") && !f.contains("os error") && !f.to_lowercase().contains("pipe"), "{f}");
        }
        assert!(!verbindung_verloren("Zeitüberschreitung bei VICE-Befehl 0x01")); assert!(freundlich("Zeitüberschreitung bei VICE-Befehl 0x01").contains("antwortet nicht"));
        assert!(!freundlich("Zugriff verweigert (os error 13)").contains("os error"));
        assert_eq!(freundlich("Bedingung 'x': unbekannt"), "Bedingung 'x': unbekannt", "eigene deutsche Fehlertexte bleiben");
    }
    #[test] fn beobachten_und_speicherfeld_nehmen_alle_adressformen() {
        for (eingabe, erwartet) in [("$d020", "peek($d020)"), ("0xd020", "peek(0xd020)"), ("%1101", "peek(%1101)"), ("53280", "peek(53280)"), (" $D020 ", "peek($D020)"), ("a", "a"), ("sp", "sp"), ("start", "start"), ("[$d020] + 1", "[$d020] + 1"), ("$d020+1", "$d020+1"), ("peekw($fffe)", "peekw($fffe)"), ("d020", "d020")] { assert_eq!(beobachten_ausdruck(eingabe), erwartet, "{eingabe}") }
        // reiner Hex ohne $ wird nicht geraten: Symbol/Register-Suche, dann Hinweis „Meinst du $d020?“
        let f = beobachten_fehler("d020", "'d020' ist weder Register noch Symbol"); assert!(f.contains("Meinst du $d020?") && f.contains("Beispiele"), "{f}");
        let f = beobachten_fehler("zzz", "'zzz' ist weder Register noch Symbol"); assert!(!f.contains("Meinst du") && f.contains("Beispiele"), "{f}");
        assert!(beobachten_fehler("1 # 2", "Zeichen '#' nicht erlaubt").contains("kein gültiger Ausdruck"));
        // Speicherfeld: Hex ohne Präfix ausdrücklich erlaubt, Präfixe, Symbole, Fehler mit Beispielen
        let sym: HashMap<String, i64> = [("start".to_string(), 0x0801i64)].into();
        for (e, a) in [("D020", 0xD020u16), ("$d020", 0xD020), ("0x0400", 0x0400), ("0400", 0x0400), (" $0801 ", 0x0801), ("start", 0x0801)] { assert_eq!(speicher_adresse(e, &sym), Ok(a), "{e}") }
        let mut zwei = sym.clone(); zwei.insert("add".into(), 0x1000); assert_eq!(speicher_adresse("add", &zwei), Ok(0x1000)); assert_eq!(speicher_adresse("$add", &zwei), Ok(0x0ADD));
        let f = speicher_adresse("xyz", &sym).unwrap_err(); assert!(f.contains("keine Adresse") && f.contains("Beispiele"), "{f}"); assert!(speicher_adresse("10000", &sym).is_err(), "über 16 Bit");
    }

    /// Attrappe der Ultimate (REST): Speicher = niederes Adressbyte; jede Anfragezeile wird mitgeschrieben
    fn ultimate_attrappe() -> (String, Arc<Mutex<Vec<String>>>) {
        use std::io::{Read, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); let host = format!("127.0.0.1:{}", l.local_addr().unwrap().port());
        let log = Arc::new(Mutex::new(Vec::new())); let lg = log.clone();
        std::thread::spawn(move || for c in l.incoming() {
            let Ok(mut c) = c else { break }; let (mut buf, mut tmp) = (vec![], [0u8; 1024]);
            while !buf.windows(4).any(|w| w == b"\r\n\r\n") { match c.read(&mut tmp) { Ok(0) | Err(_) => break, Ok(n) => buf.extend_from_slice(&tmp[..n]) } }
            let zeile = String::from_utf8_lossy(&buf).lines().next().unwrap_or("").trim_end_matches(" HTTP/1.1").to_string();
            lg.lock().unwrap().push(zeile.clone());
            let body: Vec<u8> = match zeile.split_once("readmem?address=") {
                Some((_, q)) => { let (a, n) = q.split_once("&length=").unwrap(); let a = usize::from_str_radix(a, 16).unwrap(); (0..n.parse::<usize>().unwrap()).map(|i| (a + i) as u8).collect() }
                None => vec![],
            };
            let _ = c.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).as_bytes()); let _ = c.write_all(&body);
        });
        (host, log)
    }

    fn warte(d: &Debugger, bis: impl Fn(&Snap) -> bool) -> Snap {
        for _ in 0..500 { let s = d.snapshot(); if bis(&s) { return s } std::thread::sleep(Duration::from_millis(10)); }
        let s = d.snapshot(); panic!("Zustand nicht erreicht: running={} error={:?} watch={:?}", s.running, s.error, s.watch)
    }

    #[test] fn ultimate_zeigt_speicher_beobachtungen_und_chips_ohne_register() {
        let (host, log) = ultimate_attrappe();
        let u = vc_emu::Ultimate64::connect(&host, None).unwrap();
        let cpu = vc_target::load_cpu(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data")), "6510").unwrap();
        // Haltepunkt aus dem Editor: darf die Maschine nicht anhalten
        let d = Debugger::start_backend(Box::new(u), cpu, "c64".into(), Default::default(), vec![0x0810], true, None);
        d.send(Cmd::Watches(vec!["$d020".into(), "[$0400] + 1".into(), "a".into()]));
        d.send(Cmd::Chips(vec![(0xDC00, 16)]));
        let s = warte(&d, |s| !s.starting && s.watch.len() == 3 && !s.chips.is_empty() && s.mem.len() == 256);
        assert!(s.running && s.live && !s.caps.registers && !s.caps.breakpoints && s.can_pause);
        assert!(!s.have_regs && s.disasm.is_empty() && s.stack.is_empty() && s.points.is_empty());
        assert_eq!((s.mem_addr, s.mem[1]), (0x0400, 1));
        assert_eq!(s.watch[0].1, Ok(0x20)); assert_eq!(s.watch[1].1, Ok(1));
        assert!(s.watch[2].1.as_ref().unwrap_err().contains("Register"), "{:?}", s.watch[2].1);
        // CIA-Fenster ohne das Interruptregister $DC0D
        assert_eq!(s.chips.iter().map(|(a, b)| (*a, b.len())).collect::<Vec<_>>(), vec![(0xDC00, 13), (0xDC0E, 2)]);
        // Editor-Haltepunkt während der Sitzung: Meldung, aber kein Anhalten
        d.send(Cmd::Bp(0x0810, true));
        let s = warte(&d, |s| s.error_seq > 0);
        assert!(s.running);
        assert!(!log.lock().unwrap().iter().any(|z| z.contains("machine:pause")));
        d.send(Cmd::Mem(0xC000));
        let s = warte(&d, |s| s.mem_addr == 0xC000);
        assert!(s.running);
        d.send(Cmd::Pause);
        let s = warte(&d, |s| !s.running);
        assert!(s.disasm.is_empty() && !s.have_regs && s.mem.len() == 256);
    }

    /// Angehalten, aber die Register sind nicht lesbar: Die Sitzung meldet das, statt still bei „Wartet auf den Emulator“ zu bleiben
    #[test] fn fehler_beim_lesen_der_register_wird_gemeldet() {
        struct Stumm;
        impl vc_emu::Backend for Stumm {
            fn name(&self) -> &str { "Stumm" }
            fn caps(&self) -> vc_emu::Caps { vc_emu::Caps { registers: true, step: true, breakpoints: true, watch: false } }
            fn state(&mut self) -> vc_emu::RunState { vc_emu::RunState::Stopped }
            fn registers(&mut self) -> Result<vc_emu::Regs, String> { Err("keine Antwort auf r".into()) }
            fn read_mem(&mut self, _a: u16, len: usize) -> Result<Vec<u8>, String> { Ok(vec![0; len]) }
            fn write_mem(&mut self, _a: u16, _d: &[u8]) -> Result<(), String> { Ok(()) }
            fn cont(&mut self) -> Result<(), String> { Ok(()) }
            fn pause(&mut self) -> Result<(), String> { Ok(()) }
            fn can_pause(&self) -> bool { true }
            fn step(&mut self) -> Result<(), String> { Ok(()) }
            fn set_breakpoint(&mut self, _a: u16) -> Result<(), String> { Ok(()) }
            fn clear_breakpoint(&mut self, _a: u16) -> Result<(), String> { Ok(()) }
            fn breakpoints(&self) -> Vec<u16> { vec![] }
            fn stop(&mut self) {}
        }
        let cpu = vc_target::load_cpu(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data")), "45gs02").unwrap();
        let d = Debugger::start_backend(Box::new(Stumm), cpu, "mega65".into(), Default::default(), vec![], true, None);
        let s = warte(&d, |s| s.error_seq > 0);
        assert!(s.error.as_deref().unwrap().contains("keine Antwort"), "{:?}", s.error);
        std::thread::sleep(Duration::from_millis(400));
        assert_eq!(d.snapshot().error_seq, 1, "derselbe Fehler nur einmal");
    }

    #[test] fn fenster_ohne_zerstoerende_register() {
        assert_eq!(teilfenster(0xD000, 4, &[]), vec![(0xD000, 4)]);
        assert_eq!(teilfenster(0xD01D, 4, &[0xD01E, 0xD01F]), vec![(0xD01D, 1), (0xD020, 1)]);
        assert_eq!(teilfenster(0xDC0D, 1, &[0xDC0D]), vec![]);
        assert_eq!(teilfenster(0xFFFE, 8, &[]), vec![(0xFFFE, 2)]);
    }
}
