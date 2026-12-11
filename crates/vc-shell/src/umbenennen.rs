// SPDX-License-Identifier: GPL-3.0-or-later
//! Projekt umbenennen: Projektname, Projektdatei und Projektordner tragen denselben Namen. Vorhandenes wird nie überschrieben;
//! scheitert ein Schritt, wird der vorige zurückgenommen. Die Einträge „zuletzt geöffnet“ und die Sitzung ziehen mit um.
use std::path::{Path, PathBuf};
use vc_core::projname::{gueltig, nfc};
use vc_ide::projfile::{find, ProjectFile};

pub struct Plan { pub alt_ordner: PathBuf, pub neu_ordner: PathBuf, pub alt_datei: PathBuf, pub neu_datei: PathBuf, pub name: String }

/// Steht in `dir` ein Eintrag, der dem neuen Namen im Weg ist? `eigen` ist der Eintrag, der umbenannt wird (reine Änderung der Groß-/Kleinschreibung bleibt möglich).
fn belegt(dir: &Path, neu: &str, eigen: &str) -> bool {
    if neu == eigen { return false; }
    let schluessel = |s: &str| nfc(s).to_lowercase();
    let eintraege = || std::fs::read_dir(dir).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect::<Vec<_>>());
    // nur Groß-/Kleinschreibung oder Unicode-Form (NFD/NFC) geändert: belegt ist nur ein zweiter, eigener Eintrag mit genau diesem Namen
    if schluessel(neu) == schluessel(eigen) { return eintraege().map(|v| v.iter().any(|e| e == neu)).unwrap_or(true); }
    // ein gleich aussehender Eintrag in anderer Unicode-Form zählt auch dort als belegt, wo das Dateisystem beide unterscheidet
    dir.join(neu).symlink_metadata().is_ok() || eintraege().map_or(true, |v| v.iter().any(|e| nfc(e) == neu))
}

pub fn plan(root: &Path, name: &str) -> Result<Plan, String> {
    let name = &nfc(name.trim());
    if !gueltig(name) { return Err(vc_i18n::t!("projekt-name-regel").to_string()) }
    let datei = find(root).ok_or_else(|| vc_i18n::t!("turbo-keine-projektdatei", path = root.display().to_string()))?;
    let alt_name = root.file_name().and_then(|n| n.to_str()).ok_or_else(|| vc_i18n::t!("projekt-ordner-nicht-umbenennbar").to_string())?;
    let eltern = root.parent().filter(|p| !p.as_os_str().is_empty()).ok_or_else(|| vc_i18n::t!("projekt-ordner-nicht-umbenennbar").to_string())?;
    let verknuepft = root.symlink_metadata().map(|m| m.file_type().is_symlink()).unwrap_or(true);
    if verknuepft || vc_core::userdirs::home_dir().map_or(false, |h| h == root) { return Err(vc_i18n::t!("projekt-ordner-nicht-umbenennbar").to_string()) }
    if belegt(eltern, name, alt_name) { return Err(vc_i18n::t!("projekt-ordner-vorhanden", name = name).to_string()) }
    let alt_datei_name = datei.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
    let neu_datei_name = format!("{name}.vcprj");
    if belegt(root, &neu_datei_name, &alt_datei_name) { return Err(vc_i18n::t!("projekt-datei-vorhanden", name = &neu_datei_name).to_string()) }
    Ok(Plan { alt_ordner: root.to_path_buf(), neu_ordner: eltern.join(name), neu_datei: root.join(neu_datei_name), alt_datei: datei, name: name.to_string() })
}

/// Ausführen: Name in die Projektdatei, Projektdatei umbenennen, Ordner umbenennen. Liefert den neuen Ordner.
pub fn ausfuehren(root: &Path, name: &str) -> Result<PathBuf, String> {
    let p = plan(root, name)?;
    let mut pf = ProjectFile::load(&p.alt_datei)?;
    let vorher = std::fs::read(&p.alt_datei).map_err(|e| e.to_string())?;
    pf.project.name = p.name.clone();
    pf.save(&p.alt_datei)?;
    let zurueck = |datei: &Path| { let _ = std::fs::write(datei, &vorher); };
    if p.neu_datei != p.alt_datei {
        if let Err(e) = std::fs::rename(&p.alt_datei, &p.neu_datei) { zurueck(&p.alt_datei); return Err(e.to_string()) }
    }
    if p.neu_ordner != p.alt_ordner {
        if let Err(e) = std::fs::rename(&p.alt_ordner, &p.neu_ordner) {
            if p.neu_datei != p.alt_datei { let _ = std::fs::rename(&p.neu_datei, &p.alt_datei); }
            zurueck(&p.alt_datei);
            return Err(e.to_string())
        }
    }
    Ok(p.neu_ordner)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn projekt(n: &str) -> (PathBuf, PathBuf) {
        let basis = std::env::temp_dir().join(format!("vc_umbenennen_{n}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&basis);
        let root = basis.join("alt"); std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("alt.vcprj"), r#"{"format":1,"project":{"name":"Alt: eins"},"targets":[{"id":"c64"}],"sources":[]}"#).unwrap();
        std::fs::write(root.join("a.asm"), "rts\n").unwrap();
        (basis, root)
    }
    #[test] fn ordner_datei_und_name_ziehen_mit() {
        let (basis, root) = projekt("ok");
        let neu = ausfuehren(&root, "hugo").unwrap();
        assert_eq!(neu, basis.join("hugo")); assert!(!root.exists()); assert!(neu.join("a.asm").is_file()); assert!(!neu.join("alt.vcprj").exists());
        assert_eq!(ProjectFile::load(&neu.join("hugo.vcprj")).unwrap().project.name, "hugo");
        std::fs::remove_dir_all(basis).ok();
    }
    #[test] fn nie_ueberschreiben_und_nichts_halb() {
        let (basis, root) = projekt("nie");
        let vorher = std::fs::read(root.join("alt.vcprj")).unwrap();
        std::fs::create_dir_all(basis.join("leer")).unwrap();   // auch ein leerer Ordner wird nicht ersetzt
        std::fs::write(basis.join("datei"), "x").unwrap();
        std::fs::write(root.join("zwei.vcprj"), "{}").unwrap();
        for n in ["leer", "datei", "zwei", "mit leer", "a/b", "..", ""] { assert!(ausfuehren(&root, n).is_err(), "{n}"); }
        assert_eq!(std::fs::read(root.join("alt.vcprj")).unwrap(), vorher); assert_eq!(std::fs::read_to_string(root.join("zwei.vcprj")).unwrap(), "{}");
        std::fs::remove_dir_all(basis).ok();
    }
    #[test] fn umlaute_und_unicode_formen() {
        let (basis, root) = projekt("uml");
        // zerlegt eingegeben (NFD, wie von manchen macOS-Wegen geliefert): Ordner, Datei und Name entstehen zusammengesetzt (NFC)
        let neu = ausfuehren(&root, "Mu\u{308}llers_Straße").unwrap();
        assert_eq!(neu, basis.join("Müllers_Straße")); assert!(neu.join("Müllers_Straße.vcprj").is_file());
        assert_eq!(ProjectFile::load(&neu.join("Müllers_Straße.vcprj")).unwrap().project.name, "Müllers_Straße");
        // derselbe Name in anderer Form ist keine Kollision mit sich selbst
        assert_eq!(ausfuehren(&neu, "Mu\u{308}llers_Straße").unwrap(), neu);
        // ein vorhandener Ordner in zerlegter Form belegt auch den zusammengesetzten Namen
        std::fs::create_dir(basis.join("A\u{308}rger")).unwrap();
        assert!(ausfuehren(&neu, "Ärger").is_err());
        // ein zerlegt benannter Projektordner lässt sich in die zusammengesetzte Form umbenennen, ohne den Inhalt zu verlieren
        let nfd = basis.join("U\u{308}bung"); std::fs::rename(&neu, &nfd).unwrap();
        let ziel = ausfuehren(&nfd, "Übung").unwrap();
        assert!(ziel.join("Übung.vcprj").is_file() && ziel.join("a.asm").is_file());
        std::fs::remove_dir_all(basis).ok();
    }
    #[test] fn gross_und_kleinschreibung_und_nur_der_name() {
        let (basis, root) = projekt("gk");
        let gleich = ausfuehren(&root, "alt").unwrap(); assert_eq!(gleich, root, "nur der Name in der Datei ändert sich");
        assert_eq!(ProjectFile::load(&root.join("alt.vcprj")).unwrap().project.name, "alt");
        let neu = ausfuehren(&root, "Alt").unwrap();
        let namen: Vec<String> = std::fs::read_dir(&basis).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(namen, ["Alt"]); assert!(neu.join("Alt.vcprj").is_file());
        std::fs::remove_dir_all(basis).ok();
    }
}
