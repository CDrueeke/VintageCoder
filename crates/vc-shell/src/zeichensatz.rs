// SPDX-License-Identifier: GPL-3.0-or-later
//! Dialog „Zeichensatz hinzufügen“ (Standard, aus ROM, aus PNG-Raster): Auswahllisten und Ausführung; die Arbeit machen `vc_media::project` und
//! `vc_media::wizard`. Es werden nur die Systeme des Projekts angeboten.
use crate::docstore::Fehler;
use serde_json::{json, Value};
use std::path::Path;

fn fehler(detail: String) -> Fehler { Fehler::mit("media-fehler", json!({ "detail": detail })) }

/// `standard`: Verweise auf ROM-Sätze und eigene Sätze (VC-Standard); `profile`: Zeichensatzprofile für den PNG-Import
pub fn info(root: &Path, data: &Path) -> Value {
    let systeme = vc_media::project::project_systems(root, data);
    let passt = |s: &str| systeme.is_empty() || systeme.iter().any(|x| x == s);
    let mut standard: Vec<Value> = vc_media::project::std_charset_list(data).into_iter().filter(|c| passt(&c.system))
        .map(|c| json!({ "kind": "rom", "key": c.reference, "profile": c.profile, "label": c.label, "present": c.status != vc_roms::Status::Missing })).collect();
    standard.extend(vc_media::project::eigene_saetze(data, "").into_iter().filter(|e| passt(&e.system))
        .map(|e| json!({ "kind": "eigen", "key": e.id, "profile": e.profil, "label": e.name, "present": true })));
    let profile: Vec<Value> = vc_media::load_profiles(data).unwrap_or_default().into_iter().filter(|p| p.kind == "charset" && passt(&p.target))
        .map(|p| json!({ "id": p.id, "name": p.name })).collect();
    json!({ "standard": standard, "profile": profile })
}

/// Was in einer gewählten ROM-Datei steckt
pub fn erkennen(file: &Path) -> Value {
    let r = vc_media::project::recognize_rom(file);
    json!({ "label": r.label, "sets": r.sets.into_iter().map(|(label, profile, offset)| json!({ "label": label, "profile": profile, "offset": offset })).collect::<Vec<_>>() })
}

/// Zeichensatz ins Projekt legen; `art` = `standard` | `rom` | `png`. Antwort: `{ path, warning }`
pub fn hinzufuegen(root: &Path, data: &Path, a: &Value) -> Result<Value, Fehler> {
    let s = |k: &str| a[k].as_str().ok_or_else(|| fehler(format!("{k}?")));
    let r = match s("art")? {
        "standard" if a["kind"] == "eigen" => vc_media::wizard::eigenen_satz_kopieren(data, root, s("key")?).map(|p| json!({ "path": p })),
        "standard" => vc_media::project::add_std_charset(root, s("key")?, s("profile")?, "graphics", a["embed"] == true),
        "rom" => vc_media::project::import_rom(root, data, Path::new(s("file")?), s("profile")?, a["offset"].as_u64().unwrap_or(0) as usize, s("name")?, "graphics"),
        "png" => vc_media::project::import_sheet(root, data, Path::new(s("file")?), s("profile")?, a["invert"] == true, s("name")?, "graphics"),
        x => return Err(fehler(x.to_string())),
    }.map_err(fehler)?;
    Ok(json!({ "path": r["path"], "warning": r["warning"] }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn die_drei_wege_legen_je_eine_datei_an() {
        let data = vc_ide::find_data_dir(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
        let root = std::env::temp_dir().join(format!("vc-zsatz-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root); std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("p.vcprj"), r#"{"format":1,"project":{"name":"t"},"targets":[{"id":"c64","system":"c64"}],"sources":[]}"#).unwrap();
        let i = info(&root, &data);
        let eigen = i["standard"].as_array().unwrap().iter().find(|e| e["kind"] == "eigen").expect("VC-Standard fehlt").clone();
        assert!(i["profile"].as_array().unwrap().iter().all(|p| p["id"].as_str().unwrap().starts_with("c64.")), "nur Systeme des Projekts: {i}");
        let std = hinzufuegen(&root, &data, &json!({ "art": "standard", "kind": "eigen", "key": eigen["key"] })).unwrap();
        assert!(root.join(std["path"].as_str().unwrap()).is_file(), "{std}");

        let rom = root.join("font.bin");
        let mut b = vec![0u8; 4096]; b[..8].copy_from_slice(&[0x3c, 0x66, 0x6e, 0x6e, 0x60, 0x62, 0x3c, 0x00]);
        std::fs::write(&rom, &b).unwrap();
        let e = erkennen(&rom);
        let set = e["sets"][0].clone();
        assert!(set.is_object(), "Vorschlag nach Größe: {e}");
        let r = hinzufuegen(&root, &data, &json!({ "art": "rom", "file": rom.to_string_lossy(), "profile": set["profile"], "offset": set["offset"], "name": "aus_rom" })).unwrap();
        assert_eq!(r["path"], "graphics/aus_rom.vcchar");

        let profiles = vc_media::load_profiles(&data).unwrap();
        let p = vc_media::profile(&profiles, "c64.char.hires").unwrap();
        let png = root.join("raster.png");
        std::fs::write(&png, vc_media::export_sheet(p, &vc_media::import_rom(p, &b, 0, "x").unwrap()).unwrap()).unwrap();
        let a = json!({ "art": "png", "file": png.to_string_lossy(), "profile": "c64.char.hires", "name": "aus_png" });
        assert_eq!(hinzufuegen(&root, &data, &a).unwrap()["path"], "graphics/aus_png.vcchar");
        // vorhandene Dateien bleiben stehen
        assert_eq!(hinzufuegen(&root, &data, &a).unwrap_err().code, "media-fehler");
        let _ = std::fs::remove_dir_all(&root);
    }
}
