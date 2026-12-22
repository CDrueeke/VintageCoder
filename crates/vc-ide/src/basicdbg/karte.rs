// SPDX-License-Identifier: GPL-3.0-or-later
//! Welche BASIC-Zeile aus welcher Quellzeile stammt: der Build schreibt `build/<name>.bmap.json`, der Debugger liest sie.
//! **Erzeugte** Zeilen (DATA-Loader, `#asm`-Anhang, eingebundene Medien) haben keine sichtbare Quellzeile: der Debugger hält dort nicht an.
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Eintrag { /** Index in [`Karte::dateien`] */ pub datei: usize, /** Zeile in der Datei (ab 1); 0 ohne Zuordnung */ pub zeile: usize, pub erzeugt: bool }

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Karte {
    /// Quelldateien, relativ zum Projekt (mit `/`)
    pub dateien: Vec<String>,
    /// BASIC-Zeilennummer → Herkunft
    pub zeilen: BTreeMap<u32, Eintrag>,
    /// lange Variablennamen (`#longnames`): (im Quelltext, im Programm, ist Feld)
    pub namen: Vec<(String, String, bool)>,
}

impl Karte {
    /// Aus dem Ergebnis der Übersetzung: `zeilen` (Zeilennummer, Textzeile ab 1), `herkunft` je Textzeile (kürzer als der Text, wenn der Build etwas
    /// angehängt hat: diese Zeilen sind erzeugt), `medien` wie in der Herkunft genannt, `haupt` = Hauptdatei
    pub fn neu(zeilen: &[(u32, usize)], herkunft: &[vc_basic::SourceLine], medien: &[String], haupt: &str, root: &Path, namen: &[vc_basic::longnames::NameEntry]) -> Karte {
        let rel = |f: &str| -> String { match Path::new(f).strip_prefix(root) { Ok(p) => vc_core::paths::slashes(&p.to_string_lossy()), Err(_) => vc_core::paths::slashes(f) } };
        let mut k = Karte::default();
        let index = |dateien: &mut Vec<String>, f: String| dateien.iter().position(|d| *d == f).unwrap_or_else(|| { dateien.push(f); dateien.len() - 1 });
        for (nr, textzeile) in zeilen {
            let e = match herkunft.get(textzeile - 1) {
                Some(h) => { let medium = medien.iter().any(|m| *m == h.file); Eintrag { datei: index(&mut k.dateien, rel(&h.file)), zeile: h.line, erzeugt: h.generated || medium } }
                None => Eintrag { datei: index(&mut k.dateien, rel(haupt)), zeile: 0, erzeugt: true },
            };
            k.zeilen.insert(*nr, e);
        }
        k.namen = namen.iter().flat_map(|n| [(n.scalar, false), (n.array, true)].into_iter().filter(|x| x.0).map(|x| (n.long.clone(), n.short.clone(), x.1))).collect();
        k
    }

    pub fn erzeugt(&self, nr: u32) -> bool { self.zeilen.get(&nr).is_some_and(|e| e.erzeugt) }
    /// Datei und Zeile zu einer BASIC-Zeile (nicht für erzeugte Zeilen)
    pub fn quelle(&self, nr: u32) -> Option<(&str, usize)> {
        self.zeilen.get(&nr).filter(|e| !e.erzeugt).and_then(|e| Some((self.dateien.get(e.datei)?.as_str(), e.zeile)))
    }
    /// BASIC-Zeile zu einer Quellzeile (nicht erzeugte)
    pub fn nummer(&self, datei: &str, zeile: usize) -> Option<u32> {
        let i = self.dateien.iter().position(|d| d == datei)?;
        self.zeilen.iter().find(|(_, e)| e.datei == i && e.zeile == zeile && !e.erzeugt).map(|(n, _)| *n)
    }
    /// Erste erzeugte Zeilennummer, wenn alle ab ihr erzeugt sind (Loader und Anhang am Programmende)
    pub fn erzeugt_ab(&self) -> Option<u32> {
        let mut ab = None;
        for (n, e) in &self.zeilen { if e.erzeugt { ab.get_or_insert(*n); } else { ab = None; } }
        ab
    }

    pub fn json(&self) -> Value {
        json!({ "format": 1, "files": self.dateien, "lines": self.zeilen.iter().map(|(n, e)| json!([n, e.datei, e.zeile, e.erzeugt as u8])).collect::<Vec<_>>(), "names": self.namen.iter().map(|n| json!([n.0, n.1, n.2 as u8])).collect::<Vec<_>>() })
    }
    pub fn aus_json(v: &Value) -> Option<Karte> {
        if v["format"] != 1 { return None; }
        let s = |x: &Value| x.as_str().map(String::from);
        Some(Karte {
            dateien: v["files"].as_array()?.iter().filter_map(s).collect(),
            zeilen: v["lines"].as_array()?.iter().filter_map(|l| Some((l[0].as_u64()? as u32, Eintrag { datei: l[1].as_u64()? as usize, zeile: l[2].as_u64()? as usize, erzeugt: l[3].as_u64()? != 0 }))).collect(),
            namen: v["names"].as_array()?.iter().filter_map(|n| Some((s(&n[0])?, s(&n[1])?, n[2].as_u64()? != 0))).collect(),
        })
    }
    pub fn lesen(pfad: &Path) -> Option<Karte> { serde_json::from_str(&std::fs::read_to_string(pfad).ok()?).ok().and_then(|v| Karte::aus_json(&v)) }
}

/// Spaltenbereich (in Zeichen) der Anweisung Nummer `anweisung` (nach `:`), hinter `nach_then`-mal `THEN`, in der Quellzeile. `gesamt` = Zahl der
/// Anweisungen der Zeile im Speicher; passt die Quellzeile nicht dazu (etwa nach `#define` mit `:`), gibt es keine Markierung.
pub fn spalte(quelle: &str, anweisung: usize, nach_then: usize, gesamt: usize) -> Option<(usize, usize)> {
    let z: Vec<char> = quelle.chars().collect();
    let mut i = 0;
    while i < z.len() && z[i].is_whitespace() { i += 1; }
    while i < z.len() && z[i].is_ascii_digit() { i += 1; }
    while i < z.len() && z[i].is_whitespace() { i += 1; }
    if z.get(i) == Some(&'@') { let mut j = i + 1; while j < z.len() && (z[j].is_ascii_alphanumeric() || z[j] == '_') { j += 1; } if z.get(j) == Some(&':') { i = j + 1; } }
    let wort = |k: usize, w: &str| w.chars().enumerate().all(|(n, c)| z.get(k + n).is_some_and(|x| x.to_ascii_uppercase() == c));
    let (mut quote, mut grenzen, mut k) = (false, vec![i], i);
    let mut ende = z.len();
    while k < z.len() {
        let c = z[k];
        if c == '"' { quote = !quote; }
        else if !quote && wort(k, "REM") { ende = z.len(); break; }
        else if !quote && c == ':' { grenzen.push(k + 1); }
        k += 1;
    }
    if grenzen.len() != gesamt { return None; }
    let mut von = *grenzen.get(anweisung)?;
    let bis = grenzen.get(anweisung + 1).map_or(ende, |g| g - 1);
    let (mut quote, mut gesehen) = (false, 0);
    let mut k = von;
    while gesehen < nach_then && k < bis {
        if z[k] == '"' { quote = !quote; }
        if !quote && wort(k, "THEN") { gesehen += 1; k += 4; von = k; continue; }
        k += 1;
    }
    if gesehen < nach_then { return None; }
    while von < bis && z[von].is_whitespace() { von += 1; }
    let mut bis = bis;
    while bis > von && z[bis - 1].is_whitespace() { bis -= 1; }
    (bis > von).then_some((von, bis))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vc_basic::SourceLine;

    #[test]
    fn karte_mit_erzeugten_zeilen_und_medien() {
        let h = vec![SourceLine::new("/p/a.bas", 1), SourceLine::new("/p/bild.vcsprite", 1), SourceLine { generated: true, ..SourceLine::new("/p/a.bas", 2) }];
        let k = Karte::neu(&[(10, 1), (20, 2), (30, 3), (40, 4)], &h, &["/p/bild.vcsprite".into()], "/p/a.bas", Path::new("/p"), &[]);
        assert_eq!(k.quelle(10), Some(("a.bas", 1)));
        assert_eq!((k.quelle(20), k.quelle(30), k.quelle(40)), (None, None, None));
        assert_eq!(k.erzeugt_ab(), Some(20));
        assert_eq!(k.nummer("a.bas", 1), Some(10));
        assert_eq!(k.nummer("a.bas", 2), None, "nur die erzeugte Zeile zeigt auf Zeile 2");
        assert_eq!(Karte::aus_json(&k.json()), Some(k));
    }

    #[test]
    fn spalten_der_anweisung() {
        let q = "30 FOR I=1 TO 3 : PRINT \":\";I : NEXT";
        let t = |a| spalte(q, a, 0, 3).map(|(v, b)| &q[v..b]);
        assert_eq!((t(0), t(1), t(2)), (Some("FOR I=1 TO 3"), Some("PRINT \":\";I"), Some("NEXT")));
        let q = "@start: IF A THEN B=1:C=2";
        assert_eq!(spalte(q, 0, 0, 2).map(|(v, b)| &q[v..b]), Some("IF A THEN B=1"));
        assert_eq!(spalte(q, 0, 1, 2).map(|(v, b)| &q[v..b]), Some("B=1"));
        assert_eq!(spalte(q, 1, 0, 2).map(|(v, b)| &q[v..b]), Some("C=2"));
        assert_eq!(spalte("10 X=1 REM a:b", 0, 0, 1), Some((3, 14)));
        assert_eq!(spalte("10 A:B", 0, 0, 3), None, "Zahl der Anweisungen passt nicht");
    }
}
