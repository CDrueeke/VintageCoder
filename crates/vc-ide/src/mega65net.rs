// SPDX-License-Identifier: GPL-3.0-or-later
//! Programme und Disketten über **Ethernet** auf einen echten MEGA65 bringen (`etherload`, `mega65_ftp`), Konzept
//! `Konzept-MEGA65-Netzwerk.md`, Stufen 1b und 2.
//!
//! **Teilweise geprüft:** Das Starten über Ethernet (eigene Umsetzung) lief an einem MEGA65; Disketten und die Fremdwerkzeuge sind nur
//! gegen Attrappen-Befehle (Skripte, die Argumente prüfen) getestet. Die Aufrufzeilen stehen in `data/mega65/tools.json` (eingebaut; ein Ersatz liegt als `mega65-tools.json` im
//! Konfigurationsordner) und sind aus Wiki und GitHub übernommen. Beim ersten Test am Gerät gegen `--help` der installierten Werkzeuge prüfen.
//!
//! Die Verbindung wird je Maschine als Standard (`Machine::link`) festgelegt und je Aktion (Starten, Kopieren, Debuggen) überschrieben.
//! USB (eigener Monitor, siehe `vc_emu::Mega65`) ist der Weg für Starten und der einzige für Debuggen; Dateien auf die SD-Karte kopiert nur Ethernet
//! (eine eigene USB-Übertragung ist zurückgestellt). Ohne eingetragene Fremdwerkzeuge läuft alles über die eigene Umsetzung
//! (`vc_emu::m65eth`, `vc_emu::m65sd`).
use crate::settings::{expand_home, Machine};
use serde::Deserialize;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Kennzeichnung für Oberfläche, Hilfe und Meldungen
/// Hinweis hinter den Meldungen der Ethernet-Anbindung, die noch nicht an einem echten MEGA65 geprüft ist
pub fn unchecked() -> String { vc_i18n::t!("mega65net-ungeprueft-noch-nicht-an-einem-mega65-getestet") }

/// Verbindung zum Gerät
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link { Usb, Eth }

/// Was mit dem Gerät geschehen soll
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action { Start, Copy, Debug }

impl Link {
    pub fn parse(s: &str) -> Option<Link> { match s.trim() { "usb" => Some(Link::Usb), "eth" => Some(Link::Eth), _ => None } }
    pub fn id(self) -> &'static str { match self { Link::Usb => "usb", Link::Eth => "eth" } }
    pub fn label(self) -> String { match self { Link::Usb => "USB".to_string(), Link::Eth => vc_i18n::t!("mega65net-ethernet") } }
}

impl Machine {
    /// Verbindung `auto`: Die IDE wählt je Aktion den besten Weg aus dem, was eingerichtet ist (USB: serielle Schnittstelle, Ethernet: Schalter)
    pub fn link_auto(&self) -> bool { self.link.trim() == "auto" }
    /// Ist eine serielle Schnittstelle (USB) eingetragen?
    pub fn usb_eingerichtet(&self) -> bool { !self.device.trim().is_empty() }
    /// Standardverbindung einer MEGA65 (leer oder unbekannt = USB; `auto`: Ethernet, wenn eingerichtet, sonst USB)
    pub fn link_default(&self) -> Link {
        if self.link_auto() { return if self.eth_on { Link::Eth } else { Link::Usb }; }
        Link::parse(&self.link).unwrap_or(Link::Usb)
    }
    /// Verbindung für eine Aktion: eigene Wahl, sonst die Standardverbindung. Beste Wahl bei `auto`: Starten und Disketten über Ethernet (wenn
    /// eingerichtet), Debuggen über USB (wenn eingetragen). Debuggen geht nur über USB: auch sonst nimmt es ein eingetragenes USB-Gerät.
    pub fn link_for(&self, a: Action) -> Link {
        let own = match a { Action::Start => &self.link_start, Action::Copy => &self.link_copy, Action::Debug => &self.link_debug };
        Link::parse(own).unwrap_or_else(|| {
            if a == Action::Debug && (self.usb_eingerichtet() || self.link_auto() && !self.eth_on) { Link::Usb } else { self.link_default() }
        })
    }
    /// Die Wege, die diese Maschine nutzen kann (für Anzeige und „Verbindung testen“)
    pub fn wege(&self) -> Vec<Link> {
        if !self.link_auto() { return vec![self.link_default()]; }
        let mut v = vec![];
        if self.usb_eingerichtet() || !self.eth_on { v.push(Link::Usb); }
        if self.eth_on { v.push(Link::Eth); }
        v
    }
}

/// Warum F6 auf einem echten MEGA65 nicht starten kann
#[derive(Debug, PartialEq)]
pub enum DebugSperre { /** Die Maschine steht auf Ethernet und hat keine serielle Schnittstelle */ NurUsb, /** USB gewählt, Angabe fehlt */ Angaben(String) }

/// Schnittstelle für F6 auf einem echten MEGA65. Fehlt sie, ist das ein Fehler; es wird nie still ein anderes Ziel (Xemu) genommen.
pub fn debug_schnittstelle(m: &Machine) -> Result<String, DebugSperre> {
    if m.link_for(Action::Debug) == Link::Eth { return Err(DebugSperre::NurUsb); }
    crate::settings::mega65_spec(m).map_err(DebugSperre::Angaben)
}

#[derive(Clone, Debug, Deserialize)]
pub struct Etherload { pub exe: String, pub iface_args: Vec<String>, pub run: Vec<String>, pub load: Vec<String>, pub mount: Vec<String>, pub mount_run: Vec<String>, pub timeout_s: u64 }
#[derive(Clone, Debug, Deserialize)]
pub struct Ftp { pub exe: String, pub iface_args: Vec<String>, pub base: Vec<String>, pub mkdir: String, pub put: Vec<String>, pub put_root: Vec<String>, pub dir: Vec<String>, pub timeout_s: u64, pub test_timeout_s: u64 }
#[derive(Clone, Debug, Deserialize)]
pub struct Hints { pub nicht_erreichbar: String, pub schnittstelle: String }

/// Aufrufzeilen der Fremdwerkzeuge (Datendatei `data/mega65/tools.json`)
#[derive(Clone, Debug, Deserialize)]
pub struct Tools { pub etherload: Etherload, pub mega65_ftp: Ftp, pub hinweise: Hints }

const BUILTIN: &str = include_str!("../../../data/mega65/tools.json");

impl Tools {
    pub fn builtin() -> Tools {
        let mut v: serde_json::Value = serde_json::from_str(BUILTIN).expect("data/mega65/tools.json");
        vc_i18n::localize_json(&mut v, "mega65/tools.json");
        serde_json::from_value(v).expect("data/mega65/tools.json")
    }
    /// Ersatzdatei `mega65-tools.json` im Konfigurationsordner, sonst die eingebauten Vorlagen
    pub fn load() -> Tools {
        vc_core::userdirs::config_dir().map(|d| d.join("mega65-tools.json")).and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(Tools::builtin)
    }
}

/// Vorlage ausfüllen: `{iface_args}` wird durch die Schnittstellenargumente ersetzt (oder entfällt), `{name}` usw. durch `vars`
pub fn expand(tpl: &[String], vars: &[(&str, &str)], iface_args: &[String]) -> Vec<String> {
    let mut out = vec![];
    for t in tpl {
        if t == "{iface_args}" { out.extend(iface_args.iter().cloned()); continue; }
        out.push(fill(t, vars));
    }
    out
}

fn fill(t: &str, vars: &[(&str, &str)]) -> String {
    let mut s = t.to_string();
    for (k, v) in vars { s = s.replace(&format!("{{{k}}}"), v); }
    s
}

fn iface_args(tpl: &[String], m: &Machine) -> Vec<String> {
    let i = m.eth_iface.trim();
    if i.is_empty() { vec![] } else { tpl.iter().map(|a| fill(a, &[("iface", i)])).collect() }
}

fn read_built(p: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(p).map_err(|e| vc_i18n::t!("mega65net-p1-datei-nicht-gefunden-erst-bauen", p1 = format!("{}: {e}", p.display())))
}

/// Eigene Umsetzung: Gerät suchen, wecken und warten, bis `ETHLOAD.M65` antwortet
fn verbinden(m: &Machine) -> Result<(vc_emu::m65eth::Lader<vc_emu::m65eth::UdpStrecke>, std::net::SocketAddrV6), String> {
    use vc_emu::m65eth;
    let ifc = if m.eth_iface.trim().is_empty() { None } else { Some(m65eth::schnittstelle_nummer(&m.eth_iface).ok_or_else(|| vc_i18n::t!("mega65net-eigen-keine-schnittstelle-gefunden", name = m.eth_iface.trim()).to_string())?) };
    let adr = m65eth::suchen(Duration::from_secs(5), ifc)?;
    let strecke = m65eth::UdpStrecke::neu(adr)?;
    let mut lader = m65eth::Lader::neu(strecke);
    m65eth::wecken(adr.scope_id())?;
    lader.sitzung.zeiten = m65eth::Zeiten { frist: Duration::from_millis(500), versuche: 10, fenster: 8 };
    lader.anpingen().map_err(|e| vc_i18n::t!("mega65net-eigen-kein-lebenszeichen", e = &e).to_string())?;
    lader.sitzung.zeiten = m65eth::Zeiten::default();
    Ok((lader, adr))
}

/// Prüft alles, was sich ohne das Gerät prüfen lässt (passt etwas nicht, wird nichts gesendet); liefert Name und Inhalt
fn disk_vorbereiten(m: &Machine, image: &Path) -> Result<(String, Vec<u8>), String> {
    is_mega65(m)?;
    if m.link_for(Action::Copy) != Link::Eth { return Err(vc_i18n::t!("mega65net-kopieren-auf-die-sd-karte-geht").into()); }
    if !sd_folder(m).is_empty() { return Err(vc_i18n::t!("mega65net-eigen-sd-nur-stamm", dir = sd_folder(m))); }
    let daten = read_built(image)?;
    let datei = image.file_name().map(|n| n.to_string_lossy().into_owned()).ok_or_else(|| vc_i18n::t!("mega65net-p1-kein-dateiname", p1 = image.display()))?;
    let name = vc_emu::m65sd::sd_name(&datei);
    vc_emu::m65sd::pruefen(&name, &daten)?;
    Ok((name, daten))
}

pub use vc_emu::m65sd::Fehler;

/// Empfänger der Fortschrittsmeldungen beim Kopieren einer Diskette auf die SD-Karte (geschriebene, gesamte Sektoren)
type FortschrittFn = Box<dyn Fn(u32, u32) + Send + Sync>;
static FORTSCHRITT: std::sync::Mutex<Option<FortschrittFn>> = std::sync::Mutex::new(None);

/// Setzt oder löscht den Empfänger; gemeldet wird nur beim Wechsel des vollen Prozents, nie öfter als nötig
pub fn fortschritt_melden(f: Option<FortschrittFn>) { *FORTSCHRITT.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = f; }

fn fortschritt_weitergeben(i: u32, n: u32, zuletzt: &mut u32) {
    let prozent = if n == 0 { 100 } else { (u64::from(i) * 100 / u64::from(n)) as u32 };
    if prozent == *zuletzt { return; }
    *zuletzt = prozent;
    if let Some(f) = FORTSCHRITT.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref() { f(i, n); }
}

/// Gerät, das nach einer Rückfrage noch in `ETHLOAD.M65` wartet (Maschine, Adresse)
static WARTEND: std::sync::Mutex<Option<(String, std::net::SocketAddrV6)>> = std::sync::Mutex::new(None);

/// Nach einer Rückfrage zuerst das wartende Gerät direkt anpingen (ob es sich in `ETHLOAD.M65` noch von selbst meldet, ist am Gerät
/// ungeklärt), sonst wie üblich verbinden. Liefert auch die Adresse.
fn verbinden_wartend(m: &Machine) -> Result<(vc_emu::m65eth::Lader<vc_emu::m65eth::UdpStrecke>, std::net::SocketAddrV6), String> {
    use vc_emu::m65eth;
    let wartend = WARTEND.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
    if let Some((_, adr)) = wartend.filter(|w| w.0 == m.id) {
        if let Ok(strecke) = m65eth::UdpStrecke::neu(adr) {
            let mut lader = m65eth::Lader::neu(strecke);
            lader.sitzung.zeiten = m65eth::Zeiten { frist: Duration::from_millis(500), versuche: 3, fenster: 1 };
            if lader.anpingen().is_ok() { lader.sitzung.zeiten = m65eth::Zeiten::default(); return Ok((lader, adr)); }
        }
    }
    verbinden(m)
}

/// `ersetzen`: der Name auf der Karte, dessen Ersetzen der Nutzer bestätigt hat
fn diskette_eigen(m: &Machine, image: &Path, einhaengen: bool, programm: Option<(&[u8], bool)>, ersetzen: Option<&str>) -> Result<(vc_emu::m65sd::Kopie, String), Fehler> {
    let (name, daten) = disk_vorbereiten(m, image)?;
    let (mut lader, adr) = verbinden_wartend(m)?;
    let auftrag = vc_emu::m65sd::Auftrag { name: &name, daten: &daten, einhaengen, programm, ersetzen: ersetzen == Some(name.as_str()) };
    let mut zuletzt = u32::MAX;
    match vc_emu::m65sd::diskette(&mut lader, &auftrag, &mut |i, n| fortschritt_weitergeben(i, n, &mut zuletzt)) {
        Ok(kopie) => Ok((kopie, format!("/{name}"))),
        Err(e) => {
            if matches!(e, Fehler::Verschieden { .. }) { *WARTEND.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some((m.id.clone(), adr)); }
            Err(e)
        }
    }
}

fn kopie_text(k: &vc_emu::m65sd::Kopie) -> String {
    let n = k.geschrieben.to_string();
    if !k.neu && k.geschrieben == 0 { vc_i18n::t!("mega65net-eigen-sd-gleich") } else if k.neu { vc_i18n::t!("mega65net-eigen-sd-neu", n = n) } else { vc_i18n::t!("mega65net-eigen-sd-ersetzt", n = n) }
}

/// Eigene Umsetzung ohne Fremdwerkzeuge: Abbild in die oberste Ebene der SD-Karte legen (UNGEPRÜFT); liefert den Pfad auf der Karte
pub fn copy_eigen(m: &Machine, image: &Path) -> Result<String, String> { diskette_eigen(m, image, false, None, None).map(|r| r.1).map_err(|e| e.to_string()) }

/// Eigene Umsetzung: ein Abbild aus der obersten Ebene der SD-Karte einhängen und ins BASIC zurückkehren (UNGEPRÜFT)
pub fn mount_eigen(m: &Machine, sd_image: &str) -> Result<String, String> {
    is_mega65(m)?;
    let name = sd_image.trim_start_matches('/').to_uppercase();
    if name.is_empty() || name.contains('/') { return Err(vc_i18n::t!("mega65net-eigen-sd-nur-stamm", dir = sd_image)); }
    let (mut lader, _) = verbinden(m)?;
    vc_emu::m65sd::einhaengen(&mut lader.sitzung, &name)?;
    vc_emu::m65sd::nach_basic(&mut lader)?;
    Ok(vc_i18n::t!("mega65net-p1-sd-image-eingebunden-unchecked", p1 = who(m), sd_image = sd_image, UNCHECKED = unchecked()))
}

/// Programm der Werkzeuge: eingetragener Pfad, sonst Suche (PATH und übliche Ordner)
fn find_tool(configured: &str, exe: &str) -> Result<String, String> {
    let c = configured.trim();
    if !c.is_empty() {
        let p = expand_home(c);
        return if Path::new(&p).is_file() { Ok(p) } else { Err(vc_i18n::t!("mega65net-p-nicht-gefunden-pfad-unter-einstellungen", p = &p)) };
    }
    vc_emu::find_program(exe, &["/opt/homebrew/bin", "/usr/local/bin"])
        .ok_or_else(|| vc_i18n::t!("mega65net-exe-nicht-gefunden-pfad-unter-einstellungen", exe = &exe))
}

struct Out { code: Option<i32>, text: String }

/// Startet ein Werkzeug und sammelt Ausgabe (stdout und stderr); nach `limit` wird es beendet
fn run_tool(exe: &str, args: &[String], limit: Duration) -> Result<Out, String> {
    let mut child = Command::new(exe).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| vc_i18n::t!("mega65net-exe-e", exe = &exe, e = &e))?;
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let n = [child.stdout.take().map(|s| Box::new(s) as Box<dyn Read + Send>), child.stderr.take().map(|s| Box::new(s) as Box<dyn Read + Send>)].into_iter().flatten()
        .map(|mut r| { let tx = tx.clone(); std::thread::spawn(move || { let mut b = vec![]; let _ = r.read_to_end(&mut b); let _ = tx.send(String::from_utf8_lossy(&b).into_owned()); }); }).count();
    drop(tx);
    let t0 = Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait().map_err(|e| e.to_string())? { break Some(s); }
        if t0.elapsed() > limit { let _ = child.kill(); let _ = child.wait(); break None; }
        std::thread::sleep(Duration::from_millis(20));
    };
    // Nach einem Abbruch kann ein Kindprozess die Pipes noch offen halten: nur kurz auf die Ausgabe warten
    let wait = if status.is_some() { Duration::from_secs(5) } else { Duration::from_millis(300) };
    let text = (0..n).filter_map(|_| rx.recv_timeout(wait).ok()).collect::<Vec<_>>().join("\n");
    match status { Some(s) => Ok(Out { code: s.code(), text }), None => Err(vc_i18n::t!("mega65net-keine-antwort-innerhalb-von-p1-s", p1 = limit.as_secs(), p2 = tail(&text))) }
}

fn tail(t: &str) -> String {
    let l: Vec<&str> = t.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let n = l.len().saturating_sub(3);
    l[n..].join(" / ")
}

/// Fehlerhinweis passend zur Ausgabe
fn hint(tools: &Tools, text: &str) -> String {
    let t = text.to_lowercase();
    if t.contains("no such device") || t.contains("interface") || t.contains("unreachable") || t.contains("ipv6") { tools.hinweise.schnittstelle.clone() } else { tools.hinweise.nicht_erreichbar.clone() }
}

fn check(tools: &Tools, what: &str, r: Result<Out, String>) -> Result<String, String> {
    match r {
        Ok(o) if o.code == Some(0) => Ok(tail(&o.text)),
        Ok(o) => Err(vc_i18n::t!("mega65net-what-endete-mit-p2-p3-unchecked", what = &what, p2 = o.code.map_or(vc_i18n::t!("mega65net-signal").to_string(), |c| vc_i18n::t!("mega65net-code-c", c = &c)), p3 = tail(&o.text), UNCHECKED = unchecked(), p5 = hint(tools, &o.text))),
        Err(e) => Err(vc_i18n::t!("mega65net-what-e-p3-unchecked", what = &what, e = &e, p3 = &tools.hinweise.nicht_erreichbar, UNCHECKED = unchecked())),
    }
}

fn is_mega65(m: &Machine) -> Result<(), String> { if m.kind == "mega65" { Ok(()) } else { Err(vc_i18n::t!("mega65net-ethernet-uebertragung-gibt-es-nur-fuer").into()) } }

fn plain_name(p: &Path) -> Result<String, String> {
    let n = p.file_name().map(|n| n.to_string_lossy().into_owned()).ok_or_else(|| vc_i18n::t!("mega65net-p1-kein-dateiname", p1 = p.display()))?;
    if n.contains(char::is_whitespace) || n.contains('"') { return Err(vc_i18n::t!("mega65net-n-dateiname-mit-leerzeichen-oder-anfuehrungszeichen", n = &n)); }
    Ok(n)
}

/// Ordner auf der SD-Karte ohne führende und folgende Schrägstriche (leer = oberste Ebene)
pub fn sd_folder(m: &Machine) -> String { m.sd_dir.trim().trim_matches('/').to_string() }

/// Pfad einer kopierten Datei auf der SD-Karte
pub fn sd_path(m: &Machine, name: &str) -> String { let d = sd_folder(m); if d.is_empty() { format!("/{name}") } else { format!("/{d}/{name}") } }

fn who(m: &Machine) -> &str { m.display_name() }

/// Programm über Ethernet laden (und starten, wenn `run_after`). UNGEPRÜFT. Ist für die Maschine ein Pfad zu `etherload` eingetragen, wird
/// dieses Werkzeug aufgerufen (Übergang), sonst arbeitet die eigene Umsetzung ([`start_eigen`]).
pub fn start(m: &Machine, prg: &Path) -> Result<String, String> {
    if m.etherload.trim().is_empty() { start_eigen(m, prg) } else { start_with(&Tools::load(), m, prg) }
}

/// Eigene Umsetzung ohne Fremdwerkzeuge: Gerät suchen, wecken, `ETHLOAD.M65` anpingen, Programm in den Speicher schreiben und (bei
/// `run_after`) wie nach RUN starten (Programme ab $2001) bzw. zur SYS-Adresse springen. Am Gerät geprüft (R6, Core 0.97).
pub fn start_eigen(m: &Machine, prg: &Path) -> Result<String, String> {
    is_mega65(m)?;
    let bytes = read_built(prg)?;
    let (mut lader, _) = verbinden(m)?;
    // BASIC-65-Programme (ab $2001) über den Kaltstart übergeben, bei „starten“ mit RUN; andere Ladeadressen nur anspringen
    let ladeadresse = lader.programm(&bytes, m.run_after)?;
    Ok(vc_i18n::t!("mega65net-eigen-programm-uebertragen", name = who(m), aktion = if m.run_after { vc_i18n::t!("mega65net-gestartet") } else { vc_i18n::t!("mega65net-geladen") }, adresse = format!("${ladeadresse:04X}"), bytes = bytes.len()))
}
pub fn start_with(tools: &Tools, m: &Machine, prg: &Path) -> Result<String, String> {
    is_mega65(m)?;
    let exe = find_tool(&m.etherload, &tools.etherload.exe)?;
    let tpl = if m.run_after { &tools.etherload.run } else { &tools.etherload.load };
    let args = expand(tpl, &[("file", &prg.to_string_lossy())], &iface_args(&tools.etherload.iface_args, m));
    let out = check(tools, "etherload", run_tool(&exe, &args, Duration::from_secs(tools.etherload.timeout_s)))?;
    Ok(vc_i18n::t!("mega65net-p1-programm-ueber-ethernet-p2-unchecked", p1 = who(m), p2 = if m.run_after { vc_i18n::t!("mega65net-gestartet") } else { vc_i18n::t!("mega65net-geladen") }, UNCHECKED = unchecked(), exe = &exe, p5 = args.join(" "), p6 = if out.is_empty() { String::new() } else { format!("\n{out}") }))
}

/// Diskimage auf die SD-Karte kopieren; liefert den Pfad auf der Karte. Ohne eingetragenes `mega65_ftp` die eigene Umsetzung
/// ([`copy_eigen`]). UNGEPRÜFT.
pub fn copy(m: &Machine, image: &Path) -> Result<String, String> { if m.ftp_tool.trim().is_empty() { copy_eigen(m, image) } else { copy_with(&Tools::load(), m, image) } }
pub fn copy_with(tools: &Tools, m: &Machine, image: &Path) -> Result<String, String> {
    is_mega65(m)?;
    if m.link_for(Action::Copy) != Link::Eth {
        return Err(vc_i18n::t!("mega65net-kopieren-auf-die-sd-karte-geht").into());
    }
    if !image.is_file() { return Err(vc_i18n::t!("mega65net-p1-datei-nicht-gefunden-erst-bauen", p1 = image.display())); }
    let name = plain_name(image)?;
    let local = image.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|| ".".into());
    let exe = find_tool(&m.ftp_tool, &tools.mega65_ftp.exe)?;
    let ia = iface_args(&tools.mega65_ftp.iface_args, m);
    let dir = sd_folder(m);
    if dir.contains(char::is_whitespace) { return Err(vc_i18n::t!("mega65net-sd-ordner-dir-enthaelt-leerzeichen-bitte", dir = &dir)); }
    let call = |cmds: &[String], vars: &[(&str, &str)]| -> Vec<String> {
        let mut a = expand(&tools.mega65_ftp.base, vars, &ia);
        for c in cmds { a.push("-c".into()); a.push(fill(c, vars)); }
        a
    };
    let vars = [("dir", dir.as_str()), ("localdir", local.as_str()), ("name", name.as_str())];
    let limit = Duration::from_secs(tools.mega65_ftp.timeout_s);
    // Ordner anlegen (gibt es ihn schon, meldet das Werkzeug womöglich einen Fehler: ignorieren)
    if !dir.is_empty() {
        let _ = run_tool(&exe, &call(&[tools.mega65_ftp.mkdir.clone(), "quit".into()], &vars), Duration::from_secs(tools.mega65_ftp.test_timeout_s));
    }
    let put = if dir.is_empty() { &tools.mega65_ftp.put_root } else { &tools.mega65_ftp.put };
    let args = call(put, &vars);
    check(tools, "mega65_ftp", run_tool(&exe, &args, limit))?;
    Ok(sd_path(m, &name))
}

/// Diskimage von der SD-Karte einbinden. Ohne eingetragenes `etherload` die eigene Umsetzung ([`mount_eigen`]). UNGEPRÜFT.
pub fn mount(m: &Machine, sd_image: &str) -> Result<String, String> { if m.etherload.trim().is_empty() { mount_eigen(m, sd_image) } else { mount_with(&Tools::load(), m, sd_image) } }
pub fn mount_with(tools: &Tools, m: &Machine, sd_image: &str) -> Result<String, String> {
    is_mega65(m)?;
    let exe = find_tool(&m.etherload, &tools.etherload.exe)?;
    let args = expand(&tools.etherload.mount, &[("image", sd_image)], &iface_args(&tools.etherload.iface_args, m));
    check(tools, "etherload", run_tool(&exe, &args, Duration::from_secs(tools.etherload.timeout_s)))?;
    Ok(vc_i18n::t!("mega65net-p1-sd-image-eingebunden-unchecked", p1 = who(m), sd_image = &sd_image, UNCHECKED = unchecked()))
}

/// Fremdwerkzeuge nur, wenn eines eingetragen ist; sonst läuft alles mit der eigenen Umsetzung
fn eigene_umsetzung(m: &Machine) -> bool { m.etherload.trim().is_empty() && m.ftp_tool.trim().is_empty() }

/// Diskette kopieren und einbinden; eine abweichende Datei auf der Karte wird nicht ersetzt. UNGEPRÜFT.
pub fn copy_and_mount(m: &Machine, image: &Path) -> Result<String, String> { copy_and_mount_confirmed(m, image, None).map_err(|e| e.to_string()) }

/// Wie [`copy_and_mount`]; `ersetzen` nennt den Namen auf der Karte, dessen Ersetzen der Nutzer nach [`Fehler::Verschieden`] bestätigt hat.
/// Mit eingetragenen Fremdwerkzeugen gibt es diese Prüfung nicht: `mega65_ftp` überschreibt eine gleichnamige Datei.
pub fn copy_and_mount_confirmed(m: &Machine, image: &Path, ersetzen: Option<&str>) -> Result<String, Fehler> {
    if !eigene_umsetzung(m) { return Ok(copy_and_mount_with(&Tools::load(), m, image)?); }
    let (kopie, sd) = diskette_eigen(m, image, true, None, ersetzen)?;
    Ok(vc_i18n::t!("mega65net-eigen-sd-eingehaengt", name = who(m), sd = &sd, kopie = kopie_text(&kopie), ungeprueft = String::new()))   // eigene Übertragung: am Gerät geprüft (2026-12-09)
}
pub fn copy_and_mount_with(tools: &Tools, m: &Machine, image: &Path) -> Result<String, String> {
    let sd = copy_with(tools, m, image)?;
    let r = mount_with(tools, m, &sd)?;
    Ok(vc_i18n::t!("mega65net-p1-p2-kopiert-nach-sd-r", p1 = who(m), p2 = image.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), sd = &sd, r = &r))
}

/// Was sich ohne das Gerät prüfen lässt, bevor die Diskette mitgehen kann: nur D81 und, je nach Weg, oberste Ebene der SD-Karte
/// bzw. vorhandene Fremdwerkzeuge
pub fn diskette_moeglich(m: &Machine, image: &Path) -> Result<(), String> {
    if !image.extension().is_some_and(|e| e.eq_ignore_ascii_case("d81")) { return Err(vc_i18n::t!("mega65net-nur-d81").to_string()); }
    if eigene_umsetzung(m) { return disk_vorbereiten(m, image).map(|_| ()); }
    let tools = Tools::load();
    plain_name(image)?;
    find_tool(&m.etherload, &tools.etherload.exe)?;
    find_tool(&m.ftp_tool, &tools.mega65_ftp.exe)?;
    Ok(())
}

/// Diskette kopieren, einbinden und das Programm `prg` starten. UNGEPRÜFT. Eine abweichende Datei gleichen Namens auf der Karte wird
/// nur mit `ersetzen` (ihr Name, nach Rückfrage) überschrieben. Mit Fremdwerkzeugen lässt sich das nicht prüfen: dann wird vor jedem
/// Kopieren gefragt ([`Fehler::Ungeprueft`]).
pub fn start_disk(m: &Machine, image: &Path, prg: &Path, ersetzen: Option<&str>) -> Result<String, Fehler> {
    is_mega65(m)?;
    let bytes = read_built(prg)?;
    if !eigene_umsetzung(m) {
        let name = plain_name(image)?;
        if ersetzen != Some(name.as_str()) { return Err(Fehler::Ungeprueft { name }); }
        return Ok(start_disk_with(&Tools::load(), m, image, prg)?);
    }
    let (kopie, sd) = diskette_eigen(m, image, true, Some((&bytes, m.run_after)), ersetzen)?;
    Ok(vc_i18n::t!("mega65net-eigen-sd-gestartet", name = who(m), sd = &sd, kopie = kopie_text(&kopie), aktion = if m.run_after { vc_i18n::t!("mega65net-gestartet") } else { vc_i18n::t!("mega65net-geladen") }, ungeprueft = String::new()))
}
pub fn start_disk_with(tools: &Tools, m: &Machine, image: &Path, prg: &Path) -> Result<String, String> {
    let sd = copy_with(tools, m, image)?;
    let exe = find_tool(&m.etherload, &tools.etherload.exe)?;
    let args = expand(&tools.etherload.mount_run, &[("image", &sd), ("file", &prg.to_string_lossy())], &iface_args(&tools.etherload.iface_args, m));
    check(tools, "etherload", run_tool(&exe, &args, Duration::from_secs(tools.etherload.timeout_s)))?;
    Ok(vc_i18n::t!("mega65net-p1-diskette-nach-sd-kopiert-eingebunden", p1 = who(m), sd = &sd, UNCHECKED = unchecked()))
}

/// Verbindungstest über Ethernet: beide Werkzeuge vorhanden, `mega65_ftp dir` antwortet. UNGEPRÜFT.
/// Verbindung prüfen. Ohne eingetragenes `etherload` die eigene Umsetzung: nur auf das Lebenszeichen des MEGA65 hören (sendet nichts).
pub fn test(m: &Machine) -> Result<String, String> { if m.etherload.trim().is_empty() { test_eigen(m) } else { test_with(&Tools::load(), m) } }
pub fn test_eigen(m: &Machine) -> Result<String, String> {
    use vc_emu::m65eth;
    is_mega65(m)?;
    let ifc = if m.eth_iface.trim().is_empty() { None } else { Some(m65eth::schnittstelle_nummer(&m.eth_iface).ok_or_else(|| vc_i18n::t!("mega65net-eigen-keine-schnittstelle-gefunden", name = m.eth_iface.trim()).to_string())?) };
    let adr = m65eth::suchen(Duration::from_secs(5), ifc)?;
    Ok(vc_i18n::t!("mega65net-eigen-geraet-gefunden", name = who(m), adresse = adr.ip().to_string()))
}
pub fn test_with(tools: &Tools, m: &Machine) -> Result<String, String> {
    is_mega65(m)?;
    let el = find_tool(&m.etherload, &tools.etherload.exe)?;
    let ftp = find_tool(&m.ftp_tool, &tools.mega65_ftp.exe)?;
    let mut args = expand(&tools.mega65_ftp.base, &[], &iface_args(&tools.mega65_ftp.iface_args, m));
    for c in &tools.mega65_ftp.dir { args.push("-c".into()); args.push(c.clone()); }
    check(tools, "mega65_ftp", run_tool(&ftp, &args, Duration::from_secs(tools.mega65_ftp.test_timeout_s)))?;
    Ok(vc_i18n::t!("mega65net-ethernet-werkzeuge-gefunden-el-ftp-mega65", el = &el, ftp = &ftp, UNCHECKED = unchecked()))
}

#[cfg(test)]
mod fortschritt_tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn meldet_nur_beim_wechsel_des_vollen_prozents() {
        let gemeldet = Arc::new(Mutex::new(Vec::<(u32, u32)>::new()));
        let g = gemeldet.clone();
        fortschritt_melden(Some(Box::new(move |i, n| g.lock().unwrap().push((i, n)))));
        let mut zuletzt = u32::MAX;
        for i in 0..=3200 { fortschritt_weitergeben(i, 3200, &mut zuletzt); }
        fortschritt_melden(None);
        fortschritt_weitergeben(3200, 3200, &mut u32::MAX.clone());   // ohne Empfänger: nichts, kein Absturz
        let v = gemeldet.lock().unwrap();
        assert_eq!(v.len(), 101, "0 % bis 100 %, je einmal");
        assert_eq!(v.first(), Some(&(0, 3200)));
        assert_eq!(v.last(), Some(&(3200, 3200)));
    }
}
