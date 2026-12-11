// SPDX-License-Identifier: GPL-3.0-or-later
//! Warnungsfilter in der Kommandozeile: `vcc asm --no-warn …`, `vcc build --no-warn …` und `"assembler": { "no_warn": [...] }` im Target der Projektdatei.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn vcc(dir: &Path, args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_vcc")).env("VC_TEST_ISOLATION", "1").args(args).env("VC_LANG", "de").env("VC_DATA", data()).current_dir(dir).output().unwrap() }
fn text(o: &Output) -> String { String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr) }
fn werkstatt(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vc-nowarn-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d
}
const LUECKE: &str = ".org $2001\n .byte 1\n.org $c000\n .byte 2\n";
const WIDERSPRUCH: &str = ".target mega65\n.cpu 45gs02\n.org $2001\n ldz #0\n";   // mit --target c64: W215, W216 und der Fehler E205
const Q: &str = ".target mega65\n.org $2001\n ldq $10\n inx\n";

#[test]
fn asm_no_warn_schaltet_codes_ab_komma_und_mehrfach() {
    let d = werkstatt("asm"); std::fs::write(d.join("t.asm"), LUECKE).unwrap();
    let t = text(&vcc(&d, &["asm", "t.asm", "-o", "t.prg", "--target", "c64"])); assert!(t.contains("W218"), "{t}");
    let t = text(&vcc(&d, &["asm", "t.asm", "-o", "t.prg", "--target", "c64", "--no-warn", "W218"])); assert!(!t.contains("W218") && t.contains("0 Warnung"), "{t}");
    let t = text(&vcc(&d, &["asm", "t.asm", "-o", "t.prg", "--target", "c64", "--no-warn", "W215,w218"])); assert!(!t.contains("W218"), "{t}");
    let t = text(&vcc(&d, &["asm", "t.asm", "-o", "t.prg", "--target", "c64", "--no-warn", "W215", "--no-warn", "W218"])); assert!(!t.contains("W218"), "{t}");
}

#[test]
fn asm_no_warn_wirkt_auch_auf_die_warnungen_des_werkzeugs_w215_w216() {
    let d = werkstatt("vorab"); std::fs::write(d.join("t.asm"), WIDERSPRUCH).unwrap();
    let t = text(&vcc(&d, &["asm", "t.asm", "-o", "t.prg", "--target", "c64"])); assert!(t.contains("W215") && t.contains("W216") && t.contains("E205"), "{t}");
    let o = vcc(&d, &["asm", "t.asm", "-o", "t.prg", "--target", "c64", "--no-warn", "W215,W216"]); let t = text(&o);
    assert!(!t.contains("W215") && !t.contains("W216"), "{t}");
    assert!(t.contains("E205") && !o.status.success(), "Fehler bleiben: {t}");
}

#[test]
fn asm_no_warn_q_lint_und_unbekannter_code() {
    let d = werkstatt("q"); std::fs::write(d.join("t.asm"), Q).unwrap();
    let t = text(&vcc(&d, &["asm", "t.asm", "-o", "t.prg"])); assert!(t.contains("W219") && t.contains("LDQ"), "{t}");
    let t = text(&vcc(&d, &["asm", "t.asm", "-o", "t.prg", "--no-warn", "W219"])); assert!(!t.contains("W219"), "{t}");
    let t = text(&vcc(&d, &["asm", "t.asm", "-o", "t.prg", "--no-warn", "W999"])); assert!(t.contains("W220") && t.contains("W999") && t.contains("W219"), "{t}");
    let o = vcc(&d, &["asm", "t.asm", "-o", "t.prg", "--no-warn"]); assert!(!o.status.success() && text(&o).contains("--no-warn"), "{}", text(&o));
}

#[test]
fn build_no_warn_und_projektdatei_target_assembler_no_warn() {
    let d = werkstatt("build");
    assert!(vcc(&d, &["new", "p", "--target", "c64", "--template", "asm-hello", "--name", "p"]).status.success());
    let p = d.join("p");
    let main = p.join("src/c64/main.asm"); let main = if main.exists() { main } else { p.join("main.asm") };
    let alt = std::fs::read_to_string(&main).unwrap();
    std::fs::write(&main, format!("{alt}\n.org $c000\n .byte 2\n")).unwrap();
    let t = text(&vcc(&p, &["build", "."])); assert!(t.contains("W218"), "ohne Filter: {t}");
    let t = text(&vcc(&p, &["build", ".", "--no-warn", "W218"])); assert!(!t.contains("W218"), "--no-warn: {t}");
    let f = std::fs::read_dir(&p).unwrap().flatten().map(|e| e.path()).find(|x| x.extension().map_or(false, |e| e == "vcprj")).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
    v["targets"][0]["assembler"] = serde_json::json!({ "no_warn": ["W218"] });
    std::fs::write(&f, serde_json::to_string_pretty(&v).unwrap()).unwrap();
    let t = text(&vcc(&p, &["build", "."])); assert!(!t.contains("W218"), "Projektdatei: {t}");
    assert_eq!(vc_target::project_no_warn(&p, "c64"), ["W218"]);
    assert!(vc_target::project_no_warn(&p, "atari8").is_empty());
}
