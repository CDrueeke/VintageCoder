// SPDX-License-Identifier: GPL-3.0-or-later
//! dev#132: Ein Emulator, den ein Adapter gestartet hat, endet mit der Anwendung, auch wenn dabei kein Destruktor läuft (`app.exit`, Absturz, Abschießen).
//! Ein Hilfsprozess (dieses Testprogramm selbst) startet den Emulator und endet auf die jeweilige Art. Mit echtem VICE (`-console`) und atari800: nur mit VC_EMU_TESTS=1.
#![cfg(unix)]
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use vc_emu::{Atari800, Vice};

fn laeuft(kennung: &str) -> bool { Command::new("pgrep").args(["-f", kennung]).stdout(Stdio::null()).status().is_ok_and(|s| s.success()) }

/// Nur im Hilfsprozess: Emulator starten, „bereit“ melden und auf die verlangte Art enden
#[test]
fn hilfsprozess() {
    let (Ok(emu), Ok(art), Ok(kennung)) = (std::env::var("VC_WACHE_EMU"), std::env::var("VC_WACHE_ART"), std::env::var("VC_WACHE_KENNUNG")) else { return };
    let _emulator: Box<dyn vc_emu::Backend> = match emu.as_str() {
        "vice" => Box::new(Vice::launch_with("x64sc", "", None, &["-console".into(), "-logfile".into(), kennung.clone()]).expect("VICE starten")),
        _ => Box::new(Atari800::launch_bare(None, None, &["-H1".into(), kennung.clone()]).expect("atari800 starten")),
    };
    assert!(laeuft(&kennung), "Emulator ist an seiner Kennung zu erkennen");
    match art.as_str() {
        "exit" => std::process::exit(0),                                   // wie das Ende der Anwendung: ohne Destruktoren
        "absturz" => std::process::abort(),
        _ => { std::fs::write(format!("{kennung}.bereit"), "").unwrap(); std::thread::sleep(Duration::from_secs(60)) }      // wird abgeschossen
    }
}

fn pruefe(emu: &str) {
    if std::env::var("VC_EMU_TESTS").is_err() { eprintln!("übersprungen (VC_EMU_TESTS=1 setzen)"); return; }
    let mut uebrig = vec![];
    for art in ["exit", "absturz", "abschuss"] {
        let kennung = std::env::temp_dir().join(format!("vc-wache-{emu}-{art}-{}", std::process::id())).to_string_lossy().into_owned();
        if emu == "atari800" { std::fs::create_dir_all(&kennung).unwrap(); }
        let mut helfer = Command::new(std::env::current_exe().unwrap()).args(["hilfsprozess", "--exact", "--nocapture"]).env("VC_WACHE_EMU", emu).env("VC_WACHE_ART", art).env("VC_WACHE_KENNUNG", &kennung)
            .stdout(Stdio::null()).stderr(std::fs::File::create(format!("{kennung}.log")).unwrap()).spawn().unwrap();
        if art == "abschuss" {
            let ende = Instant::now() + Duration::from_secs(40);
            while !std::path::Path::new(&format!("{kennung}.bereit")).exists() { assert!(Instant::now() < ende && helfer.try_wait().unwrap().is_none(), "{emu}: Hilfsprozess nicht bereit: {}", std::fs::read_to_string(format!("{kennung}.log")).unwrap_or_default()); std::thread::sleep(Duration::from_millis(50)); }
            helfer.kill().unwrap();
        }
        let status = helfer.wait().unwrap();
        assert!(art != "exit" || status.success(), "{emu}: Hilfsprozess gescheitert: {}", std::fs::read_to_string(format!("{kennung}.log")).unwrap_or_default());
        let ende = Instant::now() + Duration::from_secs(5);
        while laeuft(&kennung) && Instant::now() < ende { std::thread::sleep(Duration::from_millis(50)); }
        if laeuft(&kennung) {
            uebrig.push(art);
            let _ = Command::new("pkill").args(["-KILL", "-f", &kennung]).status();      // nur der eigene, an der Kennung erkannte
        }
        let _ = std::fs::remove_file(format!("{kennung}.bereit")); let _ = std::fs::remove_file(&kennung); let _ = std::fs::remove_dir(&kennung); let _ = std::fs::remove_file(format!("{kennung}.log"));
    }
    assert!(uebrig.is_empty(), "{emu} läuft weiter nach: {uebrig:?}");
}

#[test]
fn vice_endet_mit_der_anwendung() { pruefe("vice") }
#[test]
fn atari800_endet_mit_der_anwendung() { pruefe("atari800") }
