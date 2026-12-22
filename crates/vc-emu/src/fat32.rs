// SPDX-License-Identifier: GPL-3.0-or-later
//! Genau so viel FAT32, wie nötig ist, um ein Diskettenabbild ins Stammverzeichnis oder einen **vorhandenen** Ordner der SD-Karte eines
//! MEGA65 zu legen, über eine Sektor-Schnittstelle ([`Sektoren`]). Ordner werden nie angelegt, verlängert oder gelöscht. Bewusst keine allgemeine Dateisystembibliothek: Ein D81 muss **zusammenhängend** liegen (sonst
//! hängt der MEGA65 es nicht ein), Dateien findet sein Hypervisor nur über den **8.3-Namen**, und jeder geschriebene Sektor soll
//! vorhersehbar sein.
//!
//! Es gibt nur zwei Arten zu schreiben:
//! 1. **Neue Datei:** freie, zusammenhängende Cluster füllen, dann beide FATs, dann ein freier Verzeichniseintrag, zuletzt der
//!    Zähler im FSInfo-Sektor.
//! 2. **Vorhandene Datei gleichen Namens, gleicher Größe, zusammenhängend:** nur die Datensektoren, die sich unterscheiden. FAT und
//!    Verzeichnis bleiben unberührt. Ob ersetzt werden darf, entscheidet der Aufrufer (`m65sd::kopieren` nur mit Bestätigung).
//!
//! **Nach einem Abbruch** (Netz, Strom, Reset) kann bei einer neuen Datei Folgendes zurückbleiben:
//! - beim Füllen der Datensektoren: nichts, die Cluster gelten noch als frei;
//! - **während der FATs** (FAT 1 schon geschrieben, FAT 2 noch nicht ganz): FAT 1 und FAT 2 sind verschieden. Spätere Läufe, die diese
//!   FAT-Sektoren brauchen, brechen mit „FAT 1 und FAT 2 sind verschieden“ ab und schreiben nichts. Repariert wird nicht von hier aus,
//!   sondern am PC (`chkdsk /f`, Festplattendienstprogramm „Erste Hilfe“ bzw. `fsck_msdos`, `fsck.vfat`);
//! - zwischen FATs und Verzeichniseintrag: belegte, aber unbenutzte Cluster (dieselben Werkzeuge räumen sie auf).
//! Beim Ersetzen kann die Datei halb alt, halb neu sein; ein neuer Lauf (wieder mit Bestätigung) vollendet das.
//!
//! In allen anderen Fällen wird abgebrochen. Nie geschrieben werden Sektor 0 (Partitionstabelle), andere Partitionen und der
//! Startsektor der FAT32-Partition samt Reserve (ausgenommen FSInfo). Jeder geschriebene Sektor wird zurückgelesen und verglichen.
use std::collections::BTreeMap;
use vc_i18n::t;

/// Länge eines Sektors
pub const SEKTOR: usize = 512;
const EINTRAEGE_JE_SEKTOR: u32 = 128;
const ENDE: u32 = 0x0FFF_FFF8;
/// So viele Sektoren werden beim Lesen am Stück verlangt
const STAPEL: u32 = 8;

/// Zugriff auf die Sektoren eines Datenträgers (MEGA65 über Ethernet im Betrieb, ein Abbild in den Tests)
pub trait Sektoren {
    /// `anzahl` Sektoren ab `erster` (Länge der Antwort: `anzahl * 512`)
    fn lesen(&mut self, erster: u32, anzahl: u32) -> Result<Vec<u8>, String>;
    /// Einen Sektor schreiben (`daten`: 512 Byte)
    fn schreiben(&mut self, sektor: u32, daten: &[u8]) -> Result<(), String>;
    /// Schreibbereich festlegen (beide Grenzen eingeschlossen); ohne Freigabe darf nicht geschrieben werden
    fn freigeben(&mut self, erster: u32, letzter: u32);
}

/// Eintrag der Partitionstabelle
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Partition { pub typ: u8, pub start: u32, pub sektoren: u32 }

/// Vermessung der FAT32-Partition (alle Sektornummern gelten für die ganze Karte)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Datentraeger {
    pub start: u32,
    pub sektoren: u32,
    pub je_cluster: u32,
    pub fat_start: u32,
    pub fat_sektoren: u32,
    pub daten_start: u32,
    /// Anzahl der Cluster; gültige Nummern sind 2 bis `cluster + 1`
    pub cluster: u32,
    pub wurzel: u32,
    pub fsinfo: Option<u32>,
}

impl Datentraeger {
    fn sektor_von(&self, cluster: u32) -> u32 { self.daten_start + (cluster - 2) * self.je_cluster }
    fn gueltig(&self, cluster: u32) -> bool { cluster >= 2 && cluster < self.cluster + 2 }
    /// Darf `sektor` geschrieben werden? Nur FSInfo, die beiden FATs und der Datenbereich.
    pub fn schreibbar(&self, sektor: u32) -> bool {
        sektor != 0 && sektor != self.start && (Some(sektor) == self.fsinfo
            || (sektor >= self.fat_start && sektor < self.daten_start + self.cluster * self.je_cluster))
    }
}

fn u16le(b: &[u8], o: usize) -> u32 { u16::from_le_bytes([b[o], b[o + 1]]) as u32 }
fn u32le(b: &[u8], o: usize) -> u32 { u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) }

/// Die belegten Einträge der Partitionstabelle in Sektor 0
pub fn partitionen(mbr: &[u8]) -> Result<Vec<Partition>, String> {
    if mbr.len() < SEKTOR || mbr[510] != 0x55 || mbr[511] != 0xAA { return Err(t!("emu-m65sd-keine-partitionstabelle")); }
    let mut v = vec![];
    for i in 0..4 {
        let e = &mbr[0x1BE + 16 * i..0x1BE + 16 * i + 16];
        if e[0] != 0 && e[0] != 0x80 { return Err(t!("emu-m65sd-keine-partitionstabelle")); }
        let p = Partition { typ: e[4], start: u32le(e, 8), sektoren: u32le(e, 12) };
        if p.typ != 0 && p.sektoren != 0 { v.push(p); }
    }
    Ok(v)
}

fn ungeeignet(grund: &str) -> String { t!("emu-m65sd-dateisystem", grund = grund) }
fn kaputt(grund: &str) -> String { t!("emu-m65sd-fat-kaputt", grund = grund) }

/// Liest Partitionstabelle und Startsektor und prüft, dass genau eine unterstützte FAT32-Partition da ist
pub fn oeffnen(d: &mut dyn Sektoren) -> Result<Datentraeger, String> {
    let mbr = d.lesen(0, 1)?;
    let alle = partitionen(&mbr)?;
    let fat: Vec<Partition> = alle.iter().copied().filter(|p| p.typ == 0x0B || p.typ == 0x0C).collect();
    if fat.len() != 1 { return Err(t!("emu-m65sd-partition-anzahl", n = fat.len())); }
    let p = fat[0];
    let ende = p.start.checked_add(p.sektoren).ok_or_else(|| ungeeignet("MBR"))?;
    if p.start == 0 { return Err(ungeeignet("MBR")); }
    for a in alle.iter().filter(|a| **a != p) {
        if (a.start as u64) < ende as u64 && (p.start as u64) < a.start as u64 + a.sektoren as u64 { return Err(ungeeignet("MBR overlap")); }
    }
    let b = d.lesen(p.start, 1)?;
    if b[510] != 0x55 || b[511] != 0xAA { return Err(ungeeignet("BPB 55AA")); }
    if u16le(&b, 11) != SEKTOR as u32 { return Err(ungeeignet("bytes/sector")); }
    let je_cluster = b[13] as u32;
    if je_cluster == 0 || !je_cluster.is_power_of_two() { return Err(ungeeignet("sectors/cluster")); }
    let reserviert = u16le(&b, 14);
    if reserviert == 0 || b[16] != 2 { return Err(ungeeignet("FATs")); }
    if u16le(&b, 17) != 0 || u16le(&b, 19) != 0 || u16le(&b, 22) != 0 { return Err(ungeeignet("FAT12/16")); }
    let gesamt = u32le(&b, 32);
    let fat_sektoren = u32le(&b, 36);
    if u16le(&b, 40) & 0x80 != 0 { return Err(ungeeignet("FAT mirroring off")); }
    if u16le(&b, 42) != 0 { return Err(ungeeignet("version")); }
    if gesamt == 0 || gesamt > p.sektoren || fat_sektoren == 0 { return Err(ungeeignet("size")); }
    let vor_daten = reserviert as u64 + 2 * fat_sektoren as u64;
    if vor_daten >= gesamt as u64 { return Err(ungeeignet("size")); }
    let cluster = (gesamt - vor_daten as u32) / je_cluster;
    if cluster < 65525 || cluster > 0x0FFF_FFF0 { return Err(ungeeignet("FAT12/16")); }
    if (fat_sektoren as u64) * (EINTRAEGE_JE_SEKTOR as u64) < cluster as u64 + 2 { return Err(ungeeignet("FAT size")); }
    let wurzel = u32le(&b, 44);
    let info = u16le(&b, 48);
    let mut v = Datentraeger {
        start: p.start, sektoren: gesamt, je_cluster, fat_start: p.start + reserviert, fat_sektoren,
        daten_start: p.start + vor_daten as u32, cluster, wurzel, fsinfo: None,
    };
    if !v.gueltig(wurzel) { return Err(ungeeignet("root")); }
    if info != 0 && info < reserviert {
        let s = d.lesen(p.start + info, 1)?;
        if u32le(&s, 0) == 0x4161_5252 && u32le(&s, 484) == 0x6141_7272 && u32le(&s, 508) == 0xAA55_0000 { v.fsinfo = Some(p.start + info); }
    }
    Ok(v)
}

/// Zwischenspeicher der ersten FAT
#[derive(Default)]
struct Fat { puffer: BTreeMap<u32, Vec<u8>> }
impl Fat {
    fn eintrag(&mut self, d: &mut dyn Sektoren, v: &Datentraeger, cluster: u32) -> Result<u32, String> {
        let s = cluster / EINTRAEGE_JE_SEKTOR;
        if !self.puffer.contains_key(&s) {
            let n = STAPEL.min(v.fat_sektoren - s);
            let b = d.lesen(v.fat_start + s, n)?;
            for i in 0..n { self.puffer.insert(s + i, b[i as usize * SEKTOR..(i as usize + 1) * SEKTOR].to_vec()); }
        }
        Ok(u32le(&self.puffer[&s], (cluster % EINTRAEGE_JE_SEKTOR) as usize * 4) & 0x0FFF_FFFF)
    }
    fn kette(&mut self, d: &mut dyn Sektoren, v: &Datentraeger, erster: u32, hoechstens: u32) -> Result<Vec<u32>, String> {
        let mut k = vec![];
        let mut c = erster;
        loop {
            if !v.gueltig(c) || k.len() as u32 >= hoechstens { return Err(kaputt("cluster chain")); }
            k.push(c);
            c = self.eintrag(d, v, c)?;
            if c >= ENDE { return Ok(k); }
        }
    }
    /// Beide FATs müssen in den Sektoren gleich sein, die die Cluster `erster..erster+anzahl` betreffen
    fn kopien_gleich(&mut self, d: &mut dyn Sektoren, v: &Datentraeger, erster: u32, anzahl: u32) -> Result<(), String> {
        for s in erster / EINTRAEGE_JE_SEKTOR..=(erster + anzahl - 1) / EINTRAEGE_JE_SEKTOR {
            let eins = d.lesen(v.fat_start + s, 1)?;
            let zwei = d.lesen(v.fat_start + v.fat_sektoren + s, 1)?;
            if eins != zwei { return Err(t!("emu-m65sd-fat-ungleich")); }
        }
        Ok(())
    }
}

/// Ein Eintrag eines Verzeichnisses
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Eintrag {
    /// 8.3-Name, wie ihn der Hypervisor sieht (z. B. `MEGA65.D81`)
    pub name: String,
    /// Langer Name, falls vorhanden
    pub lang: Option<String>,
    pub attribute: u8,
    pub cluster: u32,
    pub groesse: u32,
}

/// Roher Verzeichnisplatz: Sektor, Lage darin, 32 Byte
struct Platz { sektor: u32, lage: usize, roh: [u8; 32] }

fn verzeichnis_plaetze(d: &mut dyn Sektoren, v: &Datentraeger, fat: &mut Fat, anfang: u32) -> Result<Vec<Platz>, String> {
    let kette = fat.kette(d, v, anfang, 2048)?;
    let mut plaetze = vec![];
    for c in kette {
        let erster = v.sektor_von(c);
        let b = d.lesen(erster, v.je_cluster)?;
        for (i, e) in b.chunks_exact(32).enumerate() {
            let mut roh = [0u8; 32]; roh.copy_from_slice(e);
            plaetze.push(Platz { sektor: erster + (i * 32 / SEKTOR) as u32, lage: i * 32 % SEKTOR, roh });
        }
        // Hinter dem ersten nie benutzten Eintrag kommt nichts mehr
        if b.chunks_exact(32).any(|e| e[0] == 0) { break; }
    }
    Ok(plaetze)
}

fn kurzname(roh: &[u8]) -> String {
    let teil = |b: &[u8]| -> String { b.iter().map(|c| *c as char).collect::<String>().trim_end().to_string() };
    let (n, e) = (teil(&roh[..8]), teil(&roh[8..11]));
    if e.is_empty() { n } else { format!("{n}.{e}") }
}

fn pruefsumme_kurz(roh: &[u8]) -> u8 { roh[..11].iter().fold(0u8, |s, c| s.rotate_right(1).wrapping_add(*c)) }

/// Belegte Einträge samt Nummer ihres Platzes
fn eintraege(plaetze: &[Platz]) -> Vec<(usize, Eintrag)> {
    let mut v = vec![];
    let mut teile: BTreeMap<u8, (u8, Vec<u16>)> = BTreeMap::new();
    for (i, p) in plaetze.iter().enumerate() {
        let r = &p.roh;
        if r[0] == 0 { break; }
        if r[0] == 0xE5 { teile.clear(); continue; }
        if r[11] & 0x3F == 0x0F {
            let zeichen = [1, 3, 5, 7, 9, 14, 16, 18, 20, 22, 24, 28, 30].iter().map(|&o| u16le(r, o) as u16).collect();
            teile.insert(r[0] & 0x1F, (r[13], zeichen));
            continue;
        }
        let summe = pruefsumme_kurz(r);
        let lang = (!teile.is_empty() && teile.values().all(|t| t.0 == summe))
            .then(|| String::from_utf16_lossy(&teile.values().flat_map(|t| t.1.iter().copied()).take_while(|c| *c != 0).collect::<Vec<_>>()));
        teile.clear();
        v.push((i, Eintrag { name: kurzname(r), lang, attribute: r[11], cluster: (u16le(r, 20) << 16) | u16le(r, 26), groesse: u32le(r, 28) }));
    }
    v
}

/// Inhalt des Stammverzeichnisses (nur lesen)
pub fn verzeichnis(d: &mut dyn Sektoren, v: &Datentraeger) -> Result<Vec<Eintrag>, String> {
    let mut fat = Fat::default();
    let plaetze = verzeichnis_plaetze(d, v, &mut fat, v.wurzel)?;
    Ok(eintraege(&plaetze).into_iter().map(|e| e.1).filter(|e| e.attribute & 0x08 == 0).collect())
}

/// Anfangscluster des Ordners `pfad` (Namen 8.3 in Großbuchstaben, von der obersten Ebene aus; leer = oberste Ebene). Liest nur.
/// Der Hypervisor geht Ebene für Ebene und vergleicht den 8.3-Namen; versteckte Ordner und Systemordner übergeht er. Deshalb wird
/// hier nur angenommen, was er sicher findet: ein Ordner, dessen Name der genannte ist (kein abweichender langer Name).
pub fn ordner(d: &mut dyn Sektoren, v: &Datentraeger, pfad: &[String]) -> Result<u32, String> {
    let mut fat = Fat::default();
    let mut cluster = v.wurzel;
    for (i, teil) in pfad.iter().enumerate() {
        let bis = pfad[..=i].join("/");
        let plaetze = verzeichnis_plaetze(d, v, &mut fat, cluster)?;
        let e = eintraege(&plaetze).into_iter().map(|e| e.1).filter(|e| e.attribute & 0x08 == 0)
            .find(|e| e.name.eq_ignore_ascii_case(teil) || e.lang.as_deref().is_some_and(|l| l.eq_ignore_ascii_case(teil)))
            .ok_or_else(|| t!("emu-m65sd-ordner-fehlt", ordner = &bis))?;
        if e.attribute & 0x10 == 0 { return Err(t!("emu-m65sd-ordner-keine-datei", ordner = &bis)); }
        if e.attribute & 0x06 != 0 { return Err(t!("emu-m65sd-ordner-versteckt", ordner = &bis)); }
        if !e.name.eq_ignore_ascii_case(teil) || e.lang.as_deref().is_some_and(|l| !l.eq_ignore_ascii_case(teil)) { return Err(t!("emu-m65sd-ordner-name", ordner = &bis)); }
        if !v.gueltig(e.cluster) { return Err(kaputt("directory")); }
        cluster = e.cluster;
    }
    Ok(cluster)
}

/// `NAME.EXT` in die 11 Byte eines Verzeichniseintrags; nur Großbuchstaben, Ziffern, `_` und `-`
fn elf_byte(name: &str) -> Option<[u8; 11]> {
    let (n, e) = name.split_once('.')?;
    let ok = |s: &str, max: usize| !s.is_empty() && s.len() <= max && s.bytes().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_' || c == b'-');
    if !ok(n, 8) || !ok(e, 3) { return None; }
    let mut r = [b' '; 11];
    r[..n.len()].copy_from_slice(n.as_bytes());
    r[8..8 + e.len()].copy_from_slice(e.as_bytes());
    Some(r)
}

/// Was beim Ablegen einer Datei geschehen soll; entsteht allein durch Lesen ([`planen`])
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub name: String,
    /// `true`: neue Datei; `false`: vorhandene Datei gleichen Namens wird überschrieben
    pub neu: bool,
    pub groesse: u32,
    pub erster_cluster: u32,
    pub cluster: u32,
    /// Erster Sektor des Dateiinhalts
    pub daten_sektor: u32,
    /// Neuer Verzeichniseintrag: Sektor und Lage darin
    pub eintrag: Option<(u32, usize)>,
}

/// Freier zusammenhängender Bereich von `anzahl` Clustern, ab dem Hinweis des FSInfo-Sektors, sonst von vorn
fn freier_bereich(d: &mut dyn Sektoren, v: &Datentraeger, fat: &mut Fat, anzahl: u32) -> Result<Option<u32>, String> {
    let mut hinweis = 2;
    if let Some(s) = v.fsinfo {
        let h = u32le(&d.lesen(s, 1)?, 492);
        if v.gueltig(h) { hinweis = h; }
    }
    for von in [hinweis, 2] {
        let (mut erster, mut laenge) = (0u32, 0u32);
        for c in von..v.cluster + 2 {
            if fat.eintrag(d, v, c)? == 0 {
                if laenge == 0 { erster = c; }
                laenge += 1;
                if laenge == anzahl { return Ok(Some(erster)); }
            } else {
                laenge = 0;
            }
        }
        if von == 2 { break; }
    }
    Ok(None)
}

/// Liest nur und legt fest, was zu schreiben wäre, um `groesse` Byte unter `name` (8.3, Großbuchstaben) im Ordner `pfad` abzulegen
/// (siehe [`ordner`]; leer = oberste Ebene)
pub fn planen(d: &mut dyn Sektoren, v: &Datentraeger, pfad: &[String], name: &str, groesse: u32) -> Result<Plan, String> {
    let roh11 = elf_byte(name).ok_or_else(|| t!("emu-m65sd-name-ungueltig", name = name))?;
    if groesse == 0 { return Err(t!("emu-m65sd-name-ungueltig", name = name)); }
    let je_cluster_byte = v.je_cluster * SEKTOR as u32;
    let anzahl = groesse.div_ceil(je_cluster_byte);
    let anfang = ordner(d, v, pfad)?;
    let mut fat = Fat::default();
    let plaetze = verzeichnis_plaetze(d, v, &mut fat, anfang)?;
    let treffer: Vec<(usize, Eintrag, bool)> = eintraege(&plaetze).into_iter().filter_map(|(i, e)| {
        let kurz = plaetze[i].roh[..11] == roh11;
        let lang = e.lang.as_deref().map_or(false, |l| l.eq_ignore_ascii_case(name));
        (kurz || lang).then_some((i, e, kurz))
    }).collect();
    if let Some((_, e, kurz)) = treffer.first() {
        let fremd = treffer.len() > 1 || !kurz || e.lang.as_deref().map_or(false, |l| !l.eq_ignore_ascii_case(name))
            || e.attribute & 0x1F != 0;
        if fremd { return Err(t!("emu-m65sd-name-belegt", name = name)); }
        if e.groesse != groesse || !v.gueltig(e.cluster) { return Err(t!("emu-m65sd-datei-anders", name = name)); }
        let kette = fat.kette(d, v, e.cluster, anzahl + 1).map_err(|_| t!("emu-m65sd-datei-anders", name = name))?;
        if kette.len() as u32 != anzahl || kette.iter().enumerate().any(|(i, c)| *c != e.cluster + i as u32) {
            return Err(t!("emu-m65sd-datei-anders", name = name));
        }
        fat.kopien_gleich(d, v, e.cluster, anzahl)?;
        return Ok(Plan { name: name.into(), neu: false, groesse, erster_cluster: e.cluster, cluster: anzahl, daten_sektor: v.sektor_von(e.cluster), eintrag: None });
    }
    // Neuer Eintrag: erster freie Platz, dem kein verwaister Namensteil vorangeht. Nur bis einschließlich der ersten Endemarke:
    // was dahinter steht, sieht niemand.
    let endemarke = plaetze.iter().position(|p| p.roh[0] == 0);
    let lfn_davor = |i: usize| i > 0 && plaetze[i - 1].roh[0] != 0xE5 && plaetze[i - 1].roh[11] & 0x3F == 0x0F;
    let platz = (0..endemarke.map_or(plaetze.len(), |i| i + 1)).find(|&i| (plaetze[i].roh[0] == 0xE5 || plaetze[i].roh[0] == 0) && !lfn_davor(i))
        .ok_or_else(|| if endemarke.map_or(false, lfn_davor) { kaputt("long name without file at directory end") } else { t!("emu-m65sd-verzeichnis-voll") })?;
    if plaetze[platz].roh[0] == 0 && plaetze.get(platz + 1).map_or(false, |n| n.roh[0] != 0) { return Err(kaputt("directory end")); }
    let erster = freier_bereich(d, v, &mut fat, anzahl)?.ok_or_else(|| t!("emu-m65sd-kein-platz", name = name))?;
    fat.kopien_gleich(d, v, erster, anzahl)?;
    Ok(Plan { name: name.into(), neu: true, groesse, erster_cluster: erster, cluster: anzahl, daten_sektor: v.sektor_von(erster),
        eintrag: Some((plaetze[platz].sektor, plaetze[platz].lage)) })
}

/// Ergebnis von [`ausfuehren`]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Zaehlung {
    /// Geschriebene (und zurückgelesene) Sektoren, einschließlich FAT, Verzeichnis und FSInfo
    pub geschrieben: u32,
    /// Datensektoren, die schon den richtigen Inhalt hatten
    pub unveraendert: u32,
}

fn schreiben_geprueft(d: &mut dyn Sektoren, v: &Datentraeger, sektor: u32, daten: &[u8], z: &mut Zaehlung) -> Result<(), String> {
    if !v.schreibbar(sektor) { return Err(t!("emu-m65sd-bereich", sektor = sektor.to_string())); }
    d.schreiben(sektor, daten)?;
    if d.lesen(sektor, 1)? != daten { return Err(t!("emu-m65sd-rueckgelesen-anders", sektor = sektor.to_string())); }
    z.geschrieben += 1;
    Ok(())
}

/// Sektor `i` des Dateiinhalts, hinter dem Dateiende mit Nullen aufgefüllt
fn stueck(daten: &[u8], i: u32) -> [u8; SEKTOR] {
    let mut s = [0u8; SEKTOR];
    let a = i as usize * SEKTOR;
    let e = daten.len().min(a + SEKTOR);
    s[..e - a].copy_from_slice(&daten[a..e]);
    s
}

/// Datum und Uhrzeit (UTC) im Format der Verzeichniseinträge
fn fat_zeit(unix: u64) -> (u16, u16) {
    let (tage, rest) = ((unix / 86400) as i64, unix % 86400);
    let z = tage + 719468;
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let tag = doy - (153 * mp + 2) / 5 + 1;
    let monat = if mp < 10 { mp + 3 } else { mp - 9 };
    let jahr = yoe + z.div_euclid(146097) * 400 + i64::from(monat <= 2);
    let datum = (((jahr - 1980).clamp(0, 127) as u16) << 9) | ((monat as u16) << 5) | tag as u16;
    let zeit = (((rest / 3600) as u16) << 11) | (((rest / 60 % 60) as u16) << 5) | (rest % 60 / 2) as u16;
    (datum, zeit)
}

/// Führt einen Plan aus. `daten` muss die beim Planen genannte Länge haben.
pub fn ausfuehren(d: &mut dyn Sektoren, v: &Datentraeger, plan: &Plan, daten: &[u8], fortschritt: &mut dyn FnMut(u32, u32)) -> Result<Zaehlung, String> {
    if daten.len() != plan.groesse as usize { return Err(kaputt("plan")); }
    if !v.gueltig(plan.erster_cluster) || !v.gueltig(plan.erster_cluster + plan.cluster - 1) { return Err(kaputt("plan")); }
    d.freigeben(v.start + 1, v.start + v.sektoren - 1);
    let mut z = Zaehlung::default();
    let n = plan.groesse.div_ceil(SEKTOR as u32);
    let mut i = 0;
    while i < n {
        let stapel = STAPEL.min(n - i);
        // Beim Ersetzen erst lesen: gleiche Sektoren werden nicht noch einmal geschrieben
        let alt = if plan.neu { None } else { Some(d.lesen(plan.daten_sektor + i, stapel)?) };
        for k in 0..stapel {
            let neu = stueck(daten, i + k);
            if alt.as_ref().map_or(false, |a| a[k as usize * SEKTOR..(k as usize + 1) * SEKTOR] == neu) { z.unveraendert += 1; }
            else { schreiben_geprueft(d, v, plan.daten_sektor + i + k, &neu, &mut z)?; }
        }
        i += stapel;
        fortschritt(i, n);
    }
    let Some((e_sektor, e_lage)) = plan.eintrag else { return Ok(z) };

    // Beide FATs: die Kette eintragen; die Einträge müssen noch frei sein, die obersten vier Bit bleiben erhalten
    let (a, b) = (plan.erster_cluster, plan.erster_cluster + plan.cluster);
    let mut neue = vec![];
    for s in a / EINTRAEGE_JE_SEKTOR..=(b - 1) / EINTRAEGE_JE_SEKTOR {
        let mut sektor = d.lesen(v.fat_start + s, 1)?;
        for c in a.max(s * EINTRAEGE_JE_SEKTOR)..b.min((s + 1) * EINTRAEGE_JE_SEKTOR) {
            let o = (c % EINTRAEGE_JE_SEKTOR) as usize * 4;
            let alt = u32le(&sektor, o);
            if alt & 0x0FFF_FFFF != 0 { return Err(kaputt("cluster in use")); }
            let wert = (alt & 0xF000_0000) | if c + 1 == b { 0x0FFF_FFFF } else { c + 1 };
            sektor[o..o + 4].copy_from_slice(&wert.to_le_bytes());
        }
        neue.push((s, sektor));
    }
    for kopie in 0..2 {
        for (s, inhalt) in &neue { schreiben_geprueft(d, v, v.fat_start + kopie * v.fat_sektoren + s, inhalt, &mut z)?; }
    }

    // Verzeichniseintrag zuletzt: erst jetzt gibt es die Datei
    let mut sektor = d.lesen(e_sektor, 1)?;
    if sektor[e_lage] != 0 && sektor[e_lage] != 0xE5 { return Err(kaputt("directory entry in use")); }
    let roh = elf_byte(&plan.name).ok_or_else(|| kaputt("plan"))?;
    let jetzt = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|t| t.as_secs()).unwrap_or(0);
    let (datum, zeit) = fat_zeit(jetzt);
    let e = &mut sektor[e_lage..e_lage + 32];
    e.fill(0);
    e[..11].copy_from_slice(&roh);
    e[11] = 0x20;
    for o in [14, 22] { e[o..o + 2].copy_from_slice(&zeit.to_le_bytes()); }
    for o in [16, 18, 24] { e[o..o + 2].copy_from_slice(&datum.to_le_bytes()); }
    e[20..22].copy_from_slice(&((a >> 16) as u16).to_le_bytes());
    e[26..28].copy_from_slice(&(a as u16).to_le_bytes());
    e[28..32].copy_from_slice(&plan.groesse.to_le_bytes());
    schreiben_geprueft(d, v, e_sektor, &sektor, &mut z)?;

    // Zähler der freien Cluster nachführen (nur ein Hinweis für Betriebssysteme)
    if let Some(s) = v.fsinfo {
        let mut info = d.lesen(s, 1)?;
        let frei = u32le(&info, 488);
        if frei != 0xFFFF_FFFF {
            let neu = if frei >= plan.cluster && frei <= v.cluster { frei - plan.cluster } else { 0xFFFF_FFFF };
            info[488..492].copy_from_slice(&neu.to_le_bytes());
        }
        info[492..496].copy_from_slice(&(b - 1).to_le_bytes());
        schreiben_geprueft(d, v, s, &info, &mut z)?;
    }
    Ok(z)
}

/// Inhalt der Datei eines Plans lesen und mit `daten` vergleichen (nur lesen); liefert die Zahl abweichender Sektoren
pub fn vergleichen(d: &mut dyn Sektoren, plan: &Plan, daten: &[u8]) -> Result<u32, String> {
    let n = plan.groesse.div_ceil(SEKTOR as u32);
    let (mut i, mut anders) = (0, 0);
    while i < n {
        let stapel = STAPEL.min(n - i);
        let b = d.lesen(plan.daten_sektor + i, stapel)?;
        for k in 0..stapel {
            let a = (i + k) as usize * SEKTOR;
            let e = daten.len().min(a + SEKTOR);
            if b[k as usize * SEKTOR..k as usize * SEKTOR + (e - a)] != daten[a..e] { anders += 1; }
        }
        i += stapel;
    }
    Ok(anders)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn namen_in_elf_byte() {
        assert_eq!(&elf_byte("DEMO.D81").unwrap(), b"DEMO    D81");
        for n in ["demo.d81", "ZULANGERNAME.D81", "A B.D81", "OHNE", ".D81", "A.B.D81"] { assert!(elf_byte(n).is_none(), "{n}"); }
    }
    #[test] fn zeit_im_verzeichnisformat() {
        // 2026-12-07 13:45:30 UTC
        let (d, z) = fat_zeit(1_796_651_130);
        assert_eq!((d >> 9, (d >> 5) & 15, d & 31), (46, 12, 7));
        assert_eq!((z >> 11, (z >> 5) & 63, (z & 31) * 2), (13, 45, 30));
    }
    #[test] fn schreibbar_nur_fat_daten_und_fsinfo() {
        let v = Datentraeger { start: 2048, sektoren: 100_000, je_cluster: 1, fat_start: 2080, fat_sektoren: 700, daten_start: 3480, cluster: 98_568, wurzel: 2, fsinfo: Some(2049) };
        for s in [2049, 2080, 3479, 3480, 3480 + 98_567] { assert!(v.schreibbar(s), "{s}"); }
        for s in [0, 1, 63, 2047, 2048, 2050, 2054, 2079, 3480 + 98_568, u32::MAX] { assert!(!v.schreibbar(s), "{s}"); }
    }
}
