// SPDX-License-Identifier: GPL-3.0-or-later
//! Disk-Images: ATR-Container, Atari-DOS-2.0S-Dateisystem (90K), bootbare XEX-Disketten, CBM-DOS-Images D64, D71 und D81.
mod any;
mod atr;
mod boot;
mod cbm;
mod d64;
mod geos;

pub use any::{Addr, AnyDisk, Analysis, AtrArt, Cell, FileInfo, Format};
pub use atr::{Atr, DosKind, Dos2Entry, SectorRole};
pub use boot::{boot_disk, xex_blocks, xex_segments};
pub use cbm::{Disk, Kind};
pub use d64::{sectors_in_track, D64, D64Entry};
pub use geos::{cvt_blocks, cvt_name, is_cvt};

/// Dateityp einer CBM-DOS-Datei beim Anlegen (REL braucht Side-Sektoren und wird nicht angelegt)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FileType { #[default] Prg, Seq, Usr }
impl FileType {
    /// Typbyte im Verzeichniseintrag (geschlossen: Bit 7 gesetzt)
    pub fn byte(self) -> u8 { 0x80 | match self { FileType::Seq => 1, FileType::Prg => 2, FileType::Usr => 3 } }
    /// `PRG`, `SEQ`, `USR` (Groß-/Kleinschreibung egal); `None` für alles andere (auch `REL`)
    pub fn parse(s: &str) -> Option<FileType> { match s.to_ascii_uppercase().as_str() { "PRG" => Some(FileType::Prg), "SEQ" => Some(FileType::Seq), "USR" => Some(FileType::Usr), _ => None } }
}

/// Kürzt eine lange Problemliste: die ersten `max` Meldungen und eine Sammelzeile für den Rest
/// Sektoren der Ketten eines Commodore-Verzeichniseintrags (`e` = 32 Bytes): Dateikette, bei REL auch die Side-Sektoren. `naechster` liefert den Zeiger eines
/// Sektors, `None` außerhalb der Diskette oder auf der Verzeichnisspur; dort und bei einem Kreis endet die Kette. DEL-Einträge (Zierzeilen) besitzen nichts.
pub(crate) fn eintrag_sektoren(e: &[u8], naechster: impl Fn(usize, usize) -> Option<(usize, usize)>) -> Vec<(usize, usize)> {
    let mut v: Vec<(usize, usize)> = vec![];
    let art = e[2] & 7;
    if art == 0 { return v; }
    let mut starts = vec![(e[3] as usize, e[4] as usize)];
    if art == 4 { starts.push((e[21] as usize, e[22] as usize)); }
    for (mut t, mut s) in starts {
        while t != 0 && !v.contains(&(t, s)) {
            let Some(n) = naechster(t, s) else { break };
            v.push((t, s)); (t, s) = n;
        }
    }
    v
}

pub fn summarize_problems(problems: &[String], max: usize) -> Vec<String> {
    if problems.len() <= max { return problems.to_vec(); }
    let mut v: Vec<String> = problems[..max].to_vec();
    v.push(vc_i18n::t!("disk-und-p1-weitere-probleme", p1 = problems.len() - max));
    v
}
