// SPDX-License-Identifier: GPL-3.0-or-later
//! Namensregel für Projekte (zugleich Ordner- und Dateiname): A–Z, a–z, 0–9, `-`, `_`, deutsche Umlaute und ß, keine Leerzeichen,
//! höchstens 48 Zeichen. macOS liefert Umlaute aus Dateisystem und Dateidialogen teils zerlegt (NFD: Grundbuchstabe und
//! kombinierendes Trema U+0308); vor jedem Prüfen und Vergleichen wird deshalb zusammengesetzt (NFC).

/// Höchstlänge in Zeichen (nicht Bytes)
pub const MAX_ZEICHEN: usize = 48;

/// Zerlegte deutsche Umlaute zusammensetzen. Andere Zeichen bleiben, wie sie sind (sie sind im Namen ohnehin nicht erlaubt
/// oder spielen für die Regel keine Rolle).
pub fn nfc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c == '\u{308}' {
            let neu = match out.chars().last() { Some('a') => 'ä', Some('o') => 'ö', Some('u') => 'ü', Some('A') => 'Ä', Some('O') => 'Ö', Some('U') => 'Ü', _ => { out.push(c); continue } };
            out.pop(); out.push(neu);
        } else { out.push(c) }
    }
    out
}

/// Erlaubtes Zeichen eines (zusammengesetzten) Projektnamens
pub fn zeichen_ok(c: char) -> bool { c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | 'ä' | 'ö' | 'ü' | 'Ä' | 'Ö' | 'Ü' | 'ß') }

/// Gilt der Name? Zerlegte Schreibweise (NFD) zählt wie die zusammengesetzte.
pub fn gueltig(name: &str) -> bool {
    let n = nfc(name);
    !n.is_empty() && n.chars().count() <= MAX_ZEICHEN && n.chars().all(zeichen_ok)
}

/// Ersatzschreibung für Stellen ohne Umlaute (Bildschirmtext einer Vorlage, Diskettentitel): ä → ae, ß → ss
pub fn ascii(name: &str) -> String {
    nfc(name).chars().map(|c| match c { 'ä' => "ae".into(), 'ö' => "oe".into(), 'ü' => "ue".into(), 'Ä' => "Ae".into(), 'Ö' => "Oe".into(), 'Ü' => "Ue".into(), 'ß' => "ss".into(), c => c.to_string() }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn umlaute_und_sz_gelten_leerzeichen_nicht() {
        for ok in ["a", "gut_1-x", "Müller", "ÄÖÜäöüß", "Straße-2", &"ü".repeat(48), &"u\u{308}".repeat(48)] { assert!(gueltig(ok), "{ok}"); }
        for falsch in ["", " ", "mit leer", " rand", "é", "a/b", "a.b", "a:b", "..", "e\u{308}", "\u{308}", &"ü".repeat(49), &"x".repeat(49)] { assert!(!gueltig(falsch), "{falsch:?}"); }
    }
    #[test]
    fn nfd_wird_zusammengesetzt() {
        assert_eq!(nfc("Mu\u{308}ller_A\u{308}O\u{308}"), "Müller_ÄÖ");
        assert_eq!(nfc("Müller"), "Müller");
        assert_eq!(ascii("U\u{308}ber_Straße"), "Ueber_Strasse");
    }
}
