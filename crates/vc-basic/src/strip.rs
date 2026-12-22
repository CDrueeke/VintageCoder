// SPDX-License-Identifier: GPL-3.0-or-later
//! Build-Option „REM weglassen“ (dev#111): wirkt auf den nummerierten Text (nach Labels und langen Namen), der Quelltext bleibt unverändert.
//!
//! * `REM` hinter Anweisungen entfällt samt Doppelpunkt; nach `THEN`/`ELSE` bleibt ein leeres `REM` stehen (sonst fehlt die Anweisung).
//! * Zeilen nur mit `REM` entfallen. Ist eine solche Zeile Sprungziel (`GOTO`, `GOSUB`, `THEN`, `ELSE`, `RUN`, `RESTORE`, `TRAP`, `RESUME`, `COLLISION`),
//!   bleibt sie als leeres `REM` stehen: keine Nummer und kein Sprungziel ändert sich.
//! * Berechnete Sprungziele (Atari, Turbo BASIC XL: `GOTO X*10`) lassen sich nicht vorhersagen: dann bleiben alle `REM`-Zeilen als leeres `REM` stehen.
//! * Zeichenketten und `DATA` bleiben unberührt. Entfallene Zeilen werden zu Leerzeilen, damit die Zuordnung Textzeile → BASIC-Zeile (Debugger) stimmt.
use crate::classic::keyword_spans;
use crate::dialect::Dialect;
use std::collections::{HashMap, HashSet};

/// Nummer und Anweisungsteil einer nummerierten Zeile
fn numbered(line: &str) -> Option<(u32, &str, &str)> {
    let t = line.trim_start();
    let digits = t.len() - t.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let num = t[..digits].parse().ok()?;
    let body = t[digits..].trim_start();
    Some((num, &line[..line.len() - body.len()], body))
}

/// Anweisungen vor dem `REM` ohne die Doppelpunkte davor
fn prefix(code: &str) -> &str {
    let mut p = code.trim_end();
    while let Some(r) = p.strip_suffix(':') { p = r.trim_end(); }
    // nur Doppelpunkte und Leerzeichen: keine Anweisung
    if p.chars().all(|c| c == ':' || c.is_whitespace()) { "" } else { p }
}

/// Muss hinter dem Teil davor eine Anweisung stehen?
fn needs_statement(p: &str) -> bool {
    let n = p.len();
    n >= 4 && p.is_char_boundary(n - 4) && (p[n - 4..].eq_ignore_ascii_case("then") || p[n - 4..].eq_ignore_ascii_case("else"))
}

/// Gemeinsamer Teil: `rem_at` liefert je Anweisungsteil die Stelle des `REM` und das Wort für die leere Fassung
fn apply(text: &str, targets: &HashSet<u32>, keep_all: bool, rem_at: &dyn Fn(&str) -> Option<(usize, &'static str)>) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    // Bei doppelten Nummern gilt die letzte Zeile (wie beim Tokenisieren)
    let mut last: HashMap<u32, usize> = HashMap::new();
    for (i, l) in lines.iter().enumerate() { if let Some((n, _, _)) = numbered(l) { last.insert(n, i); } }
    let mut gone: HashSet<u32> = HashSet::new();
    let mut out: Vec<String> = lines.iter().enumerate().map(|(i, l)| {
        let Some((num, head, body)) = numbered(l) else { return l.to_string() };
        let Some((at, bare)) = rem_at(body) else { return l.to_string() };
        let p = prefix(&body[..at]);
        if !p.is_empty() { return if needs_statement(p) { format!("{head}{p} {bare}") } else { format!("{head}{p}") }; }
        if keep_all || targets.contains(&num) { return format!("{}{bare}", if head.ends_with(' ') { head.to_string() } else { format!("{head} ") }); }
        if last.get(&num) == Some(&i) { gone.insert(num); }
        String::new()
    }).collect();
    for (i, l) in lines.iter().enumerate() { if numbered(l).is_some_and(|(n, _, _)| gone.contains(&n)) { out[i] = String::new(); } }
    out.join("\n")
}

/// Zahlen hinter einem Sprungwort: Ziffern und Leerzeichen bilden eine Zahl (`goto 1 00` ist 100), Kommas trennen
fn numbers_after(rest: &str, out: &mut HashSet<u32>) {
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == ' ' || c == ',')).unwrap_or(rest.len());
    for part in rest[..end].split(',') {
        let n: String = part.chars().filter(char::is_ascii_digit).collect();
        if let Ok(n) = n.parse() { out.insert(n); }
    }
}

const JUMPS: &[&str] = &["GOTO", "GOSUB", "THEN", "ELSE", "RUN", "RESTORE", "TRAP", "RESUME", "COLLISION", "LIST"];

/// Commodore
pub fn strip_cbm(text: &str, d: &Dialect) -> String {
    let mut targets = HashSet::new();
    for l in text.split('\n') {
        let Some((_, _, body)) = numbered(l) else { continue };
        let spans = keyword_spans(body, d);
        for (k, (a, b)) in spans.iter().enumerate() {
            let w = body[*a..*b].to_ascii_uppercase();
            let go_to = w == "TO" && k > 0 && body[spans[k - 1].0..spans[k - 1].1].eq_ignore_ascii_case("go");
            if go_to || JUMPS.contains(&w.as_str()) { numbers_after(&body[*b..], &mut targets); }
        }
    }
    apply(text, &targets, false, &|body| keyword_spans(body, d).into_iter().find(|(a, b)| body[*a..*b].eq_ignore_ascii_case("rem")).map(|(a, _)| (a, "REM")))
}

/// Kommentar einer Atari-Anweisungszeile: `REM` (auch `R.`), `.`, `'` oder (Turbo BASIC XL) `--` am Anweisungsanfang
fn atari_rem(body: &str) -> Option<(usize, &'static str)> {
    let b = body.as_bytes();
    let at = |k: usize| b.get(k).copied().unwrap_or(0);
    let (mut i, mut start) = (0, true);
    while i < b.len() {
        let c = b[i];
        if c == b' ' { i += 1; continue; }
        if c == b'"' { i += 1; while i < b.len() && b[i] != b'"' { i += 1; } i += 1; start = false; continue; }
        if c == b':' { start = true; i += 1; continue; }
        if start && (c == b'\'' || (c == b'.' && !at(i + 1).is_ascii_digit())) { return Some((i, "REM")); }
        if start && c == b'-' && at(i + 1) == b'-' { return Some((i, "--")); }
        if c.is_ascii_alphabetic() {
            let st = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'$') { i += 1; }
            let w = body[st..i].to_ascii_uppercase();
            let short = |full: &str| start && at(i) == b'.' && full.starts_with(&w);
            if start && (w == "REM" || short("REM")) { return Some((st, "REM")); }
            if start && (w == "DATA" || short("DATA")) { return None; }
            start = w == "THEN";
            continue;
        }
        start = false; i += 1;
    }
    None
}

/// Sprungziele eines Atari-Listings (ausgeschriebene Wörter); `true`: mindestens ein Ziel wird erst zur Laufzeit berechnet
fn atari_targets(listing: &str) -> (HashSet<u32>, bool) {
    let (mut targets, mut computed) = (HashSet::new(), false);
    for l in listing.split(['\n', '\u{9b}']) {
        let Some((_, _, body)) = numbered(l) else { continue };
        let b = body.as_bytes();
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'"' { i += 1; while i < b.len() && b[i] != b'"' { i += 1; } i += 1; continue; }
            if !b[i].is_ascii_alphabetic() { i += 1; continue; }
            let st = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'$') { i += 1; }
            let mut w = body[st..i].to_ascii_uppercase();
            if w == "REM" || w == "DATA" { break; }
            if w == "GO" && body[i..].trim_start().get(..2).is_some_and(|t| t.eq_ignore_ascii_case("TO")) { i = body.len() - body[i..].trim_start().len() + 2; w = "GOTO".into(); }
            if !matches!(w.as_str(), "GOTO" | "GOSUB" | "THEN" | "RESTORE" | "TRAP" | "LIST") { continue; }
            let rest = body[i..].trim_start();
            let arg = rest.split(':').next().unwrap_or("").trim();
            if w == "THEN" || w == "LIST" { numbers_after(rest, &mut targets); continue; }
            // `RESTORE` ohne Ziel und `#label` (Turbo) brauchen keine Zeilennummer
            if (w == "RESTORE" && arg.is_empty()) || arg.starts_with('#') { continue; }
            if !arg.is_empty() && arg.chars().all(|c| c.is_ascii_digit() || c == ' ' || c == ',') { numbers_after(arg, &mut targets); } else { computed = true; }
        }
    }
    (targets, computed)
}

/// Atari BASIC und Turbo BASIC XL; `listing`: das ausgeschriebene Listing desselben Textes (Abkürzungen wie `G.` sind dort aufgelöst)
pub fn strip_atari(text: &str, listing: &str) -> String {
    let (targets, computed) = atari_targets(listing);
    apply(text, &targets, computed, &atari_rem)
}
