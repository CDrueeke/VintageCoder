// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests des Assembler-Generators (`vc_ide::regcode::generate_asm`, Konzept Register-Designer Abschnitt 6 und 13):
//!
//! * **Beweis Wert → Code → Bytes → Wirkung:** der erzeugte Quelltext wird mit `vc-asm` für das Zielsystem übersetzt (die Registernamen `chip.reg` sind
//!   vordefiniert, kein `#include`), die Bytes laufen in einem kleinen 6502-Rechner; danach steht in jedem Register der erwartete Wert, fremde Bits
//!   sind erhalten, nicht genannte Register unberührt. Bytes und Takte der Meldung stimmen mit Übersetzung und Lauf überein.
//! * Prüfdateien je Chip und Variante unter `tests/golden/regcode/asm-<chip>-<variante>.txt` (neu schreiben nur mit `VC_UPDATE_GOLDEN=1`).
//! * Alle Felder aller Chips mit Bitfeldern (VIC-II, SID, CIA 1, CIA 2), jeder Feldwert, alle vier Varianten.
use std::path::PathBuf;
use vc_ide::chipmap::ChipMap;
use vc_ide::regcode::*;

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn golden(d: &str) -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/regcode").join(format!("asm-{d}.txt")) }

struct Env { map: ChipMap, cpu: vc_target::Cpu, tgt: vc_target::Target }
fn env() -> Env {
    let tgt = vc_target::load_target(&data(), "c64").unwrap();
    let cpu = vc_target::load_cpu(&data(), &tgt.cpu).unwrap();
    Env { map: ChipMap::load(&data(), "c64"), cpu, tgt }
}

fn w(e: &Env, label: &str, assign: &[(&str, u32)], full: Option<u8>) -> RegWrite { write_from_map(&e.map, label, assign, full).unwrap() }

const ORG: u16 = 0xC000;

/// Übersetzt Code (ein Unterprogramm oder Einzelzeilen, dann mit angehängtem `rts`) für das Zielsystem; liefert die Bytes ab `ORG`
fn assemble(e: &Env, code: &str, needs_rts: bool) -> Vec<u8> {
    let src = format!(".org ${ORG:04X}\n{code}\n{}", if needs_rts { "        rts\n" } else { "" });
    let mut o = vc_asm::Options::new("t.asm", vc_asm::Policy::Deny);
    o.predefined = vc_target::chip_symbols(&data(), &e.tgt).unwrap();
    let out = vc_asm::assemble(&src, &e.cpu, &o).unwrap_or_else(|d| panic!("{}\n{src}", d.iter().map(|x| format!("{}: {}", x.code, x.message)).collect::<Vec<_>>().join("\n")));
    assert!(out.warnings.is_empty(), "Warnungen: {:?}\n{src}", out.warnings.iter().map(|x| x.message.clone()).collect::<Vec<_>>());
    out.segments[0].bytes.clone()
}

/// Kleiner 6502-Rechner: nur die Befehle, die der Generator erzeugt. Liefert (Speicher, Takte ohne Seitenübergänge).
fn run(e: &Env, code: &[u8], mem: &mut [u8; 65536]) -> u32 {
    let (mut a, mut x, mut y, mut pc, mut cyc) = (0u8, 0u8, 0u8, ORG as usize, 0u32);
    for (i, b) in code.iter().enumerate() { mem[ORG as usize + i] = *b; }
    let end = ORG as usize + code.len();
    loop {
        let op = mem[pc];
        let o = e.cpu.by_opcode(op).unwrap_or_else(|| panic!("Opcode {op:02X}"));
        cyc += o.cycles as u32;
        let b1 = mem[pc + 1] as usize; let abs = b1 | (mem[pc + 2] as usize) << 8;
        let mut next = pc + o.bytes as usize;
        match op {
            0xA9 => a = b1 as u8, 0xAD => a = mem[abs], 0xA5 => a = mem[b1], 0xBD => a = mem[abs + x as usize],
            0xA2 => x = b1 as u8, 0xA0 => y = b1 as u8, 0xBC => y = mem[abs + x as usize],
            0x8D => mem[abs] = a, 0x85 => mem[b1] = a, 0x99 => mem[abs + y as usize] = a,
            0x29 => a &= b1 as u8, 0x09 => a |= b1 as u8,
            0xE8 => x = x.wrapping_add(1), 0xE0 => { /* Z-Flag unten */ }
            0xD0 => {
                // BNE: Z gesetzt, wenn X == Operand des vorigen CPX
                let cpx = mem[pc - 1] as u8; // Operand des unmittelbar vorangehenden CPX #n (zwei Bytes davor Opcode)
                if x != cpx { next = (pc as isize + 2 + (b1 as i8) as isize) as usize; cyc += 1; }
            }
            0x60 => return cyc,
            _ => panic!("Befehl {op:02X} ({}) nicht im Rechner", o.mnemonic),
        }
        pc = next;
        assert!(pc <= end + 1, "Lauf verlässt den Code");
    }
}

fn start_mem(seed: u32) -> Box<[u8; 65536]> {
    let mut m = Box::new([0u8; 65536]);
    let mut s = seed;
    for b in m.iter_mut() { s = s.wrapping_mul(1664525).wrapping_add(1013904223); *b = (s >> 24) as u8; }
    m
}

/// Erwarteter Wert eines Registers nach dem Code (unabhängig vom Generator berechnet)
fn expected(wr: &RegWrite, init: u8, keep_others: bool) -> u8 {
    let set = wr.value & wr.mask;
    if wr.mask == 0xFF { set }
    else if wr.rmw && wr.access != Access::W && keep_others { (init & !wr.mask) | set }
    else { set | (wr.default.unwrap_or(0) & !wr.mask) }
}

const VARIANTS: [(AsmVariant, &str); 4] = [(AsmVariant::Single, "einzeln"), (AsmVariant::Constants, "konstanten"), (AsmVariant::Table, "tabelle"), (AsmVariant::Routine, "routine")];

/// Erzeugt, übersetzt, führt aus und prüft die Wirkung; liefert die erzeugten Zeilen
fn prove(e: &Env, ws: &[RegWrite], o: &AsmOptions) -> Generated {
    let g = generate_asm(ws, &e.cpu, o);
    assert!(g.locked.is_empty());
    let text = g.text();
    let needs_rts = !matches!(o.variant, AsmVariant::Table | AsmVariant::Routine);
    let bytes = assemble(e, &text, needs_rts);
    assert_eq!((bytes.len() - needs_rts as usize) as u32, g.bytes, "Bytes laut Meldung\n{text}");
    for init_seed in [1u32, 7, 99] {
        let mut mem = start_mem(init_seed);
        let before = mem.clone();
        let cyc = run(e, &bytes, &mut mem);
        // erwartete Register (zwei Schreibvorgänge auf dasselbe Register gibt es in den Fällen nicht); alles andere bleibt, wie es war
        let mut want = before.clone();
        for wr in ws { if wr.mask != 0 && wr.access != Access::R { want[wr.addr as usize] = expected(wr, before[wr.addr as usize], o.keep_others); } }
        let code_end = ORG as usize + bytes.len();
        for (lo, hi) in [(0usize, ORG as usize), (code_end, 0x10000usize)] {
            if mem[lo..hi] != want[lo..hi] {
                let i = (lo..hi).find(|i| mem[*i] != want[*i]).unwrap();
                panic!("${i:04X}: erwartet {:#04x}, steht {:#04x}\n{text}", want[i], mem[i]);
            }
        }
        let cyc_no_rts = cyc - if needs_rts { 6 } else { 0 };
        assert_eq!(cyc_no_rts, g.cycles, "Takte laut Meldung\n{text}");
    }
    g
}

fn chip_cases(e: &Env, chip: &str) -> Vec<(&'static str, Vec<RegWrite>)> {
    match chip {
        "vic2" => vec![
            ("bit_setzen", vec![w(e, "vic2.ctrl1", &[("BMM", 1)], None)]),
            ("bit_loeschen", vec![w(e, "vic2.ctrl1", &[("BMM", 0)], None)]),
            ("setzen_und_loeschen", vec![w(e, "vic2.ctrl1", &[("BMM", 0), ("DEN", 1), ("YSCROLL", 3)], None)]),
            ("grafikmodus", vec![w(e, "vic2.ctrl1", &[("BMM", 1), ("DEN", 1), ("RSEL", 1), ("YSCROLL", 3)], None), w(e, "vic2.ctrl2", &[("MCM", 1)], None), w(e, "vic2.memptr", &[("VS", 1), ("CB", 4)], None)]),
            ("farben", vec![w(e, "vic2.border", &[], Some(6)), w(e, "vic2.bg0", &[], Some(0)), w(e, "vic2.bg1", &[], Some(1))]),
            ("sprites", vec![w(e, "vic2.spena", &[], Some(3)), w(e, "vic2.sp0x", &[], Some(100)), w(e, "vic2.sp0y", &[], Some(120)), w(e, "vic2.sp0col", &[], Some(1)), w(e, "vic2.spmc", &[("SP1", 1)], None)]),
            ("interrupt_quittieren", vec![w(e, "vic2.irq", &[("IRST", 1)], None), w(e, "vic2.irqen", &[("ERST", 1)], None), w(e, "vic2.raster", &[], Some(50))]),
        ],
        "sid" => vec![
            ("lautstaerke", vec![w(e, "sid.mode_vol", &[("VOL", 15)], None)]),
            ("filter", vec![w(e, "sid.mode_vol", &[("LP", 1), ("VOL", 15)], None), w(e, "sid.res_filt", &[("RES", 8), ("FILT1", 1)], None)]),
            ("stimme_1", vec![w(e, "sid.v1_ad", &[("ATTACK", 0), ("DECAY", 9)], None), w(e, "sid.v1_sr", &[("SUSTAIN", 0), ("RELEASE", 0)], None), w(e, "sid.v1_freq_lo", &[], Some(103)), w(e, "sid.v1_freq_hi", &[], Some(17)), w(e, "sid.v1_ctrl", &[("PULSE", 1), ("GATE", 1)], None)]),
            ("nur_gate", vec![w(e, "sid.v2_ctrl", &[("GATE", 0)], None)]),
        ],
        "cia1" => vec![
            ("timer_a", vec![w(e, "cia1.cra", &[("START", 1), ("RUNMODE", 1)], None), w(e, "cia1.ta_lo", &[], Some(0x25)), w(e, "cia1.ta_hi", &[], Some(0x40))]),
            ("interrupt_maske", vec![w(e, "cia1.icr", &[("SETCLR", 0), ("TA", 1)], None)]),
            ("ports", vec![w(e, "cia1.ddra", &[], Some(255)), w(e, "cia1.ddrb", &[], Some(0))]),
        ],
        "cia2" => vec![
            ("vic_bank_3", vec![w(e, "cia2.pra", &[("VICBANK", 0)], None)]),
            ("vic_bank_0", vec![w(e, "cia2.pra", &[("VICBANK", 3)], None)]),
            ("uhr_stunden", vec![w(e, "cia2.tod_hr", &[("PM", 1), ("HOUR", 9)], None)]),
        ],
        _ => unreachable!(),
    }
}

fn render(e: &Env, chip: &str, v: AsmVariant) -> String {
    let mut out = String::new();
    for (name, ws) in chip_cases(e, chip) {
        let o = AsmOptions { variant: v, ..Default::default() };
        let g = prove(e, &ws, &o);
        out.push_str(&format!("=== {name}\n{}", g.text()));
        for wn in &g.warnings { out.push_str(&format!("!! {wn}\n")); }
    }
    out
}

fn check_golden(chip: &str, v: AsmVariant, vname: &str) {
    let e = env();
    let got = render(&e, chip, v);
    let path = golden(&format!("{chip}-{vname}"));
    if std::env::var("VC_UPDATE_GOLDEN").is_ok() { std::fs::write(&path, &got).unwrap(); }
    let want = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("Sollwerte fehlen: {} (mit VC_UPDATE_GOLDEN=1 anlegen)", path.display()));
    assert_eq!(got, want, "Abweichung gegen {} (nach Prüfung mit VC_UPDATE_GOLDEN=1 übernehmen)", path.display());
}

macro_rules! golden_tests { ($($chip:ident),*) => { $(
    #[test] fn $chip() { for (v, n) in VARIANTS { check_golden(stringify!($chip), v, n); } }
)* } }
mod golden_je_chip { use super::*; golden_tests!(vic2, sid, cia1, cia2); }

#[test]
fn feste_bytes_einzeln() {
    let e = env();
    let o = AsmOptions { cycles: false, comments: false, ..Default::default() };
    // Beispiel aus dem Konzept: BMM DEN RSEL YSCROLL=3, ganzes Byte bestimmt -> lda #%00111011 / sta vic2.ctrl1 (nur bei ganzem Byte); hier mit Bit-Erhalt
    let g = generate_asm(&[w(&e, "vic2.ctrl1", &[], Some(0b0011_1011))], &e.cpu, &o);
    assert_eq!(g.lines, vec!["        lda #%00111011", "        sta vic2.ctrl1"]);
    assert_eq!(assemble(&e, &g.text(), true), vec![0xA9, 0x3B, 0x8D, 0x11, 0xD0, 0x60]);
    let g = generate_asm(&[w(&e, "vic2.ctrl1", &[("BMM", 1)], None)], &e.cpu, &o);
    assert_eq!(assemble(&e, &g.text(), false), vec![0xAD, 0x11, 0xD0, 0x09, 0x20, 0x8D, 0x11, 0xD0]);
    let g = generate_asm(&[w(&e, "vic2.ctrl1", &[("BMM", 0), ("DEN", 1)], None)], &e.cpu, &AsmOptions { numbers: Numbers::Hex, ..o.clone() });
    assert_eq!(g.lines, vec!["        lda vic2.ctrl1", "        and #$CF", "        ora #$10", "        sta vic2.ctrl1"]);
    // Hexadresse statt Namen: gleiche Bytes
    let n = generate_asm(&[w(&e, "vic2.border", &[], Some(14))], &e.cpu, &AsmOptions { names: false, numbers: Numbers::Decimal, ..o.clone() });
    assert_eq!(n.lines, vec!["        lda #14", "        sta $D020"]);
}

#[test]
fn zyklen_aus_der_cpu_beschreibung() {
    let e = env();
    let g = generate_asm(&[w(&e, "vic2.ctrl1", &[("BMM", 1)], None)], &e.cpu, &AsmOptions::default());
    // lda abs 4 + ora imm 2 + sta abs 4 = 10 Takte, 3 + 2 + 3 = 8 Bytes
    assert_eq!((g.bytes, g.cycles), (8, 10));
    assert!(g.lines.last().unwrap().contains("8 Bytes, 10 Takte"), "{:?}", g.lines.last());
}

#[test]
fn schreibregister_und_nebenwirkungen_werden_nicht_zurueckgelesen() {
    let e = env();
    let o = AsmOptions { cycles: false, comments: false, ..Default::default() };
    // SID: Schreibregister, Standardwert $00 aus dem Reset -> Absolutwert mit Warnung
    let g = generate_asm(&[w(&e, "sid.v1_ctrl", &[("GATE", 1)], None)], &e.cpu, &o);
    assert_eq!(g.lines, vec!["        lda #%00000001", "        sta sid.v1_ctrl"]);
    assert!(g.warnings.iter().any(|x| x.contains("sid.v1_ctrl") && x.contains("$00")), "{:?}", g.warnings);
    // VIC-II $D019: eine 1 löscht das Flag, nie lesen und zurückschreiben; Standardwert gibt es nicht -> 0
    let g = generate_asm(&[w(&e, "vic2.irq", &[("IRST", 1)], None)], &e.cpu, &o);
    assert_eq!(g.lines, vec!["        lda #%00000001", "        sta vic2.irq"]);
    assert!(g.warnings.len() == 1);
    // CIA ICR: Lesen löscht
    let g = generate_asm(&[w(&e, "cia1.icr", &[("SETCLR", 1), ("TA", 1)], None)], &e.cpu, &o);
    assert_eq!(g.lines[0], "        lda #%10000001");
    // Leseregister: kein Code
    let g = generate_asm(&[w(&e, "vic2.lpx", &[], Some(1))], &e.cpu, &o);
    assert!(g.lines.is_empty() && g.warnings.len() == 1);
}

#[test]
fn gesperrte_register_nur_mit_bestaetigung() {
    let e = env();
    let mut x = w(&e, "vic2.border", &[], Some(1)); x.lock = Some("Test".into());
    assert!(generate_asm(&[x.clone()], &e.cpu, &AsmOptions::default()).lines.is_empty());
    let g = generate_asm(&[x], &e.cpu, &AsmOptions { allow_locked: true, ..Default::default() });
    assert!(!g.lines.is_empty() && g.warnings[0].contains("Test"));
}

#[test]
fn alle_felder_aller_chips_alle_werte_alle_varianten() {
    let e = env();
    let mut n = 0;
    for chip in ["vic2", "sid", "cia1", "cia2"] {
        let c = vc_target::load_chip(&data(), chip).unwrap();
        for r in c.regs.iter().filter(|r| r.access != "r") {
            let label = format!("{chip}.{}", r.name);
            // jedes Feld, jeder Wert; für Register mit pair gelten die Schreib-Bitfelder in `bits`
            for b in &r.bits {
                for v in 0..(1u32 << b.width) {
                    let ws = vec![w(&e, &label, &[(b.name.as_str(), v)], None)];
                    for (variant, _) in VARIANTS { prove(&e, &ws, &AsmOptions { variant, ..Default::default() }); n += 1; }
                }
            }
            // ganzes Byte
            for v in [0u8, 0xFF, 0x55, 0xAA] {
                let ws = vec![w(&e, &label, &[], Some(v))];
                for (variant, _) in VARIANTS { prove(&e, &ws, &AsmOptions { variant, numbers: Numbers::Decimal, names: false, ..Default::default() }); n += 1; }
            }
        }
    }
    assert!(n > 2000, "{n}");
}

#[test]
fn mehrere_chips_in_der_tabellenform_und_ohne_erhalt() {
    let e = env();
    let ws = vec![w(&e, "vic2.border", &[], Some(2)), w(&e, "vic2.bg0", &[], Some(3)), w(&e, "sid.mode_vol", &[("VOL", 15)], None), w(&e, "vic2.ctrl1", &[("BMM", 1)], None)];
    let g = prove(&e, &ws, &AsmOptions { variant: AsmVariant::Table, ..Default::default() });
    let t = g.text();
    assert!(t.contains("set_registers_vic2_loop:") && t.contains("set_registers_sid_loop:") && t.contains("sta vic2.sp0x,y"), "{t}");
    // andere Bits nicht erhalten: Absolutwert, kein lda auf das Register
    let g = prove(&e, &ws[3..], &AsmOptions { keep_others: false, ..Default::default() });
    assert!(!g.text().contains("lda vic2.ctrl1"));
}

#[test]
fn assembler_kennt_chip_namen_ohne_include() {
    // Beleg zu Konzept Abschnitt 6: `chip.reg` sind vordefinierte Symbole des Zielsystems (vc_target::chip_symbols), kein #include nötig
    let e = env();
    assert_eq!(assemble(&e, "        sta cia2.pra\n        lda sid.potx", true), vec![0x8D, 0x00, 0xDD, 0xAD, 0x19, 0xD4, 0x60]);
}
