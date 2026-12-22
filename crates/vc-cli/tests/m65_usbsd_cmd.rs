// SPDX-License-Identifier: GPL-3.0-or-later
//! Das USB-Hilfsprogramm für die SD-Karte (`data/mega65/usb/sdhelfer.asm`): das eingebettete Programm ist genau die übersetzte Quelle,
//! und die Lagen in `vc_emu::m65usbsd` stimmen mit den Konstanten der Quelle überein.
use std::path::PathBuf;
use std::process::Command;
use vc_emu::m65usbsd::*;

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn quelle() -> String { std::fs::read_to_string(data().join("mega65/usb/sdhelfer.asm")).unwrap() }

#[test]
fn eingebettetes_hilfsprogramm_ist_die_uebersetzte_quelle() {
    let d = std::env::temp_dir().join(format!("vc-sdhelfer-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
    let src = data().join("mega65/usb/sdhelfer.asm");
    let o = Command::new(env!("CARGO_BIN_EXE_vcc")).env("VC_TEST_ISOLATION", "1").env("VC_LANG", "de").env("VC_DATA", data()).current_dir(&d)
        .args(["asm", src.to_str().unwrap(), "--target", "mega65", "--format", "bin", "-o", "out.bin"]).output().unwrap();
    assert!(o.status.success(), "{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    let bin = std::fs::read(d.join("out.bin")).unwrap();
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(bin, CODE, "crates/vc-emu/usb/sdhelfer.bin ist veraltet (neu übersetzen: vcc asm data/mega65/usb/sdhelfer.asm --target mega65 --format bin -o …)");
}

#[test]
fn lagen_stimmen_und_das_programm_passt_in_seinen_bereich() {
    let q = quelle();
    let konstante = |name: &str| -> u32 {
        let z = q.lines().find_map(|l| l.strip_prefix(".const ").and_then(|r| r.split_once('=')).filter(|(n, _)| n.trim() == name)).unwrap_or_else(|| panic!("{name} fehlt"));
        u32::from_str_radix(z.1.trim().trim_start_matches('$').split_whitespace().next().unwrap(), 16).unwrap()
    };
    for (name, adr) in [("NAME", ADR_NAME), ("KENNUNG", ADR_KENNUNG), ("A_SEKTOR", ADR_ANFRAGE), ("B_ERSTER", ADR_BEREICH), ("R_FOLGE", ADR_ANTWORT), ("PUFFER", ADR_PUFFER)] {
        assert_eq!(konstante(name), adr, "{name}");
    }
    // die Anfrage wird in einem Stück geschrieben
    for (name, lage) in [("A_GEGEN", 4), ("A_SUMME", 8), ("A_BEFEHL", 10), ("A_FUELL", 11), ("A_FOLGE", 12)] { assert_eq!(konstante(name), ADR_ANFRAGE + lage, "{name}"); }
    assert!(q.contains(&format!(".org ${ADR_CODE:x}")));
    assert!(ADR_CODE + CODE.len() as u32 <= ADR_NAME && ADR_PUFFER + 512 <= 0x1F00, "frei sind in BASIC 65 nur $1800 bis $1EFF");
}

#[test]
fn nur_das_gewoehnliche_schreibtor_und_keine_kartenumschaltung() {
    // Werte, die in SD_BEFEHL geschrieben werden: jeweils das `lda #` davor
    let q = quelle();
    let zeilen: Vec<&str> = q.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//")).collect();
    let mut werte = vec![];
    for (i, z) in zeilen.iter().enumerate() {
        if z.starts_with("sta SD_BEFEHL") { werte.push(zeilen[i - 1].split_whitespace().nth(1).unwrap_or(zeilen[i - 1]).to_string()); }
    }
    assert_eq!(werte, ["#$02", "#$57", "#$03"]);
    // und im Programm steht kein Schreiben nach $D680 mit dem Tor für Sektor 0 oder der Umschaltung des Steckplatzes
    for wert in [0x4Du8, 0xC0, 0xC1] { assert!(!CODE.windows(5).any(|w| w == [0xA9, wert, 0x8D, 0x80, 0xD6]), "${wert:02X}"); }
    assert!(!CODE.windows(2).any(|w| w == [0xCF, 0xD6]), "kein Zugriff auf $D6CF (Flash/FPGA)");
}
