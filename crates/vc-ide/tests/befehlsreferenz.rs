// SPDX-License-Identifier: GPL-3.0-or-later
//! Befehlsreferenz: erzeugt die Hilfeseiten `asm-op-*` (Deutsch und Englisch) aus den CPU-Tabellen und prüft, dass die eingecheckten Dateien aktuell sind.
//! Neu schreiben nach einer Änderung an Tabellen oder Texten: `VC_REFERENZ_SCHREIBEN=1 cargo test -p vc-ide --test befehlsreferenz`.
use std::collections::BTreeMap;
use std::path::PathBuf;
use vc_i18n::{t, Lang};
use vc_ide::help::{op_table, q_mode};
use vc_ide::opdoc::{Gruppe, OpDoc};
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

fn opdoc() -> OpDoc { OpDoc::laden(&wurzel().join("data")).expect("opdoc.json") }

/// Kurztext, Wirkung, Tabelle und Einzelheiten eines Befehls
fn abschnitt(doc: &OpDoc, g: Gruppe, mn: &str, m65: bool, zusatz: &str, tabelle: String) -> String {
    match doc.eintrag(g, mn, m65) {
        Some(e) => format!("\n### {mn}\n\n{}\n\n{zusatz}{}\n\n{tabelle}\n{}", kurz(mn), e.wirkung, e.einzelheiten),
        None => format!("\n### {mn}\n\n{}\n\n{zusatz}{tabelle}", kurz(mn)),
    }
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
    let doc = opdoc();
    for (n, ops) in &m { s.push_str(&abschnitt(&doc, Gruppe::Official, n, false, "", op_table(n, ops, None))); }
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
        s.push_str(&abschnitt(&opdoc(), Gruppe::Undocumented, n, false, &format!("{stabil}\n\n"), op_table(n, ops, None)));
    }
    s
}

fn seite_45() -> String {
    let c = cpu("45gs02");
    let m = nach_befehl(c.ops.iter());
    let mut s = kopf(t!("help-opref-45-title"), format!("{}\n\n{}", t!("help-opref-45-intro"), t!("help-opref-45-shared")));
    s.push_str(&uebersicht(m.keys()));
    s.push_str(&format!("\n## {}\n", t!("help-opref-forms")));
    let doc = opdoc();
    for (n, ops) in &m { s.push_str(&abschnitt(&doc, Gruppe::M65, n, true, "", op_table(n, ops, None))); }
    s.push_str(&format!("\n## {}\n\n{}\n", t!("help-opref-q"), t!("help-opref-q-intro")));
    for (q, basis) in &c.quad_ops {
        let ops: Vec<&Op> = m[basis].iter().copied().filter(|o| q_mode(o.mode)).collect();
        assert!(!ops.is_empty(), "{q}: keine Form");
        s.push_str(&abschnitt(&doc, Gruppe::Q, q, true, "", op_table(q, &ops, Some(&c))));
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

/// Tabellentreue: jede Zeile beider CPU-Tabellen lässt sich in ihrer Schreibweise übersetzen und ergibt ein Opcode desselben Befehls und
/// derselben Adressierung; der Disassembler liefert den Befehl zurück.
#[test]
fn jede_tabellenzeile_uebersetzt_und_disassembliert() {
    use vc_target::Mode;
    for id in ["6510", "45gs02"] {   // 6510 = Tabelle nmos6502 samt undokumentierten Befehlen
        let c = cpu(id);
        for o in &c.ops {
            let syn = match o.mode {
                Mode::Imp => String::new(), Mode::Acc => "a".into(), Mode::Imm => "#$12".into(), Mode::Imw => "#$1234".into(), Mode::Zp => "$12".into(),
                Mode::Zpx => "$12,x".into(), Mode::Zpy => "$12,y".into(), Mode::Abs => "$1234".into(), Mode::Abx => "$1234,x".into(), Mode::Aby => "$1234,y".into(),
                Mode::Ind => "($1234)".into(), Mode::Izx => "($12,x)".into(), Mode::Izy => "($12),y".into(), Mode::Izz => "($12),z".into(), Mode::Isy => "($12,sp),y".into(),
                Mode::Iax => "($1234,x)".into(), Mode::Rel | Mode::Rl => "*".into(), Mode::Zpr => "$12,*".into(),
            };
            let quelle = format!("        .org $c000\n        {} {syn}\n", o.mnemonic.to_ascii_lowercase());
            let opts = vc_asm::Options::new("t.asm", vc_asm::Policy::Allow);
            let out = vc_asm::assemble(&quelle, &c, &opts).unwrap_or_else(|d| panic!("{id}: {quelle}: {d:?}"));
            let bytes: Vec<u8> = out.segments.iter().flat_map(|s| s.bytes.clone()).collect();
            let gebaut = c.by_opcode(bytes[0]).unwrap_or_else(|| panic!("{id} {}: ${:02X}", o.mnemonic, bytes[0]));
            assert!(gebaut.mnemonic == o.mnemonic && gebaut.mode == o.mode && bytes.len() == usize::from(o.bytes), "{id}: {quelle}: {bytes:02X?} statt ${:02X}", o.opcode);
            let zurueck = vc_asm::disassemble(&c, &bytes, 0xC000);
            assert!(zurueck[0].text.to_ascii_uppercase().starts_with(&o.mnemonic), "{id} {}: disassembliert als {}", o.mnemonic, zurueck[0].text);
        }
    }
}

/// Jeder Befehl der CPU-Tabellen hat in `opdoc.json` einen Eintrag mit Text und Beispiel, und die dort erklärten Flags sind genau die der Tabelle.
#[test]
fn wirkungstexte_sind_vollstaendig_und_passen_zu_den_flags() {
    let doc = opdoc();
    let (alt, neu) = (cpu("nmos6502"), cpu("45gs02"));
    let mut fehler = vec![];
    let mut pruefe = |g: Gruppe, mn: &str, m65: bool, tabelle: std::collections::BTreeSet<char>| {
        let Some(roh) = doc.roh(g, mn).or_else(|| if g == Gruppe::M65 { doc.roh(Gruppe::Official, mn) } else { None }) else { fehler.push(format!("{g:?}/{mn}: fehlt")); return };
        if roh["code"].as_array().is_none() { fehler.push(format!("{g:?}/{mn}: ohne Beispiel")); }
        let flags = if m65 { roh["flags45"].as_str().or(roh["flags"].as_str()) } else { roh["flags"].as_str() }.unwrap_or("");
        let genannt: std::collections::BTreeSet<char> = vc_ide::opdoc::flag_paare(flags).map(|(f, _)| f.chars().next().unwrap()).collect();
        if genannt != tabelle { fehler.push(format!("{g:?}/{mn}: Flags {genannt:?}, Tabelle {tabelle:?}")); }
        for sprache in [Lang::De, Lang::En] {
            vc_i18n::set_thread_language(Some(sprache));
            let e = doc.eintrag(g, mn, m65).unwrap();
            for t in [&e.wirkung, &e.einzelheiten] { if t.contains('⟦') { fehler.push(format!("{g:?}/{mn}: Textschlüssel fehlt: {t}")); } }
        }
        vc_i18n::set_thread_language(None);
    };
    let flags = |c: &Cpu, mn: &str, illegal: bool| c.ops.iter().filter(|o| o.mnemonic == mn && (o.group != "official") == illegal).flat_map(|o| o.affects.chars()).collect();
    for mn in nach_befehl(alt.ops.iter().filter(|o| o.group == "official")).keys() { pruefe(Gruppe::Official, mn, false, flags(&alt, mn, false)); }
    for mn in nach_befehl(alt.ops.iter().filter(|o| o.group != "official")).keys() { pruefe(Gruppe::Undocumented, mn, false, flags(&alt, mn, true)); }
    for mn in nach_befehl(neu.ops.iter()).keys() { pruefe(Gruppe::M65, mn, true, neu.ops.iter().filter(|o| &o.mnemonic == mn).flat_map(|o| o.affects.chars()).collect()); }
    for (q, basis) in &neu.quad_ops {
        pruefe(Gruppe::Q, q, true, neu.ops.iter().filter(|o| &o.mnemonic == basis && q_mode(o.mode)).flat_map(|o| o.affects.chars()).collect());
    }
    assert!(fehler.is_empty(), "{fehler:#?}");
}

/// Jede Schreibweise der Tabellen wird mit dem Assembler übersetzt: Opcode (mit Präfixen) und Länge müssen zur Zeile passen.
/// Gleiche Schreibweisen mit mehreren Opcodes (JAM, NOP, ANC, SBC $EB) übersetzt der Assembler zum ersten; es genügt, dass der Opcode zu einer der Zeilen gehört.
#[test]
fn jede_schreibweise_der_referenz_uebersetzt_zum_opcode_der_zeile() {
    let lies = |n: &str| std::fs::read_to_string(wurzel().join("crates/vc-ide/help").join(format!("{n}.md"))).unwrap();
    for (cpu_id, seiten) in [("6510", vec!["asm-op-6502", "asm-op-illegal"]), ("45gs02", vec!["asm-op-45gs02"])] {
        let c = cpu(cpu_id);
        let mut zeilen: Vec<(String, Vec<u8>, usize)> = vec![];
        for s in seiten {
            for l in lies(s).lines() {
                let sp: Vec<&str> = l.trim().trim_matches('|').split('|').map(|x| x.trim()).collect();
                if sp.len() != 6 || !sp[2].starts_with("`$") { continue; }
                let op: Vec<u8> = sp[2].trim_matches('`').split(' ').map(|h| u8::from_str_radix(h.trim_start_matches('$'), 16).unwrap()).collect();
                zeilen.push((sp[1].trim_matches('`').to_string(), op, sp[3].parse().unwrap()));
            }
        }
        assert!(zeilen.len() > 250, "{cpu_id}: nur {} Zeilen gefunden", zeilen.len());
        for (syn, _, laenge) in &zeilen {
            let text = syn.replace(" (16 bit)", "").replace("$nnnn", "$1234").replace("$nn", "$12");
            let o = vc_asm::Options::new("t.asm", vc_asm::Policy::Allow);
            let out = vc_asm::assemble(&format!(".org $2000\n{text}\nziel: rts\n"), &c, &o).unwrap_or_else(|e| panic!("{cpu_id}: `{syn}` lässt sich nicht übersetzen: {}", e.iter().map(|x| x.to_string()).collect::<Vec<_>>().join("; ")));
            let b = &out.segments[0].bytes;
            assert_eq!(b.len(), laenge + 1, "{cpu_id}: `{syn}` hat {} Bytes, Tabelle sagt {laenge}", b.len() - 1);
            assert!(zeilen.iter().any(|(s2, op, _)| s2 == syn && b.starts_with(op)), "{cpu_id}: `{syn}` ergibt {b:02X?}, kein Opcode der Tabelle");
        }
    }
}
