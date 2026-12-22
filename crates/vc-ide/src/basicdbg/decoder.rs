// SPDX-License-Identifier: GPL-3.0-or-later
//! Speicherabbild des C64-Interpreters (BASIC V2) deuten: Programmzeilen und Anweisungen, Einträge des Interpreter-Stacks, Variablen und Felder.
//! Alle Funktionen vertragen beliebige Bytes (nichts läuft über das Ende hinaus). Grundlage: Messungen in `docs/basic-debugger-m0.md`.
use super::daten::Token;

fn w(b: &[u8], at: usize) -> u16 { u16::from_le_bytes([b.get(at).copied().unwrap_or(0), b.get(at + 1).copied().unwrap_or(0)]) }

/// Gleitkommazahl (5 Byte, gepackt: Vorzeichen im höchsten Mantissenbit)
pub fn mbf(b: &[u8]) -> f64 {
    if b.len() < 5 || b[0] == 0 { return 0.0; }
    let m = u32::from_be_bytes([b[1] | 0x80, b[2], b[3], b[4]]) as f64 / 4294967296.0;
    let v = m * 2f64.powi(b[0] as i32 - 128);
    if b[1] & 0x80 != 0 { -v } else { v }
}

/// Zahl so, wie `PRINT` sie zeigt: höchstens neun Stellen, ohne führende Null, sehr große und kleine Werte mit Exponent
pub fn zahl_text(x: f64) -> String {
    if x == 0.0 || !x.is_finite() { return "0".into(); }
    let neun = format!("{:.8e}", x.abs());                       // „d.dddddddde±x“, gerundet auf neun Stellen
    let (m, e) = neun.split_once('e').unwrap_or((&neun, "0"));
    let exp: i32 = e.parse().unwrap_or(0);
    let ziffern = |s: String| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    let t = if exp < -2 || exp >= 9 {
        format!("{}E{}{:02}", ziffern(m.to_string()), if exp < 0 { '-' } else { '+' }, exp.abs())
    } else {
        let s = ziffern(format!("{:.*}", (8 - exp).max(0) as usize, x.abs()));
        s.strip_prefix('0').filter(|r| r.starts_with('.')).map(String::from).unwrap_or(s)
    };
    if x < 0.0 { format!("-{t}") } else { t }
}

/// Programmzeile: Adresse des Link-Zeigers, Nummer, Token ohne abschließende 0
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Zeile { pub addr: u16, pub nr: u16, pub tokens: Vec<u8> }

impl Zeile {
    /// Adresse des ersten Token-Bytes
    pub fn text_ab(&self) -> u16 { self.addr.wrapping_add(4) }
    pub fn enthaelt(&self, ptr: u16) -> bool { ptr >= self.text_ab() && (ptr - self.text_ab()) as usize <= self.tokens.len() }
    /// Adresse, auf die `TXTPTR` beim ersten Halt in dieser Zeile zeigt: erste Anweisung, die nicht leer ist
    pub fn erste_anweisung(&self) -> u16 {
        let i = self.tokens.iter().position(|b| *b != b':' && *b != b' ').unwrap_or(0);
        self.text_ab().wrapping_add(i as u16)
    }
}

/// Programmzeilen einer PRG-Datei (mit Ladeadresse) bis zum Link `0000`; dahinter angehängter Maschinencode zählt nicht
pub fn zeilen(prg: &[u8]) -> Vec<Zeile> {
    let Some(lade) = prg.get(0..2).map(|b| u16::from_le_bytes([b[0], b[1]])) else { return vec![] };
    let (mut p, mut out) = (2usize, vec![]);
    while p + 4 <= prg.len() && w(prg, p) != 0 {
        let Some(len) = prg[p + 4..].iter().position(|b| *b == 0) else { break };
        out.push(Zeile { addr: lade.wrapping_add((p - 2) as u16), nr: w(prg, p + 2), tokens: prg[p + 4..p + 4 + len].to_vec() });
        p += 4 + len + 1;
    }
    out
}

/// Länge des BASIC-Textes einer PRG samt den zwei Byte Ende (ohne Ladeadresse); was dahinter liegt, ist Maschinencode
pub fn text_laenge(prg: &[u8]) -> usize {
    zeilen(prg).last().map_or(2, |z| (z.addr - w(prg, 0)) as usize + 4 + z.tokens.len() + 1 + 2)
}

/// Grenzen der Anweisungen einer Zeile: Positionen der trennenden `:` (außerhalb von Zeichenketten; nach `REM` keine mehr)
pub fn trenner(t: &[u8], tk: &Token) -> Vec<usize> {
    let (mut quote, mut out) = (false, vec![]);
    for (i, &c) in t.iter().enumerate() {
        match c {
            b'"' => quote = !quote,
            c if c == tk.rem && !quote => break,
            b':' if !quote => out.push(i),
            _ => {}
        }
    }
    out
}

/// Stelle einer Anweisung in ihrer Zeile: Nummer hinter `:` (ab 0), wie viele `THEN` davor liegen, Versatz in den Token
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stelle { pub anweisung: usize, pub nach_then: usize, pub offset: usize }

/// Stelle zu `TXTPTR`; `None`, wenn der Zeiger nicht in der Zeile liegt
pub fn stelle(z: &Zeile, txtptr: u16, tk: &Token) -> Option<Stelle> {
    if !z.enthaelt(txtptr) { return None; }
    let off = (txtptr - z.text_ab()) as usize;
    let tr = trenner(&z.tokens, tk);
    let anweisung = tr.iter().filter(|&&i| i < off).count();
    let von = tr.iter().rev().find(|&&i| i < off).map_or(0, |i| i + 1);
    let (mut quote, mut then) = (false, 0);
    for &c in &z.tokens[von..off] { if c == b'"' { quote = !quote; } else if c == tk.then && !quote { then += 1; } }
    Some(Stelle { anweisung, nach_then: then, offset: off })
}

/// Die Anweisung ab `txtptr` bis zum nächsten `:` ruft ein Unterprogramm: `GOSUB` oder `ON … GOSUB`
pub fn ruft_unterprogramm(z: &Zeile, txtptr: u16, tk: &Token) -> bool {
    if !z.enthaelt(txtptr) { return false; }
    let von = (txtptr - z.text_ab()) as usize;
    let Some(rest) = z.tokens.get(von..) else { return false };
    match rest.first() {
        Some(&c) if c == tk.gosub => true,
        Some(&c) if c == tk.on => {
            let ende = trenner(rest, tk).first().copied().unwrap_or(rest.len());
            rest[..ende].contains(&tk.gosub)
        }
        _ => false,
    }
}

/// Eintrag des Interpreter-Stacks
#[derive(Debug, Clone, PartialEq)]
pub enum Rahmen {
    /// `GOSUB`: Zeile der Anweisung, Zeiger hinter das Sprungziel; `boden` = Offset des letzten Bytes des Eintrags in der Stack-Seite
    Gosub { zeile: u16, txtptr: u16, boden: usize },
    /// `FOR`: Adresse des Variablenwerts, Schritt, Grenze, Zeile und Zeiger am Schleifenanfang
    For { var: u16, schritt: f64, grenze: f64, zeile: u16, txtptr: u16 },
}

/// Ein Eintrag ab `p`, mit seiner Länge. Gemessen: ein `GOSUB`-Eintrag ist 5 Byte, darunter bleibt die Rücksprungadresse seines Aufrufs liegen
/// (7 Byte bis zum nächsten); ein `FOR`-Eintrag ist 18 Byte; `TXTPTR` steht im `FOR`-Eintrag mit dem High-Byte zuerst, im `GOSUB`-Eintrag mit dem Low-Byte zuerst.
fn eintrag(seite: &[u8], p: usize, tk: &Token) -> Option<(Rahmen, usize)> {
    match seite.get(p) {
        Some(&t) if t == tk.for_ && p + 18 <= seite.len() => {
            let e = &seite[p..p + 18];
            // Schritt: Exponent, 4 Mantissenbytes (höchstes Bit gesetzt), danach ein eigenes Vorzeichenbyte; Grenze gepackt
            let s = [e[3], e[4] & 0x7F, e[5], e[6], e[7]];
            let schritt = mbf(&s) * if e[8] & 0x80 != 0 { -1.0 } else { 1.0 };
            Some((Rahmen::For { var: w(e, 1), schritt, grenze: mbf(&e[9..14]), zeile: w(e, 14), txtptr: u16::from_be_bytes([e[16], e[17]]) }, 18))
        }
        Some(&t) if t == tk.gosub && p + 7 <= seite.len() => Some((Rahmen::Gosub { zeile: w(seite, p + 1), txtptr: w(seite, p + 3), boden: p + 4 }, 7)),
        _ => None,
    }
}

fn gueltig(r: &Rahmen, zeilen: &[Zeile]) -> bool {
    let (nr, ptr) = match r { Rahmen::Gosub { zeile, txtptr, .. } | Rahmen::For { zeile, txtptr, .. } => (*zeile, *txtptr) };
    zeilen.iter().any(|z| z.nr == nr && z.enthaelt(ptr))
}

/// Stack-Einträge, innerster zuerst. `seite`: `$0100`–`$01FF`, `sp`: Stackpointer beim Halt. Über dem innersten Eintrag liegen je nach Ort des Halts
/// unbekannt viele Bytes (an der Anweisungsschleife zwei); gesucht wird deshalb der erste Eintrag, dessen Zeile und Textzeiger zum Programm passen.
pub fn rahmen(seite: &[u8], sp: u8, zeilen: &[Zeile], tk: &Token) -> Vec<Rahmen> {
    let start = sp as usize + 1;
    let Some(mut p) = (start..seite.len()).find(|&p| eintrag(seite, p, tk).is_some_and(|(r, _)| gueltig(&r, zeilen))) else { return vec![] };
    let mut out = vec![];
    while let Some((r, n)) = eintrag(seite, p, tk) {
        if !gueltig(&r, zeilen) { break; }
        out.push(r);
        p += n;
    }
    out
}

/// Wert einer Variablen
#[derive(Debug, Clone, PartialEq)]
pub enum Wert { Zahl(f64), Ganz(i16), Text { len: u8, ptr: u16 }, Funktion }

/// Name aus zwei Byte (Bit 7 trägt den Typ): `A`, `AB%`, `C$`; bei `DEF FN` steht `FN ` davor
pub fn name(b0: u8, b1: u8) -> (String, u8) {
    let zeichen = |b: u8| if (0x20..0x60).contains(&b) { b as char } else { '?' };
    let mut n = zeichen(b0 & 0x7F).to_string();
    if b1 & 0x7F != 0 { n.push(zeichen(b1 & 0x7F)); }
    let typ = (b0 >> 7) << 1 | (b1 >> 7);
    match typ { 1 => n.push('$'), 3 => n.push('%'), 2 => n = format!("FN {n}"), _ => {} }
    (n, typ)
}

fn wert(typ: u8, b: &[u8]) -> Wert {
    match typ {
        1 => Wert::Text { len: b.first().copied().unwrap_or(0), ptr: w(b, 1) },
        3 => Wert::Ganz(i16::from_be_bytes([b.first().copied().unwrap_or(0), b.get(1).copied().unwrap_or(0)])),
        2 => Wert::Funktion,
        _ => Wert::Zahl(mbf(b)),
    }
}

/// Einfache Variablen (`VARTAB`–`ARYTAB`, je 7 Byte): Name und Wert
pub fn skalare(b: &[u8]) -> Vec<(String, Wert)> {
    b.chunks_exact(7).map(|e| { let (n, t) = name(e[0], e[1]); (n, wert(t, &e[2..7])) }).collect()
}

/// Feld: Dimensionsgrößen in Quellreihenfolge, Elemente mit dem ersten Index am schnellsten
#[derive(Debug, Clone, PartialEq)]
pub struct Feld { pub name: String, pub dims: Vec<usize>, pub werte: Vec<Wert> }

impl Feld {
    /// Indizes des Elements Nummer `n` in der Speicherfolge
    pub fn indizes(&self, mut n: usize) -> Vec<usize> { self.dims.iter().map(|d| { let i = n % (*d).max(1); n /= (*d).max(1); i }).collect() }
}

/// Felder (`ARYTAB`–`STREND`): Kopf aus Name, Länge des Felds, Zahl der Dimensionen und Größen (High-Byte zuerst, letzte Dimension zuerst)
pub fn felder(b: &[u8]) -> Vec<Feld> {
    let (mut p, mut out) = (0, vec![]);
    while p + 5 <= b.len() {
        let (n, typ) = name(b[p], b[p + 1]);
        let ges = w(b, p + 2) as usize;
        let nd = b[p + 4] as usize;
        let kopf = 5 + 2 * nd;
        if nd == 0 || p + kopf > b.len() || ges < kopf { break; }
        let mut dims: Vec<usize> = (0..nd).map(|d| u16::from_be_bytes([b[p + 5 + 2 * d], b[p + 6 + 2 * d]]) as usize).collect();
        dims.reverse();
        let groesse = match typ { 1 => 3, 3 => 2, _ => 5 };
        let zahl = dims.iter().try_fold(1usize, |a, d| a.checked_mul(*d)).unwrap_or(0).min((b.len() - p - kopf) / groesse);
        let werte = (0..zahl).map(|i| wert(typ, &b[p + kopf + i * groesse..p + kopf + (i + 1) * groesse])).collect();
        out.push(Feld { name: n, dims, werte });
        p += ges;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::basicdbg::daten::tests::c64;
    use serde_json::Value;

    fn hex(s: &str) -> Vec<u8> { (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect() }
    fn testdaten(name: &str) -> Value { serde_json::from_str(&std::fs::read_to_string(format!("{}/../vc-emu/tests/data/basicdbg/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap() }

    #[test]
    fn stack_aus_der_messung() {
        let (tk, v) = (c64().token, testdaten("c64_stack.json"));
        let mut prg = vec![1u8, 8]; prg.extend(hex(v["programm"].as_str().unwrap()));
        // `programm` ist der Speicher ab $0801 (ohne Ladeadresse)
        let z = zeilen(&prg);
        assert!(z.len() > 5, "{z:?}");
        for halt in v["halte"].as_array().unwrap() {
            let seite_ab = hex(halt["stack"].as_str().unwrap());
            let sp = halt["sp"].as_u64().unwrap() as u8;
            let mut seite = vec![0u8; 256];
            let von = sp as usize + 1; seite[von..von + seite_ab.len().min(256 - von)].copy_from_slice(&seite_ab[..seite_ab.len().min(256 - von)]);
            let text: Vec<String> = rahmen(&seite, sp, &z, &tk).iter().map(|r| match r {
                Rahmen::Gosub { zeile, txtptr, .. } => format!("GOSUB aus Zeile {zeile} Anweisung {}", stelle(z.iter().find(|l| l.nr == *zeile).unwrap(), *txtptr, &tk).unwrap().anweisung),
                Rahmen::For { zeile, txtptr, grenze, schritt, .. } => format!("FOR bis {} Schritt {}, Zeile {zeile} Anweisung {}", zahl_text(*grenze), zahl_text(*schritt), stelle(z.iter().find(|l| l.nr == *zeile).unwrap(), *txtptr, &tk).unwrap().anweisung),
            }).collect();
            let soll: Vec<String> = halt["eintraege"].as_array().unwrap().iter().map(|e| { let s = e.as_str().unwrap(); match s.strip_prefix("FOR ") { Some(r) => format!("FOR {}", &r[r.find("bis").unwrap()..]), None => s.to_string() } }).collect();
            assert_eq!(text, soll, "{}", halt["ort"]);
        }
    }

    #[test]
    fn muellbytes_brechen_nichts() {
        let tk = c64().token;
        for n in [0usize, 1, 5, 7, 300] {
            let b: Vec<u8> = (0..n).map(|i| (i * 37 + 11) as u8).collect();
            felder(&b); skalare(&b); zeilen(&b); text_laenge(&b);
            rahmen(&b, 0, &zeilen(&b), &tk);
        }
        felder(&[0x41, 0x00, 0xFF, 0xFF, 0x03, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
    }

    #[test]
    fn zahlen_wie_print() {
        for (x, t) in [(0.0, "0"), (5.0, "5"), (-7.0, "-7"), (0.5, ".5"), (-0.25, "-.25"), (1e10, "1E+10"), (2.5e-20, "2.5E-20"), (-1e-30, "-1E-30"), (999999999.0, "999999999"), (0.01, ".01"), (0.001, "1E-03"), (3.14159265, "3.14159265")] {
            assert_eq!(zahl_text(x), t, "{x}");
        }
    }

    #[test]
    fn anweisung_hinter_then_und_leere_anweisung() {
        let tk = c64().token;
        // 10 IF A THEN B=1:C=":"
        let t: Vec<u8> = vec![0x8B, b'A', tk.then, b'B', 0xB2, b'1', b':', b'C', 0xB2, b'"', b':', b'"'];
        let z = Zeile { addr: 0x0801, nr: 10, tokens: t };
        assert_eq!(trenner(&z.tokens, &tk), vec![6]);
        assert_eq!(stelle(&z, z.text_ab() + 3, &tk).unwrap(), Stelle { anweisung: 0, nach_then: 1, offset: 3 });
        assert_eq!(stelle(&z, z.text_ab() + 7, &tk).unwrap().anweisung, 1);
        assert_eq!(stelle(&z, 0x0100, &tk), None);
        let leer = Zeile { addr: 0x0801, nr: 20, tokens: vec![b':', b':', 0x99] };
        assert_eq!(leer.erste_anweisung(), leer.text_ab() + 2);
    }

    #[test]
    fn unterprogrammaufrufe() {
        let tk = c64().token;
        let z = |t: Vec<u8>| Zeile { addr: 0x0801, nr: 1, tokens: t };
        let a = z(vec![tk.gosub, b'9']); assert!(ruft_unterprogramm(&a, a.text_ab(), &tk));
        let b = z(vec![tk.on, b'X', tk.gosub, b'9']); assert!(ruft_unterprogramm(&b, b.text_ab(), &tk));
        let c = z(vec![tk.on, b'X', 0x89, b'9', b':', tk.gosub, b'9']); assert!(!ruft_unterprogramm(&c, c.text_ab(), &tk));
        let d = z(vec![0x99, b'A']); assert!(!ruft_unterprogramm(&d, d.text_ab(), &tk));
    }
}
