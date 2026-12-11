// SPDX-License-Identifier: GPL-3.0-or-later
//! `vcc pack` und `vcc unpack` mit Wegwerfprojekten im Temp-Ordner (ohne Terminal).
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn vcc(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vcc")).env("VC_TEST_ISOLATION", "1").args(args).env("VC_LANG", "de").env("VC_DATA", Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).current_dir(dir).stdin(Stdio::null()).output().unwrap()
}
fn text(o: &Output) -> String { format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)) }

fn projekt(name: &str) -> PathBuf {
    let basis = std::env::temp_dir().join(format!("vcc_pack_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&basis);
    let root = basis.join("spiel");
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("spiel.vcprj"), r#"{"format":1,"project":{"name":"spiel"},"targets":[{"id":"c64","system":"c64"}],"sources":[]}"#).unwrap();
    std::fs::write(root.join("src/main.asm"), "        rts\n").unwrap();
    basis
}

#[test]
fn packen_ansehen_pruefen_und_entpacken_ohne_zu_ueberschreiben() {
    let basis = projekt("rund");
    let o = vcc(&basis, &["pack", "spiel", "--check-only"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(!basis.join("spiel.vcpack").exists(), "--check-only schreibt nichts");
    let o = vcc(&basis, &["pack", "spiel"]);
    assert!(o.status.success() && basis.join("spiel.vcpack").is_file(), "{}", text(&o));
    let vorher = std::fs::read(basis.join("spiel.vcpack")).unwrap();
    // Vorhandenes bleibt, auch mit --yes
    let o = vcc(&basis, &["pack", "spiel", "--yes"]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert_eq!(std::fs::read(basis.join("spiel.vcpack")).unwrap(), vorher);
    // aus dem Projektordner heraus landet das Paket daneben
    std::fs::remove_file(basis.join("spiel.vcpack")).unwrap();
    let o = vcc(&basis.join("spiel"), &["pack"]);
    assert!(o.status.success() && basis.join("spiel.vcpack").is_file(), "{}", text(&o));
    let o = vcc(&basis, &["pack", "--list", "spiel.vcpack"]);
    assert!(o.status.success() && text(&o).contains("src/main.asm"), "{}", text(&o));
    assert!(vcc(&basis, &["pack", "--verify", "spiel.vcpack"]).status.success());
    assert_eq!(vcc(&basis, &["pack", "--verify", "spiel.vcpack", "--sha256", "00"]).status.code(), Some(1));
    // ohne Terminal und ohne --yes wird nichts entpackt
    let o = vcc(&basis, &["unpack", "spiel.vcpack", "neu"]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(!basis.join("neu").exists());
    let o = vcc(&basis, &["unpack", "spiel.vcpack", "neu", "--yes"]);
    assert!(o.status.success() && basis.join("neu/neu.vcprj").is_file(), "{}", text(&o));
    // vorhandener Ordner: abgelehnt; ohne Zielangabe ein freier Name
    assert_eq!(vcc(&basis, &["unpack", "spiel.vcpack", "neu", "--yes"]).status.code(), Some(1));
    let o = vcc(&basis, &["unpack", "spiel.vcpack", "--yes", "--json"]);
    assert!(o.status.success() && basis.join("spiel-2/spiel-2.vcprj").is_file(), "{}", text(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert!(v["path"].as_str().unwrap().ends_with("spiel-2"), "{v}");
    let _ = std::fs::remove_dir_all(basis);
}

#[test]
fn warnungen_brauchen_yes_und_aufrufe_werden_geprueft() {
    let basis = projekt("warn");
    std::fs::write(basis.join("gemeinsam.inc"), "WERT = 1\n").unwrap();
    std::fs::write(basis.join("spiel/src/main.asm"), "        .include \"../../gemeinsam.inc\"\n        rts\n").unwrap();
    let o = vcc(&basis, &["pack", "spiel"]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(!basis.join("spiel.vcpack").exists() && text(&o).contains("extern/gemeinsam.inc"), "{}", text(&o));
    let o = vcc(&basis, &["pack", "spiel", "--yes", "-o", "mit"]);
    assert!(o.status.success() && basis.join("mit.vcpack").is_file(), "{}", text(&o));
    let o = vcc(&basis, &["unpack", "mit.vcpack", "ziel", "--yes"]);
    assert!(o.status.success() && basis.join("ziel/gemeinsam.inc").is_file() && basis.join("ziel/spiel/spiel.vcprj").is_file(), "{}", text(&o));
    for falsch in [&["pack", "spiel", "--preset", "x"][..], &["pack", "spiel", "--report", "x"], &["pack", "--list"], &["pack", "spiel", "--sha256", "00"], &["unpack"], &["pack", "--nein"]] {
        assert_eq!(vcc(&basis, falsch).status.code(), Some(2), "{falsch:?}");
    }
    let _ = std::fs::remove_dir_all(basis);
}
