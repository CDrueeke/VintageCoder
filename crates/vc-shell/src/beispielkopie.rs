// SPDX-License-Identifier: GPL-3.0-or-later
//! Beispiele öffnen sich als Arbeitskopie (dev#60): Die Beispiele liegen im Programm (Linux `/usr/share/vintagecoder/examples`, macOS `.app`, Windows „Programme“)
//! und sind dort meist schreibgeschützt. „Öffnen“ legt deshalb still eine Kopie unter `<Projektordner>/Beispiele/<System>/<Name>` an und öffnet sie.
//! Eine vorhandene Kopie wird unverändert geöffnet (Eigenänderungen bleiben); überschrieben wird nie. „Zurücksetzen“ sichert die Kopie daneben
//! und legt das Original neu an. Die Kopie erkennt man am Pfad (unter dem Beispielordner des Anwenders, Original mit gleichem System und Namen).
use std::path::{Path, PathBuf};

/// Ergebnis des Öffnens: der Pfad, der zu öffnen ist
#[derive(Debug, PartialEq, Eq)]
pub struct Oeffnen { pub root: PathBuf, /** neu angelegt (für die einmalige Meldung) */ pub neu: bool, /** Kopie, nicht das Original */ pub kopie: bool, /** Beispiel, aber die Kopie ging nicht: das Original wird geöffnet */ pub rueckfall: bool }

fn echt(p: &Path) -> PathBuf { p.canonicalize().unwrap_or_else(|_| p.to_path_buf()) }

/// Liegt `pfad` in einem Beispielordner des Programms (`<examples>/<System>/<Name>[/…]`)? Rückgabe: Beispielordner, System, Name
pub fn beispiel_von(pfad: &Path, programm: &[PathBuf]) -> Option<(PathBuf, String, String)> {
    let p = echt(pfad);
    for d in programm {
        let Ok(rel) = p.strip_prefix(echt(d)) else { continue };
        let mut it = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned());
        let (Some(sys), Some(name)) = (it.next(), it.next()) else { continue };
        if sys == "en" { continue; }
        return Some((d.clone(), sys, name));
    }
    None
}

/// Ordner der Kopien: `<Basis>/Beispiele`
pub fn beispielordner(basis: &Path) -> PathBuf { basis.join("Beispiele") }

/// Ist `root` eine Arbeitskopie eines Beispiels? Rückgabe: das Original (`<examples>/<System>/<Name>`)
pub fn original_von(root: &Path, programm: &[PathBuf], basis: &Path) -> Option<PathBuf> {
    let r = echt(root);
    let (sys, name) = (r.parent()?.file_name()?.to_owned(), r.file_name()?.to_owned());
    if r.parent()?.parent()? != echt(&beispielordner(basis)) { return None; }
    programm.iter().map(|d| d.join(&sys).join(&name)).find(|o| o.is_dir() && vc_ide::projfile::find(o).is_some())
}

fn kopieren(von: &Path, nach: &Path, oben: bool) -> std::io::Result<()> {
    std::fs::create_dir_all(nach)?;
    for e in std::fs::read_dir(von)? {
        let e = e?; let (p, z) = (e.path(), nach.join(e.file_name()));
        let n = e.file_name().to_string_lossy().into_owned();
        if p.is_dir() { if oben && (n == "build" || n == ".git") { continue; } kopieren(&p, &z, false)?; } else { std::fs::copy(&p, &z)?; }
    }
    Ok(())
}

/// Original nach `ziel` kopieren (über einen Zwischenordner, damit nie ein halbes Projekt dort liegt); Englisch: Dateien des englischen Spiegels darüber
pub(crate) fn anlegen(original: &Path, ziel: &Path, englisch: bool) -> Result<(), String> {
    let (Some(eltern), Some(name)) = (ziel.parent(), ziel.file_name()) else { return Err(ziel.display().to_string()) };
    std::fs::create_dir_all(eltern).map_err(|e| format!("{}: {e}", eltern.display()))?;
    if !vc_ide::schreibschutz::ordner_schreibbar(eltern) { return Err(eltern.display().to_string()); }
    let tmp = eltern.join(format!(".{}.kopie-tmp", name.to_string_lossy()));
    let _ = std::fs::remove_dir_all(&tmp);
    let r = (|| -> Result<(), String> {
        kopieren(original, &tmp, true).map_err(|e| format!("{}: {e}", original.display()))?;
        if englisch { crate::start::spiegel_ueberlagern(original, &tmp); }
        if ziel.is_dir() { let _ = std::fs::remove_dir(ziel); }   // nur ein leerer Ordner
        std::fs::rename(&tmp, ziel).map_err(|e| format!("{}: {e}", ziel.display()))
    })();
    if r.is_err() { let _ = std::fs::remove_dir_all(&tmp); }
    r
}

/// Beispiel öffnen: Kopie anlegen (falls es sie noch nicht gibt) und deren Pfad liefern. Kein Beispiel des Programms: `pfad` unverändert.
/// Geht die Kopie nicht (Ordner nicht beschreibbar, Platz), öffnet das Original (`kopie: false`); der Schreibschutz-Hinweis (#59) greift dann beim Build.
pub fn oeffnen(pfad: &Path, programm: &[PathBuf], basis: &Path, englisch: bool) -> Oeffnen {
    let roh = Oeffnen { root: pfad.to_path_buf(), neu: false, kopie: false, rueckfall: false };
    let Some((dir, sys, name)) = beispiel_von(pfad, programm) else { return roh };
    let original = dir.join(&sys).join(&name);
    if vc_ide::projfile::find(&original).is_none() { return roh; }
    let roh = Oeffnen { rueckfall: true, ..roh };
    let ziel = beispielordner(basis).join(&sys).join(&name);
    if ziel.is_dir() && vc_ide::projfile::find(&ziel).is_some() { return Oeffnen { root: ziel, neu: false, kopie: true, rueckfall: false }; }
    if ziel.exists() && !(ziel.is_dir() && std::fs::read_dir(&ziel).is_ok_and(|mut d| d.next().is_none())) { return roh; }   // etwas anderes belegt den Platz: nichts anfassen
    match anlegen(&original, &ziel, englisch) { Ok(()) => Oeffnen { root: ziel, neu: true, kopie: true, rueckfall: false }, Err(_) => roh }
}

/// Beispiel zurücksetzen: die Kopie `root` erst als `<Name>.sicherung-<Datum>` daneben sichern, dann das Original neu kopieren.
/// Rückgabe: Pfad der Sicherung. Scheitert das Kopieren, ist die Kopie wieder an ihrem Platz.
pub fn zuruecksetzen(root: &Path, programm: &[PathBuf], basis: &Path, englisch: bool, heute: &str) -> Result<PathBuf, String> {
    let Some(original) = original_von(root, programm, basis) else { return Err(vc_i18n::t!("beispielkopie-keine-kopie").to_string()) };
    let (eltern, name) = (root.parent().ok_or("")?, root.file_name().ok_or("")?.to_string_lossy().into_owned());
    let sicherung = (1..1000).map(|i| eltern.join(if i == 1 { format!("{name}.sicherung-{heute}") } else { format!("{name}.sicherung-{heute}-{i}") })).find(|p| !p.exists()).ok_or("")?;
    std::fs::rename(root, &sicherung).map_err(|e| format!("{}: {e}", root.display()))?;
    if let Err(e) = anlegen(&original, root, englisch) { let _ = std::fs::remove_dir_all(root); let _ = std::fs::rename(&sicherung, root); return Err(e); }
    Ok(sicherung)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn aufbau(n: &str) -> (PathBuf, PathBuf, PathBuf) {
        let t = std::env::temp_dir().join(format!("vc_bkopie_{n}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&t);
        let ex = t.join("Programme Ü/share/examples"); let p = ex.join("c64/mein spiel");
        std::fs::create_dir_all(p.join("src")).unwrap(); std::fs::create_dir_all(p.join("build")).unwrap();
        std::fs::write(p.join("mein spiel.vcprj"), r#"{"project":{"name":"Spiel"}}"#).unwrap(); std::fs::write(p.join("src/main.asm"), "; orig\n").unwrap(); std::fs::write(p.join("build/x.prg"), "x").unwrap();
        let sp = ex.join("en/c64/mein spiel"); std::fs::create_dir_all(&sp).unwrap(); std::fs::write(sp.join("mein spiel.vcprj"), r#"{"project":{"name":"Game"}}"#).unwrap();
        (t.clone(), ex, t.join("Dokumente/VintageCoder"))
    }
    #[test] fn oeffnen_legt_kopie_an_und_oeffnet_sie_erneut_ohne_zu_ueberschreiben() {
        let (t, ex, basis) = aufbau("a"); let prog = vec![ex.clone()];
        let r = oeffnen(&ex.join("c64/mein spiel"), &prog, &basis, false);
        assert!(r.neu && r.kopie && r.root == basis.join("Beispiele/c64/mein spiel"), "{r:?}");
        assert!(r.root.join("src/main.asm").is_file() && !r.root.join("build").exists(), "ohne build/");
        assert_eq!(std::fs::read_dir(basis.join("Beispiele/c64")).unwrap().count(), 1, "kein Zwischenordner übrig");
        std::fs::write(r.root.join("src/main.asm"), "; meins\n").unwrap();
        let r2 = oeffnen(&ex.join("c64/mein spiel/mein spiel.vcprj"), &prog, &basis, false);   // auch über die Projektdatei
        assert!(!r2.neu && r2.kopie && r2.root == r.root);
        assert_eq!(std::fs::read_to_string(r.root.join("src/main.asm")).unwrap(), "; meins\n", "Eigenänderung bleibt");
        let fremd = oeffnen(&t, &prog, &basis, false); assert!(!fremd.kopie && fremd.root == t, "kein Beispiel: unverändert");
        let _ = std::fs::remove_dir_all(t);
    }
    #[test] fn englisch_nimmt_den_spiegel_und_zuruecksetzen_sichert() {
        let (t, ex, basis) = aufbau("b"); let prog = vec![ex.clone()];
        let r = oeffnen(&ex.join("c64/mein spiel"), &prog, &basis, true);
        assert!(std::fs::read_to_string(r.root.join("mein spiel.vcprj")).unwrap().contains("Game"));
        assert_eq!(original_von(&r.root, &prog, &basis), Some(ex.join("c64/mein spiel")));
        assert!(original_von(&ex.join("c64/mein spiel"), &prog, &basis).is_none(), "das Original ist keine Kopie");
        std::fs::write(r.root.join("src/main.asm"), "; meins\n").unwrap();
        let s = zuruecksetzen(&r.root, &prog, &basis, false, "2026-12-12").unwrap();
        assert!(s.ends_with("mein spiel.sicherung-2026-12-12") && std::fs::read_to_string(s.join("src/main.asm")).unwrap() == "; meins\n");
        assert_eq!(std::fs::read_to_string(r.root.join("src/main.asm")).unwrap(), "; orig\n");
        let s2 = zuruecksetzen(&r.root, &prog, &basis, false, "2026-12-12").unwrap(); assert!(s2.to_string_lossy().ends_with("-2"), "zweite Sicherung am selben Tag zählt hoch");
        let _ = std::fs::remove_dir_all(t);
    }
    #[cfg(unix)]
    #[test] fn nicht_beschreibbarer_zielordner_faellt_auf_das_original_zurueck() {
        use std::os::unix::fs::PermissionsExt;
        let (t, ex, basis) = aufbau("c"); let prog = vec![ex.clone()];
        std::fs::create_dir_all(&basis).unwrap(); std::fs::set_permissions(&basis, std::fs::Permissions::from_mode(0o555)).unwrap();
        let als_root = std::fs::create_dir(basis.join("Beispiele")).is_ok();
        let r = oeffnen(&ex.join("c64/mein spiel"), &prog, &basis, false);
        std::fs::set_permissions(&basis, std::fs::Permissions::from_mode(0o755)).unwrap();
        if !als_root { assert!(!r.kopie && r.root == ex.join("c64/mein spiel")); }
        let _ = std::fs::remove_dir_all(t);
    }
}
