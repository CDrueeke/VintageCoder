// SPDX-License-Identifier: GPL-3.0-or-later
//! Export-Dialog der Medien-Editoren (E3.4): Vorschau, Speichern ins Projekt (`build/export/`), Einbinden per `.include` bzw. `#include` und
//! „direkt in den Quelltext kopieren“ (ohne Include). Für BASIC DATA-Zeilen, auf Wunsch mit DATA-Loader (`vc_ide::loaderdlg`). Die Formate kommen aus `vc_media::project`,
//! die Vorschau aus `vc_ide_model::exportfacts`, die Zeile fürs Einbinden aus `vc_ide_model::dropinc`.
use crate::docstore::{ExportQuelle, Fehler};
use serde_json::{json, Value};
use std::path::Path;
use vc_basic::loader::Options;
use vc_ide::loaderdlg::{self, Medium};
use vc_ide_model::exportfacts as ef;

pub const FORMATE: &[&str] = &["asm", "inc", "bin", "prg", "data"];

pub fn adresse(s: &str) -> Option<u16> { ef::parse_addr(s) }
fn braucht_adresse(fmt: &str) -> bool { matches!(fmt, "inc" | "prg") }

/// Grunddaten für den Dialog
pub fn info(q: &ExportQuelle) -> Value { json!({ "rel": q.rel, "kind": q.kind, "name": q.name, "addr": ef::default_addr(&q.kind), "formats": FORMATE }) }

/// Farb-RAM des C64 (und C128): Ziel des Farbteils eines Textbildschirms
const FARB_RAM: u16 = 0xD800;

/// Zeilen zum Einlesen der DATA-Zeilen in den Speicher (BASIC V2 kennt kein `RESTORE zeile`: die Routine steht deshalb vor den DATA-Zeilen und liest ab dem aktuellen DATA-Zeiger).
/// `teile`: Zieladresse und Länge je Schleife, in der Reihenfolge der DATA-Zeilen
fn mit_routine(label: &str, addr: u16, teile: &[(u16, usize)], data: &str) -> String {
    let lab = label.trim(); let lab = if lab.is_empty() { "daten" } else { lab };
    let farben = if teile.len() > 1 { format!("REM {}\n", vc_i18n::t!("export-routine-rem-farben", addr = teile[1].0)) } else { String::new() };
    let schleifen: Vec<String> = teile.iter().map(|(a, n)| format!("FOR I = 0 TO {} : READ A : POKE {a} + I, A : NEXT", n.saturating_sub(1))).collect();
    format!("REM {}\n{farben}@{lab}_load:\n{} : RETURN\n{data}", vc_i18n::t!("export-routine-rem", label = lab, addr = addr), schleifen.join("\n"))
}

/// Wohin die Teile eines Mediums gehören: alle hintereinander ab `addr`. Ausnahme Textbildschirm: seine Farben (Teil `attrs`) gehören ins Farb-RAM.
/// `dateien`: die Binärdateien des Exports (eine je Teil, in der Reihenfolge der DATA-Zeilen)
fn ziele(kind: &str, addr: u16, dateien: &[(String, usize)]) -> Vec<(u16, usize)> {
    let farben = dateien.iter().filter(|f| kind == "screen" && f.0.ends_with(".attrs.bin")).map(|f| f.1).sum::<usize>();
    let rest = dateien.iter().map(|f| f.1).sum::<usize>() - farben;
    if farben > 0 { vec![(addr, rest), (FARB_RAM, farben)] } else { vec![(addr, rest)] }
}

/// DATA-Text samt Einleseroutine ab `addr` (wo es keinen Loader gibt)
fn routine_text(root: &Path, data: &Path, q: &ExportQuelle, name: &str, addr: &str, daten: &str) -> Option<String> {
    let ad = adresse(addr)?;
    let f = ef::preview_im_projekt(Some(root), data, &q.rel, &q.media_text, "bin", name, None).files;
    (!f.is_empty()).then(|| mit_routine(name, ad, &ziele(&q.kind, ad, &f), daten))
}

/// Wünsche zum DATA-Loader (`loader` der Befehle); `None`: nur die Daten
pub struct LoaderWunsch {
    pub activate: bool,
    /// eigene Adresse; `None`: der Planer wählt
    pub at: Option<String>,
    /// Quelltext, in den eingefügt wird, und sein Stand
    pub target: Option<String>,
    pub text: Option<String>,
}

impl LoaderWunsch {
    pub fn aus(v: &Value) -> Option<LoaderWunsch> {
        let o = v.as_object()?;
        let s = |k: &str| o.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_string);
        Some(LoaderWunsch { activate: o.get("activate").and_then(Value::as_bool).unwrap_or(true), at: o.get("at").and_then(Value::as_str).map(str::to_string), target: s("target"), text: o.get("text").and_then(Value::as_str).map(str::to_string) })
    }
    /// Optionen des Planers; `Err`: die eigene Adresse ist keine
    fn optionen(&self) -> Result<Options, String> {
        let at = match &self.at { None => None, Some(a) => Some(adresse(a).ok_or_else(|| vc_i18n::t!("exportdlg-adresse-ungueltig-loader").to_string())?) };
        Ok(Options { at, activate: self.activate })
    }
}

fn medium<'a>(root: &'a Path, data: &'a Path, q: &'a ExportQuelle) -> Medium<'a> { Medium { root, data, rel: &q.rel, text: &q.media_text } }

/// Alles zum Schalter „Loader mitliefern“: Sperrgrund bzw. Belegung, Aufruf und Include-Zeile
fn loader_info(root: &Path, data: &Path, q: &ExportQuelle, w: Option<&LoaderWunsch>, ziel: Option<&str>) -> Value {
    let m = medium(root, data, q);
    let locked = loaderdlg::unavailable(&m, ziel);
    // Kein Loader (System, Dialekt oder Art des Mediums): der Dialog zeigt statt des Schalters die Einleseroutine
    if locked.is_some() { return json!({ "locked": locked, "routine": true }); }
    let (Some(w), None) = (w, &locked) else { return json!({ "locked": locked }) };
    let o = match w.optionen() { Ok(o) => o, Err(e) => return json!({ "locked": null, "addrError": e }) };
    let (include, call) = match loaderdlg::include_line(&m, ziel.unwrap_or("main.bas"), &o) { Ok(x) => x, Err(e) => return json!({ "locked": null, "error": e }) };
    match loaderdlg::occupancy(&m, ziel, w.text.as_deref(), &o) {
        Ok(b) => {
            let r = &b.report;
            json!({ "locked": null, "include": include, "call": call, "targets": loaderdlg::ranges(r), "protect": r.protect_text(), "chars": r.charset_cut, "free": r.free, "growth": r.growth,
                    "seconds": (r.load_ms as usize + 500) / 1000, "estimated": b.estimated, "warnings": b.warnings })
        }
        // Fehler des Planers gehören bei eigener Adresse unter das Adressfeld
        Err(e) if o.at.is_some() => json!({ "locked": null, "include": include, "call": call, "addrError": e }),
        Err(e) => json!({ "locked": null, "include": include, "call": call, "error": e }),
    }
}

/// Vorschau: Dateien mit Größen, Text, Hex-Auszug oder Fehler. Bei BASIC DATA kommt `loader` dazu; mit Loader ist der Text der zum Kopieren.
pub fn vorschau(root: &Path, data: &Path, q: &ExportQuelle, fmt: &str, name: &str, addr: &str, routine: bool, loader: Option<&LoaderWunsch>, ziel: Option<&str>) -> Value {
    if !FORMATE.contains(&fmt) { return json!({ "error": vc_i18n::t!("export-format-unbekannt").to_string() }); }
    let a = adresse(addr);
    if braucht_adresse(fmt) && a.is_none() { return json!({ "error": vc_i18n::t!("exportdlg-prg-braucht-eine-gueltige-ladeadresse-z").to_string(), "files": [] }); }
    let p = ef::preview_im_projekt(Some(root), data, &q.rel, &q.media_text, fmt, name, if braucht_adresse(fmt) { a } else { None });
    let mut files: Vec<(String, usize)> = p.files.iter().map(|f| (f.0.clone(), f.1)).collect();
    let (mut text, mut error) = (p.text.clone(), p.error.clone());
    let info = (fmt == "data" && q.kind != "play").then(|| loader_info(root, data, q, loader, ziel));
    // Einleseroutine nur dort, wo es keinen Loader gibt
    if routine && info.as_ref().is_some_and(|i| i["routine"] == true) {
        match routine_text(root, data, q, name, addr, &p.text) {
            Some(t) => text = t,
            None => error = Some(vc_i18n::t!("export-routine-braucht-adresse").to_string()),
        }
    }
    if let (Some(w), Some(i)) = (loader, info.as_ref().filter(|i| i["locked"].is_null())) {
        match w.optionen().and_then(|o| loaderdlg::copy_text(&medium(root, data, q), ziel, name, &o)) {
            Ok(t) => { files.truncate(1); if let Some(f) = files.first_mut() { f.1 = t.len(); } text = t; }
            Err(e) => error = Some(i["addrError"].as_str().or(i["error"].as_str()).map_or(e, str::to_string)),
        }
        if error.is_none() { error = i["error"].as_str().or(i["addrError"].as_str()).map(str::to_string); }
    }
    json!({ "files": files.iter().map(|f| json!([f.0, f.1])).collect::<Vec<_>>(), "text": text, "hex": p.hex, "error": error, "loader": info })
}

/// Text zum direkten Einfügen in den Quelltext (Assembler: der erzeugte Quelltext; BASIC: DATA-Zeilen, mit Loader samt `END` und Loader davor,
/// ohne Loader auf Wunsch mit Einleseroutine ab der Adresse `routine`)
pub fn kopiertext(root: &Path, data: &Path, q: &ExportQuelle, ziel_basic: bool, name: &str, routine: Option<&str>, loader: Option<&LoaderWunsch>) -> Result<String, Fehler> {
    let fehler = |e: String| Fehler::mit("export-fehler", json!({ "detail": e }));
    if !ziel_basic { return ef::volltext_im_projekt(Some(root), data, &q.rel, &q.media_text, "asm", name, None).map_err(fehler); }
    match loader {
        Some(w) => w.optionen().and_then(|o| loaderdlg::copy_text(&medium(root, data, q), w.target.as_deref(), name, &o)).map_err(fehler),
        None => {
            let t = ef::volltext_im_projekt(Some(root), data, &q.rel, &q.media_text, "data", name, None).map_err(fehler)?;
            match routine {
                Some(addr) => routine_text(root, data, q, name, addr, &t).ok_or_else(|| Fehler::neu("export-routine-braucht-adresse")),
                None => Ok(t),
            }
        }
    }
}

/// In das Projekt schreiben (nach `build/export/`); liefert die Dateipfade. Mit Loader steht in der BASIC-Datei der Text zum Kopieren.
pub fn speichern(root: &Path, data: &Path, q: &ExportQuelle, fmt: &str, name: &str, addr: &str, loader: Option<&LoaderWunsch>) -> Result<Vec<String>, Fehler> {
    if !FORMATE.contains(&fmt) { return Err(Fehler::neu("op-ungueltig")); }
    let a = adresse(addr);
    if braucht_adresse(fmt) && a.is_none() { return Err(Fehler::neu("export-adresse")); }
    // erst den Text erzeugen: schlägt das fehl, wird nichts geschrieben
    let text = match loader.filter(|_| fmt == "data") { Some(w) => Some(kopiertext(root, data, q, true, name, None, Some(w))?), None => None };
    let v = vc_media::project::export_mit(root, data, &q.rel, fmt, Some(name).filter(|l| !l.is_empty()), if braucht_adresse(fmt) { a } else { None }, 10, 10, None).map_err(|e| Fehler::mit("export-fehler", json!({ "detail": e })))?;
    let files: Vec<String> = v["files"].as_array().map(|a| a.iter().filter_map(|f| f["path"].as_str().map(String::from)).collect()).unwrap_or_default();
    if let (Some(t), Some(f)) = (text, files.first()) {
        vc_core::atomar::schreiben(&root.join(f), t).map_err(|e| Fehler::mit("export-fehler", json!({ "detail": e.to_string() })))?;
    }
    Ok(files)
}

fn ist_asm(ziel: &str) -> bool { let z = ziel.to_ascii_lowercase(); z.ends_with(".asm") || z.ends_with(".inc") || z.ends_with(".s") }

/// Zeile zum Einbinden in den Quelltext `ziel` (mit dessen aktuellem `text`). Ohne Loader wird der Export vorher geschrieben; mit Loader
/// bindet die Zeile die Mediendatei selbst ein (nichts wird geschrieben) und nennt den Aufruf.
pub fn einbinden(root: &Path, data: &Path, q: &ExportQuelle, ziel: &str, text: &str, name: &str, loader: Option<&LoaderWunsch>) -> Result<(String, Vec<String>, Option<String>), Fehler> {
    let basic = !ist_asm(ziel);
    if let Some(w) = loader.filter(|_| basic) {
        let fehler = |e: String| Fehler::mit("export-fehler", json!({ "detail": e }));
        let (zeile, aufruf) = w.optionen().and_then(|o| loaderdlg::include_line(&medium(root, data, q), ziel, &o)).map_err(fehler)?;
        return Ok((zeile, vec![], Some(aufruf)));
    }
    // erst schreiben, dann die tatsächlich erzeugte Datei einbinden (ihr Name kommt aus dem Namen im Medium, nicht aus dem Dateinamen)
    let dateien = speichern(root, data, q, if basic { "data" } else { "asm" }, name, "", None)?;
    let erzeugt = dateien.first().cloned().ok_or_else(|| Fehler::mit("export-fehler", json!({ "detail": vc_i18n::t!("exportdlg-der-export-hat-keine-datei-erzeugt").to_string() })))?;
    let plan = vc_ide_model::dropinc::plan(ziel, text, &erzeugt, Some(root)).map_err(|e| Fehler::mit("export-abgelehnt", json!({ "detail": e.to_string() })))?;
    Ok((plan.line, dateien, None))
}

/// Datei des Testprogramms zum Loader
pub const TESTPROGRAMM: &str = "build/export/loader_test.bas";

/// „Im Emulator testen“ mit Loader: schreibt ein kleines Programm mit Aufruf und Loader und liefert seinen Pfad
pub fn testprogramm(root: &Path, data: &Path, q: &ExportQuelle, w: &LoaderWunsch) -> Result<String, Fehler> {
    let fehler = |e: String| Fehler::mit("export-fehler", json!({ "detail": e }));
    let text = w.optionen().and_then(|o| loaderdlg::test_program(&medium(root, data, q), TESTPROGRAMM, &o)).map_err(fehler)?;
    let ziel = root.join(TESTPROGRAMM);
    if let Some(d) = ziel.parent() { std::fs::create_dir_all(d).map_err(|e| fehler(e.to_string()))?; }
    vc_core::atomar::schreiben(&ziel, text).map_err(|e| fehler(e.to_string()))?;
    Ok(TESTPROGRAMM.into())
}

/// Quelle aus einer Mediendatei, die nicht geöffnet ist (Kontextmenü im Projektbaum)
pub fn quelle_aus_datei(root: &Path, rel: &str) -> Result<ExportQuelle, Fehler> {
    let fehler = |e: String| Fehler::mit("export-fehler", json!({ "detail": e }));
    let abs = vc_ide_model::fileops::abs_im_projekt(root, rel).map_err(fehler)?;
    let media_text = vc_core::textfile::read_source(&abs).map_err(|e| fehler(e.to_string()))?;
    let a = vc_media::parse_media(&media_text).map_err(fehler)?;
    Ok(ExportQuelle { rel: rel.to_string(), kind: a.kind, name: a.name, media_text })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quelle(tag: &str) -> (std::path::PathBuf, std::path::PathBuf, ExportQuelle) {
        let wurzel = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let dir = std::env::temp_dir().join(format!("vc_export_{tag}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&dir); std::fs::create_dir_all(dir.join("graphics")).unwrap();
        std::fs::copy(wurzel.join("testdata/beispiele/c64/sprite_demo/graphics/hero.vcsprite"), dir.join("graphics/hero.vcsprite")).unwrap();
        let text = std::fs::read_to_string(dir.join("graphics/hero.vcsprite")).unwrap();
        (dir, wurzel.join("data"), ExportQuelle { rel: "graphics/hero.vcsprite".into(), kind: "sprite".into(), name: "hero".into(), media_text: text })
    }
    fn wunsch(at: Option<&str>) -> LoaderWunsch { LoaderWunsch { activate: true, at: at.map(String::from), target: None, text: None } }
    #[test] fn vorschau_speichern_und_kopieren() {
        let (dir, data, q) = quelle("alt");
        let v = vorschau(&dir, &data, &q, "asm", "hero", "", false, None, None); assert!(v["error"].is_null() && v["loader"].is_null(), "{v}"); assert!(v["text"].as_str().unwrap().contains("hero"));
        let v = vorschau(&dir, &data, &q, "prg", "hero", "", false, None, None); assert!(v["error"].is_string(), "PRG braucht eine Ladeadresse");
        let v = vorschau(&dir, &data, &q, "prg", "hero", "$2000", false, None, None); assert!(v["error"].is_null()); assert!(v["hex"].as_str().unwrap().starts_with("2000"));
        let v = vorschau(&dir, &data, &q, "data", "hero", "", false, None, None); assert!(v["loader"]["locked"].is_null() && !v["text"].as_str().unwrap().contains("READ"), "{v}");
        let asm = kopiertext(&dir, &data, &q, false, "hero", None, None).unwrap(); assert!(asm.contains("hero") && !asm.contains(".include"), "ohne Include: {asm}");
        let f = speichern(&dir, &data, &q, "asm", "hero", "", None).unwrap(); assert!(f.iter().any(|p| p.ends_with(".asm")) && dir.join(&f[0]).is_file());
        let (zeile, _, _) = einbinden(&dir, &data, &q, "main.asm", "", "hero", None).unwrap(); assert!(zeile.starts_with(".include") && zeile.contains("build/export"), "{zeile}");
        let (zeile, _, _) = einbinden(&dir, &data, &q, "main.bas", "", "hero", None).unwrap(); assert!(zeile.starts_with("#include"), "{zeile}");
        assert_eq!(einbinden(&dir, &data, &q, "daten.txt", "", "hero", None).unwrap_err().code, "export-abgelehnt");
        std::fs::remove_dir_all(dir).ok();
    }
    #[test] fn loader_belegung_kopieren_einbinden_testen() {
        let (dir, data, q) = quelle("loader");
        let v = vorschau(&dir, &data, &q, "data", "hero", "", false, Some(&wunsch(None)), None);
        assert!(v["error"].is_null(), "{v}");
        assert_eq!(v["loader"]["targets"][0], "$0340–$03BF", "{v}");
        assert_eq!(v["loader"]["call"], "GOSUB @load_hero");
        assert!(v["loader"]["protect"].is_null() && v["loader"]["estimated"] == true, "{v}");
        assert!(v["text"].as_str().unwrap().contains("@load_hero:"), "{v}");
        // eigene, falsche Adresse: Fehler am Adressfeld
        let v = vorschau(&dir, &data, &q, "data", "hero", "", false, Some(&wunsch(Some("$0341"))), None);
        assert!(v["loader"]["addrError"].is_string() && v["error"].is_string(), "{v}");
        assert!(vorschau(&dir, &data, &q, "data", "hero", "", false, Some(&wunsch(Some("x"))), None)["loader"]["addrError"].is_string());
        let t = kopiertext(&dir, &data, &q, true, "figur", None, Some(&wunsch(None))).unwrap(); assert!(t.contains("@load_figur:") && t.contains("READ ZS$"), "{t}");
        let f = speichern(&dir, &data, &q, "data", "hero", "", Some(&wunsch(None))).unwrap();
        assert!(std::fs::read_to_string(dir.join(&f[0])).unwrap().contains("@load_hero:"), "{f:?}");
        let (zeile, dateien, aufruf) = einbinden(&dir, &data, &q, "main.bas", "", "hero", Some(&wunsch(None))).unwrap();
        assert_eq!((zeile.as_str(), dateien.len(), aufruf.as_deref()), ("#include \"graphics/hero.vcsprite\" loader", 0, Some("GOSUB @load_hero")));
        let rel = testprogramm(&dir, &data, &q, &wunsch(None)).unwrap();
        assert!(std::fs::read_to_string(dir.join(&rel)).unwrap().contains("#include \"../../graphics/hero.vcsprite\" loader"));
        assert_eq!(quelle_aus_datei(&dir, "graphics/hero.vcsprite").unwrap().kind, "sprite");
        assert!(quelle_aus_datei(&dir, "../x.vcsprite").is_err());
        std::fs::remove_dir_all(dir).ok();
    }
    #[test] fn routine_nur_auf_systemen_ohne_loader() {
        let (dir, data, q) = quelle("routine");
        // C64: Loader, keine Routine (auch nicht auf Anforderung)
        let v = vorschau(&dir, &data, &q, "data", "hero", "$2000", true, None, None);
        assert!(v["loader"]["routine"].is_null() && !v["text"].as_str().unwrap().contains("READ A"), "{v}");
        // C64, Tracker-Lied: seit DATA-Loader S7 gibt es einen Loader (Spielroutine, Rasterinterrupt), also keine Einleseroutine
        let lied = vc_media::project::create(&dir, &data, "lied", "c64.sid.song", "").unwrap()["path"].as_str().unwrap().to_string();
        let v = vorschau(&dir, &data, &quelle_aus_datei(&dir, &lied).unwrap(), "data", "lied", "$C000", true, None, None);
        assert!(v["loader"]["locked"].is_null() && v["loader"]["routine"] != true && !v["text"].as_str().unwrap().contains("POKE 49152 + I"), "{v}");
        // VC-20 mit 8 KB: kein Loader, die frühere Einleseroutine (auch für den Zeichensatz)
        std::fs::write(dir.join("v.vcprj"), r#"{"format":1,"project":{"name":"v"},"targets":[{"id":"vic20","system":"vic20","memory":"8k"}]}"#).unwrap();
        std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiele/c64/gfx_demo/graphics/font.vcchar"), dir.join("graphics/font.vcchar")).unwrap();
        let font = quelle_aus_datei(&dir, "graphics/font.vcchar").unwrap();
        for q in [&q, &font] {
            let v = vorschau(&dir, &data, q, "data", "x", "$2000", true, None, None);
            assert_eq!(v["loader"]["routine"], true, "{v}");
            let t = v["text"].as_str().unwrap(); assert!(t.contains("@x_load:") && t.contains("POKE 8192 + I"), "{t}");
            assert!(vorschau(&dir, &data, q, "data", "x", "", true, None, None)["error"].is_string(), "Routine braucht eine Adresse");
            assert!(kopiertext(&dir, &data, q, true, "x", Some("$2000"), None).unwrap().contains("READ A"));
        }
        std::fs::remove_dir_all(dir).ok();
    }
    /// Werte der DATA-Zeilen und (Zieladresse, Anzahl) je Schleife der Einleseroutine
    fn schleifen_und_werte(text: &str) -> (Vec<(u32, usize)>, usize) {
        let werte = text.lines().filter_map(|l| l.strip_prefix("DATA ")).map(|l| l.split(',').count()).sum();
        let schleifen = text.lines().filter(|l| l.starts_with("FOR I = 0 TO ")).map(|l| {
            let n: usize = l["FOR I = 0 TO ".len()..].split(' ').next().unwrap().parse().unwrap();
            let a: u32 = l.split("POKE ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
            (a, n + 1)
        }).collect();
        (schleifen, werte)
    }
    #[test] fn routine_liest_alle_teile() {
        let wurzel = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let data = wurzel.join("data");
        let dir = std::env::temp_dir().join(format!("vc_export_teile_{}", std::process::id())); let _ = std::fs::remove_dir_all(&dir); std::fs::create_dir_all(&dir).unwrap();
        let mut quelle = |profil: &str, art: &str, name: &str| {
            let r = vc_media::project::create(&dir, &data, name, profil, "").unwrap();
            let rel = r["path"].as_str().unwrap().to_string();
            ExportQuelle { media_text: std::fs::read_to_string(dir.join(&rel)).unwrap(), rel, kind: art.into(), name: name.into() }
        };
        // Textbildschirm: 1000 Zeichen ab der Adresse, 1000 Farben ins Farb-RAM
        let q = quelle("c64.screen.text", "screen", "bild");
        // (am C64 kann der Dialog dafür den Loader; die Routine selbst wird hier direkt geprüft)
        let daten = kopiertext(&dir, &data, &q, true, "bild", None, None).unwrap();
        for t in [routine_text(&dir, &data, &q, "bild", "$0400", &daten).unwrap(), kopiertext(&dir, &data, &q, true, "bild", Some("$0400"), None).unwrap()] {
            let (s, _) = schleifen_und_werte(&t); assert_eq!(s, [(1024, 1000), (55296, 1000)], "{t}");
        }
        assert_eq!(schleifen_und_werte(&kopiertext(&dir, &data, &q, true, "bild", Some("$0400"), None).unwrap()).1, 2000);
        // Song, Tilemap: alle Teile hintereinander, eine Schleife über alle Werte
        for (profil, art) in [("c64.sid.song", "song"), ("c64.tilemap.2x2", "tilemap")] {
            let q = quelle(profil, art, art);
            let t = kopiertext(&dir, &data, &q, true, art, Some("$C000"), None).unwrap();
            let (s, werte) = schleifen_und_werte(&t); assert!(werte > 0); assert_eq!(s, [(49152, werte)], "{t}");
            assert!(t.matches("@").count() > 2, "mehrere Teile: {t}");
        }
        std::fs::remove_dir_all(dir).ok();
    }
    #[test] fn play_song_nur_als_basic_programm() {
        let wurzel = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let dir = std::env::temp_dir().join(format!("vc_export_play_{}", std::process::id())); let _ = std::fs::remove_dir_all(&dir); std::fs::create_dir_all(dir.join("music")).unwrap();
        std::fs::copy(wurzel.join("testdata/beispiele/mega65/play_demo/music/tune_play.vcplay"), dir.join("music/tune_play.vcplay")).unwrap();
        let text = std::fs::read_to_string(dir.join("music/tune_play.vcplay")).unwrap();
        let q = ExportQuelle { rel: "music/tune_play.vcplay".into(), kind: "play".into(), name: "tune_play".into(), media_text: text };
        // der Dialog bietet für PLAY nur „data“ (BASIC-Programm); der Kern liefert dafür die BASIC-Zeilen
        let v = vorschau(&dir, &wurzel.join("data"), &q, "data", "tune_play", "", false, None, None); assert!(v["error"].is_null() && v["loader"].is_null(), "{v}");
        let t = v["text"].as_str().unwrap(); assert!(t.contains("VOL") && t.contains("TEMPO") && t.contains("ENVELOPE") && t.contains("PLAY"), "{t}");
        let f = speichern(&dir, &wurzel.join("data"), &q, "data", "tune_play", "", None).unwrap(); assert!(f[0].ends_with("tune_play.bas") && dir.join(&f[0]).is_file(), "{f:?}");
        std::fs::remove_dir_all(dir).ok();
    }
}
