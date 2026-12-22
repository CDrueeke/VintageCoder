// SPDX-License-Identifier: GPL-3.0-or-later
//! Messcode für den Spike M0 des BASIC-Debuggers (`docs/basic-debugger-m0.md`): Decoder für den C64-Interpreter (BASIC V2).
//! Kein Produktcode; für M1 neu und sauber zu bauen (Baustein B0 mit Datendatei je ROM).
#![allow(dead_code)]

/// MBF-Zahl (5 Byte, gepackt: Vorzeichen im höchsten Mantissenbit)
pub fn mbf(b: &[u8]) -> f64 {
    if b[0] == 0 { return 0.0; }
    let m = u32::from_be_bytes([b[1] | 0x80, b[2], b[3], b[4]]) as f64 / 4294967296.0;
    let v = m * 2f64.powi(b[0] as i32 - 128);
    if b[1] & 0x80 != 0 { -v } else { v }
}

/// `f64` → gepackte MBF-Zahl (gerundet); `None` außerhalb des Bereichs
pub fn mbf_pack(v: f64) -> Option<[u8; 5]> {
    if v == 0.0 { return Some([0; 5]); }
    let (neg, mut m, mut e) = (v < 0.0, v.abs(), 0i32);
    while m >= 1.0 { m /= 2.0; e += 1; }
    while m < 0.5 { m *= 2.0; e -= 1; }
    let mut i = (m * 4294967296.0).round() as u64;
    if i >= 1 << 32 { i >>= 1; e += 1; }
    if !(-127..=127).contains(&e) { return None; }
    let mut out = (i as u32).to_be_bytes();
    out[0] = out[0] & 0x7F | if neg { 0x80 } else { 0 };
    Some([(e + 128) as u8, out[0], out[1], out[2], out[3]])
}

pub fn w(b: &[u8], at: usize) -> u16 { u16::from_le_bytes([b[at], b[at + 1]]) }

/// Zeiger der Zeropage `$2B`–`$38`
#[derive(Debug, Clone, Copy)]
pub struct Zeiger { pub txttab: u16, pub vartab: u16, pub arytab: u16, pub strend: u16, pub fretop: u16, pub memsiz: u16 }

impl Zeiger {
    pub fn lesen(z: &[u8]) -> Zeiger { Zeiger { txttab: w(z, 0), vartab: w(z, 2), arytab: w(z, 4), strend: w(z, 6), fretop: w(z, 8), memsiz: w(z, 12) } }
    /// Plausibel, wenn die Bereiche in dieser Reihenfolge liegen
    pub fn plausibel(&self) -> bool { self.txttab >= 0x0400 && self.txttab < self.vartab && self.vartab <= self.arytab && self.arytab <= self.strend && self.strend <= self.fretop && self.fretop <= self.memsiz }
}

/// Programmzeile: Adresse des Link-Zeigers, Nummer, Token ohne abschließende 0
#[derive(Debug, Clone)]
pub struct Zeile { pub addr: u16, pub nr: u16, pub tokens: Vec<u8> }

/// Zeilen der Kette ab `txttab`; `mem` beginnt bei `basis`
pub fn zeilen(mem: &[u8], basis: u16, txttab: u16) -> Vec<Zeile> {
    let at = |a: u16| (a - basis) as usize;
    let (mut a, mut out) = (txttab, vec![]);
    while at(a) + 4 < mem.len() {
        let link = w(mem, at(a));
        if link == 0 || link <= a { break; }
        let start = at(a) + 4;
        let len = mem[start..].iter().position(|b| *b == 0).unwrap_or(0);
        out.push(Zeile { addr: a, nr: w(mem, at(a) + 2), tokens: mem[start..start + len].to_vec() });
        a = link;
    }
    out
}

const REM: u8 = 0x8F;
const DATA: u8 = 0x83;
pub const THEN: u8 = 0xA7;

/// Grenzen der Anweisungen einer Zeile: Positionen der trennenden `:` (außerhalb von Zeichenketten und nach `REM` keine mehr)
pub fn trenner(t: &[u8]) -> Vec<usize> {
    let (mut quote, mut out) = (false, vec![]);
    for (i, &c) in t.iter().enumerate() {
        match c {
            b'"' => quote = !quote,
            REM if !quote => break,
            b':' if !quote => out.push(i),
            _ => {}
        }
    }
    out
}

/// Stelle einer Anweisung: Index nach `:` (ab 0) und ob sie hinter `THEN` steht
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stelle { pub zeile: u16, pub anweisung: usize, pub nach_then: usize, pub offset: usize }

/// Aus `TXTPTR` (am Ort `$A7ED`: Zeiger auf das erste Zeichen der Anweisung) die Stelle in der Zeile
pub fn stelle(z: &Zeile, txtptr: u16) -> Option<Stelle> {
    let start = z.addr + 4;
    if txtptr < start || (txtptr - start) as usize > z.tokens.len() { return None; }
    let off = (txtptr - start) as usize;
    let tr = trenner(&z.tokens);
    let anweisung = tr.iter().filter(|&&i| i < off).count();
    let von = tr.iter().rev().find(|&&i| i < off).map_or(0, |i| i + 1);
    // THEN zählt nur außerhalb von Zeichenketten
    let mut quote = false;
    let mut then = 0;
    for &c in &z.tokens[von..off] { if c == b'"' { quote = !quote; } else if c == THEN && !quote { then += 1; } }
    Some(Stelle { zeile: z.nr, anweisung, nach_then: then, offset: off })
}

/// Wert einer Variablen
#[derive(Debug, Clone, PartialEq)]
pub enum Wert { Zahl(f64), Ganz(i16), Text { len: u8, ptr: u16 }, Funktion }

/// Name aus zwei Byte (Bit 7 trägt den Typ): `A`, `AB%`, `C$`, `FN SQ`
pub fn name(b0: u8, b1: u8) -> (String, u8) {
    let mut n = ((b0 & 0x7F) as char).to_string();
    if b1 & 0x7F != 0 { n.push((b1 & 0x7F) as char); }
    let typ = (b0 >> 7) << 1 | (b1 >> 7);
    match typ { 1 => n.push('$'), 3 => n.push('%'), 2 => n = format!("FN {n}"), _ => {} }
    (n, typ)
}

fn wert(typ: u8, b: &[u8]) -> Wert {
    match typ {
        1 => Wert::Text { len: b[0], ptr: w(b, 1) },
        3 => Wert::Ganz(i16::from_be_bytes([b[0], b[1]])),
        2 => Wert::Funktion,
        _ => Wert::Zahl(mbf(b)),
    }
}

/// Einfache Variablen (`VARTAB`–`ARYTAB`, je 7 Byte): (Name, Wert, Offset des Werts in `b`)
pub fn skalare(b: &[u8]) -> Vec<(String, Wert, usize)> {
    b.chunks_exact(7).enumerate().map(|(i, e)| { let (n, t) = name(e[0], e[1]); (n, wert(t, &e[2..7]), i * 7 + 2) }).collect()
}

/// Feld: Dimensionsgrößen in Quellreihenfolge, Elemente mit dem ersten Index am schnellsten
#[derive(Debug, Clone)]
pub struct Feld { pub name: String, pub dims: Vec<usize>, pub werte: Vec<Wert>, pub offsets: Vec<usize> }

impl Feld {
    pub fn index(&self, i: &[usize]) -> usize { i.iter().zip(&self.dims).rev().fold(0, |a, (x, d)| a * d + x) }
    pub fn wert(&self, i: &[usize]) -> &Wert { &self.werte[self.index(i)] }
}

/// Felder (`ARYTAB`–`STREND`): Kopf Name, Länge des Felds, Zahl der Dimensionen, Größen (hi/lo, letzte Dimension zuerst)
pub fn felder(b: &[u8]) -> Vec<Feld> {
    let (mut p, mut out) = (0, vec![]);
    while p + 5 <= b.len() {
        let (n, typ) = name(b[p], b[p + 1]);
        let ges = w(b, p + 2) as usize;
        let nd = b[p + 4] as usize;
        let mut dims: Vec<usize> = (0..nd).map(|d| u16::from_be_bytes([b[p + 5 + 2 * d], b[p + 6 + 2 * d]]) as usize).collect();
        dims.reverse();
        let groesse = match typ { 1 => 3, 3 => 2, _ => 5 };
        let zahl: usize = dims.iter().product();
        let erstes = p + 5 + 2 * nd;
        let offsets: Vec<usize> = (0..zahl).map(|i| erstes + i * groesse).collect();
        let werte = offsets.iter().map(|&o| wert(typ, &b[o..o + groesse])).collect();
        out.push(Feld { name: n, dims, werte, offsets });
        if ges == 0 { break; }
        p += ges;
    }
    out
}

/// Eintrag des Interpreter-Stacks
#[derive(Debug, Clone, PartialEq)]
pub enum Rahmen {
    /// `GOSUB`: Zeile der Anweisung und Zeiger hinter das Sprungziel
    Gosub { zeile: u16, txtptr: u16 },
    /// `FOR`: Adresse des Variablenwerts, Schritt, Grenze, Zeile und Zeiger am Schleifenanfang
    For { var: u16, schritt: f64, grenze: f64, zeile: u16, txtptr: u16 },
}

const FOR_TOKEN: u8 = 0x81;
const GOSUB_TOKEN: u8 = 0x8D;

/// Stack-Einträge, innerster zuerst. `seite`: `$0100`–`$01FF`; `sp`: Stackpointer beim Halt; `ueberspringen`: Rücksprungadresse der
/// Interpreterschleife über dem ersten Eintrag (an `$A7ED` zwei Byte, an `$A7E4` keins).
/// Gemessen: unter einem `GOSUB`-Eintrag bleibt die Rücksprungadresse seines Aufrufs liegen (7 Byte je `GOSUB`), `FOR` legt seine ab
/// (18 Byte); `TXTPTR` steht im `FOR`-Eintrag mit dem High-Byte zuerst, im `GOSUB`-Eintrag mit dem Low-Byte zuerst.
pub fn rahmen(seite: &[u8], sp: u8, ueberspringen: usize) -> Vec<Rahmen> {
    let (mut p, mut out) = (sp as usize + 1 + ueberspringen, vec![]);
    loop {
        match seite.get(p) {
            Some(&FOR_TOKEN) if p + 18 <= 256 => {
                let e = &seite[p..p + 18];
                // Schritt: Exponent, 4 Mantissenbytes (höchstes Bit gesetzt), danach ein eigenes Vorzeichenbyte; Grenze gepackt
                let mut s = [e[3], e[4], e[5], e[6], e[7]];
                s[1] &= 0x7F;
                let schritt = mbf(&s) * if e[8] & 0x80 != 0 { -1.0 } else { 1.0 };
                out.push(Rahmen::For { var: w(e, 1), schritt, grenze: mbf(&e[9..14]), zeile: w(e, 14), txtptr: u16::from_be_bytes([e[16], e[17]]) });
                p += 18;
            }
            Some(&GOSUB_TOKEN) if p + 7 <= 256 => {
                out.push(Rahmen::Gosub { zeile: w(seite, p + 1), txtptr: w(seite, p + 3) });
                p += 7;
            }
            _ => return out,
        }
    }
}

pub fn crc32(b: &[u8]) -> u32 {
    !b.iter().fold(!0u32, |mut c, &x| { c ^= x as u32; for _ in 0..8 { c = if c & 1 != 0 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 }; } c })
}
