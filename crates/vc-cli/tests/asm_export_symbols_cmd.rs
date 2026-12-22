// SPDX-License-Identifier: GPL-3.0-or-later
//! `vcc asm --export-symbols datei.inc` (W19): die Symbole eines Programms als einbindbare Datei (nur `.const`-Zeilen); ein getrennt per Build erzeugter Block bindet sie ein.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn vcc(dir: &Path, args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_vcc")).env("VC_TEST_ISOLATION", "1").args(args).env("VC_LANG", "de").env("VC_DATA", data()).current_dir(dir).output().unwrap() }
fn text(o: &Output) -> String { String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr) }
fn werkstatt(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vc-asm-export-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d
}
const HAUPT: &str = ".const SPIEGEL = $d020\n.org $2001\nstart: lda #1\n sta SPIEGEL\n jsr tabelle_init\nloop: jmp loop\ntabelle_init:\n rts\n.lokal:\n rts\ntab: .byte 1,2,3\n";

#[test]
fn export_schreibt_nur_const_zeilen_sortiert_und_ohne_lokale_namen() {
    let d = werkstatt("inhalt"); std::fs::write(d.join("haupt.asm"), HAUPT).unwrap();
    let o = vcc(&d, &["asm", "haupt.asm", "-o", "haupt.prg", "--target", "c64", "--export-symbols", "haupt.inc"]);
    assert!(o.status.success(), "{}", text(&o));
    let inc = std::fs::read_to_string(d.join("haupt.inc")).unwrap();
    let zeilen: Vec<&str> = inc.lines().collect();
    assert!(zeilen[0].starts_with("; Symbole von haupt.asm"), "{inc}");
    assert!(!zeilen[0].contains('/') && !zeilen[0].contains(&d.to_string_lossy().to_string()), "keine Pfade in der Datei: {inc}");
    let rest: Vec<&str> = zeilen[1..].to_vec();
    assert_eq!(rest, [".const SPIEGEL = $D020", ".const loop = $2009", ".const start = $2001", ".const tab = $200E", ".const tabelle_init = $200C"], "{inc}");
    assert!(!inc.contains("lokal"), "lokale Labels (mit Punkt) gehören nicht in die Datei: {inc}");
}

#[test]
fn getrennt_gebauter_block_bindet_die_symbole_ein_und_die_datei_ist_wiederholbar() {
    let d = werkstatt("block"); std::fs::write(d.join("haupt.asm"), HAUPT).unwrap();
    let args = ["asm", "haupt.asm", "-o", "haupt.prg", "--target", "c64", "--export-symbols", "haupt.inc"];
    assert!(vcc(&d, &args).status.success());
    let erst = std::fs::read(d.join("haupt.inc")).unwrap();
    assert!(vcc(&d, &args).status.success());
    assert_eq!(std::fs::read(d.join("haupt.inc")).unwrap(), erst, "zwei Läufe liefern dieselbe Datei");
    std::fs::write(d.join("block.asm"), "#include \"haupt.inc\"\n.org $4000\n jsr tabelle_init\n lda tab\n rts\n").unwrap();
    let o = vcc(&d, &["asm", "block.asm", "-o", "block.prg", "--target", "c64"]);
    assert!(o.status.success(), "{}", text(&o));
    let prg = std::fs::read(d.join("block.prg")).unwrap();
    // PRG: Ladeadresse $4000, JSR $200C, LDA $200E, RTS
    assert_eq!(prg, [0x00, 0x40, 0x20, 0x0C, 0x20, 0xAD, 0x0E, 0x20, 0x60]);
}

#[test]
fn export_ist_rueckwaertskompatibel_ohne_die_option_entsteht_keine_datei() {
    let d = werkstatt("ohne"); std::fs::write(d.join("haupt.asm"), HAUPT).unwrap();
    assert!(vcc(&d, &["asm", "haupt.asm", "-o", "haupt.prg", "--target", "c64"]).status.success());
    assert!(!d.join("haupt.inc").exists());
}

#[test]
fn export_in_unbeschreibbaren_ordner_meldet_einen_fehler() {
    let d = werkstatt("fehler"); std::fs::write(d.join("haupt.asm"), HAUPT).unwrap();
    let o = vcc(&d, &["asm", "haupt.asm", "-o", "haupt.prg", "--target", "c64", "--export-symbols", "gibtsnicht/haupt.inc"]);
    assert!(!o.status.success() && text(&o).contains("gibtsnicht"), "{}", text(&o));
}
