// SPDX-License-Identifier: GPL-3.0-or-later
//! GEOS-Dateien auf Commodore-Disketten (D64, D71, D81) und ihr Austauschformat CVT („Convert“).
//!
//! Eine GEOS-Datei ist mehr als eine Sektorkette: Der Verzeichniseintrag nennt zusätzlich den Info-Block (Bytes `$15/$16` des
//! 30-Byte-Teils), Struktur (0 sequentiell, 1 VLIR) und GEOS-Typ. Bei VLIR zeigt der Datenzeiger auf einen Record-Block mit bis zu
//! 127 Spur/Sektor-Paaren (`00 00` Ende, `00 FF` Record fehlt), jeder Record ist eine eigene Kette.
//!
//! CVT macht daraus eine gewöhnliche Datei aus 254-Byte-Blöcken: Verzeichniseintrag (30 Bytes) und Kennung `… formatted GEOS file
//! V1.0`, Info-Block, bei VLIR der Record-Block (je Record Blockzahl und Index des letzten Bytes statt Spur/Sektor), danach die
//! Records hintereinander. Nur der letzte Block der Datei darf gekürzt sein.

/// Kennung ab Byte 30 eines CVT-Kopfs (beide Schreibweisen kommen vor)
const KENNUNG: [&[u8]; 2] = [b"PRG formatted GEOS file V1.0", b"SEQ formatted GEOS file V1.0"];
const BLOCK: usize = 254;
const RECORDS: usize = 127;

/// Sektorzugriff einer Commodore-Diskette
pub(crate) trait Lesen {
    /// Spur und Sektor liegen auf der Diskette und außerhalb der Verzeichnisspur
    fn datensektor(&self, t: usize, s: usize) -> bool;
    fn sektor(&self, t: usize, s: usize) -> &[u8];
}

/// Zusätzlich anlegen (für [`anlegen`])
pub(crate) trait Schreiben: Lesen {
    fn frei_bloecke(&self) -> usize;
    fn naechster_freier(&mut self, vorher: Option<(usize, usize)>) -> Option<(usize, usize)>;
    fn sektor_mut(&mut self, t: usize, s: usize) -> &mut [u8];
    /// Namen (16 Bytes, mit `$A0` aufgefüllt) aller Verzeichniseinträge
    fn namen(&self) -> Vec<[u8; 16]>;
    /// Freien Eintrag (32 Bytes) suchen oder das Verzeichnis verlängern
    fn neuer_platz(&mut self) -> Result<&mut [u8], String>;
}

/// Ist `b` eine GEOS-Datei im CVT-Format?
pub fn is_cvt(b: &[u8]) -> bool {
    b.len() >= 2 * BLOCK && KENNUNG.iter().any(|k| b[30..].starts_with(k))
        && (1..=3).contains(&(b[0] & 7)) && b[21] <= 1 && (b[21] == 0 || b.len() >= 3 * BLOCK)
        && b[BLOCK] == 3 && b[BLOCK + 1] == 0x15
}

/// Dateiname aus dem CVT-Kopf (ohne Auffüllung)
pub fn cvt_name(b: &[u8]) -> Option<String> { is_cvt(b).then(|| b[3..19].iter().take_while(|&&c| c != 0xA0 && c != 0).map(|&c| c as char).collect()) }

/// Blöcke, die die CVT-Datei als GEOS-Datei auf der Diskette belegt (ohne den Kopfblock)
pub fn cvt_blocks(b: &[u8]) -> Option<usize> { is_cvt(b).then(|| b.len().div_ceil(BLOCK) - 1) }

/// Ist der Verzeichniseintrag (32 Bytes) eine GEOS-Datei? Dann Spur/Sektor des Info-Blocks.
pub(crate) fn info_block(e: &[u8], d: &impl Lesen) -> Option<(usize, usize)> {
    if !(1..=3).contains(&(e[2] & 7)) || e[23] > 1 || (e[23] == 0 && e[24] == 0) { return None; }
    let (t, s) = (e[21] as usize, e[22] as usize);
    (d.datensektor(t, s) && d.sektor(t, s)[..4] == [0, 0xFF, 3, 0x15]).then_some((t, s))
}

/// Kette ab `(t, s)`: Sektoren und Index des letzten Bytes; `None`, wenn sie die Diskette verlässt oder im Kreis läuft
fn kette(d: &impl Lesen, mut t: usize, mut s: usize) -> Option<(Vec<(usize, usize)>, u8)> {
    let mut v: Vec<(usize, usize)> = vec![];
    loop {
        if !d.datensektor(t, s) || v.contains(&(t, s)) { return None; }
        v.push((t, s));
        let b = d.sektor(t, s);
        if b[0] == 0 { return (b[1] >= 1).then_some((v, b[1])); }
        (t, s) = (b[0] as usize, b[1] as usize);
    }
}

/// Paare des Record-Blocks
fn paare(index: &[u8]) -> impl Iterator<Item = (usize, u8)> + '_ { (0..RECORDS).map(move |i| (index[2 + 2 * i] as usize, index[3 + 2 * i])) }

/// Sektoren einer GEOS-Datei, die nicht an der Kette ab dem Datenzeiger hängen: Info-Block und bei VLIR alle Records
pub(crate) fn zusatz_sektoren(e: &[u8], d: &impl Lesen) -> Vec<(usize, usize)> {
    let Some(info) = info_block(e, d) else { return vec![] };
    let mut v = vec![info];
    let (t, s) = (e[3] as usize, e[4] as usize);
    if e[23] == 1 && d.datensektor(t, s) {
        for (rt, rs) in paare(d.sektor(t, s)) {
            if rt == 0 { continue; }
            let (mut t, mut s) = (rt, rs as usize);
            while d.datensektor(t, s) && !v.contains(&(t, s)) { v.push((t, s)); (t, s) = (d.sektor(t, s)[0] as usize, d.sektor(t, s)[1] as usize); }
        }
    }
    v
}

/// GEOS-Datei des Eintrags `e` als CVT
pub(crate) fn lesen(e: &[u8], d: &impl Lesen, name: &str) -> Result<Vec<u8>, String> {
    let kaputt = || vc_i18n::t!("disk-geos-kaputt", name = name).to_string();
    let info = info_block(e, d).ok_or_else(kaputt)?;
    let mut out = vec![0u8; 2 * BLOCK];
    out[..30].copy_from_slice(&e[2..32]);
    out[30..30 + KENNUNG[0].len()].copy_from_slice(KENNUNG[0]);
    out[BLOCK..].copy_from_slice(&d.sektor(info.0, info.1)[2..]);
    let (start, mut bloecke) = ((e[3] as usize, e[4] as usize), 1usize);
    let mut ketten = vec![];
    if e[23] == 1 {
        if !d.datensektor(start.0, start.1) { return Err(kaputt()); }
        let mut tabelle = [0u8; BLOCK];
        for (i, (t, s)) in paare(d.sektor(start.0, start.1)).enumerate() {
            if t == 0 { tabelle[2 * i + 1] = s; continue; }
            let (k, letzter) = kette(d, t, s as usize).ok_or_else(kaputt)?;
            if k.len() > 255 { return Err(vc_i18n::t!("disk-geos-record-zu-gross", name = name).to_string()); }
            tabelle[2 * i] = k.len() as u8; tabelle[2 * i + 1] = letzter;
            ketten.push((k, letzter));
        }
        out.extend_from_slice(&tabelle);
        bloecke += 1;
    } else {
        ketten.push(kette(d, start.0, start.1).ok_or_else(kaputt)?);
    }
    let letzte = ketten.len();
    for (n, (k, letzter)) in ketten.into_iter().enumerate() {
        for (i, &(t, s)) in k.iter().enumerate() {
            bloecke += 1;
            let ende = i + 1 == k.len();
            let genutzt = if ende { (letzter as usize).saturating_sub(1) } else { BLOCK };
            out.extend_from_slice(&d.sektor(t, s)[2..2 + genutzt]);
            // nur der letzte Block der Datei bleibt kurz
            if ende && n + 1 < letzte { out.resize(out.len() + BLOCK - genutzt, 0); }
        }
    }
    let soll = e[30] as usize | (e[31] as usize) << 8;
    if bloecke != soll { return Err(vc_i18n::t!("disk-kette-hat-n-bloecke-verzeichnis-meldet", n = &bloecke, p2 = soll as u16).to_string()); }
    Ok(out)
}

/// Legt die CVT-Datei `cvt` als GEOS-Datei an. `name` ersetzt den Namen aus dem Kopf. Rückgabe: der Name auf der Diskette.
pub(crate) fn anlegen(d: &mut impl Schreiben, cvt: &[u8], name: Option<&str>) -> Result<String, String> {
    if !is_cvt(cvt) { return Err(vc_i18n::t!("disk-geos-kein-cvt").to_string()); }
    let mut feld = [0xA0u8; 16];
    match name {
        // GEOS-Namen sind gemischt geschrieben: nicht in Großbuchstaben wandeln
        Some(n) => { crate::d64::petscii_name(n)?; for (z, c) in feld.iter_mut().zip(n.bytes()) { *z = c; } }
        None => feld.copy_from_slice(&cvt[3..19]),
    }
    let text = crate::d64::name_text(&feld);
    if text.is_empty() { return Err(vc_i18n::t!("disk-geos-kein-cvt").to_string()); }
    if d.namen().contains(&feld) { return Err(vc_i18n::t!("disk-name-existiert-bereits", name = &text).to_string()); }
    let kurz = || vc_i18n::t!("disk-geos-abgeschnitten", name = &text).to_string();
    let vlir = cvt[21] == 1;
    let daten = &cvt[(if vlir { 3 } else { 2 }) * BLOCK..];
    // je Kette: Anzahl Blöcke, Index des letzten Bytes, Inhalt
    let mut tabelle = [0u8; BLOCK];
    let mut ketten: Vec<(usize, u8, &[u8])> = vec![];
    if vlir {
        let mut ab = 0;
        for i in 0..RECORDS {
            let (n, letzter) = (cvt[2 * BLOCK + 2 * i] as usize, cvt[2 * BLOCK + 2 * i + 1]);
            if n == 0 { tabelle[2 * i + 1] = letzter; continue; }
            let genutzt = (letzter as usize).checked_sub(1).ok_or_else(kurz)?;
            if daten.len() < ab + (n - 1) * BLOCK + genutzt { return Err(kurz()); }
            ketten.push((n, letzter, &daten[ab..ab + (n - 1) * BLOCK + genutzt]));
            ab += n * BLOCK;
        }
    } else {
        if daten.is_empty() { return Err(kurz()); }
        let n = daten.len().div_ceil(BLOCK);
        ketten.push((n, (daten.len() - (n - 1) * BLOCK + 1) as u8, daten));
    }
    let bloecke = 1 + usize::from(vlir) + ketten.iter().map(|k| k.0).sum::<usize>();
    if bloecke > d.frei_bloecke() { return Err(vc_i18n::t!("disk-diskette-voll-name-braucht-need-bloecke", name = &text, need = &bloecke, p3 = d.frei_bloecke()).to_string()); }
    let voll = || vc_i18n::t!("disk-keine-freien-sektoren").to_string();
    d.neuer_platz()?;   // ein volles Verzeichnis meldet sich, bevor Sektoren belegt werden
    let mut vorher = None;
    let mut naechster = |d: &mut dyn FnMut(Option<(usize, usize)>) -> Option<(usize, usize)>| { let s = d(vorher).ok_or_else(voll)?; vorher = Some(s); Ok::<_, String>(s) };
    let info = naechster(&mut |v| d.naechster_freier(v))?;
    let b = d.sektor_mut(info.0, info.1); b[0] = 0; b[1] = 0xFF; b[2..].copy_from_slice(&cvt[BLOCK..2 * BLOCK]);
    let index = if vlir { Some(naechster(&mut |v| d.naechster_freier(v))?) } else { None };
    let mut anfaenge = vec![];
    for &(n, letzter, inhalt) in &ketten {
        let mut k = vec![];
        for _ in 0..n { k.push(naechster(&mut |v| d.naechster_freier(v))?); }
        for (i, &(t, s)) in k.iter().enumerate() {
            let b = d.sektor_mut(t, s); b.fill(0);
            let teil = &inhalt[(i * BLOCK).min(inhalt.len())..((i + 1) * BLOCK).min(inhalt.len())];
            b[2..2 + teil.len()].copy_from_slice(teil);
            match k.get(i + 1) { Some(&(nt, ns)) => { b[0] = nt as u8; b[1] = ns as u8; } None => { b[0] = 0; b[1] = letzter; } }
        }
        anfaenge.push(k[0]);
    }
    if let Some((t, s)) = index {
        let mut a = anfaenge.iter();
        for i in 0..RECORDS { if cvt[2 * BLOCK + 2 * i] != 0 { let &(rt, rs) = a.next().ok_or_else(kurz)?; tabelle[2 * i] = rt as u8; tabelle[2 * i + 1] = rs as u8; } }
        let b = d.sektor_mut(t, s); b[0] = 0; b[1] = 0xFF; b[2..].copy_from_slice(&tabelle);
    }
    let start = index.or_else(|| anfaenge.first().copied()).ok_or_else(kurz)?;
    let e = d.neuer_platz()?;
    let (k0, k1) = (e[0], e[1]);
    e[2..32].copy_from_slice(&cvt[..30]);
    e[0] = k0; e[1] = k1; e[2] |= 0x80;
    e[3] = start.0 as u8; e[4] = start.1 as u8;
    e[5..21].copy_from_slice(&feld);
    e[21] = info.0 as u8; e[22] = info.1 as u8;
    e[30] = (bloecke & 0xFF) as u8; e[31] = (bloecke >> 8) as u8;
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AnyDisk, Cell, Format};

    /// Selbst erzeugte CVT-Datei (kein fremdes GEOS-Material): VLIR mit den Records `600 Bytes`, fehlend, `254 Bytes`, `3 Bytes`
    fn vlir_cvt() -> Vec<u8> {
        let mut b = vec![0u8; 3 * BLOCK];
        b[0] = 0x83; b[3..19].copy_from_slice(b"geoTest\xa0\xa0\xa0\xa0\xa0\xa0\xa0\xa0\xa0"); b[21] = 1; b[22] = 6;
        b[23..28].copy_from_slice(&[126, 12, 24, 13, 37]);
        b[30..58].copy_from_slice(KENNUNG[0]);
        b[BLOCK..BLOCK + 3].copy_from_slice(&[3, 0x15, 0xBF]);
        for i in 0..63 { b[BLOCK + 3 + i] = i as u8; }
        let t = 2 * BLOCK;
        // Records: 3 Blöcke (600 Bytes), fehlend (00 FF), 1 Block voll, 1 Block (3 Bytes); danach Ende (00 00)
        b[t..t + 8].copy_from_slice(&[3, 93, 0, 0xFF, 1, 0xFF, 1, 4]);
        let mut r0 = vec![0u8; 3 * BLOCK]; for (i, x) in r0.iter_mut().enumerate().take(600) { *x = (i % 251) as u8; }
        b.extend(r0);
        b.extend((0..BLOCK).map(|i| (i % 7) as u8 + 1));
        b.extend_from_slice(b"END");   // nur der letzte Block der Datei ist kurz
        b
    }
    fn seq_cvt() -> Vec<u8> {
        let mut b = vec![0u8; 2 * BLOCK];
        b[0] = 0x83; b[3..19].copy_from_slice(b"Seq Data\xa0\xa0\xa0\xa0\xa0\xa0\xa0\xa0"); b[22] = 7;
        b[30..58].copy_from_slice(KENNUNG[1]);
        b[BLOCK..BLOCK + 2].copy_from_slice(&[3, 0x15]);
        b.extend((0..300).map(|i| (i % 250) as u8));
        b
    }
    fn neu(f: Format) -> AnyDisk { AnyDisk::blank(f, "T", "01").unwrap() }
    const FORMATE: [Format; 3] = [Format::D64, Format::D71, Format::D81];
    fn name_von(d: &AnyDisk, i: usize) -> String { String::from_utf8_lossy(&d.files()[i].name).into_owned() }
    fn eintrag(d: &AnyDisk) -> Vec<u8> {
        let a = if d.format() == Format::D81 { crate::Addr { track: 40, sector: 3 } } else { crate::Addr { track: 18, sector: 1 } };
        d.sector(a).unwrap()[..32].to_vec()
    }
    fn s(d: &AnyDisk, t: u8, se: u8) -> Vec<u8> { d.sector(crate::Addr { track: t as usize, sector: se as usize }).unwrap() }
    fn lesen(d: &AnyDisk, name: &str) -> Vec<u8> { match d { AnyDisk::D64(x) => x.read(name).unwrap(), AnyDisk::Cbm(x) => x.read(name).unwrap(), _ => panic!() } }

    #[test]
    fn vlir_bleibt_byteweise_erhalten() {
        for f in FORMATE {
            let cvt = vlir_cvt();
            assert!(is_cvt(&cvt)); assert_eq!(cvt_name(&cvt).unwrap(), "geoTest");
            let mut d = neu(f); let leer = d.free_blocks();
            assert_eq!(d.add_file("egal", &cvt).unwrap(), "geoTest", "{f:?}");
            let e = eintrag(&d);
            assert_eq!((e[2], e[23], e[24]), (0x83, 1, 6), "{f:?}");
            assert_eq!(&e[5..21], b"geoTest\xa0\xa0\xa0\xa0\xa0\xa0\xa0\xa0\xa0");
            assert_eq!(&e[25..30], &[126, 12, 24, 13, 37]);
            assert_eq!(e[30] as usize, 1 + 1 + 3 + 1 + 1, "Info, Record-Block und 5 Datenblöcke");
            assert_eq!(cvt_blocks(&cvt), Some(e[30] as usize), "{f:?}: Blockzahl aus der Dateilänge");
            assert_eq!(d.free_blocks(), leer - 7, "{f:?}");
            let info = s(&d, e[21], e[22]);
            assert_eq!(&info[..2], &[0, 0xFF]); assert_eq!(&info[2..], &cvt[BLOCK..2 * BLOCK]);
            let idx = s(&d, e[3], e[4]);
            assert_eq!(&idx[..2], &[0, 0xFF]);
            assert_eq!(&idx[4..6], &[0, 0xFF], "fehlender Record bleibt fehlend");
            assert_eq!(&idx[10..12], &[0, 0], "Ende");
            // Kette von Record 0: 254 + 254 + 92 Bytes
            let (mut t, mut se, mut inhalt) = (idx[2], idx[3], vec![]);
            loop { let b = s(&d, t, se); if b[0] == 0 { assert_eq!(b[1], 93); inhalt.extend_from_slice(&b[2..=b[1] as usize]); break; } inhalt.extend_from_slice(&b[2..]); (t, se) = (b[0], b[1]); }
            assert_eq!(inhalt.len(), 600); assert!(inhalt.iter().enumerate().all(|(i, &x)| x == (i % 251) as u8));
            let b = s(&d, idx[6], idx[7]); assert_eq!((b[0], b[1]), (0, 255));
            let b = s(&d, idx[8], idx[9]); assert_eq!((b[0], b[1], &b[2..5]), (0, 4, &b"END"[..]));
            assert!(d.check().is_empty(), "{f:?}: {:?}", d.check());
            let an = d.analyze();
            assert_eq!(an.cells.iter().flatten().filter(|c| **c == Cell::File(0)).count(), 7, "{f:?}");
            assert!(!an.cells.iter().flatten().any(|c| matches!(c, Cell::Orphan | Cell::Conflict)), "{f:?}: {:?}", an.problems);
            // zurück nach CVT: Inhalt gleich (Spur/Sektor im Kopf dürfen abweichen)
            let wieder = lesen(&d, "geoTest");
            assert_eq!(&wieder[BLOCK..], &cvt[BLOCK..], "{f:?}");
            assert_eq!((wieder[0], &wieder[3..19], wieder[21], wieder[22], &wieder[23..28]), (cvt[0], &cvt[3..19], 1, 6, &cvt[23..28]));
            // und noch einmal auf eine frische Diskette: gleiche Belegung
            let mut d2 = neu(f); d2.add_file("x", &wieder).unwrap(); assert_eq!(d2.to_bytes(), d.to_bytes(), "{f:?}");
            d.delete_entry(0).unwrap();
            assert!(d.check().is_empty(), "{f:?} nach dem Löschen: {:?}", d.check());
            assert_eq!(d.free_blocks(), leer, "{f:?}: alle Blöcke frei");
        }
    }

    #[test]
    fn sequentielle_geos_datei() {
        for f in FORMATE {
            let cvt = seq_cvt();
            let mut d = neu(f); let leer = d.free_blocks();
            d.add_file("x", &cvt).unwrap();
            let e = eintrag(&d); assert_eq!((e[23], e[24], e[30]), (0, 7, 3), "{f:?}: Info + 2 Datenblöcke");
            assert!(d.check().is_empty(), "{f:?}: {:?}", d.check());
            assert_eq!(&lesen(&d, "Seq Data")[BLOCK..], &cvt[BLOCK..], "{f:?}");
            d.delete_entry(0).unwrap(); assert_eq!(d.free_blocks(), leer);
        }
    }

    #[test]
    fn name_kommt_aus_dem_kopf_oder_wird_unveraendert_gesetzt_und_doppelte_werden_abgelehnt() {
        let mut d = neu(Format::D64); d.add_file("x", &vlir_cvt()).unwrap();
        let vorher = d.to_bytes();
        assert!(d.add_file("x", &vlir_cvt()).is_err()); assert_eq!(d.to_bytes(), vorher);
        let AnyDisk::D64(x) = &mut d else { panic!() };
        assert_eq!(x.add_geos(&vlir_cvt(), Some("geoNeu")).unwrap(), "geoNeu");
        assert_eq!(name_von(&d, 1), "geoNeu");
    }

    #[test]
    fn kaputte_oder_abgeschnittene_cvt_und_volle_disk_aendern_nichts() {
        let mut d = neu(Format::D64); let leer = d.to_bytes();
        let cvt = vlir_cvt();
        assert!(d.add_file("x", &cvt[..cvt.len() - 1]).is_err()); assert_eq!(d.to_bytes(), leer);
        let AnyDisk::D64(x) = &mut d else { panic!() };
        x.add_prg("VOLL", &vec![1u8; 660 * 254]).unwrap(); let voll = x.to_bytes();
        assert!(x.add_geos(&cvt, None).is_err()); assert_eq!(x.to_bytes(), voll);
        // ohne Kennung bleibt es eine gewöhnliche Datei
        let mut kein = cvt.clone(); kein[30] = b'X'; assert!(!is_cvt(&kein));
    }

    #[test]
    fn beschaedigte_geos_datei_meldet_sich_statt_abzustuerzen() {
        let mut d = neu(Format::D64); d.add_file("x", &vlir_cvt()).unwrap();
        let e = eintrag(&d);
        let mut b = d.to_bytes();
        let off = |t: u8, se: u8| ((1..t as usize).map(crate::sectors_in_track).sum::<usize>() + se as usize) * 256;
        let idx = off(e[3], e[4]); b[idx + 2] = 99;   // Record 0 zeigt ins Leere
        let kaputt = crate::D64::from_bytes(&b).unwrap();
        assert!(kaputt.read("geoTest").is_err());
        assert!(!kaputt.check().is_empty());
    }
}
