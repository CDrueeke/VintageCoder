// SPDX-License-Identifier: GPL-3.0-or-later
//! Debugger-Fenster (dev#116, E3c): Was der Kern für die Debug-Ansicht in einem eigenen Fenster führt. Die Sitzung lebt im Kern und endet nie, weil ein Fenster
//! zugeht; nur ein Fenster fragt sie ab (der Besitzer der Ansicht). Damit Editor und Sitzung auch dann zusammenbleiben, wenn ein anderes Fenster abfragt, führt der
//! Kern zwei Dinge selbst: die Haltepunkte (die Marken aus E3a, sie gehen bei jeder Änderung an die Sitzung) und die Ausführungszeile (`text:zeile`, aus dem
//! Zustandsabbild jeder Abfrage). Dazu der Kurzzustand der Sitzung (`debug:stand`) für das Hauptfenster (Gelöst-Kasten, Statuszeile), wenn es nicht abfragt.
use crate::cmds::Shell;
use serde_json::{json, Value};
use std::sync::{MutexGuard, PoisonError};
use tauri::{AppHandle, Manager};

fn buch(sh: &Shell) -> MutexGuard<'_, crate::fensterbuch::Buch> { sh.fenster.lock().unwrap_or_else(PoisonError::into_inner) }

/// Kurzzustand aus dem Zustandsabbild der Sitzung: nur, was andere Fenster zeigen (läuft, Halt, Ort, BASIC-Zeile)
pub fn kurz(z: &Value) -> Value {
    if z["active"] != true || z["ended"] == true { return json!({ "active": false }); }
    let b = &z["basic"];
    let basic_nr = b["ebene"].as_str().filter(|e| *e != "maschine" && *e != "direkt").and_then(|_| b["pos"]["nr"].as_u64());
    json!({ "active": true, "starting": z["starting"] == true, "running": z["running"] == true, "pc": if z["haveRegs"] == true { z["regs"]["pc"].clone() } else { Value::Null }, "basicNr": basic_nr, "ort": z["ort"].clone() })
}
/// Ausführungszeile (Datei, Zeile ab 1) aus dem Kurzzustand: nur im Halt
fn zeile_aus(k: &Value) -> Option<(String, u64)> { if k["active"] != true || k["running"] == true { return None; } Some((k["ort"]["file"].as_str()?.to_string(), k["ort"]["line"].as_u64()?)) }

/// Das Zustandsabbild einer Abfrage (`debug_state`) dem Kern nachführen: Ausführungszeile an alle Fenster (`text:zeile`), Kurzzustand an alle (`debug:stand`), je nur bei Änderung
pub fn zustand_melden(app: &AppHandle, z: &Value) {
    let sh = app.state::<Shell>();
    let k = kurz(z); let zeile = zeile_aus(&k);
    let (stand_neu, zeile_neu) = {
        let mut b = buch(&sh);
        let s = b.debug_stand != k; if s { b.debug_stand = k.clone(); }
        let zl = b.texte.zeile() != zeile.as_ref(); if zl { b.texte.zeile_setzen(zeile.clone()); }
        (s, zl)
    };
    // Die Sitzung ist weg: ihre Schrittwerte gehen mit (sie gehören zur Sitzung)
    if k["active"] != true { schrittwerte_leeren(app, &sh); }
    // Haltepunkte, die während des Starts kamen (die Sitzung ignoriert sie dort), gehen nach, sobald sie läuft
    if k["active"] == true && k["starting"] != true { marken_nachziehen(&sh); }
    if stand_neu { crate::events::emit(app, "debug:stand", k); }
    if zeile_neu { crate::events::emit(app, "text:zeile", json!({ "von": "kern", "rel": zeile.as_ref().map(|z| z.0.clone()), "line": zeile.map(|z| z.1) })); }
}
/// Schrittwerte der Sitzung (Werte an den Zeilen, Zugriffe): lesen, oder mit `werte`/`zugriffe` ersetzen. Jedes Fenster, das die Sitzung bedient, schreibt hier hinein und liest
/// zurück; die anderen Fenster hören das Ereignis `debug:werte`. So verhält sich ein Schritt aus dem Haupt- und dem Debugger-Fenster gleich.
pub fn werte(app: &AppHandle, a: &Value) -> Value {
    let sh = app.state::<Shell>();
    if a["werte"].is_object() || a["zugriffe"].is_array() {
        let neu = json!({ "werte": if a["werte"].is_object() { a["werte"].clone() } else { json!({}) }, "zugriffe": if a["zugriffe"].is_array() { a["zugriffe"].clone() } else { json!([]) } });
        let geaendert = { let mut b = buch(&sh); let g = b.schrittwerte != neu; if g { b.schrittwerte = neu.clone(); } g };
        if geaendert { crate::events::emit(app, "debug:werte", neu.clone()); }
        return neu;
    }
    let b = buch(&sh).schrittwerte.clone();
    if b.is_null() { leer_werte() } else { b }
}
fn leer_werte() -> Value { json!({ "werte": {}, "zugriffe": [] }) }
fn schrittwerte_leeren(app: &AppHandle, sh: &Shell) {
    let war = { let mut b = buch(sh); let w = !b.schrittwerte.is_null(); b.schrittwerte = Value::Null; w };
    if war { crate::events::emit(app, "debug:werte", leer_werte()); }
}
/// Die Sitzung ist weg (beendet, Projektwechsel)
pub fn beendet(app: &AppHandle) { buch(&app.state::<Shell>()).bps_stand = Value::Null; zustand_melden(app, &json!({ "active": false })); }

/// Die Haltepunkte des Kerns an die laufende Sitzung geben (ohne Sitzung geschieht nichts); während des Starts erst, wenn sie läuft
pub fn marken_abgleichen(sh: &Shell) {
    let (bps, startet) = { let b = buch(sh); (b.texte.haltepunkte(), b.debug_stand["starting"] == true) };
    if startet { return; }
    if crate::dbgsitzung::befehl(sh, &json!({ "kind": "bps", "bps": bps })).is_ok() { buch(sh).bps_stand = bps; }
}
fn marken_nachziehen(sh: &Shell) {
    let bps = buch(sh).texte.haltepunkte();
    if buch(sh).bps_stand == bps { return; }
    if crate::dbgsitzung::befehl(sh, &json!({ "kind": "bps", "bps": bps })).is_ok() { buch(sh).bps_stand = bps; }
}
/// Haltepunkte für den Start einer Sitzung: was die Oberfläche mitschickt, sonst der Stand des Kerns
pub fn start_argumente(sh: &Shell, a: &Value) -> Value {
    let mut a = a.clone();
    if a["bps"].is_null() { a["bps"] = buch(sh).texte.haltepunkte(); }
    buch(sh).bps_stand = a["bps"].clone();
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn kurzzustand_zeigt_nur_was_andere_fenster_brauchen() {
        assert_eq!(kurz(&json!({ "active": false })), json!({ "active": false }));
        assert_eq!(kurz(&json!({ "active": true, "ended": true })), json!({ "active": false }), "beendet zählt als weg");
        let k = kurz(&json!({ "active": true, "starting": false, "running": false, "haveRegs": true, "regs": { "pc": 4096, "a": 1 }, "ort": { "file": "main.asm", "line": 42 }, "mem": { "bytes": [1, 2] } }));
        assert_eq!(k, json!({ "active": true, "starting": false, "running": false, "pc": 4096, "basicNr": null, "ort": { "file": "main.asm", "line": 42 } }));
        assert_eq!(zeile_aus(&k), Some(("main.asm".into(), 42)));
        let l = kurz(&json!({ "active": true, "running": true, "haveRegs": true, "regs": { "pc": 5 }, "ort": null }));
        assert_eq!(zeile_aus(&l), None, "im Lauf gibt es keine Ausführungszeile");
        assert_eq!(zeile_aus(&json!({ "active": false })), None);
    }
    #[test] fn basic_zeile_nur_auf_basic_ebene() {
        let mit = |e: &str| kurz(&json!({ "active": true, "basic": { "ebene": e, "pos": { "nr": 120 } } }))["basicNr"].clone();
        assert_eq!((mit("mitten"), mit("maschine"), mit("direkt")), (json!(120), Value::Null, Value::Null));
    }
}
