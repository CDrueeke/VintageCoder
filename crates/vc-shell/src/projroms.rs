// SPDX-License-Identifier: GPL-3.0-or-later
//! Karte „ROMs im Projekt“: Zustand für die Oberfläche; Kopieren und Entfernen macht `vc_ide::projroms`.
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use vc_roms::systems;

/// ROM-System des ersten Ziels, das ROMs kennt; `ziele` = Zielsysteme der Projektdatei
fn system(ziele: &[String]) -> Option<&'static systems::SystemDef> { ziele.iter().find_map(|z| systems::system_for_target(&z.to_lowercase())) }

pub fn stand(root: &Path, ziele: &[String]) -> Value {
    let sys = system(ziele);
    let roms: Vec<Value> = vc_ide::projroms::liste(root).iter().map(|e| {
        let rolle = e.system.as_deref().zip(e.role.as_deref()).and_then(|(s, r)| systems::role(s, r)).map(|r| r.label_l());
        json!({ "rel": e.rel, "file": e.file, "role": rolle, "revision": e.revision, "size": e.size, "sha256": e.sha256, "used": e.used })
    }).collect();
    json!({ "system": sys.map(|s| s.id), "dir": sys.map(|s| format!("roms/{}/", s.id)), "roms": roms })
}

/// Startordner der Dateiauswahl: der Ordner des Systems im eigenen ROM-Verzeichnis, wenn es ihn gibt
pub fn start_ordner(ziele: &[String]) -> Option<PathBuf> {
    let dir = vc_ide::roms::env(None, None).install_dir()?;
    let s = system(ziele).map(|s| dir.join(s.id));
    s.filter(|p| p.is_dir()).or_else(|| Some(dir).filter(|p| p.is_dir()))
}

pub fn hinzu(root: &Path, ziele: &[String], quellen: &[PathBuf]) -> Result<Value, String> {
    let sys = system(ziele).ok_or_else(|| vc_i18n::t!("projrom-system", system = ziele.join(", ")))?;
    let r = vc_ide::projroms::hinzu(root, sys.id, quellen)?;
    vc_ide::roms::reconfigure_media();
    Ok(json!({ "added": r.added.len(), "present": r.present, "rejected": r.rejected, "stand": stand(root, ziele) }))
}

pub fn entfernen(root: &Path, ziele: &[String], rel: &str) -> Result<Value, String> {
    vc_ide::projroms::entfernen(root, rel)?;
    vc_ide::roms::reconfigure_media();
    Ok(stand(root, ziele))
}
