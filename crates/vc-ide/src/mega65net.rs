// SPDX-License-Identifier: GPL-3.0-or-later
//! Programme und Disketten über **Ethernet** auf einen echten MEGA65 bringen, Konzept `Konzept-MEGA65-Netzwerk.md`, Stufen 1b und 2.
//!
//! Alles läuft über die eigene Umsetzung (`vc_emu::m65eth`, `vc_emu::m65sd`); Fremdwerkzeuge werden nicht aufgerufen.
//!
//! **Teilweise geprüft:** Das Starten über Ethernet und D81-Disketten liefen an einem MEGA65, D64 und Laufwerk 9 noch nicht.
//!
//! Die Verbindung wird je Maschine als Standard (`Machine::link`) festgelegt und je Aktion (Starten, Kopieren, Debuggen) überschrieben.
//! USB (eigener Monitor, siehe `vc_emu::Mega65`) ist der Weg für Starten und der einzige für Debuggen; Dateien auf die SD-Karte kopiert Ethernet
//! (USB nur ungeprüft und abgeschaltet, siehe [`crate::mega65usb`]).
use crate::settings::Machine;
use std::path::Path;
use std::time::Duration;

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
    let daten = read_built(image)?;
    let datei = image.file_name().map(|n| n.to_string_lossy().into_owned()).ok_or_else(|| vc_i18n::t!("mega65net-p1-kein-dateiname", p1 = image.display()))?;
    let name = vc_emu::m65sd::sd_name(&datei);
    vc_emu::m65sd::pruefen(&name, &daten)?;
    sd_ordner(m)?;
    Ok((name, daten))
}

/// Der eingetragene Ordner auf der SD-Karte in seinen Ebenen (leer = oberste Ebene)
pub(crate) fn sd_ordner(m: &Machine) -> Result<Vec<String>, String> { vc_emu::m65sd::ordner_aus(&m.sd_dir) }

/// Pfad auf der Karte, wie er in den Meldungen steht
pub(crate) fn sd_pfad(ordner: &[String], name: &str) -> String { format!("/{}", vc_emu::m65sd::mit_ordner(ordner, name)) }

pub use vc_emu::m65sd::Fehler;

/// Empfänger der Fortschrittsmeldungen beim Kopieren einer Diskette auf die SD-Karte (geschriebene, gesamte Sektoren)
type FortschrittFn = Box<dyn Fn(u32, u32) + Send + Sync>;
static FORTSCHRITT: std::sync::Mutex<Option<FortschrittFn>> = std::sync::Mutex::new(None);

/// Setzt oder löscht den Empfänger; gemeldet wird nur beim Wechsel des vollen Prozents, nie öfter als nötig
pub fn fortschritt_melden(f: Option<FortschrittFn>) { *FORTSCHRITT.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = f; }

pub(crate) fn fortschritt_weitergeben(i: u32, n: u32, zuletzt: &mut u32) {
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

/// Auf der Karte bestätigte Namen (Maschine, Name): Bei zwei Disketten kommt je Datei eine eigene Rückfrage, jede Antwort gilt weiter,
/// bis der nächste Start ohne Bestätigung beginnt.
static BESTAETIGT: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(Vec::new());

/// Antwort auf die Rückfrage merken; liefert die für diese Maschine bisher bestätigten Namen
pub(crate) fn bestaetigte(m: &Machine, ersetzen: Option<&str>) -> Vec<String> {
    let mut b = BESTAETIGT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    match ersetzen { None => b.retain(|e| e.0 != m.id), Some(n) => b.push((m.id.clone(), n.to_string())) }
    b.iter().filter(|e| e.0 == m.id).map(|e| e.1.clone()).collect()
}

/// Kann die zweite Diskette (Laufwerk 9) mitgehen? Prüft alles, was ohne das Gerät geht.
pub fn zweite_moeglich(m: &Machine, erste: &Path, zweite: &Path) -> Result<(), String> {
    zweite_vorbereiten(m, erste, zweite).map(|_| ())
}

fn zweite_vorbereiten(m: &Machine, erste: &Path, zweite: &Path) -> Result<(String, Vec<u8>), String> {
    let (name, daten) = disk_vorbereiten(m, zweite)?;
    if disk_vorbereiten(m, erste)?.0 == name { return Err(vc_i18n::t!("mega65net-lw9-gleicher-name", name = &name).to_string()); }
    Ok((name, daten))
}

/// `ersetzen`: der Name auf der Karte, dessen Ersetzen der Nutzer bestätigt hat
fn diskette_eigen(m: &Machine, image: &Path, einhaengen: bool, programm: Option<(&[u8], bool)>, ersetzen: Option<&str>, zweite: Option<&Path>) -> Result<(vc_emu::m65sd::Kopie, String, Option<String>), Fehler> {
    let (name, daten) = disk_vorbereiten(m, image)?;
    let neun = zweite.map(|z| zweite_vorbereiten(m, image, z)).transpose()?;
    let ordner = sd_ordner(m)?;
    let bestaetigt = bestaetigte(m, ersetzen);
    // bestätigt ist immer der Pfad auf der Karte: dieselbe Datei in einem anderen Ordner fragt neu
    let darf = |n: &str| m.sd_overwrite || bestaetigt.iter().any(|b| *b == vc_emu::m65sd::mit_ordner(&ordner, n));
    let (mut lader, adr) = verbinden_wartend(m)?;
    let auftrag = vc_emu::m65sd::Auftrag { ordner: &ordner, name: &name, daten: &daten, einhaengen, programm, ersetzen: darf(&name), zweite: neun.as_ref().map(|(n, d)| vc_emu::m65sd::Zweite { name: n, daten: d, ersetzen: darf(n) }) };
    let mut zuletzt = u32::MAX;
    match vc_emu::m65sd::diskette(&mut lader, &auftrag, &mut |i, n| fortschritt_weitergeben(i, n, &mut zuletzt)) {
        Ok(kopie) => Ok((kopie, sd_pfad(&ordner, &name), neun.map(|(n, _)| sd_pfad(&ordner, &n)))),
        Err(e) => {
            if matches!(e, Fehler::Verschieden { .. }) { *WARTEND.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some((m.id.clone(), adr)); }
            Err(e)
        }
    }
}

/// Zusatz zur Erfolgsmeldung, wenn auch Laufwerk 9 belegt wurde
pub(crate) fn lw9_text(k: &vc_emu::m65sd::Kopie, sd: Option<&str>) -> String {
    match (sd, &k.zweite) { (Some(sd), Some(z)) => format!(" {}", vc_i18n::t!("mega65net-lw9-eingelegt", sd = sd, kopie = kopie_text(z))), _ => String::new() }
}

/// D81 ist am Gerät geprüft (2026-12-09), D64 noch nicht
fn eigen_hinweis(sd: &str) -> String { if sd.ends_with(".D64") { vc_i18n::t!("mega65net-d64-ungeprueft") } else { String::new() } }

pub(crate) fn kopie_text(k: &vc_emu::m65sd::Kopie) -> String {
    let n = k.geschrieben.to_string();
    if !k.neu && k.geschrieben == 0 { vc_i18n::t!("mega65net-eigen-sd-gleich") } else if k.neu { vc_i18n::t!("mega65net-eigen-sd-neu", n = n) } else { vc_i18n::t!("mega65net-eigen-sd-ersetzt", n = n) }
}

fn is_mega65(m: &Machine) -> Result<(), String> { if m.kind == "mega65" { Ok(()) } else { Err(vc_i18n::t!("mega65net-ethernet-uebertragung-gibt-es-nur-fuer").into()) } }

fn who(m: &Machine) -> &str { m.display_name() }

/// Programm über Ethernet laden: Gerät suchen, wecken, `ETHLOAD.M65` anpingen, Programm in den Speicher schreiben und (bei
/// `run_after`) wie nach RUN starten (Programme ab $2001) bzw. zur SYS-Adresse springen. Am Gerät geprüft (R6, Core 0.97).
pub fn start(m: &Machine, prg: &Path) -> Result<String, String> {
    is_mega65(m)?;
    let bytes = read_built(prg)?;
    let (mut lader, _) = verbinden(m)?;
    // BASIC-65-Programme (ab $2001) über den Kaltstart übergeben, bei „starten“ mit RUN; andere Ladeadressen nur anspringen
    let ladeadresse = lader.programm(&bytes, m.run_after)?;
    Ok(vc_i18n::t!("mega65net-eigen-programm-uebertragen", name = who(m), aktion = if m.run_after { vc_i18n::t!("mega65net-gestartet") } else { vc_i18n::t!("mega65net-geladen") }, adresse = format!("${ladeadresse:04X}"), bytes = bytes.len()))
}

/// Abbild in den eingetragenen Ordner der SD-Karte legen (sonst die oberste Ebene); liefert den Pfad auf der Karte
pub fn copy(m: &Machine, image: &Path) -> Result<String, String> { diskette_eigen(m, image, false, None, None, None).map(|r| r.1).map_err(|e| e.to_string()) }

/// Ein Abbild von der SD-Karte (Pfad wie von [`copy`], mit Ordnern) einhängen und ins BASIC zurückkehren (UNGEPRÜFT)
pub fn mount(m: &Machine, sd_image: &str) -> Result<String, String> {
    is_mega65(m)?;
    let pfad = sd_image.trim_start_matches('/');
    let (ordner, name) = pfad.rsplit_once('/').unwrap_or(("", pfad));
    let (ordner, name) = (vc_emu::m65sd::ordner_aus(ordner)?, name.to_uppercase());
    if name.is_empty() { return Err(vc_i18n::t!("emu-m65sd-name-ungueltig", name = sd_image)); }
    let (mut lader, _) = verbinden(m)?;
    vc_emu::m65sd::einhaengen(&mut lader.sitzung, &ordner, &name, 8)?;
    vc_emu::m65sd::nach_basic(&mut lader)?;
    Ok(vc_i18n::t!("mega65net-p1-sd-image-eingebunden-unchecked", p1 = who(m), sd_image = sd_image, UNCHECKED = unchecked()))
}

/// Diskette kopieren und einbinden; eine abweichende Datei auf der Karte wird nicht ersetzt
pub fn copy_and_mount(m: &Machine, image: &Path) -> Result<String, String> { copy_and_mount_confirmed(m, image, None).map_err(|e| e.to_string()) }

/// Wie [`copy_and_mount`]; `ersetzen` nennt den Namen auf der Karte, dessen Ersetzen der Nutzer nach [`Fehler::Verschieden`] bestätigt hat
pub fn copy_and_mount_confirmed(m: &Machine, image: &Path, ersetzen: Option<&str>) -> Result<String, Fehler> {
    let (kopie, sd, _) = diskette_eigen(m, image, true, None, ersetzen, None)?;
    Ok(vc_i18n::t!("mega65net-eigen-sd-eingehaengt", name = who(m), sd = &sd, kopie = kopie_text(&kopie), ungeprueft = eigen_hinweis(&sd)))
}

/// Was sich ohne das Gerät prüfen lässt, bevor die Diskette mitgehen kann: D81 oder D64 in passender Länge, kein Systemabbild
pub fn diskette_moeglich(m: &Machine, image: &Path) -> Result<(), String> {
    if !["d81", "d64"].iter().any(|f| image.extension().is_some_and(|e| e.eq_ignore_ascii_case(f))) { return Err(vc_i18n::t!("mega65net-nur-d81-d64").to_string()); }
    disk_vorbereiten(m, image).map(|_| ())
}

/// Diskette kopieren, einbinden und das Programm `prg` starten. Eine abweichende Datei gleichen Namens auf der Karte wird nur mit
/// `ersetzen` (ihr Name, nach Rückfrage) überschrieben. `zweite`: Abbild für Laufwerk 9 (vorher mit [`zweite_moeglich`] prüfen).
pub fn start_disk(m: &Machine, image: &Path, prg: &Path, ersetzen: Option<&str>, zweite: Option<&Path>) -> Result<String, Fehler> {
    is_mega65(m)?;
    let bytes = read_built(prg)?;
    let (kopie, sd, neun) = diskette_eigen(m, image, true, Some((&bytes, m.run_after)), ersetzen, zweite)?;
    let meldung = vc_i18n::t!("mega65net-eigen-sd-gestartet", name = who(m), sd = &sd, kopie = kopie_text(&kopie), aktion = if m.run_after { vc_i18n::t!("mega65net-gestartet") } else { vc_i18n::t!("mega65net-geladen") }, ungeprueft = eigen_hinweis(&sd));
    Ok(format!("{}{}", meldung.trim_end(), lw9_text(&kopie, neun.as_deref())))
}

/// Verbindung prüfen: nur auf das Lebenszeichen des MEGA65 hören (sendet nichts)
pub fn test(m: &Machine) -> Result<String, String> {
    use vc_emu::m65eth;
    is_mega65(m)?;
    let ifc = if m.eth_iface.trim().is_empty() { None } else { Some(m65eth::schnittstelle_nummer(&m.eth_iface).ok_or_else(|| vc_i18n::t!("mega65net-eigen-keine-schnittstelle-gefunden", name = m.eth_iface.trim()).to_string())?) };
    let adr = m65eth::suchen(Duration::from_secs(5), ifc)?;
    Ok(vc_i18n::t!("mega65net-eigen-geraet-gefunden", name = who(m), adresse = adr.ip().to_string()))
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
