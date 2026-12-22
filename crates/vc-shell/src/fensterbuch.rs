// SPDX-License-Identifier: GPL-3.0-or-later
//! Fensterbuch (dev#116, E1): welche Zusatzfenster offen sind, welchen Stand sie haben, wer zuletzt den Fokus hatte und wohin ein Menübefehl geht.
//! Reine Buchführung ohne Tauri (darum vollständig prüfbar); das Bauen und Schließen der Fenster steht in `zusatz.rs`.
//! Grundsatz: Eine Ansicht gehört genau einem Fenster. Herauslösen ist ein Umzug in zwei Schritten: erst wenn das neue Fenster „bereit“ meldet,
//! gibt das Hauptfenster die Ansicht ab. Medien-Editoren (E2): Das Dokument bleibt im Kern, nur sein Besitzer wechselt; das Buch führt die
//! Dokumentnummer je Art selbst nach (aus den Befehlen des Fensters), damit beim Schließen oder Absturz eines Fensters nichts verloren geht.
//! Daten-Ansichten (E4): Hex, Speicher und Register haben kein Dokument; der Kern rechnet, die Oberfläche hält nur Anzeigezustand, der als Stand mitreist.
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// Kennung des Hauptfensters
pub const HAUPT: &str = "main";
/// Vorsilbe der Zusatzfenster (Capability `fenster-*`)
pub const VORSILBE: &str = "fenster-";

/// Fensterart: je Art gibt es höchstens ein Zusatzfenster
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Art { Hilfe, Sprites, Zeichensatz, Kacheln, Karten, Bildschirm, Palette, Tracker, Disk, /** Code-Fenster (E3a): ein zweites Gefäß für Text-Reiter */ Code, /** Debugger-Fenster (E3c): die ganze Debug-Ansicht als Einheit */ Debugger, /** Daten ▸ Hex (E4): Binärdateien nur lesen */ Hex, /** Daten ▸ Speicher: der Speicher-Plan */ Speicher, /** Daten ▸ Register: der Register-Designer */ Register }

impl Art {
    pub const ALLE: [Art; 14] = [Art::Hilfe, Art::Sprites, Art::Zeichensatz, Art::Kacheln, Art::Karten, Art::Bildschirm, Art::Palette, Art::Tracker, Art::Disk, Art::Code, Art::Debugger, Art::Hex, Art::Speicher, Art::Register];
    pub fn kennung(self) -> &'static str {
        match self { Art::Hilfe => "hilfe", Art::Sprites => "sprites", Art::Zeichensatz => "zeichensatz", Art::Kacheln => "kacheln", Art::Karten => "karten", Art::Bildschirm => "bildschirm", Art::Palette => "palette", Art::Tracker => "tracker", Art::Disk => "disk", Art::Code => "code", Art::Debugger => "debugger", Art::Hex => "hex", Art::Speicher => "speicher", Art::Register => "register" }
    }
    pub fn label(self) -> String { format!("{VORSILBE}{}", self.kennung()) }
    pub fn aus_kennung(k: &str) -> Option<Art> { Art::ALLE.into_iter().find(|a| a.kennung() == k) }
    pub fn aus_label(l: &str) -> Option<Art> { l.strip_prefix(VORSILBE).and_then(Art::aus_kennung) }
    /// Medien-Editor mit einem Dokument im Kern (alles außer Hilfe, Code-, Debugger- und Daten-Ansichten; Text-Reiter führt das Buch je Datei, nicht je Dokumentnummer)
    pub fn ist_editor(self) -> bool { !matches!(self, Art::Hilfe | Art::Code | Art::Debugger | Art::Hex | Art::Speicher | Art::Register) }
    /// Daten-Ansicht ohne Dokument (E4): gehört zu einem Projekt, hält nur Anzeigezustand; das Projekt merkt sich, ob sie offen war (und welche Datei Hex zeigte)
    pub fn ist_ansicht(self) -> bool { matches!(self, Art::Hex | Art::Speicher | Art::Register) }
    /// Katalogschlüssel des Fenstertitels
    pub fn titel_schluessel(self) -> &'static str {
        match self { Art::Hilfe => "fenster-titel-hilfe", Art::Sprites => "fenster-titel-sprites", Art::Zeichensatz => "fenster-titel-zeichensatz", Art::Kacheln => "fenster-titel-kacheln", Art::Karten => "fenster-titel-karten", Art::Bildschirm => "fenster-titel-bildschirm", Art::Palette => "fenster-titel-palette", Art::Tracker => "fenster-titel-tracker", Art::Disk => "fenster-titel-disk", Art::Code => "fenster-titel-code", Art::Debugger => "fenster-titel-debugger", Art::Hex => "fenster-titel-hex", Art::Speicher => "fenster-titel-speicher", Art::Register => "fenster-titel-register" }
    }
    /// Größe beim ersten Öffnen (logische Punkte)
    pub fn standard(self) -> (u32, u32) { match self { Art::Hilfe => (760, 760), Art::Palette => (900, 640), Art::Code => (900, 700), _ => (1040, 720) } }
    /// Kleinste Größe (logische Punkte)
    pub fn mindest(self) -> (u32, u32) { match self { Art::Hilfe => (420, 360), Art::Code => (480, 360), Art::Debugger => (900, 600), _ => (640, 480) } }
}

/// Befehle des Kerns, die jedes Zusatzfenster aufrufen darf
const ERLAUBT_ALLE: &[&str] = &[
    "i18n_ftl", "dom_info", "lang_get", "commands_table", "app_info", "features_get",
    "fenster_bereit", "fenster_stand", "fenster_zurueck", "fenster_schliessen", "fenster_befehl", "fenster_liste",
];
/// Nur das Hilfefenster (es zeigt Markdown: so wenig Rechte wie möglich)
const ERLAUBT_HILFE: &[&str] = &["help_topics", "help_search", "help_open", "help_image", "help_bilder_wahl"];
/// Jeder Medien-Editor: Aufträge an das Hauptfenster, Dateiwahl, Dateibaum
const ERLAUBT_EDITOR: &[&str] = &["fenster_an_haupt", "file_pick", "tree_reload"];
/// Export-Dialog im Fenster (der Disk-Editor exportiert nicht)
const ERLAUBT_EXPORT: &[&str] = &["export_info", "export_preview", "export_run"];
/// Die Befehle des jeweiligen Editors (`pixel_*`: allgemeine Dokumentbefehle des Kerns)
const ERLAUBT_BILD: &[&str] = &["pixel_open", "pixel_view", "pixel_apply", "pixel_close", "png_pick", "media_new", "media_profiles"];
const ERLAUBT_KACHELN: &[&str] = &["kacheln_open", "pixel_view", "pixel_apply", "pixel_close"];
const ERLAUBT_KARTEN: &[&str] = &["karten_open", "karten_ausschnitt", "pixel_view", "pixel_apply", "pixel_close"];
const ERLAUBT_BILDSCHIRM: &[&str] = &["bildschirm_open", "pixel_view", "pixel_apply", "pixel_close"];
const ERLAUBT_PALETTE: &[&str] = &["palette_open", "pixel_view", "pixel_apply", "pixel_close"];
const ERLAUBT_TRACKER: &[&str] = &["tracker_open", "pixel_view", "pixel_apply", "pixel_close", "audio_poll", "song_quelle_pick", "song_import_run", "media_profiles"];
const ERLAUBT_DISK: &[&str] = &["disk_pick", "disk_open", "disk_view", "disk_apply", "disk_close", "disk_import", "disk_add_pick", "disk_save_pick", "disk_new", "projekt_info"];
/// Das Code-Fenster (E3a): Text lesen und schreiben, Sprachdienste, Färbung, Aufträge an das Hauptfenster und das Buch der Text-Reiter
const ERLAUBT_CODE: &[&str] = &[
    "fenster_an_haupt", "file_pick", "tree_reload", "file_read", "system_read", "system_kopieren", "file_write", "file_create", "file_stats", "file_external", "file_reveal", "abs_path",
    "syntax_color", "fold_ranges", "basic_info", "build_cycles", "doc_open", "doc_change", "doc_close", "lsp_hover", "lsp_complete", "lsp_definition", "lsp_outline", "lsp_fixes",
    "format_lines", "text_hover", "char_names", "include_resolve", "md_render", "md_edit", "md_url_open", "projekt_struktur", "projekt_info", "help_open", "todo_scan",
    "text_melden", "text_oeffnen", "text_aktiv", "text_uebergabe", "text_uebernommen", "text_marken", "text_zeile", "text_spiegel", "text_antwort", "text_dateien",
];
/// Das Debugger-Fenster (E3c): die Sitzung abfragen und steuern (nur hier und im Hauptfenster), Quelltext lesen und färben, Haltepunkte über die Marken des Kerns,
/// Sprung in den Code (`text_oeffnen`), Aufträge an das Hauptfenster (Build, Starten, Debuggen)
const ERLAUBT_DEBUGGER: &[&str] = &[
    "fenster_an_haupt", "debug_state", "debug_cmd", "debug_frame", "debug_verlauf", "debug_werte", "debug_stop", "chips_info", "file_read", "syntax_color", "run_targets", "build_info",
    "text_oeffnen", "text_marken_alle", "text_zeile_lesen", "text_marke",
];
/// Daten-Ansichten (E4): Aufträge an das Hauptfenster; Hex liest Dateien (Dateiwahl, extern öffnen), Speicher rechnet aus dem letzten Build und springt in den Code, Register liest Chipdaten und Quelltext-Zugriffe
const ERLAUBT_HEX: &[&str] = &["fenster_an_haupt", "file_pick", "file_external", "hex_list", "hex_page", "hex_find"];
const ERLAUBT_SPEICHER: &[&str] = &["fenster_an_haupt", "speicher_info", "build_info", "text_oeffnen"];
const ERLAUBT_REGISTER: &[&str] = &["fenster_an_haupt", "regs_info", "regs_code", "regs_read"];
fn erlaubt_art(art: Art) -> &'static [&'static str] {
    match art { Art::Hilfe => ERLAUBT_HILFE, Art::Sprites | Art::Zeichensatz => ERLAUBT_BILD, Art::Kacheln => ERLAUBT_KACHELN, Art::Karten => ERLAUBT_KARTEN, Art::Bildschirm => ERLAUBT_BILDSCHIRM, Art::Palette => ERLAUBT_PALETTE, Art::Tracker => ERLAUBT_TRACKER, Art::Disk => ERLAUBT_DISK, Art::Code => ERLAUBT_CODE, Art::Debugger => ERLAUBT_DEBUGGER, Art::Hex => ERLAUBT_HEX, Art::Speicher => ERLAUBT_SPEICHER, Art::Register => ERLAUBT_REGISTER }
}

/// Darf das Fenster mit dieser Kennung den Befehl aufrufen? Das Hauptfenster alles, ein unbekanntes Zusatzfenster nichts
pub fn erlaubt(label: &str, cmd: &str) -> bool {
    if label == HAUPT { return true; }
    match Art::aus_label(label) {
        Some(art) => ERLAUBT_ALLE.contains(&cmd) || (art.ist_editor() && ERLAUBT_EDITOR.contains(&cmd)) || (art.ist_editor() && art != Art::Disk && ERLAUBT_EXPORT.contains(&cmd)) || erlaubt_art(art).contains(&cmd),
        None => false,
    }
}

/// Befehle, die in jedem Zusatzfenster selbst wirken
const IM_FENSTER: &[&str] = &["fenster_herausloesen", "fenster_einfuegen", "datei_schliessen"];
/// In der Hilfe: F1 und „Hilfe“
const IM_FENSTER_HILFE: &[&str] = &["hilfe", "hilfe_reiter"];
/// In den Editoren. Bauen und Starten stehen hier, weil das Fenster zuerst speichert und dann das Hauptfenster bauen lässt
const IM_FENSTER_EDITOR: &[&str] = &["speichern", "rueckgaengig", "wiederholen", "ausschneiden", "kopieren", "einfuegen", "alle_auswaehlen", "exportieren", "png_laden",
    "studio_vergroessern", "studio_verkleinern", "studio_einpassen", "studio_raster", "studio_zwiebel", "bauen", "bauen_aktiv", "starten", "starten_aktiv"];
/// Im Code-Fenster (E3a): alles, was einen Text-Reiter bedient. F5/F6/F7 stehen hier, weil das Fenster zuerst seine Reiter speichert und dann das Hauptfenster bauen lässt
const IM_FENSTER_CODE: &[&str] = &["speichern", "rueckgaengig", "wiederholen", "ausschneiden", "kopieren", "einfuegen", "alle_auswaehlen", "suchen", "ersetzen", "gehe_zu_zeile", "gehe_zu_definition",
    "haltepunkt_umschalten", "lesezeichen_umschalten", "naechstes_lesezeichen", "voriges_lesezeichen", "alles_falten", "alles_entfalten", "vervollstaendigen", "korrigieren", "hilfe_am_cursor", "hilfe",
    "zur_klammer", "leerzeichen_entfernen", "zeilen_sortieren", "kommentar_umschalten", "zeile_formatieren", "datei_formatieren", "zeilenende", "umbruch", "zyklen_anzeigen", "teilen",
    "reiter_andere_haelfte", "reiter_links", "reiter_rechts", "naechster_reiter", "voriger_reiter", "art_text", "art_asm", "art_basic", "neuer_reiter", "neue_notiz", "editor_schrift_groesser", "editor_schrift_kleiner",
    "naechstes_problem", "voriges_problem", "debug_hierher", "bauen", "bauen_aktiv", "starten", "starten_aktiv", "debuggen", "debuggen_aktiv",
    "md_umschalten", "md_fett", "md_kursiv", "md_code", "md_durchgestrichen", "md_link", "md_bild", "md_tiefer", "md_hoeher", "md_aufzaehlung", "md_nummerierung", "md_aufgaben", "md_zitat", "md_aufgabe", "md_tabelle", "md_ausrichten", "md_als",
    "register_uebernehmen"];
/// Im Debugger-Fenster (E3c): die Schritte der Sitzung und die Ansichten. Bauen, Starten und Debuggen stehen hier, weil das Fenster sie an das Hauptfenster reicht (ohne es nach vorn zu holen)
const IM_FENSTER_DEBUGGER: &[&str] = &["debug_weiter", "debug_pause", "debug_ueber", "debug_hinein", "debug_raus", "starten_ende", "debug_rueckblick", "debug_takte", "debug_rasterhalt",
    "bauen", "bauen_aktiv", "starten", "starten_aktiv", "debuggen", "debuggen_aktiv"];
/// Im Register-Fenster (E4): „Aus Quelltext lesen“ fragt das Hauptfenster nach der Auswahl (das Fenster selbst hat keinen Editor)
const IM_FENSTER_REGISTER: &[&str] = &["register_uebernehmen"];
/// Schritte und Ansichten der Debug-Sitzung: sie gehen an das Fenster, das die Sitzung abfragt (es kennt die Werte an der Zeile)
const DEBUG_SCHRITTE: &[&str] = &["debug_weiter", "debug_pause", "debug_ueber", "debug_hinein", "debug_raus", "starten_ende", "debug_rueckblick", "debug_takte", "debug_rasterhalt"];
/// Besitzt das Debugger-Fenster die Ansicht (es ist offen und bereit), gehen die Debug-Befehle aus jedem Fenster an dieses, ohne ein Fenster nach vorn zu holen (N7)
pub fn debug_ziel(id: &str, debugger_bereit: bool) -> Option<String> { (debugger_bereit && DEBUG_SCHRITTE.contains(&id)).then(|| Art::Debugger.label()) }
/// Soll ein Auftrag an das Hauptfenster es nach vorn holen? Nicht, wenn der Auftrag es nicht will (`vorn: false`), und nicht für „Debuggen“, solange das Debugger-Fenster
/// die Ansicht besitzt: die Sitzung zeigt sich dort, das Hauptfenster bleibt, wo es ist (N7)
pub fn haupt_vorholen(auftrag: &Value, debugger_bereit: bool) -> bool {
    auftrag["vorn"] != false && !(debugger_bereit && auftrag["befehl"].as_str().is_some_and(|b| b.starts_with("debuggen")))
}
fn im_fenster(art: Art, id: &str) -> bool {
    IM_FENSTER.contains(&id) || match art { Art::Code => IM_FENSTER_CODE.contains(&id), Art::Debugger => IM_FENSTER_DEBUGGER.contains(&id), Art::Register => IM_FENSTER_REGISTER.contains(&id), Art::Hex | Art::Speicher => false, a if a.ist_editor() => IM_FENSTER_EDITOR.contains(&id), _ => IM_FENSTER_HILFE.contains(&id) }
}
/// Bauen, Starten und Debuggen aus einem Zusatzfenster: das Fenster speichert zuerst das Seine, gebaut wird im Hauptfenster (Menü: Zustand des Hauptfensters)
fn baut(id: &str) -> bool { matches!(id, "bauen" | "bauen_aktiv" | "starten" | "starten_aktiv" | "debuggen" | "debuggen_aktiv") }
/// Befehle des Hauptfensters, die dort nichts zeigen, was du sofort bedienen musst: das Zusatzfenster behält den Fokus
const OHNE_VORHOLEN: &[&str] = &["zoom_plus", "zoom_minus", "zoom_null", "hell_dunkel", "hoher_kontrast", "bauen", "bauen_aktiv", "starten", "starten_aktiv", "alle_speichern", "starten_ende",
    "debug_weiter", "debug_pause", "debug_ueber", "debug_hinein", "debug_raus"];

/// Wohin ein Befehl geht
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ziel { pub an: String, /** das Hauptfenster vorher nach vorn holen */ pub nach_vorn: bool }

/// Menüleiste und Kürzel: welches Fenster führt den Befehl aus? `editor`: der Befehl braucht einen aktiven Editor.
/// `None`: nichts tun (ein Editor-Befehl darf nie aus einem Fenster ohne Editor in das Hauptfenster wirken).
pub fn befehlsziel(id: &str, editor: bool, fokus: &str) -> Option<Ziel> {
    let haupt = |nach_vorn| Some(Ziel { an: HAUPT.into(), nach_vorn });
    let Some(art) = Art::aus_label(fokus) else { return haupt(false) };
    if im_fenster(art, id) { return Some(Ziel { an: fokus.into(), nach_vorn: false }); }
    if editor { return None; }
    haupt(!OHNE_VORHOLEN.contains(&id))
}

/// Ist der Menüeintrag beim Fokus auf einem Zusatzfenster wählbar? `haupt`: wählbar nach dem Zustand des Hauptfensters
pub fn menue_frei(id: &str, editor: bool, fokus: &str, haupt: bool) -> bool {
    let Some(art) = Art::aus_label(fokus) else { return haupt };
    // Bauen und Starten brauchen auch aus dem Editorfenster ein Projekt: dafür gilt der Zustand des Hauptfensters
    if im_fenster(art, id) && !baut(id) { return true; }
    !editor && haupt
}

#[derive(Default)]
struct Offen { bereit: bool }

/// Das Buch (im Kern hinter einem Mutex; Sperren kurz halten, nie während eines Fensteraufrufs)
#[derive(Default)]
pub struct Buch {
    offen: BTreeMap<Art, Offen>,
    /// zuletzt bekannter Stand je Art (Übergabepaket der Oberfläche); bleibt nach dem Schließen erhalten
    stand: BTreeMap<Art, Value>,
    /// Dokument im Kern, das dem Zusatzfenster der Art gehört
    docs: BTreeMap<Art, u64>,
    /// Fenster, die beim Projektwechsel mit ungespeicherten Änderungen stehen geblieben sind: ihre Datei gehört nicht zum neuen Projekt
    pub geblieben: BTreeSet<Art>,
    fokus: String,
    /// Lage des Hauptfensters, die die Zusatzfenster brauchen (Zielsystem, Art des aktiven Reiters, abgeschaltete Editoren)
    pub kontext: Value,
    /// gemeinsame Darstellung (Farbschema, Zoom)
    pub design: Value,
    /// Besitz der Text-Reiter, Übergaben, Marken, Zwischenkopie (E3a)
    pub texte: crate::textbesitz::Texte,
    /// Aufträge „Datei öffnen“ an das Code-Fenster, solange es noch nicht bereit ist
    pub code_auftraege: Vec<Value>,
    /// Kurzzustand der Debug-Sitzung, zuletzt gemeldet (E3c; `debugfenster.rs`)
    pub debug_stand: Value,
    /// Haltepunkte, die die Sitzung zuletzt sicher bekommen hat (nicht während des Starts: dort ignoriert sie sie); nur der Abgleich bei jeder Abfrage braucht das
    pub bps_stand: Value,
    /// Werte an den Quelltextzeilen und Zugriffe der selbst gegangenen Schritte (`{ werte, zugriffe }`): sie gehören zur Sitzung, nicht zu einem Fenster; `null`: keine (E3-Nachbesserung, `debugfenster.rs`)
    pub schrittwerte: Value,
}

impl Buch {
    /// Vor dem Bauen: merkt das Übergabepaket. `true`, wenn es das Fenster noch nicht gibt
    pub fn oeffnen(&mut self, art: Art, stand: Option<Value>) -> bool {
        if let Some(id) = stand.as_ref().and_then(|s| s["docId"].as_u64()) { self.docs.insert(art, id); }
        if let Some(s) = stand.filter(|s| !s.is_null()) { self.stand.insert(art, s); }
        let neu = !self.offen.contains_key(&art);
        self.offen.entry(art).or_default();
        neu
    }
    /// Das neue Fenster hat alles übernommen; liefert das Übergabepaket. `None`: die Art ist nicht (mehr) offen
    pub fn bereit(&mut self, art: Art) -> Option<Value> {
        self.offen.get_mut(&art)?.bereit = true;
        Some(self.stand.get(&art).cloned().unwrap_or(Value::Null))
    }
    /// Spiegel des Fensterstands (damit beim Schließen nichts verloren geht)
    pub fn merke(&mut self, art: Art, stand: Value) { if self.offen.contains_key(&art) && !stand.is_null() { self.stand.insert(art, stand); } }
    /// Fenster weg (Knopf, „Ins Hauptfenster“, Fehler beim Bauen); liefert den letzten Stand. `None`: war nicht offen
    pub fn schliessen(&mut self, art: Art) -> Option<Value> {
        self.offen.remove(&art)?;
        self.docs.remove(&art);
        if self.fokus == art.label() { self.fokus = HAUPT.into(); }
        Some(self.stand.get(&art).cloned().unwrap_or(Value::Null))
    }
    pub fn dokument(&self, art: Art) -> Option<u64> { self.docs.get(&art).copied() }
    /// Zuletzt gespiegelter Stand der Art (Daten-Ansichten: die Datei, die Hex zeigt)
    pub fn stand_von(&self, art: Art) -> Option<&Value> { self.stand.get(&art) }
    /// Das Zusatzfenster hat ein Dokument geöffnet (nur solange es offen ist)
    pub fn dokument_setzen(&mut self, art: Art, id: u64) { if self.offen.contains_key(&art) { self.docs.insert(art, id); } }
    /// Dokument geschlossen oder verworfen
    pub fn dokument_weg(&mut self, id: u64) { self.docs.retain(|_, d| *d != id); }
    /// Welchem Zusatzfenster gehört das Dokument?
    pub fn besitzer(&self, id: u64) -> Option<Art> { self.docs.iter().find(|(_, d)| **d == id).map(|x| *x.0) }
    /// Auftrag an ein Fenster, das noch nicht „bereit“ ist: er reist im Übergabepaket mit
    pub fn auftrag_merken(&mut self, art: Art, auftrag: Value) {
        if !self.offen.contains_key(&art) { return; }
        let s = self.stand.entry(art).or_insert_with(|| serde_json::json!({}));
        if let Some(o) = s.as_object_mut() { o.insert("auftrag".into(), auftrag); }
    }
    pub fn ist_offen(&self, art: Art) -> bool { self.offen.contains_key(&art) }
    pub fn ist_bereit(&self, art: Art) -> bool { self.offen.get(&art).is_some_and(|o| o.bereit) }
    pub fn offene(&self) -> Vec<Art> { self.offen.keys().copied().collect() }
    pub fn fokussiert(&mut self, label: &str) { self.fokus = label.into(); }
    pub fn fokus(&self) -> &str { if self.fokus.is_empty() { HAUPT } else { &self.fokus } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test] fn kennung_und_label_passen_zusammen() {
        for a in Art::ALLE { assert_eq!(Art::aus_kennung(a.kennung()), Some(a)); assert_eq!(Art::aus_label(&a.label()), Some(a)); assert!(a.label().starts_with(VORSILBE)); assert!(a.standard().0 >= a.mindest().0 && a.standard().1 >= a.mindest().1); }
        assert_eq!(Art::aus_label(HAUPT), None); assert_eq!(Art::aus_label("fenster-anderes"), None);
    }
    #[test] fn uebergabe_in_zwei_schritten_und_stand_bleibt_erhalten() {
        let mut b = Buch::default();
        assert!(b.oeffnen(Art::Hilfe, Some(json!({ "doc": "a" }))) && b.ist_offen(Art::Hilfe) && !b.ist_bereit(Art::Hilfe), "offen, aber noch nicht übernommen");
        assert!(!b.oeffnen(Art::Hilfe, None), "je Art ein Fenster");
        assert_eq!(b.bereit(Art::Hilfe), Some(json!({ "doc": "a" }))); assert!(b.ist_bereit(Art::Hilfe));
        b.merke(Art::Hilfe, json!({ "doc": "b" })); b.merke(Art::Hilfe, Value::Null);
        assert_eq!(b.schliessen(Art::Hilfe), Some(json!({ "doc": "b" }))); assert_eq!(b.schliessen(Art::Hilfe), None, "zweimal schließen schadet nicht");
        assert_eq!(b.bereit(Art::Hilfe), None, "ein verspätetes „bereit“ öffnet nichts");
        b.merke(Art::Hilfe, json!({ "doc": "c" })); b.oeffnen(Art::Hilfe, None);
        assert_eq!(b.bereit(Art::Hilfe), Some(json!({ "doc": "b" })), "ohne neues Paket gilt der letzte Stand; Spiegel eines geschlossenen Fensters zählt nicht");
    }
    #[test] fn fokus_faellt_beim_schliessen_auf_das_hauptfenster() {
        let mut b = Buch::default(); assert_eq!(b.fokus(), HAUPT);
        b.oeffnen(Art::Hilfe, None); b.fokussiert(&Art::Hilfe.label()); assert_eq!(b.fokus(), "fenster-hilfe");
        b.schliessen(Art::Hilfe); assert_eq!(b.fokus(), HAUPT);
    }
    #[test] fn befehle_gehen_an_das_richtige_fenster() {
        let h = "fenster-hilfe";
        assert_eq!(befehlsziel("speichern", true, HAUPT), Some(Ziel { an: HAUPT.into(), nach_vorn: false }));
        assert_eq!(befehlsziel("hilfe", false, h), Some(Ziel { an: h.into(), nach_vorn: false }), "F1 wirkt im Hilfefenster");
        assert_eq!(befehlsziel("datei_schliessen", true, h), Some(Ziel { an: h.into(), nach_vorn: false }), "Cmd+W schließt das Zusatzfenster, keinen Reiter im Hauptfenster");
        assert_eq!(befehlsziel("rueckgaengig", true, h), None, "Editor-Befehle wirken nie aus dem Hilfefenster in den Code");
        assert_eq!(befehlsziel("bauen", false, h), Some(Ziel { an: HAUPT.into(), nach_vorn: false }));
        for id in ["beenden", "einstellungen", "palette", "projekt_neu"] { assert_eq!(befehlsziel(id, false, h), Some(Ziel { an: HAUPT.into(), nach_vorn: true }), "{id} braucht das Hauptfenster vorn"); }
    }
    #[test] fn menue_zustand_je_fokus() {
        let h = "fenster-hilfe";
        assert!(menue_frei("speichern", true, HAUPT, true) && !menue_frei("speichern", true, HAUPT, false));
        assert!(!menue_frei("speichern", true, h, true) && menue_frei("datei_schliessen", true, h, false));
        assert!(menue_frei("bauen", false, h, true) && !menue_frei("bauen", false, h, false), "ohne Projekt bleibt Build aus");
    }
    #[test] fn dokumente_gehoeren_genau_dem_offenen_fenster() {
        let mut b = Buch::default();
        b.dokument_setzen(Art::Sprites, 3); assert_eq!(b.dokument(Art::Sprites), None, "ohne Fenster kein Besitz");
        b.oeffnen(Art::Sprites, Some(json!({ "docId": 7, "rel": "a.vcsprite" })));
        assert_eq!((b.dokument(Art::Sprites), b.besitzer(7)), (Some(7), Some(Art::Sprites)));
        b.dokument_setzen(Art::Sprites, 8); b.dokument_weg(7); assert_eq!(b.dokument(Art::Sprites), Some(8), "das alte Dokument schließen nimmt das neue nicht mit");
        b.dokument_weg(8); assert_eq!(b.dokument(Art::Sprites), None);
        b.dokument_setzen(Art::Sprites, 9); b.schliessen(Art::Sprites); assert_eq!(b.besitzer(9), None);
        b.oeffnen(Art::Sprites, None); assert_eq!(b.dokument(Art::Sprites), None, "ein gemerkter Stand bringt keine alte Dokumentnummer zurück");
    }
    #[test] fn auftrag_vor_bereit_reist_mit() {
        let mut b = Buch::default(); b.auftrag_merken(Art::Sprites, json!({ "rel": "x" }));
        b.oeffnen(Art::Sprites, None); b.auftrag_merken(Art::Sprites, json!({ "rel": "b.vcsprite" }));
        assert_eq!(b.bereit(Art::Sprites), Some(json!({ "auftrag": { "rel": "b.vcsprite" } })));
    }
    #[test] fn editorfenster_bedienen_ihr_dokument_selbst() {
        let f = "fenster-sprites";
        for id in ["speichern", "rueckgaengig", "kopieren", "exportieren", "bauen"] { assert_eq!(befehlsziel(id, id != "bauen", f), Some(Ziel { an: f.into(), nach_vorn: false }), "{id}"); }
        assert_eq!(befehlsziel("zeile_formatieren", true, f), None, "Code-Befehle wirken nicht aus dem Editorfenster");
        assert_eq!(befehlsziel("hilfe", false, f), Some(Ziel { an: HAUPT.into(), nach_vorn: true }));
        assert_eq!(befehlsziel("alle_speichern", false, f), Some(Ziel { an: HAUPT.into(), nach_vorn: false }));
        for id in ["bauen", "bauen_aktiv", "starten", "starten_aktiv"] { assert_eq!(befehlsziel(id, false, "fenster-hilfe"), Some(Ziel { an: HAUPT.into(), nach_vorn: false }), "{id}: Bauen holt das Hauptfenster nicht nach vorn"); }
        // „Alle speichern“ aus jedem Fenster: immer im Hauptfenster (es kennt alle Dateien) und im Menü wählbar
        for art in Art::ALLE { let l = art.label(); assert_eq!(befehlsziel("alle_speichern", false, &l).map(|z| z.an).as_deref(), Some(HAUPT)); assert!(menue_frei("alle_speichern", false, &l, true)); }
        assert!(menue_frei("rueckgaengig", true, f, false) && !menue_frei("bauen", false, f, false) && menue_frei("bauen", false, f, true));
    }
    #[test] fn code_fenster_bedient_seine_reiter_selbst() {
        let f = "fenster-code"; let im = |id| Some(Ziel { an: f.into(), nach_vorn: false });
        for id in ["speichern", "suchen", "haltepunkt_umschalten", "datei_schliessen", "rueckgaengig", "bauen", "starten", "debuggen", "bauen_aktiv", "fenster_herausloesen"] { assert_eq!(befehlsziel(id, id != "bauen" && id != "starten" && id != "debuggen" && id != "fenster_herausloesen", f), im(id), "{id}"); }
        assert_eq!(befehlsziel("alle_speichern", false, f), Some(Ziel { an: HAUPT.into(), nach_vorn: false }), "„Alle speichern“ kennt das Hauptfenster (es fragt das Code-Fenster mit)");
        assert_eq!(befehlsziel("einstellungen", false, f), Some(Ziel { an: HAUPT.into(), nach_vorn: true }));
        for id in ["debug_weiter", "debug_ueber", "debug_hinein", "debug_raus", "debug_pause"] { assert_eq!(befehlsziel(id, false, f), Some(Ziel { an: HAUPT.into(), nach_vorn: false }), "{id}: du bleibst im Code und siehst die Zeile weiterwandern"); }
        assert_eq!(befehlsziel("png_laden", true, f), None, "Medien-Befehle wirken nicht aus dem Code-Fenster");
        assert!(menue_frei("speichern", true, f, false) && menue_frei("bauen", false, f, true) && !menue_frei("bauen", false, f, false) && !menue_frei("png_laden", true, f, true));
        assert!(erlaubt(f, "file_write") && erlaubt(f, "doc_change") && erlaubt(f, "text_uebergabe") && erlaubt(f, "fenster_befehl"));
        for c in ["app_quit", "file_delete", "project_open", "run_start", "fenster_oeffnen", "fenster_speichern_alle", "text_spiegel_lesen", "pixel_apply"] { assert!(!erlaubt(f, c), "{c}"); }
        assert!(!erlaubt("fenster-sprites", "file_write") && !erlaubt("fenster-hilfe", "text_uebergabe"), "andere Arten dürfen keinen Text schreiben");
        assert_eq!((Art::Code.mindest(), Art::Code.standard(), Art::Code.ist_editor()), ((480, 360), (900, 700), false));
        assert_eq!(Art::aus_label("fenster-code"), Some(Art::Code));
    }
    #[test] fn debugger_fenster_bedient_die_sitzung_selbst_und_reicht_den_build_weiter() {
        let f = "fenster-debugger"; let im = || Some(Ziel { an: f.into(), nach_vorn: false });
        for id in ["debug_ueber", "debug_hinein", "debug_raus", "debug_weiter", "debug_pause", "starten_ende", "debug_rueckblick", "debug_takte", "debug_rasterhalt", "bauen", "starten", "debuggen", "debuggen_aktiv", "datei_schliessen", "fenster_einfuegen"] { assert_eq!(befehlsziel(id, false, f), im(), "{id}"); }
        assert_eq!(befehlsziel("debug_hierher", true, f), None, "der Cursor liegt im Code, nicht im Debugger");
        assert_eq!(befehlsziel("einstellungen", false, f), Some(Ziel { an: HAUPT.into(), nach_vorn: true }));
        assert_eq!(befehlsziel("alle_speichern", false, f), Some(Ziel { an: HAUPT.into(), nach_vorn: false }));
        assert!(menue_frei("debug_ueber", false, f, false) && menue_frei("bauen", false, f, true) && !menue_frei("bauen", false, f, false), "Bauen braucht ein Projekt im Hauptfenster");
        assert!(erlaubt(f, "debug_state") && erlaubt(f, "debug_cmd") && erlaubt(f, "text_marke") && erlaubt(f, "fenster_an_haupt") && erlaubt(f, "run_targets"));
        for c in ["debug_start", "debug_start_test", "file_write", "app_quit", "run_start", "build_start", "text_marken", "text_uebergabe", "fenster_oeffnen", "pixel_apply"] { assert!(!erlaubt(f, c), "{c}: Starten und Schreiben bleiben dem Hauptfenster"); }
        assert!(erlaubt(f, "debug_werte") && erlaubt(HAUPT, "debug_werte") && !erlaubt("fenster-code", "debug_werte") && !erlaubt("fenster-hilfe", "debug_werte"), "Schrittwerte der Sitzung: Haupt- und Debugger-Fenster");
        assert_eq!(befehlsziel("register_uebernehmen", true, "fenster-code"), Some(Ziel { an: "fenster-code".into(), nach_vorn: false }), "„Aus Quelltext lesen“ wirkt im Code-Fenster (es reicht die Auswahl an das Hauptfenster)");
        assert_eq!(befehlsziel("register_uebernehmen", true, "fenster-debugger"), None);
        assert!(!erlaubt("fenster-code", "debug_state") && !erlaubt("fenster-sprites", "debug_cmd") && !erlaubt("fenster-hilfe", "debug_state"), "nur Hauptfenster und Debugger-Fenster fragen die Sitzung ab");
        assert_eq!((Art::Debugger.mindest(), Art::Debugger.ist_editor(), Art::aus_label(f)), ((900, 600), false, Some(Art::Debugger)));
    }
    #[test] fn debug_befehle_gehen_an_den_besitzer_der_ansicht_ohne_vorholen() {
        assert_eq!(debug_ziel("debug_ueber", true).as_deref(), Some("fenster-debugger"));
        assert_eq!(debug_ziel("debug_ueber", false), None, "ohne Debugger-Fenster wirken sie im Hauptfenster");
        for id in ["debuggen", "bauen", "debug_hierher", "speichern"] { assert_eq!(debug_ziel(id, true), None, "{id}"); }
        // Debuggen aus einem Fenster holt das Hauptfenster nicht nach vorn, solange das Debugger-Fenster die Ansicht hat
        assert!(haupt_vorholen(&json!({ "befehl": "debuggen" }), false) && !haupt_vorholen(&json!({ "befehl": "debuggen" }), true) && !haupt_vorholen(&json!({ "befehl": "debuggen_aktiv" }), true));
        assert!(haupt_vorholen(&json!({ "befehl": "bauen" }), true) && haupt_vorholen(&json!({ "oeffnen": "a.asm" }), true) && !haupt_vorholen(&json!({ "befehl": "bauen", "vorn": false }), false));
    }
    #[test] fn daten_ansichten_sind_fenster_ohne_dokument() {
        for (a, k) in [(Art::Hex, "hex"), (Art::Speicher, "speicher"), (Art::Register, "register")] {
            assert_eq!((a.kennung(), a.mindest(), a.ist_editor(), a.ist_ansicht(), Art::aus_label(&a.label())), (k, (640, 480), false, true, Some(a)));
            assert!(a.standard().0 >= 640 && a.standard().1 >= 480);
            let f = a.label();
            for id in ["fenster_herausloesen", "fenster_einfuegen", "datei_schliessen"] { assert_eq!(befehlsziel(id, false, &f), Some(Ziel { an: f.clone(), nach_vorn: false }), "{k} {id}"); }
            assert_eq!(befehlsziel("rueckgaengig", true, &f), None, "{k}: Editor-Befehle wirken nie aus einer Daten-Ansicht in den Code");
            assert_eq!(befehlsziel("bauen", false, &f), Some(Ziel { an: HAUPT.into(), nach_vorn: false }), "{k}: Build läuft im Hauptfenster, ohne es nach vorn zu holen");
            assert_eq!(befehlsziel("einstellungen", false, &f), Some(Ziel { an: HAUPT.into(), nach_vorn: true }));
            assert!(erlaubt(&f, "fenster_an_haupt") && erlaubt(&f, "fenster_befehl") && !erlaubt(&f, "file_write") && !erlaubt(&f, "pixel_apply") && !erlaubt(&f, "debug_cmd") && !erlaubt(&f, "app_quit"), "{k}");
            assert!(!a.ist_editor() && !erlaubt(&f, "tree_reload") && !erlaubt(&f, "export_run"), "{k}: keine Rechte eines Medien-Editors");
        }
        assert!(erlaubt("fenster-hex", "hex_page") && !erlaubt("fenster-hex", "speicher_info") && !erlaubt("fenster-hex", "regs_info"));
        assert!(erlaubt("fenster-speicher", "speicher_info") && erlaubt("fenster-speicher", "text_oeffnen") && !erlaubt("fenster-speicher", "hex_page"));
        assert!(erlaubt("fenster-register", "regs_code") && erlaubt("fenster-register", "regs_read") && !erlaubt("fenster-register", "speicher_info") && !erlaubt("fenster-register", "text_oeffnen"));
        assert!(!erlaubt("fenster-sprites", "hex_page") && !erlaubt("fenster-code", "regs_code") && !erlaubt("fenster-debugger", "speicher_info"));
        // „Aus Quelltext lesen“ im Register-Fenster: das Fenster fragt das Hauptfenster; in Hex und Speicher gibt es den Befehl nicht
        assert_eq!(befehlsziel("register_uebernehmen", true, "fenster-register"), Some(Ziel { an: "fenster-register".into(), nach_vorn: false }));
        assert_eq!(befehlsziel("register_uebernehmen", true, "fenster-hex"), None);
        assert!(menue_frei("register_uebernehmen", true, "fenster-register", false) && !menue_frei("register_uebernehmen", true, "fenster-hex", true));
        assert!(!Art::Sprites.ist_ansicht() && !Art::Debugger.ist_ansicht() && Art::Disk.ist_editor());
    }
    #[test] fn stand_einer_daten_ansicht_wird_gespiegelt_und_geht_mit_dem_fenster() {
        let mut b = Buch::default();
        b.oeffnen(Art::Hex, Some(json!({ "hex": { "rel": "a.prg" } })));
        assert_eq!(b.stand_von(Art::Hex), Some(&json!({ "hex": { "rel": "a.prg" } })));
        b.merke(Art::Hex, json!({ "hex": { "rel": "b.prg" } }));
        assert_eq!(b.schliessen(Art::Hex), Some(json!({ "hex": { "rel": "b.prg" } })), "beim Schließen kehrt der letzte Stand ins Hauptfenster zurück");
        assert_eq!(b.dokument(Art::Hex), None);
    }
    #[test] fn editorfenster_duerfen_nur_ihren_editor() {
        let f = "fenster-sprites";
        for c in ["pixel_apply", "fenster_an_haupt", "tree_reload", "file_pick"] { assert!(erlaubt(f, c), "{c}"); }
        for c in ["app_quit", "file_write", "file_delete", "project_open", "settings_save", "run_start", "fenster_oeffnen", "fenster_speichern", "fenster_verwerfen", "help_open"] { assert!(!erlaubt(f, c), "{c}"); }
        assert!(!erlaubt("fenster-hilfe", "pixel_apply") && !erlaubt("fenster-hilfe", "fenster_an_haupt"));
        assert!(!erlaubt("fenster-palette", "disk_apply") && !erlaubt("fenster-disk", "pixel_apply") && erlaubt("fenster-tracker", "audio_poll"));
        for a in Art::ALLE { assert_eq!(Art::aus_label(&a.label()), Some(a)); }
    }
    #[test] fn zusatzfenster_haben_wenig_rechte() {
        assert!(erlaubt(HAUPT, "app_quit") && erlaubt("fenster-hilfe", "help_open") && erlaubt("fenster-hilfe", "fenster_befehl"));
        for c in ["app_quit", "file_write", "file_delete", "project_open", "settings_save", "run_start", "fenster_oeffnen"] { assert!(!erlaubt("fenster-hilfe", c), "{c}"); }
        assert!(!erlaubt("fenster-unbekannt", "help_open"));
    }
    /// Jeder erlaubte Befehl existiert im Kern
    #[test] fn erlaubte_befehle_gibt_es() { for c in ERLAUBT_ALLE.iter().chain(ERLAUBT_EDITOR).chain(ERLAUBT_EXPORT).chain(Art::ALLE.into_iter().flat_map(erlaubt_art)) { assert!(crate::cmds::BEFEHLE.contains(c), "{c}"); } }
}
