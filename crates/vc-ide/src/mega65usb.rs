// SPDX-License-Identifier: GPL-3.0-or-later
//! Diskettenabbilder über **USB** auf die SD-Karte eines MEGA65 (`vc_emu::m65usbsd`). Unabhängig vom Ethernet-Weg: eigene Verbindung,
//! eigener Ablauf, kein gemeinsamer Zustand.
//!
//! **Am Gerät ungeprüft und deshalb abgeschaltet.** Aktiv nur mit der Umgebungsvariable `VC_M65_USB_DISK=1`
//! (Abnahme nach `docs/handpruefung-mega65-d64-usb.md`); sonst verhält sich F5 über USB wie bisher und überträgt nur das Programm.
use crate::settings::Machine;
use std::path::Path;
use std::time::Duration;
use vc_emu::m65sd::{self, Fehler};

/// Ist der ungeprüfte USB-Weg für Disketten eingeschaltet?
pub fn freigegeben() -> bool { std::env::var_os("VC_M65_USB_DISK").is_some_and(|v| v == "1") }

/// Lässt sich das Abbild an dieser Maschine mitgeben? Prüft alles, was ohne das Gerät geht; liefert Name und Inhalt.
fn vorbereiten(m: &Machine, image: &Path) -> Result<(String, Vec<u8>), String> {
    if m.kind != "mega65" { return Err(vc_i18n::t!("mega65net-ethernet-uebertragung-gibt-es-nur-fuer")); }
    if !image.extension().is_some_and(|e| e.eq_ignore_ascii_case("d81") || e.eq_ignore_ascii_case("d64")) { return Err(vc_i18n::t!("mega65net-nur-d81-d64")); }
    crate::settings::mega65_spec(m)?;
    let daten = std::fs::read(image).map_err(|e| vc_i18n::t!("mega65net-p1-datei-nicht-gefunden-erst-bauen", p1 = format!("{}: {e}", image.display())))?;
    let datei = image.file_name().map(|n| n.to_string_lossy().into_owned()).ok_or_else(|| vc_i18n::t!("mega65net-p1-kein-dateiname", p1 = image.display()))?;
    let name = m65sd::sd_name(&datei);
    m65sd::pruefen(&name, &daten)?;
    crate::mega65net::sd_ordner(m)?;
    Ok((name, daten))
}

/// Wie [`crate::mega65net::diskette_moeglich`], für den USB-Weg
pub fn diskette_moeglich(m: &Machine, image: &Path) -> Result<(), String> { vorbereiten(m, image).map(|_| ()) }

/// Wie [`crate::mega65net::zweite_moeglich`], für den USB-Weg
pub fn zweite_moeglich(m: &Machine, erste: &Path, zweite: &Path) -> Result<(), String> { zweite_vorbereiten(m, erste, zweite).map(|_| ()) }

fn zweite_vorbereiten(m: &Machine, erste: &Path, zweite: &Path) -> Result<(String, Vec<u8>), String> {
    let (name, daten) = vorbereiten(m, zweite)?;
    if vorbereiten(m, erste)?.0 == name { return Err(vc_i18n::t!("mega65net-lw9-gleicher-name", name = &name).to_string()); }
    Ok((name, daten))
}

/// Abbild auf die Karte legen und einhängen; mit `programm` danach dieses PRG laden (und starten, wenn die Maschine das will).
/// `ersetzen`: der Name auf der Karte, dessen Ersetzen der Nutzer bestätigt hat.
pub fn diskette(m: &Machine, image: &Path, programm: Option<&Path>, ersetzen: Option<&str>, zweite: Option<&Path>) -> Result<String, Fehler> {
    if !freigegeben() { return Err(vc_i18n::t!("launch-eine-diskette-laesst-sich-nur-ueber").into()); }
    let (name, daten) = vorbereiten(m, image)?;
    let neun = zweite.map(|z| zweite_vorbereiten(m, image, z)).transpose()?;
    // das Programm vorab lesen, damit ein Fehler hier nichts auf der Karte hinterlässt
    let prg = programm.map(|p| std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))).transpose()?;
    if prg.as_ref().is_some_and(|b| b.len() <= 2) { return Err(vc_i18n::t!("emu-m65eth-prg-zu-kurz").into()); }
    let ordner = crate::mega65net::sd_ordner(m)?;
    let mut mm = vc_emu::Mega65::connect(&crate::settings::mega65_spec(m)?)?;
    let bestaetigt = crate::mega65net::bestaetigte(m, ersetzen);
    let darf = |n: &str| m.sd_overwrite || bestaetigt.iter().any(|b| *b == m65sd::mit_ordner(&ordner, n));
    let auftrag = vc_emu::m65usbsd::Auftrag { ordner: &ordner, name: &name, daten: &daten, ersetzen: darf(&name), zweite: neun.as_ref().map(|(n, d)| vc_emu::m65sd::Zweite { name: n, daten: d, ersetzen: darf(n) }) };
    let mut zuletzt = u32::MAX;
    let kopie = vc_emu::m65usbsd::diskette(&mut mm, &auftrag, Default::default(), &mut |i, n| crate::mega65net::fortschritt_weitergeben(i, n, &mut zuletzt))?;
    let sd = crate::mega65net::sd_pfad(&ordner, &name);
    let lw9 = crate::mega65net::lw9_text(&kopie, neun.as_ref().map(|(n, _)| crate::mega65net::sd_pfad(&ordner, n)).as_deref());
    let kopie = crate::mega65net::kopie_text(&kopie);
    let ungeprueft = vc_i18n::t!("mega65net-usb-disk-ungeprueft");
    let ergebnis = match prg {
        None => vc_i18n::t!("mega65net-eigen-sd-eingehaengt", name = m.display_name(), sd = &sd, kopie = kopie, ungeprueft = ungeprueft),
        Some(prg) => {
            use vc_emu::Backend;
            // das Hilfsprogramm ist gerade erst ins BASIC zurückgekehrt
            std::thread::sleep(Duration::from_millis(300));
            let load = u16::from_le_bytes([prg[0], prg[1]]);
            mm.load_prg(&prg, crate::debug::sys_target(&prg).unwrap_or(load))?;
            if m.run_after { mm.cont()?; }
            vc_i18n::t!("mega65net-eigen-sd-gestartet", name = m.display_name(), sd = &sd, kopie = kopie, aktion = if m.run_after { vc_i18n::t!("mega65net-gestartet") } else { vc_i18n::t!("mega65net-geladen") }, ungeprueft = ungeprueft)
        }
    };
    mm.detach();
    Ok(format!("{}{lw9}", ergebnis.trim_end()))
}
