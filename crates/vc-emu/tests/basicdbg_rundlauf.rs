// SPDX-License-Identifier: GPL-3.0-or-later
//! Spike M0, Messung 1: Halt je BASIC-Anweisung über den Produktadapter `vc_emu::Vice`. Nur mit `VC_EMU_TESTS=1`; Ergebnisse auf
//! stderr (`--nocapture`). Dauer je Programm und Stufe: `VC_M0_SEKUNDEN` (Standard 3, gemessen wurde mit 30).
#[path = "basicdbg/decoder.rs"]
mod decoder;
#[path = "basicdbg/mon.rs"]
mod mon;
use std::time::{Duration, Instant};
use vc_emu::{Backend, Hit, RunState, Vice};

const ORT: u16 = 0xA7ED;

fn warte_auf_halt(v: &mut Vice, max: Duration) -> bool {
    let ende = Instant::now() + max;
    while v.state() != RunState::Stopped {
        if Instant::now() > ende { return false; }
        std::thread::sleep(Duration::from_micros(50));
    }
    true
}

/// `TI` (Jiffies, 1/60 s) aus `$A0`–`$A2`
fn ti(v: &mut Vice) -> u32 { let b = v.read_mem(0xA0, 3).unwrap(); u32::from_be_bytes([0, b[0], b[1], b[2]]) }

fn starten(quelle: &str) -> Vice {
    let heim = std::env::temp_dir().join(format!("vc-basicdbg-m0-{}", std::process::id()));
    std::env::set_var("VC_CONFIG_DIR", &heim);
    std::env::set_var("HOME", &heim);
    std::fs::create_dir_all(&heim).unwrap();
    let extra = ["-sounddev".to_string(), "dummy".to_string()];
    let mut v = Vice::launch_with("x64sc", "", Some(mon::VICE), &extra).expect("VICE starten");
    v.cont().unwrap();
    std::thread::sleep(Duration::from_secs(3));
    let p = mon::prg(quelle);
    v.write_mem(0x0801, &p[2..]).unwrap();
    let ende = (0x0801 + p.len() - 2) as u16;
    for z in [0x2D, 0x2F, 0x31] { v.write_mem(z, &ende.to_le_bytes()).unwrap(); }
    v.type_text(b"RUN\r").unwrap();
    v
}

#[derive(Clone, Copy, PartialEq)]
enum Stufe { NurWeiter, EinLesen, MitTabellen, MitRegistern }

fn runde(v: &mut Vice, s: Stufe) {
    if s == Stufe::NurWeiter { return; }
    let z = v.read_mem(0x39, 0x7B - 0x39 + 1).unwrap();      // CURLIN bis TXTPTR in einem Zug
    std::hint::black_box(&z);
    if s == Stufe::MitTabellen || s == Stufe::MitRegistern {
        let p = decoder::Zeiger::lesen(&v.read_mem(0x2B, 14).unwrap());
        std::hint::black_box(v.read_mem(p.vartab, (p.strend - p.vartab).max(1) as usize).unwrap());
    }
    if s == Stufe::MitRegistern { std::hint::black_box(v.registers().unwrap()); }
}

#[test]
fn rundlauf_je_anweisung() {
    if !mon::messen() { return; }
    let _e = mon::sperre();
    let sek: u64 = std::env::var("VC_M0_SEKUNDEN").ok().and_then(|s| s.parse().ok()).unwrap_or(3);
    let programme = [
        ("for", "10 FOR I=1 TO 20000:NEXT\n20 GOTO 10\n"),
        ("rechnen", "10 A=A+1:B=B+A\n20 GOTO 10\n"),
        ("gosub", "10 GOSUB 100:GOTO 10\n100 C=C+1:RETURN\n"),
    ];
    let nur_ohne = std::env::var("VC_M0_NUR_OHNE").is_ok();
    let stufen = [(Stufe::NurWeiter, "a nur weiter"), (Stufe::EinLesen, "b ein Lesen"), (Stufe::MitTabellen, "c + Zeiger, Variablen"), (Stufe::MitRegistern, "d + Register")];
    eprintln!("Programm | Stufe | Treffer/s | Median ms | p90 ms | Max ms | Emulation %");
    for (name, quelle) in programme.iter().filter(|_| !nur_ohne) {
        for (s, sname) in stufen {
            let mut v = starten(quelle);
            std::thread::sleep(Duration::from_millis(500));
            v.set_breakpoint(ORT).unwrap();
            v.cont().unwrap();
            assert!(warte_auf_halt(&mut v, Duration::from_secs(5)), "kein Treffer");
            assert_eq!(v.last_hit(), Some(Hit::Exec(ORT)));
            let (t0, ti0) = (Instant::now(), ti(&mut v));
            let mut runden = vec![];
            let mut zuletzt = Instant::now();
            while t0.elapsed() < Duration::from_secs(sek) {
                runde(&mut v, s);
                v.cont().unwrap();
                assert!(warte_auf_halt(&mut v, Duration::from_secs(5)), "Treffer fehlt nach {}", runden.len());
                let jetzt = Instant::now();
                runden.push(jetzt.duration_since(zuletzt).as_secs_f64() * 1000.0);
                zuletzt = jetzt;
            }
            let (wand, ti1) = (t0.elapsed().as_secs_f64(), ti(&mut v));
            runden.sort_by(f64::total_cmp);
            eprintln!("{name} | {sname} | {:.0} | {:.2} | {:.2} | {:.1} | {:.0}", runden.len() as f64 / wand, runden[runden.len() / 2], runden[runden.len() * 9 / 10], runden[runden.len() - 1], (ti1 - ti0) as f64 / 60.0 / wand * 100.0);
            v.stop();
        }
    }
    // ohne Haltepunkt, dieselben Programme: Anweisungen je Sekunde emulierter Zeit aus dem Fortschritt eines Zählers
    for (name, quelle) in programme {
        let (zaehler, je_schritt) = match name { "for" => ("I", 1.0), "rechnen" => ("A", 3.0), _ => ("C", 4.0) };
        let mut v = starten(quelle);
        v.cont().unwrap();
        std::thread::sleep(Duration::from_millis(500));
        let lesen = |v: &mut Vice| -> (f64, u32) {
            v.pause().unwrap();
            assert!(warte_auf_halt(v, Duration::from_secs(2)));
            let p = decoder::Zeiger::lesen(&v.read_mem(0x2B, 14).unwrap());
            let vars = decoder::skalare(&v.read_mem(p.vartab, (p.arytab - p.vartab) as usize).unwrap());
            let decoder::Wert::Zahl(x) = vars.iter().find(|x| x.0 == zaehler).unwrap().1 else { panic!("Zähler") };
            (x, ti(v))
        };
        let (x0, t0) = lesen(&mut v);
        v.cont().unwrap();
        std::thread::sleep(Duration::from_secs(5));
        let (x1, t1) = lesen(&mut v);
        eprintln!("ohne Haltepunkt | {name} | {:.0} Anweisungen/s ({} Jiffies)", (x1 - x0) * je_schritt / ((t1 - t0) as f64 / 60.0), t1 - t0);
        v.stop();
    }
}
