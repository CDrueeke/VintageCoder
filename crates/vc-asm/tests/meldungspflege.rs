// SPDX-License-Identifier: GPL-3.0-or-later
//! Meldungspflege (0.4.0): Q-Befehle heißen in Meldungen LDQ statt LDAQ, ein Name A (Akkumulator) als Operand bekommt eine eigene Meldung statt des
//! irreführenden „unterstützt die Adressierungsart Acc nicht“, und „Sprung zu weit“ weist auf `.branchlong auto` und die langen Sprünge hin. Keine Syntaxänderung.
use std::path::PathBuf;
use vc_asm::{assemble, Options, Policy};
use vc_target::load_cpu;

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn fehler(cpu: &str, src: &str) -> Vec<(String, String, String)> {
    let c = load_cpu(&data(), cpu).unwrap();
    match assemble(&format!(".org $2000\n{src}\n"), &c, &Options::new("t.asm", Policy::Warn)) {
        Err(d) => d.iter().filter(|x| x.is_error()).map(|x| (x.code.to_string(), x.key.to_string(), x.args.iter().map(|(k, v)| format!("{k}={v:?}")).collect::<Vec<_>>().join(","))).collect(),
        Ok(_) => vec![],
    }
}

#[test]
fn q_befehle_heissen_in_meldungen_wie_geschrieben() {
    for (src, name) in [("ldq #1", "LDQ"), ("stq #1", "STQ"), ("adcq #1", "ADCQ"), ("aslq $10,y", "ASLQ"), ("inq #1", "INQ")] {
        let f = fehler("45gs02", src);
        assert!(!f.is_empty(), "{src}: kein Fehler");
        assert!(f[0].2.contains(&format!("\"{name}\"")), "{src}: {:?}", f);
        assert!(!f[0].2.contains("LDAQ") && !f[0].2.contains("STAQ") && !f[0].2.contains("ADCQ\\"), "{src}: {:?}", f);
    }
}

#[test]
fn name_a_als_operand_hat_eine_eigene_meldung() {
    for src in ["a = 5\n lda a", "lda A", "jmp a", "a: nop\n jmp a"] {
        let f = fehler("6510", src);
        let e = f.iter().find(|x| x.0 == "E206").unwrap_or_else(|| panic!("{src}: {f:?}"));
        assert_eq!(e.1, "diag-asm-e206-name-register", "{src}: {f:?}");
    }
    // echte Akkumulator-Formen bleiben gültig
    assert!(fehler("6510", "asl a\n lsr A\n rol a").is_empty());
    // die allgemeine Meldung bleibt für andere Fälle
    assert_eq!(fehler("6510", "sta #1")[0].1, "diag-asm-e206-mode-unsupported");
}

#[test]
fn sprung_zu_weit_meldung_bleibt_e203() {
    let f = fehler("45gs02", "bne weit\n.fill 200\nweit: nop");
    assert_eq!(f.iter().map(|x| (x.0.as_str(), x.1.as_str())).collect::<Vec<_>>(), [("E203", "diag-asm-e203-branch-range")]);
}
