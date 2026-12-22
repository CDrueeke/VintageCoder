// SPDX-License-Identifier: GPL-3.0-or-later
//! dev#69: Fehlt einer Direktive ein Argument, nennt die Meldung sie und das Erwartete; leere Anführungszeichen (`''`) gibt es in keiner Meldung.
//! Geprüft wird über die ganze Direktivenliste (`data/asm/directives.json`), jede Schreibweise.
use std::path::PathBuf;
use vc_asm::{assemble, Options, Policy};
use vc_i18n::Lang;

fn daten() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }

/// Meldungen (Code, Text) eines Programms, deutsch und englisch
fn meldungen(zeile: &str, ende: Option<&str>, lang: Lang) -> Vec<(String, String)> {
    let cpu = vc_target::load_cpu(&daten(), "6510").expect("CPU");
    let block = ende.map(|e| format!(" nop\n{e}\n")).unwrap_or_default();
    let src = format!(".org $1000\n{zeile}\n{block}");
    let d = match assemble(&src, &cpu, &Options::new("p.asm", Policy::Warn)) { Ok(o) => o.warnings, Err(d) => d };
    d.iter().map(|d| (d.code.to_string(), d.text_in(lang))).collect()
}

/// Alle Schreibweisen mit dem Blockende
fn direktiven() -> Vec<(String, Option<String>)> {
    let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(daten().join("asm/directives.json")).unwrap()).unwrap();
    let liste = j.as_array().expect("Liste");
    liste.iter().flat_map(|d| {
        let ende = d["end"].as_str().map(String::from);
        std::iter::once(d["name"].clone()).chain(d["aliases"].as_array().unwrap().clone()).map(move |n| (n.as_str().unwrap().to_string(), ende.clone()))
    }).collect()
}

#[test]
fn keine_meldung_mit_leeren_anfuehrungszeichen() {
    let formen = ["", " ,", " 1,", " ,1", " 1,,2", " =", " x =", " f() =", " () = 1", " \"\"", " \"a\",", " x max=", " 0,", " x {", " i = ,i<1,i+=1"];
    let alle = direktiven();
    assert!(alle.len() >= 67, "{}", alle.len());
    let mut funde = vec![];
    for (name, ende) in &alle {
        for f in formen {
            for lang in [Lang::De, Lang::En] {
                for (code, text) in meldungen(&format!("{name}{f}"), ende.as_deref(), lang) {
                    if text.contains("''") || text.contains('⟦') { funde.push(format!("{name}{f}: {code} {text}")); }
                }
            }
        }
    }
    assert!(funde.is_empty(), "{} Funde:\n{}", funde.len(), funde.join("\n"));
}

#[test]
fn fehlendes_argument_nennt_direktive_und_erwartetes() {
    for (zeile, code, erwartet) in [
        (".org", "E202", ".org erwartet eine Adresse"), ("*=", "E202", ".org erwartet eine Adresse"), (".pseudopc", "E202", ".relocate erwartet eine Adresse"), (".run", "E202", ".run erwartet eine Adresse"),
        (".align", "E202", ".align erwartet eine Ausrichtung (Anzahl Bytes)"), (".bank", "E202", ".bank erwartet eine Banknummer"),
        (".if\n.endif", "E202", ".if erwartet eine Bedingung"), (".if 0\n.elseif\n.endif", "E202", ".elseif erwartet eine Bedingung"), (".assert", "E202", ".assert erwartet eine Bedingung"),
        (".repeat\n.endrepeat", "E202", ".repeat erwartet eine Anzahl"), (".const x =", "E202", ".const erwartet einen Wert nach '='"), (".var x =", "E202", ".var erwartet einen Wert nach '='"),
        ("x =", "E202", "nach 'x =' fehlt der Wert"), (".fill 3,", "E202", ".fill: hier fehlt ein Ausdruck (prüfe Kommas und '=')"),
        (".struct\n.endstruct", "E208", ".struct erwartet einen Namen"), (".enum\n.endenum", "E208", ".enum erwartet einen Namen"), (".function () = 1", "E208", ".function erwartet einen Namen"),
        (".encoding \"\"", "E208", ".encoding erwartet einen Namen"), (".incbin \"\"", "E212", ".incbin: der Dateiname ist leer"), (".include \"\"", "E212", ".include: der Dateiname ist leer"),
        ("lda #", "E202", "lda: hier fehlt ein Wert"), ("lda (),y", "E202", "lda: hier fehlt ein Wert"),
        (".error", "E207", ".error ohne Meldungstext"), (".warning", "W200", ".warning ohne Meldungstext"), (".assert 0,", "E207", "Assertion fehlgeschlagen"),
    ] {
        let m = meldungen(zeile, None, Lang::De);
        assert!(m.iter().any(|(c, t)| c == code && t == erwartet), "{zeile:?}: {m:?}");
    }
}
