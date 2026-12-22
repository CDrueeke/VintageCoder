// SPDX-License-Identifier: GPL-3.0-or-later
//! Decoder des Spikes M0 gegen die gemessenen RAM-Bytes aus `tests/data/basicdbg` (läuft ohne Emulator).
#[path = "basicdbg/decoder.rs"]
mod decoder;
use decoder::{Rahmen, Wert};

fn daten(name: &str) -> serde_json::Value {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/basicdbg").join(name);
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}
fn bytes(v: &serde_json::Value) -> Vec<u8> {
    let s = v.as_str().unwrap();
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

#[test]
fn zahlen_hin_und_zurueck() {
    for v in [0.0, 1.0, -1.0, 3.5, -0.5, 1e10, -1e-30, 123456789.0, 0.1] {
        let p = decoder::mbf_pack(v).unwrap();
        assert!((decoder::mbf(&p) - v).abs() <= v.abs() * 1e-9, "{v}: {p:02x?}");
    }
    assert_eq!(decoder::mbf_pack(1.0).unwrap(), [0x81, 0, 0, 0, 0]);
    assert!(decoder::mbf_pack(1e40).is_none());
}

#[test]
fn variablen_und_felder_aus_den_messdaten() {
    let d = daten("c64_variablen.json");
    let z = decoder::Zeiger::lesen(&bytes(&d["zeiger"]));
    assert!(z.plausibel());
    let v = decoder::skalare(&bytes(&d["variablen"]));
    let f = decoder::felder(&bytes(&d["felder"]));
    let heap = bytes(&d["heap"]);
    let prog = bytes(&d["programm"]);
    let text = |w: &Wert| {
        let Wert::Text { len, ptr } = *w else { panic!("{w:?}") };
        let (b, ab) = if ptr >= z.fretop { (&heap, z.fretop) } else { (&prog, 0x0801) };
        String::from_utf8_lossy(&b[(ptr - ab) as usize..][..len as usize]).into_owned()
    };
    let var = |n: &str| v.iter().find(|x| x.0 == n).unwrap().1.clone();
    assert_eq!(var("A"), Wert::Zahl(5.0));
    assert_eq!(var("B%"), Wert::Ganz(-7));
    assert_eq!(var("XY%"), Wert::Ganz(32767));
    assert_eq!(var("AB"), Wert::Zahl(123456789.0));
    assert_eq!(var("Q"), Wert::Zahl(49.0));
    assert_eq!(var("FN SQ"), Wert::Funktion);
    assert_eq!(text(&var("C$")), "HALLO");
    assert_eq!(text(&var("G$")), "HALLO WELT");
    let feld = |n: &str| f.iter().find(|x| x.name == n).unwrap();
    assert_eq!(feld("M").dims, [3, 4]);
    for i in 0..3 { for j in 0..4 { assert_eq!(feld("M").wert(&[i, j]), &Wert::Zahl((i * 10 + j) as f64)); } }
    assert_eq!(feld("R").wert(&[1]), &Wert::Zahl(2.5));
    assert_eq!(feld("K%").dims, [2, 2, 2]);
    assert_eq!(feld("K%").wert(&[1, 0, 1]), &Wert::Ganz(101));
    assert_eq!(feld("K%").wert(&[0, 1, 1]), &Wert::Ganz(-11));
    assert_eq!(text(feld("S$").wert(&[2])), "HALLO!");
}

#[test]
fn stack_aus_den_messdaten() {
    let d = daten("c64_stack.json");
    for h in d["halte"].as_array().unwrap() {
        let sp = h["sp"].as_u64().unwrap() as u8;
        let mut seite = vec![0u8; sp as usize + 1];
        seite.extend(bytes(&h["stack"]));
        let r = decoder::rahmen(&seite, sp, h["ueberspringen"].as_u64().unwrap() as usize);
        let kurz: Vec<String> = r.iter().map(|r| match r {
            Rahmen::Gosub { zeile, .. } => format!("G{zeile}"),
            Rahmen::For { schritt, grenze, zeile, .. } => format!("F{zeile}:{grenze}:{schritt}"),
        }).collect();
        assert_eq!(kurz, ["G220", "G200", "G100", "F100:1:-2.5", "G20", "F10:2:1"]);
    }
}

#[test]
fn anweisungsstelle() {
    // "10 A=1:PRINT \":\":IF A THEN B=2" als Token; die `:` in der Zeichenkette trennt nicht
    let z = decoder::Zeile { addr: 0x0801, nr: 10, tokens: b"A\xb21:\x99\":\":\x8bA\xa7B\xb22".to_vec() };
    assert_eq!(decoder::trenner(&z.tokens), [3, 8]);
    let s = decoder::stelle(&z, 0x0805 + 12).unwrap();
    assert_eq!((s.anweisung, s.nach_then), (2, 1));
    assert!(decoder::stelle(&z, 0x0200).is_none());
}

#[test]
fn pruefsumme() { assert_eq!(decoder::crc32(b"123456789"), 0xCBF4_3926); }
