// SPDX-License-Identifier: GPL-3.0-or-later
//! Systembibliothek (`data/sys/<system>/input.asm`, `timing.asm`, `random.asm`): die Prüfprogramme unter `tools/syslib-tests/<system>`
//! müssen für alle sechs Systeme im Build gelingen, und ihre statischen Prüfungen (`vcc test` ohne Emulator) müssen bestehen. Die dynamischen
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

/// Ein kleiner Rechner für die Eingabe-Bibliothek: 64 KB RAM und nur so viel Ein-/Ausgabe, dass ein gehaltener Feuerknopf und die Paddlewahl nachgestellt sind
struct Geraet { ram: Vec<u8>, system: &'static str, feuer_abfragen: u32, halten: u32, /** Tastaturabfrage im Interrupt: schreibt zwischen zwei Befehlen `$DC00`, solange das I-Flag frei ist */ stoerung: bool }

impl vc_media::cpu6502::Bus for Geraet {
    fn read(&mut self, a: u16) -> u8 {
        let c64_art = matches!(self.system, "c64" | "c128" | "mega65");
        let r = |me: &Self, a: u16| me.ram[a as usize];
        // Feuerregister je System; liefert den gedrückten Wert, solange `halten` nicht erreicht ist
        let feuer = match (self.system, a) {
            (_, 0xDC00) if c64_art && r(self, 0xDC02) == 0 => Some(!0x10u8),
            ("plus4", 0xFF08) if matches!(r(self, 0xFF08), 0xFB) => Some(!0x40u8),
            ("vic20", 0x9111) => Some(!0x20u8),
            ("atari8bit", 0xD010) => Some(0),
            _ => None,
        };
        if let Some(gedrueckt) = feuer {
            self.feuer_abfragen += 1;
            return if self.feuer_abfragen <= self.halten { gedrueckt } else if self.system == "atari8bit" { 1 } else { 0xFF };
        }
        match a {
            0xDC01 | 0x9121 => 0xFF,
            0xFF08 if self.system == "plus4" => 0xFF,
            0x9120 => 0xFF,
            0xD300 | 0xD20F if self.system == "atari8bit" => 0xFF,
            // SID POTX: je nach Wahl in $DC00 Bit 7..6 das Paddle an Port 1 (%01) oder Port 2 (%10)
            0xD419 if c64_art => match r(self, 0xDC00) >> 6 { 1 => 0x90, 2 => 0x20, _ => 0 },
            _ => r(self, a),
        }
    }
    fn write(&mut self, a: u16, v: u8) { self.ram[a as usize] = v; }
}

/// `rumpf` mit eingebundener `input.asm` per Build erzeugen und bis zum `brk` ausführen
fn ausfuehren(system: &'static str, rumpf: &str, halten: u32) -> (Geraet, vc_media::cpu6502::Cpu) { ausfuehren_mit(system, rumpf, halten, false) }

fn ausfuehren_mit(system: &'static str, rumpf: &str, halten: u32, stoerung: bool) -> (Geraet, vc_media::cpu6502::Cpu) {
    let dir = std::env::temp_dir().join(format!("vc-eingabe-{system}-{halten}-{}-{}", rumpf.len(), std::process::id()));
    let _ = std::fs::remove_dir_all(&dir); std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("t.asm"), format!(" .org $1000\n{rumpf}\n brk\n#include <{system}/input.asm>\n")).unwrap();
    let o = vcc(&dir, &["asm", "t.asm", "-o", "t.prg", "--format", "prg"]);
    assert!(o.status.success(), "{system}: {}", text(&o));
    let prg = std::fs::read(dir.join("t.prg")).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let mut g = Geraet { ram: vec![0; 0x10000], system, feuer_abfragen: 0, halten, stoerung };
    g.ram[0x1000..0x1000 + prg.len() - 2].copy_from_slice(&prg[2..]);
    let mut cpu = vc_media::cpu6502::Cpu::new(); cpu.pc = 0x1000;
    for _ in 0..2_000_000 {
        if g.ram[cpu.pc as usize] == 0 { return (g, cpu); }
        if g.stoerung && !cpu.i { g.ram[0xDC00] = 0x7F; }        // wie der KERNAL nach der Tastaturabfrage: Bit 7..6 = %01, also Port 1
        cpu.step(&mut g).unwrap();
    }
    panic!("{system}: Programm endet nicht");
}

#[test]
fn input_wait_release_wartet_auf_das_loslassen_von_feuer() {
    for s in ["c64", "c128", "mega65", "plus4", "vic20", "atari8bit"] {
        let (g, cpu) = ausfuehren(s, " jsr input_init\n jsr input_wait_release", 40);
        assert!(g.feuer_abfragen > 40, "{s}: Rückkehr bei gehaltenem Feuer nach {} Abfragen", g.feuer_abfragen);
        assert_eq!(cpu.a, 0, "{s}");
        // Die Flankenlogik von input_poll bleibt: Feuer wird nur beim ersten Aufruf gemeldet
        let (g, _) = ausfuehren(s, " jsr input_init\n jsr input_poll\n sta $0200\n jsr input_poll\n sta $0201", u32::MAX);
        assert_eq!((g.ram[0x200], g.ram[0x201]), (0x10, 0), "{s}");
    }
}

#[test]
fn input_paddle_liest_port_2() {
    for s in ["c64", "c128", "mega65"] {
        let (_, cpu) = ausfuehren(s, " jsr input_paddle", 0);
        assert_eq!(cpu.a, 0x20 ^ 0xFF, "{s}: Paddle an Port 2");
    }
}

/// dev#103: Mit `IN_PADDLE_SEI=1` darf ein Interrupt, der `$DC00` schreibt, die Messung nicht auf Port 1 umlenken, und das I-Flag ist danach wie vorher.
/// Ohne den Schalter bleiben die Interrupts frei (dann kommt hier der Wert von Port 1), und die Routine ist 3 Byte kürzer.
#[test]
fn input_paddle_sperrt_interrupts_nur_mit_schalter() {
    for s in ["c64", "c128", "mega65"] {
        for (befehl, gesperrt) in [("cli", false), ("sei", true)] {
            for (schalter, frei) in [("", true), (".const IN_PADDLE_SEI = 0\n", true), (".const IN_PADDLE_SEI = 1\n", false)] {
                let (g, cpu) = ausfuehren_mit(s, &format!("{schalter} {befehl}\n jsr input_paddle"), 0, true);
                let port = if frei && !gesperrt { 0x90 } else { 0x20 };
                assert_eq!(cpu.a, port ^ 0xFF, "{s}, {befehl}, {schalter:?}");
                assert_eq!((cpu.i, cpu.c, cpu.x, cpu.sp), (gesperrt, true, 0, 0xFD), "{s}, {befehl}, {schalter:?}");
                assert_eq!(g.ram[0xDC02], 0xFF, "{s}");
            }
        }
        let ohne = laenge(s, "", &[]);
        assert_eq!(laenge(s, ".const IN_PADDLE_SEI = 1\n", &[]), ohne + 3, "{s}: Konstante vor dem #include");
        assert_eq!(laenge(s, "", &["-D", "IN_PADDLE_SEI=1"]), ohne + 3, "{s}: -D");
        assert_eq!(laenge(s, "", &["-D", "IN_PADDLE_SEI=0"]), ohne, "{s}: -D mit 0");
    }
}

/// Länge des Programms mit eingebundener `input.asm`
fn laenge(system: &str, davor: &str, argumente: &[&str]) -> usize {
    let dir = std::env::temp_dir().join(format!("vc-eingabe-laenge-{system}-{}-{}-{}", davor.len(), argumente.join(""), std::process::id()));
    let _ = std::fs::remove_dir_all(&dir); std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("t.asm"), format!(" .org $1000\n{davor} brk\n#include <{system}/input.asm>\n")).unwrap();
    let mut a = vec!["asm", "t.asm", "-o", "t.prg", "--format", "prg"]; a.extend_from_slice(argumente);
    let o = vcc(&dir, &a);
    assert!(o.status.success(), "{system}: {}", text(&o));
    let n = std::fs::read(dir.join("t.prg")).unwrap().len();
    let _ = std::fs::remove_dir_all(&dir);
    n
}
