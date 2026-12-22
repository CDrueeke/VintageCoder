// SPDX-License-Identifier: GPL-3.0-or-later
//! Spike M0, Messung 5: Variablen, Felder, Texte, `DEF FN` und Stack-Einträge lesen (Orakel: Bildschirmausgabe des Programms) und
//! Variablen schreiben. Nur mit `VC_EMU_TESTS=1`; mit `VC_M0_SCHREIBEN=1` werden die gelesenen RAM-Bytes als Testdaten für
//! `basicdbg_decoder` abgelegt (nur RAM der eigenen Testprogramme, kein ROM).
#[path = "basicdbg/decoder.rs"]
mod decoder;
#[path = "basicdbg/mon.rs"]
mod mon;
use decoder::{Rahmen, Wert, Zeiger};
use mon::Mon;
use std::time::Duration;

const ORT: u16 = 0xA7ED;
const ALT: u16 = 0xA7E4;

fn zeile_ist(nr: u16) -> String { format!("(@cpu:$39 == ${:x}) && (@cpu:$3a == ${:x})", nr & 0xFF, nr >> 8) }

fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }

fn ablegen(name: &str, inhalt: serde_json::Value) {
    if std::env::var("VC_M0_SCHREIBEN").is_err() { return; }
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/basicdbg").join(name);
    std::fs::write(p, serde_json::to_string_pretty(&inhalt).unwrap() + "\n").unwrap();
}

fn vorbereiten(quelle: &str) -> Mon {
    let mut m = Mon::start(&[]);
    m.hochfahren();
    m.schreiben(0xC000, &[0x60]);
    m.laden(&mon::prg(quelle));
    m
}

const VARIABLEN: &str = r#"10 A=5:B%=-7:C$="hallo":D=-3.14159265:E=1E10:F=2.5E-20
20 G$=C$+" welt":AB=123456789:XY%=32767:N$="":Z=0
30 DIM R(3):R(1)=2.5:R(3)=-1
40 DIM M(2,3):FOR I=0 TO 2:FOR J=0 TO 3:M(I,J)=I*10+J:NEXT J,I
50 DIM S$(2):S$(0)="null":S$(2)=C$+"!"
60 DIM K%(1,1,1):K%(1,0,1)=101:K%(0,1,1)=-11
70 DEF FN SQ(X)=X*X:Q=FN SQ(7):H=.1:L=-1E-30
80 Y=FRE(0):PRINT CHR$(147);
90 PRINT A:PRINT B%:PRINT C$:PRINT D:PRINT E:PRINT F
100 PRINT G$:PRINT AB:PRINT XY%:PRINT Z:PRINT Q:PRINT H:PRINT L
110 PRINT R(1);R(3):PRINT M(0,0);M(2,1);M(1,3):PRINT S$(0);"/";S$(2):PRINT K%(1,0,1);K%(0,1,1)
900 REM
910 Y=FRE(0):PRINT CHR$(147);
920 PRINT A:PRINT B%:PRINT C$:PRINT D:PRINT R(3):PRINT M(2,1):PRINT S$(2):PRINT LEN(C$)
930 SYS 49152
"#;

struct Speicher { z: Zeiger, skalare: Vec<(String, Wert, usize)>, felder: Vec<decoder::Feld>, roh: Vec<u8> }

fn lesen(m: &mut Mon) -> Speicher {
    let roh = m.lesen(0x2B, 14);
    let z = Zeiger::lesen(&roh);
    assert!(z.plausibel(), "{z:?}");
    let v = m.lesen(z.vartab, (z.arytab - z.vartab) as usize);
    let f = m.lesen(z.arytab, (z.strend - z.arytab) as usize);
    Speicher { z, skalare: decoder::skalare(&v), felder: decoder::felder(&f), roh }
}

fn text(m: &mut Mon, len: u8, ptr: u16) -> String { String::from_utf8_lossy(&m.lesen(ptr, len as usize)).into_owned() }

impl Speicher {
    fn var(&self, n: &str) -> &(String, Wert, usize) { self.skalare.iter().find(|v| v.0 == n).unwrap_or_else(|| panic!("Variable {n}")) }
    fn feld(&self, n: &str) -> &decoder::Feld { self.felder.iter().find(|v| v.name == n).unwrap_or_else(|| panic!("Feld {n}")) }
}

/// Zahl wie von `PRINT` ausgegeben (9 Stellen) gegen den gelesenen Wert
fn gleich(gelesen: f64, ausgabe: &str) {
    let p: f64 = ausgabe.trim().parse().unwrap_or_else(|_| panic!("keine Zahl: {ausgabe:?}"));
    assert!((gelesen - p).abs() <= p.abs() * 5e-9, "gelesen {gelesen}, ausgegeben {p}");
}

fn zahl(m: &mut Mon, w: &Wert) -> Result<f64, String> {
    match w { Wert::Zahl(x) => Ok(*x), Wert::Ganz(x) => Ok(*x as f64), Wert::Text { len, ptr } => Err(text(m, *len, *ptr)), Wert::Funktion => panic!("Funktion") }
}

#[test]
fn variablen_lesen_und_schreiben() {
    if !mon::messen() { return; }
    let _e = mon::sperre();
    let mut m = vorbereiten(VARIABLEN);
    let cp = m.halt_bei(ORT);
    m.bedingung(cp, &zeile_ist(900)).unwrap();
    m.tippen("RUN\n");
    m.cont();
    assert!(m.warte(Duration::from_secs(30)).is_some());
    let s = lesen(&mut m);
    let schirm = mon::bildschirm(&m.lesen(0x0400, 1000));
    let aus: Vec<&str> = schirm.iter().map(String::as_str).collect();
    eprintln!("Zeiger: {:?}", s.z);
    eprintln!("Ausgabe: {:?}", &aus[..17]);
    eprintln!("Variablen: {:?}", s.skalare.iter().map(|v| v.0.as_str()).collect::<Vec<_>>());
    eprintln!("Felder: {:?}", s.felder.iter().map(|f| format!("{}{:?}", f.name, f.dims)).collect::<Vec<_>>());
    // Orakel: jede ausgegebene Zeile gegen den Decoder
    for (i, n) in [(0, "A"), (1, "B%"), (3, "D"), (4, "E"), (5, "F"), (7, "AB"), (8, "XY%"), (9, "Z"), (10, "Q"), (11, "H"), (12, "L")] {
        let x = zahl(&mut m, &s.var(n).1.clone()).unwrap();
        gleich(x, aus[i]);
    }
    for (i, n) in [(2, "C$"), (6, "G$")] { assert_eq!(zahl(&mut m, &s.var(n).1.clone()).unwrap_err(), aus[i]); }
    let Wert::Text { len: 0, .. } = s.var("N$").1 else { panic!("leerer Text") };
    assert!(s.skalare.iter().any(|v| v.0 == "FN SQ" && v.1 == Wert::Funktion), "DEF FN als eigener Eintrag");
    let je = |z: &str| z.split_whitespace().map(String::from).collect::<Vec<_>>();
    let mut feld = |m: &mut Mon, n: &str, idx: &[&[usize]], zeile: &str| {
        for (ix, a) in idx.iter().zip(je(zeile)) { let w = s.feld(n).wert(ix).clone(); gleich(zahl(m, &w).unwrap(), &a); }
    };
    feld(&mut m, "R", &[&[1], &[3]], aus[13]);
    feld(&mut m, "M", &[&[0, 0], &[2, 1], &[1, 3]], aus[14]);
    feld(&mut m, "K%", &[&[1, 0, 1], &[0, 1, 1]], aus[16]);
    let a = s.feld("S$").wert(&[0]).clone(); let b = s.feld("S$").wert(&[2]).clone();
    assert_eq!(format!("{}/{}", zahl(&mut m, &a).unwrap_err(), zahl(&mut m, &b).unwrap_err()), aus[15]);
    assert_eq!(s.feld("M").dims, [3, 4]);
    let lit = matches!(s.var("C$").1, Wert::Text { ptr, .. } if ptr < s.z.vartab);
    let heap = matches!(s.var("G$").1, Wert::Text { ptr, .. } if ptr >= s.z.fretop);
    eprintln!("C$ zeigt in den Programmtext: {lit}; G$ liegt im Heap (ab FRETOP): {heap}");
    assert!(lit && heap);
    let heapbytes = m.lesen(s.z.fretop, (s.z.memsiz - s.z.fretop) as usize);
    let prog = m.lesen(0x0801, (s.z.vartab - 0x0801) as usize);
    ablegen("c64_variablen.json", serde_json::json!({
        "herkunft": "Spike M0, VICE 3.10 x64sc PAL: RAM eines eigenen Testprogramms, Halt an $A7ED in Zeile 900",
        "zeiger": hex(&s.roh), "variablen": hex(&m.lesen(s.z.vartab, (s.z.arytab - s.z.vartab) as usize)),
        "felder": hex(&m.lesen(s.z.arytab, (s.z.strend - s.z.arytab) as usize)), "heap": hex(&heapbytes), "programm": hex(&prog),
        "ausgabe": &aus[..17],
    }));

    // Schreiben: Zahl, Ganzzahl, Feldelement direkt; Text mit Kopie in den Heap; danach Rücklesen und Ausgabe des Programms
    let zeiger_var = |n: &str| s.z.vartab + s.var(n).2 as u16;
    m.schreiben(zeiger_var("A"), &decoder::mbf_pack(3.5).unwrap());
    m.schreiben(zeiger_var("D"), &decoder::mbf_pack(-1234.5).unwrap());
    m.schreiben(zeiger_var("B%"), &(-2i16).to_be_bytes());
    for (n, ix, v) in [("R", &[3usize][..], 42.0), ("M", &[2, 1][..], -0.5)] {
        let f = s.feld(n);
        m.schreiben(s.z.arytab + f.offsets[f.index(ix)] as u16, &decoder::mbf_pack(v).unwrap());
    }
    let mut fretop = s.z.fretop;
    for (desc, t) in [(zeiger_var("C$"), "NEUER TEXT"), (s.z.arytab + s.feld("S$").offsets[2] as u16, "NEU IM FELD")] {
        fretop -= t.len() as u16;
        assert!(fretop > s.z.strend, "kein Platz im Heap");
        m.schreiben(fretop, t.as_bytes());
        m.schreiben(0x33, &fretop.to_le_bytes());
        let [lo, hi] = fretop.to_le_bytes();
        m.schreiben(desc, &[t.len() as u8, lo, hi]);
    }
    let neu = lesen(&mut m);
    assert_eq!(neu.var("A").1, Wert::Zahl(3.5));
    assert_eq!(neu.var("B%").1, Wert::Ganz(-2));
    assert_eq!(neu.feld("R").wert(&[3]), &Wert::Zahl(42.0));
    m.loeschen(cp);
    m.halt_bei(0xC000);
    m.cont();
    assert!(m.warte(Duration::from_secs(30)).is_some());
    let schirm = mon::bildschirm(&m.lesen(0x0400, 1000));
    eprintln!("Ausgabe nach dem Schreiben: {:?}", &schirm[..8]);
    assert_eq!(&schirm[..8], [" 3.5", "-2", "NEUER TEXT", "-1234.5", " 42", "-.5", "NEU IM FELD", " 10"]);
    // Kosten: kompletter Variablenstand
    let t = std::time::Instant::now();
    for _ in 0..50 { let _ = lesen(&mut m); }
    eprintln!("Zeiger, Variablen und Felder lesen ({} Byte): {:.2} ms", (neu.z.strend - neu.z.vartab) + 14, t.elapsed().as_secs_f64() * 1000.0 / 50.0);
}

const STACK: &str = "10 FOR I=1 TO 2\n20 GOSUB 100:PRINT 1\n30 NEXT\n40 END\n100 FOR J=10 TO 1 STEP -2.5:GOSUB 200:NEXT J\n110 RETURN\n200 K=1:IF K=1 THEN GOSUB 220\n210 RETURN\n220 ON K GOSUB 230:RETURN\n230 RETURN\n";

#[test]
fn stack_eintraege() {
    if !mon::messen() { return; }
    let _e = mon::sperre();
    let mut ablage = vec![];
    for (ort, skip, nr) in [(ORT, 2, 230u16), (ALT, 0, 230)] {
        let mut m = vorbereiten(STACK);
        let cp = m.halt_bei(ort);
        m.bedingung(cp, &zeile_ist(nr)).unwrap();
        m.tippen("RUN\n");
        m.cont();
        assert!(m.warte(Duration::from_secs(30)).is_some());
        let (_, _, sp) = m.sp();
        let seite = m.lesen(0x0100, 256);
        let s = lesen(&mut m);
        let r = decoder::rahmen(&seite, sp, skip);
        eprintln!("Stack ab SP+1: {}", hex(&seite[sp as usize + 1..]));
        eprintln!("${ort:04X}, SP ${sp:02X}, Bytes über dem ersten Eintrag {:02x?}", &seite[sp as usize + 1..sp as usize + 1 + skip]);
        let p = mon::prg(STACK);
        let z = decoder::zeilen(&p[2..], 0x0801, 0x0801);
        let stelle = |nr: u16, ptr: u16| decoder::stelle(z.iter().find(|l| l.nr == nr).unwrap(), ptr).unwrap().anweisung;
        let wo: Vec<String> = r.iter().map(|r| match r {
            Rahmen::Gosub { zeile, txtptr } => format!("GOSUB aus Zeile {zeile} Anweisung {}", stelle(*zeile, *txtptr)),
            Rahmen::For { var, schritt, grenze, zeile, txtptr } => format!("FOR {} bis {grenze} Schritt {schritt}, Zeile {zeile} Anweisung {}", s.skalare.iter().find(|v| s.z.vartab + v.2 as u16 == *var).map_or("?", |v| &v.0), stelle(*zeile, *txtptr)),
        }).collect();
        eprintln!("{}", wo.join(" | "));
        assert_eq!(wo, ["GOSUB aus Zeile 220 Anweisung 0", "GOSUB aus Zeile 200 Anweisung 1", "GOSUB aus Zeile 100 Anweisung 1", "FOR J bis 1 Schritt -2.5, Zeile 100 Anweisung 0", "GOSUB aus Zeile 20 Anweisung 0", "FOR I bis 2 Schritt 1, Zeile 10 Anweisung 0"]);
        ablage.push(serde_json::json!({ "ort": format!("{ort:04X}"), "sp": sp, "ueberspringen": skip, "stack": hex(&seite[sp as usize + 1..]), "zeiger": hex(&s.roh), "eintraege": wo }));
    }
    ablegen("c64_stack.json", serde_json::json!({ "herkunft": "Spike M0, VICE 3.10 x64sc PAL: Stack-Seite eines eigenen Testprogramms, Halt in Zeile 230", "programm": hex(&mon::prg(STACK)[2..]), "halte": ablage }));
}
