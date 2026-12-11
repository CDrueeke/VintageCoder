// SPDX-License-Identifier: GPL-3.0-or-later
//! Kurzhilfe zu BASIC-Wörtern: **eine** Datenquelle `data/help/basic_keywords.json` für Hover, F1 und Hilfesuche.
//!
//! Ein Eintrag hat `text`, `example`, optional `syntax` und `dialects` (Schlüssel: Dialektkennungen mit Komma; die dort genannten Felder
//! ersetzen die Grundfelder). In welchen Dialekten es ein Wort gibt, wird aus `data/basic/*.dialect.json` berechnet, nie von Hand gepflegt.
use serde_json::Value;
use std::path::Path;

/// Wörter, die der Atari-Ausdrucksparser außer Anweisungen und Funktionen kennt (Turbo BASIC XL zusätzlich `DIV`, `MOD`, `EXOR`)
const ATARI_OPERATORS: [&str; 6] = ["AND", "OR", "NOT", "TO", "STEP", "THEN"];
const TURBO_OPERATORS: [&str; 3] = ["DIV", "MOD", "EXOR"];

/// Hilfetext eines Worts in einem Dialekt
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry { pub syntax: String, pub text: String, pub example: String }

/// Schlüssel der Datenbank zu einem Wort der Dialektdatei (`TAB(` → `TAB`, `RND0` → `RND`)
pub fn key_of(word: &str) -> String {
    let w = word.to_ascii_uppercase();
    let w = w.strip_suffix('(').filter(|x| !x.is_empty()).unwrap_or(&w);
    if w == "RND0" { "RND".into() } else { w.to_string() }
}

/// Alle Wörter eines Dialekts als Datenbankschlüssel (ohne reine Rechenzeichen)
pub fn words(data: &Path, dialect: &str) -> Vec<String> {
    let Ok(v) = vc_basic::dialects::load_json(data, dialect) else { return vec![] };
    let mut out: Vec<String> = vec![];
    let mut add = |w: &str| {
        // Reine Rechenzeichen (`+`, `<<`) sind keine Wörter; `?`, `#` und `--` sind Anweisungen des Atari
        let k = key_of(w);
        if (k.chars().any(|c| c.is_ascii_alphabetic()) || matches!(k.as_str(), "?" | "#" | "--")) && !out.contains(&k) { out.push(k); }
    };
    let atari = v["family"].as_str() == Some("atari");
    for list in ["tokens", "statements", "functions"] {
        for r in v[list].as_array().into_iter().flatten() { if let Some(w) = r[0].as_str() { add(w); } }
    }
    if atari {
        for w in ATARI_OPERATORS { add(w); }
        if v["turbo"].as_bool() == Some(true) { for w in TURBO_OPERATORS { add(w); } }
    }
    out
}

/// Dialekte, die in der Zeile „Dialekte“ stehen: (Kennung, Anzeigename, Wörter), Commodore vor Atari, jeweils der kleinere zuerst.
/// Ein Dialekt ohne eigene Wörter (VIC-BASIC 2.0 = BASIC V2) steht nicht eigens da.
pub fn dialect_list(data: &Path) -> Vec<(String, String, Vec<String>)> {
    let mut out: Vec<(String, String, String, Vec<String>)> = vc_basic::dialects::list(data).into_iter().filter(|i| {
        let raw = vc_core::read_static(&data.join("basic").join(format!("{}.dialect.json", i.id))).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or(Value::Null);
        !(i.base.is_some() && raw["tokens"].as_array().map_or(true, |a| a.is_empty()))
    }).map(|i| { let w = words(data, &i.id); (i.family.clone(), i.id, i.name, w) }).collect();
    out.sort_by(|a, b| (a.0 != "cbm", a.3.len(), &a.1).cmp(&(b.0 != "cbm", b.3.len(), &b.1)));
    out.into_iter().map(|(_, id, name, w)| (id, name, w)).collect()
}

/// Namen der Dialekte, die das Wort kennen
pub fn available(data: &Path, key: &str) -> Vec<(String, String)> {
    dialect_list(data).into_iter().filter(|d| d.2.iter().any(|w| w == key)).map(|d| (d.0, d.1)).collect()
}

/// Die Datenbank in der aktuellen Sprache
pub fn database(data: &Path) -> Result<Value, String> {
    let text = vc_core::read_static(&data.join("help/basic_keywords.json")).map_err(|e| format!("basic_keywords.json: {e}"))?;
    let mut v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    vc_i18n::localize_json(&mut v, "help/basic_keywords.json");
    Ok(v)
}

/// Eintrag `key` in der Fassung des Dialekts (oder seiner Basis); `db` kommt aus [`database`]
pub fn entry(data: &Path, db: &Value, key: &str, dialect: &str) -> Option<Entry> {
    let e = db["keywords"].get(key)?;
    let mut chain = vec![dialect.to_string()];
    if let Some(b) = vc_basic::dialects::info(data, dialect).ok().and_then(|i| i.base) { chain.push(b); }
    let own = chain.iter().find_map(|id| e["dialects"].as_object()?.iter().find(|(ids, _)| ids.split(',').any(|x| x == id)).map(|(_, v)| v));
    let field = |n: &str| own.and_then(|o| o[n].as_str()).or_else(|| e[n].as_str()).unwrap_or("").to_string();
    Some(Entry { syntax: field("syntax"), text: field("text"), example: field("example") })
}

/// Hover-Karte (Markdown) für `key` im Dialekt `dialect`. Kennt der Dialekt das Wort nicht, sagt die Karte, wo es das gibt.
pub fn card(data: &Path, key: &str, dialect: &str) -> Option<String> {
    let db = database(data).ok()?;
    let avail = available(data, key);
    let present = words(data, dialect).iter().any(|w| w == key);
    if !present && avail.is_empty() { return None; }
    // fehlt das Wort im Dialekt, erklärt die Karte es in der Fassung des ersten Dialekts, der es kennt
    let shown = if present { dialect.to_string() } else { avail[0].0.clone() };
    let e = entry(data, &db, key, &shown)?;
    let name = vc_basic::dialects::info(data, dialect).map(|i| i.name).unwrap_or_else(|_| dialect.to_string());
    // `**…**` verträgt kein `*` im Titel (`*F`): dann steht das Wort als Code
    let mut md = if key.contains('*') { format!("`{key}` {name}\n\n") } else { format!("**{key}** – {name}\n\n") };
    let list = avail.iter().map(|d| d.1.as_str()).collect::<Vec<_>>().join(", ");
    if !present { md.push_str(&format!("{}\n\n", vc_i18n::t!("basichover-nicht-in-dialekt", dialekt = name.as_str(), liste = list.as_str()))); }
    if !e.syntax.is_empty() { md.push_str(&format!("`{}`\n\n", e.syntax)); }
    md.push_str(&format!("{}\n", e.text));
    if !e.example.is_empty() { md.push_str(&format!("\n```\n{}\n```\n", e.example)); }
    if present { md.push_str(&format!("\n{}\n", vc_i18n::t!("basichover-dialekte", liste = list.as_str()))); }
    Some(md)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vc_i18n::Lang;

    fn data() -> std::path::PathBuf { std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
    const DIALECTS: [&str; 7] = ["cbm_v2", "vic_basic_2", "basic35", "basic7", "basic65", "atari_basic", "turbo_basic_xl"];

    fn raw() -> Value { serde_json::from_str(&std::fs::read_to_string(data().join("help/basic_keywords.json")).unwrap()).unwrap() }

    /// Jedes Wort jedes Dialekts hat Text, Beispiel und in beiden Sprachen etwas zu sagen
    #[test]
    fn jedes_wort_jedes_dialekts_hat_einen_text_in_beiden_sprachen() {
        let d = data();
        let src = raw();
        let ov: Value = serde_json::from_str(&std::fs::read_to_string(d.join("i18n/en/help/basic_keywords.json")).unwrap()).unwrap();
        assert!(dialect_list(&d).len() >= 6, "Dialektdateien fehlen");
        let mut missing = vec![];
        for id in DIALECTS {
            let w = words(&d, id);
            assert!(w.len() > 60, "{id}: nur {} Wörter", w.len());
            for key in &w {
                let Some(e) = entry(&d, &src, key, id) else { missing.push(format!("{id}:{key}")); continue };
                assert!(!e.text.is_empty() && !e.example.is_empty(), "{id}:{key}: Text oder Beispiel leer");
                // Englisch: jede deutsche Zeichenkette des Eintrags (Grundfassung und Dialektfassungen) hat eine Übersetzung
                let mut en_db = src.clone();
                vc_i18n::localize_json_in(Lang::En, &mut en_db, "help/basic_keywords.json");
                let en = entry(&d, &en_db, key, id).unwrap();
                assert!(en.text != e.text, "{id}:{key}: Text ist nicht übersetzt");
            }
        }
        assert!(missing.is_empty(), "ohne Hilfetext: {missing:?}");
        // keine veralteten Überlagerungseinträge
        for (z, e) in ov["entries"].as_object().unwrap() {
            assert_eq!(src.pointer(z).and_then(Value::as_str), e["de"].as_str(), "{z}");
            assert!(!e["en"].as_str().unwrap_or("").is_empty(), "{z}");
        }
    }

    #[test]
    fn fassungen_nennen_vorhandene_dialekte_die_das_wort_kennen() {
        let d = data();
        for (key, e) in raw()["keywords"].as_object().unwrap() {
            for ids in e["dialects"].as_object().into_iter().flatten().map(|x| x.0) {
                for id in ids.split(',') {
                    assert!(DIALECTS.contains(&id), "{key}: Dialekt {id} unbekannt");
                    assert!(words(&d, id).contains(key), "{key}: {id} kennt das Wort nicht");
                }
            }
        }
    }

    #[test]
    fn verfuegbarkeit_kommt_aus_den_dialektdateien() {
        let d = data();
        let names = |k: &str| available(&d, k).into_iter().map(|x| x.0).collect::<Vec<_>>();
        assert_eq!(names("PRINT"), ["cbm_v2", "basic35", "basic7", "basic65", "atari_basic", "turbo_basic_xl"]);
        assert_eq!(names("DPOKE"), ["turbo_basic_xl"]);
        assert_eq!(names("RLUM"), ["basic35"]);
    }

    #[test]
    fn karte_nimmt_die_fassung_des_dialekts_und_meldet_fehlende_woerter() {
        let d = data();
        let c = card(&d, "SOUND", "atari_basic").unwrap();
        assert!(c.starts_with("**SOUND** – ") && c.contains("Atari: Ton") && c.contains("Dialekte: "), "{c}");
        let c = card(&d, "SOUND", "basic35").unwrap();
        assert!(c.contains("Sechzigstel"), "{c}");
        // Basis: VIC-BASIC 2.0 liest die Einträge von BASIC V2
        assert!(card(&d, "PRINT", "vic_basic_2").unwrap().contains("VIC-BASIC"));
        let c = card(&d, "DPOKE", "cbm_v2").unwrap();
        assert!(c.contains("nicht") && c.contains("Turbo"), "{c}");
        assert!(card(&d, "*F", "turbo_basic_xl").unwrap().starts_with("`*F` "));
        assert!(card(&d, "GIBTSNICHT", "cbm_v2").is_none());
    }

    // --- jedes Beispiel durch den Übersetzer und die Prüfung seines Dialekts ---

    /// Beispiele, die nur im Direktmodus oder außerhalb einer Quelldatei sinnvoll sind, brauchen keine Sonderbehandlung: sie müssen trotzdem übersetzbar sein
    fn with_labels(example: &str) -> String {
        let mut src = example.to_string();
        let mut seen: Vec<String> = vec![];
        for part in example.split('@').skip(1) {
            let n: String = part.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            if !n.is_empty() && !seen.contains(&n) { seen.push(n); }
        }
        for n in seen { src.push_str(&format!("\n@{n}:\nrem")); }
        // Zeilenziele, die das Beispiel nennt
        src.push_str("\n100 rem\n200 rem\n300 rem\n500 rem\n1000 rem\n9000 rem\n");
        src
    }

    #[test]
    fn jedes_beispiel_besteht_den_dialekt() {
        let d = data();
        let db = raw();
        let mut bad = vec![];
        for id in DIALECTS {
            for key in words(&d, id) {
                let e = entry(&d, &db, &key, id).unwrap();
                let mut o = vc_basic::PlainOptions::new("beispiel.bas", 32767);
                // die Zeilen 100 … 9000 stehen am Ende: die Beispielzeilen bekommen kleinere Nummern
                o.start = 1; o.step = 1;
                let src = with_labels(&e.example);
                let r: Result<Vec<vc_core::Diagnostic>, Vec<vc_core::Diagnostic>> = match vc_basic::dialect_family(&d, id).as_deref() {
                    Ok("atari") => vc_basic::compile_plain_atari(&src, &vc_basic::atari::AtariDialect::load(&d, id).unwrap(), &o).map(|r| r.warnings),
                    _ => { let dia = vc_basic::Dialect::load(&d, id).unwrap(); vc_basic::compile_plain_cbm(&src, &dia, &o, dia.load_addr).map(|r| r.warnings) }
                };
                match r {
                    Err(ds) => bad.push(format!("{id} {key}: {}", ds.iter().map(|x| x.message.clone()).collect::<Vec<_>>().join("; "))),
                    // Meldungen zu Aufbau (FOR ohne NEXT, GOSUB ohne RETURN, Sprungziel) liegen am Ausschnitt; Dialekt, Argumentzahl und Klammern zählen
                    Ok(w) => for x in w.iter().filter(|x| matches!(x.code.as_ref(), "B156" | "B157" | "B159" | "B167")) { bad.push(format!("{id} {key}: {} {}", x.code, x.message)); },
                }
                assert!(e.example.to_ascii_uppercase().contains(key.trim_end_matches('=').trim_end_matches('0')) || key == "ECTORY" || key == "BIT",
                    "{id} {key}: das Beispiel zeigt das Wort nicht: {}", e.example);
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
