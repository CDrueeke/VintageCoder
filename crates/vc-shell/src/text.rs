// SPDX-License-Identifier: GPL-3.0-or-later
//! Textdateien für den Code-Editor (E1.1): Lesen und Schreiben ohne Verlust (Zeilenenden, Endzeile bleiben), Färbung und Faltung aus `vc-ide-model`.
//! Der Text selbst und sein Verlauf liegen im Editor der Oberfläche (CodeMirror); Rust liefert Inhalt, Token-Arten und Faltbereiche.
use crate::docstore::Fehler;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::Path;
use std::sync::OnceLock;
use vc_ide_model::lang::Lang;
use vc_ide_model::syntax::{self, Kind};
use vc_ide_model::todo;

/// Befehlsnamen für die Färbung: alle Mnemonics der Prozessortabellen (`data/cpus/*.cpu.json`: NMOS 6502 samt illegalen Befehlen, 45GS02 samt Quad-Befehlen)
const CPUS: &[&str] = &[include_str!("../../../data/cpus/nmos6502.cpu.json"), include_str!("../../../data/cpus/45gs02.cpu.json")];
fn mnemonics() -> &'static HashSet<String> {
    static S: OnceLock<HashSet<String>> = OnceLock::new();
    S.get_or_init(|| {
        let mut s = HashSet::new();
        for text in CPUS {
            let Ok(v) = serde_json::from_str::<Value>(text) else { continue };
            for op in v["ops"].as_array().into_iter().flatten() { if let Some(m) = op.get(0).and_then(Value::as_str) { s.insert(m.to_ascii_lowercase()); } }
            for k in v["quadOps"].as_object().into_iter().flat_map(|o| o.keys()) { s.insert(k.to_ascii_lowercase()); }
        }
        s
    })
}

fn art(k: Kind) -> &'static str {
    match k { Kind::Comment => "comment", Kind::Str => "string", Kind::Num => "number", Kind::Hex => "hex", Kind::Bin => "bin", Kind::Bad => "bad", Kind::Directive => "directive",
        Kind::Mnemonic => "mnemonic", Kind::Label => "label", Kind::Symbol => "symbol", Kind::Keyword => "keyword", Kind::Register => "register", Kind::Plain => "plain" }
}

pub fn sprache(rel: &str) -> Lang { Lang::of(rel) }
fn sprach_name(l: Lang) -> &'static str { match l { Lang::Asm => "asm", Lang::Basic => "basic", Lang::Markdown => "markdown", Lang::Plain => "plain" } }
fn sprache_aus(s: &str) -> Lang { match s { "asm" => Lang::Asm, "basic" => Lang::Basic, "markdown" => Lang::Markdown, _ => Lang::Plain } }

fn io(rel: &str, e: &dyn std::fmt::Display) -> Fehler { Fehler::mit("datei-fehler", json!({ "rel": rel, "detail": e.to_string() })) }

/// Bytes → Text und Kodierung (`utf8`, `utf8-bom`, `windows-1252`). `None`: keine Textdatei (Nullbytes, UTF-16, oder kein UTF-8 und
/// voller Steuerzeichen). Solche Dateien würden beim Speichern zerstört und bleiben deshalb zu.
fn dekodiere(bytes: &[u8]) -> Option<(String, &'static str)> {
    if bytes.contains(&0) || bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) { return None; }
    let (text, bom, alt) = vc_core::textfile::zeichen(bytes);
    if alt && bytes.iter().any(|&b| b < 0x20 && !matches!(b, b'\t' | b'\n' | b'\r' | 0x0C | 0x1A)) { return None; }
    Some((text, if alt { "windows-1252" } else if bom { "utf8-bom" } else { "utf8" }))
}

/// Datei lesen. Fremde Kodierungen werden erkannt (`kodierung` im Ergebnis; gespeichert wird immer UTF-8 ohne BOM). Zeilenenden werden erkannt (`lf`, `crlf`, `gemischt`) und im Text auf `\n` vereinheitlicht; `datei_schreiben` stellt sie wieder her.
pub fn lesen(root: &Path, rel: &str) -> Result<Value, Fehler> {
    let rel = vc_ide_model::fileops::safe_rel(rel).map_err(|e| Fehler::mit("pfad-ungueltig", json!({ "detail": e })))?;
    let bytes = std::fs::read(vc_ide::safepath::resolve(root, &rel).map_err(|e| Fehler::mit("pfad-ungueltig", json!({ "detail": e })))?).map_err(|e| io(&rel, &e))?;
    let (s, kodierung) = dekodiere(&bytes).ok_or_else(|| Fehler::mit("datei-kein-utf8", json!({ "rel": rel })))?;
    let (crlf, lf) = (s.matches("\r\n").count(), s.matches('\n').count());
    let eol = if crlf == 0 { "lf" } else if crlf == lf { "crlf" } else { "gemischt" };
    let text = if crlf > 0 { s.replace("\r\n", "\n") } else { s };
    Ok(json!({ "rel": rel, "text": text, "eol": eol, "lang": sprach_name(sprache(&rel)), "bytes": lf, "kodierung": kodierung }))
}

/// Datei schreiben, atomar (erst Nachbardatei, dann umbenennen). `eol`: `crlf` stellt Windows-Zeilenenden her, sonst bleibt `\n`.
pub fn schreiben(root: &Path, rel: &str, text: &str, eol: &str) -> Result<(), Fehler> {
    let rel = vc_ide_model::fileops::safe_rel(rel).map_err(|e| Fehler::mit("pfad-ungueltig", json!({ "detail": e })))?;
    let ziel = vc_ide::safepath::resolve(root, &rel).map_err(|e| Fehler::mit("pfad-ungueltig", json!({ "detail": e })))?;
    let out = if eol == "crlf" { text.replace('\n', "\r\n") } else { text.to_string() };
    vc_core::atomar::schreiben(&ziel, out.as_bytes()).map_err(|e| {
        // Ordner schreibgeschützt (Beispiel im Installationsordner, schreibgeschützter Mount): Klartext statt „Keine Berechtigung (os error 13)“ (#59)
        if vc_ide::schreibschutz::schreibfehler_klartext(root, &ziel).is_some() { Fehler::mit("projekt-schreibgeschuetzt", json!({ "path": root.to_string_lossy() })) } else { io(&rel, &e) }
    })
}

/// Byte-Offset in einer Zeile → UTF-16-Einheiten (CodeMirror zählt so)
fn u16_at(line: &str, byte: usize) -> usize { line[..byte.min(line.len())].encode_utf16().count() }

/// Färbung: je Zeile Liste `[von, bis, art]` in UTF-16-Einheiten; Zeilen ohne Färbung fehlen. Rückgabe: `[[zeile, [[von, bis, art], …]], …]` (Zeilen ab 0).
pub fn faerbung(text: &str, lang: &str) -> Value { faerbung_q(text, lang, true) }

/// Wie [`faerbung`]; `quote`: `'` ist im BASIC ein Kommentar (Commodore: nein)
pub fn faerbung_q(text: &str, lang: &str, quote: bool) -> Value { faerbung_m(text, lang, quote, &[]) }

/// Wie [`faerbung_q`]; `marken` (aus `vc_ide_model::todo::marken_norm`, leer = aus): Steht eine Marke am Anfang eines Kommentars, bekommt sie die Art `todo` oder `fixme`
pub fn faerbung_m(text: &str, lang: &str, quote: bool, marken: &[String]) -> Value {
    if lang == "markdown" { return md_faerbung(text); }
    let l = sprache_aus(lang);
    if l.is_text() { return json!([]); }
    let mut out = vec![];
    zeilen_token(text, l, quote, |i, line, toks| {
        let mut v: Vec<Value> = vec![];
        for (a, b, k) in toks {
            if k == Kind::Plain { continue; }
            if k == Kind::Comment && !marken.is_empty() {
                if let Some((ma, me, m)) = todo::finde(&line[a..b], marken) {
                    if ma > 0 { v.push(json!([u16_at(line, a), u16_at(line, a + ma), "comment"])); }
                    v.push(json!([u16_at(line, a + ma), u16_at(line, a + me), todo::rolle(&m)]));
                    if a + me < b { v.push(json!([u16_at(line, a + me), u16_at(line, b), "comment"])); }
                    continue;
                }
            }
            v.push(json!([u16_at(line, a), u16_at(line, b), art(k)]));
        }
        if !v.is_empty() { out.push(json!([i, v])); }
    });
    Value::Array(out)
}

/// Token je Zeile (Zeilen in `#asm`-Blöcken färbt der Assembler); `f(Zeile ab 0, Zeilentext, Token)`
fn zeilen_token(text: &str, l: Lang, quote: bool, mut f: impl FnMut(usize, &str, Vec<(usize, usize, Kind)>)) {
    let asm = if l == Lang::Basic { vc_ide_model::blockasm::asm_lines(text) } else { vec![] };
    let ctx = if l == Lang::Basic { syntax::BasicCtx::of(text, quote) } else { syntax::BasicCtx { quote_comment: quote, ..Default::default() } };
    for (i, line) in text.split('\n').enumerate() {
        let li = if asm.get(i).copied().unwrap_or(false) { Lang::Asm } else { l };
        f(i, line, syntax::tokens_c(line, li, mnemonics(), None, &ctx));
    }
}

/// ToDo-Einträge eines Textes (Kommentare mit Marke am Anfang); Markdown und Text bleiben außen vor. `col` zählt Zeichen.
pub fn todo_eintraege(rel: &str, text: &str, lang: &str, quote: bool, marken: &[String]) -> Vec<todo::Eintrag> {
    let l = sprache_aus(lang); let mut out = vec![];
    if l.is_text() { return out; }
    zeilen_token(text, l, quote, |i, line, toks| {
        for (a, b, k) in toks {
            if k != Kind::Comment { continue; }
            if let Some((ma, me, m)) = todo::finde(&line[a..b], marken) {
                out.push(todo::Eintrag { rel: rel.to_string(), line: i + 1, col: line[..a + ma].chars().count(), marke: m, text: todo::text_nach_marke(&line[a..b], me) });
            }
        }
    });
    out
}

/// Markdown: Farben je Zeile mit Zustand über die Zeilen (Zaunblöcke, Front Matter); Arten mit Vorsatz `md-`
fn md_faerbung(text: &str) -> Value {
    use vc_md::lex::Kind as K;
    let name = |k: K| match k { K::Marker => "md-marker", K::Heading => "md-heading", K::Bold => "md-bold", K::Italic => "md-italic", K::Strike => "md-strike", K::Code => "md-code", K::CodeBlock => "md-codeblock", K::Fence => "md-fence",
        K::LinkText => "md-linktext", K::Url => "md-url", K::ListMark => "md-listmark", K::Quote => "md-quote", K::Rule => "md-rule", K::Html => "md-html", K::Front => "md-front", K::Table => "md-table" };
    let mut st = vc_md::lex::State::new(text); let mut out = vec![];
    for (i, line) in text.split('\n').enumerate() {
        let toks: Vec<Value> = vc_md::lex::line(line, i, &mut st).into_iter().map(|(a, b, k)| json!([u16_at(line, a), u16_at(line, b), name(k)])).collect();
        if !toks.is_empty() { out.push(json!([i, toks])); }
    }
    Value::Array(out)
}

/// Faltbereiche `[erste Zeile, letzte Zeile]` (ab 0)
pub fn faltung(text: &str, lang: &str, quote: bool) -> Value { Value::Array(vc_ide_model::fold::ranges_q(text, sprache_aus(lang), quote).into_iter().map(|(a, b)| json!([a, b])).collect()) }

/// Spalte in UTF-16-Einheiten → Spalte in Zeichen (mitten in einem Ersatzpaar: davor)
pub fn spalte_zeichen(line: &str, col16: usize) -> usize {
    let mut n = 0;
    for (i, c) in line.chars().enumerate() { if n >= col16 { return i; } n += c.len_utf16(); }
    line.chars().count()
}
/// Spalte in Zeichen → UTF-16-Einheiten
pub fn spalte_16(line: &str, col: usize) -> usize { line.chars().take(col).map(char::len_utf16).sum() }

/// Karte für die Stelle (`line` ab 0, `col16` in UTF-16-Einheiten): `{name}`-Zeichenangabe in einer Zeichenkette, sonst im nativen BASIC Zahlen, Register und Wertzerlegung.
/// Antwort `{ markdown, line, endLine, from, to }` oder null. `sys` ist das Zielsystem der Datei (`c64` …), `dialect` der BASIC-Dialekt des Ziels.
pub fn karte(data: &Path, sys: &str, dialect: &str, rel: &str, lang: &str, text: &str, line: usize, col16: usize) -> Value {
    let l = sprache_aus(lang);
    let Some(src) = text.split('\n').nth(line) else { return Value::Null };
    let col = spalte_zeichen(src, col16);
    let byte = src.char_indices().nth(col).map_or(src.len(), |x| x.0);
    if l == Lang::Basic { vc_ide_model::editor_names::select_name_dialect(data, dialect); }
    for sp in vc_ide_model::charesc::spans(src, l) {
        if byte >= sp.a && byte < sp.z {
            if let Some(md) = vc_ide_model::charesc::hover(l, src, &src[sp.a + 1..sp.z - 1]) {
                return json!({ "markdown": md, "line": line, "endLine": line, "from": u16_at(src, sp.a), "to": u16_at(src, sp.z) });
            }
        }
    }
    let nativ = { let r = rel.to_ascii_lowercase(); r.ends_with(".bas") || r.ends_with(".lst") || r.ends_with(".tur") };
    if l == Lang::Basic && nativ {
        if let Some(k) = vc_ide_model::basichover::hover(data, sys, dialect, text, line, col) {
            return json!({ "markdown": k.md, "line": line, "endLine": line, "from": spalte_16(src, k.start), "to": spalte_16(src, k.end.max(k.start + 1)) });
        }
    }
    Value::Null
}

/// Karte im Assembler-Block eines BASIC-Textes (`#asm name` … `#endasm`): Zahlen, Befehle (mit Tabelle der Adressierungsarten des Prozessors), Direktiven
/// und Marken des Blocks. `None` außerhalb eines Blocks oder ohne Treffer. Antwort wie [`karte`].
pub fn block_karte(data: &Path, sys: &str, rel: &str, text: &str, line: usize, col16: usize) -> Option<Value> {
    let asm = vc_ide_model::blockasm::asm_lines(text);
    if !asm.get(line).copied().unwrap_or(false) { return None; }
    let lines: Vec<&str> = text.split('\n').collect();
    let l = lines.get(line)?.trim_end_matches('\r');
    let col = spalte_zeichen(l, col16);
    let chars: Vec<char> = l.chars().collect();
    let lang = vc_i18n::language();
    let antwort = |md: String, s: usize, e: usize| Some(json!({ "markdown": md, "line": line, "endLine": line, "from": spalte_16(l, s), "to": spalte_16(l, e) }));
    // Kommentar: nichts erklären
    if let Some(p) = l.find(';') { if l[..p].chars().count() <= col { return None; } }
    if let Some((s, e, v)) = vc_lsp::literal_at(l, col) {
        let t: String = chars[s..e].iter().collect();
        return antwort(vc_lsp::value_hover_in(lang, &t, v), s, e);
    }
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut c = col.min(chars.len());
    if (c >= chars.len() || !(ident(chars[c]) || chars[c] == '.')) && c > 0 && ident(chars[c - 1]) { c -= 1; }
    if c >= chars.len() || !(ident(chars[c]) || chars[c] == '.') { return None; }
    let (mut s, mut e) = (c, c + 1);
    while s > 0 && (ident(chars[s - 1]) || chars[s - 1] == '.') { s -= 1; }
    while e < chars.len() && ident(chars[e]) { e += 1; }
    let word: String = chars[s..e].iter().collect();
    let vor: String = chars[..s].iter().collect();
    let low = word.to_ascii_lowercase();
    if word.starts_with('.') {
        let name = vc_asm::directives::normalize(&low, "").0;
        let d = vc_lsp::directive_doc_in(lang, &name)?;
        return antwort(format!("**{name}**\n\n{d}"), s, e);
    }
    // Befehl: erstes Wort der Zeile (nach einer Marke)
    if mnemonics().contains(&low) && (vor.trim().is_empty() || vor.trim_end().ends_with(':')) {
        let tgt = vc_target::load_target(data, sys).ok()?;
        let cpu = vc_target::load_cpu(data, &tgt.cpu).ok()?;
        let mut ops: Vec<_> = cpu.ops.iter().filter(|o| o.mnemonic.eq_ignore_ascii_case(&low)).collect();
        if ops.is_empty() { return None; }
        ops.sort_by_key(|o| o.opcode);
        let mut md = format!("**{}** – {}\n\n", low.to_ascii_uppercase(), vc_lsp::mnemonic_doc_in(lang, &low).unwrap_or_default());
        if !ops[0].affects.is_empty() { md.push_str(&format!("{}\n\n", vc_i18n::t!("lsp-hover-flags", flags = ops[0].affects.chars().map(|c| c.to_string()).collect::<Vec<_>>().join(" ")))); }
        md.push_str(&vc_i18n::t!("lsp-hover-table-head")); md.push('\n');
        for o in ops {
            let cy = o.cycles_text();
            md.push_str(&format!("| {} | ${:02X} | {} | {} |\n", o.mode.label(), o.opcode, o.bytes, cy));
        }
        return antwort(md, s, e);
    }
    // Marke, die im Block definiert ist (`name:` am Zeilenanfang)
    let von = (0..=line).rev().find(|&i| !asm[i]).map_or(0, |i| i + 1);
    for (i, z) in lines.iter().enumerate().skip(von) {
        if !asm.get(i).copied().unwrap_or(false) { break; }
        let t = z.trim_start();
        if z.starts_with(|c: char| !c.is_whitespace()) && t.strip_prefix(word.as_str()).map_or(false, |r| r.starts_with(':')) {
            let datei = Path::new(rel).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            return antwort(format!("**{word}**\n\n{}", vc_i18n::t!("lsp-hover-defined-in", file = datei.as_str(), line = (i + 1).to_string())), s, e);
        }
    }
    None
}

/// Namen für die Vervollständigung nach `{` in einer Zeichenkette: `[ [name, beschreibung] ]`, leer, wenn der Cursor nicht hinter einer offenen `{` steht
pub fn zeichennamen(data: &Path, dialect: &str, lang: &str, line_text: &str, col16: usize) -> Value {
    let l = sprache_aus(lang);
    let col = spalte_zeichen(line_text, col16);
    let byte = line_text.char_indices().nth(col).map_or(line_text.len(), |x| x.0);
    let before = &line_text[..byte];
    if vc_ide_model::charesc::open_brace(before).is_none() { return json!([]); }
    // innerhalb einer Zeichenkette? (Anführungszeichen vor dem Cursor ungerade)
    if before.matches('"').count() % 2 == 0 { return json!([]); }
    if l == Lang::Basic { vc_ide_model::editor_names::select_name_dialect(data, dialect); }
    let fam = vc_ide_model::charesc::family(l, line_text);
    Value::Array(vc_ide_model::charesc::completions(l, fam).into_iter().map(|(n, d)| json!([n, d])).collect())
}

/// Prettyprint der Zeilen `von..=bis` (ab 0): `[[zeile, neuer Text], …]` nur für Zeilen, die sich ändern. Assembler: Spalten für Marke, Befehl und Kommentar;
/// strukturiertes BASIC rückt nach Blocktiefe der Zeilen davor ein (Kontext), natives BASIC (`.bas`, `.lst`, `.tur`) fasst Leerzeichen zusammen. Andere Arten bleiben unberührt.
pub fn formatieren(text: &str, rel: &str, lang: &str, von: usize, bis: usize) -> Value {
    use vc_ide_model::pretty;
    let l = sprache_aus(lang);
    if !matches!(l, Lang::Asm | Lang::Basic) { return json!([]); }
    let lines: Vec<&str> = text.split('\n').collect();
    let nativ = { let r = rel.to_ascii_lowercase(); r.ends_with(".bas") || r.ends_with(".lst") || r.ends_with(".tur") };
    let mut out = vec![];
    // natives BASIC: Zeilen in `#asm`-Blöcken formatiert der Assembler-Formatierer, `#endasm` bleibt
    let im_block = if l == Lang::Basic && nativ { vc_ide_model::blockasm::asm_lines(text) } else { vec![] };
    for i in von..=bis.min(lines.len().saturating_sub(1)) {
        let neu = match l { _ if im_block.get(i).copied().unwrap_or(false) => pretty::asm_line(lines[i], mnemonics()), Lang::Asm => pretty::asm_line(lines[i], mnemonics()), _ if nativ => pretty::native_basic_line(lines[i]), _ => pretty::basic_line(&lines, i) };
        if neu != lines[i] { out.push(json!([i, neu])); }
    }
    Value::Array(out)
}

#[cfg(test)]
mod md_tests {
    #[test] fn markdown_wird_gefaerbt() {
        let v = super::faerbung("# Titel\n\nText **fett** `code`\n```\nx\n```\n", "markdown");
        let arten: Vec<String> = v.as_array().unwrap().iter().flat_map(|z| z[1].as_array().unwrap().iter().map(|t| t[2].as_str().unwrap().to_string()).collect::<Vec<_>>()).collect();
        for a in ["md-heading", "md-bold", "md-code", "md-fence", "md-codeblock"] { assert!(arten.iter().any(|x| x == a), "{a} fehlt in {arten:?}"); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const BLOCK: &str = "10 PRINT 1\n#asm eins\nstart: lda   #1\n   sta $d020 ; Rahmen\n   rts\n#endasm\n20 END\n";
    fn daten() -> std::path::PathBuf { std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
    /// #59: Speichern in einem schreibgeschützten Projektordner meldet `projekt-schreibgeschuetzt` statt „os error 13“
    #[cfg(unix)]
    #[test] fn speichern_im_schreibgeschuetzten_ordner_meldet_klartext() {
        use std::os::unix::fs::PermissionsExt;
        let d = std::env::temp_dir().join(format!("vc_text_ro_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("a.asm"), "nop\n").unwrap();
        std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o555)).unwrap();
        let als_root = std::fs::write(d.join(".x"), b"").is_ok(); let _ = std::fs::remove_file(d.join(".x"));
        let r = schreiben(&d, "a.asm", "rts\n", "lf");
        std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o755)).unwrap();
        if !als_root { let e = r.unwrap_err(); assert_eq!(e.code, "projekt-schreibgeschuetzt"); assert_eq!(e.args["path"], d.to_string_lossy().as_ref()); }
        std::fs::remove_dir_all(d).ok();
    }
    #[test] fn block_im_basic_wird_als_assembler_gefaerbt_formatiert_und_gefaltet() {
        // Färbung: `lda` im Block ist ein Befehl, im BASIC-Teil nicht
        let f = faerbung_q(BLOCK, "basic", false);
        let arten = |zeile: u64| f.as_array().unwrap().iter().find(|z| z[0] == zeile).map(|z| z[1].as_array().unwrap().iter().map(|t| t[2].as_str().unwrap().to_string()).collect::<Vec<_>>()).unwrap_or_default();
        assert!(arten(2).contains(&"mnemonic".to_string()), "{:?}", arten(2));
        assert!(arten(3).contains(&"comment".to_string()), "{:?}", arten(3));
        // Formatierer: Assembler-Spalten im Block, `#endasm` und BASIC bleiben
        let v = formatieren(BLOCK, "a.bas", "basic", 0, 6);
        let neu: std::collections::HashMap<u64, String> = v.as_array().unwrap().iter().map(|z| (z[0].as_u64().unwrap(), z[1].as_str().unwrap().to_string())).collect();
        assert!(neu.get(&2).map_or(false, |t| t.starts_with("start:") && t.contains("lda #1")), "{neu:?}");
        assert!(!neu.contains_key(&5) && !neu.contains_key(&1), "{neu:?}");
        // zweimal angewendet ändert sich nichts mehr
        let text2: String = BLOCK.split('\n').enumerate().map(|(i, l)| neu.get(&(i as u64)).cloned().unwrap_or_else(|| l.to_string())).collect::<Vec<_>>().join("\n");
        assert_eq!(formatieren(&text2, "a.bas", "basic", 0, 6).as_array().unwrap().len(), 0);
        // Faltung: der Block als Ganzes
        assert!(faltung(BLOCK, "basic", false).as_array().unwrap().iter().any(|r| r[0] == 1 && r[1] == 5));
    }
    #[test] fn block_karten_zeigen_befehle_direktiven_zahlen_und_marken() {
        let (d, t) = (daten(), "10 PRINT 1\n#asm eins\nstart: lda #$14\n   .byte 1\n   sta $d020\n   jmp start\n#endasm\n20 END\n");
        let md = |z: usize, sp: usize| block_karte(&d, "c64", "a.bas", t, z, sp).map(|v| v["markdown"].as_str().unwrap().to_string());
        assert!(md(2, 9).unwrap().contains("LDA"), "Befehl");
        assert!(md(2, 14).unwrap().contains("20") || md(2, 14).unwrap().contains("$14"), "Zahl");
        assert!(md(3, 5).unwrap().to_lowercase().contains("byte"), "Direktive");
        assert!(md(5, 10).unwrap().contains("start"), "Marke zeigt auf ihre Definition");
        assert!(md(0, 4).is_none() && md(7, 1).is_none() && md(1, 2).is_none(), "außerhalb des Blocks keine Assemblerkarte");
    }
    fn tmp(n: &str) -> std::path::PathBuf { let d = std::env::temp_dir().join(format!("vc_text_{n}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }
    #[test] fn rundlauf_ist_byte_gleich_fuer_lf_crlf_und_ohne_endzeile() {
        let r = tmp("rund");
        for (n, inhalt) in [("a.asm", "lda #$00\nrts\n"), ("b.asm", "lda #$00\r\nrts\r\n"), ("c.asm", "rts"), ("d.asm", "\n\n"), ("e.asm", "ä ö ü ß\n")] {
            std::fs::write(r.join(n), inhalt).unwrap();
            let v = lesen(&r, n).unwrap();
            schreiben(&r, n, v["text"].as_str().unwrap(), v["eol"].as_str().unwrap()).unwrap();
            assert_eq!(std::fs::read(r.join(n)).unwrap(), inhalt.as_bytes(), "{n}");
        }
        assert_eq!(lesen(&r, "b.asm").unwrap()["eol"], "crlf"); assert_eq!(lesen(&r, "a.asm").unwrap()["eol"], "lf");
        let _ = std::fs::remove_dir_all(&r);
    }
    #[test] fn kein_utf8_und_pfad_ausserhalb_werden_gemeldet() {
        let r = tmp("fehler"); std::fs::write(r.join("x.bin"), [0xffu8, 0xfe]).unwrap();
        assert_eq!(lesen(&r, "x.bin").unwrap_err().code, "datei-kein-utf8");
        assert_eq!(lesen(&r, "../x").unwrap_err().code, "pfad-ungueltig");
        assert_eq!(lesen(&r, "fehlt.asm").unwrap_err().code, "datei-fehler");
        let _ = std::fs::remove_dir_all(&r);
    }
    #[test] fn fremde_kodierungen_werden_erkannt_und_als_utf8_gespeichert() {
        let r = tmp("kodierung");
        std::fs::write(r.join("bom.asm"), b"\xEF\xBB\xBFlda #1\r\nrts\r\n").unwrap();
        std::fs::write(r.join("alt.asm"), b"; Gr\xFC\xDFe \x80\n").unwrap();
        std::fs::write(r.join("rein.asm"), "; Grüße\n").unwrap();
        let v = lesen(&r, "bom.asm").unwrap();
        assert_eq!((v["kodierung"].as_str(), v["text"].as_str(), v["eol"].as_str()), (Some("utf8-bom"), Some("lda #1\nrts\n"), Some("crlf")));
        let v = lesen(&r, "alt.asm").unwrap();
        assert_eq!((v["kodierung"].as_str(), v["text"].as_str()), (Some("windows-1252"), Some("; Grüße €\n")));
        assert_eq!(lesen(&r, "rein.asm").unwrap()["kodierung"], "utf8");
        // Lesen ändert nichts; erst das Speichern schreibt UTF-8 ohne BOM
        assert_eq!(std::fs::read(r.join("alt.asm")).unwrap(), b"; Gr\xFC\xDFe \x80\n");
        schreiben(&r, "alt.asm", v["text"].as_str().unwrap(), "lf").unwrap();
        assert_eq!(std::fs::read(r.join("alt.asm")).unwrap(), "; Grüße €\n".as_bytes());
        // Binäres bleibt zu: Steuerzeichen ohne gültiges UTF-8, UTF-16
        for (name, b) in [("a.xyz", &b"\x01\x08\xff\x9e"[..]), ("u16.txt", &b"\xFE\xFF\x41"[..])] {
            std::fs::write(r.join(name), b).unwrap();
            assert_eq!(lesen(&r, name).unwrap_err().code, "datei-kein-utf8", "{name}");
        }
        let _ = std::fs::remove_dir_all(&r);
    }
    #[test] fn faerbung_zaehlt_in_utf16_und_markiert_arten() {
        let v = faerbung("start: lda #$00 ; Ärger\n  .text \"hällo 😀\"", "asm");
        let z0 = &v[0][1]; assert_eq!(z0[0][2], "label"); assert!(z0.as_array().unwrap().iter().any(|t| t[2] == "mnemonic")); assert!(z0.as_array().unwrap().iter().any(|t| t[2] == "comment"));
        let z1 = &v[1][1]; let s = z1.as_array().unwrap().iter().find(|t| t[2] == "string").unwrap(); assert_eq!(s[1].as_u64().unwrap() - s[0].as_u64().unwrap(), 10, "Emoji zählt als zwei Einheiten");
        assert_eq!(faerbung("x", "plain"), json!([]));
    }
    #[test] fn mnemonics_kommen_aus_den_cpu_tabellen() {
        let m = mnemonics();
        for w in ["lda", "rts", "bra", "stz", "inz", "lbra", "ldq", "bbr0", "rmb7", "slo", "lax"] { assert!(m.contains(w), "{w} fehlt (Stand: {} Namen)", m.len()); }
        assert!(!m.contains("hallo")); assert!(m.len() > 56);
    }
    #[test] fn formatieren_aendert_nur_geaenderte_zeilen_und_ist_idempotent() {
        let t = "start:   lda   #1    ; wert\nrts\n; Kommentar";
        let v = formatieren(t, "a.asm", "asm", 0, 2);
        assert_eq!(v.as_array().unwrap().len(), 2, "{v}");
        assert_eq!(v[1][0], 1); assert_eq!(v[1][1], "        rts");
        let neu: Vec<String> = t.split('\n').enumerate().map(|(i, z)| v.as_array().unwrap().iter().find(|e| e[0] == i).map_or(z.to_string(), |e| e[1].as_str().unwrap().to_string())).collect();
        assert_eq!(formatieren(&neu.join("\n"), "a.asm", "asm", 0, 2), json!([]), "zweites Mal nichts");
        assert_eq!(formatieren(t, "a.asm", "asm", 1, 1).as_array().unwrap().len(), 1, "nur die gewünschte Zeile");
        assert_eq!(formatieren("a    b", "a.txt", "plain", 0, 0), json!([]));
    }
    #[test] fn formatieren_basic_nach_endung_und_blocktiefe() {
        assert_eq!(formatieren("10   print   \"a  b\"", "x.bas", "basic", 0, 0)[0][1], "10 print \"a  b\"");
        let v = formatieren("for i = 1 to 3\nprint i\nnext", "x.sbas", "basic", 0, 2);
        assert_eq!(v[0][1], "  print i", "Einrückung folgt der Blocktiefe: {v}");
    }
    #[test] fn karte_zeigt_zeichenangabe_und_basic_register() {
        let Some(data) = crate::lsp::daten_ordner() else { return };
        let k = karte(&data, "c64", "cbm_v2", "a.asm", "asm", ".text \"x{clr}y\"", 0, 10);
        assert!(k["markdown"].as_str().unwrap_or("").contains("clr"), "{k}"); assert_eq!(k["from"], 8);
        assert_eq!(karte(&data, "c64", "cbm_v2", "a.asm", "asm", "lda #1", 0, 1), Value::Null);
        let b = karte(&data, "c64", "cbm_v2", "a.bas", "basic", "10 poke 53280,0", 0, 10);
        assert!(b["markdown"].as_str().unwrap_or("").contains("D020") || b["markdown"].as_str().unwrap_or("").contains("d020"), "{b}");
        let n = zeichennamen(&data, "cbm_v2", "asm", ".text \"x{c", 0 + 11);
        assert!(n.as_array().unwrap().iter().any(|e| e[0] == "clr"), "{n}");
        assert_eq!(zeichennamen(&data, "cbm_v2", "asm", "lda {c", 5), json!([]), "außerhalb einer Zeichenkette keine Namen");
    }
    #[test] fn faltung_findet_makro_block() { let v = faltung(".macro m\n nop\n.endmacro\n", "asm", true); assert_eq!(v, json!([[0, 2]])); }

    #[test]
    fn todo_faerbung_und_liste() {
        let m = todo::marken_norm(&[]);
        let t = "lda #1 ; TODO: Sprite\n; Todos sind das nicht\n  jmp x // FIXME kaputt\n.text \"; TODO\"\n";
        let f = faerbung_m(t, "asm", true, &m);
        assert_eq!(f[0][1].as_array().unwrap()[2..], [json!([7, 9, "comment"]), json!([9, 13, "todo"]), json!([13, 21, "comment"])]);
        assert_eq!(f[1], json!([1, [[0, 22, "comment"]]]), "Todos ist kein ToDo");
        assert_eq!(f[2][0], json!(2)); assert_eq!(f[2][1][3], json!([11, 16, "fixme"]));
        assert!(!f.to_string().contains("\"todo\"") || f.to_string().matches("\"todo\"").count() == 1, "die Zeichenkette ist kein ToDo");
        // ohne Marken (Funktion aus) bleibt alles Kommentar
        assert_eq!(faerbung_m(t, "asm", true, &[])[0][1].as_array().unwrap()[2], json!([7, 21, "comment"]));
        let e = todo_eintraege("a.asm", t, "asm", true, &m);
        assert_eq!(e.iter().map(|x| (x.line, x.marke.as_str(), x.text.as_str())).collect::<Vec<_>>(), vec![(1, "TODO", "Sprite"), (3, "FIXME", "kaputt")]);
        assert_eq!(e[0].col, 9);
    }
    #[test]
    fn todo_in_basic_und_asm_block() {
        let m = todo::marken_norm(&[]);
        let t = "10 PRINT 1 : REM TODO Zahl\n20 PRINT \"REM TODO\"\n30 DATA REM,1\n#asm blk\n lda #0 ; HACK x\n#endasm\n";
        let e = todo_eintraege("a.bas", t, "basic", false, &m);
        let k: Vec<_> = e.iter().map(|x| (x.line, x.marke.as_str())).collect();
        assert_eq!(k, vec![(1, "TODO"), (5, "HACK")], "{e:?}");
        // Atari/strukturiert: ' und -- sind Kommentare, bei Commodore nicht
        let a = "10 PRINT 1 ' TODO a\n20 X=1 : -- FIXME b\n";
        assert_eq!(todo_eintraege("a.bas", a, "basic", true, &m).len(), 2);
        assert_eq!(todo_eintraege("a.bas", "10 PRINT 1 ' TODO a\n", "basic", false, &m).len(), 0);
        assert!(todo_eintraege("a.md", "<!-- TODO -->", "markdown", true, &m).is_empty());
    }
}
