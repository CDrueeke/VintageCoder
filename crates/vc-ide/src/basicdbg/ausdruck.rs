// SPDX-License-Identifier: GPL-3.0-or-later
//! Bedingungen an BASIC-Haltepunkten: ein kleiner Auswerter für Ausdrücke in der Schreibweise von BASIC V2 (`a>5 and n$="hi"`).
//!
//! * Rang wie im Interpreter, von schwach nach stark: `or`, `and`, `not`, Vergleiche, `+ -`, `* /`, Vorzeichen, `^`. Wahr ist -1, falsch 0;
//!   `and`, `or`, `not` rechnen bitweise mit ganzen Zahlen von -32768 bis 32767.
//! * Funktionen: `len left$ right$ mid$ asc abs int sgn peek`. Zahlen dezimal (auch `1.5e3`), Strings in `"…"`. Groß- und Kleinschreibung in Strings
//!   zählt nur, wenn das Programm selbst Großbuchstaben in Strings hat: sonst trifft `"HI"` (so zeigt die Liste der Variablen den Wert) wie `"hi"`.
//! * Variablen unter ihrem Namen im Quelltext (auch die langen Namen von `#longnames`) oder dem Kurznamen; wie am Gerät zählen nur die ersten zwei Zeichen.
//!   Geprüft wird schon beim Setzen: Die Variable muss im Programm vorkommen, die Typen müssen passen.
//! * Gerechnet wird in der Genauigkeit der fünf Byte von BASIC (32 Bit Mantisse); in der letzten Stelle kann das Ergebnis vom ROM abweichen.
use super::daten::Daten;
use super::decoder::Zeile;
use std::collections::HashSet;

/// Höchste Schachtelung eines Ausdrucks
const TIEFE: usize = 32;

#[derive(Debug, Clone, PartialEq)]
pub enum Atom { Zahl(f64), Text(Vec<u8>) }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Typ { Zahl, Text }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op { Oder, Und, Gleich, Ungleich, Kleiner, Groesser, KleinerGleich, GroesserGleich, Plus, Minus, Mal, Durch, Hoch }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Funk { Len, Left, Right, Mid, Asc, Abs, Int, Sgn, Peek }

#[derive(Debug, Clone, PartialEq)]
enum Knoten {
    Zahl(f64),
    Text(Vec<u8>),
    /// einfache Variable (Name im Programm mit `$`/`%`)
    Var(String),
    /// Element eines Felds
    Feld(String, Vec<Knoten>),
    Nicht(Box<Knoten>),
    Minus(Box<Knoten>),
    Zwei(Op, Box<Knoten>, Box<Knoten>),
    Funktion(Funk, Vec<Knoten>),
}

/// Geprüfter Ausdruck, bereit zur Auswertung
#[derive(Debug, Clone, PartialEq)]
pub struct Ausdruck { knoten: Knoten, pub quelle: String }

/// Woher die Werte beim Halt kommen. `None`: Die Variable (das Feld) gibt es noch nicht.
pub trait Speicher {
    fn skalar(&mut self, name: &str) -> Result<Option<Atom>, String>;
    /// Dimensionsgrößen und Elemente (erster Index läuft am schnellsten)
    fn feld(&mut self, name: &str) -> Result<Option<Vec<usize>>, String>;
    fn element(&mut self, name: &str, nummer: usize) -> Result<Atom, String>;
    fn peek(&mut self, adresse: u16) -> Result<u8, String>;
}

/// Die Variablen des Programms: welche es gibt und unter welchen langen Namen
#[derive(Debug, Clone, Default)]
pub struct Namen {
    /// (Name im Quelltext klein mit `$`/`%`, Name im Programm groß, ist Feld)
    lang: Vec<(String, String, bool)>,
    /// im Programm vorkommende Namen: (groß, ganz, mit `$`/`%`, ist Feld)
    im_programm: HashSet<(String, bool)>,
    /// das Programm hat in Strings oder `DATA` umgeschaltete Buchstaben (im Quelltext groß geschrieben)
    umgeschaltet: bool,
}

/// Die ersten zwei Zeichen samt Typzeichen: so unterscheidet BASIC V2 die Variablen
fn kurz(name: &str) -> String {
    let suffix = name.chars().last().filter(|c| matches!(c, '$' | '%'));
    let stamm: String = name.trim_end_matches(['$', '%']).chars().take(2).collect();
    match suffix { Some(s) => format!("{stamm}{s}"), None => stamm }
}

impl Namen {
    /// Aus dem gebauten Programm (PRG) und den langen Namen der Zeilenkarte
    pub fn aus_programm(daten: &Daten, prg: &[u8], lang: &[(String, String, bool)]) -> Namen { Namen::neu(&super::decoder::zeilen(prg), lang, daten.token.rem, daten.token.data) }

    /// Aus den Programmzeilen (Token) und den langen Namen der Zeilenkarte; `rem`/`data` sind die Token, hinter denen kein Variablenname steht
    pub fn neu(zeilen: &[Zeile], lang: &[(String, String, bool)], rem: u8, data: u8) -> Namen {
        let (mut im_programm, mut umgeschaltet) = (HashSet::new(), false);
        for z in zeilen {
            let t = &z.tokens;
            let (mut i, mut quote, mut in_data) = (0, false, false);
            while i < t.len() {
                let c = t[i];
                if (quote || in_data) && (0xC1..=0xDA).contains(&c) { umgeschaltet = true; }
                if c == b'"' { quote = !quote; }
                else if !quote && c == rem { break; }
                else if !quote && c == data { in_data = true; }
                else if !quote && c == b':' { in_data = false; }
                else if !quote && !in_data && c.is_ascii_digit() {
                    // Zahl samt Exponent: das `E` ist kein Name
                    while i < t.len() && (t[i].is_ascii_digit() || t[i] == b'.') { i += 1; }
                    if i < t.len() && t[i] == b'E' { i += 1; }
                    continue;
                } else if !quote && !in_data && c.is_ascii_alphabetic() {
                    let mut name = String::new();
                    while i < t.len() && (t[i].is_ascii_alphanumeric() || t[i] == b' ') { if t[i] != b' ' { name.push(t[i].to_ascii_uppercase() as char); } i += 1; }
                    if i < t.len() && matches!(t[i], b'$' | b'%') { name.push(t[i] as char); i += 1; }
                    let mut j = i;
                    while j < t.len() && t[j] == b' ' { j += 1; }
                    im_programm.insert((name, t.get(j) == Some(&b'(')));
                    continue;
                }
                i += 1;
            }
        }
        Namen { lang: lang.to_vec(), im_programm, umgeschaltet }
    }

    /// Name im Programm zu einem Namen der Bedingung
    fn aufloesen(&self, name: &str, feld: bool) -> Result<String, String> {
        if let Some((_, k, _)) = self.lang.iter().find(|(l, _, f)| *f == feld && l.eq_ignore_ascii_case(name)) { return Ok(k.to_ascii_uppercase()); }
        let gross = name.to_ascii_uppercase();
        let lang = gross.trim_end_matches(['$', '%']).len() > 2;
        // ein langer Name muss genau so dastehen (sonst träfe ein Tippfehler still eine andere Variable), ein kurzer meint die zwei Zeichen
        let da = if lang { self.im_programm.contains(&(gross.clone(), feld)) } else { self.im_programm.iter().any(|(n, f)| *f == feld && kurz(n) == gross) };
        if da { return Ok(kurz(&gross)); }
        Err(vc_i18n::t!("basicdbg-bed-unbekannt", name = if feld { format!("{name}(…)") } else { name.to_string() }))
    }
}

#[derive(Debug, Clone, PartialEq)]
enum T { Zahl(f64), Text(String), Name(String), Zeichen(&'static str) }

fn zerlegen(s: &str) -> Result<Vec<T>, String> {
    let c: Vec<char> = s.chars().collect();
    let (mut i, mut out) = (0, vec![]);
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() { i += 1; continue; }
        if ch == '"' {
            let ende = c[i + 1..].iter().position(|x| *x == '"').ok_or_else(|| vc_i18n::t!("basicdbg-bed-anfuehrungszeichen"))?;
            out.push(T::Text(c[i + 1..i + 1 + ende].iter().collect()));
            i += ende + 2;
        } else if ch.is_ascii_digit() || ch == '.' {
            let von = i;
            while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.') { i += 1; }
            // Exponent nur, wenn Ziffern folgen
            if i < c.len() && matches!(c[i], 'e' | 'E') {
                let mut j = i + 1;
                if j < c.len() && matches!(c[j], '+' | '-') { j += 1; }
                if j < c.len() && c[j].is_ascii_digit() { i = j; while i < c.len() && c[i].is_ascii_digit() { i += 1; } }
            }
            let text: String = c[von..i].iter().collect();
            out.push(T::Zahl(text.parse().map_err(|_| vc_i18n::t!("basicdbg-bed-unverstanden", t = &text))?));
        } else if ch.is_ascii_alphabetic() {
            let von = i;
            while i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == '_') { i += 1; }
            if i < c.len() && matches!(c[i], '$' | '%') { i += 1; }
            out.push(T::Name(c[von..i].iter().collect::<String>().to_ascii_lowercase()));
        } else {
            let zwei: String = c[i..(i + 2).min(c.len())].iter().collect();
            if let Some(z) = ["<>", "><", "<=", "=<", ">=", "=>"].iter().find(|z| **z == zwei) { out.push(T::Zeichen(*z)); i += 2; continue; }
            let eins = ["(", ")", ",", "+", "-", "*", "/", "^", "=", "<", ">"].iter().find(|z| z.starts_with(ch)).ok_or_else(|| vc_i18n::t!("basicdbg-bed-unverstanden", t = ch))?;
            out.push(T::Zeichen(*eins)); i += 1;
        }
    }
    Ok(out)
}

struct Leser<'a> { t: Vec<T>, i: usize, namen: &'a Namen, tiefe: usize }

fn typfehler() -> String { vc_i18n::t!("basicdbg-bed-typ").into() }
fn braucht(k: (Knoten, Typ), typ: Typ) -> Result<Knoten, String> { if k.1 == typ { Ok(k.0) } else { Err(typfehler()) } }

impl Leser<'_> {
    fn zeichen(&mut self, z: &str) -> bool { if matches!(self.t.get(self.i), Some(T::Zeichen(x)) if *x == z) { self.i += 1; true } else { false } }
    fn wort(&mut self, w: &str) -> bool { if matches!(self.t.get(self.i), Some(T::Name(x)) if x == w) { self.i += 1; true } else { false } }
    fn erwarte(&mut self, z: &'static str) -> Result<(), String> { if self.zeichen(z) { Ok(()) } else { Err(vc_i18n::t!("basicdbg-bed-fehlt", ch = z)) } }
    fn tiefer(&mut self) -> Result<(), String> { self.tiefe += 1; if self.tiefe > TIEFE { Err(vc_i18n::t!("basicdbg-bed-zu-tief").into()) } else { Ok(()) } }

    fn oder(&mut self) -> Result<(Knoten, Typ), String> {
        self.tiefer()?;
        let mut l = self.und()?;
        while self.wort("or") { let r = self.und()?; l = (Knoten::Zwei(Op::Oder, Box::new(braucht(l, Typ::Zahl)?), Box::new(braucht(r, Typ::Zahl)?)), Typ::Zahl); }
        self.tiefe -= 1;
        Ok(l)
    }
    fn und(&mut self) -> Result<(Knoten, Typ), String> {
        let mut l = self.nicht()?;
        while self.wort("and") { let r = self.nicht()?; l = (Knoten::Zwei(Op::Und, Box::new(braucht(l, Typ::Zahl)?), Box::new(braucht(r, Typ::Zahl)?)), Typ::Zahl); }
        Ok(l)
    }
    fn nicht(&mut self) -> Result<(Knoten, Typ), String> {
        if self.wort("not") { self.tiefer()?; let e = self.nicht()?; self.tiefe -= 1; return Ok((Knoten::Nicht(Box::new(braucht(e, Typ::Zahl)?)), Typ::Zahl)); }
        self.vergleich()
    }
    fn vergleich(&mut self) -> Result<(Knoten, Typ), String> {
        let mut l = self.summe()?;
        loop {
            let op = match self.t.get(self.i) {
                Some(T::Zeichen("=")) => Op::Gleich, Some(T::Zeichen("<>" | "><")) => Op::Ungleich, Some(T::Zeichen("<")) => Op::Kleiner, Some(T::Zeichen(">")) => Op::Groesser,
                Some(T::Zeichen("<=" | "=<")) => Op::KleinerGleich, Some(T::Zeichen(">=" | "=>")) => Op::GroesserGleich,
                _ => return Ok(l),
            };
            self.i += 1;
            let r = self.summe()?;
            if l.1 != r.1 { return Err(typfehler()); }
            l = (Knoten::Zwei(op, Box::new(l.0), Box::new(r.0)), Typ::Zahl);
        }
    }
    fn summe(&mut self) -> Result<(Knoten, Typ), String> {
        let mut l = self.produkt()?;
        loop {
            let op = if self.zeichen("+") { Op::Plus } else if self.zeichen("-") { Op::Minus } else { return Ok(l) };
            let r = self.produkt()?;
            let typ = l.1;
            if r.1 != typ || (typ == Typ::Text && op != Op::Plus) { return Err(typfehler()); }
            l = (Knoten::Zwei(op, Box::new(l.0), Box::new(r.0)), typ);
        }
    }
    fn produkt(&mut self) -> Result<(Knoten, Typ), String> {
        let mut l = self.vorzeichen()?;
        loop {
            let op = if self.zeichen("*") { Op::Mal } else if self.zeichen("/") { Op::Durch } else { return Ok(l) };
            let r = self.vorzeichen()?;
            l = (Knoten::Zwei(op, Box::new(braucht(l, Typ::Zahl)?), Box::new(braucht(r, Typ::Zahl)?)), Typ::Zahl);
        }
    }
    fn vorzeichen(&mut self) -> Result<(Knoten, Typ), String> {
        let minus = self.zeichen("-");
        if minus || self.zeichen("+") {
            self.tiefer()?;
            let e = braucht(self.vorzeichen()?, Typ::Zahl)?;
            self.tiefe -= 1;
            return Ok((if minus { Knoten::Minus(Box::new(e)) } else { e }, Typ::Zahl));
        }
        self.potenz()
    }
    fn potenz(&mut self) -> Result<(Knoten, Typ), String> {
        let mut l = self.wert()?;
        while self.zeichen("^") {
            let minus = self.zeichen("-");
            let mut r = braucht(self.wert()?, Typ::Zahl)?;
            if minus { r = Knoten::Minus(Box::new(r)); }
            l = (Knoten::Zwei(Op::Hoch, Box::new(braucht(l, Typ::Zahl)?), Box::new(r)), Typ::Zahl);
        }
        Ok(l)
    }
    fn wert(&mut self) -> Result<(Knoten, Typ), String> {
        let t = self.t.get(self.i).cloned().ok_or_else(|| vc_i18n::t!("basicdbg-bed-ende"))?;
        self.i += 1;
        match t {
            T::Zahl(x) => Ok((Knoten::Zahl(mbf_runden(x)), Typ::Zahl)),
            T::Text(s) => {
                let um = self.namen.umgeschaltet;
                let bytes: Option<Vec<u8>> = s.chars().map(|c| vc_basic::petscii::from_ascii(if um { c } else { c.to_ascii_lowercase() })).collect();
                let bytes = bytes.filter(|b| b.len() <= 255).ok_or_else(|| vc_i18n::t!("basicdbg-bed-zeichen", text = &s))?;
                Ok((Knoten::Text(bytes), Typ::Text))
            }
            T::Zeichen("(") => { let e = self.oder()?; self.erwarte(")")?; Ok(e) }
            T::Zeichen(z) => Err(vc_i18n::t!("basicdbg-bed-unverstanden", t = z)),
            T::Name(n) => self.name(n),
        }
    }
    fn name(&mut self, n: String) -> Result<(Knoten, Typ), String> {
        if matches!(n.as_str(), "and" | "or" | "not") { return Err(vc_i18n::t!("basicdbg-bed-unverstanden", t = &n)); }
        if matches!(n.as_str(), "ti" | "ti$" | "st" | "fn" | "chr$" | "str$" | "val" | "rnd" | "sin" | "cos" | "tan" | "atn" | "exp" | "log" | "sqr" | "fre" | "pos" | "usr" | "spc" | "tab") {
            return Err(vc_i18n::t!("basicdbg-bed-nicht-unterstuetzt", name = &n));
        }
        let funk = match n.as_str() {
            "len" => Some((Funk::Len, &[Typ::Text][..], Typ::Zahl)), "left$" => Some((Funk::Left, &[Typ::Text, Typ::Zahl][..], Typ::Text)),
            "right$" => Some((Funk::Right, &[Typ::Text, Typ::Zahl][..], Typ::Text)), "mid$" => Some((Funk::Mid, &[Typ::Text, Typ::Zahl, Typ::Zahl][..], Typ::Text)),
            "asc" => Some((Funk::Asc, &[Typ::Text][..], Typ::Zahl)), "abs" => Some((Funk::Abs, &[Typ::Zahl][..], Typ::Zahl)),
            "int" => Some((Funk::Int, &[Typ::Zahl][..], Typ::Zahl)), "sgn" => Some((Funk::Sgn, &[Typ::Zahl][..], Typ::Zahl)),
            "peek" => Some((Funk::Peek, &[Typ::Zahl][..], Typ::Zahl)), _ => None,
        };
        if let Some((f, typen, ergebnis)) = funk {
            self.erwarte("(")?;
            let mut args = vec![];
            for (i, typ) in typen.iter().enumerate() {
                // das dritte Argument von `MID$` darf fehlen
                if i > 0 && !self.zeichen(",") { if f == Funk::Mid && i == 2 { break; } return Err(vc_i18n::t!("basicdbg-bed-fehlt", ch = ",")); }
                args.push(braucht(self.oder()?, *typ)?);
            }
            self.erwarte(")")?;
            return Ok((Knoten::Funktion(f, args), ergebnis));
        }
        let typ = if n.ends_with('$') { Typ::Text } else { Typ::Zahl };
        if self.zeichen("(") {
            let name = self.namen.aufloesen(&n, true)?;
            let mut idx = vec![];
            loop { idx.push(braucht(self.oder()?, Typ::Zahl)?); if !self.zeichen(",") { break; } }
            self.erwarte(")")?;
            return Ok((Knoten::Feld(name, idx), typ));
        }
        Ok((Knoten::Var(self.namen.aufloesen(&n, false)?), typ))
    }
}

impl Ausdruck {
    /// Text lesen und prüfen: Schreibweise, Namen und Typen
    pub fn lesen(text: &str, namen: &Namen) -> Result<Ausdruck, String> {
        let mut l = Leser { t: zerlegen(text)?, i: 0, namen, tiefe: 0 };
        if l.t.is_empty() { return Err(vc_i18n::t!("basicdbg-bed-ende").into()); }
        let (knoten, typ) = l.oder()?;
        if let Some(rest) = l.t.get(l.i) {
            let t = match rest { T::Zahl(x) => x.to_string(), T::Text(s) => format!("\"{s}\""), T::Name(n) => n.clone(), T::Zeichen(z) => (*z).into() };
            return Err(vc_i18n::t!("basicdbg-bed-unverstanden", t = &t));
        }
        if typ != Typ::Zahl { return Err(typfehler()); }
        Ok(Ausdruck { knoten, quelle: text.trim().to_string() })
    }

    /// Trifft die Bedingung zu? (wie `IF`: alles außer 0)
    pub fn gilt(&self, sp: &mut dyn Speicher) -> Result<bool, String> { Ok(zahl(rechnen(&self.knoten, sp)?)? != 0.0) }
}

/// Auf die 32 Bit Mantisse von BASIC runden
pub fn mbf_runden(x: f64) -> f64 {
    if x == 0.0 || !x.is_finite() { return x; }
    let mut e = x.abs().log2().floor() as i32 + 1;
    let mut m = x / 2f64.powi(e);
    if m.abs() >= 1.0 { m /= 2.0; e += 1; }
    if m.abs() < 0.5 { m *= 2.0; e -= 1; }
    (m * 4294967296.0).round() / 4294967296.0 * 2f64.powi(e)
}

fn zahl(a: Atom) -> Result<f64, String> { match a { Atom::Zahl(x) => Ok(x), Atom::Text(_) => Err(typfehler()) } }
fn text(a: Atom) -> Result<Vec<u8>, String> { match a { Atom::Text(x) => Ok(x), Atom::Zahl(_) => Err(typfehler()) } }
fn bereich() -> String { vc_i18n::t!("basicdbg-bed-bereich").into() }
/// Ganze Zahl im Bereich, wie BASIC sie für `and`, Indizes und Argumente bildet
fn ganz(x: f64, von: i64, bis: i64) -> Result<i64, String> { let g = x.floor(); if g >= von as f64 && g <= bis as f64 { Ok(g as i64) } else { Err(bereich()) } }
fn ergebnis(x: f64) -> Result<Atom, String> {
    if !x.is_finite() || x.abs() >= 1.7014118346e38 { return Err(vc_i18n::t!("basicdbg-bed-ueberlauf").into()); }
    Ok(Atom::Zahl(mbf_runden(x)))
}
fn wahr(b: bool) -> Atom { Atom::Zahl(if b { -1.0 } else { 0.0 }) }

fn rechnen(k: &Knoten, sp: &mut dyn Speicher) -> Result<Atom, String> {
    Ok(match k {
        Knoten::Zahl(x) => Atom::Zahl(*x),
        Knoten::Text(t) => Atom::Text(t.clone()),
        Knoten::Var(n) => sp.skalar(n)?.unwrap_or_else(|| if n.ends_with('$') { Atom::Text(vec![]) } else { Atom::Zahl(0.0) }),
        Knoten::Feld(n, idx) => {
            let mut i = vec![];
            for e in idx { i.push(ganz(zahl(rechnen(e, sp)?)?, 0, 32767)? as usize); }
            let index = || vc_i18n::t!("basicdbg-bed-index", name = format!("{n}(…)"));
            match sp.feld(n)? {
                Some(dims) => {
                    if dims.len() != i.len() || i.iter().zip(&dims).any(|(x, d)| x >= d) { return Err(index()); }
                    let nummer = i.iter().zip(&dims).rev().fold(0usize, |a, (x, d)| a * d + x);
                    sp.element(n, nummer)?
                }
                // noch nicht angelegt: BASIC legt es beim ersten Zugriff mit den Indizes 0 bis 10 an
                None if i.iter().all(|x| *x <= 10) => if n.ends_with('$') { Atom::Text(vec![]) } else { Atom::Zahl(0.0) },
                None => return Err(index()),
            }
        }
        Knoten::Nicht(e) => Atom::Zahl(!(ganz(zahl(rechnen(e, sp)?)?, -32768, 32767)? as i16) as f64),
        Knoten::Minus(e) => Atom::Zahl(-zahl(rechnen(e, sp)?)?),
        Knoten::Zwei(op, l, r) => {
            let (a, b) = (rechnen(l, sp)?, rechnen(r, sp)?);
            match op {
                Op::Und | Op::Oder => {
                    let (x, y) = (ganz(zahl(a)?, -32768, 32767)? as i16, ganz(zahl(b)?, -32768, 32767)? as i16);
                    Atom::Zahl((if *op == Op::Und { x & y } else { x | y }) as f64)
                }
                Op::Gleich | Op::Ungleich | Op::Kleiner | Op::Groesser | Op::KleinerGleich | Op::GroesserGleich => {
                    let o = match (&a, &b) { (Atom::Zahl(x), Atom::Zahl(y)) => x.partial_cmp(y).ok_or_else(typfehler)?, (Atom::Text(x), Atom::Text(y)) => x.cmp(y), _ => return Err(typfehler()) };
                    wahr(match op { Op::Gleich => o.is_eq(), Op::Ungleich => o.is_ne(), Op::Kleiner => o.is_lt(), Op::Groesser => o.is_gt(), Op::KleinerGleich => o.is_le(), _ => o.is_ge() })
                }
                Op::Plus => match a {
                    Atom::Text(mut x) => { x.extend(text(b)?); if x.len() > 255 { return Err(vc_i18n::t!("basicdbg-bed-string-lang").into()); } Atom::Text(x) }
                    Atom::Zahl(x) => ergebnis(x + zahl(b)?)?,
                },
                Op::Minus => ergebnis(zahl(a)? - zahl(b)?)?,
                Op::Mal => ergebnis(zahl(a)? * zahl(b)?)?,
                Op::Durch => { let (x, y) = (zahl(a)?, zahl(b)?); if y == 0.0 { return Err(vc_i18n::t!("cond-div0")); } ergebnis(x / y)? }
                Op::Hoch => { let (x, y) = (zahl(a)?, zahl(b)?); if x < 0.0 && y.fract() != 0.0 { return Err(bereich()); } if x == 0.0 && y < 0.0 { return Err(vc_i18n::t!("cond-div0")); } ergebnis(x.powf(y))? }
            }
        }
        Knoten::Funktion(f, args) => {
            let mut a = vec![];
            for e in args { a.push(rechnen(e, sp)?); }
            let mut a = a.into_iter();
            let erstes = a.next().ok_or_else(typfehler)?;
            match f {
                Funk::Len => Atom::Zahl(text(erstes)?.len() as f64),
                Funk::Asc => Atom::Zahl(*text(erstes)?.first().ok_or_else(bereich)? as f64),
                Funk::Abs => Atom::Zahl(zahl(erstes)?.abs()),
                Funk::Int => Atom::Zahl(zahl(erstes)?.floor()),
                Funk::Sgn => { let x = zahl(erstes)?; Atom::Zahl(if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { 0.0 }) }
                Funk::Peek => Atom::Zahl(sp.peek(ganz(zahl(erstes)?, 0, 0xFFFF)? as u16)? as f64),
                Funk::Left | Funk::Right => {
                    let s = text(erstes)?;
                    let n = (ganz(zahl(a.next().ok_or_else(typfehler)?)?, 0, 255)? as usize).min(s.len());
                    Atom::Text(if *f == Funk::Left { s[..n].to_vec() } else { s[s.len() - n..].to_vec() })
                }
                Funk::Mid => {
                    let s = text(erstes)?;
                    let von = (ganz(zahl(a.next().ok_or_else(typfehler)?)?, 1, 255)? as usize - 1).min(s.len());
                    let n = match a.next() { Some(x) => ganz(zahl(x)?, 0, 255)? as usize, None => 255 };
                    Atom::Text(s[von..(von + n).min(s.len())].to_vec())
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    struct Werte { s: HashMap<&'static str, Atom>, f: HashMap<&'static str, (Vec<usize>, Vec<Atom>)> }
    impl Speicher for Werte {
        fn skalar(&mut self, n: &str) -> Result<Option<Atom>, String> { Ok(self.s.get(n).cloned()) }
        fn feld(&mut self, n: &str) -> Result<Option<Vec<usize>>, String> { Ok(self.f.get(n).map(|f| f.0.clone())) }
        fn element(&mut self, n: &str, i: usize) -> Result<Atom, String> { Ok(self.f[n].1[i].clone()) }
        fn peek(&mut self, a: u16) -> Result<u8, String> { Ok(a as u8) }
    }

    /// Programm mit den Variablen A, B$, N%, PUNKTE (ohne `#longnames`), dem Feld D( und dem langen Namen `leben` (Kurzname LE)
    fn namen() -> Namen {
        let z = |t: &[u8]| Zeile { addr: 0x0801, nr: 1, tokens: t.to_vec() };
        let zeilen = [z(b"A=1E5:B$=\"ZZ\":N%=1:PU(1)=1:D(1,1)=2:LE=3:LE(1)=1:AR$(1)=\"\""), z(b"PUNKTE=1:\x8f REM QQ"), z(b"\x83RR,SS:AB=1")];
        Namen::neu(&zeilen, &[("leben".into(), "LE".into(), false), ("punkte_feld".into(), "PU".into(), true)], 0x8F, 0x83)
    }
    fn werte() -> Werte {
        let t = |s: &str| Atom::Text(s.chars().map(|c| vc_basic::petscii::from_ascii(c).unwrap()).collect());
        Werte {
            s: HashMap::from([("A", Atom::Zahl(5.0)), ("B$", t("hallo")), ("N%", Atom::Zahl(-3.0)), ("LE", Atom::Zahl(2.0)), ("PU", Atom::Zahl(mbf_runden(0.1)))]),
            f: HashMap::from([("D", (vec![3, 2], (0..6).map(|i| Atom::Zahl(i as f64)).collect()))]),
        }
    }
    fn gilt(s: &str) -> Result<bool, String> { Ausdruck::lesen(s, &namen())?.gilt(&mut werte()) }

    #[test]
    fn rang_wahrheit_und_bitweise_verknuepfung() {
        for s in ["a=5", "A = 5", "a>4 and a<6", "a=1 or a=5", "not a=1", "1+2*3=7", "-2^2=-4", "2^-1=.5", "(a=5)=-1", "(5 and 3)=1", "not 0", "a<>4", "a><4", "a=>5 and a=<5", "10/4=2.5", "n%<0 and abs(n%)=3 and sgn(n%)=-1", "int(-1.5)=-2", "leben=2 and le=2"] {
            assert_eq!(gilt(s), Ok(true), "{s}");
        }
        for s in ["a=4", "a=5 and a=4", "not a=5", "a-5"] { assert_eq!(gilt(s), Ok(false), "{s}"); }
    }

    #[test]
    fn strings_und_funktionen() {
        for s in ["b$=\"hallo\"", "b$<>\"hall\"", "len(b$)=5", "left$(b$,2)=\"ha\"", "right$(b$,2)=\"lo\"", "mid$(b$,2,3)=\"all\"", "mid$(b$,4)=\"lo\"", "mid$(b$,9)=\"\"", "asc(b$)=72", "b$+\"!\"=\"hallo!\"", "b$<\"z\"", "\"ha\"<b$", "peek(53280)=32"] {
            assert_eq!(gilt(s), Ok(true), "{s}");
        }
    }

    #[test]
    fn grossschreibung_zaehlt_nur_wenn_das_programm_sie_benutzt() {
        assert_eq!(gilt("b$=\"HALLO\""), Ok(true), "so steht der Wert in der Liste der Variablen");
        let z = Zeile { addr: 0x0801, nr: 1, tokens: b"B$=\"\xc8ALLO\":A=1".to_vec() };
        let namen = Namen::neu(&[z], &[], 0x8F, 0x83);
        let gilt = |s: &str| Ausdruck::lesen(s, &namen).unwrap().gilt(&mut werte());
        assert_eq!(gilt("b$=\"HALLO\""), Ok(false), "hier ist groß ein anderes Zeichen");
        assert_eq!(gilt("b$=\"hallo\""), Ok(true));
    }

    #[test]
    fn felder_fehlende_variablen_und_rechengenauigkeit() {
        assert_eq!(gilt("d(2,1)=5 and d(0,1)=3 and d(a-4,0)=1"), Ok(true));
        assert!(gilt("d(3,0)=0").unwrap_err().contains("Index"));
        assert!(gilt("d(1)=0").is_err(), "Zahl der Indizes passt nicht");
        // Feld, das noch nicht angelegt ist: 0 bis 10
        assert_eq!(gilt("ar$(10)=\"\""), Ok(true));
        assert!(gilt("ar$(11)=\"\"").is_err());
        // Variable, die im Programm steht, aber noch nicht angelegt ist: 0
        assert_eq!(gilt("ab=0"), Ok(true));
        // 0.1 hat in BASIC nur 32 Bit Mantisse: der Vergleich mit dem gelesenen Wert trifft trotzdem
        assert_eq!(gilt("punkte=.1"), Ok(true));
        assert_eq!(gilt("punkte=1e-1"), Ok(true));
        for s in ["a/0", "70000 and 1", "asc(\"\")=0", "peek(70000)", "left$(b$,256)=\"\""] { assert!(gilt(s).is_err(), "{s}"); }
    }

    #[test]
    fn fehler_schon_beim_setzen() {
        let f = |s: &str| Ausdruck::lesen(s, &namen()).unwrap_err();
        assert!(f("q=1").contains("kommt im Programm nicht vor"), "{}", f("q=1"));
        assert!(f("qq=1").contains("nicht vor"), "hinter REM zählt nicht");
        assert!(f("rr=1").contains("nicht vor"), "in DATA zählt nicht");
        assert!(f("punktf=1").contains("nicht vor"), "ein langer Name muss genau dastehen");
        assert!(f("e5=1").contains("nicht vor"), "Exponent ist kein Name");
        assert!(f("a$=1").contains("nicht vor"));
        assert!(f("b$=1").contains("Zahl und String"));
        assert!(f("b$").contains("Zahl und String"));
        assert!(f("a=chr$(1)").contains("nicht unterstützt"));
        assert!(f("ti>1").contains("nicht unterstützt"));
        assert!(f("a=1 b").contains("nicht verstanden"));
        assert!(f("(a=1").contains("Es fehlt"));
        assert!(f("a=").contains("unvollständig"));
        assert!(f("b$=\"x").contains("Anführungszeichen"));
        assert!(f("b$=\"{clr}\"").contains("{clr}"));
        assert!(f(&format!("{}a{}", "(".repeat(100), ")".repeat(100))).contains("verschachtelt"));
    }

    #[test]
    fn beliebige_eingaben_brechen_nichts() {
        for s in ["", "(", ")", "\"", "a(", "a(1", "a(1,", "^^", "not", "and", "len(", "len()", "mid$(b$)", ".", "1..2", "§", "a=1 or"] {
            let _ = gilt(s);
        }
    }
}
