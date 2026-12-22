// SPDX-License-Identifier: GPL-3.0-or-later
//! Fenstergröße und -lage merken (E1.4): beim Beenden gespeichert in `window.json` im Konfigurationsordner, beim Start wiederhergestellt.
//! Liegt das gemerkte Fenster auf keinem Bildschirm mehr (anderer Monitor abgesteckt), kommt es mittig auf den Hauptbildschirm; auf einem kleinen
//! Bildschirm startet das Fenster maximiert. Die Entscheidung (`plan`) ist reine Rechnung und getestet; das Anwenden steht in `anwenden`.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const STANDARD: (u32, u32) = (1440, 900);
pub const MINDEST: (u32, u32) = (900, 600);
/// Kleiner als das (logisch): das Fenster startet maximiert
pub const KLEIN: (u32, u32) = (1280, 800);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Zustand { pub x: i32, pub y: i32, pub w: u32, pub h: u32, #[serde(default)] pub maximiert: bool, /** Skalierung des Bildschirms beim Speichern (0 = unbekannt, alte Datei): x, y, w, h sind physisch auf diesem Bildschirm */ #[serde(default)] pub skala: f64 }

/// Ein Bildschirm: linke obere Ecke und Größe in physischen Punkten, dazu der Skalierungsfaktor
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Schirm { pub x: i32, pub y: i32, pub w: u32, pub h: u32, pub skala: f64 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan { pub pos: Option<(i32, i32)>, pub groesse: (u32, u32), pub maximiert: bool }

pub fn datei() -> Option<PathBuf> { Some(vc_core::userdirs::config_dir()?.join("window.json")) }
pub fn lesen(p: &Path) -> Option<Zustand> { serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok() }
pub fn schreiben(p: &Path, z: &Zustand) -> bool {
    if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
    serde_json::to_string_pretty(z).map(|t| vc_core::atomar::schreiben(p, t + "\n").is_ok()).unwrap_or(false)
}

// Innengröße zum Merken (dev#129). Unter Linux stammt `inner_size()` aus dem GTK-Ereignis „configure“; zeichnet GTK den Fensterrahmen selbst
// (Wayland), zählen dort Titelleiste und Schatten mit, `set_size` legt sie beim nächsten Öffnen noch einmal darum, und das Fenster wächst jedes Mal.
// Zu `set_size` passt `gtk_window_get_size`. GTK darf nur der Hauptfaden fragen, gespeichert wird aber auch von anderen: darum wird sie bei jedem
// „Resized“ abgelesen und hier gemerkt.
#[cfg(target_os = "linux")]
static GTK_GROESSE: std::sync::Mutex<std::collections::BTreeMap<String, (i32, i32)>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

/// Aus dem Fensterereignis „Resized“ (Hauptfaden); außerhalb von Linux ohne Wirkung
pub fn groesse_beobachten(win: &tauri::Window) {
    #[cfg(target_os = "linux")]
    if let Ok(g) = win.gtk_window() {
        use gtk::prelude::GtkWindowExt;
        let groesse = g.size();
        if let Ok(mut m) = GTK_GROESSE.lock() { m.insert(win.label().to_string(), groesse); }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = win;
}
/// Die Innengröße in physischen Pixeln, die gemerkt wird. `gemeldet`: was `inner_size()` sagt
pub fn innengroesse(label: &str, skala: f64, gemeldet: (u32, u32)) -> (u32, u32) {
    #[cfg(target_os = "linux")]
    let gtk = GTK_GROESSE.lock().ok().and_then(|m| m.get(label).copied());
    #[cfg(not(target_os = "linux"))]
    let gtk: Option<(i32, i32)> = { let _ = label; None };
    merkgroesse(gtk, skala, gemeldet)
}
/// `gtk`: Größe ohne selbst gezeichneten Rahmen (logische Punkte), sonst gilt die gemeldete
fn merkgroesse(gtk: Option<(i32, i32)>, skala: f64, gemeldet: (u32, u32)) -> (u32, u32) {
    let k = if skala > 0.0 { skala } else { 1.0 };
    match gtk { Some((w, h)) if w > 0 && h > 0 => ((w as f64 * k).round() as u32, (h as f64 * k).round() as u32), _ => gemeldet }
}

fn schnitt(z: &Zustand, s: &Schirm) -> (i64, i64) {
    let (x0, y0, x1, y1) = (z.x.max(s.x) as i64, z.y.max(s.y) as i64, (z.x as i64 + z.w as i64).min(s.x as i64 + s.w as i64), (z.y as i64 + z.h as i64).min(s.y as i64 + s.h as i64));
    ((x1 - x0).max(0), (y1 - y0).max(0))
}

/// Was beim Start geschieht. `schirme[0]` ist der Hauptbildschirm.
pub fn plan(gemerkt: Option<Zustand>, schirme: &[Schirm]) -> Plan {
    let Some(haupt) = schirme.first().copied() else { return Plan { pos: None, groesse: STANDARD, maximiert: false } };
    let klein = |s: &Schirm| (s.w as f64 / s.skala) < KLEIN.0 as f64 || (s.h as f64 / s.skala) < KLEIN.1 as f64;
    let Some(z) = gemerkt else { return Plan { pos: None, groesse: STANDARD, maximiert: klein(&haupt) } };
    let groesse = (z.w.max((MINDEST.0 as f64 * haupt.skala) as u32), z.h.max((MINDEST.1 as f64 * haupt.skala) as u32));
    // Mindestens ein Stück des Titelbereichs (200 × 60 Punkte) muss auf einem Bildschirm liegen, sonst käme das Fenster nicht mehr zu greifen
    if schirme.iter().any(|s| { let (b, h) = schnitt(&Zustand { w: groesse.0, h: groesse.1, ..z }, s); b >= 200 && h >= 60 }) { Plan { pos: Some((z.x, z.y)), groesse, maximiert: z.maximiert } }
    else { Plan { pos: None, groesse: (groesse.0.min(haupt.w), groesse.1.min(haupt.h)), maximiert: z.maximiert || klein(&haupt) } }
}

/// Alles in logischen Punkten (macOS und gemischte Skalierung): Bildschirme mit `position / skala` und `größe / skala`, das gemerkte Fenster mit der Skalierung, bei der es gespeichert wurde.
/// Unter macOS sind Bildschirme und Fenster logisch angeordnet; physische Werte verschiedener Bildschirme (Skala 2 und 1) wären nicht vergleichbar. Das Ergebnis (`Plan`) ist dann ebenfalls logisch.
pub fn schirme_logisch(schirme: &[Schirm]) -> Vec<Schirm> {
    schirme.iter().map(|s| { let k = if s.skala > 0.0 { s.skala } else { 1.0 }; Schirm { x: (s.x as f64 / k).round() as i32, y: (s.y as f64 / k).round() as i32, w: (s.w as f64 / k).round() as u32, h: (s.h as f64 / k).round() as u32, skala: 1.0 } }).collect()
}
pub fn zustand_logisch(z: &Zustand, haupt_skala: f64) -> Zustand {
    let k = if z.skala > 0.0 { z.skala } else if haupt_skala > 0.0 { haupt_skala } else { 1.0 };
    Zustand { x: (z.x as f64 / k).round() as i32, y: (z.y as f64 / k).round() as i32, w: (z.w as f64 / k).round() as u32, h: (z.h as f64 / k).round() as u32, maximiert: z.maximiert, skala: 1.0 }
}
pub fn plan_logisch(gemerkt: Option<Zustand>, schirme: &[Schirm]) -> Plan {
    let haupt = schirme.first().map_or(1.0, |s| s.skala);
    plan(gemerkt.map(|z| zustand_logisch(&z, haupt)), &schirme_logisch(schirme))
}

// -- Zusatzfenster (dev#116): Größe und Lage je Fensterart -------------------------------------------------------------------------------------

/// Gemerkt je Fensterart in `fenster.json` (das Hauptfenster bleibt in `window.json`): Lage wie beim Hauptfenster und „war offen“
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Merk {
    #[serde(default)] pub lage: Option<Zustand>,
    #[serde(default)] pub offen: bool,
    /// Editoren: in welchen Projekten das Fenster offen ist, je mit der gezeigten Datei (im Projekt relativ, sonst absolut; `None`: ohne Datei).
    /// Beim nächsten Start und bei der Rückkehr in das Projekt kommt es damit wieder
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")] pub je_projekt: std::collections::BTreeMap<String, Option<String>>,
    /// Code-Fenster: in welchen Projekten welche Dateien in ihm lagen (im Projekt relativ, in der Reihenfolge der Reiter)
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")] pub dateien: std::collections::BTreeMap<String, Vec<String>>,
}
pub type Merkbuch = std::collections::BTreeMap<String, Merk>;
pub fn datei_zusatz() -> Option<PathBuf> { Some(vc_core::userdirs::config_dir()?.join("fenster.json")) }
pub fn merkbuch_lesen(p: &Path) -> Merkbuch { std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
pub fn merkbuch_schreiben(p: &Path, m: &Merkbuch) -> bool {
    if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
    serde_json::to_string_pretty(m).map(|t| vc_core::atomar::schreiben(p, t + "\n").is_ok()).unwrap_or(false)
}

/// Wie weit ein neues Zusatzfenster beim ersten Öffnen neben dem Hauptfenster steht bzw. versetzt darüber
const ABSTAND: i32 = 8;
const VERSATZ: i32 = 40;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZusatzPlan { pub pos: Option<(i32, i32)>, pub groesse: (u32, u32), pub maximiert: bool, /** die gemerkte Lage liegt auf keinem Bildschirm: sie bleibt gemerkt, bis du das Fenster selbst verschiebst */ pub ausweich: bool }

fn titel_sichtbar(z: &Zustand, schirme: &[Schirm]) -> bool { schirme.iter().any(|s| { let (b, h) = schnitt(z, s); b >= 200 && h >= 60 }) }
fn enthaelt(s: &Schirm, x: i32, y: i32) -> bool { x >= s.x && y >= s.y && (x as i64) < s.x as i64 + s.w as i64 && (y as i64) < s.y as i64 + s.h as i64 }
/// Der Bildschirm, auf dem der größte Teil des Rechtecks liegt
fn schirm_von(z: &Zustand, schirme: &[Schirm]) -> Option<usize> {
    schirme.iter().enumerate().map(|(i, s)| { let (b, h) = schnitt(z, s); (i, b * h) }).filter(|x| x.1 > 0).max_by_key(|x| x.1).map(|x| x.0)
}
/// Platz, den die Titelleiste des Systems zusätzlich zur Innenhöhe braucht (Punkte). Plan und Rechnung kennen nur die Innengröße; ohne diese Reserve ragt
/// ein Fenster, das genau so hoch ist wie der nutzbare Bereich, mit seinem unteren Rand unter die Systemleiste (dev#145).
const TITELLEISTE: u32 = 40;
/// Größe auf den Zielschirm begrenzen: mindestens die kleinste Größe (in Punkten dieses Schirms), höchstens der Schirm (Schirme sind hier der nutzbare Bereich ohne Leisten, minus Titelleiste)
fn passend(groesse: (u32, u32), s: &Schirm, mindest: (u32, u32)) -> (u32, u32) {
    let k = if s.skala > 0.0 { s.skala } else { 1.0 };
    let m = ((mindest.0 as f64 * k) as u32, (mindest.1 as f64 * k) as u32);
    let hoehe = s.h.saturating_sub((TITELLEISTE as f64 * k) as u32);
    (groesse.0.max(m.0).min(s.w.max(m.0)), groesse.1.max(m.1).min(hoehe.max(m.1)))
}
fn in_schirm(pos: (i32, i32), g: (u32, u32), s: &Schirm) -> (i32, i32) {
    let klemme = |v: i32, a: i32, laenge: u32, eigen: u32| v.min(a.saturating_add(laenge as i32).saturating_sub(eigen as i32)).max(a);
    (klemme(pos.0, s.x, s.w, g.0), klemme(pos.1, s.y, s.h, g.1))
}
fn mitte(g: (u32, u32), s: &Schirm) -> (i32, i32) { in_schirm((s.x + (s.w as i32 - g.0 as i32) / 2, s.y + (s.h as i32 - g.1 as i32) / 2), g, s) }

/// Wo ein Zusatzfenster erscheint. Alle Werte in derselben Einheit (macOS: logische Punkte über [`schirme_logisch`], sonst physische Pixel); `schirme[0]` ist der Hauptbildschirm.
/// `zeiger`: der Anwender hat die Ansicht herausgezogen und dort losgelassen. `haupt`: Rechteck des Hauptfensters. `standard`, `mindest` in Punkten.
pub fn plan_zusatz(gemerkt: Option<Zustand>, haupt: Option<Zustand>, zeiger: Option<(i32, i32)>, schirme: &[Schirm], standard: (u32, u32), mindest: (u32, u32)) -> ZusatzPlan {
    let Some(erster) = schirme.first().copied() else { return ZusatzPlan { pos: None, groesse: standard, maximiert: false, ausweich: false } };
    let groesse_auf = |s: &Schirm| { let k = if s.skala > 0.0 { s.skala } else { 1.0 }; passend(gemerkt.map_or(((standard.0 as f64 * k) as u32, (standard.1 as f64 * k) as u32), |z| (z.w, z.h)), s, mindest) };
    // 1. Herausgezogen: die Titelleiste liegt unter dem Zeiger
    if let Some((x, y)) = zeiger {
        if let Some(s) = schirme.iter().find(|s| enthaelt(s, x, y)) {
            let g = groesse_auf(s); let k = if s.skala > 0.0 { s.skala } else { 1.0 };
            return ZusatzPlan { pos: Some(in_schirm((x - (g.0 / 4) as i32, y - (16.0 * k) as i32), g, s)), groesse: g, maximiert: false, ausweich: false };
        }
    }
    // 2. Gemerkte Lage; liegt sie auf keinem Bildschirm (Monitor abgesteckt), mittig auf den Hauptbildschirm
    if let Some(z) = gemerkt {
        let s = schirm_von(&z, schirme).map_or(erster, |i| schirme[i]);
        let g = groesse_auf(&s);
        if titel_sichtbar(&Zustand { w: g.0, h: g.1, ..z }, schirme) { return ZusatzPlan { pos: Some(in_schirm((z.x, z.y), g, &s)), groesse: g, maximiert: z.maximiert, ausweich: false }; }
        let g = groesse_auf(&erster);
        return ZusatzPlan { pos: Some(mitte(g, &erster)), groesse: g, maximiert: z.maximiert, ausweich: true };
    }
    // 3. Erstes Mal: rechts neben dem Hauptfenster, sonst auf einem anderen Bildschirm, sonst leicht versetzt darüber
    let Some(h) = haupt else { return ZusatzPlan { pos: None, groesse: groesse_auf(&erster), maximiert: false, ausweich: false } };
    let i = schirm_von(&h, schirme).unwrap_or(0); let s = schirme[i];
    let g = groesse_auf(&s); let k = if s.skala > 0.0 { s.skala } else { 1.0 };
    let rechts = h.x as i64 + h.w as i64 + (ABSTAND as f64 * k) as i64;
    if rechts + g.0 as i64 <= s.x as i64 + s.w as i64 { return ZusatzPlan { pos: Some(in_schirm((rechts as i32, h.y), g, &s)), groesse: g, maximiert: false, ausweich: false }; }
    if let Some((_, a)) = schirme.iter().enumerate().find(|(j, _)| *j != i) { let g = groesse_auf(a); return ZusatzPlan { pos: Some(mitte(g, a)), groesse: g, maximiert: false, ausweich: false }; }
    let v = (VERSATZ as f64 * k) as i32;
    ZusatzPlan { pos: Some(in_schirm((h.x + v, h.y + v), g, &s)), groesse: g, maximiert: false, ausweich: false }
}

/// Was beim Speichern gemerkt wird: stand das Fenster ersatzweise auf dem Hauptbildschirm (`ersatz`) und wurde dort nicht verschoben,
/// bleibt die alte Lage erhalten, damit es beim Wiederanstecken des Monitors zurückfindet. Maximiert: nur das Kennzeichen.
pub fn zu_merken(alt: Option<Zustand>, neu: Zustand, ersatz: Option<(i32, i32)>) -> Zustand {
    if let (Some(a), Some((x, y))) = (alt, ersatz) { if (neu.x - x).abs() <= 2 && (neu.y - y).abs() <= 2 { return a; } }
    if neu.maximiert { if let Some(a) = alt { return Zustand { maximiert: true, ..a }; } }
    neu
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: Schirm = Schirm { x: 0, y: 0, w: 3840, h: 2160, skala: 2.0 };
    const B: Schirm = Schirm { x: 3840, y: 0, w: 1920, h: 1080, skala: 1.0 };
    #[test] fn ohne_gemerktes_fenster_standardgroesse_und_kleiner_schirm_maximiert() {
        assert_eq!(plan(None, &[A]), Plan { pos: None, groesse: STANDARD, maximiert: false });
        assert!(plan(None, &[Schirm { x: 0, y: 0, w: 1366, h: 768, skala: 1.0 }]).maximiert, "1366×768 gilt als klein");
        assert!(plan(None, &[Schirm { x: 0, y: 0, w: 2560, h: 1440, skala: 2.0 }]).maximiert, "2560×1440 bei Skalierung 2 sind nur 1280×720 Punkte: klein");
    }
    #[test] fn gemerktes_fenster_auf_vorhandenem_schirm_wird_uebernommen() {
        let z = Zustand { x: 4000, y: 100, w: 1500, h: 900, maximiert: false, skala: 0.0 };
        assert_eq!(plan(Some(z), &[A, B]), Plan { pos: Some((4000, 100)), groesse: (1800, 1200), maximiert: false }, "unter der Mindestgröße (900×600 Punkte, hier bei Skalierung 2) wird sie angehoben");
        let z = Zustand { x: 4000, y: 100, w: 1900, h: 1250, maximiert: false, skala: 0.0 }; assert_eq!(plan(Some(z), &[A, B]).groesse, (1900, 1250));
    }
    #[test] fn abgestecktes_zweites_geraet_bringt_das_fenster_auf_den_hauptschirm() {
        let z = Zustand { x: 4000, y: 100, w: 1900, h: 1250, maximiert: false, skala: 0.0 };
        let p = plan(Some(z), &[A]); assert_eq!(p.pos, None, "mittig auf dem Hauptschirm"); assert_eq!(p.groesse, (1900, 1250));
    }
    #[test] fn zu_kleine_oder_zu_grosse_groessen_werden_begrenzt() {
        let p = plan(Some(Zustand { x: 0, y: 0, w: 100, h: 100, maximiert: false, skala: 0.0 }), &[Schirm { x: 0, y: 0, w: 1920, h: 1080, skala: 1.0 }]); assert_eq!(p.groesse, MINDEST);
        let p = plan(Some(Zustand { x: 50000, y: 0, w: 5000, h: 5000, maximiert: true, skala: 0.0 }), &[Schirm { x: 0, y: 0, w: 1920, h: 1080, skala: 1.0 }]); assert_eq!((p.pos, p.groesse, p.maximiert), (None, (1920, 1080), true));
    }
    #[test] fn zustand_wird_geschrieben_und_gelesen_und_kaputtes_wird_ignoriert() {
        let d = std::env::temp_dir().join(format!("vc_fenster_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let f = d.join("window.json");
        let z = Zustand { x: -10, y: 20, w: 1300, h: 800, maximiert: true, skala: 0.0 };
        assert!(schreiben(&f, &z)); assert_eq!(lesen(&f), Some(z));
        std::fs::write(&f, "kaputt").unwrap(); assert_eq!(lesen(&f), None);
        let _ = std::fs::remove_dir_all(&d);
    }
    // Gemischte Skalierung wie am Mac: Hauptschirm eingebaut (3024×1964, Skala 2 = 1512×982 Punkte), zweiter Schirm 3440×1440 (Skala 1) rechts, links oder darüber.
    // Die physische Position eines Schirms ist (wie bei tao unter macOS) die logische Position mal seine Skala.
    fn haupt() -> Schirm { Schirm { x: 0, y: 0, w: 3024, h: 1964, skala: 2.0 } }
    #[test] fn zweiter_schirm_mit_anderer_skala_rechts_wird_logisch_getroffen() {
        let b = Schirm { x: 1512, y: 0, w: 3440, h: 1440, skala: 1.0 };
        let z = Zustand { x: 1700, y: 100, w: 1800, h: 1000, maximiert: false, skala: 1.0 };   // gespeichert auf dem zweiten Schirm
        let p = plan_logisch(Some(z), &[haupt(), b]);
        assert_eq!(p, Plan { pos: Some((1700, 100)), groesse: (1800, 1000), maximiert: false }, "bleibt auf dem zweiten Schirm, Größe nicht halbiert");
    }
    #[test] fn zweiter_schirm_links_und_oben_mit_negativen_oder_grossen_werten() {
        let links = Schirm { x: -3440, y: 0, w: 3440, h: 1440, skala: 1.0 };
        let z = Zustand { x: -3000, y: 50, w: 2000, h: 1100, maximiert: false, skala: 1.0 };
        assert_eq!(plan_logisch(Some(z), &[haupt(), links]).pos, Some((-3000, 50)));
        let oben = Schirm { x: 100, y: -1440, w: 3440, h: 1440, skala: 1.0 };
        let z = Zustand { x: 300, y: -1300, w: 1600, h: 1000, maximiert: false, skala: 1.0 };
        assert_eq!(plan_logisch(Some(z), &[haupt(), oben]).pos, Some((300, -1300)));
    }
    #[test] fn gespeichert_auf_dem_hauptschirm_mit_skala_2_wird_in_punkten_gelesen() {
        let b = Schirm { x: 1512, y: 0, w: 3440, h: 1440, skala: 1.0 };
        let z = Zustand { x: 400, y: 200, w: 2000, h: 1400, maximiert: false, skala: 2.0 };   // physisch auf dem Retina-Schirm = 200,100 / 1000×700 Punkte
        let p = plan_logisch(Some(z), &[haupt(), b]); assert_eq!(p.pos, Some((200, 100))); assert_eq!(p.groesse, (1000, 700));
    }
    #[test] fn zweiter_schirm_abgesteckt_bringt_das_fenster_auf_den_hauptschirm_in_punkten() {
        let z = Zustand { x: 1700, y: 100, w: 1800, h: 1000, maximiert: false, skala: 1.0 };
        let p = plan_logisch(Some(z), &[haupt()]); assert_eq!(p.pos, None); assert_eq!(p.groesse, (1512, 982), "auf die Größe des Hauptschirms (in Punkten) begrenzt");
    }
    #[test] fn alte_datei_ohne_skala_gilt_als_hauptschirm_skala() {
        let z: Zustand = serde_json::from_str(r#"{"x":400,"y":200,"w":2000,"h":1400}"#).unwrap(); assert_eq!(z.skala, 0.0);
        let p = plan_logisch(Some(z), &[haupt()]); assert_eq!(p.pos, Some((200, 100)));
    }

    const EIN: Schirm = Schirm { x: 0, y: 0, w: 1920, h: 1080, skala: 1.0 };
    const ZWEI: Schirm = Schirm { x: 1920, y: 0, w: 2560, h: 1440, skala: 1.0 };
    const STD: (u32, u32) = (760, 760);
    const MIN: (u32, u32) = (420, 360);
    fn rahmen(x: i32, y: i32, w: u32, h: u32) -> Zustand { Zustand { x, y, w, h, maximiert: false, skala: 1.0 } }
    #[test] fn zusatz_erstes_mal_rechts_daneben_sonst_zweiter_schirm_sonst_versetzt() {
        let p = plan_zusatz(None, Some(rahmen(0, 40, 1000, 700)), None, &[EIN], STD, MIN); assert_eq!((p.pos, p.groesse), (Some((1008, 40)), STD), "rechts neben dem Hauptfenster");
        let p = plan_zusatz(None, Some(rahmen(200, 40, 1400, 900)), None, &[EIN, ZWEI], STD, MIN); assert_eq!(p.pos, Some((1920 + (2560 - 760) / 2, (1440 - 760) / 2)), "rechts kein Platz: zweiter Bildschirm");
        let p = plan_zusatz(None, Some(rahmen(200, 40, 1400, 900)), None, &[EIN], STD, MIN); assert_eq!(p.pos, Some((240, 80)), "ein Bildschirm: versetzt darüber");
    }
    #[test] fn zusatz_gemerkte_lage_und_abgesteckter_monitor() {
        let z = rahmen(2500, 200, 900, 800);
        let p = plan_zusatz(Some(z), None, None, &[EIN, ZWEI], STD, MIN); assert_eq!((p.pos, p.groesse, p.ausweich), (Some((2500, 200)), (900, 800), false));
        let p = plan_zusatz(Some(z), None, None, &[EIN], STD, MIN); assert_eq!((p.pos, p.groesse, p.ausweich), (Some(((1920 - 900) / 2, (1080 - 800) / 2)), (900, 800), true), "Monitor weg: mittig auf dem Hauptbildschirm");
        let p = plan_zusatz(Some(rahmen(5000, 0, 3000, 2000)), None, None, &[EIN], STD, MIN); assert_eq!((p.pos, p.groesse), (Some((0, 20)), (1920, 1080 - TITELLEISTE)), "nie größer als der Bildschirm (Höhe ohne Titelleiste)");
        let p = plan_zusatz(Some(rahmen(10, 10, 100, 100)), None, None, &[EIN], STD, MIN); assert_eq!(p.groesse, MIN, "nie kleiner als die kleinste Größe");
    }
    #[test] fn zusatz_bleibt_im_nutzbaren_bereich_eines_720er_schirms_dev145() {
        // Monitor 1280×720, die Systemleiste unten belegt 40 px: nutzbar ist y 0..680
        let nutz = Schirm { x: 0, y: 0, w: 1280, h: 680, skala: 1.0 };
        let hilfe = plan_zusatz(None, Some(rahmen(0, 72, 1000, 600)), None, &[nutz], STD, MIN);
        assert!(hilfe.groesse.1 + TITELLEISTE <= 680, "Innenhöhe plus Titelleiste liegt im nutzbaren Bereich: {:?}", hilfe.groesse);
        assert!(hilfe.pos.unwrap().1 + hilfe.groesse.1 as i32 <= 680, "unterer Rand über der Systemleiste: {:?}", hilfe);
        // gemerkte Lage von früher (y = 72, Höhe 648): wird zurückgeholt
        let p = plan_zusatz(Some(rahmen(210, 72, 1040, 648)), None, None, &[nutz], (1040, 720), (640, 480));
        assert!(p.pos.unwrap().1 + p.groesse.1 as i32 <= 680 && p.groesse.1 + TITELLEISTE <= 680, "{:?}", p);
        // ein kleinerer nutzbarer Bereich als die kleinste Größe: die kleinste Größe gilt (kein Schrumpfen darunter)
        let eng = Schirm { x: 0, y: 0, w: 800, h: 500, skala: 1.0 };
        assert_eq!(plan_zusatz(None, None, None, &[eng], (1040, 720), (640, 480)).groesse, (800, 480));
    }
    #[test] fn zusatz_herausgezogen_erscheint_unter_dem_zeiger_und_bleibt_im_schirm() {
        let p = plan_zusatz(Some(rahmen(0, 0, 800, 600)), None, Some((2500, 300)), &[EIN, ZWEI], STD, MIN); assert_eq!(p.pos, Some((2300, 284)));
        let p = plan_zusatz(None, None, Some((1915, 1075)), &[EIN], STD, MIN); assert_eq!(p.pos, Some((1920 - 760, 1080 - 760)), "am Rand: ganz sichtbar");
        let p = plan_zusatz(Some(rahmen(30, 30, 800, 600)), None, Some((-500, -500)), &[EIN], STD, MIN); assert_eq!(p.pos, Some((30, 30)), "Zeiger auf keinem Bildschirm: gemerkte Lage");
    }
    #[test] fn zusatz_mit_skala_2_rechnet_in_pixeln_dieses_schirms() {
        let r = Schirm { x: 0, y: 0, w: 3840, h: 2160, skala: 2.0 };
        let p = plan_zusatz(None, Some(rahmen(0, 0, 2000, 1400)), None, &[r], STD, MIN); assert_eq!((p.groesse, p.pos), ((1520, 1520), Some((2016, 0))));
    }
    #[test] fn ersatzlage_ueberschreibt_die_gemerkte_nur_nach_eigenem_verschieben() {
        let alt = rahmen(2500, 200, 900, 800); let ersatz = Some((510, 140));
        assert_eq!(zu_merken(Some(alt), rahmen(510, 141, 900, 800), ersatz), alt, "unverschoben: alte Lage bleibt");
        assert_eq!(zu_merken(Some(alt), rahmen(100, 100, 900, 800), ersatz), rahmen(100, 100, 900, 800), "verschoben: neue Lage");
        assert_eq!(zu_merken(Some(alt), Zustand { maximiert: true, ..rahmen(0, 0, 1920, 1080) }, None), Zustand { maximiert: true, ..alt });
    }
    #[test] fn gemerkt_wird_die_groesse_ohne_selbst_gezeichneten_rahmen() {
        // Werte aus dev#129 (Wayland): gemeldet 952×684 bei 900×600 Inhalt
        assert_eq!(merkgroesse(Some((900, 600)), 1.0, (952, 684)), (900, 600));
        assert_eq!(merkgroesse(Some((900, 600)), 2.0, (1904, 1368)), (1800, 1200));
        assert_eq!(merkgroesse(None, 1.0, (952, 684)), (952, 684), "nicht Linux oder noch nichts beobachtet");
        assert_eq!(merkgroesse(Some((0, 0)), 1.0, (800, 600)), (800, 600));
    }
    #[test] fn merkbuch_wird_geschrieben_und_gelesen() {
        let d = std::env::temp_dir().join(format!("vc_merkbuch_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let f = d.join("fenster.json");
        assert!(merkbuch_lesen(&f).is_empty());
        let mut m = Merkbuch::new(); m.insert("hilfe".into(), Merk { lage: Some(rahmen(1, 2, 800, 600)), offen: true, ..Default::default() });
        assert!(merkbuch_schreiben(&f, &m)); assert_eq!(merkbuch_lesen(&f), m);
        std::fs::write(&f, "kaputt").unwrap(); assert!(merkbuch_lesen(&f).is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }
}
