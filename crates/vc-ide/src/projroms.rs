// SPDX-License-Identifier: GPL-3.0-or-later
//! ROMs im Projekt (`<Projekt>/roms/<system>/`): auflisten, hineinkopieren, entfernen. Sie haben beim Start Vorrang vor dem ROM-Verzeichnis
//! (Suchort „Projekt“ in `vc_roms`). Betrachtet wird nur der Projektordner; Benutzerordner und fremde Fundorte bleiben außen vor.
use std::io::Write;
use std::path::{Path, PathBuf};
use vc_roms::{systems, RomEnv, RomStore};

/// Größer ist kein ROM-Abbild (wie die Erkennungsgrenze des ROM-Dienstes)
const MAX: u64 = 1 << 20;

#[derive(Debug, Clone)]
pub struct Eintrag {
    /// Pfad relativ zum Projektordner, mit `/`
    pub rel: String,
    pub file: String,
    pub system: Option<String>,
    pub role: Option<String>,
    /// Bezeichnung aus dem Katalog; `None` = unbekannte Revision
    pub revision: Option<String>,
    pub size: u64,
    pub sha256: String,
    /// Diese Datei wird beim Start für die Rolle genommen
    pub used: bool,
}

#[derive(Debug, Default)]
pub struct Ergebnis {
    pub added: Vec<String>,
    /// gleicher Inhalt liegt schon im Projekt
    pub present: Vec<String>,
    /// Dateiname (nicht als ROM dieses Systems erkannt, zu groß, nicht lesbar)
    pub rejected: Vec<String>,
}

fn dienst(root: &Path) -> RomStore { RomStore::new(RomEnv { project_dir: Some(root.to_path_buf()), ..Default::default() }) }

/// Verknüpfungen auf dem Weg nach `roms/<system>/` führen aus dem Projekt heraus: dort wird weder geschrieben noch gelöscht
fn ohne_verknuepfung(root: &Path, rel: &Path) -> bool {
    let mut p = root.to_path_buf();
    rel.components().all(|c| { p.push(c); !std::fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_symlink()) })
}

pub fn liste(root: &Path) -> Vec<Eintrag> {
    let store = dienst(root);
    let mut v: Vec<Eintrag> = store.found().iter().filter_map(|f| {
        let r = f.path.strip_prefix(root).ok()?;
        if !ohne_verknuepfung(root, r) || f.size > MAX { return None; }
        let data = std::fs::read(&f.path).ok()?;
        let rolle = store.role_of(f);
        let used = rolle.as_ref().is_some_and(|(s, ro)| store.resolve(s, ro).path.as_deref() == Some(f.path.as_path()));
        Some(Eintrag {
            rel: r.to_string_lossy().replace('\\', "/"), file: f.file_name(),
            system: rolle.as_ref().map(|x| x.0.clone()).or_else(|| f.hint.clone()), role: rolle.map(|x| x.1),
            revision: store.known_entry(f).map(|k| k.label.clone()), size: f.size, sha256: vc_emu::install::sha256_hex(&data), used,
        })
    }).collect();
    v.sort_by(|a, b| a.rel.cmp(&b.rel));
    v
}

/// Dateien nach `roms/<system>/` kopieren. Nur als ROM dieses Systems erkannte Dateien; Vorhandenes wird nie überschrieben.
pub fn hinzu(root: &Path, system: &str, quellen: &[PathBuf]) -> Result<Ergebnis, String> {
    let sd = systems::system(system).ok_or_else(|| vc_i18n::t!("projrom-system", system = system))?;
    let rel = Path::new("roms").join(sd.id);
    if !ohne_verknuepfung(root, &rel) { return Err(vc_i18n::t!("projrom-verknuepfung")); }
    let ziel = root.join(&rel);
    let store = dienst(root);
    let mut r = Ergebnis::default();
    for q in quellen {
        let name = q.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let klein = name.to_lowercase();
        // Textdateien übergeht der ROM-Dienst; versteckte Dateien ebenso
        let passt = !name.is_empty() && !name.starts_with('.') && ![".txt", ".md", ".json"].iter().any(|e| klein.ends_with(e))
            && std::fs::metadata(q).is_ok_and(|m| m.is_file() && m.len() > 0 && m.len() <= MAX)
            && store.identify_file(q, Some(sd.id)).is_some_and(|f| store.role_of(&f).is_some());
        let data = if passt { std::fs::read(q).ok() } else { None };
        let Some(data) = data else { r.rejected.push(name); continue };
        let hash = vc_emu::install::sha256_hex(&data);
        if liste(root).iter().any(|e| e.sha256 == hash && e.system.as_deref() == Some(sd.id)) { r.present.push(name); continue; }
        std::fs::create_dir_all(&ziel).map_err(|e| format!("{}: {e}", ziel.display()))?;
        let (stamm, endung) = match name.rsplit_once('.') { Some((s, e)) => (s.to_string(), format!(".{e}")), None => (name.clone(), String::new()) };
        let mut n = 1;
        let neu = loop {
            let kandidat = if n == 1 { name.clone() } else { format!("{stamm}-{n}{endung}") };
            match std::fs::OpenOptions::new().write(true).create_new(true).open(ziel.join(&kandidat)) {
                Ok(mut f) => { f.write_all(&data).map_err(|e| format!("{kandidat}: {e}"))?; break kandidat; }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
                Err(e) => return Err(format!("{kandidat}: {e}")),
            }
        };
        r.added.push(format!("roms/{}/{neu}", sd.id));
    }
    if !r.added.is_empty() { gitignore(root); }
    Ok(r)
}

/// `roms/` nicht versehentlich in ein Repository übernehmen; vorhandene Zeilen bleiben
fn gitignore(root: &Path) {
    let p = root.join(".gitignore");
    if std::fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_symlink()) { return; }
    let alt = match std::fs::read_to_string(&p) { Ok(t) => t, Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(), Err(_) => return };
    if alt.lines().any(|l| matches!(l.trim(), "roms" | "roms/" | "/roms" | "/roms/")) { return; }
    let umbruch = if alt.is_empty() || alt.ends_with('\n') { "" } else { "\n" };
    let _ = std::fs::write(&p, format!("{alt}{umbruch}roms/\n"));
}

/// Eine aufgelistete ROM-Datei aus dem Projekt löschen (nichts anderes)
pub fn entfernen(root: &Path, rel: &str) -> Result<(), String> {
    if !liste(root).iter().any(|e| e.rel == rel) { return Err(vc_i18n::t!("projrom-nicht-gefunden", file = rel)); }
    std::fs::remove_file(root.join(rel)).map_err(|e| format!("{rel}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("vc_projrom_{}_{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("quelle")).unwrap();
        std::fs::create_dir_all(d.join("projekt")).unwrap();
        d
    }
    /// Erfundener Inhalt in ROM-Größe
    fn lege(p: &Path, wert: u8, n: usize) -> PathBuf { std::fs::write(p, vec![wert; n]).unwrap(); p.to_path_buf() }

    #[test]
    fn kopieren_auflisten_entfernen() {
        let t = tmp("a");
        let (q, root) = (t.join("quelle"), t.join("projekt"));
        std::fs::write(root.join(".gitignore"), "build/").unwrap();
        let k = lege(&q.join("kernal.rom"), 1, 8192);
        let falsch = lege(&q.join("notiz.bin"), 2, 100);
        let r = hinzu(&root, "c64", &[k.clone(), falsch]).unwrap();
        assert_eq!(r.added, ["roms/c64/kernal.rom"]);
        assert_eq!(r.rejected, ["notiz.bin"]);
        assert_eq!(std::fs::read_to_string(root.join(".gitignore")).unwrap(), "build/\nroms/\n");
        // zweites Mal: gleicher Inhalt; anderer Inhalt unter gleichem Namen überschreibt nichts
        assert_eq!(hinzu(&root, "c64", &[k]).unwrap().present, ["kernal.rom"]);
        let anders = lege(&q.join("kernal.rom"), 3, 8192);
        assert_eq!(hinzu(&root, "c64", &[anders]).unwrap().added, ["roms/c64/kernal-2.rom"]);
        let l = liste(&root);
        assert_eq!(l.len(), 2);
        assert!(l.iter().all(|e| e.role.as_deref() == Some("kernal") && e.revision.is_none() && e.sha256.len() == 64));
        assert_eq!(l.iter().filter(|e| e.used).count(), 1);
        assert_eq!(std::fs::read_to_string(root.join(".gitignore")).unwrap(), "build/\nroms/\n");
        entfernen(&root, "roms/c64/kernal-2.rom").unwrap();
        assert_eq!(liste(&root).len(), 1);
        assert!(q.join("kernal.rom").is_file(), "die Quelle bleibt");
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn entfernen_nur_aufgelistete_dateien() {
        let t = tmp("b");
        let root = t.join("projekt");
        std::fs::write(root.join("main.asm"), "rts").unwrap();
        let draussen = lege(&t.join("kernal.rom"), 1, 8192);
        for rel in ["main.asm", "../kernal.rom", "roms/../main.asm", "roms/c64/fehlt.rom"] { assert!(entfernen(&root, rel).is_err(), "{rel}"); }
        assert!(draussen.is_file() && root.join("main.asm").is_file());
        assert!(hinzu(&root, "gibtsnicht", &[draussen]).is_err());
        let _ = std::fs::remove_dir_all(&t);
    }

    #[cfg(unix)]
    #[test]
    fn verknuepfter_rom_ordner_wird_nicht_angefasst() {
        let t = tmp("c");
        let (q, root) = (t.join("quelle"), t.join("projekt"));
        std::fs::create_dir_all(q.join("c64")).unwrap();
        let fremd = lege(&q.join("c64/kernal.rom"), 1, 8192);
        std::os::unix::fs::symlink(&q, root.join("roms")).unwrap();
        assert!(liste(&root).is_empty());
        assert!(entfernen(&root, "roms/c64/kernal.rom").is_err());
        assert!(hinzu(&root, "c64", std::slice::from_ref(&fremd)).is_err());
        assert!(fremd.is_file());
        let _ = std::fs::remove_dir_all(&t);
    }
}
