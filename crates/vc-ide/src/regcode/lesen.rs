// SPDX-License-Identifier: GPL-3.0-or-later
//! Rückweg des Register-Designers (Konzept `Konzept-Register-Designer.md`, Abschnitt 8): **konstante** Registerzugriffe im Quelltext erkennen.
//! Erkannt wird nur Eindeutiges in gerader Folge; alles andere gilt als „berechnet – nicht erkannt“ und wird nur benannt, nie geraten.
//!
//! * Assembler: `lda`/`ldx`/`ldy #W` (auch `and`/`ora`/`eor #W` darauf oder auf ein vorher geladenes Register) und `sta`/`stx`/`sty` auf ein
//!   Register (`chip.reg`, Adresse oder Konstante der Datei). `W` ist eine Zahl (`$`, `%`, dezimal), eine Konstante der Datei oder deren `|`-Verknüpfung
//!   (so schreibt die Variante „Mit Konstanten“). Labels, Sprünge, Aufrufe, Direktiven und unbekannte Befehle (Makros) beenden die Folge.
//! * BASIC: `poke n, w`, `poke n, peek(n) or m` bzw. `and m` (Turbo-BASIC XL `!`, `&`), `poke v + k, w` bei `v = zahl` weiter oben, mehrere
//!   Anweisungen je Zeile. Labels, Sprünge, Schleifen und `if` vergessen die Variablen. Die Rechenform des Atari BASIC wird nicht erkannt.
use super::{Bitwise, Dialect};
use crate::chipmap::{ChipMap, RegInfo};
use std::collections::HashMap;

/// Die eine Stelle im Quelltext, an der der Wert steht: nur bei Absolutwerten, die genau einen Zugriff speisen
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stelle { /// Zeile ab 1
    pub line: usize, /// Spalten in UTF-16-Einheiten ab 0
    pub from: usize, pub to: usize, /// Wortlaut der Stelle (z. B. `$1B`), damit die Oberfläche Schreibweise und Stand prüfen kann
    pub text: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fund {
    /// `vic2.ctrl1`; bei einem Schatten das Hardwareregister
    pub label: String,
    pub mask: u8,
    pub value: u8,
    /// Zeilen ab 1: Beginn der Folge (Laden) und Zugriff
    pub von: usize,
    pub bis: usize,
    pub stelle: Option<Stelle>,
    /// Geschrieben wird das Schattenregister des Betriebssystems
    pub schatten: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gelesen { pub funde: Vec<Fund>, /// (Zeile ab 1, Register): Zugriff mit berechnetem Wert
    pub unklar: Vec<(usize, String)> }

/// Zahl in den Schreibweisen des Zahlenpasses: `$1B`, `0x1B`, `%0001`, `27`
fn zahl(s: &str) -> Option<u32> {
    let (d, r) = if let Some(x) = s.strip_prefix('$') { (x, 16) } else if let Some(x) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) { (x, 16) } else if let Some(x) = s.strip_prefix('%') { (x, 2) } else { (s, 10) };
    if d.is_empty() || !d.chars().all(|c| c.is_digit(r)) { return None; }
    u32::from_str_radix(d, r).ok()
}

fn utf16(s: &str, byte: usize) -> usize { s[..byte].encode_utf16().count() }

/// Register zur Adresse; ein Schattenregister führt auf das Hardwareregister
fn zur_adresse<'a>(map: &'a ChipMap, a: u32) -> Option<(&'a RegInfo, bool)> {
    if let Some(hw) = map.regs().iter().find(|r| r.shadow.as_deref().and_then(|l| map.by_label(l)).is_some_and(|s| s.addr as u32 == a)) { return Some((hw, true)); }
    let r = map.regs().iter().filter(|r| r.addr as u32 == a).collect::<Vec<_>>();
    // Lese- und Schreibregister teilen sich Adressen (GTIA): geschrieben wird das Schreibregister
    r.iter().find(|r| r.access != "r").or_else(|| r.first()).copied().map(|r| (r, false)).or_else(|| map.lookup(a).map(|r| (r, false)))
}

fn zum_namen<'a>(map: &'a ChipMap, name: &str) -> Option<(&'a RegInfo, bool)> {
    let n = name.to_ascii_lowercase();
    if let Some(hw) = map.regs().iter().find(|r| r.shadow.as_deref() == Some(n.as_str())) { return Some((hw, true)); }
    map.by_label(&n).map(|r| (r, false))
}

// ------------------------------------------------------------------------------------------------ Assembler

#[derive(Clone, Default)]
struct Akku { /// bekannte Bits und ihr Wert
    mask: u8, value: u8, /// geladen aus diesem Register (dann bleiben die übrigen Bits dessen Bits)
    aus: Option<String>, /// Nummer der Wertstelle in `stellen`
    lit: Option<usize>, von: usize, /// überhaupt etwas Bekanntes geschehen
    gesetzt: bool }

fn code_teil(zeile: &str) -> &str {
    let mut im_text = false;
    let b = zeile.as_bytes();
    for i in 0..b.len() {
        match b[i] { b'"' => im_text = !im_text, b';' if !im_text => return &zeile[..i], b'/' if !im_text && b.get(i + 1) == Some(&b'/') => return &zeile[..i], _ => {} }
    }
    zeile
}

/// Ausdruck aus Zahlen und Konstanten, verknüpft mit `|` oder `+`; `~name & $FF` wie in den Konstanten des Generators
fn ausdruck(s: &str, konst: &HashMap<String, u32>) -> Option<u32> {
    let s = s.trim();
    if let Some((a, b)) = s.split_once('&') { return Some(ausdruck(a, konst)? & ausdruck(b, konst)?); }
    let mut oder = 0u32;
    for teil in s.split('|') {
        let mut summe = 0u32;
        for t in teil.split('+') {
            let t = t.trim();
            let (neg, t) = match t.strip_prefix('~') { Some(r) => (true, r.trim()), None => (false, t) };
            let v = zahl(t).or_else(|| konst.get(&t.to_ascii_lowercase()).copied())?;
            summe = summe.checked_add(if neg { !v } else { v })?;
        }
        oder |= summe;
    }
    Some(oder)
}

/// Konstante Zugriffe im Assembler-Quelltext
pub fn lies_asm(text: &str, map: &ChipMap) -> Gelesen {
    let mut g = Gelesen::default();
    let mut konst: HashMap<String, u32> = HashMap::new();
    let (mut a, mut x, mut y) = (Akku::default(), Akku::default(), Akku::default());
    // (Stelle, wie viele Zugriffe sie speist): nur eine Stelle mit genau einem Zugriff darf ersetzt werden
    let mut stellen: Vec<(Stelle, usize)> = vec![];
    let mut fund_lit: Vec<Option<usize>> = vec![];
    let mut block = false;
    for (i, roh) in text.lines().enumerate() {
        let nr = i + 1;
        if block { if roh.contains("*/") { block = false; } continue; }
        if roh.trim_start().starts_with("/*") { block = !roh.contains("*/"); continue; }
        let mut c = code_teil(roh);
        // Marke am Zeilenanfang: hierher kann gesprungen werden
        if let Some(erstes) = c.split_whitespace().next() {
            if erstes.ends_with(':') || (erstes.len() > 1 && erstes.starts_with('@')) {
                (a, x, y) = Default::default();
                c = &c[c.find(erstes).unwrap_or(0) + erstes.len()..];
            }
        }
        let t = c.trim();
        if t.is_empty() { continue; }
        // Konstante `name = wert` (auch `.const name = wert`)
        if let Some((links, rechts)) = t.split_once('=') {
            let name = links.trim().trim_start_matches(".const").trim();
            if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !name.starts_with(|c: char| c.is_ascii_digit()) {
                if let Some(v) = ausdruck(rechts, &konst) { konst.insert(name.to_ascii_lowercase(), v); } else { konst.remove(&name.to_ascii_lowercase()); }
                continue;
            }
        }
        let (mn, op) = match t.split_once(char::is_whitespace) { Some((m, o)) => (m.to_ascii_lowercase(), o.trim()), None => (t.to_ascii_lowercase(), "") };
        let register = |op: &str| -> Option<(&RegInfo, bool)> {
            if op.contains(',') || op.starts_with('#') || op.starts_with('(') { return None; }
            zum_namen(map, op).or_else(|| ausdruck(op, &konst).and_then(|v| zur_adresse(map, v)))
        };
        // Wertstelle eines unmittelbaren Operanden: nur ein einzelnes Zahlenliteral lässt sich ersetzen
        let mut stelle = |op: &str| -> Option<usize> {
            let lit = op.strip_prefix('#')?.trim();
            zahl(lit)?;
            let start = lit.as_ptr() as usize - roh.as_ptr() as usize;
            stellen.push((Stelle { line: nr, from: utf16(roh, start), to: utf16(roh, start + lit.len()), text: lit.to_string() }, 0));
            Some(stellen.len() - 1)
        };
        match mn.as_str() {
            "lda" | "ldx" | "ldy" => {
                let neu = if let Some(imm) = op.strip_prefix('#') {
                    match ausdruck(imm, &konst) { Some(v) => Akku { mask: 0xFF, value: v as u8, aus: None, lit: stelle(op), von: nr, gesetzt: true }, None => Akku::default() }
                } else {
                    match register(op) { Some((r, _)) => Akku { aus: Some(r.label()), von: nr, gesetzt: true, ..Default::default() }, None => Akku::default() }
                };
                match mn.as_str() { "lda" => a = neu, "ldx" => x = neu, _ => y = neu }
            }
            "and" | "ora" | "eor" => {
                let Some(v) = op.strip_prefix('#').and_then(|i| ausdruck(i, &konst)).map(|v| v as u8).filter(|_| a.gesetzt) else { a = Akku::default(); continue };
                match mn.as_str() {
                    "and" => { a.value &= v; a.mask |= !v; }
                    "ora" => { a.value |= v; a.mask |= v; }
                    _ => { a.value = (a.value ^ v) & a.mask; }
                }
                a.value &= a.mask;
                a.lit = None;
            }
            "sta" | "stx" | "sty" => {
                let Some((r, schatten)) = register(op) else { continue };
                let q = match mn.as_str() { "sta" => &a, "stx" => &x, _ => &y };
                // aus einem anderen Register geladen: die unbestimmten Bits stammen nicht vom Ziel
                let fremd = q.aus.as_deref().is_some_and(|l| l != r.label());
                if !q.gesetzt || q.mask == 0 || (fremd && q.mask != 0xFF) { g.unklar.push((nr, r.label())); continue; }
                if let Some(l) = q.lit { stellen[l].1 += 1; }
                fund_lit.push(q.lit);
                g.funde.push(Fund { label: r.label(), mask: q.mask, value: q.value & q.mask, von: q.von, bis: nr, stelle: None, schatten });
            }
            "tax" => x = a.clone(),
            "tay" => y = a.clone(),
            "txa" => a = x.clone(),
            "tya" => a = y.clone(),
            "inx" | "dex" => x = Akku::default(),
            "iny" | "dey" => y = Akku::default(),
            "adc" | "sbc" | "pla" | "tsx" => { a = Akku::default(); if mn == "tsx" { x = Akku::default(); } }
            "asl" | "lsr" | "rol" | "ror" | "inc" | "dec" => { if op.is_empty() || op.eq_ignore_ascii_case("a") { a = Akku::default(); } }
            "nop" | "sei" | "cli" | "clc" | "sec" | "cld" | "sed" | "clv" | "cmp" | "cpx" | "cpy" | "bit" | "pha" | "php" | "plp" => {}
            _ => (a, x, y) = Default::default(),
        }
    }
    for (f, l) in g.funde.iter_mut().zip(fund_lit) {
        if let Some((s, n)) = l.and_then(|l| stellen.get(l)) { if *n == 1 && f.mask == 0xFF { f.stelle = Some(s.clone()); } }
    }
    g
}

// ------------------------------------------------------------------------------------------------ BASIC

/// Anweisung ohne Leerzeichen und in Kleinbuchstaben, mit der Byte-Position jedes Zeichens in der Zeile
struct Kurz { s: Vec<char>, pos: Vec<usize> }
impl Kurz {
    fn text(&self, a: usize, b: usize) -> String { self.s[a..b].iter().collect() }
}

/// Zerlegt eine Zeile an `:` außerhalb von Zeichenketten; `rem` und ein `;` am Anfang einer Anweisung beenden die Zeile
fn anweisungen(zeile: &str, ab: usize) -> Vec<Kurz> {
    let mut out = vec![];
    let mut k = Kurz { s: vec![], pos: vec![] };
    let mut im_text = false;
    for (i, ch) in zeile.char_indices().skip_while(|(i, _)| *i < ab) {
        if ch == '"' { im_text = !im_text; }
        if !im_text {
            if ch == ':' { out.push(std::mem::replace(&mut k, Kurz { s: vec![], pos: vec![] })); continue; }
            if ch == ';' && k.s.is_empty() { break; }
            if ch.is_whitespace() { continue; }
        }
        k.s.push(ch.to_ascii_lowercase()); k.pos.push(i);
        if !im_text && k.s.len() >= 3 && k.s.ends_with(&['r', 'e', 'm']) && k.s.len() == 3 { k.s.clear(); k.pos.clear(); break; }
    }
    out.push(k);
    out
}

/// Summe aus Zahlen und bekannten Variablen
fn summe(s: &str, vars: &HashMap<String, u32>, sig: usize) -> Option<u32> {
    let mut v = 0u32;
    for t in s.split('+') {
        let w = zahl(t).or_else(|| if t.starts_with(|c: char| c.is_ascii_alphabetic()) && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { vars.get(&schluessel(t, sig)).copied() } else { None })?;
        v = v.checked_add(w)?;
    }
    Some(v)
}

fn schluessel(name: &str, sig: usize) -> String { name.chars().take(sig.max(1)).collect() }

/// Position des ersten `,` außerhalb von Klammern
fn komma(s: &[char]) -> Option<usize> {
    let mut tiefe = 0i32;
    for (i, c) in s.iter().enumerate() { match c { '(' => tiefe += 1, ')' => tiefe -= 1, ',' if tiefe == 0 => return Some(i), _ => {} } }
    None
}

/// `peek(adresse)` am Anfang: (Adresse, Rest dahinter)
fn peek<'a>(s: &'a str, vars: &HashMap<String, u32>, sig: usize) -> Option<(u32, &'a str)> {
    let r = s.strip_prefix("peek(")?;
    let zu = r.find(')')?;
    Some((summe(&r[..zu], vars, sig)?, &r[zu + 1..]))
}

/// Wertausdruck eines `POKE` an die Adresse `ziel`: (bestimmte Bits, Wert). Bitoperationen nur in den Dialekten, die sie bitweise rechnen.
fn wert(s: &str, ziel: u32, vars: &HashMap<String, u32>, d: &Dialect) -> Option<(u8, u8)> {
    let sig = d.sig_chars;
    if let Some(v) = summe(s, vars, sig).filter(|v| *v <= 255) { return Some((0xFF, v as u8)); }
    let (oder, und) = match d.bitwise { Bitwise::Words => ("or", "and"), Bitwise::Symbols => ("!", "&"), Bitwise::None => return None };
    let byte = |t: &str| summe(t, vars, sig).filter(|v| *v <= 255).map(|v| v as u8);
    // `(peek(a) and k) or s`
    if let Some(r) = s.strip_prefix('(') {
        let (innen, aussen) = r.rsplit_once(')')?;
        let (a, rest) = peek(innen, vars, sig)?;
        let k = byte(rest.strip_prefix(und)?)?;
        let v = byte(aussen.strip_prefix(oder)?)?;
        return (a == ziel).then_some((!k | v, v));
    }
    let (a, rest) = peek(s, vars, sig)?;
    if a != ziel { return None; }
    if let Some(m) = rest.strip_prefix(oder) { let m = byte(m)?; return Some((m, m)); }
    let m = byte(rest.strip_prefix(und)?)?;
    Some((!m, 0))
}

/// Anweisungen, nach denen eine Variable nicht mehr sicher den Wert von oben hat
const VERZWEIGT: &[&str] = &["go", "return", "for", "next", "on", "run", "def", "do", "loop", "read", "input", "get", "clr", "end", "stop", "else", "begin", "bend", "exit", "trap", "resume", "pop", "while", "wend", "repeat", "until", "proc", "exec"];

/// Konstante Zugriffe in nativem BASIC
pub fn lies_basic(text: &str, map: &ChipMap, d: &Dialect) -> Gelesen {
    let mut g = Gelesen::default();
    let mut vars: HashMap<String, u32> = HashMap::new();
    let mut block = false;
    for (i, roh) in text.lines().enumerate() {
        let nr = i + 1;
        let t = roh.trim();
        if block { if t.eq_ignore_ascii_case("#endasm") { block = false; } continue; }
        if t.len() > 4 && t[..t.char_indices().nth(4).map_or(t.len(), |x| x.0)].eq_ignore_ascii_case("#asm") && !t.contains('"') { block = true; continue; }
        if t.starts_with('#') { continue; }
        // Zeilennummer überspringen
        let kopf = roh.len() - roh.trim_start().trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let rest = roh[kopf..].trim_start();
        if rest.starts_with(';') { continue; }
        if rest.starts_with('@') { vars.clear(); continue; }
        for k in anweisungen(roh, kopf) {
            if k.s.is_empty() { continue; }
            let s: String = k.text(0, k.s.len());
            // alles hinter `if` läuft nur unter einer Bedingung
            if s.starts_with("if") { vars.clear(); break; }
            if let Some(arg) = s.strip_prefix("poke") {
                let zeichen: Vec<char> = arg.chars().collect();
                let Some(c) = komma(&zeichen) else { continue };
                let adr: String = zeichen[..c].iter().collect();
                let val: String = zeichen[c + 1..].iter().collect();
                let Some(a) = summe(&adr, &vars, d.sig_chars) else { continue };
                let Some((r, schatten)) = zur_adresse(map, a) else { continue };
                let Some((mask, value)) = wert(&val, a, &vars, d) else { g.unklar.push((nr, r.label())); continue };
                if mask == 0 { continue; }
                let stelle = if mask == 0xFF && zahl(&val).is_some() {
                    let von = k.s.len() - val.chars().count();
                    let (from, to) = (k.pos[von], k.pos[k.s.len() - 1] + 1);
                    let wort = &roh[from..to];
                    wort.eq_ignore_ascii_case(&val).then(|| Stelle { line: nr, from: utf16(roh, from), to: utf16(roh, to), text: wort.to_string() })
                } else { None };
                g.funde.push(Fund { label: r.label(), mask, value, von: nr, bis: nr, stelle, schatten });
                continue;
            }
            if VERZWEIGT.iter().any(|w| s.starts_with(w)) { vars.clear(); continue; }
            // Zuweisung `v = zahl`
            let z = s.strip_prefix("let").unwrap_or(&s);
            if let Some((name, ausdr)) = z.split_once('=') {
                if name.starts_with(|c: char| c.is_ascii_alphabetic()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    match summe(ausdr, &vars, d.sig_chars) { Some(v) => { vars.insert(schluessel(name, d.sig_chars), v); } None => { vars.remove(&schluessel(name, d.sig_chars)); } }
                }
            }
        }
    }
    g
}

#[cfg(test)]
mod tests {
    use super::*;
    fn data() -> std::path::PathBuf { std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
    fn map(t: &str) -> ChipMap { ChipMap::load(&data(), t) }
    fn kurz(g: &Gelesen) -> Vec<(String, u8, u8, usize, usize)> { g.funde.iter().map(|f| (f.label.clone(), f.mask, f.value, f.von, f.bis)).collect() }
    fn f(l: &str, m: u8, v: u8, a: usize, b: usize) -> (String, u8, u8, usize, usize) { (l.into(), m, v, a, b) }

    #[test]
    fn assembler_absolut_teilbits_und_wertstelle() {
        let src = "; Kopf\n        lda #$1b      ; Modus\n        sta vic2.ctrl1\n        lda vic2.ctrl1\n        and #%11101111\n        ora #32\n        sta $d011\n        ldx #6\n        stx 53280\n";
        let g = lies_asm(src, &map("c64"));
        assert_eq!(kurz(&g), vec![f("vic2.ctrl1", 0xFF, 0x1B, 2, 3), f("vic2.ctrl1", 0x30, 0x20, 4, 7), f("vic2.border", 0xFF, 6, 8, 9)]);
        let s = g.funde[0].stelle.as_ref().unwrap();
        assert_eq!((s.line, s.from, s.to, s.text.as_str()), (2, 13, 16, "$1b"));
        assert!(g.funde[1].stelle.is_none());
        assert_eq!(g.funde[2].stelle.as_ref().unwrap().text, "6");
    }

    #[test]
    fn assembler_raet_nie() {
        // Label dazwischen, berechneter Wert, Makro, Aufruf, gemeinsame Wertstelle, indiziert
        let src = "  lda #1\nhier:\n  sta vic2.border\n  lda wert\n  sta vic2.border\n  lda #2\n  makro\n  sta vic2.border\n  lda #3\n  jsr x\n  sta vic2.border\n  lda #4\n  sta vic2.border\n  sta vic2.bg0\n  lda #5\n  sta vic2.border,x\n  lda #6\n  adc #1\n  sta vic2.border\n";
        let g = lies_asm(src, &map("c64"));
        assert_eq!(kurz(&g), vec![f("vic2.border", 0xFF, 4, 12, 13), f("vic2.bg0", 0xFF, 4, 12, 14)]);
        assert!(g.funde.iter().all(|x| x.stelle.is_none()), "eine Stelle für zwei Zugriffe wird nicht ersetzt");
        assert_eq!(g.unklar.iter().map(|x| x.0).collect::<Vec<_>>(), vec![3, 5, 8, 11, 19]);
    }

    #[test]
    fn assembler_konstanten_und_fremdes_register() {
        let src = "VIC2_CTRL1_BMM = %00100000\nVIC2_CTRL1_DEN = %00010000\nX_MASK = %00110000\nbase = $d000\n  lda #VIC2_CTRL1_BMM | VIC2_CTRL1_DEN\n  sta base+17\n  lda vic2.ctrl2\n  ora #1\n  sta vic2.ctrl1\n  lda vic2.ctrl1\n  and #~X_MASK & $FF\n  sta vic2.ctrl1\n";
        let g = lies_asm(src, &map("c64"));
        assert_eq!(kurz(&g), vec![f("vic2.ctrl1", 0xFF, 0x30, 5, 6), f("vic2.ctrl1", 0x30, 0, 10, 12)]);
        assert_eq!(g.unklar, vec![(9, "vic2.ctrl1".to_string())]);
    }

    #[test]
    fn atari_schatten_fuehrt_auf_das_hardwareregister() {
        let g = lies_asm("  lda #$24\n  sta os.color4\n  lda #$0E\n  sta $02C4\n  lda #3\n  sta $d01b\n", &map("atari8"));
        assert_eq!(kurz(&g), vec![f("gtia.colbk", 0xFF, 0x24, 1, 2), f("gtia.colpf0", 0xFF, 0x0E, 3, 4), f("gtia.prior", 0xFF, 3, 5, 6)]);
        assert!(g.funde[0].schatten && g.funde[1].schatten && !g.funde[2].schatten);
    }

    fn dialekt(id: &str) -> Dialect { Dialect::load(&data(), id).unwrap() }

    #[test]
    fn basic_formen_des_generators_und_variablen() {
        let src = "10 REM poke 53280,1\n20 v=53248:POKE v+32, 6 : poke v + 17, peek(v + 17) or 32\n30 poke 53265, (peek(53265) and 207) or 16\n40 POKE53270,PEEK(53270)AND239\n50 print \"poke 53280,9\": poke 53281,a\n60 if x then poke 53280,2\n70 poke v+32,1\n";
        let g = lies_basic(src, &map("c64"), &dialekt("cbm_v2"));
        assert_eq!(kurz(&g), vec![f("vic2.border", 0xFF, 6, 2, 2), f("vic2.ctrl1", 32, 32, 2, 2), f("vic2.ctrl1", 0x30, 0x10, 3, 3), f("vic2.ctrl2", 0x10, 0, 4, 4)]);
        let s = g.funde[0].stelle.as_ref().unwrap();
        assert_eq!((s.line, s.text.as_str()), (2, "6"));
        assert_eq!(&src.lines().nth(1).unwrap()[s.from..s.to], "6");
        assert_eq!(g.unklar, vec![(5, "vic2.bg0".to_string())]);
    }

    #[test]
    fn basic_dialekte_turbo_und_atari() {
        let turbo = lies_basic("10 poke 710, peek(710) ! 4\n20 poke 710, peek(710) & 251\n", &map("atari8"), &dialekt("turbo_basic_xl"));
        assert_eq!(kurz(&turbo), vec![f("gtia.colpf2", 4, 4, 1, 1), f("gtia.colpf2", 4, 0, 2, 2)]);
        // Atari BASIC rechnet OR nur logisch: nicht erkannt, nie geraten
        let atari = lies_basic("10 poke 712, 36\n20 poke 712, peek(712) or 4\n", &map("atari8"), &dialekt("atari_basic"));
        assert_eq!(kurz(&atari), vec![f("gtia.colbk", 0xFF, 36, 1, 1)]);
        assert_eq!(atari.unklar, vec![(2, "gtia.colbk".to_string())]);
    }

    #[test]
    fn asm_bloecke_im_basic_bleiben_aussen_vor() {
        let g = lies_basic("#asm r\n  poke 53280,1\n#endasm\npoke 53280,2\n", &map("c64"), &dialekt("cbm_v2"));
        assert_eq!(kurz(&g), vec![f("vic2.border", 0xFF, 2, 4, 4)]);
    }
}
