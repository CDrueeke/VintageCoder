// SPDX-License-Identifier: GPL-3.0-or-later
//! Projektbild beim Build: das Programm aus dem Build läuft unsichtbar und beschleunigt in VICE (`-console`, `-limitcycles`), beim Ende
//! speichert VICE ein Bildschirmfoto, das als `projektbild.png` in den Projektordner kommt.
//!
//! Eine selbst abgelegte `projektbild.png` wird nie überschrieben: erzeugte Bilder tragen einen Textblock mit der Prüfsumme der
//! Bilddaten. Nur eine Datei, deren Block noch zu ihren Bilddaten passt, darf ersetzt werden. Wer das Bild austauscht oder
//! bearbeitet, hat damit sein eigenes.
//!
//! Nur Commodore-Systeme mit VICE. atari800 und Altirra haben keinen Schalter für ein Bildschirmfoto beim Beenden; für Xemu
//! (MEGA65) ist der Weg nicht gebaut.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Zielsysteme, für die ein Bild entstehen kann
pub const SYSTEME: [&str; 4] = ["c64", "c128", "plus4", "vic20"];
pub fn moeglich(system: &str) -> bool { SYSTEME.contains(&vc_target::canonical_id(system)) }

/// Längste Laufzeit des Emulators; danach wird er beendet und es gibt kein Bild
pub const FRIST: Duration = Duration::from_secs(30);
const SCHLUESSEL: &[u8] = b"VintageCoder\0";

fn fnv(teile: &[&[u8]]) -> u64 { teile.iter().flat_map(|t| t.iter()).fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3)) }
fn crc32(teile: &[&[u8]]) -> u32 {
    !teile.iter().flat_map(|t| t.iter()).fold(!0u32, |c, b| (0..8).fold(c ^ u32::from(*b), |c, _| if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 }))
}

/// Blöcke einer PNG-Datei: (Art, Inhalt); `None`, wenn die Datei keine vollständige PNG-Datei ist
fn bloecke(png: &[u8]) -> Option<Vec<(&[u8], &[u8])>> {
    let mut r = png.strip_prefix(b"\x89PNG\r\n\x1a\n")?;
    let mut v = vec![];
    while !r.is_empty() {
        let n = u32::from_be_bytes(r.get(..4)?.try_into().ok()?) as usize;
        v.push((r.get(4..8)?, r.get(8..8usize.checked_add(n)?)?));
        r = r.get(n.checked_add(12)?..)?;
    }
    Some(v)
}
fn bilddaten(b: &[(&[u8], &[u8])]) -> u64 { fnv(&b.iter().filter(|(a, _)| matches!(*a, b"IHDR" | b"PLTE" | b"IDAT")).map(|x| x.1).collect::<Vec<_>>()) }

/// Den Herkunftsblock hinter den Kopf (IHDR) setzen
fn kennzeichnen(png: &[u8], programm: u64) -> Option<Vec<u8>> {
    let bild = bilddaten(&bloecke(png)?);
    let mut inhalt = SCHLUESSEL.to_vec(); inhalt.extend_from_slice(format!("{programm:016x} {bild:016x}").as_bytes());
    let kopf_ende = 8 + 12 + 13;
    let mut out = png.get(..kopf_ende)?.to_vec();
    out.extend_from_slice(&(inhalt.len() as u32).to_be_bytes()); out.extend_from_slice(b"tEXt"); out.extend_from_slice(&inhalt);
    out.extend_from_slice(&crc32(&[b"tEXt", &inhalt]).to_be_bytes()); out.extend_from_slice(&png[kopf_ende..]);
    Some(out)
}

/// Prüfsumme des Programms, aus dem ein von uns erzeugtes und seither unverändertes Bild stammt
fn herkunft(png: &[u8]) -> Option<u64> {
    let b = bloecke(png)?;
    let text = std::str::from_utf8(b.iter().filter(|(a, _)| *a == b"tEXt").find_map(|(_, i)| i.strip_prefix(SCHLUESSEL))?).ok()?;
    let (programm, bild) = text.split_once(' ')?;
    (u64::from_str_radix(bild, 16).ok()? == bilddaten(&b)).then(|| u64::from_str_radix(programm, 16).ok()).flatten()
}

/// Darf ein Bild für `programm` geschrieben werden? Ja, wenn keines da ist oder ein eigenes, unverändertes aus einem anderen Programmstand.
fn noetig(ziel: &Path, programm: u64) -> bool {
    match ziel.symlink_metadata() {
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
        Ok(m) => m.is_file() && m.len() < 2_000_000 && std::fs::read(ziel).ok().and_then(|b| herkunft(&b)).is_some_and(|alt| alt != programm),
    }
}

/// Mehr als eine Farbe? Ein einfarbiges Bild (Programm löscht nur, Emulator ohne Bild) ist als Projektbild wertlos.
fn aussagekraeftig(png: &[u8]) -> bool {
    image::load_from_memory(png).is_ok_and(|i| { let i = i.to_rgba8(); let mut p = i.pixels(); p.next().is_some_and(|a| p.any(|b| b != a)) })
}

/// Aufrufargumente: ohne Fenster und Ton, ohne Nutzereinstellungen zu lesen oder zu schreiben; das Programm wird direkt in den Speicher geladen
fn argumente(system: &str, programm: &Path, foto: &Path, extra: &[String]) -> Vec<String> {
    let mut a: Vec<String> = ["-default", "-console", "-warp", "+sound", "+saveres"].iter().map(|s| s.to_string()).collect();
    a.extend(extra.iter().cloned());
    let zyklen = if system == "c128" { "20000000" } else { "12000000" };
    a.extend(["-limitcycles".into(), zyklen.into()]);
    // C128: 40-Zeichen-Bild (VIC-II); ohne die Angabe speichert VICE das leere 80-Zeichen-Bild
    if system == "c128" { a.extend(["-40col".into(), "-exitscreenshotvicii".into(), foto.to_string_lossy().into_owned()]); }
    else { a.extend(["-exitscreenshot".into(), foto.to_string_lossy().into_owned()]); }
    let p = programm.to_string_lossy().into_owned();
    if let Some(m) = crate::launch::vic20_cart_arg(programm).filter(|_| system == "vic20") { a.extend(m); }
    else if programm.extension().is_some_and(|e| e.eq_ignore_ascii_case("crt")) { a.extend(["-cartcrt".into(), p]); }
    else { a.extend(["-autostartprgmode".into(), "1".into(), "-autostart".into(), p]); }
    a
}

/// Bild mit dem Emulator `exe` erzeugen. `Ok(true)`: geschrieben. `Ok(false)`: nichts zu tun oder kein Bild entstanden.
pub fn erzeugen_mit(exe: &str, root: &Path, system: &str, artefakt: &Path, extra: &[String], frist: Duration) -> Result<bool, String> {
    if !moeglich(system) { return Ok(false); }
    let programm = fnv(&[&std::fs::read(artefakt).map_err(|e| e.to_string())?]);
    let ziel = root.join(crate::projfile::PREVIEW_FILE);
    if !noetig(&ziel, programm) { return Ok(false); }
    static NR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let tmp = std::env::temp_dir().join(format!("vc-projektbild-{}-{}", std::process::id(), NR.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
    let _ = std::fs::remove_dir_all(&tmp); std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let r = (|| {
        let foto = tmp.join("foto.png");
        let mut cmd = std::process::Command::new(exe);
        vc_core::userdirs::kind_isolieren(&mut cmd);
        // VICE unter Windows: nur ASCII-Pfade (Projekt und Temp-Ordner können Umlaute haben)
        let (args, ablage) = vc_emu::asciipfad::fuer_vice(&argumente(system, artefakt, &foto, extra));
        cmd.args(args).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        let mut kind = crate::launch::isolate(&mut cmd).spawn().map_err(|e| e.to_string())?;
        let t0 = Instant::now();
        // VICE endet an der Zyklengrenze mit einem Fehlercode: nur das Bild zählt
        loop {
            if kind.try_wait().map_err(|e| e.to_string())?.is_some() { break; }
            if t0.elapsed() > frist { crate::launch::beenden(kind); return Ok(false); }
            std::thread::sleep(Duration::from_millis(50));
        }
        drop(ablage);   // bringt ein anderswo geschriebenes Foto nach `foto`
        let Ok(png) = std::fs::read(&foto) else { return Ok(false) };
        if !aussagekraeftig(&png) { return Ok(false); }
        let png = kennzeichnen(&png, programm).ok_or_else(|| "PNG".to_string())?;
        // inzwischen selbst ein Bild abgelegt: das bleibt
        if !noetig(&ziel, programm) { return Ok(false); }
        vc_core::atomar::schreiben(&ziel, png).map_err(|e| e.to_string())?;
        Ok(true)
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    r
}

/// VICE des Systems suchen (Einstellungen, übliche Orte) und das Bild erzeugen. Ohne VICE passiert nichts.
pub fn erzeugen(data: &Path, root: &Path, system: &str, artefakt: &Path) -> Result<bool, String> {
    if !moeglich(system) { return Ok(false); }
    let einst = crate::settings::effective();
    let vice = einst.vice_for(system);
    if crate::emulators::require(vice.kind.as_str()).is_err() { return Ok(false); }
    let Some(exe) = crate::launch::resolve(&vice, &crate::emulators::search_dirs(&vice.kind).iter().map(String::as_str).collect::<Vec<_>>()) else { return Ok(false) };
    // ROMs wie beim Starten (auch ROMs im Projekt); Zusatzargumente des Nutzers (Vollbild, Monitor …) bleiben weg
    let mut extra = crate::roms::plan(&vice.kind, &crate::roms::store(Some(root), Some(&vice)), &[]).args;
    extra.extend(crate::launch::project_args(data, root, system));
    erzeugen_mit(&exe, root, system, artefakt, &extra, FRIST)
}

/// Nach einem gelungenen Build im Hintergrund: höchstens ein Emulator zur Zeit, bei mehreren wartenden Builds zählt der neueste je Projekt.
pub fn im_hintergrund(data: PathBuf, root: PathBuf, system: String, artefakt: PathBuf) {
    use std::sync::{Mutex, PoisonError};
    static REIHE: Mutex<()> = Mutex::new(());
    static NEUESTE: Mutex<Vec<(PathBuf, u64)>> = Mutex::new(Vec::new());
    let nr = { let mut v = NEUESTE.lock().unwrap_or_else(PoisonError::into_inner); match v.iter_mut().find(|x| x.0 == root) { Some(x) => { x.1 += 1; x.1 } None => { v.push((root.clone(), 1)); 1 } } };
    std::thread::spawn(move || {
        let _einer = REIHE.lock().unwrap_or_else(PoisonError::into_inner);
        if NEUESTE.lock().unwrap_or_else(PoisonError::into_inner).iter().any(|x| x.0 == root && x.1 != nr) { return; }
        if let Err(e) = erzeugen(&data, &root, &system, &artefakt) { eprintln!("projektbild: {e}") }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    fn png(farben: &[[u8; 4]]) -> Vec<u8> {
        let f = vc_emu::streams::video::Frame { width: farben.len(), height: 1, rgba: farben.concat(), frame_no: 0 };
        crate::livebild::png_bytes(&f).unwrap()
    }
    fn ordner(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("vc_projbild_{n}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }

    #[test] fn kennzeichen_gilt_nur_fuer_unveraenderte_bilddaten() {
        let a = png(&[[1, 2, 3, 255], [4, 5, 6, 255]]);
        assert_eq!(herkunft(&a), None, "ein beliebiges Bild ist nie unseres");
        let k = kennzeichnen(&a, 42).unwrap();
        assert_eq!(herkunft(&k), Some(42));
        assert_eq!(image::load_from_memory(&k).unwrap().to_rgba8(), image::load_from_memory(&a).unwrap().to_rgba8(), "bleibt eine gültige PNG-Datei");
        // dieselbe Kennzeichnung über anderen Bilddaten (bearbeitet, Block mitgenommen): gehört dem Nutzer
        let b = png(&[[9, 9, 9, 255], [4, 5, 6, 255]]);
        let block = &k[33..33 + 12 + SCHLUESSEL.len() + 33];
        let mut gefaelscht = b[..33].to_vec(); gefaelscht.extend_from_slice(block); gefaelscht.extend_from_slice(&b[33..]);
        assert_eq!(herkunft(&gefaelscht), None);
        for kaputt in [&b"x"[..], &k[..20], b"\x89PNG\r\n\x1a\n\xff\xff\xff\xff"] { assert_eq!(herkunft(kaputt), None); }
    }

    #[test] fn nutzerbild_bleibt_eigenes_wird_ersetzt() {
        let d = ordner("noetig"); let z = d.join("projektbild.png");
        assert!(noetig(&z, 1), "noch keines");
        std::fs::write(&z, png(&[[1, 1, 1, 255], [2, 2, 2, 255]])).unwrap(); assert!(!noetig(&z, 1), "selbst abgelegt");
        std::fs::write(&z, b"kein Bild").unwrap(); assert!(!noetig(&z, 1));
        std::fs::write(&z, kennzeichnen(&png(&[[1, 1, 1, 255], [2, 2, 2, 255]]), 1).unwrap()).unwrap();
        assert!(!noetig(&z, 1), "gleiches Programm: kein neuer Lauf"); assert!(noetig(&z, 2));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test] fn systeme_und_argumente() {
        for s in ["atari8", "mega65", "pet", "x"] { assert!(!moeglich(s)); }
        let a = argumente("c128", Path::new("/p/a.prg"), Path::new("/t/f.png"), &["-x".into()]);
        assert!(a.contains(&"-console".to_string()) && a.contains(&"-exitscreenshotvicii".to_string()) && a.contains(&"-40col".to_string()) && a.last().unwrap() == "/p/a.prg", "{a:?}");
        assert!(argumente("c64", Path::new("a.crt"), Path::new("f.png"), &[]).contains(&"-cartcrt".to_string()));
    }

    /// Mit einem Stellvertreter statt VICE: Bild entsteht; fehlt der Emulator, hängt er oder liefert er nichts, bleibt alles unberührt
    #[cfg(unix)]
    #[test] fn lauf_mit_stellvertreter() {
        use std::os::unix::fs::PermissionsExt;
        let d = ordner("lauf"); let art = d.join("a.prg"); std::fs::write(&art, [1, 8, 0]).unwrap();
        std::fs::write(d.join("vorlage.png"), png(&[[1, 1, 1, 255], [2, 2, 2, 255]])).unwrap();
        let skript = |name: &str, inhalt: String| { let p = d.join(name); std::fs::write(&p, format!("#!/bin/sh\n{inhalt}\n")).unwrap(); std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap(); p.to_string_lossy().into_owned() };
        let gut = skript("gut", format!("while [ $# -gt 1 ]; do [ \"$1\" = -exitscreenshot ] && cp '{}' \"$2\"; shift; done; exit 1", d.join("vorlage.png").display()));
        let leer = skript("leer", "exit 1".into()); let haengt = skript("haengt", "sleep 20".into());
        let ziel = d.join("projektbild.png");
        assert!(erzeugen_mit("/gibt/es/nicht", &d, "c64", &art, &[], FRIST).is_err() && !ziel.exists());
        assert_eq!(erzeugen_mit(&leer, &d, "c64", &art, &[], FRIST), Ok(false));
        let t0 = Instant::now();
        assert_eq!(erzeugen_mit(&haengt, &d, "c64", &art, &[], Duration::from_millis(300)), Ok(false));
        assert!(t0.elapsed() < Duration::from_secs(10) && !ziel.exists());
        assert_eq!(erzeugen_mit(&gut, &d, "atari8", &art, &[], FRIST), Ok(false));
        assert_eq!(erzeugen_mit(&gut, &d, "c64", &art, &[], FRIST), Ok(true));
        assert!(herkunft(&std::fs::read(&ziel).unwrap()).is_some());
        std::fs::write(&ziel, b"mein Bild").unwrap(); std::fs::write(&art, [1, 8, 1]).unwrap();
        assert_eq!(erzeugen_mit(&gut, &d, "c64", &art, &[], FRIST), Ok(false));
        assert_eq!(std::fs::read(&ziel).unwrap(), b"mein Bild");
        let _ = std::fs::remove_dir_all(d);
    }

    /// Gegenprobe mit installiertem VICE, so wie nach dem Build (Suche, ROMs, Projektargumente):
    /// `VC_VICE_FAELLE="c64=/pfad/a.prg;pet=/pfad/b.prg" VC_VICE_BILDER=<Ordner> cargo test -p vc-ide echtes_vice -- --ignored`
    #[test] #[ignore] fn echtes_vice() {
        let aus = PathBuf::from(std::env::var("VC_VICE_BILDER").unwrap()); std::fs::create_dir_all(&aus).unwrap();
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        for (system, prg) in std::env::var("VC_VICE_FAELLE").unwrap().split(';').filter_map(|f| f.split_once('=')) {
            let d = ordner(system); let t0 = Instant::now();
            assert_eq!(erzeugen(&data, &d, system, Path::new(prg)), Ok(true), "{system}");
            println!("{system}: {:?}", t0.elapsed());
            std::fs::copy(d.join("projektbild.png"), aus.join(format!("{system}.png"))).unwrap();
            let _ = std::fs::remove_dir_all(d);
        }
    }
}
