// SPDX-License-Identifier: GPL-3.0-or-later
//! DOS 2.5 (erweiterte Dichte) schreiben, VTOC-Spiegel, Kennzeichen `$03` und Schreibschutz. Nur selbst erzeugte Abbilder.
use vc_disk::{Atr, DosKind};

fn probe(n: usize) -> Vec<u8> { (0..n).map(|i| (i * 11 + i / 125) as u8).collect() }
fn w(s: &[u8], at: usize) -> usize { s[at] as usize | (s[at + 1] as usize) << 8 }
fn spiegel_stimmt(a: &Atr) -> bool { a.sector(1024)[..84] == a.sector(360)[16..100] }

#[test]
fn neue_ed_diskette_hat_die_werte_von_dos_25() {
    let a = Atr::new_dos25();
    assert_eq!((a.kind(), a.sector_count(), a.sector_size()), (DosKind::Dos25, 1040, 128));
    assert_eq!((w(a.sector(360), 1), w(a.sector(360), 3), w(a.sector(1024), 122), a.free_sectors()), (1010, 707, 303, 1010));
    assert!(spiegel_stimmt(&a) && !a.sector_free(720) && a.sector_free(721) && a.sector_free(1023));
    assert_eq!(a.dos2_check(), Vec::<String>::new());
    let b = a.to_bytes();
    assert_eq!((b.len(), Atr::from_bytes(&b).unwrap()), (16 + 1040 * 128, a));
}

#[test]
fn dateien_ueber_sektor_720_bekommen_flag_03_und_spiegel_und_zaehler_stimmen() {
    let mut a = Atr::new_dos25();
    a.dos2_add("UNTEN.DAT", &probe(1000)).unwrap();
    a.dos2_add("GROSS.DAT", &probe(125 * 800)).unwrap();
    assert_eq!((a.sector(361)[0], a.sector(361)[16]), (0x42, 0x03));
    assert!(spiegel_stimmt(&a));
    assert_eq!(a.free_sectors(), 1010 - 808);
    assert_eq!(w(a.sector(360), 3) + w(a.sector(1024), 122), a.free_sectors());
    assert!(!a.sector_free(720));
    assert_eq!(a.dos2_check(), Vec::<String>::new());
    a.dos2_set_locked("GROSS.DAT", true).unwrap();
    assert_eq!(a.sector(361)[16], 0x23);
    assert_eq!(a.dos2_read("GROSS.DAT").unwrap(), probe(125 * 800));
    assert!(a.dos2_remove("GROSS.DAT", false).is_err());
    a.dos2_remove("GROSS.DAT", true).unwrap();
    a.dos2_remove("UNTEN.DAT", false).unwrap();
    assert!(spiegel_stimmt(&a));
    assert_eq!((w(a.sector(360), 3), w(a.sector(1024), 122)), (707, 303));
    assert_eq!(a.dos2_check(), Vec::<String>::new());
}

#[test]
fn volle_ed_diskette_und_falscher_zaehler() {
    let mut a = Atr::new_dos25();
    a.dos2_add("ALLES.DAT", &probe(125 * 1010)).unwrap();
    assert_eq!(a.free_sectors(), 0);
    let vorher = a.clone();
    assert!(a.dos2_add("X", b"x").is_err());
    assert_eq!(a, vorher);
    a.sector_mut(1024)[122] = 9;
    assert!(!a.dos2_check().is_empty());
}

#[test]
fn schreibschutz_im_atr_kopf_wird_beachtet_und_bleibt_erhalten() {
    let mut a = Atr::new_dos2();
    a.dos2_add("A.DAT", &probe(300)).unwrap();
    let mut b = a.to_bytes();
    b[15] = 1;
    let mut s = Atr::from_bytes(&b).unwrap();
    assert!(s.write_protected());
    assert!(s.dos2_add("B", b"x").is_err() && s.dos2_put("A.DAT", b"x").is_err() && s.dos2_remove("A.DAT", true).is_err());
    assert!(s.dos2_set_locked("A.DAT", true).is_err() && s.dos2_move(0, 0).is_err() && s.mkdir("D").is_err());
    assert_eq!(s.dos2_read("A.DAT").unwrap(), probe(300));
    assert_eq!(s.to_bytes(), b);
}
