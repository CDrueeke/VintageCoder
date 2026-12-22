// SPDX-License-Identifier: GPL-3.0-or-later
//! Beleg für die Trefferzahl der Haltepunktliste: je Durchlauf genau ein Treffer, gemessen an einem Zähler im Speicher.
//! Gegen echtes VICE und atari800 (öffnet Emulatorfenster): nur mit VC_EMU_TESTS=1.
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use vc_emu::{Atari800, Backend, Vice};
use vc_ide::debug::Session;

fn sitzung(v: Box<dyn Backend>, cpu: &str, ziel: &str) -> Session {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Session::new(v, vc_target::load_cpu(&data, cpu).unwrap(), ziel.into(), HashMap::new())
}
fn halt(s: &mut Session) -> serde_json::Value {
    s.cont().unwrap();
    let end = Instant::now() + Duration::from_secs(60);
    while Instant::now() < end { let st = s.state(); if st["state"] == "stopped" { return st; } std::thread::sleep(Duration::from_millis(20)); }
    panic!("hält nicht an")
}
fn datei(name: &str, bytes: &[u8]) -> String {
    let p = std::env::temp_dir().join(format!("vc-treffer-{}-{name}", std::process::id()));
    std::fs::write(&p, bytes).unwrap();
    p.to_str().unwrap().to_string()
}
/// Haltepunkt hinter `inc $zaehler`: erst ein Halt, dann vier übergehen; der fünfte Halt zeigt 5 Treffer und fünf Durchläufe
fn fuenf_durchlaeufe(s: &mut Session, punkt: u16, zaehler: u16) {
    s.set_breakpoint(punkt, true, None, 0).unwrap();
    let st = halt(s);
    assert_eq!((st["points"][0]["hits"].as_u64(), st["points"][0]["belegt"].as_bool()), (Some(1), Some(true)), "{st}");
    let vorher = s.backend.read_mem(zaehler, 1).unwrap()[0];
    s.set_breakpoint(punkt, true, None, 4).unwrap();
    let st = halt(s);
    assert_eq!(st["points"][0]["hits"].as_u64(), Some(5), "{st}");
    assert_eq!(s.backend.read_mem(zaehler, 1).unwrap()[0], vorher.wrapping_add(5), "genau fünf Durchläufe");
}

#[test]
fn vice_zaehlt_je_durchlauf_einmal() {
    if std::env::var("VC_EMU_TESTS").is_err() { eprintln!("übersprungen (VC_EMU_TESTS=1 setzen)"); return; }
    // 10 SYS 2061 · sei · inc $fb · jmp
    let prg = datei("z.prg", &[0x01, 0x08, 0x0B, 0x08, 0x0A, 0x00, 0x9E, b'2', b'0', b'6', b'1', 0, 0, 0, 0x78, 0xE6, 0xFB, 0x4C, 0x0E, 0x08]);
    let mut s = sitzung(Box::new(Vice::launch(&prg, None).expect("VICE starten")), "6510", "c64");
    fuenf_durchlaeufe(&mut s, 0x0810, 0xFB);
    // Datenhaltepunkte: Schreiben und Lesen zählen je `inc` einmal, „Zugriff“ zählt Lesen und Schreiben einzeln (zweimal je `inc`)
    s.set_breakpoint(0x0810, false, None, 0).unwrap();
    for (art, ignorieren, treffer, durchlaeufe) in [("write", 4, 5, 5), ("read", 4, 5, 5), ("access", 5, 6, 3)] {
        let id = s.set_watch(0xFB, 0xFB, art, None, ignorieren).unwrap();
        let vorher = s.backend.read_mem(0xFB, 1).unwrap()[0];
        let st = halt(&mut s);
        let gelaufen = s.backend.read_mem(0xFB, 1).unwrap()[0].wrapping_sub(vorher);
        assert_eq!((st["points"][0]["hits"].as_u64(), gelaufen), (Some(treffer), durchlaeufe), "{art}: {st}");
        s.clear_point(id).unwrap();
    }
    s.backend.stop();
    let _ = std::fs::remove_file(prg);
}

#[test]
fn atari800_zaehlt_je_durchlauf_einmal() {
    if std::env::var("VC_EMU_TESTS").is_err() { eprintln!("übersprungen (VC_EMU_TESTS=1 setzen)"); return; }
    // $2000: inc $cb · jmp $2000, dazu die Startadresse
    let xex = datei("z.xex", &[0xFF, 0xFF, 0x00, 0x20, 0x04, 0x20, 0xE6, 0xCB, 0x4C, 0x00, 0x20, 0xE0, 0x02, 0xE1, 0x02, 0x00, 0x20]);
    let mut s = sitzung(Box::new(Atari800::launch(&xex, None).expect("atari800 starten")), "sally", "atari8");
    fuenf_durchlaeufe(&mut s, 0x2002, 0xCB);
    s.backend.stop();
    let _ = std::fs::remove_file(xex);
}
