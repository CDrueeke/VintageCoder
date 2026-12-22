// SPDX-License-Identifier: GPL-3.0-or-later
//! Die Hilfeseite „Fehler und Warnungen“: jedes fehlerhafte Beispiel ergibt mit `vcc asm` genau den genannten Code, jedes richtige Beispiel
//! wird ohne Fehler und Warnung übersetzt, und jeder Code des Assemblers hat einen Abschnitt.
//! Kennzeichen am Anfang des Blocks: `asm [fehler|warnung code=…] [roh] [args=a,b] [format=…] [datei=name] [projekt=ordner]`;
//! ohne `roh` steht vor dem Beispiel `.org $c000`.
use std::path::{Path, PathBuf};
use std::process::Command;

fn wurzel() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..") }

fn blocks(md: &str) -> Vec<(String, String)> {
    let mut v = vec![];
    let mut cur: Option<(String, String)> = None;
    for l in md.lines() {
        match (&mut cur, l.strip_prefix("```")) {
            (None, Some(tag)) if tag.starts_with("asm") => cur = Some((tag.to_string(), String::new())),
            (None, _) => {}
            (Some(_), Some("")) => v.push(cur.take().unwrap()),
            (Some(c), _) => { c.1.push_str(l); c.1.push('\n'); }
        }
    }
    v
}

fn kopiere(von: &Path, nach: &Path) {
    std::fs::create_dir_all(nach).unwrap();
    for e in std::fs::read_dir(von).unwrap() {
        let e = e.unwrap();
        if e.file_type().unwrap().is_dir() { if e.file_name() != "build" { kopiere(&e.path(), &nach.join(e.file_name())); } }
        else { std::fs::copy(e.path(), nach.join(e.file_name())).unwrap(); }
    }
}

/// Übersetzt ein Beispiel und liefert (Erfolg, Ausgabe).
fn uebersetze(dir: &Path, flags: &[&str], src: &str) -> (bool, String) {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    if let Some(p) = flags.iter().find_map(|f| f.strip_prefix("projekt=")) { kopiere(&wurzel().join(p), dir); }
    if let Some(n) = flags.iter().find_map(|f| f.strip_prefix("datei=")) { let p = dir.join(n); std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, "        nop\n").unwrap(); }
    let quelle = if flags.contains(&"roh") { src.to_string() } else { format!("*= $c000\n{src}") };
    std::fs::write(dir.join("beispiel.asm"), quelle).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_vcc"));
    c.current_dir(dir).env("VC_DATA", wurzel().join("data")).env("VC_LANG", "de").env("VC_TEST_ISOLATION", "1");
    c.args(["asm", "beispiel.asm", "-o", "beispiel.out"]);
    if let Some(f) = flags.iter().find_map(|f| f.strip_prefix("format=")) { c.args(["--format", f]); }
    if let Some(a) = flags.iter().find_map(|f| f.strip_prefix("args=")) { c.args(a.split(',')); }
    let o = c.output().unwrap();
    (o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
}

fn codes(ausgabe: &str) -> std::collections::BTreeSet<String> {
    ausgabe.split(['[', ']']).filter(|t| t.len() == 4 && t.starts_with(['E', 'W']) && t[1..].bytes().all(|b| b.is_ascii_digit())).map(String::from).collect()
}

#[test]
fn beispiele_der_fehlerseite() {
    let dir = std::env::temp_dir().join(format!("vc-fehlerseite-{}", std::process::id()));
    let mut fehler = vec![];
    for seite in ["crates/vc-ide/help/asm-errors.md", "crates/vc-ide/help/en/asm-errors.md"] {
        let md = std::fs::read_to_string(wurzel().join(seite)).unwrap();
        let alle = blocks(&md);
        assert!(alle.len() >= 80, "{seite}: {} Beispiele", alle.len());
        for (tag, src) in &alle {
            let flags: Vec<&str> = tag.split_whitespace().collect();
            let (ok, aus) = uebersetze(&dir, &flags, src);
            let gemeldet = codes(&aus);
            let soll = flags.iter().find_map(|f| f.strip_prefix("code="));
            let passt = match soll {
                Some(c) if c.starts_with('E') => !ok && gemeldet.contains(c) && gemeldet.iter().all(|g| g == c || g.starts_with('W')),
                Some(c) => ok && gemeldet.len() == 1 && gemeldet.contains(c),
                None => ok && gemeldet.is_empty(),
            };
            if !passt { fehler.push(format!("{seite}: ```{tag}\n{src}→ {ok} {gemeldet:?}\n{aus}")); }
        }
        let asm = std::fs::read_dir(wurzel().join("crates/vc-asm/src")).unwrap();
        for datei in asm {
            let text = std::fs::read_to_string(datei.unwrap().path()).unwrap();
            for c in text.split('"').filter(|t| t.len() == 4 && t.starts_with(['E', 'W']) && t[1..].bytes().all(|b| b.is_ascii_digit())) {
                if !md.contains(&format!("### {c}:")) { fehler.push(format!("{seite}: Abschnitt {c} fehlt")); }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    fehler.dedup();
    assert!(fehler.is_empty(), "{}", fehler.join("\n"));
}
