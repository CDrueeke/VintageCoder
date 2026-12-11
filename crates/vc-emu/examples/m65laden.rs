// SPDX-License-Identifier: GPL-3.0-or-later
//! Handprüfung MEGA65 über Ethernet, Schritte 2 bis 4 (siehe docs/handpruefung-mega65-ethernet.md). Jeder Schritt sendet etwas an das Gerät
//! und läuft nur auf Wort des Inhabers.
//!   cargo run -p vc-emu --example m65laden -- ping [Schnittstelle]            weckt das Gerät (Weckpaket) und schickt den Echo-Ethlet
//!   cargo run -p vc-emu --example m65laden -- ping-ohne-wecken [Schnittstelle]  nur der Echo-Ethlet (ETHLOAD läuft schon)
//!   cargo run -p vc-emu --example m65laden -- laden <datei.prg> [Schnittstelle]  Programm in den Speicher schreiben, nicht starten
//!   cargo run -p vc-emu --example m65laden -- starten <datei.prg> [Schnittstelle] schreiben und zur SYS-Adresse springen
//!   cargo run -p vc-emu --example m65laden -- run <datei.prg> [Schnittstelle]     schreiben, Kaltstart und RUN (Programme ab $2001)
use std::time::Duration;
use vc_emu::m65eth::{self, Lader, UdpStrecke, Zeiten};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let Some(modus) = a.get(1).map(String::as_str) else { eprintln!("ping | ping-ohne-wecken | laden <prg> | starten <prg> | run <prg>  [Schnittstelle]"); std::process::exit(1) };
    let (datei, rest) = if matches!(modus, "laden" | "starten" | "run") { (a.get(2).cloned(), 3) } else { (None, 2) };
    let ifc = a.get(rest).and_then(|s| m65eth::schnittstelle_nummer(s));
    let adr = match m65eth::suchen(Duration::from_secs(5), ifc) { Ok(x) => x, Err(e) => { println!("FEHLER {e}"); std::process::exit(2) } };
    println!("Gerät: {adr}");
    let mut lader = Lader::neu(UdpStrecke::neu(adr).unwrap_or_else(|e| { println!("FEHLER {e}"); std::process::exit(2) }));
    if modus != "ping-ohne-wecken" { m65eth::wecken(adr.scope_id()).unwrap_or_else(|e| { println!("FEHLER {e}"); std::process::exit(2) }); println!("Weckpaket gesendet"); }
    lader.sitzung.zeiten = Zeiten { frist: Duration::from_millis(500), versuche: 10, fenster: 8 };
    if let Err(e) = lader.anpingen() { println!("FEHLER Ping: {e}"); std::process::exit(3); }
    println!("Echo-Ethlet beantwortet");
    lader.sitzung.zeiten = Zeiten::default();
    if let Some(d) = datei {
        let prg = std::fs::read(&d).unwrap_or_else(|e| { println!("FEHLER {d}: {e}"); std::process::exit(2) });
        let adr = lader.prg_laden(&prg).unwrap_or_else(|e| { println!("FEHLER Laden: {e}"); std::process::exit(3) });
        println!("Programm geschrieben ab ${adr:04X} ({} Byte)", prg.len() - 2);
        if modus == "run" {
            if adr != m65eth::ethlet::BASIC65_START { println!("Ladeadresse ist nicht $2001: nicht gestartet"); }
            else { lader.basicstart(adr + (prg.len() - 2) as u16, true).unwrap_or_else(|e| { println!("FEHLER BASIC-Start: {e}"); std::process::exit(3) }); println!("BASIC-Start bestätigt (Kaltstart, dann RUN)"); }
        }
        if modus == "starten" {
            match m65eth::sys_ziel(&prg) { Some(z) => { lader.springen(z).unwrap_or_else(|e| { println!("FEHLER Sprung: {e}"); std::process::exit(3) }); println!("Sprung nach ${z:04X} bestätigt"); } None => println!("keine SYS-Zeile gefunden: nicht gestartet") }
        }
    }
}
