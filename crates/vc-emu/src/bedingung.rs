// SPDX-License-Identifier: GPL-3.0-or-later
//! Bedingung eines Ausführungs-Haltepunkts über Speicherbytes und Stackpointer ([`crate::Backend::set_breakpoint_if`]). Als Baum statt als Text,
//! damit jeder Adapter seine Schreibweise daraus bildet (VICE: Monitorbefehl 0x22) und Attrappen sie auswerten können.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vergleich { Gleich, Ungleich, Kleiner }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bedingung {
    /// Speicherbyte (Sicht der CPU) im Vergleich mit einem Wert
    Byte(u16, Vergleich, u8),
    /// Stackpointer mindestens so groß: es liegt höchstens so viel auf dem Stack wie bei diesem Stand
    SpAb(u8),
    Und(Vec<Bedingung>),
    Oder(Vec<Bedingung>),
}

impl Bedingung {
    /// 16-Bit-Wert (Low-Byte zuerst) ist gleich
    pub fn wort(addr: u16, v: u16) -> Bedingung { Bedingung::Und(vec![Bedingung::Byte(addr, Vergleich::Gleich, v as u8), Bedingung::Byte(addr + 1, Vergleich::Gleich, (v >> 8) as u8)]) }
    /// 16-Bit-Wert ist verschieden
    pub fn wort_nicht(addr: u16, v: u16) -> Bedingung { Bedingung::Oder(vec![Bedingung::Byte(addr, Vergleich::Ungleich, v as u8), Bedingung::Byte(addr + 1, Vergleich::Ungleich, (v >> 8) as u8)]) }
    /// 16-Bit-Wert ist kleiner
    pub fn wort_unter(addr: u16, v: u16) -> Bedingung {
        let hi = (v >> 8) as u8;
        Bedingung::Oder(vec![Bedingung::Byte(addr + 1, Vergleich::Kleiner, hi), Bedingung::Und(vec![Bedingung::Byte(addr + 1, Vergleich::Gleich, hi), Bedingung::Byte(addr, Vergleich::Kleiner, v as u8)])])
    }

    /// Text für den VICE-Monitor (Zahlen hexadezimal, jede Teilbedingung in Klammern)
    pub fn vice(&self) -> String {
        let verbunden = |v: &[Bedingung], op: &str| v.iter().map(|b| if matches!(b, Bedingung::Und(_) | Bedingung::Oder(_) | Bedingung::Byte(..) | Bedingung::SpAb(_)) && v.len() > 1 { format!("({})", b.vice()) } else { b.vice() }).collect::<Vec<_>>().join(op);
        match self {
            Bedingung::Byte(a, v, w) => format!("@cpu:${a:x} {} ${w:x}", match v { Vergleich::Gleich => "==", Vergleich::Ungleich => "!=", Vergleich::Kleiner => "<" }),
            Bedingung::SpAb(s) => format!("SP >= ${s:x}"),
            Bedingung::Und(v) => verbunden(v, " && "),
            Bedingung::Oder(v) => verbunden(v, " || "),
        }
    }

    /// Auswertung in Rust (Attrappen und Tests)
    pub fn erfuellt(&self, peek: &dyn Fn(u16) -> u8, sp: u8) -> bool {
        match self {
            Bedingung::Byte(a, v, w) => { let x = peek(*a); match v { Vergleich::Gleich => x == *w, Vergleich::Ungleich => x != *w, Vergleich::Kleiner => x < *w } }
            Bedingung::SpAb(s) => sp >= *s,
            Bedingung::Und(v) => v.iter().all(|b| b.erfuellt(peek, sp)),
            Bedingung::Oder(v) => v.iter().any(|b| b.erfuellt(peek, sp)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schreibweise_fuer_vice() {
        assert_eq!(Bedingung::Byte(0x39, Vergleich::Gleich, 0x84).vice(), "@cpu:$39 == $84");
        assert_eq!(Bedingung::wort(0x39, 0x0384).vice(), "(@cpu:$39 == $84) && (@cpu:$3a == $3)");
        assert_eq!(Bedingung::Und(vec![Bedingung::wort(0x39, 10), Bedingung::SpAb(0xF0)]).vice(), "((@cpu:$39 == $a) && (@cpu:$3a == $0)) && (SP >= $f0)");
    }

    #[test]
    fn auswertung_wort_und_unter() {
        let m = |a: u16| if a == 0x39 { 0x2C } else if a == 0x3A { 1 } else { 0 };     // 300
        assert!(Bedingung::wort(0x39, 300).erfuellt(&m, 0));
        assert!(!Bedingung::wort_nicht(0x39, 300).erfuellt(&m, 0));
        assert!(Bedingung::wort_unter(0x39, 301).erfuellt(&m, 0) && !Bedingung::wort_unter(0x39, 300).erfuellt(&m, 0));
        assert!(Bedingung::wort_unter(0x39, 600).erfuellt(&m, 0) && !Bedingung::wort_unter(0x39, 200).erfuellt(&m, 0));
        assert!(Bedingung::SpAb(5).erfuellt(&m, 5) && !Bedingung::SpAb(5).erfuellt(&m, 4));
    }
}
