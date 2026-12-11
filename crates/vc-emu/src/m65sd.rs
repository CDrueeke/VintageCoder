// SPDX-License-Identifier: GPL-3.0-or-later
//! Diskettenabbilder über Ethernet auf die SD-Karte eines MEGA65 legen und einhängen, ohne Fremdwerkzeuge und ohne ein dauerhaftes
//! Hilfsprogramm auf dem Gerät: Jedes Paket ist ein Ethlet, das **einen** Sektor liest oder schreibt (`ETHLOAD.M65` bleibt aktiv).
//! Das Dateisystem liegt auf dem PC ([`crate::fat32`]); das Einhängen übernimmt der Hypervisor des MEGA65.
//!
//! **UNGEPRÜFT:** nur gegen nachgebildete Geräte und Abbilder getestet, nicht an einem MEGA65 (Handprüfung `docs/handpruefung-mega65-sd.md`).
use crate::fat32::{self, Sektoren, SEKTOR};
use crate::m65eth::{ethlet, Lader, Sitzung, Strecke, Zeiten};
use std::time::Duration;
use vc_i18n::t;

/// Länge eines D81-Abbilds (1581)
pub const D81_LAENGE: usize = 819_200;
/// Abbilder, die zum MEGA65 selbst gehören und nie ersetzt werden
const GESCHUETZT: [&str; 1] = ["MEGA65.D81"];

/// Zeiten für Sektorzugriffe: das Gerät wartet selbst einige Sekunden auf die Karte. Kleines Fenster, weil das Gerät nur wenige
/// Empfangspuffer hat; geschrieben wird immer einzeln.
pub const SD_ZEITEN: Zeiten = Zeiten { frist: Duration::from_millis(700), versuche: 8, fenster: 2 };

/// Name auf der SD-Karte: 8.3 in Großbuchstaben, denn nur so findet der Hypervisor die Datei. Passt der Name nicht, entsteht aus
/// seinem Anfang und einer Kennzahl über den ganzen Namen ein kurzer, der bei jedem Lauf derselbe ist.
pub fn sd_name(datei: &str) -> String {
    let gross = datei.to_uppercase();
    let stamm = gross.strip_suffix(".D81").unwrap_or(&gross);
    let erlaubt = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_' || c == '-';
    if !stamm.is_empty() && stamm.len() <= 8 && stamm.chars().all(erlaubt) { return format!("{stamm}.D81"); }
    let kennzahl = stamm.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193));
    let anfang: String = stamm.chars().filter(|c| erlaubt(*c)).take(4).collect();
    format!("{}{:04X}.D81", if anfang.is_empty() { "DISK".to_string() } else { anfang }, (kennzahl ^ (kennzahl >> 16)) & 0xFFFF)
}

/// Darf ein Abbild unter diesem Namen und mit diesem Inhalt auf die Karte?
pub fn pruefen(name: &str, daten: &[u8]) -> Result<(), String> {
    if daten.len() != D81_LAENGE { return Err(t!("emu-m65sd-keine-d81", name = name)); }
    if GESCHUETZT.contains(&name) { return Err(t!("emu-m65sd-geschuetzt", name = name)); }
    Ok(())
}

fn grund(ergebnis: u8) -> String {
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
pub struct Kopie { pub name: String, pub neu: bool, pub geschrieben: u32, pub unveraendert: u32 }

/// Warum nichts bzw. nicht alles geschehen ist
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fehler {
    /// Auf der Karte liegt `name` schon mit anderem Inhalt, und Ersetzen wurde nicht bestätigt. **Es wurde nichts geschrieben.**
    Verschieden { name: String },
    /// Ob `name` schon auf der Karte liegt, lässt sich nicht prüfen (Fremdwerkzeuge), und das Überschreiben wurde nicht bestätigt.
    /// **Es wurde nichts geschrieben.**
    Ungeprueft { name: String },
    Sonst(String),
}
impl From<String> for Fehler { fn from(s: String) -> Fehler { Fehler::Sonst(s) } }
impl std::fmt::Display for Fehler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self { Fehler::Verschieden { name } => f.write_str(&t!("emu-m65sd-verschieden", name = name)), Fehler::Ungeprueft { name } => f.write_str(&t!("emu-m65sd-ungeprueft-ersetzen", name = name)), Fehler::Sonst(s) => f.write_str(s) }
    }
}

/// Abbild `daten` unter `name` (siehe [`sd_name`]) ins Stammverzeichnis legen. Erst wird nur gelesen und geplant, dann geschrieben;
/// jeder geschriebene Sektor wird zurückgelesen und verglichen. Liegt die Datei schon da: bei gleichem Inhalt wird nichts
/// geschrieben, bei anderem nur mit `ersetzen` (ausdrückliche Bestätigung des Nutzers), sonst [`Fehler::Verschieden`].
pub fn kopieren(d: &mut dyn Sektoren, name: &str, daten: &[u8], ersetzen: bool, fortschritt: &mut dyn FnMut(u32, u32)) -> Result<Kopie, Fehler> {
    pruefen(name, daten)?;
    let v = fat32::oeffnen(d)?;
    let plan = fat32::planen(d, &v, name, daten.len() as u32)?;
    if !plan.neu && !ersetzen {
        // auf der Karte können Spielstände und eigene Dateien im Abbild liegen
        if fat32::vergleichen(d, &plan, daten)? != 0 { return Err(Fehler::Verschieden { name: name.into() }); }
        return Ok(Kopie { name: name.into(), neu: false, geschrieben: 0, unveraendert: daten.len().div_ceil(SEKTOR) as u32 });
    }
    let z = fat32::ausfuehren(d, &v, &plan, daten, fortschritt)?;
    Ok(Kopie { name: name.into(), neu: plan.neu, geschrieben: z.geschrieben, unveraendert: z.unveraendert })
}

/// Ein Abbild aus dem Stammverzeichnis über den Hypervisor in Laufwerk 0 einhängen
pub fn einhaengen<S: Strecke>(sitzung: &mut Sitzung<S>, name: &str) -> Result<(), String> {
    if name.is_empty() || name.len() > 12 || !name.is_ascii() || name.contains(['/', '\0']) { return Err(t!("emu-m65sd-name-ungueltig", name = name)); }
    sitzung.zeiten = Zeiten { frist: Duration::from_secs(3), versuche: 3, fenster: 1 };
    let f = sitzung.naechste_folge();
    let mut p = ethlet::einhaengen(name);
    p[ethlet::FOLGE..ethlet::FOLGE + 2].copy_from_slice(&f.to_le_bytes());
    let gesendet = p.clone();
    let a = sitzung.fenster_roh(&[(f, p)], &|a, _, _| a.len() == ethlet::NUTZTEIL && a[..ethlet::SD_ERGEBNIS] == gesendet[..ethlet::SD_ERGEBNIS])?;
    match a[0][ethlet::SD_ERGEBNIS] {
        0 => Ok(()),
        _ => {
            let code = a[0][ethlet::EINHAENGEN_FEHLER];
            let was = match code {
                0x88 => t!("emu-m65sd-hyppo-nicht-gefunden"),
                0x8A => t!("emu-m65sd-hyppo-laenge"),
                0x8B => t!("emu-m65sd-hyppo-zerstueckelt"),
                0x8F => t!("emu-m65sd-hyppo-doppelt"),
                _ => t!("emu-m65sd-hyppo-sonst"),
            };
            Err(t!("emu-m65sd-einhaengen", name = name, code = format!("${code:02X}"), grund = was))
        }
    }
}

/// Zurück ins BASIC (Kaltstart ohne Hardware-Reset, das eingehängte Abbild bleibt): leeres Programm an `$2001`, dann der BASIC-Start-Ethlet
pub fn nach_basic<S: Strecke>(lader: &mut Lader<S>) -> Result<(), String> {
    lader.sitzung.zeiten = Zeiten::default();
    lader.schreiben(ethlet::BASIC65_START as u32, &[0; 4])?;
    lader.basicstart(ethlet::BASIC65_START + 2, false)
}

/// Was mit einem Diskettenabbild geschehen soll
pub struct Auftrag<'a> {
    /// Name auf der Karte ([`sd_name`])
    pub name: &'a str,
    pub daten: &'a [u8],
    pub einhaengen: bool,
    /// Danach dieses PRG laden; `true`: auch starten
    pub programm: Option<(&'a [u8], bool)>,
    /// Der Nutzer hat bestätigt, dass eine abweichende Datei `name` auf der Karte ersetzt wird
    pub ersetzen: bool,
}

/// Der ganze Ablauf in einer Verbindung zu `ETHLOAD.M65`: kopieren, einhängen, dann das Programm laden oder zurück ins BASIC
pub fn diskette<S: Strecke>(lader: &mut Lader<S>, a: &Auftrag, fortschritt: &mut dyn FnMut(u32, u32)) -> Result<Kopie, Fehler> {
    pruefen(a.name, a.daten)?;
    if a.programm.map_or(false, |p| p.0.len() < 3) { return Err(Fehler::Sonst(t!("emu-m65eth-prg-zu-kurz"))); }
    lader.sitzung.zeiten = SD_ZEITEN;
    let kopie = kopieren(&mut SdKarte::neu(&mut lader.sitzung), a.name, a.daten, a.ersetzen, fortschritt)?;
    if a.einhaengen { einhaengen(&mut lader.sitzung, a.name)?; }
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
    #[test] fn nur_d81_und_nie_das_systemabbild() {
        assert!(pruefen("DEMO.D81", &vec![0; D81_LAENGE]).is_ok());
        assert!(pruefen("DEMO.D81", &vec![0; 174_848]).is_err());
        assert!(pruefen(&sd_name("mega65.d81"), &vec![0; D81_LAENGE]).is_err());
    }
}
