// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vc_pack_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d
}
fn lege(root: &Path, rel: &str, b: &[u8]) { let p = root.join(rel); std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, b).unwrap(); }
fn projekt(base: &Path) -> PathBuf {
    let root = base.join("jumprun");
    let vcprj = format!(r#"{{"format":1,"project":{{"name":"jumprun","description":"Spiel","eigen":7}},"targets":[{{"id":"c64","system":"c64","start_on":"maschine-1"}}],"sources":[{{"files":["main.asm"]}}],"main":"main.asm","pfad":"{}/main.asm"}}"#, root.to_string_lossy().replace('\\', "/"));
    lege(&root, "jumprun.vcprj", vcprj.as_bytes());
    lege(&root, "main.asm", b"  lda #1\n  rts\n");
    lege(&root, "leer.bin", &vec![0u8; 3 << 20]);
    lege(&root, "build/main.prg", b"prg");
    lege(&root, "build/export/x.bin", b"x");
    lege(&root, "roms/c64/kernal.rom", &[1u8; 8192]);
    lege(&root, "alt.d64", b"disk");
    lege(&root, ".git/HEAD", b"ref");
    lege(&root, ".gitignore", b"build/\n");
    lege(&root, "graphics/standard/z.bin", b"z");
    lege(&root, "notiz.log", b"log");
    lege(&root, ".vcpackignore", b"# eigene Regeln\n*.log\n");
    root
}
fn namen(v: &[(String, u64)]) -> Vec<&str> { v.iter().map(|x| x.0.as_str()).collect() }

#[test]
fn hin_und_zurueck_mit_aufnahmeregeln() {
    let base = tmp("a"); let root = projekt(&base);
    let o = Options::default();
    let pl = plan(&root, &o).unwrap();
    assert_eq!(namen(&pl.files), ["jumprun.vcprj", "leer.bin", "main.asm", "roms/c64/kernal.rom"], "ROMs mit Vorgabe an");
    assert_eq!((pl.roms, pl.disks), ((1, 8192), 1)); assert!(pl.findings.is_empty(), "{:?}", pl.findings);
    let ziel = base.join("jumprun.vcpack");
    let m = write(&root, &ziel, &o, false).unwrap();
    assert_eq!((m.project.name.as_str(), m.project.targets.as_slice()), ("jumprun", ["c64".to_string()].as_slice()));
    let erst = std::fs::read(&ziel).unwrap(); write(&root, &ziel, &o, false).unwrap(); assert_eq!(erst, std::fs::read(&ziel).unwrap(), "gleiche Eingabe, gleiche Datei");
    let text = String::from_utf8_lossy(&erst).into_owned();
    assert!(!text.contains(base.to_str().unwrap()), "kein absoluter Pfad im Paket");
    let p = inspect(&ziel).unwrap();
    let eltern = base.join("neu"); std::fs::create_dir_all(&eltern).unwrap();
    assert_eq!(p.freier_name(&eltern), ("jumprun".into(), false));
    let dest = extract(&p, &eltern, "jumprun").unwrap();
    assert_eq!(std::fs::read(dest.join("main.asm")).unwrap(), std::fs::read(root.join("main.asm")).unwrap());
    assert_eq!(std::fs::read(dest.join("leer.bin")).unwrap().len(), 3 << 20);
    assert!(dest.join("roms/c64/kernal.rom").is_file());
    for weg in ["build", ".git", ".gitignore", "alt.d64", "graphics", "notiz.log", ".vcpackignore"] { assert!(!dest.join(weg).exists(), "{weg}"); }
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dest.join("jumprun.vcprj")).unwrap()).unwrap();
    assert!(v["targets"][0].get("start_on").is_none(), "Startziel entfernt");
    assert_eq!((v["project"]["eigen"].as_i64(), v["pfad"].as_str()), (Some(7), Some("main.asm")), "Unbekanntes bleibt, Pfad im Projekt wird relativ");
    #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; assert_eq!(std::fs::metadata(dest.join("main.asm")).unwrap().permissions().mode() & 0o111, 0); }
    // zweiter Import: freier Name, Ordner, Projektname und Datei heißen neu; Vorhandenes bleibt
    assert_eq!(p.freier_name(&eltern), ("jumprun-2".into(), true));
    assert!(extract(&p, &eltern, "jumprun").is_err(), "nie in einen vorhandenen Ordner");
    assert!(extract(&p, &eltern, "JumpRun").is_err(), "auch nicht in anderer Schreibweise");
    let zwei = extract(&p, &eltern, "jumprun-2").unwrap();
    assert!(zwei.join("jumprun-2.vcprj").is_file() && !zwei.join("jumprun.vcprj").exists());
    assert_eq!(crate::projfile::ProjectFile::load(&zwei.join("jumprun-2.vcprj")).unwrap().project.name, "jumprun-2");
    for bad in ["", "a b", "a/b", "..", "../x", "CON", ".x", "x.app"] { assert!(extract(&p, &eltern, bad).is_err(), "{bad:?}"); }
    assert!(std::fs::read_dir(&eltern).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().starts_with('.')), "kein Zwischenordner");
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn vorgaben_ohne_roms_mit_bauergebnissen_disketten_und_bericht() {
    let base = tmp("b"); let root = projekt(&base);
    let o = Options { build: true, disks: true, roms: false, report: "Bildschirm bleibt schwarz.".into(), description: "d".into(), license: "MIT".into(), reproducible: true };
    let pl = plan(&root, &o).unwrap();
    assert!(namen(&pl.files).contains(&"build/main.prg") && namen(&pl.files).contains(&"alt.d64"));
    assert!(!namen(&pl.files).iter().any(|n| n.starts_with("roms/") || n.starts_with("build/export")));
    assert_eq!(pl.findings.iter().map(|f| (f.kind, f.error)).collect::<Vec<_>>(), [("disk", false)]);
    let ziel = base.join("r.vcpack");
    assert!(write(&root, &ziel, &o, false).is_err(), "Warnung muss bestätigt werden");
    assert!(!ziel.exists());
    let m = write(&root, &ziel, &o, true).unwrap();
    assert!(m.build_results && m.warnings_accepted && m.reproducible && m.license == "MIT");
    assert!(m.excluded.iter().any(|a| a.rule == "roms" && a.count == 1), "{:?}", m.excluded);
    let dest = extract(&inspect(&ziel).unwrap(), &base.join("neu"), "jumprun").unwrap();
    assert!(std::fs::read_to_string(dest.join("beilage/BERICHT.md")).unwrap().contains("schwarz"));
    assert!(write(&root, &root.join("innen.vcpack"), &o, true).is_err(), "nie in den Projektordner");
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn pruefliste_meldet_ohne_werte_und_sperrt_verknuepfungen() {
    let base = tmp("c"); let root = projekt(&base);
    lege(&root, "n.txt", b"ok\nhttp ftp://rechner\npassword=geheim123\n\npfad /Users/anna/a\n");
    lege(&root, "f.asm", b"\n\n\n.include \"../gibtesnicht.asm\"\n");
    lege(&root, "start.sh", b"echo");
    let pl = plan(&root, &Options::default()).unwrap();
    let mut k: Vec<(&str, usize)> = pl.findings.iter().map(|f| (f.kind, f.line)).collect(); k.sort();
    assert_eq!(k, [("absolute-path", 5), ("blocked", 0), ("network", 2), ("outside", 4), ("secret", 3)]);
    assert!(!format!("{:?}", pl.findings).contains("geheim123"));
    assert!(!namen(&pl.files).contains(&"start.sh"));
    #[cfg(unix)] {
        std::os::unix::fs::symlink("/etc/passwd", root.join("link")).unwrap();
        assert!(plan(&root, &Options::default()).unwrap().findings.iter().any(|f| f.kind == "symlink" && f.error));
        assert!(write(&root, &base.join("x.vcpack"), &Options::default(), true).is_err());
    }
    let _ = std::fs::remove_dir_all(base);
}

/// Paket von Hand: gültiges Manifest zu beliebigen Einträgen (so lassen sich auch böswillige Namen mit passenden Prüfsummen bauen)
fn von_hand(extra: &[(&str, &[u8])]) -> Vec<(String, Vec<u8>)> {
    let mut e: Vec<(String, Vec<u8>)> = vec![("projekt/p.vcprj".into(), br#"{"format":1,"project":{"name":"p"}}"#.to_vec())];
    e.extend(extra.iter().map(|(n, b)| (n.to_string(), b.to_vec())));
    let files: Vec<Eintrag> = e.iter().map(|(n, b)| Eintrag { path: n.clone(), size: b.len() as u64, sha256: sha(b) }).collect();
    let m = Manifest { format: 1, kind: "project".into(), vintagecoder_version: "0".into(), created: String::new(), reproducible: false,
        project: Projekt { name: "p".into(), root: "p".into(), file: "p.vcprj".into(), targets: vec![], main: None, dir: String::new() },description: String::new(), license: String::new(), author: String::new(),
        content_id: content_id(&files), build_results: false, files, excluded: vec![], warnings_accepted: false };
    e.insert(0, (MANIFEST.into(), serde_json::to_vec(&m).unwrap()));
    e
}
fn mit(extra: &[(&str, &[u8])]) -> Result<Paket, String> { pruefen(&zip(&von_hand(extra)), &OPEN) }
fn stelle(z: &[u8], sig: [u8; 4], n: usize) -> usize { (0..z.len() - 3).filter(|&i| z[i..i + 4] == sig).nth(n).unwrap() }
const CD: [u8; 4] = [0x50, 0x4B, 1, 2];
/// Manifest eines Handpakets ändern
fn manifest(e: &mut [(String, Vec<u8>)], f: impl FnOnce(&mut serde_json::Value)) { let mut v: serde_json::Value = serde_json::from_slice(&e[0].1).unwrap(); f(&mut v); e[0].1 = serde_json::to_vec(&v).unwrap(); }

#[test]
fn pfadausbruch_und_unzulaessige_namen_werden_abgelehnt() {
    assert!(mit(&[("projekt/ok/a.asm", b"x")]).is_ok());
    for bad in ["projekt/../../boese", "projekt/..", "../boese", "/etc/passwd", "projekt//a", "projekt/./a", "projekt/a\\..\\b", "C:/x", "projekt/C:x", "//server/x",
                "projekt/con.txt", "projekt/a ", "projekt/a.", "projekt/a\u{1}", "projekt/a?", "extern/a", "a.asm", "projekt/", "projekt/lpt1",
                "projekt/x.exe", "projekt/x.asm.EXE", "projekt/App.app/Contents/a",
                "projekt/.git/config", "projekt/.GIT/hooks/post-checkout", "projekt/.versteckt", "projekt/a\u{202e}txt.asm"] {
        assert!(mit(&[(bad, b"x")]).is_err(), "{bad:?} muss abgelehnt werden");
    }
    assert!(mit(&[("projekt/a", b"1"), ("projekt/A", b"2")]).is_err(), "nur Groß-/Kleinschreibung");
    assert!(mit(&[("projekt/\u{fc}", b"1"), ("projekt/u\u{308}", b"2")]).is_err(), "nur Unicode-Form");
    assert!(mit(&[("projekt/beilage/x", b"1"), ("beilage/x", b"2")]).is_err(), "gleiches Ziel");
    assert!(mit(&[("projekt/a", b"1"), ("projekt/a/b", b"2")]).is_err(), "Datei und Ordner");
    assert!(mit(&[(&format!("projekt/{}", "a/".repeat(40) + "b"), b"x")]).is_err(), "zu tief");
    assert!(mit(&[(&format!("projekt/{}", "a".repeat(260)), b"x")]).is_err(), "zu lang");
}

#[test]
fn verknuepfungen_verschluesselung_groessen_und_pruefsummen() {
    let gut = zip(&von_hand(&[("projekt/a.bin", &[7u8; 500])]));
    assert!(pruefen(&gut, &OPEN).is_ok());
    // Unix-Verknüpfung im Verzeichnis
    let mut z = gut.clone(); let c = stelle(&z, CD, 2); z[c + 5] = 3; z[c + 38..c + 42].copy_from_slice(&((0o120777u32) << 16).to_le_bytes());
    assert!(pruefen(&z, &OPEN).unwrap_err().contains("Verknüpfung"));
    // verschlüsselt
    let mut z = gut.clone(); let c = stelle(&z, CD, 2); z[c + 8] |= 1; assert!(pruefen(&z, &OPEN).is_err());
    // Größenangabe im Verzeichnis übergroß bzw. kleiner als der Inhalt (Bombe, die über ihre Größe lügt)
    let mut z = gut.clone(); let c = stelle(&z, CD, 2); z[c + 24..c + 28].copy_from_slice(&(200u32 << 20).to_le_bytes()); assert!(pruefen(&z, &OPEN).unwrap_err().contains("groß"));
    let mut z = gut.clone(); let c = stelle(&z, CD, 2); let l = stelle(&z, [0x50, 0x4B, 3, 4], 2);
    z[c + 24..c + 28].copy_from_slice(&10u32.to_le_bytes()); z[l + 22..l + 26].copy_from_slice(&10u32.to_le_bytes()); assert!(pruefen(&z, &OPEN).is_err());
    // zwei Einträge auf denselben Daten (Überlappung)
    let mut z = gut.clone(); let c = stelle(&z, CD, 2); z[c + 42..c + 46].copy_from_slice(&0u32.to_le_bytes()); assert!(pruefen(&z, &OPEN).is_err());
    // veränderter Inhalt
    let mut z = gut.clone(); let l = stelle(&z, [0x50, 0x4B, 3, 4], 2); z[l + 30 + "projekt/a.bin".len() + 1] ^= 0x55; assert!(pruefen(&z, &OPEN).is_err());
    // Anhang hinter dem Ende, abgeschnitten, kein ZIP
    let mut z = gut.clone(); z.push(0); assert!(pruefen(&z, &OPEN).is_err());
    assert!(pruefen(&gut[..gut.len() - 40], &OPEN).is_err()); assert!(pruefen(b"kein zip, nur text", &OPEN).is_err()); assert!(pruefen(b"", &OPEN).is_err());
    // Grenzen: Zahl, je Datei, gesamt
    let k = Limits { entries: 2, ..OPEN }; assert!(pruefen(&gut, &k).is_err());
    let k = Limits { file: 400, ..OPEN }; assert!(pruefen(&gut, &k).is_err());
    let k = Limits { total: 600, ..OPEN }; assert!(pruefen(&gut, &k).is_err());
    // Größenbombe: 8 MiB Nullen aus wenigen KiB
    let nullen = vec![0u8; 8 << 20];
    let packed = miniz_oxide::deflate::compress_to_vec(&nullen, 9);
    let mut z = gut.clone(); let c = stelle(&z, CD, 2); z[c + 10] = 8; z[c + 20..c + 24].copy_from_slice(&(100u32).to_le_bytes()); z[c + 24..c + 28].copy_from_slice(&(8u32 << 20).to_le_bytes());
    assert!(!packed.is_empty() && pruefen(&z, &OPEN).is_err());
    // nicht gelisteter Eintrag, falsche Kennung, neueres Format, kaputte Projektdatei
    let mut e = von_hand(&[]); e.push(("projekt/zusatz".into(), b"x".to_vec())); assert!(pruefen(&zip(&e), &OPEN).is_err());
    let mut e = von_hand(&[]); manifest(&mut e, |v| v["content_id"] = "sha256:00".into()); assert!(pruefen(&zip(&e), &OPEN).is_err());
    let mut e = von_hand(&[]); manifest(&mut e, |v| v["format"] = 2.into()); assert!(pruefen(&zip(&e), &OPEN).unwrap_err().contains("neueren"));
    let mut e = von_hand(&[]); e[1].1 = b"kein json".to_vec(); assert!(pruefen(&zip(&e), &OPEN).is_err());
}

#[test]
fn fremdes_manifest_bestimmt_keinen_pfad_beim_entpacken() {
    let base = tmp("d");
    let mut e = von_hand(&[]); manifest(&mut e, |v| { v["project"]["root"] = "../../weg".into(); v["project"]["name"] = "/abs".into(); });
    let p = pruefen(&zip(&e), &OPEN).unwrap();
    assert_eq!(p.ordnername(), "p");
    assert_eq!(extract(&p, &base, "p").unwrap(), base.join("p"));
    manifest(&mut e, |v| v["project"]["file"] = "../p.vcprj".into());
    assert!(pruefen(&zip(&e), &OPEN).is_err());
    // Ein Paket, dessen Ordnername ein Programmbündel wäre, wird nicht so entpackt
    let mut e = von_hand(&[]); manifest(&mut e, |v| v["project"]["root"] = "Boese.app".into());
    let p = pruefen(&zip(&e), &OPEN).unwrap();
    assert_eq!(p.ordnername(), "p");
    assert!(extract(&p, &base, "Boese.app").is_err());
    assert!(extract(&p, Path::new("relativ"), "p").is_err(), "nur absolute Zielordner");
    // belegter Name mit Leerzeichen: der Vorschlag folgt der Namensregel
    std::fs::create_dir_all(base.join("neu/Mein Spiel")).unwrap();
    manifest(&mut e, |v| v["project"]["root"] = "Mein Spiel".into());
    assert_eq!(pruefen(&zip(&e), &OPEN).unwrap().freier_name(&base.join("neu")), ("Mein-Spiel-2".into(), true));
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn reproduzierbar_bericht_wird_ersetzt_pakete_bleiben_draussen() {
    let base = tmp("e"); let root = projekt(&base);
    lege(&root, "beilage/BERICHT.md", b"alt"); lege(&root, "alt.vcpack", b"x");
    let o = Options { reproducible: true, report: "neu".into(), ..Options::default() };
    let ziel = base.join("e.vcpack");
    let m = write(&root, &ziel, &o, true).unwrap();
    if std::env::var_os("SOURCE_DATE_EPOCH").is_none() { assert_eq!(m.created, "1980-01-01"); }
    let dest = extract(&inspect(&ziel).unwrap(), &base.join("aus"), "jumprun").unwrap();
    assert_eq!(std::fs::read_to_string(dest.join("beilage/BERICHT.md")).unwrap(), "neu\n");
    assert!(!dest.join("alt.vcpack").exists());
    let _ = std::fs::remove_dir_all(base);
}

/// Zufällig verfälschte Pakete (feste Folge): nie ein Absturz
#[test]
fn verfaelschte_pakete_stuerzen_nie_ab() {
    let gut = zip(&von_hand(&[("projekt/a.bin", &[7u8; 700]), ("projekt/b.asm", b"rts rts rts rts rts rts rts rts rts rts rts rts rts rts rts rts rts rts rts rts")]));
    let mut s = 0x2545_F491u64;
    let mut zufall = |n: usize| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s % n as u64) as usize };
    for _ in 0..4000 {
        let mut z = gut.clone();
        for _ in 0..1 + zufall(4) { let i = zufall(z.len()); z[i] ^= 1 << zufall(8); }
        if zufall(10) == 0 { z.truncate(zufall(z.len())); }
        let _ = pruefen(&z, &OPEN);
    }
}

/// `base/spiele/jumprun` bindet `base/common` ein, zwei Ebenen tief
fn mit_extern(base: &Path) -> PathBuf {
    let root = base.join("spiele/jumprun");
    lege(&root, "jumprun.vcprj", br#"{"format":1,"project":{"name":"jumprun"},"targets":[{"id":"c64","system":"c64"}],"sources":[{"files":["main.asm"]}],"main":"main.asm"}"#);
    lege(&root, "main.asm", b".target c64\n.org $c000\n.include \"../../common/core.asm\"\n.include \"lib/in.asm\"\n  rts\n");
    lege(&root, "lib/in.asm", b".incbin \"../../../common/daten.bin\"\n");
    lege(base, "common/core.asm", b"  lda #1\n.include \"tief.inc\"\n; password=geheim\n");
    lege(base, "common/tief.inc", b"  ldx #2\n");
    lege(base, "common/daten.bin", &[1, 2, 3]);
    lege(base, "common/unbeteiligt.asm", b"privat");
    root
}

#[test]
fn einbindungen_von_aussen_kommen_sichtbar_mit_und_bleiben_baubar() {
    let base = tmp("x"); let root = mit_extern(&base);
    let pl = plan(&root, &Options::default()).unwrap();
    assert_eq!(pl.externals.iter().map(|x| x.path.as_str()).collect::<Vec<_>>(), ["common/core.asm", "common/daten.bin", "common/tief.inc"]);
    assert_eq!(pl.project_dir, "spiele/jumprun");
    let ext: Vec<(&str, &str, bool)> = pl.findings.iter().filter(|f| f.kind == "extern").map(|f| (f.file.as_str(), f.from.as_str(), f.outside_root)).collect();
    assert_eq!(ext, [("common/core.asm", "main.asm:3", true), ("common/daten.bin", "lib/in.asm:1", true), ("common/tief.inc", "common/core.asm:2", true)]);
    assert!(pl.findings.iter().any(|f| f.kind == "secret" && f.outside_root && f.file == "common/core.asm"), "auch fremde Dateien werden durchsucht");
    let ziel = base.join("x.vcpack");
    assert!(write(&root, &ziel, &Options::default(), false).is_err(), "nie ungefragt");
    let m = write(&root, &ziel, &Options::default(), true).unwrap();
    assert_eq!(m.project.dir, "spiele/jumprun");
    assert!(m.files.iter().any(|f| f.path == "extern/common/core.asm") && !m.files.iter().any(|f| f.path.contains("unbeteiligt")));
    assert!(!String::from_utf8_lossy(&std::fs::read(&ziel).unwrap()).contains(base.to_str().unwrap()), "kein absoluter Pfad im Paket");
    let p = inspect(&ziel).unwrap();
    assert!(p.dateien().iter().any(|f| f.0 == "spiele/jumprun/main.asm") && p.externe().len() == 3);
    // anderer Ordnername: außen neu, innen unverändert, damit die Pfade gültig bleiben
    let neu = base.join("neu");
    let projekt = extract(&p, &neu, "anders").unwrap();
    assert_eq!(projekt, neu.join("anders/spiele/jumprun"));
    assert!(projekt.join("jumprun.vcprj").is_file() && neu.join("anders/common/daten.bin").is_file());
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let baue = |r: &Path| { let v = crate::build::build(&crate::build::Ctx { root: r, data: &data }, "main.asm", None).unwrap(); assert_eq!(v["ok"], true, "{v}"); std::fs::read(r.join("build/main.prg")).unwrap() };
    assert_eq!(baue(&projekt), baue(&root), "gleiches Ergebnis wie beim Original");
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn benutzername_in_ordnern_des_pakets_wird_gemeldet() {
    let base = tmp("u");
    let name = vc_core::userdirs::home_dir().unwrap().file_name().unwrap().to_string_lossy().into_owned();
    let meldungen = |root: &Path| plan(root, &Options::default()).unwrap().findings.into_iter().filter(|f| f.kind == "extern-user").map(|f| (f.file, f.outside_root, f.error)).collect::<Vec<_>>();
    // Benutzername zwischen gemeinsamer Ebene und Projekt
    let root = base.join("a").join(&name).join("p");
    lege(&root, "p.vcprj", br#"{"format":1,"project":{"name":"p"}}"#);
    lege(&base, "a/g.bin", b"g");
    lege(&root, "a.asm", b".incbin \"../../g.bin\"\n");
    assert_eq!(meldungen(&root), [(format!("{name}/p"), false, false)]);
    // Benutzername nur im Ordner der eingebundenen Datei
    let root = base.join("b/p");
    lege(&root, "p.vcprj", br#"{"format":1,"project":{"name":"p"}}"#);
    lege(&base, &format!("b/{name}/g.bin"), b"g");
    lege(&root, "a.asm", format!(".incbin \"../{name}/g.bin\"\n").as_bytes());
    assert_eq!(meldungen(&root), [(format!("{name}/g.bin"), true, false)]);
    // ohne Benutzernamen keine Meldung
    assert!(meldungen(&mit_extern(&base.join("c"))).is_empty());
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn von_aussen_nie_roms_zeichensatzkopien_versteckte_oder_ausfuehrbare_dateien() {
    let base = tmp("y"); let root = base.join("p");
    lege(&root, "p.vcprj", br#"{"format":1,"project":{"name":"p"},"assets":[{"file":"../g/held.vcsprite"}]}"#);
    lege(&base, "g/held.vcsprite", b"{}");
    lege(&base, "sys/kernal.rom", &[1u8; 64]);
    lege(&base, "roms/c64/basic.bin", &[1u8; 64]);
    lege(&base, "q/graphics/standard/z.bin", b"z");
    lege(&base, "t/start.sh", b"echo");
    lege(&base, "t/d.d64", b"disk");
    lege(&root, "a.asm", b".incbin \"../sys/kernal.rom\"\n.incbin \"../roms/c64/basic.bin\"\n.incbin \"../q/graphics/standard/z.bin\"\n.incbin \"../t/start.sh\"\n.incbin \"../t/d.d64\"\n");
    let pl = plan(&root, &Options::default()).unwrap();
    assert_eq!(pl.externals.iter().map(|x| x.path.as_str()).collect::<Vec<_>>(), ["g/held.vcsprite"], "Verweis aus der Projektdatei");
    let mut k: Vec<&str> = pl.findings.iter().map(|f| f.kind).collect(); k.sort();
    assert_eq!(k, ["blocked", "extern", "extern-charset", "extern-left-out", "extern-rom", "extern-rom"]);
    assert_eq!(pl.disks, 1);
    // versteckt und absolut sind Fehler
    lege(&base, ".privat/schluessel", b"x");
    lege(&root, "a.asm", format!(".incbin \"../.privat/schluessel\"\n.include \"{}/g/held.vcsprite\"\n", base.to_string_lossy().replace('\\', "/")).as_bytes());
    let pl = plan(&root, &Options::default()).unwrap();
    for kind in ["extern-hidden", "absolute-include"] { assert!(pl.findings.iter().any(|f| f.kind == kind && f.error), "{kind}: {:?}", pl.findings); }
    assert!(!pl.externals.iter().any(|x| x.path.contains("schluessel")));
    assert!(write(&root, &base.join("n.vcpack"), &Options::default(), true).is_err());
    // keine Grenze nach oben: auch sechs Ebenen höher kommt mit
    let tief = base.join("a/b/c/d/e/f");
    lege(&tief, "f.vcprj", br#"{"format":1,"project":{"name":"f"}}"#);
    lege(&base, "weit.bin", b"w");
    lege(&tief, "a.asm", b".incbin \"../../../../../../weit.bin\"\n");
    let pl = plan(&tief, &Options::default()).unwrap();
    assert_eq!(pl.externals.iter().map(|x| x.path.as_str()).collect::<Vec<_>>(), ["weit.bin"], "{:?}", pl.findings);
    assert_eq!(pl.project_dir, "a/b/c/d/e/f");
    #[cfg(unix)] {
        lege(&base, "echt/x.bin", b"x");
        std::os::unix::fs::symlink(base.join("echt"), base.join("verweis")).unwrap();
        lege(&root, "a.asm", b".incbin \"../verweis/x.bin\"\n");
        let pl = plan(&root, &Options::default()).unwrap();
        assert!(pl.findings.iter().any(|f| f.kind == "symlink" && f.error) && !pl.externals.iter().any(|x| x.path.ends_with("x.bin")), "{:?}", pl.findings);
    }
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn basic_einbindungen_und_wiedereintritt() {
    let base = tmp("z"); let root = base.join("p");
    lege(&root, "p.vcprj", br#"{"format":1,"project":{"name":"p"}}"#);
    lege(&root, "m.bas", b"#include \"../lib/d.bas\"\n#asm \"../lib/c.asm\"\n");
    lege(&base, "lib/d.bas", b"#include \"e.bas\"\n");
    lege(&base, "lib/e.bas", b"10 END\n");
    lege(&base, "lib/c.asm", b".incbin \"c.bin\"\n");
    lege(&base, "lib/c.bin", b"c");
    let pl = plan(&root, &Options::default()).unwrap();
    assert_eq!(pl.externals.iter().map(|x| x.path.as_str()).collect::<Vec<_>>(), ["lib/c.asm", "lib/c.bin", "lib/d.bas", "lib/e.bas"]);
    // hinaus und wieder herein: der Ordnername zählt, also bleibt er auch beim Empfänger erhalten
    lege(&root, "m.bas", b"#include \"../p/z.bas\"\n");
    lege(&root, "z.bas", b"10 END\n");
    let pl = plan(&root, &Options::default()).unwrap();
    assert!(pl.externals.is_empty() && pl.project_dir == "p", "{:?}", pl);
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn extern_beim_oeffnen_streng_geprueft() {
    let setze = |dir: &str, extra: &[(&str, &[u8])]| { let mut e = von_hand(extra); manifest(&mut e, |v| v["project"]["dir"] = dir.into()); pruefen(&zip(&e), &OPEN) };
    assert!(setze("s/p", &[("extern/common/a.asm", b"x")]).is_ok());
    assert!(setze("", &[("extern/common/a.asm", b"x")]).is_err(), "ohne Lage des Projekts kein extern/");
    for dir in ["..", "../x", "/abs", "a/../b", ".git", "x.app", "C:","a\\b"] { assert!(setze(dir, &[]).is_err(), "{dir:?}"); }
    for bad in ["extern/../a", "extern/s/../../a", "extern//a", "extern/.git/config", "extern/x.sh", "extern/C:a", "extern/s/p/a", "extern/S/P/p.vcprj", "extern/s/p", "extern/s"] {
        assert!(setze("s/p", &[(bad, b"x")]).is_err(), "{bad:?} muss abgelehnt werden");
    }
    let base = tmp("w");
    let p = setze("s/p", &[("extern/common/a.asm", b"x"), ("beilage/BERICHT.md", b"b")]).unwrap();
    let projekt = extract(&p, &base, "p").unwrap();
    assert!(projekt == base.join("p/s/p") && projekt.join("beilage/BERICHT.md").is_file() && base.join("p/common/a.asm").is_file());
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn datum_und_muster() {
    assert_eq!(datum(0), "1970-01-01"); assert_eq!(datum(951_782_400), "2000-02-29"); assert_eq!(datum(1_796_342_400), "2026-12-04");
    assert!(glob(b"*.log", b"a.log") && glob(b"a*b?", b"axxbc") && !glob(b"*.log", b"a.logx"));
}
