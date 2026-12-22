// SPDX-License-Identifier: GPL-3.0-or-later
//! `B202`: Großbuchstaben in Zeichenketten (dev#51): wo gewarnt wird, was die Warnung aufhebt, und dass kein mitgeliefertes Beispiel sie auslöst.
use std::path::{Path, PathBuf};
use vc_basic::charset::{check, find, switches};
use vc_basic::check::CheckOptions;
use vc_basic::Dialect;

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }
fn v2() -> Dialect { Dialect::load(&root().join("data"), "cbm_v2").unwrap() }
fn warns(src: &str, system: &str) -> Vec<(usize, usize, usize)> {
    check(src, "a.bas", &v2(), &CheckOptions::default(), Some(system)).iter().map(|d| (d.line, d.range.col, d.range.end_col)).collect()
}

#[test]
fn warnt_je_zeichenkette_mit_grossbuchstaben() {
    assert_eq!(warns("10 print \"Hallo\";\"du\";\"DU\"\n", "c64"), vec![(1, 10, 17), (1, 23, 27)]);
    // offen, in DATA und hinter einem `#define` aufgelöst
    assert_eq!(warns("print \"Ab\n20 data \"Xy\",1\n", "c64").len(), 2);
    // Befehle, Namen, Kommentare und {Angaben} zählen nicht
    assert!(warns("10 PRINT A$ : REM \"Text\"\n; \"Text\"\n20 print \"{CLR}{Down*3}hallo 1!\"\n", "c64").is_empty());
}

#[test]
fn nur_wo_der_startzeichensatz_gross_grafik_ist() {
    for s in ["c64", "c128", "vic20", "plus4", "c16"] { assert_eq!(warns("print \"A\"\n", s).len(), 1, "{s}"); }
    for s in ["pet", "mega65", "atari8"] { assert!(warns("print \"A\"\n", s).is_empty(), "{s}"); }
}

#[test]
fn abschaltbar() {
    let o = |disabled: &[&str], off| CheckOptions { disabled: disabled.iter().map(|s| s.to_string()).collect(), off };
    for o in [o(&["b202"], false), o(&[], true)] { assert!(check("print \"A\"\n", "a.bas", &v2(), &o, Some("c64")).is_empty()); }
}

#[test]
fn umschalten_hebt_die_warnung_auf() {
    let an = |src: &str, system: &str| switches(src, &v2(), system);
    for src in ["print \"{lower}Hallo\"", "print \"{$0e}\"", "print \"{14}\"", "10 print chr$(14)", "PRINT CHR$ ( 14 );", "poke 53272,23", "POKE $D018, 23", "10 v=53248:poke v+24,23", "a=53272\npoke a,peek(a) or 2"] {
        assert!(an(src, "c64"), "{src}");
    }
    assert!(an("poke 36869,242", "vic20"));
    assert!(an("poke 65299,212", "plus4") && an("poke 65299,212", "c16"));
    assert!(an("poke 2604,23", "c128"));
    assert!(an("#include \"a.vcchar\" loader", "c64"));
    for (src, system) in [("print \"{upper}{clr}\"", "c64"), ("print chr$(147);chr$(142)", "c64"), ("poke 53280,0:poke 53269,1", "c64"), ("poke 36879,8", "vic20"), ("rem print chr$(14)", "c64"), ("print \"chr$(14)\"", "c64"), ("poke 36869,242", "c64"), ("#include \"a.vcsprite\" loader", "c64")] {
        assert!(!an(src, system), "{system}: {src}");
    }
    assert!(warns("print chr$(14)\nprint \"Hallo\"", "c64").is_empty());
}

fn sammle(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() { if e.file_name() != "build" { sammle(&p, out); } }
        else if p.extension().map_or(false, |x| x == "bas" || x == "lst") { out.push(p); }
    }
}

#[test]
fn kein_mitgeliefertes_beispiel_warnt() {
    let mut dateien = vec![];
    for d in ["examples", "data/templates", "testdata/beispiele", "tools/paket-vorlagen"] { sammle(&root().join(d), &mut dateien); }
    assert!(dateien.len() >= 40, "{}", dateien.len());
    let mut funde = vec![];
    for p in dateien {
        // Atari hat einen anderen Zeichensatz; sonst die strengste Prüfung (C64)
        if p.to_string_lossy().contains("atari") { continue; }
        let text = std::fs::read_to_string(&p).unwrap();
        if switches(&text, &v2(), "c64") { continue; }
        for d in find(&text, &p.to_string_lossy(), "c64") { funde.push(format!("{}:{}", d.file, d.line)); }
    }
    assert!(funde.is_empty(), "{}", funde.join("\n"));
}
