// SPDX-License-Identifier: GPL-3.0-or-later
//! F5 bei Disketten-Projekten: welche Diskette, welches Programm, welcher Rückfall
use std::path::{Path, PathBuf};
use vc_ide::build::Ctx;
use vc_ide::launch::{startdiskette, vice_von_diskette, Herkunft};
use vc_ide::projfile::{build_project, DiskEntry, DiskSpec, ProjectFile};

fn data() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data") }

fn projekt(name: &str, format: &str) -> (PathBuf, ProjectFile) {
    let root = std::env::temp_dir().join(format!("vc_startdisk_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    for f in ["a.asm", "mein_spiel.asm", "c.asm"] { std::fs::write(root.join(f), ".target \"c64\"\n.basicstub start\nstart:\n    rts\n").unwrap(); }
    let pf: ProjectFile = serde_json::from_value(serde_json::json!({ "format": 1, "project": { "name": "t" }, "targets": [{ "id": "c64", "system": "c64" }], "sources": [{ "files": ["a.asm", "mein_spiel.asm", "c.asm"], "targets": ["c64"] }], "main": "a.asm" })).unwrap();
    let mut pf = pf;
    pf.disk = Some(DiskSpec { format: format.into(), file: format!("build/x.{format}"), files: vec!["a.asm".into(), "mein_spiel.asm".into()], ..Default::default() });
    (root, pf)
}

fn bauen(root: &Path, pf: &ProjectFile) {
    pf.save(&root.join("t.vcprj")).unwrap();
    let data = data();
    let r = build_project(&Ctx { root, data: &data }, pf, None);
    assert_eq!(r["ok"], true, "{r}");
}

fn args(root: &Path, rel: &str, prg: &str) -> (Vec<String>, Option<String>) {
    let p = root.join("build").join(prg);
    let h = Herkunft { rel, disk_neu: true };
    let d = startdiskette(&p, h).unwrap().unwrap();
    vice_von_diskette(&d, "c64", &p, h).unwrap()
}

/// Pfad, wie ihn der Emulator bekommt: ohne das Windows-Präfix `\\?\` aus `canonicalize`
fn pfad(root: &std::path::Path, rel: &str) -> String { root.join(rel).to_string_lossy().trim_start_matches(r"\\?\").to_string() }

#[test]
fn erstes_weiteres_und_fehlendes_programm() {
    let (root, pf) = projekt("vice", "d64");
    bauen(&root, &pf);
    let img = pfad(&root, "build/x.d64");
    assert_eq!(args(&root, "a.asm", "a.prg"), (vec!["-autostart".to_string(), img.clone()], None));
    // nicht an erster Stelle: beim Namen genannt, der Unterstrich als Platzhalter
    assert_eq!(args(&root, "mein_spiel.asm", "mein_spiel.prg"), (vec!["-autostart".to_string(), format!("{img}:mein?spiel")], None));
    // nicht auf der Diskette: Programm in den Speicher, Diskette in Laufwerk 8, Hinweis
    let (a, hinweis) = args(&root, "c.asm", "c.prg");
    assert_eq!(a, ["-8", &img, "-autostartprgmode", "1", "-autostart", &pfad(&root, "build/c.prg")]);
    assert!(hinweis.unwrap().contains("c.asm"));
    std::fs::remove_dir_all(root).ok();
}

#[test]
fn eintraege_namen_und_dateitypen() {
    let (root, mut pf) = projekt("liste", "d81");
    std::fs::write(root.join("daten.bin"), b"123").unwrap();
    let d = pf.disk.as_mut().unwrap();
    d.entries = vec![DiskEntry { file: "daten.bin".into(), ..Default::default() }, DiskEntry { source: "a.asm".into(), name: "START".into(), ..Default::default() }, DiskEntry { source: "mein_spiel.asm".into(), ftype: "seq".into(), ..Default::default() }];
    bauen(&root, &pf);
    let img = pfad(&root, "build/x.d81");
    assert_eq!(args(&root, "a.asm", "a.prg").0, ["-drive8type", "1581", "-autostart", &format!("{img}:start")]);
    assert!(args(&root, "mein_spiel.asm", "mein_spiel.prg").1.is_some(), "eine SEQ-Datei lässt sich nicht starten");
    std::fs::remove_dir_all(root).ok();
}

#[test]
fn ohne_diskette_altes_abbild_und_module() {
    let (root, mut pf) = projekt("ohne", "d64");
    bauen(&root, &pf);
    let prg = root.join("build/a.prg");
    assert!(startdiskette(&prg, Herkunft { rel: "a.asm", disk_neu: false }).err().unwrap().contains("build/x.d64"), "altes Abbild wird nicht genommen");
    assert!(startdiskette(&root.join("build/a.crt"), Herkunft { rel: "a.asm", disk_neu: true }).unwrap().is_none());
    pf.disk = None;
    pf.save(&root.join("t.vcprj")).unwrap();
    assert!(startdiskette(&prg, Herkunft { rel: "a.asm", disk_neu: true }).unwrap().is_none());
    std::fs::remove_dir_all(root).ok();
}
