// SPDX-License-Identifier: GPL-3.0-or-later
//! Messungen S1 zum DATA-Loader (Bericht `docs/data-loader-s1.md`): Speicheraufteilung, Schutz, Aktivierung und Ladezeiten in echten Emulatoren.
//! Nur mit `VC_EMU_TESTS=1` (öffnet Emulatorfenster). Die Ausgabezeilen beginnen mit `S1`:
//!
//! `VC_EMU_TESTS=1 cargo test -p vc-basic --test loader_s1 -- --nocapture --test-threads=1`
//!
//! Atari: `VC_ATARI_OSROM` und `VC_ATARI_BASICROM` zeigen auf eigene ROM-Dateien (wir liefern keine), `VC_TURBO_ATR` auf eine eigene
//! Turbo-BASIC-XL-Diskette (sie wird nur gelesen, gebootet wird eine Kopie im Temp-Ordner). Ohne die Variablen wird der Teil übersprungen.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use vc_basic::atari::AtariDialect;
use vc_basic::{compile_plain_atari, compile_plain_cbm, Dialect, PlainOptions};
use vc_emu::{Atari800, Backend, RunState, Vice};

fn an() -> bool {
    let an = std::env::var_os("VC_EMU_TESTS").is_some();
    if !an { eprintln!("übersprungen (VC_EMU_TESTS=1 setzen)"); }
    an
}
fn data() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vc-s1-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d.join(name)
}

/// Gemischte Werte (ein- bis dreistellig), für Ladezeit und Kontrolle
fn wert(i: usize) -> u8 { ((i * 37 + 11) % 256) as u8 }
fn data_zeilen(bytes: &[u8], je_zeile: usize) -> String {
    bytes.chunks(je_zeile).map(|c| format!("DATA {}\n", c.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(","))).collect()
}
fn muster(n: usize) -> Vec<u8> { (0..n).map(wert).collect() }

// ---------------------------------------------------------------- Commodore (VICE)

struct Cbm { prog: &'static str, args: &'static [&'static str], dialekt: &'static str, load: u16, spalten: usize, zeilen: usize, schirm: u16 }
const C64: Cbm = Cbm { prog: "x64sc", args: &[], dialekt: "cbm_v2", load: 0x0801, spalten: 40, zeilen: 25, schirm: 0x0400 };
const C128: Cbm = Cbm { prog: "x128", args: &[], dialekt: "basic7", load: 0x1C01, spalten: 40, zeilen: 25, schirm: 0x0400 };
const VIC_OHNE: Cbm = Cbm { prog: "xvic", args: &["-memory", "none"], dialekt: "vic_basic_2", load: 0x1001, spalten: 22, zeilen: 23, schirm: 0x1E00 };
const VIC_3K: Cbm = Cbm { prog: "xvic", args: &["-memory", "3k"], dialekt: "vic_basic_2", load: 0x0401, spalten: 22, zeilen: 23, schirm: 0x1E00 };
const VIC_8K: Cbm = Cbm { prog: "xvic", args: &["-memory", "8k"], dialekt: "vic_basic_2", load: 0x1201, spalten: 22, zeilen: 23, schirm: 0x1000 };
const PLUS4: Cbm = Cbm { prog: "xplus4", args: &["-model", "plus4pal"], dialekt: "basic35", load: 0x1001, spalten: 40, zeilen: 25, schirm: 0x0C00 };
const C16: Cbm = Cbm { prog: "xplus4", args: &["-model", "c16pal"], dialekt: "basic35", load: 0x1001, spalten: 40, zeilen: 25, schirm: 0x0C00 };
const PET: Cbm = Cbm { prog: "xpet", args: &["-model", "4032"], dialekt: "cbm_v2", load: 0x0401, spalten: 40, zeilen: 25, schirm: 0x8000 };

fn prg(s: &Cbm, src: &str) -> Vec<u8> {
    let d = Dialect::load(&data(), s.dialekt).unwrap();
    compile_plain_cbm(src, &d, &PlainOptions::new("s1.bas", 63999), s.load).unwrap_or_else(|e| panic!("{e:?}\n{src}")).prg
}

fn starten(s: &Cbm, name: &str, src: &str) -> Vice {
    let datei = temp(&format!("{name}.prg"));
    std::fs::write(&datei, prg(s, src)).unwrap();
    let mut args: Vec<String> = vec!["-warp".into(), "+sound".into(), "-minimized".into()];
    args.extend(s.args.iter().map(|a| a.to_string()));
    Vice::launch_with(s.prog, datei.to_str().unwrap(), None, &args).expect("VICE starten")
}

fn schirmtext(codes: &[u8], spalten: usize) -> String {
    codes.chunks(spalten).map(|z| z.iter().map(|c| match c & 0x7F { 0 => '@', x @ 1..=26 => (b'A' + x - 1) as char, x @ 32..=63 => x as char, x @ 65..=90 => (b'A' + x - 65) as char, _ => '.' }).collect::<String>()).collect::<Vec<_>>().join("\n")
}

/// `#name= wert` aus dem Bildschirmtext (auch mehrere je Zeile)
fn werte(text: &str) -> HashMap<String, i64> {
    let mut m = HashMap::new();
    for z in text.lines() {
        for r in z.split('#').skip(1) {
            let Some((n, rest)) = r.split_once('=') else { continue };
            if let Some(Ok(w)) = rest.split_whitespace().next().map(|w| w.parse::<i64>()) { m.insert(n.to_string(), w); }
        }
    }
    m
}

/// Lässt das Programm laufen, bis `#ENDE=1` auf dem Bildschirm steht; die Maschine steht danach.
fn lauf(v: &mut Vice, s: &Cbm, name: &str) -> HashMap<String, i64> {
    let ende = Instant::now() + Duration::from_secs(120);
    loop {
        std::thread::sleep(Duration::from_millis(400));
        let t = schirmtext(&v.read_mem(s.schirm, s.spalten * s.zeilen).unwrap(), s.spalten);
        let w = werte(&t);
        if w.contains_key("ENDE") {
            let mut k: Vec<_> = w.iter().filter(|(k, _)| *k != "ENDE").collect();
            k.sort();
            println!("S1 {name}: {}", k.iter().map(|(a, b)| format!("{a}={b}")).collect::<Vec<_>>().join(" "));
            return w;
        }
        assert!(Instant::now() < ende, "{name}: kein Ende\n{t}");
        v.cont().unwrap();
    }
}

fn messen(s: &Cbm, name: &str, src: &str) -> HashMap<String, i64> {
    let mut v = starten(s, name, src);
    let w = lauf(&mut v, s, name);
    v.stop();
    w
}

/// Helle Pixel des Bildes eines Programms, das schwarz malt, weiße Objekte zeigt und dann in einer Schleife bleibt
fn helle_pixel(s: &Cbm, name: &str, src: &str) -> usize {
    let mut v = starten(s, name, src);
    let ende = Instant::now() + Duration::from_secs(60);
    let (mut vorher, mut gleich) = (usize::MAX, 0);
    let n = loop {
        std::thread::sleep(Duration::from_millis(1500));
        let f = v.grab_frame().unwrap();
        let n = f.rgba.chunks(4).filter(|p| p[0] > 200 && p[1] > 200 && p[2] > 200).count();
        // die Schleife setzt ein Zeichen in die Zeropage-freie Adresse erst, wenn alles geladen ist
        let fertig = v.read_mem(fertig_adresse(s), 1).unwrap()[0] == 123;
        v.cont().unwrap();
        if fertig && n == vorher { gleich += 1; } else { gleich = 0; }
        if gleich >= 2 { break n; }
        vorher = n;
        assert!(Instant::now() < ende, "{name}: Programm nicht fertig");
    };
    println!("S1 {name}: helle_pixel={n}");
    v.stop();
    n
}
/// Freie Zelle für die Fertig-Marke: letzte Bildschirmzelle (Farbe bleibt Hintergrund)
fn fertig_adresse(s: &Cbm) -> u16 { s.schirm + (s.spalten * s.zeilen - 1) as u16 }
/// Farbzelle zur Fertig-Marke (schwarz, damit die Marke nicht mitgezählt wird)
fn farbe_der_marke(s: &Cbm) -> u16 {
    let basis = match (s.prog, s.schirm) { ("x64sc" | "x128", _) => 0xD800, ("xplus4", _) => 0x0800, (_, 0x1E00) => 0x9600, _ => 0x9400 };
    basis + (s.spalten * s.zeilen - 1) as u16
}
fn warten(s: &Cbm) -> String { format!("POKE {},0: POKE {},123\n@w: GOTO @w\n", farbe_der_marke(s), fertig_adresse(s)) }

/// Ladeschleife mit Zeitmessung: lädt `n` Byte aus den DATA-Zeilen (von vorn) ab `ziel`
fn ladezeit(name: &str, n: usize, ziel: u16) -> String {
    format!("RESTORE: T=TI: FOR I=0 TO {}: READ B: POKE {ziel}+I,B: NEXT: D=TI-T\nPRINT \"#{name}=\";D\n", n - 1)
}

#[test]
fn c64_speicher_schutz_ladezeit() {
    if !an() { return; }
    let d2048 = data_zeilen(&muster(2048), 16);
    // Zeiger beim Start, Ladezeiten (auch mit abgeschaltetem Bild), Inhalt
    let src = format!("PRINT CHR$(147)\nPRINT \"#TXTTAB=\";PEEK(43)+256*PEEK(44)\nPRINT \"#MEMSIZ=\";PEEK(55)+256*PEEK(56)\nPRINT \"#VARTAB=\";PEEK(45)+256*PEEK(46)\nPRINT \"#FRE=\";FRE(0)-65536*(FRE(0)<0)\n{}{}{}{}POKE 53265,PEEK(53265) AND 239\n{}POKE 53265,PEEK(53265) OR 16\nPRINT \"#ENDE=1\"\nEND\n{d2048}",
        ladezeit("L63", 63, 0x3000), ladezeit("L512", 512, 0x3000), ladezeit("L1024", 1024, 0x3000), ladezeit("L2048", 2048, 0x3000), ladezeit("DUNKEL", 2048, 0x3000));
    let mut v = starten(&C64, "c64-zeit", &src);
    let w = lauf(&mut v, &C64, "c64-zeit");
    assert_eq!(v.read_mem(0x3000, 2048).unwrap(), muster(2048));
    assert!(w["L2048"] > w["L1024"]);
    v.stop();
    // Schreibweise der Schleife: Zieladresse als Zahl, als Variable oder als Laufvariable
    let kopf = "PRINT CHR$(147)\n";
    messen(&C64, "c64-schleife", &format!("{kopf}RESTORE: T=TI: A=12288: FOR I=0 TO 2047: READ B: POKE A+I,B: NEXT: D=TI-T\nPRINT \"#VARIABLE=\";D\nRESTORE: T=TI: FOR I=12288 TO 14335: READ B: POKE I,B: NEXT: D=TI-T\nPRINT \"#LAUFVAR=\";D\nPRINT \"#ENDE=1\"\nEND\n{d2048}"));
    assert_eq!(C64.load, 0x0801);
    // Nullwerte: die Zahlenumwandlung ist der Hauptteil der Zeit
    messen(&C64, "c64-zeit-nullen", &format!("PRINT CHR$(147)\n{}PRINT \"#ENDE=1\"\nEND\n{}", ladezeit("NULL2048", 2048, 0x3000), data_zeilen(&[0; 2048], 16)));
    // Marke suchen (V2): 2048 Byte fremde DATA davor
    messen(&C64, "c64-marke", &format!("PRINT CHR$(147)\nRESTORE: T=TI\n@s: READ Z$: IF Z$<>\"@load_x\" THEN GOTO @s\nD=TI-T\nPRINT \"#SUCHE=\";D\nPRINT \"#ENDE=1\"\nEND\n{d2048}DATA \"@load_x\"\n"));
    // Ohne Suche: DATA-Zeiger ($41/$42) direkt auf das Nullbyte vor der Markenzeile setzen (Adresse kennt der Bau aus dem PRG)
    let vorlage = |z: usize| format!("PRINT CHR$(147)\nT=TI: POKE 65,{}: POKE 66,{}: READ Z$\nD=TI-T\nPRINT \"#SPRUNG=\";D\nPRINT \"#OK=\";-(Z$=\"@load_x\")\nPRINT \"#ENDE=1\"\nEND\n{d2048}DATA \"@load_x\"\n", z % 256 + 10000, z / 256 + 10000);
    // Zahlen gleicher Länge einsetzen: erst mit Platzhaltern übersetzen, Adresse der letzten Zeile bestimmen
    let probe = prg(&C64, &vorlage(0));
    let mut p = 2;
    let mut vor = 0;
    while probe[p] != 0 || probe[p + 1] != 0 {
        vor = p - 1;
        p += 4;
        while probe[p] != 0 { p += 1; }
        p += 1;
    }
    let adr = 0x0801 + vor - 2;
    let src = vorlage(0).replace("POKE 65,10000", &format!("POKE 65,{:5}", adr % 256)).replace("POKE 66,10000", &format!("POKE 66,{:5}", adr / 256));
    let w = messen(&C64, "c64-zeiger-sprung", &src);
    assert_eq!(w["OK"], 1);
    // Schutz unten: Grenze $3000, ohne CLR; danach Zeichenketten und Felder bis kurz vor voll, Müllabfuhr, GOSUB/RETURN
    let src = format!("PRINT CHR$(147)\nIF PEEK(56)>48 THEN POKE 56,48: POKE 52,48: POKE 55,0: POKE 51,0\nPRINT \"#FRE=\";FRE(0)\nFOR I=0 TO 2047: READ B: POKE 12288+I,B: NEXT\nGOSUB @u\nPRINT \"#FRE2=\";FRE(0)\nEND\n@u: DIM A$(10)\nFOR J=0 TO 9: A$(J)=\"\": FOR K=1 TO 4: A$(J)=A$(J)+\"ABCDEFGHIJKLMNOPQRST\": NEXT: NEXT\nF=FRE(0)\nDIM X(INT((F-200)/5))\nFOR J=1 TO 20: B$=A$(1)+\"X\": NEXT\nF=FRE(0)\nPRINT \"#REST=\";F\nPRINT \"#LEN=\";LEN(A$(9))\nPRINT \"#ENDE=1\"\nRETURN\n{d2048}");
    let mut v = starten(&C64, "c64-schutz", &src);
    let w = lauf(&mut v, &C64, "c64-schutz");
    assert_eq!(v.read_mem(0x3000, 2048).unwrap(), muster(2048), "Zielbereich blieb unberührt");
    assert_eq!(w["LEN"], 80);
    v.stop();
    // Zeichenkette von VOR dem Absenken: liegt sie im Zielbereich, wird sie überschrieben
    let src = "PRINT CHR$(147)\nA$=\"ABC\"+\"DEF\"\nPRINT \"#ADR=\";PEEK(51)+256*PEEK(52)\nPOKE 56,159: POKE 52,159: POKE 55,0: POKE 51,0\nFOR I=40704 TO 40959: POKE I,0: NEXT\nPRINT \"#ASC=\";ASC(A$+\" \")\nPRINT \"#ENDE=1\"\n";
    let w = messen(&C64, "c64-alte-zeichenkette", src);
    assert_eq!(w["ASC"], 0, "die alte Zeichenkette liegt oberhalb der neuen Grenze und wird zerstört");
}

#[test]
fn c64_sichtprobe() {
    if !an() { return; }
    let schwarz = "PRINT CHR$(147): POKE 53280,0: POKE 53281,0: POKE 646,1\n";
    let w = warten(&C64);
    // ROM-Zeichen „A“ als Vergleich
    let rom = helle_pixel(&C64, "c64-rom-a", &format!("{schwarz}PRINT \"a\"\n{w}"));
    // eigener Zeichensatz bei $3000: Zeichen 1 voll
    let src = format!("{schwarz}IF PEEK(56)>48 THEN POKE 56,48: POKE 52,48: POKE 55,0: POKE 51,0\nFOR I=0 TO 7: POKE 12296+I,255: NEXT\nPOKE 53272,(PEEK(53272) AND 240) OR 12\nPRINT \"a\"\n{w}");
    let eigen = helle_pixel(&C64, "c64-zeichensatz-3000", &src);
    assert_eq!(eigen, 64, "ROM-A hatte {rom}");
    // höchster Platz derselben Bank: Zeichensatz bei $3800 (2 KB mehr für BASIC als $3000)
    let src = format!("{schwarz}POKE 56,56: POKE 52,56: POKE 55,0: POKE 51,0\nFOR I=0 TO 7: POKE 14344+I,255: NEXT\nPOKE 53272,(PEEK(53272) AND 240) OR 14\nPRINT \"a\"\n{w}");
    assert_eq!(helle_pixel(&C64, "c64-zeichensatz-3800", &src), 64);
    // Sprite im Kassettenpuffer (Block 13) und Block 15
    for (name, block) in [("c64-sprite-13", 13u16), ("c64-sprite-15", 15)] {
        let src = format!("{schwarz}FOR I=0 TO 62: POKE {}+I,255: NEXT\nPOKE 2040,{block}: POKE 53287,1: POKE 53248,160: POKE 53249,120: POKE 53269,1\n{w}", block * 64);
        assert_eq!(helle_pixel(&C64, name, &src), 24 * 21);
    }
}

/// Die Beispiele aus dem Konzept (7.1) wörtlich, mit Labels, als V2-Programm
#[test]
fn c64_konzeptbeispiel() {
    if !an() { return; }
    let bytes = muster(128);
    let src = format!("PRINT CHR$(147)\nGOSUB @load_hero\nGOSUB @show_hero\nPRINT \"#P=\";PEEK(2040)\nPRINT \"#AN=\";PEEK(53269)\nREAD Z$\nPRINT \"#VORN=\";-(Z$=\"@load_hero\")\nPRINT \"#ENDE=1\"\nEND\n@load_hero: RESTORE\n@load_hero_s: READ ZS$: IF ZS$<>\"@load_hero\" THEN GOTO @load_hero_s\nFOR ZI=0 TO 127: READ ZB: POKE 832+ZI,ZB: NEXT ZI\n@show_hero: POKE 2040,13: POKE 53287,7: POKE 53285,2: POKE 53286,6\nPOKE 53276,PEEK(53276) OR 1: POKE 53248,160: POKE 53249,120\nPOKE 53269,PEEK(53269) OR 1\nRESTORE: RETURN\nDATA \"@load_hero\"\n{}", data_zeilen(&bytes, 12));
    let mut v = starten(&C64, "c64-konzept", &src);
    let w = lauf(&mut v, &C64, "c64-konzept");
    assert_eq!(v.read_mem(832, 128).unwrap(), bytes);
    assert_eq!((w["P"], w["AN"] & 1, w["VORN"]), (13, 1, 1));
    v.stop();
}

#[test]
fn c128_speicher_grafik_ladezeit() {
    if !an() { return; }
    let d2048 = data_zeilen(&muster(2048), 16);
    let zeiger = "PRINT \"#TXTTAB=\";PEEK(45)+256*PEEK(46)\nPRINT \"#TOP=\";PEEK(4626)+256*PEEK(4627)\nPRINT \"#FRE0=\";FRE(0)\nPRINT \"#FRE1=\";FRE(1)\n";
    let src = format!("SCNCLR\n{zeiger}{}{}FAST\n{}SLOW\nPRINT \"#ENDE=1\"\nEND\n{d2048}", ladezeit("L1024", 1024, 0x1300), ladezeit("L2048", 2048, 0x1300), ladezeit("FAST2048", 2048, 0x1300));
    // Ziel $1300-$1AFF (freier Bereich in Bank 0): $3000 läge hier im Programm samt DATA
    messen(&C128, "c128-zeit", &src);
    // GRAPHIC reserviert 9 KB und verschiebt das Programm; das Programm läuft weiter, $2000-$3FFF bleibt danach frei
    let src = format!("SCNCLR\nGRAPHIC 1: GRAPHIC 0\nSCNCLR\n{zeiger}FOR I=0 TO 2047: V=I*37+11: POKE 12288+I,V-256*INT(V/256): NEXT\nA$=\"\": FOR I=1 TO 200: A$=A$+\"X\": NEXT\nDIM X(500)\nPRINT \"#ENDE=1\"\n");
    let mut v = starten(&C128, "c128-graphic", &src);
    let w = lauf(&mut v, &C128, "c128-graphic");
    assert_eq!(v.read_mem(0x3000, 2048).unwrap(), muster(2048));
    assert!(w["TXTTAB"] >= 0x4000);
    v.stop();
    // Schirm schwarz (COLOR 0 = Hintergrund, COLOR 4 = Rahmen, COLOR 5 = Zeichenfarbe; 1 = schwarz, 2 = weiß)
    let schwarz = "COLOR 0,1: COLOR 4,1: COLOR 5,2\nSCNCLR\n";
    let w = warten(&C128);
    let rom = helle_pixel(&C128, "c128-rom-a", &format!("{schwarz}PRINT \"a\"\n{w}"));
    let satz = "GRAPHIC 1: GRAPHIC 0\nSCNCLR\nFOR I=0 TO 2047: POKE 12288+I,0: NEXT\nFOR I=0 TO 7: POKE 12296+I,255: NEXT\n";
    for (name, umschalten) in [("c128-zs-53272", "POKE 53272,(PEEK(53272) AND 240) OR 12\n"), ("c128-zs-2604", "POKE 2604,(PEEK(2604) AND 240) OR 12\n"), ("c128-zs-2604-217", "POKE 2604,(PEEK(2604) AND 240) OR 12: POKE 217,4\n")] {
        let n = helle_pixel(&C128, name, &format!("{schwarz}{satz}{umschalten}PRINT \"a\"\n{w}"));
        println!("S1 {name}: eigener Satz sichtbar={} (ROM-A {rom})", n == 64);
    }
    // Sprite: Bereich $0E00 (Block 56), Befehl SPRITE oder POKE
    let daten = "FOR I=0 TO 62: POKE 3584+I,255: NEXT\n";
    let n = helle_pixel(&C128, "c128-sprite-befehl", &format!("{schwarz}{daten}SPRITE 1,1,2: MOVSPR 1,160,120\n{w}"));
    assert_eq!(n, 504);
    let n = helle_pixel(&C128, "c128-sprite-poke", &format!("{schwarz}{daten}POKE 2040,56: POKE 53287,1: POKE 53248,160: POKE 53249,120: POKE 53269,1\n{w}"));
    println!("S1 c128-sprite-poke: per POKE sichtbar={}", n == 504);
    messen(&C128, "c128-zeiger-sprite", "SCNCLR\nPRINT \"#P1=\";PEEK(2040)\nPRINT \"#P2=\";PEEK(2041)\nPOKE 53269,1: POKE 53248,160: POKE 53249,120\nSLEEP 1\nPRINT \"#D015=\";PEEK(53269)\nPRINT \"#X=\";PEEK(53248)\nPRINT \"#Y=\";PEEK(53249)\nPRINT \"#ENDE=1\"\n");
}

#[test]
fn vic20_speicher_zeichensatz_ladezeit() {
    if !an() { return; }
    let zeiger = "PRINT CHR$(147)\nPRINT \"#TXTTAB=\";PEEK(43)+256*PEEK(44)\nPRINT \"#MEMSIZ=\";PEEK(55)+256*PEEK(56)\nPRINT \"#SCHIRM=\";256*PEEK(648)\nPRINT \"#FRE=\";FRE(0)-65536*(FRE(0)<0)\n";
    for (s, name) in [(&VIC_OHNE, "vic20-ohne"), (&VIC_3K, "vic20-3k"), (&VIC_8K, "vic20-8k")] {
        messen(s, name, &format!("{zeiger}PRINT \"#ENDE=1\"\n"));
    }
    let d512 = data_zeilen(&muster(512), 16);
    messen(&VIC_OHNE, "vic20-zeit", &format!("PRINT CHR$(147)\n{}{}PRINT \"#ENDE=1\"\nEND\n{d512}", ladezeit("L64", 64, 0x1C00), ladezeit("L512", 512, 0x1C00)));
    // Zeichensatz bei $1C00 (64 Zeichen), Grenze 28*256; Grundgerät und 8 KB
    for (s, name, bild) in [(&VIC_OHNE, "vic20-ohne", 0x1E00u16), (&VIC_3K, "vic20-3k", 0x1E00), (&VIC_8K, "vic20-8k", 0x1000)] {
        let farbe = if bild == 0x1E00 { 38400 } else { 37888 };
        let w = warten(s);
        let kopf = "PRINT CHR$(147): POKE 36879,8\nPOKE 646,1\n";
        let rom = helle_pixel(s, &format!("{name}-rom-a"), &format!("{kopf}POKE {bild},1: POKE {farbe},1\n{w}"));
        let src = format!("{kopf}POKE 52,28: POKE 56,28: POKE 51,0: POKE 55,0\nFOR I=0 TO 511: POKE 7168+I,0: NEXT\nFOR I=0 TO 7: POKE 7176+I,255: NEXT\nPOKE 36869,(PEEK(36869) AND 240) OR 15\nPOKE {bild},1: POKE {farbe},1\n{w}");
        // nur die Zelle 1 soll leuchten: der übrige Schirm zeigt Zeichen 32 aus dem eigenen (gelöschten) Satz
        let eigen = helle_pixel(s, &format!("{name}-zeichensatz-1C00"), &src);
        println!("S1 {name}: eigener_satz={eigen} rom_a={rom}");
        messen(s, &format!("{name}-fre-1C00"), "PRINT CHR$(147)\nPOKE 52,28: POKE 56,28: POKE 51,0: POKE 55,0\nPRINT \"#FRE=\";FRE(0)-65536*(FRE(0)<0)\nPRINT \"#VARTAB=\";PEEK(45)+256*PEEK(46)\nPRINT \"#ENDE=1\"\n");
    }
}

#[test]
fn plus4_c16_speicher_zeichensatz_ladezeit() {
    if !an() { return; }
    let d2048 = data_zeilen(&muster(2048), 16);
    let zeiger = "SCNCLR\nPRINT \"#TXTTAB=\";PEEK(43)+256*PEEK(44)\nPRINT \"#MEMSIZ=\";PEEK(55)+256*PEEK(56)\nPRINT \"#FRE=\";FRE(0)\nPRINT \"#FF07=\";PEEK(65287)\nPRINT \"#FF12=\";PEEK(65298)\nPRINT \"#FF13=\";PEEK(65299)\nPRINT \"#FF14=\";PEEK(65300)\n";
    for (s, name) in [(&PLUS4, "plus4"), (&C16, "c16")] {
        messen(s, &format!("{name}-zeiger"), &format!("{zeiger}PRINT \"#ENDE=1\"\n"));
        messen(s, &format!("{name}-schutz"), "SCNCLR\nPOKE 56,48: POKE 52,48: POKE 55,0: POKE 51,0\nPRINT \"#FRE=\";FRE(0)\nPRINT \"#ENDE=1\"\n");
        messen(s, &format!("{name}-graphic"), "SCNCLR\nGRAPHIC 1: GRAPHIC 0\nSCNCLR\nPRINT \"#TXTTAB=\";PEEK(43)+256*PEEK(44)\nPRINT \"#FRE=\";FRE(0)\nPRINT \"#ENDE=1\"\n");
        // Farben: $FF15 Hintergrund, $FF19 Rahmen; Farb-RAM $0800 (Helligkeit 7, Weiß = $71)
        let kopf = "SCNCLR\nPOKE 65301,0: POKE 65305,0\n";
        let zelle = "POKE 3072,1: POKE 2048,113\n";
        let w = warten(s);
        let rom = helle_pixel(s, &format!("{name}-rom-a"), &format!("{kopf}{zelle}{w}"));
        let src = format!("{kopf}POKE 56,48: POKE 52,48: POKE 55,0: POKE 51,0\nFOR I=0 TO 2047: POKE 12288+I,0: NEXT\nFOR I=0 TO 7: POKE 12296+I,255: NEXT\nPOKE 65298,PEEK(65298) AND 251: POKE 65299,(PEEK(65299) AND 3) OR 48\n{zelle}{w}");
        let eigen = helle_pixel(s, &format!("{name}-zeichensatz-3000"), &src);
        println!("S1 {name}: eigener_satz={eigen} rom_a={rom}");
    }
    // Plus/4: Die Grafik-Reservierung verschiebt das Programm nach $4000; Daten bei $3000 bleiben unter Zeichenketten und Feldern heil
    let src = "SCNCLR\nGRAPHIC 1: GRAPHIC 0\nSCNCLR\nFOR I=0 TO 2047: V=I*37+11: POKE 12288+I,V-256*INT(V/256): NEXT\nA$=\"\": FOR I=1 TO 200: A$=A$+\"X\": NEXT\nDIM X(5000)\nPRINT \"#FRE=\";FRE(0)\nPRINT \"#ENDE=1\"\n";
    let mut v = starten(&PLUS4, "plus4-graphic-daten", src);
    lauf(&mut v, &PLUS4, "plus4-graphic-daten");
    assert_eq!(v.read_mem(0x3000, 2048).unwrap(), muster(2048));
    v.stop();
    messen(&PLUS4, "plus4-zeit", &format!("SCNCLR\n{}{}PRINT \"#ENDE=1\"\nEND\n{d2048}", ladezeit("L1024", 1024, 0x6000), ladezeit("L2048", 2048, 0x6000)));
}

#[test]
fn pet_zeiger_ladezeit() {
    if !an() { return; }
    let d1024 = data_zeilen(&muster(1024), 16);
    messen(&PET, "pet", &format!("PRINT CHR$(147)\nPRINT \"#TXTTAB=\";PEEK(40)+256*PEEK(41)\nPRINT \"#MEMSIZ=\";PEEK(52)+256*PEEK(53)\nPRINT \"#FRE=\";FRE(0)-65536*(FRE(0)<0)\n{}PRINT \"#ENDE=1\"\nEND\n{d1024}", ladezeit("L1024", 1024, 0x6000)));
}

// ---------------------------------------------------------------- Größe der DATA-Zeilen (ohne Emulator)

#[test]
fn data_groesse() {
    if !an() { return; }
    let leer = prg(&C64, "END\n").len();
    for je in [12, 16] {
        for (name, b) in [("gemischt", muster(2048)), ("null", vec![0u8; 2048]), ("255", vec![255u8; 2048])] {
            let n = prg(&C64, &format!("END\n{}", data_zeilen(&b, je))).len() - leer;
            println!("S1 data-groesse: {name} {je}/Zeile: 2048 Byte -> {n} Byte im Programm (Faktor {:.2})", n as f64 / 2048.0);
        }
    }
    // Atari: Datei des übersetzten Programms
    let d = AtariDialect::load(&data(), "atari_basic").unwrap();
    let g = |src: &str| compile_plain_atari(src, &d, &PlainOptions::new("s1.bas", 32767)).unwrap().file.len();
    let n = g(&format!("END\n{}", data_zeilen(&muster(2048), 16))) - g("END\n");
    println!("S1 data-groesse: atari gemischt 16/Zeile: 2048 Byte -> {n} Byte");
}

// ---------------------------------------------------------------- Atari (atari800)

struct Atari { os: String, basic: Option<String>, turbo: Option<PathBuf> }

/// Übersetzt, startet, wartet auf `USR(1536)` (Haltepunkt $0600) und liefert die `#name=wert`-Zeilen vom Bildschirm
fn atari(a: &Atari, name: &str, src: &str) -> (HashMap<String, i64>, Atari800) {
    let dialekt = if a.turbo.is_some() { "turbo_basic_xl" } else { "atari_basic" };
    let d = AtariDialect::load(&data(), dialekt).unwrap();
    let src = format!("{src}PRINT \"#ENDE=1\"\nPOKE 1536,104: POKE 1537,96\nQ=USR(1536)\n@w: GOTO @w\n");
    // Labels hinter den DATA wären unerreichbar, deshalb steht das Ende vor den Daten (Aufrufer: `daten`)
    let file = compile_plain_atari(&src, &d, &PlainOptions::new("s1.bas", 32767)).unwrap_or_else(|e| panic!("{e:?}\n{src}")).file;
    let mut args: Vec<String> = ["-turbo", "-nosound"].iter().map(|s| s.to_string()).collect();
    let datei = match &a.turbo {
        None => {
            let f = temp(&format!("{name}.bas"));
            std::fs::write(&f, &file).unwrap();
            args.push("-basic_rom".into());
            args.push(a.basic.clone().unwrap());
            f
        }
        Some(atr) => {
            let mut disk = vc_disk::Atr::from_bytes(&std::fs::read(atr).unwrap()).unwrap();
            // nur ein vorhandenes Startprogramm weicht (in der Kopie); der Platz der Diskette reicht für die Messprogramme
            if disk.dos2_is_locked("AUTORUN.BAS").is_some() { disk.dos2_remove("AUTORUN.BAS", true).unwrap(); }
            disk.dos2_add("AUTORUN.BAS", &file).unwrap();
            let f = temp(&format!("{name}.atr"));
            std::fs::write(&f, disk.to_bytes()).unwrap();
            f
        }
    };
    let mut m = Atari800::launch_with(datei.to_str().unwrap(), None, Some(&a.os), &args).expect("atari800 starten");
    m.set_breakpoint(0x0600).unwrap();
    m.cont().unwrap();
    let ende = Instant::now() + Duration::from_secs(120);
    while m.state() == RunState::Running && Instant::now() < ende { std::thread::sleep(Duration::from_millis(100)); }
    assert_eq!(m.state(), RunState::Stopped, "{name}: kein Ende (Programm mit Fehler abgebrochen?)");
    let p = m.read_mem(88, 2).unwrap();
    let schirm = m.read_mem(u16::from_le_bytes([p[0], p[1]]), 40 * 24).unwrap();
    let text = schirm.chunks(40).map(|z| z.iter().map(|c| match c & 0x7F { x @ 0..=63 => (x + 32) as char, _ => '.' }).collect::<String>()).collect::<Vec<_>>().join("\n");
    let w = werte(&text);
    assert!(w.contains_key("ENDE"), "{name}:\n{text}");
    let mut k: Vec<_> = w.iter().filter(|(k, _)| *k != "ENDE").collect();
    k.sort();
    println!("S1 {name}: {}", k.iter().map(|(a, b)| format!("{a}={b}")).collect::<Vec<_>>().join(" "));
    (w, m)
}

const CLS: &str = "PRINT CHR$(125);\n";
/// Zeiger des Atari (RAMTOP, MEMTOP, MEMLO, Bildschirm, Display-List, Zeichensatz, DMACTL, freier Speicher) in die Spalte `s` des Felds `V`.
/// Ausgeben erst später: `GRAPHICS` löscht den Bildschirm.
const NAMEN: [&str; 8] = ["RAMTOP", "MEMTOP", "MEMLO", "SAVMSC", "DLIST", "CHBAS", "DMACTL", "FRE"];
fn atari_merken(s: usize) -> String {
    let o = s * 8;
    format!("V({})=PEEK(106): V({})=PEEK(741)+256*PEEK(742): V({})=PEEK(743)+256*PEEK(744)\nV({})=PEEK(88)+256*PEEK(89): V({})=PEEK(560)+256*PEEK(561)\nV({})=PEEK(756): V({})=PEEK(559): V({})=FRE(0)\n", o, o + 1, o + 2, o + 3, o + 4, o + 5, o + 6, o + 7)
}
fn atari_zeigen(s: usize, p: &str) -> String {
    NAMEN.chunks(2).enumerate().map(|(i, n)| format!("PRINT \"#{p}{}=\";V({});\" #{p}{}=\";V({})\n", n[0], s * 8 + 2 * i, n[1], s * 8 + 2 * i + 1)).collect()
}
fn atari_zeit(name: &str, n: usize) -> String {
    format!("RESTORE @d\nT=PEEK(18)*65536+PEEK(19)*256+PEEK(20)\nFOR I=0 TO {}: READ B: POKE ZZ+I,B: NEXT I\nD=PEEK(18)*65536+PEEK(19)*256+PEEK(20)-T\nPRINT \"#{name}=\";D\n", n - 1)
}

fn atari_messen(a: &Atari, s: &str) {
    // Zeiger beim Start und nach dem Absenken um 16 Seiten (4 KB), Zeichenkette von vorher bleibt
    let src = format!("DIM A$(20),V(23)\nA$=\"VORHER\"\n{}POKE 106,PEEK(106)-16\n{}GRAPHICS 0\n{}{CLS}{}{}{}PRINT \"#STR=\";ASC(A$)\n", atari_merken(0), atari_merken(1), atari_merken(2), atari_zeigen(0, "A"), atari_zeigen(1, "M"), atari_zeigen(2, "B"));
    atari(a, &format!("{s}-zeiger"), &src).1.stop();
    // Was schreibt das System oberhalb der neuen Grenze? Bereich $9000-$9FFF füllen, Bild benutzen, zurückzählen
    let benutzen = [
        ("graphics0", "GRAPHICS 0\n".to_string()),
        ("rollen", "FOR J=1 TO 60: PRINT J: NEXT J\n".to_string()),
        ("zeilen", "FOR J=1 TO 30: PRINT CHR$(157);: NEXT J\nFOR J=1 TO 30: PRINT CHR$(156);: NEXT J\n".to_string()),
        ("cls", "PRINT CHR$(125);\n".to_string()),
        ("graphics2", "GRAPHICS 2: PRINT \"A\": PRINT CHR$(125);: GRAPHICS 0\n".to_string()),
        ("graphics3", "GRAPHICS 3: FOR J=1 TO 20: PRINT J: NEXT J: GRAPHICS 0\n".to_string()),
        ("graphics8", "GRAPHICS 8: FOR J=1 TO 20: PRINT J: NEXT J: GRAPHICS 0\n".to_string()),
    ];
    for (name, was) in benutzen {
        let src = format!("POKE 106,144: GRAPHICS 0\nFOR I=36864 TO 40959: POKE I,85: NEXT I\n{was}N=0: L=65535: H=0\nFOR I=36864 TO 40959\nIF PEEK(I)<>85 THEN N=N+1: H=I: IF I<L THEN L=I\nNEXT I\n{CLS}PRINT \"#N=\";N\nPRINT \"#VON=\";L\nPRINT \"#BIS=\";H\n");
        atari(a, &format!("{s}-ueber-ramtop-{name}"), &src).1.stop();
    }
    // Ladezeiten (50 Hz): 128, 1024, 2048 Byte nach $9000
    let d = data_zeilen(&muster(2048), 16);
    let src = format!("POKE 106,144: GRAPHICS 0\nZZ=36864\n{}{}{}POKE 559,0\n{}POKE 559,34\nGOTO @x\n@d: {d}@x:\n", atari_zeit("L128", 128), atari_zeit("L1024", 1024), atari_zeit("L2048", 2048), atari_zeit("DUNKEL", 2048));
    let (_, mut m) = atari(a, &format!("{s}-zeit"), &src);
    assert_eq!(m.read_mem(0x9000, 2048).unwrap(), muster(2048));
    m.stop();
    // Zieladresse als Laufvariable
    let src = format!("POKE 106,144: GRAPHICS 0\nRESTORE @d\nT=PEEK(18)*65536+PEEK(19)*256+PEEK(20)\nFOR I=36864 TO 38911: READ B: POKE I,B: NEXT I\nD=PEEK(18)*65536+PEEK(19)*256+PEEK(20)-T\nPRINT \"#LAUFVAR=\";D\nGOTO @x\n@d: {d}@x:\n");
    atari(a, &format!("{s}-schleife"), &src).1.stop();
    // Aktivierung über Kollision: Player 0 liegt über den beiden linken Spalten. Der linke Rand steht auf 10, dort bleiben Leerzeichen
    // (Zeichen 0): im ROM-Satz leer, im eigenen Satz voll. Speicher ab $9000: Zeichensatz (Seite 144), PMG zweizeilig (Seite 148), Player 0 bei +512.
    let lesen = |i: usize| format!("POKE 53278,0\nFOR J=1 TO 3: W=PEEK(20)\n@p{i}: IF PEEK(20)=W THEN @p{i}\nNEXT J\nV({i})=PEEK(53252)\n");
    let rand = "POKE 752,1: POKE 82,10: PRINT CHR$(125);\n";
    let src = format!("DIM V(8)\nPOKE 106,144: GRAPHICS 0\nFOR I=36864 TO 37887: POKE I,0: NEXT I\nFOR I=36864 TO 36871: POKE I,255: NEXT I\nFOR I=37888 TO 38911: POKE I,0: NEXT I\nFOR I=38400 TO 38527: POKE I,255: NEXT I\n{rand}POKE 54279,148: POKE 559,46: POKE 53277,3: POKE 704,14: POKE 53248,48\n{}POKE 756,144\n{}GRAPHICS 0\n{rand}{}V(6)=PEEK(756): V(7)=PEEK(559)\nPOKE 756,144\n{}POKE 559,46\n{}POKE 53248,0: POKE 756,224\nPRINT \"#ROM=\";V(0)\nPRINT \"#EIGEN=\";V(1)\nPRINT \"#NACHGR=\";V(2)\nPRINT \"#NURSATZ=\";V(3)\nPRINT \"#WIEDER=\";V(4)\nPRINT \"#GCHBAS=\";V(6)\nPRINT \"#GDMACTL=\";V(7)\n", lesen(0), lesen(1), lesen(2), lesen(3), lesen(4));
    let (w, mut m) = atari(a, &format!("{s}-aktivieren"), &src);
    println!("S1 {s}-aktivieren: Kollision ROM={} eigener Satz={} nach GRAPHICS={} nur Satz={} mit SDMCTL={}", w["ROM"], w["EIGEN"], w["NACHGR"], w["NURSATZ"], w["WIEDER"]);
    m.stop();
}

#[test]
fn atari_basic_speicher_schutz_ladezeit() {
    if !an() { return; }
    let (Ok(os), Ok(basic)) = (std::env::var("VC_ATARI_OSROM"), std::env::var("VC_ATARI_BASICROM")) else { eprintln!("übersprungen (VC_ATARI_OSROM und VC_ATARI_BASICROM setzen)"); return; };
    atari_messen(&Atari { os, basic: Some(basic), turbo: None }, "atari");
}

/// Das Beispiel 7.2 aus dem Konzept (Zeichensatz mit Zeilennummern), Zeile 20/30 durch die Ausgabe ersetzt
#[test]
fn atari_basic_konzeptbeispiel() {
    if !an() { return; }
    let (Ok(os), Ok(basic)) = (std::env::var("VC_ATARI_OSROM"), std::env::var("VC_ATARI_BASICROM")) else { eprintln!("übersprungen (VC_ATARI_OSROM und VC_ATARI_BASICROM setzen)"); return; };
    let bytes = muster(1024);
    let daten: String = bytes.chunks(16).enumerate().map(|(i, c)| format!("{} DATA {}\n", 2000 + i, c.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(","))).collect();
    let src = format!("10 GOSUB 1000\n20 A=PEEK(756)\n30 GOTO @f\n1000 IF PEEK(106)>156 THEN POKE 106,156:GRAPHICS 0\n1010 RESTORE 2000\n1020 FOR ZI=0 TO 1023:READ ZB:POKE 39936+ZI,ZB:NEXT ZI\n1030 POKE 756,156:RETURN\n{daten}@f: PRINT \"#CHBAS=\";A\nPRINT \"#RAMTOP=\";PEEK(106)\nPRINT \"#MEMTOP=\";PEEK(741)+256*PEEK(742)\n");
    let (w, mut m) = atari(&Atari { os, basic: Some(basic), turbo: None }, "atari-konzept", &src);
    assert_eq!(m.read_mem(39936, 1024).unwrap(), bytes);
    assert_eq!((w["CHBAS"], w["RAMTOP"]), (156, 156));
    m.stop();
}

#[test]
fn turbo_basic_speicher_schutz_ladezeit() {
    if !an() { return; }
    let (Ok(os), Ok(atr)) = (std::env::var("VC_ATARI_OSROM"), std::env::var("VC_TURBO_ATR")) else { eprintln!("übersprungen (VC_ATARI_OSROM und VC_TURBO_ATR setzen)"); return; };
    atari_messen(&Atari { os, basic: None, turbo: Some(atr.into()) }, "turbo");
    // die Kopien deiner Diskette nicht im Temp-Ordner liegen lassen
    for f in std::fs::read_dir(temp("")).unwrap().flatten() {
        if f.path().extension().is_some_and(|e| e == "atr") { std::fs::remove_file(f.path()).unwrap(); }
    }
}
