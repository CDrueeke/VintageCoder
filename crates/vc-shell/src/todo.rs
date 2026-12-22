// SPDX-License-Identifier: GPL-3.0-or-later
//! ToDo-Liste und ToDo-Datei (dev#112): Scan über das ganze Projekt (mit den Texten ungespeicherter Reiter) und Erzeugen der Markdown-Datei.
//! Die Erkennung steht in `vc_ide_model::todo`; geschrieben wird nur im Projekt, atomar und nur im Bereich zwischen den Markierungszeilen.
use crate::docstore::Fehler;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use vc_ide_model::todo::{self, Eintrag};

/// So viele Einträge höchstens; mehr meldet der Scan als „unvollständig“
pub const MAX_EINTRAEGE: usize = 1000;
/// Größere Dateien werden übersprungen (wie bei der Projektsuche)
const MAX_DATEI: u64 = 2 * 1024 * 1024;

/// Ergebnis eines Scans
pub struct Scan { pub eintraege: Vec<Eintrag>, pub dateien: usize, pub unvollstaendig: bool }

/// Alle Dateien durchsehen. `quote(rel, lang)` sagt, ob `'` im BASIC ein Kommentar ist (und wählt den Dialekt der Datei). Ein Text aus `ueberlagerung` geht der Datei auf der Platte vor.
pub fn scannen(root: &Path, dateien: &[String], ueberlagerung: &HashMap<String, String>, marken: &[String], mut quote: impl FnMut(&str, &str) -> bool) -> Scan {
    let mut out = vec![]; let mut n = 0; let mut voll = false;
    for rel in dateien {
        let lang = match vc_ide_model::lang::Lang::of(rel) { vc_ide_model::lang::Lang::Asm => "asm", vc_ide_model::lang::Lang::Basic => "basic", _ => continue };
        let text = match ueberlagerung.get(rel) {
            Some(t) => t.clone(),
            None => {
                let Ok(p) = vc_ide::safepath::resolve(root, rel) else { continue };
                if std::fs::metadata(&p).map_or(true, |m| m.len() > MAX_DATEI) { voll = voll || std::fs::metadata(&p).is_ok(); continue; }
                match crate::text::lesen(root, rel) { Ok(v) => v["text"].as_str().unwrap_or("").to_string(), Err(_) => continue }
            }
        };
        n += 1;
        let q = quote(rel, lang);
        out.extend(crate::text::todo_eintraege(rel, &text, lang, q, marken));
        if out.len() > MAX_EINTRAEGE { out.truncate(MAX_EINTRAEGE); voll = true; break; }
    }
    Scan { eintraege: todo::sortiert_nach_datei(out), dateien: n, unvollstaendig: voll }
}

/// Eintrag für die Oberfläche
pub fn eintrag_json(e: &Eintrag) -> Value { json!({ "rel": e.rel, "line": e.line, "col": e.col, "marke": e.marke, "rolle": todo::rolle(&e.marke), "text": e.text }) }

/// Name der ToDo-Datei prüfen: projektrelativ, Endung `.md`, `.markdown` oder `.txt` (nie eine Quelldatei überschreiben)
fn datei_ok(name: &str) -> Result<String, Fehler> {
    let n = name.trim(); let n = if n.is_empty() { "TODO.md" } else { n };
    let l = n.to_ascii_lowercase();
    if !(l.ends_with(".md") || l.ends_with(".markdown") || l.ends_with(".txt")) { return Err(Fehler::mit("todo-datei-name", json!({ "name": n }))); }
    vc_ide_model::fileops::safe_rel(n).map_err(|e| Fehler::mit("pfad-ungueltig", json!({ "detail": e })))
}

/// Dateien, die [`erzeugen`] für diese Einstellung und diese Marken anlegt oder ändert: (Datei, Marken darin)
fn ziele(p: &vc_ide::settings::TodoPrefs, marken: &[String]) -> Result<Vec<(String, Vec<String>)>, Fehler> {
    if p.per_mark {
        let ordner = { let f = datei_ok(&p.file)?; f.rsplit_once('/').map(|x| format!("{}/", x.0)).unwrap_or_default() };
        marken.iter().map(|m| Ok((datei_ok(&format!("{ordner}{m}.md"))?, vec![m.clone()]))).collect()
    } else { Ok(vec![(datei_ok(&p.file)?, marken.to_vec())]) }
}

/// Die ToDo-Datei(en) erzeugen. Liefert die geschriebenen Dateien. Die Texte in der Datei folgen der Sprache der Oberfläche.
pub fn erzeugen(root: &Path, p: &vc_ide::settings::TodoPrefs, scan: &Scan) -> Result<Vec<String>, Fehler> {
    let marken = todo::marken_norm(&p.marks);
    let (kopf, notiz, ohne) = (vc_i18n::t!("todo-datei-titel").to_string(), vc_i18n::t!("todo-datei-hinweis").to_string(), vc_i18n::t!("todo-summe-keine").to_string());
    let mut geschrieben = vec![];
    for (rel, ms) in ziele(p, &marken)? {
        let hier: Vec<Eintrag> = scan.eintraege.iter().filter(|e| ms.contains(&e.marke)).cloned().collect();
        let alt = match crate::text::lesen(root, &rel) { Ok(v) => Some((v["text"].as_str().unwrap_or("").to_string(), v["eol"].as_str().unwrap_or("lf").to_string())), Err(_) => None };
        // je Marke: nur Dateien, die Einträge haben oder schon da sind
        if p.per_mark && hier.is_empty() && alt.is_none() { continue; }
        let kopf_hier = if p.per_mark { ms[0].as_str() } else { kopf.as_str() };
        let neu = todo::bereich(&todo::sortiert(hier, &marken), &ms, kopf_hier, &notiz, &ohne);
        let text = todo::ersetzen(alt.as_ref().map(|a| a.0.as_str()), &neu).map_err(|_| Fehler::mit("todo-marker-defekt", json!({ "rel": rel })))?;
        if alt.as_ref().is_some_and(|a| a.0 == text) { continue; }   // nichts zu ändern: Änderungszeit bleibt
        if let Some(dir) = vc_ide::safepath::resolve(root, &rel).ok().and_then(|f| f.parent().map(Path::to_path_buf)) { let _ = std::fs::create_dir_all(dir); }
        crate::text::schreiben(root, &rel, &text, alt.as_ref().map_or("lf", |a| a.1.as_str()))?;
        geschrieben.push(rel);
    }
    Ok(geschrieben)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tmp(n: &str) -> std::path::PathBuf { let d = std::env::temp_dir().join(format!("vc_todo_{n}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }
    fn s(r: &Path, dateien: &[&str], ov: &[(&str, &str)]) -> Scan {
        let ov = ov.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        scannen(r, &dateien.iter().map(|x| x.to_string()).collect::<Vec<_>>(), &ov, &todo::marken_norm(&[]), |_, _| true)
    }

    #[test] fn scan_ganzes_projekt_mit_ueberlagerung() {
        let r = tmp("scan"); std::fs::write(r.join("a.asm"), "; TODO eins\nlda #1\n").unwrap(); std::fs::write(r.join("b.asm"), "; nichts\n").unwrap(); std::fs::write(r.join("n.md"), "TODO md\n").unwrap();
        let sc = s(&r, &["a.asm", "b.asm", "n.md"], &[("b.asm", "x\n  ; NOTE aus Reiter\n")]);
        assert_eq!(sc.dateien, 2); assert!(!sc.unvollstaendig);
        assert_eq!(sc.eintraege.iter().map(|e| (e.rel.as_str(), e.line, e.marke.as_str())).collect::<Vec<_>>(), vec![("a.asm", 1, "TODO"), ("b.asm", 2, "NOTE")]);
        // Pfad nach draußen wird nicht gelesen
        std::fs::write(r.parent().unwrap().join("aussen.asm"), "; TODO draussen\n").unwrap();
        assert!(s(&r, &["../aussen.asm"], &[]).eintraege.is_empty());
    }
    #[test] fn grosse_datei_wird_uebersprungen() {
        let r = tmp("gross"); std::fs::write(r.join("g.asm"), format!("; TODO x\n{}", ";".repeat(2 * 1024 * 1024 + 1))).unwrap();
        let sc = s(&r, &["g.asm"], &[]); assert!(sc.eintraege.is_empty() && sc.unvollstaendig);
    }
    #[test] fn sammeldatei_erzeugen_und_ersetzen() {
        let r = tmp("samm"); std::fs::write(r.join("a.asm"), "; TODO eins\n; FIXME zwei\n").unwrap();
        let p = vc_ide::settings::TodoPrefs::default();
        let g = erzeugen(&r, &p, &s(&r, &["a.asm"], &[])).unwrap(); assert_eq!(g, vec!["TODO.md".to_string()]);
        let t = std::fs::read_to_string(r.join("TODO.md")).unwrap();
        assert!(t.contains(todo::MARKE_ANFANG) && t.contains("## TODO\n\n- [ ] a.asm:1 – eins") && t.contains("## FIXME\n\n- [ ] a.asm:2 – zwei"), "{t}");
        // eigener Text außerhalb bleibt, Bereich wird ersetzt
        let mit = format!("# Mein Plan\n\n{t}\nNachwort\n"); std::fs::write(r.join("TODO.md"), &mit).unwrap();
        std::fs::write(r.join("a.asm"), "; TODO neu\n").unwrap();
        erzeugen(&r, &p, &s(&r, &["a.asm"], &[])).unwrap();
        let t2 = std::fs::read_to_string(r.join("TODO.md")).unwrap();
        assert!(t2.starts_with("# Mein Plan\n\n") && t2.ends_with("\nNachwort\n") && t2.contains("- [ ] a.asm:1 – neu") && !t2.contains("zwei"), "{t2}");
        // unverändert: nichts geschrieben
        assert!(erzeugen(&r, &p, &s(&r, &["a.asm"], &[])).unwrap().is_empty());
    }
    #[test] fn je_marke_eine_datei_und_eigener_name() {
        let r = tmp("je"); std::fs::write(r.join("a.asm"), "; TODO eins\n; FIXME zwei\n").unwrap();
        let p = vc_ide::settings::TodoPrefs { per_mark: true, ..Default::default() };
        let mut g = erzeugen(&r, &p, &s(&r, &["a.asm"], &[])).unwrap(); g.sort();
        assert_eq!(g, vec!["FIXME.md".to_string(), "TODO.md".into()]); assert!(!r.join("HACK.md").exists());
        assert!(std::fs::read_to_string(r.join("FIXME.md")).unwrap().contains("- [ ] a.asm:2 – zwei"));
        let q = vc_ide::settings::TodoPrefs { file: "doku/Aufgaben.md".into(), ..Default::default() };
        erzeugen(&r, &q, &s(&r, &["a.asm"], &[])).unwrap(); assert!(r.join("doku/Aufgaben.md").exists());
    }
    #[test] fn nie_ausserhalb_und_nie_quelltext() {
        let r = tmp("sicher"); std::fs::write(r.join("a.asm"), "; TODO x\n").unwrap();
        let sc = s(&r, &["a.asm"], &[]);
        for name in ["../aussen.md", "/tmp/x.md", "a.asm", "x.bas", "..\\y.md"] {
            let p = vc_ide::settings::TodoPrefs { file: name.into(), ..Default::default() };
            assert!(erzeugen(&r, &p, &sc).is_err(), "{name}");
        }
        assert!(!r.parent().unwrap().join("aussen.md").exists()); assert_eq!(std::fs::read_to_string(r.join("a.asm")).unwrap(), "; TODO x\n");
        // zerstörte Markierung: nichts geschrieben
        std::fs::write(r.join("TODO.md"), format!("Text\n{}\nrest", todo::MARKE_ANFANG)).unwrap();
        assert!(erzeugen(&r, &Default::default(), &sc).is_err()); assert!(std::fs::read_to_string(r.join("TODO.md")).unwrap().ends_with("rest"));
    }
}
