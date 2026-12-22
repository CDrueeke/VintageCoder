// SPDX-License-Identifier: GPL-3.0-or-later
//! Funde aus dem Entwicklerhandbuch (0.5.0, dev#93 bis dev#96).
use std::path::PathBuf;
use vc_asm::{assemble, Options, Policy};
use vc_target::load_cpu;

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
/// (Code, Meldungsschlüssel) der Fehler; bei Erfolg die Bytes des ersten Segments
fn bau(cpu: &str, src: &str) -> Result<Vec<u8>, Vec<(String, String)>> {
    let c = load_cpu(&data(), cpu).unwrap();
    match assemble(&format!(".org $1000\n{src}\n"), &c, &Options::new("t.asm", Policy::Warn)) {
        Ok(o) => Ok(o.segments.first().map(|s| s.bytes.clone()).unwrap_or_default()),
        Err(d) => Err(d.iter().filter(|x| x.is_error()).map(|x| (x.code.to_string(), x.key.to_string())).collect()),
    }
}
fn fehler(code: &str, key: &str) -> Vec<(String, String)> { vec![(code.to_string(), key.to_string())] }

#[test]
fn eingebaute_funktionen_lassen_sich_nicht_ersetzen() {
    for name in ["align", "next", "Align", "NEXT", "sin", "min", "len", "range"] {
        let e = bau("6510", &format!(".function {name}(x) = x+1")).unwrap_err();
        assert_eq!(e, fehler("E204", "diag-asm-e204-builtin-function"), "{name}");
    }
    assert_eq!(bau("6510", " .byte 1\n .byte <align(4), <next(8)").unwrap(), [1, 4, 8]);
}

#[test]
fn anfuehrungszeichen_in_einer_zeichenkette_ist_e208() {
    for dir in [".byte", ".text", ".textnull", ".textlen", ".textshift", ".petscii", ".screencode", ".atascii", ".db"] {
        for arg in [r#""a""b""#, r#""a" "b""#, r#"""""#, r#""sag "hallo"""#] {
            let e = bau("6510", &format!(" {dir} {arg}")).unwrap_err();
            assert_eq!(e, fehler("E208", "diag-asm-e208-string-quote"), "{dir} {arg}");
        }
    }
    let e = assemble(".basicstub start, 10, \"a\"\"b\"\nstart: rts\n", &load_cpu(&data(), "6510").unwrap(), &Options::new("t.asm", Policy::Warn)).unwrap_err();
    assert_eq!(e.iter().filter(|x| x.is_error()).map(|x| x.key.to_string()).collect::<Vec<_>>(), ["diag-asm-e208-string-quote"]);
}

#[test]
fn gueltige_zeichenketten_bleiben() {
    assert_eq!(bau("6510", r#" .byte "a", "b""#).unwrap(), b"ab");
    assert_eq!(bau("6510", r#" .byte "a;b//c", "x,y" ; "k""#).unwrap(), b"a;b//cx,y");
    assert_eq!(bau("6510", r#" .byte "", "it's", '"', 34, "{""#).unwrap(), b"it's\"\"{");
    assert_eq!(bau("6510", r#" .text "a", "b""#).unwrap(), b"ab");
    assert_eq!(bau("6510", r#" .petscii "{$22}a{34}""#).unwrap(), [0x22, 0x41, 0x22]);
}

#[test]
fn q_ohne_q_register_ist_ein_gewoehnlicher_name() {
    for cpu in ["6510", "nmos6502", "8502", "7501", "sally"] {
        for (mn, key) in [("asl", "-acc"), ("lsr", "-acc"), ("rol", "-acc"), ("ror", "-acc"), ("lda", ""), ("inc", ""), ("jmp", "")] {
            let e = bau(cpu, &format!(" {mn} q")).unwrap_err();
            assert_eq!(e, fehler("E206", &format!("diag-asm-e206-q-register{key}")), "{cpu} {mn} q");
        }
    }
    assert_eq!(bau("6510", "q = $20\n asl q\n lsr q\n lda q").unwrap(), [0x06, 0x20, 0x46, 0x20, 0xA5, 0x20]);
    // Vorwärtsreferenz auf ein Label, Konstante als Variable, erzwungene Form
    assert_eq!(bau("6510", " rol q\n jmp q\nq: rts").unwrap(), [0x2E, 0x06, 0x10, 0x4C, 0x06, 0x10, 0x60]);
    assert_eq!(bau("6510", ".var q = $30\n ror q\n asl.a q").unwrap(), [0x66, 0x30, 0x0E, 0x30, 0x00]);
    // Namen unterscheiden Groß/klein; `a` bleibt das Register
    assert_eq!(bau("6510", "q = $20\n asl Q").unwrap_err(), fehler("E206", "diag-asm-e206-q-register-acc"));
    assert_eq!(bau("6510", " asl a\n asl").unwrap(), [0x0A, 0x0A]);
}

#[test]
fn q_auf_dem_45gs02_bleibt_register() {
    assert_eq!(bau("45gs02", "q = $20\n asl q\n aslq q").unwrap(), [0x0A, 0x42, 0x42, 0x0A]);
    assert_eq!(bau("45gs02", "q = $20\n lda q").unwrap_err(), fehler("E206", "diag-asm-e206-name-register"));
}

#[test]
fn doppeltes_medium_meldet_die_include_zeile() {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("funde_050_medium");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    for f in ["hero.vcsprite", "teil.asm"] { std::fs::write(d.join(f), "{}").unwrap(); }
    std::fs::write(d.join("teil.asm"), " nop\n.include \"hero.vcsprite\"\n").unwrap();
    std::fs::write(d.join("doppelt.inc"), "x: rts\n").unwrap();
    let mut o = Options::new(d.join("main.asm").to_string_lossy(), Policy::Allow);
    o.include_provider = Some(std::sync::Arc::new(|p: &std::path::Path| p.to_string_lossy().ends_with(".vcsprite").then(|| Ok("\nhero: .byte 1\nhero_ende:\n".to_string()))));
    let orte = |src: &str| -> Vec<(String, usize)> {
        let e = assemble(src, &load_cpu(&data(), "6510").unwrap(), &o).unwrap_err();
        assert!(e.iter().all(|x| x.code == "E204"), "{e:?}");
        e.iter().map(|x| (PathBuf::from(x.file.to_string()).file_name().unwrap().to_string_lossy().into_owned(), x.line)).collect()
    };
    let zweimal = |f: &str, l: usize| vec![(f.to_string(), l); 2];
    assert_eq!(orte(".org $1000\n.include \"hero.vcsprite\"\n nop\n.include \"hero.vcsprite\"\n"), zweimal("main.asm", 4));
    assert_eq!(orte(".org $1000\n.include \"hero.vcsprite\"\n.include \"teil.asm\"\n"), zweimal("teil.asm", 2));
    assert_eq!(orte(".org $1000\n.include \"hero.vcsprite\" as h\n.include \"hero.vcsprite\" as h\n"), zweimal("main.asm", 3));
    // gewöhnliche Dateien und eigene Zeilen zeigen weiter auf die Stelle der zweiten Definition
    assert_eq!(orte(".org $1000\n.include \"doppelt.inc\"\n.include \"doppelt.inc\"\n"), [("doppelt.inc".to_string(), 1)]);
    assert_eq!(orte(".org $1000\n.include \"hero.vcsprite\"\n nop\nhero: rts\n"), [("main.asm".to_string(), 4)]);
}

#[test]
fn mehrere_zeichenketten_bei_petscii_screencode_atascii() {
    for (dir, soll) in [(".petscii", [0x41u8, 0x42, 0x2C]), (".screencode", [0x01, 0x02, 0x2C]), (".screen", [0x01, 0x02, 0x2C]), (".atascii", [0x61, 0x62, 0x2C])] {
        // ein Komma in der Zeichenkette trennt nicht
        for arg in [r#""a","b",",""#, r#""a", "b", ",""#] {
            assert_eq!(bau("6510", &format!(" {dir} {arg}")).unwrap(), soll, "{dir} {arg}");
        }
        for arg in ["", r#""a","#, r#""a",13"#, r#""a",,"b""#, "abc"] {
            assert_eq!(bau("6510", &format!(" {dir} {arg}")).unwrap_err(), fehler("E208", "diag-asm-e208-string-expected"), "{dir} {arg}");
        }
        assert_eq!(bau("6510", &format!(r#" {dir} "x", "a""b""#)).unwrap_err(), fehler("E208", "diag-asm-e208-string-quote"), "{dir}");
    }
    assert_eq!(bau("6510", r#" .petscii "{clr}", "{down*2}""#).unwrap(), [0x93, 0x11, 0x11]);
}

#[test]
fn textdirektiven_ohne_argument_sind_e208() {
    // dev#102: auch die alten Namen und eine Zeile, die nur noch einen Kommentar trägt
    for dir in [".text", ".textnull", ".textlen", ".textshift", ".null", ".ptext", ".shift", ".TEXT"] {
        for arg in ["", "   ", " ; nichts", " // nichts"] {
            let e = bau("6510", &format!(" {dir}{arg}")).unwrap_err();
            assert_eq!(e, fehler("E208", "diag-asm-e208-strings-expected"), "{dir}{arg}");
        }
    }
    // eine leere Zeichenkette ist ein Argument
    assert_eq!(bau("6510", r#" .text """#).unwrap(), Vec::<u8>::new());
    assert_eq!(bau("6510", r#" .textnull """#).unwrap(), [0]);
    assert_eq!(bau("6510", r#" .textlen """#).unwrap(), [0]);
}
