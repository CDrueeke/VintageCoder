// SPDX-License-Identifier: GPL-3.0-or-later
//! Einbindungen von außerhalb des Projektordners (Konzept Projektpaket 4.3): sie kommen unter `extern/` ins Paket, mit unverändertem
//! relativem Abstand zum Projekt. Quelltext wird nie umgeschrieben. Jede solche Datei erscheint in der Dateiliste und in der Prüfliste.
//!
//! Gesucht wird wie beim Bauen (neben der einbindenden Datei, dann im Projektordner), rein textlich und ohne zu übersetzen:
//! `.include`, `#include`, `.incbin`, `.encoding "datei"`, BASIC `#include` und `#asm` sowie Pfade in Projektdatei und Medien.
use super::{bekanntes_rom, endung, gesperrt, ignoriert, ist_disk, pfad_ok, Extern, Lauf, CREATE, ENDUNG};
use std::collections::{BTreeMap, HashSet};
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Art { Asm, Basic, Json, Daten }

fn art(p: &Path) -> Art {
    match endung(&p.to_string_lossy()).as_str() {
        "asm" | "inc" | "s" | "a65" => Art::Asm,
        "bas" | "lst" | "tur" => Art::Basic,
        "vcprj" | "vctest" | "vcchar" | "vcsprite" | "vcpmg" | "vcscreen" | "vctiles" | "vcsong" | "vcpal" | "vcplay" => Art::Json,
        _ => Art::Daten,
    }
}

/// Ein Verweis in einer Datei: Zeile (0: ohne), Name wie geschrieben, wie das Ziel weiter gelesen wird, ob auch im Projektordner gesucht wird
struct Verweis { zeile: usize, name: String, art: Art, auch_wurzel: bool }

fn in_anfuehrung(s: &str) -> Option<&str> { let a = s.find('"')? + 1; s[a..].find('"').map(|e| &s[a..a + e]) }

fn verweise(text: &str, a: Art) -> Vec<Verweis> {
    let mut v = vec![];
    match a {
        Art::Asm => for (n, l) in text.lines().enumerate() {
            for name in vc_asm::include_names(l) {
                // `#include <…>` sucht nur in der Systembibliothek
                if l.contains(&format!("<{name}>")) { continue; }
                v.push(Verweis { zeile: n + 1, name, art: Art::Asm, auch_wurzel: true });
            }
            let Some(p) = vc_asm::line_parts(l).1 else { continue };
            let incbin = p.name.eq_ignore_ascii_case(".incbin");
            if !(incbin || p.name.eq_ignore_ascii_case(".encoding")) { continue; }
            let args = p.args.trim();
            if !args.starts_with('"') { continue; }
            let Some(name) = in_anfuehrung(args) else { continue };
            if !incbin && ["ascii", "text", "petscii", "screen", "screencode", "atascii"].iter().any(|x| name.eq_ignore_ascii_case(x)) { continue; }
            v.push(Verweis { zeile: n + 1, name: name.to_string(), art: Art::Daten, auch_wurzel: true });
        },
        Art::Basic => for (n, l) in text.lines().enumerate() {
            if let Some(name) = vc_basic::include_directive(l) { v.push(Verweis { zeile: n + 1, name: name.to_string(), art: Art::Basic, auch_wurzel: false }); }
            else if vc_basic::blob::is_blob_directive(l) { if let Some(name) = in_anfuehrung(l) { v.push(Verweis { zeile: n + 1, name: name.to_string(), art: Art::Asm, auch_wurzel: true }); } }
        },
        Art::Json => {
            fn gehe(w: &serde_json::Value, v: &mut Vec<Verweis>) {
                match w {
                    serde_json::Value::String(s) => {
                        let p = Path::new(s);
                        if s.len() < 512 && !s.contains('\n') && (s.contains('/') || s.contains('\\') || (art(p) != Art::Daten && art(p) != Art::Asm && art(p) != Art::Basic)) {
                            v.push(Verweis { zeile: 0, name: s.clone(), art: art(p), auch_wurzel: true });
                        }
                    }
                    serde_json::Value::Array(a) => a.iter().for_each(|x| gehe(x, v)),
                    serde_json::Value::Object(o) => o.values().for_each(|x| gehe(x, v)),
                    _ => {}
                }
            }
            if let Ok(w) = serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}')) { gehe(&w, &mut v); }
        }
        Art::Daten => {}
    }
    v
}

fn absolut(name: &str) -> bool { name.starts_with('/') || Path::new(name).is_absolute() || (name.as_bytes().get(1) == Some(&b':') && name.as_bytes()[0].is_ascii_alphabetic()) }

/// Pfad rein textlich auflösen; liefert das Ziel, wie viele Ebenen über den Projektordner hinaus er dabei steigt, und die betretenen Teile
fn aufloesen(wurzel: &Path, von: &Path, name: &str) -> (PathBuf, usize, Vec<PathBuf>) {
    let w: Vec<Component> = wurzel.components().collect();
    let mut stand: Vec<Component> = von.components().collect();
    let gemeinsam = |s: &[Component]| s.iter().zip(&w).take_while(|(a, b)| a == b).count();
    let mut tief = gemeinsam(&stand);
    let mut betreten = vec![];
    for c in Path::new(name).components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => { if stand.len() > 1 { stand.pop(); } }
            x => { stand.push(x); betreten.push(stand.iter().collect()); }
        }
        tief = tief.min(gemeinsam(&stand));
    }
    (stand.iter().collect(), w.len() - tief, betreten)
}

struct Fund { von: PathBuf, zeile: usize, betreten: Vec<PathBuf> }
/// Befund an einer Stelle, deren Anzeigename erst feststeht, wenn die gemeinsame Ebene bekannt ist
struct Stelle { error: bool, kind: &'static str, von: PathBuf, zeile: usize }

pub(super) fn sammeln(l: &mut Lauf) -> Result<(), String> {
    let wurzel = l.root.canonicalize().map_err(|e| super::io(l.root, e))?;
    let mut offen: Vec<(PathBuf, Art)> = l.plan.files.iter().map(|(r, _)| (wurzel.join(r), art(Path::new(r)))).filter(|x| x.1 != Art::Daten).collect();
    let mut gesehen: HashSet<(PathBuf, Art)> = offen.iter().cloned().collect();
    let mut funde: BTreeMap<PathBuf, Fund> = BTreeMap::new();
    let mut stellen: Vec<Stelle> = vec![];
    let mut ebenen = 0usize;
    let mut i = 0;
    while i < offen.len() {
        let (datei, a) = offen[i].clone();
        i += 1;
        if std::fs::metadata(&datei).map_or(true, |m| m.len() > 4 << 20) { continue; }
        let Ok(bytes) = std::fs::read(&datei) else { continue };
        let dir = datei.parent().map(Path::to_path_buf).unwrap_or_default();
        for v in verweise(&String::from_utf8_lossy(&bytes), a) {
            let name = v.name.replace('\\', "/");
            if name.is_empty() { continue; }
            if absolut(&name) {
                // In Projektdatei und Medien meldet das die Textsuche („absolute-path“); im Quelltext ist es beim Empfänger nie baubar
                if a != Art::Json { stellen.push(Stelle { error: true, kind: "absolute-include", von: datei.clone(), zeile: v.zeile }); }
                continue;
            }
            let mut basen = vec![dir.clone()];
            if v.auch_wurzel { basen.push(wurzel.clone()); }
            let treffer = basen.iter().find(|b| b.join(&name).is_file()).map(|b| aufloesen(&wurzel, b, &name));
            let Some((ziel, climb, betreten)) = treffer else {
                if a != Art::Json && aufloesen(&wurzel, &dir, &name).1 > 0 { stellen.push(Stelle { error: false, kind: "outside", von: datei.clone(), zeile: v.zeile }); }
                continue;
            };
            if !ziel.is_file() { stellen.push(Stelle { error: true, kind: "symlink", von: datei.clone(), zeile: v.zeile }); continue; }
            ebenen = ebenen.max(climb);
            if ziel.starts_with(&wurzel) { continue; }   // im Projekt: dafür gelten die gewöhnlichen Aufnahmeregeln
            if !funde.contains_key(&ziel) {
                funde.insert(ziel.clone(), Fund { von: datei.clone(), zeile: v.zeile, betreten });
                let art = v.art;
                if art != Art::Daten && gesehen.insert((ziel.clone(), art)) { offen.push((ziel, art)); }
            }
        }
    }

    let teile: Vec<Component> = wurzel.components().collect();
    let ebene: PathBuf = teile[..teile.len().saturating_sub(ebenen).max(1)].iter().collect();
    let anzeige = |p: &Path| -> (String, bool) {
        let (rel, fremd) = match p.strip_prefix(&wurzel) { Ok(r) => (r.to_path_buf(), false), Err(_) => (p.strip_prefix(&ebene).map(Path::to_path_buf).unwrap_or_else(|_| p.file_name().map(PathBuf::from).unwrap_or_default()), true) };
        (vc_core::paths::slashes(&rel.to_string_lossy()), fremd)
    };
    let mut gemeldet = HashSet::new();
    for s in stellen {
        let (file, fremd) = anzeige(&s.von);
        if gemeldet.insert((s.kind, file.clone(), s.zeile)) { l.befund_extern(s.error, s.kind, &file, s.zeile, String::new(), fremd); }
    }
    if ebenen == 0 { return Ok(()); }
    // Keine Grenze nach oben: die Ordnernamen zwischen gemeinsamer Ebene und Projekt kommen als Lage mit ins Paket
    let dir = vc_core::paths::slashes(&teile[teile.len().saturating_sub(ebenen)..].iter().collect::<PathBuf>().to_string_lossy());
    if !pfad_ok(&dir) || dir.split('/').any(gesperrt) { l.befund(true, "name", &dir, 0); return Ok(()); }
    if dir.split('/').any(|t| t.starts_with('.')) { l.befund(true, "extern-hidden", &dir, 0); return Ok(()); }
    for (ziel, f) in funde {
        let (rel, _) = anzeige(&ziel);
        let (von_datei, _) = anzeige(&f.von);
        let von = if f.zeile > 0 { format!("{von_datei}:{}", f.zeile) } else { von_datei };
        let melde =|l: &mut Lauf, error: bool, kind: &'static str| l.befund_extern(error, kind, &rel, 0, von.clone(), true);
        if f.betreten.iter().any(|p| p.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink())) { melde(l, true, "symlink"); continue; }
        if rel.split('/').any(|t| t.starts_with('.')) { melde(l, true, "extern-hidden"); continue; }
        if !pfad_ok(&rel) { melde(l, true, "name"); continue; }
        let name = rel.rsplit('/').next().unwrap_or(&rel).to_string();
        let klein = format!("/{}", rel.to_ascii_lowercase());
        let Ok(size) = std::fs::metadata(&ziel).map(|m| m.len()) else { continue };
        // Nie ungefragt und auch nicht auf Wunsch von außerhalb: ROMs, Zeichensatz-Kopien, Ausführbares
        if rel.split('/').any(gesperrt) { melde(l, false, "blocked"); l.weg("blocked"); continue; }
        if endung(&name) == "rom" || klein.contains("/roms/") || bekanntes_rom(&l.roms, &ziel, size) { melde(l, false, "extern-rom"); l.weg("roms"); continue; }
        if ["/graphics/standard/", "/graphics/snapshot/", "/graphics/dump/"].iter().any(|x| klein.contains(x)) { melde(l, false, "extern-charset"); l.weg("charset"); continue; }
        if ignoriert(&l.regeln, &rel, &name, false) { melde(l, false, "extern-left-out"); l.weg("vcpackignore"); continue; }
        if endung(&name) == ENDUNG { melde(l, false, "extern-left-out"); l.weg("package"); continue; }
        if ist_disk(&name) {
            l.plan.disks += 1;
            if !l.o.disks { melde(l, false, "extern-left-out"); l.weg("disks"); continue; }
            melde(l, false, "disk");
        }
        if size > CREATE.file { melde(l, true, "too-large"); continue; }
        melde(l, false, "extern");
        l.plan.total += size;
        l.plan.externals.push(Extern { path: rel, size, source: ziel });
    }
    benutzer_melden(l, &dir);
    l.plan.project_dir = dir;
    Ok(())
}

/// Ordnername im Paket, der dem Benutzernamen (Name des persönlichen Ordners) gleicht: eigene Warnung vor dem Speichern
fn benutzer_melden(l: &mut Lauf, dir: &str) {
    let Some(heim) = vc_core::userdirs::home_dir() else { return };
    let Some(name) = heim.file_name().map(|n| super::schluessel(&n.to_string_lossy())) else { return };
    let nennt = |p: &str| p.split('/').any(|t| super::schluessel(t) == name);
    if nennt(dir) { l.befund(false, "extern-user", dir, 0); return; }
    let ordner = |p: &str| p.rsplit_once('/').is_some_and(|(o, _)| nennt(o));
    if let Some(p) = l.plan.externals.iter().find(|x| ordner(&x.path)).map(|x| x.path.clone()) { l.befund_extern(false, "extern-user", &p, 0, String::new(), true); }
}
