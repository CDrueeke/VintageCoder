// SPDX-License-Identifier: GPL-3.0-or-later
//! SD-Karte des MEGA65 über Ethernet: Ethlets (als Binärdateien auf einem nachgebildeten Gerät) und FAT32 gegen Abbilder im Speicher,
//! gegengeprüft mit der Bibliothek `fatfs` und unter macOS mit `newfs_msdos`/`fsck_msdos` auf Dateien. Nie ein echter Datenträger.
mod m65sd_geraet;
use m65sd_geraet::{rahmen, Geraet, Karte};
use std::io::{Read, Seek, SeekFrom, Write};
use vc_emu::fat32::{self, Sektoren, SEKTOR};
use vc_emu::m65eth::{ethlet, Lader, Sitzung, Zeiten};
use vc_emu::m65sd::{self, SdKarte, D81_LAENGE};

const START: u32 = 2048;
const PART: u32 = 90_000;
const SYSTEM: u32 = START + PART;

/// Die FAT32-Partition der Karte als Datei, für `fatfs`
struct Ansicht<'a> { karte: &'a mut Karte, pos: u64 }
impl Read for Ansicht<'_> {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        let rest = (PART as u64 * 512).saturating_sub(self.pos);
        let o = (self.pos % 512) as usize;
        let n = b.len().min(512 - o).min(rest as usize);
        b[..n].copy_from_slice(&self.karte.lesen(START + (self.pos / 512) as u32)[o..o + n]);
        self.pos += n as u64; Ok(n)
    }
}
impl Write for Ansicht<'_> {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        let s = START + (self.pos / 512) as u32;
        let o = (self.pos % 512) as usize;
        let n = b.len().min(512 - o);
        let mut sektor = self.karte.lesen(s); sektor[o..o + n].copy_from_slice(&b[..n]);
        if sektor == [0; 512] { self.karte.sektoren.remove(&s); } else { self.karte.sektoren.insert(s, sektor); }
        self.pos += n as u64; Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}
impl Seek for Ansicht<'_> {
    fn seek(&mut self, z: SeekFrom) -> std::io::Result<u64> {
        self.pos = match z { SeekFrom::Start(p) => p, SeekFrom::Current(d) => (self.pos as i64 + d) as u64, SeekFrom::End(d) => (PART as i64 * 512 + d) as u64 };
        Ok(self.pos)
    }
}

fn mbr(eintraege: &[(u8, u32, u32)]) -> [u8; 512] {
    let mut m = [0u8; 512];
    for (i, (typ, start, n)) in eintraege.iter().enumerate() {
        let e = &mut m[0x1BE + 16 * i..0x1BE + 16 * i + 16];
        e[4] = *typ; e[8..12].copy_from_slice(&start.to_le_bytes()); e[12..16].copy_from_slice(&n.to_le_bytes());
    }
    m[510] = 0x55; m[511] = 0xAA;
    m
}

fn fs(karte: &mut Karte) -> fatfs::FileSystem<Ansicht<'_>> { fatfs::FileSystem::new(Ansicht { karte, pos: 0 }, fatfs::FsOptions::new()).unwrap() }
fn anlegen(karte: &mut Karte, name: &str, inhalt: &[u8]) { let f = fs(karte); f.root_dir().create_file(name).unwrap().write_all(inhalt).unwrap(); }
fn inhalt(karte: &Karte, name: &str) -> Vec<u8> {
    let mut k = karte.clone();
    let f = fs(&mut k);
    let mut v = vec![]; f.root_dir().open_file(name).unwrap_or_else(|e| panic!("{name}: {e}")).read_to_end(&mut v).unwrap(); v
}

/// Karte wie beim MEGA65: FAT32-Partition, dahinter die Systempartition (Typ $41)
fn karte() -> Karte {
    let mut k = Karte::default();
    fatfs::format_volume(Ansicht { karte: &mut k, pos: 0 }, fatfs::FormatVolumeOptions::new().fat_type(fatfs::FatType::Fat32).bytes_per_cluster(512).total_sectors(PART)).unwrap();
    k.sektoren.insert(0, mbr(&[(0x0C, START, PART), (0x41, SYSTEM, 4096)]));
    for i in 0..8 { k.sektoren.insert(SYSTEM + i, [0x5A; 512]); }
    anlegen(&mut k, "ETHLOAD.M65", &[0x78; 700]);
    anlegen(&mut k, "Ein langer Dateiname.txt", b"bleibt");
    k
}

fn abbild(saat: u32) -> Vec<u8> { (0..D81_LAENGE as u32).map(|i| (i.wrapping_mul(2654435761).wrapping_add(saat) >> 13) as u8).collect() }

fn sitzung(g: Geraet) -> Sitzung<Geraet> { Sitzung::neu(g) }

/// Kopieren über das nachgebildete Gerät, also durch die echten Ethlets
fn kopieren(s: &mut Sitzung<Geraet>, name: &str, daten: &[u8]) -> Result<m65sd::Kopie, String> {
    m65sd::kopieren(&mut SdKarte::neu(s), &[], name, daten, false, &mut |_, _| {}).map_err(|e| e.to_string())
}
/// Wie `kopieren`, mit bestätigtem Ersetzen
fn ersetzen(s: &mut Sitzung<Geraet>, name: &str, daten: &[u8]) -> Result<m65sd::Kopie, String> {
    m65sd::kopieren(&mut SdKarte::neu(s), &[], name, daten, true, &mut |_, _| {}).map_err(|e| e.to_string())
}

/// Unverändert: Partitionstabelle, Startsektor und Reserve der FAT32-Partition (außer FSInfo) und alles ab der Systempartition
fn unberuehrt(vorher: &Karte, g: &Geraet) {
    assert!(!g.sektor0_tor_geoeffnet, "das Schreib-Tor fuer Sektor 0 darf nie geoeffnet werden");
    for s in &g.geschrieben { assert!(*s == START + 1 || (*s >= START + 8 && *s < SYSTEM), "unerlaubt geschrieben: Sektor {s}"); }
    for s in (0..START + 1).chain(START + 2..START + 8).chain(SYSTEM..SYSTEM + 16) { assert_eq!(vorher.lesen(s), g.karte.lesen(s), "Sektor {s} veraendert"); }
}

#[cfg(target_os = "macos")]
fn fsck(datei: &std::path::Path) {
    let o = std::process::Command::new("/sbin/fsck_msdos").arg("-n").arg(datei).output().unwrap();
    let t = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    // `fatfs` formatiert mit unbekanntem Zähler der freien Cluster, und unbekannt lassen wir ihn: nur diese Meldung (samt Rückfrage) gilt nicht
    let ohne: String = t.lines().filter(|z| !z.contains("Free space in FSInfo block is unset") && z.trim() != "Fix?" && z.trim() != ": no").collect::<Vec<_>>().join("\n");
    let t_klein = ohne.to_lowercase();
    assert!(o.status.success() && !["wrong", "invalid", "error", "lost", "fix", "mismatch", "differ"].iter().any(|w| t_klein.contains(w)), "fsck_msdos: {t}");
}
#[cfg(target_os = "macos")]
fn fsck_karte(karte: &Karte) {
    let p = std::env::temp_dir().join(format!("vc-m65sd-fsck-{}-{:p}.img", std::process::id(), karte));
    let mut f = std::fs::File::create(&p).unwrap();
    f.set_len(PART as u64 * 512).unwrap();
    for (s, d) in karte.sektoren.range(START..SYSTEM) { f.seek(SeekFrom::Start((*s - START) as u64 * 512)).unwrap(); f.write_all(d).unwrap(); }
    drop(f);
    fsck(&p);
    let _ = std::fs::remove_file(&p);
}
#[cfg(not(target_os = "macos"))]
fn fsck_karte(_: &Karte) {}

// ---- Ethlets einzeln ------------------------------------------------------------------------------------------

fn einzeln(g: &mut Geraet, p: &[u8]) -> Vec<u8> {
    let r = g.empfange_rahmen(p);
    assert_eq!(r.len(), 1, "genau eine Antwort");
    let r = r[0].clone();
    let hin = rahmen(p);
    assert_eq!(r.len(), 62 + ethlet::NUTZTEIL);
    assert_eq!((&r[0..6], &r[6..12]), (&hin[6..12], &hin[0..6]), "MAC vertauscht");
    assert_eq!((&r[22..38], &r[38..54]), (&hin[38..54], &hin[22..38]), "IPv6 vertauscht");
    assert_eq!((&r[54..56], &r[56..58]), (&hin[56..58], &hin[54..56]), "Ports vertauscht");
    assert_eq!(&r[62..62 + ethlet::FOLGE], &p[..ethlet::FOLGE], "Code kommt unveraendert zurueck");
    r[62..].to_vec()
}

#[test]
fn ethlet_lesen_liefert_den_sektor() {
    let mut k = Karte::default();
    let mut s = [0u8; 512]; for (i, b) in s.iter_mut().enumerate() { *b = (i % 253) as u8; }
    k.sektoren.insert(0x0102_0304, s);
    let mut g = Geraet::neu(k);
    let a = einzeln(&mut g, &ethlet::sd_lesen(0x0102_0304));
    assert_eq!(a[ethlet::SD_ERGEBNIS], 0);
    assert_eq!(&a[ethlet::DATEN..ethlet::DATEN + 512], &s[..]);
    assert_eq!(a[ethlet::SD_KARTE] & 0x10, 0x10);
    assert!(g.geschrieben.is_empty());
    // die Pufferwahl ist danach wieder wie vorher
    for wahl in [0x00u8, 0x80] { g.pufferwahl = wahl; einzeln(&mut g, &ethlet::sd_lesen(1)); einzeln(&mut g, &ethlet::sd_schreiben(5000, &s, 2049, 90_000)); assert_eq!(g.pufferwahl, wahl); }
    g.geschrieben.clear();
    // beschädigte Sektornummer: nichts tun
    let mut p = ethlet::sd_lesen(5); p[ethlet::SD_SEKTOR] ^= 1;
    assert_eq!(einzeln(&mut g, &p)[ethlet::SD_ERGEBNIS], 3);
}

#[test]
fn ethlet_schreiben_schreibt_nur_im_freigegebenen_bereich() {
    let mut g = Geraet::neu(Karte::default());
    let daten: Vec<u8> = (0..512).map(|i| (i * 7 % 256) as u8).collect();
    let a = einzeln(&mut g, &ethlet::sd_schreiben(5000, &daten, 2049, 90_000));
    assert_eq!(a[ethlet::SD_ERGEBNIS], 0);
    assert_eq!(&g.karte.lesen(5000)[..], &daten[..]);
    assert_eq!(g.geschrieben, vec![5000]);
    // Grenzen eingeschlossen
    for s in [2049, 90_000] { assert_eq!(einzeln(&mut g, &ethlet::sd_schreiben(s, &daten, 2049, 90_000))[ethlet::SD_ERGEBNIS], 0, "{s}"); }
    g.geschrieben.clear();
    for s in [0, 1, 2048, 90_001, 0x0100_0000, u32::MAX] {
        assert_eq!(einzeln(&mut g, &ethlet::sd_schreiben(s, &daten, 2049, 90_000))[ethlet::SD_ERGEBNIS], 4, "Sektor {s}");
    }
    assert_eq!(einzeln(&mut g, &ethlet::sd_schreiben(0, &daten, 0, 90_000))[ethlet::SD_ERGEBNIS], 4, "Sektor 0 auch bei Bereich ab 0");
    // beschädigte Pakete: Sektornummer, Daten (auch in der zweiten Hälfte), Prüfsumme
    let gut = ethlet::sd_schreiben(5000, &daten, 2049, 90_000);
    for lage in [ethlet::SD_SEKTOR + 2, ethlet::SD_GEGENSEKTOR, ethlet::DATEN, ethlet::DATEN + 511, ethlet::SD_PRUEFSUMME, ethlet::SD_PRUEFSUMME + 1] {
        let mut p = gut.clone(); p[lage] ^= 0x10;
        assert_eq!(einzeln(&mut g, &p)[ethlet::SD_ERGEBNIS], 3, "Lage {lage:#X}");
    }
    // zwei vertauschte Bytes fallen durch die zweite Summe auf
    let mut p = gut.clone(); p.swap(ethlet::DATEN + 10, ethlet::DATEN + 11);
    assert_eq!(einzeln(&mut g, &p)[ethlet::SD_ERGEBNIS], 3);
    assert!(g.geschrieben.is_empty() && !g.sektor0_tor_geoeffnet);
}

#[test]
fn ethlet_meldet_kartenfehler_ohne_haengen() {
    let daten = [1u8; 512];
    let p = ethlet::sd_schreiben(5000, &daten, 2049, 90_000);
    let mut g = Geraet::neu(Karte::default()); g.stoerung.kein_sdhc = true;
    assert_eq!(einzeln(&mut g, &p)[ethlet::SD_ERGEBNIS], 5);
    assert_eq!(einzeln(&mut g, &ethlet::sd_lesen(1))[ethlet::SD_ERGEBNIS], 5);
    let mut g = Geraet::neu(Karte::default()); g.stoerung.kartenfehler = true;
    assert_eq!(einzeln(&mut g, &p)[ethlet::SD_ERGEBNIS], 2);
    assert_eq!(einzeln(&mut g, &ethlet::sd_lesen(1))[ethlet::SD_ERGEBNIS], 2);
    let mut g = Geraet::neu(Karte::default()); g.stoerung.bleibt_beschaeftigt = true;
    assert_eq!(einzeln(&mut g, &p)[ethlet::SD_ERGEBNIS], 1);
    assert!(g.geschrieben.is_empty());
}

#[test]
fn ethlet_haengt_ein_und_meldet_den_hypervisorfehler() {
    let mut g = Geraet::neu(Karte::default()); g.abbilder = vec!["DEMO.D81".into(), "ABCD1234.D81".into()];
    let mut s = sitzung(g);
    m65sd::einhaengen(&mut s, &[], "ABCD1234.D81", 8).unwrap();
    assert_eq!(s.strecke().eingehaengt.as_deref(), Some("ABCD1234.D81"));
    m65sd::einhaengen(&mut s, &[], "DEMO.D81", 8).unwrap();
    assert_eq!(s.strecke().eingehaengt.as_deref(), Some("DEMO.D81"));
    let e = m65sd::einhaengen(&mut s, &[], "FEHLT.D81", 8).unwrap_err();
    assert!(e.contains("$88"), "{e}");
    assert!(m65sd::einhaengen(&mut s, &[], "ZU/LANG.D81", 8).is_err());
}

/// `einzeln` prüft über das Gerät jede UDP-Prüfsumme; hier die Fälle mit vielen Überträgen und der Prüfsumme 0
#[test]
fn ethlet_antworten_haben_gueltige_udp_pruefsummen() {
    let mut k = Karte::default();
    let mut muster = vec![[0u8; 512], [0xFF; 512]];
    for saat in 0..40u32 {
        let mut x = [0u8; 512];
        for (i, b) in x.iter_mut().enumerate() { *b = ((i as u32 + 1).wrapping_mul(2654435761).wrapping_add(saat.wrapping_mul(40503)) >> 11) as u8 | if saat % 3 == 0 { 0xF0 } else { 0 }; }
        muster.push(x);
    }
    for (i, m) in muster.iter().enumerate() { k.sektoren.insert(100 + i as u32, *m); }
    let mut g = Geraet::neu(k);
    for (i, m) in muster.iter().enumerate() {
        let mut p = ethlet::sd_lesen(100 + i as u32);
        p[ethlet::FOLGE] = i as u8;
        assert_eq!(&einzeln(&mut g, &p)[ethlet::DATEN..ethlet::DATEN + 512], &m[..]);
        einzeln(&mut g, &ethlet::sd_schreiben(5000, m, 2049, 90_000));
    }
    // Pakete so wählen, dass die Summe der Antwort $FFFF ist: gesendet werden muss dann $FFFF statt 0
    g.abbilder = vec!["DEMO.D81".into()];
    for mut p in [ethlet::sd_lesen(100), ethlet::sd_schreiben(5000, &[3; 512], 2049, 90_000), ethlet::einhaengen(&[], "DEMO.D81", 8), ethlet::einhaengen(&[], "DEMO.D81", 9)] {
        let stelle = 0x4FE; // hinter allem, was die Ethlets lesen oder ändern
        assert_eq!(&p[stelle..stelle + 2], [0, 0]);
        let c = g.empfange_rahmen(&p)[0][60..62].to_vec();
        p[stelle..stelle + 2].copy_from_slice(&c);
        assert_eq!(&g.empfange_rahmen(&p)[0][60..62], [0xFF, 0xFF], "Ethlet {}", p[1]);
    }
}

// ---- Dateisystem über die Ethlets -------------------------------------------------------------------------------

#[test]
fn neues_abbild_kommt_zusammenhaengend_auf_die_karte() {
    let vorher = karte();
    let daten = abbild(1);
    let mut s = sitzung(Geraet::neu(vorher.clone()));
    let r = kopieren(&mut s, "DEMO.D81", &daten).unwrap();
    assert!(r.neu && r.unveraendert == 0 && r.geschrieben >= 1600, "{r:?}");
    let g = s.strecke();
    unberuehrt(&vorher, g);
    assert_eq!(inhalt(&g.karte, "DEMO.D81"), daten);
    assert_eq!(inhalt(&g.karte, "ETHLOAD.M65"), vec![0x78; 700]);
    assert_eq!(inhalt(&g.karte, "Ein langer Dateiname.txt"), b"bleibt");
    // jeder Sektor genau einmal geschrieben
    let mut einmal = g.geschrieben.clone(); einmal.sort_unstable(); einmal.dedup();
    assert_eq!(einmal.len(), g.geschrieben.len());
    // zusammenhängend: ein zweiter Plan findet die Datei als „ersetzen“, und die Kette ist lückenlos
    let mut sd = SdKarte::neu(&mut s);
    let v = fat32::oeffnen(&mut sd).unwrap();
    let plan = fat32::planen(&mut sd, &v, &[], "DEMO.D81", D81_LAENGE as u32).unwrap();
    assert!(!plan.neu && plan.cluster == 1600);
    assert_eq!(fat32::vergleichen(&mut sd, &plan, &daten).unwrap(), 0);
    let namen: Vec<String> = fat32::verzeichnis(&mut sd, &v).unwrap().into_iter().map(|e| e.name).collect();
    assert!(namen.contains(&"DEMO.D81".to_string()), "{namen:?}");
    fsck_karte(&s.strecke().karte);
}

#[test]
fn ersetzen_schreibt_nur_die_geaenderten_sektoren() {
    let mut k = karte();
    let alt = abbild(2);
    anlegen(&mut k, "DEMO.D81", &alt);
    let vorher = k.clone();
    let mut neu = alt.clone(); neu[0] ^= 1; neu[512 * 700 + 5] ^= 1; neu[D81_LAENGE - 1] ^= 1;
    let mut s = sitzung(Geraet::neu(k));
    let r = ersetzen(&mut s, "DEMO.D81", &neu).unwrap();
    assert!(!r.neu && r.geschrieben == 3 && r.unveraendert == 1597, "{r:?}");
    unberuehrt(&vorher, s.strecke());
    assert_eq!(inhalt(&s.strecke().karte, "DEMO.D81"), neu);
    fsck_karte(&s.strecke().karte);
}

#[test]
fn ohne_bestaetigung_wird_nie_ersetzt() {
    let mut k = karte();
    let alt = abbild(2);
    anlegen(&mut k, "DEMO.D81", &alt);
    let vorher = k.clone();
    let mut s = sitzung(Geraet::neu(k));
    // ein einziges abweichendes Byte (ein Spielstand) genügt, auch ganz am Ende
    for stelle in [0, D81_LAENGE - 1] {
        let mut neu = alt.clone(); neu[stelle] ^= 1;
        let e = m65sd::kopieren(&mut SdKarte::neu(&mut s), &[], "DEMO.D81", &neu, false, &mut |_, _| {}).unwrap_err();
        assert_eq!(e, m65sd::Fehler::Verschieden { name: "DEMO.D81".into() });
    }
    // gleicher Inhalt: ohne Frage, ohne Schreibzugriff
    let r = kopieren(&mut s, "DEMO.D81", &alt).unwrap();
    assert!(!r.neu && r.geschrieben == 0 && r.unveraendert == 1600, "{r:?}");
    assert!(s.strecke().geschrieben.is_empty() && vorher.sektoren == s.strecke().karte.sektoren);

    // im ganzen Ablauf: nichts geschrieben, nichts eingehängt, kein Programm geladen
    let mut g = Geraet::neu(vorher.clone()); g.abbilder = vec!["DEMO.D81".into()];
    let mut l = Lader::neu(g);
    let neu = abbild(11);
    let mut auftrag = m65sd::Auftrag { ordner: &[], name: "DEMO.D81", daten: &neu, einhaengen: true, programm: None, ersetzen: false, zweite: None };
    assert!(matches!(m65sd::diskette(&mut l, &auftrag, &mut |_, _| {}), Err(m65sd::Fehler::Verschieden { .. })));
    let g = l.sitzung.strecke();
    assert!(g.geschrieben.is_empty() && g.eingehaengt.is_none() && g.pakete.iter().all(|k| *k == ethlet::KENNUNG_SDLESEN));
    // mit Bestätigung auf derselben Verbindung
    auftrag.ersetzen = true;
    m65sd::diskette(&mut l, &auftrag, &mut |_, _| {}).unwrap();
    assert_eq!(l.sitzung.strecke().eingehaengt.as_deref(), Some("DEMO.D81"));
    assert_eq!(inhalt(&l.sitzung.strecke().karte, "DEMO.D81"), neu);
}

#[test]
fn verwaister_namensteil_vor_der_endemarke() {
    std::env::set_var("VC_LANG", "de");
    // Verzeichnissektor und erster Platz mit Endemarke
    let ende = |k: &Karte| -> (u32, usize) {
        let mut m = MemSektoren(k.clone());
        let v = fat32::oeffnen(&mut m).unwrap();
        let s = v.daten_start + (v.wurzel - 2) * v.je_cluster;
        (s, (0..16).find(|i| k.lesen(s)[i * 32] == 0).unwrap() * 32)
    };
    let namensteil = |k: &mut Karte, s: u32, o: usize| { let mut x = k.lesen(s); x[o] = 0x41; x[o + 1] = b'x'; x[o + 11] = 0x0F; k.sektoren.insert(s, x); };
    // ohne freien Platz davor: abbrechen, statt hinter die Endemarke zu schreiben
    let mut k = karte();
    let (s, o) = ende(&k);
    namensteil(&mut k, s, o);
    assert!(o + 64 <= 512);
    verweigert(k, "DEMO.D81", "nicht in Ordnung");
    // mit gelöschtem Platz davor: den nehmen
    let mut k = karte();
    anlegen(&mut k, "WEG.BIN", &[1; 10]);
    anlegen(&mut k, "DA.BIN", &[2; 10]);
    { let f = fs(&mut k); f.root_dir().remove("WEG.BIN").unwrap(); }
    let (s, o) = ende(&k);
    namensteil(&mut k, s, o);
    let mut sd = MemSektoren(k.clone());
    let v = fat32::oeffnen(&mut sd).unwrap();
    let p = fat32::planen(&mut sd, &v, &[], "DEMO.D81", D81_LAENGE as u32).unwrap();
    let (es, el) = p.eintrag.unwrap();
    assert!(es == s && el < o && k.lesen(es)[el] == 0xE5, "{es} {el}");
    m65sd::kopieren(&mut sd, &[], "DEMO.D81", &abbild(12), false, &mut |_, _| {}).unwrap();
    assert_eq!(inhalt(&sd.0, "DEMO.D81"), abbild(12));
}

#[test]
fn paketverlust_aendert_das_ergebnis_nicht() {
    let vorher = karte();
    let daten = abbild(3);
    let mut g = Geraet::neu(vorher.clone());
    g.stoerung.verliere_anfrage = 211; g.stoerung.verliere_antwort = 197;
    let mut s = sitzung(g);
    // kurze Fristen, damit der Test nicht auf die verlorenen Pakete wartet
    s.zeiten = Zeiten { frist: std::time::Duration::from_millis(5), versuche: 8, fenster: 4 };
    let r = kopieren(&mut s, "DEMO.D81", &daten).unwrap();
    assert!(r.geschrieben >= 1600);
    unberuehrt(&vorher, s.strecke());
    assert_eq!(inhalt(&s.strecke().karte, "DEMO.D81"), daten);
    fsck_karte(&s.strecke().karte);
}

#[test]
fn freier_platz_mit_luecken() {
    let mut k = karte();
    // Lücken kleiner als ein D81 in den freien Platz reißen
    for i in 0..6 { anlegen(&mut k, &format!("A{i}.BIN"), &vec![i; 300_000]); anlegen(&mut k, &format!("B{i}.BIN"), &vec![i; 5_000]); }
    { let f = fs(&mut k); for i in 0..6 { f.root_dir().remove(&format!("A{i}.BIN")).unwrap(); } }
    let daten = abbild(4);
    let mut s = sitzung(Geraet::neu(k));
    kopieren(&mut s, "DEMO.D81", &daten).unwrap();
    for i in 0..6 { assert_eq!(inhalt(&s.strecke().karte, &format!("B{i}.BIN")), vec![i; 5_000]); }
    assert_eq!(inhalt(&s.strecke().karte, "DEMO.D81"), daten);
    let mut sd = SdKarte::neu(&mut s);
    let v = fat32::oeffnen(&mut sd).unwrap();
    assert!(!fat32::planen(&mut sd, &v, &[], "DEMO.D81", D81_LAENGE as u32).unwrap().neu, "zusammenhaengend");
    fsck_karte(&s.strecke().karte);
}

/// Ein Abbruch ohne jeden Schreibzugriff
fn verweigert(k: Karte, name: &str, erwartet: &str) {
    let vorher = k.clone();
    let mut s = sitzung(Geraet::neu(k));
    let e = kopieren(&mut s, name, &abbild(9)).unwrap_err();
    assert!(e.contains(erwartet), "{e}");
    assert!(s.strecke().geschrieben.is_empty(), "{e}: geschrieben");
    assert!(vorher.sektoren == s.strecke().karte.sektoren);
}

#[test]
fn bei_unklarheit_wird_nichts_geschrieben() {
    std::env::set_var("VC_LANG", "de");
    // gleicher Name, andere Größe
    let mut k = karte(); anlegen(&mut k, "DEMO.D81", &[1; 1000]);
    verweigert(k, "DEMO.D81", "anders groß");
    // gleicher Name, richtige Größe, aber zerstückelt
    let mut k = karte();
    anlegen(&mut k, "DEMO.D81", &vec![1; D81_LAENGE / 2]);
    anlegen(&mut k, "KEIL.BIN", &[2; 512]);
    { let f = fs(&mut k); let mut d = f.root_dir().open_file("DEMO.D81").unwrap(); d.seek(SeekFrom::End(0)).unwrap(); d.write_all(&vec![1; D81_LAENGE / 2]).unwrap(); }
    verweigert(k, "DEMO.D81", "nicht zusammenhängend");
    // ein Ordner dieses Namens
    let mut k = karte(); { let f = fs(&mut k); f.root_dir().create_dir("DEMO.D81").unwrap(); }
    verweigert(k, "DEMO.D81", "etwas anderes");
    // schreibgeschützte Datei
    let mut k = karte(); anlegen(&mut k, "DEMO.D81", &abbild(5));
    setze_attribut(&mut k, b"DEMO    D81", 0x21);
    verweigert(k, "DEMO.D81", "etwas anderes");
    // Systemabbild und falsche Länge
    verweigert(karte(), "MEGA65.D81", "System");
    // zwei FAT32-Partitionen, keine, Überlappung, kein MBR
    let mut k = karte(); k.sektoren.insert(0, mbr(&[(0x0C, START, PART), (0x0C, SYSTEM, 4096)]));
    verweigert(k, "DEMO.D81", "genau eine");
    let mut k = karte(); k.sektoren.insert(0, mbr(&[(0x07, START, PART)]));
    verweigert(k, "DEMO.D81", "genau eine");
    let mut k = karte(); k.sektoren.insert(0, mbr(&[(0x0C, START, PART), (0x41, SYSTEM - 8, 4096)]));
    verweigert(k, "DEMO.D81", "nicht unterstützt");
    let mut k = karte(); k.sektoren.remove(&0);
    verweigert(k, "DEMO.D81", "Partitionstabelle");
    // die beiden FATs sind verschieden
    let mut k = karte();
    let v = fat32::oeffnen(&mut MemSektoren(k.clone())).unwrap();
    let frei = fat32::planen(&mut MemSektoren(k.clone()), &v, &[], "DEMO.D81", D81_LAENGE as u32).unwrap().erster_cluster;
    let zweite = v.fat_start + v.fat_sektoren + frei / 128;
    let mut x = k.lesen(zweite); x[500] ^= 1; k.sektoren.insert(zweite, x);
    verweigert(k, "DEMO.D81", "FAT 1 und FAT 2 sind verschieden");
}

fn setze_attribut(k: &mut Karte, name: &[u8; 11], attribut: u8) {
    let treffer: Vec<(u32, usize)> = k.sektoren.range(START..SYSTEM).flat_map(|(s, d)| (0..16).filter(|i| &d[i * 32..i * 32 + 11] == name).map(move |i| (*s, i * 32))).collect();
    assert_eq!(treffer.len(), 1);
    let (s, o) = treffer[0];
    k.sektoren.get_mut(&s).unwrap()[o + 11] = attribut;
}

/// Sektoren direkt aus dem Speicher, für Tests ohne das Gerät
struct MemSektoren(Karte);
impl Sektoren for MemSektoren {
    fn lesen(&mut self, a: u32, n: u32) -> Result<Vec<u8>, String> { Ok((a..a + n).flat_map(|s| self.0.lesen(s)).collect()) }
    fn schreiben(&mut self, s: u32, d: &[u8]) -> Result<(), String> { let mut x = [0; 512]; x.copy_from_slice(d); self.0.sektoren.insert(s, x); Ok(()) }
    fn freigeben(&mut self, _: u32, _: u32) {}
}

#[test]
fn abweichung_beim_zuruecklesen_bricht_sofort_ab() {
    std::env::set_var("VC_LANG", "de");
    let k = karte();
    let v = fat32::oeffnen(&mut MemSektoren(k.clone())).unwrap();
    let plan = fat32::planen(&mut MemSektoren(k.clone()), &v, &[], "DEMO.D81", D81_LAENGE as u32).unwrap();
    let mut g = Geraet::neu(k);
    g.stoerung.schreibt_falsch = Some(plan.daten_sektor + 3);
    let mut s = sitzung(g);
    let e = kopieren(&mut s, "DEMO.D81", &abbild(6)).unwrap_err();
    assert!(e.contains("liest sich anders"), "{e}");
    assert_eq!(s.strecke().geschrieben.len(), 4, "nach dem fehlerhaften Sektor nichts mehr");
}

#[test]
fn ohne_freigabe_und_ausserhalb_wird_nicht_gesendet() {
    let mut s = sitzung(Geraet::neu(karte()));
    let mut d = SdKarte::neu(&mut s);
    assert!(d.schreiben(5000, &[0; SEKTOR]).is_err(), "ohne Freigabe");
    d.freigeben(0, 100);
    assert!(d.schreiben(0, &[0; SEKTOR]).is_err(), "Sektor 0");
    assert!(d.schreiben(101, &[0; SEKTOR]).is_err());
    assert!(d.schreiben(5, &[0; 100]).is_err());
    assert!(s.strecke().pakete.is_empty(), "kein Paket verschickt");
}

#[test]
fn nach_basic_schreibt_ein_leeres_programm() {
    let mut l = Lader::neu(Geraet::neu(Karte::default()));
    m65sd::nach_basic(&mut l).unwrap();
    assert_eq!(l.sitzung.strecke().pakete, vec![ethlet::KENNUNG_SCHREIBEN, ethlet::KENNUNG_BASICSTART]);
}

#[test]
fn ganzer_ablauf_kopieren_einhaengen_starten() {
    let daten = abbild(10);
    let mut g = Geraet::neu(karte()); g.abbilder = vec!["DEMO.D81".into()];
    let mut l = Lader::neu(g);
    let prg = [0x01, 0x20, 0, 0, 0];
    let r = m65sd::diskette(&mut l, &m65sd::Auftrag { ordner: &[], name: "DEMO.D81", daten: &daten, einhaengen: true, programm: Some((&prg, true)), ersetzen: false, zweite: None }, &mut |_, _| {}).unwrap();
    assert!(r.neu);
    let g = l.sitzung.strecke();
    assert_eq!(g.eingehaengt.as_deref(), Some("DEMO.D81"));
    let n = g.pakete.len();
    assert_eq!(&g.pakete[n - 3..], [ethlet::KENNUNG_EINHAENGEN, ethlet::KENNUNG_SCHREIBEN, ethlet::KENNUNG_BASICSTART]);
    assert_eq!(inhalt(&g.karte, "DEMO.D81"), daten);
    // ein Fehler vor dem Senden: falsche Länge
    let mut l = Lader::neu(Geraet::neu(karte()));
    assert!(m65sd::diskette(&mut l, &m65sd::Auftrag { ordner: &[], name: "DEMO.D81", daten: &[0; 10], einhaengen: true, programm: None, ersetzen: false, zweite: None }, &mut |_, _| {}).is_err());
    assert!(l.sitzung.strecke().pakete.is_empty());
}

// ---- Gegenprobe mit einem von macOS formatierten Abbild (Datei, kein Datenträger) ----------------------------

#[cfg(target_os = "macos")]
struct Datei { f: std::fs::File, versatz: u32, mbr: [u8; 512] }
#[cfg(target_os = "macos")]
impl Sektoren for Datei {
    fn lesen(&mut self, a: u32, n: u32) -> Result<Vec<u8>, String> {
        if a == 0 { assert_eq!(n, 1); return Ok(self.mbr.to_vec()); }
        let mut b = vec![0; n as usize * 512];
        self.f.seek(SeekFrom::Start((a - self.versatz) as u64 * 512)).and_then(|_| self.f.read_exact(&mut b)).map_err(|e| e.to_string())?;
        Ok(b)
    }
    fn schreiben(&mut self, s: u32, d: &[u8]) -> Result<(), String> { assert!(s > self.versatz); self.f.seek(SeekFrom::Start((s - self.versatz) as u64 * 512)).and_then(|_| self.f.write_all(d)).map_err(|e| e.to_string()) }
    fn freigeben(&mut self, _: u32, _: u32) {}
}

#[cfg(target_os = "macos")]
#[test]
fn abbild_von_newfs_msdos_mit_verschiedenen_clustergroessen() {
    for je_cluster in [1u32, 8, 64] {
        let sektoren = (je_cluster * 66_000 + 4000).max(80_000);
        let p = std::env::temp_dir().join(format!("vc-m65sd-newfs-{}-{je_cluster}.img", std::process::id()));
        std::fs::File::create(&p).unwrap().set_len(sektoren as u64 * 512).unwrap();
        let o = std::process::Command::new("/sbin/newfs_msdos").args(["-F", "32", "-S", "512", "-h", "16", "-u", "63"])
            .args(["-c", &je_cluster.to_string(), "-s", &sektoren.to_string()]).arg(&p).output().unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        let f = std::fs::OpenOptions::new().read(true).write(true).open(&p).unwrap();
        let mut d = Datei { f, versatz: START, mbr: mbr(&[(0x0C, START, sektoren)]) };
        for (name, saat) in [("EINS.D81", 7), ("ZWEI.D81", 8), ("EINS.D81", 9)] {
            m65sd::kopieren(&mut d, &[], name, &abbild(saat), true, &mut |_, _| {}).unwrap();
            fsck(&p);
        }
        let v = fat32::oeffnen(&mut d).unwrap();
        for (name, saat) in [("EINS.D81", 9), ("ZWEI.D81", 8)] {
            let plan = fat32::planen(&mut d, &v, &[], name, D81_LAENGE as u32).unwrap();
            assert!(!plan.neu);
            assert_eq!(fat32::vergleichen(&mut d, &plan, &abbild(saat)).unwrap(), 0, "{name} bei {je_cluster}");
        }
        let _ = std::fs::remove_file(&p);
    }
}

/// Abbruch zwischen FAT 1 und FAT 2: spätere Läufe schreiben nichts, und die genannte Reparatur am PC (hier `fsck_msdos`) hilft
#[cfg(target_os = "macos")]
#[test]
fn abbruch_zwischen_den_fats_und_der_ausweg() {
    std::env::set_var("VC_LANG", "de");
    struct Abbruch { d: Datei, ab: u32, bis: u32 }
    impl Sektoren for Abbruch {
        fn lesen(&mut self, a: u32, n: u32) -> Result<Vec<u8>, String> { self.d.lesen(a, n) }
        fn schreiben(&mut self, s: u32, x: &[u8]) -> Result<(), String> {
            if s >= self.ab && s < self.bis { return Err("Verbindung weg".into()); }
            self.d.schreiben(s, x)
        }
        fn freigeben(&mut self, _: u32, _: u32) {}
    }
    let sektoren = 80_000u32;
    let p = std::env::temp_dir().join(format!("vc-m65sd-abbruch-{}.img", std::process::id()));
    std::fs::File::create(&p).unwrap().set_len(sektoren as u64 * 512).unwrap();
    let o = std::process::Command::new("/sbin/newfs_msdos").args(["-F", "32", "-S", "512", "-h", "16", "-u", "63", "-c", "1", "-s", &sektoren.to_string()]).arg(&p).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let datei = || Datei { f: std::fs::OpenOptions::new().read(true).write(true).open(&p).unwrap(), versatz: START, mbr: mbr(&[(0x0C, START, sektoren)]) };
    let v = fat32::oeffnen(&mut datei()).unwrap();
    let mut weg = Abbruch { d: datei(), ab: v.fat_start + v.fat_sektoren, bis: v.daten_start };
    assert!(m65sd::kopieren(&mut weg, &[], "DEMO.D81", &abbild(13), false, &mut |_, _| {}).is_err());
    let e = m65sd::kopieren(&mut datei(), &[], "DEMO.D81", &abbild(13), false, &mut |_, _| {}).unwrap_err().to_string();
    assert!(e.contains("FAT 1 und FAT 2") && e.contains("chkdsk"), "{e}");
    let o = std::process::Command::new("/sbin/fsck_msdos").arg("-y").arg(&p).output().unwrap();
    println!("{}", String::from_utf8_lossy(&o.stdout));
    m65sd::kopieren(&mut datei(), &[], "DEMO.D81", &abbild(13), false, &mut |_, _| {}).unwrap();
    fsck(&p);
    let _ = std::fs::remove_file(&p);
}

#[test]
fn d64_nur_bei_passender_clustergroesse() {
    let daten: Vec<u8> = (0..m65sd::D64_LAENGE).map(|i| (i / 300) as u8).collect();
    // 1 Sektor je Cluster: der Hypervisor würde das Abbild nicht annehmen, also vorher ablehnen und nichts schreiben
    let vorher = karte();
    let mut s = sitzung(Geraet::neu(vorher.clone()));
    let e = kopieren(&mut s, "DEMO.D64", &daten).unwrap_err();
    assert!(e.contains("D64"), "{e}");
    assert!(s.strecke().geschrieben.is_empty() && vorher.sektoren == s.strecke().karte.sektoren);
    // 4 Sektoren je Cluster
    let part = 300_000u32;
    let mut k = Karte::default();
    fatfs::format_volume(Ansicht { karte: &mut k, pos: 0 }, fatfs::FormatVolumeOptions::new().fat_type(fatfs::FatType::Fat32).bytes_per_cluster(2048).total_sectors(part)).unwrap();
    k.sektoren.insert(0, mbr(&[(0x0C, START, part), (0x41, START + part, 4096)]));
    let mut g = Geraet::neu(k); g.abbilder = vec!["DEMO.D64".into()];
    let mut l = Lader::neu(g);
    let auftrag = m65sd::Auftrag { ordner: &[], name: "DEMO.D64", daten: &daten, einhaengen: true, programm: None, ersetzen: false, zweite: None };
    let r = m65sd::diskette(&mut l, &auftrag, &mut |_, _| {}).unwrap();
    assert!(r.neu, "{r:?}");
    assert_eq!(l.sitzung.strecke().eingehaengt.as_deref(), Some("DEMO.D64"));
    let mut sd = SdKarte::neu(&mut l.sitzung);
    let v = fat32::oeffnen(&mut sd).unwrap();
    let plan = fat32::planen(&mut sd, &v, &[], "DEMO.D64", daten.len() as u32).unwrap();
    assert!(!plan.neu);
    assert_eq!(fat32::vergleichen(&mut sd, &plan, &daten).unwrap(), 0);
}

// ---- zweite Diskette in Laufwerk 9 (dev#108) -----------------------------------------------------------------

fn zwei<'a>(a: &'a [u8], b: &'a [u8], ja8: bool, ja9: bool, prg: &'a [u8]) -> m65sd::Auftrag<'a> {
    m65sd::Auftrag { ordner: &[], name: "ACHT.D81", daten: a, einhaengen: true, programm: Some((prg, true)), ersetzen: ja8, zweite: Some(m65sd::Zweite { name: "NEUN.D81", daten: b, ersetzen: ja9 }) }
}

fn geraet_mit(k: Karte) -> Lader<Geraet> { let mut g = Geraet::neu(k); g.abbilder = vec!["ACHT.D81".into(), "NEUN.D81".into()]; Lader::neu(g) }

#[test]
fn zwei_disketten_werden_kopiert_und_in_8_und_9_eingehaengt() {
    let (a, b, prg) = (abbild(1), abbild(2), [0x01, 0x20, 0, 0, 0]);
    let vorher = karte();
    let mut l = geraet_mit(vorher.clone());
    let r = m65sd::diskette(&mut l, &zwei(&a, &b, false, false, &prg), &mut |_, _| {}).unwrap();
    assert!(r.neu && r.zweite.as_ref().is_some_and(|z| z.neu && z.name == "NEUN.D81"), "{r:?}");
    let g = l.sitzung.strecke();
    assert_eq!((g.eingehaengt.as_deref(), g.eingehaengt9.as_deref()), (Some("ACHT.D81"), Some("NEUN.D81")));
    assert_eq!(inhalt(&g.karte, "ACHT.D81"), a);
    assert_eq!(inhalt(&g.karte, "NEUN.D81"), b);
    let n = g.pakete.len();
    assert_eq!(&g.pakete[n - 4..], [ethlet::KENNUNG_EINHAENGEN, ethlet::KENNUNG_EINHAENGEN, ethlet::KENNUNG_SCHREIBEN, ethlet::KENNUNG_BASICSTART]);
    unberuehrt(&vorher, g);
    fsck_karte(&g.karte);
}

#[test]
fn abweichende_disketten_werden_erfragt_bevor_etwas_geschrieben_ist() {
    let (a, b, prg) = (abbild(1), abbild(2), [0x01, 0x20, 0, 0, 0]);
    let mut k = karte();
    anlegen(&mut k, "ACHT.D81", &abbild(3));
    anlegen(&mut k, "NEUN.D81", &abbild(4));
    let mut l = geraet_mit(k.clone());
    // erst die zweite, dann die erste; nach keiner Rückfrage ist etwas geschrieben
    for (ja8, ja9, name) in [(false, false, "NEUN.D81"), (false, true, "ACHT.D81")] {
        let e = m65sd::diskette(&mut l, &zwei(&a, &b, ja8, ja9, &prg), &mut |_, _| {}).unwrap_err();
        assert_eq!(e, m65sd::Fehler::Verschieden { name: name.into() });
        let g = l.sitzung.strecke();
        assert!(g.geschrieben.is_empty() && g.eingehaengt.is_none() && g.eingehaengt9.is_none());
    }
    m65sd::diskette(&mut l, &zwei(&a, &b, true, true, &prg), &mut |_, _| {}).unwrap();
    assert_eq!(inhalt(&l.sitzung.strecke().karte, "NEUN.D81"), b);
}

#[test]
fn scheitert_laufwerk_9_wird_nichts_gestartet_und_8_nicht_eingehaengt() {
    let (a, b, prg) = (abbild(1), abbild(2), [0x01, 0x20, 0, 0, 0]);
    let mut l = geraet_mit(karte());
    l.sitzung.strecke().scheitert9 = true;
    let e = m65sd::diskette(&mut l, &zwei(&a, &b, false, false, &prg), &mut |_, _| {}).unwrap_err().to_string();
    assert!(e.contains('9') && e.contains("NEUN.D81"), "{e}");
    let g = l.sitzung.strecke();
    assert!(g.eingehaengt.is_none() && g.eingehaengt9.is_none());
    assert_eq!(g.pakete.last(), Some(&ethlet::KENNUNG_EINHAENGEN), "weder Programm noch BASIC-Start gesendet");
}

// ------------------------------------------------------------------------------------------------ Ordner auf der SD-Karte

fn pfad(s: &str) -> Vec<String> { m65sd::ordner_aus(s).unwrap() }

/// Karte mit „SPIELE/VC“, einer Datei „NOTIZ“, einem Ordner mit langem Namen, einem versteckten Ordner und je einer gleichnamigen
/// Diskette in Stamm und Unterordner
fn karte_mit_ordnern() -> Karte {
    let mut k = karte();
    {
        let f = fs(&mut k);
        let w = f.root_dir();
        w.create_dir("SPIELE").unwrap();
        w.create_dir("SPIELE/VC").unwrap();
        w.create_dir("VintageCoder").unwrap();
        w.create_dir("GEHEIM").unwrap();
        w.create_file("NOTIZ").unwrap().write_all(b"bleibt").unwrap();
        w.create_file("DEMO.D81").unwrap().write_all(&abbild(1)).unwrap();
        w.create_file("SPIELE/LIES.TXT").unwrap().write_all(b"auch").unwrap();
        // der Ordner wächst über einen Cluster (512 Byte: 16 Einträge)
        for i in 0..24 { w.create_file(&format!("SPIELE/VC/F{i}.TXT")).unwrap(); }
    }
    setze_attribut(&mut k, b"GEHEIM     ", 0x12);
    ordner_wie_am_pc(&mut k);
    k
}

/// `fatfs` schreibt vor `.` und `..` lange Namen und trägt bei `..` das Stammverzeichnis mit seiner Clusternummer ein; beides ist nicht
/// FAT32 und fällt `fsck` auf. Richtig: `.` und `..` sind die ersten beiden Einträge, das Stammverzeichnis heißt dort 0. Die beiden
/// frei gewordenen Plätze bekommen leere Dateien, damit sich an der Belegung nichts ändert.
fn ordner_wie_am_pc(k: &mut Karte) {
    for (_, d) in k.sektoren.range_mut(START..SYSTEM) {
        if &d[32..43] != b".          " || &d[96..107] != b"..         " { continue; }
        let (punkt, mut eltern): ([u8; 32], [u8; 32]) = (d[32..64].try_into().unwrap(), d[96..128].try_into().unwrap());
        if eltern[26..28] == [2, 0] && eltern[20..22] == [0, 0] { eltern[26] = 0; }
        d[..32].copy_from_slice(&punkt);
        d[32..64].copy_from_slice(&eltern);
        for (platz, name) in [(2, b"PUNKT1     "), (3, b"PUNKT2     ")] {
            let e = &mut d[platz * 32..platz * 32 + 32];
            e.fill(0);
            e[..11].copy_from_slice(name);
            e[11] = 0x20;
        }
    }
}

#[test]
fn angabe_des_ordners_wird_zerlegt_und_geprueft() {
    assert_eq!(pfad(""), Vec::<String>::new());
    assert_eq!(pfad(" / "), Vec::<String>::new());
    assert_eq!(pfad("/spiele/vc/"), ["SPIELE", "VC"]);
    assert_eq!(pfad("Spiele\\Alt.d81"), ["SPIELE", "ALT.D81"]);
    for falsch in ["VintageCoder", "mein ordner", "..", "a/./b", "spiele/ü", "a/b/c/d/e/f/g"] {
        let e = m65sd::ordner_aus(falsch).unwrap_err();
        assert!(e.contains("8"), "{falsch}: {e}");
    }
    assert_eq!(pfad("a/b/c/d/e/f").len(), m65sd::ORDNER_TIEFE);
}

#[test]
fn abbild_kommt_in_den_ordner_und_sonst_bleibt_alles() {
    let vorher = karte_mit_ordnern();
    let mut s = sitzung(Geraet::neu(vorher.clone()));
    let daten = abbild(20);
    let r = m65sd::kopieren(&mut SdKarte::neu(&mut s), &pfad("spiele/vc"), "DEMO.D81", &daten, false, &mut |_, _| {}).unwrap();
    assert!(r.neu);
    let g = &s.strecke();
    unberuehrt(&vorher, g);
    assert!(inhalt(&g.karte, "SPIELE/VC/DEMO.D81") == daten);
    assert!(inhalt(&g.karte, "DEMO.D81") == abbild(1), "die gleichnamige Datei im Stamm bleibt");
    for (datei, was) in [("NOTIZ", &b"bleibt"[..]), ("SPIELE/LIES.TXT", b"auch"), ("Ein langer Dateiname.txt", b"bleibt")] { assert_eq!(inhalt(&g.karte, datei), was, "{datei}"); }
    fsck_karte(&g.karte);
}

#[test]
fn die_bestaetigung_gilt_je_ordner() {
    let mut s = sitzung(Geraet::neu(karte_mit_ordnern()));
    let (alt, neu) = (abbild(21), abbild(22));
    let p = pfad("spiele");
    m65sd::kopieren(&mut SdKarte::neu(&mut s), &p, "DEMO.D81", &alt, false, &mut |_, _| {}).unwrap();
    let geschrieben = s.strecke().geschrieben.len();
    let e = m65sd::kopieren(&mut SdKarte::neu(&mut s), &p, "DEMO.D81", &neu, false, &mut |_, _| {}).unwrap_err();
    assert_eq!(e, m65sd::Fehler::Verschieden { name: "SPIELE/DEMO.D81".into() });
    assert_eq!(s.strecke().geschrieben.len(), geschrieben, "vor der Antwort wird nichts geschrieben");
    m65sd::kopieren(&mut SdKarte::neu(&mut s), &p, "DEMO.D81", &neu, true, &mut |_, _| {}).unwrap();
    assert!(inhalt(&s.strecke().karte, "SPIELE/DEMO.D81") == neu && inhalt(&s.strecke().karte, "DEMO.D81") == abbild(1));
}

#[test]
fn ordner_die_nicht_gehen_werden_gemeldet_und_nichts_wird_geschrieben() {
    let mut s = sitzung(Geraet::neu(karte_mit_ordnern()));
    for (angabe, erwartet) in [("fehlt", "FEHLT"), ("spiele/fehlt", "SPIELE/FEHLT"), ("notiz", "Datei"), ("geheim", "versteckt")] {
        let e = m65sd::kopieren(&mut SdKarte::neu(&mut s), &pfad(angabe), "DEMO.D81", &abbild(23), true, &mut |_, _| {}).unwrap_err().to_string();
        assert!(e.contains(erwartet), "{angabe}: {e}");
    }
    // ein Ordner mit langem Namen: auch sein Kurzname wird nicht angenommen
    let mut v = SdKarte::neu(&mut s);
    let e = fat32::oeffnen(&mut v).and_then(|d| fat32::ordner(&mut v, &d, &["VINTAG~1".to_string()])).unwrap_err();
    assert!(e.contains("8.3"), "{e}");
    assert!(s.strecke().geschrieben.is_empty());
}

#[test]
fn ethlet_wechselt_in_den_ordner_und_zurueck() {
    let mut k = karte_mit_ordnern();
    { let f = fs(&mut k); f.root_dir().create_file("SPIELE/VC/ACHT.D81").unwrap().write_all(b"x").unwrap(); }
    let mut s = sitzung(Geraet::neu(k));
    m65sd::einhaengen(&mut s, &pfad("spiele/vc"), "ACHT.D81", 8).unwrap();
    let g = s.strecke();
    assert_eq!((g.eingehaengt.as_deref(), g.eingehaengt_in[0].join("/")), (Some("ACHT.D81"), "SPIELE/VC".to_string()));
    assert!(s.strecke().verzeichnis.is_empty(), "danach wieder im Stammverzeichnis");
    m65sd::einhaengen(&mut s, &pfad("spiele/vc"), "ACHT.D81", 9).unwrap();
    let g = s.strecke();
    assert_eq!((g.eingehaengt9.as_deref(), g.eingehaengt_in[1].join("/")), (Some("ACHT.D81"), "SPIELE/VC".to_string()));
    // Ordner fehlt bzw. ist eine Datei: eigene Meldung mit dem Ordner; Datei fehlt im Ordner: die bekannte Meldung
    for angabe in ["spiele/nein", "notiz"] {
        let e = m65sd::einhaengen(&mut s, &pfad(angabe), "ACHT.D81", 8).unwrap_err();
        assert!(e.contains(&angabe.to_uppercase()) && e.contains('$'), "{angabe}: {e}");
    }
    let e = m65sd::einhaengen(&mut s, &pfad("spiele"), "ACHT.D81", 8).unwrap_err();
    assert!(e.contains("SPIELE/ACHT.D81") && e.contains("$88"), "{e}");
    assert!(s.strecke().verzeichnis.is_empty());
    // sechs Ebenen passen ins Paket
    let tief = pfad("a/b/c/d/e/f");
    assert_eq!(ethlet::einhaengen(&tief, "ACHT.D81", 8)[ethlet::ORDNER_ZAHL], 6);
}

#[test]
fn ganzer_ablauf_mit_ordner_und_zwei_disketten() {
    let mut l = Lader::neu(Geraet::neu(karte_mit_ordnern()));
    let (a, b) = (abbild(30), abbild(31));
    let p = pfad("spiele/vc");
    let auftrag = m65sd::Auftrag { ordner: &p, name: "ACHT.D81", daten: &a, einhaengen: true, programm: None, ersetzen: false, zweite: Some(m65sd::Zweite { name: "NEUN.D81", daten: &b, ersetzen: false }) };
    m65sd::diskette(&mut l, &auftrag, &mut |_, _| {}).unwrap();
    let g = &l.sitzung.strecke();
    assert!(inhalt(&g.karte, "SPIELE/VC/ACHT.D81") == a && inhalt(&g.karte, "SPIELE/VC/NEUN.D81") == b);
    assert_eq!((g.eingehaengt.as_deref(), g.eingehaengt9.as_deref()), (Some("ACHT.D81"), Some("NEUN.D81")));
    assert_eq!([g.eingehaengt_in[0].join("/"), g.eingehaengt_in[1].join("/")], ["SPIELE/VC", "SPIELE/VC"]);
    fsck_karte(&g.karte);
}

#[test]
fn fehlender_ordner_mit_zwei_disketten_wird_nicht_laufwerk_9_angelastet() {
    let mut l = Lader::neu(Geraet::neu(karte_mit_ordnern()));
    let (a, b) = (abbild(32), abbild(33));
    let p = pfad("nirgends");
    let auftrag = m65sd::Auftrag { ordner: &p, name: "ACHT.D81", daten: &a, einhaengen: true, programm: None, ersetzen: false, zweite: Some(m65sd::Zweite { name: "NEUN.D81", daten: &b, ersetzen: false }) };
    let e = m65sd::diskette(&mut l, &auftrag, &mut |_, _| {}).unwrap_err().to_string();
    assert!(e.contains("NIRGENDS") && !e.contains("Laufwerk 9"), "{e}");
    assert!(l.sitzung.strecke().geschrieben.is_empty());
}

/// Ordner werden nie verlängert: Ist er voll, wird gemeldet und nichts geschrieben
#[test]
fn voller_ordner_wird_gemeldet_und_nicht_verlaengert() {
    let mut k = karte_mit_ordnern();
    { let f = fs(&mut k); for i in 24..30 { f.root_dir().create_file(&format!("SPIELE/VC/F{i}.TXT")).unwrap(); } }
    let mut s = sitzung(Geraet::neu(k));
    let e = m65sd::kopieren(&mut SdKarte::neu(&mut s), &pfad("spiele/vc"), "DEMO.D81", &abbild(34), false, &mut |_, _| {}).unwrap_err().to_string();
    assert!(e.contains("kein Eintrag"), "{e}");
    assert!(s.strecke().geschrieben.is_empty());
}
