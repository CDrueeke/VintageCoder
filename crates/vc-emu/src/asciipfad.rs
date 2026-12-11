// SPDX-License-Identifier: GPL-3.0-or-later
//! VICE unter Windows öffnet keine Datei, deren Pfad Zeichen außerhalb von ASCII enthält („Cannot open file“, belegt mit 3.6.1, 3.7 und 3.9),
//! auch nicht, wenn nur der Benutzername oder ein Ordner darüber einen Umlaut trägt. Deshalb bekommt VICE dort nur ASCII-Pfade:
//!
//! 1. der 8.3-Kurzname von Windows (dieselbe Datei, nichts wird kopiert),
//! 2. sonst (Kurznamen je Laufwerk abschaltbar) eine feste Verknüpfung in einem Ordner mit ASCII-Pfad (dieselbe Datei),
//! 3. sonst (anderes Laufwerk) eine Kopie; was der Emulator darin ändert oder neu anlegt, kommt beim Wegräumen an den echten Ort.
//!
//! Ein relativer Name mit gesetztem Arbeitsordner reicht nicht: er hilft nicht, wenn der Dateiname selbst Umlaute hat, und verschöbe
//! relative Angaben des Benutzers. Die Wahl ist reine Pfadlogik ([`umschreiben`]) und damit auf jedem System prüfbar.
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Schalter, deren Wert eine Datei ist, die VICE erst schreibt
const AUSGABEN: [&str; 5] = ["-exitscreenshot", "-exitscreenshotvicii", "-exitscreenshotvdc", "-logfile", "-monlogname"];

/// Was die Umschreibung vom System braucht
pub struct Umgebung<'a> {
    /// Kurzname einer vorhandenen Datei oder eines Ordners
    pub kurz: &'a dyn Fn(&Path) -> Option<PathBuf>,
    /// Orte für Verknüpfungen und Kopien, der erste mit ASCII-Pfad und Schreibrecht gewinnt
    pub orte: Vec<PathBuf>,
    /// feste Verknüpfungen versuchen
    pub verknuepfen: bool,
}

/// Verknüpfungen und Kopien eines Emulatorlaufs. Erst wegwerfen, wenn der Emulator beendet ist: dann wird zurückgeschrieben und aufgeräumt.
#[derive(Default, Debug)]
pub struct Ablage {
    ordner: Option<PathBuf>,
    nummer: u32,
    /// (Kopie, echte Datei, Inhalt beim Anlegen; `None` bei einer Ausgabedatei)
    kopien: Vec<(PathBuf, PathBuf, Option<Vec<u8>>)>,
}

impl Ablage {
    /// Wurde nichts angelegt (dann gibt es beim Ende nichts zu tun)?
    pub fn leer(&self) -> bool { self.ordner.is_none() }

    /// Neuer Platz für eine Datei namens `ziel` (je Datei ein Unterordner, damit gleiche Namen sich nicht treffen)
    fn platz(&mut self, ziel: &Path, u: &Umgebung) -> Option<PathBuf> {
        if self.ordner.is_none() { self.ordner = u.orte.iter().find_map(|o| neuer_ordner(o, u)); }
        self.nummer += 1;
        let d = self.ordner.as_ref()?.join(self.nummer.to_string());
        std::fs::create_dir(&d).ok()?;
        let name: String = ziel.file_name()?.to_string_lossy().chars().map(|c| if c.is_ascii() { c } else { '_' }).collect();
        Some(d.join(name))
    }
}

impl Drop for Ablage {
    fn drop(&mut self) {
        let mut verloren = false;
        for (kopie, echt, vorher) in &self.kopien {
            let Ok(jetzt) = std::fs::read(kopie) else { continue };
            if vorher.as_ref() == Some(&jetzt) { continue; }
            if let Err(e) = std::fs::write(echt, jetzt) { verloren = true; eprintln!("{} -> {}: {e}", kopie.display(), echt.display()); }
        }
        // Ließ sich etwas nicht zurückschreiben, bleibt der Ordner liegen
        if let Some(d) = self.ordner.take().filter(|_| !verloren) { let _ = std::fs::remove_dir_all(d); }
    }
}

fn ascii(p: &Path) -> bool { p.to_str().is_some_and(str::is_ascii) }
fn kurz_ascii(p: &Path, u: &Umgebung) -> Option<PathBuf> { (u.kurz)(p).filter(|k| ascii(k)) }

fn neuer_ordner(ort: &Path, u: &Umgebung) -> Option<PathBuf> {
    static NR: AtomicU64 = AtomicU64::new(0);
    let ort = if ascii(ort) { ort.to_path_buf() } else { kurz_ascii(ort, u)? };
    for _ in 0..100 {
        let d = ort.join(format!("vc-emu-{}-{}", std::process::id(), NR.fetch_add(1, Ordering::SeqCst)));
        match std::fs::create_dir(&d) { Ok(()) => return Some(d), Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {} Err(_) => return None }
    }
    None
}

fn eingabe(p: &Path, u: &Umgebung, a: &mut Ablage) -> Option<PathBuf> {
    if let Some(k) = kurz_ascii(p, u) { return Some(k); }
    // Ordner lassen sich weder verknüpfen noch kopieren: sie bleiben, wie sie sind
    if !p.is_file() { return None; }
    let neu = a.platz(p, u)?;
    if u.verknuepfen && std::fs::hard_link(p, &neu).is_ok() { return Some(neu); }
    let inhalt = std::fs::read(p).ok()?;
    std::fs::write(&neu, &inhalt).ok()?;
    a.kopien.push((neu.clone(), p.to_path_buf(), Some(inhalt)));
    Some(neu)
}

fn ausgabe(p: &Path, u: &Umgebung, a: &mut Ablage) -> Option<PathBuf> {
    if p.exists() { if let Some(k) = kurz_ascii(p, u) { return Some(k); } }
    let eltern = p.parent().filter(|e| !e.as_os_str().is_empty()).unwrap_or(Path::new("."));
    if let Some(name) = p.file_name().filter(|n| ascii(Path::new(n))) {
        if let Some(k) = if ascii(eltern) { Some(eltern.to_path_buf()) } else { kurz_ascii(eltern, u) } { return Some(k.join(name)); }
    }
    let neu = a.platz(p, u)?;
    a.kopien.push((neu.clone(), p.to_path_buf(), None));
    Some(neu)
}

/// Argumente mit Zeichen außerhalb von ASCII, die eine Datei oder einen Ordner nennen, durch ASCII-Pfade ersetzen; alles andere bleibt.
/// Gelingt das nicht, bleibt das Argument stehen (VICE meldet dann selbst, dass es die Datei nicht öffnen kann).
pub fn umschreiben(args: &[String], u: &Umgebung) -> (Vec<String>, Ablage) {
    let mut a = Ablage::default();
    let neu = args.iter().enumerate().map(|(i, arg)| {
        if arg.is_ascii() { return arg.clone(); }
        let p = Path::new(arg);
        let schreibt = i > 0 && AUSGABEN.contains(&args[i - 1].as_str());
        // `-autostart abbild:programm`: nur der Teil vor dem letzten Doppelpunkt ist eine Datei
        if i > 0 && args[i - 1] == "-autostart" && !p.exists() {
            if let Some((datei, programm)) = arg.rsplit_once(':').filter(|(d, _)| Path::new(d).is_file()) {
                let neu = if datei.is_ascii() { None } else { eingabe(Path::new(datei), u, &mut a).and_then(|r| r.to_str().map(String::from)) };
                return neu.map_or_else(|| arg.clone(), |n| format!("{n}:{programm}"));
            }
        }
        let r = if schreibt { ausgabe(p, u, &mut a) } else if p.exists() { eingabe(p, u, &mut a) } else { None };
        r.and_then(|r| r.to_str().map(String::from)).unwrap_or_else(|| arg.clone())
    }).collect();
    (neu, a)
}

#[cfg(windows)]
fn windows_kurzname(p: &Path) -> Option<PathBuf> {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    #[link(name = "kernel32")]
    extern "system" { fn GetShortPathNameW(lang: *const u16, kurz: *mut u16, groesse: u32) -> u32; }
    let lang: Vec<u16> = p.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut puffer = vec![0u16; 32768];
    // SAFETY: `lang` ist nullterminiert, die Größe passt zum Puffer
    let n = unsafe { GetShortPathNameW(lang.as_ptr(), puffer.as_mut_ptr(), puffer.len() as u32) } as usize;
    (n > 0 && n < puffer.len()).then(|| PathBuf::from(std::ffi::OsString::from_wide(&puffer[..n])))
}
#[cfg(not(windows))]
fn windows_kurzname(_p: &Path) -> Option<PathBuf> { None }

/// Argumente für einen VICE-Start. Außerhalb von Windows unverändert. Zur Prüfung der Ersatzwege: `VC_VICE_ASCII=link` lässt die
/// Kurznamen weg, `VC_VICE_ASCII=kopie` auch die Verknüpfungen.
pub fn fuer_vice(args: &[String]) -> (Vec<String>, Ablage) {
    if !cfg!(windows) { return (args.to_vec(), Ablage::default()); }
    let weg = std::env::var("VC_VICE_ASCII").unwrap_or_default();
    let ohne_kurz = weg == "link" || weg == "kopie";
    let kurz = move |p: &Path| if ohne_kurz { None } else { windows_kurzname(p) };
    let mut orte = vec![std::env::temp_dir()];
    orte.extend(["ProgramData", "PUBLIC"].iter().filter_map(std::env::var_os).map(PathBuf::from));
    umschreiben(args, &Umgebung { kurz: &kurz, orte, verknuepfen: weg != "kopie" })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ordner(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("vc_ascii_{n}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(d.join("Prüfstand")).unwrap(); std::fs::create_dir_all(d.join("ablage")).unwrap(); d }
    fn s(p: &Path) -> String { p.to_str().unwrap().to_string() }
    fn ohne(_: &Path) -> Option<PathBuf> { None }

    #[test] fn autostart_mit_programmname_schreibt_nur_den_dateiteil_um() {
        let d = std::env::temp_dir().join(format!("vc_ascii_programm_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("ablage")).unwrap();
        let img = d.join("ä.d64"); std::fs::write(&img, b"x").unwrap();
        let ohne = |_: &Path| None;
        let u = Umgebung { kurz: &ohne, orte: vec![d.join("ablage")], verknuepfen: false };
        // der Ablageort selbst muss ASCII sein; der Temp-Ordner ist es
        let (neu, _ablage) = umschreiben(&["-autostart".into(), format!("{}:spiel", img.to_str().unwrap())], &u);
        assert!(neu[1].is_ascii() && neu[1].ends_with(".d64:spiel"), "{neu:?}");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test] fn ascii_und_keine_dateien_bleiben() {
        let d = ordner("bleibt");
        let a = vec!["-autostart".to_string(), "/gibt/es/nicht.prg".into(), "-keybuf".into(), "ä".into()];
        let (neu, ab) = umschreiben(&a, &Umgebung { kurz: &ohne, orte: vec![d.join("ablage")], verknuepfen: true });
        assert_eq!(neu, a); assert!(ab.ordner.is_none());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test] fn kurzname_geht_vor_und_legt_nichts_an() {
        let d = ordner("kurz"); let prg = d.join("Prüfstand/main.prg"); std::fs::write(&prg, b"x").unwrap();
        let k = |p: &Path| Some(PathBuf::from(p.to_str().unwrap().replace("Prüfstand", "PRFSTA~1")));
        let u = Umgebung { kurz: &k, orte: vec![d.join("ablage")], verknuepfen: true };
        let foto = d.join("Prüfstand/foto.png");
        let (neu, ab) = umschreiben(&["-autostart".into(), s(&prg), "-exitscreenshot".into(), s(&foto)], &u);
        assert_eq!(neu[1], s(&d.join("PRFSTA~1/main.prg")));
        assert_eq!(neu[3], s(&d.join("PRFSTA~1").join("foto.png")), "Ausgabe: Kurzname des Ordners, Datei gibt es noch nicht");
        assert!(ab.ordner.is_none());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test] fn verknuepfung_schreibt_in_die_echte_datei() {
        let d = ordner("link"); let img = d.join("Prüfstand/Spielstände.d64"); std::fs::write(&img, b"alt").unwrap();
        // ein Kurzname, der selbst nicht ASCII ist (8.3 abgeschaltet), zählt nicht
        let k = |p: &Path| Some(p.to_path_buf());
        let (neu, ab) = umschreiben(&["-8".into(), s(&img)], &Umgebung { kurz: &k, orte: vec![d.join("ablage")], verknuepfen: true });
        assert!(neu[1].is_ascii() || !d.to_str().unwrap().is_ascii(), "{neu:?}");
        assert!(neu[1].ends_with("Spielst_nde.d64"), "{neu:?}");
        std::fs::write(&neu[1], b"neu").unwrap();
        assert_eq!(std::fs::read(&img).unwrap(), b"neu", "dieselbe Datei");
        drop(ab);
        assert!(!Path::new(&neu[1]).exists() && img.exists());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test] fn kopie_wird_zurueckgeschrieben_und_ausgabe_kommt_an() {
        let d = ordner("kopie"); let img = d.join("Prüfstand/a.d64"); std::fs::write(&img, b"alt").unwrap();
        let rom = d.join("Prüfstand/kernal.bin"); std::fs::write(&rom, b"rom").unwrap();
        let foto = d.join("Prüfstand/Föto.png");
        let u = Umgebung { kurz: &ohne, orte: vec![d.join("fehlt"), d.join("ablage")], verknuepfen: false };
        let (neu, ab) = umschreiben(&["-8".into(), s(&img), "-kernal".into(), s(&rom), "-exitscreenshot".into(), s(&foto)], &u);
        for i in [1, 3, 5] { assert!(neu[i].starts_with(&s(&d.join("ablage"))), "{neu:?}"); }
        std::fs::write(&neu[1], b"gespeichert").unwrap(); std::fs::write(&neu[5], b"bild").unwrap();
        std::fs::write(&rom, b"inzwischen neu").unwrap();
        assert!(!foto.exists() && std::fs::read(&img).unwrap() == b"alt");
        drop(ab);
        assert_eq!(std::fs::read(&img).unwrap(), b"gespeichert");
        assert_eq!(std::fs::read(&foto).unwrap(), b"bild");
        assert_eq!(std::fs::read(&rom).unwrap(), b"inzwischen neu", "eine unveränderte Kopie überschreibt nichts");
        assert_eq!(std::fs::read_dir(d.join("ablage")).unwrap().count(), 0, "aufgeräumt");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test] fn ohne_ascii_ort_bleibt_das_argument() {
        let d = ordner("ohneort"); let prg = d.join("Prüfstand/a.prg"); std::fs::write(&prg, b"x").unwrap();
        let (neu, _) = umschreiben(&[s(&prg)], &Umgebung { kurz: &ohne, orte: vec![d.join("Prüfstand")], verknuepfen: true });
        assert_eq!(neu, vec![s(&prg)]);
        let _ = std::fs::remove_dir_all(d);
    }
}
