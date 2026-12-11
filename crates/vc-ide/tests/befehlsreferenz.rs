// SPDX-License-Identifier: GPL-3.0-or-later
//! Befehlsreferenz: erzeugt die Hilfeseiten `asm-op-*` (Deutsch und Englisch) aus den CPU-Tabellen und prüft, dass die eingecheckten Dateien aktuell sind.
//! Neu schreiben nach einer Änderung an Tabellen oder Texten: `VC_REFERENZ_SCHREIBEN=1 cargo test -p vc-ide --test befehlsreferenz`.
use std::collections::BTreeMap;
use std::path::PathBuf;
use vc_i18n::{t, Lang};
use vc_ide::help::{op_table, q_mode};
use vc_target::{load_cpu, Cpu, Op};

fn wurzel() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..") }
fn cpu(id: &str) -> Cpu { load_cpu(&wurzel().join("data"), id).expect("CPU-Tabelle") }

fn nach_befehl<'a>(ops: impl Iterator<Item = &'a Op>) -> BTreeMap<String, Vec<&'a Op>> {
    let mut m: BTreeMap<String, Vec<&Op>> = BTreeMap::new();
    for o in ops { m.entry(o.mnemonic.clone()).or_default().push(o); }
    for v in m.values_mut() { v.sort_by_key(|o| o.opcode); }
    m
}

fn kurz(mn: &str) -> String {
    let d = vc_lsp::mnemonic_doc(mn).unwrap_or_else(|| panic!("Kurztext fehlt: {mn}"));
    assert!(!d.contains('|'), "{mn}: Kurztext mit senkrechtem Strich");
    d.to_string()
}

fn kopf(titel: String, einleitung: String) -> String {
    format!("# {titel}\n\n{einleitung}\n\n{}\n\n{}\n\n{}\n", t!("help-opref-generated"), t!("help-opref-see"), t!("help-opref-legend"))
}

fn uebersicht<'a>(namen: impl Iterator<Item = &'a String>) -> String {
    let mut s = format!("\n## {}\n\n| {} | {} |\n|---|---|\n", t!("help-opref-overview"), t!("help-opref-col-command"), t!("help-opref-col-meaning"));
    for n in namen { s.push_str(&format!("| `{n}` | {} |\n", kurz(n))); }
    s
}

fn seite_6502() -> String {
    let c = cpu("nmos6502");
    let m = nach_befehl(c.ops.iter().filter(|o| o.group == "official"));
    let mut s = kopf(t!("help-opref-6502-title"), t!("help-opref-6502-intro", n = m.len()));
    s.push_str(&uebersicht(m.keys()));
    s.push_str(&format!("\n## {}\n", t!("help-opref-forms")));
    for (n, ops) in &m { s.push_str(&format!("\n### {n}\n\n{}\n\n{}", kurz(n), op_table(n, ops, false))); }
    s
}

fn seite_illegal() -> String {
    let c = cpu("nmos6502");
    let m = nach_befehl(c.ops.iter().filter(|o| o.group != "official"));
    let mut s = kopf(t!("help-opref-illegal-title"), t!("help-opref-illegal-intro"));
    s.push_str(&uebersicht(m.keys()));
    s.push_str(&format!("\n## {}\n", t!("help-opref-forms")));
    for (n, ops) in &m {
        let stabil = if ops.iter().any(|o| o.group == "illegal.unstable") { t!("help-opref-unstable") } else { t!("help-opref-stable") };
        s.push_str(&format!("\n### {n}\n\n{}\n\n{stabil}\n\n{}", kurz(n), op_table(n, ops, false)));
    }
    s
}

fn seite_45() -> String {
    let c = cpu("45gs02");
    let m = nach_befehl(c.ops.iter());
    let mut s = kopf(t!("help-opref-45-title"), t!("help-opref-45-intro"));
    s.push_str(&uebersicht(m.keys()));
    s.push_str(&format!("\n## {}\n", t!("help-opref-forms")));
    for (n, ops) in &m { s.push_str(&format!("\n### {n}\n\n{}\n\n{}", kurz(n), op_table(n, ops, false))); }
    s.push_str(&format!("\n## {}\n\n{}\n", t!("help-opref-q"), t!("help-opref-q-intro")));
    for (q, basis) in &c.quad_ops {
        let ops: Vec<&Op> = m[basis].iter().copied().filter(|o| q_mode(o.mode)).collect();
        assert!(!ops.is_empty(), "{q}: keine Form");
        s.push_str(&format!("\n### {q}\n\n{}\n\n{}", kurz(q), op_table(q, &ops, true)));
    }
    s
}

fn matrix(c: &Cpu) -> String {
    let hex = "0123456789ABCDEF";
    let mut s = format!("|  |{}\n|---|{}\n", hex.chars().map(|h| format!(" x{h} |")).collect::<String>(), "---|".repeat(16));
    for hi in 0..16u8 {
        s.push_str(&format!("| **{hi:X}x** |"));
        for lo in 0..16u8 {
            let o = c.by_opcode(hi * 16 + lo).expect("256 Opcodes");
            s.push_str(&format!(" {} {}{} |", o.mnemonic, o.mode.kuerzel(), if o.group != "official" { "*" } else { "" }));
        }
        s.push('\n');
    }
    s
}

fn seite_matrix() -> String {
    let (alt, neu) = (cpu("nmos6502"), cpu("45gs02"));
    let mut s = format!("# {}\n\n{}\n\n{}\n\n{}\n", t!("help-opref-matrix-title"), t!("help-opref-matrix-intro"), t!("help-opref-generated"), t!("help-opref-see"));
    s.push_str(&format!("\n## {}\n\n{}\n\n{}", t!("help-opref-matrix-6502"), t!("help-opref-matrix-6502-note"), matrix(&alt)));
    s.push_str(&format!("\n## {}\n\n{}", t!("help-opref-matrix-45"), matrix(&neu)));
    s.push_str(&format!("\n## {}\n\n{}\n\n{}\n|---|---|---|---|\n", t!("help-opref-compare"), t!("help-opref-compare-intro"), t!("help-opref-compare-head")));
    let (ja, nein) = (t!("help-opref-yes"), t!("help-opref-no"));
    for (anzeige, befehl, hinweis) in [("BRA", "BRA", String::new()), ("PHX, PHY, PLX, PLY", "PHX", String::new()), ("STZ", "STZ", t!("help-opref-note-stz")), ("TRB, TSB", "TRB", String::new()),
        ("BBR0–BBR7, BBS0–BBS7", "BBR0", String::new()), ("RMB0–RMB7, SMB0–SMB7", "RMB0", String::new())] {
        assert!(neu.has_mnemonic(befehl) && !alt.has_mnemonic(befehl), "{befehl}");
        s.push_str(&format!("| `{anzeige}` | {nein} | {ja} | {hinweis} |\n"));
    }
    s.push_str(&format!("| `($nn)` | {nein} | {ja} | {} |\n", t!("help-opref-note-izz")));
    s.push_str(&format!("| `STP`, `WAI` | {nein} | {nein} | {} |\n", t!("help-opref-note-stp")));
    s
}

#[test]
fn befehlsreferenz_ist_aktuell() {
    let schreiben = std::env::var_os("VC_REFERENZ_SCHREIBEN").is_some();
    let mut veraltet = vec![];
    for (sprache, ordner) in [(Lang::De, "crates/vc-ide/help"), (Lang::En, "crates/vc-ide/help/en")] {
        vc_i18n::set_thread_language(Some(sprache));
        for (name, text) in [("asm-op-6502", seite_6502()), ("asm-op-illegal", seite_illegal()), ("asm-op-45gs02", seite_45()), ("asm-op-matrix", seite_matrix())] {
            assert!(!text.contains('⟦'), "{name}: Textschlüssel fehlt");
            let datei = wurzel().join(ordner).join(format!("{name}.md"));
            if schreiben { std::fs::write(&datei, &text).unwrap(); }
            else if std::fs::read_to_string(&datei).unwrap_or_default().replace("\r\n", "\n") != text { veraltet.push(format!("{ordner}/{name}.md")); }
        }
    }
    vc_i18n::set_thread_language(None);
    assert!(veraltet.is_empty(), "veraltet: {veraltet:?} (VC_REFERENZ_SCHREIBEN=1 cargo test -p vc-ide --test befehlsreferenz)");
}

#[test]
fn jede_tabellenzeile_steht_in_der_referenz() {
    let lies = |n: &str| std::fs::read_to_string(wurzel().join("crates/vc-ide/help").join(format!("{n}.md"))).unwrap();
    for (id, seiten) in [("nmos6502", vec!["asm-op-6502", "asm-op-illegal"]), ("45gs02", vec!["asm-op-45gs02"])] {
        let text: String = seiten.iter().map(|n| lies(n)).collect();
        for o in &cpu(id).ops {
            let kopf = format!("\n### {}\n", o.mnemonic);
            let da = text.match_indices(&kopf).any(|(i, _)| text[i + kopf.len()..].split("\n### ").next().unwrap().contains(&format!("| `${:02X}` |", o.opcode)));
            assert!(da, "{id}: {} ${:02X} fehlt", o.mnemonic, o.opcode);
        }
    }
}

/// Jeder Code, den der Assembler vergibt, steht im Spickzettel (Deutsch und Englisch).
#[test]
fn jeder_assemblercode_steht_im_spickzettel() {
    let mut codes = std::collections::BTreeSet::new();
    for datei in std::fs::read_dir(wurzel().join("crates/vc-asm/src")).unwrap() {
        let text = std::fs::read_to_string(datei.unwrap().path()).unwrap();
        for teil in text.split('"') {
            if teil.len() == 4 && teil.starts_with(['E', 'W']) && teil[1..].bytes().all(|b| b.is_ascii_digit()) { codes.insert(teil.to_string()); }
        }
    }
    assert!(codes.len() > 30, "Codes im Quelltext nicht gefunden: {codes:?}");
    for ordner in ["crates/vc-ide/help", "crates/vc-ide/help/en"] {
        let seite = std::fs::read_to_string(wurzel().join(ordner).join("asm-index.md")).unwrap();
        let fehlt: Vec<&String> = codes.iter().filter(|c| !seite.contains(&format!("| **{c}** |"))).collect();
        assert!(fehlt.is_empty(), "{ordner}/asm-index.md: {fehlt:?}");
    }
}
