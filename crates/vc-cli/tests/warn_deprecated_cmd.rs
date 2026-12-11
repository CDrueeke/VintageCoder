// SPDX-License-Identifier: GPL-3.0-or-later
//! Veraltete Direktiven-Namen in der Kommandozeile: `--warn-deprecated`, `"assembler": { "warn_deprecated": true }` und `vcc help directives`.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn vcc(dir: &Path, args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_vcc")).env("VC_TEST_ISOLATION", "1").args(args).env("VC_LANG", "de").env("VC_DATA", data()).current_dir(dir).output().unwrap() }
fn text(o: &Output) -> String { String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr) }
fn werkstatt(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vc-deprecated-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d
}

#[test]
fn asm_warnt_nur_auf_wunsch_und_aendert_keine_bytes() {
    let d = werkstatt("asm"); std::fs::write(d.join("t.asm"), ".org $2001\n.dbyt 1\n").unwrap();
    let t = text(&vcc(&d, &["asm", "t.asm", "-o", "a.prg", "--target", "c64"])); assert!(!t.contains("W222") && t.contains("0 Warnung"), "{t}");
    let t = text(&vcc(&d, &["asm", "t.asm", "-o", "b.prg", "--target", "c64", "--warn-deprecated"])); assert!(t.contains("W222") && t.contains(".be16"), "{t}");
    assert_eq!(std::fs::read(d.join("a.prg")).unwrap(), std::fs::read(d.join("b.prg")).unwrap());
    let t = text(&vcc(&d, &["asm", "t.asm", "-o", "b.prg", "--target", "c64", "--warn-deprecated", "--no-warn", "W222"])); assert!(!t.contains("W222"), "{t}");
}

#[test]
fn build_schalter_und_projektschluessel() {
    let d = werkstatt("build");
    assert!(vcc(&d, &["new", "p", "--target", "c64", "--template", "asm-hello", "--name", "p"]).status.success());
    let p = d.join("p");
    let main = p.join("src/c64/main.asm"); let main = if main.exists() { main } else { p.join("main.asm") };
    let alt = std::fs::read_to_string(&main).unwrap();
    std::fs::write(&main, format!("{alt}\n.dbyt 1\n")).unwrap();
    let t = text(&vcc(&p, &["build", "."])); assert!(!t.contains(".be16"), "ohne Wunsch: {t}");
    let t = text(&vcc(&p, &["build", ".", "--warn-deprecated"])); assert!(t.contains(".be16"), "Schalter: {t}");
    let f = std::fs::read_dir(&p).unwrap().flatten().map(|e| e.path()).find(|x| x.extension().map_or(false, |e| e == "vcprj")).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
    v["targets"][0]["assembler"] = serde_json::json!({ "warn_deprecated": true });
    std::fs::write(&f, serde_json::to_string_pretty(&v).unwrap()).unwrap();
    let t = text(&vcc(&p, &["build", "."])); assert!(t.contains(".be16"), "Projektdatei: {t}");
    assert!(vc_target::project_warn_deprecated(&p, "c64") && !vc_target::project_warn_deprecated(&p, "atari8"));
}

#[test]
fn asm_block_im_basic() {
    let d = werkstatt("blob");
    std::fs::write(d.join("code.asm"), ".org asm_base\nstart: rts\n.dbyt 1\n").unwrap();
    std::fs::write(d.join("m.bas"), "#asm \"code.asm\"\n10 SYS asm.start\n").unwrap();
    let t = text(&vcc(&d, &["basic", "m.bas", "-o", "a.prg"])); assert!(d.join("a.prg").exists() && !t.contains("W222"), "ohne Wunsch: {t}");
    let t = text(&vcc(&d, &["basic", "m.bas", "-o", "b.prg", "--warn-deprecated"])); assert!(t.contains("W222") && t.contains(".be16"), "{t}");
    assert_eq!(std::fs::read(d.join("a.prg")).unwrap(), std::fs::read(d.join("b.prg")).unwrap());

    let schreibe = |a: serde_json::Value| {
        let p = serde_json::json!({ "name": "p", "main": "m.bas", "sources": [{ "kind": "basic", "targets": ["c64"], "files": ["m.bas"] }],"targets": [{ "id": "c64", "system": "c64", "assembler": a }] });
        std::fs::write(d.join("p.vcprj"), p.to_string()).unwrap();
    };
    schreibe(serde_json::json!({}));
    let t = text(&vcc(&d, &["build", "."])); assert!(!t.contains("W222"), "ohne Wunsch: {t}");
    let ohne = std::fs::read(d.join("build/m.prg")).unwrap_or_else(|e| panic!("{e}: {t}"));
    let t = text(&vcc(&d, &["build", ".", "--warn-deprecated"])); assert!(t.contains("code.asm:3") && t.contains("W222"), "Schalter: {t}");
    assert_eq!(ohne, std::fs::read(d.join("build/m.prg")).unwrap());
    let t = text(&vcc(&d, &["build", ".", "--warn-deprecated", "--no-warn", "W222"])); assert!(!t.contains("W222"), "{t}");
    schreibe(serde_json::json!({ "warn_deprecated": true }));
    let t = text(&vcc(&d, &["build", "."])); assert!(t.contains("W222"), "Projektdatei: {t}");
    schreibe(serde_json::json!({ "warn_deprecated": true, "no_warn": ["W222"] }));
    let t = text(&vcc(&d, &["build", "."])); assert!(!t.contains("W222"), "{t}");
}

#[test]
fn direktivenliste_kennzeichnet_veraltete_namen() {
    let d = werkstatt("liste");
    let o = vcc(&d, &["help", "directives"]); let t = text(&o);
    assert!(o.status.success(), "{t}");
    let zeile = |name: &str| t.lines().find(|l| l.split_whitespace().next() == Some(name)).unwrap_or_else(|| panic!("{name}: {t}")).to_string();
    assert!(zeile(".rta").ends_with("veraltet, nimm .retaddr"), "{t}");
    assert!(zeile(".realpc").ends_with("veraltet, nimm .endrelocate"), "{t}");
    assert!(zeile(".db").ends_with("wie .byte") && zeile(".next").ends_with("wie .endfor"), "{t}");
}
