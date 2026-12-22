// SPDX-License-Identifier: GPL-3.0-or-later
//! Zusatzfenster (dev#116, E1): bauen, schließen, Lage merken, Fokus und Menü. Die Buchführung steht in `fensterbuch.rs`, die Rechnung zur Lage in `fenster.rs`.
//! Sperren auf das Buch werden nie über einen Fensteraufruf gehalten (Fensterereignisse kommen auf demselben Faden zurück). Öffnen, Schließen und
//! „bereit“ laufen nacheinander über die Reihe aus `fensterreihe.rs`; die Funktionen mit `_jetzt` rufen nur deren Aufträge auf.
use crate::cmds::Shell;
use crate::docstore::Fehler;
use crate::fenster::{self, Merk, Zustand};
use crate::fensterbuch::{Art, Buch, HAUPT};
use crate::fensterreihe::{self, Welt, REIHE};
use crate::textbesitz::CODE;
use serde_json::{json, Value};
use std::sync::{Mutex, MutexGuard, PoisonError};
use tauri::{AppHandle, Manager, WebviewWindow};

/// Ersatzlagen (Monitor abgesteckt) je Art: solange das Fenster dort unverschoben steht, bleibt die gemerkte Lage erhalten
static ERSATZ: Mutex<Vec<(Art, (i32, i32))>> = Mutex::new(Vec::new());
/// Zugriffe auf `fenster.json` nacheinander
static DATEI: Mutex<()> = Mutex::new(());

fn buch(sh: &Shell) -> MutexGuard<'_, Buch> { sh.fenster.lock().unwrap_or_else(PoisonError::into_inner) }

/// Gibt es wirkliche Fenster? In der Prüfbrücke nur auf Wunsch (`VC_TEST_FENSTER=1`): dort spielt eine zweite Browserseite das Zusatzfenster
fn mit_fenstern() -> bool { !cfg!(feature = "testbridge") || std::env::var_os("VC_TEST_FENSTER").is_some() }

fn merken_aendern(art: Art, f: impl FnOnce(&mut Merk)) {
    let _g = DATEI.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(p) = fenster::datei_zusatz() else { return };
    let mut m = fenster::merkbuch_lesen(&p);
    let e = m.entry(art.kennung().to_string()).or_default();
    let alt = e.clone(); f(e);
    if *e != alt { fenster::merkbuch_schreiben(&p, &m); }
}
fn gemerkt(art: Art) -> Merk { fenster::datei_zusatz().map(|p| fenster::merkbuch_lesen(&p)).and_then(|m| m.get(art.kennung()).cloned()).unwrap_or_default() }

fn titel(art: Art) -> String { format!("VintageCoder · {}", vc_i18n::translate(art.titel_schluessel(), &[])) }

fn projekt(app: &AppHandle) -> Option<std::path::PathBuf> { app.state::<Shell>().projekt.lock().unwrap_or_else(PoisonError::into_inner).clone() }

/// Datei des Dokuments, das dem Fenster gehört (im Projekt relativ mit „/“, sonst absolut)
fn datei_von(app: &AppHandle, art: Art) -> Option<String> {
    let sh = app.state::<Shell>();
    let id = buch(&sh).dokument(art)?;
    let p = sh.docs.lock().unwrap_or_else(PoisonError::into_inner).get(id).ok()?.dateien().into_iter().next()?.0;
    let rel = projekt(app).and_then(|w| p.strip_prefix(&w).ok().map(|r| r.to_string_lossy().replace('\\', "/")));
    Some(rel.unwrap_or_else(|| p.to_string_lossy().into_owned()))
}

/// Datei, die eine Daten-Ansicht zeigt (E4): nur Hex hat eine (`stand.hex.rel`, vom Fenster gespiegelt)
fn ansicht_datei(app: &AppHandle, art: Art) -> Option<String> {
    if art != Art::Hex { return None; }
    buch(&app.state::<Shell>()).stand_von(art).and_then(|s| s["hex"]["rel"].as_str().map(String::from))
}

/// Titel und gemerkte Datei dem Dokument nachführen (Daten-Ansichten: der Anzeigestand)
pub fn nachfuehren(app: &AppHandle, art: Art) {
    if !art.ist_editor() && !art.ist_ansicht() { return; }
    let d = if art.ist_ansicht() { ansicht_datei(app, art) } else { datei_von(app, art) };
    if let Some(w) = app.get_webview_window(&art.label()) {
        let name = d.as_ref().and_then(|f| std::path::Path::new(f).file_stem().map(|s| s.to_string_lossy().into_owned()));
        let _ = w.set_title(&name.map_or_else(|| titel(art), |n| format!("{} · {n}", titel(art))));
    }
    let geblieben = buch(&app.state::<Shell>()).geblieben.contains(&art);
    if let Some(w) = projekt(app).filter(|_| !geblieben) { merken_aendern(art, |m| { m.je_projekt.insert(w.to_string_lossy().into_owned(), d); }); }
}

/// Nach einem erfolgreichen Befehl eines Zusatzfensters: Besitz am Dokument nachführen und dem Hauptfenster sagen, wenn Dateien entstanden sind
pub fn nach_befehl(app: &AppHandle, label: &str, cmd: &str, args: &Value, antwort: &Value) {
    let Some(art) = Art::aus_label(label) else { return };
    let sh = app.state::<Shell>();
    if cmd.ends_with("_open") || cmd == "disk_new" {
        let Some(id) = antwort["docId"].as_u64() else { return };
        buch(&sh).dokument_setzen(art, id);
        nachfuehren(app, art);
    } else if matches!(cmd, "pixel_close" | "disk_close") {
        if let Some(id) = args["docId"].as_u64() { buch(&sh).dokument_weg(id); nachfuehren(app, art); }
    }
    let neue_dateien = matches!(cmd, "media_new" | "disk_import" | "song_import_run")
        || (cmd == "export_run" && args["action"] != "copy")
        || (matches!(cmd, "pixel_apply" | "disk_apply") && args["op"]["kind"].as_str().is_some_and(|k| k.starts_with("save") || k.starts_with("zerlegen") || k == "png"));
    if neue_dateien { crate::events::emit(app, "fenster:baum", Value::Null); nachfuehren(app, art); }
}

/// Fensterfehler als Meldung der Oberfläche
fn fehler(e: tauri::Error) -> Fehler { Fehler::mit("fenster-fehler", json!({ "detail": e.to_string() })) }

/// Nach vorn holen (Linux: Fensterverwalter lehnen den Wunsch oft ab, darum kurz „immer oben“; unter Wayland bleibt es bei der Hervorhebung)
pub fn vorholen(w: &WebviewWindow) {
    let _ = w.unminimize(); let _ = w.show();
    if cfg!(target_os = "linux") { let _ = w.set_always_on_top(true); let _ = w.set_focus(); let _ = w.set_always_on_top(false); } else { let _ = w.set_focus(); }
}
pub fn zeigen(app: &AppHandle, label: &str) { if let Some(w) = app.get_webview_window(label) { vorholen(&w); } }

/// Windows und Linux: Zusatzfenster tragen keine Menüleiste (nach dem Bauen und nach jedem Neuaufbau des Menüs, das sie sonst wieder anhängt)
pub fn menue_entfernen(app: &AppHandle) {
    #[cfg(not(target_os = "macos"))]
    for art in Art::ALLE { if let Some(w) = app.get_webview_window(&art.label()) { let _ = w.remove_menu(); } }
    #[cfg(target_os = "macos")]
    let _ = app;
}

/// Titel der offenen Zusatzfenster nach einem Sprachwechsel
pub fn titel_neu(app: &AppHandle) { for art in Art::ALLE { if let Some(w) = app.get_webview_window(&art.label()) { let _ = w.set_title(&titel(art)); nachfuehren(app, art); } } }

/// Bildschirme in der Einheit, in der gerechnet wird (macOS logisch, sonst physisch); der Hauptbildschirm zuerst.
/// Gerechnet wird mit dem nutzbaren Bereich des Monitors (`work_area`: ohne Systemleiste, Dock und Menüleiste), nicht mit dem ganzen Monitor (dev#145);
/// ohne Angabe des Systems (Wayland ohne Bereich) ist es der ganze Monitor.
fn schirme(w: &WebviewWindow) -> Vec<fenster::Schirm> {
    let wandle = |m: &tauri::Monitor| { let a = m.work_area(); fenster::Schirm { x: a.position.x, y: a.position.y, w: a.size.width, h: a.size.height, skala: m.scale_factor() } };
    let mut s: Vec<fenster::Schirm> = w.available_monitors().unwrap_or_default().iter().map(wandle).collect();
    if let Some(h) = w.primary_monitor().ok().flatten().map(|m| wandle(&m)) { s.retain(|x| *x != h); s.insert(0, h); }
    if cfg!(target_os = "macos") { fenster::schirme_logisch(&s) } else { s }
}
fn lage_von(w: &WebviewWindow) -> Option<Zustand> {
    let (p, s) = (w.outer_position().ok()?, w.inner_size().ok()?);
    let skala = w.scale_factor().unwrap_or(0.0);
    let s = fenster::innengroesse(w.label(), skala, (s.width, s.height));
    Some(Zustand { x: p.x, y: p.y, w: s.0, h: s.1, maximiert: w.is_maximized().unwrap_or(false), skala })
}
fn in_rechnung(z: Zustand, haupt_skala: f64) -> Zustand { if cfg!(target_os = "macos") { fenster::zustand_logisch(&z, haupt_skala) } else { z } }

/// Mauszeiger auf dem Bildschirm (nach dem Herausziehen); unter Wayland gibt es ihn nicht
fn zeiger(app: &AppHandle) -> Option<(i32, i32)> {
    let p = app.cursor_position().ok()?;
    // macOS: tao liefert Pixel nach der Skalierung des Hauptbildschirms, gerechnet wird in Punkten
    let k = if cfg!(target_os = "macos") { app.primary_monitor().ok().flatten().map_or(1.0, |m| m.scale_factor()) } else { 1.0 };
    Some(((p.x / k).round() as i32, (p.y / k).round() as i32))
}

/// Größe und Lage anwenden (das Fenster ist noch verborgen)
fn platzieren(app: &AppHandle, w: &WebviewWindow, art: Art, am_zeiger: bool) {
    let s = schirme(w);
    let haupt_skala = app.primary_monitor().ok().flatten().map_or(1.0, |m| m.scale_factor());
    let haupt = app.get_webview_window(HAUPT).and_then(|h| lage_von(&h)).map(|z| in_rechnung(z, haupt_skala));
    let alt = gemerkt(art).lage.map(|z| in_rechnung(z, haupt_skala));
    let z = if am_zeiger { zeiger(app) } else { None };
    let p = fenster::plan_zusatz(alt, haupt, z, &s, art.standard(), art.mindest());
    if let Ok(mut e) = ERSATZ.lock() { e.retain(|x| x.0 != art); if p.ausweich { if let Some(pos) = p.pos { e.push((art, pos)); } } }
    #[cfg(target_os = "macos")]
    {
        if let Some((x, y)) = p.pos { let _ = w.set_position(tauri::LogicalPosition::new(x, y)); } else { let _ = w.center(); }
        let _ = w.set_size(tauri::LogicalSize::new(p.groesse.0, p.groesse.1));
    }
    #[cfg(not(target_os = "macos"))]
    {
        if let Some((x, y)) = p.pos { let _ = w.set_position(tauri::PhysicalPosition::new(x, y)); } else { let _ = w.center(); }
        let _ = w.set_size(tauri::PhysicalSize::new(p.groesse.0, p.groesse.1));
    }
    if p.maximiert { let _ = w.maximize(); }
}

fn bauen(app: &AppHandle, art: Art, am_zeiger: bool) -> Result<(), Fehler> {
    let (mw, mh) = art.mindest();
    let (sw, sh) = art.standard();
    #[allow(unused_mut)]
    let mut b = tauri::WebviewWindowBuilder::new(app, art.label(), tauri::WebviewUrl::App("fenster.html".into()))
        .title(titel(art)).inner_size(sw as f64, sh as f64).min_inner_size(mw as f64, mh as f64).visible(false).focused(!cfg!(feature = "testbridge"));   // Prüfbrücke: nimmt niemandem die Tastatur weg
    #[cfg(target_os = "macos")]
    { b = b.title_bar_style(tauri::TitleBarStyle::Overlay).hidden_title(true).traffic_light_position(tauri::LogicalPosition::new(16.0, 21.0)); }
    // dieselben Webview-Daten wie das Hauptfenster (gemerktes Farbschema und Zoom)
    if let Some(dir) = std::env::var_os("VC_CONFIG_DIR").filter(|d| !d.is_empty()) {
        #[cfg(target_os = "macos")]
        if crate::macos_ab_14() { b = b.data_store_identifier(crate::speicher_kennung(&dir.to_string_lossy())); }
        #[cfg(not(target_os = "macos"))]
        { b = b.data_directory(std::path::PathBuf::from(&dir).join("webview")); }
        let _ = &dir;
    }
    let w = b.build().map_err(fehler)?;
    #[cfg(not(target_os = "macos"))]
    let _ = w.remove_menu();
    platzieren(app, &w, art, am_zeiger);
    // Prüfbrücke: nie sichtbar (stört niemanden); für Messungen weit außerhalb des Bildschirms, damit die Webview ihre Skripte ausführt
    #[cfg(feature = "testbridge")]
    { let _ = w.set_ignore_cursor_events(true); let _ = w.set_position(tauri::PhysicalPosition::new(-30000, -30000)); }
    w.show().map_err(fehler)?;
    Ok(())
}

/// Die Fensteraufrufe der Reihe (`am_zeiger`: herausgezogen)
struct Fenster<'a> { app: &'a AppHandle, am_zeiger: bool }
impl Welt for Fenster<'_> {
    fn vorhanden(&self, art: Art) -> bool { self.app.get_webview_window(&art.label()).is_some() }
    fn vorholen(&self, art: Art) { zeigen(self.app, &art.label()); }
    fn bauen(&self, art: Art) -> Result<(), Fehler> { if mit_fenstern() { bauen(self.app, art, self.am_zeiger) } else { Ok(()) } }
    fn zerstoeren(&self, art: Art) { if let Some(w) = self.app.get_webview_window(&art.label()) { speichern(&w, art); let _ = w.destroy(); } }
}

/// Fenster der Art öffnen (gibt es schon eines, kommt es nach vorn)
pub fn oeffnen(app: &AppHandle, art: Art, stand: Option<Value>, am_zeiger: bool) -> Result<Value, Fehler> {
    let app = app.clone();
    REIHE.ausfuehren(move || {
        let sh = app.state::<Shell>();
        let neu = fensterreihe::oeffnen(&Fenster { app: &app, am_zeiger }, &sh.fenster, art, stand)?;
        merken_aendern(art, |m| m.offen = true);
        nachfuehren(&app, art);
        Ok(json!({ "neu": neu }))
    })
}

/// Das Zusatzfenster hat die Ansicht übernommen: erst jetzt gibt das Hauptfenster sie ab. In der Reihe, damit kein „offen“ nach dem „zu“ kommt
pub fn bereit(app: &AppHandle, art: Art) -> Result<Value, Fehler> {
    let app = app.clone();
    REIHE.ausfuehren(move || {
        let sh = app.state::<Shell>();
        let (mut stand, kontext, design, doc) = { let mut b = buch(&sh); let Some(s) = b.bereit(art) else { return Err(Fehler::neu("op-ungueltig")) }; (s, b.kontext.clone(), b.design.clone(), b.dokument(art)) };
        if art == Art::Code {
            // Reiter, die schon unterwegs sind, und Dateien, die das Fenster öffnen soll; beides in einem Zug mit dem Merker „bereit“ gelesen
            let mut b = buch(&sh);
            let pakete: Vec<Value> = b.texte.pakete_fuer(CODE).into_iter().map(|(rel, p)| json!({ "rel": rel, "paket": p })).collect();
            let auftraege = std::mem::take(&mut b.code_auftraege);
            if !stand.is_object() { stand = json!({}); }
            stand["pakete"] = json!(pakete); stand["oeffnen"] = json!(auftraege); stand["marken"] = json!(b.texte.marken_von(CODE)); stand["zeile"] = json!(b.texte.zeile());
        }
        crate::events::emit(&app, "fenster:zustand", json!({ "art": art.kennung(), "offen": true, "doc": doc }));
        // Syntaxfarben (dev#115) kommen immer frisch aus der Einstellungsdatei, auch wenn das Hauptfenster noch keine Darstellung gemeldet hat
        let mut design = if design.is_object() { design } else { json!({}) }; design["farben"] = json!(vc_ide::settings::get().syntax_colors);
        Ok(json!({ "stand": stand, "kontext": kontext, "design": design, "doc": doc }))
    })
}

/// Fenster weg (Schließknopf, „Ins Hauptfenster“, „Alle zurückholen“). `zeigen`: das Hauptfenster zeigt die Ansicht und kommt nach vorn.
/// `behalten`: nicht du schließt das Fenster (Projektwechsel, Tour), bei der Rückkehr ins Projekt kommt es wieder
pub fn schliessen(app: &AppHandle, art: Art, stand: Option<Value>, zeigen_: bool, behalten: bool) {
    let app = app.clone();
    REIHE.ausfuehren(move || schliessen_jetzt(&app, art, stand, zeigen_, behalten));
}
pub fn zurueck(app: &AppHandle, art: Art, stand: Option<Value>, zeigen_: bool) { schliessen(app, art, stand, zeigen_, false) }

fn schliessen_jetzt(app: &AppHandle, art: Art, stand: Option<Value>, zeigen_: bool, behalten: bool) {
    let sh = app.state::<Shell>();
    let Some((letzter, doc)) = fensterreihe::schliessen(&Fenster { app, am_zeiger: false }, &sh.fenster, art, stand) else { return };
    let w = (!behalten).then(|| projekt(app)).flatten();
    merken_aendern(art, |m| { m.offen = false; if let Some(w) = w { m.je_projekt.remove(&*w.to_string_lossy()); m.dateien.remove(&*w.to_string_lossy()); } });
    if art == Art::Code { code_weg(app); }
    menue_anwenden(app);
    crate::events::emit(app, "fenster:zustand", json!({ "art": art.kennung(), "offen": false, "stand": letzter, "doc": doc, "zeigen": zeigen_ }));
    if zeigen_ { zeigen(app, HAUPT); }
}

/// Projektwechsel (das neue Projekt steht schon im Kern): eine unveränderte Datei schließen. Gehört zum neuen Projekt ein Fenster dieser Art,
/// bleibt es stehen und bekommt dessen Datei; sonst schließt es. `false`: es hat ungespeicherte Änderungen und bleibt, wie es ist
pub fn ausraeumen(app: &AppHandle, art: Art) -> bool {
    let app = app.clone();
    REIHE.ausfuehren(move || {
        let sh = app.state::<Shell>();
        let id = buch(&sh).dokument(art);   // eigene Zeile: die Sperre darf nicht bis in den Block reichen (Verklemmung)
        if let Some(id) = id {
            if sh.docs.lock().unwrap_or_else(PoisonError::into_inner).get(id).is_ok_and(|d| d.ungesichert()) { buch(&sh).geblieben.insert(art); return false; }
            dokument_verwerfen(&app, id);
        }
        buch(&sh).geblieben.remove(&art);
        let bleibt = projekt(&app).is_some_and(|w| gemerkt(art).je_projekt.contains_key(&*w.to_string_lossy()));
        if !bleibt { schliessen_jetzt(&app, art, None, false, true); }
        true
    })
}

pub fn liste(sh: &Shell) -> Value { let b = buch(sh); json!(b.offene().into_iter().map(|a| json!({ "art": a.kennung(), "bereit": b.ist_bereit(a) })).collect::<Vec<_>>()) }

/// Beim Start: die Fenster, die beim letzten Ende offen waren. Editoren kommen erst mit ihrem Projekt wieder ([`gemerkte_editoren`])
pub fn start(app: &AppHandle) -> Result<Value, Fehler> {
    let mut geoeffnet = vec![];
    for art in Art::ALLE { if !art.ist_editor() && !art.ist_ansicht() && art != Art::Code && art != Art::Debugger && gemerkt(art).offen { oeffnen(app, art, None, false)?; geoeffnet.push(art.kennung()); } }
    Ok(json!(geoeffnet))
}
/// Editorfenster je Projekt, mit Datei
pub fn gemerkte_editoren() -> Value {
    let editoren = Art::ALLE.into_iter().filter(|a| a.ist_editor() || a.ist_ansicht()).flat_map(|a| gemerkt(a).je_projekt.into_iter().map(move |(projekt, datei)| json!({ "art": a.kennung(), "datei": datei, "projekt": projekt })));
    // Code-Fenster: je Projekt die Dateien, die in ihm lagen
    let code = gemerkt(Art::Code).dateien.into_iter().map(|(projekt, dateien)| json!({ "art": Art::Code.kennung(), "dateien": dateien, "projekt": projekt }));
    json!(editoren.chain(code).collect::<Vec<_>>())
}

/// Dateien des Code-Fensters für die Sitzung merken (leer: nichts ändern, damit ein Aufräumen beim Projektwechsel die Liste nicht löscht)
pub fn code_dateien_merken(app: &AppHandle, rels: &[String]) {
    if rels.is_empty() { return; }
    if let Some(w) = projekt(app) { merken_aendern(Art::Code, |m| { m.dateien.insert(w.to_string_lossy().into_owned(), rels.to_vec()); }); }
}
pub fn code_weg(app: &AppHandle) { crate::codefenster::code_weg(app); }
pub fn code_schliessen(app: &AppHandle) { crate::codefenster::code_schliessen(app); }

/// Auftrag an ein Zusatzfenster (Datei öffnen, speichern); es kommt dafür nach vorn
pub fn auftrag(app: &AppHandle, art: Art, auftrag: Value) {
    let sh = app.state::<Shell>();
    let bereit = { let mut b = buch(&sh); if !b.ist_bereit(art) { b.auftrag_merken(art, auftrag.clone()); } b.ist_bereit(art) };
    // die Antwort auf eine Frage des Fensters holt es nicht nach vorn
    let antwort = !auftrag["antwort"].is_null();
    if bereit { crate::events::emit(app, "fenster:auftrag", json!({ "art": art.kennung(), "auftrag": auftrag })); }
    if !antwort { zeigen(app, &art.label()); }
}

/// Ungespeicherte Dokumente, die nicht dem Hauptfenster gehören (`eigene`: was dessen Editoren halten). Auch ein verwaistes Dokument zählt:
/// lieber einmal mehr fragen als eine Änderung verlieren
pub fn dokumente(app: &AppHandle, eigene: &[u64]) -> Value {
    let sh = app.state::<Shell>();
    let offene: Vec<(u64, String)> = {
        let mut docs = sh.docs.lock().unwrap_or_else(PoisonError::into_inner);
        let ids: Vec<u64> = docs.list().iter().filter(|d| d["dirty"] == true).filter_map(|d| d["docId"].as_u64()).filter(|id| !eigene.contains(id)).collect();
        ids.into_iter().filter_map(|id| {
            let d = docs.get(id).ok()?;
            let name = d.dateien().into_iter().next().and_then(|(p, _)| p.file_name().map(|n| n.to_string_lossy().into_owned())).or_else(|| d.view()["title"].as_str().map(String::from)).unwrap_or_default();
            Some((id, name))
        }).collect()
    };
    let b = buch(&sh);
    json!(offene.into_iter().map(|(id, name)| json!({ "docId": id, "name": name, "art": b.besitzer(id).map(Art::kennung) })).collect::<Vec<_>>())
}

/// „Alle speichern“ aus dem Hauptfenster für ein Dokument eines Zusatzfensters. Bleibt es ungespeichert (Diskette ohne Pfad), ist das ein Fehler
pub fn dokument_speichern(app: &AppHandle, id: u64) -> Result<(), Fehler> {
    let sh = app.state::<Shell>();
    let art = buch(&sh).besitzer(id);
    let offen = { let mut docs = sh.docs.lock().unwrap_or_else(PoisonError::into_inner); docs.speichern(id)?; docs.get(id)?.ungesichert() };
    if offen { return Err(Fehler::neu("fenster-nicht-gespeichert")); }
    crate::events::emit(app, "fenster:dokument", json!({ "art": art.map(Art::kennung), "docId": id, "weg": false }));
    Ok(())
}

/// Datei aus dem Projektbaum, auf den Gelöst-Kasten des Disk-Editors gezogen: sie kommt auf die Diskette, die im Disk-Fenster offen ist. Ein
/// Diskettenabbild wird dort geöffnet (wie beim Ziehen auf den Disk-Editor). `disk: null`: dort ist keine Diskette offen
pub fn disk_ablegen(app: &AppHandle, rel: &str) -> Result<Value, Fehler> {
    let sh = app.state::<Shell>();
    let root = projekt(app).ok_or_else(|| Fehler::neu("kein-projekt"))?;
    let pfad = crate::dateien::absolut(&root, rel)?;
    if !pfad.is_file() || !buch(&sh).ist_offen(Art::Disk) { return Err(Fehler::neu("op-ungueltig")); }
    if pfad.extension().is_some_and(|e| ["d64", "d71", "d81", "atr"].iter().any(|x| e.eq_ignore_ascii_case(x))) {
        auftrag(app, Art::Disk, json!({ "rel": rel }));
        return Ok(json!({ "geoeffnet": true }));
    }
    let id = buch(&sh).dokument(Art::Disk);
    let ansicht = id.and_then(|id| {
        let mut docs = sh.docs.lock().unwrap_or_else(PoisonError::into_inner);
        docs.get(id).is_ok().then(|| docs.apply(id, &json!({ "kind": "add_files", "paths": [pfad.to_string_lossy()] })))
    }).transpose()?;
    let Some(v) = ansicht else { return Ok(json!({ "geoeffnet": false, "disk": null })) };
    crate::events::emit(app, "fenster:dokument", json!({ "art": Art::Disk.kennung(), "docId": id, "weg": false }));
    let name = v["path"].as_str().and_then(|p| std::path::Path::new(p).file_name()).map_or_else(|| v["title"].as_str().unwrap_or("").to_string(), |n| n.to_string_lossy().into_owned());
    Ok(json!({ "geoeffnet": false, "disk": name, "note": v["note"] }))
}

/// Dokument eines Zusatzfensters ohne Speichern schließen (du hast „Verwerfen“ gewählt, oder es ist unverändert und das Projekt wechselt)
pub fn dokument_verwerfen(app: &AppHandle, id: u64) {
    let sh = app.state::<Shell>();
    let art = { let mut b = buch(&sh); let art = b.besitzer(id); b.dokument_weg(id); art };
    sh.docs.lock().unwrap_or_else(PoisonError::into_inner).close(id);
    crate::events::emit(app, "fenster:dokument", json!({ "art": art.map(Art::kennung), "docId": id, "weg": true }));
}

/// Größe und Lage sichern
pub fn speichern(w: &WebviewWindow, art: Art) {
    if !mit_fenstern() || cfg!(feature = "testbridge") || w.is_minimized().unwrap_or(false) || w.is_fullscreen().unwrap_or(false) { return; }
    let Some(neu) = lage_von(w) else { return };
    let ersatz = ERSATZ.lock().ok().and_then(|e| e.iter().find(|x| x.0 == art).map(|x| x.1));
    let skala = neu.skala;
    merken_aendern(art, |m| {
        // die Ersatzlage steht in der Rechen-Einheit (macOS logisch), die Datei in physischen Werten
        let ersatz = ersatz.map(|(x, y)| if cfg!(target_os = "macos") && skala > 0.0 { ((x as f64 * skala).round() as i32, (y as f64 * skala).round() as i32) } else { (x, y) });
        m.lage = Some(fenster::zu_merken(m.lage, neu, ersatz));
    });
}
pub fn alle_speichern(app: &AppHandle) { for art in Art::ALLE { if let Some(w) = app.get_webview_window(&art.label()) { speichern(&w, art); } } }

/// Menüeinträge nach dem Zustand des Hauptfensters und dem fokussierten Fenster ein- und ausgrauen.
/// Läuft immer auf dem Haupt-Thread: `set_enabled` wartet sonst auf ihn, während die Sperre auf die Einträge gehalten wird, und ein
/// gleichzeitiges Fensterereignis (Fokus) auf dem Haupt-Thread wartet auf genau diese Sperre – das Programm stünde still.
pub fn menue_anwenden(app: &AppHandle) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || menue_setzen(&a));
}

fn menue_setzen(app: &AppHandle) {
    let sh = app.state::<Shell>();
    let fokus = buch(&sh).fokus().to_string();
    let k = *sh.kontext.lock().unwrap_or_else(PoisonError::into_inner);
    let aus = sh.editoren_aus.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let zeilen = vc_commands::dynamisch::zeilen(vc_i18n::language().code());
    for (id, it) in sh.eintraege.lock().unwrap_or_else(PoisonError::into_inner).iter() {
        if let Some(z) = zeilen.iter().find(|z| z.id == *id) {
            let ab = vc_commands::editor_von_id(&z.id).is_some_and(|e| aus.iter().any(|x| x == e));
            let haupt = k.erlaubt_id(&z.id, z.braucht) && !ab;
            let _ = it.set_enabled(crate::fensterbuch::menue_frei(&z.id, z.braucht == vc_commands::Braucht::Editor, &fokus, haupt));
        }
    }
}

/// Befehl aus Menüleiste oder Tastatur an das richtige Fenster schicken (`von`: das Fenster, in dem er ausgelöst wurde)
pub fn befehl(app: &AppHandle, id: &str, von: &str) {
    // Debug-Schritte: das Debugger-Fenster besitzt die Ansicht (E3c), du bleibst im Fenster, in dem du arbeitest (N7)
    let sh = app.state::<Shell>();
    let debugger_bereit = buch(&sh).ist_bereit(Art::Debugger);
    if let Some(an) = crate::fensterbuch::debug_ziel(id, debugger_bereit) { crate::events::emit(app, "menu:cmd", json!({ "id": id, "an": an })); return; }
    let editor = vc_commands::dynamisch::zeilen(vc_i18n::language().code()).iter().any(|z| z.id == id && z.braucht == vc_commands::Braucht::Editor);
    let Some(z) = crate::fensterbuch::befehlsziel(id, editor, von) else { return };
    // „Debuggen“ aus einem Zusatzfenster: besitzt das Debugger-Fenster die Ansicht, bleibt das Hauptfenster hinten (N7)
    if z.nach_vorn && !(debugger_bereit && id.starts_with("debuggen")) { zeigen(app, HAUPT); }
    crate::events::emit(app, "menu:cmd", json!({ "id": id, "an": z.an }));
}
/// Ereignis der Menüleiste: es gilt für das zuletzt fokussierte Fenster
pub fn menue_ereignis(app: &AppHandle, id: &str) {
    let fokus = buch(&app.state::<Shell>()).fokus().to_string();
    befehl(app, id, &fokus);
}

/// Fensterereignisse: Fokus, Lage, Schließknopf; schließt das Hauptfenster, gehen die Zusatzfenster mit (sie bleiben als „offen“ gemerkt)
pub fn ereignis(win: &tauri::Window, ev: &tauri::WindowEvent) {
    let app = win.app_handle();
    let label = win.label().to_string();
    match ev {
        tauri::WindowEvent::Focused(true) => { { let sh = app.state::<Shell>(); let mut b = buch(&sh); b.fokussiert(&label); b.texte.aktiv(&label); } menue_anwenden(app); }
        tauri::WindowEvent::Destroyed if label == HAUPT => {
            alle_speichern(app);
            for art in Art::ALLE { if let Some(w) = app.get_webview_window(&art.label()) { let _ = w.destroy(); } }
        }
        _ => {}
    }
    let Some(art) = Art::aus_label(&label) else { return };
    match ev {
        // Der Fensterknopf „Schließen“ holt ohne Rückfrage zurück; die Hilfe erscheint dabei nicht von selbst im Hauptfenster. Der Hauptfaden wartet
        // dabei nicht auf die Reihe. Kennt das Buch das Fenster nicht, schließt es einfach (nie ein Fenster, das sich nicht schließen lässt)
        tauri::WindowEvent::CloseRequested { api, .. } => {
            if !buch(&app.state::<Shell>()).ist_offen(art) { return; }
            api.prevent_close();
            let app = app.clone();
            // Code-Fenster: die Reiter gehen erst mit ihrem Verlauf ins Hauptfenster (das dauert und braucht die Seite), dann schließt es
            if art == Art::Code { std::thread::spawn(move || code_schliessen(&app)); } else { REIHE.einreihen(move || schliessen_jetzt(&app, art, None, false, false)); }
        }
        tauri::WindowEvent::Resized(_) | tauri::WindowEvent::Moved(_) => entprellt_speichern(app.clone(), art),
        _ => {}
    }
}

/// 400 ms nach dem letzten Verschieben oder Verstellen speichern
fn entprellt_speichern(app: AppHandle, art: Art) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static GEN: AtomicU64 = AtomicU64::new(0);
    let g = GEN.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(400));
        if GEN.load(Ordering::SeqCst) == g { if let Some(w) = app.get_webview_window(&art.label()) { if buch(&app.state::<Shell>()).ist_bereit(art) { speichern(&w, art); } } }
    });
}
