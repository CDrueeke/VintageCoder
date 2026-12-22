// SPDX-License-Identifier: GPL-3.0-or-later
//! ToDo-Anmerkungen (dev#112): Marken in Kommentaren erkennen, Liste bilden und als Markdown-Datei erzeugen.
//!
//! Ein Kommentar ist ein ToDo, wenn die **Marke am Anfang des Kommentartextes** steht (nach dem Kommentarzeichen: `;`, `//`, `REM`, `'`, `.`, `R.`, `--`),
//! **großgeschrieben** und als **ganzes Wort** (danach Zeilenende, Leerraum, `:` oder `(`). Die Kommentare selbst erkennt der Lexer (`syntax.rs`); hier
//! steht nur, was *im* Kommentar steht. Das ist keine Sprachänderung: die Marken sind Inhalt, keine Syntax.

/// Voreingestellte Marken
pub const STANDARD_MARKEN: [&str; 5] = ["TODO", "FIXME", "HACK", "XXX", "NOTE"];
/// Beginn und Ende des Bereichs, den die erzeugte Datei bei jedem Lauf ersetzt
pub const MARKE_ANFANG: &str = "<!-- vintagecoder:todo:anfang -->";
pub const MARKE_ENDE: &str = "<!-- vintagecoder:todo:ende -->";

/// Marken aus den Einstellungen: ohne Leerraum, großgeschrieben, ohne Doppelte; leer = Voreinstellung
pub fn marken_norm(roh: &[String]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for m in roh.iter().flat_map(|s| s.split(|c: char| c.is_whitespace() || c == ',')) {
        let m = m.trim().to_uppercase();
        if !m.is_empty() && m.chars().all(|c| c.is_alphanumeric() || c == '_') && !out.contains(&m) { out.push(m); }
    }
    if out.is_empty() { STANDARD_MARKEN.iter().map(|s| s.to_string()).collect() } else { out }
}

/// Farbrolle einer Marke: `fixme` („Mangel“: FIXME, HACK, XXX), sonst `todo` („Aufgabe“: TODO, NOTE und eigene)
pub fn rolle(marke: &str) -> &'static str { if matches!(marke, "FIXME" | "HACK" | "XXX") { "fixme" } else { "todo" } }

/// Byte-Offset des Kommentartextes hinter Kommentarzeichen und Leerraum. `kommentar` beginnt mit dem Kommentarzeichen (so liefert es der Lexer).
fn inhalt_start(kommentar: &str) -> usize {
    let b = kommentar.as_bytes(); let mut i = 0;
    let blank = |i: &mut usize| while *i < b.len() && (b[*i] == b' ' || b[*i] == b'\t') { *i += 1; };
    blank(&mut i);
    let skip_same = |i: &mut usize, c: u8| while *i < b.len() && b[*i] == c { *i += 1; };
    if kommentar[i..].starts_with("//") { skip_same(&mut i, b'/'); }
    else if b.get(i) == Some(&b';') { skip_same(&mut i, b';'); }
    else if b.get(i) == Some(&b'\'') { skip_same(&mut i, b'\''); }
    else if kommentar[i..].starts_with("--") { skip_same(&mut i, b'-'); }
    else if kommentar.get(i..i + 3).is_some_and(|s| s.eq_ignore_ascii_case("rem")) && !b.get(i + 3).is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_') { i += 3; }
    else if kommentar.get(i..i + 2).is_some_and(|s| s.eq_ignore_ascii_case("r.")) { i += 2; }
    else if b.get(i) == Some(&b'.') { i += 1; }
    blank(&mut i);
    i
}

/// Marke am Anfang des Kommentars: Bytebereich der Marke in `kommentar` und die Marke. `marken` kommt aus [`marken_norm`].
pub fn finde(kommentar: &str, marken: &[String]) -> Option<(usize, usize, String)> {
    let s = inhalt_start(kommentar); let rest = &kommentar[s..];
    for m in marken {
        if !rest.starts_with(m.as_str()) { continue; }
        let nach = &rest[m.len()..];
        if nach.chars().next().is_none_or(|c| c.is_whitespace() || c == ':' || c == '(') { return Some((s, s + m.len(), m.clone())); }
    }
    None
}

/// Text hinter der Marke für die Liste: ein `:` direkt hinter der Marke und Leerraum entfallen
pub fn text_nach_marke(kommentar: &str, ende: usize) -> String {
    let r = kommentar[ende..].trim_start(); let r = r.strip_prefix(':').unwrap_or(r); r.trim().to_string()
}

/// Ein Eintrag der Liste; `line` ab 1, `col` in Zeichen ab 0 (Anfang der Marke in der Zeile)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Eintrag { pub rel: String, pub line: usize, pub col: usize, pub marke: String, pub text: String }

/// Liste nach Marke (in der Reihenfolge von `marken`), darin nach Datei und Zeile
pub fn sortiert(mut v: Vec<Eintrag>, marken: &[String]) -> Vec<Eintrag> {
    let pos = |m: &str| marken.iter().position(|x| x == m).unwrap_or(usize::MAX);
    v.sort_by(|a, b| pos(&a.marke).cmp(&pos(&b.marke)).then_with(|| a.rel.cmp(&b.rel)).then(a.line.cmp(&b.line)));
    v
}

/// Nach Datei und Zeile (Liste im Projektbaum-Sinn)
pub fn sortiert_nach_datei(mut v: Vec<Eintrag>) -> Vec<Eintrag> { v.sort_by(|a, b| a.rel.cmp(&b.rel).then(a.line.cmp(&b.line))); v }

/// Der Bereich zwischen den Markierungszeilen (einschließlich beider), nach Marke gruppiert: `- [ ] datei.asm:42 – Text`
pub fn bereich(eintraege: &[Eintrag], marken: &[String], kopf: &str, notiz: &str, ohne: &str) -> String {
    let mut s = [MARKE_ANFANG, "\n# ", kopf, "\n\n> ", notiz, "\n"].concat();
    let mut irgendeins = false;
    for m in marken {
        let hier: Vec<&Eintrag> = eintraege.iter().filter(|e| &e.marke == m).collect();
        if hier.is_empty() { continue; }
        irgendeins = true;
        s.push_str(&format!("\n## {m}\n\n"));
        for e in hier { s.push_str(&zeile(e)); s.push('\n'); }
    }
    if !irgendeins { s.push_str("\n"); s.push_str(ohne); s.push('\n'); }
    s.push_str(MARKE_ENDE); s
}

/// Eine Listenzeile der Datei
pub fn zeile(e: &Eintrag) -> String {
    let text = e.text.replace('\n', " ");
    if text.is_empty() { format!("- [ ] {}:{}", e.rel, e.line) } else { format!("- [ ] {}:{} – {}", e.rel, e.line, text) }
}

/// Neuer Inhalt der Datei: nur der Bereich zwischen den Markierungszeilen wird ersetzt, Text davor und danach bleibt unverändert. Fehlt die Datei
/// (`alt` ist `None`), entsteht sie mit den Markierungen; gibt es sie ohne Markierungen, hängt der Bereich unten an. `Err`: nur eine der beiden Markierungen
/// ist da oder sie stehen in falscher Reihenfolge (nichts wird geschrieben, damit kein fremder Text verloren geht).
pub fn ersetzen(alt: Option<&str>, neu: &str) -> Result<String, &'static str> {
    let Some(alt) = alt else { return Ok([neu, "\n"].concat()); };
    let crlf = alt.contains("\r\n");
    let a = alt.replace("\r\n", "\n");
    let (von, bis) = (a.find(MARKE_ANFANG), a.find(MARKE_ENDE));
    let out = match (von, bis) {
        (Some(v), Some(b)) if v < b => [&a[..v], neu, &a[b + MARKE_ENDE.len()..]].concat(),
        (None, None) => if a.trim().is_empty() { [neu, "\n"].concat() } else { [a.as_str(), if a.ends_with('\n') { "" } else { "\n" }, "\n", neu, "\n"].concat() },
        _ => return Err("markierung-defekt"),
    };
    Ok(if crlf { out.replace('\n', "\r\n") } else { out })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn m() -> Vec<String> { marken_norm(&[]) }
    fn marke(k: &str) -> Option<String> { finde(k, &m()).map(|x| x.2) }

    #[test] fn alle_kommentarformen() {
        for k in ["; TODO: x", ";TODO x", ";; TODO x", "// TODO x", "//TODO", "REM TODO x", "rem TODO x", "' TODO x", ". TODO x", "R. TODO x", "r. TODO x", "-- TODO x", "  ; \tTODO"] {
            assert_eq!(marke(k).as_deref(), Some("TODO"), "{k}");
        }
        assert_eq!(marke("; FIXME(chris): x").as_deref(), Some("FIXME"));
        assert_eq!(marke("REM NOTE").as_deref(), Some("NOTE"));
    }
    #[test] fn randfaelle_sind_kein_todo() {
        for k in ["; Todos", "; TODOS", "; todo x", "; Todo", "; TODOx", "; TODO-x", "; das ist TODO", "; ... TODO", "REMTODO", "REMARK TODO", "; XXXX", "; _TODO", ";", ""] {
            assert_eq!(marke(k), None, "{k}");
        }
    }
    #[test] fn bereich_und_text() {
        let k = "; TODO:  Sprite fertig"; let (a, e, mk) = finde(k, &m()).unwrap();
        assert_eq!((&k[a..e], mk.as_str()), ("TODO", "TODO")); assert_eq!(text_nach_marke(k, e), "Sprite fertig");
        let k = "REM FIXME(chris): x"; let (_, e, _) = finde(k, &m()).unwrap(); assert_eq!(text_nach_marke(k, e), "(chris): x");
    }
    #[test] fn marken_einstellbar() {
        assert_eq!(marken_norm(&[]), STANDARD_MARKEN.map(String::from).to_vec());
        let v = marken_norm(&["tbd, wip  TBD".into(), "".into()]); assert_eq!(v, vec!["TBD".to_string(), "WIP".into()]);
        assert_eq!(finde("; WIP x", &v).map(|x| x.2).as_deref(), Some("WIP")); assert_eq!(finde("; TODO x", &v), None);
        assert_eq!(marken_norm(&["a b!".into()]), vec!["A".to_string()]);   // ungültige Marke entfällt
    }
    #[test] fn rollen() { assert_eq!(rolle("TODO"), "todo"); assert_eq!(rolle("NOTE"), "todo"); for x in ["FIXME", "HACK", "XXX"] { assert_eq!(rolle(x), "fixme"); } assert_eq!(rolle("TBD"), "todo"); }

    fn e(rel: &str, line: usize, marke: &str, text: &str) -> Eintrag { Eintrag { rel: rel.into(), line, col: 0, marke: marke.into(), text: text.into() } }
    #[test] fn bereich_nach_marke_gruppiert() {
        let v = sortiert(vec![e("b.asm", 3, "FIXME", "kaputt"), e("a.asm", 9, "TODO", "zweites"), e("a.asm", 2, "TODO", "erstes"), e("a.asm", 5, "NOTE", "")], &m());
        let s = bereich(&v, &m(), "ToDo", "Hinweis", "leer");
        assert!(s.starts_with(MARKE_ANFANG) && s.ends_with(MARKE_ENDE));
        let t = s.find("## TODO").unwrap(); let f = s.find("## FIXME").unwrap(); let n = s.find("## NOTE").unwrap();
        assert!(t < f && f < n); assert!(!s.contains("## HACK"));
        assert!(s.contains("- [ ] a.asm:2 – erstes\n- [ ] a.asm:9 – zweites"));
        assert!(s.contains("- [ ] a.asm:5\n")); assert!(s.contains("> Hinweis"));
        assert!(bereich(&[], &m(), "ToDo", "H", "Keine ToDo.").contains("Keine ToDo."));
    }
    #[test] fn ersetzen_laesst_aussen_unberuehrt() {
        let neu = format!("{MARKE_ANFANG}\nNEU\n{MARKE_ENDE}");
        assert_eq!(ersetzen(None, &neu).unwrap(), format!("{neu}\n"));
        let alt = format!("# Meine Notizen\nwichtig\n\n{MARKE_ANFANG}\nALT\n- [x] abgehakt\n{MARKE_ENDE}\n\nNachwort\n");
        let r = ersetzen(Some(&alt), &neu).unwrap();
        assert_eq!(r, format!("# Meine Notizen\nwichtig\n\n{neu}\n\nNachwort\n"));
        assert_eq!(ersetzen(Some(&r), &neu).unwrap(), r);   // zweiter Lauf ändert nichts
        // Datei ohne Markierungen: Bereich unten angehängt, der Rest bleibt
        let r = ersetzen(Some("Text ohne Marken"), &neu).unwrap(); assert!(r.starts_with("Text ohne Marken\n") && r.ends_with(&format!("{neu}\n")));
        // Windows-Zeilenenden bleiben
        let alt = format!("a\r\n{MARKE_ANFANG}\r\nx\r\n{MARKE_ENDE}\r\nb\r\n"); let r = ersetzen(Some(&alt), &neu).unwrap();
        assert!(r.starts_with("a\r\n") && r.ends_with("\r\nb\r\n") && !r.contains("\r\r"));
        // nur eine Markierung oder falsche Reihenfolge: Fehler, nichts verlieren
        assert!(ersetzen(Some(&format!("a\n{MARKE_ANFANG}\nb")), &neu).is_err());
        assert!(ersetzen(Some(&format!("{MARKE_ENDE}\n{MARKE_ANFANG}")), &neu).is_err());
    }
}
