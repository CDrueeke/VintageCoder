// SPDX-License-Identifier: GPL-3.0-or-later
//! BASIC aus mehreren Dateien, in beiden Spielarten: per `#include` zu **einem** Programm verbunden, oder als **mehrere** Programme einzeln
//! per Build erzeugt und auf Diskette übertragen. Geprüft wird bis in das Abbild.
use std::path::{Path, PathBuf};
use vc_ide::build::Ctx;
use vc_ide::diskimage::Image;
use vc_ide::projfile::*;

/// Zielsystem, Diskettenformat
const SYSTEME: [(&str, &str); 3] = [("c64", "d64"), ("mega65", "d81"), ("atari8", "atr")];

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vc-mehrteilig-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d
}
fn schreibe(root: &Path, datei: &str, text: &str) {
    let p = root.join(datei); std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, text).unwrap();
}
fn projekt(system: &str, format: &str, programme: &[&str]) -> ProjectFile {
    let files: Vec<String> = programme.iter().map(|s| s.to_string()).collect();
    ProjectFile { project: Meta { name: "Mehrteilig".into(), ..Default::default() }, targets: vec![TargetDef { id: system.into(), ..Default::default() }],
        main: Some(files[0].clone()), sources: vec![Source { targets: vec![system.into()], kind: "basic".into(), files, ..Default::default() }],
        disk: Some(DiskSpec { format: format.into(), file: format!("build/t.{format}"), ..Default::default() }), ..Default::default() }
}
fn abbild(root: &Path, datei: &str) -> Image { Image::open(&root.join(datei)).unwrap() }
fn namen(i: &Image) -> Vec<String> { i.entries.iter().map(|e| e.name.to_ascii_uppercase()).collect() }
fn listing(root: &Path, stamm: &str) -> String { std::fs::read_to_string(root.join(format!("build/{stamm}.classic.txt"))).unwrap().to_ascii_uppercase() }

/// Hauptprogramm, zwei Teile, einer davon bindet selbst einen weiteren ein; Sprünge gehen über die Dateigrenzen
fn include_quellen(root: &Path) {
    schreibe(root, "main.bas", "PRINT \"ANFANG\"\nGOSUB @titel\nGOSUB @spiel\nEND\n#include \"lib/titel.bas\"\n#include \"lib/spiel.bas\"\n");
    schreibe(root, "lib/titel.bas", "@titel:\nPRINT \"TITEL\"\nRETURN\n");
    schreibe(root, "lib/spiel.bas", "@spiel:\nPRINT \"SPIEL\"\nGOSUB @ende\nRETURN\n#include \"ende.bas\"\n");
    schreibe(root, "lib/ende.bas", "@ende:\nPRINT \"SCHLUSS\"\nRETURN\n");
}

#[test]
fn include_verbindet_mehrere_dateien_zu_einem_programm() {
    for (system, format) in SYSTEME {
        let root = tmp(&format!("include-{system}"));
        include_quellen(&root);
        let (data, pf) = (data(), projekt(system, format, &["main.bas"]));
        let r = build_project(&Ctx { root: &root, data: &data }, &pf, None);
        assert_eq!(r["ok"], true, "{system}: {r}");
        // ein Programm mit allen Teilen in der Reihenfolge der #include-Zeilen
        let l = listing(&root, "main");
        let stellen: Vec<usize> = ["ANFANG", "TITEL", "SPIEL", "SCHLUSS"].iter().map(|w| l.find(&format!("\"{w}\"")).unwrap_or_else(|| panic!("{system}: {w} fehlt\n{l}"))).collect();
        assert!(stellen.windows(2).all(|w| w[0] < w[1]), "{system}: {l}");
        assert!(!l.contains('@') && !l.contains("#INCLUDE"), "{system}: Label oder Include übrig\n{l}");
        // auf der Diskette steht genau dieses eine Programm, die Teile nicht
        let i = abbild(&root, &format!("build/t.{format}"));
        assert_eq!(i.entries.len(), 1, "{system}: {:?}", namen(&i));
        assert!(namen(&i)[0].starts_with("MAIN"), "{system}: {:?}", namen(&i));
        assert!(!i.entries[0].data.as_ref().unwrap().is_empty(), "{system}");
        std::fs::remove_dir_all(&root).ok();
    }
}

#[test]
fn aenderung_in_einem_include_kommt_ins_programm_und_fehler_nennen_die_datei() {
    let root = tmp("include-aenderung");
    include_quellen(&root);
    let (data, pf) = (data(), projekt("c64", "d64", &["main.bas"]));
    let c = Ctx { root: &root, data: &data };
    assert_eq!(build_project(&c, &pf, None)["ok"], true);
    let auf_diskette = || abbild(&root, "build/t.d64").entries[0].data.as_ref().unwrap().clone();
    let vorher = auf_diskette();
    schreibe(&root, "lib/ende.bas", "@ende:\nPRINT \"NEUER SCHLUSS\"\nRETURN\n");
    // F7 mit dem Hauptprogramm: nur es und seine Diskette
    let r = build_einzeln(&c, Some(&pf), "main.bas", true).unwrap();
    assert_eq!(r["ok"], true, "{r}");
    assert!(listing(&root, "main").contains("NEUER SCHLUSS"));
    assert_ne!(auf_diskette(), vorher);
    // Sprung in ein Label, das es in keinem Teil gibt: Fehler, die Diskette bleibt stehen
    let stand = std::fs::read(root.join("build/t.d64")).unwrap();
    schreibe(&root, "lib/ende.bas", "@ende:\nGOTO @fehlt\n");
    let r = build_project(&c, &pf, None);
    assert_eq!(r["ok"], false, "{r}");
    assert!(r.to_string().contains("ende.bas"), "Meldung nennt die Datei nicht: {r}");
    assert_eq!(std::fs::read(root.join("build/t.d64")).unwrap(), stand);
    std::fs::remove_dir_all(&root).ok();
}

/// Drei eigenständige Programme mit unverwechselbarem Inhalt
fn einzel_quellen(root: &Path) {
    for (datei, wort) in [("menue.bas", "MENUE"), ("spiel.bas", "SPIEL"), ("hilfe.bas", "HILFE")] { schreibe(root, datei, &format!("PRINT \"{wort}\"\nEND\n")); }
}
const EINZELNE: [&str; 3] = ["menue.bas", "spiel.bas", "hilfe.bas"];
const STAEMME: [&str; 3] = ["menue", "spiel", "hilfe"];

#[test]
fn mehrere_basic_programme_werden_einzeln_gebaut_und_auf_die_diskette_uebertragen() {
    for (system, format) in SYSTEME {
        let root = tmp(&format!("einzeln-{system}"));
        einzel_quellen(&root);
        let (data, pf) = (data(), projekt(system, format, &EINZELNE));
        let r = build_project(&Ctx { root: &root, data: &data }, &pf, None);
        assert_eq!(r["ok"], true, "{system}: {r}");
        let i = abbild(&root, &format!("build/t.{format}"));
        assert_eq!(i.entries.len(), 3, "{system}: {:?}", namen(&i));
        // jede Datei auf der Diskette ist Byte für Byte das zugehörige Programm aus dem Build
        let gebaut = |stamm: &str| -> Vec<u8> {
            let ext = if system == "atari8" { ["bas", "xex", "prg"] } else { ["prg", "xex", "bas"] };
            let p = ext.iter().map(|x| root.join(format!("build/{stamm}.{x}"))).find(|p| p.is_file()).unwrap_or_else(|| panic!("{system}: {stamm} nicht gebaut"));
            std::fs::read(p).unwrap()
        };
        for (n, stamm) in STAEMME.iter().enumerate() {
            let e = &i.entries[n];
            assert!(e.name.to_ascii_uppercase().starts_with(&stamm.to_ascii_uppercase()), "{system}: {:?}", namen(&i));
            assert_eq!(e.data.as_ref().unwrap(), &gebaut(stamm), "{system}: {stamm}");
            for andere in STAEMME.iter().filter(|a| *a != stamm) { assert!(!listing(&root, stamm).contains(&format!("\"{}\"", andere.to_ascii_uppercase())), "{system}: {stamm} enthält {andere}"); }
        }
        std::fs::remove_dir_all(&root).ok();
    }
}

#[test]
fn einzelbau_aktualisiert_nur_die_diskette_des_programms() {
    let root = tmp("verteilt");
    einzel_quellen(&root);
    let (data, mut pf) = (data(), projekt("c64", "d64", &EINZELNE));
    pf.disk.as_mut().unwrap().files = vec!["menue.bas".into(), "spiel.bas".into()];
    pf.disks = vec![DiskSpec { format: "d64".into(), file: "build/zwei.d64".into(), files: vec!["hilfe.bas".into()], ..Default::default() }];
    let c = Ctx { root: &root, data: &data };
    assert_eq!(build_project(&c, &pf, None)["ok"], true);
    assert_eq!(namen(&abbild(&root, "build/t.d64")), ["MENUE", "SPIEL"]);
    assert_eq!(namen(&abbild(&root, "build/zwei.d64")), ["HILFE"]);
    let (erste, zweite) = (std::fs::read(root.join("build/t.d64")).unwrap(), std::fs::read(root.join("build/zwei.d64")).unwrap());
    schreibe(&root, "hilfe.bas", "PRINT \"HILFE NEU\"\nEND\n");
    let r = build_einzeln(&c, Some(&pf), "hilfe.bas", false).unwrap();
    assert_eq!(r["ok"], true, "{r}");
    assert_eq!(std::fs::read(root.join("build/t.d64")).unwrap(), erste, "erste Diskette unberührt");
    assert_ne!(std::fs::read(root.join("build/zwei.d64")).unwrap(), zweite);
    // das geänderte Programm der ersten Diskette: sie enthält danach beide Programme, eines neu
    schreibe(&root, "spiel.bas", "PRINT \"SPIEL NEU\"\nEND\n");
    assert_eq!(build_einzeln(&c, Some(&pf), "spiel.bas", false).unwrap()["ok"], true);
    let i = abbild(&root, "build/t.d64");
    assert_eq!(namen(&i), ["MENUE", "SPIEL"]);
    assert_eq!(i.entries[1].data.as_ref().unwrap(), &std::fs::read(root.join("build/spiel.prg")).unwrap());
    std::fs::remove_dir_all(&root).ok();
}
