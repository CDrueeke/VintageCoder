// SPDX-License-Identifier: GPL-3.0-or-later
use std::path::PathBuf;
use vc_ide::build::Ctx;
use vc_ide::projfile::*;

/// Ordner mit den (nicht im Repository liegenden) `.sbas`-Beispielen: Umgebungsvariable `VC_SBAS_EXAMPLES`; ohne sie überspringen sich die Tests
fn sbas_dir() -> PathBuf { std::env::var("VC_SBAS_EXAMPLES").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("/nicht-gesetzt")) }

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vc_projfile_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d
}
fn data() -> PathBuf { vc_ide::find_data_dir(&PathBuf::from(env!("CARGO_MANIFEST_DIR"))).unwrap() }
const PRG: &str = ".target c64\n.org $c000\nstart: lda #1\n sta $d020\n rts\n";

#[test]
fn roundtrip_keeps_unknown_fields() {
    let t = r#"{"format":1,"project":{"name":"X","autor":"ich"},"targets":[{"id":"c64","system":"c64","extra":5}],"sources":[],"main":"a.asm","zusatz":{"a":1}}"#;
    let pf: ProjectFile = serde_json::from_str(t).unwrap();
    let back: serde_json::Value = serde_json::to_value(&pf).unwrap();
    assert_eq!(back["zusatz"]["a"], 1); assert_eq!(back["project"]["autor"], "ich"); assert_eq!(back["targets"][0]["extra"], 5);
}

#[test]
fn main_defaults_to_first_source_and_validate_reports_problems() {
    let root = tmp("val");
    std::fs::write(root.join("a.asm"), PRG).unwrap();
    let mut pf = ProjectFile { targets: vec![TargetDef { id: "c64".into(), ..Default::default() }], sources: vec![Source { targets: vec!["c64".into()], kind: "asm".into(), files: vec!["a.asm".into(), "fehlt.asm".into()] , ..Default::default() }], ..Default::default() };
    assert_eq!(pf.main_file().as_deref(), Some("a.asm"));
    assert!(pf.validate(&root).iter().any(|p| p.contains("fehlt.asm")));
    pf.main = Some("x.asm".into()); pf.sources[0].targets = vec!["atari8".into()]; pf.disk = Some(DiskSpec { format: "zip".into(), ..Default::default() });
    let v = pf.validate(&root).join("\n");
    assert!(v.contains("main:") && v.contains("atari8") && v.contains("Format"), "{v}");
}

#[test]
fn builds_all_sources_continues_after_error_and_makes_disk() {
    let root = tmp("all");
    std::fs::write(root.join("a.asm"), PRG).unwrap(); std::fs::write(root.join("b.asm"), PRG).unwrap(); std::fs::write(root.join("kaputt.asm"), ".target c64\n lda #\n").unwrap();
    let mut pf = ProjectFile { targets: vec![TargetDef { id: "c64".into(), ..Default::default() }], main: Some("b.asm".into()),
        sources: vec![Source { targets: vec!["c64".into()], kind: "asm".into(), files: vec!["a.asm".into(), "kaputt.asm".into(), "b.asm".into()] , ..Default::default() }],
        disk: Some(DiskSpec { format: "d64".into(), name: "TEST".into(), ..Default::default() }), ..Default::default() };
    let data = data(); let c = Ctx { root: &root, data: &data };
    let r = build_project(&c, &pf, None);
    assert_eq!(r["ok"], false);
    let res = r["results"].as_array().unwrap();
    assert_eq!(res.len(), 3, "ein Fehler hält die übrigen Quellen nicht auf");
    assert_eq!(res[2]["ok"], true); assert_eq!(r["main_artifact"], "build/b.prg");
    assert!(r.get("disk").is_none(), "bei Fehlern keine Diskette");
    pf.sources[0].files.remove(1);
    let r = build_project(&c, &pf, None);
    assert_eq!(r["ok"], true, "{r}");
    assert_eq!(r["disk"]["programs"], serde_json::json!(["A", "B"]));
    assert!(root.join("build/all.d64").is_file() || root.join(r["disk"]["file"].as_str().unwrap()).is_file());
    // nur das Startprogramm
    let only = build_project(&c, &pf, pf.main_file().as_deref());
    assert_eq!(only["results"].as_array().unwrap().len(), 1); assert_eq!(only["main_artifact"], "build/b.prg");
    let atr = make_disk(&root, &self::data(), &pf, &DiskSpec { format: "atr".into(), files: vec!["a.asm".into()], file: "build/t.atr".into(), ..Default::default() }, &[("a.asm".into(), "build/a.prg".into())]).unwrap();
    assert_eq!(atr["programs"], serde_json::json!(["A.PRG"]));
}

#[test]
#[ignore = ".sbas ist vorerst abgeschaltet"]
fn full_demo_example_builds_to_disk_with_menu_first() {
    // Beispielprojekt: BASIC-Menü (Startprogramm) + Assembler-Player, gebündelt auf eine Diskette; MENU muss zuerst stehen (Autostart)
    let src = sbas_dir().join("examples/c64/full_demo");
    let root = tmp("komplett");
    fn copy(a: &std::path::Path, b: &std::path::Path) { std::fs::create_dir_all(b).unwrap(); for e in std::fs::read_dir(a).unwrap().flatten() { let (p, q) = (e.path(), b.join(e.file_name())); if e.file_name() == "build" { continue; } if p.is_dir() { copy(&p, &q) } else { std::fs::copy(&p, &q).unwrap(); } } }
    copy(&src, &root);
    let pf = ProjectFile::load(&find(&root).unwrap()).unwrap();
    assert!(pf.validate(&root).is_empty(), "{:?}", pf.validate(&root));
    assert_eq!(pf.main_file().as_deref(), Some("menu.sbas"));
    assert!(pf.run_disk(&root).unwrap().ends_with("build/full_demo.d64"), "F5 startet von der Diskette");
    let data = data();
    let r = build_project(&Ctx { root: &root, data: &data }, &pf, None);
    assert_eq!(r["ok"], true, "{r}");
    assert_eq!(r["disk"]["programs"], serde_json::json!(["MENU", "PLAYER"]));
    let prg = std::fs::read(root.join("build/player.prg")).unwrap();
    assert_eq!(&prg[..2], &[0x00, 0x20], "Player lädt nach $2000");
    assert_eq!(prg[2], 0x4c, "erstes Byte ist JMP – daran erkennt menu.sbas, dass der Player geladen ist");
    assert!(prg.len() < 0x1000, "Player muss unter $3000 bleiben");
}

#[test]
fn run_disk_only_when_main_is_first_program_on_a_cbm_disk() {
    let mut pf = ProjectFile { targets: vec![TargetDef { id: "c64".into(), ..Default::default() }],
        sources: vec![Source { targets: vec!["c64".into()], kind: "asm".into(), files: vec!["a.asm".into(), "b.asm".into()] , ..Default::default() }],
        disk: Some(DiskSpec { format: "d64".into(), ..Default::default() }), main: Some("a.asm".into()), ..Default::default() };
    let root = PathBuf::from("/x/proj");
    assert_eq!(pf.run_disk(&root), Some(PathBuf::from("/x/proj/build/proj.d64")));
    pf.main = Some("b.asm".into());
    assert_eq!(pf.run_disk(&root), None, "Autostart lädt den ersten Eintrag – dann das einzelne Programm starten");
    pf.main = Some("a.asm".into()); pf.disk.as_mut().unwrap().format = "atr".into();
    assert_eq!(pf.run_disk(&root), None);
}

#[test]
fn native_bas_sources_build_in_a_project_and_dialect_is_per_group() {
    let root = tmp("nativ");
    std::fs::write(root.join("a.bas"), "print \"hi\"\n@l:\na=a+1\ngoto @l\n").unwrap();
    std::fs::write(root.join("b.bas"), "10 print \"nummeriert\"\n20 goto 10\n").unwrap();
    let pf = ProjectFile { targets: vec![TargetDef { id: "c64".into(), ..Default::default() }], main: Some("a.bas".into()),
        sources: vec![Source { targets: vec!["c64".into()], kind: "basic".into(), files: vec!["a.bas".into()], dialect: "cbm_v2".into(), ..Default::default() }, Source { targets: vec!["c64".into()], kind: "basic".into(), files: vec!["b.bas".into()], ..Default::default() }], ..Default::default() };
    assert_eq!(pf.dialect_of("a.bas").as_deref(), Some("cbm_v2"));
    assert_eq!(pf.dialect_of("b.bas"), None);
    let data = data();
    let r = build_project(&Ctx { root: &root, data: &data }, &pf, None);
    assert_eq!(r["ok"], true, "{r}");
    assert_eq!(r["results"][0]["labels"], serde_json::json!([{ "name": "l", "line": 20 }]));
    let prg = std::fs::read(root.join("build/a.prg")).unwrap();
    assert_eq!(&prg[..2], &[0x01, 0x08]);
    // Fehler im Label: Zeile der Quelle wird gemeldet
    std::fs::write(root.join("a.bas"), "print 1\ngoto @weg\n").unwrap();
    let r = build_project(&Ctx { root: &root, data: &data }, &pf, None);
    assert_eq!(r["ok"], false);
    assert_eq!(r["results"][0]["diagnostics"][0]["line"], 2);
}

#[test]
fn turbo_basic_xl_dialect_builds_from_a_project() {
    let root = tmp("turbo");
    std::fs::write(root.join("t.bas"), "proc p\nendproc\nexec p\nwhile a<3\na=a+1\nwend\n").unwrap();
    let pf = ProjectFile { targets: vec![TargetDef { id: "atari8".into(), ..Default::default() }], main: Some("t.bas".into()),
        sources: vec![Source { targets: vec!["atari8".into()], kind: "basic".into(), files: vec!["t.bas".into()], dialect: "turbo_basic_xl".into(), ..Default::default() }], ..Default::default() };
    let data = data();
    let r = build_project(&Ctx { root: &root, data: &data }, &pf, None);
    assert_eq!(r["ok"], true, "{r}");
    assert_eq!(r["results"][0]["dialect"], "turbo_basic_xl");
    let bas = std::fs::read(root.join("build/t.bas")).unwrap();
    assert!(bas.windows(2).any(|w| w == [0x4F, 0x80]), "PROC-Token ($4F) mit Label fehlt");
    // Ohne den Turbo-Dialekt ist PROC unbekannt
    let mut plain = pf.clone(); plain.sources[0].dialect = String::new();
    let r = build_project(&Ctx { root: &root, data: &data }, &plain, None);
    assert_eq!(r["ok"], false);
}

#[test]
fn diskettenliste_schreibt_reihenfolge_namen_und_typen() {
    use vc_ide::projfile::DiskEntry;
    let root = std::env::temp_dir().join(format!("vc_diskliste_{}", std::process::id())); let _ = std::fs::remove_dir_all(&root); std::fs::create_dir_all(root.join("build")).unwrap();
    std::fs::write(root.join("build/a.prg"), [0x01, 0x08, 0, 0]).unwrap(); std::fs::write(root.join("level1.bin"), b"DATEN").unwrap(); std::fs::write(root.join("anleitung.txt"), b"TEXT").unwrap();
    let pf = ProjectFile::default();
    let arts = [("a.asm".to_string(), "build/a.prg".to_string())];
    let e = |source: &str, file: &str, name: &str, ftype: &str| DiskEntry { source: source.into(), file: file.into(), name: name.into(), ftype: ftype.into(), ..Default::default() };
    let mut spec = DiskSpec { format: "d64".into(), file: "build/t.d64".into(), entries: vec![e("", "anleitung.txt", "", ""), e("a.asm", "", "spiel", ""), e("", "level1.bin", "LEVEL", "usr")], ..Default::default() };
    for format in ["d64", "d71", "d81"] {
        spec.format = format.into(); spec.file = format!("build/t.{format}");
        let r = make_disk(&root, &self::data(), &pf, &spec, &arts).unwrap();
        assert_eq!(r["programs"], serde_json::json!(["ANLEITUNG", "SPIEL", "LEVEL"]));
        let d = vc_disk::AnyDisk::from_file_bytes(&spec.file, &std::fs::read(root.join(&spec.file)).unwrap()).unwrap();
        let namen: Vec<String> = d.files().iter().map(|f| format!("{}:{}", String::from_utf8_lossy(&f.name), f.kind)).collect();
        assert_eq!(namen, ["ANLEITUNG:SEQ", "SPIEL:PRG", "LEVEL:USR"], "{format}");
    }
    spec.format = "atr".into(); spec.file = "build/t.atr".into();
    assert_eq!(make_disk(&root, &self::data(), &pf, &spec, &arts).unwrap()["programs"], serde_json::json!(["ANLEITUN.TXT", "SPIEL", "LEVEL"]));
    // doppelte Namen und fehlende Dateien: Fehler, das vorhandene Abbild bleibt
    let vorher = std::fs::read(root.join("build/t.atr")).unwrap();
    spec.entries.push(e("", "level1.bin", "LEVEL", "")); assert!(make_disk(&root, &self::data(), &pf, &spec, &arts).is_err());
    spec.entries = vec![e("", "fehlt.bin", "", "")]; assert!(make_disk(&root, &self::data(), &pf, &spec, &arts).is_err());
    spec.entries = vec![e("fehlt.asm", "", "", "")]; assert!(make_disk(&root, &self::data(), &pf, &spec, &arts).is_err());
    assert_eq!(std::fs::read(root.join("build/t.atr")).unwrap(), vorher);
    // Autostart mit Diskette nur, wenn der erste Eintrag das Startprogramm ist
    let mut pf = ProjectFile { targets: vec![vc_ide::projfile::TargetDef { id: "c64".into(), ..Default::default() }], sources: vec![vc_ide::projfile::Source { kind: "asm".into(), files: vec!["a.asm".into()], ..Default::default() }], ..Default::default() };
    pf.disk = Some(DiskSpec { format: "d64".into(), entries: vec![e("a.asm", "", "", ""), e("", "level1.bin", "", "")], ..Default::default() });
    assert!(pf.run_disk(&root).is_some());
    pf.disk.as_mut().unwrap().entries.reverse(); assert!(pf.run_disk(&root).is_none());
    std::fs::remove_dir_all(root).ok();
}

fn zwei_disketten(name: &str) -> (PathBuf, ProjectFile) {
    let root = tmp(name);
    std::fs::write(root.join("a.asm"), PRG).unwrap(); std::fs::write(root.join("b.asm"), PRG).unwrap(); std::fs::write(root.join("level.bin"), b"DATEN").unwrap();
    let pf = ProjectFile { project: Meta { name: "Zwei".into(), ..Default::default() }, targets: vec![TargetDef { id: "c64".into(), ..Default::default() }],
        sources: vec![Source { targets: vec!["c64".into()], kind: "asm".into(), files: vec!["a.asm".into(), "b.asm".into()], ..Default::default() }],
        disk: Some(DiskSpec { format: "d64".into(), files: vec!["a.asm".into()], ..Default::default() }),
        disks: vec![DiskSpec { format: "d64".into(), entries: vec![DiskEntry { source: "b.asm".into(), ..Default::default() }, DiskEntry { file: "level.bin".into(), ..Default::default() }], ..Default::default() }], ..Default::default() };
    (root, pf)
}

#[test]
fn projekt_mit_einer_diskette_bleibt_unveraendert() {
    let t = r#"{"format":1,"project":{"name":"X"},"targets":[{"id":"c64"}],"sources":[],"disk":{"format":"d64","file":"build/x.d64"}}"#;
    let pf: ProjectFile = serde_json::from_str(t).unwrap();
    assert!(pf.disks.is_empty());
    let back = serde_json::to_value(&pf).unwrap();
    assert!(back.get("disks").is_none(), "leere Liste wird nicht geschrieben");
    assert_eq!(back, serde_json::from_str::<serde_json::Value>(t).unwrap());
}

#[test]
fn zwei_disketten_werden_gebaut_und_gespeichert() {
    let (root, pf) = zwei_disketten("zwei");
    let datei = root.join("p.vcprj"); pf.save(&datei).unwrap();
    assert_eq!(ProjectFile::load(&datei).unwrap(), pf, "Speichern verliert nichts");
    assert!(pf.validate(&root).is_empty(), "{:?}", pf.validate(&root));
    let data = data(); let c = Ctx { root: &root, data: &data };
    let r = build_project(&c, &pf, None);
    assert_eq!(r["ok"], true, "{r}");
    let name = root.file_name().unwrap().to_string_lossy().into_owned();
    assert_eq!(r["disk"]["file"], format!("build/{name}.d64")); assert_eq!(r["disk"]["programs"], serde_json::json!(["A"]));
    assert_eq!(r["disks"][0]["file"], format!("build/{name}-2.d64")); assert_eq!(r["disks"][0]["programs"], serde_json::json!(["B", "LEVEL"]));
    assert!(root.join(format!("build/{name}-2.d64")).is_file());
    assert!(pf.run_disk(&root).unwrap().ends_with(format!("build/{name}.d64")), "Startdiskette ist die erste");
    let gui = build_gui(&c, Some(&pf), "a.asm").unwrap();
    assert_eq!(gui["disks"][0]["programs"], serde_json::json!(["B", "LEVEL"]));
    std::fs::remove_dir_all(root).ok();
}

#[test]
fn einzelbau_baut_nur_was_die_diskette_braucht() {
    let (root, mut pf) = zwei_disketten("einzeln");
    // c.asm steht auf keiner Diskette und ist fehlerhaft: es darf den Einzel-Build der anderen nicht stören
    std::fs::write(root.join("c.asm"), ".target c64\n kaputt\n").unwrap(); std::fs::write(root.join("d.asm"), PRG).unwrap();
    pf.sources[0].files.extend(["c.asm".to_string(), "d.asm".to_string()]);
    let data = data(); let c = Ctx { root: &root, data: &data };
    let name = root.file_name().unwrap().to_string_lossy().into_owned();
    let (erste, zweite) = (root.join(format!("build/{name}.d64")), root.join(format!("build/{name}-2.d64")));
    // ohne Diskette: nur das Programm
    let r = build_einzeln(&c, Some(&pf), "d.asm", false).unwrap();
    assert_eq!(r["ok"], true, "{r}"); assert!(r["disk"].is_null() && r["disks"].is_null() && r["disk_skipped"].is_null(), "{r}");
    assert!(!erste.exists() && !zweite.exists() && !root.join("build/a.prg").exists());
    // auf der zweiten Diskette: nur sie, und `disk` bleibt der ersten vorbehalten
    let r = build_einzeln(&c, Some(&pf), "b.asm", false).unwrap();
    assert!(r["disk"].is_null(), "{r}"); assert_eq!(r["disks"][0]["programs"], serde_json::json!(["B", "LEVEL"]), "{r}");
    assert!(!erste.exists() && zweite.exists());
    // auf der ersten: nur die erste
    std::fs::remove_file(&zweite).unwrap();
    let r = build_einzeln(&c, Some(&pf), "a.asm", true).unwrap();
    assert_eq!(r["disk"]["programs"], serde_json::json!(["A"]), "{r}"); assert!(r["disks"].is_null() && !zweite.exists());
    // beim Start eingelegte Laufwerke werden mitgebaut
    pf.disks[0].drive = 9;
    let r = build_einzeln(&c, Some(&pf), "a.asm", true).unwrap();
    assert!(r["disk"]["programs"].is_array() && zweite.exists(), "{r}");
    // Diskette ohne eigene Liste enthält alle Programme: der Fehler in c.asm verhindert sie
    pf.disk.as_mut().unwrap().files.clear(); pf.disks.clear();
    let r = build_einzeln(&c, Some(&pf), "d.asm", false).unwrap();
    assert_eq!(r["ok"], true, "{r}"); assert!(r["disk"].is_null() && r["disk_skipped"].is_string(), "{r}");
    std::fs::remove_dir_all(root).ok();
}

#[test]
fn doppelte_ausgabedatei_und_fehlende_datei_lassen_jedes_abbild_stehen() {
    let (root, mut pf) = zwei_disketten("doppelt");
    let data = data(); let c = Ctx { root: &root, data: &data };
    pf.disk.as_mut().unwrap().file = "build/x.d64".into();
    std::fs::create_dir_all(root.join("build")).unwrap(); std::fs::write(root.join("build/x.d64"), b"alt").unwrap();
    for zweite in ["build/x.d64", "Build/X.D64", "./build//x.d64", "build\\x.d64"] {
        pf.disks[0].file = zweite.into();
        assert!(pf.validate_getrennt(&root).0.iter().any(|m| m.contains(zweite)), "{zweite}");
        let r = build_project(&c, &pf, None);
        assert_eq!(r["ok"], false, "{zweite}"); assert!(r["disk_error"].as_str().unwrap().contains(zweite), "{r}");
        assert_eq!(std::fs::read(root.join("build/x.d64")).unwrap(), b"alt", "{zweite}: nichts geschrieben");
    }
    // Datei der zweiten Diskette fehlt: auch die erste wird nicht geschrieben
    pf.disks[0].file = "build/y.d64".into(); std::fs::remove_file(root.join("level.bin")).unwrap();
    let r = build_project(&c, &pf, None);
    assert!(r["disk_error"].as_str().unwrap().contains("build/y.d64"), "{r}");
    assert_eq!(std::fs::read(root.join("build/x.d64")).unwrap(), b"alt"); assert!(!root.join("build/y.d64").exists());
    // eine Quelle als Ausgabedatei wird nie überschrieben
    std::fs::write(root.join("level.bin"), b"DATEN").unwrap();
    for eingabe in ["a.asm", "LEVEL.bin"] {
        pf.disks[0].file = eingabe.into();
        assert!(build_project(&c, &pf, None)["disk_error"].is_string(), "{eingabe}");
    }
    assert_eq!(std::fs::read_to_string(root.join("a.asm")).unwrap(), PRG);
    std::fs::remove_dir_all(root).ok();
}

#[test]
fn umbenennen_wirkt_auf_alle_disketten() {
    let (_root, mut pf) = zwei_disketten("umbenennen");
    pf.disk.as_mut().unwrap().entries = vec![DiskEntry { file: "level.bin".into(), ..Default::default() }];
    pf.rename_path("level.bin", "daten/l1.bin");
    assert!(pf.all_disks().all(|d| d.verweist_auf("daten/l1.bin") && !d.verweist_auf("level.bin")));
    pf.rename_path("b.asm", "c.asm");
    assert_eq!(pf.disks[0].entries[0].source, "c.asm");
}

#[test]
fn entfernen_der_ersten_laesst_die_naechste_nachruecken() {
    let (root, mut pf) = zwei_disketten("weg");
    let name = root.file_name().unwrap().to_string_lossy().into_owned();
    let zweite = pf.disks[0].clone();
    assert!(pf.disk_remove(&root, 0));
    assert_eq!(pf.disk.as_ref(), Some(&zweite)); assert!(pf.disks.is_empty());
    assert_eq!(disk_file(&root, pf.disk.as_ref().unwrap()), format!("build/{name}.d64"));
    assert!(!pf.disk_remove(&root, 1));
    assert!(pf.disk_remove(&root, 0)); assert!(pf.disk.is_none());
    // trifft die Vorgabe eine eingetragene Datei, bekommt die neue Diskette die nächste freie Nummer
    pf.disk_add(&root, DiskSpec { format: "d64".into(), file: format!("build/{}-2.d64", name.to_uppercase()), ..Default::default() });
    pf.disk_add(&root, DiskSpec { format: "d64".into(), ..Default::default() });
    assert_eq!(pf.disks[0].file, format!("build/{name}-3.d64"));
    assert!(pf.disk_konflikte(&root).is_empty());
    std::fs::remove_dir_all(root).ok();
}

#[test]
fn startargumente_fuer_weitere_laufwerke() {
    use std::path::Path;
    use vc_ide::launch::laufwerke;
    let (root, mut pf) = zwei_disketten("laufwerke");
    let data = data(); assert_eq!(build_project(&Ctx { root: &root, data: &data }, &pf, None)["ok"], true);
    let name = root.file_name().unwrap().to_string_lossy().into_owned();
    let abbild = |f: String| root.join(f).to_string_lossy().into_owned();
    let (erste, zweite) = (abbild(format!("build/{name}.d64")), abbild(format!("build/{name}-2.d64")));
    let prg = Path::new("build/a.prg");
    assert_eq!(laufwerke(&root, &pf, "c64", "vice", prg), Default::default(), "ohne Laufwerk bleibt der Start unverändert");
    pf.disks[0].drive = 9;
    let l = laufwerke(&root, &pf, "c64", "vice", prg);
    assert_eq!(l.vor, ["-drive8type", "1541", "-8", &erste, "-drive9type", "1541", "-9", &zweite, "-autostartprgmode", "1"]);
    assert!(l.nach.is_empty() && l.hinweise.is_empty(), "{l:?}");
    for (target, emu) in [("c64", "Altirra"), ("mega65", "MEGA65"), ("pet", "vice")] {
        let l = laufwerke(&root, &pf, target, emu, prg);
        assert!(l.vor.is_empty() && l.nach.is_empty() && l.hinweise.len() == 1, "{target} {emu}: {l:?}");
    }
    // Xemu: nur Laufwerk 9 (die Startdiskette legt es nicht ein)
    let l = laufwerke(&root, &pf, "mega65", "Xemu", prg);
    assert_eq!(l.vor, ["-9", &zweite]);
    assert!(l.hinweise.is_empty() && l.nach.is_empty(), "{l:?}");
    pf.disks[0].drive = 10;
    let l = laufwerke(&root, &pf, "mega65", "Xemu", prg);
    assert!(l.vor.is_empty() && l.hinweise.len() == 1 && l.hinweise[0].contains("10"), "{l:?}");
    pf.disks[0].drive = 9;
    // Formate bestimmen den Laufwerkstyp; ein fehlendes Abbild wird gemeldet
    pf.disks.push(DiskSpec { format: "d81".into(), drive: 11, ..Default::default() });
    let l = laufwerke(&root, &pf, "c64", "vice", prg);
    assert!(l.hinweise.len() == 1 && l.hinweise[0].contains("-3.d81"), "{:?}", l.hinweise);
    std::fs::write(root.join(format!("build/{name}-3.d81")), b"x").unwrap();
    let l = laufwerke(&root, &pf, "c64", "vice", prg);
    assert!(l.vor.windows(2).any(|w| w == ["-drive11type", "1581"]) && l.vor.contains(&"-11".to_string()), "{:?}", l.vor);
    // Atari: Abbilder in Laufwerksreihenfolge, keine Lücke
    for d in pf.all_disks_mut() { d.format = "atr".into(); }
    for f in [format!("build/{name}.atr"), format!("build/{name}-2.atr"), format!("build/{name}-3.atr")] { std::fs::write(root.join(f), b"x").unwrap(); }
    let xex = Path::new("build/a.xex");
    let l = laufwerke(&root, &pf, "atari8", "atari800", xex);
    assert_eq!(l.nach, [abbild(format!("build/{name}.atr")), abbild(format!("build/{name}-2.atr"))]);
    assert!(l.vor.is_empty() && l.hinweise.len() == 1 && l.hinweise[0].contains("D4:") && l.hinweise[0].contains("D3:"), "{l:?}");
    pf.disks[1].drive = 10;
    assert_eq!(laufwerke(&root, &pf, "atari8", "atari800", xex).nach.len(), 3);
    std::fs::remove_dir_all(root).ok();
}

#[test]
fn editor_daten_kommen_als_binaerdatei_auf_die_diskette() {
    let root = std::env::temp_dir().join(format!("vc_diskdaten_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root); std::fs::create_dir_all(root.join("graphics")).unwrap(); std::fs::create_dir_all(root.join("build")).unwrap();
    let beispiel = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/c64/jumprun/graphics");
    for f in ["chars.vcchar", "title.vcscreen"] { std::fs::copy(beispiel.join(f), root.join("graphics").join(f)).unwrap(); }
    let pf = ProjectFile::default();
    let e = |file: &str, part: &str, address: &str, name: &str| DiskEntry { file: file.into(), part: part.into(), address: address.into(), name: name.into(), ..Default::default() };
    // je Teil eine Datei mit eigener Ladeadresse; ohne Adresse kommt die Datei unverändert mit
    let mut spec = DiskSpec { format: "d64".into(), file: "build/t.d64".into(), entries: vec![e("graphics/chars.vcchar", "", "$3000", ""), e("graphics/title.vcscreen", "chars", "$0400", ""), e("graphics/title.vcscreen", "attrs", "55296", ""), e("graphics/chars.vcchar", "", "", "QUELLE")], ..Default::default() };
    let r = make_disk(&root, &self::data(), &pf, &spec, &[]).unwrap();
    assert_eq!(r["programs"], serde_json::json!(["CHARS", "TITLE.CHARS", "TITLE.ATTRS", "QUELLE"]));
    let d = vc_disk::D64::from_bytes(&std::fs::read(root.join("build/t.d64")).unwrap()).unwrap();
    let zs = d.read("CHARS").unwrap(); assert_eq!((&zs[..2], zs.len()), (&[0x00u8, 0x30][..], 2 + 2048));
    let bild = d.read("TITLE.CHARS").unwrap(); assert_eq!((&bild[..2], bild.len()), (&[0x00u8, 0x04][..], 2 + 1000));
    assert_eq!(&d.read("TITLE.ATTRS").unwrap()[..2], [0x00u8, 0xD8]);
    assert_eq!(d.read("QUELLE").unwrap(), std::fs::read(root.join("graphics/chars.vcchar")).unwrap());
    // Atari: eigener Name mit Endung BIN
    spec.format = "atr".into(); spec.file = "build/t.atr".into(); spec.entries = vec![e("graphics/chars.vcchar", "", "$3000", "")];
    assert_eq!(make_disk(&root, &self::data(), &pf, &spec, &[]).unwrap()["programs"], serde_json::json!(["CHARS.BIN"]));
    // Fehler: ungültige Adresse, zu hohe Adresse, unbekannter Teil
    for (adresse, teil) in [("$G000", ""), ("$FF00", ""), ("$3000", "map")] {
        spec.entries = vec![e("graphics/chars.vcchar", teil, adresse, "")];
        assert!(make_disk(&root, &self::data(), &pf, &spec, &[]).is_err(), "{adresse} {teil}");
    }
    let _ = std::fs::remove_dir_all(&root);
}
