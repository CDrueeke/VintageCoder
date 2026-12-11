// SPDX-License-Identifier: GPL-3.0-or-later
//! Assembler-Blöcke im nativen BASIC (`#asm name` … `#endasm`): Welche Zeilen eines Textes gehören dazu? Färbung, Formatierer, Faltung und Karten
//! behandeln diese Zeilen als Assembler; die BASIC-Werkzeuge lassen sie aus (der Kern steht in `vc_basic::blob`).

/// Für jede Zeile des Textes (Trenner `\n`): liegt sie hinter einer Kopfzeile `#asm name` bis einschließlich `#endasm`? Die Kopfzeile selbst zählt nicht.
pub fn mask(text: &str) -> Vec<bool> { vc_basic::blob::block_mask(text.split('\n')) }

/// Zeile `#endasm`? (sie gehört zum Block, ist aber kein Assembler)
pub fn is_end(line: &str) -> bool { vc_basic::blob::is_block_end(line) }

/// Zeilen, die als Assembler gelten (im Block, ohne `#endasm`)
pub fn asm_lines(text: &str) -> Vec<bool> { text.split('\n').zip(mask(text)).map(|(l, m)| m && !is_end(l)).collect() }

/// Faltbereiche der Blöcke: (Kopfzeile, `#endasm` oder letzte Zeile), Zeilen ab 0
pub fn fold_ranges(text: &str) -> Vec<(usize, usize)> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out = vec![];
    let mut i = 0;
    while i < lines.len() {
        if vc_basic::blob::is_block_header(lines[i]) {
            let end = lines[i + 1..].iter().position(|l| is_end(l)).map_or(lines.len() - 1, |p| i + 1 + p);
            if end > i { out.push((i, end)); }
            i = end + 1;
        } else { i += 1; }
    }
    out
}
