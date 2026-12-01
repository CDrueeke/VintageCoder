// SPDX-License-Identifier: GPL-3.0-or-later
//! Disk-Images: ATR-Container, Atari-DOS-2.0S-Dateisystem (90K), bootbare XEX-Disketten, CBM-DOS-Images D64, D71 und D81.
mod any;
mod atr;
mod boot;
mod cbm;
mod d64;

pub use any::{Addr, AnyDisk, Analysis, Cell, FileInfo, Format};
pub use atr::{Atr, DosKind, Dos2Entry};
pub use boot::{boot_disk, xex_blocks, xex_segments};
pub use cbm::{Disk, Kind};
pub use d64::{sectors_in_track, D64, D64Entry};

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
pub fn summarize_problems(problems: &[String], max: usize) -> Vec<String> {
    if problems.len() <= max { return problems.to_vec(); }
    let mut v: Vec<String> = problems[..max].to_vec();
    v.push(vc_i18n::t!("disk-und-p1-weitere-probleme", p1 = problems.len() - max));
    v
}
