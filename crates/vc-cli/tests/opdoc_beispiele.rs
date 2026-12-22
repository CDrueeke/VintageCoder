// SPDX-License-Identifier: GPL-3.0-or-later
//! Jedes Beispiel der Befehlsreferenz (`data/cpus/opdoc.json`) übersetzt `vcc asm` fehlerfrei und enthält den Befehl, zu dem es gehört.
use std::path::PathBuf;
use std::process::Command;

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }

#[test]
fn jedes_beispiel_uebersetzt_mit_vcc_asm() {
    let doc: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(data().join("cpus/opdoc.json")).unwrap()).unwrap();
    let ordner = std::env::temp_dir().join(format!("vc-opdoc-{}", std::process::id()));
    std::fs::create_dir_all(&ordner).unwrap();
    let mut fehler = vec![];
    let mut zahl = 0;
    for (gruppe, kopf) in [("official", ".target c64\n.org $c000\n"), ("undocumented", ".target c64\n.cpu 6510 { illegals = allow }\n.org $c000\n"),
        ("m65", ".target mega65\n.org $2001\n"), ("q", ".target mega65\n.org $2001\n")] {
        for (mn, e) in doc[gruppe].as_object().unwrap() {
            let Some(zeilen) = e["code"].as_array() else { continue };
            let zeilen: Vec<&str> = zeilen.iter().map(|z| z.as_str().unwrap()).collect();
            zahl += 1;
            let befehl = mn.to_ascii_lowercase();
            if !zeilen.iter().any(|z| z.split_whitespace().any(|w| w == befehl)) { fehler.push(format!("{gruppe}/{mn}: der Befehl fehlt im Beispiel")); }
            let quelle = format!("{kopf}{}\n", zeilen.iter().map(|z| if z.ends_with(':') { z.to_string() } else { format!("        {z}") }).collect::<Vec<_>>().join("\n"));
            let datei = ordner.join(format!("{gruppe}-{befehl}.asm"));
            std::fs::write(&datei, &quelle).unwrap();
            let o = Command::new(env!("CARGO_BIN_EXE_vcc")).env("VC_TEST_ISOLATION", "1").env("VC_DATA", data()).env("VC_LANG", "de")
                .args(["asm"]).arg(&datei).arg("-o").arg(ordner.join("a.bin")).args(["--format", "bin"]).output().unwrap();
            let text = String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
            // Nur die Warnung W105 (instabiler Befehl) ist erlaubt
            let warnung = text.lines().any(|l| l.contains("warning") && !l.contains("W105"));
            if !o.status.success() || warnung { fehler.push(format!("{gruppe}/{mn}: {text}\n{quelle}")); }
        }
    }
    let _ = std::fs::remove_dir_all(&ordner);
    assert!(fehler.is_empty(), "{} von {zahl}:\n{}", fehler.len(), fehler.join("\n"));
}
