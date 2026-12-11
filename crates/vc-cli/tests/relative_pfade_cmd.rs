// SPDX-License-Identifier: GPL-3.0-or-later
//! Regression: `vcc build/asm <relativer Ordner>` mit Medien-Includes (früher E219 „Medium nicht gefunden: ordner/graphics/…“, nur absolut ging es).
use std::path::{Path, PathBuf};
use std::process::Command;

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn vcc(dir: &Path, args: &[&str]) -> (bool, String) {
    let home = dir.join("home"); std::fs::create_dir_all(&home).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_vcc")).args(args).current_dir(dir).env("VC_TEST_ISOLATION", "1").env("VC_LANG", "de").env("VC_DATA", data()).env("HOME", &home).env_remove("VC_SHOT").output().unwrap();
    (o.status.success(), String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr))
}
fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        if e.file_type().unwrap().is_dir() { copy(&e.path(), &to.join(e.file_name())); } else { std::fs::copy(e.path(), to.join(e.file_name())).unwrap(); }
    }
}

#[test]
fn relative_and_absolute_paths_build_the_same_with_media() {
    let w = std::env::temp_dir().join(format!("vc-cli-relpfad-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&w);
    let p = w.join("jumprun");
    copy(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/c64/jumprun"), &p);
    let abs = p.to_str().unwrap().to_string();
    let (ok, t) = vcc(&w, &["build", &abs]); assert!(ok, "absolut: {t}");
    let ref_prg = std::fs::read(p.join("build/jumprun.prg")).expect("absolut gebaut");
    for (cwd, arg) in [(&w, "jumprun"), (&w, "jumprun/"), (&w, "./jumprun"), (&p, "."), (&p.join("lib"), "..")] {
        let _ = std::fs::remove_file(p.join("build/jumprun.prg"));
        let (ok, t) = vcc(cwd, &["build", arg]);
        assert!(ok && !t.contains("E219"), "build {arg} in {}: {t}", cwd.display());
        assert_eq!(std::fs::read(p.join("build/jumprun.prg")).unwrap(), ref_prg, "build {arg}");
    }
    let (ok, t) = vcc(&w, &["asm", "jumprun/jumprun.asm", "-o", "x.prg"]); assert!(ok && !t.contains("E219"), "asm relativ: {t}");
    let _ = std::fs::remove_dir_all(&w);
}
