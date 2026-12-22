// SPDX-License-Identifier: GPL-3.0-or-later
//! Spike M0, Messung 2: Bedingung im Emulator (Monitorbefehl 0x22) mit Speicherzugriff auf `CURLIN`, `TXTPTR` und auf `SP`, dazu ihre
//! Kosten. Nur mit `VC_EMU_TESTS=1`.
#[path = "basicdbg/decoder.rs"]
mod decoder;
#[path = "basicdbg/mon.rs"]
mod mon;
use mon::Mon;
use std::time::{Duration, Instant};

const ORT: u16 = 0xA7ED;

fn zeile_ist(nr: u16) -> String { format!("(@cpu:$39 == ${:x}) && (@cpu:$3a == ${:x})", nr & 0xFF, nr >> 8) }

fn vorbereiten(quelle: &str, extra: &[&str]) -> Mon {
    let mut m = Mon::start(extra);
    m.hochfahren();
    m.schreiben(0xC000, &[0x60]);
    m.laden(&mon::prg(quelle));
    m
}

const SCHLEIFE: &str = "10 T=TI:FOR I=1 TO 1500:A=A+1:B=B+A:NEXT:D=TI-T\n900 SYS 49152\n910 GOTO 910\n";

fn variable(m: &mut Mon, name: &str) -> f64 {
    let p = decoder::Zeiger::lesen(&m.lesen(0x2B, 14));
    let v = decoder::skalare(&m.lesen(p.vartab, (p.arytab - p.vartab) as usize));
    match v.iter().find(|x| x.0 == name).unwrap().1 { decoder::Wert::Zahl(x) => x, _ => panic!() }
}

#[test]
fn schreibweisen() {
    if !mon::messen() { return; }
    let _e = mon::sperre();
    let mut m = vorbereiten(SCHLEIFE, &[]);
    let cp = m.halt_bei(ORT);
    for t in ["@cpu:$39 == $84", "@ram:$39 == $84", "@$39 == $84", "@cpu:($39) == $84", "(@cpu:$39 == $84) && (@cpu:$3a == $03)", "(@cpu:$39 == $84) && (@cpu:$3a == $03) && (@cpu:$7a == $10)", "SP >= $f8", "RL == $10"] {
        eprintln!("{t:?}: {}", match m.bedingung(cp, t) { Ok(()) => "angenommen".to_string(), Err(e) => format!("abgelehnt (Fehler 0x{e:02X})") });
    }
    let viele = (0..12).map(|i| format!("({})", zeile_ist(900 + i))).collect::<Vec<_>>().join(" || ");
    eprintln!("12 Zeilen in einer Bedingung ({} Zeichen): {:?}", viele.len(), if viele.len() <= 255 { m.bedingung(cp, &viele) } else { Err(0) });
}

/// Zeit vom `RUN` bis zum Halt in Zeile 900
fn lauf(warp: bool, punkte: &[(u16, Option<String>)]) -> (f64, f64, u16, usize) {
    let extra: &[&str] = if warp { &["-warp"] } else { &[] };
    let mut m = vorbereiten(SCHLEIFE, extra);
    for (a, c) in punkte { let cp = m.halt_bei(*a); if let Some(c) = c { m.bedingung(cp, c).expect("Bedingung"); } }
    m.tippen("RUN\n");
    let t = Instant::now();
    m.cont();
    assert!(m.warte(Duration::from_secs(180)).is_some(), "kein Halt");
    let wand = t.elapsed().as_secs_f64();
    let zeile = decoder::w(&m.lesen(0x39, 2), 0);
    let d = variable(&mut m, "D");
    let mut weitere = 0;
    m.cont();
    while m.warte(Duration::from_millis(500)).is_some() && weitere < 3 { weitere += 1; m.cont(); }
    (wand, d, zeile, weitere)
}

#[test]
fn kosten() {
    if !mon::messen() { return; }
    let _e = mon::sperre();
    eprintln!("Lauf | Warp | Zeit bis Halt s | D (Jiffies) | Halt in Zeile");
    for warp in [false, true] {
        // Vergleich: ein Haltepunkt, den nur Zeile 900 erreicht (kostet je Anweisung nichts)
        let faelle: Vec<(&str, Vec<(u16, Option<String>)>)> = vec![
            ("ohne Zeilenhaltepunkt", vec![(0xC000, None)]),
            ("1 Bedingung", vec![(ORT, Some(zeile_ist(900)))]),
            ("10 Haltepunkte mit Bedingung", (0..10).map(|i| (ORT, Some(zeile_ist(900 + i * 1000)))).collect()),
            ("50 Haltepunkte mit Bedingung", (0..50).map(|i| (ORT, Some(zeile_ist(900 + i * 1000)))).collect()),
        ];
        for (name, p) in faelle {
            let (wand, d, zeile, weitere) = lauf(warp, &p);
            eprintln!("{name} | {warp} | {wand:.2} | {d} | {}", if p[0].0 == 0xC000 { "-".into() } else { zeile.to_string() });
            if p[0].0 == ORT { assert_eq!(zeile, 900); assert_eq!(weitere, 0, "die Zeile hat eine Anweisung: ein Halt"); }
        }
    }
}

/// Genau eine Anweisung (Zeile und `TXTPTR`) und „Raus“ über `SP`, ohne Halt je Anweisung
#[test]
fn anweisung_und_raus() {
    if !mon::messen() { return; }
    let _e = mon::sperre();
    let q = "10 GOSUB 100:PRINT \"DA\"\n20 END\n100 FOR I=1 TO 50:A=A+1:NEXT:A=A+1\n110 RETURN\n";
    let mut m = vorbereiten(q, &[]);
    let p = mon::prg(q);
    let z = decoder::zeilen(&p[2..], 0x0801, 0x0801);
    // dritte Anweisung hinter dem zweiten `:` der Zeile 100 (NEXT)
    let l = z.iter().find(|l| l.nr == 100).unwrap();
    let ptr = l.addr + 4 + decoder::trenner(&l.tokens)[1] as u16 + 1;
    let cp = m.halt_bei(ORT);
    m.bedingung(cp, &format!("{} && (@cpu:$7a == ${:x}) && (@cpu:$7b == ${:x})", zeile_ist(100), ptr & 0xFF, ptr >> 8)).unwrap();
    m.tippen("RUN\n");
    m.cont();
    assert!(m.warte(Duration::from_secs(10)).is_some());
    let t = m.lesen(0x7A, 2);
    let s = decoder::stelle(l, u16::from_le_bytes([t[0], t[1]])).unwrap();
    eprintln!("Anweisungs-Haltepunkt: Zeile {} Anweisung {}", s.zeile, s.anweisung);
    assert_eq!((s.zeile, s.anweisung), (100, 2));
    // Raus: Lage des GOSUB-Eintrags im Stack bestimmen, dann „SP so hoch, dass er weg ist“
    let (_, _, sp) = m.sp();
    let seite = m.lesen(0x0100, 256);
    let mut p = sp as usize + 3;
    while seite[p] == 0x81 { p += 18; }
    assert_eq!(seite[p], 0x8D, "GOSUB-Eintrag unter den FOR-Einträgen");
    m.loeschen(cp);
    let cp = m.halt_bei(ORT);
    m.bedingung(cp, &format!("SP >= ${:x}", p + 2)).unwrap();
    let t0 = Instant::now();
    m.cont();
    assert!(m.warte(Duration::from_secs(10)).is_some());
    let zeile = decoder::w(&m.lesen(0x39, 2), 0);
    let (_, _, sp2) = m.sp();
    eprintln!("Raus per SP-Bedingung: SP ${sp:02X} -> ${sp2:02X} (Grenze ${:02X}), Halt in Zeile {zeile} nach {:.2} s", p + 2, t0.elapsed().as_secs_f64());
    assert_eq!(zeile, 10);
}

/// Messung 6: ROM-Erkennung über Prüfsummen (es wird nichts gespeichert)
#[test]
fn rom_erkennung() {
    if !mon::messen() { return; }
    let _e = mon::sperre();
    let mut m = Mon::start(&[]);
    m.hochfahren();
    let b = m.banks();
    let basic = m.lesen_bank(b.rom, 0xA000, 8192);
    let kernal = m.lesen_bank(b.rom, 0xE000, 8192);
    let (cb, ck) = (decoder::crc32(&basic), decoder::crc32(&kernal));
    eprintln!("BASIC CRC32 {cb:08X}, KERNAL CRC32 {ck:08X}");
    assert_eq!(cb, 0xF833_D117, "data/roms/known.json: c64.basic.901226-01");
    for (a, n) in [(0xA7E4u16, 9usize), (0xA7ED, 16)] { eprintln!("Signatur ${a:04X}, {n} Byte: CRC32 {:08X}", decoder::crc32(&m.lesen(a, n))); }
    let v = decoder::w(&m.lesen(0x0308, 2), 0);
    eprintln!("IGONE $0308 = ${v:04X}; $01 = ${:02X}", m.lesen(1, 1)[0]);
    assert_eq!(v, 0xA7E4);
    m.laufen(Duration::from_millis(100));
}
