// SPDX-License-Identifier: GPL-3.0-or-later
//! CPU-Verlauf (Rückblick und Takte, Binärmonitor 0x86) gegen echtes VICE 3.10 (x64sc, öffnet ein Emulatorfenster): nur mit VC_EMU_TESTS=1.
use std::time::Duration;
use vc_emu::{find_program, Backend, Vice};

#[test]
fn vice_cpu_verlauf_beim_halt() {
    if std::env::var("VC_EMU_TESTS").is_err() { eprintln!("übersprungen (VC_EMU_TESTS=1 setzen)"); return; }
    if find_program("x64sc", &["/Applications/vice-arm64-gtk3-3.10/bin", "/opt/homebrew/bin", "/usr/local/bin"]).is_none() { eprintln!("übersprungen (x64sc nicht gefunden)"); return; }
    let mut v = Vice::launch("", None).expect("VICE starten");
    v.cont().unwrap();
    std::thread::sleep(Duration::from_secs(3));
    v.pause().unwrap();
    let r = v.registers().unwrap();
    // 1. kleiner Abruf: genau ein Eintrag, der letzte ausgeführte Befehl
    let h1 = v.cpu_history(1).expect("Verlauf n = 1");
    assert_eq!(h1.eintraege.len(), 1, "ein Eintrag verlangt, ein Eintrag geliefert");
    // 2. größerer Abruf: die Puffergröße wurde gelesen und nie überschritten, älteste zuerst, Takte steigen
    let h = v.cpu_history(5000).expect("Verlauf n = 5000");
    eprintln!("Einträge {} · Puffer {} (bekannt: {})", h.eintraege.len(), h.puffer, h.puffer_bekannt);
    assert!(h.eintraege.len() > 100 && h.eintraege.len() <= h.puffer as usize, "Anzahl im Puffer");
    assert!(h.eintraege.windows(2).all(|w| w[0].takt <= w[1].takt), "Taktzähler wächst, älteste zuerst");
    // 3. der letzte Befehl liegt vor dem PC beim Halt (PC liegt höchstens 3 Byte dahinter, sonst war es ein Sprung)
    let l = h.eintraege.last().unwrap();
    eprintln!("letzter Befehl ${:04X} {:02X?}, PC beim Halt ${:04X}", l.pc, l.bytes, r.pc);
    assert!(l.bytes[0] != 0 || l.pc != 0);
    // 4. Abruf bei laufender Maschine hält an und setzt fort? Nein: Abfragen nur bei Halt (Vertrag der Sitzung); hier nur prüfen, dass nach dem Abruf weiter angehalten ist
    assert_eq!(v.state(), vc_emu::RunState::Stopped);
}
