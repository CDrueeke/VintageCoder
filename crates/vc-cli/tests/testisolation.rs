// SPDX-License-Identifier: GPL-3.0-or-later
//! Wächter: Tests, die `vcc` oder `vc-lsp` als eigenen Prozess starten, müssen ihm `VC_TEST_ISOLATION` mitgeben, sonst liest und schreibt er die echten Benutzerordner.
#[test]
fn gestartete_programme_laufen_isoliert() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut fehlt = vec![];
    for c in std::fs::read_dir(crates).unwrap().flatten() {
        let Ok(tests) = std::fs::read_dir(c.path().join("tests")) else { continue };
        for f in tests.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "rs")) {
            let t = std::fs::read_to_string(&f).unwrap();
            if t.contains(concat!("CARGO_BIN", "_EXE_")) && !t.contains("VC_TEST_ISOLATION") { fehlt.push(f); }
        }
    }
    assert!(fehlt.is_empty(), "ohne VC_TEST_ISOLATION: {fehlt:?}");
}
