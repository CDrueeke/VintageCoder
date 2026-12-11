// SPDX-License-Identifier: GPL-3.0-or-later
//! Hover im nativen BASIC (`.bas`, `.lst`, `.tur`) **ohne Sprachdienst und ohne Oberfläche**: Zahlen in allen Darstellungen (Zahlenpass),
//! die Kurzhilfe zu BASIC-Wörtern (`vc_ide::basicwords`), das Chipregister zur Adresse (Name, Zugriff, Text, Bitfelder) und die **Zerlegung des Wertes** hinter `poke` bzw. `peek(a) or m`.
//! Konzept `Konzept-POKE-Designer.md`, Stufe 0 und 7.3. Die Karte gehört zur Stelle unter dem **Mauszeiger** (der Aufrufer liefert Zeile
//! und Spalte aus der Mausposition, nie vom Textcursor).
use crate::editor_names::{chips_for, name_dialect_for, scan_basic, NameDialect};
use std::path::Path;
use vc_ide::chipmap::{RegInfo, BitInfo};

/// Hover-Karte: Zeichenbereich der Stelle (Spaltenindizes, Ende ausgeschlossen) und Markdown
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card { pub start: usize, pub end: usize, pub md: String }

/// Zugriff im Klartext (nie nur das Kürzel)
pub fn access_text(a: &str) -> String {
    match a { "rw" => vc_i18n::t!("basichover-lesen-und-schreiben-rw"), "r" => vc_i18n::t!("basichover-nur-lesen-r"), "w" => vc_i18n::t!("basichover-nur-schreiben-w"), _ => vc_i18n::t!("basichover-zugriff-unbekannt") }
}

/// Wert eines Feldes `lo..lo+width` aus `v`
pub fn field_value(b: &BitInfo, v: u32) -> u32 { (v >> b.lo) & ((1u32 << b.width.min(8)) - 1) }
fn field_mask(b: &BitInfo) -> u32 { (((1u32 << b.width.min(8)) - 1) << b.lo) & 0xFF }
fn bits_text(b: &BitInfo) -> String { if b.width <= 1 { format!("{}", b.lo) } else { format!("{}–{}", b.lo + b.width - 1, b.lo) } }

// ---------------- kleiner Ausdrucksauswerter (nur Konstantes) ----------------

fn parse_num(s: &str) -> Option<i64> {
    let s: String = s.chars().filter(|c| *c != '_').collect();
    if let Some(h) = s.strip_prefix('$') { return i64::from_str_radix(h, 16).ok(); }
    if let Some(b) = s.strip_prefix('%') { return i64::from_str_radix(b, 2).ok(); }
    if !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()) { return s.parse().ok(); }
    None
}

/// Summe/Differenz aus Zahlen und Variablen, die weiter oben als `name = konstante` stehen
fn eval(text: &str, line: usize, expr: &str, depth: u8) -> Option<i64> {
    let ch: Vec<char> = expr.chars().collect();
    let (mut total, mut sign, mut i, mut any) = (0i64, 1i64, 0usize, false);
    while i < ch.len() {
        let c = ch[i];
        if c.is_whitespace() { i += 1; continue; }
        if c == '+' { sign = 1; i += 1; continue; }
        if c == '-' { sign = -1; i += 1; continue; }
        let st = i;
        while i < ch.len() && (ch[i].is_ascii_alphanumeric() || matches!(ch[i], '$' | '%' | '_' | '.')) { i += 1; }
        if st == i { return None; }
        let tok: String = ch[st..i].iter().collect();
        let v = match parse_num(&tok) {
            Some(v) => v,
            None => { if depth > 2 { return None; } resolve_var(text, line, &tok, depth + 1)? }
        };
        total += sign * v; sign = 1; any = true;
    }
    any.then_some(total)
}

/// Letzte Zuweisung `name = konstante` vor Zeile `line` (nur geradlinig, kein Sprung-/Schleifenmodell)
fn resolve_var(text: &str, line: usize, name: &str, depth: u8) -> Option<i64> {
    let lname = name.to_ascii_lowercase();
    if lname.chars().next()?.is_ascii_digit() { return None; }
    let lines: Vec<&str> = text.lines().collect();
    for l in (0..line.min(lines.len())).rev() {
        for stmt in split_statements(lines[l]).into_iter().rev() {
            let s = strip_line_number(stmt.2.trim()).trim();
            let s = s.strip_prefix("let ").or_else(|| s.strip_prefix("LET ")).unwrap_or(s);
            let Some((lhs, rhs)) = s.split_once('=') else { continue };
            if lhs.trim().eq_ignore_ascii_case(&lname) { return eval(text, l, rhs, depth); }
        }
    }
    None
}

fn strip_line_number(s: &str) -> &str { s.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start() }

/// Anweisungen einer Zeile (an `:` außerhalb von Anführungszeichen): (Anfang, Ende, Text), Zeichenindizes
fn split_statements(line: &str) -> Vec<(usize, usize, String)> {
    let ch: Vec<char> = line.chars().collect();
    let (mut out, mut st, mut q) = (vec![], 0usize, false);
    for (i, c) in ch.iter().enumerate() {
        if *c == '"' { q = !q }
        if *c == ':' && !q { out.push((st, i, ch[st..i].iter().collect())); st = i + 1; }
    }
    out.push((st, ch.len(), ch[st..].iter().collect()));
    out
}

/// `poke a, w` in einer Anweisung: Zeichenbereiche von Adresse und Wert (ohne Randleerzeichen)
struct PokeStmt { a: (usize, usize), w: (usize, usize) }

fn find_poke(line: &str, stmt: (usize, usize)) -> Option<PokeStmt> {
    let ch: Vec<char> = line.chars().collect();
    let mut i = stmt.0;
    while i < stmt.1 && (ch[i].is_whitespace() || ch[i].is_ascii_digit()) { i += 1; }
    // Zeilennummer kann nur am Zeilenanfang stehen; ein Stück Ziffern direkt vor `poke` ist dort die Zeilennummer
    if stmt.1 - i < 4 || !ch[i..i + 4].iter().collect::<String>().eq_ignore_ascii_case("poke") { return None; }
    i += 4;
    let (mut depth, mut q, mut comma) = (0i32, false, None);
    for j in i..stmt.1 {
        match ch[j] { '"' => q = !q, '(' if !q => depth += 1, ')' if !q => depth -= 1, ',' if !q && depth == 0 => { comma = Some(j); break } _ => {} }
    }
    let comma = comma?;
    let trim = |mut s: usize, mut e: usize| { while s < e && ch[s].is_whitespace() { s += 1 } while e > s && ch[e - 1].is_whitespace() { e -= 1 } (s, e) };
    Some(PokeStmt { a: trim(i, comma), w: trim(comma + 1, stmt.1) })
}

/// Wert hinter `poke`: absolut oder `peek(a) or m` / `peek(a) and m`
enum Val { Abs(i64), Or(i64), And(i64) }

fn eval_value(text: &str, line: usize, w: &str) -> Option<Val> {
    let lw = w.trim();
    let low = lw.to_ascii_lowercase();
    if low.starts_with("peek(") {
        let close = lw.find(')')?;
        let rest = lw[close + 1..].trim();
        let r = rest.to_ascii_lowercase();
        if let Some(m) = r.strip_prefix("or") { return eval(text, line, &rest[rest.len() - m.len()..], 0).map(Val::Or); }
        if let Some(m) = r.strip_prefix("and") { return eval(text, line, &rest[rest.len() - m.len()..], 0).map(Val::And); }
        return None;
    }
    eval(text, line, lw, 0).map(Val::Abs)
}

// ---------------- BASIC-Wort an der Stelle ----------------

/// Ein Wort der Zeile: Zeichenbereich und Schlüssel der Hilfedatenbank
struct Word { start: usize, end: usize, key: String }

/// Steht `name` irgendwo links einer Zuweisung oder als Zählvariable? Dann ist es eine Variable, kein Wort eines anderen Dialekts.
fn is_variable(text: &str, name: &str) -> bool {
    text.lines().any(|l| split_statements(l).into_iter().any(|(_, _, st)| {
        let mut s = strip_line_number(st.trim()).to_ascii_uppercase();
        for p in ["LET ", "FOR ", "DIM "] { if let Some(r) = s.strip_prefix(p) { s = r.trim_start().to_string(); } }
        s.strip_prefix(name).map_or(false, |r| matches!(r.trim_start().chars().next(), Some('=' | '(')))
    }))
}

/// BASIC-Wort unter der Spalte `col`; Zeichenketten, Kommentare, `DATA`-Werte, Marken und Namen liefern nichts. Wörter, die nur ein
/// anderer Dialekt kennt, kommen mit (die Karte sagt dann, wo es sie gibt).
fn word_at(data: &Path, nd: &NameDialect, dialect: &str, text: &str, line: &str, col: usize) -> Option<Word> {
    let ch: Vec<char> = line.chars().collect();
    if col >= ch.len() { return None; }
    let own = vc_ide::basicwords::words(data, dialect);
    let all: Vec<String> = vc_ide::basicwords::dialect_list(data).into_iter().flat_map(|d| d.2).collect();
    let (atari, turbo) = match nd { NameDialect::Atari(d) => (true, d.turbo), NameDialect::Cbm(_) => (false, false) };
    // Direktiven (`#include` …) erklärt `basicinfo`; in Turbo BASIC XL ist `# name` eine Marke
    let trimmed = line.trim_start();
    if trimmed.starts_with(';') || (trimmed.starts_with('#') && !(turbo && trimmed.starts_with("# "))) { return None; }
    let long = match nd {
        NameDialect::Cbm(d) => vc_basic::longnames::active(&[text], vc_basic::longnames::Target::Cbm(d)),
        NameDialect::Atari(_) => true,
    };
    let word_char = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let found = |start: usize, end: usize, key: &str| Some(Word { start, end, key: key.to_string() });

    // Klassisches Commodore-BASIC: der Tokenizer findet Wörter auch ohne Leerzeichen (`fori=1to10`)
    let mut classic: Vec<(usize, usize)> = vec![];
    if let (NameDialect::Cbm(d), false) = (nd, long) {
        let skip = ch.iter().take_while(|c| c.is_whitespace() || c.is_ascii_digit()).count();
        let rest: String = ch[skip..].iter().collect();
        let chars_to = |b: usize| skip + rest[..b].chars().count();
        classic = vc_basic::keyword_spans(&rest, d).into_iter().map(|(a, b)| (chars_to(a), chars_to(b))).collect();
    }

    let mut i = 0;
    while i < ch.len() && (ch[i].is_whitespace() || ch[i].is_ascii_digit()) { i += 1; }
    let mut at_start = true;
    let mut skip_name = false; // hinter PROC, EXEC, `#`, `GO#` steht ein Markenname
    while i < ch.len() && i <= col {
        let c = ch[i];
        if c == ' ' { i += 1; continue; }
        if c == '"' { i += 1; while i < ch.len() && ch[i] != '"' { i += 1; } i += 1; at_start = false; continue; }
        if c == '{' { while i < ch.len() && ch[i] != '}' { i += 1; } i += 1; continue; }
        if c == ':' { at_start = true; i += 1; continue; }
        if c == '@' { i += 1; while i < ch.len() && word_char(ch[i]) { i += 1; } at_start = false; continue; }
        if atari && c == '\'' { return None; }
        if turbo {
            let next = ch.get(i + 1).copied().unwrap_or(' ');
            let upper = |a: usize, n: usize| -> String { ch[a.min(ch.len())..(a + n).min(ch.len())].iter().collect::<String>().to_ascii_uppercase() };
            let special: Option<(String, usize)> =
                if at_start && c == '-' && next == '-' { Some(("--".into(), 2)) }
                else if at_start && c == '-' && upper(i + 1, 4) == "MOVE" { Some(("-MOVE".into(), 5)) }
                else if at_start && c == '*' && matches!(next.to_ascii_uppercase(), 'F' | 'B' | 'L') { Some((upper(i, 2), 2)) }
                else if at_start && c == '#' { Some(("#".into(), 1)) }
                else if c == '%' && (upper(i + 1, 3) == "PUT" || upper(i + 1, 3) == "GET") { Some((upper(i, 4), 4)) }
                else { None };
            if let Some((key, n)) = special {
                if col < i + n { return found(i, i + n, &key); }
                if key == "--" { return None; }
                skip_name = key == "#";
                i += n; at_start = false; continue;
            }
        }
        if c == '?' {
            if col == i { return found(i, i + 1, if atari { "?" } else { "PRINT" }); }
            i += 1; at_start = false; continue;
        }
        if (c == '$' || c == '%') && ch.get(i + 1).map_or(false, char::is_ascii_hexdigit) {
            i += 1; while i < ch.len() && word_char(ch[i]) { i += 1; }
            at_start = false; continue;
        }
        if c.is_ascii_digit() { while i < ch.len() && (ch[i].is_ascii_digit() || ch[i] == '.') { i += 1; } at_start = false; continue; }
        if !(c.is_ascii_alphabetic() || c == '_') { i += 1; at_start = false; continue; }

        // ganzes Wort samt `$`
        let st = i;
        let mut j = i;
        while j < ch.len() && word_char(ch[j]) { j += 1; }
        let plain: String = ch[st..j].iter().collect::<String>().to_ascii_uppercase();
        let with_suffix = ch.get(j).filter(|c| matches!(c, '$' | '#')).map(|c| format!("{plain}{c}"));
        let (mut end, mut name) = match &with_suffix { Some(w) if all.contains(w) => (j + 1, w.clone()), _ => (j, plain.clone()) };

        if skip_name { skip_name = false; i = j; continue; }
        if let (NameDialect::Cbm(_), false) = (nd, long) {
            // ein Wort, das nur ein anderer Dialekt kennt (`do`, `color` im BASIC V2)
            let whole_foreign = name.len() >= 2 && !own.contains(&name) && all.contains(&name) && !is_variable(text, &name);
            if whole_foreign && col >= st && col < end { return found(st, end, &name); }
            // nur Treffer, die in diesem Wort beginnen (hinter `@` oder in Texten sucht die Schleife nicht)
            if let Some(&(a, b)) = classic.iter().find(|(a, b)| col >= *a && col < *b && *a >= st && *a < j) {
                return found(a, b, &vc_ide::basicwords::key_of(&ch[a..b].iter().collect::<String>()));
            }
            if col < j { return None; }
            i = j; at_start = false; continue;
        }

        if atari {
            // `GO TO`, `GO#`, `TIME$=`
            if plain == "GO" {
                if turbo && ch.get(j) == Some(&'#') { name = "GO#".into(); end = j + 1; }
                else {
                    let mut k = j; while ch.get(k) == Some(&' ') { k += 1; }
                    if ch.get(k..k + 2).map_or(false, |w| w.iter().collect::<String>().eq_ignore_ascii_case("to")) { name = "GO TO".into(); end = k + 2; }
                }
            }
            if turbo && at_start && name == "TIME$" && ch[end..].iter().find(|c| **c != ' ') == Some(&'=') { name = "TIME$=".into(); }
            // Abkürzung mit Punkt (`PR.`, `G.`): die erste Anweisung der Tabelle, die so beginnt
            if at_start && ch.get(end) == Some(&'.') && !own.contains(&name) {
                if let NameDialect::Atari(d) = nd {
                    if let Some((n, _)) = d.statements.iter().find(|(n, _)| n.starts_with(&name) && n.chars().all(|c| c.is_ascii_alphabetic() || c == ' ')) { name = vc_ide::basicwords::key_of(n); end += 1; }
                }
            }
        }
        let key = vc_ide::basicwords::key_of(&name);
        let known = own.contains(&key);
        if col >= st && col < end {
            if known { return found(st, end, &key); }
            return (all.contains(&key) && !is_variable(text, &key)).then(|| Word { start: st, end, key });
        }
        match key.as_str() {
            "REM" if known => return None,
            "DATA" if known => { if atari { return None; } while end < ch.len() && ch[end] != ':' { end += 1; } }
            "PROC" | "EXEC" | "GO#" if turbo => skip_name = true,
            _ => {}
        }
        at_start = matches!(key.as_str(), "THEN" | "ELSE");
        i = end.max(st + 1);
    }
    None
}

// ---------------- Karten ----------------

fn register_block(r: &RegInfo, show_bits: bool) -> String {
    let doc = if r.doc.is_empty() { String::new() } else { format!(" – {}", r.doc) };
    let mut md = format!("**{} `{}`** (`${:04X}`), {}{}\n", vc_i18n::t!("basichover-register"), r.label(), r.addr, access_text(&r.access), doc);
    if show_bits && !r.bits.is_empty() {
        md.push_str(&format!("\n{}\n", vc_i18n::t!("basichover-feld-bits-bedeutung")));
        for b in &r.bits { md.push_str(&format!("| {} | {} | {} |\n", b.name, bits_text(b), b.doc)); }
    }
    md
}

fn decomposition(r: &RegInfo, v: u32, kind: &Val) -> String {
    if r.bits.is_empty() { return String::new(); }
    let mut md = String::from("\n| Feld | Bits | Wert | Bedeutung |\n|---|---|---|---|\n");
    let mut changed: Vec<String> = vec![];
    for b in &r.bits {
        let m = field_mask(b);
        let involved = match kind { Val::Abs(_) => true, Val::Or(_) => v & m != 0, Val::And(_) => v & m != m };
        if !involved { continue; }
        let fv = field_value(b, v);
        md.push_str(&format!("| {} | {} | {} | {} |\n", b.name, bits_text(b), fv, b.doc));
        changed.push(if b.width <= 1 { format!("{}={}", b.name, fv) } else { format!("{}={}", b.name, fv) });
    }
    if changed.is_empty() { return String::new(); }
    let lead = match kind { Val::Abs(_) => format!("{} ", vc_i18n::t!("basichover-dieser-wert-v-setzt", v = &v)), Val::Or(_) => format!("{} ", vc_i18n::t!("basichover-or-v-setzt-bits-der-felder", v = &v)), Val::And(_) => format!("{} ", vc_i18n::t!("basichover-and-v-loescht-bits-der-felder", v = &v)) };
    md.push_str(&format!("\n{}{}.\n", lead, changed.join(", ")));
    md
}

/// Karte für die Stelle (`line`, `col`: Zeilen- und Zeichenindex, null-basiert) im BASIC-Text; `None`, wo es nichts zu sagen gibt
/// (Kommentar, Zeichenkette, Namen). `data`, `target` (z. B. `c64`) und `dialect` (z. B. `cbm_v2`) bestimmen
/// Zahlenpass und Chipregister.
pub fn hover(data: &Path, target: &str, dialect: &str, text: &str, line: usize, col: usize) -> Option<Card> {
    let nd = name_dialect_for(data, dialect)?;
    let map = chips_for(data, target);
    let line_text = text.lines().nth(line)?;
    let t = line_text.trim_start();
    if t.starts_with(';') { return None; }
    let long = vc_basic::longnames::has_directive(text);
    let sc = scan_basic(&nd, line_text, long);
    let ch: Vec<char> = line_text.chars().collect();
    let hit = |s: usize, e: usize| col >= s && col < e;
    let slice = |s: usize, e: usize| -> String { ch[s.min(ch.len())..e.min(ch.len())].iter().collect() };
    let o = vc_basic::numbers::NumberOptions { whole_words: long, ..vc_basic::numbers::defaults() };
    let lookup = |a: i64| -> Option<&RegInfo> { if (0..=0xFFFF).contains(&a) { map.as_deref().and_then(|m| m.lookup(a as u32)) } else { None } };
    // 0. Stelle liegt auf einem BASIC-Wort (Meldungen des Zahlenpasses an dieser Stelle gehen vor)
    if !sc.notes.iter().any(|n| hit(n.start, n.end)) {
        if let Some(w) = word_at(data, &nd, dialect, text, line_text, col) {
            if let Some(md) = vc_ide::basicwords::card(data, &w.key, dialect) { return Some(Card { start: w.start, end: w.end, md }); }
        }
    }
    // Zeile mit POKE?
    let poke = split_statements(line_text).into_iter().find_map(|(s, e, _)| find_poke(line_text, (s, e)));

    // 1. Stelle liegt in der Adresse eines POKE (Zahl oder `v + 21`)
    if let Some(p) = &poke {
        if hit(p.a.0, p.a.1) {
            let expr = slice(p.a.0, p.a.1);
            let addr = eval(text, line, &expr, 0)?;
            let mut md = if parse_num(expr.trim()).is_some() { vc_lsp::value_hover(expr.trim(), addr) } else { format!("**{}** = `{}` = `${:04X}`\n", expr.trim(), addr, addr.rem_euclid(0x10000)) };
            if (0..=0xFFFF).contains(&addr) { if let Some(r) = lookup(addr) { md.push('\n'); md.push_str(&register_block(r, true)); } }
            if let Some(n) = sc.notes.iter().find(|n| hit(n.start, n.end)) { md.push_str(&format!("\n{}: {}\n", n.code, n.message)); }
            return Some(Card { start: p.a.0, end: p.a.1, md: md });
        }
        // 2. Stelle liegt im Wert eines POKE
        if hit(p.w.0, p.w.1) {
            let addr = eval(text, line, &slice(p.a.0, p.a.1), 0);
            let wtxt = slice(p.w.0, p.w.1);
            let kind = eval_value(text, line, &wtxt);
            let (v, label_span) = match &kind { Some(Val::Abs(v)) | Some(Val::Or(v)) | Some(Val::And(v)) => (*v, p.w), None => return number_card(&sc, &ch, col, &o, &nd, None) };
            let mut md = String::new();
            let num_span = sc.nums.iter().find(|n| hit(n.start, n.end)).map(|n| (n.start, n.end));
            md.push_str(&vc_lsp::value_hover(&match num_span { Some((s, e)) => slice(s, e), None => wtxt.clone() }, v));
            if !(0..=255).contains(&v) { md.push_str(&format!("\n{}\n", vc_i18n::t!("basichover-poke-verlangt-0-255-sonst-illegal"))); }
            if let (Some(a), Some(k)) = (addr, &kind) {
                if let Some(r) = lookup(a) {
                    md.push('\n'); md.push_str(&register_block(r, false));
                    if (0..=255).contains(&v) { md.push_str(&decomposition(r, v as u32, k)); }
                }
            }
            let _ = label_span;
            let (s, e) = num_span.unwrap_or(p.w);
            return Some(Card { start: s, end: e, md });
        }
    }
    number_card(&sc, &ch, col, &o, &nd, map.as_deref())
}

/// Allgemeine Zahlenkarte (Zahlenpass) mit Registerzeile bei Adressen
fn number_card(sc: &vc_basic::numbers::Scan, ch: &[char], col: usize, o: &vc_basic::numbers::NumberOptions, nd: &NameDialect, map: Option<&vc_ide::chipmap::ChipMap>) -> Option<Card> {
    use vc_basic::numbers::{replacement, Lexicon};
    let hit = |s: usize, e: usize| col >= s && col < e;
    let slice = |s: usize, e: usize| -> String { ch[s.min(ch.len())..e.min(ch.len())].iter().collect() };
    if let Some(l) = sc.lits.iter().find(|l| hit(l.start, l.end)) {
        let tx = slice(l.start, l.end);
        let notes: Vec<&vc_basic::numbers::Note> = sc.notes.iter().filter(|n| hit(n.start, n.end) || (n.start >= l.start && n.end <= l.end)).collect();
        let Some(v) = l.value else {
            let mut md = format!("**{tx}** – {}\n\n", vc_i18n::t!("basichover-ungueltige-zahl"));
            for n in &notes { md.push_str(&format!("- {}: {}\n", n.code, n.message)); }
            return Some(Card { start: l.start, end: l.end, md });
        };
        let mut md = vc_lsp::value_hover(&tx, v as i64);
        let bits = if l.radix == 16 { l.digits * 4 } else { l.digits };
        md.push_str(&format!("{}\n", vc_i18n::t!("basichover-breite-bits-bit-p2-ziffern", bits = &bits, p2 = &l.digits)));
        if let (Some(m), Some(n)) = (map, sc.nums.iter().find(|n| n.start == l.start)) {
            if n.role == vc_basic::numbers::Role::Address { if let Some(r) = m.lookup(n.value) { md.push('\n'); md.push_str(&register_block(r, true)); } }
        }
        let new = match nd { NameDialect::Cbm(d) => replacement(l, &Lexicon::Cbm(d), o), NameDialect::Atari(d) => replacement(l, &Lexicon::Atari(d), o) };
        if let Some(n) = new { if n == l.text { md.push_str(&format!("\n{}\n", vc_i18n::t!("basichover-erzeugt-n-der-dialekt-liest-es", n = &n))); } else { md.push_str(&format!("\n{}\n", vc_i18n::t!("basichover-erzeugt-n-dezimalzahl", n = &n))); } }
        if l.in_data { md.push_str(&format!("\n{}\n", vc_i18n::t!("basichover-data-element-wird-beim-bauen-umgewandelt"))); }
        for n in notes.iter().filter(|n| !n.error) { md.push_str(&format!("\n{}: {}\n", n.code, n.message)); }
        return Some(Card { start: l.start, end: l.end, md });
    }
    if let Some(n) = sc.nums.iter().find(|n| n.radix == 10 && hit(n.start, n.end)) {
        let tx = slice(n.start, n.end);
        let mut md = vc_lsp::value_hover(&tx, n.value as i64);
        if n.role == vc_basic::numbers::Role::Address { if let Some(r) = map.and_then(|m| m.lookup(n.value)) { md.push('\n'); md.push_str(&register_block(r, true)); } }
        return Some(Card { start: n.start, end: n.end, md });
    }
    let n = sc.notes.iter().find(|n| hit(n.start, n.end))?;
    Some(Card { start: n.start, end: n.end, md: format!("**{}** {}: {}", n.code, if n.error { vc_i18n::t!("basichover-fehler") } else { vc_i18n::t!("basichover-hinweis") }, n.message) })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn data() -> std::path::PathBuf { std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
    fn h(text: &str, line: usize, col: usize) -> Option<Card> { hover(&data(), "c64", "cbm_v2", text, line, col) }

    #[test]
    fn address_in_poke_shows_register_and_bit_fields() {
        let c = h("poke 53265, 59\n", 0, 7).unwrap();
        assert_eq!((c.start, c.end), (5, 10));
        for s in ["vic2.ctrl1", "$D011", "lesen und schreiben (rw)", "| BMM | 5 | Bitmap-Modus |", "YSCROLL"] { assert!(c.md.contains(s), "{s}: {}", c.md); }
    }

    #[test]
    fn value_in_poke_is_decomposed_into_fields() {
        let c = h("poke 53265, 59\n", 0, 13).unwrap();
        assert_eq!((c.start, c.end), (12, 14));
        for s in ["| BMM | 5 | 1 | Bitmap-Modus |", "| DEN | 4 | 1 |", "| YSCROLL | 2–0 | 3 |", "| ECM | 6 | 0 |", "setzt:"] { assert!(c.md.contains(s), "{s}: {}", c.md); }
    }

    #[test]
    fn or_mask_lists_only_the_touched_fields() {
        let c = h("poke 53265, peek(53265) or 32\n", 0, 28).unwrap();
        assert!(c.md.contains("| BMM | 5 | 1 |") && !c.md.contains("| DEN |") && c.md.contains("`or 32` setzt"), "{}", c.md);
        let c = h("poke 53265, peek(53265) and 223\n", 0, 29).unwrap();
        assert!(c.md.contains("`and 223` löscht") && c.md.contains("| BMM | 5 | 0 |") && !c.md.contains("| DEN |"), "{}", c.md);
    }

    #[test]
    fn base_variable_is_resolved_when_it_stands_above() {
        let t = "v = 53248\npoke v + 21, 7\n";
        let c = h(t, 1, 8).unwrap();
        assert!(c.md.contains("53269") && c.md.contains("$D015") && c.md.contains("vic2.spena"), "{}", c.md);
        // unbekannte Variable: keine Karte (nie raten)
        assert!(h("poke q + 21, 7\n", 0, 7).is_none());
    }

    #[test]
    fn hex_and_binary_literals_show_the_register_too() {
        let c = h("poke $d020, %0110\n", 0, 7).unwrap();
        assert!(c.md.contains("vic2.border") && c.md.contains("Rahmenfarbe"), "{}", c.md);
        let c = h("poke $d020, %0110\n", 0, 14).unwrap();
        assert!(c.md.contains("`%0110`") || c.md.contains("%0110"), "{}", c.md);
    }

    #[test]
    fn nothing_in_comments_strings_or_names() {
        assert!(h("; poke 53265, 59\n", 0, 8).is_none());
        assert!(h("print \"53265\"\n", 0, 8).is_none());
        assert!(h("x = 1 : y = x\n", 0, 0).is_none());
    }

    fn word(dialect: &str, target: &str, text: &str, line: usize, col: usize) -> String {
        hover(&data(), target, dialect, text, line, col).map(|c| format!("{}..{} {}", c.start, c.end, c.md.lines().next().unwrap_or(""))).unwrap_or_default()
    }

    #[test]
    fn keyword_card_for_every_dialect() {
        for (d, t, src, col, head) in [("cbm_v2", "c64", "10 print \"x\"", 4, "**PRINT**"), ("vic_basic_2", "vic20", "poke 36879,8", 1, "**POKE**"),
            ("basic35", "plus4", "graphic 1,1", 2, "**GRAPHIC**"), ("basic7", "c128", "movspr 1,100,100", 0, "**MOVSPR**"),
            ("basic65", "mega65", "screen 320,200,2", 0, "**SCREEN**"), ("atari_basic", "atari8", "10 graphics 8", 5, "**GRAPHICS**"),
            ("turbo_basic_xl", "atari8", "dpoke 88,0", 0, "**DPOKE**")] {
            assert!(word(d, t, src, 0, col).contains(head), "{d}: {}", word(d, t, src, 0, col));
        }
    }

    #[test]
    fn keyword_card_shows_syntax_example_and_dialects() {
        let c = h("poke 53280, 0\n", 0, 1).unwrap();
        assert_eq!((c.start, c.end), (0, 4));
        assert!(c.md.contains("`poke ") && c.md.contains("```\n") && c.md.contains("Dialekte: ") && c.md.contains("BASIC V2"), "{}", c.md);
    }

    #[test]
    fn abbreviations_and_glued_words() {
        assert!(word("cbm_v2", "c64", "? \"a\"", 0, 0).starts_with("0..1 **PRINT**"));
        assert!(word("cbm_v2", "c64", "fori=1to10:next", 0, 1).starts_with("0..3 **FOR**"));
        assert!(word("cbm_v2", "c64", "fori=1to10:next", 0, 6).starts_with("6..8 **TO**"));
        assert!(word("cbm_v2", "c64", "a$=left$(b$,2)", 0, 4).contains("**LEFT$**"));
        assert!(word("cbm_v2", "c64", "print tab(5)", 0, 7).contains("**TAB**"));
        assert!(word("atari_basic", "atari8", "pr. \"a\"", 0, 1).starts_with("0..3 **PRINT**"), "{}", word("atari_basic", "atari8", "pr. \"a\"", 0, 1));
        assert!(word("atari_basic", "atari8", "? \"a\"", 0, 0).contains("**?**"));
        assert!(word("atari_basic", "atari8", "go to 10", 0, 4).starts_with("0..5 **GO TO**"));
    }

    #[test]
    fn long_names_are_not_split_into_keywords() {
        assert_eq!(word("cbm_v2", "c64", "total = 1\nprint total", 1, 8), "");
        assert_eq!(word("cbm_v2", "c64", "#longnames\nscore = 1", 1, 2), "");
        // `color` als Variable ist kein fremdes Wort
        assert_eq!(word("cbm_v2", "c64", "color = 1\nprint color", 1, 8), "");
    }

    #[test]
    fn nothing_inside_strings_comments_data_and_labels() {
        assert_eq!(word("cbm_v2", "c64", "print \"poke\"", 0, 8), "");
        assert_eq!(word("cbm_v2", "c64", "rem poke 1,2", 0, 5), "");
        assert!(word("cbm_v2", "c64", "rem poke 1,2", 0, 1).contains("**REM**"));
        assert_eq!(word("cbm_v2", "c64", "data print,poke", 0, 12), "");
        assert!(word("cbm_v2", "c64", "data 1,2:print", 0, 10).contains("**PRINT**"));
        assert_eq!(word("cbm_v2", "c64", "goto @print", 0, 7), "");
        assert_eq!(word("atari_basic", "atari8", "x=1 ' print", 0, 7), "");
        assert_eq!(word("turbo_basic_xl", "atari8", "exec text", 0, 6), "");
    }

    #[test]
    fn turbo_signs() {
        for (src, col, head) in [("*f +", 0, "`*F`"), ("-move 1,2,3", 2, "**-MOVE**"), ("--", 1, "**--**"), ("# ende", 0, "**#**"), ("go# ende", 1, "**GO#**"), ("%put #1,x", 2, "**%PUT**"), ("time$ = \"120000\"", 1, "**TIME$=**")] {
            assert!(word("turbo_basic_xl", "atari8", src, 0, col).contains(head), "{src}: {}", word("turbo_basic_xl", "atari8", src, 0, col));
        }
    }

    #[test]
    fn foreign_word_says_where_it_exists() {
        let c = h("do\nloop\n", 0, 0).unwrap();
        assert!(c.md.contains("Gibt es in BASIC V2 nicht") && c.md.contains("BASIC 3.5"), "{}", c.md);
        let c = h("color 1,2\n", 0, 2).unwrap();
        assert!(c.md.starts_with("**COLOR**") && c.md.contains("nicht"), "{}", c.md);
    }

    #[test]
    fn plain_peek_address_shows_register() {
        let c = h("x = peek(53280)\n", 0, 11).unwrap();
        assert!(c.md.contains("vic2.border"), "{}", c.md);
    }

    #[test]
    fn value_out_of_range_warns() {
        let c = h("poke 53280, 300\n", 0, 13).unwrap();
        assert!(c.md.contains("0–255"), "{}", c.md);
    }

    #[test]
    fn line_numbers_do_not_confuse_the_poke_parser() {
        let c = h("10 poke 53265, 59\n", 0, 11).unwrap();
        assert!(c.md.contains("vic2.ctrl1"), "{}", c.md);
        let c = h("10 poke 53265, 59 : poke 53272, 21\n", 0, 33).unwrap();
        assert!(c.md.contains("21"), "{}", c.md);
    }
}
