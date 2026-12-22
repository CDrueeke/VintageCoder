// SPDX-License-Identifier: GPL-3.0-or-later
//! `c16` ist `plus4` mit 16 KB: alte Quelltexte, Projektdateien und Aufrufe gelten weiter, der Speicher bestimmt `SYSTEM_C16`/`SYSTEM_PLUS4` und B195.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn vcc(dir: &Path, args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_vcc")).env("VC_TEST_ISOLATION", "1").env("HOME", dir).args(args).env("VC_LANG", "de").env("VC_DATA", data()).current_dir(dir).output().unwrap() }
fn text(o: &Output) -> String { String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr) }
fn leer(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vc-plus4-c16-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d
}
fn ok(dir: &Path, args: &[&str]) -> String { let o = vcc(dir, args); assert!(o.status.success(), "{args:?}: {}", text(&o)); text(&o) }
fn lies(d: &Path, f: &str) -> Vec<u8> { std::fs::read(d.join(f)).unwrap_or_else(|e| panic!("{f}: {e}")) }

#[test]
fn asm_alias_liefert_dasselbe_programm() {
    let d = leer("asm");
    std::fs::write(d.join("a.asm"), "#include <plus4/hardware.asm>\n.org $1001\n.basicstub start\nstart: lda #1\n rts\n").unwrap();
    std::fs::write(d.join("b.asm"), ".target c16\n.org $2000\n lda #SYSTEM_MARK\n rts\n.const SYSTEM_MARK = 7\n").unwrap();
    ok(&d, &["asm", "a.asm", "--target", "c16", "-o", "c16.prg"]);
    ok(&d, &["asm", "a.asm", "--target", "plus4", "-o", "plus4.prg"]);
    ok(&d, &["asm", "a.asm", "--target", "plus4", "--memory", "16k", "-o", "16k.prg"]);
    assert_eq!(lies(&d, "c16.prg"), lies(&d, "plus4.prg"));
    assert_eq!(lies(&d, "16k.prg"), lies(&d, "plus4.prg"));
    for extra in [&[][..], &["--target", "plus4"][..], &["--target", "c16"][..]] {
        let mut a = vec!["asm", "b.asm", "-o", "b.prg"]; a.extend_from_slice(extra);
        let t = ok(&d, &a);
        assert!(!t.contains("W215") && !t.contains("W217"), "{extra:?}: {t}");
    }
}

#[test]
fn basic_speicher_bestimmt_system_und_warnung() {
    let d = leer("basic");
    std::fs::write(d.join("s.bas"), "#if SYSTEM_C16\nprint \"klein\"\n#else\nprint \"gross\"\n#endif\n").unwrap();
    let bau = |args: &[&str]| { let mut a = vec!["basic", "s.bas", "-o", "s.prg"]; a.extend_from_slice(args); ok(&d, &a); lies(&d, "s.prg") };
    let klein = bau(&["--target", "c16"]);
    let gross = bau(&["--target", "plus4"]);
    assert_ne!(klein, gross);
    assert_eq!(bau(&["--target", "plus4", "--memory", "16k"]), klein);
    assert_eq!(bau(&["--target", "plus4", "--memory", "32k"]), gross);
    assert_eq!(bau(&["--target", "c16", "--memory", "64k"]), gross, "die ausdrückliche Angabe gewinnt gegen den Alias");
    // B195: 200 DATA-Zeilen (rund 14 KB) passen in 32 KB, nicht in 16 KB
    let zeile = format!("data {}\n", vec!["100"; 17].join(","));
    std::fs::write(d.join("g.bas"), zeile.repeat(200)).unwrap();
    assert!(ok(&d, &["basic", "g.bas", "--target", "c16", "-o", "g.prg"]).contains("B195"));
    assert!(!ok(&d, &["basic", "g.bas", "--target", "plus4", "--memory", "32k", "-o", "g.prg"]).contains("B195"));
}

#[test]
fn altes_c16_projekt_baut_wie_ein_plus4_mit_16_kb() {
    let d = leer("projekt");
    std::fs::write(d.join("s.bas"), "#if SYSTEM_C16\nprint \"klein\"\n#else\nprint \"gross\"\n#endif\n").unwrap();
    let projekt = |ziel: &str| std::fs::write(d.join("p.vcprj"), format!(r#"{{"format":1,"project":{{"name":"p"}},"targets":[{ziel}],"sources":[{{"targets":["{}"],"kind":"basic","files":["s.bas"]}}],"main":"s.bas"}}"#, if ziel.contains(r#""id":"c16""#) { "c16" } else { "plus4" })).unwrap();
    let bau = || { ok(&d, &["build", "."]); std::fs::read_dir(d.join("build")).unwrap().flatten().flat_map(|e| if e.path().is_dir() { std::fs::read_dir(e.path()).unwrap().flatten().map(|x| x.path()).collect() } else { vec![e.path()] }).find(|p| p.extension().is_some_and(|x| x == "prg")).map(|p| std::fs::read(p).unwrap()).expect("kein .prg") };
    projekt(r#"{"id":"c16","system":"c16"}"#);
    let alt = bau();
    let _ = std::fs::remove_dir_all(d.join("build"));
    projekt(r#"{"id":"plus4","system":"plus4","memory":"16k"}"#);
    assert_eq!(bau(), alt);
    let _ = std::fs::remove_dir_all(d.join("build"));
    projekt(r#"{"id":"plus4","system":"plus4"}"#);
    assert_ne!(bau(), alt);
}

#[test]
fn zeichensatz_und_song_des_plus4_bauen_mit_16_kb() {
    let d = leer("medien");
    let beispiel = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/plus4/musik/music/tune.vcsong");
    std::fs::copy(beispiel, d.join("tune.vcsong")).unwrap();
    std::fs::copy(data().join("charsets/plus4/vc-plus4-standard.vcchar"), d.join("z.vcchar")).unwrap();
    std::fs::write(d.join("a.asm"), ".org $2000\n .include \"z.vcchar\"\n .include \"tune.vcsong\"\n").unwrap();
    std::fs::write(d.join("p.vcprj"), r#"{"format":1,"project":{"name":"p"},"targets":[{"id":"plus4","system":"plus4","memory":"16k"}],"sources":[{"targets":["plus4"],"kind":"asm","files":["a.asm"]}],"main":"a.asm"}"#).unwrap();
    ok(&d, &["build", "."]);
}

#[test]
fn neues_projekt_mit_c16() {
    let d = leer("neu");
    ok(&d, &["new", "klein", "--target", "c16", "--template", "basic-hello"]);
    let p = String::from_utf8(lies(&d, "klein/klein.vcprj")).unwrap();
    let v: serde_json::Value = serde_json::from_str(&p).unwrap();
    assert_eq!((v["targets"][0]["system"].as_str(), v["targets"][0]["memory"].as_str()), (Some("plus4"), Some("16k")), "{p}");
    ok(&d.join("klein"), &["build", "."]);
    assert!(!vcc(&d, &["new", "beide", "--target", "c16,plus4"]).status.success());
}
