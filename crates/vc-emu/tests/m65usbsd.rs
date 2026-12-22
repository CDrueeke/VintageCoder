// SPDX-License-Identifier: GPL-3.0-or-later
//! SD-Karte des MEGA65 über USB: das **echte** Hilfsprogramm (`sdhelfer.bin`) läuft auf dem nachgebildeten Gerät, der Monitor ist
//! eine Attrappe. Nie eine Schnittstelle und nie ein echter Datenträger. Das ersetzt keinen Test am Gerät.
#[allow(dead_code)]
mod m65sd_geraet;
use m65sd_geraet::{Geraet, Karte};
use std::io::{Read, Seek, SeekFrom, Write};
use std::time::Duration;
use vc_emu::fat32::{Sektoren, SEKTOR};
use vc_emu::m65sd::{Fehler, D64_LAENGE, D81_LAENGE};
use vc_emu::m65usbsd::*;

const START: u32 = 2048;
/// Sektoren der FAT32-Partition: genug Cluster für FAT32 auch bei 4 Sektoren je Cluster
const PART: u32 = 300_000;
const SYSTEM: u32 = START + PART;
const CURLIN: u32 = 0x39;
const NDX: u32 = 0xD0;

#[derive(Default)]
struct Stoerung {
    /// BASIC nimmt die Startzeile nicht an
    startet_nicht: bool,
    /// ab diesem Auftrag antwortet niemand mehr
    verstummt_ab: Option<usize>,
    /// jedes Abholen des Puffers liefert ein falsches Byte
    liest_falsch: bool,
    /// beim Schreiben in den Puffer geht ein Byte verloren
    schreibt_falsch: bool,
}

struct Attrappe { g: Geraet, laeuft: bool, stoerung: Stoerung, auftraege: usize, schreibzugriffe: Vec<(u32, usize)> }

impl Attrappe {
    fn neu(karte: Karte) -> Attrappe {
        let mut g = Geraet::neu(karte);
        g.speicher(CURLIN, 2).copy_from_slice(&[0, 0xFF]);
        Attrappe { g, laeuft: false, stoerung: Stoerung::default(), auftraege: 0, schreibzugriffe: vec![] }
    }
    fn lauf(&mut self, befehle: usize) {
        for _ in 0..befehle {
            if !self.laeuft { return; }
            if self.g.schritt() { self.laeuft = false; }
        }
    }
    fn stumm(&self) -> bool { self.stoerung.verstummt_ab.is_some_and(|n| self.auftraege >= n) }
}

impl Monitor for Attrappe {
    fn lesen(&mut self, a: u32, n: usize) -> Result<Vec<u8>, String> {
        if !self.stumm() { self.lauf(20_000); }
        let mut d = self.g.speicher(a, n).to_vec();
        if self.stoerung.liest_falsch && a == ADR_PUFFER { d[3] ^= 0x20; }
        Ok(d)
    }
    fn schreiben(&mut self, a: u32, daten: &[u8]) -> Result<(), String> {
        self.schreibzugriffe.push((a, daten.len()));
        self.g.speicher(a, daten.len()).copy_from_slice(daten);
        if self.stoerung.schreibt_falsch && a == ADR_PUFFER { self.g.speicher(a, daten.len())[9] ^= 1; }
        if a == ADR_ANFRAGE { self.auftraege += 1; }
        if a == NDX && daten[0] > 0 {
            assert_eq!(self.g.speicher(0x2B0, daten[0] as usize), b"SYS6144:\r");
            self.g.speicher(NDX, 1)[0] = 0;
            if !self.stoerung.startet_nicht { self.g.rufen(0x1800); self.laeuft = true; }
        }
        Ok(())
    }
}

fn fristen() -> Fristen { Fristen { start: Duration::from_millis(300), auftrag: Duration::from_millis(1500) } }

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

/// FAT32-Partition mit `je_cluster` Sektoren, dahinter die Systempartition
fn karte(je_cluster: u32) -> Karte {
    let mut k = Karte::default();
    fatfs::format_volume(Ansicht { karte: &mut k, pos: 0 }, fatfs::FormatVolumeOptions::new().fat_type(fatfs::FatType::Fat32).bytes_per_cluster(512 * je_cluster).total_sectors(PART)).unwrap();
    let mut m = [0u8; 512];
    for (i, (typ, start, n)) in [(0x0Cu8, START, PART), (0x41, SYSTEM, 4096)].iter().enumerate() {
        let e = &mut m[0x1BE + 16 * i..0x1BE + 16 * i + 16];
        e[4] = *typ; e[8..12].copy_from_slice(&start.to_le_bytes()); e[12..16].copy_from_slice(&n.to_le_bytes());
    }
    m[510] = 0x55; m[511] = 0xAA;
    k.sektoren.insert(0, m);
    k
}

fn inhalt(karte: &Karte, name: &str) -> Vec<u8> {
    let mut k = karte.clone();
    let f = fatfs::FileSystem::new(Ansicht { karte: &mut k, pos: 0 }, fatfs::FsOptions::new()).unwrap();
    let mut v = vec![]; f.root_dir().open_file(name).unwrap_or_else(|e| panic!("{name}: {e}")).read_to_end(&mut v).unwrap(); v
}

/// Abbild mit Inhalt und, wie meist, vielen leeren Sektoren
fn abbild(laenge: usize) -> Vec<u8> { (0..laenge).map(|i| if i < 20 * 512 { (i * 7 / 3 + i / 512) as u8 } else { 0 }).collect() }

fn lauf(m: &mut Attrappe, name: &str, daten: &[u8], ersetzen: bool) -> Result<vc_emu::m65sd::Kopie, Fehler> {
    diskette(m, &Auftrag { ordner: &[], name, daten, ersetzen, zweite: None }, fristen(), &mut |_, _| {})
}

fn geschuetzt(vorher: &Karte, m: &Attrappe) {
    assert!(!m.g.sektor0_tor_geoeffnet);
    for s in &m.g.geschrieben { assert!(*s == START + 1 || (*s > START + 1 && *s < SYSTEM), "unerlaubt geschrieben: Sektor {s}"); }
    for s in [0, START, SYSTEM, SYSTEM + 1] { assert_eq!(vorher.lesen(s), m.g.karte.lesen(s), "Sektor {s} verändert"); }
}

#[test]
fn d81_und_d64_kopieren_einhaengen_und_zurueck_ins_basic() {
    for (name, laenge, je) in [("DEMO.D81", D81_LAENGE, 1), ("DEMO.D64", D64_LAENGE, 4)] {
        let vorher = karte(je);
        let mut m = Attrappe::neu(vorher.clone());
        m.g.abbilder = vec![name.to_string()];
        let daten = abbild(laenge);
        let r = lauf(&mut m, name, &daten, false).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(r.neu, "{name}: {r:?}");
        assert_eq!(inhalt(&m.g.karte, name), daten, "{name}");
        assert_eq!(m.g.eingehaengt.as_deref(), Some(name));
        assert!(!m.laeuft, "das Hilfsprogramm ist beendet");
        assert_eq!(m.g.speicher(ADR_KENNUNG, 4), [0; 4]);
        geschuetzt(&vorher, &m);
        // noch einmal: gleich, ohne Schreibzugriff
        m.g.geschrieben.clear();
        let r = lauf(&mut m, name, &daten, false).unwrap();
        assert!(!r.neu && r.geschrieben == 0, "{r:?}");
        assert!(m.g.geschrieben.is_empty());
    }
}

#[test]
fn abweichende_datei_wird_nur_bestaetigt_ersetzt() {
    let mut m = Attrappe::neu(karte(1));
    m.g.abbilder = vec!["DEMO.D81".into()];
    let alt = abbild(D81_LAENGE);
    lauf(&mut m, "DEMO.D81", &alt, false).unwrap();
    m.g.geschrieben.clear();
    m.g.eingehaengt = None;
    let mut neu = alt.clone(); neu[D81_LAENGE - 1] = 9;
    assert_eq!(lauf(&mut m, "DEMO.D81", &neu, false), Err(Fehler::Verschieden { name: "DEMO.D81".into() }));
    assert!(m.g.geschrieben.is_empty() && m.g.eingehaengt.is_none() && !m.laeuft);
    let r = lauf(&mut m, "DEMO.D81", &neu, true).unwrap();
    assert!(!r.neu && r.geschrieben == 1, "{r:?}");
    assert_eq!(inhalt(&m.g.karte, "DEMO.D81"), neu);
}

#[test]
fn ohne_prompt_oder_start_wird_nichts_auf_die_karte_geschrieben() {
    // ein Programm läuft: nicht einmal der Speicher wird angefasst
    for (adresse, wert) in [(CURLIN + 1, 0u8), (NDX, 1)] {
        let mut m = Attrappe::neu(karte(1));
        m.g.speicher(adresse, 1)[0] = wert;
        assert!(lauf(&mut m, "DEMO.D81", &abbild(D81_LAENGE), false).is_err());
        assert!(m.schreibzugriffe.is_empty() && m.g.geschrieben.is_empty());
    }
    let mut m = Attrappe::neu(karte(1));
    m.stoerung.startet_nicht = true;
    assert!(lauf(&mut m, "DEMO.D81", &abbild(D81_LAENGE), false).is_err());
    assert!(m.g.geschrieben.is_empty() && m.g.speicher(NDX, 1)[0] == 0);
    // falsche Länge: keine Verbindung zum Gerät nötig
    let mut m = Attrappe::neu(karte(1));
    assert!(lauf(&mut m, "DEMO.D81", &[1; 100], false).is_err());
    assert!(m.schreibzugriffe.is_empty());
}

#[test]
fn d64_wird_bei_unpassender_clustergroesse_abgelehnt() {
    let vorher = karte(1);
    let mut m = Attrappe::neu(vorher.clone());
    let e = lauf(&mut m, "DEMO.D64", &abbild(D64_LAENGE), false).unwrap_err();
    assert!(matches!(e, Fehler::Sonst(_)), "{e:?}");
    assert!(m.g.geschrieben.is_empty() && !m.laeuft);
    assert_eq!(vorher.sektoren, m.g.karte.sektoren);
}

#[test]
fn stoerungen_fuehren_zum_abbruch_statt_zu_falschen_daten() {
    let daten = abbild(D81_LAENGE);
    // falsch gelesener Sektor (schon die Partitionstabelle): nichts wird geschrieben
    let mut m = Attrappe::neu(karte(1));
    m.stoerung.liest_falsch = true;
    assert!(lauf(&mut m, "DEMO.D81", &daten, false).is_err());
    assert!(m.g.geschrieben.is_empty());
    // verfälschter Puffer: das Gerät weist den Sektor ab
    let mut m = Attrappe::neu(karte(1));
    m.stoerung.schreibt_falsch = true;
    assert!(lauf(&mut m, "DEMO.D81", &daten, false).is_err());
    assert!(m.g.geschrieben.is_empty() && !m.laeuft);
    // das Gerät verstummt: Abbruch nach der Frist
    let mut m = Attrappe::neu(karte(1));
    m.stoerung.verstummt_ab = Some(3);
    assert!(lauf(&mut m, "DEMO.D81", &daten, false).is_err());
    assert!(m.g.geschrieben.is_empty());
    // Schreibfehler der Karte fällt beim Zurücklesen auf, nichts wird eingehängt
    let mut m = Attrappe::neu(karte(1));
    m.g.abbilder = vec!["DEMO.D81".into()];
    m.g.stoerung.kartenfehler = true;
    assert!(lauf(&mut m, "DEMO.D81", &daten, false).is_err());
    assert!(m.g.geschrieben.is_empty() && m.g.eingehaengt.is_none());
}

#[test]
fn geraet_schreibt_nur_im_freigegebenen_bereich_und_nie_sektor_0() {
    let mut m = Attrappe::neu(karte(1));
    let vorher = m.g.karte.clone();
    {
        let mut k = UsbKarte::starten(&mut m, fristen()).unwrap();
        // der PC weist ohne Freigabe und außerhalb selbst ab
        assert!(k.schreiben(5000, &[7; SEKTOR]).is_err());
        k.freigeben(0, 6000);
        assert!(k.schreiben(0, &[7; SEKTOR]).is_err());
        k.freigeben(4000, 6000);
        assert!(k.schreiben(6001, &[7; SEKTOR]).is_err() && k.schreiben(3999, &[7; SEKTOR]).is_err());
        k.schreiben(4000, &[7; SEKTOR]).unwrap();
        let mut d = [0u8; SEKTOR]; d[5] = 1;
        k.schreiben(6000, &d).unwrap();
        assert_eq!(k.lesen(6000, 1).unwrap(), d);
        k.beenden().unwrap();
    }
    assert_eq!(m.g.geschrieben, vec![4000, 6000]);
    geschuetzt(&vorher, &m);
    // auch mit einem fehlerhaften PC: das Gerät prüft Bereich und Sektor 0 selbst
    for (sektor, von, bis) in [(0u32, 0u32, 100u32), (99, 100, 200), (201, 100, 200)] {
        let mut m = Attrappe::neu(Karte::default());
        let k = UsbKarte::starten(&mut m, fristen()).unwrap();
        std::mem::forget(k);
        let mut b = [0u8; 8]; b[..4].copy_from_slice(&von.to_le_bytes()); b[4..].copy_from_slice(&bis.to_le_bytes());
        m.schreiben(ADR_BEREICH, &b).unwrap();
        let mut a = [0u8; 13];
        a[..4].copy_from_slice(&sektor.to_le_bytes()); a[4..8].copy_from_slice(&(!sektor).to_le_bytes());
        a[10] = befehl::SCHREIBEN; a[12] = 1;
        m.schreiben(ADR_ANFRAGE, &a).unwrap();
        m.lesen(ADR_ANTWORT, 8).unwrap();
        assert_eq!(m.lesen(ADR_ANTWORT, 2).unwrap(), [1, 4], "Sektor {sektor}");
        assert!(m.g.geschrieben.is_empty() && !m.g.sektor0_tor_geoeffnet);
    }
}

#[test]
fn ohne_auftraege_endet_das_hilfsprogramm_selbst() {
    let mut m = Attrappe::neu(Karte::default());
    let k = UsbKarte::starten(&mut m, fristen()).unwrap();
    std::mem::forget(k);
    for _ in 0..1000 { if !m.laeuft { break; } m.lauf(100_000); }
    assert!(!m.laeuft);
    assert_eq!(m.g.speicher(ADR_KENNUNG, 4), [0; 4]);
}

#[test]
fn zweite_diskette_geht_in_laufwerk_9_und_ein_fehler_dort_laesst_8_unberuehrt() {
    use vc_emu::m65sd::Zweite;
    let (a, b) = (abbild(D81_LAENGE), { let mut b = abbild(D81_LAENGE); b[0] ^= 1; b });
    for scheitert in [false, true] {
        let mut m = Attrappe::neu(karte(1));
        m.g.abbilder = vec!["ACHT.D81".into(), "NEUN.D81".into()];
        m.g.scheitert9 = scheitert;
        let auftrag = Auftrag { ordner: &[], name: "ACHT.D81", daten: &a, ersetzen: false, zweite: Some(Zweite { name: "NEUN.D81", daten: &b, ersetzen: false }) };
        let r = diskette(&mut m, &auftrag, fristen(), &mut |_, _| {});
        if scheitert {
            let e = r.unwrap_err().to_string();
            assert!(e.contains("NEUN.D81"), "{e}");
            assert!(m.g.eingehaengt.is_none() && m.g.eingehaengt9.is_none());
        } else {
            assert!(r.unwrap().zweite.is_some());
            assert_eq!((m.g.eingehaengt.as_deref(), m.g.eingehaengt9.as_deref()), (Some("ACHT.D81"), Some("NEUN.D81")));
            assert_eq!(inhalt(&m.g.karte, "NEUN.D81"), b);
        }
        assert!(!m.laeuft, "das Hilfsprogramm ist beendet");
    }
}

#[test]
fn ordner_auf_der_karte_kopieren_und_einhaengen() {
    let mut k = karte(1);
    {
        let f = fatfs::FileSystem::new(Ansicht { karte: &mut k, pos: 0 }, fatfs::FsOptions::new()).unwrap();
        f.root_dir().create_dir("SPIELE").unwrap();
        f.root_dir().create_dir("SPIELE/VC").unwrap();
    }
    let ordner = vc_emu::m65sd::ordner_aus("spiele/vc").unwrap();
    let daten = abbild(D81_LAENGE);
    let mut m = Attrappe::neu(k.clone());
    let auftrag = Auftrag { ordner: &ordner, name: "DEMO.D81", daten: &daten, ersetzen: false, zweite: None };
    diskette(&mut m, &auftrag, fristen(), &mut |_, _| {}).unwrap();
    geschuetzt(&k, &m);
    assert_eq!(inhalt(&m.g.karte, "SPIELE/VC/DEMO.D81"), daten);
    assert_eq!((m.g.eingehaengt.as_deref(), m.g.eingehaengt_in[0].join("/")), (Some("DEMO.D81"), "SPIELE/VC".to_string()));
    assert!(m.g.verzeichnis.is_empty() && !m.laeuft);
    // ein Ordner, den es nicht gibt: nichts schreiben
    let fehlt = vc_emu::m65sd::ordner_aus("spiele/nein").unwrap();
    let mut m = Attrappe::neu(k.clone());
    let e = diskette(&mut m, &Auftrag { ordner: &fehlt, name: "DEMO.D81", daten: &daten, ersetzen: false, zweite: None }, fristen(), &mut |_, _| {}).unwrap_err().to_string();
    assert!(e.contains("SPIELE/NEIN"), "{e}");
    assert!(m.g.geschrieben.is_empty());
    // wechselt der Hypervisor nicht in den Ordner, wird nichts eingehängt
    let mut m = Attrappe::neu(k);
    let mut karte = UsbKarte::starten(&mut m, fristen()).unwrap();
    let e = karte.einhaengen(&fehlt, "DEMO.D81", 8).unwrap_err();
    assert!(e.contains("SPIELE/NEIN") && e.contains("$88"), "{e}");
    drop(karte);
    assert!(m.g.eingehaengt.is_none() && m.g.verzeichnis.is_empty());
}
