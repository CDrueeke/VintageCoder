// SPDX-License-Identifier: GPL-3.0-or-later
//! Besitz der Text-Reiter (dev#116, E3a): Es gibt zwei Gefäße für Text, das Dokumentenfeld des Hauptfensters (`main`) und das Code-Fenster
//! (`fenster-code`). Jede Textdatei gehört genau einem Gefäß. Das Buch führt die Tabelle „Datei → Gefäß“, die Übergaben zwischen den Gefäßen
//! (zwei Schritte wie bei den Editoren: erst wenn das Ziel „übernommen“ meldet, gibt die Quelle den Reiter ab), die Marken (Haltepunkte, Lesezeichen)
//! und die Ausführungszeile des Debuggers sowie die Zwischenkopie ungespeicherten Textes je Gefäß (Absturzsicherung).
//! Reine Buchführung ohne Tauri, darum vollständig prüfbar.
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

/// Kennung des Hauptfensters (Gefäß 1)
pub const HAUPT: &str = "main";
/// Kennung des Code-Fensters (Gefäß 2)
pub const CODE: &str = "fenster-code";

/// Ist das ein Gefäß für Text-Reiter?
pub fn ist_gefaess(label: &str) -> bool { label == HAUPT || label == CODE }
/// Das andere Gefäß
pub fn anderes(label: &str) -> &'static str { if label == CODE { HAUPT } else { CODE } }

/// Ein Reiter, der gerade von einem Gefäß ins andere zieht
#[derive(Clone, Debug, PartialEq)]
pub struct Unterwegs { pub von: String, pub nach: String, pub paket: Value }

/// Ziel einer Öffnung: wohin die Datei gehört und ob der Besitz schon feststand
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ziel { pub gefaess: String, pub bekannt: bool }

#[derive(Default)]
pub struct Texte {
    /// Datei (im Projekt relativ) → Gefäß
    besitz: BTreeMap<String, String>,
    unterwegs: BTreeMap<String, Unterwegs>,
    /// Gefäß, in dem zuletzt ein Reiter aktiv war (N1)
    zuletzt: String,
    /// Marken je Datei: `{ breakpoints: [{line, text}], bookmarks: [...] }`
    marken: BTreeMap<String, Value>,
    /// Ausführungszeile des Debuggers: (Datei, Zeile ab 1)
    zeile: Option<(String, u64)>,
    /// Zwischenkopie je Gefäß: ungespeicherter Text (Datei, Text, Art, Zeilenende …)
    spiegel: BTreeMap<String, Vec<Value>>,
}

impl Texte {
    /// Das Gefäß meldet alle seine Dateien (ohne unbenannte und Systemreiter). Dateien, die schon dem anderen Gefäß gehören oder gerade unterwegs
    /// sind, bleiben dort; sie werden zurückgegeben (der Melder hat dann eine Datei doppelt, was nie vorkommen soll)
    pub fn melden(&mut self, gefaess: &str, rels: &[String]) -> Vec<String> {
        let mut doppelt = vec![];
        let neu: BTreeSet<&String> = rels.iter().collect();
        self.besitz.retain(|rel, g| g != gefaess || neu.contains(rel) || self.unterwegs.contains_key(rel));
        for rel in rels {
            if self.unterwegs.contains_key(rel) { continue; }
            match self.besitz.get(rel) { Some(g) if g != gefaess => doppelt.push(rel.clone()), _ => { self.besitz.insert(rel.clone(), gefaess.to_string()); } }
        }
        doppelt
    }
    pub fn besitzer(&self, rel: &str) -> Option<&str> { self.besitz.get(rel).map(String::as_str) }
    pub fn dateien_von(&self, gefaess: &str) -> Vec<String> { self.besitz.iter().filter(|(_, g)| *g == gefaess).map(|(r, _)| r.clone()).collect() }
    /// Datei im Baum umbenannt oder verschoben (Besitz, Marken und Zeile ziehen mit)
    pub fn umbenannt(&mut self, alt: &str, neu: &str) {
        if let Some(g) = self.besitz.remove(alt) { self.besitz.insert(neu.to_string(), g); }
        if let Some(m) = self.marken.remove(alt) { self.marken.insert(neu.to_string(), m); }
        if let Some(u) = self.unterwegs.remove(alt) { self.unterwegs.insert(neu.to_string(), u); }
        if let Some((r, l)) = &self.zeile { if r == alt { self.zeile = Some((neu.to_string(), *l)); } }
    }
    /// Datei gelöscht
    pub fn geloescht(&mut self, rel: &str) { self.besitz.remove(rel); self.marken.remove(rel); self.unterwegs.remove(rel); }
    /// Projektwechsel: nichts gehört mehr jemandem
    pub fn leeren(&mut self) { self.besitz.clear(); self.unterwegs.clear(); self.marken.clear(); self.zeile = None; self.spiegel.clear(); }

    /// Zuletzt aktives Gefäß merken (Reiter aktiviert, Fenster fokussiert)
    pub fn aktiv(&mut self, gefaess: &str) { if ist_gefaess(gefaess) { self.zuletzt = gefaess.to_string(); } }
    pub fn zuletzt(&self) -> &str { if self.zuletzt.is_empty() { HAUPT } else { &self.zuletzt } }

    /// Wohin gehört eine Datei, die `von` öffnen will (N1)? Hat sie einen Besitzer, dorthin. Sonst in das Gefäß, in dem zuletzt ein Reiter aktiv war,
    /// solange es das Code-Fenster gibt (`code_offen`); ohne Code-Fenster immer ins Hauptfenster
    pub fn ziel(&self, rel: &str, code_offen: bool) -> Ziel {
        if let Some(u) = self.unterwegs.get(rel) { return Ziel { gefaess: u.nach.clone(), bekannt: true }; }
        if let Some(g) = self.besitz.get(rel) { return Ziel { gefaess: g.clone(), bekannt: true }; }
        Ziel { gefaess: if code_offen && self.zuletzt() == CODE { CODE.into() } else { HAUPT.into() }, bekannt: false }
    }

    /// Übergabe beginnt: ab jetzt gehört die Datei dem Ziel. Fehler: nicht dem Absender, schon unterwegs oder gleiches Gefäß
    pub fn beginnen(&mut self, rel: &str, von: &str, nach: &str, paket: Value) -> Result<(), &'static str> {
        if !ist_gefaess(von) || !ist_gefaess(nach) || von == nach { return Err("op-ungueltig"); }
        if self.unterwegs.contains_key(rel) { return Err("fenster-reiter-unterwegs"); }
        if self.besitz.get(rel).is_some_and(|g| g != von) { return Err("fenster-reiter-fremd"); }
        self.besitz.insert(rel.to_string(), nach.to_string());
        self.unterwegs.insert(rel.to_string(), Unterwegs { von: von.into(), nach: nach.into(), paket });
        Ok(())
    }
    /// Das Ziel meldet „übernommen“ (`ok`) oder „geht nicht“: dann gehört die Datei wieder der Quelle. Liefert die Übergabe
    pub fn beenden(&mut self, rel: &str, ok: bool) -> Option<Unterwegs> {
        let u = self.unterwegs.remove(rel)?;
        if !ok { self.besitz.insert(rel.to_string(), u.von.clone()); }
        Some(u)
    }
    /// Pakete, die auf das Ziel warten (es ist noch nicht bereit oder hat sie noch nicht übernommen)
    pub fn pakete_fuer(&self, nach: &str) -> Vec<(String, Value)> { self.unterwegs.iter().filter(|(_, u)| u.nach == nach).map(|(r, u)| (r.clone(), u.paket.clone())).collect() }
    pub fn ist_unterwegs(&self, rel: &str) -> bool { self.unterwegs.contains_key(rel) }
    pub fn unterwegs_nach(&self, nach: &str) -> usize { self.unterwegs.values().filter(|u| u.nach == nach).count() }
    /// Ein Gefäß fällt weg (Fenster geschlossen oder gestürzt): seine Dateien haben keinen Besitzer mehr, Übergaben an es scheitern (zurück an die Quelle)
    pub fn gefaess_weg(&mut self, gefaess: &str) -> Vec<(String, Unterwegs)> {
        self.besitz.retain(|_, g| g != gefaess);
        let betroffen: Vec<String> = self.unterwegs.iter().filter(|(_, u)| u.nach == gefaess).map(|(r, _)| r.clone()).collect();
        betroffen.into_iter().filter_map(|r| { let u = self.beenden(&r, false)?; Some((r, u)) }).collect()
    }

    // -- Marken und Ausführungszeile ------------------------------------------------------------------------------------------------------
    pub fn marken_setzen(&mut self, rel: &str, breakpoints: Value, bookmarks: Value) {
        let leer = |v: &Value| v.as_array().is_none_or(Vec::is_empty);
        if leer(&breakpoints) && leer(&bookmarks) { self.marken.remove(rel); } else { self.marken.insert(rel.to_string(), json!({ "breakpoints": breakpoints, "bookmarks": bookmarks })); }
    }
    pub fn marken(&self, rel: &str) -> Option<&Value> { self.marken.get(rel) }
    /// Darf `von` die Marken von `rel` melden? Der Besitzer ja; sonst niemand, solange die Datei einen Besitzer hat (ein Reiter, der eben umgezogen ist,
    /// meldet sonst „keine Marken“ und löscht die des neuen Besitzers). Dateien ohne Besitzer (Reiter geschlossen, Marken gemerkt) nimmt jeder an
    pub fn marken_erlaubt(&self, rel: &str, von: &str) -> bool { self.besitz.get(rel).is_none_or(|g| g == von) }
    /// Haltepunkte aller Dateien als `{ rel: [Zeile ab 1] }` (Quelle für die Debug-Sitzung; der Kern ist die Wahrheit, E3c)
    pub fn haltepunkte(&self) -> Value {
        let mut o = serde_json::Map::new();
        for (rel, m) in &self.marken {
            let z: Vec<Value> = m["breakpoints"].as_array().map(|a| a.iter().filter_map(|x| x.as_u64().or_else(|| x["line"].as_u64())).map(|n| json!(n)).collect()).unwrap_or_default();
            if !z.is_empty() { o.insert(rel.clone(), Value::Array(z)); }
        }
        Value::Object(o)
    }
    /// Haltepunkt einer Zeile setzen (`an`), löschen oder (ohne Angabe) umschalten. `None`: die Datei ist dem Kern unbekannt (kein Besitzer, keine Marken)
    pub fn haltepunkt_aendern(&mut self, rel: &str, line: u64, an: Option<bool>) -> Option<Value> {
        if !self.besitz.contains_key(rel) && !self.marken.contains_key(rel) { return None; }
        let alt = self.marken.get(rel).cloned().unwrap_or_else(|| json!({ "breakpoints": [], "bookmarks": [] }));
        let zeile = |x: &Value| x.as_u64().or_else(|| x["line"].as_u64());
        let mut bps: Vec<Value> = alt["breakpoints"].as_array().cloned().unwrap_or_default();
        let da = bps.iter().any(|x| zeile(x) == Some(line));
        let soll = an.unwrap_or(!da);
        if soll && !da { bps.push(json!(line)); bps.sort_by_key(|x| zeile(x).unwrap_or(0)); } else if !soll && da { bps.retain(|x| zeile(x) != Some(line)); }
        let marken = json!({ "breakpoints": bps, "bookmarks": alt["bookmarks"].clone() });
        self.marken_setzen(rel, marken["breakpoints"].clone(), marken["bookmarks"].clone());
        Some(marken)
    }
    /// Marken aller Dateien, die `gefaess` besitzt (ein neues Fenster holt sie)
    pub fn marken_von(&self, gefaess: &str) -> BTreeMap<String, Value> { self.marken.iter().filter(|(r, _)| self.besitz.get(*r).is_some_and(|g| g == gefaess)).map(|(r, m)| (r.clone(), m.clone())).collect() }
    pub fn alle_marken(&self) -> &BTreeMap<String, Value> { &self.marken }
    pub fn zeile_setzen(&mut self, z: Option<(String, u64)>) { self.zeile = z; }
    pub fn zeile(&self) -> Option<&(String, u64)> { self.zeile.as_ref() }

    // -- Zwischenkopie (Absturzsicherung) -------------------------------------------------------------------------------------------------
    pub fn spiegel_setzen(&mut self, gefaess: &str, eintraege: Vec<Value>) { if eintraege.is_empty() { self.spiegel.remove(gefaess); } else { self.spiegel.insert(gefaess.to_string(), eintraege); } }
    pub fn spiegel_von(&self, gefaess: &str) -> Vec<Value> { self.spiegel.get(gefaess).cloned().unwrap_or_default() }
    pub fn spiegel_alle(&self) -> Vec<Value> { self.spiegel.iter().flat_map(|(g, v)| v.iter().map(move |e| { let mut e = e.clone(); if let Some(o) = e.as_object_mut() { o.insert("von".into(), json!(g)); } e })).collect() }
    /// Ungespeicherter Text der Gefäße außer `ohne` (für Suche und ToDo: sie sehen den Stand, nicht die Datei)
    pub fn spiegel_texte_ausser(&self, ohne: &str) -> BTreeMap<String, String> {
        self.spiegel.iter().filter(|(g, _)| *g != ohne).flat_map(|(_, v)| v.iter()).filter(|e| !e["scratch"].as_bool().unwrap_or(false)).filter_map(|e| Some((e["rel"].as_str()?.to_string(), e["text"].as_str()?.to_string()))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn s(x: &[&str]) -> Vec<String> { x.iter().map(|a| a.to_string()).collect() }

    #[test] fn jede_datei_gehoert_genau_einem_gefaess() {
        let mut t = Texte::default();
        assert!(t.melden(HAUPT, &s(&["a.asm", "b.asm"])).is_empty());
        assert_eq!((t.besitzer("a.asm"), t.besitzer("c.asm")), (Some(HAUPT), None));
        assert_eq!(t.melden(CODE, &s(&["b.asm", "c.asm"])), s(&["b.asm"]), "eine Datei, die schon dem anderen gehört, bleibt dort");
        assert_eq!((t.besitzer("b.asm"), t.besitzer("c.asm")), (Some(HAUPT), Some(CODE)));
        t.melden(HAUPT, &s(&["a.asm"]));
        assert_eq!(t.besitzer("b.asm"), None, "was das Gefäß nicht mehr meldet, gehört niemandem");
        assert_eq!(t.dateien_von(CODE), s(&["c.asm"]));
    }
    #[test] fn uebergabe_in_zwei_schritten_mit_rueckfall() {
        let mut t = Texte::default(); t.melden(HAUPT, &s(&["a.asm"]));
        assert_eq!(t.beginnen("a.asm", CODE, HAUPT, json!({})), Err("fenster-reiter-fremd"), "nur der Besitzer gibt ab");
        assert_eq!(t.beginnen("a.asm", HAUPT, HAUPT, json!({})), Err("op-ungueltig"));
        t.beginnen("a.asm", HAUPT, CODE, json!({ "text": "x" })).unwrap();
        assert_eq!(t.besitzer("a.asm"), Some(CODE), "ab jetzt gehört sie dem Ziel");
        assert_eq!(t.beginnen("a.asm", CODE, HAUPT, json!({})), Err("fenster-reiter-unterwegs"), "ein zweiter Zug während des Umzugs wird abgewiesen");
        // die Meldung der Quelle während des Umzugs stiehlt die Datei nicht zurück
        assert!(t.melden(HAUPT, &s(&["a.asm"])).is_empty()); assert_eq!(t.besitzer("a.asm"), Some(CODE));
        assert_eq!(t.pakete_fuer(CODE).len(), 1);
        let u = t.beenden("a.asm", true).unwrap(); assert_eq!((u.von.as_str(), u.nach.as_str()), (HAUPT, CODE)); assert_eq!(t.besitzer("a.asm"), Some(CODE));
        t.melden(HAUPT, &[]); assert_eq!(t.besitzer("a.asm"), Some(CODE), "die Quelle hat den Reiter abgegeben, das Ziel behält ihn");
        // Rückfall: das Ziel kann nicht
        t.beginnen("a.asm", CODE, HAUPT, json!({})).unwrap(); t.beenden("a.asm", false); assert_eq!(t.besitzer("a.asm"), Some(CODE), "scheitert die Übergabe, bleibt die Datei bei der Quelle");
        assert!(t.beenden("a.asm", true).is_none(), "doppelt bestätigen schadet nicht");
    }
    #[test] fn fenster_weg_gibt_dateien_frei_und_bricht_uebergaben_ab() {
        let mut t = Texte::default(); t.melden(HAUPT, &s(&["a.asm", "b.asm"])); t.melden(CODE, &s(&["c.asm"]));
        t.beginnen("a.asm", HAUPT, CODE, json!({ "text": "a" })).unwrap();
        let weg = t.gefaess_weg(CODE);
        assert_eq!(weg.len(), 1); assert_eq!(weg[0].0, "a.asm");
        assert_eq!((t.besitzer("a.asm"), t.besitzer("c.asm"), t.besitzer("b.asm")), (Some(HAUPT), None, Some(HAUPT)), "unterwegs: zurück an die Quelle; Code-Dateien ohne Besitzer");
    }
    #[test] fn offnen_folgt_dem_besitzer_sonst_dem_zuletzt_aktiven_gefaess() {
        let mut t = Texte::default(); t.melden(CODE, &s(&["c.asm"]));
        assert_eq!(t.ziel("c.asm", true), Ziel { gefaess: CODE.into(), bekannt: true });
        assert_eq!(t.ziel("neu.asm", true), Ziel { gefaess: HAUPT.into(), bekannt: false }, "ohne Aktivität: Hauptfenster");
        t.aktiv(CODE); assert_eq!(t.ziel("neu.asm", true), Ziel { gefaess: CODE.into(), bekannt: false }, "N1: wo zuletzt ein Reiter aktiv war");
        assert_eq!(t.ziel("neu.asm", false), Ziel { gefaess: HAUPT.into(), bekannt: false }, "ohne Code-Fenster immer ins Hauptfenster");
        t.aktiv("fenster-sprites"); assert_eq!(t.zuletzt(), CODE, "nur die beiden Gefäße zählen");
        t.aktiv(HAUPT); assert_eq!(t.ziel("neu.asm", true).gefaess, HAUPT);
    }
    #[test] fn umbenennen_und_loeschen_fuehren_alles_nach() {
        let mut t = Texte::default(); t.melden(CODE, &s(&["a.asm"])); t.marken_setzen("a.asm", json!([{ "line": 3, "text": "x" }]), json!([])); t.zeile_setzen(Some(("a.asm".into(), 3)));
        t.umbenannt("a.asm", "b.asm");
        assert_eq!((t.besitzer("a.asm"), t.besitzer("b.asm")), (None, Some(CODE))); assert!(t.marken("b.asm").is_some() && t.marken("a.asm").is_none()); assert_eq!(t.zeile().unwrap().0, "b.asm");
        t.geloescht("b.asm"); assert!(t.besitzer("b.asm").is_none() && t.marken("b.asm").is_none());
    }
    #[test] fn nur_der_besitzer_meldet_marken_und_der_kern_gibt_haltepunkte_an_die_sitzung() {
        let mut t = Texte::default(); t.melden(CODE, &s(&["c.asm"]));
        assert!(t.marken_erlaubt("c.asm", CODE) && !t.marken_erlaubt("c.asm", HAUPT), "der alte Besitzer eines umgezogenen Reiters darf die Marken nicht löschen");
        assert!(t.marken_erlaubt("frei.asm", HAUPT) && t.marken_erlaubt("frei.asm", CODE), "ohne Besitzer nimmt der Kern jede Meldung an");
        t.marken_setzen("c.asm", json!([3, 9]), json!([2])); t.marken_setzen("h.asm", json!([{ "line": 5, "text": "x" }]), json!([]));
        assert_eq!(t.haltepunkte(), json!({ "c.asm": [3, 9], "h.asm": [5] }));
        t.marken_setzen("h.asm", json!([]), json!([1])); assert_eq!(t.haltepunkte(), json!({ "c.asm": [3, 9] }), "Lesezeichen sind keine Haltepunkte");
    }
    #[test] fn haltepunkt_aus_dem_debugger_setzen_loeschen_und_umschalten() {
        let mut t = Texte::default(); t.melden(CODE, &s(&["c.asm"]));
        assert!(t.haltepunkt_aendern("unbekannt.asm", 4, None).is_none(), "unbekannte Datei: der Debugger setzt dann nur einen Punkt der Sitzung");
        assert_eq!(t.haltepunkt_aendern("c.asm", 7, None).unwrap()["breakpoints"], json!([7]));
        assert_eq!(t.haltepunkt_aendern("c.asm", 3, Some(true)).unwrap()["breakpoints"], json!([3, 7]), "sortiert");
        assert_eq!(t.haltepunkt_aendern("c.asm", 3, Some(true)).unwrap()["breakpoints"], json!([3, 7]), "setzen ist idempotent");
        assert_eq!(t.haltepunkt_aendern("c.asm", 7, None).unwrap()["breakpoints"], json!([3]), "umschalten löscht");
        assert_eq!(t.haltepunkt_aendern("c.asm", 3, Some(false)).unwrap()["breakpoints"], json!([]));
        assert!(t.marken("c.asm").is_none(), "ohne Marken kein Eintrag");
    }
    #[test] fn marken_je_besitzer_und_leere_entfallen() {
        let mut t = Texte::default(); t.melden(CODE, &s(&["c.asm"])); t.melden(HAUPT, &s(&["h.asm"]));
        t.marken_setzen("c.asm", json!([{ "line": 1, "text": "a" }]), json!([])); t.marken_setzen("h.asm", json!([]), json!([{ "line": 2, "text": "b" }]));
        assert_eq!(t.marken_von(CODE).keys().cloned().collect::<Vec<_>>(), s(&["c.asm"]));
        t.marken_setzen("c.asm", json!([]), json!([])); assert!(t.marken("c.asm").is_none(), "ohne Marken kein Eintrag");
    }
    #[test] fn zwischenkopie_je_gefaess_fuer_suche_ohne_unbenannte() {
        let mut t = Texte::default();
        t.spiegel_setzen(CODE, vec![json!({ "rel": "a.asm", "text": "lda #1" }), json!({ "rel": "\u{1}scratch:1", "text": "x", "scratch": true })]);
        t.spiegel_setzen(HAUPT, vec![json!({ "rel": "h.asm", "text": "nop" })]);
        let f = t.spiegel_texte_ausser(HAUPT); assert_eq!(f.len(), 1); assert_eq!(f["a.asm"], "lda #1");
        assert_eq!(t.spiegel_alle().len(), 3); assert_eq!(t.spiegel_alle()[0]["von"], CODE);
        t.spiegel_setzen(CODE, vec![]); assert!(t.spiegel_von(CODE).is_empty(), "leer räumt auf");
    }
}
