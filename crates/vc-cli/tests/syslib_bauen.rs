// SPDX-License-Identifier: GPL-3.0-or-later
//! Systembibliothek (`data/sys/<system>/input.asm`, `timing.asm`, `random.asm`): die Prüfprogramme unter `tools/syslib-tests/<system>`
//! müssen für alle sechs Systeme bauen, und ihre statischen Prüfungen (`vcc test` ohne Emulator) müssen bestehen. Die dynamischen
//! Tests laufen im Emulator (`vcc test --backend …`) und gehören nicht in diesen Lauf.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn wurzel() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..") }
fn vcc(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vcc")).env("VC_TEST_ISOLATION", "1").args(args).env("VC_LANG", "de").env("VC_DATA", wurzel().join("data")).current_dir(dir).output().unwrap()
}
fn text(o: &Output) -> String { String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr) }
fn kopie(system: &str) -> PathBuf {
    let ziel = std::env::temp_dir().join(format!("vc-syslib-{system}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&ziel); std::fs::create_dir_all(&ziel).unwrap();
    let quelle = wurzel().join("tools/syslib-tests").join(system);
    for e in std::fs::read_dir(&quelle).unwrap() {
        let p = e.unwrap().path();
        if p.is_file() { std::fs::copy(&p, ziel.join(p.file_name().unwrap())).unwrap(); }
    }
    ziel
}

#[test]
fn pruefprogramme_der_systembibliothek_bauen_und_bestehen_die_statischen_pruefungen() {
    for s in ["c64", "c128", "mega65", "plus4", "vic20", "atari8bit"] {
        let d = kopie(s);
        let o = vcc(&d, &["build", "."]); let t = text(&o);
        assert!(o.status.success() && !t.contains("W2"), "{s}: Bau: {t}");
        let o = vcc(&d, &["test", "."]); let t = text(&o);
        assert!(o.status.success() && t.contains("0 fehlgeschlagen"), "{s}: Test: {t}");
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[test]
fn die_systembibliothek_nennt_die_namen_des_vertrags_und_die_neuen_bausteine() {
    for s in ["c64", "c128", "mega65", "plus4", "vic20", "atari8bit"] {
        let i = std::fs::read_to_string(wurzel().join("data/sys").join(s).join("input.asm")).unwrap();
        for n in ["input_init:", "input_select:", "input_poll:", "input_joy:", "input_key:", "input_paddle:", "input_wait_release:", "input_char:", ".macro joy_read", ".macro fire_pressed", ".macro wait_fire", "IN_ZP", "MIT-0", "nicht geprüft"] {
            // der VC-20 hat weder Paddle noch Quellenwahl (so im Kopfblock der Datei beschrieben)
            if s == "vic20" && (n == "input_select:" || n == "input_paddle:") { continue; }
            assert!(i.contains(n), "{s}/input.asm: {n} fehlt");
        }
        for (f, namen) in [("timing.asm", &["wait_frame", "wait_raster", "delay_frames"][..]), ("random.asm", &["rnd8", "rnd16", "rnd_seed_frame"][..])] {
            let t = std::fs::read_to_string(wurzel().join("data/sys").join(s).join(f)).unwrap();
            for n in namen { assert!(t.contains(n), "{s}/{f}: {n} fehlt"); }
        }
    }
}

/// VCASM-Version: eine Quelle (`vc_asm::VCASM_VERSION`); `vcc --version` zeigt sie in einer eigenen Zeile, und die Texte nennen dieselbe Nummer.
#[test]
fn vcasm_version_stimmt_in_allen_texten() {
    let v = vc_asm::VCASM_VERSION; let name = format!("VCASM {v}");
    let o = vcc(&wurzel(), &["--version"]); let t = text(&o);
    let zeilen: Vec<&str> = t.lines().collect();
    assert!(zeilen.len() == 2 && zeilen[0].starts_with("vcc ") && zeilen[1] == name, "{t}");
    for d in ["docs/handbuch/kapitel/06-assembler.md", "docs/handbuch/en/kapitel/06-assembler.md", "docs/handbuch/kapitel/00-installation.md", "docs/handbuch/en/kapitel/00-installation.md", "data/cli/_vcc.json", "data/cli/en/_vcc.json"] {
        let s = std::fs::read_to_string(wurzel().join(d)).unwrap(); assert!(s.contains(&name), "{d} nennt {name} nicht");
    }
    for d in ["docs/vcasm-aenderungen.md", "docs/vcasm-aenderungen.en.md"] {
        let s = std::fs::read_to_string(wurzel().join(d)).unwrap(); assert!(s.contains(&format!("| {v} |")), "{d}: Zeile für {v} fehlt");
    }
}
