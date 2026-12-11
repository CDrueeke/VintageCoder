// SPDX-License-Identifier: GPL-3.0-or-later
//! MEGA65 über Ethernet (`etherload`, `mega65_ftp`) gegen **Attrappen-Befehle**: Skripte, die ihre Argumente aufzeichnen und eine
//! vorgegebene Ausgabe liefern. Kein Gerät beteiligt – alles hier ist UNGEPRÜFT im Sinne von „nicht am MEGA65 getestet“.
#![cfg(unix)]
use std::fs;
use std::path::{Path, PathBuf};
use vc_ide::launch;
use vc_ide::mega65net::{self as net, Action, Link, Tools};
use vc_ide::settings::{Machine, Settings};

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vc-m65net-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d
}

/// Attrappe: hängt `<Name> <Argumente einzeln in eckigen Klammern>` an `log`, gibt `out` aus, beendet sich mit `code`
fn fake(d: &Path, name: &str, log: &Path, out: &str, code: i32, sleep: u32) -> String {
    let p = d.join(name);
    let script = format!("#!/bin/sh\nprintf '%s' '{name}' >> '{}'\nfor a in \"$@\"; do printf ' [%s]' \"$a\" >> '{}'; done\nprintf '\\n' >> '{}'\n{}echo '{out}'\nexit {code}\n",
        log.display(), log.display(), log.display(), if sleep > 0 { format!("sleep {sleep}\n") } else { String::new() });
    write_script(&p, &script);
    p.to_string_lossy().into_owned()
}

/// Schreibt das Skript in einem **eigenen Prozess**. Schriebe der Testprozess selbst, könnte ein parallel laufender Test genau dann forken und den
/// Schreib-Dateideskriptor bis zu seinem `exec` mitnehmen; das Starten des Skripts scheitert unter Linux dann mit „Text file busy“.
fn write_script(p: &Path, script: &str) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut c = Command::new("/bin/sh").args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "sh"]).arg(p).stdin(Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(script.as_bytes()).unwrap();
    assert!(c.wait().unwrap().success(), "Attrappe {} nicht geschrieben", p.display());
}

fn machine(el: &str, ftp: &str) -> Machine {
    Machine { id: "m1".into(), name: "MEGA65".into(), kind: "mega65".into(), target: "mega65".into(), link: "eth".into(), eth_iface: "en0".into(), etherload: el.into(), ftp_tool: ftp.into(), ..Default::default() }
}

fn lines(log: &Path) -> Vec<String> { fs::read_to_string(log).unwrap_or_default().lines().map(String::from).collect() }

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
fn eingebaute_aufrufzeilen_sind_lesbar_und_als_ungeprueft_gekennzeichnet() {
    let t = Tools::builtin();
    assert_eq!(t.etherload.exe, "etherload");
    assert!(t.etherload.run.contains(&"-r".to_string()));
    assert!(include_str!("../../../data/mega65/tools.json").contains("UNGEPRÜFT"));
}

#[test]
fn einstellungen_alt_und_neu() {
    // alte Datei ohne die neuen Felder lädt; leere Felder werden nicht geschrieben
    let s: Settings = serde_json::from_str(r#"{"machines":[{"id":"m1","kind":"mega65","device":"/dev/cu.usbserial-1"}]}"#).unwrap();
    assert_eq!(s.machines[0].link_default(), Link::Usb);
    let t = serde_json::to_string(&s).unwrap();
    assert!(!t.contains("eth_iface") && !t.contains("link_start"), "{t}");
    let mut m = machine("/x/etherload", "/x/mega65_ftp"); m.link_copy = "eth".into(); m.sd_dir = "vc".into();
    let s = Settings { machines: vec![m.clone()], ..Default::default() };
    let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back.machines[0], m);
}

#[test]
fn start_ruft_etherload_mit_schnittstelle_und_datei() {
    let d = dir("start"); let log = d.join("log");
    let el = fake(&d, "etherload", &log, "geladen", 0, 0);
    let prg = d.join("hallo.prg"); fs::write(&prg, [1, 0x20]).unwrap();
    let mut m = machine(&el, "");
    let r = net::start(&m, &prg).unwrap();
    assert_eq!(lines(&log), vec![format!("etherload [-i] [en0] [-r] [{}]", prg.display())]);
    assert!(r.contains("gestartet") && r.contains(&net::unchecked()) && r.contains("geladen"), "{r}");
    // nur laden, ohne Schnittstelle
    fs::remove_file(&log).unwrap();
    m.run_after = false; m.eth_iface.clear();
    net::start(&m, &prg).unwrap();
    assert_eq!(lines(&log), vec![format!("etherload [{}]", prg.display())]);
}

#[test]
fn start_ueber_launch_nimmt_den_ethernetweg_nur_bei_ethernet() {
    let d = dir("launch"); let log = d.join("log");
    let el = fake(&d, "etherload", &log, "ok", 0, 0);
    let prg = d.join("a.prg"); fs::write(&prg, [1, 0x20, 0, 0]).unwrap();
    let mut m = machine(&el, "");
    let r = launch::run_on_machine(&m, &prg, "mega65").unwrap();
    assert!(r.contains("Ethernet"), "{r}");
    assert_eq!(lines(&log).len(), 1);
    // falsches Zielsystem
    assert!(launch::run_on_machine(&m, &prg, "c64").is_err());
    // nur das Starten über USB: kein Aufruf des Fremdwerkzeugs (der Monitor wird versucht und scheitert ohne Schnittstelle)
    m.link_start = "usb".into();
    let e = launch::run_on_machine(&m, &prg, "mega65").unwrap_err();
    assert!(e.contains("Schnittstelle"), "{e}");
    assert_eq!(lines(&log).len(), 1, "etherload darf nicht erneut laufen");
}

#[test]
fn diskette_kopieren_legt_ordner_an_und_uebertraegt() {
    let d = dir("copy"); let log = d.join("log");
    let ftp = fake(&d, "mega65_ftp", &log, "Transfer fertig", 0, 0);
    let img = d.join("demo.d81"); fs::write(&img, vec![0u8; 16]).unwrap();
    let mut m = machine("", &ftp); m.sd_dir = "/VintageCoder/".into();
    let sd = net::copy(&m, &img).unwrap();
    assert_eq!(sd, "/VintageCoder/demo.d81");
    let l = lines(&log);
    assert_eq!(l.len(), 2, "{l:?}");
    assert_eq!(l[0], "mega65_ftp [-e] [-i] [en0] [-c] [mkdir VintageCoder] [-c] [quit]");
    assert_eq!(l[1], format!("mega65_ftp [-e] [-i] [en0] [-c] [cd VintageCoder] [-c] [lcd {}] [-c] [put demo.d81] [-c] [quit]", d.display()));
    // oberste Ebene: kein mkdir, kein cd
    fs::remove_file(&log).unwrap();
    m.sd_dir.clear();
    assert_eq!(net::copy(&m, &img).unwrap(), "/demo.d81");
    assert_eq!(lines(&log), vec![format!("mega65_ftp [-e] [-i] [en0] [-c] [lcd {}] [-c] [put demo.d81] [-c] [quit]", d.display())]);
}

#[test]
fn kopieren_verweigert_usb_fehlende_datei_und_leerzeichen() {
    let d = dir("refuse"); let log = d.join("log");
    let ftp = fake(&d, "mega65_ftp", &log, "", 0, 0);
    let img = d.join("demo.d81"); fs::write(&img, [0]).unwrap();
    let mut m = machine("", &ftp);
    m.link = "usb".into();
    assert!(net::copy(&m, &img).unwrap_err().contains("Ethernet"), "USB-Kopieren ist zurückgestellt");
    m.link_copy = "eth".into();                       // nur das Kopieren über Ethernet, Standard USB
    assert!(net::copy(&m, &img).is_ok());
    assert!(net::copy(&m, &d.join("fehlt.d81")).unwrap_err().contains("nicht gefunden"));
    let sp = d.join("mein spiel.d81"); fs::write(&sp, [0]).unwrap();
    assert!(net::copy(&m, &sp).unwrap_err().contains("Leerzeichen"));
    m.kind = "ultimate64".into();
    assert!(net::copy(&m, &img).is_err());
    assert_eq!(lines(&log).len(), 1, "nur der eine gültige Aufruf");
}

#[test]
fn kopieren_einbinden_und_von_der_diskette_starten() {
    let d = dir("disk"); let log = d.join("log");
    let el = fake(&d, "etherload", &log, "ok", 0, 0);
    let ftp = fake(&d, "mega65_ftp", &log, "ok", 0, 0);
    let img = d.join("demo.d81"); fs::write(&img, [0]).unwrap();
    let prg = d.join("demo.prg"); fs::write(&prg, [1, 0x20]).unwrap();
    let m = machine(&el, &ftp);
    let r = net::copy_and_mount(&m, &img).unwrap();
    assert!(r.contains("/demo.d81") && r.contains(&net::unchecked()), "{r}");
    let l = lines(&log);
    assert_eq!(l.len(), 2);
    assert!(l[0].starts_with("mega65_ftp") && l[1] == "etherload [-i] [en0] [-m] [/demo.d81]", "{l:?}");
    fs::remove_file(&log).unwrap();
    // Mit Fremdwerkzeugen lässt sich die Karte nicht prüfen: erst fragen, nichts aufrufen
    assert_eq!(launch::run_disk_on_machine(&m, &img, &prg, "mega65", None), Err(net::Fehler::Ungeprueft { name: "demo.d81".into() }));
    assert!(lines(&log).is_empty());
    let r = launch::run_disk_on_machine(&m, &img, &prg, "mega65", Some("demo.d81")).unwrap();
    assert!(r.contains("kopiert, eingebunden"), "{r}");
    let l = lines(&log);
    assert_eq!(l.len(), 2);
    assert_eq!(l[1], format!("etherload [-i] [en0] [-m] [/demo.d81] [-r] [{}]", prg.display()));
    assert!(launch::machine_runs_disks(&m));
    // über USB gibt es das nicht
    let mut u = m.clone(); u.link = "usb".into(); u.link_copy.clear();
    assert!(!launch::machine_runs_disks(&u));
    assert!(launch::run_disk_on_machine(&u, &img, &prg, "mega65", None).is_err());
}

#[test]
fn fehler_der_werkzeuge_kommen_mit_hinweis_und_kennzeichnung() {
    let d = dir("fail"); let log = d.join("log");
    let prg = d.join("a.prg"); fs::write(&prg, [1, 0x20]).unwrap();
    let el = fake(&d, "etherload", &log, "Error: no response from device", 1, 0);
    let e = net::start(&machine(&el, ""), &prg).unwrap_err();
    assert!(e.contains("Code 1") && e.contains("no response") && e.contains("Shift+£") && e.contains(&net::unchecked()), "{e}");
    let el = fake(&d, "etherload", &log, "Network is unreachable", 2, 0);
    let e = net::start(&machine(&el, ""), &prg).unwrap_err();
    assert!(e.contains("Netzwerkschnittstelle"), "{e}");
}

#[test]
fn werkzeug_fehlt_oder_haengt() {
    let d = dir("missing"); let log = d.join("log");
    let prg = d.join("a.prg"); fs::write(&prg, [1, 0x20]).unwrap();
    let e = net::start(&machine("/gibt/es/nicht/etherload", ""), &prg).unwrap_err();
    assert!(e.contains("nicht gefunden"), "{e}");
    // ohne Pfad und ohne Werkzeug im PATH
    let mut t = Tools::builtin(); t.etherload.exe = "vc-gibt-es-bestimmt-nicht".into();
    let e = net::start_with(&t, &machine("", ""), &prg).unwrap_err();
    assert!(e.contains("mega65-tools"), "{e}");
    // hängt: Zeitlimit
    let el = fake(&d, "etherload", &log, "", 0, 5);
    let mut t = Tools::builtin(); t.etherload.timeout_s = 1;
    let t0 = std::time::Instant::now();
    let e = net::start_with(&t, &machine(&el, ""), &prg).unwrap_err();
    assert!(e.contains("keine Antwort innerhalb von 1 s"), "{e}");
    assert!(t0.elapsed().as_secs() < 4);
}

#[test]
fn verbindungstest_ethernet() {
    let d = dir("test"); let log = d.join("log");
    let el = fake(&d, "etherload", &log, "", 0, 0);
    let ftp = fake(&d, "mega65_ftp", &log, "Verzeichnis", 0, 0);
    let m = machine(&el, &ftp);
    let r = net::test(&m).unwrap();
    assert!(r.contains("antwortet") && r.contains(&net::unchecked()), "{r}");
    assert_eq!(lines(&log), vec!["mega65_ftp [-e] [-i] [en0] [-c] [dir] [-c] [quit]".to_string()]);
    // über die Einstellungen: die Standardverbindung entscheidet
    assert!(vc_ide::settings::test_machine(&m).unwrap().contains("Ethernet"));
    let bad = fake(&d, "mega65_ftp", &log, "timeout", 3, 0);
    assert!(net::test(&machine(&el, &bad)).is_err());
}

#[test]
fn diskette_ohne_werkzeuge_prueft_alles_bevor_etwas_gesendet_wird() {
    // Alle Fälle brechen vor dem Netzwerkzugriff ab: kein Test hier darf ein Gerät suchen oder wecken
    let d = dir("eigen");
    let img = d.join("demo.d81"); fs::write(&img, [0]).unwrap();
    let mut m = machine("", "");
    assert!(net::copy(&m, &img).unwrap_err().contains("819200"));
    assert!(net::copy_and_mount(&m, &img).unwrap_err().contains("819200"));
    assert!(net::copy(&m, &d.join("fehlt.d81")).unwrap_err().contains("nicht gefunden"));
    let sys = d.join("mega65.d81"); fs::write(&sys, vec![0u8; 819_200]).unwrap();
    assert!(net::copy(&m, &sys).unwrap_err().contains("System"));
    m.sd_dir = "VintageCoder".into();
    assert!(net::copy(&m, &img).unwrap_err().contains("oberste Ebene"));
    assert!(net::mount(&m, "/ordner/demo.d81").unwrap_err().contains("oberste Ebene"));
    m.sd_dir.clear();
    m.link = "usb".into();
    assert!(net::copy(&m, &img).unwrap_err().contains("Ethernet"));
    assert!(net::start_disk(&m, &img, &d.join("fehlt.prg"), None).unwrap_err().to_string().contains("nicht gefunden"));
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
    let d = dir("f5disk"); let log = d.join("log");
    let el = fake(&d, "etherload", &log, "ok", 0, 0);
    let ftp = fake(&d, "mega65_ftp", &log, "ok", 0, 0);
    fs::create_dir_all(d.join("build")).unwrap();
    let prg = d.join("build/a.prg"); fs::write(&prg, [1, 0x20, 0]).unwrap();
    let projekt = |format: &str| {
        fs::write(d.join("t.vcprj"), format!(r#"{{"format":1,"project":{{"name":"t"}},"targets":[{{"id":"mega65","system":"mega65"}}],"disk":{{"format":"{format}","file":"build/x.{format}"}}}}"#)).unwrap();
        fs::write(d.join(format!("build/x.{format}")), [0]).unwrap();
    };
    let h = launch::Herkunft { rel: "a.asm", disk_neu: true };
    let m = machine(&el, &ftp);

    // anderes Format: nur das Programm, mit Grund
    projekt("d64");
    let (_, warnungen) = launch::start_auf_maschine(&m, &prg, "mega65", h, None).unwrap();
    assert!(warnungen.len() == 1 && warnungen[0].contains("D81"), "{warnungen:?}");
    assert!(lines(&log).iter().all(|l| !l.starts_with("mega65_ftp")), "{:?}", lines(&log));
    fs::remove_file(&log).unwrap();

    // D81: erst Rückfrage (nichts aufgerufen), dann kopieren, einhängen, starten
    projekt("d81");
    assert_eq!(launch::start_auf_maschine(&m, &prg, "mega65", h, None), Err(net::Fehler::Ungeprueft { name: "x.d81".into() }));
    assert!(lines(&log).is_empty());
    let (_, warnungen) = launch::start_auf_maschine(&m, &prg, "mega65", h, Some("x.d81")).unwrap();
    assert!(warnungen.is_empty());
    let l = lines(&log);
    assert!(l.len() == 2 && l[0].starts_with("mega65_ftp") && l[1].contains("[-m] [/x.d81] [-r]"), "{l:?}");
    fs::remove_file(&log).unwrap();

    // Kopieren nicht über Ethernet: nur das Programm
    let mut nur_start = m.clone(); nur_start.link_copy = "usb".into();
    let (_, warnungen) = launch::start_auf_maschine(&nur_start, &prg, "mega65", h, None).unwrap();
    assert!(warnungen.len() == 1 && warnungen[0].contains("build/x.d81"), "{warnungen:?}");
    assert_eq!(lines(&log).len(), 1);
}

#[test]
fn f6_nimmt_nie_still_ein_anderes_ziel() {
    use vc_ide::mega65net::{debug_schnittstelle, DebugSperre};
    let mut m = machine("", "");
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
    let mut m = machine("", ""); m.link = "usb".into(); m.device = "/dev/cu.gibt-es-nicht".into();
    let e = vc_ide::launch::run_on_machine(&m, &abbild, "mega65").unwrap_err();
    assert_eq!(e, vc_i18n::t!("launch-eine-diskette-laesst-sich-nur-ueber").to_string());
    std::fs::remove_dir_all(&d).ok();
}
