// SPDX-License-Identifier: GPL-3.0-or-later
//! Orte persönlicher Dateien (Einstellungen, Fensteranordnung, Ansicht): unter Windows `%APPDATA%\vintagecoder`,
//! sonst `~/.config/vintagecoder`.
use std::path::{Path, PathBuf};

/// Persönlicher Ordner des Benutzers: `HOME`, unter Windows sonst `USERPROFILE` (in Testläufen nie der echte, siehe [`env_ordner`])
pub fn home_dir() -> Option<PathBuf> { env_ordner("HOME").or_else(|| env_ordner("USERPROFILE")) }

/// Ist `exe` ein von `cargo test` gebautes Testprogramm? Unabhängig vom Aufbau des Zielordners: Testprogramme heißen `<name>-<16 Hex-Ziffern>`
/// (alter Aufbau `target/<profil>/deps/`, neuer Aufbau `target/<profil>/build/<paket>/<hash>/out/`); dazu Doctests (`rustdoctest*`).
/// Mit `cargo build`/`cargo run` gebaute und ausgelieferte Programme tragen keinen solchen Anhang.
fn ist_testprogramm(exe: &Path) -> bool {
    let hash = exe.file_stem().and_then(|s| s.to_str()).and_then(|s| s.rsplit_once('-')).is_some_and(|(_, h)| h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit()));
    hash || exe.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()).is_some_and(|n| n == "deps" || n.starts_with("rustdoctest"))
}

/// Läuft dieser Prozess in einem Testlauf? Entweder ist er selbst ein Testprogramm von `cargo test`, oder `VC_TEST_ISOLATION` ist gesetzt
/// (Tests, die `vcc` oder `vc-lsp` als eigenen Prozess starten: diese Programme erkennt man nicht an ihrem Namen).
pub fn im_testlauf() -> bool {
    static TESTPROGRAMM: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    std::env::var_os("VC_TEST_ISOLATION").is_some_and(|v| !v.is_empty()) || *TESTPROGRAMM.get_or_init(|| std::env::current_exe().ok().is_some_and(|e| ist_testprogramm(&e)))
}

/// Ersatz für den Benutzerordner im Testlauf (je Prozess ein eigener, unter dem Temp-Ordner)
fn test_home() -> PathBuf { std::env::temp_dir().join(format!("vc-test-home-{}", std::process::id())) }

/// Ordner aus einer Umgebungsvariablen (`HOME`, `USERPROFILE`, `APPDATA`, `LOCALAPPDATA`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`); leer gilt als nicht gesetzt.
/// Jeder Zugriff auf Benutzerordner geht hier durch: im Testlauf gilt ein Wert nur, wenn er unter dem Temp-Ordner liegt (vom Test selbst gesetzt),
/// sonst tritt ein eigener Temp-Ordner an seine Stelle (`XDG_*`: nicht gesetzt).
pub fn env_ordner(name: &str) -> Option<PathBuf> {
    let wert = std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    if im_testlauf() { ersatz(name, wert, &std::env::temp_dir(), &test_home()) } else { wert }
}

/// Für Programme, die gestartet werden und selbst in Benutzerordnern lesen und schreiben (Emulatoren): im Testlauf bekommen sie eigene Ordner.
/// Außerhalb eines Testlaufs bleibt der Befehl unverändert.
pub fn kind_isolieren(cmd: &mut std::process::Command) {
    if !im_testlauf() { return; }
    let h = test_home();
    let _ = std::fs::create_dir_all(&h);
    for (name, rel) in [("HOME", ""), ("USERPROFILE", ""), ("APPDATA", "AppData/Roaming"), ("LOCALAPPDATA", "AppData/Local"), ("XDG_CONFIG_HOME", ".config"), ("XDG_CACHE_HOME", ".cache"), ("XDG_STATE_HOME", ".local/state"), ("XDG_DATA_HOME", ".local/share")] {
        let ordner = if rel.is_empty() { h.clone() } else { h.join(rel) };
        // VICE unter Windows bricht ab, wenn es die Ordner nicht gibt
        let _ = std::fs::create_dir_all(&ordner);
        cmd.env(name, ordner);
    }
}

fn ersatz(name: &str, wert: Option<PathBuf>, temp: &Path, eigen: &Path) -> Option<PathBuf> {
    if let Some(w) = wert.filter(|w| w.starts_with(temp)) { return Some(w); }
    match name {
        "HOME" | "USERPROFILE" => Some(eigen.to_path_buf()),
        "APPDATA" => Some(eigen.join("AppData").join("Roaming")),
        "LOCALAPPDATA" => Some(eigen.join("AppData").join("Local")),
        _ => None,
    }
}

/// Ordner für Einstellungen und Layout (wird beim Schreiben bei Bedarf angelegt).
/// `VC_CONFIG_DIR` ersetzt ihn (Tests, Prüfpakete); in einem Testlauf ([`im_testlauf`]) ohne diese Variable liefert er einen eigenen Temp-Ordner,
/// **nie** die echte Konfiguration des Benutzers (Tests dürfen dort nichts lesen oder überschreiben).
pub fn config_dir() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("VC_CONFIG_DIR").filter(|d| !d.is_empty()) { return Some(PathBuf::from(d)); }
    if im_testlauf() { return Some(std::env::temp_dir().join(format!("vc-test-config-{}", std::process::id()))); }
    #[cfg(windows)]
    if let Some(a) = env_ordner("APPDATA") { return Some(a.join("vintagecoder")); }
    unix_config_dir()
}

#[cfg(target_os = "linux")]
fn unix_config_dir() -> Option<PathBuf> {
    let xdg = env_ordner("XDG_CONFIG_HOME");
    linux_config_dir(xdg.as_deref(), home_dir().as_deref())
}

#[cfg(not(target_os = "linux"))]
fn unix_config_dir() -> Option<PathBuf> { Some(home_dir()?.join(".config").join("vintagecoder")) }

/// Linux: `$XDG_CONFIG_HOME/vintagecoder` (nur absolute Pfade, wie in der XDG-Spezifikation), sonst `~/.config/vintagecoder`.
/// Gab es bisher nur den alten Ordner unter `~/.config` und im XDG-Ordner noch keinen, bleibt es dabei (keine stille Verlagerung der Einstellungen).
pub fn linux_config_dir(xdg: Option<&std::path::Path>, home: Option<&std::path::Path>) -> Option<PathBuf> {
    let legacy = home.map(|h| h.join(".config").join("vintagecoder"));
    match xdg.filter(|x| x.is_absolute()) {
        Some(x) => {
            let new = x.join("vintagecoder");
            match &legacy { Some(l) if !new.exists() && l.exists() => legacy, _ => Some(new) }
        }
        None => legacy,
    }
}

/// `~/` am Anfang eines Pfades durch den persönlichen Ordner ersetzen
pub fn expand_home(p: &str) -> String {
    match (p.strip_prefix("~/"), home_dir()) { (Some(rest), Some(h)) => h.join(rest).to_string_lossy().into_owned(), _ => p.to_string() }
}

#[cfg(test)]
mod tests {
    #[test] fn tests_beruehren_nie_die_echte_konfiguration() {
        if std::env::var_os("VC_CONFIG_DIR").is_some() { return; }
        let d = config_dir().unwrap(); assert!(d.starts_with(std::env::temp_dir()), "{}", d.display());
    }
    use super::*;

    #[test]
    fn testprogramme_werden_in_beiden_zielordner_aufbauten_erkannt() {
        for p in ["/t/debug/deps/vc_core-0123456789abcdef", "/t/debug/build/vc-shell/a6b64787d7a5b031/out/vc_shell_lib-a6b64787d7a5b031", "C:/t/debug/build/vc-asm/a3090d86d85ab29d/out/vc_asm-a3090d86d85ab29d.exe", "/tmp/rustdoctestAbC/rust_out"] {
            assert!(ist_testprogramm(Path::new(p)), "{p}");
        }
        for p in ["/t/debug/vintagecoder", "/t/release/vcc", "/t/debug/vc-lsp", "/usr/bin/vintagecoder", "C:/Program Files/VintageCoder/vintagecoder.exe", "/t/debug/vintagecoder-0.4.0"] {
            assert!(!ist_testprogramm(Path::new(p)), "{p}");
        }
        assert!(im_testlauf(), "dieser Test selbst: {:?}", std::env::current_exe());
    }

    #[test]
    fn im_testlauf_gelten_nur_benutzerordner_unter_dem_temp_ordner() {
        let (t, e) = (Path::new("/tmp"), Path::new("/tmp/eigen"));
        assert_eq!(ersatz("HOME", Some("/home/a".into()), t, e), Some(e.to_path_buf()));
        assert_eq!(ersatz("HOME", Some("/tmp/x".into()), t, e), Some("/tmp/x".into()));
        assert_eq!(ersatz("APPDATA", Some("C:/Users/a/AppData/Roaming".into()), t, e), Some(e.join("AppData").join("Roaming")));
        assert_eq!(ersatz("XDG_CONFIG_HOME", Some("/home/a/.config".into()), t, e), None);
        assert!(home_dir().unwrap().starts_with(std::env::temp_dir()));
    }

    #[test]
    fn expands_home_only_at_the_start() {
        let h = home_dir().expect("HOME oder USERPROFILE gesetzt");
        assert!(expand_home("~/x/y").starts_with(h.to_string_lossy().as_ref()));
        assert!(expand_home("~/x/y").ends_with("y"));
        assert_eq!(expand_home("/a/~/b"), "/a/~/b");
        assert_eq!(expand_home("ohne"), "ohne");
    }

    #[test]
    fn linux_xdg_regeln() {
        // Windows: ein absoluter Pfad braucht ein Laufwerk (sonst gilt "/x" als nicht absolut)
        let (h, x) = if cfg!(windows) { (std::path::Path::new("C:/nonexistent-h"), std::path::Path::new("C:/nonexistent-x")) } else { (std::path::Path::new("/nonexistent-h"), std::path::Path::new("/nonexistent-x")) };
        assert_eq!(linux_config_dir(None, Some(h)).unwrap(), h.join(".config/vintagecoder"));
        assert_eq!(linux_config_dir(Some(x), Some(h)).unwrap(), x.join("vintagecoder"));
        assert_eq!(linux_config_dir(Some(std::path::Path::new("relativ")), Some(h)).unwrap(), h.join(".config/vintagecoder"));
    }

    /// Hermetisch: die Umgebungsvariable wird im Test gesetzt und entfernt (nicht vom Aufrufer geerbt) und danach wiederhergestellt;
    /// beide Werte liegen im Temp-Ordner, damit der Test `tests_beruehren_nie_die_echte_konfiguration` nebenher nichts anderes sieht.
    #[test]
    fn config_dir_is_below_a_user_folder() {
        let alt = std::env::var_os("VC_CONFIG_DIR");
        let eigen = std::env::temp_dir().join(format!("vc-test-config-explizit-{}", std::process::id()));
        std::env::set_var("VC_CONFIG_DIR", &eigen);
        assert_eq!(config_dir().unwrap(), eigen, "VC_CONFIG_DIR gilt");
        std::env::remove_var("VC_CONFIG_DIR");
        let d = config_dir().expect("Konfigurationsordner");
        assert!(d.to_string_lossy().contains("vc-test-config"), "{}", d.display());
        match alt { Some(v) => std::env::set_var("VC_CONFIG_DIR", v), None => {} }
    }
}
