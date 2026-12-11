// SPDX-License-Identifier: GPL-3.0-or-later
//! Warnungsfilter (`--no-warn`, `Options::no_warn`): Warnungen abschalten, Fehler nie, unbekannte Codes ergeben W220; die Liste der Codes ist vollständig.
use std::path::PathBuf;
use vc_asm::{assemble, filter_warnings, Options, Policy, WARNING_CODES};
use vc_target::load_cpu;

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
const Q: &str = ".org $2000\n ldq $10\n inx\n";   // W219

fn lauf(src: &str, no_warn: &[&str]) -> Result<Vec<String>, Vec<String>> {
    let cpu = load_cpu(&data(), "45gs02").unwrap();
    let mut o = Options::new("t.asm", Policy::Warn); o.no_warn = no_warn.iter().map(|s| s.to_string()).collect();
    match assemble(src, &cpu, &o) { Ok(out) => Ok(out.warnings.iter().map(|w| w.code.to_string()).collect()), Err(d) => Err(d.iter().map(|w| w.code.to_string()).collect()) }
}

#[test]
fn ohne_filter_warnt_w219() { assert_eq!(lauf(Q, &[]).unwrap(), ["W219"]); }

#[test]
fn abgeschaltete_warnung_verschwindet_gross_und_kleinschreibung_egal() {
    assert_eq!(lauf(Q, &["W219"]).unwrap(), Vec::<String>::new());
    assert_eq!(lauf(Q, &["w219"]).unwrap(), Vec::<String>::new());
    assert_eq!(lauf(Q, &[" W219 "]).unwrap(), Vec::<String>::new());
    assert_eq!(lauf(Q, &["W218"]).unwrap(), ["W219"], "ein anderer Code lässt die Warnung stehen");
}

#[test]
fn fehler_lassen_sich_nie_abschalten() {
    let r = lauf(".org $2000\n bogus\n", &["E205", "W219"]);
    assert!(r.is_err() && r.unwrap_err().contains(&"E205".to_string()));
}

#[test]
fn unbekannter_code_ergibt_w220_auch_neben_bekannten() {
    assert_eq!(lauf(Q, &["W999", "W219"]).unwrap(), ["W220"]);
    assert_eq!(lauf(Q, &["Quatsch"]).unwrap(), ["W220", "W219"]);
    let r = lauf(".org $2000\n bogus\n", &["W999"]);
    assert_eq!(r.unwrap_err(), ["W220", "E205"], "auch im Fehlerfall steht der Hinweis auf den unbekannten Code");
}

#[test]
fn filter_ueber_die_hilfsfunktion_fuer_zusaetzliche_warnungen() {
    use vc_core::{msg, Diagnostic};
    let d = vec![Diagnostic::warning("W218", "t.asm", 0, msg!("diag-asm-w218", gap = 5000, from = "0800", to = "4000", limit = 4096)), Diagnostic::warning("W215", "t.asm", 1, msg!("diag-asm-w215", declared = "mega65", actual = "c64"))];
    let r = filter_warnings(d.clone(), &["W218".to_string()]);
    assert_eq!(r.iter().map(|x| x.code.to_string()).collect::<Vec<_>>(), ["W215"]);
    assert_eq!(filter_warnings(d, &[]).len(), 2);
}

#[test]
fn warnungscodes_sind_vollstaendig() {
    // jeder Warnungscode, der im Quelltext von vc-asm und vc-cli ausgegeben wird, steht in WARNING_CODES
    let quellen = [include_str!("../src/lib.rs"), include_str!("../src/tree.rs"), include_str!("../../vc-cli/src/main.rs")];
    let mut gefunden = std::collections::BTreeSet::new();
    for q in quellen {
        for (i, _) in q.match_indices("\"W") {
            let rest = &q[i + 1..];
            let code: String = rest.chars().take(4).collect();
            if code.len() == 4 && code[1..].chars().all(|c| c.is_ascii_digit()) && (rest[4..].starts_with('"')) && !q[..i].ends_with("code\": ") { gefunden.insert(code); }
        }
    }
    // BASIC-Warnungen (W3xx) gehören nicht zum Assembler-Filter
    let fehlt: Vec<_> = gefunden.iter().filter(|c| !c.starts_with("W3") && !WARNING_CODES.contains(&c.as_str())).collect();
    assert!(fehlt.is_empty(), "nicht in WARNING_CODES: {fehlt:?}");
    for c in WARNING_CODES { assert!(gefunden.contains(*c) || *c == "W220", "{c} steht in WARNING_CODES, wird aber nirgends ausgegeben"); }
}
