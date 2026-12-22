// SPDX-License-Identifier: GPL-3.0-or-later
//! Sprachdienste für natives BASIC (Punkt „Sprachdienste B7“): Dialekt der Datei, `#define`-Namen, durch `#if` ausgeschlossene Zeilen, Marken (Gliederung)
//! und die Hover-Karte für `#define`-Namen und Direktiven. Rechnet aus dem Text des Editors (auch ungespeichert); schreibt nichts.
use serde_json::{json, Value};
use std::path::Path;

pub struct Req<'a> { pub root: &'a Path, pub data: &'a Path, pub rel: &'a str, pub text: &'a str }

/// Zielsystem und aufgelöster Dialekt der Datei (Projekt, Zielsystem, `#dialect` der Datei)
fn context(r: &Req) -> (String, Option<vc_basic::dialects::DialectInfo>) {
    let pf = crate::projfile::find(r.root).and_then(|f| crate::projfile::ProjectFile::load(&f).ok());
    let tid = pf.as_ref().and_then(|p| p.target_of(r.rel)).or_else(|| crate::build::detect_target(r.text)).unwrap_or_else(|| vc_target::default_target_or_c64(Some(r.data)));
    let tdialect = vc_target::load_target(r.data, &tid).ok().and_then(|t| t.basic_dialect);
    let did = pf.as_ref().and_then(|p| p.dialect_of(r.rel)).or(tdialect).unwrap_or_else(|| "cbm_v2".into());
    let abs = r.root.join(r.rel).to_string_lossy().into_owned();
    let id = vc_basic::dialects::resolve(r.text, &abs, &did, Some(&tid), r.data).map(|x| x.id).unwrap_or(did);
    (tid, vc_basic::dialects::info(r.data, &id).ok())
}

/// Kennung des Dialekts, mit dem der Build der Datei läuft (`#dialect` der Datei, Projekt, Zielsystem)
pub fn dialect_id(r: &Req) -> Option<String> { context(r).1.map(|d| d.id) }

/// Leitet `'` im Dialekt `id` einen Kommentar ein? (Commodore: nein, Warnung `B167`; Atari: ja)
pub fn quote_comment(data: &Path, id: &str) -> bool { vc_basic::dialects::info(data, id).map_or(true, |i| i.quote_comment) }

/// Marken `@name:` am Zeilenanfang (nach einer Zeilennummer): (Name, Zeile ab 0)
fn labels(text: &str) -> Vec<(String, usize)> {
    let mut out = vec![];
    for (i, l) in text.lines().enumerate() {
        let mut t = l.trim_start();
        t = t.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start();
        while let Some(rest) = t.strip_prefix('@') {
            let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len());
            let (name, after) = (&rest[..end], rest[end..].trim_start());
            if name.is_empty() || !after.starts_with(':') { break; }
            out.push((name.to_ascii_lowercase(), i));
            t = after[1..].trim_start();
        }
    }
    out
}

fn pre(r: &Req, tid: &str) -> Option<vc_basic::preprocess::Preprocessed> {
    let mut o = vc_basic::preprocess::PreOptions::new(r.root.join(r.rel).to_string_lossy());
    o.system = Some(tid.to_string());
    o.defines = vc_target::project_defines(r.root, tid).into_iter().map(|(n, v)| (n, v.to_string())).collect();
    // `#asm`/`#blob` meldet der Vorverarbeitungspass als Fehler (er läuft ohne Assembler); für die Anzeige werden die Zeilen leer gesetzt (gleiche Zeilenzahl)
    let ls: Vec<&str> = r.text.lines().collect();
    let im_block = vc_basic::blob::block_mask(ls.iter().copied());
    let text = ls.iter().zip(im_block).map(|(l, b)| if b || vc_basic::blob::is_blob_directive(l) || vc_basic::blob::is_old_blob_directive(l) { "" } else { *l }).collect::<Vec<_>>().join("\n");
    vc_basic::preprocess::run(&text, &o).ok()
}

/// Text der Datei samt allem, was sie einbindet (höchstens acht Ebenen); `dateien` sammelt die Pfade
fn with_includes(path: &Path, text: &str, depth: usize, dateien: &mut Vec<std::path::PathBuf>) -> String {
    let mut out = String::from(text);
    out.push('\n');
    dateien.push(path.to_path_buf());
    if depth >= 8 { return out; }
    for name in text.lines().filter_map(vc_basic::include_directive) {
        let p = std::path::PathBuf::from(vc_asm::norm_path(&path.parent().unwrap_or(Path::new("")).join(name).to_string_lossy()));
        if dateien.contains(&p) { continue; }
        if let Ok(t) = vc_core::textfile::read_source(&p) { out.push_str(&with_includes(&p, &t, depth + 1, dateien)); }
    }
    out
}

/// Schaltet das Programm, zu dem die Datei gehört, den Zeichensatz um? Geprüft werden die Datei mit ihren Einbindungen und jede Quelle des
/// Projekts, die sie einbindet (samt deren Einbindungen).
fn program_switches_charset(r: &Req, d: &vc_basic::Dialect, system: &str, vorbereitet: Option<&str>) -> bool {
    let abs = |rel: &str| std::path::PathBuf::from(vc_asm::norm_path(&r.root.join(rel).to_string_lossy()));
    let me = abs(r.rel);
    let mut eigene = with_includes(&me, r.text, 0, &mut vec![]);
    if let Some(p) = vorbereitet { eigene.push_str(p); }                     // `#define` aufgelöst
    if vc_basic::charset::switches(&eigene, d, system) { return true; }
    let Some(pf) = crate::projfile::find(r.root).and_then(|f| crate::projfile::ProjectFile::load(&f).ok()) else { return false };
    let quellen: Vec<String> = pf.source_files().into_iter().map(|q| q.0).chain(pf.main_file()).collect();
    quellen.iter().filter(|q| { let q = q.to_ascii_lowercase(); q.ends_with(".bas") || q.ends_with(".lst") }).any(|q| {
        let p = abs(q);
        if p == me { return false; }
        let Ok(t) = vc_core::textfile::read_source(&p) else { return false };
        let mut dateien = vec![];
        let ganz = with_includes(&p, &t, 0, &mut dateien);
        dateien.contains(&me) && vc_basic::charset::switches(&ganz, d, system)
    })
}

/// `B202` beim Tippen (Großbuchstaben in Zeichenketten), mit den Einstellungen der Syntaxprüfung des Projekts
fn charset_diagnostics(r: &Req, tid: &str, dialect: Option<&vc_basic::dialects::DialectInfo>, p: Option<&vc_basic::preprocess::Preprocessed>, excluded: &[usize]) -> Vec<Value> {
    let Some(di) = dialect.filter(|d| d.family != "atari") else { return vec![] };
    let o = crate::projfile::basic_settings(r.root).check_options();
    if o.off || o.disabled.iter().any(|c| c.eq_ignore_ascii_case(vc_basic::charset::CODE)) || !vc_basic::charset::applies(tid) { return vec![]; }
    // durch `#if` ausgeschlossene Zeilen zählen nicht; `#asm`-Blöcke sind Assembler
    let ls: Vec<&str> = r.text.lines().collect();
    let im_block = vc_basic::blob::block_mask(ls.iter().copied());
    let text = ls.iter().zip(&im_block).enumerate().map(|(i, (l, b))| if *b || excluded.contains(&i) { "" } else { *l }).collect::<Vec<_>>().join("\n");
    let found = vc_basic::charset::find(&text, r.rel, tid);
    if found.is_empty() { return vec![]; }
    let Ok(d) = vc_basic::Dialect::load(r.data, &di.id) else { return vec![] };
    if program_switches_charset(r, &d, tid, p.map(|p| p.text.as_str())) { return vec![]; }
    found.iter().filter_map(|d| {
        let range = &d.range;
        let line = ls.get(d.line.checked_sub(1)?)?;
        let u16at = |col: usize| line.chars().take(col - 1).map(char::len_utf16).sum::<usize>();
        Some(json!({ "line": d.line - 1, "endLine": d.line - 1, "from": u16at(range.col), "to": u16at(range.end_col), "severity": 2, "code": d.code, "key": d.key, "args": json!({}), "message": d.message }))
    }).collect()
}

/// `{ dialect: {id, name, family}, system, defines: [{name, value, line}], excluded: [Zeile ab 0], outline: [{name, line, kind}], diagnostics: [Meldungen der #asm-Blöcke und B202] }`
pub fn info(r: &Req) -> Value {
    let (tid, di) = context(r);
    let p = pre(r, &tid);
    let defines: Vec<Value> = p.as_ref().map(|p| p.defines.iter().map(|d| json!({ "name": d.name, "value": d.value, "line": d.line.saturating_sub(1) })).collect()).unwrap_or_default();
    // `excluded` enthält auch die Direktivenzeilen selbst (`#define`, `#if`, `#else`, `#endif`); grau werden nur die ausgeschlossenen Programmzeilen
    let lines: Vec<&str> = r.text.lines().collect();
    let is_pre = |l: &str| { let t = l.trim().to_ascii_lowercase(); ["#define", "#if", "#else", "#endif"].iter().any(|d| t.strip_prefix(d).map_or(false, |r| r.is_empty() || r.starts_with(|c: char| c.is_whitespace()))) };
    let excluded: Vec<usize> = p.as_ref().map(|p| p.excluded.iter().map(|l| l.saturating_sub(1)).filter(|i| lines.get(*i).map_or(false, |l| !is_pre(l))).collect()).unwrap_or_default();
    let mut outline: Vec<Value> = labels(r.text).into_iter().map(|(n, l)| json!({ "name": format!("@{n}"), "line": l, "kind": "label" })).collect();
    outline.extend(defines.iter().map(|d| json!({ "name": d["name"], "line": d["line"], "kind": "const" })));
    outline.sort_by_key(|o| o["line"].as_u64().unwrap_or(0));
    let mut diagnostics = block_diagnostics(r);
    diagnostics.extend(charset_diagnostics(r, &tid, di.as_ref(), p.as_ref(), &excluded));
    json!({ "dialect": di.map(|d| json!({ "id": d.id, "name": d.name, "family": d.family })), "system": tid, "defines": defines, "excluded": excluded, "outline": outline, "diagnostics": diagnostics })
}

/// Meldungen für `#asm name` … `#endasm` beim Tippen: Syntax der Blöcke und Assemblerfehler jedes Blocks (für sich übersetzt, wie beim Build).
/// Leere Blöcke bleiben still (sie entstehen beim Tippen); die Zeilen sind 0-basiert wie bei `lsp:diagnostics`. Dateien ohne Block liefern nichts.
pub fn block_diagnostics(r: &Req) -> Vec<Value> {
    let ls: Vec<&str> = r.text.lines().collect();
    if !ls.iter().any(|l| vc_basic::blob::is_block_header(l)) { return vec![]; }
    let (tid, _) = context(r);
    let Ok(tgt) = vc_target::load_target(r.data, &tid) else { return vec![] };
    let conv = |d: &vc_core::Diagnostic| {
        let l = d.line.saturating_sub(1);
        let len = ls.get(l).map_or(0, |x| x.encode_utf16().count());
        json!({ "line": l, "endLine": l, "from": 0, "to": len, "severity": if d.severity == vc_core::Severity::Error { 1 } else { 2 }, "code": d.code, "key": Value::Null, "args": json!({}), "message": d.message })
    };
    let reqs = match vc_basic::blob::find_blobs(r.text, r.rel) { Ok(x) => x, Err(e) => return e.iter().map(conv).collect() };
    let mut out = vec![];
    for q in reqs.iter().filter(|q| q.inline.is_some()) {
        let addr = tgt.asm_ram.first().map_or(tgt.basic_load_addr.unwrap_or(0x0801) as usize, |(a, _)| *a as usize);
        if let Err(e) = crate::blob::assemble_blobs(std::slice::from_ref(q), addr, &tid, r.root, r.data, &tgt, tgt.asm_ram.is_empty(), false) {
            out.extend(e.iter().filter(|d| d.key != "diag-ide-b114-no-code").map(conv));
        }
    }
    out
}

/// Karte aus Kopf und Erklärung
fn card(head: String, body: String) -> String { format!("{head}\n\n{body}") }

/// Karte einer Direktive (Wort klein, ohne `#`)
fn directive_card(w: &str) -> Option<String> {
    Some(match w {
        "define" => card(vc_i18n::t!("basicinfo-dir-define"), vc_i18n::t!("basicinfo-dir-define-text")),
        "if" => card(vc_i18n::t!("basicinfo-dir-if"), vc_i18n::t!("basicinfo-dir-if-text")),
        "else" => card(vc_i18n::t!("basicinfo-dir-else"), vc_i18n::t!("basicinfo-dir-else-text")),
        "endif" => card(vc_i18n::t!("basicinfo-dir-endif"), vc_i18n::t!("basicinfo-dir-endif-text")),
        "asm" => card(vc_i18n::t!("basicinfo-dir-asm"), vc_i18n::t!("basicinfo-dir-asm-text")),
        "blob" => vc_i18n::t!("basicinfo-dir-blob").to_string(),
        "include" => card(vc_i18n::t!("basicinfo-dir-include"), vc_i18n::t!("basicinfo-dir-include-text")),
        "numbering" => card(vc_i18n::t!("basicinfo-dir-numbering"), vc_i18n::t!("basicinfo-dir-numbering-text")),
        "dialect" => card(vc_i18n::t!("basicinfo-dir-dialect"), vc_i18n::t!("basicinfo-dir-dialect-text")),
        "longnames" => card(vc_i18n::t!("basicinfo-dir-longnames"), vc_i18n::t!("basicinfo-dir-longnames-text")),
        _ => return None,
    })
}

/// Erklärtext zu einem BASIC-Diagnosecode (B150 bis B202); `None` für andere Codes. Reiner Text, Befehle in Rückwärtsstrichen.
pub fn code_text(code: &str) -> Option<String> {
    Some(match code {
        "B150" => vc_i18n::t!("basiccode-b150").to_string(),
        "B151" => vc_i18n::t!("basiccode-b151").to_string(),
        "B152" => vc_i18n::t!("basiccode-b152").to_string(),
        "B153" => vc_i18n::t!("basiccode-b153").to_string(),
        "B154" => vc_i18n::t!("basiccode-b154").to_string(),
        "B155" => vc_i18n::t!("basiccode-b155").to_string(),
        "B156" => vc_i18n::t!("basiccode-b156").to_string(),
        "B157" => vc_i18n::t!("basiccode-b157").to_string(),
        "B158" => vc_i18n::t!("basiccode-b158").to_string(),
        "B159" => vc_i18n::t!("basiccode-b159").to_string(),
        "B160" => vc_i18n::t!("basiccode-b160").to_string(),
        "B161" => vc_i18n::t!("basiccode-b161").to_string(),
        "B162" => vc_i18n::t!("basiccode-b162").to_string(),
        "B163" => vc_i18n::t!("basiccode-b163").to_string(),
        "B164" => vc_i18n::t!("basiccode-b164").to_string(),
        "B165" => vc_i18n::t!("basiccode-b165").to_string(),
        "B166" => vc_i18n::t!("basiccode-b166").to_string(),
        "B167" => vc_i18n::t!("basiccode-b167").to_string(),
        "B168" => vc_i18n::t!("basiccode-b168").to_string(),
        "B169" => vc_i18n::t!("basiccode-b169").to_string(),
        "B170" => vc_i18n::t!("basiccode-b170").to_string(),
        "B171" => vc_i18n::t!("basiccode-b171").to_string(),
        "B172" => vc_i18n::t!("basiccode-b172").to_string(),
        "B173" => vc_i18n::t!("basiccode-b173").to_string(),
        "B174" => vc_i18n::t!("basiccode-b174").to_string(),
        "B175" => vc_i18n::t!("basiccode-b175").to_string(),
        "B176" => vc_i18n::t!("basiccode-b176").to_string(),
        "B177" => vc_i18n::t!("basiccode-b177").to_string(),
        "B179" => vc_i18n::t!("basiccode-b179").to_string(),
        "B178" => vc_i18n::t!("basiccode-b178").to_string(),
        "B180" => vc_i18n::t!("basiccode-b180").to_string(),
        "B181" => vc_i18n::t!("basiccode-b181").to_string(),
        "B182" => vc_i18n::t!("basiccode-b182").to_string(),
        "B183" => vc_i18n::t!("basiccode-b183").to_string(),
        "B184" => vc_i18n::t!("basiccode-b184").to_string(),
        "B185" => vc_i18n::t!("basiccode-b185").to_string(),
        "B190" => vc_i18n::t!("basiccode-b190").to_string(),
        "B191" => vc_i18n::t!("basiccode-b191").to_string(),
        "B192" => vc_i18n::t!("basiccode-b192").to_string(),
        "B193" => vc_i18n::t!("basiccode-b193").to_string(),
        "B194" => vc_i18n::t!("basiccode-b194").to_string(),
        "B195" => vc_i18n::t!("basiccode-b195").to_string(),
        "B196" => vc_i18n::t!("basiccode-b196").to_string(),
        "B197" => vc_i18n::t!("basiccode-b197").to_string(),
        "B198" => vc_i18n::t!("basiccode-b198").to_string(),
        "B199" => vc_i18n::t!("basiccode-b199").to_string(),
        "B200" => vc_i18n::t!("basiccode-b200").to_string(),
        "B201" => vc_i18n::t!("basiccode-b201").to_string(),
        "B202" => vc_i18n::t!("basiccode-b202").to_string(),
        _ => return None,
    })
}

/// Alle Erklärtexte auf einmal: `{ "B150": { kind, disable, text }, … }`; `kind` ist `error`, `warning` oder `hint`, `disable`: lässt sich je Projekt abschalten
pub fn code_texts() -> Value {
    use vc_basic::codes::{can_disable, Kind, CODES};
    let mut m = serde_json::Map::new();
    for c in CODES {
        let Some(text) = code_text(c.code) else { continue };
        let kind = match c.kind { Kind::Error => "error", Kind::Warning => "warning", Kind::Hint => "hint" };
        m.insert(c.code.to_string(), json!({ "kind": kind, "disable": can_disable(c.code), "text": text }));
    }
    Value::Object(m)
}

/// Karte für die Stelle (`line` ab 0, `col` in Zeichen): ein `#define`-Name oder ein Direktivenwort. `(Markdown, Start, Ende)` in Zeichen der Zeile.
pub fn hover(r: &Req, line: usize, col: usize) -> Option<(String, usize, usize)> {
    let src = r.text.split('\n').nth(line)?.trim_end_matches('\r');
    let ch: Vec<char> = src.chars().collect();
    if col >= ch.len() { return None; }
    // `#include "…" loader` (auch auf dem Pfad): Ziel, Schutz, Ladezeit und Aufruf
    if let Some(md) = crate::loaderdlg::hover_card(r.root, r.data, r.rel, r.text, line) { return Some((md, 0, ch.len())); }
    let is_w = |c: char| c.is_ascii_alphanumeric() || c == '_';
    // Zeichenkette: nichts erklären
    if ch[..col].iter().filter(|c| **c == '"').count() % 2 == 1 { return None; }
    if !is_w(ch[col]) && ch[col] != '#' { return None; }
    let (mut a, mut z) = (col, col);
    while a > 0 && is_w(ch[a - 1]) { a -= 1; }
    while z < ch.len() && is_w(ch[z]) { z += 1; }
    if ch[col] == '#' { a = col; z = col + 1; while z < ch.len() && ch[z].is_ascii_alphabetic() { z += 1; } }
    let hash = a > 0 && ch[a - 1] == '#' || ch[a] == '#';
    let word: String = ch[a..z].iter().collect::<String>().trim_start_matches('#').to_string();
    if word.is_empty() { return None; }
    let (start, end) = (if a > 0 && ch[a - 1] == '#' { a - 1 } else { a }, z);
    // Direktive am Zeilenanfang
    if hash && src.trim_start().starts_with('#') {
        let w = word.to_ascii_lowercase();
        if let Some(md) = directive_card(&w) { return Some((md, start, end)); }
    }
    // Name aus `#define`
    let (tid, _) = context(r);
    let p = pre(r, &tid)?;
    let d = p.defines.iter().find(|d| d.name == word)?;
    let md = card(vc_i18n::t!("basicinfo-define", name = d.name.as_str(), value = d.value.as_str(), line = d.line), vc_i18n::t!("basicinfo-define-text"));
    Some((md, start, end))
}

/// Hex-Vorschläge für die Datei mit ihrem Dialekt und Zielsystem: `{ suggestions: [{line, from, to, source}] }`; mit `chosen` zusätzlich der
/// Text, in dem genau diese Vorschläge geschrieben sind.
pub fn hex(r: &Req, chosen: Option<&[bool]>) -> Result<Value, String> {
    let (tid, di) = context(r);
    let dialect = di.map(|d| d.id).unwrap_or_else(|| "cbm_v2".into());
    let s = crate::hexhint::suggestions(r.data, &dialect, &tid, r.text)?;
    let zeilen: Vec<&str> = r.text.split('\n').collect();
    let mut v = json!({ "suggestions": s.iter().map(|x| json!({ "line": x.line, "from": x.from, "to": x.to, "source": zeilen.get(x.line).map_or("", |z| z.trim()) })).collect::<Vec<_>>() });
    if let Some(c) = chosen { v["text"] = json!(crate::hexhint::apply_suggestions(r.text, &s, c)); }
    Ok(v)
}

#[cfg(test)]
mod block_tests {
    use super::*;
    #[test]
    fn assemblerfehler_im_block_stehen_in_der_basic_zeile() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let dir = std::env::temp_dir().join(format!("vc_blockdiag_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let run = |text: &str| block_diagnostics(&Req { root: &dir, data: &data, rel: "t.bas", text });
        assert!(run("10 PRINT 1\n#asm w\nstart: lda #1\n rts\n#endasm\n").is_empty());
        assert!(run("#asm w\n#endasm\n").is_empty(), "leerer Block entsteht beim Tippen");
        assert!(run("10 PRINT 1\n").is_empty());
        let d = run("10 PRINT 1\n#asm w\nstart: lda #1\n foo\n rts\n#endasm\n");
        assert_eq!(d.first().map(|x| x["line"].clone()), Some(json!(3)), "{d:?}");
        assert!(!run("#asm w\n rts\n").is_empty(), "fehlendes #endasm");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
