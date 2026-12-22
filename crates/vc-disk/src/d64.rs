// SPDX-License-Identifier: GPL-3.0-or-later
//! D64-Diskimage (1541, 35 Spuren, 174 848 Bytes): BAM, Verzeichnis, PRG-Dateien.
//!
//! Spur 18 enthält BAM (18/0) und Verzeichnis (18/1…). Datensektoren: Bytes 0–1 = nächste Spur/Sektor, 254 Datenbytes;
//! im letzten Sektor ist die Spur 0 und Byte 1 der Index des letzten benutzten Bytes.

use crate::FileType;

pub const TRACKS: usize = 35;
pub const SIZE: usize = 174_848;
const DIR_TRACK: usize = 18;

pub fn sectors_in_track(t: usize) -> usize { match t { 1..=17 => 21, 18..=24 => 19, 25..=30 => 18, _ => 17 } }
fn offset(t: usize, s: usize) -> usize { ((1..t).map(sectors_in_track).sum::<usize>() + s) * 256 }

#[derive(Debug, Clone, PartialEq)]
pub struct D64Entry { pub name: String, pub blocks: u16, pub track: u8, pub sector: u8, pub kind: &'static str }

#[derive(Debug, Clone, PartialEq)]
pub struct D64 { data: Vec<u8> }

pub(crate) fn petscii_name(s: &str) -> Result<[u8; 16], String> {
    if s.is_empty() || s.chars().count() > 16 { return Err(vc_i18n::t!("disk-name-s-1-16-zeichen-erforderlich", s = &s)); }
    let mut b = [0xA0u8; 16];
    for (i, c) in s.chars().enumerate() {
        if !(' '..='~').contains(&c) || c == '"' || c == '*' || c == '?' || c == ',' || c == ':' { return Err(vc_i18n::t!("disk-name-s-zeichen-c-nicht-erlaubt", s = &s, c = &c)); }
        b[i] = c.to_ascii_uppercase() as u8;
    }
    Ok(b)
}
pub(crate) fn name_text(b: &[u8]) -> String { b.iter().take_while(|c| **c != 0xA0).map(|c| *c as char).collect() }

impl D64 {
    /// Neu formatierte Diskette mit Namen und 2-Zeichen-ID.
    pub fn blank(name: &str, id: &str) -> Result<D64, String> {
        if id.chars().count() != 2 || !id.is_ascii() { return Err(vc_i18n::t!("disk-id-muss-aus-genau-2-ascii").into()); }
        let mut d = D64 { data: vec![0; SIZE] };
        for t in 1..=TRACKS { for s in 0..sectors_in_track(t) { d.set_free(t, s, true); } }
        d.set_free(DIR_TRACK, 0, false);
        d.set_free(DIR_TRACK, 1, false);
        let o = offset(DIR_TRACK, 0);
        d.data[o] = DIR_TRACK as u8; d.data[o + 1] = 1; d.data[o + 2] = b'A';
        d.data[o + 144..o + 160].copy_from_slice(&petscii_name(name)?);
        d.data[o + 160] = 0xA0; d.data[o + 161] = 0xA0;
        d.data[o + 162] = id.as_bytes()[0].to_ascii_uppercase(); d.data[o + 163] = id.as_bytes()[1].to_ascii_uppercase();
        d.data[o + 164] = 0xA0; d.data[o + 165] = b'2'; d.data[o + 166] = b'A';
        for i in 167..171 { d.data[o + i] = 0xA0; }
        let o = offset(DIR_TRACK, 1);
        d.data[o] = 0; d.data[o + 1] = 0xFF;
        Ok(d)
    }

    fn bam(&self, t: usize) -> usize { offset(DIR_TRACK, 0) + 4 * t }
    fn is_free(&self, t: usize, s: usize) -> bool { self.data[self.bam(t) + 1 + s / 8] & (1 << (s % 8)) != 0 }
    fn set_free(&mut self, t: usize, s: usize, free: bool) {
        let (b, was) = (self.bam(t), self.is_free(t, s));
        if free { self.data[b + 1 + s / 8] |= 1 << (s % 8); } else { self.data[b + 1 + s / 8] &= !(1 << (s % 8)); }
        match (was, free) { (false, true) => self.data[b] = self.data[b].saturating_add(1), (true, false) => self.data[b] = self.data[b].saturating_sub(1), _ => {} }
    }
    /// Roher Sektor (256 Bytes); `None` außerhalb der Diskette
    pub fn raw_sector(&self, t: usize, s: usize) -> Option<&[u8]> { if t == 0 || t > TRACKS || s >= sectors_in_track(t) { None } else { Some(self.sec(t, s)) } }
    /// Ist der Sektor laut BAM frei?
    pub fn sector_free(&self, t: usize, s: usize) -> bool { t >= 1 && t <= TRACKS && s < sectors_in_track(t) && self.is_free(t, s) }
    fn sec(&self, t: usize, s: usize) -> &[u8] { let o = offset(t, s); &self.data[o..o + 256] }
    fn sec_mut(&mut self, t: usize, s: usize) -> &mut [u8] { let o = offset(t, s); &mut self.data[o..o + 256] }

    /// Freie Blöcke wie in „664 BLOCKS FREE“ (Spur 18 zählt nicht mit).
    pub fn free_blocks(&self) -> usize { (1..=TRACKS).filter(|t| *t != DIR_TRACK).map(|t| self.data[self.bam(t)] as usize).sum() }
    pub fn disk_name(&self) -> String { name_text(&self.data[offset(DIR_TRACK, 0) + 144..offset(DIR_TRACK, 0) + 160]) }

    /// Nächster freier Sektor: Datenspuren in der Reihenfolge 17…1, 19…35, Interleave 10 innerhalb der Spur.
    fn alloc_data(&mut self, prev: Option<(usize, usize)>) -> Option<(usize, usize)> {
        let order: Vec<usize> = (1..=17).rev().chain(19..=TRACKS).collect();
        let mut tracks: Vec<usize> = order.clone();
        if let Some((pt, _)) = prev { if let Some(i) = order.iter().position(|t| *t == pt) { tracks = order[i..].iter().chain(order[..i].iter()).copied().collect(); } }
        for t in tracks {
            let n = sectors_in_track(t);
            let start = match prev { Some((pt, ps)) if pt == t => (ps + 10) % n, _ => 0 };
            for k in 0..n { let s = (start + k) % n; if self.is_free(t, s) { self.set_free(t, s, false); return Some((t, s)); } }
        }
        None
    }

    /// Sektoren der Verzeichniskette (Spur 18 ab Sektor 1) und, falls sie kaputt ist, der Grund. Ein Zeiger außerhalb der Diskette oder auf einen
    /// schon besuchten Sektor (Selbstverweis, Kreis) beendet die Kette; sie ist dadurch immer endlich und nie außerhalb der Daten.
    fn dir_chain(&self) -> (Vec<(usize, usize)>, Option<String>) {
        let mut v: Vec<(usize, usize)> = vec![(DIR_TRACK, 1)];
        loop {
            let (t, s) = *v.last().unwrap();
            let (nt, ns) = (self.sec(t, s)[0] as usize, self.sec(t, s)[1] as usize);
            if nt == 0 { return (v, None); }
            if nt > TRACKS || ns >= sectors_in_track(nt) { return (v, Some(vc_i18n::t!("disk-verzeichnis-zeiger-ungueltig", t = &nt, s = &ns).to_string())); }
            if v.contains(&(nt, ns)) { return (v, Some(vc_i18n::t!("disk-verzeichniskette-ist-ein-kreis").to_string())); }
            v.push((nt, ns));
        }
    }

    fn entry_slots(&self) -> Vec<(usize, usize)> {
        self.dir_chain().0.into_iter().flat_map(|(t, s)| (0..8).map(move |i| (offset(t, s) + i * 32, 0))).collect()
    }

    pub fn entries(&self) -> Vec<D64Entry> {
        self.entry_slots().into_iter().filter_map(|(o, _)| {
            let e = &self.data[o..o + 32];
            if e[2] == 0 { return None; }
            let kind = match e[2] & 7 { 0 => "DEL", 1 => "SEQ", 2 => "PRG", 3 => "USR", 4 => "REL", _ => "???" };
            Some(D64Entry { name: name_text(&e[5..21]), blocks: e[30] as u16 | (e[31] as u16) << 8, track: e[3], sector: e[4], kind })
        }).collect()
    }

    /// Legt eine PRG-Datei an (Datei mit Ladeadresse als erste zwei Bytes).
    /// Verzeichniseintrag `von` an die Stelle `nach` setzen (Reihenfolge der benutzten Einträge). Nur die Einträge wandern, Dateien und Ketten bleiben unberührt
    pub fn move_entry(&mut self, from: usize, to: usize) -> Result<(), String> {
        let used: Vec<usize> = self.entry_slots().into_iter().map(|(o, _)| o).filter(|&o| self.data[o + 2] != 0).collect();
        if from >= used.len() || to >= used.len() { return Err(vc_i18n::t!("disk-eintrag-nummer-ungueltig").into()); }
        let mut inh: Vec<Vec<u8>> = used.iter().map(|&o| self.data[o + 2..o + 32].to_vec()).collect();
        let e = inh.remove(from); inh.insert(to, e);
        for (o, c) in used.iter().zip(inh) { self.data[o + 2..o + 32].copy_from_slice(&c); }
        Ok(())
    }
    /// Datei löschen (Nummer wie in [`Self::entries`]) wie „scratch“ am Laufwerk: Blöcke in der BAM freigeben, der Eintrag erhält den Typ 0. Blöcke, die auch eine
    /// andere Datei benutzt, bleiben belegt. Geschützte Dateien und Partitionen bleiben stehen. Gibt die Zahl der freigegebenen Blöcke zurück.
    pub fn delete_entry(&mut self, i: usize) -> Result<usize, String> {
        let used: Vec<usize> = self.entry_slots().into_iter().map(|(o, _)| o).filter(|&o| self.data[o + 2] != 0).collect();
        let Some(&o) = used.get(i) else { return Err(vc_i18n::t!("disk-eintrag-nummer-ungueltig").into()) };
        let name = name_text(&self.data[o + 5..o + 21]);
        if self.data[o + 2] & 0x40 != 0 { return Err(vc_i18n::t!("turbo-datei-name-ist-schreibgeschuetzt", name = &name).into()); }
        if self.data[o + 2] & 7 > 4 { return Err(vc_i18n::t!("disk-loeschen-typ-nicht-unterstuetzt", name = &name).into()); }
        let naechster = |t: usize, s: usize| if t == 0 || t > TRACKS || s >= sectors_in_track(t) || t == DIR_TRACK { None } else { Some((self.sec(t, s)[0] as usize, self.sec(t, s)[1] as usize)) };
        let alle = |x: usize| { let e = &self.data[x..x + 32]; let mut v = crate::eintrag_sektoren(e, naechster); v.extend(crate::geos::zusatz_sektoren(e, self)); v };
        let fremd: Vec<(usize, usize)> = used.iter().filter(|&&x| x != o).flat_map(|&x| alle(x)).collect();
        let weg: Vec<(usize, usize)> = alle(o).into_iter().filter(|s| !fremd.contains(s)).collect();
        let mut n = 0;
        for (t, s) in weg { if !self.is_free(t, s) { self.set_free(t, s, true); n += 1; } }
        self.data[o + 2] = 0;
        Ok(n)
    }
    pub fn add_prg(&mut self, name: &str, data: &[u8]) -> Result<(), String> { self.add_typed(name, data, FileType::Prg) }
    /// Datei mit Dateityp anlegen (PRG, SEQ oder USR; geschlossene Datei, Bit 7 gesetzt)
    pub fn add_typed(&mut self, name: &str, data: &[u8], ftype: FileType) -> Result<(), String> {
        let n = petscii_name(name)?;
        if data.is_empty() { return Err(vc_i18n::t!("disk-name-leere-dateien-werden-nicht-unterstuetzt", name = &name)); }
        if self.entries().iter().any(|e| e.name == name_text(&n)) { return Err(vc_i18n::t!("disk-name-existiert-bereits", name = &name)); }
        let need = data.len().div_ceil(254);
        if need > self.free_blocks() { return Err(vc_i18n::t!("disk-diskette-voll-name-braucht-need-bloecke", name = &name, need = &need, p3 = self.free_blocks())); }
        let slot = self.platz()?;
        let mut chain = vec![];
        let mut prev = None;
        for _ in 0..need { let s = self.alloc_data(prev).ok_or(vc_i18n::t!("disk-keine-freien-sektoren"))?; chain.push(s); prev = Some(s); }
        for (k, &(t, s)) in chain.iter().enumerate() {
            let chunk = &data[k * 254..((k + 1) * 254).min(data.len())];
            let sec = self.sec_mut(t, s);
            sec.fill(0);
            sec[2..2 + chunk.len()].copy_from_slice(chunk);
            match chain.get(k + 1) { Some(&(nt, ns)) => { sec[0] = nt as u8; sec[1] = ns as u8; } None => { sec[0] = 0; sec[1] = (chunk.len() + 1) as u8; } }
        }
        let e = &mut self.data[slot..slot + 32];
        let (keep0, keep1) = (e[0], e[1]);
        e.fill(0);
        e[0] = keep0; e[1] = keep1;
        e[2] = ftype.byte();
        e[3] = chain[0].0 as u8; e[4] = chain[0].1 as u8;
        e[5..21].copy_from_slice(&n);
        e[30] = (need & 0xFF) as u8; e[31] = (need >> 8) as u8;
        Ok(())
    }

    /// Offset eines freien Verzeichniseintrags; bei Bedarf neuen Verzeichnissektor mit Interleave 3 anlegen
    fn platz(&mut self) -> Result<usize, String> {
        if let Some(o) = self.entry_slots().into_iter().map(|(o, _)| o).find(|o| self.data[o + 2] == 0) { return Ok(o); }
        let (chain, bad) = self.dir_chain();
        if let Some(m) = bad { return Err(m); }
        let last = *chain.last().unwrap();
        let n_s = sectors_in_track(DIR_TRACK);
        let s = (0..n_s).map(|k| (last.1 + 3 + k) % n_s).find(|s| self.is_free(DIR_TRACK, *s)).ok_or(vc_i18n::t!("disk-verzeichnis-voll"))?;
        self.set_free(DIR_TRACK, s, false);
        let sec = self.sec_mut(last.0, last.1); sec[0] = DIR_TRACK as u8; sec[1] = s as u8;
        let sec = self.sec_mut(DIR_TRACK, s); sec.fill(0); sec[1] = 0xFF;
        Ok(offset(DIR_TRACK, s))
    }

    /// Legt eine GEOS-Datei aus dem CVT-Format an ([`crate::is_cvt`]); `name` ersetzt den Namen aus dem Kopf
    pub fn add_geos(&mut self, cvt: &[u8], name: Option<&str>) -> Result<String, String> {
        let mut neu = self.clone();
        let n = crate::geos::anlegen(&mut neu, cvt, name)?;
        *self = neu;
        Ok(n)
    }

    fn belegte_slots(&self) -> Vec<usize> { self.entry_slots().into_iter().map(|(o, _)| o).filter(|&o| self.data[o + 2] != 0).collect() }

    /// Info-Block und Records der GEOS-Datei mit diesem Index (leer: keine GEOS-Datei)
    pub(crate) fn geos_zusatz(&self, i: usize) -> Vec<(usize, usize)> {
        self.belegte_slots().get(i).map_or(vec![], |&o| crate::geos::zusatz_sektoren(&self.data[o..o + 32], self))
    }

    /// Inhalt einer Datei; eine GEOS-Datei kommt im CVT-Format
    pub fn read(&self, name: &str) -> Result<Vec<u8>, String> {
        let slots = self.belegte_slots();
        let finde = |n: &str| slots.iter().position(|&o| name_text(&self.data[o + 5..o + 21]) == n);
        let i = finde(name).or_else(|| finde(&name.to_ascii_uppercase())).ok_or(vc_i18n::t!("disk-name-nicht-gefunden", name = &name))?;
        let o = slots[i];
        if crate::geos::info_block(&self.data[o..o + 32], self).is_some() { return crate::geos::lesen(&self.data[o..o + 32], self, name); }
        let e = self.entries().into_iter().nth(i).ok_or(vc_i18n::t!("disk-name-nicht-gefunden", name = &name))?;
        let (mut t, mut s, mut out, mut n) = (e.track as usize, e.sector as usize, vec![], 0);
        loop {
            if t == 0 || t > TRACKS || s >= sectors_in_track(t) { return Err(vc_i18n::t!("disk-ungueltiger-sektor-t-s", t = &t, s = &s)); }
            let sec = self.sec(t, s);
            n += 1;
            if n > 700 { return Err(vc_i18n::t!("disk-sektorkette-zu-lang-schleife").into()); }
            if sec[0] == 0 { let last = sec[1] as usize; if !(1..=255).contains(&last) { return Err(vc_i18n::t!("disk-ungueltiges-ende-in-t-s", t = &t, s = &s)); } out.extend_from_slice(&sec[2..=last]); break; }
            out.extend_from_slice(&sec[2..]);
            t = sec[0] as usize; s = sec[1] as usize;
        }
        if n != e.blocks as usize { return Err(vc_i18n::t!("disk-kette-hat-n-bloecke-verzeichnis-meldet", n = &n, p2 = &e.blocks)); }
        Ok(out)
    }

    pub fn to_bytes(&self) -> Vec<u8> { self.data.clone() }
    pub fn from_bytes(b: &[u8]) -> Result<D64, String> {
        if b.len() != SIZE { return Err(vc_i18n::t!("disk-nur-d64-mit-35-spuren-ohne", size = SIZE, p2 = b.len())); }
        Ok(D64 { data: b.to_vec() })
    }

    /// Prüft BAM-Zähler, Bitmaps und Dateiketten (Probleme als Liste).
    pub fn check(&self) -> Vec<String> {
        let mut problems = vec![];
        let mut used = vec![vec![false; 22]; TRACKS + 1];
        used[DIR_TRACK][0] = true;
        let (dir, bad) = self.dir_chain();
        for (t, s) in dir { used[t][s] = true; }
        if let Some(m) = bad { problems.push(m); }
        for (i, e) in self.entries().into_iter().enumerate() {
            for (t, s) in self.geos_zusatz(i) {
                if used[t][s] { problems.push(vc_i18n::t!("disk-p1-sektor-t-s-doppelt-belegt", p1 = &e.name, t = &t, s = &s)); } else { used[t][s] = true; }
            }
            let (mut t, mut s) = (e.track as usize, e.sector as usize);
            loop {
                if t == 0 || t > TRACKS || s >= sectors_in_track(t) { problems.push(vc_i18n::t!("disk-p1-ungueltiger-sektor-t-s", p1 = &e.name, t = &t, s = &s)); break; }
                if used[t][s] { problems.push(vc_i18n::t!("disk-p1-sektor-t-s-doppelt-belegt", p1 = &e.name, t = &t, s = &s)); break; }
                used[t][s] = true;
                let (nt, ns) = (self.sec(t, s)[0] as usize, self.sec(t, s)[1] as usize);
                if nt == 0 { break; }
                t = nt; s = ns;
            }
            if let Err(m) = self.read(&e.name) { problems.push(format!("{}: {m}", e.name)); }
        }
        for t in 1..=TRACKS {
            let mut free = 0;
            for s in 0..sectors_in_track(t) {
                if self.is_free(t, s) { free += 1; if used[t][s] { problems.push(vc_i18n::t!("disk-t-s-belegt-aber-in-der", t = &t, s = &s)); } }
                else if !used[t][s] { problems.push(vc_i18n::t!("disk-t-s-in-der-bam-belegt", t = &t, s = &s)); }
            }
            if free != self.data[self.bam(t)] as usize { problems.push(vc_i18n::t!("disk-spur-t-bam-zaehler-p2-bitmap", t = &t, p2 = self.data[self.bam(t)], free = &free)); }
        }
        problems
    }
}

impl crate::geos::Lesen for D64 {
    fn datensektor(&self, t: usize, s: usize) -> bool { t >= 1 && t <= TRACKS && t != DIR_TRACK && s < sectors_in_track(t) }
    fn sektor(&self, t: usize, s: usize) -> &[u8] { self.sec(t, s) }
}
impl crate::geos::Schreiben for D64 {
    fn frei_bloecke(&self) -> usize { self.free_blocks() }
    fn naechster_freier(&mut self, vorher: Option<(usize, usize)>) -> Option<(usize, usize)> { self.alloc_data(vorher) }
    fn sektor_mut(&mut self, t: usize, s: usize) -> &mut [u8] { self.sec_mut(t, s) }
    fn namen(&self) -> Vec<[u8; 16]> { self.belegte_slots().into_iter().map(|o| { let mut n = [0; 16]; n.copy_from_slice(&self.data[o + 5..o + 21]); n }).collect() }
    fn neuer_platz(&mut self) -> Result<&mut [u8], String> { let o = self.platz()?; Ok(&mut self.data[o..o + 32]) }
}
