// SPDX-License-Identifier: GPL-3.0-or-later
//! Build und Starten (E1.3): Build im Hintergrund über `vc_ide::projfile::build_gui` (Ereignisse `build:started`, `build:done`),
//! Starten des Ergebnisses im Emulator oder auf einer eingerichteten Maschine (`run:started`, `run:failed`), Beenden (`run_stop`).
//! Das Ergebnis des letzten Builds (Ziel, Artefakt, Segmente, Zeilenadressen, Marken) bleibt für Statuszeile, „Ab hier starten“ und Debug erhalten.
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// Was vom letzten gelungenen Build gebraucht wird
#[derive(Clone, Debug, Default)]
pub struct Info {
    pub rel: String,
    pub target: String,
    pub artifact: PathBuf,
    pub size: u64,
    pub run: Option<u16>,
    pub symbols: HashMap<String, i64>,
    /// (Datei, Zeile ab 1, Adresse, Länge)
    pub zeilen: Vec<(String, usize, u16, usize)>,
    /// (Start, Länge)
    pub segmente: Vec<(u32, usize)>,
    /// (Datei, Zeile ab 1, kleinste, größte Zyklenzahl der Anweisung)
    pub zyklen: Vec<(String, usize, u8, u8)>,
    /// Der Build hat die Disketten des Projekts geschrieben
    pub disk_neu: bool,
    /// Zuordnung BASIC-Zeile → Quellzeile (nur natives BASIC), Grundlage des BASIC-Debuggers
    pub bmap: Option<PathBuf>,
}

impl Info {
    /// Aus dem Build-Ergebnis (`ok: true`); `None` bei Fehlschlag
    pub fn aus(root: &Path, v: &Value) -> Option<Info> {
        if v["ok"] != true { return None; }
        let art = v["artifact"].as_str()?;
        Some(Info {
            rel: v["file"].as_str().unwrap_or("").to_string(), target: v["target"].as_str().unwrap_or("c64").to_string(), artifact: root.join(art), size: v["size"].as_u64().unwrap_or(0),
            run: v["run"].as_u64().map(|x| x as u16),
            symbols: v["symbols"].as_array().map(|a| a.iter().filter_map(|s| Some((s["name"].as_str()?.to_string(), s["value"].as_i64()?))).collect()).unwrap_or_default(),
            zeilen: v["lines"].as_array().map(|a| a.iter().filter_map(|l| Some((l["file"].as_str()?.to_string(), l["line"].as_u64()? as usize, l["addr"].as_u64()? as u16, l["len"].as_u64()? as usize))).collect()).unwrap_or_default(),
            zyklen: v["lines"].as_array().map(|a| a.iter().filter_map(|l| Some((l["file"].as_str()?.to_string(), l["line"].as_u64()? as usize, l["cyc"][0].as_u64()? as u8, l["cyc"][1].as_u64()? as u8))).collect()).unwrap_or_default(),
            disk_neu: !v["disk"].is_null() && v["disk_error"].is_null(),
            bmap: v["bmap"].as_str().map(|p| root.join(p)),
            segmente: v["segments"].as_array().map(|a| a.iter().filter_map(|s| Some((s["start"].as_u64()? as u32, s["length"].as_u64()? as usize))).collect()).unwrap_or_default(),
        })
    }
    /// Zyklenzahl je Zeile einer Datei: `[ [zeile, min, max] ]` (Zeile ab 1); Zeilen mit mehreren Anweisungen (Makros) summieren
    pub fn zyklen_json(&self, rel: &str) -> Value {
        let mut m: std::collections::BTreeMap<usize, (u32, u32)> = Default::default();
        for (f, z, a, b) in &self.zyklen { if f == rel { let e = m.entry(*z).or_default(); e.0 += *a as u32; e.1 += *b as u32; } }
        Value::Array(m.into_iter().map(|(z, (a, b))| json!([z, a, b])).collect())
    }
    /// Quelldatei und Zeile (ab 1) zu einer Adresse
    pub fn zeile_bei(&self, pc: u16) -> Option<(&str, usize)> { self.zeilen.iter().find(|(_, _, a, l)| pc >= *a && (pc as usize) < *a as usize + (*l).max(1)).map(|(f, n, _, _)| (f.as_str(), *n)) }
    /// Adresse zu Datei und Zeile (ab 1)
    pub fn adresse_von(&self, datei: &str, zeile: usize) -> Option<u16> { self.zeilen.iter().find(|(f, n, _, _)| f == datei && *n == zeile).map(|(_, _, a, _)| *a) }
    /// Marke (ohne Punkt, bei mehreren die alphabetisch erste) zu einer Adresse
    pub fn marke_bei(&self, a: u16) -> Option<&str> { self.symbols.iter().filter(|(n, v)| **v == a as i64 && !n.contains('.')).map(|(n, _)| n.as_str()).min() }
    /// Zusammenfassung für die Oberfläche
    pub fn json(&self) -> Value {
        json!({ "rel": self.rel, "target": self.target, "artifact": self.artifact.to_string_lossy(), "size": self.size, "run": self.run, "segments": self.segmente.iter().map(|(s, l)| json!([s, l])).collect::<Vec<_>>() })
    }
}

#[derive(Default)]
pub struct Bau { pub laeuft: AtomicBool, pub info: Mutex<Option<Info>>, pub ziel: Mutex<String>, /** Es läuft eine Starterkennung (nur eine) */ pub wacht: AtomicBool, /** Starten nacheinander */ pub starten: Mutex<()> }

impl Bau {
    /// Beginnt einen Build; `false`, wenn schon einer läuft
    pub fn beginnen(&self) -> bool { !self.laeuft.swap(true, Ordering::SeqCst) }
    pub fn ende(&self) { self.laeuft.store(false, Ordering::SeqCst); }
    /// Anderes oder kein Projekt: letzter Build und gewähltes Startziel gehören zum bisherigen und gelten nicht weiter
    pub fn vergessen(&self) {
        *self.info.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.ziel.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clear();
    }
    /// Führt den Build-Thread-Rumpf mit Panikschutz aus: bei einer Panik endet der Build (sonst bliebe er für immer „läuft“); `Some(Meldung)` für `build:done`
    pub fn geschuetzt(&self, f: impl FnOnce()) -> Option<String> {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
            Ok(()) => None,
            Err(p) => {
                self.ende();
                let was = p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_default();
                Some(vc_i18n::t!("bau-abgestuerzt", was = was).to_string())
            }
        }
    }
}

/// Quelldatei zum Build: mit `nur_aktiv` die aktive, sonst das Start-Programm des Projekts; `None`, wenn keine in Frage kommt
pub fn quelle(pf: Option<&vc_ide::projfile::ProjectFile>, dateien: &[String], aktiv: Option<&str>, nur_aktiv: bool) -> Option<String> {
    // baubar: Assembler und natives BASIC (`.bas`, `.lst`, `.tur`); `.sbas` ist abgeschaltet
    let baubar = |s: &String| { let l = s.to_ascii_lowercase(); [".asm", ".bas", ".lst", ".tur"].iter().any(|e| l.ends_with(e)) };
    let asm = |s: &String| s.to_ascii_lowercase().ends_with(".asm");
    let aktiv = aktiv.map(String::from).filter(baubar);
    if nur_aktiv { return aktiv; }
    // F5/F7: immer das Start-Programm, egal was offen ist (für die offene Datei gibt es „Build der aktiven Datei“); ohne Projekt die aktive Datei
    pf.and_then(|p| p.main_file()).filter(|m| baubar(m) && dateien.contains(m)).or(aktiv)
        .or_else(|| dateien.iter().find(|d| asm(d) && !d.contains('/')).cloned())
        .or_else(|| dateien.iter().find(|d| baubar(d) && !d.contains('/')).cloned())
}

/// Kein Prozess starten (Tests, Prüfbrücke): `VC_TEST_NO_SPAWN`
pub fn gesperrt() -> bool { cfg!(test) || std::env::var_os("VC_TEST_NO_SPAWN").is_some() }

/// Artefakt im Ziel starten (Emulator des Systems oder eingerichtete Maschine `ziel`); liefert die Kommandozeile bzw. eine Meldung und
/// Warnungen (z. B. dass die Diskette nicht mitgeht). Disketten-Projekte starten von der Startdiskette ([`vc_ide::launch::startdiskette`]).
/// `ersetzen`: Name auf der SD-Karte eines MEGA65, dessen Ersetzen der Nutzer bestätigt hat.
pub fn starten(root: &Path, data: &Path, info: &Info, ziel: &str, ersetzen: Option<&str>) -> Result<(String, Vec<String>), vc_ide::mega65net::Fehler> {
    if gesperrt() {
        // Prüfbrücke: kein Emulator; mit `VC_TEST_FAKE_EMU=<Sekunden>` läuft stattdessen ein Platzhalterprozess, damit Ende und Beenden prüfbar sind
        #[cfg(windows)]
        if let Some(n) = std::env::var("VC_TEST_FAKE_EMU").ok().filter(|v| v.parse::<u32>().is_ok()) {
            vc_ide::launch::stop_running();
            let n: u32 = n.parse().unwrap_or(1);
            let c = std::process::Command::new("ping").args(["-n", &(n + 1).to_string(), "127.0.0.1"]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).spawn().map_err(|e| e.to_string())?; vc_ide::launch::adopt(c);
        }
        #[cfg(unix)]
        if let Some(n) = std::env::var("VC_TEST_FAKE_EMU").ok().filter(|v| v.parse::<u32>().is_ok()) {
            vc_ide::launch::stop_running();
            let c = vc_ide::launch::isolate(std::process::Command::new("sleep").arg(n)).spawn().map_err(|e| e.to_string())?; vc_ide::launch::adopt(c);
        }
        return Ok((vc_i18n::t!("gui-testlauf-kein-emulator-gestartet").to_string(), vec![]));
    }
    let maschine = vc_ide::settings::effective().start_machine(ziel, &info.target).cloned();
    let herkunft = vc_ide::launch::Herkunft { rel: &info.rel, disk_neu: info.disk_neu };
    match maschine {
        Some(m) => vc_ide::launch::start_auf_maschine(&m, &info.artifact, &info.target, herkunft, ersetzen),
        None => Ok((vc_ide::launch::spawn_mit(&info.artifact, &info.target, &vc_ide::launch::atari_variant(root), &vc_ide::launch::project_args(data, root, &info.target), Some(herkunft), (ziel == "@denise").then_some("denise"))?, vec![])),
    }
}

/// Startziele des Systems: Emulator des Systems und eingerichtete Maschinen: `[ { id, name } ]`; `current` ist die Wahl
/// Name eines Geräts in der Zielauswahl; beim MEGA65 mit dem Weg, den F5 nimmt
fn zielname(m: &vc_ide::settings::Machine) -> String {
    let n = m.display_name().to_string();
    if m.kind != "mega65" { return n; }
    let wege = m.wege().iter().map(|l| if *l == vc_ide::mega65net::Link::Eth { "Ethernet" } else { "USB" }).collect::<Vec<_>>().join(" + ");
    format!("{n} ({wege})")
}

pub fn ziele(system: &str, wahl: &str) -> Value { ziele_aus(&vc_ide::settings::effective(), system, wahl) }
fn ziele_aus(einst: &vc_ide::settings::Settings, system: &str, wahl: &str) -> Value {
    let emu = { let k = einst.emulator_for(system).kind; if k.is_empty() { vc_i18n::t!("gui-emulator").to_string() } else { vc_ide::targets::kind_label(&k).to_string() } };
    // Debuggen nur, wo das Ziel es kann: sonst bleibt der Knopf aus und nennt den Grund (nie still ein anderes Ziel starten); dieselbe Regel gilt je Eintrag der Zielauswahl („kein Debuggen“)
    let grund_zu = |id: &str, name: &str| -> Option<String> {
        let art = if id == "@denise" { Some("denise".to_string()) } else if id == "@emulator" { Some(einst.emulator_for(system).kind) } else { None };
        match art {
            Some(k) => (!k.is_empty() && vc_ide::emulators::for_kind(&k).is_some_and(|e| !e.caps.can_debug())).then(|| vc_i18n::t!("dbgui-ziel-ohne-debug", ziel = name).to_string()),
            None => einst.machine(id).filter(|m| m.kind == "mega65" && matches!(vc_ide::mega65net::debug_schnittstelle(m), Err(vc_ide::mega65net::DebugSperre::NurUsb))).map(|_| vc_i18n::t!("dbgui-ziel-ohne-debug", ziel = name).to_string()),
        }
    };
    let eintrag = |id: &str, name: String| { let kann = grund_zu(id, &name).is_none(); json!({ "id": id, "name": name, "debug": kann }) };
    let mut v = vec![eintrag("@emulator", emu.clone())];
    // Denise (nur C64, nur Starten): zusätzlich wählbar, solange es nicht ohnehin der Standard-Emulator ist
    let denise = system == "c64" && vc_ide::emulators::enabled("denise") && einst.emulator_for("c64").kind != "denise";
    if denise { v.push(eintrag("@denise", vc_ide::targets::kind_label("denise").to_string())); }
    for m in einst.machines_for(system) { v.push(eintrag(&m.id, zielname(m))); }
    let start = einst.start_machine(wahl, system);
    let denise_gewaehlt = denise && wahl == "@denise";
    let name = if denise_gewaehlt { vc_ide::targets::kind_label("denise").to_string() } else { start.map(zielname).unwrap_or_else(|| emu.clone()) };
    let gewaehlt = einst.machine(wahl).map_or(wahl, |m| m.id.as_str());   // zusammengeführter Eintrag: die neue Kennung
    // ohne Wahl in der Kopfzeile gilt das eingestellte Startziel des Systems: der Haken steht dort, wo auch der Knopf hinweist (dev#125)
    let aktuell = if wahl.is_empty() { start.map_or("@emulator", |m| m.id.as_str()) } else if wahl == "@denise" && !denise { "@emulator" } else { gewaehlt };
    let grund = grund_zu(aktuell, &name);
    json!({ "system": vc_ide::targets::system(system).map(|s| s.name()).unwrap_or_else(|| system.to_uppercase()), "current": aktuell, "name": name, "targets": v, "debug": grund.is_none(), "debugGrund": grund })
}

/// Warum das gewählte Startziel nicht debuggt werden kann (`None`: es geht)
pub fn debug_grund(einst: &vc_ide::settings::Settings, system: &str, wahl: &str) -> Option<String> {
    ziele_aus(einst, system, wahl)["debugGrund"].as_str().map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ohne_wahl_steht_der_haken_beim_eingestellten_startziel() {
        let m = vc_ide::settings::Machine { id: "m1".into(), name: "MEGA65".into(), kind: "mega65".into(), target: "mega65".into(), ..Default::default() };
        let mut e = vc_ide::settings::Settings::default(); e.add_target("mega65"); e.machines.push(m);
        assert_eq!(ziele_aus(&e, "mega65", "")["current"], "@emulator", "ohne eingestelltes Startziel gilt der Emulator");
        e.target_mut("mega65").unwrap().start_on = "m1".into();
        let z = ziele_aus(&e, "mega65", "");
        assert_eq!(z["current"], "m1", "Haken und Knopf nennen dasselbe Ziel"); assert!(z["name"].as_str().unwrap().contains("MEGA65"));
        assert_eq!(ziele_aus(&e, "mega65", "@emulator")["current"], "@emulator", "die Wahl in der Kopfzeile geht vor");
    }
    #[test] fn denise_ist_im_zielmenue_des_c64_wenn_es_nicht_der_standard_ist() {
        let mut e = vc_ide::settings::Settings::default(); e.add_target("c64");
        let z = ziele_aus(&e, "c64", "");
        let ids: Vec<&str> = z["targets"].as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["@emulator", "@denise"]);
        assert_eq!((z["current"].as_str(), z["name"].as_str().is_some_and(|n| n.contains("VICE"))), (Some("@emulator"), true));
        let z = ziele_aus(&e, "c64", "@denise");
        assert_eq!((z["current"].as_str(), z["name"].as_str()), (Some("@denise"), Some("Denise")));
        // andere Systeme kennen Denise nicht
        e.add_target("atari8");
        assert!(ziele_aus(&e, "atari8", "")["targets"].as_array().unwrap().iter().all(|t| t["id"] != "@denise"));
        // ist Denise der Standard-Emulator, steht es schon als „Emulator“ da: kein zweiter Eintrag
        let t = e.target_mut("c64").unwrap(); let id = t.add_emulator("denise"); t.set_standard(&id);
        let ids: Vec<String> = ziele_aus(&e, "c64", "")["targets"].as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap().to_string()).collect();
        assert_eq!(ids, ["@emulator"]);
    }
    #[test] fn ziel_ohne_debugger_sperrt_das_debuggen() {
        let mut e = vc_ide::settings::Settings::default(); e.add_target("c64");
        assert_eq!(ziele_aus(&e, "c64", "")["debug"], true, "VICE kann debuggen");
        let z = ziele_aus(&e, "c64", "@denise");
        assert_eq!(z["debug"], false); assert!(z["debugGrund"].as_str().unwrap().contains("Denise"));
        assert!(debug_grund(&e, "c64", "@denise").is_some() && debug_grund(&e, "c64", "@emulator").is_none());
        // jedes Ziel der Auswahl trägt sein eigenes `debug` (Anzeige „kein Debuggen“ im Menü), unabhängig vom gewählten
        let je: Vec<(String, bool)> = z["targets"].as_array().unwrap().iter().map(|t| (t["id"].as_str().unwrap().to_string(), t["debug"].as_bool().unwrap())).collect();
        assert_eq!(je, [("@emulator".to_string(), true), ("@denise".to_string(), false)]);
        assert_eq!(ziele_aus(&e, "c64", "@emulator")["targets"], z["targets"], "die Wahl ändert die Einträge nicht");
        // ist Denise der Standard-Emulator, gilt es auch für „Emulator“
        let t = e.target_mut("c64").unwrap(); let id = t.add_emulator("denise"); t.set_standard(&id);
        assert!(debug_grund(&e, "c64", "@emulator").is_some());
    }
    #[test] fn projektwechsel_vergisst_bau_und_startziel() {
        let b = Bau::default(); *b.ziel.lock().unwrap() = "u64".into(); *b.info.lock().unwrap() = Info::aus(Path::new("/p"), &json!({ "ok": true, "file": "a.asm", "target": "c64", "artifact": "build/a.prg" }));
        assert!(b.info.lock().unwrap().is_some());
        b.vergessen();
        assert!(b.info.lock().unwrap().is_none() && b.ziel.lock().unwrap().is_empty());
    }
    #[test] fn quelle_nimmt_aktive_oder_haupt_oder_erste_asm() {
        let d: Vec<String> = ["lib/x.inc", "a.asm", "b.asm", "n.txt"].iter().map(|s| s.to_string()).collect();
        assert_eq!(quelle(None, &d, Some("b.asm"), false).as_deref(), Some("b.asm"));
        assert_eq!(quelle(None, &d, Some("n.txt"), false).as_deref(), Some("a.asm"), "keine Quelle aktiv: erste im Projekt");
        assert_eq!(quelle(None, &d, Some("n.txt"), true), None, "aktive Datei verlangt, aber keine Quelle");
        assert_eq!(quelle(None, &[], None, false), None);
        // natives BASIC ist baubar; Assembler hat bei der Vorgabe ohne Hauptquelle Vorrang
        let b: Vec<String> = ["x.txt", "hello_basic.bas", "a.asm"].iter().map(|s| s.to_string()).collect();
        assert_eq!(quelle(None, &b, Some("hello_basic.bas"), true).as_deref(), Some("hello_basic.bas"));
        assert_eq!(quelle(None, &b, None, false).as_deref(), Some("a.asm"));
        assert_eq!(quelle(None, &["hello_basic.bas".to_string()], None, false).as_deref(), Some("hello_basic.bas"));
        // das Start-Programm gewinnt auch, wenn eine andere BASIC-Datei offen ist
        let mut pf = vc_ide::projfile::ProjectFile::default(); pf.main = Some("hello_basic.bas".into());
        let d2: Vec<String> = ["hello_basic.bas", "pruefung.bas", "a.asm"].iter().map(|s| s.to_string()).collect();
        assert_eq!(quelle(Some(&pf), &d2, Some("pruefung.bas"), false).as_deref(), Some("hello_basic.bas"));
        assert_eq!(quelle(Some(&pf), &d2, Some("a.asm"), false).as_deref(), Some("hello_basic.bas"));
        assert_eq!(quelle(Some(&pf), &d2, Some("pruefung.bas"), true).as_deref(), Some("pruefung.bas"), "Aktive Datei bauen");
        // „Automatisch“: das erste Programm der Projektdatei
        pf.main = None; pf.sources = vec![vc_ide::projfile::Source { kind: "basic".into(), files: vec!["pruefung.bas".into()], ..Default::default() }];
        assert_eq!(quelle(Some(&pf), &d2, Some("a.asm"), false).as_deref(), Some("pruefung.bas"));
    }
    #[test] fn info_aus_dem_bauergebnis() {
        let v = json!({ "ok": true, "file": "a.asm", "target": "c64", "artifact": "build/a.prg", "size": 12, "run": 2064, "symbols": [{ "name": "start", "value": 2064 }],
                        "lines": [{ "file": "a.asm", "line": 3, "addr": 2064, "len": 2 }], "segments": [{ "start": 2049, "length": 12 }] });
        let i = Info::aus(Path::new("/p"), &v).unwrap();
        assert_eq!((i.target.as_str(), i.run, i.symbols["start"], i.zeilen[0].1, i.segmente[0].1), ("c64", Some(2064), 2064, 3, 12)); assert_eq!(i.artifact, PathBuf::from("/p/build/a.prg"));
        assert!(Info::aus(Path::new("/p"), &json!({ "ok": false })).is_none());
    }
    #[test] fn zyklen_je_zeile_summieren_bei_makros() {
        let v = json!({ "ok": true, "file": "a.asm", "artifact": "build/a.prg", "lines": [
            { "file": "a.asm", "line": 3, "addr": 2064, "len": 2, "cyc": [2, 2] }, { "file": "a.asm", "line": 4, "addr": 2066, "len": 3, "cyc": [4, 5] }, { "file": "a.asm", "line": 4, "addr": 2069, "len": 1, "cyc": [2, 2] }, { "file": "a.asm", "line": 5, "addr": 2070, "len": 1, "cyc": null }] });
        let i = Info::aus(Path::new("/p"), &v).unwrap();
        assert_eq!(i.zyklen_json("a.asm"), json!([[3, 2, 2], [4, 6, 7]])); assert_eq!(i.zyklen_json("b.asm"), json!([]));
    }
    #[test] fn bauen_laeuft_nur_einmal() { let b = Bau::default(); assert!(b.beginnen()); assert!(!b.beginnen()); b.ende(); assert!(b.beginnen()); }
    #[test] fn panik_im_bau_beendet_den_bau_und_meldet_fehler() {
        let b = Bau::default(); assert!(b.beginnen());
        let m = b.geschuetzt(|| panic!("kaputte Daten")); // Panikmeldung im Testprotokoll ist erwartet
        assert!(m.unwrap().contains("kaputte Daten"));
        assert!(b.beginnen(), "nach der Panik kann wieder gebaut werden");
        assert!(b.geschuetzt(|| {}).is_none());
    }
    #[test] fn vergifteter_mutex_blockiert_nicht_fuer_immer() {
        let b = std::sync::Arc::new(Bau::default());
        let b2 = b.clone();
        let _ = std::thread::spawn(move || { let _g = b2.info.lock().unwrap(); panic!("im gesperrten Zustand"); }).join();
        assert!(b.info.is_poisoned());
        assert!(b.info.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_none());
    }
}
