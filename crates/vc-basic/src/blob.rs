// SPDX-License-Identifier: GPL-3.0-or-later
//! Maschinencode im nativen BASIC (Konzept „BASIC-Editor und Dialekte“, 6.3, Entscheidung B14): Direktive
//! `#asm "datei.asm" [with "song.asm"]` und Marken des Codes im Programmtext als `asm.name` (wird beim Build durch die Dezimaladresse ersetzt).
//!
//! Der Kern hier ist **assemblerfrei**: Der Aufrufer reicht eine Funktion herein, die den Code übersetzt (in der IDE und in `vcc` ist das
//! `vc_ide::blob::assemble_blobs`, die Technik des strukturierten BASIC). Die Platzierung:
//! * [`Placement::Behind`] (Commodore): der Code liegt **hinter dem BASIC-Text** im PRG. Seine Adresse hängt von der Länge des Programms ab,
//!   und diese von den eingesetzten Zahlen; darum wird wiederholt, bis die Adresse stabil ist (höchstens acht Durchgänge).
//! * [`Placement::Data`] (MEGA65, Atari): der Code kommt als **DATA-Zeilen** ab dem Label `@asm_data` (Blöcke `adresse,anzahl,werte…`, Ende `0`) und wird
//!   vom Programm selbst an die feste Adresse geladen. Atari: die Adresse liegt unter `$A000` an einer Seitengrenze.
//!
//! Dem Programm stehen außer den Marken des Codes `asm.base_addr` (Anfang des Codes) und `asm.base_page` (Seite, für `POKE 106`) zur Verfügung.
use crate::structured::{parse_blob, BlobReq};
use crate::{compile_plain_atari, compile_plain_cbm, PlainAtari, PlainCbm, PlainOptions};
use vc_core::{msg, Diagnostic};

/// Ergebnis des Assemblierens
#[derive(Debug, Clone, Default)]
pub struct Assembled {
    /// Bytes ab der Basisadresse (bei `Behind` der Anhang)
    pub bytes: Vec<u8>,
    /// Marken des Codes (Name klein, Wert)
    pub symbols: Vec<(String, i64)>,
    /// Blöcke (Adresse, Bytes) für DATA-Zeilen
    pub chunks: Vec<(u16, Vec<u8>)>,
    /// Zahl der Blöcke je `#asm`-Zeile (in der Reihenfolge der Zeilen); leer: alle Blöcke gehören zu Programmen ohne Namen
    pub chunk_counts: Vec<usize>,
}

/// Übersetzt die Blobs ab `addr`; `strict`: der Code muss genau bei `addr` beginnen
pub type AsmFn<'a> = dyn FnMut(&[BlobReq], usize, bool) -> Result<Assembled, Vec<Diagnostic>> + 'a;

#[derive(Debug, Clone, Copy)]
pub enum Placement {
    /// hinter dem BASIC-Text (Commodore)
    Behind,
    /// als DATA-Zeilen; `Some(adresse)` fest (MEGA65), `None`: unter `$A000` an einer Seitengrenze (Atari)
    Data(Option<usize>),
    /// Commodore mit `data`-Option (C64): ohne `data` wie `Behind`; mit `data` als DATA-Zeilen, der Code liegt unter `ceiling` an einer Seitengrenze und
    /// der Loader senkt die Obergrenze des BASIC-Speichers (`$37/$38`) und den Zeiger der Zeichenketten (`$33/$34`) darunter ab
    BehindOrTop { ceiling: usize },
}

/// Ergebnis mit Maschinencode
pub struct Blobbed<T> {
    pub built: T,
    /// Speicher, den Code aus `#asm` … `data` belegt (Adresse, Länge); leer, wenn er hinter dem BASIC-Text liegt
    pub chunks: Vec<(u16, usize)>,
    /// Bytes hinter dem BASIC-Text (nur `Behind`; sie sind in `built.prg` schon enthalten)
    pub behind: Vec<u8>,
    pub base: usize,
    pub size: usize,
    pub symbols: Vec<(String, i64)>,
}

/// Zeile `#asm …`?
pub fn is_blob_directive(line: &str) -> bool {
    let t = line.trim();
    t.get(..4).map_or(false, |h| h.eq_ignore_ascii_case("#asm")) && t[4..].starts_with(|c: char| c.is_whitespace() || c == '"')
}

/// Kopfzeile eines Blocks: `#asm name [data]` (ohne Zeichenkette), der Assembler steht in den folgenden Zeilen bis `#endasm`
pub fn is_block_header(line: &str) -> bool {
    let t = line.trim();
    is_blob_directive(line) && t[4..].trim_start().starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
}

/// Zeile `#endasm`?
pub fn is_block_end(line: &str) -> bool { line.trim().eq_ignore_ascii_case("#endasm") }

/// Für jede Zeile: liegt sie in einem Block (Zeilen hinter der Kopfzeile bis einschließlich `#endasm`)? Die Kopfzeile selbst zählt nicht mit
/// (sie ist eine Direktive wie jede andere). Ohne `#endasm` reicht der Block bis zum Ende. Umwandlungen, Prüfungen und Formatierer lassen diese Zeilen aus.
pub fn block_mask<'a>(lines: impl IntoIterator<Item = &'a str>) -> Vec<bool> {
    let mut in_block = false;
    lines.into_iter().map(|l| {
        if in_block { if is_block_end(l) { in_block = false; } true }
        else { if is_block_header(l) { in_block = true; } false }
    }).collect()
}

/// Zeile mit dem früheren Namen `#blob …`? (gibt es nicht mehr: Fehler `B177` mit dem Hinweis auf `#asm`)
pub fn is_old_blob_directive(line: &str) -> bool {
    let t = line.trim();
    t.get(..5).map_or(false, |h| h.eq_ignore_ascii_case("#blob")) && t[5..].starts_with(|c: char| c.is_whitespace() || c == '"')
}

/// Gültiger Name eines Programms (`#asm "datei.asm" as name`)
fn ist_name(n: &str) -> bool { n.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') }

/// Sucht die `#asm`-Zeilen, ohne etwas zu übersetzen. Hinter den Zeichenketten darf `as name` stehen: Der Name gibt dem Programm einen eigenen
/// Namensraum (`asm.name.label`) und einen eigenen Loader (`@asm_name`).
pub fn find_blobs(src: &str, file: &str) -> Result<Vec<BlobReq>, Vec<Diagnostic>> {
    let (mut out, mut errs): (Vec<BlobReq>, Vec<Diagnostic>) = (vec![], vec![]);
    let ls: Vec<&str> = src.lines().collect();
    let mut skip_to = 0usize;
    for (i, l) in ls.iter().enumerate() {
        if i < skip_to { continue; }
        let l = *l;
        if is_block_header(l) {
            // `#asm name [data]` … `#endasm`
            let t = l.trim();
            let rest: Vec<&str> = t[4..].split_whitespace().collect();
            let (name, data) = (rest.first().map_or(String::new(), |x| x.to_ascii_lowercase()), rest.get(1).map_or(false, |x| x.eq_ignore_ascii_case("data")));
            let bad = !ist_name(&name) || rest.len() > 2 || (rest.len() == 2 && !data);
            let end = ls[i + 1..].iter().position(|x| is_block_end(x));
            if bad { errs.push(Diagnostic::error("B177", file, i + 1, msg!("diag-basic-b177-block-syntax"))); }
            else if out.iter().any(|o| o.name.as_deref() == Some(name.as_str())) { errs.push(Diagnostic::error("B177", file, i + 1, msg!("diag-basic-b177-blob-name-twice", name = name.as_str()))); }
            let Some(end) = end else { errs.push(Diagnostic::error("B177", file, i + 1, msg!("diag-basic-b177-block-unclosed"))); break };
            skip_to = i + 1 + end + 1;
            if bad || out.iter().any(|o| o.name.as_deref() == Some(name.as_str())) { continue; }
            // Assemblertext mit den Zeilennummern des BASIC-Textes: die Kopfzeile wird zu `.org asm_base`
            let mut text = "\n".repeat(i);
            text.push_str(".org asm_base\n");
            for b in &ls[i + 1..i + 1 + end] { text.push_str(b); text.push('\n'); }
            out.push(BlobReq { file: format!("#asm {name}"), with: vec![], src: (file.to_string(), i + 1), name: Some(name), data, inline: Some(text) });
            continue;
        }
        if !is_blob_directive(l) { continue; }
        let i = i;
        let t = l.trim();
        match parse_blob(&format!("blob{}", &t[4..]), (file.to_string(), i + 1)) {
            Some(mut b) => {
                let tail = t.rfind('"').map_or("", |p| t[p + 1..].trim());
                let mut w = tail.split_whitespace().peekable();
                let mut bad = false;
                while let Some(x) = w.next() {
                    if x.eq_ignore_ascii_case("data") && !b.data { b.data = true; }
                    else if x.eq_ignore_ascii_case("as") && b.name.is_none() {
                        match w.next().map(|n| n.to_ascii_lowercase()).filter(|n| ist_name(n)) { Some(n) => b.name = Some(n), None => { bad = true; break; } }
                    } else { bad = true; break; }
                }
                if bad { errs.push(Diagnostic::error("B177", file, i + 1, msg!("diag-basic-b177-blob-syntax"))); continue; }
                if let Some(n) = &b.name { if out.iter().any(|o| o.name.as_deref() == Some(n.as_str())) { errs.push(Diagnostic::error("B177", file, i + 1, msg!("diag-basic-b177-blob-name-twice", name = n.as_str()))); continue; } }
                out.push(b);
            }
            None => errs.push(Diagnostic::error("B177", file, i + 1, msg!("diag-basic-b177-blob-syntax"))),
        }
    }
    if errs.is_empty() { Ok(out) } else { Err(errs) }
}

/// Marken, die erst der Build anlegt (`@asm_name`, `@asm_name_data`, `@asm_data`): Sie stehen in keiner Quellzeile, ein Verweis darauf ist trotzdem gültig.
/// Die Umwandlungen (`labels`) lassen solche Verweise stehen; ersetzt werden sie beim Übersetzen.
pub(crate) fn build_labels<'a>(sources: impl IntoIterator<Item = &'a str>) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    for src in sources {
        if src.lines().any(|l| matches!(crate::loader::parse_directive(l), crate::loader::Tail::Loader(_))) { out.insert(LOADER_LABELS.to_string()); }
        for b in find_blobs(src, "").unwrap_or_default() {
            match b.name { Some(n) => { out.insert(format!("asm_{n}_data")); out.insert(format!("asm_{n}")); } None => { out.insert("asm_data".to_string()); } }
        }
    }
    out
}

/// Eintrag in [`build_labels`]: das Programm hat DATA-Loader, deren Marken `load_…` und `show_…` erst der Build anlegt
pub(crate) const LOADER_LABELS: &str = "*loader";

/// Ist `name` eine Marke, die erst der Build anlegt?
pub(crate) fn is_build_label(built: &std::collections::HashSet<String>, name: &str) -> bool {
    built.contains(name) || (built.contains(LOADER_LABELS) && (name.starts_with("load_") || name.starts_with("show_")))
}

/// Namen hinter `asm.` im Programmtext (klein, ohne Wiederholung), außer in Zeichenketten, nach `REM` und in `DATA`
pub fn asm_refs(src: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for l in src.lines() {
        let t = l.trim_start();
        if t.starts_with(';') || t.starts_with('#') { continue; }
        let ch: Vec<char> = l.chars().collect();
        let (mut i, mut quote) = (0, false);
        while i < ch.len() {
            let c = ch[i];
            if c == '"' { quote = !quote; i += 1; continue; }
            if quote { i += 1; continue; }
            if c.is_ascii_alphabetic() || c == '_' {
                let mut j = i;
                while j < ch.len() && (ch[j].is_ascii_alphanumeric() || ch[j] == '_') { j += 1; }
                let w: String = ch[i..j].iter().collect::<String>().to_ascii_uppercase();
                if w == "REM" { break; }
                if w == "DATA" { while j < ch.len() && ch[j] != ':' { j += 1; } i = j; continue; }
                if w == "ASM" && ch.get(j) == Some(&'.') && i.checked_sub(1).map_or(true, |p| !ch[p].is_ascii_alphanumeric()) {
                    let mut k = j + 1;
                    while k < ch.len() && (ch[k].is_ascii_alphanumeric() || ch[k] == '_') { k += 1; }
                    // `asm.programm.label`: der Name eines Programms (`as programm`) und sein Label
                    if ch.get(k) == Some(&'.') && ch.get(k + 1).map_or(false, |c| c.is_ascii_alphabetic() || *c == '_') {
                        k += 1;
                        while k < ch.len() && (ch[k].is_ascii_alphanumeric() || ch[k] == '_') { k += 1; }
                    }
                    let name: String = ch[j + 1..k].iter().collect::<String>().to_ascii_lowercase();
                    if !name.is_empty() && !out.contains(&name) { out.push(name); }
                    i = k; continue;
                }
                i = j; continue;
            }
            i += 1;
        }
    }
    out
}

/// Quelle ohne `#asm`-Zeilen (gleiche Zeilenzahl: die Zeilen werden leer)
fn strip(src: &str) -> String {
    let ls: Vec<&str> = src.lines().collect();
    let m = block_mask(ls.iter().copied());
    let mut t = ls.iter().zip(m).map(|(l, b)| if b || is_blob_directive(l) { "" } else { *l }).collect::<Vec<_>>().join("\n");
    if src.ends_with('\n') { t.push('\n'); }
    t
}

fn data_block(chunks: &[(u16, Vec<u8>)], label: &str, marker: Option<&str>) -> String {
    let mut s = String::new();
    let mut first = true;
    if let Some(m) = marker { s.push_str(&format!("@{label}: DATA \"{m}\"\n")); first = false; }
    let mut put = |t: String, s: &mut String| { if first { s.push_str(&format!("@{label}: ")); first = false; } s.push_str("DATA "); s.push_str(&t); s.push('\n'); };
    for (addr, bytes) in chunks {
        put(format!("{addr},{}", bytes.len()), &mut s);
        for row in bytes.chunks(16) { put(row.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(","), &mut s); }
    }
    put("0".into(), &mut s);
    s
}

/// Wie ein benanntes Programm geladen wird
#[derive(Clone, Copy, PartialEq)]
enum Lader { /** C64 mit `data`: Seite der neuen Obergrenze; der Loader senkt sie ab und sucht seine Daten über eine Zeichenkette als Marke (BASIC V2 kennt kein `RESTORE zeile`) */ C64(u8), /** Commodore: der Code steht schon im Speicher, `GOSUB @asm_name` tut nichts */ Leer, /** Atari: Schleife aus DATA-Zeilen */ Atari, /** MEGA65: wie Atari, davor `BANK 0` (BASIC 65 erreicht Bank 0 sonst nicht mit POKE) */ Mega65 }

/// Die Zeilen, die ein benanntes Programm braucht: der Loader `@asm_name` (zum Aufruf mit `GOSUB`) und bei DATA-Zeilen die Daten `@asm_name_data`.
/// Der Loader benutzt die Variablen `ZA`, `ZN`, `ZI` und `ZB` und stellt die DATA-Zeiger mit `RESTORE` neu.
fn lader_zeilen(name: &str, chunks: &[(u16, Vec<u8>)], art: Lader) -> String {
    match art {
        Lader::Leer => format!("@asm_{name}: RETURN\n"),
        Lader::C64(page) => format!("@asm_{name}: IF PEEK(56)>{page} THEN POKE 56,{page}: POKE 52,{page}: POKE 55,0: POKE 51,0\nRESTORE\n@asm_{name}_s: READ ZS$: IF ZS$<>\"@asm_{name}\" THEN GOTO @asm_{name}_s\n@asm_{name}_l: READ ZA: IF ZA=0 THEN RESTORE: RETURN\nREAD ZN: FOR ZI=0 TO ZN-1: READ ZB: POKE ZA+ZI,ZB: NEXT ZI: GOTO @asm_{name}_l\n{}", data_block(chunks, &format!("asm_{name}_data"), Some(&format!("@asm_{name}")))),
        Lader::Atari | Lader::Mega65 => {
            let bank = if art == Lader::Mega65 { "BANK 0: " } else { "" };
            format!("@asm_{name}: {bank}RESTORE @asm_{name}_data\n@asm_{name}_l: READ ZA: IF ZA=0 THEN RETURN\nREAD ZN: FOR ZI=0 TO ZN-1: READ ZB: POKE ZA+ZI,ZB: NEXT ZI: GOTO @asm_{name}_l\n{}", data_block(chunks, &format!("asm_{name}_data"), None))
        }
    }
}

/// Alles, was hinter den Programmtext kommt: bei benannten Programmen ein `END` (damit das Programm nicht in einen Loader hineinläuft),
/// ihre Loader samt Daten und die DATA-Zeilen der Programme ohne Namen (`@asm_data`). `chunks`: alle Blöcke, `a.chunk_counts` ordnet sie den Zeilen zu.
fn anhang(reqs: &[BlobReq], a: &Assembled, art: Lader, mit_daten: bool) -> String {
    let mut s = String::new();
    let mut pos = 0usize;
    let (mut ohne_name, mut benannt) = (vec![], vec![]);
    for (i, r) in reqs.iter().enumerate() {
        let n = if a.chunk_counts.is_empty() { if r.name.is_none() { a.chunks.len() } else { 0 } } else { a.chunk_counts.get(i).copied().unwrap_or(0) };
        let teil = a.chunks.get(pos..(pos + n).min(a.chunks.len())).unwrap_or(&[]).to_vec();
        pos += n;
        match &r.name { Some(nm) => benannt.push((nm.clone(), teil)), None => ohne_name.extend(teil) }
    }
    if !benannt.is_empty() {
        s.push_str("END\n");
        for (nm, teil) in &benannt { s.push_str(&lader_zeilen(nm, teil, art)); }
    }
    if mit_daten && reqs.iter().any(|r| r.name.is_none()) { s.push_str(&data_block(&ohne_name, "asm_data", None)); }
    s
}

/// Setzt die Marken als Namen für `asm.…`; fehlt eine Marke, die der Text braucht, gibt es `B177`
fn with_symbols(o: &PlainOptions, refs: &[String], syms: &[(String, i64)], base: usize, first: &BlobReq, strict: bool) -> Result<PlainOptions, Vec<Diagnostic>> {
    let mut o2 = o.clone();
    let mut all: Vec<(String, i64)> = syms.to_vec();
    all.push(("base_addr".into(), base as i64));
    all.push(("base_page".into(), (base >> 8) as i64));
    for r in refs {
        match all.iter().find(|(n, _)| n == r) {
            Some((_, v)) => o2.defines.push((format!("asm.{r}"), v.to_string())),
            None if strict => return Err(vec![Diagnostic::error("B177", &first.src.0, first.src.1, msg!("diag-basic-b177-symbol-missing", name = r.as_str()))]),
            None => o2.defines.push((format!("asm.{r}"), "0".into())),
        }
    }
    Ok(o2)
}

/// Prüft, dass die Datenzeilen im Nummernmodus noch Platz haben (`B173`)
fn check_range(text: &str, lines: usize, o: &PlainOptions, at: &BlobReq) -> Result<(), Vec<Diagnostic>> {
    let last = text.lines().filter_map(|l| { let t = l.trim_start(); let d: String = t.chars().take_while(char::is_ascii_digit).collect(); d.parse::<u32>().ok() }).max();
    if let Some(l) = last { if l as u64 + o.step as u64 * lines as u64 > o.max_line as u64 { return Err(vec![Diagnostic::error("B173", &at.src.0, at.src.1, msg!("diag-basic-b173-blob-range", last = l, lines = lines, max = o.max_line))]); } }
    Ok(())
}

/// Natives CBM-BASIC mit `#asm` → PRG (siehe Moduldoku)
pub fn compile_plain_cbm_blobs(src: &str, d: &crate::Dialect, o: &PlainOptions, load: u16, place: Placement, asm: &mut AsmFn) -> Result<Blobbed<PlainCbm>, Vec<Diagnostic>> {
    let reqs = find_blobs(src, &o.file)?;
    let text = strip(src);
    if reqs.is_empty() { return compile_plain_cbm(&text, d, o, load).map(|built| Blobbed { built, chunks: vec![], behind: vec![], base: 0, size: 0, symbols: vec![] }); }
    let refs = asm_refs(&text);
    let place = match place {
        Placement::BehindOrTop { ceiling } if reqs.iter().any(|r| r.data) => return compile_cbm_top(&reqs, &text, &refs, d, o, load, ceiling, asm),
        Placement::BehindOrTop { .. } => Placement::Behind,
        Placement::Behind if reqs.iter().any(|r| r.data) => return Err(vec![Diagnostic::error("B177", &reqs[0].src.0, reqs[0].src.1, msg!("diag-basic-b177-data-unsupported"))]),
        p => p,
    };
    match place {
        Placement::Behind => {
            // benannte Programme: `END` und je Programm ein leerer Loader `@asm_name: RETURN` (der Code steht beim Laden schon im Speicher)
            let tail = anhang(&reqs, &Assembled::default(), Lader::Leer, false);
            let text = if tail.is_empty() { text } else { format!("{}{}{}", text, if text.ends_with('\n') || text.is_empty() { "" } else { "\n" }, tail) };
            let first = compile_plain_cbm(&text, d, &with_symbols(o, &refs, &[], 0, &reqs[0], false)?, load)?;
            let mut addr = load as usize + first.prg.len() - 2;
            for _ in 0..8 {
                let a = asm(&reqs, addr, true)?;
                let mut c = compile_plain_cbm(&text, d, &with_symbols(o, &refs, &a.symbols, addr, &reqs[0], true)?, load)?;
                let end = load as usize + c.prg.len() - 2;
                if end == addr {
                    if end + a.bytes.len() > 0xFFFF { return Err(vec![Diagnostic::error("B177", &reqs[0].src.0, reqs[0].src.1, msg!("diag-basic-b177-too-large", end = format!("{:05X}", end + a.bytes.len())))]); }
                    c.prg.extend_from_slice(&a.bytes);
                    return Ok(Blobbed { chunks: vec![], size: a.bytes.len(), behind: a.bytes, base: addr, symbols: a.symbols, built: c });
                }
                addr = end;
            }
            Err(vec![Diagnostic::error("B177", &reqs[0].src.0, reqs[0].src.1, msg!("diag-basic-b177-address-unstable"))])
        }
        Placement::BehindOrTop { .. } => unreachable!(),
        Placement::Data(base) => {
            let base = base.unwrap_or(0x1800);
            let a = asm(&reqs, base, false)?;
            let block = anhang(&reqs, &a, Lader::Mega65, true);
            check_range(&text, block.lines().count(), o, &reqs[0])?;
            let full = format!("{}{}{}", text, if text.ends_with('\n') || text.is_empty() { "" } else { "\n" }, block);
            let anfang = anfang(&a, base);
            let built = compile_plain_cbm(&full, d, &with_symbols(o, &refs, &a.symbols, anfang, &reqs[0], true)?, load)?;
            ueberlappt_text(&built.prg, load, &a, &reqs[0])?;
            Ok(Blobbed { chunks: ranges(&a), size: a.chunks.iter().map(|c| c.1.len()).sum(), behind: vec![], base: anfang, symbols: a.symbols, built })
        }
    }
}

fn ranges(a: &Assembled) -> Vec<(u16, usize)> { a.chunks.iter().map(|c| (c.0, c.1.len())).collect() }

/// Anfang des Codes bei DATA-Zeilen: der tiefste Block (mit festem `.org` nicht der Standardplatz `base`)
fn anfang(a: &Assembled, base: usize) -> usize { a.chunks.iter().map(|c| c.0 as usize).min().unwrap_or(base) }

/// Der BASIC-Text (samt Loadern und DATA-Zeilen) darf den niedrigsten Codeblock nicht erreichen (`B177`)
fn ueberlappt_text(prg: &[u8], load: u16, a: &Assembled, at: &BlobReq) -> Result<(), Vec<Diagnostic>> {
    let end = load as usize + prg.len() - 2;
    match a.chunks.iter().map(|c| c.0 as usize).filter(|s| *s >= load as usize).min() {
        Some(low) if end > low => Err(vec![Diagnostic::error("B177", &at.src.0, at.src.1, msg!("diag-basic-b177-overlap", text_end = format!("{:04X}", end), code = format!("{:04X}", low)))]),
        _ => Ok(()),
    }
}

/// C64 mit `data`: DATA-Zeilen, Code ganz oben unter `ceiling` (Seitengrenze); der Loader senkt die Obergrenze des BASIC-Speichers ab
fn compile_cbm_top(reqs: &[BlobReq], text: &str, refs: &[String], d: &crate::Dialect, o: &PlainOptions, load: u16, ceiling: usize, asm: &mut AsmFn) -> Result<Blobbed<PlainCbm>, Vec<Diagnostic>> {
    let probe = asm(reqs, ceiling - 0x100, false)?;
    let base = (ceiling.saturating_sub(probe.bytes.len())) & 0xFF00;
    if base < 0x2000 { return Err(vec![Diagnostic::error("B177", &reqs[0].src.0, reqs[0].src.1, msg!("diag-basic-b177-code-too-large", bytes = probe.bytes.len()))]); }
    let a = asm(reqs, base, false)?;
    // geschützt wird ab der tiefsten Seite, die Code im BASIC-RAM belegt (auch bei einem festen `.org` unterhalb von `base`)
    let page = a.chunks.iter().map(|c| c.0 as usize).filter(|s| *s < ceiling).map(|s| s >> 8).min().unwrap_or(base >> 8).min(base >> 8) as u8;
    let block = anhang(reqs, &a, Lader::C64(page), true);
    check_range(text, block.lines().count(), o, &reqs[0])?;
    let full = format!("{}{}{}", text, if text.ends_with('\n') || text.is_empty() { "" } else { "\n" }, block);
    let anfang = anfang(&a, base);
    let built = compile_plain_cbm(&full, d, &with_symbols(o, refs, &a.symbols, anfang, &reqs[0], true)?, load)?;
    ueberlappt_text(&built.prg, load, &a, &reqs[0])?;
    Ok(Blobbed { chunks: ranges(&a), size: a.chunks.iter().map(|c| c.1.len()).sum(), behind: vec![], base: anfang, symbols: a.symbols, built })
}

/// Natives Atari-BASIC mit `#asm`: der Code kommt als DATA-Zeilen (`Placement::Data(None)`: unter `$A000`, an einer Seitengrenze)
pub fn compile_plain_atari_blobs(src: &str, d: &crate::atari::AtariDialect, o: &PlainOptions, asm: &mut AsmFn) -> Result<Blobbed<PlainAtari>, Vec<Diagnostic>> {
    let reqs = find_blobs(src, &o.file)?;
    let text = strip(src);
    if reqs.is_empty() { return compile_plain_atari(&text, d, o).map(|built| Blobbed { built, chunks: vec![], behind: vec![], base: 0, size: 0, symbols: vec![] }); }
    let refs = asm_refs(&text);
    let probe = asm(&reqs, 0x6000, false)?;
    let base = (0xA000usize.saturating_sub(probe.bytes.len())) & 0xFF00;
    if base < 0x4000 { return Err(vec![Diagnostic::error("B177", &reqs[0].src.0, reqs[0].src.1, msg!("diag-basic-b177-code-too-large", bytes = probe.bytes.len()))]); }
    let a = asm(&reqs, base, false)?;
    let block = anhang(&reqs, &a, Lader::Atari, true);
    check_range(&text, block.lines().count(), o, &reqs[0])?;
    let full = format!("{}{}{}", text, if text.ends_with('\n') || text.is_empty() { "" } else { "\n" }, block);
    let built = compile_plain_atari(&full, d, &with_symbols(o, &refs, &a.symbols, base, &reqs[0], true)?)?;
    Ok(Blobbed { chunks: ranges(&a), size: a.chunks.iter().map(|c| c.1.len()).sum(), behind: vec![], base, symbols: a.symbols, built })
}
