// SPDX-License-Identifier: GPL-3.0-or-later
//! ATR-Container und die Dateisysteme Atari DOS 2.0S, DOS 2.5 und MyDOS.
//!
//! Der Container kennt zwei Sektorgrößen (128 und 256 Byte) und zwei Anordnungen der Boot-Sektoren: Nach dem ATR-Standard sind die Sektoren 1–3 immer
//! 128 Byte lang (auch bei 256-Byte-Sektoren), manche Werkzeuge legen aber alle Sektoren gleich lang ab. Beim Lesen entscheidet die Dateilänge, beim
//! Schreiben bleibt die Anordnung des Abbilds erhalten (ein unverändert gespeichertes Abbild ist byte-gleich, auch der Kopf mit seinen Zusatzbytes).
//!
//! Gelesen und geschrieben werden DOS 2.0S, DOS 2.5 (erweiterte Dichte) und MyDOS. Die Methoden heißen weiter `dos2_*` und gelten für alle drei.
//! Jede ändernde Methode lässt das Abbild bei einem Fehler unverändert.
//!
//! Layout einer DOS-2.0S-Diskette: Sektor 1–3 Boot, 360 VTOC, 361–368 Verzeichnis, Daten in 4–359 und 369–719.
//! DOS 2.5 (Enhanced Density, 1040 Sektoren) ergänzt eine zweite VTOC in Sektor 1024 für die Sektoren ab 720.
//! MyDOS belegt Sektor 720 mit, verwaltet große Abbilder mit mehreren VTOC-Sektoren (abwärts ab 359) und kennt Unterverzeichnisse (Flag `$10`, acht aufeinander folgende Sektoren).
//! MyDOS-Dateien mit Kennzeichen `$04` (nötig über 1023 Sektoren) verketten mit 16 Bit ohne Dateinummer.
//!
//! Herkunft: Belegung großer Abbilder, `$04`-Verknüpfungen, `$03` und Unterverzeichnisse sind aus Floppy Commander, `crates/retrofs/src/atari.rs`
//! (GPL-3.0-or-later, vom Projektinhaber), hierher portiert; Formatquellen dort: MyDOS-4.50-Handbuch und -Quelltext.
//!
//! Datensektor: Datenbytes, dann die letzten drei Bytes: (Dateinummer << 2) | Folgesektor hoch, Folgesektor niedrig, Anzahl Datenbytes.

pub const SECTORS: usize = 720;
pub const SECTOR_SIZE: usize = 128;
const VTOC: usize = 360;
const VTOC2: usize = 1024;
const ED_SECTORS: usize = 1040;
const DIR_FIRST: usize = 361;
const DIR_SECTORS: usize = 8;
/// Einträge je Verzeichnissektor: immer 8 (die ersten 128 Byte), auch bei 256-Byte-Sektoren (MyDOS 4.50: Dateinummer 0–63 in den Sektorverknüpfungen)
const DIR_PER_SECTOR: usize = 8;

/// Art des Dateisystems, an VTOC, Größe und Boot-Sektor erkannt
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DosKind { Dos2, Dos25, MyDos, Keins }
impl DosKind {
    pub fn name(self) -> &'static str { match self { DosKind::Dos2 => "Atari DOS 2", DosKind::Dos25 => "Atari DOS 2.5", DosKind::MyDos => "Atari MyDOS", DosKind::Keins => "" } }
}

/// Aufgabe eines Sektors, der zum Dateisystem selbst gehört (also kein Dateisektor ist und keine Verkettung trägt)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectorRole { Boot, Vtoc, /** weiterer VTOC-Sektor (MyDOS, 359 abwärts) */ VtocExtra, /** zweite VTOC in Sektor 1024 (DOS 2.5) */ Vtoc2, Dir, SubDir, /** Sektor 720 bei DOS 2.0S */ Reserved }

#[derive(Debug, Clone, PartialEq)]
pub struct Atr {
    /// Kopf (16 Byte) wie gelesen; neue Abbilder bekommen einen erzeugten Kopf
    header: [u8; 16],
    ssz: usize,
    /// Sektoren 1–3 sind 128 Byte lang, die übrigen `ssz` (nur bei `ssz` > 128 von Bedeutung)
    boot128: bool,
    /// Sektoren 1..=n (Index 0 = Sektor 1)
    sectors: Vec<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dos2Entry { pub name: String, pub sectors: u16, pub start: u16, pub locked: bool, /** Unterverzeichnis (MyDOS) */ pub dir: bool, /** 16-Bit-Verknüpfung (MyDOS, Kennzeichen `$04`) */ pub wide: bool }

struct Raw { dir: usize, idx: usize, flag: u8, count: usize, start: usize, name: String }

/// Belegter Verzeichniseintrag: Datei (`$40`), MyDOS-Verzeichnis (`$10`) oder DOS-2.5-Datei mit Sektoren über 719 (Flag `$03`, geschützt `$23`), nicht gelöscht (`$80`).
/// Quelle der Regel: Floppy Commander, `crates/retrofs/src/atari.rs` (GPL-3.0-or-later).
fn in_use(flag: u8) -> bool { flag & 0x80 == 0 && (flag & 0x50 != 0 || flag & 0x5F == 0x03) }
/// Nie abgeschlossene Datei („offen zum Schreiben“, `$43`); `$03` ist dagegen eine normale DOS-2.5-Datei.
fn offen(flag: u8) -> bool { flag & 0x41 == 0x41 }

fn header_for(n: usize, ssz: usize, boot128: bool) -> [u8; 16] {
    let size = if boot128 && ssz > 128 { 3 * 128 + (n - 3) * ssz } else { n * ssz };
    let para = size / 16;
    let mut h = [0u8; 16];
    h[..7].copy_from_slice(&[0x96, 0x02, (para & 0xFF) as u8, ((para >> 8) & 0xFF) as u8, (ssz & 0xFF) as u8, (ssz >> 8) as u8, ((para >> 16) & 0xFF) as u8]);
    h
}

impl Atr {
    /// Leere, unformatierte 90K-Diskette (alles 0).
    pub fn blank() -> Atr { Atr::blank_with(SECTORS, SECTOR_SIZE, false) }
    /// Leeres Abbild mit gewählter Geometrie
    pub fn blank_with(n: usize, ssz: usize, boot128: bool) -> Atr {
        let boot128 = boot128 && ssz > 128;
        let sectors = (1..=n).map(|s| vec![0; if boot128 && s <= 3 { 128 } else { ssz }]).collect();
        Atr { header: header_for(n, ssz, boot128), ssz, boot128, sectors }
    }

    pub fn sector_size(&self) -> usize { self.ssz }
    pub fn sector_count(&self) -> usize { self.sectors.len() }
    /// Sind die Boot-Sektoren 1–3 kürzer (128 Byte) als die übrigen Sektoren?
    pub fn boot_128(&self) -> bool { self.boot128 }

    pub fn sector(&self, n: usize) -> &[u8] { &self.sectors[n - 1] }
    pub fn sector_mut(&mut self, n: usize) -> &mut [u8] { &mut self.sectors[n - 1] }
    fn has(&self, n: usize) -> bool { n >= 1 && n <= self.sectors.len() }

    /// Leere DOS-2.0S-Diskette: VTOC und Verzeichnis angelegt.
    pub fn new_dos2() -> Atr {
        let mut a = Atr::blank();
        let v = a.sector_mut(VTOC);
        v[0] = 2;                                           // DOS-Code
        for s in 4..SECTORS { if !(VTOC..=DIR_FIRST + DIR_SECTORS - 1).contains(&s) { Self::set_bit(v, 10 + s / 8, s, true); } }
        let free = (4..SECTORS).filter(|s| !(VTOC..=DIR_FIRST + DIR_SECTORS - 1).contains(s)).count();
        Self::put16(v, 1, free);                            // verfügbare Sektoren
        Self::put16(v, 3, free);                            // freie Sektoren
        a
    }

    /// Leere DOS-2.5-Diskette in erweiterter Dichte (1040 Sektoren zu 128 Byte), 1010 freie Sektoren: 707 unter Sektor 720 (VTOC in 360), 303 in
    /// 721–1023 (zweite VTOC in 1024). Deren Bytes 0–83 spiegeln die Bitmap der Sektoren 48–719.
    pub fn new_dos25() -> Atr {
        let mut a = Atr::new_dos2();
        let mut b = Atr::blank_with(ED_SECTORS, SECTOR_SIZE, false);
        for n in 1..=SECTORS { b.sector_mut(n).copy_from_slice(a.sector(n)); }
        a = b;
        let spiegel: Vec<u8> = a.sector(VTOC)[16..100].to_vec();
        a.sector_mut(VTOC2)[..84].copy_from_slice(&spiegel);
        for s in SECTORS + 1..1024 { Self::set_bit(a.sector_mut(VTOC2), 84 + (s - SECTORS) / 8, s, true); }
        Self::put16(a.sector_mut(VTOC2), 122, 1023 - SECTORS);
        Self::put16(a.sector_mut(VTOC), 1, 707 + 1023 - SECTORS);
        a
    }

    /// Leere MyDOS-Diskette mit 256-Byte-Sektoren (Boot-Sektoren zu 128 Byte) und 720 bis 65535 Sektoren. Über 720 Sektoren: `k = ceil((N + 81) / 2048)`
    /// VTOC-Sektoren (360 abwärts), Kennbyte 3 bei `k = 1`, sonst `k + 2`.
    pub fn new_mydos(sectors: usize) -> Result<Atr, String> {
        if !(SECTORS..=65_535).contains(&sectors) { return Err(vc_i18n::t!("disk-mydos-groesse", n = &sectors)); }
        let mut a = Atr::blank_with(sectors, 256, true);
        let k = if sectors == SECTORS { 1 } else { (sectors + 81).div_ceil(2048) };
        let free: Vec<usize> = (4..=VTOC - k).chain(DIR_FIRST + DIR_SECTORS..=sectors).collect();
        let v = a.sector_mut(VTOC);
        v[0] = if sectors == SECTORS { 2 } else if k == 1 { 3 } else { (k + 2) as u8 };
        Self::put16(v, 1, free.len()); Self::put16(v, 3, free.len());
        for s in free { let pos = 10 + s / 8; Self::set_bit(a.sector_mut(VTOC - pos / 256), pos % 256, s, true); }
        Ok(a)
    }

    fn set_bit(sec: &mut [u8], byte: usize, s: usize, set: bool) { let bit = 7 - s % 8; if set { sec[byte] |= 1 << bit } else { sec[byte] &= !(1 << bit) } }
    fn get16(sec: &[u8], at: usize) -> usize { sec[at] as usize | (sec[at + 1] as usize) << 8 }
    fn put16(sec: &mut [u8], at: usize, v: usize) { sec[at] = (v & 0xFF) as u8; sec[at + 1] = ((v >> 8) & 0xFF) as u8; }

    /// Dateisystem des Abbilds (`Keins`: keine VTOC, z. B. eine Boot-Diskette)
    pub fn kind(&self) -> DosKind {
        if !self.has(VTOC) { return DosKind::Keins; }
        let code = self.sector(VTOC)[0];
        // MyDOS-Abbilder über 1968 Sektoren tragen als Kennbyte die Zahl der VTOC-Sektoren plus 2
        let gross = self.ssz == 256 && self.sectors.len() > 1967 && (4..=0x41).contains(&code);
        if !matches!(code, 2 | 3) && !gross { return DosKind::Keins; }
        let n = self.sectors.len();
        if self.ssz > 128 || self.sector(1)[0] == 0x4D || (n > 720 && n != 1040) { DosKind::MyDos }
        else if n == 1040 && self.has(VTOC2) { DosKind::Dos25 }
        else { DosKind::Dos2 }
    }

    /// Zahl der VTOC-Sektoren (360, 359, …): bei 256-Byte-Sektoren und Kennbyte über 3 ist es Kennbyte − 2, sonst einer
    fn vtoc_count(&self) -> usize {
        let code = if self.has(VTOC) { self.sector(VTOC)[0] as usize } else { 0 };
        if self.ssz == 256 && code > 3 { (code - 2).min(0x3F) } else { 1 }
    }
    /// Ort des Bitmap-Bits von Sektor `s`: (Sektor der VTOC, Byte). Bei MyDOS ein durchgehender Bitstrom ab Byte 10 von Sektor 360, weiter in 359, 358, …
    fn bit_pos(&self, s: usize) -> Option<(usize, usize)> {
        if s < 1 { return None; }
        match self.kind() {
            DosKind::Keins => None,
            DosKind::Dos2 => (s < SECTORS).then(|| (VTOC, 10 + s / 8)),
            DosKind::Dos25 => if s < SECTORS { Some((VTOC, 10 + s / 8)) } else if s < 1024 { Some((VTOC2, 84 + (s - SECTORS) / 8)) } else { None },
            DosKind::MyDos => { let pos = 10 + s / 8; let k = pos / self.ssz; (k < self.vtoc_count()).then(|| (VTOC - k, pos % self.ssz)) }
        }
    }
    /// Höchste Sektornummer, für die die VTOC ein Bit führt
    fn last_mapped(&self) -> usize {
        match self.kind() { DosKind::Keins => 0, DosKind::Dos2 => SECTORS - 1, DosKind::Dos25 => 1023.min(self.sectors.len()), DosKind::MyDos => self.sectors.len() }
    }
    /// Ist Sektor `n` laut VTOC frei? (Sektoren ohne Bitmap-Bit, etwa Sektor 720 bei DOS 2, sind nie frei.)
    pub fn sector_free(&self, n: usize) -> bool { self.is_free(n) }
    fn is_free(&self, s: usize) -> bool {
        if !self.has(s) { return false; }
        match self.bit_pos(s) { Some((sec, byte)) if self.has(sec) && byte < self.sector(sec).len() => self.sector(sec)[byte] & (1 << (7 - s % 8)) != 0, _ => false }
    }

    /// Freie Sektoren: bei DOS 2 und MyDOS der Zähler der VTOC, bei DOS 2.5 aus der Bitmap gezählt (der Zähler steht dort an zwei Stellen)
    pub fn free_sectors(&self) -> usize {
        match self.kind() {
            DosKind::Dos25 => (1..=self.last_mapped()).filter(|&s| self.is_free(s)).count(),
            DosKind::Keins => 0,
            _ => Self::get16(self.sector(VTOC), 3),
        }
    }

    /// Setzt das Bitmap-Bit eines Sektors und führt den Zähler nach (ohne Bit oder ohne Änderung geschieht nichts)
    fn mark(&mut self, s: usize, free: bool) {
        if self.is_free(s) == free || !self.has(s) { return; }
        let Some((sec, byte)) = self.bit_pos(s) else { return };
        if !self.has(sec) || byte >= self.sector(sec).len() { return; }
        let (zs, zb) = if sec == VTOC2 { (VTOC2, 122) } else { (VTOC, 3) };
        Self::set_bit(self.sector_mut(sec), byte, s, free);
        // DOS 2.5: die zweite VTOC führt die Bitmap der Sektoren 48–719 noch einmal
        if self.kind() == DosKind::Dos25 && (48..SECTORS).contains(&s) { Self::set_bit(self.sector_mut(VTOC2), (s - 48) / 8, s, free); }
        let n = Self::get16(self.sector(zs), zb);
        let n = if free { n + 1 } else { n.saturating_sub(1) };
        Self::put16(self.sector_mut(zs), zb, n);
    }

    /// Datenbytes je Sektor
    pub fn payload(&self) -> usize { self.ssz - 3 }
    /// Sektoren, die eine Datei der Länge `len` auf diesem Abbild belegt
    pub fn sectors_needed(&self, len: usize) -> usize { len.div_ceil(self.payload()) }
    /// Neue Dateien mit 16-Bit-Verknüpfung (`$46`): nur MyDOS mit 256-Byte-Sektoren, wenn Sektornummern über 1023 vorkommen können
    fn wide_new(&self) -> bool { self.kind() == DosKind::MyDos && self.ssz == 256 && self.sectors.len() > 1023 }
    fn wide(&self, flag: u8) -> bool { flag & 0x04 != 0 && self.kind() == DosKind::MyDos }
    /// Folgesektor aus dem Trailer eines Datensektors (0 = Ende); `wide`: 16-Bit-Verknüpfung
    pub fn next_sector(&self, s: usize, wide: bool) -> usize {
        let sec = self.sector(s); let l = sec.len();
        if wide { (sec[l - 3] as usize) << 8 | sec[l - 2] as usize } else { self.link(s).1 }
    }

    /// Trägt der ATR-Kopf das Schreibschutz-Kennzeichen (Byte 15, Bit 0)?
    pub fn write_protected(&self) -> bool { self.header[15] & 1 != 0 }
    fn schutz_check(&self) -> Result<(), String> { if self.write_protected() { Err(vc_i18n::t!("disk-abbild-schreibgeschuetzt").into()) } else { Ok(()) } }

    /// Darf auf dieses Abbild geschrieben werden? Sonst die Meldung, warum nicht.
    pub fn write_check(&self) -> Result<(), String> {
        self.schutz_check()?;
        let kind = self.kind();
        let n = self.sectors.len();
        if kind == DosKind::Keins { return Err(vc_i18n::t!("disk-schreiben-kein-dateisystem").into()); }
        let v = self.sector(VTOC);
        let (total, free) = (Self::get16(v, 1), Self::get16(v, 3));
        let ok = free <= total && total <= n && match kind {
            DosKind::Dos2 => n >= SECTORS,
            DosKind::Dos25 => n == ED_SECTORS && self.ssz == SECTOR_SIZE && total > SECTORS,
            DosKind::MyDos => n == SECTORS || (n > SECTORS && n <= 65_535 && self.ssz == 256 && v[0] > 2 && (10 + n / 8) / 256 < self.vtoc_count()),
            DosKind::Keins => false,
        };
        if ok { Ok(()) } else { Err(vc_i18n::t!("disk-schreiben-nicht-unterstuetzt", dos = kind.name(), n = &n, ssz = &self.ssz)) }
    }

    /// Sektoren, die nie vergeben werden dürfen: System und alle Ketten (auch wenn die Bitmap sie fälschlich als frei führt), außerhalb MyDOS auch Sektor 720
    fn unantastbar(&self) -> Vec<bool> {
        let n = self.sectors.len();
        let mut used = vec![false; n + 1];
        for s in self.system_sectors() { used[s] = true; }
        if self.kind() != DosKind::MyDos && n >= SECTORS { used[SECTORS] = true; }
        for (_, r) in self.baum() {
            if r.flag & 0x10 != 0 { continue; }
            let (mut s, wide) = (r.start, self.wide(r.flag));
            while self.has(s) && !used[s] { used[s] = true; s = self.next_sector(s, wide); }
        }
        used
    }
    /// Vergebbare Sektoren in Vergabereihenfolge (aufsteigend)
    fn vergebbar(&self) -> impl Iterator<Item = usize> + use<'_> {
        let used = self.unantastbar();
        (4..=self.last_mapped().min(self.sectors.len())).filter(move |&s| !used[s] && self.is_free(s))
    }

    fn valid_name(name: &str) -> Result<([u8; 8], [u8; 3]), String> {
        let (base, ext) = name.split_once('.').unwrap_or((name, ""));
        let ok = |s: &str, max: usize| s.len() <= max && s.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
        if base.is_empty() || !ok(base, 8) || !ok(ext, 3) || !base.chars().next().unwrap().is_ascii_alphabetic() {
            return Err(vc_i18n::t!("disk-ungueltiger-dateiname-name-1-8-zeichen", name = &name));
        }
        let mut b = [b' '; 8];
        let mut e = [b' '; 3];
        b[..base.len()].copy_from_slice(base.as_bytes());
        e[..ext.len()].copy_from_slice(ext.as_bytes());
        Ok((b, e))
    }

    /// Verzeichnis ab Sektor `first` (`count` aufeinander folgende Sektoren): belegte, nicht gelöschte Einträge mit ihrer Nummer im Verzeichnis
    fn read_dir(&self, first: usize, count: usize) -> Vec<Raw> {
        let mut v = vec![];
        let per = DIR_PER_SECTOR;
        for k in 0..count {
            let s = first + k; if !self.has(s) { break; }
            for i in 0..per {
                let e = &self.sector(s)[i * 16..i * 16 + 16];
                if !in_use(e[0]) { continue; }
                let base = String::from_utf8_lossy(&e[5..13]).trim_end().to_string();
                let ext = String::from_utf8_lossy(&e[13..16]).trim_end().to_string();
                v.push(Raw { dir: first, idx: k * per + i, flag: e[0], count: e[1] as usize | (e[2] as usize) << 8, start: e[3] as usize | (e[4] as usize) << 8, name: if ext.is_empty() { base } else { format!("{base}.{ext}") } });
            }
        }
        v
    }
    /// Alle Einträge samt Unterverzeichnissen (MyDOS) in der Reihenfolge des Verzeichnisses; Pfade mit `/`, Unterverzeichnisse selbst zuerst
    fn baum(&self) -> Vec<(String, Raw)> {
        fn rec(a: &Atr, first: usize, prefix: &str, depth: usize, seen: &mut Vec<usize>, out: &mut Vec<(String, Raw)>) {
            for r in a.read_dir(first, DIR_SECTORS) {
                let path = if prefix.is_empty() { r.name.clone() } else { format!("{prefix}/{}", r.name) };
                let (start, sub) = (r.start, r.flag & 0x10 != 0);
                out.push((path.clone(), r));
                if sub && depth < 8 && a.kind() == DosKind::MyDos && a.has(start) && !seen.contains(&start) { seen.push(start); rec(a, start, &path, depth + 1, seen, out); }
            }
        }
        let mut out = vec![]; if self.kind() == DosKind::Keins || !self.has(DIR_FIRST) { return out; }
        rec(self, DIR_FIRST, "", 0, &mut vec![DIR_FIRST], &mut out); out
    }

    /// Verzeichniseinträge (nicht gelöschte), bei MyDOS einschließlich der Unterverzeichnisse (Pfad mit `/`).
    pub fn dos2_entries(&self) -> Vec<Dos2Entry> {
        self.baum().into_iter().map(|(name, r)| Dos2Entry { name, sectors: r.count as u16, start: r.start as u16, locked: r.flag & 0x20 != 0, dir: r.flag & 0x10 != 0, wide: r.flag & 0x10 == 0 && self.wide(r.flag) }).collect()
    }
    /// Sektoren, die zu Unterverzeichnissen gehören (je acht ab dem Startsektor)
    pub fn subdir_sectors(&self) -> Vec<usize> { self.baum().into_iter().filter(|(_, r)| r.flag & 0x10 != 0 && self.has(r.start)).flat_map(|(_, r)| r.start..r.start + DIR_SECTORS).filter(|&s| self.has(s)).collect() }
    /// Sektoren des Dateisystems selbst: Boot, VTOC(s), Verzeichnis, Unterverzeichnisse
    pub fn system_sectors(&self) -> Vec<usize> {
        if self.kind() == DosKind::Keins { return vec![]; }
        let mut v: Vec<usize> = (1..=3).chain([VTOC]).chain(DIR_FIRST..DIR_FIRST + DIR_SECTORS).collect();
        match self.kind() {
            DosKind::Dos2 => v.push(SECTORS),
            DosKind::Dos25 => v.push(VTOC2),
            DosKind::MyDos => v.extend((1..self.vtoc_count()).map(|k| VTOC - k)),
            DosKind::Keins => {}
        }
        v.extend(self.subdir_sectors()); v.retain(|&s| self.has(s)); v
    }
    /// Aufgabe des Sektors `s` im Dateisystem; `None` = Datenbereich. Ohne Dateisystem sind nur die Sektoren 1–3 als Boot bekannt.
    pub fn sector_role(&self, s: usize) -> Option<SectorRole> {
        if !self.has(s) { return None; }
        if s <= 3 { return Some(SectorRole::Boot); }
        if self.kind() == DosKind::Keins { return None; }
        if s == VTOC { return Some(SectorRole::Vtoc); }
        if (DIR_FIRST..DIR_FIRST + DIR_SECTORS).contains(&s) { return Some(SectorRole::Dir); }
        match self.kind() {
            DosKind::Dos2 if s == SECTORS => return Some(SectorRole::Reserved),
            DosKind::Dos25 if s == VTOC2 => return Some(SectorRole::Vtoc2),
            DosKind::MyDos if s < VTOC && s > VTOC - self.vtoc_count() => return Some(SectorRole::VtocExtra),
            _ => {}
        }
        self.subdir_sectors().contains(&s).then_some(SectorRole::SubDir)
    }
    /// Trailer eines Datensektors: (Dateinummer, Folgesektor, Anzahl Datenbytes)
    pub fn link(&self, s: usize) -> (usize, usize, usize) {
        let sec = self.sector(s); let l = sec.len();
        ((sec[l - 3] >> 2) as usize, ((sec[l - 3] & 3) as usize) << 8 | sec[l - 2] as usize, sec[l - 1] as usize)
    }

    /// Datei der Chain eines Eintrags: die Sektoren ab `start`, geprüft gegen die Dateinummer `idx % 64`
    fn kette_sektoren(&self, start: usize, idx: usize) -> Result<Vec<usize>, String> {
        let (mut s, mut v) = (start, vec![]);
        while s != 0 {
            if !self.has(s) || v.len() > self.sectors.len() { return Err(vc_i18n::t!("disk-verschieben-kette-defekt").into()); }
            let (fno, next, _) = self.link(s);
            if fno != idx % 64 { return Err(vc_i18n::t!("disk-verschieben-kette-defekt").into()); }
            v.push(s); s = next;
        }
        Ok(v)
    }

    /// Anfangssektor eines Verzeichnisses; leer = Hauptverzeichnis, sonst `ORDNER` oder `ORDNER/UNTER` (nur MyDOS)
    fn dir_start(&self, path: &str) -> Result<usize, String> {
        let mut first = DIR_FIRST;
        for part in path.split('/').filter(|p| !p.is_empty()) {
            let r = self.read_dir(first, DIR_SECTORS).into_iter().find(|r| r.name == part && r.flag & 0x10 != 0);
            match r {
                Some(r) if self.kind() == DosKind::MyDos && r.start >= 1 && r.start + DIR_SECTORS - 1 <= self.sectors.len() => first = r.start,
                _ => return Err(vc_i18n::t!("disk-verzeichnis-nicht-gefunden", name = &path)),
            }
        }
        Ok(first)
    }
    /// Erster freier Verzeichnisplatz
    fn freier_platz(&self, first: usize) -> Result<usize, String> {
        (0..DIR_SECTORS * DIR_PER_SECTOR).find(|&i| !in_use(self.entry(first, i)[0])).ok_or_else(|| vc_i18n::t!("disk-verzeichnis-voll-64-dateien").into())
    }

    /// Eintrag `von` an die Stelle `nach` setzen (Rang unter den benutzten Einträgen des Hauptverzeichnisses). Die Dateinummer steht in jedem Datensektor und
    /// ist der Platz im Verzeichnis: sie wird bei verschobenen Dateien mitgeführt (nicht bei `$04`-Dateien, sie haben keine). Bei Fehler bleibt alles unverändert.
    pub fn dos2_move(&mut self, from: usize, to: usize) -> Result<(), String> { self.dos2_move_in("", from, to) }

    /// Wie [`Atr::dos2_move`], im Verzeichnis `dir` (MyDOS: `ORDNER/UNTER`)
    pub fn dos2_move_in(&mut self, dir: &str, from: usize, to: usize) -> Result<(), String> {
        self.schutz_check()?;
        if self.kind() == DosKind::Keins { return Err(vc_i18n::t!("disk-schreiben-kein-dateisystem").into()); }
        let first = self.dir_start(dir)?;
        let raws = self.read_dir(first, DIR_SECTORS); let n = raws.len();
        if from >= n || to >= n { return Err(vc_i18n::t!("disk-eintrag-nummer-ungueltig").into()); }
        let slots: Vec<usize> = raws.iter().map(|r| r.idx).collect();
        let mut order: Vec<usize> = (0..n).collect(); let x = order.remove(from); order.insert(to, x);
        let mut ketten: Vec<(Vec<usize>, usize)> = vec![];
        for (k, &alt) in order.iter().enumerate() {
            let r = &raws[alt];
            if slots[k] != r.idx && r.flag & 0x10 == 0 && !self.wide(r.flag) { ketten.push((self.kette_sektoren(r.start, r.idx)?, slots[k] % 64)); }
        }
        let inhalt: Vec<Vec<u8>> = raws.iter().map(|r| self.entry(first, r.idx).to_vec()).collect();
        for (k, &alt) in order.iter().enumerate() { self.entry_mut(first, slots[k]).copy_from_slice(&inhalt[alt]); }
        for (secs, fno) in ketten { for s in secs { let sec = self.sector_mut(s); let l = sec.len(); sec[l - 3] = ((fno as u8) << 2) | (sec[l - 3] & 3); } }
        Ok(())
    }

    /// Legt eine Datei an (Sektoren aufsteigend ab 4, erster freier Verzeichnisplatz). `name` darf bei MyDOS ein Pfad sein (`ORDNER/NAME.EXT`).
    pub fn dos2_add(&mut self, name: &str, data: &[u8]) -> Result<(), String> {
        self.write_check()?;
        let (dir, leaf) = name.rsplit_once('/').unwrap_or(("", name));
        let (base, ext) = Self::valid_name(leaf)?;
        if data.is_empty() { return Err(vc_i18n::t!("disk-name-leere-dateien-werden-nicht-unterstuetzt", name = &name)); }
        let first = self.dir_start(dir)?;
        if self.read_dir(first, DIR_SECTORS).iter().any(|r| r.name == leaf) { return Err(vc_i18n::t!("disk-name-existiert-bereits", name = &name)); }
        let need = self.sectors_needed(data.len());
        let secs: Vec<usize> = self.vergebbar().take(need).collect();
        if secs.len() < need { return Err(vc_i18n::t!("disk-diskette-voll-name-braucht-need-sektoren", name = &name, need = &need, p3 = &secs.len())); }
        let slot = self.freier_platz(first)?;
        let (wide, per) = (self.wide_new(), self.payload());
        for (k, &s) in secs.iter().enumerate() {
            let chunk = &data[k * per..((k + 1) * per).min(data.len())];
            let next = secs.get(k + 1).copied().unwrap_or(0);
            let sec = self.sector_mut(s);
            let l = sec.len();
            sec.fill(0);
            sec[..chunk.len()].copy_from_slice(chunk);
            sec[l - 3] = if wide { (next >> 8) as u8 } else { ((slot % 64) as u8) << 2 | ((next >> 8) & 3) as u8 };
            sec[l - 2] = (next & 0xFF) as u8;
            sec[l - 1] = chunk.len() as u8;
            self.mark(s, false);
        }
        // DOS 2.5 kennzeichnet Dateien mit Sektoren über 719 mit `$03`
        let flag = if wide { 0x46 } else if self.kind() == DosKind::Dos25 && secs.iter().any(|&s| s >= SECTORS) { 0x03 } else { 0x42 };
        let e = self.entry_mut(first, slot);
        e[0] = flag;
        Self::put16(e, 1, need);
        Self::put16(e, 3, secs[0]);
        e[5..13].copy_from_slice(&base);
        e[13..16].copy_from_slice(&ext);
        Ok(())
    }

    /// Legt ein Unterverzeichnis an (nur MyDOS): acht zusammenhängende freie Sektoren ab 369, Kennzeichen `$10`. `name` darf ein Pfad sein.
    pub fn mkdir(&mut self, name: &str) -> Result<(), String> {
        self.write_check()?;
        if self.kind() != DosKind::MyDos { return Err(vc_i18n::t!("disk-verzeichnisse-nur-mydos").into()); }
        let (dir, leaf) = name.rsplit_once('/').unwrap_or(("", name));
        let (base, ext) = Self::valid_name(leaf)?;
        let first = self.dir_start(dir)?;
        if self.read_dir(first, DIR_SECTORS).iter().any(|r| r.name == leaf) { return Err(vc_i18n::t!("disk-name-existiert-bereits", name = &name)); }
        let slot = self.freier_platz(first)?;
        let mut run: Vec<usize> = vec![];
        for s in self.vergebbar().filter(|&s| s > DIR_FIRST) {
            if run.last().is_some_and(|&l| l + 1 != s) { run.clear(); }
            run.push(s);
            if run.len() == DIR_SECTORS { break; }
        }
        if run.len() < DIR_SECTORS { return Err(vc_i18n::t!("disk-verzeichnis-kein-platz", name = &name)); }
        for &s in &run { self.sector_mut(s).fill(0); self.mark(s, false); }
        let e = self.entry_mut(first, slot);
        e[0] = 0x10;
        Self::put16(e, 1, DIR_SECTORS);
        Self::put16(e, 3, run[0]);
        e[5..13].copy_from_slice(&base);
        e[13..16].copy_from_slice(&ext);
        Ok(())
    }

    /// Entfernt ein leeres Unterverzeichnis (nur MyDOS)
    pub fn rmdir(&mut self, name: &str, force: bool) -> Result<(), String> {
        self.write_check()?;
        let (dir, leaf) = name.rsplit_once('/').unwrap_or(("", name));
        let first = self.dir_start(dir)?;
        let start = self.dir_start(name)?;
        let r = self.read_dir(first, DIR_SECTORS).into_iter().find(|r| r.name == leaf && r.flag & 0x10 != 0).ok_or_else(|| vc_i18n::t!("disk-verzeichnis-nicht-gefunden", name = &name))?;
        if !force && r.flag & 0x20 != 0 { return Err(vc_i18n::t!("turbo-datei-name-ist-schreibgeschuetzt", name = &name)); }
        if !self.read_dir(start, DIR_SECTORS).is_empty() { return Err(vc_i18n::t!("disk-verzeichnis-nicht-leer", name = &name)); }
        for s in start..start + DIR_SECTORS { self.mark(s, true); }
        self.entry_mut(first, r.idx)[0] = 0x80;
        Ok(())
    }

    /// Ist `name` ein gültiger DOS-2-Dateiname (Name 1–8 Zeichen A–Z/0–9/_, erstes ein Buchstabe, Erweiterung bis 3 Zeichen, Großbuchstaben)?
    pub fn valid_dos2_name(name: &str) -> bool { Self::valid_name(name).is_ok() }

    /// Dateieintrag mit diesem Namen (Pfade mit `/` suchen im Unterverzeichnis, nur MyDOS). Gibt es den Namen mehrmals (ein nie abgeschlossener Rest,
    /// Kennzeichen `$43` mit „offen zum Schreiben“, neben der echten Datei), gewinnt der abgeschlossene Eintrag.
    fn find_raw(&self, name: &str) -> Option<Raw> {
        let hits: Vec<Raw> = self.baum().into_iter().filter(|(p, r)| p == name && r.flag & 0x10 == 0).map(|(_, r)| r).collect();
        let i = hits.iter().position(|r| !offen(r.flag)).unwrap_or(0);
        hits.into_iter().nth(i)
    }

    fn entry(&self, first: usize, i: usize) -> &[u8] { let per = DIR_PER_SECTOR; &self.sector(first + i / per)[(i % per) * 16..(i % per) * 16 + 16] }
    fn entry_mut(&mut self, first: usize, i: usize) -> &mut [u8] { let per = DIR_PER_SECTOR; &mut self.sector_mut(first + i / per)[(i % per) * 16..(i % per) * 16 + 16] }

    /// Läuft die Sektorkette eines Eintrags ab (Dateinummer, Byteanzahl, Schleifenschutz): Daten und Sektoren. Der Zähler im Verzeichnis wird hier nicht geprüft.
    /// Eine nie abgeschlossene Datei (offen zum Schreiben) darf im zuletzt vergebenen Sektor noch keine Dateinummer tragen; der Sektor gehört trotzdem dazu.
    fn kette(&self, r: &Raw, name: &str) -> Result<(Vec<u8>, Vec<usize>), String> {
        let max = self.ssz - 3; let offen = offen(r.flag); let wide = self.wide(r.flag);
        let (mut s, mut out, mut secs) = (r.start, vec![], vec![]);
        while s != 0 {
            if !self.has(s) { return Err(vc_i18n::t!("disk-sektor-s-ausserhalb-der-diskette", s = &s)); }
            let (fno, _, bytes) = self.link(s);
            let next = self.next_sector(s, wide);
            if !wide && fno != r.idx % 64 && offen { secs.push(s); break; }
            if !wide && fno != r.idx % 64 { return Err(vc_i18n::t!("disk-sektor-s-gehoert-nicht-zu-name", s = &s, name = &name, p3 = fno)); }
            if bytes > max.min(self.sector(s).len() - 3) { return Err(vc_i18n::t!("disk-sektor-s-ungueltige-byteanzahl-p2", s = &s, p2 = bytes)); }
            out.extend_from_slice(&self.sector(s)[..bytes]);
            secs.push(s);
            if secs.len() > self.sectors.len() { return Err(vc_i18n::t!("disk-sektorkette-laenger-als-im-verzeichnis").into()); }
            s = next;
        }
        Ok((out, secs))
    }

    /// Ist die Datei schreibgeschützt (Bit `$20` im Kennzeichen)? `None`: es gibt sie nicht.
    pub fn dos2_is_locked(&self, name: &str) -> Option<bool> { self.find_raw(name).map(|r| r.flag & 0x20 != 0) }

    /// Setzt oder löscht den Schreibschutz einer Datei
    pub fn dos2_set_locked(&mut self, name: &str, locked: bool) -> Result<(), String> {
        self.schutz_check()?;
        let r = self.find_raw(name).ok_or_else(|| vc_i18n::t!("disk-name-nicht-gefunden", name = &name))?;
        let f = &mut self.entry_mut(r.dir, r.idx)[0];
        if locked { *f |= 0x20 } else { *f &= !0x20 }
        Ok(())
    }

    /// Löscht eine Datei: ihre Sektoren werden in der VTOC frei, der Zähler wird nachgeführt, der Eintrag erhält das Kennzeichen „gelöscht“
    /// (`$80`, wie in DOS 2). Hat der Name mehrere Einträge (unvollständige Reste), gehen alle weg. Geschützte Dateien bleiben mit
    /// `force = false` stehen (Fehler); mit `force` werden sie ebenfalls gelöscht. Gibt die Zahl der freigegebenen Sektoren zurück.
    /// Bei einem Fehler bleibt das Abbild unverändert.
    pub fn dos2_remove(&mut self, name: &str, force: bool) -> Result<usize, String> {
        self.write_check()?;
        if self.find_raw(name).is_none() { return Err(vc_i18n::t!("disk-name-nicht-gefunden", name = &name)); }
        if !force && self.dos2_is_locked(name) == Some(true) { return Err(vc_i18n::t!("turbo-datei-name-ist-schreibgeschuetzt", name = &name)); }
        let mut work = self.clone();
        let mut freed = 0;
        let system: std::collections::HashSet<usize> = self.system_sectors().into_iter().collect();
        while let Some(r) = work.find_raw(name) {
            // der Zähler im Verzeichnis zählt nicht (ein nie abgeschlossener Eintrag hat 0, aber eine Kette); maßgeblich ist die Kette
            let (_, secs) = work.kette(&r, name)?;
            for s in secs {
                if system.contains(&s) { return Err(vc_i18n::t!("disk-sektor-s-ausserhalb-der-diskette", s = &s)); }
                if !work.is_free(s) { work.mark(s, true); freed += 1; }
            }
            work.entry_mut(r.dir, r.idx)[0] = 0x80;
        }
        *self = work;
        Ok(freed)
    }

    /// Ersetzt eine Datei (Inhalt neu, Name bleibt): die alte wird gelöscht, die neue angelegt. Ist die alte schreibgeschützt, ist das ein
    /// Fehler. Reicht der Platz nicht, bleibt das Abbild unverändert. Die Datei sperrt nicht von selbst.
    pub fn dos2_replace(&mut self, name: &str, data: &[u8]) -> Result<(), String> {
        if self.find_raw(name).is_none() { return Err(vc_i18n::t!("disk-name-nicht-gefunden", name = &name)); }
        self.dos2_put(name, data)
    }

    /// Legt die Datei an oder ersetzt sie, wenn es sie schon gibt (geschützte Dateien werden nicht überschrieben; bei Fehler bleibt das Abbild unverändert)
    pub fn dos2_put(&mut self, name: &str, data: &[u8]) -> Result<(), String> {
        let mut work = self.clone();
        if work.find_raw(name).is_some() { work.dos2_remove(name, false)?; }
        work.dos2_add(name, data)?;
        *self = work;
        Ok(())
    }

    /// Liest eine Datei über die Sektorkette; prüft Dateinummern und Zähler. Bei MyDOS auch mit Pfad (`ORDNER/NAME.EXT`).
    pub fn dos2_read(&self, name: &str) -> Result<Vec<u8>, String> {
        let r = self.find_raw(name).ok_or(vc_i18n::t!("disk-name-nicht-gefunden", name = &name))?;
        let (out, secs) = self.kette(&r, name)?;
        if secs.len() > r.count { return Err(vc_i18n::t!("disk-sektorkette-laenger-als-im-verzeichnis").into()); }
        if secs.len() != r.count { return Err(vc_i18n::t!("disk-sektorkette-hat-count-statt-expect-sektoren", count = &secs.len(), expect = &r.count)); }
        Ok(out)
    }

    /// ATR-Datei: 16-Byte-Kopf + Sektoren in der Anordnung des Abbilds.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(16 + self.sectors.iter().map(Vec::len).sum::<usize>());
        v.extend_from_slice(&self.header);
        for s in &self.sectors { v.extend_from_slice(s); }
        v
    }

    pub fn from_bytes(b: &[u8]) -> Result<Atr, String> {
        if b.len() < 16 || b[0] != 0x96 || b[1] != 0x02 { return Err(vc_i18n::t!("disk-kein-atr-kennung-0296-fehlt").into()); }
        let size = ((b[2] as usize) | (b[3] as usize) << 8 | (b[6] as usize) << 16) * 16;
        let ssz = b[4] as usize | (b[5] as usize) << 8;
        if ssz != 128 && ssz != 256 { return Err(vc_i18n::t!("disk-atr-sektorgroesse-unbekannt", ssz = &ssz)); }
        let passt = || vc_i18n::t!("disk-atr-groesse-passt-nicht", size = &size, len = &(b.len() - 16));
        if b.len() != 16 + size { return Err(passt().into()); }
        let (n, boot128) = if ssz == 128 { if size % 128 != 0 { return Err(passt().into()); } (size / 128, false) }
            else if size % 256 == 0 { (size / 256, false) } else if size % 256 == 128 && size >= 384 { ((size - 384) / 256 + 3, true) }
            else { return Err(passt().into()); };
        if n < 3 { return Err(passt().into()); }
        let mut sectors = Vec::with_capacity(n); let mut p = 16;
        for s in 1..=n { let l = if boot128 && s <= 3 { 128 } else { ssz }; sectors.push(b[p..p + l].to_vec()); p += l; }
        let mut header = [0u8; 16]; header.copy_from_slice(&b[..16]);
        Ok(Atr { header, ssz, boot128, sectors })
    }

    /// Hat die Diskette ein Dateisystem mit VTOC (DOS 2, 2.5 oder MyDOS)? Eine bootbare Diskette ohne DOS (z. B. aus einer XEX-Datei) hat keine VTOC (DOS-Code ≠ 2).
    pub fn has_dos2(&self) -> bool { self.kind() != DosKind::Keins }

    /// Prüft Konsistenz von VTOC, Verzeichnis und Sektorketten (Rückgabe: Liste von Problemen, Fehler und Hinweise zusammen, siehe [`Atr::dos2_check_split`]).
    /// Eine Boot-Diskette ohne Dateisystem hat nichts zu prüfen (kein Problem, sondern ein anderer Typ von Diskette).
    pub fn dos2_check(&self) -> Vec<String> { let (mut e, w) = self.dos2_check_split(); e.extend(w); e }

    /// Wie [`Atr::dos2_check`], getrennt in (Fehler, Hinweise). Hinweise sind Altlasten, die weder Dateien noch Platzbedarf verfälschen und beim
    /// Schreiben nicht stören: ein nie abgeschlossener Eintrag (Kennzeichen „offen zum Schreiben“, wie auf der Diskette von Turbo BASIC XL) und
    /// Sektoren, die als belegt markiert sind, aber zu keiner Datei gehören. Kaputte Ketten, doppelt belegte oder fälschlich freie Sektoren
    /// und ein falscher Zähler sind Fehler. Jeder Verzeichniseintrag wird für sich geprüft (auch bei doppelten Namen).
    pub fn dos2_check_split(&self) -> (Vec<String>, Vec<String>) {
        if !self.has_dos2() { return (vec![], vec![]); }
        let n = self.sectors.len();
        let (mut errors, mut warnings) = (vec![], vec![]);
        let mut used = vec![false; n + 1];
        for (name, r) in self.baum() {
            if r.flag & 0x10 != 0 { continue; }
            match self.kette(&r, &name) {
                Err(m) => errors.push(format!("{name}: {m}")),
                Ok((_, secs)) => {
                    for &s in &secs { if used[s] { errors.push(vc_i18n::t!("disk-p1-sektor-s-doppelt-belegt", p1 = &name, s = &s)); } used[s] = true; }
                    if offen(r.flag) { warnings.push(vc_i18n::t!("turbo-warnung-eintrag-nicht-abgeschlossen", name = &name, count = secs.len())); }
                    else if secs.len() > r.count { errors.push(format!("{name}: {}", vc_i18n::t!("disk-sektorkette-laenger-als-im-verzeichnis"))); }
                    else if secs.len() != r.count { errors.push(format!("{name}: {}", vc_i18n::t!("disk-sektorkette-hat-count-statt-expect-sektoren", count = &secs.len(), expect = &r.count))); }
                }
            }
        }
        let reserved: std::collections::HashSet<usize> = self.system_sectors().into_iter().collect();
        let mut free = 0;
        for s in 4..=self.last_mapped().min(n) {
            if reserved.contains(&s) { if self.is_free(s) { errors.push(vc_i18n::t!("disk-sektor-s-ist-reserviert-aber-als", s = &s)); } continue; }
            if self.is_free(s) { free += 1; if used[s] { errors.push(vc_i18n::t!("disk-sektor-s-ist-belegt-aber-als", s = &s)); } }
            else if !used[s] && !(s == SECTORS && n >= SECTORS && (self.kind() != DosKind::MyDos || n == SECTORS)) { warnings.push(vc_i18n::t!("disk-sektor-s-ist-als-belegt-markiert", s = &s)); }
        }
        // DOS 2.5 führt zwei Zähler (unter Sektor 720 in der ersten, ab 720 in der zweiten VTOC)
        if self.kind() == DosKind::Dos25 && Self::get16(self.sector(VTOC), 1) > SECTORS {
            for (von, bis, gemeldet) in [(4, SECTORS - 1, Self::get16(self.sector(VTOC), 3)), (SECTORS, 1023, Self::get16(self.sector(VTOC2), 122))] {
                let f = (von..=bis).filter(|&s| self.is_free(s)).count();
                if f != gemeldet { errors.push(vc_i18n::t!("disk-vtoc-zaehler-p1-stimmt-nicht-mit", p1 = gemeldet, free = &f)); }
            }
        }
        if self.kind() != DosKind::Dos25 && free != self.free_sectors() { errors.push(vc_i18n::t!("disk-vtoc-zaehler-p1-stimmt-nicht-mit", p1 = self.free_sectors(), free = &free)); }
        (errors, warnings)
    }
}

#[cfg(test)]
mod tests_geometrie {
    use super::*;
    #[test]
    fn atr_mit_256_byte_sektoren_beide_anordnungen() {
        for boot128 in [false, true] {
            let mut a = Atr::blank_with(720, 256, boot128); a.sector_mut(5)[3] = 0xAB;
            let b = a.to_bytes(); assert_eq!(b.len(), 16 + if boot128 { 384 + 717 * 256 } else { 720 * 256 });
            let r = Atr::from_bytes(&b).unwrap(); assert_eq!((r.sector_size(), r.sector_count(), r.boot_128()), (256, 720, boot128)); assert_eq!(r.sector(5)[3], 0xAB);
            assert_eq!(r.sector(1).len(), if boot128 { 128 } else { 256 }); assert_eq!(r.to_bytes(), b, "Rundlauf byte-gleich");
        }
    }
    #[test]
    fn unbekannte_sektorgroesse_und_falsche_laenge_werden_klar_abgelehnt() {
        let mut b = vec![0x96, 0x02, 0x00, 0x2d, 0x00, 0x02, 0x00]; b.resize(16 + 720 * 256, 0);   // Sektorgröße 512
        assert!(Atr::from_bytes(&b).unwrap_err().contains("512"));
        let mut c = vec![0x96, 0x02, 0x00, 0x2d, 0x00, 0x01, 0x00]; c.resize(16 + 1000, 0);
        assert!(Atr::from_bytes(&c).is_err());
    }
}
