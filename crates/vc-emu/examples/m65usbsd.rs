// SPDX-License-Identifier: GPL-3.0-or-later
//! Handprüfung SD-Karte des MEGA65 über USB (siehe docs/handpruefung-mega65-d64-usb.md). Jeder Schritt außer `hilfe` sendet an das Gerät
//! (Hilfsprogramm nach $1800, `SYS`) und läuft nur auf Wort des Inhabers; vorher die SD-Karte sichern. Das Gerät steht dafür in BASIC 65
//! am READY-Prompt.
//!   cargo run -p vc-emu --example m65usbsd -- <Schnittstelle> sektor <n>            NUR LESEN: einen Sektor zeigen
//!   … <Schnittstelle> info                        NUR LESEN: Partitionen, FAT32, Stammverzeichnis
//!   … <Schnittstelle> planen <datei.d81|d64>      NUR LESEN: was „kopieren“ schreiben würde
//!   … <Schnittstelle> schreibprobe                SCHREIBT einen freien Sektor mit seinem eigenen Inhalt
//!   … <Schnittstelle> kopieren <datei>            SCHREIBT das Abbild auf die Karte, ersetzt nie eine abweichende Datei
//!   … <Schnittstelle> ersetzen <datei>            SCHREIBT über die gleichnamige Datei (Daten im alten Abbild gehen verloren)
//!   … <Schnittstelle> vergleichen <datei>         NUR LESEN: Datei auf der Karte mit der lokalen vergleichen
//!   … <Schnittstelle> einhaengen <NAME.D81>       hängt ein (schreibt nichts auf die Karte)
//!
//! Ein vorhandener Ordner der Karte statt der obersten Ebene: `VC_SD_ORDNER=SPIELE/VC` (gilt für planen bis einhaengen).
//!
//! <Schnittstelle> wie in den Einstellungen: /dev/cu.usbserial-…, COM5; für Xemu `unix:/pfad` (Xemu mit `-uartmon /pfad`).
use std::time::Instant;
use vc_emu::fat32::{self, Sektoren};
use vc_emu::m65sd;
use vc_emu::m65usbsd::{Fristen, UsbKarte};
use vc_emu::Mega65;

/// Ordner auf der Karte aus `VC_SD_ORDNER` (leer: oberste Ebene)
fn ordner() -> Vec<String> { m65sd::ordner_aus(&std::env::var("VC_SD_ORDNER").unwrap_or_default()).unwrap_or_else(|e| ende(e)) }

const HILFE: &str = "<Schnittstelle> sektor <n> | info | planen <d81|d64> | schreibprobe | kopieren <d81|d64> | ersetzen <d81|d64> | vergleichen <d81|d64> | einhaengen <NAME>";

fn ende(text: impl std::fmt::Display) -> ! { println!("FEHLER {text}"); std::process::exit(2) }

fn abbild(pfad: &str) -> (String, Vec<u8>) {
    let daten = std::fs::read(pfad).unwrap_or_else(|e| ende(format!("{pfad}: {e}")));
    let datei = std::path::Path::new(pfad).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let name = m65sd::sd_name(&datei);
    m65sd::pruefen(&name, &daten).unwrap_or_else(|e| ende(e));
    println!("Name auf der Karte: {name}");
    (name, daten)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (spec, schritt) = match (a.first(), a.get(1)) { (Some(s), Some(t)) => (s.as_str(), t.as_str()), _ => { println!("{HILFE}"); return; } };
    let mit_wert = matches!(schritt, "sektor" | "planen" | "kopieren" | "ersetzen" | "vergleichen" | "einhaengen");
    if !mit_wert && !matches!(schritt, "info" | "schreibprobe") { println!("{HILFE}"); return; }
    let wert = if mit_wert { a.get(2).cloned().unwrap_or_else(|| ende(HILFE)) } else { String::new() };
    // alles Lokale prüfen, bevor etwas gesendet wird
    let sektor: u32 = if schritt == "sektor" { wert.parse().unwrap_or_else(|_| ende(HILFE)) } else { 0 };
    let lokal = matches!(schritt, "planen" | "kopieren" | "ersetzen" | "vergleichen").then(|| abbild(&wert));

    let mut m = Mega65::connect(spec).unwrap_or_else(|e| ende(e));
    let beginn = Instant::now();
    let mut karte = UsbKarte::starten(&mut m, Fristen::default()).unwrap_or_else(|e| ende(e));
    println!("Hilfsprogramm läuft");
    // Fehler erst nach dem Zurückkehren ins BASIC melden
    let ergebnis = ausfuehren(&mut karte, schritt, &wert, sektor, lokal);
    let zurueck = karte.beenden();
    drop(karte);
    if let Err(e) = ergebnis { ende(e); }
    zurueck.unwrap_or_else(|e| ende(e));
    println!("zurück im BASIC, Dauer: {:.1} s", beginn.elapsed().as_secs_f32());
}

fn ausfuehren(karte: &mut UsbKarte<Mega65>, schritt: &str, wert: &str, sektor: u32, lokal: Option<(String, Vec<u8>)>) -> Result<(), String> {
    if schritt == "einhaengen" {
        karte.einhaengen(&ordner(), &wert.to_uppercase(), 8)?;
        println!("eingehängt (auf dem Gerät: DIR)");
        return Ok(());
    }
    if schritt == "sektor" {
        let b = karte.lesen(sektor, 1)?;
        for (i, zeile) in b.chunks(16).enumerate().filter(|(i, _)| *i < 4 || *i >= 26) {
            println!("{:03X}: {}", i * 16, zeile.iter().map(|x| format!("{x:02X}")).collect::<Vec<_>>().join(" "));
        }
        println!("Kartenzustand ${:02X}: Steckplatz {}, SDHC {}", karte.zustand, karte.zustand >> 7, if karte.zustand & 0x10 != 0 { "ja" } else { "NEIN" });
        return Ok(());
    }
    let v = fat32::oeffnen(karte)?;
    println!("FAT32 ab Sektor {}, {} Sektoren, {} je Cluster, {} Cluster, FSInfo {:?}", v.start, v.sektoren, v.je_cluster, v.cluster, v.fsinfo);
    match schritt {
        "info" => {
            let mbr = karte.lesen(0, 1)?;
            for p in fat32::partitionen(&mbr)? { println!("Partition Typ ${:02X}: ab {}, {} Sektoren", p.typ, p.start, p.sektoren); }
            for e in fat32::verzeichnis(karte, &v)? { println!("{:12} {:>10}  ${:02X}  {}", e.name, e.groesse, e.attribute, e.lang.unwrap_or_default()); }
        }
        "planen" => {
            let (name, daten) = lokal.unwrap();
            let p = fat32::planen(karte, &v, &ordner(), &name, daten.len() as u32)?;
            println!("{}: {} Cluster ab {}, Daten ab Sektor {}", if p.neu { "neue Datei" } else { "vorhandene Datei ersetzen (nur abweichende Sektoren)" }, p.cluster, p.erster_cluster, p.daten_sektor);
            if let Some((s, o)) = p.eintrag { println!("außerdem: beide FATs, Verzeichnissektor {s} (Byte {o}), FSInfo"); }
        }
        "schreibprobe" => {
            // ein Sektor in freiem Platz bekommt genau den Inhalt, den er schon hat
            let p = fat32::planen(karte, &v, &ordner(), "VCPROBE.D81", m65sd::D81_LAENGE as u32)?;
            if !p.neu { return Err("VCPROBE.D81 liegt schon auf der Karte; die Probe nimmt nur freien Platz".into()); }
            let vorher = karte.lesen(p.daten_sektor, 1)?;
            println!("schreibe Sektor {} (frei) mit seinem eigenen Inhalt", p.daten_sektor);
            karte.freigeben(p.daten_sektor, p.daten_sektor);
            karte.schreiben(p.daten_sektor, &vorher)?;
            let nachher = karte.lesen(p.daten_sektor, 1)?;
            println!("{}", if nachher == vorher { "gleich: Schreiben und Zurücklesen in Ordnung" } else { "ABWEICHUNG – nicht weitermachen" });
        }
        "kopieren" | "ersetzen" => {
            let (name, daten) = lokal.unwrap();
            let mut zuletzt = 0;
            let k = m65sd::kopieren(karte, &ordner(), &name, &daten, schritt == "ersetzen", &mut |i, n| { if i * 10 / n > zuletzt { zuletzt = i * 10 / n; println!("{} %", zuletzt * 10); } }).map_err(|e| e.to_string())?;
            println!("{name}: {}, {} Sektoren geschrieben, {} unverändert", if k.neu { "neu" } else { "ersetzt oder gleich" }, k.geschrieben, k.unveraendert);
        }
        "vergleichen" => {
            let (name, daten) = lokal.unwrap();
            let p = fat32::planen(karte, &v, &ordner(), &name, daten.len() as u32)?;
            if p.neu { return Err(format!("{name} liegt nicht auf der Karte")); }
            println!("abweichende Sektoren: {}", fat32::vergleichen(karte, &p, &daten)?);
        }
        _ => unreachable!(),
    }
    Ok(())
}
