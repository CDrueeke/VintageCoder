// SPDX-License-Identifier: GPL-3.0-or-later
//! Der Debug-Start übergibt die Argumente des Projekts an VICE (C16: `-model c16`, sonst startet xplus4 als Plus/4).
//! Statt VICE läuft ein Skript, das nur seine Argumente festhält; der Start scheitert danach am fehlenden Monitor.
#![cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[test]
fn c16_debugger_startet_mit_modell() {
    let dir = std::env::temp_dir().join(format!("vc_c16_args_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (skript, liste, prg) = (dir.join("xplus4"), dir.join("args.txt"), dir.join("x.prg"));
    std::fs::write(&skript, format!("#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\n", liste.display())).unwrap();
    std::fs::set_permissions(&skript, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(&prg, [1u8, 0x10, 0, 0]).unwrap();
    let cfg = serde_json::json!({ "targets": [{ "system": "c16", "emulators": [{ "id": "e1", "kind": "xplus4", "path": skript, "standard": true }] }] });
    std::fs::write(dir.join("settings.json"), cfg.to_string()).unwrap();
    std::env::set_var("VC_SETTINGS", dir.join("settings.json"));
    let data = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let extra = vc_ide::launch::project_args(&data, &dir, "c16");
    let spec = vc_ide::debug::LaunchSpec { artifact: prg.to_string_lossy().into_owned(), target: "c16".into(), adapter: "emulator".into(), host: None, password: None, entry: None, extra_args: extra };
    assert!((vc_ide::debug::default_launcher())(&spec).is_err(), "ohne Monitor");
    let args = std::fs::read_to_string(&liste).expect("Skript lief");
    assert!(args.contains("-model\nc16\n"), "{args}");
    let _ = std::fs::remove_dir_all(&dir);
}
