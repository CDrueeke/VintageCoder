// SPDX-License-Identifier: GPL-3.0-or-later
//! Zerlegung einer Quelltextzeile in Token-Arten (Assembler, strukturiertes BASIC) – die Farben wählt die Oberfläche.
use crate::lang::Lang;
use std::collections::HashSet;

/// Art eines Tokens
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Plain, Comment, Str, Num, Hex, Bin, Bad, Directive, Mnemonic, Label, Symbol, Keyword, Register }

pub const BASIC_KEYWORDS: &[&str] = &["if", "then", "else", "elseif", "endif", "for", "to", "step", "next", "while", "wend", "do", "loop", "until", "repeat", "const", "include", "gosub", "goto", "return", "print", "poke", "peek", "dim", "data", "read", "restore", "input", "end", "rem", "let", "and", "or", "not", "sub", "endsub", "proc", "endproc", "call", "blob"];

/// Eingebaute Funktionen des Assemblers (nur mit folgender Klammer)
pub const ASM_FUNCTIONS: &[&str] = &["sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sqrt", "pow", "exp", "log", "log2", "log10", "int", "floor", "ceil", "round", "abs", "sign", "min", "max", "len", "range", "next", "align"];

/// Schlüsselwort-Bereiche (Bytes in `line`) einer nummerierten CBM-BASIC-Zeile; leer, wenn die Zeile keine Zeilennummer hat oder kein CBM-Dialekt geladen ist
fn native_keywords(line: &str) -> Vec<(usize, usize)> {
    let t = line.trim_start(); if !t.starts_with(|c: char| c.is_ascii_digit()) { return vec![]; }
    let Some(d) = crate::editor_names::name_dialect() else { return vec![] };
    let crate::editor_names::NameDialect::Cbm(d) = &*d else { return vec![] };
    let lead = line.len() - t.len(); let digits = t.chars().take_while(char::is_ascii_digit).count();
    let off = lead + digits + (t[digits..].len() - t[digits..].trim_start().len());
    vc_basic::keyword_spans(&line[off..], d).into_iter().map(|(a, b)| (a + off, b + off)).collect()
}

/// Ein Wort (Bytebereich `ws..we`), in dem der Tokenizer Schlüsselwörter findet, in Teile zerlegen: Schlüsselwörter, Zahlen, Rest; `None`, wenn keines darin liegt
fn split_run(kw: &[(usize, usize)], ws: usize, we: usize, line: &str) -> Option<Vec<(usize, usize, Kind)>> {
    let inside: Vec<&(usize, usize)> = kw.iter().filter(|(a, e)| *a >= ws && *e <= we).collect();
    if inside.is_empty() { return None; }
    let mut parts = vec![]; let mut p = ws;
    let rest = |a: usize, e: usize, parts: &mut Vec<(usize, usize, Kind)>| { if e > a { parts.push((a, e, if line[a..e].chars().all(|c| c.is_ascii_digit()) { Kind::Num } else { Kind::Plain })); } };
    for (a, e) in inside { rest(p, *a, &mut parts); parts.push((*a, *e, Kind::Keyword)); p = *e; }
    rest(p, we, &mut parts);
    Some(parts)
}

/// Zerlegt eine Zeile in (Bereich, Art)
pub fn tokens(line: &str, lang: Lang, mn: &HashSet<String>, nums: Option<&vc_basic::numbers::Scan>) -> Vec<(usize, usize, Kind)> { tokens_q(line, lang, mn, nums, true) }

/// Was die Färbung einer BASIC-Zeile über den ganzen Text wissen muss
#[derive(Default)]
pub struct BasicCtx {
    /// `'` leitet einen Kommentar ein (Atari, strukturiertes BASIC); sonst gilt der Commodore-Tokenizer
    pub quote_comment: bool,
    /// lange Variablennamen (Commodore): `rem` zählt nur am Wortanfang
    pub long_names: bool,
    /// Namen aus `#define` (sie werden vor dem Tokenisieren ersetzt)
    pub defines: Vec<String>,
}

impl BasicCtx {
    /// Aus dem ganzen Text der Datei (Commodore: mit dem geladenen Dialekt)
    pub fn of(text: &str, quote_comment: bool) -> BasicCtx {
        if quote_comment { return BasicCtx { quote_comment, ..Default::default() }; }
        let long_names = crate::editor_names::name_dialect().is_some_and(|d| matches!(&*d, crate::editor_names::NameDialect::Cbm(d) if vc_basic::longnames::active(&[text], vc_basic::longnames::Target::Cbm(d))));
        let defines = text.lines().filter_map(|l| l.trim_start().strip_prefix("#define")).filter_map(|r| r.split_whitespace().next()).map(str::to_string).collect();
        BasicCtx { quote_comment, long_names, defines }
    }
}

/// Ab welchem Byte ist die BASIC-Zeile Kommentar durch `REM` (Atari und Turbo BASIC XL auch `.`, `R.` und `--` am Anweisungsanfang)? Nach `REM` ist alles Text,
/// auch Schlüsselwörter, Zahlen und `"…"` (dev#110). Zeichenketten, `DATA`-Werte, `{…}` und Labelnamen enthalten keinen Kommentar; `'` erledigt [`tokens_c`].
fn rem_start(line: &str, ctx: &BasicCtx) -> Option<usize> {
    let t = line.trim_start(); if t.starts_with('#') { return None; }
    let numbered = t.starts_with(|c: char| c.is_ascii_digit());
    let off = line.len() - t.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let rest = &line[off..];
    let word = |c: char| c.is_alphanumeric() || c == '_';
    // Commodore ohne lange Namen: wie der Tokenizer, also auch mitten im Wort (`forrem`)
    if !ctx.quote_comment && !ctx.long_names {
        if let Some(d) = crate::editor_names::name_dialect() {
            if let crate::editor_names::NameDialect::Cbm(d) = &*d {
                // Labels, `asm.`-Marken und `#define`-Namen ersetzt der Build vorher: ausblenden (Längen bleiben)
                let mut mask = String::with_capacity(rest.len());
                let mut i = 0;
                while let Some(c) = rest[i..].chars().next() {
                    let lang = |from: usize| rest[from..].find(|c: char| !(word(c) || c == '.')).map_or(rest.len(), |p| from + p);
                    let mut end = i + c.len_utf8();
                    let hide = if c == '@' || rest[i..].get(..4).is_some_and(|h| h.eq_ignore_ascii_case("asm.")) { end = lang(end); true }
                        else if word(c) { end = rest[i..].find(|c: char| !word(c)).map_or(rest.len(), |p| i + p); ctx.defines.iter().any(|n| *n == rest[i..end]) }
                        else if c == '"' { end = rest[end..].find('"').map_or(rest.len(), |p| end + p + 1); false }
                        else { false };
                    // ein Wort, das kein `#define` ist, Zeichen für Zeichen (der Tokenizer findet Wörter auch darin)
                    if hide { mask.extend(std::iter::repeat(' ').take(end - i)); } else { mask.push_str(&rest[i..end]); }
                    i = end;
                }
                return vc_basic::keyword_spans(&mask, d).into_iter().find(|(a, b)| mask[*a..*b].eq_ignore_ascii_case("rem")).map(|(a, _)| off + a);
            }
        }
    }
    let ch: Vec<(usize, char)> = rest.char_indices().collect();
    let at = |k: usize| ch.get(k).map_or(' ', |x| x.1);
    let (mut i, mut stmt, mut data) = (0, true, false);
    while i < ch.len() {
        let c = ch[i].1;
        if c.is_whitespace() { i += 1; continue; }
        if c == '"' { i += 1; while i < ch.len() && ch[i].1 != '"' { i += 1; } i += 1; stmt = false; continue; }
        if c == '{' { while i < ch.len() && ch[i].1 != '}' { i += 1; } i += 1; continue; }
        // `DATA` reicht im Atari-BASIC bis zum Zeilenende, sonst bis zum Doppelpunkt
        if data { if c == ':' && !(ctx.quote_comment && numbered) { data = false; stmt = true; } i += 1; continue; }
        if ctx.quote_comment && c == '\'' { return None; }
        if c == ':' { stmt = true; i += 1; continue; }
        if c == '@' { i += 1; while i < ch.len() && word(at(i)) { i += 1; } if at(i) == ':' { i += 1; } continue; }
        if ctx.quote_comment && stmt && ((c == '.' && !at(i + 1).is_ascii_digit()) || (matches!(c, 'r' | 'R') && at(i + 1) == '.') || (c == '-' && at(i + 1) == '-')) { return Some(off + ch[i].0); }
        if word(c) {
            let st = i; while i < ch.len() && (word(at(i)) || at(i) == '$') { i += 1; }
            let w: String = ch[st..i].iter().map(|x| x.1.to_ascii_lowercase()).collect();
            let rem = if ctx.quote_comment { w == "rem" } else if ctx.long_names { w.starts_with("rem") } else { w.contains("rem") };
            if rem { return Some(off + ch[st + if ctx.quote_comment { 0 } else { w.find("rem").unwrap_or(0) }].0); }
            data = w == "data"; stmt = false; continue;
        }
        stmt = false; i += 1;
    }
    None
}

/// Wie [`tokens`]; `quote_comment`: im BASIC leitet `'` einen Kommentar ein (Atari, strukturiertes BASIC). In den Commodore-Dialekten ist es kein Kommentar (Warnung `B167`).
pub fn tokens_q(line: &str, lang: Lang, mn: &HashSet<String>, nums: Option<&vc_basic::numbers::Scan>, quote_comment: bool) -> Vec<(usize, usize, Kind)> {
    tokens_c(line, lang, mn, nums, &BasicCtx { quote_comment, ..Default::default() })
}

/// Wie [`tokens_q`], mit dem Wissen über die ganze BASIC-Datei ([`BasicCtx::of`])
pub fn tokens_c(line: &str, lang: Lang, mn: &HashSet<String>, nums: Option<&vc_basic::numbers::Scan>, ctx: &BasicCtx) -> Vec<(usize, usize, Kind)> {
    if lang == Lang::Basic && vc_basic::longnames::is_directive(line) { let a = line.len() - line.trim_start().len(); return vec![(a, line.trim_end().len(), Kind::Directive)]; }   // `#longnames`
    // Zeilen, die mit `;` beginnen, sind in BASIC ganz Kommentar (wie beim Build); `PRINT A;B` bleibt Code
    if lang == Lang::Basic && line.trim_start().starts_with(';') { return vec![(line.len() - line.trim_start().len(), line.len(), Kind::Comment)]; }
    let quote_comment = ctx.quote_comment;
    // `REM`-Rest: nur der Teil davor wird zerlegt, der Rest ist Kommentar
    let (line, rem) = match (lang == Lang::Basic).then(|| rem_start(line, ctx)).flatten() { Some(p) => (&line[..p], Some((p, line.len()))), None => (line, None) };
    let b: Vec<(usize, char)> = line.char_indices().collect();
    let mut out = vec![]; let mut i = 0; let mut stmt_seen = false;
    let at = |k: usize| b.get(k).map(|x| x.1);
    let pos = |k: usize| b.get(k).map(|x| x.0).unwrap_or(line.len());
    // Nummeriertes BASIC (CBM): Schlüsselwörter stehen auch ohne Leerzeichen (`fori=1to10`); der Tokenizer des Übersetzers sagt, wo (nur mit geladenem Dialekt)
    let kw = if lang == Lang::Basic { native_keywords(line) } else { vec![] };
    while i < b.len() {
        let c = b[i].1; let start = i;
        if c.is_whitespace() { i += 1; continue; }
        if lang == Lang::Asm && (c == ';' || (c == '/' && at(i + 1) == Some('/'))) || lang == Lang::Basic && quote_comment && c == '\'' { out.push((pos(i), line.len(), Kind::Comment)); break; }
        // Zeichenliteral wie im Assembler ('x', auch ';' und '"'): darin beginnt weder ein Kommentar noch eine Zeichenkette
        if lang == Lang::Asm && c == '\'' && at(i + 2) == Some('\'') { i += 3; out.push((pos(start), pos(i), Kind::Str)); continue; }
        // anonyme Labels: `-`/`+` (auch mehrfach) allein am Zeilenanfang oder als gesamter Operand
        if lang == Lang::Asm && (c == '+' || c == '-') {
            let mut j = i; while at(j) == Some(c) { j += 1; }
            let rest_empty = b[j..].iter().all(|x| x.1.is_whitespace()) || { let r = line[pos(j)..].trim_start(); r.starts_with(';') || r.starts_with("//") };
            let alone = at(j).map_or(true, |d| d.is_whitespace() || d == ';');
            if alone && ((!stmt_seen && out.is_empty()) || (stmt_seen && rest_empty)) {
                out.push((pos(i), pos(j), Kind::Label)); i = j; stmt_seen = true; continue;
            }
        }
        if c == '"' { i += 1; while i < b.len() && b[i].1 != '"' { i += 1; } i = (i + 1).min(b.len()); out.push((pos(start), pos(i), Kind::Str)); continue; }
        // BASIC mit geladenem Dialekt: Hex- und Binärzahlen kommen aus der Erkennung des Übersetzers (Typkennzeichen `A$` sind keine Zahlen)
        if let (Lang::Basic, Some(sc)) = (lang, nums) {
            if c == '$' || c == '%' {
                if let Some(l) = sc.lits.iter().find(|l| l.start == i) {
                    i = l.end.max(i + 1);
                    out.push((pos(start), pos(i), if l.value.is_none() { Kind::Bad } else if l.radix == 16 { Kind::Hex } else { Kind::Bin }));
                } else { i += 1; out.push((pos(start), pos(i), Kind::Plain)); }
                stmt_seen = true; continue;
            }
        }
        if c == '$' || c == '%' && at(i + 1).map_or(false, |d| d == '0' || d == '1') || c.is_ascii_digit() {
            i += 1; while i < b.len() && (b[i].1.is_ascii_alphanumeric() || b[i].1 == '_') { i += 1; }
            if c.is_ascii_digit() { if let Some(parts) = split_run(&kw, pos(start), pos(i), line) { out.extend(parts); continue; } }   // `1to10`: Zahl, Schlüsselwort, Zahl
            // Kommazahl: 2.5, 1e3, 1.5e-2
            if lang == Lang::Asm && c.is_ascii_digit() {
                if at(i) == Some('.') && at(i + 1).map_or(false, |d| d.is_ascii_digit()) { i += 1; while i < b.len() && (b[i].1.is_ascii_alphanumeric() || b[i].1 == '_') { i += 1; } }
                if matches!(at(i.wrapping_sub(1)), Some('e' | 'E')) && matches!(at(i), Some('+' | '-')) && at(i + 1).map_or(false, |d| d.is_ascii_digit()) { i += 1; while i < b.len() && b[i].1.is_ascii_digit() { i += 1; } }
            }
            out.push((pos(start), pos(i), Kind::Num)); stmt_seen = true; continue;
        }
        if c.is_alphabetic() || c == '_' || c == '.' || c == '@' {
            i += 1; while i < b.len() && (b[i].1.is_alphanumeric() || b[i].1 == '_' || b[i].1 == '.' ) { i += 1; }
            let w = &line[pos(start)..pos(i)]; let lw = w.to_ascii_lowercase();
            let colon = at(i) == Some(':');
            let kind = match lang {
                Lang::Asm => {
                    if colon && !stmt_seen { i += 1; Kind::Label }
                    else if !stmt_seen && w.starts_with('.') { stmt_seen = true; Kind::Directive }
                    else if !stmt_seen && mn.contains(&lw) { stmt_seen = true; Kind::Mnemonic }
                    else if matches!(lw.as_str(), "a" | "x" | "y" | "z" | "s" | "sp") { Kind::Register }
                    else if ASM_FUNCTIONS.contains(&lw.as_str()) && at(i) == Some('(') { stmt_seen = true; Kind::Keyword }
                    else if w.contains('.') || (stmt_seen && !w.is_empty() && !w.starts_with('.') && false) { Kind::Symbol }
                    else { stmt_seen = true; Kind::Plain }
                }
                Lang::Basic => {
                    if w.starts_with('@') { Kind::Label }
                    else if let Some(parts) = split_run(&kw, pos(start), pos(i), line) { out.extend(parts); continue; }
                    else if BASIC_KEYWORDS.contains(&lw.as_str()) { Kind::Keyword } else { Kind::Plain }
                }
                Lang::Plain | Lang::Markdown => Kind::Plain,
            };
            out.push((pos(start), pos(i), kind)); continue;
        }
        i += 1; out.push((pos(start), pos(i), Kind::Plain));
    }
    if let Some((a, b)) = rem { out.push((a, b, Kind::Comment)); }
    out
}


#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(line: &str) -> Vec<(String, &'static str)> {
        let mn: HashSet<String> = ["lda", "bne", "jmp", "sta"].iter().map(|s| s.to_string()).collect();
        tokens(line, Lang::Asm, &mn, None).into_iter().map(|(a, b, k)| (line[a..b].to_string(), match k {
            Kind::Plain => "plain", Kind::Comment => "comment", Kind::Str => "str", Kind::Num => "num", Kind::Hex => "hex", Kind::Bin => "bin", Kind::Bad => "bad", Kind::Directive => "dir",
            Kind::Mnemonic => "mn", Kind::Label => "label", Kind::Symbol => "sym", Kind::Keyword => "kw", Kind::Register => "reg",
        })).collect()
    }
    fn has(line: &str, text: &str, kind: &str) -> bool { kinds(line).iter().any(|(t, k)| t == text && *k == kind) }

    #[test]
    fn zeichenliteral_ist_kein_kommentar() {
        let mn: HashSet<String> = ["cmp".to_string()].into_iter().collect();
        for zeile in ["  cmp #';' ; Trenner", "  cmp #'\"' // Anfuehrung"] {
            let t = tokens(zeile, Lang::Asm, &mn, None);
            let a = zeile.find('\'').unwrap();
            assert!(t.contains(&(a, a + 3, Kind::Str)), "{t:?}");
            assert_eq!(t.last().unwrap().2, Kind::Comment);
            assert_eq!(t.last().unwrap().0, a + 4, "{t:?}");
        }
    }
    #[test]
    fn semikolonzeile_ist_in_basic_ganz_kommentar() {
        let mn = HashSet::new();
        let zeile = "  ; POKE 16 @asm_x";
        assert_eq!(tokens_q(zeile, Lang::Basic, &mn, None, false), vec![(2, zeile.len(), Kind::Comment)]);
        assert!(tokens_q("PRINT A;B", Lang::Basic, &mn, None, false).iter().all(|t| t.2 != Kind::Comment));
    }

    /// Wörter, die als Schlüsselwort, Zahl oder Zeichenkette gefärbt sind, und der Kommentar (dev#110)
    fn teile(line: &str, quote: bool) -> (Vec<String>, Option<String>) {
        let mn = HashSet::new();
        let toks = tokens_q(line, Lang::Basic, &mn, None, quote);
        let code = toks.iter().filter(|t| matches!(t.2, Kind::Keyword | Kind::Num | Kind::Str)).map(|t| line[t.0..t.1].to_string()).collect();
        let com = toks.iter().find(|t| t.2 == Kind::Comment).map(|t| line[t.0..t.1].to_string());
        (code, com)
    }

    #[test]
    fn rem_ist_bis_zum_zeilenende_kommentar() {
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        crate::editor_names::select_name_dialect(&data, "cbm_v2");
        // Commodore: nichts nach REM wird gefärbt
        assert_eq!(teile("10 rem print for goto 100 \"x\"", false), (vec!["10".into()], Some("rem print for goto 100 \"x\"".into())));
        assert_eq!(teile("20 print 1:REM for", false).1.as_deref(), Some("REM for"));
        assert_eq!(teile("rem data for", false), (vec![], Some("rem data for".into())));   // Labels-Modus
        assert_eq!(teile("30 forrem to", false), (vec!["30".into(), "for".into()], Some("rem to".into())));   // wie der Tokenizer
        // kein Kommentar: Zeichenkette, DATA-Wert, Labelname, Direktive
        assert_eq!(teile("40 print \"rem for\"", false).1, None);
        assert_eq!(teile("50 data rem,1", false).1, None);
        assert_eq!(teile("@bremse: print 1", false).1, None);
        assert_eq!(teile("#define BREMSE 1", false).1, None);
        // Atari und strukturiertes BASIC
        assert_eq!(teile("10 REM FOR 1 TO 2", true).1.as_deref(), Some("REM FOR 1 TO 2"));
        assert_eq!(teile("  rem for", true), (vec![], Some("rem for".into())));
        assert_eq!(teile("10 . for", true).1.as_deref(), Some(". for"));
        assert_eq!(teile("10 X=1:R. for", true).1.as_deref(), Some("R. for"));
        assert_eq!(teile("10 -- for", true).1.as_deref(), Some("-- for"));   // Turbo BASIC XL
        assert_eq!(teile("10 PREMIUM=1:X=.5", true).1, None);
        assert_eq!(teile("10 DATA A,REM:x", true).1, None);
        assert_eq!(teile("10 A=1 ' rem", true).1.as_deref(), Some("' rem"));
    }

    #[test]
    fn apostroph_ist_in_commodore_kein_kommentar() {
        let mn = HashSet::new();
        let k = |q: bool| tokens_q("10 print 1 ' hallo", Lang::Basic, &mn, None, q).into_iter().filter(|t| t.2 == Kind::Comment).count();
        assert_eq!((k(true), k(false)), (1, 0));
    }

    #[test]
    fn nummeriertes_basic_ohne_leerzeichen_zeigt_schluesselwoerter() {
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        if !data.join("basic/cbm_v2.dialect.json").exists() { return; }
        crate::editor_names::select_name_dialect(&data, "cbm_v2");
        let mn: HashSet<String> = HashSet::new();
        let kinds = |l: &str| tokens(l, Lang::Basic, &mn, None).into_iter().map(|(a, b, k)| (l[a..b].to_string(), k)).collect::<Vec<_>>();
        let k = kinds("10 fori=1to10");
        assert!(k.contains(&("for".into(), Kind::Keyword)) && k.contains(&("to".into(), Kind::Keyword)), "{k:?}");
        assert!(k.contains(&("i".into(), Kind::Plain)) && k.contains(&("10".into(), Kind::Num)), "{k:?}");
        // mit Leerzeichen wie bisher
        let k = kinds("10 for i = 1 to 10"); assert_eq!(k.iter().filter(|x| x.1 == Kind::Keyword).count(), 2, "{k:?}");
        // ohne Zeilennummer (strukturiertes BASIC): unverändert, ganzes Wort zählt
        let k = kinds("fori = 1"); assert!(!k.iter().any(|x| x.1 == Kind::Keyword), "{k:?}");
    }

    #[test]
    fn slash_comments_and_float_numbers() {
        assert!(has("lda #1 // Kommentar", "// Kommentar", "comment"));
        assert!(has(".byte 2.5, 1e3, 1.5e-2", "2.5", "num"));
        assert!(has(".byte 2.5, 1e3, 1.5e-2", "1e3", "num"));
        assert!(has(".byte 2.5, 1e3, 1.5e-2", "1.5e-2", "num"));
        assert!(!kinds(".byte 2.5").iter().any(|(_, k)| *k == "sym"));
    }

    #[test]
    fn basic_numbers_get_their_own_colours_and_suffixes_stay_plain() {
        let d = vc_basic::Dialect::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data"), "cbm_v2").unwrap();
        let line = "10 A$=\"$FF\":POKE $D020,%00001110:X=$G";
        let sc = vc_basic::numbers::scan_line(line, &vc_basic::numbers::Lexicon::Cbm(&d), &Default::default());
        let mn = HashSet::new();
        let k: Vec<(String, &str)> = tokens(line, Lang::Basic, &mn, Some(&sc)).into_iter().map(|(a, b, k)| (line[a..b].to_string(), match k { Kind::Hex => "hex", Kind::Bin => "bin", Kind::Bad => "bad", Kind::Str => "str", Kind::Plain => "plain", _ => "other" })).collect();
        let has = |t: &str, kind: &str| k.iter().any(|(x, y)| x == t && *y == kind);
        assert!(has("$D020", "hex") && has("%00001110", "bin") && has("$G", "bad") == false && has("$", "bad"), "{k:?}");
        assert!(has("\"$FF\"", "str"), "Zeichenkette bleibt Text: {k:?}");
        assert!(has("$", "plain") || k.iter().any(|(x, y)| x == "$" && *y == "plain"), "Typkennzeichen A$ ist keine Zahl: {k:?}");
    }

    #[test]
    fn anonymous_labels() {
        assert!(has("- dex", "-", "label"));
        assert!(has("+ nop", "+", "label"));
        assert!(has("  bne -", "-", "label"));
        assert!(has("  jmp ++ ; weiter", "++", "label"));
        // Rechenzeichen im Ausdruck bleiben normal
        assert!(!has("  lda #1 - 1", "-", "label"));
        assert!(!has(".byte 1 + 2", "+", "label"));
    }

    #[test]
    fn math_functions_need_a_parenthesis() {
        assert!(has(".byte round(sin(1))", "round", "kw"));
        assert!(has(".byte round(sin(1))", "sin", "kw"));
        assert!(!has(".byte max", "max", "kw"));
        assert!(has(".byte max(1, 2)", "max", "kw"));
    }
}
