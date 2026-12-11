// SPDX-License-Identifier: GPL-3.0-or-later
//! `vcc disk d64|d71|d81 --add datei:NAME:TYP`: Dateityp PRG (Standard), SEQ oder USR; REL und Unbekanntes melden klar.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn vcc(dir: &Path, lang: &str, args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_vcc")).env("VC_TEST_ISOLATION", "1").args(args).env("VC_LANG", lang).env("VC_DATA", data()).current_dir(dir).output().unwrap() }
fn text(o: &Output) -> String { String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr) }
fn werkstatt(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vc-disk-typ-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("a.bin"), [1u8, 2, 3]).unwrap(); std::fs::write(d.join("b.txt"), b"hallo").unwrap();
    d
}

#[test]
fn typ_ist_waehlbar_und_prg_bleibt_standard() {
    for fmt in ["d64", "d71", "d81"] {
        let d = werkstatt(fmt);
        let img = format!("x.{fmt}");
        let o = vcc(&d, "de", &["disk", fmt, "-o", &img, "--add", "a.bin:PROG", "--add", "b.txt:KONFIG:SEQ", "--add", "a.bin:DATEN:usr"]);
        assert!(o.status.success(), "{fmt}: {}", text(&o));
        let l = text(&vcc(&d, "de", &["disk", "list", &img])).to_ascii_lowercase();
        let zeile = |n: &str| l.lines().find(|z| z.contains(n)).unwrap_or("").to_string();
        assert!(zeile("prog").contains("prg"), "{fmt}: {l}");
        assert!(zeile("konfig").contains("seq"), "{fmt}: {l}");
        assert!(zeile("daten").contains("usr"), "{fmt}: {l}");
    }
}

#[test]
fn rel_und_unbekannter_typ_melden_klar() {
    let d = werkstatt("fehler");
    for (lang, spec, wort) in [("de", "a.bin:X:REL", "REL wird nicht angelegt"), ("en", "a.bin:X:REL", "REL is not created"), ("de", "a.bin:X:ABC", "Unbekannter Dateityp"), ("en", "a.bin:X:ABC", "Unknown file type")] {
        let o = vcc(&d, lang, &["disk", "d64", "-o", "y.d64", "--add", spec]);
        assert!(!o.status.success() && text(&o).contains(wort), "{lang} {spec}: {}", text(&o));
    }
}
