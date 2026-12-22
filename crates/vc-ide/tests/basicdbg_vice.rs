// SPDX-License-Identifier: GPL-3.0-or-later
//! BASIC-Debugger gegen ein echtes VICE (nur mit `VC_EMU_TESTS=1`; öffnet ein Emulatorfenster). `HOME` und `VC_CONFIG_DIR` auf einen Temp-Ordner
//! setzen (`CARGO_HOME`, `RUSTUP_HOME` behalten). Gemessen wurde nur mit VICE 3.10 unter macOS.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use vc_emu::{Backend, Vice};
use vc_ide::basicdbg::{Ausdruck, BasicDebug, Daten, Ebene, Karte, Namen, Stand};

const Q: &str = concat!(
    "10 T$=\"HALLO\":A=5:B%=7:DIM D(2,1):D(1,1)=2.5\n",
    "20 FOR I=1 TO 3:GOSUB 100:NEXT\n",
    "30 IF A=5 THEN GOSUB 100:A=6\n",
    "40 ::C=A+1\n",
    "50 FOR J=1 TO 2000:NEXT:PRINT \"DA\"\n",
    "60 INPUT X$\n",
    "70 END\n",
    "100 C=C+1\n",
    "110 RETURN\n",
);

fn data() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data") }

struct Lauf { v: Vice, s: BasicDebug, _d: PathBuf }

fn starten(quelle: &str, bps: &[u32]) -> Lauf {
    let d = std::env::temp_dir().join(format!("vc-basicdbg-{}-{}", std::process::id(), Instant::now().elapsed().as_nanos()));
    std::fs::create_dir_all(&d).unwrap();
    let dia = vc_basic::Dialect::load(&data(), "cbm_v2").unwrap();
    let r = vc_basic::compile_plain_cbm(quelle, &dia, &vc_basic::PlainOptions::new("a.bas", 63999), 0x0801).unwrap();
    let prg = d.join("a.prg");
    std::fs::write(&prg, &r.prg).unwrap();
    let karte = Karte::neu(&r.zeilen, &(1..=quelle.lines().count()).map(|n| vc_basic::SourceLine::new("a.bas", n)).collect::<Vec<_>>(), &[], "a.bas", Path::new(""), &r.names);
    let quellen = HashMap::from([("a.bas".to_string(), quelle.lines().map(String::from).collect())]);
    let mut v = Vice::launch_with("x64sc", prg.to_str().unwrap(), None, &[]).expect("VICE");
    let mut s = BasicDebug::neu(&mut v, Daten::laden(&data(), "c64").unwrap(), karte, &r.prg, quellen, &data(), true).expect("Sitzung");
    assert_eq!(s.stand().rom, "bestaetigt", "ROM aus data/sys/c64/basicdbg");
    for n in bps { s.haltepunkt(&mut v, *n, true).unwrap(); }
    Lauf { v, s, _d: d }
}

impl Lauf {
    fn halt(&mut self) -> Stand {
        let t = Instant::now();
        loop {
            if self.s.bearbeiten(&mut self.v, Duration::from_millis(100)).expect("bearbeiten") { break; }
            assert!(t.elapsed() < Duration::from_secs(60), "kein Halt; Stand: {:?}", self.s.stand());
        }
        self.s.stand().clone()
    }
    fn still(&mut self, ms: u64) { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) { assert!(!self.s.bearbeiten(&mut self.v, Duration::from_millis(50)).unwrap(), "unerwarteter Halt: {:?}", self.s.stand().pos); std::thread::sleep(Duration::from_millis(5)); } }
}

fn ort(st: &Stand) -> (u32, usize) { let p = st.pos.as_ref().expect("Position"); (p.nr, p.anweisung) }
fn wert<'a>(st: &'a Stand, name: &str) -> &'a str { &st.variablen.iter().find(|v| v.name == name && v.dims.is_empty()).unwrap_or_else(|| panic!("{name}: {:?}", st.variablen)).wert }

#[test]
fn haltepunkte_schritte_variablen_gegen_vice() {
    if std::env::var("VC_EMU_TESTS").is_err() { return; }
    let mut l = starten(Q, &[20]);
    l.s.weiter(&mut l.v).unwrap();
    let st = l.halt();
    eprintln!("Halt 1: {:?}", st.pos);
    assert_eq!((st.ebene, ort(&st)), (Ebene::Anweisung, (20, 1)));
    assert_eq!((wert(&st, "T$"), wert(&st, "A"), wert(&st, "B%")), ("\"HALLO\"", "5", "7"));
    let feld = st.variablen.iter().find(|v| v.name == "D").unwrap();
    assert_eq!(feld.dims, vec![3, 2]);
    assert_eq!(feld.elemente.iter().find(|e| e.index == [1, 1]).unwrap().wert, "2.5");
    assert!(!st.abweichung);

    // Anweisung für Anweisung: FOR, GOSUB, im Unterprogramm
    l.s.hinein(&mut l.v).unwrap(); let st = l.halt(); assert_eq!(ort(&st), (20, 2));
    l.s.hinein(&mut l.v).unwrap(); let st = l.halt(); assert_eq!(ort(&st), (100, 1));
    let arten: Vec<&str> = st.aufruf.iter().map(|a| a.art).collect();
    assert_eq!(arten, vec!["gosub", "for"], "{:?}", st.aufruf);
    assert_eq!((st.aufruf[0].pos.nr, st.aufruf[0].pos.anweisung), (20, 2));
    assert_eq!((st.aufruf[1].variable.as_deref(), st.aufruf[1].bis.as_deref(), st.aufruf[1].wert.as_deref()), (Some("I"), Some("3"), Some("1")));
    // Raus: zurück zum NEXT
    l.s.raus(&mut l.v).unwrap(); let st = l.halt(); eprintln!("Raus: {:?}", st.pos); assert_eq!(ort(&st), (20, 3));
    assert!(st.variablen.iter().any(|v| v.name == "C" && v.geaendert), "C hat sich geändert");
    // NEXT springt hinter FOR zurück; „Über“ das GOSUB als Ganzes
    l.s.hinein(&mut l.v).unwrap(); let st = l.halt(); assert_eq!(ort(&st), (20, 2));
    l.s.ueber(&mut l.v).unwrap(); let st = l.halt(); assert_eq!(ort(&st), (20, 3), "Über: {:?}", st.pos);
    // zeilenweise: Rest der Schleife und die Zeile verlassen
    l.s.zeilenschritt_setzen(true);
    l.s.ueber(&mut l.v).unwrap(); let st = l.halt(); assert_eq!(ort(&st), (30, 1), "Zeile über: {:?}", st.pos);
    l.s.ueber(&mut l.v).unwrap(); let st = l.halt(); assert_eq!(ort(&st), (40, 3), "Zeile über mit THEN GOSUB, die zwei leeren Anweisungen davor zählen mit: {:?}", st.pos);
    l.s.zeilenschritt_setzen(false);
    assert_eq!(wert(&st, "A"), "6");
    // die leere Anweisung `::` hält nicht: die erste Stelle der Zeile 40 ist `C=A+1`
    assert_eq!(st.pos.as_ref().unwrap().spalte.map(|(a, b)| &"40 ::C=A+1"[a..b]), Some("C=A+1"));
    // Haltepunkt bei laufendem Programm, „bis Zeile“
    l.s.bis_zeile(&mut l.v, 60).unwrap(); let st = l.halt(); assert_eq!(ort(&st), (60, 1));
    // INPUT: ein Halt davor, dann wartet die Maschine; Pause hält mitten in der Anweisung
    l.s.weiter(&mut l.v).unwrap(); l.still(1500);
    l.s.pause(&mut l.v).unwrap();
    let st = l.s.stand().clone();
    eprintln!("Pause bei INPUT: {:?} {:?}", st.ebene, st.pos);
    assert_eq!((st.ebene, st.pos.as_ref().map(|p| p.nr)), (Ebene::Mitten, Some(60)));
    // Ende: nach der Eingabe läuft das Programm bis READY
    l.s.weiter(&mut l.v).unwrap();
    l.v.type_text(&vc_emu::ascii_to_petscii("X\n")).unwrap();
    l.still(2000);
    assert!(l.s.stand().beendet, "Programmende erkannt");
    l.v.stop();
}

/// Bedingungen und Ignorier-Zähler: der Emulator hält bei jedem Durchlauf der Zeile, der Host liest die Variablen und entscheidet
#[test]
fn bedingte_haltepunkte_gegen_vice() {
    if std::env::var("VC_EMU_TESTS").is_err() { return; }
    let q = concat!(
        "10 S=0:DIM F(3):P%=0\n",
        "20 FOR I=1 TO 200:F(2)=I:N$=MID$(\"abcdefgh\",1+(I AND 7),1):GOSUB 100:NEXT\n",
        "30 END\n",
        "100 S=S+I:P%=I\n",
        "110 RETURN\n",
    );
    let mut l = starten(q, &[]);
    let dia = vc_basic::Dialect::load(&data(), "cbm_v2").unwrap();
    let prg = vc_basic::compile_plain_cbm(q, &dia, &vc_basic::PlainOptions::new("a.bas", 63999), 0x0801).unwrap().prg;
    let namen = Namen::aus_programm(&Daten::laden(&data(), "c64").unwrap()[0], &prg, &[]);
    let bed = |t: &str| Some(Ausdruck::lesen(t, &namen).unwrap_or_else(|e| panic!("{t}: {e}")));
    // nur Ignorieren: beim fünften Durchlauf
    l.s.punkt_setzen(&mut l.v, 100, None, 4).unwrap();
    l.s.weiter(&mut l.v).unwrap();
    let st = l.halt(); assert_eq!((ort(&st), wert(&st, "I"), st.punkte[0].hits), ((100, 1), "5", 5));
    // Zahl, Vergleich und Verknüpfung; S ist beim Halt die Summe bis I-1
    l.s.punkt_setzen(&mut l.v, 100, bed("i>=50 and s>1000"), 0).unwrap();
    let t = Instant::now();
    l.s.weiter(&mut l.v).unwrap();
    let st = l.halt(); eprintln!("bis I=50 mit Bedingung: {:?}, {} Durchläufe", t.elapsed(), st.punkte[0].hits);
    assert_eq!((wert(&st, "I"), wert(&st, "S"), st.fehler.clone()), ("50", "1225", None));
    // String, Feldelement, Ganzzahl und Funktionen, wie sie das ROM gerade abgelegt hat
    l.s.punkt_setzen(&mut l.v, 100, bed("n$=\"d\" and f(2)=i and p%>80 and len(n$)=1 and asc(n$)=68 and mid$(n$,1,1)<\"e\""), 0).unwrap();
    l.s.weiter(&mut l.v).unwrap();
    let st = l.halt(); assert_eq!((wert(&st, "I"), wert(&st, "N$"), wert(&st, "P%")), ("83", "\"D\"", "82"));
    l.s.punkt_setzen(&mut l.v, 100, bed("s=5050 and peek(44)=8"), 0).unwrap();
    l.s.weiter(&mut l.v).unwrap();
    assert_eq!(wert(&l.halt(), "I"), "101");
    // trifft nie zu: das Programm läuft zu Ende
    l.s.punkt_setzen(&mut l.v, 100, bed("i>1000"), 0).unwrap();
    let t = Instant::now();
    l.s.weiter(&mut l.v).unwrap();
    while !l.s.stand().beendet { assert!(!l.s.bearbeiten(&mut l.v, Duration::from_millis(50)).unwrap(), "unerwarteter Halt"); assert!(t.elapsed() < Duration::from_secs(60)); }
    eprintln!("99 Durchläufe mit falscher Bedingung bis READY: {:?}", t.elapsed());
    l.v.stop();
}

/// Das Beispiel `examples/c64/basic_debug`, gebaut wie in der IDE: die Bedingungen aus seinem Kopfkommentar halten, wo er es sagt
#[test]
fn beispiel_zum_debuggen_gegen_vice() {
    if std::env::var("VC_EMU_TESTS").is_err() { return; }
    let d = std::env::temp_dir().join(format!("vc-basicdbg-beispiel-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let quelle = std::fs::read_to_string(data().join("../examples/c64/basic_debug/basic_debug.bas")).unwrap();
    std::fs::write(d.join("a.bas"), &quelle).unwrap();
    let r = vc_ide::build::build(&vc_ide::build::Ctx { root: &d, data: &data() }, "a.bas", Some("c64")).unwrap();
    assert_eq!(r["ok"], true, "{r}");
    let karte = Karte::lesen(&d.join(r["bmap"].as_str().expect("bmap"))).expect("Karte");
    let artefakt = d.join(r["artifact"].as_str().unwrap());
    let prg = std::fs::read(&artefakt).unwrap();
    let daten = Daten::laden(&data(), "c64").unwrap();
    let namen = Namen::aus_programm(&daten[0], &prg, &karte.namen);
    let quellen = HashMap::from([("a.bas".to_string(), quelle.lines().map(String::from).collect())]);
    let mut v = Vice::launch_with("x64sc", artefakt.to_str().unwrap(), None, &[]).expect("VICE");
    let s = BasicDebug::neu(&mut v, daten, karte, &prg, quellen, &data(), true).expect("Sitzung");
    let mut l = Lauf { v, s, _d: d };
    let bed = |t: &str| Some(Ausdruck::lesen(t, &namen).unwrap_or_else(|e| panic!("{t}: {e}")));
    l.s.punkt_setzen(&mut l.v, 1020, bed("r=3 or p(r)>50"), 0).unwrap();
    l.s.weiter(&mut l.v).unwrap();
    assert_eq!(wert(&l.halt(), "R"), "3");
    l.s.punkt_setzen(&mut l.v, 1020, None, 0).unwrap();
    l.s.punkt_setzen(&mut l.v, 1040, bed("best=58 and len(balken$)>5"), 0).unwrap();
    l.s.haltepunkt(&mut l.v, 1020, false).unwrap();
    l.s.weiter(&mut l.v).unwrap();
    let st = l.halt(); assert_eq!((ort(&st), wert(&st, "R")), ((1040, 1), "4"), "{:?}", st.variablen);
    l.v.stop();
}

/// Ein Lauf über erzeugte Zeilen (wie ein Loader) und die Bedingung „vor der ersten erzeugten Zeile“
#[test]
fn erzeugte_zeilen_werden_ueberlaufen() {
    if std::env::var("VC_EMU_TESTS").is_err() { return; }
    let q = "10 GOSUB 1000\n20 END\n1000 FOR K=1 TO 500:L=L+1:NEXT\n1010 RETURN\n";
    let mut l = starten(q, &[10]);
    for n in [1000u32, 1010] { l.s.karte_mut().zeilen.get_mut(&n).unwrap().erzeugt = true; }
    l.s.weiter(&mut l.v).unwrap(); assert_eq!(ort(&l.halt()), (10, 1));
    let t = Instant::now();
    l.s.hinein(&mut l.v).unwrap(); let st = l.halt();
    eprintln!("Schritt über 1500 erzeugte Anweisungen: {:?}", t.elapsed());
    assert_eq!(ort(&st), (20, 1));
    assert!(t.elapsed() < Duration::from_secs(10), "Bedingung im Emulator statt Halt je Anweisung");
    l.v.stop();
}

/// Ein echtes Programm mit DATA-Loader, gebaut wie in der IDE: die erzeugten Zeilen kommen aus der `bmap.json`, „Hinein“ in `GOSUB @load_hero` hält erst wieder im eigenen Quelltext
#[test]
fn data_loader_programm_gegen_vice() {
    if std::env::var("VC_EMU_TESTS").is_err() { return; }
    let d = std::env::temp_dir().join(format!("vc-basicdbg-loader-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("graphics")).unwrap();
    std::fs::copy(data().join("../testdata/beispiele/c64/sprite_demo/graphics/hero.vcsprite"), d.join("graphics/hero.vcsprite")).unwrap();
    let quelle = "A=1\nGOSUB @load_hero\nA=2\n@w: GOTO @w\n#include \"graphics/hero.vcsprite\" loader\n";
    std::fs::write(d.join("a.bas"), quelle).unwrap();
    let r = vc_ide::build::build(&vc_ide::build::Ctx { root: &d, data: &data() }, "a.bas", Some("c64")).unwrap();
    assert_eq!(r["ok"], true, "{r}");
    let karte = Karte::lesen(&d.join(r["bmap"].as_str().expect("bmap"))).expect("Karte");
    assert!(karte.erzeugt_ab().is_some(), "der Loader steht als erzeugter Anhang am Ende");
    let (halt_nr, ziel_nr) = (karte.nummer("a.bas", 2).unwrap(), karte.nummer("a.bas", 3).unwrap());
    let artefakt = d.join(r["artifact"].as_str().unwrap());
    let prg = std::fs::read(&artefakt).unwrap();
    let quellen = HashMap::from([("a.bas".to_string(), quelle.lines().map(String::from).collect())]);
    let mut v = Vice::launch_with("x64sc", artefakt.to_str().unwrap(), None, &[]).expect("VICE");
    let mut s = BasicDebug::neu(&mut v, Daten::laden(&data(), "c64").unwrap(), karte, &prg, quellen, &data(), true).expect("Sitzung");
    s.haltepunkt(&mut v, halt_nr, true).unwrap();
    let mut l = Lauf { v, s, _d: d };
    l.s.weiter(&mut l.v).unwrap();
    let st = l.halt(); assert_eq!(ort(&st), (halt_nr, 1)); assert_eq!(wert(&st, "A"), "1");
    l.s.hinein(&mut l.v).unwrap();
    let st = l.halt(); assert_eq!(ort(&st), (ziel_nr, 1), "{:?}", st.pos);
    assert!(!st.abweichung, "der Loader ändert das Programm im Speicher nicht");
    assert!(st.variablen.iter().any(|x| x.name == "A"));
    l.v.stop();
}
