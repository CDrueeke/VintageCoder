// SPDX-License-Identifier: GPL-3.0-or-later
//! Absturzsicherung für ungespeicherten Text (dev#116, E3a, N8): Hauptfenster und Code-Fenster spiegeln ihre ungespeicherten Reiter alle 1,5 s in den
//! Kern; der Kern schreibt sie je Projekt in `spiegel.json` (Konfigurationsordner). Beim nächsten Start bietet das Hauptfenster an, sie wiederherzustellen.
//! Gespeichert wird nur, solange etwas ungespeichert ist; ohne ungespeicherten Text verschwindet der Eintrag des Projekts.
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub fn datei() -> Option<PathBuf> { Some(vc_core::userdirs::config_dir()?.join("spiegel.json")) }

fn lesen_alle(datei: &Path) -> serde_json::Map<String, Value> {
    std::fs::read_to_string(datei).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v["projekte"].as_object().cloned()).unwrap_or_default()
}

/// Einträge (`rel`, `text`, `lang`, `eol`, `scratch`, `title`, `von` …) des Projekts speichern; leer entfernt den Eintrag (und die Datei, wenn nichts bleibt)
pub fn schreiben(datei: &Path, projekt: &str, eintraege: &[Value], jetzt: u64) -> bool {
    let mut alle = lesen_alle(datei);
    if eintraege.is_empty() { alle.remove(projekt); } else { alle.insert(projekt.to_string(), json!({ "zeit": jetzt, "eintraege": eintraege })); }
    if alle.is_empty() { return !datei.exists() || std::fs::remove_file(datei).is_ok(); }
    if let Some(d) = datei.parent() { let _ = std::fs::create_dir_all(d); }
    serde_json::to_string(&json!({ "projekte": alle })).map(|t| vc_core::atomar::schreiben(datei, t).is_ok()).unwrap_or(false)
}

/// Zeitpunkt (Unix-Sekunden) und Einträge des Projekts
pub fn lesen(datei: &Path, projekt: &str) -> Option<(u64, Vec<Value>)> {
    let alle = lesen_alle(datei); let p = alle.get(projekt)?;
    let e = p["eintraege"].as_array()?.clone();
    (!e.is_empty()).then(|| (p["zeit"].as_u64().unwrap_or(0), e))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn dir(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("vc_spiegel_{n}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }

    #[test] fn zwischenkopie_je_projekt_schreiben_lesen_und_aufraeumen() {
        let d = dir("a"); let f = d.join("spiegel.json");
        assert!(schreiben(&f, "/p/eins", &[json!({ "rel": "a.asm", "text": "lda #1", "von": "main" })], 10));
        assert!(schreiben(&f, "/p/zwei", &[json!({ "rel": "b.asm", "text": "nop", "von": "fenster-code" })], 20));
        let (z, e) = lesen(&f, "/p/eins").unwrap(); assert_eq!((z, e.len(), e[0]["text"].as_str()), (10, 1, Some("lda #1")));
        assert_eq!(lesen(&f, "/p/zwei").unwrap().1[0]["von"], "fenster-code", "ein Projekt überschreibt das andere nicht");
        assert!(lesen(&f, "/p/drei").is_none());
        assert!(schreiben(&f, "/p/eins", &[], 30)); assert!(lesen(&f, "/p/eins").is_none() && f.exists(), "leer: nur dieses Projekt entfällt");
        assert!(schreiben(&f, "/p/zwei", &[], 40)); assert!(!f.exists(), "nichts mehr ungespeichert: die Datei verschwindet");
        assert!(schreiben(&f, "/p/zwei", &[], 50), "leeren ohne Datei geht");
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test] fn kaputte_datei_gibt_nichts_zurueck() {
        let d = dir("b"); let f = d.join("spiegel.json"); std::fs::write(&f, "{ kaputt").unwrap();
        assert!(lesen(&f, "/p").is_none()); assert!(schreiben(&f, "/p", &[json!({ "rel": "a" })], 1), "überschreibt die kaputte Datei"); assert!(lesen(&f, "/p").is_some());
        let _ = std::fs::remove_dir_all(&d);
    }
}
