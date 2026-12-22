// SPDX-License-Identifier: GPL-3.0-or-later
//! Hover über Chip-Registern im Assembler: Bitfelder, Standardwert, Hinweise und Quelle (Konzept Register-Designer, Abschnitt 3 und 12, Stufe 2),
//! nach dem Muster des BASIC-Hovers (`vc-ide-model/src/basichover.rs`). Steht vor einem Speicherbefehl ein `lda #n` (bzw. `ldx`/`ldy`), wird der Wert
//! in die Felder zerlegt. Die Daten kommen aus `data/chips` (Format `chip-2`); fehlen sie, fügt die Karte nichts hinzu.
use vc_core::msg;
use vc_i18n::Lang;
use vc_target::{Bit, Chip, Reg};

fn bits_text(b: &Bit) -> String { if b.width <= 1 { b.lo.to_string() } else { format!("{}–{}", b.lo + b.width - 1, b.lo) } }

fn field_value(b: &Bit, v: u32) -> u32 { (v >> b.lo) & ((1u32 << b.width) - 1) }

/// Zeilen einer Tabelle für `bits`; mit `value` zusätzlich die Spalte „Wert“ und Aufzählungsnamen
fn table(lang: Lang, bits: &[Bit], value: Option<u32>) -> String {
    if bits.is_empty() { return String::new(); }
    let t = |k: &'static str| -> String { match k {
        "field" => msg!("lsp-hover-col-field"), "bits" => msg!("lsp-hover-col-bits"), "value" => msg!("lsp-hover-col-value"), _ => msg!("lsp-hover-col-meaning"),
    }.text_in(lang) };
    let mut s = String::new();
    if value.is_some() { s.push_str(&format!("| {} | {} | {} | {} |\n|---|---|---|---|\n", t("field"), t("bits"), t("value"), t("meaning"))); }
    else { s.push_str(&format!("| {} | {} | {} |\n|---|---|---|\n", t("field"), t("bits"), t("meaning"))); }
    for b in bits {
        let mut meaning = b.doc.clone();
        if let Some(v) = value {
            let fv = field_value(b, v);
            if let Some(e) = b.enums.iter().find(|e| e.value == fv) { meaning = if meaning.is_empty() { e.name.clone() } else { format!("{meaning} – {}", e.name) }; if !e.doc.is_empty() { meaning.push_str(&format!(" ({})", e.doc)); } }
            s.push_str(&format!("| {} | {} | {} | {} |\n", b.name, bits_text(b), fv, meaning));
        } else {
            s.push_str(&format!("| {} | {} | {} |\n", b.name, bits_text(b), meaning));
        }
    }
    s
}

/// Zusatz zur Registerkarte: Standardwert, Bitfelder (mit Zerlegung von `value`), Lesebedeutung, Hinweis, ungeprüfte Stellen und Quelle.
/// Leer, wenn die Daten für das Register nichts weiter nennen.
pub fn details(lang: Lang, chip: &Chip, r: &Reg, value: Option<u32>) -> String {
    let mut parts: Vec<String> = vec![];
    if let Some(d) = r.default {
        let key = if r.default_source.as_deref() == Some("reset") { msg!("lsp-hover-reg-default-reset", value = format!("${d:02X}")) } else { msg!("lsp-hover-reg-default-kernal", value = format!("${d:02X}")) };
        parts.push(key.text_in(lang));
    }
    if let Some(v) = value { if !r.bits.is_empty() { parts.push(msg!("lsp-hover-reg-value-from", value = format!("${v:02X}")).text_in(lang)); } }
    let tb = table(lang, &r.bits, value);
    if !tb.is_empty() { parts.push(tb.trim_end().to_string()); }
    if let Some(p) = &r.pair {
        let mut s = msg!("lsp-hover-reg-read", doc = p.doc.as_str()).text_in(lang);
        let t = table(lang, &p.bits, None);
        if !t.is_empty() { s.push_str("\n\n"); s.push_str(t.trim_end()); }
        parts.push(s);
    }
    if !r.warn.is_empty() { parts.push(msg!("lsp-hover-reg-warn", warn = r.warn.as_str()).text_in(lang)); }
    if let Some(sp) = &r.split { parts.push(msg!("lsp-hover-reg-split", name = sp.name.as_str(), width = sp.width as i64, doc = sp.doc.as_str()).text_in(lang)); }
    if parts.is_empty() { return String::new(); }
    // ungeprüfte Stellen dieses Registers
    let mut unverified: Vec<String> = vec![];
    if r.verified == Some(false) || (!chip.verified && r.verified.is_none()) { unverified.push(r.name.clone()); }
    for b in r.bits.iter().chain(r.pair.iter().flat_map(|p| p.bits.iter())) { if b.verified == Some(false) { unverified.push(b.name.clone()); } }
    if !unverified.is_empty() { parts.push(msg!("lsp-hover-reg-unverified", names = unverified.join(", ")).text_in(lang)); }
    if let Some(src) = chip.source.first() { parts.push(msg!("lsp-hover-reg-source", source = src.as_str()).text_in(lang)); }
    format!("\n\n{}", parts.join("\n\n"))
}

fn strip_label_and_comment(l: &str) -> &str {
    let l = l.split(';').next().unwrap_or("").split("//").next().unwrap_or("").trim();
    match l.split_once(':') { Some((a, rest)) if !a.contains(char::is_whitespace) && !a.is_empty() => rest.trim(), _ => l }
}

/// Der Wert, den der Speicherbefehl in Zeile `line` schreibt, wenn unmittelbar davor (Leer- und Kommentarzeilen übersprungen) das passende
/// `lda #n` / `ldx #n` / `ldy #n` mit einer Zahl steht
pub fn stored_value(text: &str, line: usize) -> Option<u32> {
    let lines: Vec<&str> = text.lines().collect();
    let cur = strip_label_and_comment(lines.get(line)?).to_ascii_lowercase();
    let load = match cur.split_whitespace().next()? { "sta" => "lda", "stx" => "ldx", "sty" => "ldy", _ => return None };
    for i in (0..line).rev().take(4) {
        let l = strip_label_and_comment(lines[i]);
        if l.is_empty() { continue; }
        let lower = l.to_ascii_lowercase();
        let rest = lower.strip_prefix(load)?.trim_start();
        let n = rest.strip_prefix('#')?;
        return vc_target::parse_num(n.trim()).filter(|v| (-128..=255).contains(v)).map(|v| (v & 0xFF) as u32);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_value_nur_nach_passendem_laden() {
        assert_eq!(stored_value("lda #$3b\nsta vic2.ctrl1\n", 1), Some(0x3B));
        assert_eq!(stored_value("start: lda #%00111011 ; Wert\n\n; Kommentar\n sta $d011\n", 3), Some(0x3B));
        assert_eq!(stored_value("ldx #14\nsta vic2.border\n", 1), None);
        assert_eq!(stored_value("ldy #14\nsty vic2.border\n", 1), Some(14));
        assert_eq!(stored_value("lda #lo(x)\nsta vic2.border\n", 1), None);
        assert_eq!(stored_value("lda vic2.border\nsta vic2.bg0\n", 1), None);
        assert_eq!(stored_value("lda #1\nlda vic2.ctrl1\n", 1), None);
    }
}
