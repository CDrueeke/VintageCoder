// SPDX-License-Identifier: GPL-3.0-or-later
//! `vcc asm` wertet `.target` und `.cpu` aus dem Quelltext aus: ohne `--target` gilt das Ziel aus dem Quelltext, bei Widerspruch zu `--target`/`--cpu` gibt es eine Warnung (W215 bis W217), nichts bricht.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn vcc(dir: &Path, lang: &str, args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_vcc")).env("VC_TEST_ISOLATION", "1").args(args).env("VC_LANG", lang).env("VC_DATA", data()).current_dir(dir).output().unwrap() }
fn text(o: &Output) -> String { String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr) }
fn werkstatt(name: &str, quelle: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vc-asm-target-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.asm"), quelle).unwrap(); d
}
const MEGA: &str = ".target mega65\n.cpu 45gs02 { illegals = deny }\n.org $2001\n ldz #0\n";

#[test]
fn ohne_target_gilt_das_ziel_aus_dem_quelltext() {
    let d = werkstatt("ohne", MEGA);
    let o = vcc(&d, "de", &["asm", "t.asm", "-o", "t.bin", "--format", "bin"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(std::fs::read(d.join("t.bin")).unwrap(), [0xA3, 0x00], "LDZ #0 ist nur auf der 45GS02 gültig: das Ziel mega65 kam aus .target");
    assert!(!text(&o).contains("warning"), "{}", text(&o));
}

#[test]
fn passendes_target_gibt_keine_warnung() {
    let d = werkstatt("passt", MEGA);
    let o = vcc(&d, "de", &["asm", "t.asm", "-o", "t.bin", "--target", "mega65", "--format", "bin"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("0 Warnung"), "{}", text(&o));
    assert!(!text(&o).contains("W215") && !text(&o).contains("W216"), "{}", text(&o));
    let d2 = werkstatt("alias", ".target c64\n.cpu 6502\n.org $0801\n lda #0\n");   // `.cpu 6502` gilt für alle NMOS-Abkömmlinge (hier 6510)
    let o2 = vcc(&d2, "de", &["asm", "t.asm", "-o", "t.bin", "--format", "bin"]);
    assert!(o2.status.success() && !text(&o2).contains("W216"), "{}", text(&o2));
}

#[test]
fn widerspruch_zu_target_warnt_und_baut_weiter() {
    let d = werkstatt("widerspruch", ".target mega65\n.cpu 45gs02\n.org $2001\n lda #0\n");
    for (lang, w208, w209) in [("de", "verlangt das Zielsystem „mega65“", "verlangt die CPU „45gs02“"), ("en", "asks for target system \"mega65\"", "asks for CPU \"45gs02\"")] {
        let o = vcc(&d, lang, &["asm", "t.asm", "-o", "t.bin", "--target", "c64", "--format", "bin"]);
        let t = text(&o);
        assert!(o.status.success(), "{lang}: {t}");
        assert!(t.contains("W215") && t.contains(w208), "{lang}: {t}");
        assert!(t.contains("W216") && t.contains(w209), "{lang}: {t}");
    }
    let u = werkstatt("unbekannt", ".target c65x\n.org $0801\n lda #0\n");
    let o = vcc(&u, "de", &["asm", "t.asm", "-o", "t.bin", "--format", "bin"]);
    assert!(o.status.success() && text(&o).contains("W217"), "{}", text(&o));
}
