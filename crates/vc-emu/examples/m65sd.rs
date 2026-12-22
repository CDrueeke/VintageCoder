// SPDX-License-Identifier: GPL-3.0-or-later
//! Handprüfung SD-Karte des MEGA65 über Ethernet (siehe docs/handpruefung-mega65-sd.md). Jeder Schritt sendet an das Gerät und läuft nur
//! auf Wort des Inhabers; vorher die SD-Karte sichern. Ohne Schritt oder mit `hilfe` wird nichts gesendet.
//!   cargo run -p vc-emu --example m65sd -- sektor 0 [Schnittstelle]            NUR LESEN: einen Sektor zeigen
//!   cargo run -p vc-emu --example m65sd -- info [Schnittstelle]                NUR LESEN: Partitionen, FAT32, Stammverzeichnis
//!   cargo run -p vc-emu --example m65sd -- planen <datei.d81|d64> [Schnittstelle]  NUR LESEN: was „kopieren“ schreiben würde
//!   cargo run -p vc-emu --example m65sd -- schreibprobe [Schnittstelle]        SCHREIBT einen freien Sektor mit seinem eigenen Inhalt
//!   cargo run -p vc-emu --example m65sd -- kopieren <datei.d81|d64> [Schnittstelle]  SCHREIBT das Abbild auf die Karte, ersetzt nie eine abweichende Datei
//!   cargo run -p vc-emu --example m65sd -- ersetzen <datei.d81|d64> [Schnittstelle]  SCHREIBT über die gleichnamige Datei (Daten im alten Abbild gehen verloren)
//!   cargo run -p vc-emu --example m65sd -- vergleichen <datei.d81|d64> [Schnittstelle]  NUR LESEN: Datei auf der Karte mit der lokalen vergleichen
//!   cargo run -p vc-emu --example m65sd -- einhaengen <NAME.D81|D64> [Schnittstelle]  hängt ein (schreibt nichts auf die Karte), dann BASIC
//!   cargo run -p vc-emu --example m65sd -- basic [Schnittstelle]               zurück ins BASIC
//! Ein vorhandener Ordner der Karte statt der obersten Ebene: `VC_SD_ORDNER=SPIELE/VC` (gilt für planen bis einhaengen).
use std::time::{Duration, Instant};
use vc_emu::fat32::{self, Sektoren};
use vc_emu::m65eth::{self, Lader, UdpStrecke, Zeiten};
use vc_emu::m65sd::{self, SdKarte, D81_LAENGE, SD_ZEITEN};

/// Ordner auf der Karte aus `VC_SD_ORDNER` (leer: oberste Ebene)
fn ordner() -> Vec<String> { m65sd::ordner_aus(&std::env::var("VC_SD_ORDNER").unwrap_or_default()).unwrap_or_else(|e| ende(e)) }

const HILFE: &str = "sektor <n> | info | planen <d81> | schreibprobe | kopieren <d81> | ersetzen <d81> | vergleichen <d81> | einhaengen <NAME.D81|D64> | basic   [Schnittstelle]";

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
    let schritt = a.first().map(String::as_str).unwrap_or("hilfe");
    let mit_wert = matches!(schritt, "sektor" | "planen" | "kopieren" | "ersetzen" | "vergleichen" | "einhaengen");
    if !mit_wert && !matches!(schritt, "info" | "schreibprobe" | "basic") { println!("{HILFE}"); return; }
    let wert = if mit_wert { a.get(1).cloned().unwrap_or_else(|| ende(HILFE)) } else { String::new() };
    // alles Lokale prüfen, bevor etwas gesendet wird
    let sektor: u32 = if schritt == "sektor" { wert.parse().unwrap_or_else(|_| ende(HILFE)) } else { 0 };
    let lokal = matches!(schritt, "planen" | "kopieren" | "ersetzen" | "vergleichen").then(|| abbild(&wert));

    let ifc = a.get(if mit_wert { 2 } else { 1 }).and_then(|s| m65eth::schnittstelle_nummer(s));
    let adr = m65eth::suchen(Duration::from_secs(5), ifc).unwrap_or_else(|e| ende(e));
    println!("Gerät: {adr}");
    let mut lader = Lader::neu(UdpStrecke::neu(adr).unwrap_or_else(|e| ende(e)));
    m65eth::wecken(adr.scope_id()).unwrap_or_else(|e| ende(e));
    lader.sitzung.zeiten = Zeiten { frist: Duration::from_millis(500), versuche: 10, fenster: 8 };
    lader.anpingen().unwrap_or_else(|e| ende(format!("Ping: {e}")));
    println!("ETHLOAD antwortet");

    match schritt {
        "einhaengen" => {
            m65sd::einhaengen(&mut lader.sitzung, &ordner(), &wert.to_uppercase(), 8).unwrap_or_else(|e| ende(e));
            println!("eingehängt");
            m65sd::nach_basic(&mut lader).unwrap_or_else(|e| ende(e));
            println!("zurück im BASIC (auf dem Gerät: DIR)");
            return;
        }
        "basic" => { m65sd::nach_basic(&mut lader).unwrap_or_else(|e| ende(e)); println!("BASIC-Start bestätigt"); return; }
        _ => {}
    }

    lader.sitzung.zeiten = SD_ZEITEN;
    let mut karte = SdKarte::neu(&mut lader.sitzung);
    let beginn = Instant::now();
    if schritt == "sektor" {
        let b = karte.lesen(sektor, 1).unwrap_or_else(|e| ende(e));
        for (i, zeile) in b.chunks(16).enumerate().filter(|(i, _)| *i < 4 || *i >= 26) {
            println!("{:03X}: {}", i * 16, zeile.iter().map(|x| format!("{x:02X}")).collect::<Vec<_>>().join(" "));
        }
        println!("Kartenzustand ${:02X}: Steckplatz {}, SDHC {}", karte.zustand, karte.zustand >> 7, if karte.zustand & 0x10 != 0 { "ja" } else { "NEIN" });
        return;
    }
    let v = fat32::oeffnen(&mut karte).unwrap_or_else(|e| ende(e));
    println!("FAT32 ab Sektor {}, {} Sektoren, {} je Cluster, {} Cluster, FSInfo {:?}", v.start, v.sektoren, v.je_cluster, v.cluster, v.fsinfo);
    match schritt {
        "info" => {
            let mbr = karte.lesen(0, 1).unwrap_or_else(|e| ende(e));
            for p in fat32::partitionen(&mbr).unwrap_or_else(|e| ende(e)) { println!("Partition Typ ${:02X}: ab {}, {} Sektoren", p.typ, p.start, p.sektoren); }
            for e in fat32::verzeichnis(&mut karte, &v).unwrap_or_else(|e| ende(e)) {
                println!("{:12} {:>10}  ${:02X}  {}", e.name, e.groesse, e.attribute, e.lang.unwrap_or_default());
            }
        }
        "planen" => {
            let (name, daten) = lokal.unwrap();
            let p = fat32::planen(&mut karte, &v, &ordner(), &name, daten.len() as u32).unwrap_or_else(|e| ende(e));
            println!("{}: {} Cluster ab {}, Daten ab Sektor {}", if p.neu { "neue Datei" } else { "vorhandene Datei ersetzen (nur abweichende Sektoren)" }, p.cluster, p.erster_cluster, p.daten_sektor);
            if let Some((s, o)) = p.eintrag { println!("außerdem: beide FATs, Verzeichnissektor {s} (Byte {o}), FSInfo"); }
        }
        "schreibprobe" => {
            // ein Sektor in freiem Platz bekommt genau den Inhalt, den er schon hat
            let p = fat32::planen(&mut karte, &v, &ordner(), "VCPROBE.D81", D81_LAENGE as u32).unwrap_or_else(|e| ende(e));
            if !p.neu { ende("VCPROBE.D81 liegt schon auf der Karte; die Probe nimmt nur freien Platz"); }
            let vorher = karte.lesen(p.daten_sektor, 1).unwrap_or_else(|e| ende(e));
            println!("schreibe Sektor {} (frei) mit seinem eigenen Inhalt", p.daten_sektor);
            karte.freigeben(p.daten_sektor, p.daten_sektor);
            karte.schreiben(p.daten_sektor, &vorher).unwrap_or_else(|e| ende(e));
            let nachher = karte.lesen(p.daten_sektor, 1).unwrap_or_else(|e| ende(e));
            println!("{}", if nachher == vorher { "gleich: Schreiben und Zurücklesen in Ordnung" } else { "ABWEICHUNG – nicht weitermachen" });
        }
        "kopieren" | "ersetzen" => {
            let (name, daten) = lokal.unwrap();
            let mut zuletzt = 0;
            let k = m65sd::kopieren(&mut karte, &ordner(), &name, &daten, schritt == "ersetzen", &mut |i, n| { if i * 10 / n > zuletzt { zuletzt = i * 10 / n; println!("{} %", zuletzt * 10); } }).unwrap_or_else(|e| ende(e));
            println!("{name}: {}, {} Sektoren geschrieben, {} unverändert", if k.neu { "neu" } else { "ersetzt" }, k.geschrieben, k.unveraendert);
        }
        "vergleichen" => {
            let (name, daten) = lokal.unwrap();
            let p = fat32::planen(&mut karte, &v, &ordner(), &name, daten.len() as u32).unwrap_or_else(|e| ende(e));
            if p.neu { ende(format!("{name} liegt nicht auf der Karte")); }
            let n = fat32::vergleichen(&mut karte, &p, &daten).unwrap_or_else(|e| ende(e));
            println!("abweichende Sektoren: {n}");
        }
        _ => unreachable!(),
    }
    println!("Dauer: {:.1} s", beginn.elapsed().as_secs_f32());
}
