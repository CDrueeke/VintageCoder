// SPDX-License-Identifier: GPL-3.0-or-later
//! MEGA65 über Ethernet, soweit es sich **ohne Gerät** prüfen lässt: Wegewahl und alles, was vor dem ersten Netzwerkzugriff geschieht.
//! Kein Test hier darf ein Gerät suchen oder wecken: die Testmaschine hat eine Netzwerkschnittstelle, die es nicht gibt.
use std::fs;
use std::path::PathBuf;
use vc_ide::launch;
use vc_ide::mega65net::{self as net, Action, Link};
use vc_ide::settings::{Machine, Settings};

const KEINE_SCHNITTSTELLE: &str = "vc-fehlt0";

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vc-m65net-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d
}

fn machine() -> Machine {
    Machine { id: "m1".into(), name: "MEGA65".into(), kind: "mega65".into(), target: "mega65".into(), link: "eth".into(), eth_iface: KEINE_SCHNITTSTELLE.into(), ..Default::default() }
}

/// Verbindung „Automatisch“ (ein Eintrag je MEGA65): die IDE wählt je Aktion den besten Weg aus dem, was eingerichtet ist
#[test]
fn automatisch_waehlt_je_aktion_den_besten_weg() {
    use vc_ide::mega65net::{debug_schnittstelle, DebugSperre};
    let mut m = Machine { kind: "mega65".into(), link: "auto".into(), ..Default::default() };
    // nichts eingerichtet: USB (mit der Meldung, dass die Schnittstelle fehlt)
    for a in [Action::Start, Action::Copy, Action::Debug] { assert_eq!(m.link_for(a), Link::Usb); }
    assert_eq!(m.wege(), vec![Link::Usb]);
    // nur USB
    m.device = "/dev/cu.test".into();
    for a in [Action::Start, Action::Copy, Action::Debug] { assert_eq!(m.link_for(a), Link::Usb); }
    assert_eq!(m.wege(), vec![Link::Usb]);
    // beides: Starten und Disketten über Ethernet, Debuggen über USB
    m.eth_on = true;
    assert_eq!((m.link_for(Action::Start), m.link_for(Action::Copy), m.link_for(Action::Debug)), (Link::Eth, Link::Eth, Link::Usb));
    assert_eq!(m.wege(), vec![Link::Usb, Link::Eth]);
    // nur Ethernet: Debuggen meldet, dass es nur über USB geht
    m.device.clear();
    assert_eq!((m.link_for(Action::Start), m.link_for(Action::Debug)), (Link::Eth, Link::Eth));
    assert_eq!(m.wege(), vec![Link::Eth]);
    assert!(matches!(debug_schnittstelle(&m), Err(DebugSperre::NurUsb)));
    // eine eigene Wahl je Aktion geht vor
    m.link_start = "usb".into();
    assert_eq!(m.link_for(Action::Start), Link::Usb);
}

#[test]
fn verbindung_je_aktion_ueberschreibt_den_standard() {
    let mut m = Machine { kind: "mega65".into(), ..Default::default() };
    assert_eq!(m.link_default(), Link::Usb, "ohne Angabe: USB wie bisher");
    for a in [Action::Start, Action::Copy, Action::Debug] { assert_eq!(m.link_for(a), Link::Usb); }
    m.link = "eth".into();
    for a in [Action::Start, Action::Copy, Action::Debug] { assert_eq!(m.link_for(a), Link::Eth); }
    m.link_debug = "usb".into();
    assert_eq!(m.link_for(Action::Debug), Link::Usb);
    assert_eq!(m.link_for(Action::Start), Link::Eth);
    m.link = "usb".into(); m.link_copy = "eth".into();
    assert_eq!((m.link_for(Action::Start), m.link_for(Action::Copy)), (Link::Usb, Link::Eth));
    m.link_start = "unsinn".into();
    assert_eq!(m.link_for(Action::Start), Link::Usb, "unbekannter Wert: Standard");
}

#[test]
fn einstellungen_alt_und_neu() {
    // alte Datei ohne die neuen Felder lädt; leere Felder werden nicht geschrieben
    let s: Settings = serde_json::from_str(r#"{"machines":[{"id":"m1","kind":"mega65","device":"/dev/cu.usbserial-1"}]}"#).unwrap();
    assert_eq!(s.machines[0].link_default(), Link::Usb);
    assert!(!s.machines[0].sd_overwrite, "Vorgabe: nachfragen");
    let t = serde_json::to_string(&s).unwrap();
    assert!(!t.contains("eth_iface") && !t.contains("link_start"), "{t}");
    let mut m = machine(); m.link_copy = "eth".into(); m.sd_overwrite = true;
    let s = Settings { machines: vec![m.clone()], ..Default::default() };
    let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back.machines[0], m);
}

/// Bis 0.4.x gab es je MEGA65 die Felder `etherload` und `ftp_tool` (Weg über Fremdwerkzeuge). Solche Dateien laden weiter, die beiden
/// Felder werden übergangen und beim Speichern nicht mehr geschrieben; alles andere bleibt, auch der Ordner auf der SD-Karte.
#[test]
fn einstellungen_mit_feldern_der_fremdwerkzeuge_laden_weiter() {
    let alt = r#"{"machines":[{"id":"m1","name":"Meiner","kind":"mega65","link":"eth","eth_iface":"en7","sd_overwrite":true,
        "etherload":"/opt/x/etherload","ftp_tool":"/opt/x/mega65_ftp","sd_dir":"VintageCoder"}]}"#;
    let s: Settings = serde_json::from_str(alt).unwrap();
    let m = &s.machines[0];
    assert_eq!((m.id.as_str(), m.name.as_str(), m.link_default(), m.eth_iface.as_str(), m.sd_overwrite), ("m1", "Meiner", Link::Eth, "en7", true));
    let neu = serde_json::to_string(&s).unwrap();
    for feld in ["etherload", "ftp_tool"] { assert!(!neu.contains(feld), "{feld}: {neu}"); }
    assert_eq!(m.sd_dir, "VintageCoder");
    assert!(neu.contains(r#""sd_dir":"VintageCoder""#), "{neu}");
}

/// Alles läuft über die eigene Umsetzung: ohne passende Schnittstelle melden Starten, Kopieren, Einhängen und Verbindungstest genau das
#[test]
fn jede_aktion_nimmt_die_eigene_umsetzung() {
    let d = dir("eigen-weg");
    let prg = d.join("a.prg"); fs::write(&prg, [1, 0x20, 0, 0]).unwrap();
    let img = d.join("demo.d81"); fs::write(&img, vec![0u8; 819_200]).unwrap();
    let m = machine();
    let fehlt = |e: String| assert!(e.contains(KEINE_SCHNITTSTELLE), "{e}");
    fehlt(net::start(&m, &prg).unwrap_err());
    fehlt(launch::run_on_machine(&m, &prg, "mega65").unwrap_err());
    fehlt(net::copy(&m, &img).unwrap_err());
    fehlt(net::copy_and_mount(&m, &img).unwrap_err());
    fehlt(net::mount(&m, "/demo.d81").unwrap_err());
    fehlt(net::test(&m).unwrap_err());
    fehlt(vc_ide::settings::test_machine(&m).unwrap_err());
    fehlt(launch::run_disk_on_machine(&m, &img, &prg, "mega65", None, None).unwrap_err().to_string());
    // falsches Zielsystem
    assert!(launch::run_on_machine(&m, &prg, "c64").is_err());
    // nur das Starten über USB: der Monitor wird versucht und scheitert ohne serielle Schnittstelle
    let mut u = m.clone(); u.link_start = "usb".into();
    let e = launch::run_on_machine(&u, &prg, "mega65").unwrap_err();
    assert!(e.contains("Schnittstelle") && !e.contains(KEINE_SCHNITTSTELLE), "{e}");
}

#[test]
fn diskette_wird_geprueft_bevor_etwas_gesendet_wird() {
    let d = dir("eigen");
    let img = d.join("demo.d81"); fs::write(&img, [0]).unwrap();
    let mut m = machine();
    assert!(net::copy(&m, &img).unwrap_err().contains("819200"));
    assert!(net::copy_and_mount(&m, &img).unwrap_err().contains("819200"));
    assert!(net::copy(&m, &d.join("fehlt.d81")).unwrap_err().contains("nicht gefunden"));
    // MEGA65.D81 gehört zum System: nie ersetzen, auch nicht bestätigt oder ohne Rückfrage
    let sys = d.join("mega65.d81"); fs::write(&sys, vec![0u8; 819_200]).unwrap();
    for (ohne_frage, ja) in [(false, Some("mega65.d81")), (true, None)] {
        let mut ma = m.clone(); ma.sd_overwrite = ohne_frage;
        let e = net::copy_and_mount_confirmed(&ma, &sys, ja).unwrap_err().to_string();
        assert!(e.contains("MEGA65.D81") && e.contains("System"), "{e}");
    }
    assert!(net::copy(&m, &sys).unwrap_err().contains("System"));
    // ein Ordner, den der MEGA65 nicht finden kann (kein 8.3-Name), fällt vor jeder Übertragung auf
    let gut = d.join("gut.d81"); fs::write(&gut, vec![0u8; 819_200]).unwrap();
    let mut mo = m.clone(); mo.sd_dir = "VintageCoder".into();
    for e in [net::copy(&mo, &gut).unwrap_err(), net::diskette_moeglich(&mo, &gut).unwrap_err(), net::mount(&m, "/VintageCoder/demo.d81").unwrap_err()] { assert!(e.contains("8.3") && e.contains("VintageCoder"), "{e}"); }
    mo.sd_dir = "/spiele/vc/".into();
    assert!(net::diskette_moeglich(&mo, &gut).is_ok());
    m.link = "usb".into();
    assert!(net::copy(&m, &img).unwrap_err().contains("Ethernet"), "USB-Kopieren ist zurückgestellt");
    assert!(net::start_disk(&m, &img, &d.join("fehlt.prg"), None, None).unwrap_err().to_string().contains("nicht gefunden"));
    assert!(!launch::machine_runs_disks(&m));
    assert!(launch::run_disk_on_machine(&m, &img, &d.join("fehlt.prg"), "mega65", None, None).is_err());
    m.kind = "ultimate64".into();
    assert!(net::copy_and_mount(&m, &img).is_err());
}

#[test]
fn debuggen_nimmt_ohne_eigene_wahl_das_usb_geraet() {
    let mut m = Machine { kind: "mega65".into(), link: "eth".into(), ..Default::default() };
    assert_eq!(m.link_for(Action::Debug), Link::Eth, "ohne USB-Gerät bleibt der Hinweis");
    m.device = "/dev/cu.usbserial-test".into();
    assert_eq!((m.link_for(Action::Start), m.link_for(Action::Copy), m.link_for(Action::Debug)), (Link::Eth, Link::Eth, Link::Usb));
    m.link_debug = "eth".into();
    assert_eq!(m.link_for(Action::Debug), Link::Eth, "eine eigene Wahl gilt");
}

#[test]
fn f5_auf_der_maschine_nimmt_die_startdiskette_mit_oder_warnt() {
    let d = dir("f5disk");
    fs::create_dir_all(d.join("build")).unwrap();
    let prg = d.join("build/a.prg"); fs::write(&prg, [1, 0x20, 0]).unwrap();
    let projekt = |format: &str, laenge: usize| {
        fs::write(d.join("t.vcprj"), format!(r#"{{"format":1,"project":{{"name":"t"}},"targets":[{{"id":"mega65","system":"mega65"}}],"disk":{{"format":"{format}","file":"build/x.{format}"}}}}"#)).unwrap();
        fs::write(d.join(format!("build/x.{format}")), vec![0u8; laenge]).unwrap();
    };
    let h = launch::Herkunft { rel: "a.asm", disk_neu: true };
    let m = machine();
    let plan = |m: &Machine| launch::start_plan(m, &prg, "mega65", h);

    // anderes Format oder falsche Länge: nur das Programm, mit Grund
    for (format, laenge, grund) in [("atr", 1, "D81"), ("d81", 1, "819200"), ("d64", 1, "D64")] {
        projekt(format, laenge);
        let p = plan(&m);
        assert!(p.disketten.is_none() && p.hinweise.len() == 1 && p.hinweise[0].contains(grund), "{format}: {p:?}");
    }

    // D64 und D81 in passender Länge gehen mit
    for (format, laenge) in [("d64", 174_848), ("d81", 819_200)] {
        projekt(format, laenge);
        let p = plan(&m);
        assert!(p.hinweise.is_empty() && p.disketten.as_ref().is_some_and(|(a, n)| a.ends_with(format!("build/x.{format}")) && n.is_none()), "{format}: {p:?}");
    }
    // und F5 nimmt dann wirklich den Diskettenweg bis zum Netzwerk
    let e = launch::start_auf_maschine(&m, &prg, "mega65", h, None).unwrap_err().to_string();
    assert!(e.contains(KEINE_SCHNITTSTELLE), "{e}");

    // Kopieren nicht über Ethernet: nur das Programm
    let mut nur_start = m.clone(); nur_start.link_copy = "usb".into();
    let p = plan(&nur_start);
    assert!(p.disketten.is_none() && p.hinweise.len() == 1 && p.hinweise[0].contains("build/x.d81"), "{p:?}");

    // Projekteinstellung „Laufwerk 9“ (dev#108): nichts fällt still weg
    fs::write(d.join("t.vcprj"), r#"{"format":1,"project":{"name":"t"},"targets":[{"id":"mega65","system":"mega65"}],"disk":{"format":"d81","file":"build/x.d81"},
        "disks":[{"format":"d81","file":"build/y.d81","drive":9},{"format":"d81","file":"build/z.d81","drive":10}]}"#).unwrap();
    fs::write(d.join("build/y.d81"), vec![1u8; 819_200]).unwrap();
    let p = plan(&m);
    assert!(p.disketten.as_ref().is_some_and(|(_, n)| n.as_ref().is_some_and(|n| n.ends_with("build/y.d81"))), "{p:?}");
    assert!(p.hinweise.len() == 1 && p.hinweise[0].contains("build/z.d81"), "{p:?}");
    // kann das Abbild nicht mitgehen, steht der Grund da
    fs::write(d.join("build/y.d81"), [0]).unwrap();
    let p = plan(&m);
    assert!(p.disketten.as_ref().is_some_and(|(_, n)| n.is_none()), "{p:?}");
    assert!(p.hinweise.len() == 2 && p.hinweise.iter().any(|w| w.contains("build/y.d81") && w.contains("819200")), "{p:?}");
    // ohne Startdiskette auch keine weiteren
    let p = plan(&nur_start);
    assert!(p.hinweise.len() == 2 && p.hinweise[1].contains("keine Startdiskette"), "{p:?}");
}

/// Was sich für Laufwerk 9 ohne Gerät prüfen lässt (eigene Übertragung)
#[test]
fn laufwerk_9_wird_vor_dem_senden_geprueft() {
    let d = dir("lw9");
    let (acht, neun) = (d.join("acht.d81"), d.join("neun.d81"));
    fs::write(&acht, vec![0; 819_200]).unwrap(); fs::write(&neun, vec![1; 819_200]).unwrap();
    let m = machine();
    assert_eq!(net::zweite_moeglich(&m, &acht, &neun), Ok(()));
    fs::write(&neun, [0]).unwrap();
    assert!(net::zweite_moeglich(&m, &acht, &neun).is_err(), "falsche Länge");
    fs::create_dir_all(d.join("b")).unwrap(); fs::write(d.join("b/acht.d81"), vec![2; 819_200]).unwrap();
    let e = net::zweite_moeglich(&m, &acht, &d.join("b/acht.d81")).unwrap_err();
    assert!(e.contains("ACHT.D81"), "gleicher Name auf der Karte: {e}");
    fs::write(d.join("mega65.d81"), vec![0; 819_200]).unwrap();
    assert!(net::zweite_moeglich(&m, &acht, &d.join("mega65.d81")).is_err(), "Systemabbild");
}

#[test]
fn f6_nimmt_nie_still_ein_anderes_ziel() {
    use vc_ide::mega65net::{debug_schnittstelle, DebugSperre};
    let mut m = machine();
    // nur USB, keine Schnittstelle: Fehler mit Grund
    m.link = "usb".into(); m.device.clear();
    assert!(matches!(debug_schnittstelle(&m), Err(DebugSperre::Angaben(t)) if !t.is_empty()));
    // nur Ethernet: F6 geht nicht
    m.link = "eth".into();
    assert_eq!(debug_schnittstelle(&m), Err(DebugSperre::NurUsb));
    // nur USB, und beides zusammen: über die serielle Schnittstelle
    for link in ["usb", "eth"] {
        m.link = link.into(); m.device = "/dev/cu.test".into();
        assert_eq!(debug_schnittstelle(&m).unwrap(), "serial:/dev/cu.test", "{link}");
    }
}

#[test]
fn ueber_usb_wird_kein_abbild_wie_ein_programm_geladen() {
    let d = std::env::temp_dir().join(format!("vc-usb-d81-{}", std::process::id())); std::fs::create_dir_all(&d).unwrap();
    let abbild = d.join("x.d81"); std::fs::write(&abbild, [0u8; 16]).unwrap();
    let mut m = machine(); m.link = "usb".into(); m.device = "/dev/cu.gibt-es-nicht".into();
    let e = vc_ide::launch::run_on_machine(&m, &abbild, "mega65").unwrap_err();
    assert_eq!(e, vc_i18n::t!("launch-eine-diskette-laesst-sich-nur-ueber").to_string());
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn d64_und_abgeschaltete_usb_disketten() {
    use vc_ide::mega65usb;
    let d = dir("d64");
    let img = d.join("demo.d64"); fs::write(&img, vec![0u8; 174_848]).unwrap();
    let kurz = d.join("kurz.d64"); fs::write(&kurz, [0]).unwrap();
    assert!(net::diskette_moeglich(&machine(), &img).is_ok());
    assert!(net::diskette_moeglich(&machine(), &kurz).is_err());
    assert!(net::diskette_moeglich(&machine(), &d.join("demo.g64")).is_err());

    // USB: ohne die Umgebungsvariable bleibt alles wie bisher, es wird keine Schnittstelle geöffnet
    let mut u = machine(); u.link = "usb".into(); u.device = d.join("keine-schnittstelle").to_string_lossy().into_owned();
    assert!(!mega65usb::freigegeben(), "Test erwartet VC_M65_USB_DISK nicht gesetzt");
    assert!(!launch::machine_runs_disks(&u));
    let prg = d.join("demo.prg"); fs::write(&prg, [1, 0x20, 0x60]).unwrap();
    let meldung = launch::run_on_machine(&u, &img, "mega65").unwrap_err();
    assert!(meldung.contains("Ethernet"), "{meldung}");
    assert!(launch::run_disk_on_machine(&u, &img, &prg, "mega65", None, None).is_err());
    assert!(mega65usb::diskette(&u, &img, None, None, None).is_err());
    // die Prüfungen ohne Gerät gelten für USB genauso
    assert!(mega65usb::diskette_moeglich(&u, &img).is_ok());
    assert!(mega65usb::diskette_moeglich(&u, &kurz).is_err());
}
