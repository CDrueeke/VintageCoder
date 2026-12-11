// SPDX-License-Identifier: GPL-3.0-or-later
//! Lücken zwischen Segmenten: `vcc asm` warnt bei PRG, BIN und Diskettenabbildern ab 4097 Byte (W218, feste Schwelle), nicht bei XEX.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn vcc(dir: &Path, lang: &str, args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_vcc")).env("VC_TEST_ISOLATION", "1").args(args).env("VC_LANG", lang).env("VC_DATA", data()).current_dir(dir).output().unwrap() }
fn text(o: &Output) -> String { String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr) }
fn werkstatt(name: &str, quelle: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vc-asm-luecke-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.asm"), quelle).unwrap(); d
}
const LUECKE: &str = ".org $2001\n .byte 1\n.org $c000\n .byte 2\n";

#[test]
fn grosse_luecke_warnt_bei_prg_und_bin_nicht_bei_xex() {
    let d = werkstatt("gross", LUECKE);
    for (lang, wort) in [("de", "füllt sie mit Nullbytes"), ("en", "fills it with zero bytes")] {
        for fmt in ["prg", "bin"] {
            let o = vcc(&d, lang, &["asm", "t.asm", "-o", "t.out", "--target", "c64", "--format", fmt]);
            let t = text(&o);
            assert!(o.status.success(), "{lang} {fmt}: {t}");
            assert!(t.contains("W218") && t.contains(wort) && t.contains("40958"), "{lang} {fmt}: {t}");
        }
    }
    let o = vcc(&d, "de", &["asm", "t.asm", "-o", "t.out", "--target", "atari8", "--format", "xex"]);
    assert!(o.status.success() && !text(&o).contains("W218"), "{}", text(&o));
}

#[test]
fn kleine_luecke_und_gap_im_cpu_kopf_ohne_wirkung() {
    let klein = werkstatt("klein", ".org $2001\n .byte 1\n.org $2800\n .byte 2\n");
    let o = vcc(&klein, "de", &["asm", "t.asm", "-o", "t.out", "--target", "c64", "--format", "prg"]);
    assert!(o.status.success() && !text(&o).contains("W218"), "{}", text(&o));
    // Es gibt keine Einstellung der Schwelle im Quelltext: `gap` im .cpu-Kopf wird nicht ausgewertet (die Warnung bleibt)
    let fest = werkstatt("fest", &format!(".cpu 6510 {{ gap = off }}\n{LUECKE}"));
    let o = vcc(&fest, "de", &["asm", "t.asm", "-o", "t.out", "--target", "c64", "--format", "prg"]);
    assert!(o.status.success() && text(&o).contains("W218"), "{}", text(&o));
    for fmt in ["d64"] {
        let o = vcc(&fest, "de", &["asm", "t.asm", "-o", "t.out", "--target", "c64", "--format", fmt]);
        assert!(text(&o).contains("W218"), "{fmt}: {}", text(&o));
    }
}
