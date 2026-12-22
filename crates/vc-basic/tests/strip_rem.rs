// SPDX-License-Identifier: GPL-3.0-or-later
//! Build-Option „REM weglassen“ (dev#111): kleinere Programme, unveränderte Sprünge.
use std::path::{Path, PathBuf};
use vc_basic::{atari::AtariDialect, compile_plain_atari, compile_plain_cbm, Dialect, PlainOptions};

fn data() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data") }

fn cbm(id: &str, src: &str) -> vc_basic::PlainCbm {
    let d = Dialect::load(&data(), id).unwrap();
    let mut o = PlainOptions::new("t.bas", 63999); o.strip_rem = true;
    compile_plain_cbm(src, &d, &o, d.load_addr).unwrap()
}
fn atari(id: &str, src: &str) -> vc_basic::PlainAtari {
    let d = AtariDialect::load(&data(), id).unwrap();
    let mut o = PlainOptions::new("t.bas", 32767); o.strip_rem = true;
    compile_plain_atari(src, &d, &o).unwrap()
}
fn zeilen(listing: &str) -> Vec<String> { listing.split(['\n', '\u{9b}']).map(|l| l.trim().to_lowercase()).filter(|l| !l.is_empty()).collect() }

#[test]
fn commodore_entfernt_reine_rem_zeilen_und_rem_am_ende() {
    let r = cbm("cbm_v2", "10 rem kopf\n20 a=1:rem eins\n30 print \"rem: x\" : rem y\n40 data rem,a:rem z\n50 ::rem\n60 end\n");
    assert_eq!(zeilen(&r.listing), ["20 a=1", "30 print \"rem: x\"", "40 data rem,a", "60 end"]);
    // die Zuordnung Textzeile → BASIC-Zeile (Debugger) bleibt
    assert_eq!(r.zeilen, [(20, 2), (30, 3), (40, 4), (60, 6)]);
}

#[test]
fn commodore_sprungziele_bleiben_als_leeres_rem() {
    let src = "10 goto 100\n20 gosub200\n30 if a then 300\n40 on a goto 400,500\n50 go to 600\n60 if a then rem nichts\n70 run700\n100 rem ziel\n200 rem\n300 rem c\n400 rem d\n500 rem e\n600 rem f\n650 rem weg\n700 rem g\n";
    let r = cbm("cbm_v2", src);
    assert_eq!(zeilen(&r.listing), ["10 goto 100", "20 gosub200", "30 if a then 300", "40 on a goto 400,500", "50 go to 600", "60 if a then rem", "70 run700", "100 rem", "200 rem", "300 rem", "400 rem", "500 rem", "600 rem", "700 rem"]);
}

#[test]
fn neuere_commodore_dialekte() {
    let r = cbm("basic7", "10 trap 100\n20 restore 200\n30 if a then 40:else 300\n40 collision 1,400\n50 resume 500\n60 end\n100 rem\n200 rem\n300 rem\n400 rem\n500 rem\n600 rem weg\n");
    let z = zeilen(&r.listing);
    for n in ["100 rem", "200 rem", "300 rem", "400 rem", "500 rem"] { assert!(z.iter().any(|x| x == n), "{n}: {z:?}"); }
    assert!(!z.iter().any(|x| x.starts_with("600")), "{z:?}");
}

#[test]
fn labels_modus_und_lange_namen() {
    let r = cbm("cbm_v2", "rem spiel\n@start:\nrem schleife\npunkte = punkte + 1 : rem zaehlen\ngoto @start\n@ungenutzt:\nrem ende\n");
    let z = zeilen(&r.listing);
    assert_eq!(z.len(), 3, "{z:?}");
    assert!(z[0].ends_with(" rem") && z[1].ends_with("=pu+1") || z[1].contains('='), "{z:?}");
    assert!(z[2].contains("goto"), "{z:?}");
    let ziel: u32 = z[2].split("goto").nth(1).unwrap().trim().parse().unwrap();
    assert!(r.zeilen.iter().any(|x| x.0 == ziel), "Sprungziel gibt es noch: {z:?}");
    assert!(r.labels.iter().all(|l| r.zeilen.iter().any(|x| x.0 == l.1)), "{:?}", r.labels);
}

#[test]
fn ohne_option_bleibt_alles() {
    let d = Dialect::load(&data(), "cbm_v2").unwrap();
    let src = "10 rem kopf\n20 end\n";
    let r = compile_plain_cbm(src, &d, &PlainOptions::new("t.bas", 63999), d.load_addr).unwrap();
    assert_eq!(zeilen(&r.listing), ["10 rem kopf", "20 end"]);
    let k = cbm("cbm_v2", src);
    assert!(k.prg.len() < r.prg.len());
}

#[test]
fn atari_formen_und_abkuerzungen() {
    let r = atari("atari_basic", "10 REM kopf\n20 R. punkt\n30 A=1:R. eins\n40 PRINT \"REM:.\":REM x\n50 DATA REM,.\n60 IF A THEN REM y\n70 PREMIUM=1\n80 G.100\n100 REM ziel\n110 REM weg\n");
    let z = zeilen(&r.listing);
    assert_eq!(z, ["30 a=1", "40 print \"rem:.\"", "50 data rem,.", "60 if a then rem", "70 premium=1", "80 goto 100", "100 rem"], "{z:?}");
    assert_eq!(r.zeilen.iter().map(|x| x.0).collect::<Vec<_>>(), [30, 40, 50, 60, 70, 80, 100]);
}

#[test]
fn atari_berechnete_ziele_behalten_alle_rem_zeilen() {
    let r = atari("atari_basic", "10 X=10\n20 GOTO X*10\n100 REM a\n200 REM b\n");
    assert_eq!(zeilen(&r.listing), ["10 x=10", "20 goto x*10", "100 rem", "200 rem"]);
    let r = atari("atari_basic", "10 RESTORE \n20 TRAP 40000\n100 REM a\n");
    assert_eq!(zeilen(&r.listing).len(), 2, "literale Ziele: {:?}", zeilen(&r.listing));
}

#[test]
fn turbo_kommentarzeilen() {
    let r = atari("turbo_basic_xl", "10 -- kopf\n20 PRINT 1 : . x\n30 GOTO 40\n40 -- ziel\n50 ' weg\n");
    let z = zeilen(&r.listing);
    assert_eq!(z.len(), 3, "{z:?}");
    assert!(z[2].starts_with("40 --"), "{z:?}");
}

#[test]
fn programm_nur_aus_rem() {
    let r = cbm("cbm_v2", "10 rem a\n20 rem b\n");
    assert!(r.zeilen.is_empty() && r.prg.len() >= 2);
    let a = atari("atari_basic", "10 REM a\n");
    assert!(a.zeilen.is_empty());
}
