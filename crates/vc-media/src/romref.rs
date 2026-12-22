// SPDX-License-Identifier: GPL-3.0-or-later
//! Verweise auf Zeichensätze in ROM-Abbildern des Anwenders (`rom:c64/chargen#upper`) und Zeichensatzdateien im Format 2 (`base` + `overrides`).
//! Die Original-Glyphen stehen nie in der Projektdatei: gespeichert werden nur die eigenen Änderungen.
//!
//! Verweis: `rom:<system>/<rolle>[@<revision>]#<satz>`. Ohne Revision gilt die vom ROM-Verzeichnis gewählte Datei der Rolle, mit Revision genau dieses
//! Abbild (sonst Fehler „Abbild fehlt“). Atari: die Rolle `os` meint das erste vorhandene Betriebssystem, das den Satz enthält.
use serde_json::{json, Map, Value};
use std::sync::{OnceLock, RwLock};
use vc_roms::systems::{self, SetDef};
use vc_roms::{Found, RomEnv, RomStore, Status};

fn cell() -> &'static RwLock<RomStore> { static S: OnceLock<RwLock<RomStore>> = OnceLock::new(); S.get_or_init(|| RwLock::new(RomStore::new(RomEnv::from_process()))) }

/// ROM-Dienst des Prozesses neu einstellen (Programmstart, Projektwechsel, geänderte Einstellung „ROMs anderer Programme mitbenutzen“)
pub fn configure(env: RomEnv) { let fresh = RomStore::new(env); if let Ok(mut g) = cell().write() { *g = fresh; } }

/// Wie [`configure`], im Hintergrund (die Oberfläche wartet nie auf Dateizugriffe; bis zur Fertigstellung gilt der alte Stand)
pub fn configure_async(env: RomEnv) { std::thread::spawn(move || configure(env)); }

/// Alle Orte neu einlesen („Neu prüfen“)
pub fn rescan() { if let Ok(mut g) = cell().write() { g.rescan(); } }

/// Wie [`rescan`], aber im Hintergrund: der neue Stand wird in einem eigenen Thread aufgebaut und erst dann eingetauscht, damit die Oberfläche nie auf Dateizugriffe wartet
pub fn rescan_async() {
    let env = with_store(|s| s.env.clone());
    std::thread::spawn(move || { let fresh = RomStore::new(env); if let Ok(mut g) = cell().write() { *g = fresh; } });
}

pub fn with_store<R>(f: impl FnOnce(&RomStore) -> R) -> R { let g = cell().read().unwrap_or_else(|e| e.into_inner()); f(&g) }

#[derive(Debug, Clone, PartialEq)]
pub struct RomRef { pub system: String, pub role: String, pub rev: Option<String>, pub set: String }

impl RomRef {
    pub fn parse(text: &str) -> Result<RomRef, String> {
        let rest = text.strip_prefix("rom:").ok_or_else(|| vc_i18n::t!("media-text-ist-kein-rom-verweis-rom", text = &text))?;
        let (path, set) = rest.split_once('#').ok_or_else(|| vc_i18n::t!("media-text-satz-fehlt-rom-system-rolle", text = &text))?;
        let (sr, rev) = match path.split_once('@') { Some((a, b)) => (a, Some(b.to_string())), None => (path, None) };
        let (system, role) = sr.split_once('/').ok_or_else(|| vc_i18n::t!("media-text-system-rolle-erwartet", text = &text))?;
        if system.is_empty() || role.is_empty() || set.is_empty() { return Err(vc_i18n::t!("media-text-unvollstaendiger-rom-verweis", text = &text)); }
        // ältere Projektdateien: der Plus/4-Satz hieß vor den zwei Sätzen „standard“ (= Groß/Grafik)
        let set = if system == "plus4" && set == "standard" { "upper" } else { set };
        Ok(RomRef { system: system.into(), role: role.into(), rev, set: set.into() })
    }
    pub fn to_text(&self) -> String { format!("rom:{}/{}{}#{}", self.system, self.role, self.rev.as_ref().map(|r| format!("@{r}")).unwrap_or_default(), self.set) }
}

/// Revisionskürzel eines bekannten Abbilds: `c64.chargen.901225-01` → `901225-01`
pub fn revision_of(known_id: &str) -> &str { known_id.splitn(3, '.').nth(2).unwrap_or(known_id) }

#[derive(Debug, Clone, PartialEq)]
pub enum RomError {
    /// kein passendes Abbild gefunden
    Missing(String),
    /// Abbild da, aber der Satz liegt nicht darin (Größe, unbekannter Satz)
    NoSet(String),
}

impl std::fmt::Display for RomError { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { match self { RomError::Missing(m) | RomError::NoSet(m) => f.write_str(m) } } }

/// Gelesener Zeichensatz aus einem ROM-Abbild
#[derive(Debug, Clone)]
pub struct SetData {
    pub set: SetDef,
    /// Bytes des Satzes (`set.size` Stück)
    pub bytes: Vec<u8>,
    /// ganzes Abbild (für den Import mit einem anderen Profil)
    pub rom: Vec<u8>,
    pub status: Status,
    /// Bezeichnung der Revision, falls erkannt
    pub label: Option<String>,
    pub path: std::path::PathBuf,
}

impl SetData {
    /// Hinweistext zu Ersatz-ROM bzw. unbekannter Revision (für Banner und Build-Warnung)
    pub fn note(&self) -> Option<String> {
        match self.status {
            Status::Replacement if self.path.as_os_str() == BUILTIN_PATH => Some(vc_i18n::t!("media-eingebaute-ersatzschrift-eigenbau-nicht-die-originalschrift").into()),
            Status::Replacement => Some(vc_i18n::t!("media-ersatzschrift-freie-rom-nicht-die-originalschrift").into()),
            Status::UnknownRevision => Some(vc_i18n::t!("media-unbekannte-revision-des-zeichensatz-roms").into()),
            _ => None,
        }
    }
}

fn candidates<'a>(store: &'a RomStore, system: &str, role: &str, rev: Option<&str>) -> Vec<&'a Found> {
    store.found().iter().filter(|f| {
        let Some((s, r)) = store.role_of(f).filter(|(s, r)| s == system && r == role) else { return false };
        let _ = (s, r);
        match rev {
            None => true,
            Some(rev) => store.known_entry(f).is_some_and(|k| revision_of(&k.id).eq_ignore_ascii_case(rev)) || f.file_name().to_lowercase().contains(&rev.to_lowercase()),
        }
    }).collect()
}

fn not_found(store: &RomStore, r: &RomRef) -> RomError {
    let rd = systems::role(&r.system, &r.role);
    let size = rd.map(|d| d.sizes.iter().map(|s| vc_i18n::t!("media-s-byte", s = &s)).collect::<Vec<_>>().join(&format!(" {} ", vc_i18n::t!("media-oder")))).unwrap_or_default();
    let dir = store.env.install_dir().map(|d| d.join(&r.system).display().to_string()).unwrap_or_else(|| format!("roms/{}", r.system));
    let what = match &r.rev { Some(v) => format!(" {}", vc_i18n::t!("media-in-der-revision-v", v = &v)), None => String::new() };
    RomError::Missing(vc_i18n::t!("media-zeichensatz-rom-p1-p2-what-fehlt", p1 = &r.system, p2 = &r.role, what = &what, size = &size, dir = &dir))
}

/// Satz aus dem ROM-Verzeichnis lesen
pub fn read_set(store: &RomStore, r: &RomRef) -> Result<SetData, RomError> {
    let roles: Vec<String> = if r.system == "atari8" && r.role == "os" { systems::OS_ALTERNATIVES.iter().map(|s| s.to_string()).collect() } else { vec![r.role.clone()] };
    let mut last: Option<RomError> = None;
    for role in roles {
        // gewähltes Abbild: mit Revision genau dieses, sonst das, was das ROM-Verzeichnis für die Rolle wählt
        let (found, label, status): (Option<Found>, Option<String>, Status) = match &r.rev {
            Some(rev) => match candidates(store, &r.system, &role, Some(rev)).first() {
                Some(f) => { let k = store.known_entry(f); ((*f).clone().into(), k.map(|k| k.label.clone()), status_of(store, f)) }
                None => { last = Some(not_found(store, r)); continue; }
            },
            None => {
                let res = store.resolve(&r.system, &role);
                if !res.is_usable() { last = Some(not_found(store, r)); continue; }
                let path = res.path.clone().unwrap();
                match store.found().iter().find(|f| f.path == path) { Some(f) => (Some(f.clone()), res.label.clone(), res.status), None => { last = Some(not_found(store, r)); continue; } }
            }
        };
        let found = found.unwrap();
        let sets = match store.known_entry(&found) { Some(k) => k.char_sets(&r.system, &role), None => systems::default_sets(&r.system, &role) };
        let Some(set) = sets.into_iter().find(|s| s.name == r.set) else { last = Some(RomError::NoSet(vc_i18n::t!("media-p1-role-enthaelt-keinen-zeichensatz-p3", p1 = &r.system, role = &role, p3 = &r.set))); continue; };
        let rom = std::fs::read(&found.path).map_err(|e| RomError::Missing(format!("{}: {e}", found.path.display())))?;
        let Some(bytes) = rom.get(set.offset..set.offset + set.size) else { last = Some(RomError::NoSet(vc_i18n::t!("media-p1-zeichensatz-p2-liegt-hinter-dem", p1 = found.path.display(), p2 = &set.name))); continue; };
        let bytes = set.expand(bytes.to_vec());
        let set = SetDef { size: bytes.len(), ..set };
        return Ok(SetData { bytes, set, rom, status, label, path: found.path.clone() });
    }
    // Kein ROM des Anwenders: eingebaute Ersatzschrift (Eigenbau), außer es wurde ausdrücklich eine Revision verlangt
    if r.rev.is_none() && matches!(last, None | Some(RomError::Missing(_))) {
        if let Some(d) = builtin_set(r) { return Ok(d); }
    }
    Err(last.unwrap_or_else(|| not_found(store, r)))
}

/// Pfad, den `SetData::path` für die eingebaute Ersatzschrift trägt
pub const BUILTIN_PATH: &str = "(eingebaut)";

/// Ersatz für ein fehlendes ROM: zuerst der **eigene Standardsatz** (`data/charsets/`, CC0), nur wenn es für das Profil keinen gibt die alte Notschrift (`vc_roms::fallback`)
fn builtin_set(r: &RomRef) -> Option<SetData> {
    let role = if r.system == "atari8" && r.role == "os" { "os-xl" } else { r.role.as_str() };
    let set = systems::default_sets(&r.system, role).into_iter().find(|s| s.name == r.set)?;
    if let Some(d) = eigener_ersatz(r, &set) { return Some(d); }
    let set = SetDef { size: set.expanded_size(), ..set };
    let bytes = vc_roms::fallback::bytes_for(&set)?;
    let set = SetDef { offset: 0, ..set };
    Some(SetData { set, rom: bytes.clone(), bytes, status: Status::Replacement, label: Some("VintageCoder-Ersatzschrift".into()), path: std::path::PathBuf::from(BUILTIN_PATH) })
}

/// Der eigene Standardsatz als Ersatz (Etikett „VC-Standard“); `None`, wenn kein Datenordner bekannt ist oder es keinen passenden Satz gibt
fn eigener_ersatz(r: &RomRef, set: &SetDef) -> Option<SetData> {
    let data = with_store(|s| s.env.data_dir.clone())?;
    let satz = if set.name == "vdc" { "vdc-upper" } else { set.name.as_str() };
    let e = crate::project::eigene_saetze(&data, &set.profile).into_iter().find(|e| e.system == r.system && e.satz == satz)?;
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&e.datei).ok()?).ok()?;
    let set = &SetDef { size: set.expanded_size(), ..set.clone() };
    let mut bytes = Vec::with_capacity(set.size);
    for f in v["frames"].as_array()? { for row in f["rows"].as_array()? { bytes.push(u8::from_str_radix(row.as_str()?, 2).ok()?) } }
    if bytes.len() != set.size { return None }
    let set = SetDef { offset: 0, ..set.clone() };
    Some(SetData { set, rom: bytes.clone(), bytes, status: Status::Replacement, label: Some(format!("VC-Standard (eigen): {}", e.name)), path: std::path::PathBuf::from(BUILTIN_PATH) })
}

fn status_of(store: &RomStore, f: &Found) -> Status {
    match store.known_entry(f) { Some(k) if k.free || f.stage == vc_roms::Stage::Bundled => Status::Replacement, Some(_) => Status::Recognized, None if f.stage == vc_roms::Stage::Bundled => Status::Replacement, None => Status::UnknownRevision }
}

/// Zeilenzahl je Zeichen und Anzahl der Zeichen eines Satzes
fn geometry(set: &SetDef) -> (usize, usize) { let h = if set.profile.ends_with(".vdc") { 16 } else { 8 }; (h, set.size / h) }

fn frames_from_bytes(bytes: &[u8], h: usize, fcm: bool) -> Vec<Value> {
    bytes.chunks(h).filter(|c| c.len() == h).map(|c| json!({ "rows": c.iter().map(|b| { let s = format!("{b:08b}"); if fcm { s.chars().map(|c| if c == '1' { "01" } else { "00" }).collect::<String>() } else { s } }).collect::<Vec<_>>() })).collect()
}

fn blank_frames(h: usize, count: usize, fcm: bool) -> Vec<Value> { frames_from_bytes(&vec![0u8; h * count], h, fcm) }

/// Zeichensatzdatei im Format 2 auflösen: `base` einlesen, `overrides` darüberlegen. Das Ergebnis trägt die vollständigen `frames` (für Studios und Export)
/// und behält `base`. Fehlt das ROM, kommt ein leeres Raster passender Größe und `rom_missing` (Text für das Banner im Studio); sonst `rom_status`.
pub fn resolve_media(v: &Value) -> Result<Value, String> {
    let base = v["base"].as_str().ok_or(vc_i18n::t!("media-format-2-base-fehlt"))?;
    let r = RomRef::parse(base)?;
    let profile = v["profile"].as_str().ok_or(vc_i18n::t!("media-profile-fehlt"))?;
    let fcm = profile.ends_with(".fcm");
    let (frames, extra) = match with_store(|s| read_set(s, &r)) {
        Ok(d) => {
            if !fcm && d.set.profile != profile && !(profile.starts_with("c128.char.hires") && d.set.profile.ends_with(".hires")) {
                return Err(vc_i18n::t!("media-zeichensatz-rom-base-profil-p2-passt", base = &base, p2 = &d.set.profile, profile = &profile));
            }
            let (h, _) = geometry(&d.set);
            let mut x = Map::new();
            x.insert("rom_status".into(), json!(match d.status { Status::Recognized => "original", Status::UnknownRevision => "unknown_revision", Status::Replacement => "replacement", _ => "other" }));
            if let Some(n) = d.note() { x.insert("rom_note".into(), json!(n)); }
            (frames_from_bytes(&d.bytes, h, fcm), x)
        }
        Err(e) => {
            let sets = systems::default_sets(&r.system, if r.role == "os" { "os-xl" } else { &r.role });
            let set = sets.iter().find(|s| s.name == r.set).or(sets.first()).cloned().ok_or_else(|| e.to_string())?;
            let (h, n) = geometry(&SetDef { size: set.expanded_size(), ..set });
            let mut x = Map::new();
            x.insert("rom_missing".into(), json!(e.to_string()));
            (blank_frames(h, n, fcm), x)
        }
    };
    let mut frames = frames;
    if let Some(o) = v["overrides"].as_object() {
        for (k, rows) in o {
            let i: usize = k.parse().map_err(|_| vc_i18n::t!("media-overrides-k-ist-keine-zeichennummer", k = &k))?;
            let n = frames.len();
            let f = frames.get_mut(i).ok_or_else(|| vc_i18n::t!("media-overrides-zeichen-i-gibt-es-nicht", i = &i, n = &n))?;
            *f = json!({ "rows": rows });
        }
    }
    let mut out = v.as_object().cloned().ok_or(vc_i18n::t!("media-datei-ist-kein-objekt"))?;
    out.remove("overrides");
    out.insert("frames".into(), Value::Array(frames));
    out.extend(extra);
    Ok(Value::Object(out))
}

/// Form zum Speichern: hat das Media ein `base`, bleiben nur die geänderten Zeichen als `overrides` (Format 2); sonst unverändert.
/// Die ROM-Glyphen selbst werden nie geschrieben.
pub fn for_saving(root: &Value) -> Value {
    let Some(_) = root["base"].as_str().filter(|b| b.starts_with("rom:")) else { return root.clone() };
    let mut plain = root.as_object().cloned().unwrap_or_default();
    plain.remove("frames"); plain.remove("rom_status"); plain.remove("rom_note"); plain.remove("rom_missing"); plain.remove("overrides");
    let Ok(base) = resolve_media(&Value::Object(plain.clone())) else { return root.clone() };
    let (b, f) = (base["frames"].as_array(), root["frames"].as_array());
    let (Some(b), Some(f)) = (b, f) else { return root.clone() };
    let mut over = Map::new();
    for (i, fr) in f.iter().enumerate() { if b.get(i) != Some(fr) { over.insert(i.to_string(), fr["rows"].clone()); } }
    plain.insert("format".into(), json!(2));
    if !over.is_empty() { plain.insert("overrides".into(), Value::Object(over)); }
    Value::Object(plain)
}

/// Neue Zeichensatzdatei (Format 2), die nur auf das ROM verweist
pub fn new_reference(profile_id: &str, name: &str, base: &str, colors: &Value) -> Value {
    json!({ "format": 2, "kind": "charset", "profile": profile_id, "name": name, "colors": colors, "base": base })
}

/// Eine auswählbare Zeichensatzquelle („Aus ROM“)
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    pub reference: String,
    pub label: String,
    pub system: String,
    pub status: Status,
    /// kurzer Dateiname bzw. „fehlt“
    pub source: String,
}

/// Zeichensatz-Quellen für ein Profil (`c64.char.hires` …): alle gefundenen Abbilder mit ihren Sätzen; was fehlt, steht mit Status `Missing` (Standardsätze der Systeme).
/// MEGA65-Vollfarbe (`.fcm`) bietet die 1-Bit-Sätze des C64 und des MEGA65 an.
pub fn choices(store: &RomStore, profile_id: &str) -> Vec<Choice> {
    let fcm = profile_id.ends_with(".fcm");
    let fits = |set: &SetDef| set.profile == profile_id || (fcm && set.profile == "c64.char.hires") || (profile_id == "c128.char.hires" && set.profile == "c64.char.hires");
    let mut out: Vec<Choice> = vec![];
    let mut seen_missing: Vec<String> = vec![];
    let mut push = |c: Choice| if !out.iter().any(|x| x.reference == c.reference) { out.push(c) };
    // gefundene Abbilder
    for f in store.found() {
        let Some((system, role)) = store.role_of(f) else { continue };
        let (k, status) = (store.known_entry(f), status_of(store, f));
        let sets = match k { Some(k) => k.char_sets(&system, &role), None => systems::default_sets(&system, &role) };
        for set in sets.iter().filter(|s| fits(s)) {
            let best = store.resolve(&system, &role);
            let is_best = best.path.as_ref() == Some(&f.path);
            let rev = k.map(|k| revision_of(&k.id).to_string());
            let reference = RomRef { system: system.clone(), role: role.clone(), rev: if is_best { None } else { rev.clone().or_else(|| Some(f.file_name())) }, set: set.name.clone() }.to_text();
            let label = format!("{}: {}", k.map(|k| k.label.clone()).unwrap_or_else(|| vc_i18n::t!("media-rom-unbekannte-revision", system = systems::system(&system).map(|s| s.label_l()).unwrap_or_default(), role = systems::role(&system, &role).map(|r| r.label_l()).unwrap_or_default())), set.label);
            push(Choice { reference, label, system: system.clone(), status, source: f.file_name() });
        }
    }
    // fehlende Standardsätze
    for sd in systems::SYSTEMS {
        for rd in sd.roles {
            for set in systems::default_sets(sd.id, rd.id).iter().filter(|s| fits(s)) {
                if store.resolve(sd.id, rd.id).is_usable() { continue; }
                let reference = RomRef { system: sd.id.into(), role: rd.id.into(), rev: None, set: set.name.clone() }.to_text();
                if seen_missing.contains(&reference) { continue; }
                seen_missing.push(reference.clone());
                let builtin = vc_roms::fallback::bytes_for(set).is_some();
                push(Choice { reference, label: format!("{} {}: {}{}", sd.label_l(), rd.label_l(), set.label, if builtin { format!(" {}", vc_i18n::t!("media-ersatzschrift")) } else { String::new() }), system: sd.id.into(), status: if builtin { Status::Replacement } else { Status::Missing }, source: if builtin { vc_i18n::t!("media-ersatz-eingebaut").into() } else { vc_i18n::t!("media-fehlt") } });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plus4_saetze_haben_256_zeichen_mit_invers_haelfte() {
        for satz in ["upper", "lower"] {
            let v = resolve_media(&new_reference("plus4.char.hires", "t", &format!("rom:plus4/kernal#{satz}"), &Value::Null)).unwrap();
            assert_eq!(v["frames"].as_array().unwrap().len(), 256, "{satz}");
        }
    }

    #[test]
    fn verweis_hin_und_zurueck() {
        let r = RomRef::parse("rom:c64/chargen@906143-02#lower").unwrap();
        assert_eq!((r.system.as_str(), r.role.as_str(), r.rev.as_deref(), r.set.as_str()), ("c64", "chargen", Some("906143-02"), "lower"));
        assert_eq!(r.to_text(), "rom:c64/chargen@906143-02#lower");
        assert_eq!(RomRef::parse("rom:c64/chargen#upper").unwrap().rev, None);
        assert_eq!(RomRef::parse("rom:plus4/kernal#standard").unwrap().to_text(), "rom:plus4/kernal#upper", "alter Name des Plus/4-Satzes");
        for bad in ["c64/chargen#upper", "rom:c64#upper", "rom:c64/chargen", "rom:/x#y"] { assert!(RomRef::parse(bad).is_err(), "{bad}"); }
    }

    #[test]
    fn revisionskuerzel() { assert_eq!(revision_of("c64.chargen.901225-01"), "901225-01"); assert_eq!(revision_of("mega65.rom.open-roms"), "open-roms"); }
}
