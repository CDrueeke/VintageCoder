// SPDX-License-Identifier: GPL-3.0-or-later
//! Übungsprojekt der geführten Tour: eine vorübergehende, **gesperrte** Kopie von `examples/c64/jumprun` unter `<Konfigurationsordner>/uebung/<Exemplar>/`.
//! Es wird nicht in „Zuletzt geöffnet“, nicht in der Sitzung und nicht in der Zwischenkopie festgehalten; Speichern, Umbenennen, Export
//! und Emulator sind gesperrt ([`sperre`], `DocStore::sperren`). Am Ende wird der Ordner gelöscht; Reste eines Absturzes räumt der nächste Start
//! ([`aufraeumen`]; die Ordner laufender Exemplare sind an ihrer Sperrdatei erkennbar).
use crate::docstore::Fehler;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Das offene Übungsprojekt dieses Exemplars; `_sperrdatei` bleibt gesperrt, solange es läuft
pub struct Uebung { pub root: PathBuf, ordner: PathBuf, _sperrdatei: std::fs::File }

impl Drop for Uebung {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.ordner); }
}

/// `<Konfigurationsordner>/uebung`
pub fn basis() -> Option<PathBuf> { Some(vc_core::userdirs::config_dir()?.join("uebung")) }

pub fn liegt_in_uebung(root: &Path) -> bool { basis().is_some_and(|b| root.starts_with(b)) }

/// Reste früherer Läufe löschen. Ordner eines laufenden Exemplars haben eine gesperrte Datei `.lock` und bleiben.
pub fn aufraeumen(basis: &Path) {
    for e in std::fs::read_dir(basis).into_iter().flatten().flatten() {
        let p = e.path();
        if !p.is_dir() { continue; }
        let frei = match std::fs::OpenOptions::new().write(true).open(p.join(".lock")) {
            Ok(f) => f.try_lock().is_ok(),
            // ohne Sperrdatei: nur, was nicht gerade eben angelegt wurde
            Err(_) => std::fs::metadata(&p).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() > 60),
        };
        if frei { let _ = std::fs::remove_dir_all(&p); }
    }
}

fn fehler(e: impl std::fmt::Display) -> Fehler { Fehler::mit("tour-uebung", json!({ "detail": e.to_string() })) }

/// Übungsprojekt aus dem Beispiel `original` (`…/c64/jumprun`) anlegen
pub fn anlegen(original: &Path, basis: &Path, englisch: bool, data: Option<PathBuf>) -> Result<Uebung, Fehler> {
    static NR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    aufraeumen(basis);
    let ordner = basis.join(format!("{}-{}", std::process::id(), NR.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&ordner);
    std::fs::create_dir_all(&ordner).map_err(fehler)?;
    let sperrdatei = std::fs::File::create(ordner.join(".lock")).map_err(fehler)?;
    sperrdatei.try_lock().map_err(fehler)?;
    let root = ordner.join("jumprun");
    let u = Uebung { root: root.clone(), ordner, _sperrdatei: sperrdatei };   // ab hier räumt `Drop` auf
    crate::beispielkopie::anlegen(original, &root, englisch).map_err(fehler)?;
    // Name in der Kopfzeile: „Übungsprojekt“
    let prj = vc_ide::projfile::find(&root).ok_or_else(|| fehler("vcprj"))?;
    let mut j: Value = serde_json::from_str(&std::fs::read_to_string(&prj).map_err(fehler)?).map_err(fehler)?;
    j["project"]["name"] = json!(vc_i18n::t!("tour-uebung-name").to_string());
    std::fs::write(&prj, format!("{}\n", serde_json::to_string_pretty(&j).map_err(fehler)?)).map_err(fehler)?;
    // Zusätzlich für die Bereiche Code (BASIC) und Daten (Disk); eine eigene Palettendatei gibt es am C64 nicht
    // Beispiel zum BASIC-Debuggen (`c64/basic_debug`, neben `jumprun`; fehlt es in dieser Auswahl, bleibt es weg) und ein kleines Programm mit DATA-Loader
    let basic = original.with_file_name("basic_debug");
    if basic.is_dir() {
        let kopie = u.ordner.join("basic");
        crate::beispielkopie::anlegen(&basic, &kopie, englisch).map_err(fehler)?;
        std::fs::rename(kopie.join("basic_debug.bas"), root.join("basic_debug.bas")).map_err(fehler)?;
    }
    std::fs::write(root.join("loader.bas"), LOADER).map_err(fehler)?;
    let mut d = crate::disk::DiskDok::neu(vc_ide_model::diskdoc::format_aus_kennung("d64"), "UEBUNG", "VC", None, data)?;
    crate::docstore::Dokument::apply(&mut d, &json!({ "kind": "save_as", "path": root.join("uebung.d64").to_string_lossy() }))?;
    Ok(u)
}

/// Kleines Programm für den Schritt „DATA-Loader“ (Zeilennummern, lädt ein Sprite des Übungsprojekts)
const LOADER: &str = "10 REM DATA-LOADER\n20 GOSUB load_hero_base_line\n30 PRINT \"SPRITE GELADEN\"\n40 END\n#include \"graphics/hero_base.vcsprite\" loader\n";

/// Befehle, die im Übungsprojekt nicht (oder anders) laufen; `None`: der Befehl läuft normal
pub fn sperre(cmd: &str, a: &Value) -> Option<Result<Value, Fehler>> {
    Some(match cmd {
        // nichts davon wird festgehalten
        "session_get" => Ok(json!({ "enabled": false, "open": [], "active": null, "marks": {} })),
        "session_set" | "scratch_set" => Ok(Value::Null),
        "file_write" | "file_create" | "dir_create" | "file_rename" | "dir_rename" | "file_delete" | "tree_move" | "tree_undo" | "drop_copy" | "projekt_set" | "projekt_umbenennen"
        | "basic_set" | "restore_tabs_set" | "turbo_provide" | "turbo_reduce" | "turbo_set" | "projroms_add" | "projroms_remove" | "song_import_run" | "media_new" | "export_run"
        | "paket_speichern" | "copy_run" => Err(Fehler::neu("tour-gesperrt")),
        "run_start" | "debug_start" | "debug_start_test" | "tests_start" => Err(Fehler::neu("tour-kein-emulator")),
        "build_start" if a["then"].as_str() == Some("run") => Err(Fehler::neu("tour-kein-emulator")),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tmp(n: &str) -> PathBuf { let t = std::env::temp_dir().join(format!("vc_uebung_{n}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&t); std::fs::create_dir_all(&t).unwrap(); t }

    #[test]
    fn uebungsprojekt_entsteht_und_verschwindet() {
        let t = tmp("anlegen"); let basis = t.join("uebung");
        let wurzel = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let original = wurzel.join("examples/c64/jumprun");
        let vorher = std::fs::read_to_string(original.join("jumprun.vcprj")).unwrap();
        for englisch in [false, true] {
            let u = anlegen(&original, &basis, englisch, Some(wurzel.join("data"))).unwrap();
            for f in ["jumprun.asm", "jumprun.vcprj", "graphics/hero_base.vcsprite", "music/tune.vcsong", "basic_debug.bas", "loader.bas", "uebung.d64"] { assert!(u.root.join(f).is_file(), "{f}"); }
            assert!(!u.root.join("build").exists());
            // ein laufendes Übungsprojekt räumt niemand weg
            aufraeumen(&basis); assert!(u.root.is_dir());
            let r = u.root.clone(); drop(u); assert!(!r.exists(), "am Ende gelöscht");
        }
        assert_eq!(std::fs::read_to_string(original.join("jumprun.vcprj")).unwrap(), vorher, "das Beispiel bleibt unverändert");
        // Reste eines Absturzes (Sperrdatei frei) verschwinden beim nächsten Start
        std::fs::create_dir_all(basis.join("1-0/jumprun")).unwrap(); std::fs::write(basis.join("1-0/.lock"), "").unwrap();
        aufraeumen(&basis); assert!(!basis.join("1-0").exists());
        let _ = std::fs::remove_dir_all(t);
    }

    #[test]
    fn gesperrte_befehle() {
        for c in ["file_write", "file_delete", "projekt_set", "export_run", "copy_run"] { assert_eq!(sperre(c, &Value::Null).unwrap().unwrap_err().code, "tour-gesperrt", "{c}"); }
        for c in ["run_start", "debug_start", "tests_start"] { assert_eq!(sperre(c, &Value::Null).unwrap().unwrap_err().code, "tour-kein-emulator", "{c}"); }
        assert!(sperre("build_start", &json!({ "then": "none" })).is_none());
        assert_eq!(sperre("build_start", &json!({ "then": "run" })).unwrap().unwrap_err().code, "tour-kein-emulator");
        assert!(sperre("session_set", &Value::Null).unwrap().is_ok() && sperre("file_read", &Value::Null).is_none());
    }
}
