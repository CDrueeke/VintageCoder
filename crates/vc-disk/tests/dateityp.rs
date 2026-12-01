// SPDX-License-Identifier: GPL-3.0-or-later
//! Dateityp beim Anlegen (PRG, SEQ, USR) für D64, D71 und D81; ohne Angabe bleibt es PRG.
use vc_disk::{Disk, FileType, Kind, D64};

#[test]
fn typen_parsen_und_typbyte() {
    assert_eq!(FileType::parse("seq"), Some(FileType::Seq));
    assert_eq!(FileType::parse("USR"), Some(FileType::Usr));
    assert_eq!(FileType::parse("PRG"), Some(FileType::Prg));
    assert_eq!(FileType::parse("REL"), None);
    assert_eq!((FileType::Prg.byte(), FileType::Seq.byte(), FileType::Usr.byte()), (0x82, 0x81, 0x83));
}

#[test]
fn d64_legt_den_gewaehlten_typ_an_und_prg_bleibt_standard() {
    let mut d = D64::blank("T", "01").unwrap();
    d.add_prg("A", &[1, 2, 3]).unwrap();
    d.add_typed("B", &[4, 5, 6], FileType::Seq).unwrap();
    d.add_typed("C", &vec![7u8; 600], FileType::Usr).unwrap();
    let t: Vec<(String, String)> = d.entries().into_iter().map(|e| (e.name.clone(), e.kind.to_string())).collect();
    assert_eq!(t, [("A".into(), "PRG".into()), ("B".into(), "SEQ".into()), ("C".into(), "USR".into())]);
    assert_eq!(d.read("B").unwrap(), [4, 5, 6]);
    assert_eq!(d.read("C").unwrap().len(), 600, "mehrsektorige USR-Datei liest sich vollständig zurück");
    assert!(D64::from_bytes(&d.to_bytes()).is_ok());
}

#[test]
fn d71_und_d81_legen_den_gewaehlten_typ_an() {
    for kind in [Kind::D71, Kind::D81] {
        let mut d = Disk::blank(kind, "T", "01").unwrap();
        d.add_typed("S", &[9, 9], FileType::Seq).unwrap();
        d.add_prg("P", &[8, 8]).unwrap();
        let t: Vec<String> = d.entries().into_iter().map(|e| e.kind.to_string()).collect();
        assert_eq!(t, ["SEQ", "PRG"], "{kind:?}");
    }
}
