// SPDX-License-Identifier: GPL-3.0-or-later
//! Debug-Sitzung der Oberfläche (E6): startet den Arbeits-Thread aus `debug.rs`, gleicht Haltepunkte des Editors ab (Zeile ↔ Adresse über den letzten Build),
//! liefert das Zustandsabbild als JSON (`debug_state`) und nimmt Befehle an (`debug_cmd`). In der Prüfbrücke (`VC_TEST_NO_SPAWN`) läuft statt eines Emulators
//! eine Attrappe (`VC_TEST_FAKE_DEBUG=1`), die ein Programm nur durch die Länge der Befehle abläuft.
use crate::debug::{Cmd, Debugger, Snap};
use crate::docstore::Fehler;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

pub struct Sitzung {
    pub dbg: Debugger, pub info: crate::bau::Info, bps_an: HashSet<u16>, run_to: Option<(u16, bool)>, fehler_seq: u32, notizen: usize,
    reg_alt: Option<[u16; 6]>, reg_neu: Option<[u16; 6]>, meldungen: Vec<(bool, String)>, root: PathBuf, data: PathBuf, system: String, test: bool, frame_seq_gesendet: u64,
    /// Befehlssatz des Ziels, für die Befehle im CPU-Verlauf (Rückblick)
    cpu: vc_target::Cpu,
    /// Adresse → Name der Chip-Register des Zielsystems (data/chips), für „Namen statt Zahlen“
    chipnamen: HashMap<u16, String>,
    /// BASIC-Sicht: Zuordnung Zeile ↔ Quelltext (nur natives BASIC auf dem C64 mit VICE) und die Haltepunkte des Editors als Zeilennummern
    basic: Option<vc_ide::basicdbg::Karte>,
    basic_bps: HashSet<u32>,
    /// die Variablen des BASIC-Programms, gegen die Bedingungen geprüft werden
    basic_namen: vc_ide::basicdbg::Namen,
    /// warum es bei einem BASIC-Programm keine BASIC-Sicht gibt
    basic_grund: Option<String>,
}

/// Haltepunkte nach Zeilennummer erscheinen in der Punkteliste mit dieser Kennung (Assembler-Punkte zählen ab 1)
const BASIC_PUNKT: u32 = 1_000_000;

fn basic_adressen(k: &vc_ide::basicdbg::Karte, bps: &HashMap<String, Vec<usize>>) -> HashSet<u32> {
    bps.iter().flat_map(|(rel, zeilen)| zeilen.iter().filter_map(|l| k.nummer(rel, *l))).collect()
}

/// Was der BASIC-Debugger braucht, aus dem letzten Build
fn basic_start(data: &std::path::Path, root: &std::path::Path, info: &crate::bau::Info, karte: &vc_ide::basicdbg::Karte, bps: &HashSet<u32>, pruefen: bool) -> Option<crate::debug::BasicStart> {
    let prg = std::fs::read(&info.artifact).ok()?;
    let quellen = karte.dateien.iter().filter_map(|f| std::fs::read(root.join(f)).ok().map(|b| (f.clone(), String::from_utf8_lossy(&b).lines().map(String::from).collect()))).collect();
    Some(crate::debug::BasicStart { data: data.to_path_buf(), karte: karte.clone(), prg, quellen, bps: bps.iter().copied().collect(), pruefen })
}

fn basic_namen(data: &std::path::Path, info: &crate::bau::Info, karte: &vc_ide::basicdbg::Karte) -> Option<vc_ide::basicdbg::Namen> {
    let daten = vc_ide::basicdbg::Daten::laden(data, "c64").ok()?.into_iter().next()?;
    Some(vc_ide::basicdbg::Namen::aus_programm(&daten, &std::fs::read(&info.artifact).ok()?, &karte.namen))
}

/// Namen der Chip-Register (`chip.regname`, klein) je Adresse
fn chipnamen(data: &std::path::Path, target: &str) -> HashMap<u16, String> {
    let mut m = HashMap::new();
    if let Some(cs) = crate::einst::chips_info(data, target)["chips"].as_array() {
        for c in cs { let id = c["id"].as_str().unwrap_or(""); for r in c["regs"].as_array().into_iter().flatten() { if let (Some(a), Some(n)) = (r["addr"].as_u64(), r["name"].as_str()) { if a < 0x10000 { m.entry(a as u16).or_insert_with(|| format!("{id}.{n}")); } } } }
    }
    m
}

/// Bezeichner für eine Adresse: Symbol des Builds (ohne `.` vor mit), sonst Chip-Register
fn name_genau(info: &crate::bau::Info, chips: &HashMap<u16, String>, a: u16) -> Option<String> {
    let mut best: Option<&str> = None;
    for (n, v) in &info.symbols { if *v == a as i64 { best = match best { None => Some(n), Some(b) => { let (bd, nd) = (b.contains('.'), n.contains('.')); if (bd, b.len(), b) > (nd, n.len(), n.as_str()) { Some(n) } else { Some(b) } } } } }
    best.map(String::from).or_else(|| chips.get(&a).cloned())
}

/// Name zu einer Adresse, notfalls `name+1` bis `name+3` (Felder und Tabellen hinter einem Label)
fn name_zu(info: &crate::bau::Info, chips: &HashMap<u16, String>, a: u16) -> Option<String> {
    (0..=3u16).find_map(|k| { let b = a.checked_sub(k)?; name_genau(info, chips, b).map(|n| if k == 0 { n } else { format!("{n}+{k}") }) })
}

/// Operand eines Befehlstextes durch den Namen ersetzen (nur `$xx`/`$xxxx`, nicht `#$xx`)
fn benannt(text: &str, info: &crate::bau::Info, chips: &HashMap<u16, String>) -> Option<String> {
    let i = text.find('$')?; if i > 0 && text.as_bytes()[i - 1] == b'#' { return None }
    let hexl = text[i + 1..].chars().take_while(|c| c.is_ascii_hexdigit()).count(); if hexl != 2 && hexl != 4 { return None }
    let a = u16::from_str_radix(&text[i + 1..i + 1 + hexl], 16).ok()?;
    let n = name_zu(info, chips, a)?;
    Some(format!("{}{}{}", &text[..i], n, &text[i + 1 + hexl..]))
}

/// Namen der Routine zu einer Adresse: nächstes Symbol auf oder vor ihr, das an einer Codezeile des Builds liegt
fn routine(info: &crate::bau::Info, a: u16) -> Option<String> { routine_ab(info, a).map(|r| r.0) }
/// Wie [`routine`], dazu die Adresse, an der die Routine beginnt
fn routine_ab(info: &crate::bau::Info, a: u16) -> Option<(String, u16)> {
    info.zeile_bei(a)?;   // außerhalb des Codes aus dem Build (ROM) gibt es keinen Routinennamen
    let codeadr: HashSet<i64> = info.zeilen.iter().map(|z| z.2 as i64).collect();
    info.symbols.iter().filter(|(_, v)| **v <= a as i64 && codeadr.contains(*v)).max_by(|x, y| (x.1, !x.0.contains('.'), std::cmp::Reverse(x.0.len())).cmp(&(y.1, !y.0.contains('.'), std::cmp::Reverse(y.0.len())))).map(|(n, v)| (n.clone(), *v as u16))
}

/// Aufrufkette aus dem Stack (Deutung, keine Gewissheit): je Rücksprungadresse wird im Programm aus dem Build geprüft, ob davor ein JSR steht. Rückgabe: Ebenen und Rohzeilen des Stacks.
fn kette(info: &crate::bau::Info, pc: u16, sp: u16, stack: &[u8]) -> (Vec<Value>, Vec<Value>) {
    let prg = if info.artifact.extension().map(|e| e.eq_ignore_ascii_case("prg")).unwrap_or(false) { std::fs::read(&info.artifact).ok() } else { None };
    let byte = |a: u16| -> Option<u8> { let b = prg.as_ref()?; if b.len() < 2 { return None } let load = u16::from_le_bytes([b[0], b[1]]); let o = (a.checked_sub(load)? as usize) + 2; b.get(o).copied() };
    let ort = |a: u16| info.zeile_bei(a).map(|(f, n)| json!({ "file": f, "line": n }));
    let mut ebenen = vec![json!({ "pc": pc, "name": routine(info, pc), "line": ort(pc), "art": "pc" })];
    let mut roh = vec![]; let mut i = 0usize;
    while i < stack.len() {
        let adr = 0x100 + sp + 1 + i as u16;
        if i + 1 < stack.len() {
            let pushed = u16::from_le_bytes([stack[i], stack[i + 1]]); let ret = pushed.wrapping_add(1);
            let jsr = ret.checked_sub(3).filter(|j| byte(*j) == Some(0x20));
            if let Some(j) = jsr {
                let ziel = u16::from_le_bytes([byte(j + 1).unwrap_or(0), byte(j + 2).unwrap_or(0)]);
                ebenen.push(json!({ "pc": j, "name": routine(info, j), "line": ort(j), "art": "jsr", "ret": ret }));
                roh.push(json!({ "von": adr, "bis": adr + 1, "bytes": [stack[i], stack[i + 1]], "ziel": ret, "name": routine(info, ziel), "status": "jsr" }));
                i += 2; continue;
            }
            roh.push(json!({ "von": adr, "bis": adr + 1, "bytes": [stack[i], stack[i + 1]], "ziel": ret, "name": routine(info, ret), "status": if ret >= 0xA000 { "system" } else { "unklar" } }));
            i += 2; continue;
        }
        roh.push(json!({ "von": adr, "bis": adr, "bytes": [stack[i]], "status": "unklar" })); i += 1;
    }
    (ebenen, roh)
}

fn adressen(info: &crate::bau::Info, bps: &HashMap<String, Vec<usize>>) -> HashSet<u16> {
    bps.iter().flat_map(|(rel, zeilen)| zeilen.iter().filter_map(|l| info.adresse_von(rel, *l))).collect()
}
fn bps_aus(a: &Value) -> HashMap<String, Vec<usize>> {
    a["bps"].as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), v.as_array().map(|z| z.iter().filter_map(|x| x.as_u64().map(|n| n as usize)).collect()).unwrap_or_default())).collect()).unwrap_or_default()
}

pub fn starten(sh: &crate::cmds::Shell, root: PathBuf, data: PathBuf, a: &Value) -> Result<Value, Fehler> {
    let info = sh.bau.info.lock().unwrap_or_else(|e| e.into_inner()).clone().ok_or_else(|| Fehler::neu("debug-kein-bau"))?;
    beenden(sh);
    let bps = adressen(&info, &bps_aus(a)); let watches: Vec<String> = a["watches"].as_array().map(|w| w.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    let cpu = vc_target::load_target(&data, &info.target).and_then(|t| vc_target::load_cpu(&data, &t.cpu)).map_err(|e| Fehler::mit("debug-fehler", json!({ "detail": e })))?;
    let mut hinweise: Vec<(bool, String)> = vec![];
    let cpu_kopie = cpu.clone();
    let karte = info.bmap.as_ref().and_then(|p| vc_ide::basicdbg::Karte::lesen(p)).filter(|_| info.target == "c64");
    let basic_bps = karte.as_ref().map(|k| basic_adressen(k, &bps_aus(a))).unwrap_or_default();
    let mut basic_grund = (info.bmap.is_some() && karte.is_none()).then(|| vc_i18n::t!("debug-basic-nur-c64-vice").to_string());
    #[allow(unused_assignments)]   // im Auslieferungsbau kehrt der Prüfzweig vorher zurück
    let mut basic_an = false;
    let dbg = if crate::bau::gesperrt() {
        #[cfg(feature = "testbridge")]
        { if std::env::var("VC_TEST_FAKE_DEBUG").as_deref() == Ok("basic") && karte.is_some() {
              let start = karte.as_ref().and_then(|k| basic_start(&data, &root, &info, k, &basic_bps, false)).ok_or_else(|| Fehler::neu("debug-kein-bau"))?;
              basic_an = true;
              let fake = attrappe::basic(&start.prg);
              Debugger::start_backend(Box::new(fake), cpu, info.target.clone(), info.symbols.clone(), vec![], false, Some(start))
          } else if std::env::var_os("VC_TEST_FAKE_DEBUG").is_some() { Debugger::start_backend(Box::new(attrappe::Attrappe::neu(&info, cpu.clone()).je_nach_umgebung()), cpu, info.target.clone(), info.symbols.clone(), bps.iter().copied().collect(), false, None) } else { return Err(Fehler::neu("debug-testlauf")) } }
        #[cfg(not(feature = "testbridge"))]
        { let _ = (cpu, bps); return Err(Fehler::neu("debug-testlauf")) }
    } else {
        let run_on = sh.bau.ziel.lock().unwrap_or_else(|e| e.into_inner()).clone();
        // Ein Ziel ohne Debugger wird nie still durch ein anderes ersetzt: der Start meldet den Grund
        if let Some(grund) = crate::bau::debug_grund(&vc_ide::settings::effective(), &info.target, &run_on) { return Err(Fehler::mit("debug-ziel-ohne-debug", json!({ "grund": grund }))); }
        vc_ide::launch::stop_running();
        let machine = vc_ide::settings::effective().start_machine(&run_on, &info.target).cloned();
        let (adapter, host, password): (String, Option<String>, Option<String>) = match machine {
            Some(m) if m.kind == "ultimate64" => ("ultimate64".into(), Some(m.host.clone()), Some(m.password.clone())),
            Some(m) if m.kind == "mega65" => {
                let geraet = vc_ide::mega65net::debug_schnittstelle(&m).map_err(|e| match e {
                    vc_ide::mega65net::DebugSperre::NurUsb => Fehler::mit("debug-nur-usb", json!({ "name": m.display_name() })),
                    vc_ide::mega65net::DebugSperre::Angaben(t) => Fehler::mit("debug-fehler", json!({ "detail": t })),
                })?;
                // F6 überträgt nur das Programm: das sagen, wenn das Projekt eine Startdiskette hat
                if let Ok(Some(d)) = vc_ide::launch::startdiskette(&info.artifact, vc_ide::launch::Herkunft { rel: &info.rel, disk_neu: info.disk_neu }) { hinweise.push((false, vc_i18n::t!("launch-debug-ohne-diskette", f = &d.rel).to_string())) }
                ("mega65".into(), Some(geraet), None)
            }
            _ => (if info.target == "mega65" { "mega65".into() } else { "emulator".into() }, if info.target == "mega65" { Some("xemu".into()) } else { None }, None),
        };
        let start = if adapter == "emulator" { karte.as_ref().and_then(|k| basic_start(&data, &root, &info, k, &basic_bps, true)) } else {
            if info.bmap.is_some() { basic_grund = Some(vc_i18n::t!("debug-basic-nur-c64-vice").to_string()); }
            None
        };
        basic_an = start.is_some();
        let spec = vc_ide::debug::LaunchSpec { artifact: info.artifact.to_string_lossy().into_owned(), target: info.target.clone(), adapter, host, password, entry: if info.target == "mega65" { info.run } else { None }, extra_args: vc_ide::launch::project_args(&data, &root, &info.target) };
        Debugger::start(spec, cpu, info.symbols.clone(), bps.iter().copied().collect(), start)
    };
    if !watches.is_empty() { dbg.send(Cmd::Watches(watches)) }
    let system = info.target.clone();
    let namen = karte.as_ref().filter(|_| basic_an).and_then(|k| basic_namen(&data, &info, k)).unwrap_or_default();
    let s = Sitzung { dbg, info, bps_an: bps, run_to: None, fehler_seq: 0, notizen: 0, reg_alt: None, reg_neu: None, meldungen: hinweise, chipnamen: chipnamen(&data, &system), root, data, system, test: false, frame_seq_gesendet: 0, cpu: cpu_kopie, basic: karte.filter(|_| basic_an), basic_bps, basic_namen: namen, basic_grund };
    *sh.debug.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    Ok(json!({ "ok": true }))
}

/// „Diesen Test debuggen“ (E6): Emulator mit vorbereiteter Falle, angehalten am Anfang der Falle. Im Test (Prüfbrücke mit Attrappe) startet eine Attrappe ohne Emulator.
pub fn starten_test(sh: &crate::cmds::Shell, root: PathBuf, data: PathBuf, a: &Value) -> Result<Value, Fehler> {
    let rel = a["file"].as_str().unwrap_or(""); let test = a["test"].as_str().unwrap_or("").to_string();
    let file = crate::dateien::absolut(&root, rel)?;
    beenden(sh);
    let target = vc_ide::tests::TestFile::load(&file).map(|t| t.target).unwrap_or_else(|_| "c64".into());
    let cpu = vc_target::load_target(&data, &target).and_then(|t| vc_target::load_cpu(&data, &t.cpu)).map_err(|e| Fehler::mit("debug-fehler", json!({ "detail": e })))?;
    let info = crate::bau::Info { target: target.clone(), ..Default::default() };
    let cpu_kopie = cpu.clone();
    let dbg = if crate::bau::gesperrt() {
        #[cfg(feature = "testbridge")]
        { if std::env::var_os("VC_TEST_FAKE_DEBUG").is_some() { Debugger::start_backend(Box::new(attrappe::Attrappe::neu(&info, cpu.clone()).je_nach_umgebung()), cpu, target.clone(), Default::default(), vec![], false, None) } else { return Err(Fehler::neu("debug-testlauf")) } }
        #[cfg(not(feature = "testbridge"))]
        { let _ = (cpu, &test); return Err(Fehler::neu("debug-testlauf")) }
    } else { vc_ide::launch::stop_running(); Debugger::start_test(file, data.clone(), test) };
    let s = Sitzung { dbg, info, bps_an: Default::default(), run_to: None, fehler_seq: 0, notizen: 0, reg_alt: None, reg_neu: None, meldungen: vec![], chipnamen: chipnamen(&data, &target), root, data, system: target, test: true, frame_seq_gesendet: 0, cpu: cpu_kopie, basic: None, basic_bps: Default::default(), basic_namen: Default::default(), basic_grund: None };
    *sh.debug.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
    Ok(json!({ "ok": true }))
}

pub fn beenden(sh: &crate::cmds::Shell) -> bool { sh.debug.lock().unwrap_or_else(|e| e.into_inner()).take().is_some() }

/// Beim Ende der Anwendung: die Sitzung beenden und kurz warten, bis der Arbeits-Thread [`vc_emu::Backend::stop`] ausgeführt hat; danach läuft nichts mehr (dev#132).
/// Die MEGA65-Hardware nimmt dabei ihren Haltepunkt zurück. Hängt der Thread (Emulator noch im Start), beendet die Wache des Adapters den Prozess.
pub fn beenden_und_warten(sh: &crate::cmds::Shell, frist: std::time::Duration) {
    let Some(s) = sh.debug.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    s.dbg.beenden_und_warten(frist);
}

fn zahl16(a: &Value, k: &str) -> Result<u16, Fehler> { a[k].as_u64().filter(|v| *v <= 0xFFFF).map(|v| v as u16).ok_or_else(|| Fehler::mit("arg-fehlt", json!({ "name": k }))) }

pub fn befehl(sh: &crate::cmds::Shell, a: &Value) -> Result<Value, Fehler> {
    let mut g = sh.debug.lock().unwrap_or_else(|e| e.into_inner()); let s = g.as_mut().ok_or_else(|| Fehler::neu("debug-keine-sitzung"))?;
    match a["kind"].as_str().unwrap_or("") {
        "cont" => s.dbg.send(Cmd::Cont), "pause" => s.dbg.send(Cmd::Pause),
        "over" => s.dbg.send(Cmd::Step("over")), "into" => s.dbg.send(Cmd::Step("into")), "out" => s.dbg.send(Cmd::Step("out")),
        "mem" => {
            // Adresse: Hex mit/ohne `$`, oder Symbol der Datei aus dem Build
            let t = a["text"].as_str().unwrap_or("");
            match crate::debug::speicher_adresse(t, &s.info.symbols) { Ok(ad) => s.dbg.send(Cmd::Mem(ad)), Err(e) => return Err(Fehler::mit("debug-fehler", json!({ "detail": e }))) }
        }
        "mem_addr" => s.dbg.send(Cmd::Mem(zahl16(a, "addr")?)),
        "point" => {
            // Anfang und Ende wie im Speicher-Reiter: Hex oder Symbol; leeres Ende = ein Byte
            let adresse = |t: &str| crate::debug::speicher_adresse(t, &s.info.symbols).map_err(|e| Fehler::mit("debug-fehler", json!({ "detail": e })));
            let kind = a["pkind"].as_str().unwrap_or("exec").to_string(); let start = adresse(a["start"].as_str().unwrap_or(""))?;
            let end = match a["end"].as_str().map(str::trim).filter(|t| !t.is_empty()) { Some(t) => adresse(t)?, None => start };
            let cond = a["cond"].as_str().map(str::trim).filter(|c| !c.is_empty()).map(String::from); let ignore = a["ignore"].as_u64().unwrap_or(0) as u32;
            s.dbg.send(Cmd::AddPoint { kind, start, end, cond, ignore });
        }
        "rasterpoint" => {
            // Rasterzeile (Dezimalzahl, kein Adresswert) und optional Zyklus; die Grenzen prüft der Adapter (Zeilen je Bild laut Rechner)
            let zahl = |k: &str| a[k].as_str().map(str::trim).filter(|t| !t.is_empty()).map(|t| t.parse::<u16>().map_err(|_| Fehler::mit("debug-fehler", json!({ "detail": vc_i18n::t!("debug-rasterhalt-keine-zahl", text = t) })))).transpose();
            let Some(zeile) = zahl("line")? else { return Err(Fehler::mit("debug-fehler", json!({ "detail": vc_i18n::t!("debug-rasterhalt-zeile-fehlt") }))) };
            if zeile == u16::MAX { return Err(Fehler::mit("debug-fehler", json!({ "detail": vc_i18n::t!("debug-rasterhalt-keine-zahl", text = zeile) }))); }
            let zyklus = zahl("cycle")?.filter(|c| *c != u16::MAX);
            let cond = a["cond"].as_str().map(str::trim).filter(|c| !c.is_empty()).map(String::from); let ignore = a["ignore"].as_u64().unwrap_or(0) as u32;
            s.dbg.send(Cmd::AddPoint { kind: "raster".into(), start: zeile, end: zyklus.unwrap_or(u16::MAX), cond, ignore });
        }
        "delpoint" => {
            let id = a["id"].as_u64().unwrap_or(0) as u32;
            if s.basic.is_some() && id >= BASIC_PUNKT { let nr = id - BASIC_PUNKT; s.basic_bps.remove(&nr); s.dbg.send(Cmd::BasicBp(nr, false)) } else { s.dbg.send(Cmd::DelPoint(id)) }
        }
        "basicpoint" => {
            // Haltepunkt nach BASIC-Zeilennummer; Zeile und Bedingung werden hier geprüft, damit der Fehler im Formular steht
            let fehler = |d: String| Fehler::mit("basicdbg-punkt", json!({ "detail": d }));
            let Some(k) = &s.basic else { return Err(Fehler::neu("op-ungueltig")) };
            let nr = a["line"].as_str().unwrap_or("").trim().parse::<u32>().ok().filter(|n| k.zeilen.get(n).is_some_and(|e| !e.erzeugt)).ok_or_else(|| fehler(vc_i18n::t!("basicdbg-punkt-keine-zeile").to_string()))?;
            let bed = a["cond"].as_str().map(str::trim).filter(|c| !c.is_empty()).map(|c| vc_ide::basicdbg::Ausdruck::lesen(c, &s.basic_namen)).transpose().map_err(fehler)?;
            s.dbg.send(Cmd::BasicPunkt { nr, bed, ignorieren: a["ignore"].as_u64().unwrap_or(0).min(u32::MAX as u64) as u32 });
        }
        "basic_schritt" => s.dbg.send(Cmd::BasicZeilen(a["zeilen"].as_bool().unwrap_or(false))),
        "watches" => s.dbg.send(Cmd::Watches(a["list"].as_array().map(|w| w.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default())),
        "chips" => s.dbg.send(Cmd::Chips(a["wins"].as_array().map(|w| w.iter().filter_map(|x| Some((x[0].as_u64()? as u16, x[1].as_u64()? as u16))).collect()).unwrap_or_default())),
        "frame" => s.dbg.send(Cmd::Frame),
        "verlauf" => s.dbg.send(Cmd::Verlauf(a["n"].as_u64().map(|n| n as usize))),
        "verlaufneu" => s.dbg.send(Cmd::VerlaufNeu),
        "framemode" => s.dbg.send(Cmd::FrameMode { auto: a["auto"].as_bool().unwrap_or(false), slow: a["slow"].as_bool().unwrap_or(false), pc: a["pc"].as_bool().unwrap_or(false) }),
        "framesource" => s.dbg.send(Cmd::FrameSource(a["index"].as_u64().unwrap_or(0) as usize)),
        "text" => s.dbg.send(Cmd::Text(a["text"].as_str().unwrap_or("").to_string())),
        "snapdetect" => { let sys = s.system.clone(); s.dbg.send(Cmd::SnapDetect(sys)) }
        "snapsave" => {
            let sn = s.dbg.snapshot();
            let Some(Ok(det)) = sn.detected else { return Err(Fehler::neu("debug-keine-erkennung")) };
            let name: String = a["name"].as_str().unwrap_or("").trim().chars().map(|c| if c.is_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect();
            let name = if name.is_empty() { vc_i18n::t!("debug-snapshot-name") } else { name };
            let opts = vc_ide::snapshot::Opts { screen: det.supported.then_some(det.screen), charset: det.charset, rom: a["rom"].as_bool().unwrap_or(false) && det.rom_off.is_some(), sprites: a["sprites"].as_bool().unwrap_or(false) && !det.sprites.is_empty(), tiles: a["tiles"].as_bool().unwrap_or(false), name };
            s.dbg.send(Cmd::SnapSave { det, opts, root: s.root.clone(), data: s.data.clone() });
        }
        "runto" => {
            let (rel, zeile) = (a["rel"].as_str().unwrap_or(""), a["line"].as_u64().unwrap_or(0) as usize);
            if let Some(k) = &s.basic {
                let Some(nr) = k.nummer(rel, zeile) else { return Err(Fehler::mit("debug-zeile-ohne-code", json!({ "zeile": zeile }))) };
                s.dbg.send(Cmd::BasicBis(nr));
                return Ok(Value::Null);
            }
            match s.info.adresse_von(rel, zeile) { None => return Err(Fehler::mit("debug-zeile-ohne-code", json!({ "zeile": zeile }))), Some(ad) => { s.dbg.send(Cmd::AddPoint { kind: "exec".into(), start: ad, end: ad, cond: None, ignore: 0 }); s.dbg.send(Cmd::Cont); s.run_to = Some((ad, false)) } }
        }
        "bpzeile" => {
            // Haltepunkt an einer Quelltextzeile setzen oder entfernen (Quelltext-Ansicht des Debuggers): bestehender Ausführungspunkt dieser Adresse wird entfernt
            let (rel, zeile) = (a["rel"].as_str().unwrap_or(""), a["line"].as_u64().unwrap_or(0) as usize);
            if let Some(k) = &s.basic {
                let Some(nr) = k.nummer(rel, zeile) else { return Err(Fehler::mit("debug-zeile-ohne-code", json!({ "zeile": zeile }))) };
                let an = !s.basic_bps.remove(&nr);
                if an { s.basic_bps.insert(nr); }
                s.dbg.send(Cmd::BasicBp(nr, an));
                return Ok(Value::Null);
            }
            let Some(ad) = s.info.adresse_von(rel, zeile) else { return Err(Fehler::mit("debug-zeile-ohne-code", json!({ "zeile": zeile }))) };
            match s.dbg.snapshot().points.iter().find(|p| p.kind == "exec" && p.start == ad && p.end == ad) {
                Some(p) => s.dbg.send(Cmd::DelPoint(p.id)),
                None => s.dbg.send(Cmd::AddPoint { kind: "exec".into(), start: ad, end: ad, cond: None, ignore: 0 }),
            }
        }
        "bps" => {
            let want = adressen(&s.info, &bps_aus(a)); let starting = s.dbg.snapshot().starting;
            if let (Some(k), false) = (&s.basic, starting) {
                let zeilen = basic_adressen(k, &bps_aus(a));
                for nr in zeilen.difference(&s.basic_bps) { s.dbg.send(Cmd::BasicBp(*nr, true)) }
                for nr in s.basic_bps.difference(&zeilen) { s.dbg.send(Cmd::BasicBp(*nr, false)) }
                s.basic_bps = zeilen;
            }
            if !starting { for ad in want.difference(&s.bps_an) { s.dbg.send(Cmd::Bp(*ad, true)) } for ad in s.bps_an.difference(&want) { s.dbg.send(Cmd::Bp(*ad, false)) } s.bps_an = want; }
        }
        _ => return Err(Fehler::neu("op-ungueltig")),
    }
    Ok(Value::Null)
}

/// Adresse, deren Quellzeile beim Halt gezeigt wird: der Haltepunkt, der den Halt ausgelöst hat. Die MEGA65-Hardware hält erst **nach** dem
/// Befehl am Haltepunkt (PC dahinter oder bei Sprüngen am Ziel); gezeigt wird trotzdem die markierte Zeile. Sonst der PC.
pub(crate) fn anzeige_adresse(pc: u16, stopped_at: Option<u32>, punkte: &[(u32, bool, u16)]) -> u16 {
    stopped_at.and_then(|id| punkte.iter().find(|(i, exec, _)| *i == id && *exec).map(|(_, _, a)| *a)).unwrap_or(pc)
}

fn hex(v: u16, n: usize) -> String { format!("{v:0n$X}") }

fn erkennung(d: &Result<vc_ide::snapshot::Detected, String>) -> Value {
    match d { Err(e) => json!({ "error": e }), Ok(d) => json!({ "system": d.system, "mode": d.mode, "screen": d.screen, "charset": d.charset, "charsetMulticolor": d.charset_multicolor, "romOff": d.rom_off, "supported": d.supported, "sprites": d.sprites.len(), "notes": d.notes }) }
}

/// Zustandsabbild für die Oberfläche; gleicht nebenbei Fehlermeldungen, „bis hierher laufen“ und die Registervergleiche ab
pub fn zustand(sh: &crate::cmds::Shell) -> Value {
    let mut g = sh.debug.lock().unwrap_or_else(|e| e.into_inner()); let Some(s) = g.as_mut() else { return json!({ "active": false }) };
    let sn: Snap = s.dbg.snapshot();
    if sn.error_seq != s.fehler_seq { s.fehler_seq = sn.error_seq; if let Some(e) = &sn.error { s.meldungen.push((false, e.clone())) } }
    else if sn.error_seq == 0 && sn.ended { if let Some(e) = &sn.error { s.meldungen.push((false, e.clone())) } }
    while s.notizen < sn.notes.len() { s.meldungen.push(sn.notes[s.notizen].clone()); s.notizen += 1 }
    if let Some((ad, gesehen)) = s.run_to {
        if sn.running { s.run_to = Some((ad, true)) }
        else if gesehen && !sn.starting { for p in sn.points.iter().filter(|p| p.kind == "exec" && p.start == ad && p.end == ad && !s.bps_an.contains(&ad)) { s.dbg.send(Cmd::DelPoint(p.id)) } s.run_to = None }
    }
    if sn.have_regs && !sn.running { let jetzt = [sn.pc, sn.a as u16, sn.x as u16, sn.y as u16, sn.sp as u16, sn.flags as u16]; if s.reg_neu != Some(jetzt) { s.reg_alt = s.reg_neu; s.reg_neu = Some(jetzt) } }
    let anzeige = anzeige_adresse(sn.pc, sn.stopped_at, &sn.points.iter().map(|p| (p.id, p.kind == "exec", p.start)).collect::<Vec<_>>());
    let basic = sn.basic.as_deref().filter(|_| s.basic.is_some());
    // im BASIC ist der Ort die Quellzeile der Anweisung, sonst die des Befehls
    let basic_ort = basic.filter(|b| !matches!(b.ebene, vc_ide::basicdbg::Ebene::Maschine)).and_then(|b| b.pos.as_ref()).and_then(|p| p.datei.as_ref().map(|f| json!({ "file": f, "line": p.zeile })));
    let ort = (!sn.running && sn.have_regs).then(|| basic_ort.or_else(|| s.info.zeile_bei(anzeige).map(|(f, n)| json!({ "file": f, "line": n })))).flatten();
    let disasm: Vec<Value> = if sn.running { vec![] } else { sn.disasm.iter().map(|l| {
        let z = s.info.zeile_bei(l.addr);
        json!({ "addr": l.addr, "bytes": l.bytes, "text": l.text, "illegal": l.illegal, "cycles": l.cycles, "extra": l.extra, "label": s.info.marke_bei(l.addr), "line": z.map(|(f, n)| json!({ "file": f, "line": n })), "named": benannt(&l.text, &s.info, &s.chipnamen), "bp": sn.points.iter().any(|p| p.kind == "exec" && p.start == l.addr) || s.bps_an.contains(&l.addr) })
    }).collect() };
    // Zeitlupe (dev#158): Stichprobe des PC beim letzten Bildabruf, getrennt vom Halt (`regs`, `ort`, `disasm` bleiben leer, solange die Maschine läuft)
    let zeitlupe = sn.zeit.as_ref().filter(|_| sn.running).map(|z| json!({
        "pc": z.pc, "seq": z.seq, "ort": s.info.zeile_bei(z.pc).map(|(f, n)| json!({ "file": f, "line": n })), "label": s.info.marke_bei(z.pc),
        "disasm": z.disasm.iter().map(|l| json!({ "addr": l.addr, "bytes": l.bytes, "text": l.text, "illegal": l.illegal, "cycles": l.cycles, "extra": l.extra, "label": s.info.marke_bei(l.addr), "line": s.info.zeile_bei(l.addr).map(|(f, n)| json!({ "file": f, "line": n })), "named": benannt(&l.text, &s.info, &s.chipnamen), "bp": sn.points.iter().any(|p| p.kind == "exec" && p.start == l.addr) || s.bps_an.contains(&l.addr) })).collect::<Vec<_>>(),
    }));
    let (ebenen, rohstack) = if sn.running || !sn.have_regs { (vec![], vec![]) } else { kette(&s.info, anzeige, sn.sp as u16, &sn.stack) };   // oberste Ebene = dieselbe Adresse wie Kopfzeile und Editor (dev#84)
    let meld = std::mem::take(&mut s.meldungen);
    let ended = sn.ended;
    let mut punkte: Vec<Value> = sn.points.iter().map(|p| json!({ "id": p.id, "kind": p.kind, "start": p.start, "end": p.end, "cond": p.cond, "ignore": p.ignore, "hits": p.hits, "line": if p.kind == "raster" { None } else { s.info.zeile_bei(p.start).map(|(f, n)| json!({ "file": f, "line": n })) }, "label": if p.kind == "raster" { None } else { s.info.marke_bei(p.start) } })).collect();
    if let Some(b) = basic { punkte.extend(b.punkte.iter().map(|p| json!({ "id": BASIC_PUNKT + p.pos.nr, "kind": "basic", "start": p.pos.nr, "end": p.pos.nr, "cond": p.cond, "ignore": p.ignore, "hits": p.hits, "line": p.pos.datei.as_ref().map(|f| json!({ "file": f, "line": p.pos.zeile })), "label": null }))); }
    let basic_json = match (basic, &s.basic_grund) {
        (Some(b), _) => serde_json::to_value(b).unwrap_or(Value::Null),
        (None, Some(g)) => json!({ "grund": g }),
        _ => Value::Null,
    };
    let out = json!({
        "active": true, "starting": sn.starting, "ended": ended, "running": sn.running, "haveRegs": sn.have_regs, "backend": sn.backend, "version": sn.version.map(|(a, b)| format!("{a}.{b}")), "canPause": sn.can_pause, "live": sn.live, "stepBlock": sn.step_block, "error": sn.error, "condError": sn.cond_error.clone().or_else(|| basic.and_then(|b| b.fehler.clone())),
        "caps": { "registers": sn.caps.registers, "step": sn.caps.step, "breakpoints": sn.caps.breakpoints, "watch": sn.caps.watch },
        "regs": { "pc": sn.pc, "a": sn.a, "x": sn.x, "y": sn.y, "sp": sn.sp, "flags": sn.flags, "extra": sn.extra.iter().map(|(n, v)| json!({ "name": n, "value": v })).collect::<Vec<_>>(), "prev": s.reg_alt },
        "ort": ort, "disasm": disasm, "zeitlupe": zeitlupe, "kette": ebenen, "rohstack": rohstack, "stack": sn.stack, "points": punkte, "basic": basic_json,
        "mem": { "addr": sn.mem_addr, "bytes": sn.mem, "prev": sn.mem_prev },
        "watch": sn.watch.iter().map(|(e, r)| match r { Ok(v) => json!({ "expr": e, "value": v }), Err(m) => json!({ "expr": e, "error": m }) }).collect::<Vec<_>>(),
        "chips": sn.chips.iter().map(|(a, b)| json!({ "addr": a, "bytes": b })).collect::<Vec<_>>(),
        "detected": sn.detected.as_ref().map(erkennung),
        "komponente": sn.komponente.map(|k| json!({ "id": k.id(), "name": k.name() })),
        "sperren": sn.sperren.iter().map(|(id, v)| (id.to_string(), json!({ "gesperrt": v.gesperrt(), "hinweis": v.hinweis(), "text": v.text() }))).collect::<serde_json::Map<String, Value>>(),
        "verlauf": { "seq": sn.verlauf_seq, "fehler": sn.verlauf_fehler },
        "raster": sn.raster_lines,
        "rasterZyklen": sn.raster_cycles,
        "frame": { "can": sn.can_frame, "seq": sn.frame_seq, "error": sn.frame_err, "sources": sn.frame_sources, "canText": sn.can_text, "canPc": sn.can_zeit, "geo": sn.frame_geo.is_some() },
        "meldungen": meld.iter().map(|(ok, t)| json!({ "ok": ok, "text": t })).collect::<Vec<_>>(),
        "test": s.test,
    });
    if ended { *g = None; }
    out
}

/// Bild des Emulators als PNG-Datenadresse (nur wenn neuer als `seq`). Mit Geometrie ([`vc_emu::bildgeo`]) ist es auf den sichtbaren Ausschnitt
/// zugeschnitten und trägt die Strahlposition (`strahl`) und, beim C64, den VIC-II-Zustand (`vic`) für „Was liegt dort?“.
pub fn bild(sh: &crate::cmds::Shell, seq: u64) -> Value {
    let mut g = sh.debug.lock().unwrap_or_else(|e| e.into_inner()); let Some(s) = g.as_mut() else { return Value::Null };
    let sn = s.dbg.snapshot();
    let Some(f) = sn.frame.as_ref().filter(|_| sn.frame_seq != seq) else { return Value::Null };
    s.frame_seq_gesendet = sn.frame_seq;
    bild_json(&sn, f)
}

/// Aufbau der Antwort von [`bild`] (getrennt, damit Tests ohne Sitzung auskommen)
pub fn bild_json(sn: &crate::debug::Snap, f: &vc_emu::streams::video::Frame) -> Value {
    let geo = sn.frame_geo;
    let (w, h, rgba) = match geo.and_then(|g| g.crop_rgba(f.width, f.height, &f.rgba).map(|c| (g, c))) { Some((g, c)) => (g.crop_w, g.crop_h, c), None => (f.width, f.height, f.rgba.clone()) };
    let zugeschnitten = w != f.width || h != f.height;
    let geo = geo.filter(|_| zugeschnitten);
    let strahl = geo.zip(sn.frame_beam).map(|(g, (line, cycle))| {
        let p = g.beam_in_crop(line, cycle);
        json!({ "line": line, "cycle": cycle, "perLine": g.per_line, "lines": g.lines, "x": p.map(|q| q.0), "y": p.map(|q| q.1) })
    });
    let vic = geo.zip(sn.frame_vic.as_ref()).map(|(g, v)| json!({
        "regs": v.regs, "cia2": v.cia2, "bank": v.bank, "screen": v.screen, "screenRam": v.screen_ram, "colorRam": v.color_ram,
        "sprites": v.sprites.iter().map(|(n, ptr, addr, d)| json!({ "n": n, "ptr": ptr, "addr": addr, "data": d })).collect::<Vec<_>>(),
        // Ursprung des Textfensters und Versatz der Sprite-Koordinaten im zugeschnittenen Bild
        "textX": g.text_x - g.crop_x, "textY": g.text_y - g.crop_y, "spriteX": 112 - g.crop_x as i32, "spriteY": 0 - g.crop_y as i32,
    }));
    let geometrie = geo.map(|g| json!({ "rowOffset": g.row_offset, "cropY": g.crop_y, "cropX": g.crop_x, "xOrigin": g.x_origin, "pxPerCycle": g.px_per_cycle, "perLine": g.per_line, "lines": g.lines }));
    json!({ "seq": sn.frame_seq, "w": w, "h": h, "img": crate::kacheln::png_adresse(w, h, &rgba), "geo": geometrie, "strahl": strahl, "vic": vic })
}

/// CPU-Verlauf des letzten Halts (Rückblick, Takte), nur wenn neuer als `seq`. Eintrag: `[pc, a, x, y, sp, flags, takt − Taktzähler beim Halt (< 0), Befehl, Datei, Zeile]`
/// (Datei als Index in `dateien`, `-1` ohne Zeile im Build), **älteste zuerst**; `takte` ist die Auswertung nach Routinen und Quellzeilen ([`crate::takte`]).
pub fn verlauf(sh: &crate::cmds::Shell, seq: u64) -> Value {
    let mut g = sh.debug.lock().unwrap_or_else(|e| e.into_inner()); let Some(s) = g.as_mut() else { return Value::Null };
    let sn = s.dbg.snapshot();
    if sn.verlauf_seq == seq { return Value::Null }
    verlauf_json(&sn, &s.info, &s.chipnamen, &s.cpu)
}

/// Aufbau der Antwort von [`verlauf`] (getrennt, damit Tests ohne Sitzung auskommen)
pub fn verlauf_json(sn: &Snap, info: &crate::bau::Info, chips: &HashMap<u16, String>, cpu: &vc_target::Cpu) -> Value {
    let Some(v) = sn.verlauf.as_ref() else { return json!({ "seq": sn.verlauf_seq, "fehler": sn.verlauf_fehler, "n": 0 }) };
    // Taktzähler **beim Halt**: Beginn des letzten Befehls plus seine Takte laut Befehlstabelle (Sprünge und Seitenwechsel können 1 bis 2 Takte mehr brauchen: `endeGenau`)
    let op = v.eintraege.last().and_then(|e| cpu.by_opcode(e.bytes[0]));
    let ende = v.eintraege.last().map_or(0, |e| e.takt + op.map_or(0, |o| o.cycles as u64));
    let ende_genau = op.map_or(false, |o| !(o.page_cross || o.branch || o.taken > 0));
    let mut dateien: Vec<String> = vec![]; let mut zeilen: HashMap<u16, (i64, usize)> = HashMap::new(); let mut texte: HashMap<(u16, [u8; 4]), String> = HashMap::new();
    let mut zeile_von = |pc: u16, dateien: &mut Vec<String>| zeilen.entry(pc).or_insert_with(|| match info.zeile_bei(pc) {
        Some((f, n)) => { let i = dateien.iter().position(|d| d == f).unwrap_or_else(|| { dateien.push(f.to_string()); dateien.len() - 1 }); (i as i64, n) }
        None => (-1, 0) }).clone();
    let eintraege: Vec<Value> = v.eintraege.iter().map(|e| {
        let (fi, n) = zeile_von(e.pc, &mut dateien);
        let text = texte.entry((e.pc, e.bytes)).or_insert_with(|| {
            let t = vc_asm::disassemble(cpu, &e.bytes, e.pc).into_iter().next().map(|l| l.text).unwrap_or_default();
            benannt(&t, info, chips).unwrap_or(t)
        }).clone();
        json!([e.pc, e.a, e.x, e.y, e.sp, e.flags, e.takt as i64 - ende as i64, text, fi, n])
    }).collect();
    let a = crate::takte::auswerten(&v.eintraege, (!v.eintraege.is_empty()).then_some(ende), &|pc| routine_ab(info, pc), &|pc| info.zeile_bei(pc).map(|(f, n)| (f.to_string(), n)));
    let takte = json!({
        "fenster": a.fenster, "gezaehlt": a.gezaehlt, "befehle": a.befehle, "luecken": a.luecken,
        "routinen": a.routinen.iter().map(|r| json!({ "name": r.name, "start": r.start, "aufrufe": r.aufrufe, "befehle": r.befehle, "takte": r.takte, "zeile": r.name.as_ref().and_then(|_| info.zeile_bei(r.start)).map(|(f, n)| json!({ "file": f, "line": n })) })).collect::<Vec<_>>(),
        "zeilen": a.zeilen.iter().map(|((f, n), t)| (format!("{f}:{n}"), json!(t))).collect::<serde_json::Map<String, Value>>(),
    });
    json!({ "seq": sn.verlauf_seq, "fehler": sn.verlauf_fehler, "n": v.eintraege.len(), "puffer": v.puffer, "pufferBekannt": v.puffer_bekannt, "endTakt": ende, "endeGenau": ende_genau, "dateien": dateien, "eintraege": eintraege, "takte": takte })
}

#[cfg(feature = "testbridge")]
pub mod attrappe {
    //! Attrappe eines Emulators für die Prüfbrücke: Speicher mit dem Programm aus dem Build, Befehle werden nur über ihre Länge abgelaufen (A zählt hoch, X/Y wechseln),
    //! „Weiter“ läuft nach 200 ms bis zum nächsten Haltepunkt (ohne Haltepunkt bleibt sie laufend).
    use std::time::Instant;
    use vc_emu::{Backend, Regs, RunState};
    /// `VC_TEST_FAKE_DEBUG=basic`: das Programm aus dem Build in der BASIC-Attrappe, mit ein paar Variablen und einem Feld
    pub fn basic(prg: &[u8]) -> vc_emu::basicfake::BasicFake {
        use vc_emu::Backend;
        // A=1, B$="HI", N%=7
        let vars = [b'A', 0, 0x81, 0, 0, 0, 0, b'B', 0x80, 2, 0x00, 0x90, 0, 0, 0x80 | b'N', 0x80, 0, 7, 0, 0, 0];
        let mut f = vc_emu::basicfake::BasicFake::neu(prg, &vars);
        let _ = f.write_mem(0x9000, b"HI");
        // DIM D%(2,1): Kopf (Name, Länge, Dimensionen, Größen), dann sechs Werte
        let mut feld = vec![0x80 | b'D', 0x80, 0, 0, 2, 0, 2, 0, 3];
        for v in [0u8, 1, 2, 10, 11, 12] { feld.extend([0, v]); }
        let len = feld.len() as u16; feld[2..4].copy_from_slice(&len.to_le_bytes());
        f.felder(&feld);
        f
    }
    pub struct Attrappe { mem: Vec<u8>, regs: Regs, running: Option<Instant>, bps: Vec<u16>, cpu: vc_target::Cpu, /** wie die Ultimate: läuft, nur Speicher lesbar (VC_TEST_FAKE_DEBUG=ultimate) */ ult: bool, /** `VC_TEST_FAKE_BILD=vice`: Bild und Zustand wie ein VICE 3.10 (x64sc, PAL) mit Strahl und VIC-II-Registern */ vice: bool, watches: Vec<u32>, /** Rasterzeilen-Haltepunkt (Zeile, Zyklus) und ob der letzte Halt von ihm kam (nur mit `vice`) */ raster: Option<(u32, Option<u32>)>, raster_halt: bool, /** Verlauf der ausgeführten Befehle (nur mit `vice`, wie der CPU-Verlauf von VICE 3.10) und Taktzähler */ hist: Vec<vc_emu::VerlaufEintrag>, takt: u64 }
    impl Attrappe {
        pub fn neu(info: &crate::bau::Info, cpu: vc_target::Cpu) -> Attrappe {
            let mut mem = vec![0u8; 0x10000]; let bytes = std::fs::read(&info.artifact).unwrap_or_default();
            // PRG: zwei Byte Ladeadresse; sonst ab dem Start der ersten Segmente belegen
            let (start, daten) = if bytes.len() > 2 { (u16::from_le_bytes([bytes[0], bytes[1]]) as usize, &bytes[2..]) } else { (0x0801, &bytes[..]) };
            for (i, b) in daten.iter().enumerate() { if start + i < 0x10000 { mem[start + i] = *b } }
            let pc = info.symbols.get("start").map(|v| *v as u16).or(info.run).unwrap_or(start as u16);
            // Stack mit Rücksprungadressen echter JSR-Befehle des Programms (nach dem Start), damit die Aufrufkette etwas zu zeigen hat
            let jsrs: Vec<u16> = info.zeilen.iter().filter(|z| z.3 == 3 && z.2 > pc && mem[z.2 as usize] == 0x20).map(|z| z.2).collect::<std::collections::BTreeSet<_>>().into_iter().take(3).collect();
            let sp = 0xFFu16 - 2 * (jsrs.len() as u16 + 1);
            { let v = 0xE146u16; mem[0x1FE] = v as u8; mem[0x1FF] = (v >> 8) as u8; }   // Rücksprung ins BASIC (SYS)
            for (k, j) in jsrs.iter().rev().enumerate() { let v = j + 2; mem[0x100 + sp as usize + 1 + 2 * k] = v as u8; mem[0x100 + sp as usize + 2 + 2 * k] = (v >> 8) as u8; }
            Attrappe { mem, regs: Regs { pc, a: 0, x: 0, y: 0, sp: sp as u8, flags: 0x24, ..Default::default() }, running: None, bps: vec![], cpu, ult: false, vice: false, watches: vec![], raster: None, raster_halt: false, hist: vec![], takt: 1_000_000 }.vice_vorbereiten(info)
        }
        /// `VC_TEST_FAKE_BILD=vice`: VIC-II-Register, Bildschirm, Farb-RAM und ein Sprite für „Was liegt dort?“ anlegen
        fn vice_vorbereiten(mut self, info: &crate::bau::Info) -> Self {
            if std::env::var("VC_TEST_FAKE_BILD").as_deref() != Ok("vice") { return self; }
            self.vice = true;
            // Verlauf vor dem Start: die Zeilen des Programms in Gruppen zu sechs, reihum, mit gelegentlich gestohlenen Takten (so sieht der Takt-Auswerter Routinen und Zeilen)
            let mut adr: Vec<u16> = info.zeilen.iter().map(|z| z.2).collect(); adr.sort(); adr.dedup();
            if !adr.is_empty() {
                for i in 0..3000usize {
                    let g = (i / 6) % adr.len().div_ceil(6).max(1); let pc = adr[(g * 6 + i % 6).min(adr.len() - 1)];
                    let b = [self.mem[pc as usize], self.mem[pc as usize + 1], self.mem[pc as usize + 2], self.mem[(pc as usize + 3) & 0xFFFF]];
                    self.hist.push(vc_emu::VerlaufEintrag { pc, a: i as u8, x: (i / 7) as u8, y: 0, sp: 0xF0, flags: 0x24 | (i as u8 & 1), takt: self.takt, bytes: b });
                    self.takt += self.cpu.by_opcode(b[0]).map_or(2, |o| (o.cycles as u64).max(2)) + if i % 41 == 40 { 23 } else { 0 };
                }
            }
            let m = &mut self.mem; m[0xD011] = 0x1B; m[0xD016] = 0xC8; m[0xD018] = 0x15; m[0xDD00] = 0x03; m[0xD020] = 14; m[0xD021] = 6;
            for i in 0..1000 { m[0x0400 + i] = (i % 256) as u8; m[0xD800 + i] = ((i % 15) + 1) as u8; }
            m[0x07F8] = 0x0D; for i in 0..63 { m[0x0340 + i] = 0xFF; } m[0xD015] = 1; m[0xD000] = 100; m[0xD001] = 100; m[0xD027] = 1;
            self
        }
        /// `VC_TEST_FAKE_DEBUG=ultimate`: ein Gerät ohne Register, Einzelschritt und Haltepunkte, das nur Speicher liest
        pub fn je_nach_umgebung(mut self) -> Self { if std::env::var("VC_TEST_FAKE_DEBUG").as_deref() == Ok("ultimate") { self.ult = true; self.running = Some(Instant::now()); } self }
        fn laenge(&self, pc: u16) -> u16 { self.cpu.by_opcode(self.mem[pc as usize]).map_or(1, |o| o.bytes as u16).max(1) }
        fn schritt(&mut self) {
            if self.vice {
                let pc = self.regs.pc as usize; let b = [self.mem[pc], self.mem[(pc + 1) & 0xFFFF], self.mem[(pc + 2) & 0xFFFF], self.mem[(pc + 3) & 0xFFFF]];
                self.hist.push(vc_emu::VerlaufEintrag { pc: self.regs.pc, a: self.regs.a, x: self.regs.x, y: self.regs.y, sp: self.regs.sp, flags: self.regs.flags, takt: self.takt, bytes: b });
                self.takt += self.cpu.by_opcode(b[0]).map_or(2, |o| (o.cycles as u64).max(2));
                if self.hist.len() > 8192 { self.hist.remove(0); }
            }
            let l = self.laenge(self.regs.pc); self.regs.pc = self.regs.pc.wrapping_add(l); self.regs.a = self.regs.a.wrapping_add(1); self.regs.x ^= 0x03; self.regs.flags ^= 0x02; }
    }
    impl Backend for Attrappe {
        fn caps(&self) -> vc_emu::Caps { if self.ult { vc_emu::Caps { registers: false, step: false, breakpoints: false, watch: false } } else { vc_emu::Caps { registers: true, step: true, breakpoints: true, watch: self.vice } } }
        fn set_watch(&mut self, _start: u16, _end: u16, _kind: vc_emu::WatchKind) -> Result<u32, String> { let n = self.watches.len() as u32 + 1; self.watches.push(n); Ok(n) }
        fn clear_watch(&mut self, id: u32) -> Result<(), String> { self.watches.retain(|w| *w != id); Ok(()) }
        fn raster_lines(&mut self) -> Option<u32> { self.vice.then_some(312) }
        fn raster_cycles(&mut self) -> Option<u32> { self.vice.then_some(63) }
        fn set_raster_break(&mut self, line: u32, cycle: Option<u32>) -> Result<(), String> {
            if !self.vice { return Err("Attrappe: kein Rasterzeilen-Haltepunkt".into()); }
            if line >= 312 { return Err(vc_i18n::t!("emu-rasterhalt-zeile-ausser-bereich", line = line, max = 311)); }
            self.raster = Some((line, cycle)); Ok(())
        }
        fn clear_raster_break(&mut self) -> Result<(), String> { self.raster = None; Ok(()) }
        fn last_hit(&mut self) -> Option<vc_emu::Hit> { self.raster_halt.then_some(vc_emu::Hit::Raster) }
        fn reads_while_running(&self) -> bool { self.ult }
        fn komponente(&self) -> vc_emu::Komponente { if self.ult { vc_emu::Komponente::Ultimate } else { vc_emu::Komponente::Vice } }
        fn cpu_history(&mut self, n: usize) -> Result<vc_emu::CpuVerlauf, String> {
            if !self.vice { return Err("Attrappe: kein CPU-Verlauf".into()); }
            let von = self.hist.len().saturating_sub(vc_emu::cpuverlauf::anfrage_menge(n, Some(8192)) as usize);
            Ok(vc_emu::CpuVerlauf { eintraege: self.hist[von..].to_vec(), puffer: 8192, puffer_bekannt: true })
        }
        fn version(&self) -> Option<(u8, u8)> { if std::env::var("VC_TEST_FAKE_DEBUG").as_deref() == Ok("vice-alt") { Some((3, 8)) } else if self.vice { Some((3, 10)) } else { None } }
        fn name(&self) -> &str { "Attrappe" }
        fn state(&mut self) -> RunState {
            if let Some(t) = self.running { if t.elapsed().as_millis() > 200 && self.raster.is_some() && self.bps.is_empty() { self.schritt(); self.running = None; self.raster_halt = true; }
                else if t.elapsed().as_millis() > 200 && !self.bps.is_empty() { for _ in 0..200 { self.schritt(); if self.bps.contains(&self.regs.pc) { self.running = None; break } } } }
            if self.running.is_some() { RunState::Running } else { RunState::Stopped }
        }
        fn registers(&mut self) -> Result<Regs, String> {
            if self.ult { return Err("keine Register".into()); }
            let mut r = self.regs.clone();
            if self.vice { r.extra = vec![("LIN".into(), 100 + self.regs.a as u32 % 150), ("CYC".into(), 20 + self.regs.x as u32 % 30)]; if let (true, Some((l, c))) = (self.raster_halt, self.raster) { r.extra = vec![("LIN".into(), l), ("CYC".into(), c.unwrap_or(7))]; } }
            Ok(r)
        }
        fn frame_geometry(&mut self) -> Option<vc_emu::FrameGeometry> { self.vice.then_some(vc_emu::bildgeo::VICE_X64SC_PAL) }
        fn read_mem(&mut self, addr: u16, len: usize) -> Result<Vec<u8>, String> { Ok((0..len).map(|i| self.mem[(addr as usize + i) & 0xFFFF]).collect()) }
        fn write_mem(&mut self, addr: u16, data: &[u8]) -> Result<(), String> { for (i, b) in data.iter().enumerate() { self.mem[(addr as usize + i) & 0xFFFF] = *b } Ok(()) }
        fn step(&mut self) -> Result<(), String> { self.raster_halt = false; self.schritt(); Ok(()) }
        fn cont(&mut self) -> Result<(), String> { self.raster_halt = false; self.running = Some(Instant::now()); Ok(()) }
        fn can_pause(&self) -> bool { true }
        fn pause(&mut self) -> Result<(), String> { self.running = None; Ok(()) }
        fn set_breakpoint(&mut self, addr: u16) -> Result<(), String> { if !self.bps.contains(&addr) { self.bps.push(addr) } Ok(()) }
        fn clear_breakpoint(&mut self, addr: u16) -> Result<(), String> { self.bps.retain(|b| *b != addr); Ok(()) }
        fn breakpoints(&self) -> Vec<u16> { self.bps.clone() }
        fn can_grab_frame(&self) -> bool { !self.ult }
        fn grab_frame(&mut self) -> Result<vc_emu::streams::video::Frame, String> {
            if self.vice {
                // Rohbild 504 × 312: Rahmen hellblau, Textfenster dunkelblau mit je Zeichen eigener Farbe (zum Wiederfinden), Sprite weiß
                let (w, h) = (504usize, 312usize); let mut rgba = vec![0u8; w * h * 4];
                for y in 15..287usize { for x in 104..488usize {
                    let (mut r, mut g, mut b) = (0x88u8, 0x7Cu8, 0xFFu8);
                    if x >= 136 && x < 456 && y >= 50 && y < 250 { let (c, z) = ((x - 136) / 8, (y - 50) / 8); let code = self.mem[0x0400 + z * 40 + c] as usize; (r, g, b) = (0x20 + (code * 7 % 160) as u8, 0x20 + (code * 13 % 160) as u8, 0x60 + (code * 3 % 120) as u8); }
                    if x >= 212 && x < 236 && y >= 100 && y < 121 { (r, g, b) = (255, 255, 255); }
                    let i = (y * w + x) * 4; rgba[i] = r; rgba[i + 1] = g; rgba[i + 2] = b; rgba[i + 3] = 255;
                } }
                return Ok(vc_emu::streams::video::Frame { width: w, height: h, rgba, frame_no: self.regs.a as u16 });
            }
            let (w, h) = (64usize, 48usize); let n = self.regs.a as usize; let mut rgba = vec![255u8; w * h * 4];
            for y in 0..h { for x in 0..w { let i = (y * w + x) * 4; rgba[i] = ((x * 4 + n * 7) & 0xFF) as u8; rgba[i + 1] = (y * 5) as u8; rgba[i + 2] = 0x80; } }
            Ok(vc_emu::streams::video::Frame { width: w, height: h, rgba, frame_no: self.regs.a as u16 })
        }
        fn can_grab_pc(&self) -> bool { !self.ult }
        /// Zeitlupe (dev#158): jede Stichprobe der laufenden Maschine rückt einen Befehl vor (so wandert der Marker); steht sie, bleibt der PC
        fn grab_frame_pc(&mut self, mem_len: usize) -> Result<(vc_emu::streams::video::Frame, Option<vc_emu::PcProbe>), String> {
            let f = self.grab_frame()?;
            if self.running.is_some() && self.bps.is_empty() { self.schritt(); }
            let pc = self.regs.pc;
            Ok((f, Some(vc_emu::PcProbe { pc, mem: self.read_mem(pc, mem_len)? })))
        }
        fn can_type_text(&self) -> bool { true }
        fn type_text(&mut self, _petscii: &[u8]) -> Result<(), String> { Ok(()) }
        fn stop(&mut self) {}
    }
}

#[cfg(test)]
mod anzeige_tests {
    use super::anzeige_adresse;
    #[test]
    fn halt_zeigt_die_zeile_des_haltepunkts() {
        let punkte = [(1, true, 0x2045), (2, true, 0x204B), (3, false, 0x0900)];
        assert_eq!(anzeige_adresse(0x2048, Some(1), &punkte), 0x2045, "Hardware hielt hinter dem Befehl");
        assert_eq!(anzeige_adresse(0x2045, Some(2), &punkte), 0x204B, "Sprung am Haltepunkt landete am Ziel");
        assert_eq!(anzeige_adresse(0x2048, None, &punkte), 0x2048, "kein Punkt: PC");
        assert_eq!(anzeige_adresse(0x2048, Some(3), &punkte), 0x2048, "Datenpunkt gilt nicht");
        assert_eq!(anzeige_adresse(0x2048, Some(9), &punkte), 0x2048, "Punkt inzwischen gelöscht");
    }
    #[test]
    fn aufrufkette_oben_zeigt_dieselbe_zeile_wie_die_kopfzeile() {
        // Halt am Haltepunkt in Zeile 10 ($2045), die Hardware meldet den PC dahinter (Zeile 11, $2048): die Kette trägt die markierte Zeile
        let mut info = crate::bau::Info::default(); info.zeilen = vec![("a.asm".into(), 10, 0x2045, 3), ("a.asm".into(), 11, 0x2048, 1)];
        let a = anzeige_adresse(0x2048, Some(1), &[(1, true, 0x2045)]);
        let (ebenen, _) = super::kette(&info, a, 0xF0, &[]);
        assert_eq!(ebenen[0]["line"]["line"], 10);
    }
}

#[cfg(test)]
mod verlauf_tests {
    use super::*;
    fn cpu() -> vc_target::Cpu { vc_target::load_cpu(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data")), "6510").unwrap() }
    fn snap(eintraege: Vec<vc_emu::VerlaufEintrag>) -> crate::debug::Snap {
        crate::debug::Snap { verlauf: Some(std::sync::Arc::new(vc_emu::CpuVerlauf { eintraege, puffer: 8192, puffer_bekannt: true })), verlauf_seq: 3, ..Default::default() }
    }
    #[test]
    fn verlauf_json_nennt_zeilen_befehle_und_den_takt_beim_halt() {
        let mut info = crate::bau::Info::default(); info.zeilen = vec![("a.asm".into(), 7, 0x1000, 2)];
        // $1000 lda #$05 (2 Takte, ab Takt 100), danach $1002 nop (2 Takte): der Halt liegt bei 100 + 2 + 2 = 104
        let e = |pc, takt, b: [u8; 4]| vc_emu::VerlaufEintrag { pc, takt, bytes: b, a: 1, ..Default::default() };
        let sn = snap(vec![e(0x1000, 100, [0xA9, 0x05, 0, 0]), e(0x1002, 102, [0xEA, 0, 0, 0])]);
        let j = verlauf_json(&sn, &info, &HashMap::new(), &cpu());
        assert_eq!(j["seq"], 3); assert_eq!(j["n"], 2); assert_eq!(j["endTakt"], 104); assert_eq!(j["endeGenau"], true);
        assert_eq!(j["puffer"], 8192); assert_eq!(j["pufferBekannt"], true);
        let z0 = &j["eintraege"][0];
        assert_eq!(z0[0], 0x1000); assert_eq!(z0[6], -4, "Takte vor dem Halt, negativ"); assert!(z0[7].as_str().unwrap().starts_with("lda"), "{z0}");
        assert_eq!((z0[8].as_i64(), z0[9].as_u64()), (Some(0), Some(7)), "Quellzeile aus dem Build");
        assert_eq!(j["eintraege"][1][8], -1, "$1002 liegt außerhalb der Zeilentabelle");
        assert_eq!(j["dateien"][0], "a.asm");
        let leer = verlauf_json(&crate::debug::Snap { verlauf_seq: 4, verlauf_fehler: Some("x".into()), ..Default::default() }, &info, &HashMap::new(), &cpu());
        assert_eq!((leer["seq"].as_u64(), leer["n"].as_u64(), leer["fehler"].as_str()), (Some(4), Some(0), Some("x")));
    }
}
