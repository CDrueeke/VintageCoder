// SPDX-License-Identifier: GPL-3.0-or-later
//! Diskettenabbilder über Ethernet auf die SD-Karte eines MEGA65 legen und einhängen, ohne Fremdwerkzeuge und ohne ein dauerhaftes
//! Hilfsprogramm auf dem Gerät: Jedes Paket ist ein Ethlet, das **einen** Sektor liest oder schreibt (`ETHLOAD.M65` bleibt aktiv).
//! Das Dateisystem liegt auf dem PC ([`crate::fat32`]); das Einhängen übernimmt der Hypervisor des MEGA65.
//!
//! D81 ist am Gerät mit einer Zweitkarte geprüft (`docs/handpruefung-mega65-sd.md`). **D64 ist am Gerät ungeprüft**
//! (`docs/handpruefung-mega65-d64-usb.md`); Kopieren und Einbinden sind nur gegen Attrappen getestet.
use crate::fat32::{self, Sektoren, SEKTOR};
use crate::m65eth::{ethlet, Lader, Sitzung, Strecke, Zeiten};
use std::time::Duration;
use vc_i18n::t;

/// Länge eines D81-Abbilds (1581)
pub const D81_LAENGE: usize = 819_200;
/// Länge eines D64-Abbilds (1541, 35 Spuren ohne Fehlerbytes); andere Formen nimmt der Weg nicht an
pub const D64_LAENGE: usize = 174_848;
/// Cluster-Größen (in Sektoren), bei denen der Hypervisor eine D64 einhängt: Er vergleicht die Zahl der Cluster der Datei mit
/// `344 / Cluster-Größe` (abgerundet), das trifft für 174848 Byte nur bei 4 und 8 zu. Aus `HICKUP.M65` des Core 0.97.2 gelesen.
const D64_CLUSTER: [u32; 2] = [4, 8];
/// Abbilder, die zum MEGA65 selbst gehören und nie ersetzt werden
const GESCHUETZT: [&str; 1] = ["MEGA65.D81"];

/// Zeiten für Sektorzugriffe: das Gerät wartet selbst einige Sekunden auf die Karte. Kleines Fenster, weil das Gerät nur wenige
/// Empfangspuffer hat; geschrieben wird immer einzeln.
pub const SD_ZEITEN: Zeiten = Zeiten { frist: Duration::from_millis(700), versuche: 8, fenster: 2 };

/// Name auf der SD-Karte: 8.3 in Großbuchstaben, denn nur so findet der Hypervisor die Datei. Passt der Name nicht, entsteht aus
/// seinem Anfang und einer Kennzahl über den ganzen Namen ein kurzer, der bei jedem Lauf derselbe ist.
pub fn sd_name(datei: &str) -> String {
    let gross = datei.to_uppercase();
    let (stamm, endung) = match gross.strip_suffix(".D64") {
        Some(s) => (s, "D64"),
        None => (gross.strip_suffix(".D81").unwrap_or(&gross), "D81"),
    };
    let erlaubt = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_' || c == '-';
    if !stamm.is_empty() && stamm.len() <= 8 && stamm.chars().all(erlaubt) { return format!("{stamm}.{endung}"); }
    let kennzahl = stamm.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193));
    let anfang: String = stamm.chars().filter(|c| erlaubt(*c)).take(4).collect();
    format!("{}{:04X}.{endung}", if anfang.is_empty() { "DISK".to_string() } else { anfang }, (kennzahl ^ (kennzahl >> 16)) & 0xFFFF)
}

/// Gehört `name` zum MEGA65 selbst (nie ersetzen)? Groß-/Kleinschreibung ist auf der Karte gleichgültig.
pub fn geschuetzt(name: &str) -> bool { GESCHUETZT.iter().any(|g| g.eq_ignore_ascii_case(name)) }

/// So viele Ordnerebenen nimmt das Einhängen mit
pub const ORDNER_TIEFE: usize = 6;

/// Die Angabe „Ordner auf der SD-Karte“ in ihre Ebenen zerlegen (Großbuchstaben; leer = oberste Ebene). Getrennt wird mit `/` oder
/// `\`; jede Ebene braucht die Form 8.3, weil der Hypervisor nur solche Namen vergleicht.
pub fn ordner_aus(angabe: &str) -> Result<Vec<String>, String> {
    let teile: Vec<String> = angabe.trim().split(['/', '\\']).filter(|s| !s.is_empty()).map(str::to_uppercase).collect();
    if teile.len() > ORDNER_TIEFE || !teile.iter().all(|t| ist_acht_drei(t)) { return Err(t!("emu-m65sd-ordner-angabe", angabe = angabe.trim())); }
    Ok(teile)
}

fn ist_acht_drei(s: &str) -> bool {
    let ok = |s: &str, max: usize| !s.is_empty() && s.len() <= max && s.bytes().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_' || c == b'-');
    match s.split_once('.') { Some((n, e)) => ok(n, 8) && ok(e, 3), None => ok(s, 8) }
}

/// Name samt Ordner, wie er in Meldungen und in der Bestätigung zum Ersetzen steht (oberste Ebene: nur der Name)
pub fn mit_ordner(ordner: &[String], name: &str) -> String {
    ordner.iter().map(String::as_str).chain([name]).collect::<Vec<_>>().join("/")
}

/// Darf ein Abbild unter diesem Namen und mit diesem Inhalt auf die Karte?
pub fn pruefen(name: &str, daten: &[u8]) -> Result<(), String> {
    if ist_d64(name) {
        if daten.len() != D64_LAENGE { return Err(t!("emu-m65sd-keine-d64", name = name)); }
    } else if daten.len() != D81_LAENGE { return Err(t!("emu-m65sd-keine-d81", name = name)); }
    if geschuetzt(name) { return Err(t!("emu-m65sd-geschuetzt", name = name)); }
    Ok(())
}

fn ist_d64(name: &str) -> bool { name.to_ascii_uppercase().ends_with(".D64") }

/// Text zum Ergebnisbyte eines SD-Helfers ($01 bis $05, sd.inc)
pub(crate) fn grund(ergebnis: u8) -> String {
    match ergebnis {
        1 => t!("emu-m65sd-grund-beschaeftigt"),
        2 => t!("emu-m65sd-grund-kartenfehler"),
        3 => t!("emu-m65sd-grund-paket"),
        4 => t!("emu-m65sd-grund-bereich"),
        5 => t!("emu-m65sd-grund-sdhc"),
        _ => t!("emu-m65sd-grund-unbekannt", code = ergebnis.to_string()),
    }
}

/// Die SD-Karte des MEGA65 als Sektorspeicher
pub struct SdKarte<'a, S: Strecke> {
    sitzung: &'a mut Sitzung<S>,
    bereich: Option<(u32, u32)>,
    /// Zustandsbyte `$D680` der letzten Antwort (Bit 7: zweiter Steckplatz, Bit 4: SDHC)
    pub zustand: u8,
}

impl<'a, S: Strecke> SdKarte<'a, S> {
    /// Die Zeiten der Sitzung bestimmt der Aufrufer (im Betrieb [`SD_ZEITEN`])
    pub fn neu(sitzung: &'a mut Sitzung<S>) -> SdKarte<'a, S> { SdKarte { sitzung, bereich: None, zustand: 0 } }

    /// Pakete senden; eine Antwort gilt nur, wenn Folgenummer, Ethlet und Sektornummer passen und der Code unverändert zurückkommt
    fn austauschen(&mut self, pakete: Vec<(u32, Vec<u8>)>) -> Result<Vec<Vec<u8>>, String> {
        let roh: Vec<(u16, Vec<u8>)> = pakete.iter().map(|(_, p)| {
            let f = self.sitzung.naechste_folge();
            let mut q = p.clone(); q[ethlet::FOLGE..ethlet::FOLGE + 2].copy_from_slice(&f.to_le_bytes());
            (f, q)
        }).collect();
        let antworten = self.sitzung.fenster_roh(&roh, &|a, folge, i| {
            let g = &roh[i].1;
            a.len() == ethlet::NUTZTEIL && u16::from_le_bytes([a[ethlet::FOLGE], a[ethlet::FOLGE + 1]]) == folge && a[..ethlet::FOLGE] == g[..ethlet::FOLGE]
        })?;
        for (a, (sektor, _)) in antworten.iter().zip(&pakete) {
            self.zustand = a[ethlet::SD_KARTE];
            if a[ethlet::SD_ERGEBNIS] != 0 { return Err(t!("emu-m65sd-geraet", grund = grund(a[ethlet::SD_ERGEBNIS]), sektor = sektor.to_string())); }
        }
        Ok(antworten)
    }
}

impl<S: Strecke> Sektoren for SdKarte<'_, S> {
    fn lesen(&mut self, erster: u32, anzahl: u32) -> Result<Vec<u8>, String> {
        let ende = erster.checked_add(anzahl).ok_or_else(|| t!("emu-m65sd-bereich", sektor = erster.to_string()))?;
        let antworten = self.austauschen((erster..ende).map(|s| (s, ethlet::sd_lesen(s))).collect())?;
        Ok(antworten.iter().flat_map(|a| a[ethlet::DATEN..ethlet::DATEN + SEKTOR].iter().copied()).collect())
    }
    fn schreiben(&mut self, sektor: u32, daten: &[u8]) -> Result<(), String> {
        let verweigert = || t!("emu-m65sd-bereich", sektor = sektor.to_string());
        let (von, bis) = self.bereich.ok_or_else(verweigert)?;
        if sektor == 0 || sektor < von || sektor > bis || daten.len() != SEKTOR { return Err(verweigert()); }
        let a = self.austauschen(vec![(sektor, ethlet::sd_schreiben(sektor, daten, von, bis))])?;
        // Die Antwort ist bis auf Ergebnis und Kartenzustand das Gesendete
        if a[0][ethlet::DATEN..ethlet::DATEN + SEKTOR] != *daten { return Err(t!("emu-m65eth-echo-abweichend")); }
        Ok(())
    }
    fn freigeben(&mut self, erster: u32, letzter: u32) { self.bereich = Some((erster, letzter)); }
}

/// Ergebnis von [`kopieren`]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kopie {
    pub name: String, pub neu: bool, pub geschrieben: u32, pub unveraendert: u32,
    /// Ergebnis für die zweite Diskette (Laufwerk 9), wenn eine mitging
    pub zweite: Option<Box<Kopie>>,
}

/// Warum nichts bzw. nicht alles geschehen ist
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fehler {
    /// Auf der Karte liegt `name` schon mit anderem Inhalt, und Ersetzen wurde nicht bestätigt. **Es wurde nichts geschrieben.**
    Verschieden { name: String },
    Sonst(String),
}
impl From<String> for Fehler { fn from(s: String) -> Fehler { Fehler::Sonst(s) } }
impl std::fmt::Display for Fehler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self { Fehler::Verschieden { name } => f.write_str(&t!("emu-m65sd-verschieden", name = name)), Fehler::Sonst(s) => f.write_str(s) }
    }
}

pub(crate) fn ordner_pruefen(d: &mut dyn Sektoren, ordner: &[String]) -> Result<(), Fehler> {
    let v = fat32::oeffnen(d)?;
    fat32::ordner(d, &v, ordner)?;
    Ok(())
}

/// Liegt `name` schon mit anderem Inhalt auf der Karte? Liest nur; meldet auch eine D64, die auf dieser Karte nicht ginge.
pub(crate) fn abweichend(d: &mut dyn Sektoren, ordner: &[String], name: &str, daten: &[u8]) -> Result<bool, Fehler> {
    let v = fat32::oeffnen(d)?;
    if ist_d64(name) && !D64_CLUSTER.contains(&v.je_cluster) {
        return Err(Fehler::Sonst(t!("emu-m65sd-d64-cluster", name = name, kb = (v.je_cluster / 2).to_string())));
    }
    let plan = fat32::planen(d, &v, ordner, name, daten.len() as u32)?;
    Ok(!plan.neu && fat32::vergleichen(d, &plan, daten)? != 0)
}

/// Abbild `daten` unter `name` (siehe [`sd_name`]) in den Ordner `ordner` legen (siehe [`ordner_aus`]; leer = oberste Ebene, der Ordner
/// muss vorhanden sein). Erst wird nur gelesen und geplant, dann geschrieben;
/// jeder geschriebene Sektor wird zurückgelesen und verglichen. Liegt die Datei schon da: bei gleichem Inhalt wird nichts
/// geschrieben, bei anderem nur mit `ersetzen` (ausdrückliche Bestätigung des Nutzers), sonst [`Fehler::Verschieden`].
pub fn kopieren(d: &mut dyn Sektoren, ordner: &[String], name: &str, daten: &[u8], ersetzen: bool, fortschritt: &mut dyn FnMut(u32, u32)) -> Result<Kopie, Fehler> {
    pruefen(name, daten)?;
    let v = fat32::oeffnen(d)?;
    // Ließe sich die D64 auf dieser Karte nicht einhängen, gar nicht erst schreiben
    if ist_d64(name) && !D64_CLUSTER.contains(&v.je_cluster) {
        return Err(Fehler::Sonst(t!("emu-m65sd-d64-cluster", name = name, kb = (v.je_cluster / 2).to_string())));
    }
    let plan = fat32::planen(d, &v, ordner, name, daten.len() as u32)?;
    if !plan.neu && !ersetzen {
        // auf der Karte können Spielstände und eigene Dateien im Abbild liegen
        if fat32::vergleichen(d, &plan, daten)? != 0 { return Err(Fehler::Verschieden { name: mit_ordner(ordner, name) }); }
        return Ok(Kopie { name: name.into(), neu: false, geschrieben: 0, unveraendert: daten.len().div_ceil(SEKTOR) as u32, zweite: None });
    }
    let z = fat32::ausfuehren(d, &v, &plan, daten, fortschritt)?;
    Ok(Kopie { name: name.into(), neu: plan.neu, geschrieben: z.geschrieben, unveraendert: z.unveraendert, zweite: None })
}

/// Prüft Ordner und Name, bevor ein Name an das Gerät geht
pub(crate) fn einhaengen_pruefen(ordner: &[String], name: &str) -> Result<(), String> {
    if name.is_empty() || name.len() > 12 || !name.is_ascii() || name.contains(['/', '\0']) { return Err(t!("emu-m65sd-name-ungueltig", name = name)); }
    if ordner.len() > ORDNER_TIEFE || !ordner.iter().all(|t| ist_acht_drei(t)) { return Err(t!("emu-m65sd-ordner-angabe", angabe = ordner.join("/"))); }
    Ok(())
}

/// Ein Abbild aus dem Ordner `ordner` (leer = oberste Ebene) über den Hypervisor in Laufwerk 8 oder 9 einhängen. Am Gerät geprüft ist
/// nur die oberste Ebene in Laufwerk 8; Ordner und Laufwerk 9 sind UNGEPRÜFT.
pub fn einhaengen<S: Strecke>(sitzung: &mut Sitzung<S>, ordner: &[String], name: &str, laufwerk: u8) -> Result<(), String> {
    einhaengen_pruefen(ordner, name)?;
    sitzung.zeiten = Zeiten { frist: Duration::from_secs(3), versuche: 3, fenster: 1 };
    let f = sitzung.naechste_folge();
    let mut p = ethlet::einhaengen(ordner, name, laufwerk);
    p[ethlet::FOLGE..ethlet::FOLGE + 2].copy_from_slice(&f.to_le_bytes());
    let gesendet = p.clone();
    let a = sitzung.fenster_roh(&[(f, p)], &|a, _, _| a.len() == ethlet::NUTZTEIL && a[..ethlet::SD_ERGEBNIS] == gesendet[..ethlet::SD_ERGEBNIS])?;
    match a[0][ethlet::SD_ERGEBNIS] {
        0 => Ok(()),
        ethlet::ERGEBNIS_ORDNER => Err(ordner_fehler(ordner, a[0][ethlet::EINHAENGEN_FEHLER])),
        _ => Err(einhaenge_fehler(&mit_ordner(ordner, name), a[0][ethlet::EINHAENGEN_FEHLER])),
    }
}

/// Meldung, wenn der Hypervisor nicht in den Ordner wechseln konnte
pub(crate) fn ordner_fehler(ordner: &[String], code: u8) -> String { t!("emu-m65sd-einhaengen-ordner", ordner = ordner.join("/"), code = format!("${code:02X}")) }

/// Meldung zum Fehlercode des Hypervisors beim Einhängen
pub(crate) fn einhaenge_fehler(name: &str, code: u8) -> String {
    let was = match code {
        0x88 => t!("emu-m65sd-hyppo-nicht-gefunden"),
        0x8A => t!("emu-m65sd-hyppo-laenge"),
        0x8B => t!("emu-m65sd-hyppo-zerstueckelt"),
        0x8F => t!("emu-m65sd-hyppo-doppelt"),
        _ => t!("emu-m65sd-hyppo-sonst"),
    };
    t!("emu-m65sd-einhaengen", name = name, code = format!("${code:02X}"), grund = was)
}

/// Zurück ins BASIC (Kaltstart ohne Hardware-Reset, das eingehängte Abbild bleibt): leeres Programm an `$2001`, dann der BASIC-Start-Ethlet
pub fn nach_basic<S: Strecke>(lader: &mut Lader<S>) -> Result<(), String> {
    lader.sitzung.zeiten = Zeiten::default();
    lader.schreiben(ethlet::BASIC65_START as u32, &[0; 4])?;
    lader.basicstart(ethlet::BASIC65_START + 2, false)
}

/// Zweite Diskette für Laufwerk 9
pub struct Zweite<'a> {
    /// Name auf der Karte ([`sd_name`]); ein anderer als der der ersten
    pub name: &'a str,
    pub daten: &'a [u8],
    /// wie [`Auftrag::ersetzen`], für diese Datei
    pub ersetzen: bool,
}

/// Fehler bei der zweiten Diskette kenntlich machen; die Rückfrage zum Ersetzen bleibt, wie sie ist
pub(crate) fn laufwerk9(e: Fehler) -> Fehler { match e { Fehler::Sonst(s) => Fehler::Sonst(t!("emu-m65sd-laufwerk9", grund = s)), andere => andere } }

/// Was mit einem Diskettenabbild geschehen soll
pub struct Auftrag<'a> {
    /// Ordner auf der Karte ([`ordner_aus`]) für alle Abbilder; leer = oberste Ebene
    pub ordner: &'a [String],
    /// Name auf der Karte ([`sd_name`])
    pub name: &'a str,
    pub daten: &'a [u8],
    pub einhaengen: bool,
    /// Danach dieses PRG laden; `true`: auch starten
    pub programm: Option<(&'a [u8], bool)>,
    /// Der Nutzer hat bestätigt, dass eine abweichende Datei `name` auf der Karte ersetzt wird
    pub ersetzen: bool,
    /// Zweite Diskette: wird mitkopiert und in Laufwerk 9 eingehängt
    pub zweite: Option<Zweite<'a>>,
}

/// Der ganze Ablauf in einer Verbindung zu `ETHLOAD.M65`: kopieren, einhängen, dann das Programm laden oder zurück ins BASIC.
/// Eine abweichende Datei wird erfragt, bevor etwas geschrieben ist (bei zwei Disketten eine Rückfrage nach der anderen).
/// Erst werden alle Abbilder kopiert, dann eingehängt, Laufwerk 9 vor Laufwerk 8: Scheitert etwas mit der zweiten Diskette, endet
/// der Ablauf mit einer Meldung, ohne die erste einzuhängen oder das Programm zu starten.
pub fn diskette<S: Strecke>(lader: &mut Lader<S>, a: &Auftrag, fortschritt: &mut dyn FnMut(u32, u32)) -> Result<Kopie, Fehler> {
    pruefen(a.name, a.daten)?;
    if let Some(z) = &a.zweite { pruefen(z.name, z.daten).map_err(|e| laufwerk9(e.into()))?; }
    if a.programm.map_or(false, |p| p.0.len() < 3) { return Err(Fehler::Sonst(t!("emu-m65eth-prg-zu-kurz"))); }
    lader.sitzung.zeiten = SD_ZEITEN;
    // Die zweite Diskette wird vorab nur gelesen: Rückfrage oder Hindernis, bevor irgendetwas geschrieben ist
    if let Some(z) = &a.zweite {
        // ein fehlender Ordner betrifft beide Disketten und wird nicht als Fehler zu Laufwerk 9 gemeldet
        ordner_pruefen(&mut SdKarte::neu(&mut lader.sitzung), a.ordner)?;
        if abweichend(&mut SdKarte::neu(&mut lader.sitzung), a.ordner, z.name, z.daten).map_err(laufwerk9)? && !z.ersetzen { return Err(Fehler::Verschieden { name: mit_ordner(a.ordner, z.name) }); }
    }
    let mut kopie = kopieren(&mut SdKarte::neu(&mut lader.sitzung), a.ordner, a.name, a.daten, a.ersetzen, fortschritt)?;
    if let Some(z) = &a.zweite {
        kopie.zweite = Some(Box::new(kopieren(&mut SdKarte::neu(&mut lader.sitzung), a.ordner, z.name, z.daten, z.ersetzen, fortschritt).map_err(laufwerk9)?));
    }
    if a.einhaengen {
        if let Some(z) = &a.zweite { einhaengen(&mut lader.sitzung, a.ordner, z.name, 9).map_err(|e| laufwerk9(e.into()))?; }
        einhaengen(&mut lader.sitzung, a.ordner, a.name, 8)?;
    }
    match a.programm {
        Some((prg, run)) => { lader.sitzung.zeiten = Zeiten::default(); lader.programm(prg, run)?; }
        None => nach_basic(lader)?,
    }
    Ok(kopie)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn namen_fuer_die_karte() {
        assert_eq!(sd_name("demo.d81"), "DEMO.D81");
        assert_eq!(sd_name("A_b-1.D81"), "A_B-1.D81");
        let lang = sd_name("hello_disk.d81");
        assert!(lang.starts_with("HELL") && lang.len() == 12 && lang.ends_with(".D81"), "{lang}");
        assert_eq!(lang, sd_name("HELLO_DISK.d81"), "bei jedem Lauf derselbe");
        assert_ne!(lang, sd_name("hello_disk2.d81"));
        assert!(sd_name("mein spiel.d81").starts_with("MEIN"));
        assert!(sd_name("äöü.d81").starts_with("DISK"));
        assert_ne!(sd_name("a b.d81"), sd_name("ab.d81"));
    }
    #[test] fn nur_passende_laenge_und_nie_das_systemabbild() {
        assert!(pruefen("DEMO.D81", &vec![0; D81_LAENGE]).is_ok());
        assert!(pruefen("DEMO.D81", &vec![0; D64_LAENGE]).is_err());
        assert!(pruefen("DEMO.D64", &vec![0; D64_LAENGE]).is_ok());
        assert!(pruefen("DEMO.D64", &vec![0; D81_LAENGE]).is_err());
        // mit Fehlerbytes oder 40 Spuren: abgelehnt
        for n in [175_531, 196_608, 197_376] { assert!(pruefen("DEMO.D64", &vec![0; n]).is_err(), "{n}"); }
        assert!(pruefen(&sd_name("mega65.d81"), &vec![0; D81_LAENGE]).is_err());
    }
    #[test] fn d64_behaelt_seine_endung() {
        assert_eq!(sd_name("demo.d64"), "DEMO.D64");
        let lang = sd_name("hello_disk.d64");
        assert!(lang.starts_with("HELL") && lang.ends_with(".D64") && lang.len() == 12, "{lang}");
        // derselbe Stamm, andere Art: zwei verschiedene Dateien auf der Karte
        assert_ne!(sd_name("demo.d64"), sd_name("demo.d81"));
    }
}
