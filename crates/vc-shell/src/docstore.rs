// SPDX-License-Identifier: GPL-3.0-or-later
//! `DocStore`: offene Dokumente je Id (Konzept 4.2). Gerüst für E1 ff.: Die Dokumentmodelle (`vc-ide-model`) leben hier in Rust samt Verlauf,
//! die Oberfläche hält nur Anzeigezustand. Muster für alle Editoren: `open → view`, `apply(op) → delta`, `undo`, `redo`, `save`, `close`.
use std::hash::Hasher;
use std::path::{Path, PathBuf};
use serde_json::Value;
use std::collections::BTreeMap;

/// Fehler eines Befehls: Code und Parameter statt fertigem Text (die Oberfläche formatiert mit dem Katalog, Konzept 6.2)
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Fehler { pub code: String, pub args: Value }
impl Fehler {
    pub fn neu(code: &str) -> Fehler { Fehler { code: code.into(), args: Value::Object(Default::default()) } }
    pub fn mit(code: &str, args: Value) -> Fehler { Fehler { code: code.into(), args } }
}

/// Was der Export-Dialog von einem Medien-Dokument braucht
pub struct ExportQuelle { pub rel: String, pub kind: String, pub name: String, pub media_text: String }

/// Ein offenes Dokument. `view` ist das Anzeige-DTO, `apply` nimmt eine kleine Absicht (`op`) und liefert ein Delta.
pub trait Dokument: Send {
    fn art(&self) -> &'static str;
    fn view(&self) -> Value;
    fn apply(&mut self, op: &Value) -> Result<Value, Fehler>;
    fn undo(&mut self) -> Result<Value, Fehler>;
    fn redo(&mut self) -> Result<Value, Fehler>;
    fn save(&mut self) -> Result<(), Fehler>;
    fn undo_tiefe(&self) -> usize;
    /// Quelle für den Export (Medien-Editoren): Pfad, Art, Name und der Stand der Mediendatei (auch ungespeichert)
    fn export_quelle(&self) -> Option<ExportQuelle> { None }
    /// Bildausschnitt eines großen Dokuments (Map-Editor); andere Dokumente haben keinen
    fn ausschnitt(&self, _a: &serde_json::Value) -> Result<Value, Fehler> { Err(Fehler::neu("op-ungueltig")) }
    fn ungesichert(&self) -> bool;
    /// Dateien, in die dieses Dokument schreibt; `true`: das nächste Speichern schreibt sie wirklich
    fn dateien(&self) -> Vec<(PathBuf, bool)> { Vec::new() }
    /// Schreibt diese Absicht in die Dateien des Dokuments?
    fn schreibt(&self, op: &Value) -> bool { op["kind"] == "save" }
    /// Die Datei `alt` wurde im Projekt `root` nach `neu` umbenannt oder verschoben: gehört sie diesem Dokument, folgt es ihr (Pfad, Ansicht, Speicherziel); `true` dann
    fn pfad_wechseln(&mut self, _root: &Path, _alt: &str, _neu: &str) -> bool { false }
}

#[derive(Default)]
pub struct DocStore { /** Ordner, in den nicht gespeichert wird (Übungsprojekt der geführten Tour) */ gesperrt: Option<PathBuf>, next: u64, docs: BTreeMap<u64, Box<dyn Dokument>>, /** Stand der Dateien jedes Dokuments beim Öffnen bzw. letzten Speichern */ staende: BTreeMap<u64, BTreeMap<PathBuf, u64>> }

/// Prüfsumme des Dateiinhalts; `None`: nicht lesbar oder nicht vorhanden
fn stand(p: &Path) -> Option<u64> {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    h.write(&std::fs::read(p).ok()?); Some(h.finish())
}

impl DocStore {
    pub fn insert(&mut self, d: Box<dyn Dokument>) -> u64 {
        self.next += 1;
        let s = d.dateien().into_iter().filter_map(|(p, _)| stand(&p).map(|h| (p, h))).collect();
        self.staende.insert(self.next, s); self.docs.insert(self.next, d); self.next
    }
    /// Absicht ausführen. Würde sie eine außerhalb geänderte Datei überschreiben, kommt `datei-extern-geaendert` und nichts geschieht
    /// (mit `force` in der Absicht wird trotzdem geschrieben). Eine gelöschte Datei zählt nicht als geändert.
    pub fn apply(&mut self, id: u64, op: &Value) -> Result<Value, Fehler> {
        let d = self.get(id)?;
        let speichert = d.schreibt(op) || op["kind"] == "save_as";
        if !speichert { return d.apply(op); }
        self.sperre_pruefen(id, op["path"].as_str())?;
        if op["kind"] != "save_as" && op["force"] != Value::Bool(true) { self.pruefen(id)?; }
        let vorher: Vec<PathBuf> = self.get(id)?.dateien().into_iter().filter(|x| x.1).map(|x| x.0).collect();
        let r = self.get(id)?.apply(op).map_err(|e| self.schreibschutz(id, e));
        self.merken(id, vorher);   // auch nach einem Fehler: ein Teil kann schon geschrieben sein
        r
    }
    /// Speichern ohne Absicht der Oberfläche (vor einem Export), mit derselben Prüfung
    pub fn speichern(&mut self, id: u64) -> Result<(), Fehler> {
        self.sperre_pruefen(id, None)?;
        self.pruefen(id)?;
        let vorher: Vec<PathBuf> = self.get(id)?.dateien().into_iter().filter(|x| x.1).map(|x| x.0).collect();
        self.get(id)?.save().map_err(|e| self.schreibschutz(id, e))?;
        self.merken(id, vorher);
        Ok(())
    }
    /// Dateien eines Projekts wurden umbenannt oder verschoben (`paare`: alt, neu). Offene Dokumente folgen ihrer Datei, damit das Speichern nicht unter dem alten Namen
    /// eine neue Datei anlegt; der Dateistand (`staende`) zieht mit, sonst käme „extern geändert“. Liefert die Nummern der Dokumente, die gefolgt sind.
    pub fn umzug(&mut self, root: &Path, paare: &[(String, String)]) -> Vec<u64> {
        let mut ids = Vec::new();
        for (id, d) in self.docs.iter_mut() {
            let vorher: Vec<PathBuf> = d.dateien().into_iter().map(|x| x.0).collect();
            if !paare.iter().any(|(a, b)| d.pfad_wechseln(root, a, b)) { continue }
            // Stand der alten Pfade auf die neuen übertragen (gleiche Reihenfolge der Dateien)
            let neu: Vec<PathBuf> = d.dateien().into_iter().map(|x| x.0).collect();
            let s = self.staende.entry(*id).or_default();
            for (o, n) in vorher.iter().zip(neu.iter()) { if o != n { if let Some(h) = s.remove(o) { s.insert(n.clone(), h); } } }
            ids.push(*id);
        }
        ids
    }
    pub fn sperren(&mut self, ordner: Option<PathBuf>) { self.gesperrt = ordner; }
    /// Liegt eine Datei des Dokuments (oder das Speicherziel) im gesperrten Ordner?
    fn sperre_pruefen(&mut self, id: u64, ziel: Option<&str>) -> Result<(), Fehler> {
        let Some(g) = self.gesperrt.clone() else { return Ok(()) };
        if ziel.is_some_and(|z| Path::new(z).starts_with(&g)) || self.get(id)?.dateien().iter().any(|(p, _)| p.starts_with(&g)) { return Err(Fehler::neu("tour-gesperrt")); }
        Ok(())
    }
    /// Schlug das Schreiben fehl, weil der Ordner der Datei schreibgeschützt ist (#59), kommt der Klartext statt „Keine Berechtigung (os error 13)“
    fn schreibschutz(&mut self, id: u64, e: Fehler) -> Fehler {
        if e.code == "datei-extern-geaendert" { return e; }
        let Some(d) = self.docs.get(&id) else { return e };
        for (p, geschrieben) in d.dateien() {
            let Some(ordner) = p.parent().filter(|o| o.is_dir()) else { continue };
            if geschrieben && !vc_ide::schreibschutz::ordner_schreibbar(ordner) { return Fehler::mit("projekt-schreibgeschuetzt", serde_json::json!({ "path": ordner.to_string_lossy() })); }
        }
        e
    }
    fn pruefen(&mut self, id: u64) -> Result<(), Fehler> {
        for (p, geschrieben) in self.get(id)?.dateien() {
            if !geschrieben { continue }
            let Some(jetzt) = stand(&p) else { continue };
            if self.staende.get(&id).and_then(|s| s.get(&p)) != Some(&jetzt) {
                let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                return Err(Fehler::mit("datei-extern-geaendert", serde_json::json!({ "name": name })));
            }
        }
        Ok(())
    }
    /// Nach dem Schreiben: neuen Stand der geschriebenen Dateien merken (schlug das Speichern fehl, bleibt der alte)
    fn merken(&mut self, id: u64, mut geschrieben: Vec<PathBuf>) {
        let Some(d) = self.docs.get(&id) else { return };
        if d.ungesichert() { return }
        geschrieben.extend(d.dateien().into_iter().filter(|x| x.1).map(|x| x.0));
        let s = self.staende.entry(id).or_default();
        for p in geschrieben { if let Some(h) = stand(&p) { s.insert(p, h); } }
    }
    pub fn get(&mut self, id: u64) -> Result<&mut Box<dyn Dokument>, Fehler> { self.docs.get_mut(&id).ok_or_else(|| Fehler::mit("doc-unbekannt", serde_json::json!({ "id": id }))) }
    pub fn close(&mut self, id: u64) -> bool { self.staende.remove(&id); self.docs.remove(&id).is_some() }
    pub fn list(&self) -> Vec<Value> { self.docs.iter().map(|(id, d)| serde_json::json!({ "docId": id, "kind": d.art(), "dirty": d.ungesichert(), "undoDepth": d.undo_tiefe() })).collect() }
    pub fn len(&self) -> usize { self.docs.len() }
    pub fn is_empty(&self) -> bool { self.docs.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    /// Kleines Beispieldokument: ein Zähler mit Verlauf (Muster für `PixelDoc` & Co.)
    struct Zaehler { n: i64, verlauf: Vec<i64>, redo: Vec<i64>, gespeichert: i64 }
    impl Dokument for Zaehler {
        fn art(&self) -> &'static str { "zaehler" }
        fn view(&self) -> Value { json!({ "n": self.n }) }
        fn apply(&mut self, op: &Value) -> Result<Value, Fehler> {
            let d = op["add"].as_i64().ok_or_else(|| Fehler::neu("op-ungueltig"))?;
            self.verlauf.push(self.n); self.redo.clear(); self.n += d; Ok(json!({ "n": self.n }))
        }
        fn undo(&mut self) -> Result<Value, Fehler> { let v = self.verlauf.pop().ok_or_else(|| Fehler::neu("undo-leer"))?; self.redo.push(self.n); self.n = v; Ok(json!({ "n": v })) }
        fn redo(&mut self) -> Result<Value, Fehler> { let v = self.redo.pop().ok_or_else(|| Fehler::neu("redo-leer"))?; self.verlauf.push(self.n); self.n = v; Ok(json!({ "n": v })) }
        fn save(&mut self) -> Result<(), Fehler> { self.gespeichert = self.n; Ok(()) }
        fn undo_tiefe(&self) -> usize { self.verlauf.len() }
        fn ungesichert(&self) -> bool { self.n != self.gespeichert }
    }
    #[test]
    fn store_oeffnet_aendert_macht_rueckgaengig_und_schliesst() {
        let mut s = DocStore::default();
        let id = s.insert(Box::new(Zaehler { n: 0, verlauf: vec![], redo: vec![], gespeichert: 0 }));
        let d = s.get(id).unwrap();
        assert_eq!(d.apply(&json!({"add": 5})).unwrap(), json!({"n": 5})); assert!(d.ungesichert());
        assert_eq!(d.undo().unwrap(), json!({"n": 0})); assert_eq!(d.redo().unwrap(), json!({"n": 5}));
        d.save().unwrap(); assert!(!d.ungesichert()); assert_eq!(d.undo_tiefe(), 1);
        assert_eq!(d.apply(&json!({})).unwrap_err().code, "op-ungueltig");
        assert_eq!(s.list().len(), 1); assert!(s.close(id)); assert!(s.is_empty());
        assert_eq!(s.get(id).err().unwrap().code, "doc-unbekannt");
    }

    struct Datei { p: std::path::PathBuf, offen: bool }
    impl Dokument for Datei {
        fn art(&self) -> &'static str { "datei" }
        fn view(&self) -> Value { Value::Null }
        fn apply(&mut self, op: &Value) -> Result<Value, Fehler> { if op["kind"] == "save" { self.save()?; } else { self.offen = true; } Ok(Value::Null) }
        fn undo(&mut self) -> Result<Value, Fehler> { Ok(Value::Null) }
        fn redo(&mut self) -> Result<Value, Fehler> { Ok(Value::Null) }
        fn save(&mut self) -> Result<(), Fehler> { std::fs::write(&self.p, "meins").unwrap(); self.offen = false; Ok(()) }
        fn undo_tiefe(&self) -> usize { 0 }
        fn ungesichert(&self) -> bool { self.offen }
        fn dateien(&self) -> Vec<(std::path::PathBuf, bool)> { vec![(self.p.clone(), true)] }
    }

    #[test]
    fn gesperrter_ordner_wird_nicht_beschrieben() {
        let t = std::env::temp_dir().join(format!("vc_docstore_sperre_{}", std::process::id())); std::fs::create_dir_all(&t).unwrap();
        let p = t.join("a"); std::fs::write(&p, "alt").unwrap();
        let mut s = DocStore::default();
        let id = s.insert(Box::new(Datei { p: p.clone(), offen: false }));
        s.sperren(Some(t.clone()));
        s.apply(id, &serde_json::json!({ "kind": "malen" })).unwrap();   // ändern geht, speichern nicht
        for op in ["save", "save_as"] { assert_eq!(s.apply(id, &serde_json::json!({ "kind": op, "force": true })).unwrap_err().code, "tour-gesperrt", "{op}"); }
        assert_eq!(s.speichern(id).unwrap_err().code, "tour-gesperrt");
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "alt");
        s.sperren(None); s.apply(id, &serde_json::json!({ "kind": "save" })).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "meins");
        let _ = std::fs::remove_dir_all(t);
    }

    #[test]
    fn speichern_ueberschreibt_fremde_aenderungen_nur_mit_ja() {
        let p = std::env::temp_dir().join(format!("vc_docstore_extern_{}", std::process::id()));
        std::fs::write(&p, "alt").unwrap();
        let mut s = DocStore::default();
        let id = s.insert(Box::new(Datei { p: p.clone(), offen: false }));
        let save = serde_json::json!({ "kind": "save" });
        s.apply(id, &serde_json::json!({ "kind": "malen" })).unwrap();
        std::fs::write(&p, "fremd").unwrap();
        assert_eq!(s.apply(id, &save).unwrap_err().code, "datei-extern-geaendert");
        assert_eq!(s.speichern(id).unwrap_err().code, "datei-extern-geaendert");
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "fremd");
        s.apply(id, &serde_json::json!({ "kind": "save", "force": true })).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "meins");
        s.apply(id, &save).unwrap();   // der eigene Stand ist kein fremder
        std::fs::remove_file(&p).unwrap(); s.apply(id, &save).unwrap();   // gelöscht: wird wieder angelegt
        let _ = std::fs::remove_file(&p);
    }
}
