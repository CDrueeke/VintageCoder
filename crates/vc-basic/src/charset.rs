// SPDX-License-Identifier: GPL-3.0-or-later
//! `B202`: Großbuchstaben in einer Zeichenkette eines Commodore-Programms. `A–Z` wird zu PETSCII `$C1–$DA` (`petscii::from_ascii`), und das sind
//! im Startzeichensatz Grafikzeichen; Großschrift auf dem Bildschirm schreibt man im Quelltext klein (dev#51).
//!
//! Gemeldet wird nur, wo der Startzeichensatz Großschrift/Grafik ist (VICE 3.10, 2026-12-14: C64, C128 mit 40 und 80 Zeichen, VC-20, Plus/4,
//! C16). Nicht beim PET (8032 und 8296 starten mit Klein-/Großschrift), nicht beim MEGA65 (nicht gemessen) und nicht beim Atari.
//!
//! Die Warnung entfällt für das ganze Programm, wenn es den Zeichensatz erkennbar umschaltet: `{lower}` bzw. `{$0e}` in einer Zeichenkette,
//! `CHR$(14)`, `POKE` auf das Zeichensatz-Register des Systems (auch `V+24` mit `V=53248`) oder ein eingebundener Zeichensatz mit `loader`.
use crate::check::CheckOptions;
use crate::dialect::Dialect;
use std::collections::HashMap;
use vc_core::{msg, Diagnostic, Range};

pub const CODE: &str = "B202";

/// Register, deren Beschreiben den Zeichensatz umstellt; `None`: auf diesem System wird nicht gewarnt
fn registers(system: &str) -> Option<&'static [u32]> {
    Some(match system {
        "c64" => &[0xD018],
        "c128" => &[0xD018, 0x0A2C],      // $0A2C: Schatten, aus dem der Editor $D018 neu schreibt
        "vic20" => &[0x9005],
        "plus4" | "c16" => &[0xFF13],
        _ => return None,
    })
}

/// Wird auf diesem System gewarnt?
pub fn applies(system: &str) -> bool { registers(system).is_some() }

/// Zeichenketten einer Zeile (Zeichenpositionen samt Anführungszeichen) und der übrige Code: klein, ohne Leerzeichen, ohne Zeichenketten und
/// ohne den Text nach `REM`. Kommentar- und Direktivenzeilen (`;`, `#`) liefern nichts.
fn scan(line: &str) -> (Vec<(usize, usize)>, String) {
    let t = line.trim_start();
    if t.starts_with(';') || t.starts_with('#') { return (vec![], String::new()); }
    let ch: Vec<char> = line.chars().collect();
    let (mut strings, mut code, mut i, mut data) = (vec![], String::new(), 0, false);
    let word = |i: usize, w: &str| w.chars().enumerate().all(|(k, c)| ch.get(i + k).map_or(false, |x| x.eq_ignore_ascii_case(&c)));
    while i < ch.len() {
        let c = ch[i];
        if c == '"' {
            let end = ch[i + 1..].iter().position(|x| *x == '"').map_or(ch.len(), |p| i + p + 2);
            strings.push((i, end));
            code.push('"');
            i = end;
            continue;
        }
        if c == ':' { data = false; }
        let start = i == 0 || !ch[i - 1].is_ascii_alphabetic();
        if !data && start && word(i, "rem") { break; }
        if word(i, "data") { data = true; }
        if c != ' ' { code.push(c.to_ascii_lowercase()); }
        i += 1;
    }
    (strings, code)
}

/// Text einer Zeichenkette ohne Anführungszeichen und `{…}`-Angaben, dazu die Angaben
fn parts(s: &str) -> (String, Vec<&str>) {
    let (mut plain, mut refs, mut rest) = (String::new(), vec![], s.trim_matches('"'));
    while let Some(a) = rest.find('{') {
        plain.push_str(&rest[..a]);
        match rest[a..].find('}') {
            Some(b) => { refs.push(&rest[a + 1..a + b]); rest = &rest[a + b + 1..]; }
            None => { rest = &rest[a..]; break; }
        }
    }
    plain.push_str(rest);
    (plain, refs)
}

/// Zahl als Text: dezimal, `$hex`
fn number(s: &str) -> Option<u32> { match s.strip_prefix('$') { Some(h) => u32::from_str_radix(h, 16).ok(), None => s.parse().ok() } }

/// Summe bzw. Differenz aus Zahlen und Variablen mit bekanntem Wert (`53248+24`, `v+24`)
fn value(expr: &str, vars: &HashMap<&str, u32>) -> Option<u32> {
    let (mut sum, mut sign) = (0i64, 1i64);
    let mut rest = expr;
    loop {
        let end = rest.find(['+', '-']).unwrap_or(rest.len());
        let term = &rest[..end];
        sum += sign * i64::from(number(term).or_else(|| vars.get(term).copied())?);
        if end == rest.len() { break; }
        sign = if rest.as_bytes()[end] == b'+' { 1 } else { -1 };
        rest = &rest[end + 1..];
    }
    u32::try_from(sum).ok()
}

/// Schaltet das Programm (alle Zeilen aller Dateien) den Zeichensatz erkennbar um?
pub fn switches(src: &str, d: &Dialect, system: &str) -> bool {
    let Some(regs) = registers(system) else { return false };
    let mut codes = vec![];
    for line in src.lines() {
        let t = line.trim().to_ascii_lowercase();
        // eingebundener Zeichensatz mit `loader`: der Build schreibt die Register selbst
        if t.starts_with("#include") && t.contains("loader") && t.contains(".vcchar") { return true; }
        let (strings, code) = scan(line);
        let ch: Vec<char> = line.chars().collect();
        for (a, b) in strings {
            let s: String = ch[a..b].iter().collect();
            if parts(&s).1.iter().any(|r| vc_core::chars::parse_ref(vc_core::chars::Family::Petscii, r, &|n| d.control_code(n)).map_or(false, |(c, _)| c == 0x0E)) { return true; }
        }
        codes.push(code);
    }
    let statements: Vec<&str> = codes.iter().flat_map(|c| c.split(':')).collect();
    // feste Werte (`v=53248`), mit oder ohne Zeilennummer und `let`
    let mut vars: HashMap<&str, u32> = HashMap::new();
    for s in &statements {
        let s = s.trim_start_matches(|c: char| c.is_ascii_digit());
        if let Some((n, v)) = s.strip_prefix("let").unwrap_or(s).split_once('=') {
            if let (true, Some(v)) = (!n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric()), number(v)) { vars.insert(n, v); }
        }
    }
    statements.iter().any(|s| {
        ["chr$(14)", "chr$($0e)", "chr$($e)"].iter().any(|p| s.contains(p))
            || s.match_indices("poke").any(|(i, _)| s[i + 4..].split_once(',').and_then(|(a, _)| value(a, &vars)).map_or(false, |a| regs.contains(&a)))
    })
}

/// Zeichenketten mit Großbuchstaben, ohne Rücksicht auf Umschaltungen (die prüft [`switches`])
pub fn find(src: &str, file: &str, system: &str) -> Vec<Diagnostic> {
    if !applies(system) { return vec![]; }
    let mut out = vec![];
    for (n, line) in src.lines().enumerate() {
        let ch: Vec<char> = line.chars().collect();
        for (a, b) in scan(line).0 {
            let s: String = ch[a..b].iter().collect();
            if !parts(&s).0.chars().any(|c| c.is_ascii_uppercase()) { continue; }
            out.push(Diagnostic::warning(CODE, file, n + 1, msg!("diag-basic-b202-uppercase-in-string")).with_range(Range { line: n + 1, col: a + 1, end_line: n + 1, end_col: b + 1 }));
        }
    }
    out
}

/// Die Prüfung des Builds: `src` ist das ganze Programm (Einbindungen aufgelöst)
pub fn check(src: &str, file: &str, d: &Dialect, o: &CheckOptions, system: Option<&str>) -> Vec<Diagnostic> {
    match system {
        Some(s) if o.on(CODE) && applies(s) && !switches(src, d, s) => find(src, file, s),
        _ => vec![],
    }
}
