// SPDX-License-Identifier: GPL-3.0-or-later
//! Schreibschutz eines Projektordners (#59): Build schreibt nach `build/`, Speichern in die Quelldateien. Ob das geht, zeigt nur ein
//! echter Schreibversuch zuverlässig (root-eigene Ordner wie `/usr/share/vintagecoder/examples`, Windows „Programme“, schreibgeschützte
//! Mounts, macOS-App-Pakete); Dateirechte oder das Nur-Lesen-Attribut allein täuschen (zum Beispiel unter Windows oder als root).
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

static ZAEHLER: AtomicU32 = AtomicU32::new(0);

/// Lässt sich in `dir` eine Datei anlegen? Probedatei anlegen und wieder entfernen; ein fehlender Ordner gilt als nicht schreibbar.
pub fn ordner_schreibbar(dir: &Path) -> bool {
    if !dir.is_dir() { return false; }
    let probe = dir.join(format!(".vc-schreibtest-{}-{}", std::process::id(), ZAEHLER.fetch_add(1, Ordering::Relaxed)));
    match std::fs::OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(f) => { drop(f); let _ = std::fs::remove_file(&probe); true }
        Err(_) => false,
    }
}

/// Zusätzliche Pfadheuristik: Programmpaket unter macOS (`….app/Contents/`); gilt auch dann, wenn der Schreibversuch (zum Beispiel als Administrator) gelänge
pub fn pfad_im_programmpaket(p: &Path) -> bool { p.to_string_lossy().replace('\\', "/").contains(".app/Contents/") }

/// Ist das Projekt schreibgeschützt? Der Projektordner und, falls vorhanden, `build/` müssen schreibbar sein; liegt noch kein `build/` vor,
/// reicht der Projektordner (dort wird es beim Build angelegt).
pub fn projekt_schreibgeschuetzt(root: &Path) -> bool {
    if pfad_im_programmpaket(root) { return true; }
    if !ordner_schreibbar(root) { return true; }
    let b = root.join("build");
    b.is_dir() && !ordner_schreibbar(&b)
}

/// Klartext für einen Schreibfehler im Projekt: ist das Projekt (oder der Ordner von `datei`) nicht schreibbar, kommt die verständliche Meldung
/// (mit Pfad und Hinweis auf die Kopie), sonst `None` (der ursprüngliche Fehler bleibt)
pub fn schreibfehler_klartext(root: &Path, datei: &Path) -> Option<String> {
    let ordner = datei.parent().filter(|d| d.is_dir()).unwrap_or(root);
    if ordner_schreibbar(ordner) && !projekt_schreibgeschuetzt(root) { return None; }
    Some(vc_i18n::t!("schreibschutz-klartext", path = root.display().to_string()).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(n: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("vc-schreibschutz-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    #[test] fn schreibbarer_ordner_und_keine_probedatei_bleibt() {
        let d = tmp("ok");
        assert!(ordner_schreibbar(&d) && !projekt_schreibgeschuetzt(&d));
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test] fn fehlender_ordner_ist_nicht_schreibbar() { assert!(!ordner_schreibbar(Path::new("/gibt/es/nicht/vc-59"))); }
    #[test] fn programmpaket_gilt_nach_pfad() {
        assert!(pfad_im_programmpaket(Path::new("/Applications/VintageCoder.app/Contents/Resources/examples/c64/x")));
        assert!(pfad_im_programmpaket(Path::new("C:\\a\\V.app\\Contents\\Resources\\x")));
        assert!(!pfad_im_programmpaket(Path::new("/usr/share/vintagecoder/examples")));
    }
    #[cfg(unix)]
    #[test] fn entzogene_schreibberechtigung_wird_erkannt() {
        use std::os::unix::fs::PermissionsExt;
        let d = tmp("ro");
        std::fs::create_dir_all(d.join("build")).unwrap();
        std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o555)).unwrap();
        // als root gelingt das Schreiben trotzdem: dann ist der Ordner wirklich schreibbar, und genau das meldet die Probe
        let root = std::fs::write(d.join(".x"), b"").is_ok();
        let _ = std::fs::remove_file(d.join(".x"));
        assert_eq!(projekt_schreibgeschuetzt(&d), !root);
        if !root { assert!(schreibfehler_klartext(&d, &d.join("main.asm")).unwrap().contains(&d.display().to_string())); }
        std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o755)).unwrap();
        // nur build/ gesperrt
        std::fs::set_permissions(d.join("build"), std::fs::Permissions::from_mode(0o555)).unwrap();
        let root_b = std::fs::write(d.join("build/.x"), b"").is_ok();
        let _ = std::fs::remove_file(d.join("build/.x"));
        assert_eq!(projekt_schreibgeschuetzt(&d), !root_b);
        std::fs::set_permissions(d.join("build"), std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(!projekt_schreibgeschuetzt(&d));
        let _ = std::fs::remove_dir_all(&d);
    }
}
