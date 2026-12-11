// SPDX-License-Identifier: GPL-3.0-or-later
//! Veraltete Direktiven-Namen (`deprecated` in `data/asm/directives.json`): ohne Wunsch still und byte-gleich, mit `warn_deprecated` die Warnung W222.
use std::path::PathBuf;
use vc_asm::{assemble, directives, to_prg, Options, Output, Policy};

fn lauf(src: &str, warn: bool, no_warn: &[&str]) -> Output {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let cpu = vc_target::load_cpu(&data, "6510").unwrap();
    let mut o = Options::new("t.asm", Policy::Warn);
    o.warn_deprecated = warn;
    o.no_warn = no_warn.iter().map(|s| s.to_string()).collect();
    assemble(src, &cpu, &o).unwrap_or_else(|d| panic!("{d:?}"))
}

fn w222(o: &Output) -> Vec<(usize, String)> { o.warnings.iter().filter(|w| w.code == "W222").map(|w| (w.line, w.message.clone())).collect() }

#[test]
fn liste_der_veralteten_namen() {
    let mut alle: Vec<(&str, &str)> = vec![];
    for d in directives::table() {
        for (alt, neu) in &d.deprecated {
            assert!(d.aliases.contains(alt) || d.end_aliases.contains(alt), "{alt} ist kein Alias von {}", d.name);
            let ziel = neu.split_whitespace().next().unwrap();
            assert_eq!(directives::canonical(ziel), Some(ziel), "{alt}: Ersatz {neu} ist nicht kanonisch");
            alle.push((alt, neu));
        }
    }
    alle.sort();
    let namen: Vec<&str> = alle.iter().map(|x| x.0).collect();
    assert_eq!(namen, [".dbyt", ".endpseudopc", ".lohifill", ".long", ".null", ".page", ".pseudopc", ".ptext", ".realpc", ".rta", ".screen", ".shift"]);
    // gleichwertige Schreibweisen sind nicht veraltet
    for a in [".db", ".dw", ".addr", ".equ", ".next", "=", "*=", "{", "}", "#include"] { assert_eq!(directives::deprecation(a), None, "{a}"); }
}

const ALT: &str = ".org $1000\n.pseudopc $0300\n.endpseudopc\n.pseudopc $0300\n.realpc\nziel: .rta ziel\n.lohifill 2, 1\n.screen \"a\"\n.null \"a\"\n.ptext \"a\"\n.shift \"a\"\n.dbyt 1\n.long 1\n.page\n.db 1\n.dw 2\n.for i = 0, i < 2, i += 1\n.DBYT i\n.next\n.struct s\n f .long\n.endstruct\n";

#[test]
fn ohne_wunsch_keine_meldung_und_gleiche_bytes() {
    let still = lauf(ALT, false, &[]);
    assert!(still.warnings.is_empty(), "{:?}", still.warnings);
    let laut = lauf(ALT, true, &[]);
    assert_eq!(to_prg(&still).unwrap(), to_prg(&laut).unwrap());
    let gefiltert = lauf(ALT, true, &["w222"]);
    assert!(gefiltert.warnings.is_empty(), "{:?}", gefiltert.warnings);
}

#[test]
fn mit_wunsch_je_stelle_eine_warnung() {
    let w = w222(&lauf(ALT, true, &[]));
    let zeilen: Vec<usize> = w.iter().map(|x| x.0).collect();
    assert_eq!(zeilen, [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 18, 21], "{w:?}");
    assert!(w[4].1.contains(".rta") && w[4].1.contains(".retaddr"), "{}", w[4].1);
    assert!(w.iter().any(|x| x.0 == 14 && x.1.contains(".align n, skip")));
    // Makros melden die Zeile im Rumpf (einmal), nicht benutzte Makros und abgeschaltete Zweige nichts
    let m = ".org $1000\n.macro m()\n .dbyt 1\n.endmacro\n.macro nie()\n .rta 1\n.endmacro\n m()\n m()\n.if 0\n .null \"a\"\n.endif\n";
    assert_eq!(w222(&lauf(m, true, &[])).iter().map(|x| x.0).collect::<Vec<_>>(), [3]);
}
