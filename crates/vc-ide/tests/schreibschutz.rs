// SPDX-License-Identifier: GPL-3.0-or-later
//! #59: Build in einem schreibgeschützten Projektordner meldet Klartext mit Pfad statt „Keine Berechtigung (os error 13)“.
#![cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use vc_ide::build::{build, Ctx};

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let n = e.file_name(); if n == "build" { continue; }
        if e.path().is_dir() { copy_dir(&e.path(), &to.join(&n)); } else { std::fs::copy(e.path(), to.join(&n)).unwrap(); }
    }
}

#[test]
fn bau_im_schreibgeschuetzten_ordner_meldet_klartext() {
    let dir = std::env::temp_dir().join(format!("vc-ro-bau-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/c64/hello_basic"), &dir);
    let quelle = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).find(|n| n.ends_with(".bas") || n.ends_with(".asm")).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
    let als_root = std::fs::write(dir.join(".x"), b"").is_ok();
    let _ = std::fs::remove_file(dir.join(".x"));
    let r = build(&Ctx { root: &dir, data: &data() }, &quelle, None);
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    if !als_root {
        let e = r.expect_err("Bau im schreibgeschützten Ordner muss scheitern");
        assert!(!e.contains("os error") && e.contains(&dir.display().to_string()), "{e}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
