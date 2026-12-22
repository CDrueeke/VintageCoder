// SPDX-License-Identifier: GPL-3.0-or-later
//! VintageCoder-Paket (`.vcpack`): ein gewöhnliches ZIP (gespeichert oder deflate) mit dem Manifest `vcpack.json` als erstem Eintrag
//! (Konzept `Konzept-Projektpaket`). Inhalt unter `projekt/`, Beilagen (Fehlerbericht) unter `beilage/`, Einbindungen von außerhalb
//! des Projektordners unter `extern/` (siehe `einbindungen`).
//!
//! Ein Paket ist fremde Eingabe: [`inspect`] prüft Aufbau, Pfade, Grenzen und Prüfsummen vollständig im Speicher, bevor [`extract`]
//! irgendetwas schreibt. Geschrieben wird in einen Zwischenordner, der erst am Ende umbenannt wird; Vorhandenes wird nie
//! überschrieben, Verknüpfungen und ausführbare Rechte werden nie angelegt, ausgeführt wird nichts.
use crate::copyproject::validate_name;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use vc_core::projname::{gueltig, nfc};

mod einbindungen;

pub const ENDUNG: &str = "vcpack";
const MANIFEST: &str = "vcpack.json";
pub const FORMAT: u32 = 1;
const BERICHT: &str = "beilage/BERICHT.md";

/// Grenzen beim Erzeugen bzw. beim Öffnen
#[derive(Clone, Copy, Debug)]
pub struct Limits { pub entries: usize, pub file: u64, pub total: u64, pub package: u64 }
pub const CREATE: Limits = Limits { entries: 5_000, file: 64 << 20, total: 256 << 20, package: 512 << 20 };
pub const OPEN: Limits = Limits { entries: 10_000, file: 128 << 20, total: 512 << 20, package: 512 << 20 };
/// Verhältnis entpackt zu gepackt, ab dem ein Eintrag als Größenbombe gilt (erst ab `RATIO_AB` Byte)
const RATIO: u64 = 1_000;
const RATIO_AB: u64 = 1 << 20;
/// Das Manifest wird als JSON gelesen: engere Grenze als für gewöhnliche Dateien
const MANIFEST_MAX: u64 = 4 << 20;
const PFAD_MAX: usize = 240;
const TIEFE_MAX: usize = 32;

/// Endungen, die weder gepackt noch angenommen werden
const GESPERRT: [&str; 18] = ["exe", "dll", "so", "dylib", "app", "command", "sh", "bat", "cmd", "ps1", "py", "jar", "scr", "lnk", "desktop", "msi", "pkg", "dmg"];
const DISKS: [&str; 4] = ["d64", "d71", "d81", "atr"];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Projekt { pub name: String, pub root: String, pub file: String, #[serde(default)] pub targets: Vec<String>, #[serde(default, skip_serializing_if = "Option::is_none")] pub main: Option<String>,
    /// Lage des Projektordners im entpackten Ordner; leer, solange nichts außerhalb eingebunden wird
    #[serde(default, skip_serializing_if = "String::is_empty")] pub dir: String }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Eintrag { pub path: String, pub size: u64, pub sha256: String }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ausschluss { pub rule: String, pub count: usize }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    pub kind: String,
    #[serde(default)] pub vintagecoder_version: String,
    #[serde(default)] pub created: String,
    #[serde(default)] pub reproducible: bool,
    pub project: Projekt,
    #[serde(default)] pub description: String,
    #[serde(default)] pub license: String,
    #[serde(default)] pub author: String,
    pub content_id: String,
    #[serde(default)] pub build_results: bool,
    pub files: Vec<Eintrag>,
    #[serde(default)] pub excluded: Vec<Ausschluss>,
    #[serde(default)] pub warnings_accepted: bool,
}

/// Was ins Paket kommt
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options { pub build: bool, pub disks: bool, pub roms: bool, pub description: String, pub license: String, pub report: String, pub reproducible: bool }
impl Default for Options { fn default() -> Self { Options { build: false, disks: false, roms: true, description: String::new(), license: String::new(), report: String::new(), reproducible: false } } }

/// Ein Befund der Prüfliste; `error` verhindert das Speichern, sonst muss er bestätigt werden. Gefundene Werte werden nie wiedergegeben.
/// `outside_root`: `file` liegt außerhalb des Projektordners (Pfad ab der gemeinsamen Ebene); `from`: wo die Datei eingebunden wird
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Befund { pub error: bool, pub kind: &'static str, pub file: String, pub line: usize, pub from: String, #[serde(rename = "extern")] pub outside_root: bool }

/// Datei von außerhalb des Projektordners: Pfad ab der gemeinsamen Ebene, Größe, Quelle auf diesem Rechner
#[derive(Clone, Debug)]
pub struct Extern { pub path: String, pub size: u64, source: PathBuf }

/// Vorschau: Dateien (Pfad im Projekt, Größe), Dateien von außerhalb, Befunde, Zahl und Größe der vorhandenen ROMs und Disketten
#[derive(Clone, Debug, Default)]
pub struct Plan { pub files: Vec<(String, u64)>, pub externals: Vec<Extern>, pub project_dir: String, pub total: u64, pub findings: Vec<Befund>, pub roms: (usize, u64), pub disks: usize, pub excluded: Vec<Ausschluss> }

fn crc32(d: &[u8]) -> u32 { vc_roms::hash::crc32(d) }
fn sha(d: &[u8]) -> String { vc_emu::install::sha256_hex(d) }
fn endung(name: &str) -> String { Path::new(name).extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default() }
fn gesperrt(name: &str) -> bool { GESPERRT.contains(&endung(name).as_str()) }
fn ist_disk(name: &str) -> bool { DISKS.contains(&endung(name).as_str()) }
fn io(p: &Path, e: std::io::Error) -> String { format!("{}: {e}", p.display()) }
/// Richtungszeichen (U+202E u. a.) lassen einen Namen in der Inhaltsliste anders aussehen, als die Datei heißt
fn richtungszeichen(c: char) -> bool { matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') }

/// Ein Pfadteil: gültig auf allen Systemen
fn teil_ok(t: &str) -> bool {
    if t.is_empty() || t == "." || t == ".." || t.ends_with('.') || t.ends_with(' ') { return false; }
    if t.chars().any(|c| c.is_control() || richtungszeichen(c) || "\\:*?\"<>|/".contains(c)) { return false; }
    let stamm = t.split('.').next().unwrap_or(t).trim_end().to_ascii_uppercase();
    let nummer = |p: &str| stamm.strip_prefix(p).is_some_and(|r| r.len() == 1 && matches!(r.as_bytes()[0], b'1'..=b'9'));
    !(matches!(stamm.as_str(), "CON" | "PRN" | "AUX" | "NUL") || nummer("COM") || nummer("LPT"))
}
/// Relativer Pfad mit `/`: kein führendes `/`, kein Laufwerk, kein `..`, keine in irgendeinem System ungültigen Zeichen
pub fn pfad_ok(p: &str) -> bool { !p.is_empty() && p.chars().count() <= PFAD_MAX && p.split('/').count() <= TIEFE_MAX && p.split('/').all(teil_ok) }
/// Vergleichsschlüssel: Dateisysteme von macOS und Windows unterscheiden weder Groß-/Kleinschreibung noch (macOS) die Unicode-Form
fn schluessel(p: &str) -> String { nfc(p).to_lowercase() }

// ---------------------------------------------------------------- Erzeugen

fn glob(muster: &[u8], text: &[u8]) -> bool {
    let (mut m, mut t, mut stern, mut merke) = (0, 0, None, 0);
    while t < text.len() {
        if m < muster.len() && (muster[m] == b'?' || muster[m] == text[t]) { m += 1; t += 1; }
        else if m < muster.len() && muster[m] == b'*' { stern = Some(m); merke = t; m += 1; }
        else if let Some(s) = stern { m = s + 1; merke += 1; t = merke; }
        else { return false; }
    }
    muster[m..].iter().all(|c| *c == b'*')
}
/// `.vcpackignore`: eine Regel je Zeile, `*` und `?`; mit `/` am Ende nur Ordner; ohne `/` im Muster gilt sie für den Namen in jedem Ordner
fn ignoriert(regeln: &[String], rel: &str, name: &str, ordner: bool) -> bool {
    regeln.iter().any(|r| {
        let (r, nur_ordner) = match r.strip_suffix('/') { Some(x) => (x, true), None => (r.as_str(), false) };
        if nur_ordner && !ordner { return false; }
        let r = r.strip_prefix('/').unwrap_or(r);
        glob(r.as_bytes(), if r.contains('/') { rel.as_bytes() } else { name.as_bytes() })
    })
}

fn bekanntes_rom(k: &vc_roms::KnownTable, p: &Path, size: u64) -> bool {
    let n = size as usize;
    if size > 1 << 20 || !(k.roms.iter().any(|r| r.size == n) || k.combined.iter().any(|r| r.size == n)) { return false; }
    let Ok(b) = std::fs::read(p) else { return false };
    let (c, s) = (crc32(&b), vc_roms::hash::sha1_hex(&b));
    k.find(b.len(), c, &s).is_some() || k.find_combined(b.len(), c, &s).is_some()
}

struct Lauf<'a> { root: &'a Path, o: &'a Options, regeln: Vec<String>, plan: Plan, aus: BTreeMap<&'static str, usize>, roms: vc_roms::KnownTable }

impl Lauf<'_> {
    fn weg(&mut self, regel: &'static str) { *self.aus.entry(regel).or_default() += 1; }
    fn befund(&mut self, error: bool, kind: &'static str, file: &str, line: usize) { self.befund_extern(error, kind, file, line, String::new(), false); }
    fn befund_extern(&mut self, error: bool, kind: &'static str, file: &str, line: usize, from: String, outside_root: bool) { self.plan.findings.push(Befund { error, kind, file: file.to_string(), line, from, outside_root }); }

    fn ordner(&mut self, dir: &Path, rel: &str) -> Result<(), String> {
        let mut es: Vec<_> = std::fs::read_dir(dir).map_err(|e| io(dir, e))?.flatten().collect();
        es.sort_by_key(|e| e.file_name());
        for e in es {
            let Some(name) = e.file_name().to_str().map(str::to_string) else { self.befund(true, "name", &format!("{rel}{}", e.file_name().to_string_lossy()), 0); continue };
            let r = format!("{rel}{name}");
            let klein = name.to_ascii_lowercase();
            let ft = e.file_type().map_err(|x| io(&e.path(), x))?;
            if name.starts_with('.') || klein == "thumbs.db" || klein == "desktop.ini" || name.ends_with('~') || [".tmp", ".bak", ".swp", ".vcprj.local.json"].iter().any(|x| klein.ends_with(x)) { self.weg("system"); continue; }
            if ignoriert(&self.regeln, &r, &name, ft.is_dir()) { self.weg("vcpackignore"); continue; }
            if ft.is_symlink() { self.befund(true, "symlink", &r, 0); continue; }
            if ft.is_dir() {
                if r == "build" && !self.o.build { self.weg("build"); continue; }
                if r == "build/export" { self.weg("build"); continue; }
                if matches!(r.as_str(), "graphics/standard" | "graphics/snapshot" | "graphics/dump") { self.weg("charset"); continue; }
                if gesperrt(&name) { self.befund(false, "blocked", &r, 0); self.weg("blocked"); continue; }
                self.ordner(&e.path(), &format!("{r}/"))?;
            } else if ft.is_file() {
                if endung(&name) == ENDUNG { self.weg("package"); continue; }
                let size = e.metadata().map_err(|x| io(&e.path(), x))?.len();
                if gesperrt(&name) { self.befund(false, "blocked", &r, 0); self.weg("blocked"); continue; }
                let rom = r.to_ascii_lowercase().starts_with("roms/");
                if rom { self.plan.roms.0 += 1; self.plan.roms.1 += size; if !self.o.roms { self.weg("roms"); continue; } }
                // Bekannte ROMs anderswo im Projekt kommen nie mit (nur „roms/“ auf Wunsch): erkannt an Größe und Prüfsummen
                else if bekanntes_rom(&self.roms, &e.path(), size) { self.befund(false, "rom", &r, 0); self.weg("roms"); continue; }
                if ist_disk(&name) && !r.starts_with("build/") { self.plan.disks += 1; if !self.o.disks { self.weg("disks"); continue; } self.befund(false, "disk", &r, 0); }
                if !pfad_ok(&r) { self.befund(true, "name", &r, 0); continue; }
                if size > CREATE.file { self.befund(true, "too-large", &r, 0); continue; }
                self.plan.total += size;
                self.plan.files.push((r, size));
            } else { self.weg("system"); }
        }
        Ok(())
    }

    /// Netz, kein Beweis: absolute Pfade, Netzadressen und Wörter für Zugangsdaten in Textdateien (auch in denen von außerhalb)
    fn durchsuchen(&mut self, projekt: &str) {
        let mut files: Vec<(String, u64, PathBuf, bool)> = self.plan.files.iter().filter(|(r, _)| !r.starts_with("build/") && !r.starts_with("roms/")).map(|(r, s)| (r.clone(), *s, self.root.join(r), false)).collect();
        files.extend(self.plan.externals.iter().map(|x| (x.path.clone(), x.size, x.source.clone(), true)));
        for (r, size, quelle, fremd) in files {
            if size > 4 << 20 { continue; }
            let Ok(mut b) = std::fs::read(quelle) else { continue };
            // Geprüft wird, was ins Paket kommt: die Projektdatei in ihrer angepassten Fassung
            if !fremd && r == projekt { if let Ok((_, neu)) = projektdatei_anpassen(&String::from_utf8_lossy(&b), self.root) { b = neu; } }
            if b.contains(&0) { continue; }
            let Ok(text) = std::str::from_utf8(&b) else { continue };
            let mut gemeldet = HashSet::new();
            for (n, zeile) in text.lines().enumerate() {
                for kind in zeile_pruefen(zeile) {
                    if gemeldet.insert(kind) { self.befund_extern(false, kind, &r, n + 1, String::new(), fremd); }
                }
            }
        }
    }
}

fn zeile_pruefen(zeile: &str) -> Vec<&'static str> {
    let mut v = vec![];
    let k = zeile.to_lowercase();
    if ["/users/", "/home/", "/volumes/", "c:\\", ":\\users\\", ":/users/", "\"~/"].iter().any(|m| k.contains(m)) { v.push("absolute-path"); }
    if ["192.168.", "ftp://", "smb://", "ssh://"].iter().any(|m| k.contains(m)) { v.push("network"); }
    if ["password=", "password:", "passwort=", "passwort:", "api_key", "apikey", "secret_key", "authorization:", "token=", "private key-----"].iter().any(|m| k.contains(m)) { v.push("secret"); }
    v
}

fn lauf<'a>(root: &'a Path, o: &'a Options) -> Result<Lauf<'a>, String> {
    let regeln = std::fs::read_to_string(root.join(".vcpackignore")).unwrap_or_default().lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(str::to_string).collect();
    let mut l = Lauf { root, o, regeln, plan: Plan::default(), aus: BTreeMap::new(), roms: vc_roms::KnownTable::builtin() };
    let datei = projektdatei(root)?;
    l.ordner(root, "")?;
    einbindungen::sammeln(&mut l)?;
    l.durchsuchen(&datei);
    if !l.plan.files.iter().any(|(r, _)| *r == datei) { l.befund(true, "no-project-file", &datei, 0); }
    let mut gesehen = HashSet::new();
    let doppelt: Vec<String> = l.plan.files.iter().map(|(r, _)| r).chain(l.plan.externals.iter().map(|x| &x.path)).filter(|r| !gesehen.insert(schluessel(r))).cloned().collect();
    for d in doppelt { l.befund(true, "case-collision", &d, 0); }
    if l.plan.files.len() + l.plan.externals.len() >= CREATE.entries { l.befund(true, "too-many", "", 0); }
    if l.plan.total > CREATE.total { l.befund(true, "too-large", "", 0); }
    l.plan.excluded = l.aus.iter().map(|(r, c)| Ausschluss { rule: r.to_string(), count: *c }).collect();
    Ok(l)
}

fn projektdatei(root: &Path) -> Result<String, String> {
    crate::projfile::find(root).and_then(|f| f.file_name().map(|n| n.to_string_lossy().into_owned())).ok_or_else(|| vc_i18n::t!("copyproject-im-ordner-p1-liegt-keine-projektdatei", p1 = root.display()))
}

/// Dateiliste und Prüfliste für die Anzeige vor dem Speichern
pub fn plan(root: &Path, o: &Options) -> Result<Plan, String> { Ok(lauf(root, o)?.plan) }

/// Projektdatei für das Paket: Startziel entfernen, absolute Pfade in den Projektordner relativ schreiben; Unbekanntes bleibt
fn projektdatei_anpassen(text: &str, root: &Path) -> Result<(serde_json::Value, Vec<u8>), String> {
    fn gehe(v: &mut serde_json::Value, praefixe: &[String]) {
        match v {
            serde_json::Value::String(s) => { for p in praefixe { if let Some(rest) = s.replace('\\', "/").strip_prefix(p.as_str()) { *s = rest.to_string(); break; } } }
            serde_json::Value::Array(a) => a.iter_mut().for_each(|x| gehe(x, praefixe)),
            serde_json::Value::Object(o) => o.values_mut().for_each(|x| gehe(x, praefixe)),
            _ => {}
        }
    }
    let mut v: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| vc_i18n::t!("paket-projektdatei-ungueltig", detail = e.to_string()))?;
    let mut praefixe = vec![format!("{}/", root.to_string_lossy().replace('\\', "/").trim_end_matches('/'))];
    if let Ok(c) = root.canonicalize() { praefixe.push(format!("{}/", c.to_string_lossy().replace('\\', "/").trim_end_matches('/'))); }
    gehe(&mut v, &praefixe);
    if let Some(t) = v.get_mut("targets").and_then(|t| t.as_array_mut()) { for z in t { if let Some(o) = z.as_object_mut() { o.remove("start_on"); } } }
    let mut out = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?; out.push('\n');
    Ok((v, out.into_bytes()))
}

/// Datum `JJJJ-MM-TT` (UTC) aus Sekunden seit 1970
pub fn datum(sekunden: u64) -> String {
    let z = (sekunden / 86_400) as i64 + 719_468;
    let era = z / 146_097; let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{m:02}-{d:02}", yoe + era * 400 + i64::from(m <= 2))
}

/// `created`: heute; im reproduzierbaren Modus aus `SOURCE_DATE_EPOCH`, sonst fest 1980-01-01 (Konzept 3.4)
fn erstellt(reproduzierbar: bool) -> String {
    if reproduzierbar { return std::env::var("SOURCE_DATE_EPOCH").ok().and_then(|v| v.parse::<u64>().ok()).map(datum).unwrap_or_else(|| "1980-01-01".into()); }
    datum(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0))
}

fn content_id(files: &[Eintrag]) -> String {
    let mut v: Vec<&Eintrag> = files.iter().collect(); v.sort_by(|a, b| a.path.cmp(&b.path));
    let s: String = v.iter().map(|f| format!("{}\0{}\n", f.path, f.sha256)).collect();
    format!("sha256:{}", sha(s.as_bytes()))
}

/// ZIP mit festen Zeiten (1980-01-01), UTF-8-Namen und ohne Rechte-Angaben
pub fn zip(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
    let (mut out, mut central) = (vec![], vec![]);
    for (name, data) in entries {
        let packed = miniz_oxide::deflate::compress_to_vec(data, 6);
        // Sehr gut packbare Dateien (lauter Nullen) bleiben ungepackt, damit die eigene Grenze gegen Größenbomben sie nicht ablehnt
        let bombe = data.len() as u64 > RATIO_AB && data.len() as u64 / (packed.len().max(1) as u64) >= RATIO / 2;
        let (method, body): (u16, &[u8]) = if data.len() < 64 || packed.len() >= data.len() || bombe { (0, data) } else { (8, &packed) };
        let offset = out.len() as u32;
        let mut kopf = vec![];
        for v in [20u16, 0x0800, method, 0, 0x0021] { kopf.extend(v.to_le_bytes()); }
        for v in [crc32(data), body.len() as u32, data.len() as u32] { kopf.extend(v.to_le_bytes()); }
        for v in [name.len() as u16, 0] { kopf.extend(v.to_le_bytes()); }
        out.extend(0x0403_4b50u32.to_le_bytes()); out.extend(&kopf); out.extend(name.as_bytes()); out.extend(body);
        central.extend(0x0201_4b50u32.to_le_bytes()); central.extend(20u16.to_le_bytes()); central.extend(&kopf);
        central.extend([0u8; 10]); central.extend(offset.to_le_bytes()); central.extend(name.as_bytes());
    }
    let start = out.len() as u32;
    out.extend(&central);
    out.extend(0x0605_4b50u32.to_le_bytes()); out.extend([0u8; 4]);
    for _ in 0..2 { out.extend((entries.len() as u16).to_le_bytes()); }
    out.extend((central.len() as u32).to_le_bytes()); out.extend(start.to_le_bytes()); out.extend([0, 0]);
    out
}

/// Paket schreiben. Befunde mit `error` verhindern das Speichern; Warnungen brauchen `accepted`. Liegt das Ziel im Projekt, wird abgelehnt.
pub fn write(root: &Path, ziel: &Path, o: &Options, accepted: bool) -> Result<Manifest, String> {
    let l = lauf(root, o)?;
    let p = l.plan;
    if p.findings.iter().any(|f| f.error) { return Err(vc_i18n::t!("paket-fehler-in-pruefliste").to_string()); }
    if !p.findings.is_empty() && !accepted { return Err(vc_i18n::t!("paket-warnungen-bestaetigen").to_string()); }
    let wurzel = root.canonicalize().map_err(|e| io(root, e))?;
    let eltern = ziel.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    if eltern.canonicalize().map_err(|e| io(eltern, e))?.starts_with(&wurzel) { return Err(vc_i18n::t!("paket-ziel-im-projekt").to_string()); }
    let datei = projektdatei(root)?;
    let mut inhalt: Vec<(String, Vec<u8>)> = vec![];
    let mut v = serde_json::Value::Null;
    for (rel, _) in &p.files {
        let mut b = std::fs::read(root.join(rel)).map_err(|e| io(&root.join(rel), e))?;
        if *rel == datei { let (j, neu) = projektdatei_anpassen(&String::from_utf8_lossy(&b), root)?; v = j; b = neu; }
        inhalt.push((format!("projekt/{}", nfc(rel)), b));
    }
    for x in &p.externals {
        let b = std::fs::read(&x.source).map_err(|e| io(&x.source, e))?;
        inhalt.push((format!("extern/{}", nfc(&x.path)), b));
    }
    let dir = nfc(&p.project_dir);
    if !o.report.trim().is_empty() {
        let bericht = schluessel(&zielpfad(BERICHT, &dir));
        inhalt.retain(|(n, _)| schluessel(&zielpfad(n, &dir)) != bericht);   // ein Bericht aus einem früheren Import wird ersetzt
        inhalt.push((BERICHT.to_string(), format!("{}\n", o.report.trim()).into_bytes()));
    }
    inhalt.sort_by(|a, b| a.0.cmp(&b.0));
    let mut files = vec![];
    let mut total = 0u64;
    for (name, b) in &inhalt {
        total += b.len() as u64;
        if b.len() as u64 > CREATE.file || total > CREATE.total { return Err(vc_i18n::t!("paket-zu-gross").to_string()); }
        files.push(Eintrag { path: name.clone(), size: b.len() as u64, sha256: sha(b) });
    }
    let ordner = wurzel.file_name().map(|n| nfc(&n.to_string_lossy())).unwrap_or_default();
    let name = v["project"]["name"].as_str().filter(|s| !s.is_empty()).map(str::to_string).unwrap_or_else(|| ordner.clone());
    let targets = v["targets"].as_array().map(|a| a.iter().filter_map(|t| t["system"].as_str().filter(|s| !s.is_empty()).or_else(|| t["id"].as_str()).map(str::to_string)).collect()).unwrap_or_default();
    let m = Manifest {
        format: FORMAT, kind: "project".into(), vintagecoder_version: env!("CARGO_PKG_VERSION").into(),
        created: erstellt(o.reproducible), reproducible: o.reproducible,
        project: Projekt { name, root: ordner, file: datei, targets, main: v["main"].as_str().map(str::to_string), dir },
        description: o.description.trim().to_string(), license: o.license.trim().to_string(), author: String::new(),
        content_id: content_id(&files), build_results: p.files.iter().any(|(r, _)| r.starts_with("build/")), files, excluded: p.excluded, warnings_accepted: !p.findings.is_empty(),
    };
    let mut json = serde_json::to_string_pretty(&m).map_err(|e| e.to_string())?; json.push('\n');
    inhalt.insert(0, (MANIFEST.to_string(), json.into_bytes()));
    let bytes = zip(&inhalt);
    if bytes.len() as u64 > CREATE.package { return Err(vc_i18n::t!("paket-zu-gross").to_string()); }
    pruefen(&bytes, &OPEN)?;   // Selbstprüfung: nie ein Paket schreiben, das sich nicht öffnen lässt
    vc_core::atomar::schreiben(ziel, bytes).map_err(|e| io(ziel, e))?;
    Ok(m)
}

// ---------------------------------------------------------------- Öffnen

/// Geprüftes Paket: Manifest und alle Inhalte im Speicher
#[derive(Debug)]
pub struct Paket { pub manifest: Manifest, files: Vec<(String, Vec<u8>)> }

fn schaden(was: &str) -> String { vc_i18n::t!("paket-beschaedigt", detail = was) }
fn u16le(b: &[u8], o: usize) -> Result<u64, String> { b.get(o..o + 2).map(|s| u16::from_le_bytes([s[0], s[1]]) as u64).ok_or_else(|| schaden("ZIP")) }
fn u32le(b: &[u8], o: usize) -> Result<u64, String> { b.get(o..o + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as u64).ok_or_else(|| schaden("ZIP")) }

struct Kopf { name: String, method: u64, crc: u64, packed: u64, size: u64, offset: u64 }

/// Strenger ZIP-Leser: Verzeichnis vollständig prüfen, dann mit Grenzen entpacken
fn unzip(data: &[u8], lim: &Limits) -> Result<Vec<(String, Vec<u8>)>, String> {
    let kein = || vc_i18n::t!("paket-kein-paket").to_string();
    if data.len() < 22 || !data.starts_with(b"PK\x03\x04") { return Err(kein()); }
    let eocd = data.len() - 22;   // Kommentare schreibt das Format nicht
    if data[eocd..eocd + 4] != [0x50, 0x4B, 5, 6] || u16le(data, eocd + 20)? != 0 { return Err(kein()); }
    if u16le(data, eocd + 4)? != 0 || u16le(data, eocd + 6)? != 0 { return Err(schaden("multipart")); }
    let (n, n_gesamt, cd_len, cd_ab) = (u16le(data, eocd + 8)?, u16le(data, eocd + 10)?, u32le(data, eocd + 12)?, u32le(data, eocd + 16)?);
    if n != n_gesamt || n == 0xFFFF || cd_ab == 0xFFFF_FFFF { return Err(schaden("ZIP64")); }
    if n as usize > lim.entries { return Err(vc_i18n::t!("paket-zu-viele-dateien").to_string()); }
    if cd_ab.checked_add(cd_len) != Some(eocd as u64) { return Err(schaden("directory")); }
    let mut p = cd_ab as usize;
    let mut koepfe: Vec<Kopf> = vec![];
    let mut namen = HashSet::new();
    let mut summe = 0u64;
    for _ in 0..n {
        if data.get(p..p + 4) != Some(&[0x50, 0x4B, 1, 2]) { return Err(schaden("directory")); }
        let (made, flags, method, crc, packed, size) = (u16le(data, p + 4)?, u16le(data, p + 8)?, u16le(data, p + 10)?, u32le(data, p + 16)?, u32le(data, p + 20)?, u32le(data, p + 24)?);
        let (nlen, elen, clen, disk, attr, offset) = (u16le(data, p + 28)? as usize, u16le(data, p + 30)? as usize, u16le(data, p + 32)? as usize, u16le(data, p + 34)?, u32le(data, p + 38)?, u32le(data, p + 42)?);
        let roh = data.get(p + 46..p + 46 + nlen).ok_or_else(|| schaden("name"))?;
        let name = std::str::from_utf8(roh).map_err(|_| schaden("UTF-8"))?.to_string();
        p += 46 + nlen + elen + clen;
        // Unix-Dateiart: nur gewöhnliche Dateien (keine Verknüpfungen, Geräte, Ordner)
        let art = (attr >> 16) & 0o170000;
        if (made >> 8) == 3 && art != 0 && art != 0o100000 { return Err(vc_i18n::t!("paket-verknuepfung", name = name.escape_debug().to_string())); }
        if flags & !0x0806 != 0 { return Err(schaden("flags")); }   // erlaubt: UTF-8 und Angaben zur Packstufe; nicht: Verschlüsselung, nachgestellte Größen
        if !(method == 0 || method == 8) || disk != 0 || (method == 0 && packed != size) { return Err(schaden("method")); }
        if packed == 0xFFFF_FFFF || size == 0xFFFF_FFFF || offset == 0xFFFF_FFFF { return Err(schaden("ZIP64")); }
        let wo = name.split_once('/').map(|x| x.0);
        // Versteckte Namen schreibt VintageCoder nie; „.git“ mit Hooks oder Konfiguration könnte später Programme starten lassen
        if !(name == MANIFEST || (pfad_ok(&name) && matches!(wo, Some("projekt" | "beilage" | "extern")) && !name.split('/').any(|t| t.starts_with('.')))) { return Err(vc_i18n::t!("paket-pfad-unzulaessig", name = name.escape_debug().to_string())); }
        if name.split('/').any(gesperrt) { return Err(vc_i18n::t!("paket-ausfuehrbar", name = &name)); }
        if !namen.insert(schluessel(&name)) { return Err(vc_i18n::t!("paket-doppelt", name = &name)); }
        summe = summe.saturating_add(size);
        if size > lim.file || summe > lim.total || (name == MANIFEST && size > MANIFEST_MAX) { return Err(vc_i18n::t!("paket-zu-gross").to_string()); }
        if size > RATIO_AB && size / packed.max(1) >= RATIO { return Err(vc_i18n::t!("paket-groessenbombe", name = &name)); }
        koepfe.push(Kopf { name, method, crc, packed, size, offset });
    }
    if p != eocd { return Err(schaden("directory")); }
    if koepfe.first().map(|k| k.name.as_str()) != Some(MANIFEST) { return Err(kein()); }
    // Lokale Köpfe müssen zum Verzeichnis passen und lückenlos aufeinander folgen (keine Überlappung, nichts Verstecktes)
    koepfe.sort_by_key(|k| k.offset);
    let mut ende = 0u64;
    let mut out = vec![];
    for k in &koepfe {
        let o = k.offset as usize;
        if k.offset != ende || data.get(o..o + 4) != Some(&[0x50, 0x4B, 3, 4]) { return Err(schaden("overlap")); }
        let (method, crc, packed, size) = (u16le(data, o + 8)?, u32le(data, o + 14)?, u32le(data, o + 18)?, u32le(data, o + 22)?);
        let (nlen, elen) = (u16le(data, o + 26)? as usize, u16le(data, o + 28)? as usize);
        if (method, crc, packed, size) != (k.method, k.crc, k.packed, k.size) || data.get(o + 30..o + 30 + nlen) != Some(k.name.as_bytes()) { return Err(schaden(&k.name)); }
        let ab = o + 30 + nlen + elen;
        let roh = data.get(ab..ab.saturating_add(k.packed as usize)).ok_or_else(|| schaden(&k.name))?;
        ende = (ab + k.packed as usize) as u64;
        if ende > cd_ab { return Err(schaden("overlap")); }
        let b = if k.method == 0 { roh.to_vec() } else { miniz_oxide::inflate::decompress_to_vec_with_limit(roh, k.size as usize).map_err(|_| schaden(&k.name))? };
        if b.len() as u64 != k.size || crc32(&b) as u64 != k.crc { return Err(vc_i18n::t!("paket-pruefsumme", name = &k.name)); }
        out.push((k.name.clone(), b));
    }
    if ende != cd_ab { return Err(schaden("directory")); }
    Ok(out)
}

/// Paket aus Bytes prüfen (nichts wird geschrieben)
pub fn pruefen(data: &[u8], lim: &Limits) -> Result<Paket, String> {
    let mut e = unzip(data, lim)?;
    let (_, json) = e.remove(0);
    let v: serde_json::Value = serde_json::from_slice(&json).map_err(|_| schaden(MANIFEST))?;
    match v["format"].as_u64() {
        Some(f) if f == FORMAT as u64 => {}
        Some(f) if f > FORMAT as u64 => return Err(vc_i18n::t!("paket-format-neuer", f = f.to_string())),
        _ => return Err(schaden("format")),
    }
    let m: Manifest = serde_json::from_value(v).map_err(|_| schaden(MANIFEST))?;
    if m.kind != "project" { return Err(schaden("kind")); }
    if m.files.len() != e.len() { return Err(schaden(MANIFEST)); }
    let liste: BTreeMap<&str, &Eintrag> = m.files.iter().map(|f| (f.path.as_str(), f)).collect();
    for (name, b) in &e {
        let f = liste.get(name.as_str()).ok_or_else(|| schaden(name))?;
        if f.size != b.len() as u64 || f.sha256 != sha(b) { return Err(vc_i18n::t!("paket-pruefsumme", name = name)); }
    }
    if content_id(&m.files) != m.content_id { return Err(schaden("content_id")); }
    // Projektdatei: oberste Ebene, lesbar
    let pf = format!("projekt/{}", m.project.file);
    if m.project.file.contains('/') || endung(&m.project.file) != "vcprj" { return Err(schaden("project.file")); }
    let (_, text) = e.iter().find(|(n, _)| *n == pf).ok_or_else(|| schaden("project.file"))?;
    serde_json::from_str::<crate::projfile::ProjectFile>(String::from_utf8_lossy(text).trim_start_matches('\u{feff}')).map_err(|x| vc_i18n::t!("paket-projektdatei-ungueltig", detail = x.to_string()))?;
    // Ziele auf der Platte dürfen nicht zusammenfallen (`projekt/beilage/x` und `beilage/x`) und keine Datei darf zugleich Ordner sein
    // Lage des Projektordners (nur mit Einbindungen von außerhalb); `extern/` darf nie in ihn hineinschreiben
    let dir = m.project.dir.as_str();
    if !dir.is_empty() && !(pfad_ok(dir) && !dir.split('/').any(|t| t.starts_with('.') || gesperrt(t))) { return Err(vc_i18n::t!("paket-pfad-unzulaessig", name = dir.escape_debug().to_string())); }
    let dk = schluessel(dir);
    for (n, _) in &e {
        let Some(rest) = n.strip_prefix("extern/") else { continue };
        let k = schluessel(rest);
        if dk.is_empty() || k == dk || k.starts_with(&format!("{dk}/")) { return Err(vc_i18n::t!("paket-pfad-unzulaessig", name = n.escape_debug().to_string())); }
    }
    let ziele: Vec<String> = e.iter().map(|(n, _)| schluessel(&zielpfad(n, dir))).collect();
    let menge: HashSet<&str> = ziele.iter().map(String::as_str).collect();
    if menge.len() != ziele.len() { return Err(schaden("duplicate")); }
    for z in &ziele { for (i, _) in z.match_indices('/') { if menge.contains(&z[..i]) { return Err(schaden("duplicate")); } } }
    Ok(Paket { manifest: m, files: e })
}

/// Paketdatei lesen und prüfen
pub fn inspect(datei: &Path) -> Result<Paket, String> {
    let meta = std::fs::metadata(datei).map_err(|e| io(datei, e))?;
    if !meta.is_file() { return Err(vc_i18n::t!("paket-kein-paket").to_string()); }
    if meta.len() > OPEN.package { return Err(vc_i18n::t!("paket-zu-gross").to_string()); }
    pruefen(&std::fs::read(datei).map_err(|e| io(datei, e))?, &OPEN)
}

/// Wohin ein Eintrag im neuen Ordner kommt: `extern/` behält seinen Abstand, der Rest liegt im Projektordner (`dir`)
fn zielpfad(name: &str, dir: &str) -> String {
    if let Some(r) = name.strip_prefix("extern/") { return r.to_string(); }
    let r = name.strip_prefix("projekt/").unwrap_or(name);
    if dir.is_empty() { r.to_string() } else { format!("{dir}/{r}") }
}

impl Paket {
    /// Vorgeschlagener Ordnername aus dem Manifest, falls als Name brauchbar
    pub fn ordnername(&self) -> String {
        [self.manifest.project.root.as_str(), self.manifest.project.name.as_str(), self.manifest.project.file.trim_end_matches(".vcprj")]
            .into_iter().find_map(|n| validate_name(n).ok().filter(|n| !gesperrt(n) && pfad_ok(n))).unwrap_or_else(|| "projekt".into())
    }
    /// Freier Name in `eltern`: der Ordnername des Pakets, sonst mit `-2`, `-3`, … ; der zweite Wert sagt, ob der Name belegt war
    pub fn freier_name(&self, eltern: &Path) -> (String, bool) {
        let basis = self.ordnername();
        if !belegt(eltern, &basis) { return (basis, false); }
        // der neue Name folgt der Regel für Projektnamen: Unzulässiges (z. B. Leerzeichen) wird zu „-“
        let kurz: String = basis.chars().map(|c| if vc_core::projname::zeichen_ok(c) { c } else { '-' }).take(vc_core::projname::MAX_ZEICHEN - 4).collect();
        let n = (2..1000).map(|i| format!("{kurz}-{i}")).find(|n| !belegt(eltern, n)).unwrap_or(basis);
        (n, true)
    }
    /// Dateien (Pfad im Zielordner, Größe)
    pub fn dateien(&self) -> Vec<(String, u64)> { self.files.iter().map(|(n, b)| (zielpfad(n, &self.manifest.project.dir), b.len() as u64)).collect() }
    /// Dateien von außerhalb des Projektordners (Pfad im Zielordner)
    pub fn externe(&self) -> Vec<String> { self.files.iter().filter_map(|(n, _)| n.strip_prefix("extern/").map(str::to_string)).collect() }
}

fn belegt(eltern: &Path, name: &str) -> bool {
    let s = schluessel(name);
    eltern.join(name).symlink_metadata().is_ok() || std::fs::read_dir(eltern).is_ok_and(|r| r.flatten().any(|e| schluessel(&e.file_name().to_string_lossy()) == s))
}

/// Warum der Zielname nicht geht (`None` = frei und gültig). Ein neuer Name folgt der Regel für Projektnamen; der Name aus dem Paket bleibt erlaubt.
pub fn ziel_problem(p: &Paket, eltern: &Path, name: &str) -> Option<String> {
    let n = nfc(name.trim());
    if let Err(e) = validate_name(&n) { return Some(e); }
    if gesperrt(&n) || !pfad_ok(&n) { return Some(vc_i18n::t!("projekt-name-regel").to_string()); }
    let (vorschlag, _) = p.freier_name(eltern);
    if !gueltig(&n) && n != p.ordnername() && n != vorschlag { return Some(vc_i18n::t!("projekt-name-regel").to_string()); }
    if !eltern.is_absolute() { return Some(vc_i18n::t!("paket-ordner-nicht-absolut").to_string()); }
    if belegt(eltern, &n) { return Some(vc_i18n::t!("projekt-ordner-vorhanden", name = &n)); }
    None
}

/// In den neuen Ordner `eltern/name` entpacken. Liefert den Projektordner (bei Einbindungen von außerhalb ein Ordner darin; dann behalten
/// Projektordner und Projektdatei ihre Namen, damit alle Pfade gültig bleiben). Der Ordner darf noch nicht existieren.
pub fn extract(p: &Paket, eltern: &Path, name: &str) -> Result<PathBuf, String> {
    if let Some(e) = ziel_problem(p, eltern, name) { return Err(e); }
    let name = nfc(name.trim());
    std::fs::create_dir_all(eltern).map_err(|e| io(eltern, e))?;
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let tmp = eltern.join(format!(".vcpack-tmp-{}-{nanos}", std::process::id()));
    std::fs::create_dir(&tmp).map_err(|e| io(&tmp, e))?;
    let dest = eltern.join(&name);
    let r = (|| -> Result<(), String> {
        for (n, b) in &p.files {
            let rel = zielpfad(n, &p.manifest.project.dir);
            // je Teil geprüft: der Ordner des Projekts kann den Pfad über die Paketgrenze hinaus verlängern
            if rel.split('/').any(|t| !teil_ok(t)) { return Err(vc_i18n::t!("paket-pfad-unzulaessig", name = &rel)); }
            let to = rel.split('/').fold(tmp.clone(), |d, t| d.join(t));
            if let Some(d) = to.parent() { std::fs::create_dir_all(d).map_err(|e| io(d, e))?; }
            // `create_new`: fallen zwei Namen auf diesem Dateisystem zusammen, bricht das Entpacken ab statt zu überschreiben
            let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&to).map_err(|e| io(&to, e))?;
            std::io::Write::write_all(&mut f, b).map_err(|e| io(&to, e))?;
        }
        if p.manifest.project.dir.is_empty() && name != p.manifest.project.root { umbenennen(&tmp, &p.manifest.project.file, &name)?; }
        if dest.symlink_metadata().is_ok() { return Err(vc_i18n::t!("projekt-ordner-vorhanden", name = &name)); }
        std::fs::rename(&tmp, &dest).map_err(|e| io(&dest, e))
    })();
    if r.is_err() { let _ = std::fs::remove_dir_all(&tmp); }
    r.map(|()| p.manifest.project.dir.split('/').filter(|t| !t.is_empty()).fold(dest, |d, t| d.join(t)))
}

/// Projektname und Projektdatei erhalten den neuen Namen
fn umbenennen(dir: &Path, alt: &str, name: &str) -> Result<(), String> {
    let alt_p = dir.join(alt);
    let neu = format!("{name}.vcprj");
    let text = std::fs::read_to_string(&alt_p).map_err(|e| io(&alt_p, e))?;
    let mut v: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| vc_i18n::t!("paket-projektdatei-ungueltig", detail = e.to_string()))?;
    if !v.get("project").is_some_and(|p| p.is_object()) { v["project"] = serde_json::json!({}); }
    v["project"]["name"] = serde_json::Value::String(name.to_string());
    let mut out = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?; out.push('\n');
    if schluessel(&neu) != schluessel(alt) && dir.join(&neu).symlink_metadata().is_ok() { return Err(vc_i18n::t!("projekt-datei-vorhanden", name = &neu)); }
    std::fs::remove_file(&alt_p).map_err(|e| io(&alt_p, e))?;
    std::fs::write(dir.join(&neu), out).map_err(|e| io(&dir.join(&neu), e))
}

#[cfg(test)]
mod tests;
