// SPDX-License-Identifier: GPL-3.0-or-later
//! MEGA65-Ethlets (`data/mega65/ethlets/*.asm`): die eingebetteten Programme in `crates/vc-emu/ethlets/*.bin` sind genau die übersetzten Quellen,
//! und die Lagen der Felder in `vc_emu::m65eth::ethlet` stimmen mit den Marken der Quellen überein.
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
static ZAEHLER: AtomicUsize = AtomicUsize::new(0);
use vc_emu::m65eth::ethlet;

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn assemble(name: &str) -> (Vec<u8>, String) {
    let d = std::env::temp_dir().join(format!("vc-ethlet-{name}-{}-{}", std::process::id(), ZAEHLER.fetch_add(1, Ordering::SeqCst)));
    let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
    let src = data().join("mega65/ethlets").join(format!("{name}.asm"));
    let o = Command::new(env!("CARGO_BIN_EXE_vcc")).env("VC_TEST_ISOLATION", "1").env("VC_LANG", "de").env("VC_DATA", data()).current_dir(&d)
        .args(["asm", src.to_str().unwrap(), "--target", "mega65", "--format", "bin", "-o", "out.bin", "--export-symbols", "out.inc"]).output().unwrap();
    assert!(o.status.success(), "{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    let r = (std::fs::read(d.join("out.bin")).unwrap(), std::fs::read_to_string(d.join("out.inc")).unwrap());
    let _ = std::fs::remove_dir_all(&d); r
}
fn marke(inc: &str, name: &str) -> usize {
    // Marken unterhalb von $6840 (verschobener Block) bleiben als Abstand mit Überlauf rechenbar
    let z = inc.lines().find(|l| l.starts_with(&format!(".const {name} = "))).unwrap_or_else(|| panic!("Marke {name} fehlt:\n{inc}"));
    usize::from_str_radix(z.rsplit('$').next().unwrap().trim(), 16).unwrap().wrapping_sub(0x6840)
}
fn eingebettet(name: &str) -> Vec<u8> { std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../vc-emu/ethlets").join(format!("{name}.bin"))).unwrap() }

#[test]
fn eingebettete_ethlets_sind_die_uebersetzten_quellen() {
    for (name, code) in [("echo", ethlet::CODE_ECHO), ("schreiben", ethlet::CODE_SCHREIBEN), ("springen", ethlet::CODE_SPRINGEN), ("basicstart", ethlet::CODE_BASICSTART), ("sdlesen", ethlet::CODE_SDLESEN), ("sdschreiben", ethlet::CODE_SDSCHREIBEN), ("einhaengen", ethlet::CODE_EINHAENGEN), ("einhaengen9", ethlet::CODE_EINHAENGEN9), ("einhaengenordner", ethlet::CODE_EINHAENGEN_ORDNER), ("einhaengenordner9", ethlet::CODE_EINHAENGEN_ORDNER9)] {
        let (bin, _) = assemble(name);
        assert_eq!(bin, code, "{name}: crates/vc-emu/ethlets/{name}.bin ist veraltet (neu übersetzen: vcc asm data/mega65/ethlets/{name}.asm --target mega65 --format bin -o …)");
        assert_eq!(eingebettet(name), bin);
        assert_eq!(bin[0], 0xA9, "{name}: ETHLOAD fuehrt nur Pakete aus, die mit $A9 beginnen");
        assert!(bin.len() <= ethlet::NUTZTEIL);
    }
}

#[test]
fn lage_der_felder_stimmt_mit_den_marken_ueberein() {
    let (bin, inc) = assemble("schreiben");
    assert_eq!(bin.len(), ethlet::NUTZTEIL);
    assert_eq!(marke(&inc, "ziel_mb"), ethlet::SCHREIBEN_ZIEL_MB);
    assert_eq!(marke(&inc, "anzahl"), ethlet::SCHREIBEN_ANZAHL);
    assert_eq!(marke(&inc, "ziel_adr"), ethlet::SCHREIBEN_ZIEL_ADR);
    assert_eq!(marke(&inc, "ziel_bank"), ethlet::SCHREIBEN_ZIEL_BANK);
    assert_eq!(marke(&inc, "folge"), ethlet::FOLGE);
    assert_eq!(marke(&inc, "daten"), ethlet::DATEN);
    assert_eq!(bin[ethlet::SCHREIBEN_ZIEL_MB - 1], 0x81, "vor dem Ziel-Megabyte steht der Optionscode $81");
    for n in ["einhaengenordner", "einhaengenordner9"] {
        let (_, inc) = assemble(n);
        assert_eq!((marke(&inc, "name"), marke(&inc, "zahl"), marke(&inc, "ordner")), (ethlet::DATEN, ethlet::ORDNER_ZAHL, ethlet::ORDNER), "{n}");
    }
    let (_, inc) = assemble("springen");
    assert_eq!(marke(&inc, "ziel_ende") - 2, ethlet::SPRINGEN_ZIEL);
}

/// Liest die Auftragskette hinter `STA $D707` so wie der DMA-Baustein: je Auftrag eine Optionsliste (Ende `$00`), dann 12 Byte.
/// Gibt Anzahl der Aufträge und die Lage des ersten Befehls dahinter zurück.
fn dma_kette(bin: &[u8]) -> (usize, usize) {
    let mut p = bin.windows(3).position(|w| w == [0x8D, 0x07, 0xD7]).expect("kein STA $D707") + 3;
    let mut f018b = false;
    for auftrag in 1.. {
        while bin[p] != 0x00 { if bin[p] == 0x0B { f018b = true; } p += if bin[p] >= 0x80 { 2 } else { 1 }; }
        p += 1;
        assert!(f018b, "12-Byte-Liste ($0B) fehlt");
        let befehl = bin[p];
        assert!(befehl & !0x07 == 0, "Auftrag {auftrag}: unerwartetes Befehlsbyte ${befehl:02X} (Liste verrutscht?)");
        p += 12;
        if befehl & 0x04 == 0 { return (auftrag, p); }
    }
    unreachable!()
}

#[test]
fn verkettete_dma_auftraege_haben_je_eine_optionsliste() {
    // Echo/Springen: sieben Aufträge, danach `LDA #<Rahmenlänge`
    for code in [ethlet::CODE_ECHO, ethlet::CODE_SPRINGEN] {
        let (n, danach) = dma_kette(code);
        assert_eq!(n, 7);
        assert_eq!(&code[danach..danach + 2], [0xA9, 0x3E]);
    }
    // Schreiben: erst ein einzelner Auftrag (die Nutzdaten), dann die Antwort mit sieben Aufträgen
    let (n, danach) = dma_kette(ethlet::CODE_SCHREIBEN);
    assert_eq!(n, 1);
    let (m, ende) = dma_kette(&ethlet::CODE_SCHREIBEN[danach..]);
    assert_eq!(m, 7);
    assert_eq!(&ethlet::CODE_SCHREIBEN[danach + ende..danach + ende + 2], [0xA9, 0x3E]);
}

#[test]
fn basicstart_felder_und_auftragsketten() {
    let (bin, inc) = assemble("basicstart");
    let ablage = marke(&inc, "nachlauf_quelle");
    let in_ablage = |name: &str| marke(&inc, name).wrapping_add(0x6840) - 0xC700 + ablage;
    assert_eq!(in_ablage("programmende"), ethlet::BASICSTART_ENDE);
    assert_eq!(in_ablage("starten"), ethlet::BASICSTART_RUN);
    assert_eq!(marke(&inc, "folge"), ethlet::FOLGE);
    // Antwort (7 Aufträge), Vorbereitung (6), Nachlauf (3)
    let (a, p1) = dma_kette(&bin);
    let (b, p2) = dma_kette(&bin[p1..]);
    let (c, _) = dma_kette(&bin[p1 + p2..]);
    assert_eq!((a, b, c), (7, 6, 3));
}

#[test]
fn sd_ethlets_felder_und_verbote() {
    for name in ["sdlesen", "sdschreiben"] {
        let (bin, inc) = assemble(name);
        assert_eq!(marke(&inc, "sektor"), ethlet::SD_SEKTOR, "{name}");
        assert_eq!(marke(&inc, "gegensektor"), ethlet::SD_GEGENSEKTOR, "{name}");
        assert_eq!(marke(&inc, "folge"), ethlet::FOLGE);
        assert_eq!(marke(&inc, "daten"), ethlet::DATEN);
        assert_eq!(marke(&inc, "ergebnis"), ethlet::SD_ERGEBNIS);
        assert_eq!(marke(&inc, "karte"), ethlet::SD_KARTE);
        assert_eq!(bin[ethlet::SD_ERGEBNIS], 0xFF, "ein blosses Echo gilt nie als Erfolg");
        // nie das Schreib-Tor fuer Sektor 0 ($4D) und nie ein Steckplatzwechsel ($C0/$C1) an $D680
        for wert in [0x4Du8, 0xC0, 0xC1] { assert!(!bin.windows(5).any(|w| w == [0xA9, wert, 0x8D, 0x80, 0xD6]), "{name}: ${wert:02X} an $D680"); }
        // kein Zugriff auf $D6CF (Neustart des Cores)
        assert!(!bin.windows(2).any(|w| w == [0xCF, 0xD6]), "{name}");
    }
    let (lesen, _) = assemble("sdlesen");
    for befehl in [0x57u8, 0x03] { assert!(!lesen.windows(5).any(|w| w == [0xA9, befehl, 0x8D, 0x80, 0xD6]), "das Lese-Ethlet schreibt nie"); }
    let (_, inc) = assemble("sdschreiben");
    assert_eq!(marke(&inc, "erster"), ethlet::SD_ERSTER);
    assert_eq!(marke(&inc, "letzter"), ethlet::SD_LETZTER);
    assert_eq!(marke(&inc, "pruefsumme"), ethlet::SD_PRUEFSUMME);
    let (bin, inc) = assemble("einhaengen");
    assert_eq!(marke(&inc, "name"), ethlet::DATEN);
    assert_eq!(marke(&inc, "ergebnis"), ethlet::SD_ERGEBNIS);
    assert_eq!(marke(&inc, "fehlercode"), ethlet::EINHAENGEN_FEHLER);
    assert!(!bin.windows(2).any(|w| w == [0x80, 0xD6] || w == [0xCF, 0xD6]), "Einhaengen fasst die Kartenregister nicht an");
}
