// SPDX-License-Identifier: GPL-3.0-or-later
//! Code-Fenster (dev#116, E3a): Befehle zum Besitz der Text-Reiter, zur Übergabe zwischen Hauptfenster und Code-Fenster, zu Marken und Ausführungszeile,
//! zur Frage „bitte antworte“ (Alle speichern) und zur Absturzsicherung. Die Buchführung steht in `textbesitz.rs`, die der Zwischenkopie in
//! `zwischenspiegel.rs`; hier werden sie mit den Fenstern verbunden. Sperren auf das Buch werden nie über einen Fensteraufruf gehalten.
use crate::cmds::Shell;
use crate::docstore::Fehler;
use crate::fensterbuch::Art;
use crate::textbesitz::{self, CODE, HAUPT};

/// Kennung des Debugger-Fensters (kein Gefäß für Text, aber Absender von Sprüngen)
const DEBUGGER: &str = "fenster-debugger";
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tauri::{AppHandle, Manager};

/// Wartende Fragen an ein Gefäß: Nummer → Antwortkanal
static FRAGEN: Mutex<Option<HashMap<u64, Sender<Value>>>> = Mutex::new(None);
static NUMMER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
/// Wie lange eine Frage auf die Antwort wartet
const WARTEZEIT: Duration = Duration::from_secs(5);
/// Wie lange das Code-Fenster beim Schließen Zeit hat, seine Reiter abzugeben
const SCHLIESSZEIT: Duration = Duration::from_secs(6);

fn buch(sh: &Shell) -> MutexGuard<'_, crate::fensterbuch::Buch> { sh.fenster.lock().unwrap_or_else(PoisonError::into_inner) }
fn arg_str<'a>(a: &'a Value, k: &str) -> Result<&'a str, Fehler> { a[k].as_str().ok_or_else(|| Fehler::mit("arg-fehlt", json!({ "name": k }))) }
fn gefaess<'a>(a: &'a Value, k: &str) -> Result<&'a str, Fehler> { let g = arg_str(a, k)?; if textbesitz::ist_gefaess(g) { Ok(g) } else { Err(Fehler::mit("arg-fehlt", json!({ "name": k }))) } }
fn projekt_text(app: &AppHandle) -> Option<String> { app.state::<Shell>().projekt.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map(|p| p.to_string_lossy().into_owned()) }
fn code_offen(sh: &Shell) -> bool { buch(sh).ist_offen(Art::Code) }
fn code_bereit(sh: &Shell) -> bool { buch(sh).ist_bereit(Art::Code) }
fn jetzt() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) }

/// Ungespeicherter Text der Gefäße, in die Suche und ToDo-Prüfung gehören (ergänzt, was die Oberfläche nicht selbst mitschickt)
pub fn mit_spiegel(sh: &Shell, mut ov: HashMap<String, String>) -> HashMap<String, String> {
    for (r, t) in buch(sh).texte.spiegel_texte_ausser("") { ov.entry(r).or_insert(t); }
    ov
}

/// Eine Frage an das Gefäß stellen und auf die Antwort warten (`was`: „speichern“, „offen“ …)
pub fn befragen(app: &AppHandle, an: &str, was: &str, daten: Value) -> Result<Value, Fehler> {
    let nr = NUMMER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let (tx, rx) = channel();
    FRAGEN.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_with(HashMap::new).insert(nr, tx);
    crate::events::emit(app, "text:abfrage", json!({ "an": an, "id": nr, "was": was, "daten": daten }));
    let r = rx.recv_timeout(WARTEZEIT);
    if let Some(m) = FRAGEN.lock().unwrap_or_else(PoisonError::into_inner).as_mut() { m.remove(&nr); }
    r.map_err(|_| Fehler::mit("fenster-antwortet-nicht", json!({ "fenster": an })))
}
fn antwort(a: &Value) { let nr = a["id"].as_u64().unwrap_or(0); if let Some(tx) = FRAGEN.lock().unwrap_or_else(PoisonError::into_inner).as_ref().and_then(|m| m.get(&nr)) { let _ = tx.send(a["daten"].clone()); } }

/// Das Code-Fenster ist weg: seine Dateien haben keinen Besitzer mehr, Übergaben an es scheitern und gehen an die Quelle zurück
pub fn code_weg(app: &AppHandle) {
    let sh = app.state::<Shell>();
    let gescheitert = buch(&sh).texte.gefaess_weg(CODE);
    buch(&sh).code_auftraege.clear();
    for (rel, u) in gescheitert { crate::events::emit(app, "text:ergebnis", json!({ "an": u.von, "rel": rel, "ok": false })); }
    crate::events::emit(app, "text:besitz", Value::Null);
}

/// Der Schließknopf des Code-Fensters: es gibt seine Reiter erst ins Hauptfenster (mit Verlauf), dann schließt es sich selbst. Antwortet es nicht,
/// schließt der Kern nach einer Frist und reicht den Stand der Zwischenkopie an das Hauptfenster
pub fn code_schliessen(app: &AppHandle) {
    let sh = app.state::<Shell>();
    if !code_offen(&sh) { return; }
    if !code_bereit(&sh) { crate::zusatz::zurueck(app, Art::Code, None, false); return; }
    crate::events::emit(app, "text:abgeben", json!({ "an": CODE }));
    let start = std::time::Instant::now();
    while start.elapsed() < SCHLIESSZEIT { if !code_offen(&sh) { return; } std::thread::sleep(Duration::from_millis(100)); }
    if !code_offen(&sh) { return; }
    let rest = buch(&sh).texte.spiegel_von(CODE);
    crate::events::emit(app, "text:notfall", json!({ "an": HAUPT, "eintraege": rest }));
    crate::zusatz::zurueck(app, Art::Code, None, false);
}

/// Die Befehle `text_*`
pub fn befehl(app: &AppHandle, cmd: &str, a: &Value) -> Result<Value, Fehler> {
    let sh = app.state::<Shell>();
    match cmd {
        // das Gefäß meldet seine Dateien (ohne unbenannte und Systemreiter); Antwort: Dateien, die schon dem anderen gehören
        "text_melden" => {
            let von = gefaess(a, "von")?;
            let rels: Vec<String> = a["rels"].as_array().map(|v| v.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            let doppelt = buch(&sh).texte.melden(von, &rels);
            crate::events::emit(app, "text:besitz", Value::Null);
            if von == CODE { crate::zusatz::code_dateien_merken(app, &rels); }
            Ok(json!({ "doppelt": doppelt }))
        }
        "text_dateien" => { let b = buch(&sh); Ok(json!({ "main": b.texte.dateien_von(HAUPT), "code": b.texte.dateien_von(CODE), "offen": b.ist_offen(Art::Code) })) }
        "text_aktiv" => { buch(&sh).texte.aktiv(gefaess(a, "von")?); Ok(Value::Null) }
        // Datei öffnen: gehört sie dem anderen Gefäß (oder soll sie dorthin, N1), geht der Auftrag dorthin
        "text_oeffnen" => {
            // `von`: ein Gefäß oder das Debugger-Fenster („Im Code zeigen“): dann gehört die Datei nie „hierher“
            let von = arg_str(a, "von")?; if !textbesitz::ist_gefaess(von) && von != DEBUGGER && !Art::aus_label(von).is_some_and(|a| a.ist_ansicht()) { return Err(Fehler::mit("arg-fehlt", json!({ "name": "von" }))); }
            let rel = arg_str(a, "rel")?;
            let offen = code_offen(&sh);
            let erzwungen = a["nach"].as_str().filter(|g| textbesitz::ist_gefaess(g));
            let mut z = buch(&sh).texte.ziel(rel, offen);
            if let (Some(g), false) = (erzwungen, z.bekannt) { z.gefaess = g.to_string(); }
            if z.gefaess == von { return Ok(json!({ "an": von, "hier": true, "bekannt": z.bekannt })); }
            let auftrag = json!({ "an": z.gefaess, "rel": rel, "line": a["line"], "col": a["col"], "markieren": a["markieren"], "von": von });
            if z.gefaess == CODE {
                if !offen { buch(&sh).code_auftraege.push(auftrag); crate::zusatz::oeffnen(app, Art::Code, None, false)?; return Ok(json!({ "an": z.gefaess, "hier": false, "bekannt": true })); }
                if !code_bereit(&sh) { buch(&sh).code_auftraege.push(auftrag); } else { crate::events::emit(app, "text:oeffnen", auftrag); }
                if erzwungen.is_none() { crate::zusatz::zeigen(app, &Art::Code.label()); }
            } else { crate::events::emit(app, "text:oeffnen", auftrag); crate::zusatz::zeigen(app, crate::fensterbuch::HAUPT); }
            Ok(json!({ "an": z.gefaess, "hier": false, "bekannt": z.bekannt }))
        }
        // Reiter wechselt das Gefäß: das Paket (Text, Verlauf, Marken …) reist über den Kern
        "text_uebergabe" => {
            let (von, nach, rel) = (gefaess(a, "von")?, gefaess(a, "nach")?, arg_str(a, "rel")?);
            let neu_oeffnen = nach == CODE && !code_offen(&sh);
            buch(&sh).texte.beginnen(rel, von, nach, a["paket"].clone()).map_err(Fehler::neu)?;
            if neu_oeffnen {
                if let Err(e) = crate::zusatz::oeffnen(app, Art::Code, None, a["zeiger"].as_bool() == Some(true)) { buch(&sh).texte.beenden(rel, false); return Err(e); }
            } else if nach == CODE && code_bereit(&sh) {
                crate::events::emit(app, "text:paket", json!({ "an": nach, "rel": rel, "paket": a["paket"], "von": von }));
                crate::zusatz::zeigen(app, &Art::Code.label());
            } else if nach == HAUPT { crate::events::emit(app, "text:paket", json!({ "an": nach, "rel": rel, "paket": a["paket"], "von": von })); }
            Ok(Value::Null)
        }
        "text_uebernommen" => {
            let (rel, ok) = (arg_str(a, "rel")?, a["ok"].as_bool() == Some(true));
            if let Some(u) = buch(&sh).texte.beenden(rel, ok) { crate::events::emit(app, "text:ergebnis", json!({ "an": u.von, "rel": rel, "ok": ok, "nach": u.nach })); }
            crate::events::emit(app, "text:besitz", Value::Null);
            Ok(Value::Null)
        }
        // Marken (Haltepunkte, Lesezeichen) und Ausführungszeile des Debuggers: der Besitzer meldet, die anderen Fenster übernehmen
        "text_marken" => {
            let (von, rel) = (gefaess(a, "von")?, arg_str(a, "rel")?);
            // ein Reiter, der eben umgezogen ist, meldet im alten Fenster „keine Marken“: das gilt nicht (nur der Besitzer meldet)
            if !buch(&sh).texte.marken_erlaubt(rel, von) { return Ok(Value::Null); }
            buch(&sh).texte.marken_setzen(rel, a["breakpoints"].clone(), a["bookmarks"].clone());
            crate::events::emit(app, "text:marken", json!({ "von": von, "rel": rel, "breakpoints": a["breakpoints"], "bookmarks": a["bookmarks"] }));
            crate::debugfenster::marken_abgleichen(&sh);   // die Haltepunkte gehen aus dem Kern an die Sitzung, nicht mehr aus der Abfrage eines Fensters
            Ok(Value::Null)
        }
        // Haltepunkt aus dem Debugger setzen, löschen oder umschalten (`an`: null = umschalten): der Kern ändert die Marke und sagt es allen Fenstern, der Besitzer der Datei setzt sie im Editor.
        // `ok: false`: dem Kern ist die Datei unbekannt (in keinem Fenster offen, nie Marken gemeldet); dann bleibt nur ein Punkt der Sitzung
        "text_marke" => {
            let (rel, line) = (arg_str(a, "rel")?, a["line"].as_u64().ok_or_else(|| Fehler::mit("arg-fehlt", json!({ "name": "line" })))?);
            let Some(m) = buch(&sh).texte.haltepunkt_aendern(rel, line, a["an"].as_bool()) else { return Ok(json!({ "ok": false })) };
            crate::events::emit(app, "text:marken", json!({ "von": "kern", "rel": rel, "breakpoints": m["breakpoints"], "bookmarks": m["bookmarks"] }));
            crate::debugfenster::marken_abgleichen(&sh);
            Ok(json!({ "ok": true }))
        }
        "text_marken_alle" => Ok(json!(buch(&sh).texte.alle_marken())),
        "text_zeile" => {
            let von = gefaess(a, "von")?;
            let z = a["rel"].as_str().zip(a["line"].as_u64()).map(|(r, l)| (r.to_string(), l));
            buch(&sh).texte.zeile_setzen(z);
            crate::events::emit(app, "text:zeile", json!({ "von": von, "rel": a["rel"], "line": a["line"] }));
            Ok(Value::Null)
        }
        "text_zeile_lesen" => Ok(json!(buch(&sh).texte.zeile())),
        // Absturzsicherung: ungespeicherter Text des Gefäßes (alle 1,5 s); Datei im Konfigurationsordner
        "text_spiegel" => {
            let von = gefaess(a, "von")?;
            let ein: Vec<Value> = a["eintraege"].as_array().cloned().unwrap_or_default();
            let alle = { let mut b = buch(&sh); b.texte.spiegel_setzen(von, ein); b.texte.spiegel_alle() };
            if let (Some(d), Some(p)) = (crate::zwischenspiegel::datei(), projekt_text(app)) { crate::zwischenspiegel::schreiben(&d, &p, &alle, jetzt()); }
            Ok(Value::Null)
        }
        "text_spiegel_lesen" => {
            let (Some(d), Some(p)) = (crate::zwischenspiegel::datei(), projekt_text(app)) else { return Ok(Value::Null) };
            Ok(crate::zwischenspiegel::lesen(&d, &p).map_or(Value::Null, |(zeit, e)| json!({ "zeit": zeit, "eintraege": e })))
        }
        "text_spiegel_leeren" => {
            { let mut b = buch(&sh); b.texte.spiegel_setzen(HAUPT, vec![]); b.texte.spiegel_setzen(CODE, vec![]); }
            if let (Some(d), Some(p)) = (crate::zwischenspiegel::datei(), projekt_text(app)) { crate::zwischenspiegel::schreiben(&d, &p, &[], jetzt()); }
            Ok(Value::Null)
        }
        // Frage an ein Gefäß (Alle speichern, ungespeicherte Reiter) und Antwort darauf
        "text_befragen" => {
            let (an, was) = (gefaess(a, "an")?, arg_str(a, "was")?);
            if an == CODE && !code_bereit(&sh) { return Ok(Value::Null); }
            befragen(app, an, was, a["daten"].clone())
        }
        "text_antwort" => { antwort(a); Ok(Value::Null) }
        "text_umbenannt" => { buch(&sh).texte.umbenannt(arg_str(a, "alt")?, arg_str(a, "neu")?); crate::events::emit(app, "text:umbenannt", json!({ "alt": a["alt"], "neu": a["neu"] })); Ok(Value::Null) }
        _ => Err(Fehler::mit("befehl-unbekannt", json!({ "cmd": cmd }))),
    }
}
