// SPDX-License-Identifier: GPL-3.0-or-later
//! W219 (Q-Lint): X, Y oder Z als Index oder Zähler nach `ldq`, bevor sie neu gesetzt wurden. Nur Warnung, konservativ innerhalb des Blocks hinter dem `ldq`.
use std::path::PathBuf;
use vc_asm::{assemble, Options, Policy};
use vc_target::load_cpu;

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
/// Warnungen als (Code, Zeile des Quelltexts ohne die erste Zeile `.org`)
fn warnungen(src: &str) -> Vec<(String, usize)> {
    let cpu = load_cpu(&data(), "45gs02").unwrap();
    let out = assemble(&format!(".org $2000\n{src}\n"), &cpu, &Options::new("t.asm", Policy::Deny)).unwrap_or_else(|e| panic!("{src}: {e:?}"));
    out.warnings.iter().map(|w| (w.code.to_string(), w.line - 1)).collect()
}
fn leer() -> Vec<usize> { vec![] }
fn w219(src: &str) -> Vec<usize> { warnungen(src).into_iter().filter(|(c, _)| c == "W219").map(|(_, l)| l).collect() }

#[test]
fn index_und_zaehler_nach_ldq_warnen() {
    assert_eq!(w219("ldq $10\ninx"), vec![2usize]);
    assert_eq!(w219("ldq $10\ndex"), vec![2usize]);
    assert_eq!(w219("ldq $10\ncpx #8"), vec![2usize]);
    assert_eq!(w219("ldq $10\nlda tab,x\ntab: .byte 0"), vec![2usize]);
    assert_eq!(w219("ldq $10\nsta tab,y\ntab: .byte 0"), vec![2usize]);
    assert_eq!(w219("ldq $10\nlda ($30),z"), vec![2usize]);
    assert_eq!(w219("ldq $10\nlda ($30),y"), vec![2usize]);
    assert_eq!(w219("ldq $10\nlda [$30],z"), vec![2usize]);
    assert_eq!(w219("ldq $10\ninz"), vec![2usize]);
}

#[test]
fn je_register_nur_eine_warnung_und_nach_dem_setzen_keine() {
    assert_eq!(w219("ldq $10\ninx\ninx\ncpx #3"), vec![2usize], "X: nur die erste Verwendung");
    assert_eq!(w219("ldq $10\nldx #0\ninx"), leer(), "ldx setzt X neu");
    assert_eq!(w219("ldq $10\ntax\ninx"), leer(), "tax setzt X neu");
    assert_eq!(w219("ldq $10\nldy #0\nlda tab,y\ntab: .byte 0"), leer(), "ldy setzt Y neu");
    assert_eq!(w219("ldq $10\nldz #0\nlda ($30),z"), leer());
    assert_eq!(w219("ldq $10\ninx\nldy #1\nlda tab,y\niny\ntab: .byte 0"), vec![2usize], "X gewarnt, Y neu gesetzt");
    assert_eq!(w219("ldq $10\nldy tab,x\ntab: .byte 0"), vec![2usize], "ldy tab,x liest X (Warnung) und setzt Y neu (keine zweite)");
}

#[test]
fn lesende_zugriffe_zum_herausholen_der_bytes_warnen_nicht() {
    assert_eq!(w219("ldq $10\nstx $20\nsty $21\nstz $22\nsta $23\ntxa\ntya"), leer());
    assert_eq!(w219("ldq $10\nstq $20"), leer());
    assert_eq!(w219("ldq $10\nadcq $14\nstq $18"), leer());
}

#[test]
fn block_ende_bei_label_sprung_aufruf_rueckkehr_direktive_und_makro() {
    assert_eq!(w219("ldq $10\nlabel:\ninx"), leer(), "Label beendet den Block");
    assert_eq!(w219("ldq $10\nbne ziel\ninx\nziel: rts"), leer(), "bedingter Sprung beendet den Block");
    assert_eq!(w219("ldq $10\njsr ziel\ninx\nziel: rts"), leer());
    assert_eq!(w219("ldq $10\njmp ziel\ninx\nziel: rts"), leer());
    assert_eq!(w219("ldq $10\nrts\ninx"), leer());
    assert_eq!(w219("ldq $10\n.byte 1\ninx"), leer(), "Direktive beendet den Block");
    assert_eq!(w219(".macro m\n nop\n.endmacro\nldq $10\nm\ninx"), leer(), "Makroaufruf beendet den Block");
}

#[test]
fn ohne_ldq_keine_warnung_und_nur_warnung_nie_fehler() {
    assert_eq!(w219("ldx #0\ninx\nlda tab,x\ntab: .byte 0"), leer());
    let ws = warnungen("ldq $10\ninx");
    assert_eq!(ws, [("W219".to_string(), 2)]);
}
