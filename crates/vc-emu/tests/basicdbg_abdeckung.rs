// SPDX-License-Identifier: GPL-3.0-or-later
//! Spike M0, Messungen 3 und 4: welche Anweisungen treffen die Haltepunkte `$A7E4` (Ziel von `IGONE`) und `$A7ED` (Verteiler), und
//! stimmen Zeile und Anweisungsstelle aus `CURLIN`/`TXTPTR`. Nur mit `VC_EMU_TESTS=1`.
#[path = "basicdbg/decoder.rs"]
mod decoder;
#[path = "basicdbg/mon.rs"]
mod mon;
use decoder::{stelle, zeilen, Zeile};
use mon::Mon;
use std::time::Duration;

const ALT: u16 = 0xA7E4;
const ORT: u16 = 0xA7ED;

struct Halt { ort: u16, zeile: u16, txtptr: u16, a: u8, sp: u8 }

fn vorbereiten(quelle: &str, extra: &[&str]) -> (Mon, Vec<Zeile>) {
    let mut m = Mon::start(extra);
    m.hochfahren();
    m.schreiben(0xC000, &[0x60]);
    let p = mon::prg(quelle);
    m.laden(&p);
    let z = zeilen(&p[2..], 0x0801, 0x0801);
    (m, z)
}

/// Alle Treffer, bis `still` lang keiner mehr kommt (höchstens `max`)
fn sammeln(m: &mut Mon, orte: &[(u32, u16)], still: Duration, max: usize) -> Vec<Halt> {
    let mut out = vec![];
    while out.len() < max {
        let Some(cp) = m.warte(still) else { break };
        let ort = orte.iter().find(|o| o.0 == cp).map_or(0, |o| o.1);
        let z = m.lesen(0x39, 2);
        let t = m.lesen(0x7A, 2);
        let (_, a, sp) = m.sp();
        out.push(Halt { ort, zeile: u16::from_le_bytes([z[0], z[1]]), txtptr: u16::from_le_bytes([t[0], t[1]]), a, sp });
        m.cont();
    }
    out
}

fn start(m: &mut Mon, orte: &[u16]) -> Vec<(u32, u16)> {
    let cps = orte.iter().map(|&a| (m.halt_bei(a), a)).collect();
    m.tippen("RUN\n");
    m.cont();
    cps
}

/// `zeile:anweisung`, hinter `THEN` mit `+n`, Direktmodus `D`, leere Anweisung mit `-`
fn text(h: &Halt, z: &[Zeile]) -> String {
    if h.zeile >= 0xFF00 { return "D".into(); }
    let Some(l) = z.iter().find(|l| l.nr == h.zeile) else { return format!("{}:?", h.zeile) };
    // an `$A7E4` zeigt `TXTPTR` auf das Byte davor (`:` oder Zeilenkopf), an `$A7ED` auf das erste Zeichen der Anweisung
    let ptr = if h.ort == ALT { h.txtptr + 1 } else { h.txtptr };
    let Some(s) = stelle(l, ptr) else { return format!("{}:?", h.zeile) };
    let leer = l.tokens.get(s.offset).map_or(true, |&c| c == b':');
    let then = if s.nach_then > 0 { format!("+{}", s.nach_then) } else { String::new() };
    format!("{}:{}{then}{}", h.zeile, s.anweisung, if leer { "-" } else { "" })
}

const ARTEN: &str = r#"10 A=1:B=2:PRINT "s10"
20 IF A=1 THEN PRINT "x":PRINT "y"
30 IF A=1 THEN 50
40 PRINT "nie"
50 ON B GOTO 40,70
70 ON A GOSUB 200:PRINT "nach"
80 FOR I=1 TO 3:X=X+1:NEXT
90 REM hallo:PRINT 1
100 DATA 1,2,3:PRINT 2
110 READ Q:RESTORE
120 IF A=0 THEN PRINT "nie":PRINT "nie"
130 ::PRINT 3:
140 DEF FN F(X)=X*2:Z=FN F(3)
150 SYS 49152:PRINT 5
160 IF A=1 THEN GOSUB 200
170 IF A=1 THEN IF B=2 THEN PRINT ":a:"
180 A$="x:y":PRINT A$
190 END
200 RETURN
"#;

#[test]
fn abdeckung_und_stelle() {
    if !mon::messen() { return; }
    let _e = mon::sperre();
    let (mut m, z) = vorbereiten(ARTEN, &[]);
    let cps = start(&mut m, &[ALT, ORT]);
    let hits = sammeln(&mut m, &cps, Duration::from_secs(2), 400);
    let folge = |o: u16| hits.iter().filter(|h| h.ort == o).map(|h| text(h, &z)).collect::<Vec<_>>();
    let (alt, neu) = (folge(ALT), folge(ORT));
    eprintln!("$A7E4 ({}): {}", alt.len(), alt.join(" "));
    eprintln!("$A7ED ({}): {}", neu.len(), neu.join(" "));
    let mut t: Vec<String> = hits.iter().filter(|h| h.ort == ORT && text(h, &z).ends_with('-')).map(|h| format!("{} A=${:02X}", text(h, &z), h.a)).collect();
    t.dedup();
    eprintln!("leere Anweisungen an $A7ED: {t:?}");
    let sps: std::collections::BTreeSet<u8> = hits.iter().filter(|h| h.ort == ORT).map(|h| h.sp).collect();
    eprintln!("SP-Werte an $A7ED: {sps:02X?}");
    let soll = "D 10:0 10:1 10:2 20:0 20:0+1 20:1 30:0 50:0 70:0 200:0 70:1 80:0 80:1 80:2 80:1 80:2 80:1 80:2 90:0 100:0 100:1 110:0 110:1 120:0 130:0- 130:1- 130:2 140:0 140:1 150:0 150:1 160:0 160:0+1 200:0 170:0 170:0+1 170:0+2 180:0 180:1 190:0";
    let ohne_leer = |v: &[String]| v.iter().filter(|s| !s.ends_with('-')).cloned().collect::<Vec<_>>();
    let soll_v: Vec<String> = soll.split(' ').map(String::from).collect();
    assert_eq!(ohne_leer(&neu), ohne_leer(&soll_v), "$A7ED trifft jede Anweisung");
    let soll_alt: Vec<String> = ohne_leer(&soll_v).into_iter().filter(|s| !s.contains('+')).collect();
    assert_eq!(ohne_leer(&alt), soll_alt, "$A7E4 lässt genau die Anweisungen hinter THEN aus");
    // Orakel: die Ausgabe des Programms
    let b = mon::bildschirm(&m.lesen(0x0400, 1000));
    eprintln!("Bildschirm: {:?}", b.iter().filter(|z| !z.is_empty()).collect::<Vec<_>>());
    assert!(!b.iter().any(|z| z.contains("NIE")) && b.iter().any(|z| z == "X:Y"));
}

#[test]
fn input_get_fehler_direktmodus_new() {
    if !mon::messen() { return; }
    let _e = mon::sperre();
    // INPUT: die Anweisung wartet; Pause trifft mitten hinein
    {
        let (mut m, z) = vorbereiten("10 INPUT A$\n20 PRINT A$\n", &[]);
        let cps = start(&mut m, &[ORT]);
        let h = sammeln(&mut m, &cps, Duration::from_secs(2), 10);
        eprintln!("INPUT: {:?}", h.iter().map(|h| text(h, &z)).collect::<Vec<_>>());
        m.cmd(0x81, &[]).unwrap();
        let (pc, _, _) = m.sp();
        eprintln!("INPUT: Pause bei wartendem INPUT: CURLIN {}, PC ${pc:04X}", decoder::w(&m.lesen(0x39, 2), 0));
        m.tippen("Q\n");
        m.cont();
        let h = sammeln(&mut m, &cps, Duration::from_secs(2), 10);
        eprintln!("INPUT nach Eingabe: {:?}", h.iter().map(|h| text(h, &z)).collect::<Vec<_>>());
        assert_eq!(h.len(), 1);
    }
    // GET-Schleife trifft bei jedem Durchlauf
    {
        let (mut m, z) = vorbereiten("10 GET K$:IF K$=\"\" THEN 10\n20 END\n", &[]);
        let cps = start(&mut m, &[ORT]);
        let h = sammeln(&mut m, &cps, Duration::from_secs(2), 40);
        eprintln!("GET: {:?}", h.iter().take(7).map(|h| text(h, &z)).collect::<Vec<_>>());
        assert_eq!(h.len(), 40);
    }
    // Fehler, danach Direktmodus
    {
        let (mut m, z) = vorbereiten("10 A=1\n20 PRINT 1/0\n30 PRINT 2\n", &[]);
        let cps = start(&mut m, &[ORT]);
        let h = sammeln(&mut m, &cps, Duration::from_secs(2), 10);
        eprintln!("Fehler: {:?}, danach CURLIN ${:04X}", h.iter().map(|h| text(h, &z)).collect::<Vec<_>>(), decoder::w(&m.lesen(0x39, 2), 0));
        m.tippen("PRINT 5\n");
        m.cont();
        let h = sammeln(&mut m, &cps, Duration::from_secs(2), 10);
        eprintln!("Direktbefehl: {:?}", h.iter().map(|h| format!("CURLIN ${:04X} TXTPTR ${:04X}", h.zeile, h.txtptr)).collect::<Vec<_>>());
        assert_eq!(h.len(), 1);
        assert!(h[0].zeile >= 0xFF00 && h[0].txtptr < 0x0400, "Direktzeile liegt im Eingabepuffer");
    }
    // NEW im Programm
    {
        let (mut m, z) = vorbereiten("10 PRINT 1\n20 NEW\n30 PRINT 2\n", &[]);
        let cps = start(&mut m, &[ORT]);
        let h = sammeln(&mut m, &cps, Duration::from_secs(2), 10);
        eprintln!("NEW: {:?}, Link bei $0801 danach ${:04X}", h.iter().map(|h| text(h, &z)).collect::<Vec<_>>(), decoder::w(&m.lesen(0x0801, 2), 0));
    }
    // LOAD im Programm (virtuelles Laufwerk auf einen Temp-Ordner): das neue Programm läuft, die Zeilen stammen nicht mehr aus dem Build
    {
        let dir = std::env::temp_dir().join(format!("vc-basicdbg-m0-fs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("zwei"), mon::prg("10 PRINT \"zwei\"\n20 END\n")).unwrap();
        let d = dir.to_string_lossy().into_owned();
        let (mut m, z) = vorbereiten("10 PRINT 1:LOAD\"zwei\",8\n", &["+drive8truedrive", "-busdevice8", "-devicebackend8", "1", "-fs8", &d]);
        let cps = start(&mut m, &[ORT]);
        let h = sammeln(&mut m, &cps, Duration::from_secs(4), 10);
        let p = mon::prg("10 PRINT 1:LOAD\"zwei\",8\n");
        let chg = m.lesen(0x0801, p.len() - 2) != p[2..];
        eprintln!("LOAD: {:?}, Programm im Speicher anders: {chg}", h.iter().map(|h| text(h, &z)).collect::<Vec<_>>());
        eprintln!("LOAD Bildschirm: {:?}", mon::bildschirm(&m.lesen(0x0400, 1000)).into_iter().filter(|z| !z.is_empty()).collect::<Vec<_>>());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Programme, die `IGONE` (`$0308`) umbiegen: welcher Ort trifft weiter?
#[test]
fn umgebogener_vektor() {
    if !mon::messen() { return; }
    let _e = mon::sperre();
    // Rumpf bei $C0E4 (nur das High-Byte des Vektors ändert sich): entweder Sprung in die ROM-Schleife oder eine eigene Schleife
    for (name, rumpf) in [("JMP ins ROM", "76,228,167"), ("eigene Schleife über $A7ED", "32,115,0,32,237,167,76,174,167")] {
        let n = rumpf.split(',').count();
        let quelle = format!("10 FOR I=0 TO {}:READ B:POKE 49380+I,B:NEXT\n20 POKE 777,192\n30 PRINT 1\n40 PRINT 2\n50 END\n60 DATA {rumpf}\n", n - 1);
        let (mut m, z) = vorbereiten(&quelle, &[]);
        let cps = start(&mut m, &[ALT, ORT]);
        let h = sammeln(&mut m, &cps, Duration::from_secs(2), 200);
        for o in [ALT, ORT] {
            let t: Vec<String> = h.iter().filter(|h| h.ort == o && (30..=50).contains(&h.zeile)).map(|h| text(h, &z)).collect();
            eprintln!("{name}: ${o:04X} trifft in Zeile 30 bis 50: {t:?}");
        }
        eprintln!("{name}: IGONE danach ${:04X}", decoder::w(&m.lesen(0x0308, 2), 0));
    }
}

/// Programmende und Fehler: `CURLIN` allein zeigt sie nicht. Trifft ein Haltepunkt am `READY.`-Einsprung (`$A474`)?
#[test]
fn ende_und_fehler() {
    if !mon::messen() { return; }
    let _e = mon::sperre();
    const BEREIT: u16 = 0xA474;
    for (name, quelle) in [("END", "10 a=1\n20 END\n"), ("letzte Zeile", "10 a=1\n"), ("?SYNTAX ERROR", "10 a=1\n20 PRINT )\n30 a=2\n"), ("STOP", "10 STOP\n")] {
        let (mut m, z) = vorbereiten(quelle, &[]);
        let cps = start(&mut m, &[ORT, BEREIT]);
        let h = sammeln(&mut m, &cps, Duration::from_secs(2), 10);
        let t: Vec<String> = h.iter().map(|h| if h.ort == BEREIT { format!("READY (CURLIN ${:04X})", h.zeile) } else { text(h, &z) }).collect();
        eprintln!("{name}: {t:?}");
        assert_eq!(h.last().map(|h| h.ort), Some(BEREIT), "{name}");
    }
}
