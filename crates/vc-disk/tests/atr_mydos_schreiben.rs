// SPDX-License-Identifier: GPL-3.0-or-later
//! Schreiben auf MyDOS-Abbilder: neue Disketten, Unterverzeichnisse, 16-Bit-Verknüpfungen, mehrere VTOC-Sektoren. Nur selbst erzeugte Abbilder.
//! Fälle portiert aus Floppy Commander, `crates/retrofs/src/atari.rs` (GPL-3.0-or-later).
use vc_disk::{AnyDisk, Atr, Cell, DosKind};

fn probe(n: usize) -> Vec<u8> { (0..n).map(|i| (i * 13 + i / 125) as u8).collect() }
fn sauber(a: &Atr) { assert_eq!(a.dos2_check(), Vec::<String>::new()); }

#[test]
fn neue_mydos_disketten_haben_die_werte_von_mydos() {
    for (n, k, code) in [(720usize, 1usize, 2u8), (1440, 1, 3), (1967, 1, 3), (1968, 2, 4), (2880, 2, 4), (5000, 3, 5), (65_535, 33, 35)] {
        let a = Atr::new_mydos(n).unwrap();
        assert_eq!((a.kind(), a.sector_size(), a.sector_count()), (DosKind::MyDos, 256, n));
        let v = a.sector(360);
        let total = n - 3 - k - 8;
        assert_eq!(v[0], code, "Kennbyte N={n}");
        assert_eq!((v[1] as usize | (v[2] as usize) << 8, a.free_sectors()), (total, total), "N={n}");
        assert!(a.write_check().is_ok(), "N={n}");
        let r = Atr::from_bytes(&a.to_bytes()).unwrap();
        assert_eq!(r, a);
        if n <= 5000 { sauber(&r); }
    }
    assert!(Atr::new_mydos(719).is_err() && Atr::new_mydos(65_536).is_err());
}

#[test]
fn dateien_ueber_mehrere_vtoc_sektoren_und_16_bit_ketten() {
    for n in [1440usize, 2880, 5000] {
        let mut a = Atr::new_mydos(n).unwrap();
        let frei = a.free_sectors();
        let gross = probe((n - 400) * 250);
        a.dos2_add("GROSS.DAT", &gross).unwrap();
        a.dos2_add("KLEIN.DAT", &probe(1000)).unwrap();
        assert_eq!(a.sector(361)[0], 0x46, "16-Bit-Verknüpfung");
        assert!(a.dos2_entries().iter().all(|e| e.wide));
        sauber(&a);
        let r = Atr::from_bytes(&a.to_bytes()).unwrap();
        assert_eq!(r.dos2_read("GROSS.DAT").unwrap(), gross);
        assert_eq!(r.dos2_read("KLEIN.DAT").unwrap(), probe(1000));
        let d = AnyDisk::Atr(r);
        let an = d.analyze();
        assert!(an.problems.is_empty(), "{:?}", an.problems);
        assert_eq!(an.cell(AnyDisk::atr_addr(n - 100)).map(|c| matches!(c, Cell::File(_) | Cell::Free)), Some(true));
        a.dos2_remove("GROSS.DAT", false).unwrap();
        a.dos2_remove("KLEIN.DAT", false).unwrap();
        assert_eq!(a.free_sectors(), frei);
        sauber(&a);
    }
}

#[test]
fn unterverzeichnisse_anlegen_beschreiben_und_entfernen() {
    for mut a in [Atr::new_mydos(720).unwrap(), Atr::new_mydos(1440).unwrap()] {
        let frei = a.free_sectors();
        a.mkdir("SPIELE").unwrap();
        assert_eq!(a.free_sectors(), frei - 8);
        a.mkdir("SPIELE/NEU").unwrap();
        a.dos2_add("A.COM", &probe(500)).unwrap();
        a.dos2_add("SPIELE/A.COM", &probe(2000)).unwrap();
        a.dos2_add("SPIELE/NEU/TIEF.DAT", &probe(777)).unwrap();
        assert_eq!(a.dos2_read("A.COM").unwrap(), probe(500));
        assert_eq!(a.dos2_read("SPIELE/A.COM").unwrap(), probe(2000));
        assert_eq!(a.dos2_read("SPIELE/NEU/TIEF.DAT").unwrap(), probe(777));
        sauber(&a);
        assert!(a.rmdir("SPIELE", false).is_err(), "nicht leer");
        assert!(a.dos2_add("SPIELE", b"x").is_err() && a.mkdir("SPIELE").is_err() && a.dos2_add("FEHLT/X", b"x").is_err());
        a.dos2_set_locked("SPIELE/A.COM", true).unwrap();
        assert!(a.dos2_remove("SPIELE/A.COM", false).is_err());
        a.dos2_remove("SPIELE/A.COM", true).unwrap();
        a.dos2_remove("SPIELE/NEU/TIEF.DAT", false).unwrap();
        a.rmdir("SPIELE/NEU", false).unwrap();
        a.rmdir("SPIELE", false).unwrap();
        a.dos2_remove("A.COM", false).unwrap();
        assert_eq!(a.free_sectors(), frei);
        sauber(&a);
    }
}

#[test]
fn verzeichnis_fasst_64_eintraege_und_volle_diskette_bleibt_unveraendert() {
    let mut a = Atr::new_mydos(720).unwrap();
    a.mkdir("D").unwrap();
    for i in 0..64 { a.dos2_add(&format!("D/F{i}"), b"x").unwrap(); }
    assert!(a.dos2_add("D/ZUVIEL", b"x").is_err());
    sauber(&a);
    let vorher = a.clone();
    assert!(a.dos2_add("BIG", &probe(253 * 700)).is_err());
    assert!(a.dos2_put("D/F0", &probe(253 * 700)).is_err());
    assert_eq!(a, vorher);
}

#[test]
fn sektor_720_ist_bei_mydos_nutzbar_bei_dos2_nicht() {
    let mut a = Atr::new_mydos(720).unwrap();
    let n = a.free_sectors();
    a.dos2_add("VOLL.DAT", &probe(253 * n)).unwrap();
    assert!(!a.sector_free(720) && a.free_sectors() == 0);
    sauber(&a);
    let mut d = Atr::new_dos2();
    assert_eq!(d.free_sectors(), 707);
    d.dos2_add("VOLL.DAT", &probe(125 * 707)).unwrap();
    sauber(&d);
}

#[test]
fn als_frei_markierte_dateisektoren_werden_nicht_ueberschrieben() {
    let mut a = Atr::new_mydos(720).unwrap();
    a.dos2_add("A.DAT", &probe(500)).unwrap();
    a.sector_mut(360)[10] |= 1 << 3;   // Sektor 4 fälschlich frei
    a.dos2_add("B.DAT", &probe(500)).unwrap();
    assert_eq!(a.dos2_read("A.DAT").unwrap(), probe(500));
}
