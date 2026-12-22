// SPDX-License-Identifier: GPL-3.0-or-later
//! Geführte Tour: der gemerkte Stand (`tour.json`: Hinweis, gesehene Touren, Stelle zum Fortsetzen; keine Projektnamen oder Pfade).
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Letzte Version ohne Tour: sie gilt, wenn Einstellungen, aber noch keine `tour.json` vorhanden sind (Update).
const LETZTE_OHNE_TOUR: &str = "0.4.0";
/// Erste Version mit Tour
const ERSTE_MIT_TOUR: &str = "0.5.0";

/// Zahlen einer Version `X.Y.Z` (Zusätze wie `-dev` zählen nicht)
fn zahlen(v: &str) -> [u32; 3] {
    let mut n = [0; 3];
    for (ziel, teil) in n.iter_mut().zip(v.split(['.', '-', '+'])) { *ziel = teil.parse().unwrap_or(0); }
    n
}

/// Wofür `next` in `stationen.json` steht: die Version des Programms; solange diese noch die letzte ohne Tour trägt, die erste mit Tour
pub fn naechste_version(app: &str) -> String { if zahlen(app) > zahlen(LETZTE_OHNE_TOUR) { app.into() } else { ERSTE_MIT_TOUR.into() } }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stand {
    pub schema: u32,
    /// `offen` oder `nein` („Nein danke“)
    pub hinweis: String,
    /// wie oft „Später“ gewählt wurde (höchstens dreimal, dann erscheint der Hinweis nicht mehr)
    pub hinweis_gezeigt: u32,
    pub zuletzt_gesehene_version: String,
    /// beendete Touren (`schnell`)
    pub fertig: Vec<String>,
    /// Schritt, an dem „Später“ gewählt wurde (leer: keine unterbrochene Tour)
    pub fortsetzen: String,
}
impl Default for Stand {
    fn default() -> Self { Stand { schema: 1, hinweis: "offen".into(), hinweis_gezeigt: 0, zuletzt_gesehene_version: String::new(), fertig: vec![], fortsetzen: String::new() } }
}

/// Ort der Datei: `VC_TOUR_FILE` (Tests), sonst neben `wizard.json`
pub fn datei() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("VC_TOUR_FILE").filter(|p| !p.is_empty()) { return Some(PathBuf::from(p)); }
    Some(vc_ide::setup::Paths::current()?.wizard.with_file_name("tour.json"))
}

/// Stand lesen; fehlt die Datei oder ist sie unbrauchbar, gelten Standardwerte ohne Meldung.
/// Neuinstallation: nichts gilt als „neu“ (letzte Version = diese). Update (Einstellungen vorhanden): letzte Version 0.4.0.
pub fn lesen(datei: &Path, hat_einstellungen: bool, version: &str) -> Stand {
    let mut s = std::fs::read_to_string(datei).ok().and_then(|t| serde_json::from_str::<Stand>(&t).ok()).unwrap_or_default();
    if s.zuletzt_gesehene_version.is_empty() { s.zuletzt_gesehene_version = if hat_einstellungen { LETZTE_OHNE_TOUR.into() } else { version.into() }; }
    s
}

pub fn schreiben(datei: &Path, s: &Stand) -> std::io::Result<()> {
    if let Some(d) = datei.parent() { std::fs::create_dir_all(d)?; }
    vc_core::atomar::schreiben(datei, format!("{}\n", serde_json::to_string_pretty(s)?))
}

fn aktuell() -> Option<(PathBuf, Stand)> {
    let d = datei()?;
    let hat = vc_ide::setup::Paths::current().is_some_and(|p| p.settings.exists());
    let s = lesen(&d, hat, &naechste_version(env!("CARGO_PKG_VERSION")));
    Some((d, s))
}

/// Stand für die Oberfläche; `unterdrueckt`: kein von selbst erscheinender Hinweis (`VC_NO_WIZARD`), `version`: wofür `next` steht.
/// Beim ersten Mal wird die Datei gleich angelegt: eine Neuinstallation gälte sonst beim nächsten Start (dann gibt es Einstellungen) als Update.
pub fn stand_json() -> Value {
    let s = match aktuell() {
        Some((d, s)) => { if !d.exists() { let _ = schreiben(&d, &s); } s }
        None => Stand::default(),
    };
    let mut v = serde_json::to_value(&s).unwrap_or(Value::Null);
    v["unterdrueckt"] = json!(vc_ide::setup::auto_start_suppressed());
    v["version"] = json!(naechste_version(env!("CARGO_PKG_VERSION")));
    v
}

/// Die neuen Schritte dieser Version sind gesehen. Nie zurück: nach einem Rückschritt der Version bleibt der höhere Stand.
fn gesehen(s: &mut Stand, version: &str) { if zahlen(version) > zahlen(&s.zuletzt_gesehene_version) { s.zuletzt_gesehene_version = version.into(); } }

/// Einzelne Felder ändern (`hinweis`, `hinweis_gezeigt`, `fertig`, `fortsetzen`, `gesehen`)
pub fn merken(a: &Value) -> Value {
    if let Some((d, mut s)) = aktuell() {
        if let Some(x) = a["hinweis"].as_str() { s.hinweis = x.into(); }
        if let Some(x) = a["hinweis_gezeigt"].as_u64() { s.hinweis_gezeigt = x as u32; }
        if let Some(x) = a["fertig"].as_str() { if !s.fertig.iter().any(|f| f == x) { s.fertig.push(x.into()); } }
        if let Some(x) = a["fortsetzen"].as_str() { s.fortsetzen = x.into(); }
        if a["gesehen"].as_bool() == Some(true) { gesehen(&mut s, &naechste_version(env!("CARGO_PKG_VERSION"))); }
        let _ = schreiben(&d, &s);   // der Stand ist nur eine Bequemlichkeit
    }
    stand_json()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tmp(n: &str) -> PathBuf { let t = std::env::temp_dir().join(format!("vc_tour_{n}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&t); std::fs::create_dir_all(&t).unwrap(); t }

    #[test]
    fn versionsfaelle() {
        let t = tmp("stand"); let d = t.join("tour.json");
        // neu: nichts gilt als „neu“; Update ohne tour.json: 0.4.0
        assert_eq!(lesen(&d, false, "9.9.9").zuletzt_gesehene_version, "9.9.9");
        assert_eq!(lesen(&d, true, "9.9.9").zuletzt_gesehene_version, "0.4.0");
        // `next`: die Version des Programms, davor die erste mit Tour
        assert_eq!(naechste_version("0.4.0"), "0.5.0");
        assert_eq!(naechste_version("0.4.1-dev"), "0.4.1-dev");
        assert_eq!(naechste_version("0.6.0"), "0.6.0");
        // „gesehen“ hebt die Version nur an
        let mut g = Stand { zuletzt_gesehene_version: "0.4.0".into(), ..Stand::default() };
        gesehen(&mut g, "0.5.0"); assert_eq!(g.zuletzt_gesehene_version, "0.5.0");
        gesehen(&mut g, "0.4.9"); assert_eq!(g.zuletzt_gesehene_version, "0.5.0");
        gesehen(&mut g, "0.10.0"); assert_eq!(g.zuletzt_gesehene_version, "0.10.0");
        // kaputte Datei: Standardwerte
        std::fs::write(&d, "{kaputt").unwrap();
        assert_eq!(lesen(&d, false, "9.9.9"), Stand { zuletzt_gesehene_version: "9.9.9".into(), ..Stand::default() });
        // Rückschritt: die gemerkte Version bleibt
        let s = Stand { zuletzt_gesehene_version: "9.9.9".into(), hinweis_gezeigt: 2, fertig: vec!["schnell".into()], fortsetzen: "schnell.build".into(), ..Stand::default() };
        schreiben(&d, &s).unwrap();
        assert_eq!(lesen(&d, true, "0.5.0"), s);
        let text = std::fs::read_to_string(&d).unwrap();
        assert!(!text.contains(std::env::temp_dir().to_string_lossy().as_ref()), "keine Pfade in tour.json");
        let _ = std::fs::remove_dir_all(t);
    }
}
