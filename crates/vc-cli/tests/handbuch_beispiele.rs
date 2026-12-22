// SPDX-License-Identifier: GPL-3.0-or-later
//! Beispiele der Sprachseiten des Entwicklerhandbuchs, mit `vcc asm` geprüft (Deutsch und Englisch).
//! Block ```` ```asm ````: ohne Fehler übersetzbar; Zeilen `;= 01 02` nennen die ganze Ausgabe, `;=* 01 02` ihren Anfang.
//! ```` ```asm fehler ```` und ```` ```asm warnung ````: Fehler bzw. Warnung; ein direkt folgender ```` ```text ````-Block nennt die erste Zeile der Meldung.
//! ```` ```asm projekt=ordner ```` (englisch `project=`): die Dateien des Ordners liegen daneben. Ohne `.org`, `*=` oder `.basicstub` steht `*= $c000` davor.
//! Danach steht in den Seiten auch nichts, was der Test nicht kennt: andere Kennzeichen am Block `asm` sind ein Fehler.
use std::path::{Path, PathBuf};
use std::process::Command;

const SEITEN: &[&str] = &["asm-conventions", "asm-lexis", "asm-expr", "asm-macros", "asm-media", "asm-cli"];

fn wurzel() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..") }

fn blocks(md: &str) -> Vec<(String, String)> {
    let mut v = vec![];
    let mut cur: Option<(String, String)> = None;
    for l in md.lines() {
        match (&mut cur, l.strip_prefix("```")) {
            (None, Some(tag)) => cur = Some((tag.to_string(), String::new())),
            (None, None) => {}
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

#[test]
fn beispiele_der_sprachseiten() {
    let dir = std::env::temp_dir().join(format!("vc-handbuch-{}", std::process::id()));
    let mut fehler = vec![];
    let mut zahl = 0;
    for (ordner, sprache) in [("crates/vc-ide/help", "de"), ("crates/vc-ide/help/en", "en")] {
        for seite in SEITEN {
            let name = format!("{ordner}/{seite}.md");
            let md = std::fs::read_to_string(wurzel().join(&name)).unwrap();
            let alle = blocks(&md);
            for (nr, (tag, src)) in alle.iter().enumerate() {
                let flags: Vec<&str> = tag.split_whitespace().collect();
                if flags.first() != Some(&"asm") { continue; }
                zahl += 1;
                let _ = std::fs::remove_dir_all(&dir);
                std::fs::create_dir_all(&dir).unwrap();
                let (mut soll_fehler, mut soll_warnung) = (false, false);
                for f in &flags[1..] {
                    match *f {
                        "fehler" | "error" => soll_fehler = true,
                        "warnung" | "warning" => soll_warnung = true,
                        f => match f.strip_prefix("projekt=").or_else(|| f.strip_prefix("project=")) { Some(p) => kopiere(&wurzel().join(p), &dir), None => fehler.push(format!("{name}: unbekanntes Kennzeichen {f}")) },
                    }
                }
                // Byte-Angaben: `;=` ganze Ausgabe, `;=*` Anfang der Ausgabe
                let (mut soll, mut anfang) = (vec![], false);
                for l in src.lines() {
                    let t = l.trim_start();
                    let Some(r) = t.strip_prefix(";=") else { continue };
                    let r = match r.strip_prefix('*') { Some(r) => { anfang = true; r } None => r };
                    soll.extend(r.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap_or_else(|_| panic!("{name}: Byte {b}"))));
                }
                let eigene_adresse = src.lines().any(|l| { let t = l.trim_start().to_ascii_lowercase(); t.starts_with(".org") || t.starts_with("*=") || t.starts_with("* =") || t.starts_with(".basicstub") });
                let quelle = if eigene_adresse { src.clone() } else { format!("*= $c000\n{src}") };
                std::fs::write(dir.join("beispiel.asm"), quelle).unwrap();
                let o = Command::new(env!("CARGO_BIN_EXE_vcc")).current_dir(&dir).env("VC_DATA", wurzel().join("data")).env("VC_LANG", sprache).env("VC_TEST_ISOLATION", "1")
                    .args(["asm", "beispiel.asm", "-o", "beispiel.out", "--format", "bin"]).output().unwrap();
                let aus = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
                let warnt = aus.lines().any(|l| l.starts_with("warning["));
                let passt = if soll_fehler { !o.status.success() } else { o.status.success() && warnt == soll_warnung };
                if !passt { fehler.push(format!("{name}: Block {nr}\n{src}→ {aus}")); continue; }
                if soll_fehler || soll_warnung {
                    if let Some((t, text)) = alle.get(nr + 1) { if t == "text" {
                        for z in text.lines().filter(|z| !z.is_empty()) { if !aus.contains(z) { fehler.push(format!("{name}: Meldung „{z}“ fehlt in\n{aus}")); } }
                    } }
                }
                if !soll.is_empty() {
                    let ist = std::fs::read(dir.join("beispiel.out")).unwrap_or_default();
                    let gut = if anfang { ist.starts_with(&soll) } else { ist == soll };
                    if !gut { fehler.push(format!("{name}: Block {nr}\n{src}→ Bytes {:02x?} statt {:02x?}", ist, soll)); }
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(zahl > 0);
    assert!(fehler.is_empty(), "{} von {zahl}:\n{}", fehler.len(), fehler.join("\n"));
}
