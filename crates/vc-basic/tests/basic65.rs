// SPDX-License-Identifier: GPL-3.0-or-later
use std::path::PathBuf;
use vc_basic::{compile, parse_prg, to_classic_text, Dialect, Options};

/// Ordner mit den (nicht im Repository liegenden) `.sbas`-Beispielen: Umgebungsvariable `VC_SBAS_EXAMPLES`; ohne sie überspringen sich die Tests
fn sbas_dir() -> PathBuf { std::env::var("VC_SBAS_EXAMPLES").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("/nicht-gesetzt")) }

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn fixture(n: &str) -> Vec<u8> { std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(n)).unwrap() }

#[test]
fn dialect_has_prefix_tokens() {
    let d = Dialect::load(&data(), "basic65").unwrap();
    assert_eq!(d.load_addr, 0x2001);
    assert_eq!(d.token_bytes("END"), Some(vec![0x80])); assert_eq!(d.token_bytes("BORDER"), Some(vec![0xFE, 0x3C])); assert_eq!(d.token_bytes("POT"), Some(vec![0xCE, 0x02]));
    assert_eq!(d.token_bytes("~"), Some(vec![0xFF]));
    assert_eq!(d.keyword_at(&[0xFE, 0x3C, 0x20], 0), Some(("BORDER", 2)));
    assert_eq!(d.keyword_at(&[0x99], 0), Some(("PRINT", 1)));
}

/// Byte für Byte wie `petcat -w65` (VICE 3.10): längster Treffer gewinnt (FOREGROUND statt FOR + EGROUND), Präfix-Tokens $CE/$FE
#[test]
fn classic_tokenizer_matches_petcat_w65() {
    let d = Dialect::load(&data(), "basic65").unwrap();
    let text = String::from_utf8(fixture("basic65_sample.bas")).unwrap();
    let lines = vc_basic::tokenize_text(&text, &d, "t.bas").unwrap();
    let prg = vc_basic::build_prg(&lines, d.load_addr);
    assert_eq!(prg, fixture("basic65_sample.prg"));
    // und zurück
    let back = to_classic_text(&parse_prg(&prg).unwrap(), &d);
    assert!(back.contains("10 border 6:background 0:foreground 1") && back.contains("50 dopen#1,\"daten\",w:print#1,\"x\":dclose#1") && back.contains("90 dma 0,1,2,3:vsync 100"), "{back}");
}

#[test]
fn structured_basic65_compiles() {
    let d = Dialect::load(&data(), "basic65").unwrap();
    let example = sbas_dir().join("examples/mega65/hello_basic/hello.sbas");
    if !example.is_file() { eprintln!("übersprungen: Beispiel nicht vorhanden"); return; }
    let src = std::fs::read_to_string(&example).unwrap();
    let c = compile(&src, &d, &Options::new("hello.sbas")).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(&c.prg[..2], &[0x01, 0x20]);
    let text = to_classic_text(&parse_prg(&c.prg).unwrap(), &d);
    assert!(text.contains("border6") && text.contains("background0") && text.contains("foreground1") && text.contains("vsync100"), "{text}");
}

/// C128 (BASIC 7.0, Ladeadresse $1C01) und Plus/4 (BASIC 3.5, $1001): byte-identisch zu `petcat -w70` bzw. `-w3`
#[test]
fn classic_tokenizer_matches_petcat_for_basic7_and_basic35() {
    for (id, load, name) in [("basic7", 0x1c01u16, "basic7_sample"), ("basic35", 0x1001, "basic35_sample")] {
        let d = Dialect::load(&data(), id).unwrap();
        assert_eq!(d.load_addr, load, "{id}");
        let text = String::from_utf8(fixture(&format!("{name}.bas"))).unwrap();
        let lines = vc_basic::tokenize_text(&text, &d, "t.bas").unwrap();
        assert_eq!(vc_basic::build_prg(&lines, d.load_addr), fixture(&format!("{name}.prg")), "{id}");
    }
}

/// `SETBIT`/`CLRBIT` sind im ROM `SET BIT`/`CLR BIT` (zwei Token, mit oder ohne Leerzeichen): mit und ohne `#longnames` dieselben Bytes,
/// nie eine Variable (Rückmeldung eines Anwenders, 2026-12-09)
#[test]
fn setbit_und_clrbit_sind_zwei_token_auch_mit_longnames() {
    let d = Dialect::load(&data(), "basic65").unwrap();
    let bytes = |src: &str| vc_basic::build_prg(&vc_basic::tokenize_text(src, &d, "t.bas").unwrap(), d.load_addr);
    let ohne = bytes("10 setbit 251,7\n20 clrbit 251,7\n30 set bit 251,7\n40 clr bit 251,7\n");
    let rest = &ohne[2..];
    assert!(rest.windows(4).any(|w| w == [0xFE, 0x2D, 0xFE, 0x4E]), "SET BIT = $FE2D $FE4E: {ohne:02X?}");
    assert!(rest.windows(3).any(|w| w == [0x9C, 0xFE, 0x4E]), "CLR BIT = $9C $FE4E: {ohne:02X?}");
    // `#longnames`: dieselben Token, keine Umbenennung, keine Warnung
    let r = vc_basic::longnames::rename("10 setbit 251,7\n20 clrbit 251,7\n30 chardef 1,1,2,3\n40 go64\n", vc_basic::longnames::Target::Cbm(&d), "t.bas").unwrap();
    assert!(r.names.is_empty(), "nichts umbenannt: {:?}", r.names.iter().map(|n| n.line()).collect::<Vec<_>>());
    assert!(r.warnings.iter().all(|w| w.code != "B179"), "{:?}", r.warnings);
    assert_eq!(r.text, "10 setbit 251,7\n20 clrbit 251,7\n30 chardef 1,1,2,3\n40 go64\n");
}

/// Wörter, die petcat 3.10 nicht kennt, das MEGA65-ROM aber (Tokentabellen des ROM 920413, vom Anwender #26 gemeldet)
#[test]
fn rom_woerter_decbin_strbin_turbo() {
    let d = Dialect::load(&data(), "basic65").unwrap();
    assert_eq!(d.token_bytes("DECBIN"), Some(vec![0xCE, 0x11]));
    assert_eq!(d.token_bytes("STRBIN$"), Some(vec![0xCE, 0x12]));
    assert_eq!(d.token_bytes("TURBO"), Some(vec![0xFE, 0x38]));
    let lines = vc_basic::tokenize_text("10 a=decbin(\"101\"):b$=strbin$(5):turbo\n", &d, "t.bas").unwrap();
    let back = to_classic_text(&parse_prg(&vc_basic::build_prg(&lines, d.load_addr)).unwrap(), &d);
    assert!(back.contains("decbin(") && back.contains("strbin$(") && back.contains("turbo"), "{back}");
}

/// Neue Funktionen der ROM-Beta 920423 (Schlüsselworttabelle ab $CE13; die Tabelle bis STRBIN$ ist mit 920413 gleich)
#[test]
fn rom_beta_920423_funktionen() {
    let d = Dialect::load(&data(), "basic65").unwrap();
    for (w, c) in [("HASBIT", 0x13u8), ("RPT$", 0x14), ("RDISK", 0x15), ("LOG2", 0x16), ("RSPRSYS", 0x17)] { assert_eq!(d.token_bytes(w), Some(vec![0xCE, c]), "{w}"); }
    let lines = vc_basic::tokenize_text("10 if hasbit(251,7) then print log2(8)\n", &d, "t.bas").unwrap();
    let back = to_classic_text(&parse_prg(&vc_basic::build_prg(&lines, d.load_addr)).unwrap(), &d);
    assert!(back.contains("hasbit(251,7)") && back.contains("log2(8)"), "{back}");
}
