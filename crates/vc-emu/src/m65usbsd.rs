// SPDX-License-Identifier: GPL-3.0-or-later
//! Diskettenabbilder über **USB** (serieller Monitor) auf die SD-Karte eines MEGA65 legen und einhängen. Ein eigenes Hilfsprogramm
//! (`data/mega65/usb/sdhelfer.asm`) wird nach `$1800` geschrieben und aus BASIC mit `SYS` gestartet; je Auftrag schreibt der PC eine
//! Anfrage in den Speicher und liest die Antwort. Das Dateisystem liegt auf dem PC ([`crate::fat32`]), Planung, Bestätigung vor dem
//! Ersetzen und Rücklesen sind dieselben wie über Ethernet ([`crate::m65sd::kopieren`]). Vom Netzwerkweg ([`crate::m65eth`]) wird
//! nichts benutzt und kein Zustand geteilt.
//!
//! **UNGEPRÜFT:** nur gegen nachgebildete Geräte und in Xemu getestet, nicht an einem MEGA65 (`docs/handpruefung-mega65-d64-usb.md`).
use crate::fat32::{Sektoren, SEKTOR};
use crate::m65sd::{self, Fehler, Kopie, Zweite};
use std::time::{Duration, Instant};
use vc_i18n::t;

/// Das übersetzte Hilfsprogramm; ein Test in `vc-cli` prüft, dass es zur Quelle passt
pub const CODE: &[u8] = include_bytes!("../usb/sdhelfer.bin");
/// Lagen im Speicher (Bank 0), gleich den Konstanten der Quelle
pub const ADR_CODE: u32 = 0x1800;
pub const ADR_NAME: u32 = 0x1C00;
/// Zahl der Ordnerebenen zum Einhängen (0: oberste Ebene)
pub const ADR_ORDNER_ZAHL: u32 = 0x1C10;
/// je Ebene 16 Byte, dahinter als letzter Platz noch einmal der Dateiname
pub const ADR_ORDNER: u32 = 0x1C80;
pub const ADR_KENNUNG: u32 = 0x1C40;
pub const ADR_ANFRAGE: u32 = 0x1C50;
pub const ADR_BEREICH: u32 = 0x1C60;
pub const ADR_ANTWORT: u32 = 0x1C70;
pub const ADR_PUFFER: u32 = 0x1D00;
pub const KENNUNG: &[u8; 4] = b"VCSD";
pub mod befehl {
    pub const LESEN: u8 = 1;
    pub const SCHREIBEN: u8 = 2;
    pub const EINHAENGEN: u8 = 3;
    pub const ENDE: u8 = 4;
    pub const FUELLEN: u8 = 5;
    /// Einhängen in Laufwerk 1 (Einheit 9)
    pub const EINHAENGEN9: u8 = 6;
}
/// BASIC 65: Zeilennummer (`$FF` oben = Direktmodus), Tastaturpuffer und Zahl der Zeichen darin
const CURLIN: u32 = 0x39;
const KEYD: u32 = 0x2B0;
const NDX: u32 = 0xD0;
/// Höchstens 10 Zeichen fasst der Tastaturpuffer
const STARTZEILE: &[u8] = b"SYS6144:\r";

/// Zugriff auf den Speicher des MEGA65 über den Monitor (28-Bit-Adressen)
pub trait Monitor {
    fn lesen(&mut self, adresse: u32, laenge: usize) -> Result<Vec<u8>, String>;
    fn schreiben(&mut self, adresse: u32, daten: &[u8]) -> Result<(), String>;
}

/// Fristen (im Test kurz)
#[derive(Clone, Copy, Debug)]
pub struct Fristen {
    /// bis sich das Hilfsprogramm nach `SYS` meldet
    pub start: Duration,
    /// je Auftrag (das Gerät wartet selbst einige Sekunden auf die Karte)
    pub auftrag: Duration,
}
impl Default for Fristen {
    fn default() -> Fristen { Fristen { start: Duration::from_secs(4), auftrag: Duration::from_secs(8) } }
}

/// Summe und Summe der Summen (je modulo 256), wie das Hilfsprogramm sie nachrechnet
pub fn pruefsumme(daten: &[u8]) -> [u8; 2] { crate::m65eth::ethlet::pruefsumme(daten) }

/// Antwortblock
struct Antwort { ergebnis: u8, summe: [u8; 2], gleich: bool, wert: u8, hyppo: u8 }

/// Die SD-Karte eines MEGA65 über das laufende Hilfsprogramm
pub struct UsbKarte<'a, M: Monitor> {
    m: &'a mut M,
    folge: u8,
    bereich: Option<(u32, u32)>,
    bereich_gesendet: bool,
    laeuft: bool,
    fristen: Fristen,
    /// Zustandsbyte `$D680` der letzten Antwort
    pub zustand: u8,
}

impl<'a, M: Monitor> UsbKarte<'a, M> {
    /// Hilfsprogramm laden und starten. BASIC muss am Prompt stehen und der Tastaturpuffer leer sein, sonst wird nichts geschrieben.
    pub fn starten(m: &'a mut M, fristen: Fristen) -> Result<UsbKarte<'a, M>, String> {
        let zeile = m.lesen(CURLIN, 2)?;
        let tasten = m.lesen(NDX, 1)?;
        if zeile.get(1) != Some(&0xFF) || tasten.first() != Some(&0) { return Err(t!("emu-m65usbsd-nicht-am-prompt")); }
        let mut k = UsbKarte { m, folge: 0, bereich: None, bereich_gesendet: false, laeuft: false, fristen, zustand: 0 };
        // Läuft von einem abgebrochenen Versuch noch eines, beendet es sich zuerst
        if k.m.lesen(ADR_KENNUNG, 4)? == KENNUNG {
            k.folge = k.m.lesen(ADR_ANTWORT, 1)?.first().copied().unwrap_or(0);
            k.fristen.auftrag = Duration::from_millis(500);
            let _ = k.auftrag(befehl::ENDE, 0, [0; 2], 0);
            k.fristen.auftrag = fristen.auftrag;
            k.folge = 0;
        }
        k.m.schreiben(ADR_CODE, CODE)?;
        if k.m.lesen(ADR_CODE, CODE.len())? != CODE { return Err(t!("emu-m65usbsd-laden")); }
        k.m.schreiben(ADR_KENNUNG, &[0; 64])?;          // Kennung, Anfrage, Bereich und Antwort löschen
        k.m.schreiben(KEYD, STARTZEILE)?;
        k.m.schreiben(NDX, &[STARTZEILE.len() as u8])?;
        let bis = Instant::now() + k.fristen.start;
        loop {
            if k.m.lesen(ADR_KENNUNG, 4)? == KENNUNG { break; }
            if Instant::now() > bis {
                let _ = k.m.schreiben(NDX, &[0]);        // die Zeile soll nicht später noch ankommen
                return Err(t!("emu-m65usbsd-startet-nicht"));
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        k.laeuft = true;
        Ok(k)
    }

    /// Einen Auftrag stellen und die Antwort mit derselben Folgenummer abwarten
    fn auftrag(&mut self, was: u8, sektor: u32, summe: [u8; 2], fuell: u8) -> Result<Antwort, String> {
        self.folge = if self.folge == 255 { 1 } else { self.folge + 1 };
        let mut a = [0u8; 13];
        a[0..4].copy_from_slice(&sektor.to_le_bytes());
        a[4..8].copy_from_slice(&(!sektor).to_le_bytes());
        a[8..10].copy_from_slice(&summe);
        a[10] = was; a[11] = fuell; a[12] = self.folge;   // die Folgenummer steht zuletzt: erst dann greift das Gerät zu
        self.m.schreiben(ADR_ANFRAGE, &a)?;
        let bis = Instant::now() + self.fristen.auftrag;
        loop {
            let r = self.m.lesen(ADR_ANTWORT, 8)?;
            if r.len() >= 8 && r[0] == self.folge {
                self.zustand = r[2];
                return Ok(Antwort { ergebnis: r[1], summe: [r[3], r[4]], gleich: r[5] == 1, wert: r[6], hyppo: r[7] });
            }
            if Instant::now() > bis { self.laeuft = false; return Err(t!("emu-m65usbsd-keine-antwort")); }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn pruefen(&self, a: &Antwort, sektor: u32) -> Result<(), String> {
        if a.ergebnis == 0 { return Ok(()); }
        Err(t!("emu-m65sd-geraet", grund = m65sd::grund(a.ergebnis), sektor = sektor.to_string()))
    }

    /// Ein Abbild aus dem Ordner `ordner` (leer = oberste Ebene) über den Hypervisor in Laufwerk 8 oder 9 einhängen
    pub fn einhaengen(&mut self, ordner: &[String], name: &str, laufwerk: u8) -> Result<(), String> {
        m65sd::einhaengen_pruefen(ordner, name)?;
        let feld = |s: &str| { let mut f = [0u8; 16]; f[..s.len()].copy_from_slice(s.as_bytes()); f };
        self.m.schreiben(ADR_NAME, &feld(name))?;
        if !ordner.is_empty() {
            let plaetze: Vec<u8> = ordner.iter().map(String::as_str).chain([name]).flat_map(feld).collect();
            self.m.schreiben(ADR_ORDNER, &plaetze)?;
        }
        self.m.schreiben(ADR_ORDNER_ZAHL, &[ordner.len() as u8])?;
        let a = self.auftrag(if laufwerk == 9 { befehl::EINHAENGEN9 } else { befehl::EINHAENGEN }, 0, [0; 2], 0)?;
        match a.ergebnis {
            0 => Ok(()),
            6 => Err(m65sd::einhaenge_fehler(&m65sd::mit_ordner(ordner, name), a.hyppo)),
            7 => Err(m65sd::ordner_fehler(ordner, a.hyppo)),
            _ => Err(t!("emu-m65usbsd-keine-antwort")),
        }
    }

    /// Das Hilfsprogramm kehrt ins BASIC zurück
    pub fn beenden(&mut self) -> Result<(), String> {
        if !self.laeuft { return Ok(()); }
        self.laeuft = false;
        self.auftrag(befehl::ENDE, 0, [0; 2], 0).map(|_| ())
    }
}

impl<M: Monitor> Drop for UsbKarte<'_, M> {
    /// Nach einem Fehler möglichst zurück ins BASIC; antwortet niemand, endet das Programm nach rund einer Minute selbst
    fn drop(&mut self) {
        if self.laeuft { self.fristen.auftrag = Duration::from_millis(500); let _ = self.beenden(); }
    }
}

impl<M: Monitor> Sektoren for UsbKarte<'_, M> {
    fn lesen(&mut self, erster: u32, anzahl: u32) -> Result<Vec<u8>, String> {
        let ende = erster.checked_add(anzahl).ok_or_else(|| t!("emu-m65sd-bereich", sektor = erster.to_string()))?;
        let mut alles = Vec::with_capacity(anzahl as usize * SEKTOR);
        for s in erster..ende {
            let a = self.auftrag(befehl::LESEN, s, [0; 2], 0)?;
            self.pruefen(&a, s)?;
            let daten = if a.gleich { vec![a.wert; SEKTOR] } else { self.m.lesen(ADR_PUFFER, SEKTOR)? };
            // die serielle Leitung hat keine eigene Prüfsumme: ein falsch gelesener Sektor darf die Planung nicht leiten
            if daten.len() != SEKTOR || pruefsumme(&daten) != a.summe { return Err(t!("emu-m65usbsd-uebertragung", sektor = s.to_string())); }
            alles.extend(daten);
        }
        Ok(alles)
    }
    fn schreiben(&mut self, sektor: u32, daten: &[u8]) -> Result<(), String> {
        let verweigert = || t!("emu-m65sd-bereich", sektor = sektor.to_string());
        let (von, bis) = self.bereich.ok_or_else(verweigert)?;
        if sektor == 0 || sektor < von || sektor > bis || daten.len() != SEKTOR { return Err(verweigert()); }
        if !self.bereich_gesendet {
            let mut b = [0u8; 8];
            b[0..4].copy_from_slice(&von.to_le_bytes());
            b[4..8].copy_from_slice(&bis.to_le_bytes());
            self.m.schreiben(ADR_BEREICH, &b)?;
            self.bereich_gesendet = true;
        }
        let summe = pruefsumme(daten);
        // viele Sektoren eines Abbilds sind leer: dann füllt das Gerät den Puffer selbst
        let gleich = daten.iter().all(|x| *x == daten[0]);
        let a = if gleich {
            self.auftrag(befehl::FUELLEN, sektor, summe, daten[0])?
        } else {
            self.m.schreiben(ADR_PUFFER, daten)?;
            self.auftrag(befehl::SCHREIBEN, sektor, summe, 0)?
        };
        self.pruefen(&a, sektor)
    }
    fn freigeben(&mut self, erster: u32, letzter: u32) { self.bereich = Some((erster, letzter)); self.bereich_gesendet = false; }
}

/// Was mit einem Abbild geschehen soll
pub struct Auftrag<'a> {
    /// Ordner auf der Karte ([`m65sd::ordner_aus`]) für alle Abbilder; leer = oberste Ebene
    pub ordner: &'a [String],
    /// Name auf der Karte ([`m65sd::sd_name`])
    pub name: &'a str,
    pub daten: &'a [u8],
    /// Der Nutzer hat bestätigt, dass eine abweichende Datei `name` auf der Karte ersetzt wird
    pub ersetzen: bool,
    /// Zweite Diskette: wird mitkopiert und in Laufwerk 9 eingehängt
    pub zweite: Option<Zweite<'a>>,
}

/// Hilfsprogramm starten, kopieren, einhängen, zurück ins BASIC. Das Programm im Speicher des MEGA65 lädt danach der Aufrufer.
pub fn diskette<M: Monitor>(m: &mut M, a: &Auftrag, fristen: Fristen, fortschritt: &mut dyn FnMut(u32, u32)) -> Result<Kopie, Fehler> {
    m65sd::pruefen(a.name, a.daten)?;
    if let Some(z) = &a.zweite { m65sd::pruefen(z.name, z.daten).map_err(|e| m65sd::laufwerk9(e.into()))?; }
    let mut karte = UsbKarte::starten(m, fristen)?;
    if let Some(z) = &a.zweite {
        m65sd::ordner_pruefen(&mut karte, a.ordner)?;
        if m65sd::abweichend(&mut karte, a.ordner, z.name, z.daten).map_err(m65sd::laufwerk9)? && !z.ersetzen { return Err(Fehler::Verschieden { name: m65sd::mit_ordner(a.ordner, z.name) }); }
    }
    let mut kopie = m65sd::kopieren(&mut karte, a.ordner, a.name, a.daten, a.ersetzen, fortschritt)?;
    if let Some(z) = &a.zweite {
        kopie.zweite = Some(Box::new(m65sd::kopieren(&mut karte, a.ordner, z.name, z.daten, z.ersetzen, fortschritt).map_err(m65sd::laufwerk9)?));
        karte.einhaengen(a.ordner, z.name, 9).map_err(|e| m65sd::laufwerk9(e.into()))?;
    }
    karte.einhaengen(a.ordner, a.name, 8)?;
    karte.beenden()?;
    Ok(kopie)
}
