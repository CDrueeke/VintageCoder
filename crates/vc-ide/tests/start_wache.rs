// SPDX-License-Identifier: GPL-3.0-or-later
//! dev#132: Auch der mit „Starten“ geöffnete Emulator endet mit der Anwendung, wenn dabei kein Destruktor läuft (hartes Ende), samt seiner Kette von Startskripten.
//! Ein Hilfsprozess (dieses Testprogramm selbst) meldet einen Platzhalter als laufenden Emulator an und endet auf die jeweilige Art.
#![cfg(unix)]
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Läuft der Prozess noch (ein Zombie zählt nicht)?
fn lebt(pid: &str) -> bool {
    let o = Command::new("ps").args(["-o", "stat=", "-p", pid]).output().unwrap();
    let s = String::from_utf8_lossy(&o.stdout);
    !s.trim().is_empty() && !s.trim().starts_with('Z')
}

/// Nur im Hilfsprozess
#[test]
fn hilfsprozess() {
    let (Ok(art), Ok(datei)) = (std::env::var("VC_WACHE_ART"), std::env::var("VC_WACHE_DATEI")) else { return };
    // wie VICE unter macOS: ein Skript startet das eigentliche Programm als Kindprozess
    let mut cmd = Command::new("sh");
    cmd.args(["-c", "sleep 60 & echo $! > \"$0\"; wait", &datei]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    vc_ide::launch::adopt(vc_ide::launch::isolate(&mut cmd).spawn().unwrap());
    let ende = Instant::now() + Duration::from_secs(10);
    while std::fs::read_to_string(&datei).map_or(true, |s| !s.ends_with('\n')) { assert!(Instant::now() < ende); std::thread::sleep(Duration::from_millis(20)); }
    match art.as_str() {
        "exit" => std::process::exit(0),
        _ => std::process::abort(),
    }
}

#[test]
fn start_emulator_endet_bei_hartem_ende_der_anwendung() {
    for art in ["exit", "absturz"] {
        let datei = std::env::temp_dir().join(format!("vc-start-wache-{art}-{}", std::process::id()));
        let _ = std::fs::remove_file(&datei);
        Command::new(std::env::current_exe().unwrap()).args(["hilfsprozess", "--exact", "--nocapture"]).env("VC_WACHE_ART", art).env("VC_WACHE_DATEI", &datei)
            .stdout(Stdio::null()).stderr(Stdio::null()).status().unwrap();
        let pid = std::fs::read_to_string(&datei).expect("Platzhalter gestartet").trim().to_string();
        let ende = Instant::now() + Duration::from_secs(5);
        while lebt(&pid) && Instant::now() < ende { std::thread::sleep(Duration::from_millis(50)); }
        let uebrig = lebt(&pid);
        if uebrig { let _ = Command::new("kill").args(["-KILL", &pid]).status(); }     // nur der eigene Platzhalter
        let _ = std::fs::remove_file(&datei);
        assert!(!uebrig, "{art}: der Start-Emulator läuft weiter");
    }
}
