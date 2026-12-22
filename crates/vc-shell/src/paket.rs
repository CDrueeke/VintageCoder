// SPDX-License-Identifier: GPL-3.0-or-later
//! Export und Import als VintageCoder-Paket: Verbindung der Oberfläche zu `vc_ide::pack`. Das geprüfte Paket bleibt bis zum Entpacken
//! im Speicher: entpackt wird genau das, was angezeigt wurde, auch wenn sich die Datei inzwischen ändert.
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use vc_ide::pack::{self, Options, Paket};
use vc_ide::projfile::ProjectFile;

pub fn optionen(a: &Value) -> Options {
    let s = |k: &str| a[k].as_str().unwrap_or("").to_string();
    let b = |k: &str, d: bool| a[k].as_bool().unwrap_or(d);
    Options { build: b("build", false), disks: b("disks", false), roms: b("roms", true), description: s("description"), license: s("license"), report: s("report"), reproducible: b("reproducible", false) }
}

fn systemname(id: &str) -> String { vc_ide_model::recent::short_name(id).to_string() }

/// Liegt `rel` unter `roms/` des Projektordners? (`dir`: Lage des Projekts im entpackten Ordner, sonst leer)
fn ist_rom(rel: &str, dir: &str) -> bool {
    let r = if dir.is_empty() { Some(rel) } else { rel.strip_prefix(dir).and_then(|r| r.strip_prefix('/')) };
    r.is_some_and(|r| r.to_ascii_lowercase().starts_with("roms/"))
}

/// Vorschau und Prüfliste für den Export-Dialog
pub fn plan(root: &Path, o: &Options) -> Result<Value, String> {
    let p = pack::plan(root, o)?;
    let datei = vc_ide::projfile::find(root);
    let pf = datei.as_deref().and_then(|f| ProjectFile::load(f).ok());
    let name = pf.as_ref().map(|p| p.project.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| ordner(root));
    let systeme: Vec<String> = pf.as_ref().map(|p| p.targets.iter().map(|t| systemname(if t.system.is_empty() { &t.id } else { &t.system })).collect()).unwrap_or_default();
    Ok(json!({
        "name": name, "systems": systeme, "projectFile": datei.and_then(|f| f.file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_default(),
        "description": pf.map(|p| p.project.description).unwrap_or_default(), "file": format!("{}.{}", ordner(root), pack::ENDUNG),
        // Dateien von außerhalb stehen zuerst, damit sie in der (gekürzten) Liste sichtbar sind
        "files": p.externals.iter().map(|x| json!([format!("extern/{}", x.path), x.size])).chain(p.files.iter().map(|(f, s)| json!([f, s]))).collect::<Vec<_>>(),
        "externals": p.externals.len(), "projectDir": p.project_dir, "total": p.total, "findings": p.findings,
        "roms": { "n": p.roms.0, "bytes": p.roms.1 }, "disks": p.disks,
    }))
}

fn ordner(root: &Path) -> String { root.file_name().map(|n| vc_core::projname::nfc(&n.to_string_lossy())).unwrap_or_else(|| "projekt".into()) }

/// Paket speichern; die Endung wird ergänzt, falls sie fehlt
pub fn speichern(root: &Path, ziel: &Path, o: &Options, accepted: bool) -> Result<Value, String> {
    let mut ziel = ziel.to_path_buf();
    if !ziel.extension().is_some_and(|e| e.eq_ignore_ascii_case(pack::ENDUNG)) {
        let mut n = ziel.file_name().map(|n| n.to_os_string()).unwrap_or_default(); n.push("."); n.push(pack::ENDUNG); ziel.set_file_name(n);
        // Der Dateidialog hat nur nach dem Namen ohne Endung gefragt: Vorhandenes dann nicht ersetzen
        if ziel.symlink_metadata().is_ok() { return Err(vc_i18n::t!("projekt-datei-vorhanden", name = ziel.display().to_string())); }
    }
    let m = pack::write(root, &ziel, o, accepted)?;
    Ok(json!({ "path": ziel.to_string_lossy(), "files": m.files.len(), "bytes": std::fs::metadata(&ziel).map(|x| x.len()).unwrap_or(0), "turboDisk": o.disks && crate::turbo::enthaelt_diskette(root) }))
}

fn emulator_da(data: &Path, system: &str) -> bool {
    let set = vc_ide::settings::get();
    vc_ide::targets::installed_systems(Some(data)).into_iter().filter(|s| s.id == system).any(|s| s.kinds().iter().any(|k| {
        let pfad = set.target(s.id).and_then(|t| t.emulators.iter().find(|e| e.kind == k.id)).map(|e| e.path.clone()).unwrap_or_default();
        vc_ide::platform::presence(&vc_ide::targets::EmulatorCfg { id: k.id.into(), kind: k.id.into(), path: pfad, ..Default::default() }).found
    }))
}

/// Angaben und Inhaltsliste eines geprüften Pakets für den Import-Dialog (nichts ist entpackt)
pub fn angaben(p: &Paket, datei: &Path, data: &Path, ziel_ordner: &Path) -> Value {
    let m = &p.manifest;
    let (vorschlag, belegt) = p.freier_name(ziel_ordner);
    let dateien = p.dateien();
    let installiert: Vec<&str> = vc_ide::targets::installed_systems(Some(data)).iter().map(|s| s.id).collect();
    let mut rom_ordner: Vec<String> = dateien.iter().filter(|(f, _)| ist_rom(f, &m.project.dir)).filter_map(|(f, _)| f.rsplit_once('/').map(|(o, _)| format!("{o}/"))).collect();
    rom_ordner.dedup();
    json!({
        "file": datei.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        "name": m.project.name, "systems": m.project.targets.iter().map(|t| json!({ "name": systemname(t), "installed": installiert.contains(&vc_target::canonical_id(t)), "emulator": emulator_da(data, t) })).collect::<Vec<_>>(),
        "version": m.vintagecoder_version, "created": m.created, "license": m.license, "description": m.description, "format": m.format, "id": m.content_id,
        "files": dateien.iter().map(|(f, s)| json!([f, s])).collect::<Vec<_>>(), "total": dateien.iter().map(|f| f.1).sum::<u64>(), "romDirs": rom_ordner,
        "externals": p.externe(), "projectDir": m.project.dir,
        "dir": ziel_ordner.to_string_lossy(), "dirPretty": vc_ide_model::recent::pretty(ziel_ordner), "suggested": vorschlag, "occupied": belegt.then(|| p.ordnername()),
    })
}

pub fn pruefen(datei: &Path) -> Result<Paket, String> { pack::inspect(datei) }

pub fn entpacken(p: &Paket, dir: &str, name: &str) -> Result<PathBuf, String> { pack::extract(p, Path::new(dir), name) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_speichern_pruefen_entpacken() {
        let basis = std::env::temp_dir().join(format!("vc_shellpaket_{}", std::process::id())); let _ = std::fs::remove_dir_all(&basis);
        let root = basis.join("spiel"); std::fs::create_dir_all(root.join("roms/c64")).unwrap();
        std::fs::write(root.join("spiel.vcprj"), r#"{"format":1,"project":{"name":"spiel","description":"d"},"targets":[{"id":"c64","system":"c64"}],"sources":[]}"#).unwrap();
        std::fs::write(root.join("roms/c64/kernal.rom"), [2u8; 16]).unwrap();
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let o = optionen(&json!({}));
        assert!(o.roms && !o.build, "Vorgaben der Weitergabe");
        let v = plan(&root, &o).unwrap();
        assert_eq!((v["file"].as_str(), v["roms"]["n"].as_u64(), v["systems"][0].as_str()), (Some("spiel.vcpack"), Some(1), Some("C64")));
        // ohne Endung gewählt: ergänzt; Vorhandenes dann nicht ersetzt
        let r = speichern(&root, &basis.join("aus"), &o, false).unwrap();
        assert_eq!(r["path"].as_str(), Some(basis.join("aus.vcpack").to_str().unwrap()));
        assert!(speichern(&root, &basis.join("aus"), &o, false).is_err());
        let p = pruefen(&basis.join("aus.vcpack")).unwrap();
        let a = angaben(&p, &basis.join("aus.vcpack"), &data, &basis);
        assert_eq!((a["suggested"].as_str(), a["occupied"].as_str(), a["romDirs"][0].as_str()), (Some("spiel-2"), Some("spiel"), Some("roms/c64/")));
        let neu = entpacken(&p, basis.to_str().unwrap(), "spiel-2").unwrap();
        assert!(neu.join("spiel-2.vcprj").is_file() && neu.join("roms/c64/kernal.rom").is_file());
        let _ = std::fs::remove_dir_all(basis);
    }
}
