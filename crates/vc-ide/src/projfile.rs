// SPDX-License-Identifier: GPL-3.0-or-later
//! Projektdatei (`*.vcprj`): Modell, Laden/Speichern, Prüfung und Gesamt-Build über alle Quellen.
//!
//! ```json
//! { "format": 1, "project": {"name": …, "description": …},
//!   "targets": [{"id": "c64", "system": "c64", …}],
//!   "sources": [{"targets": ["c64"], "kind": "asm", "files": ["a.asm", "b.asm"]}],
//!   "main": "a.asm",                                   // Startprogramm für „Starten“ (F5)
//!   "disk": {"format": "d64", "name": "MEINEDISK", "file": "build/demo.d64", "files": ["a.asm"]},   // optional: erste Diskette (Startdiskette)
//!   "disks": [{"format": "d64", "name": "DATEN", "entries": [{"file": "level.bin"}]}],   // optional: weitere Disketten, gleiche Struktur
//!   "layout": {"binary": "res/bin", "source": "src/lib"},   // optional: Zielordner je Kategorie
//!   "assets": [{"file": "data/font.bin", "category": "charset", "description": "Zeichensatz-Rohdaten"}] }   // optional: weitere Dateien
//! ```
use crate::build::Ctx;
pub use vc_basic::numbering::Numbering;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Meta {
    #[serde(default)] pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")] pub description: String,
    #[serde(flatten)] pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TargetDef {
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")] pub system: String,
    #[serde(default, skip_serializing_if = "String::is_empty")] pub cpu: String,
    #[serde(default, skip_serializing_if = "String::is_empty")] pub variant: String,
    #[serde(default, skip_serializing_if = "String::is_empty")] pub illegals: String,
    #[serde(default, skip_serializing_if = "String::is_empty")] pub emulator: String,
    /// Nur für dieses Projekt: Kennung des Standard-Emulators dieses Systems aus den globalen Einstellungen (leer = globaler Standard)
    #[serde(default, skip_serializing_if = "String::is_empty")] pub default_emulator: String,
    /// Nur für dieses Projekt: Startziel (F5) dieses Systems – `@emulator` oder die Kennung einer Maschine aus den globalen Einstellungen (leer = globaler Wert)
    #[serde(default, skip_serializing_if = "String::is_empty")] pub start_on: String,
    #[serde(flatten)] pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Source {
    #[serde(default)] pub targets: Vec<String>,
    #[serde(default)] pub kind: String,
    #[serde(default)] pub files: Vec<String>,
    /// BASIC-Dialekt (nur Art `basic`): z. B. `turbo_basic_xl`; leer = Standarddialekt des Targets
    #[serde(default, skip_serializing_if = "String::is_empty")] pub dialect: String,
    /// Nur Art `basic`: Die Quellen dieser Gruppe werden beim Build erst nach Assembler konvertiert (basic2asm), der Build gilt dann dem Ergebnis
    #[serde(default, skip_serializing_if = "Option::is_none")] pub convert: Option<ConvertSpec>,
}

/// Einstellungen der Konvertierung BASIC → Assembler für eine Quellgruppe
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ConvertSpec {
    /// Zielsystem der Laufzeit (`c64`, `c128`, `plus4`); leer: Target der Gruppe
    #[serde(default, skip_serializing_if = "String::is_empty")] pub target: String,
    /// Ausgabedatei relativ zum Projekt; leer: `<name>_asm.asm` neben der Quelle
    #[serde(default, skip_serializing_if = "String::is_empty")] pub out: String,
    #[serde(default, skip_serializing_if = "is_false")] pub int_div: bool,
    #[serde(default, skip_serializing_if = "is_false")] pub float: bool,
    /// Zeilenverfolgung (Vorgabe: an)
    #[serde(default = "yes", skip_serializing_if = "is_true")] pub track_line: bool,
    #[serde(default, skip_serializing_if = "is_false")] pub no_rem: bool,
    /// Stil `inline` (einfache Ganzzahlausdrücke als direkte Befehle)
    #[serde(default, skip_serializing_if = "is_false")] pub inline: bool,
    /// Laufzeit in die erzeugte Datei kopieren (statt `#include`)
    #[serde(default, skip_serializing_if = "is_false")] pub embed: bool,
    /// Quelle ist Turbo BASIC XL (nur atari8)
    #[serde(default, skip_serializing_if = "is_false")] pub turbo: bool,
}
fn yes() -> bool { true }
fn is_true(b: &bool) -> bool { *b }
fn is_false(b: &bool) -> bool { !*b }

/// Name des Projektbilds im Projektordner (sichtbar, wird mit eingecheckt)
pub const PREVIEW_FILE: &str = "projektbild.png";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DiskSpec {
    /// d64, d71, d81 oder atr
    pub format: String,
    #[serde(default, skip_serializing_if = "String::is_empty")] pub name: String,
    /// Ausgabedatei relativ zum Projekt (Standard: `build/<Projektordner>.<format>`)
    #[serde(default, skip_serializing_if = "String::is_empty")] pub file: String,
    /// Quelldateien, deren Programme auf die Diskette kommen (leer: alle)
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub files: Vec<String>,
    /// Diskettenliste in Schreibreihenfolge (Programme aus dem Build und Projektdateien). Leer: es gilt `files`.
    /// Ist sie gefüllt, geht sie vor; `files` nennt dann nur noch die Programme daraus (für ältere Fassungen, die `entries` nicht kennen).
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub entries: Vec<DiskEntry>,
    /// Nur weitere Disketten: beim Start im Emulator einlegen, Laufwerk 9, 10 oder 11 (Atari: D2:, D3:, D4:); 0 = nicht.
    /// Die erste Diskette ist immer Laufwerk 8 bzw. D1:
    #[serde(default, skip_serializing_if = "is_zero")] pub drive: u8,
}
fn is_zero(d: &u8) -> bool { *d == 0 }
/// Wählbare Laufwerke weiterer Disketten
pub const LAUFWERKE: [u8; 3] = [9, 10, 11];

/// Eintrag der Diskettenliste: genau eines von `source` (Programm dieser Quelle aus dem Build) oder `file` (Datei des Projekts, unverändert übernommen)
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DiskEntry {
    #[serde(default, skip_serializing_if = "String::is_empty")] pub source: String,
    #[serde(default, skip_serializing_if = "String::is_empty")] pub file: String,
    /// Name auf der Diskette (leer: aus dem Dateinamen)
    #[serde(default, skip_serializing_if = "String::is_empty")] pub name: String,
    /// `prg`, `seq` oder `usr` (leer: Programme und `.prg` als PRG, sonst SEQ); Atari-Disketten kennen keine Dateitypen
    #[serde(default, rename = "type", skip_serializing_if = "String::is_empty")] pub ftype: String,
    /// Nur Editor-Dateien (`.vcchar`, `.vcsprite` …): Ladeadresse (`$3000`). Gesetzt: beim Build entsteht daraus eine Binärdatei; leer: die Datei kommt unverändert auf die Diskette
    #[serde(default, skip_serializing_if = "String::is_empty")] pub address: String,
    /// Teil der Editor-Datei (`chars`, `attrs` …); leer: alle Teile hintereinander
    #[serde(default, skip_serializing_if = "String::is_empty")] pub part: String,
}

impl DiskSpec {
    /// Programmquellen der Liste in Reihenfolge nach `files` spiegeln (nur wenn es eine Liste gibt)
    pub fn spiegeln(&mut self) {
        if !self.entries.is_empty() { self.files = self.entries.iter().filter(|e| !e.source.is_empty()).map(|e| e.source.clone()).collect(); }
    }
    /// Verweise auf `old` ändern (`new`) oder entfernen (`None`)
    pub fn pfad_aendern(&mut self, old: &str, new: Option<&str>) {
        match new {
            Some(n) => {
                for f in &mut self.files { if f == old { *f = n.to_string(); } }
                for e in &mut self.entries { if e.source == old { e.source = n.to_string(); } if e.file == old { e.file = n.to_string(); } }
            }
            None => { self.files.retain(|f| f != old); self.entries.retain(|e| e.source != old && e.file != old); }
        }
    }
    pub fn verweist_auf(&self, rel: &str) -> bool { self.files.iter().any(|f| f == rel) || self.entries.iter().any(|e| e.source == rel || e.file == rel) }
}

/// Name, unter dem eine Datei ohne eigene Angabe auf die Diskette kommt (`ext` nur für Atari von Belang)
pub fn disk_default_name(format: &str, stem: &str, ext: &str) -> String { disk_name(format, stem, ext) }

/// Ladeadresse eines Eintrags: `$3000`, `0x3000` oder dezimal
pub fn disk_adresse(s: &str) -> Option<u16> {
    let s = s.trim();
    match s.strip_prefix('$').or_else(|| s.strip_prefix("0x")) { Some(h) if !h.starts_with('+') => u16::from_str_radix(h, 16).ok(), Some(_) => None, None => s.parse().ok() }
}

/// Vorschlag für den Namen von Editor-Daten: Commodore `NAME` bzw. `NAME.TEIL` (16 Zeichen), Atari `NAME.BIN` bzw. `NAME.TEI`
pub fn disk_daten_name(format: &str, stem: &str, teil: &str) -> String {
    if format == "atr" {
        let ext = match teil { "" => "bin", "chars" => "chr", "attrs" => "att", t => t };
        return disk_name(format, stem, ext);
    }
    if teil.is_empty() { return disk_name(format, stem, ""); }
    let frei = 15usize.saturating_sub(teil.len());
    disk_name(format, &format!("{}.{teil}", stem.chars().take(frei).collect::<String>()), "")
}

/// Name auf der Diskette, wenn der Eintrag keinen eigenen hat; `pfad` ist die Datei, die kopiert wird, bzw. die Quelle
fn eintrag_name(format: &str, e: &DiskEntry, pfad: &str, ext: Option<&str>) -> String {
    let p = Path::new(pfad);
    let stem = p.file_stem().unwrap_or_default().to_string_lossy();
    if !e.address.is_empty() { return disk_daten_name(format, &stem, &e.part); }
    disk_name(format, &stem, &ext.map(str::to_string).unwrap_or_else(|| p.extension().unwrap_or_default().to_string_lossy().into_owned()))
}

/// GEOS-Datei im CVT-Format, die beim Build wieder mit ihrer Struktur auf die Diskette kommt: nur Projektdateien ohne
/// Ladeadresse und ohne ausdrücklichen Dateityp (`prg`, `seq`, `usr` übernimmt die Datei, wie sie ist), nicht auf Atari-Disketten.
/// Ergebnis: (Name aus der Datei, belegte Blöcke)
pub fn disk_geos(root: &Path, format: &str, e: &DiskEntry) -> Option<(String, usize)> {
    if format == "atr" || !e.source.is_empty() || !e.address.is_empty() || !e.ftype.is_empty() { return None; }
    let p = crate::safepath::resolve(root, &e.file).ok()?;
    // größer als eine D81 kann keine Datei auf der Diskette sein
    if !std::fs::metadata(&p).is_ok_and(|m| m.is_file() && (508..=1_000_000).contains(&m.len())) { return None; }
    let b = std::fs::read(p).ok()?;
    Some((vc_disk::cvt_name(&b)?, vc_disk::cvt_blocks(&b)?))
}

/// Dateityp eines Eintrags ohne eigene Angabe
pub fn disk_default_type(e: &DiskEntry) -> &'static str { if !e.source.is_empty() || !e.address.is_empty() || e.file.to_ascii_lowercase().ends_with(".prg") { "prg" } else { "seq" } }

/// Ist `name` als Dateiname auf einer Diskette dieses Formats zulässig?
pub fn disk_name_ok(format: &str, name: &str) -> bool {
    if format == "atr" { vc_disk::Atr::valid_dos2_name(&name.to_ascii_uppercase()) }
    else { !name.is_empty() && name.len() <= 16 && name.chars().all(|c| (' '..='~').contains(&c) && !"\"*?,:".contains(c)) }
}

/// Turbo BASIC XL (Atari): Diskette des Anwenders im Projekt (Kopie unter `turbo/`), auf die beim Build das Programm als `AUTORUN.BAS` kommt.
/// Siehe `crate::turbo`; das Feld ist optional, ältere Fassungen ignorieren es.
///
/// ```json
/// "turbo": { "disk": "turbo/Turbo_Basic_XL.atr", "sha256": "…", "program": "AUTORUN.BAS", "files": ["daten/hallo.dat:HALLO.DAT"] }
/// ```
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TurboSpec {
    /// Kopie der Diskette relativ zum Projekt (leer: keine bereitgestellt)
    #[serde(default, skip_serializing_if = "String::is_empty")] pub disk: String,
    /// SHA-256 der Kopie bei der Bereitstellung (erkennt eine veränderte oder ausgetauschte Datei)
    #[serde(default, skip_serializing_if = "String::is_empty")] pub sha256: String,
    /// Name des Programms auf der Diskette (Turbo BASIC XL startet nur `AUTORUN.BAS` selbst; leer = `AUTORUN.BAS`)
    #[serde(default, skip_serializing_if = "String::is_empty")] pub program: String,
    /// Weitere Dateien auf die Diskette: `Quelle[:NAME]` (8.3-Name, Großbuchstaben)
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub files: Vec<String>,
    /// Die Kopie wurde auf `DOS.SYS`, `DUP.SYS`, `AUTORUN.SYS` verkleinert
    #[serde(default, skip_serializing_if = "is_false")] pub reduced: bool,
}

/// Zusätzliche Datei des Projekts (Quelltext-Bibliothek, Text, Binärdaten, Grafikrohdaten …), z. B. per Drag and Drop abgelegt.
/// Der Assembler bindet Binärdaten mit `.incbin "pfad"` ein; die Kategorie bestimmt die Art-Marke im Projektbaum.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Asset {
    /// Pfad relativ zum Projekt
    pub file: String,
    /// `source`, `text`, `binary`, `graphics` oder `charset`
    #[serde(default)] pub category: String,
    #[serde(default, skip_serializing_if = "String::is_empty")] pub description: String,
}

/// Rolle eines Ordners (Anzeige im Projektbaum, Vorschläge); der Build ignoriert sie
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FolderDef {
    pub dir: String,
    #[serde(default)] pub role: String,
    /// Nur für diese Targets (Mehrsystem-Projekte); leer = für alle
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub targets: Vec<String>,
}

/// Bekannte Ordnerrollen: (Kennung, Beschriftung)
pub const ROLES: [(&str, &str); 6] = [("source", "Quelltext"), ("resources", "Ressourcen"), ("data", "Daten"), ("docs", "Doku"), ("tests", "Tests"), ("tools", "Werkzeuge")];
pub fn role_label(id: &str) -> Option<&'static str> { ROLES.iter().find(|r| r.0 == id).map(|r| r.1) }
/// Bezeichnung einer Ordnerrolle in der gewählten Sprache
pub fn role_text(id: &str) -> Option<String> {
    Some(match id {
        "source" => vc_i18n::t!("projfile-rolle-quelltext"), "resources" => vc_i18n::t!("projfile-rolle-ressourcen"), "data" => vc_i18n::t!("projfile-rolle-daten"),
        "docs" => vc_i18n::t!("projfile-rolle-doku"), "tests" => vc_i18n::t!("projfile-rolle-tests"), "tools" => vc_i18n::t!("projfile-rolle-werkzeuge"),
        _ => return None,
    })
}

/// Regel für abgelegte Dateien: passt der Dateiname auf `match` (Glob mit `*` und `?`, ohne Groß-/Kleinschreibung),
/// gelten `category` und `dir` statt des Vorschlags aus Art und `layout`
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    #[serde(rename = "match", default)] pub pattern: String,
    #[serde(default, skip_serializing_if = "String::is_empty")] pub category: String,
    #[serde(default, skip_serializing_if = "String::is_empty")] pub dir: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ProjectFile {
    #[serde(default = "one")] pub format: u32,
    #[serde(default)] pub project: Meta,
    #[serde(default)] pub targets: Vec<TargetDef>,
    #[serde(default)] pub sources: Vec<Source>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub main: Option<String>,
    /// Erste Diskette: Startdiskette für Emulator und `{disk}`
    #[serde(default, skip_serializing_if = "Option::is_none")] pub disk: Option<DiskSpec>,
    /// Weitere Disketten (gleiche Struktur). Ältere Fassungen erzeugen nur `disk` und behalten dieses Feld beim Speichern über `extra`
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub disks: Vec<DiskSpec>,
    /// Turbo BASIC XL: Diskette des Anwenders (Abschnitt `turbo`, siehe [`TurboSpec`])
    #[serde(default, skip_serializing_if = "Option::is_none")] pub turbo: Option<TurboSpec>,
    /// Beim Öffnen die zuletzt geöffneten Dateien wiederherstellen (Standard: nein)
    #[serde(default, skip_serializing_if = "is_false")] pub restore_tabs: bool,
    /// Kein Projektbild (`projektbild.png`) beim Build erzeugen und auf der Startseite anzeigen (Standard: es gibt eines)
    #[serde(default, skip_serializing_if = "is_false")] pub no_preview: bool,
    /// Abgeschaltete Editoren dieses Projekts (Kennungen aus [`EDITOREN`]); leer = alle an. Die Oberfläche blendet sie aus (Navigation, Befehle, Kacheln der Startseite, Hilfe-Verweise)
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub editors_off: Vec<String>,
    /// Weitere Dateien mit Kategorie und Beschreibung (Abschnitt `assets`)
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub assets: Vec<Asset>,
    /// Projektstruktur: Zielordner je Kategorie (`source`, `text`, `binary`, `graphics`, `charset`) für abgelegte Dateien; fehlt eine, gilt der Vorschlag der IDE
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")] pub layout: BTreeMap<String, String>,
    /// Ordner mit Rolle (Abschnitt `folders`)
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub folders: Vec<FolderDef>,
    /// Regeln nach Dateimuster, vor `layout` (Abschnitt `rules`)
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub rules: Vec<Rule>,
    /// Lizenzhinweis beim Übersetzen: gesperrte (`deny`) und erlaubte (`allow`) Lizenzen, z. B. `"licenses": {"deny": ["GPL-3.0-only"]}`
    #[serde(default, skip_serializing_if = "crate::license::Policy::is_empty")] pub licenses: crate::license::Policy,
    #[serde(flatten)] pub extra: Map<String, Value>,
}
fn one() -> u32 { 1 }

/// Editoren, die ein Projekt abschalten kann (Kennungen der Release-Auswahl, dazu `hex`). Code, Projekt, Debug, Einstellungen und Hilfe lassen sich nicht abschalten.
/// `tiles` gilt für Tile- und Map-Editor, `char` ist der Zeichensatz-Editor, `memmap` der Speicher.
pub const EDITOREN: &[&str] = &["sprite", "char", "tiles", "screen", "palette", "tracker", "disk", "hex", "memmap"];

/// Die `.vcprj` im Ordner (die erste in alphabetischer Reihenfolge)
pub fn find(root: &Path) -> Option<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(root).ok()?.flatten().map(|e| e.path()).filter(|p| p.extension().map_or(false, |e| e == "vcprj")).collect();
    v.sort(); v.into_iter().next()
}

impl ProjectFile {
    pub fn load(file: &Path) -> Result<ProjectFile, String> {
        let t = vc_core::textfile::read_source(file).map_err(|e| format!("{}: {e}", file.display()))?;
        serde_json::from_str(&t).map_err(|e| format!("{}: {e}", file.display()))
    }
    pub fn save(&self, file: &Path) -> Result<(), String> {
        let mut t = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?; t.push('\n');
        vc_core::atomar::schreiben(file, t).map_err(|e| format!("{}: {e}", file.display()))
    }
    /// Überschreibungen der globalen Einstellungen, die dieses Projekt je Target festlegt (nur Targets mit mindestens einer Angabe)
    pub fn overrides(&self) -> Vec<crate::targets::ProjectOverride> {
        self.targets.iter().filter(|t| !t.default_emulator.is_empty() || !t.start_on.is_empty()).map(|t| crate::targets::ProjectOverride {
            system: vc_target::canonical_id(if t.system.is_empty() { &t.id } else { &t.system }).to_string(), default_emulator: t.default_emulator.clone(), start_on: t.start_on.clone(),
        }).collect()
    }
    /// Schreibt Standard-Emulator und Startziel für `system` als Überschreibung ins Projekt – aber nur, wenn sie von den globalen
    /// Einstellungen abweichen (`emulator`: Kennung eines Emulators des Systems, leer = Standard; `start_on`: leer = Emulator, sonst
    /// Kennung einer Maschine). Ohne Abweichung bleibt die Projektdatei unberührt (eine vorhandene Überschreibung entfällt).
    /// Unbekannte Kennungen zählen nicht als Abweichung. Liefert, ob etwas eingetragen wurde.
    pub fn set_overrides_if_differs(&mut self, system: &str, global: &crate::settings::Settings, emulator: &str, start_on: &str) -> bool {
        let cfg = global.target(system);
        let std_id = cfg.and_then(|t| t.standard_emulator()).map(|e| e.id.as_str()).unwrap_or("");
        let default_emulator = if !emulator.is_empty() && emulator != std_id && cfg.map_or(false, |t| t.emulators.iter().any(|e| e.id == emulator)) { emulator.to_string() } else { String::new() };
        let global_start = cfg.map(|t| t.start_on.as_str()).filter(|id| global.machine(id).is_some()).unwrap_or("");
        let start = if start_on != global_start && (start_on.is_empty() || global.machine(start_on).is_some()) { if start_on.is_empty() { "@emulator".to_string() } else { start_on.to_string() } } else { String::new() };
        let mut set = false;
        for t in self.targets.iter_mut().filter(|t| vc_target::canonical_id(if t.system.is_empty() { &t.id } else { &t.system }) == vc_target::canonical_id(system)) {
            t.default_emulator = default_emulator.clone();
            t.start_on = start.clone();
            set |= !default_emulator.is_empty() || !start.is_empty();
        }
        set
    }
    /// Entfernt die Überschreibungen für `system`; liefert, ob etwas geändert wurde
    pub fn clear_override(&mut self, system: &str) -> bool {
        let mut changed = false;
        for t in self.targets.iter_mut().filter(|t| vc_target::canonical_id(if t.system.is_empty() { &t.id } else { &t.system }) == vc_target::canonical_id(system)) {
            if !t.default_emulator.is_empty() || !t.start_on.is_empty() { t.default_emulator.clear(); t.start_on.clear(); changed = true; }
        }
        changed
    }
    /// Eine Datei wurde verschoben oder umbenannt: Quellen, `main`, Diskette und `assets` nachführen
    pub fn rename_path(&mut self, old: &str, new: &str) {
        for s in &mut self.sources { for f in &mut s.files { if f == old { *f = new.to_string(); } } }
        if self.main.as_deref() == Some(old) { self.main = Some(new.to_string()); }
        for d in self.all_disks_mut() { d.pfad_aendern(old, Some(new)); }
        self.rename_asset(old, Some(new));
    }
    /// Ist der Editor in diesem Projekt an? (unbekannte Kennungen gelten als an)
    pub fn editor_an(&self, id: &str) -> bool { !self.editors_off.iter().any(|e| e == id) }
    /// Schaltet die Editoren ab, die in `aus` stehen (Rest an). Unbekannte Kennungen werden abgelehnt; die Reihenfolge ist die von [`EDITOREN`], doppelte entfallen.
    pub fn set_editors_off(&mut self, aus: &[String]) -> Result<(), String> {
        if let Some(x) = aus.iter().find(|x| !EDITOREN.contains(&x.as_str())) { return Err(vc_i18n::t!("projfile-editor-unbekannt", id = x.as_str()).to_string()) }
        self.editors_off = EDITOREN.iter().filter(|e| aus.iter().any(|x| x == *e)).map(|e| e.to_string()).collect();
        Ok(())
    }
    /// Rolle des Ordners (Pfad relativ, ohne abschließendes `/`)
    pub fn role_of(&self, dir: &str) -> Option<&str> { self.folders.iter().find(|f| f.dir == dir).map(|f| f.role.as_str()).filter(|r| !r.is_empty()) }
    /// Setzt oder entfernt (`None`) die Rolle eines Ordners; liefert, ob sich etwas geändert hat
    pub fn set_role(&mut self, dir: &str, role: Option<&str>) -> bool {
        let before = self.folders.clone();
        match role {
            Some(r) => match self.folders.iter_mut().find(|f| f.dir == dir) { Some(f) => f.role = r.to_string(), None => self.folders.push(FolderDef { dir: dir.to_string(), role: r.to_string(), targets: vec![] }) },
            None => { for f in &mut self.folders { if f.dir == dir { f.role.clear(); } } self.folders.retain(|f| f.dir != dir || !f.targets.is_empty()); }
        }
        self.folders != before
    }
    /// Beschränkt einen Ordner auf ein Target (`Some`) oder hebt die Beschränkung auf (`None`); liefert, ob sich etwas geändert hat
    pub fn set_folder_target(&mut self, dir: &str, target: Option<&str>) -> bool {
        let before = self.folders.clone();
        match target {
            Some(t) => match self.folders.iter_mut().find(|f| f.dir == dir) { Some(f) => f.targets = vec![t.to_string()], None => self.folders.push(FolderDef { dir: dir.to_string(), role: String::new(), targets: vec![t.to_string()] }) },
            None => { for f in &mut self.folders { if f.dir == dir { f.targets.clear(); } } self.folders.retain(|f| f.dir != dir || !f.role.is_empty()); }
        }
        self.folders != before
    }
    /// Targets, auf die ein Ordner beschränkt ist (leer = alle)
    pub fn targets_of(&self, dir: &str) -> &[String] { self.folders.iter().find(|f| f.dir == dir).map_or(&[], |f| f.targets.as_slice()) }
    /// Liegt `rel` in einem (oder unter einem) auf bestimmte Targets beschränkten Ordner?
    pub fn in_target_folder(&self, rel: &str) -> bool {
        self.folders.iter().any(|f| !f.targets.is_empty() && !f.dir.is_empty() && rel.starts_with(&format!("{}/", f.dir)))
    }
    /// Macht `dir` zum Zielordner der Kategorie (`layout`); liefert, ob sich etwas geändert hat
    pub fn set_layout_dir(&mut self, category: &str, dir: &str) -> bool { self.layout.insert(category.to_string(), dir.to_string()).as_deref() != Some(dir) }
    /// Eintrag der Datei in `assets`
    pub fn asset(&self, file: &str) -> Option<&Asset> { self.assets.iter().find(|a| a.file == file) }
    /// Trägt eine Datei in `assets` ein oder ersetzt den vorhandenen Eintrag
    pub fn set_asset(&mut self, a: Asset) {
        match self.assets.iter_mut().find(|x| x.file == a.file) { Some(x) => *x = a, None => self.assets.push(a) }
    }
    /// Benennt den Eintrag um (`new` = `Some`) oder entfernt ihn (`None`); liefert, ob etwas geändert wurde
    pub fn rename_asset(&mut self, old: &str, new: Option<&str>) -> bool {
        let n = self.assets.len();
        match new { Some(nw) => { for a in &mut self.assets { if a.file == old { a.file = nw.to_string(); } } }, None => self.assets.retain(|a| a.file != old) }
        self.assets.len() != n || new.map_or(false, |nw| self.assets.iter().any(|a| a.file == nw))
    }
    /// Alle Quelldateien in der Reihenfolge der Projektdatei, mit Art und Target
    pub fn source_files(&self) -> Vec<(String, String, Option<String>)> {
        self.sources.iter().flat_map(|s| s.files.iter().map(move |f| (f.clone(), s.kind.clone(), s.targets.first().cloned()))).collect()
    }
    /// Startprogramm: `main`, sonst die erste Quelldatei
    pub fn main_file(&self) -> Option<String> {
        self.main.clone().filter(|m| !m.is_empty()).or_else(|| self.source_files().into_iter().next().map(|s| s.0))
    }
    /// Ausdrücklich gewählter BASIC-Dialekt der Quellgruppe von `file`
    pub fn dialect_of(&self, file: &str) -> Option<String> {
        self.sources.iter().find(|s| s.files.iter().any(|f| f == file)).map(|s| s.dialect.clone()).filter(|d| !d.is_empty())
    }
    /// Konvertierungseinstellung der Quellgruppe von `file` (nur BASIC-Quellen)
    pub fn convert_of(&self, file: &str) -> Option<ConvertSpec> {
        self.sources.iter().find(|s| s.kind == "basic" && s.files.iter().any(|f| f == file)).and_then(|s| s.convert.clone())
    }
    /// Target-ID, mit der der Build von `file` läuft (erstes Target der Quellgruppe, sonst das erste Projekt-Target)
    pub fn target_of(&self, file: &str) -> Option<String> {
        self.source_files().into_iter().find(|s| s.0 == file).and_then(|s| s.2).or_else(|| self.targets.first().map(|t| t.id.clone()))
    }
    /// Alle Disketten in Reihenfolge: `disk`, dann `disks`
    pub fn all_disks(&self) -> impl Iterator<Item = &DiskSpec> { self.disk.iter().chain(&self.disks) }
    pub fn all_disks_mut(&mut self) -> impl Iterator<Item = &mut DiskSpec> { self.disk.iter_mut().chain(self.disks.iter_mut()) }
    /// Fehlt `disk`, rückt die erste weitere Diskette nach
    pub fn disks_nachruecken(&mut self) { if self.disk.is_none() && !self.disks.is_empty() { let mut d = self.disks.remove(0); d.drive = 0; self.disk = Some(d); } }
    /// Weitere Diskette anhängen (ohne eine vorhandene: sie wird die erste)
    pub fn disk_add(&mut self, root: &Path, spec: DiskSpec) {
        self.disks_nachruecken();
        if self.disk.is_none() { self.disk = Some(spec); } else { self.disks.push(spec); }
        self.disk_vorgaben_entzerren(root);
    }
    /// Diskette `nr` (ab 0) entfernen; nach der ersten rückt die nächste nach. `false`: es gibt sie nicht
    pub fn disk_remove(&mut self, root: &Path, nr: usize) -> bool {
        self.disks_nachruecken();
        if nr >= self.all_disks().count() { return false; }
        if nr == 0 { self.disk = None; self.disks_nachruecken(); } else { self.disks.remove(nr - 1); }
        self.disk_vorgaben_entzerren(root);
        true
    }
    /// Diskette `nr` (ab 0) zur Startdiskette machen: sie tauscht mit der ersten. Jede behält ihre Abbilddatei
    /// (eine Vorgabe wird dafür fest eingetragen). `false`: es gibt sie nicht
    pub fn disk_start(&mut self, root: &Path, nr: usize) -> bool {
        self.disks_nachruecken();
        if nr >= self.all_disks().count() { return false; }
        if nr == 0 { return true; }
        let (a, b) = (self.disk.as_mut(), self.disks.get_mut(nr - 1));
        let (Some(a), Some(b)) = (a, b) else { return false };
        let (fa, fb) = (disk_file_nr(root, a, 0), disk_file_nr(root, b, nr));
        a.file = fa; b.file = fb;
        std::mem::swap(a, b);
        std::mem::swap(&mut a.drive, &mut b.drive);   // das Laufwerk gehört zum Platz: die bisherige Startdiskette übernimmt es
        // wo die Datei der Vorgabe des neuen Platzes entspricht, braucht es keinen Eintrag
        for (i, d) in self.all_disks_mut().enumerate() { if (i == 0 || i == nr) && d.file == disk_file_nr(root, &DiskSpec { file: String::new(), ..d.clone() }, i) { d.file.clear(); } }
        true
    }
    /// Trifft die Vorgabe einer Diskette ohne eigene Ausgabedatei eine andere, bekommt sie die nächste freie Nummer fest eingetragen
    fn disk_vorgaben_entzerren(&mut self, root: &Path) {
        let mut belegt: std::collections::HashSet<String> = self.all_disks().filter(|d| !d.file.is_empty()).map(|d| pfad_schluessel(&d.file)).collect();
        for (i, d) in self.all_disks_mut().enumerate() {
            if !d.file.is_empty() { continue; }
            let mut nr = i;
            while !belegt.insert(pfad_schluessel(&disk_file_nr(root, d, nr))) { nr += 1; }
            if nr != i { d.file = disk_file_nr(root, d, nr); }
        }
    }
    /// Unbekannte oder doppelt vergebene Laufwerke der weiteren Disketten
    pub fn laufwerk_konflikte(&self, root: &Path) -> Vec<String> {
        let (mut v, mut belegt) = (vec![], std::collections::HashSet::new());
        for (i, d) in self.all_disks().enumerate().skip(1).filter(|(_, d)| d.drive != 0) {
            let f = disk_file_nr(root, d, i);
            if !LAUFWERKE.contains(&d.drive) { v.push(vc_i18n::t!("projfile-disk-laufwerk-unbekannt", f = &f, n = d.drive).to_string()); }
            else if !belegt.insert(d.drive) { v.push(vc_i18n::t!("projfile-disk-laufwerk-doppelt", f = &f, n = d.drive, d = d.drive - 7).to_string()); }
        }
        v
    }
    /// Ausgabedateien, die beim Build etwas zerstören würden: zwei Disketten mit derselben Datei (auch bei anderer Groß-/Kleinschreibung)
    /// oder eine Diskette auf einer Datei, die das Projekt als Eingabe braucht
    pub fn disk_konflikte(&self, root: &Path) -> Vec<String> {
        let mut eingaben: std::collections::HashSet<String> = self.source_files().iter().map(|s| pfad_schluessel(&s.0)).collect();
        eingaben.extend(self.all_disks().flat_map(|d| d.entries.iter().filter(|e| !e.file.is_empty()).map(|e| pfad_schluessel(&e.file))));
        if let Some(t) = self.turbo.as_ref().filter(|t| !t.disk.is_empty()) { eingaben.insert(pfad_schluessel(&t.disk)); }
        // die Turbo-Diskette entsteht neben den Disketten; die erste Diskette bleibt hier wie bisher unbeanstandet
        let turbo_aus = self.main_file().filter(|_| crate::turbo::is_turbo_project(self)).and_then(|m| Path::new(&m).file_stem().map(|s| pfad_schluessel(&format!("build/{}.atr", s.to_string_lossy()))));
        let (mut v, mut aus) = (vec![], std::collections::HashSet::new());
        for (i, d) in self.all_disks().enumerate() {
            let f = disk_file_nr(root, d, i);
            let k = pfad_schluessel(&f);
            if eingaben.contains(&k) { v.push(vc_i18n::t!("projfile-disk-datei-eingabe", f = &f).to_string()); }
            if !aus.insert(k.clone()) || (i > 0 && turbo_aus.as_ref() == Some(&k)) { v.push(vc_i18n::t!("projfile-disk-datei-doppelt", f = &f).to_string()); }
        }
        v
    }
    /// Startdiskette für den Platzhalter `{disk}`: nur bei VICE-Systemen, wenn das Startprogramm ihr erstes Programm ist.
    /// (Was F5 startet, entscheidet [`crate::launch::startdiskette`].)
    pub fn run_disk(&self, root: &Path) -> Option<PathBuf> {
        let d = self.all_disks().next()?;
        let main = self.main_file()?;
        if !matches!(self.target_of(&main)?.as_str(), "c64" | "c128" | "plus4" | "c16" | "vic20") || !matches!(d.format.as_str(), "d64" | "d71" | "d81") { return None; }
        // erster Eintrag der Diskette: aus der Liste, sonst das erste ausgewählte Programm
        let first = match d.entries.first() { Some(e) => e.source.clone(), None => self.source_files().into_iter().map(|s| s.0).find(|f| d.files.is_empty() || d.files.contains(f))? };
        if first != main { return None; }
        crate::safepath::resolve(root, &disk_file(root, d)).ok()
    }

    /// Name, unter dem das Programm der Quelle `rel` (Artefakt `artifact`, relativ zum Projekt) auf der Startdiskette liegt, samt
    /// Angabe, ob es dort eine PRG- bzw. Binärdatei ist; `None`: es steht nicht auf der Diskette
    pub fn name_auf_startdiskette(&self, rel: &str, artifact: &str) -> Option<(String, bool)> {
        let d = self.all_disks().next()?;
        let aus_datei = || { let p = Path::new(artifact); disk_name(&d.format, &p.file_stem().unwrap_or_default().to_string_lossy(), &p.extension().unwrap_or_default().to_string_lossy()) };
        if d.entries.is_empty() {
            let dabei = self.source_files().iter().any(|s| s.0 == rel) && (d.files.is_empty() || d.files.iter().any(|f| f == rel));
            return dabei.then(|| (aus_datei(), true));
        }
        let e = d.entries.iter().find(|e| e.source == rel).or_else(|| d.entries.iter().find(|e| !e.file.is_empty() && pfad_schluessel(&e.file) == pfad_schluessel(artifact)))?;
        let name = if e.name.is_empty() { aus_datei() } else { e.name.to_ascii_uppercase() };
        let ftype = if e.ftype.is_empty() { disk_default_type(e) } else { &e.ftype };
        Some((name, d.format == "atr" || ftype == "prg"))
    }

    /// Meldungen zu allen Pfaden der Projektdatei, die nicht im Projektordner bleiben (siehe [`crate::safepath`]); leer = alles in Ordnung.
    /// Betrifft Quellen, `main`, Diskette (`file`, `files`), `convert.out`, Turbo (`disk`, `files`) und `assets`.
    pub fn unsafe_paths(&self, root: &Path) -> Vec<String> {
        let mut v: Vec<String> = vec![];
        let mut chk = |p: &str| { if !p.is_empty() { if let Err(e) = crate::safepath::resolve(root, p) { if !v.contains(&e) { v.push(e); } } } };
        for (f, _, _) in self.source_files() { chk(&f); }
        for s in &self.sources { if let Some(c) = &s.convert { chk(&c.out); } }
        if let Some(m) = &self.main { chk(m); }
        for a in &self.assets { chk(&a.file); }
        for d in self.all_disks() { chk(&d.file); for f in &d.files { chk(f); } for e in &d.entries { chk(&e.source); chk(&e.file); } }
        if let Some(t) = &self.turbo { chk(&t.disk); for f in &t.files { chk(crate::turbo::spec_path(f)); } }
        v
    }

    /// Probleme der Projektdatei (fehlende Dateien, unbekannte Targets, ungültige Diskette)
    pub fn validate(&self, root: &Path) -> Vec<String> { let (mut f, w) = self.validate_getrennt(root); f.extend(w); f }
    /// Wie [`validate`](Self::validate), getrennt in (Fehler, Warnungen). Fehler machen die Projektdatei unbrauchbar (Speichern in der Oberfläche gesperrt),
    /// Warnungen sind behebbar (fehlende Dateien) und sperren nichts
    pub fn validate_getrennt(&self, root: &Path) -> (Vec<String>, Vec<String>) {
        let mut v = vec![]; let mut w = vec![];
        if self.project.name.trim().is_empty() { v.push(vc_i18n::t!("projfile-projektname-fehlt-bitte-einen-namen-eingeben").into()); }
        if self.targets.is_empty() { v.push(vc_i18n::t!("projfile-kein-target-mindestens-ein-zielsystem-eintragen").into()); }
        v.extend(self.unsafe_paths(root));
        let ids: Vec<&str> = self.targets.iter().map(|t| t.id.as_str()).collect();
        let mut seen = std::collections::HashSet::new();
        for (f, kind, _) in self.source_files() {
            if !root.join(&f).is_file() { w.push(vc_i18n::t!("projfile-f-datei-fehlt", f = &f)); }
            if !seen.insert(f.clone()) { v.push(vc_i18n::t!("projfile-f-mehrfach-als-quelle-eingetragen", f = &f)); }
            if !matches!(kind.as_str(), "asm" | "basic") { v.push(vc_i18n::t!("projfile-f-unbekannte-art-kind-asm-oder", f = &f, kind = &kind)); }
        }
        for s in &self.sources { for t in &s.targets { if !ids.contains(&t.as_str()) { v.push(vc_i18n::t!("projfile-quellgruppe-f-target-t-ist-nicht-definiert", f = format!("{:?}", s.files.first().map(String::as_str).unwrap_or("")), t = &t)); } } }
        for a in &self.assets { if !root.join(&a.file).is_file() { w.push(vc_i18n::t!("projfile-p1-datei-fehlt-abschnitt-assets", p1 = &a.file)); } }
        for (k, d) in &self.layout {
            if crate::importfiles::Category::from_id(k).is_none() { v.push(vc_i18n::t!("projfile-layout-unbekannte-kategorie-k", k = &k)); }
            if !d.is_empty() && !crate::importfiles::valid_dir(d) { v.push(vc_i18n::t!("projfile-layout-d-ist-kein-gueltiger-ordner", d = &d)); }
        }
        for f in &self.folders {
            if !crate::importfiles::valid_dir(&f.dir) || f.dir.is_empty() { v.push(vc_i18n::t!("projfile-folders-p1-ist-kein-gueltiger-ordner", p1 = &f.dir)); }
            if !f.role.is_empty() && role_label(&f.role).is_none() { v.push(vc_i18n::t!("projfile-folders-unbekannte-rolle-p1-bei-p2", p1 = &f.role, p2 = &f.dir)); }
            for t in &f.targets { if !ids.contains(&t.as_str()) && !self.targets.iter().any(|x| x.system == *t) { v.push(vc_i18n::t!("projfile-folders-target-t-bei-p2-ist", t = &t, p2 = &f.dir)); } }
        }
        for r in &self.rules {
            if r.pattern.trim().is_empty() { v.push(vc_i18n::t!("projfile-rules-muster-fehlt").into()); }
            if !r.category.is_empty() && crate::importfiles::Category::from_id(&r.category).is_none() { v.push(vc_i18n::t!("projfile-rules-unbekannte-kategorie-p1-bei-p2", p1 = &r.category, p2 = &r.pattern)); }
            if !r.dir.is_empty() && !crate::importfiles::valid_dir(&r.dir) { v.push(vc_i18n::t!("projfile-rules-p1-ist-kein-gueltiger-ordner", p1 = &r.dir, p2 = &r.pattern)); }
        }
        let srcs: Vec<String> = self.source_files().into_iter().map(|s| s.0).collect();
        if let Some(m) = &self.main { if !m.is_empty() && !srcs.contains(m) { v.push(vc_i18n::t!("projfile-main-m-ist-keine-quelldatei-des", m = &m)); } }
        let mut stems = std::collections::HashMap::new();
        for f in &srcs { if let Some(s) = Path::new(f).file_stem() { if let Some(o) = stems.insert(s.to_string_lossy().into_owned(), f.clone()) { v.push(vc_i18n::t!("projfile-o-und-f-erzeugen-dieselbe-ausgabedatei", o = &o, f = &f)); } } }
        let mehrere = self.all_disks().count() > 1;
        for (i, d) in self.all_disks().enumerate() {
            // bei mehreren Disketten nennt jede Meldung die Ausgabedatei
            let marke = if mehrere { format!("[{}] ", disk_file_nr(root, d, i)) } else { String::new() };
            let (dv, dw) = disk_probleme(d, root, &srcs);
            v.extend(dv.into_iter().map(|m| format!("{marke}{m}"))); w.extend(dw.into_iter().map(|m| format!("{marke}{m}")));
        }
        v.extend(self.disk_konflikte(root));
        v.extend(self.laufwerk_konflikte(root));
        if let Some(t) = &self.turbo { let (e, ww) = crate::turbo::spec_problems(t, root); v.extend(e); w.extend(ww); }
        (v, w)
    }
}

/// Prüfung einer Diskette: (Fehler, Warnungen)
fn disk_probleme(d: &DiskSpec, root: &Path, srcs: &[String]) -> (Vec<String>, Vec<String>) {
    let (mut v, mut w): (Vec<String>, Vec<String>) = (vec![], vec![]);
    if !matches!(d.format.as_str(), "d64" | "d71" | "d81" | "atr") { v.push(vc_i18n::t!("projfile-disk-unbekanntes-format-p1-d64-d71", p1 = &d.format).into()); }
    if d.entries.is_empty() { for f in &d.files { if !srcs.contains(f) { v.push(vc_i18n::t!("projfile-disk-f-ist-keine-quelldatei-des", f = &f).into()); } } }
    let mut namen = std::collections::HashSet::new();
    for e in &d.entries {
        if e.source.is_empty() == e.file.is_empty() { v.push(vc_i18n::t!("projfile-disk-eintrag-unklar").to_string()); continue; }
        let quelle = if e.source.is_empty() { &e.file } else { &e.source };
        if !e.source.is_empty() && !srcs.contains(&e.source) { v.push(vc_i18n::t!("projfile-disk-f-ist-keine-quelldatei-des", f = &e.source).into()); }
        if !e.file.is_empty() && !root.join(&e.file).is_file() { w.push(vc_i18n::t!("projfile-disk-datei-fehlt", f = &e.file).to_string()); }
        if !matches!(e.ftype.as_str(), "" | "prg" | "seq" | "usr") { v.push(vc_i18n::t!("projfile-disk-typ", f = quelle, t = &e.ftype).to_string()); }
        if !e.name.is_empty() && !disk_name_ok(&d.format, &e.name) { v.push(vc_i18n::t!("projfile-disk-name-ungueltig", f = quelle, n = &e.name).to_string()); }
        if !e.address.is_empty() && !(e.source.is_empty() && vc_media::diskdaten::ist_editordatei(&e.file)) { v.push(vc_i18n::t!("projfile-disk-keine-editordatei", f = quelle).to_string()); }
        else if !e.address.is_empty() && disk_adresse(&e.address).is_none() { v.push(vc_i18n::t!("projfile-disk-adresse", f = quelle, a = &e.address).to_string()); }
        let geos = disk_geos(root, &d.format, e).map(|g| g.0);
        let n = match geos { Some(g) => if e.name.is_empty() { g } else { e.name.clone() }, None => if e.name.is_empty() { eintrag_name(&d.format, e, quelle, if e.source.is_empty() { None } else { Some("xex") }) } else { e.name.to_ascii_uppercase() } };
        if !namen.insert(n.clone()) { w.push(vc_i18n::t!("projfile-disk-name-doppelt", n = &n).to_string()); }
    }
    (v, w)
}

/// Ausgabedatei der ersten Diskette relativ zum Projekt (Standard: `build/<Ordnername>.<format>`)
pub fn disk_file(root: &Path, spec: &DiskSpec) -> String { disk_file_nr(root, spec, 0) }

/// Ausgabedatei der Diskette `nr` (ab 0); Vorgabe der weiteren: `build/<Ordnername>-2.<format>`, `-3` …
pub fn disk_file_nr(root: &Path, spec: &DiskSpec, nr: usize) -> String {
    if !spec.file.is_empty() { return spec.file.clone(); }
    let dir = root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "disk".into());
    if nr == 0 { format!("build/{dir}.{}", spec.format) } else { format!("build/{dir}-{}.{}", nr + 1, spec.format) }
}

/// Vergleichsform eines Projektpfads: Trenner vereinheitlicht, `.` entfernt, ohne Groß-/Kleinschreibung (macOS, Windows)
fn pfad_schluessel(p: &str) -> String { vc_core::projname::nfc(&p.split(['/', '\\']).filter(|c| !c.is_empty() && *c != ".").collect::<Vec<_>>().join("/")).to_lowercase() }

/// Stand einer Diskette für die Anzeige
#[derive(Debug, Default)]
pub struct DiskStand {
    /// Nutzbare Blöcke (Commodore) bzw. Sektoren (Atari) eines leeren Abbilds dieses Formats
    pub total: usize,
    /// Belegt im vorhandenen Abbild (letzter Build)
    pub used: Option<usize>,
    /// Was dem nächsten Build dieser Diskette im Weg steht
    pub problem: Option<String>,
}

/// Leeres Abbild eines Formats: (freie Blöcke, Nutzbytes je Block)
fn disk_leer(format: &str) -> Option<(usize, usize)> {
    Some(match format {
        "d64" => (vc_disk::D64::blank("X", "VC").ok()?.free_blocks(), 254),
        "d71" => (vc_disk::Disk::blank(vc_disk::Kind::D71, "X", "VC").ok()?.free_blocks(), 254),
        "d81" => (vc_disk::Disk::blank(vc_disk::Kind::D81, "X", "VC").ok()?.free_blocks(), 254),
        "atr" => { let a = vc_disk::Atr::new_dos2(); (a.free_sectors(), 125) }
        _ => return None,
    })
}

/// Programme der Quellen aus dem letzten Build, soweit unter `build/` vorhanden: (Quelldatei, Artefakt)
pub fn gebaute_programme(root: &Path, pf: &ProjectFile) -> Vec<(String, String)> {
    pf.source_files().into_iter().filter_map(|(f, _, _)| {
        let quelle = match pf.convert_of(&f) { Some(c) if !c.out.is_empty() => c.out, Some(_) => format!("{}_asm", Path::new(&f).file_stem()?.to_string_lossy()), None => f.clone() };
        let stem = Path::new(&quelle).file_stem()?.to_string_lossy().into_owned();
        ["prg", "xex", "bas", "bin", "crt", "car", "rom", "nes", "a26"].iter().map(|e| format!("build/{stem}.{e}"))
            .filter_map(|a| std::fs::metadata(root.join(&a)).ok().filter(|m| m.is_file()).and_then(|m| m.modified().ok()).map(|t| (t, a)))
            .max().map(|(_, a)| (f, a))
    }).collect()
}

/// Blöcke bzw. Sektoren, die eine Datei dieser Länge auf der Diskette belegt
pub fn disk_blocks(root: &Path, format: &str, rel: &str) -> Option<usize> {
    let (_, nutz) = disk_leer(format)?;
    let len = std::fs::metadata(crate::safepath::resolve(root, rel).ok()?).ok().filter(|m| m.is_file())?.len() as usize;
    Some(len.div_ceil(nutz).max(1))
}

/// Wie [`disk_blocks`], für einen Eintrag: Editor-Daten mit Ladeadresse zählen so, wie sie erzeugt werden
pub fn disk_blocks_eintrag(root: &Path, data: &Path, format: &str, e: &DiskEntry, pfad: &str) -> Option<usize> {
    if let Some((_, bloecke)) = disk_geos(root, format, e) { return Some(bloecke); }
    if e.address.is_empty() { return disk_blocks(root, format, pfad); }
    let (_, nutz) = disk_leer(format)?;
    let len = editordaten(root, data, format, pfad, &e.part, &e.address).ok()?.len();
    Some(len.div_ceil(nutz).max(1))
}

/// Binärdatei aus einer Editor-Datei des Projekts
fn editordaten(root: &Path, data: &Path, format: &str, pfad: &str, teil: &str, adresse: &str) -> Result<Vec<u8>, String> {
    crate::safepath::resolve(root, pfad)?;
    let a = disk_adresse(adresse).ok_or_else(|| vc_i18n::t!("projfile-disk-adresse", f = pfad, a = adresse).to_string())?;
    vc_media::diskdaten::laden(root, data, pfad)?.datei(teil, a, format == "atr").map_err(|e| format!("{pfad}: {e}"))
}

/// Stand der Diskette `nr`; `artifacts` aus [`gebaute_programme`]. Schreibt nichts
pub fn disk_stand(root: &Path, data: &Path, pf: &ProjectFile, nr: usize, artifacts: &[(String, String)]) -> DiskStand {
    let Some(spec) = pf.all_disks().nth(nr) else { return DiskStand::default() };
    let total = disk_leer(&spec.format).map_or(0, |l| l.0);
    let out = disk_file_nr(root, spec, nr);
    let used = crate::safepath::resolve(root, &out).ok().and_then(|p| std::fs::read(p).ok())
        .and_then(|b| vc_disk::AnyDisk::from_file_bytes(&out, &b).ok()).map(|d| total.saturating_sub(d.free_blocks()));
    let mut st = DiskStand { total, used, problem: None };
    if let Some(m) = pf.disk_konflikte(root).into_iter().find(|m| m.contains(&out)) { st.problem = Some(m); return st; }
    if let Some(e) = spec.entries.iter().find(|e| !e.file.is_empty() && !root.join(&e.file).is_file()) { st.problem = Some(vc_i18n::t!("projfile-disk-datei-fehlt", f = &e.file).to_string()); return st; }
    // vor dem ersten Build fehlen Programme: das ist kein Fehler
    let pfade: Option<Vec<&str>> = if spec.entries.is_empty() {
        pf.source_files().iter().filter(|s| spec.files.is_empty() || spec.files.contains(&s.0)).map(|s| artifacts.iter().find(|a| a.0 == s.0).map(|a| a.1.as_str())).collect()
    } else {
        spec.entries.iter().map(|e| if e.source.is_empty() { Some(e.file.as_str()) } else { artifacts.iter().find(|a| a.0 == e.source).map(|a| a.1.as_str()) }).collect()
    };
    let Some(pfade) = pfade.filter(|p| !p.is_empty()) else { return st };
    let need: usize = pfade.iter().enumerate().filter_map(|(i, p)| match spec.entries.get(i) { Some(e) => disk_blocks_eintrag(root, data, &spec.format, e, p), None => disk_blocks(root, &spec.format, p) }).sum();
    if total > 0 && need > total { st.problem = Some(vc_i18n::t!("projfile-disk-voll", need = need, total = total).to_string()); return st; }
    st.problem = packe_disk(root, data, pf, spec, &out, artifacts).err();
    st
}

/// Dateiname eines Programms auf der Diskette
fn disk_name(format: &str, stem: &str, ext: &str) -> String {
    if format == "atr" {
        let b: String = stem.to_ascii_uppercase().chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).take(8).collect();
        let b = if b.chars().next().map_or(true, |c| !c.is_ascii_alphabetic()) { vc_i18n::t!("projfile-p-b", b = &b).chars().take(8).collect() } else { b };
        let ext: String = ext.to_ascii_uppercase().chars().filter(|c| c.is_ascii_alphanumeric()).take(3).collect();
        if ext.is_empty() { b } else { format!("{b}.{ext}") }
    } else { stem.to_ascii_uppercase().chars().take(16).collect() }
}

/// Eine Datei, die auf die Diskette kommt
struct Auflage { pfad: String, name: String, typ: vc_disk::FileType, /** Editor-Daten: (Teil, Ladeadresse) */ daten: Option<(String, String)>, /** GEOS-Datei im CVT-Format */ geos: bool, /** eigener Name aus der Liste, wie geschrieben */ eigen: Option<String> }

/// Was in welcher Reihenfolge auf die Diskette kommt: die Diskettenliste, sonst die (ausgewählten) Programme aus dem Build
fn auflagen(root: &Path, spec: &DiskSpec, artifacts: &[(String, String)]) -> Result<Vec<Auflage>, String> {
    let auf = |pfad: &str, name: &str, typ: &str| {
        let p = Path::new(pfad);
        let n = if name.is_empty() { disk_name(&spec.format, &p.file_stem().unwrap_or_default().to_string_lossy(), &p.extension().unwrap_or_default().to_string_lossy()) } else { name.to_ascii_uppercase() };
        Auflage { pfad: pfad.to_string(), name: n, typ: match typ { "seq" => vc_disk::FileType::Seq, "usr" => vc_disk::FileType::Usr, _ => vc_disk::FileType::Prg }, daten: None, geos: false, eigen: (!name.is_empty()).then(|| name.to_string()) }
    };
    if spec.entries.is_empty() { return Ok(artifacts.iter().filter(|(f, _)| spec.files.is_empty() || spec.files.contains(f)).map(|(_, a)| auf(a, "", "prg")).collect()) }
    let mut v: Vec<Auflage> = vec![];
    for e in &spec.entries {
        let pfad = if e.source.is_empty() { &e.file } else { &artifacts.iter().find(|(f, _)| *f == e.source).ok_or_else(|| vc_i18n::t!("projfile-disk-kein-programm", f = &e.source).to_string())?.1 };
        let mut a = auf(pfad, &e.name, if e.ftype.is_empty() { disk_default_type(e) } else { &e.ftype });
        if !e.address.is_empty() {
            if e.name.is_empty() { a.name = eintrag_name(&spec.format, e, pfad, None); }
            a.daten = Some((e.part.clone(), e.address.clone()));
        }
        if let Some((name, _)) = disk_geos(root, &spec.format, e) {
            a.geos = true;
            a.name = if e.name.is_empty() { name } else { e.name.clone() };   // GEOS-Namen sind gemischt geschrieben
        }
        if !e.name.is_empty() && !disk_name_ok(&spec.format, &e.name) { return Err(vc_i18n::t!("projfile-disk-name-ungueltig", f = pfad, n = &e.name).to_string()) }
        if v.iter().any(|x| x.name == a.name) { return Err(vc_i18n::t!("projfile-disk-name-doppelt", n = &a.name).to_string()) }
        v.push(a);
    }
    Ok(v)
}

/// Fertiges, noch nicht geschriebenes Abbild
struct Abbild { datei: String, ziel: PathBuf, bytes: Vec<u8>, programme: Vec<String> }

/// Schreibt alle Disketten des Projekts. `artifacts`: (Quelldatei, Artefakt relativ zum Projekt). Erst werden alle Abbilder im Speicher
/// erzeugt: bei doppelter Ausgabedatei, fehlender Datei oder vollem Abbild bleibt jedes vorhandene Abbild unangetastet.
pub fn make_disks(root: &Path, data: &Path, pf: &ProjectFile, artifacts: &[(String, String)]) -> Result<Vec<Value>, String> {
    make_disks_auswahl(root, data, pf, &(0..pf.all_disks().count()).collect::<Vec<_>>(), artifacts)
}

/// Wie [`make_disks`], aber nur die Disketten mit den Nummern `nummern` (0 = erste)
fn make_disks_auswahl(root: &Path, data: &Path, pf: &ProjectFile, nummern: &[usize], artifacts: &[(String, String)]) -> Result<Vec<Value>, String> {
    if let Some(m) = pf.disk_konflikte(root).into_iter().next() { return Err(m); }
    let mehrere = pf.all_disks().count() > 1;
    let mut fertig = vec![];
    for (i, spec) in pf.all_disks().enumerate().filter(|(i, _)| nummern.contains(i)) {
        let out = disk_file_nr(root, spec, i);
        fertig.push(packe_disk(root, data, pf, spec, &out, artifacts).map_err(|e| if mehrere { format!("[{out}] {e}") } else { e })?);
    }
    fertig.into_iter().map(schreibe_abbild).collect()
}

fn schreibe_abbild(a: Abbild) -> Result<Value, String> {
    if let Some(p) = a.ziel.parent() { std::fs::create_dir_all(p).map_err(|e| e.to_string())?; }
    vc_core::atomar::schreiben(&a.ziel, &a.bytes).map_err(|e| vc_i18n::t!("projfile-out-rel-e", out_rel = &a.datei, e = &e))?;
    Ok(json!({ "file": a.datei, "size": a.bytes.len(), "programs": a.programme }))
}

/// Eine einzelne Diskette `spec` erzeugen und schreiben (Ausgabedatei wie bei der ersten Diskette)
pub fn make_disk(root: &Path, data: &Path, pf: &ProjectFile, spec: &DiskSpec, artifacts: &[(String, String)]) -> Result<Value, String> {
    schreibe_abbild(packe_disk(root, data, pf, spec, &disk_file(root, spec), artifacts)?)
}

/// Packt die Programme aus dem Build (und die Projektdateien der Diskettenliste, Byte für Byte) auf einen Datenträger
fn packe_disk(root: &Path, data: &Path, pf: &ProjectFile, spec: &DiskSpec, out_rel: &str, artifacts: &[(String, String)]) -> Result<Abbild, String> {
    let liste = auflagen(root, spec, artifacts)?;
    if liste.is_empty() { return Err(vc_i18n::t!("projfile-diskette-keine-programme-ausgewaehlt").into()); }
    let mut inhalt = vec![];
    for a in &liste {
        inhalt.push(match &a.daten {
            Some((teil, adresse)) => editordaten(root, data, &spec.format, &a.pfad, teil, adresse)?,
            None => std::fs::read(crate::safepath::resolve(root, &a.pfad)?).map_err(|e| vc_i18n::t!("projfile-art-e", art = &a.pfad, e = &e))?,
        });
    }
    let out = crate::safepath::resolve(root, out_rel)?;
    let title = if spec.name.is_empty() { vc_core::projname::ascii(&pf.project.name).to_ascii_uppercase().chars().filter(|c| c.is_ascii_alphanumeric() || *c == ' ').take(16).collect::<String>() } else { spec.name.clone() };
    let title = if title.is_empty() { "VINTAGECODER".to_string() } else { title };
    let paare = liste.iter().zip(&inhalt);
    let bytes = match spec.format.as_str() {
        "atr" => { let mut d = vc_disk::Atr::new_dos2(); for (a, b) in paare { d.dos2_add(&a.name, b)?; } d.to_bytes() }
        "d64" => { let mut d = vc_disk::D64::blank(&title, "VC")?; for (a, b) in paare { if a.geos { d.add_geos(b, a.eigen.as_deref())?; } else { d.add_typed(&a.name, b, a.typ)?; } } d.to_bytes() }
        "d71" | "d81" => { let mut d = vc_disk::Disk::blank(if spec.format == "d71" { vc_disk::Kind::D71 } else { vc_disk::Kind::D81 }, &title, "VC")?; for (a, b) in paare { if a.geos { d.add_geos(b, a.eigen.as_deref())?; } else { d.add_typed(&a.name, b, a.typ)?; } } d.to_bytes() }
        f => return Err(vc_i18n::t!("projfile-diskettenformat-f-unbekannt-d64-d71-d81", f = &f)),
    };
    Ok(Abbild { datei: out_rel.to_string(), ziel: out, bytes, programme: liste.into_iter().map(|a| a.name).collect() })
}

/// Baut alle Quellen des Projekts (ein fehlerhaftes Programm hält die übrigen nicht auf) und danach die Diskette.
/// Ergebnis: `ok`, `results` (je Quelle das Ergebnis von [`build`] samt `file`/`target`), `main`, `main_artifact`, `main_target`, `disk` (erste Diskette), `disks` (weitere, nur wenn es sie gibt).
/// `only`: nur den Build dieser Quelle ausführen (zum Starten des Hauptprogramms).
pub fn build_project(c: &Ctx, pf: &ProjectFile, only: Option<&str>) -> Value {
    let nur: Option<Vec<String>> = only.map(|o| vec![o.to_string()]);
    let disketten: Vec<usize> = if only.is_none() { (0..pf.all_disks().count()).collect() } else { vec![] };
    bauen(c, pf, nur.as_deref(), &disketten)
}

/// Baut die Quellen `nur` (`None`: alle) und schreibt danach die Disketten mit den Nummern `disketten`
fn bauen(c: &Ctx, pf: &ProjectFile, nur: Option<&[String]>, disketten: &[usize]) -> Value {
    let bad = pf.unsafe_paths(c.root);
    if !bad.is_empty() { let ds: Vec<Value> = bad.iter().map(|m| json!({ "file": "", "line": 0, "severity": "error", "code": "PATH", "message": m })).collect(); return json!({ "ok": false, "results": [{ "ok": false, "file": "", "diagnostics": ds }], "main": pf.main_file() }); }
    let mut results = vec![]; let mut arts: Vec<(String, String)> = vec![]; let mut all_ok = true;
    for (f, _kind, _) in pf.source_files() {
        if nur.is_some_and(|n| !n.contains(&f)) { continue; }
        let tgt = pf.target_of(&f);
        let built = if let Some(cv) = pf.convert_of(&f) {
            // BASIC → Assembler → Programm: erst konvertieren, dann der Build des Ergebnisses
            let mut req = crate::b2a::Req::new(f.clone());
            req.out = cv.out.clone(); req.register = false;
            req.target = if cv.target.is_empty() { tgt.clone().unwrap_or_else(|| vc_target::default_target_or_c64(Some(c.data))) } else { cv.target.clone() };
            req.int_div = cv.int_div; req.force_float = cv.float; req.track_line = cv.track_line; req.no_rem = cv.no_rem; req.inline = cv.inline; req.embed = cv.embed; req.turbo = cv.turbo || f.to_ascii_lowercase().ends_with(".tur");
            match crate::b2a::convert_file(c.root, c.data, &req) {
                Ok(rep) => crate::build::build_with(c, &rep.out, tgt.as_deref(), None).map(|mut v| {
                    v["file"] = json!(f); v["converted"] = json!(rep.out);
                    if let Some(w) = v["diagnostics"].as_array_mut() { for d in &rep.warnings { w.push(json!({ "file": f, "line": d.line, "severity": "warning", "code": d.code, "message": d.message })); } }
                    v
                }),
                Err(ds) => Ok(json!({ "ok": false, "file": f, "target": tgt, "diagnostics": ds.iter().map(|d| json!({ "file": d.file, "line": d.line, "severity": if d.is_error() { "error" } else { "warning" }, "code": d.code, "message": d.message })).collect::<Vec<_>>() })),
            }
        } else { crate::build::build_with(c, &f, tgt.as_deref(), pf.dialect_of(&f).as_deref()) };
        let r = match built {
            Ok(v) => v,
            Err(e) => json!({ "ok": false, "file": f, "target": tgt, "diagnostics": [{ "file": f, "line": 0, "severity": "error", "code": "BUILD", "message": e }] }),
        };
        if r["ok"] == true { if let Some(a) = r["artifact"].as_str() { arts.push((f.clone(), a.to_string())); } } else { all_ok = false; }
        results.push(r);
    }
    if nur.is_some() && results.is_empty() { all_ok = false; }
    let main = pf.main_file();
    let main_art = main.as_ref().and_then(|m| arts.iter().find(|(f, _)| f == m).map(|(_, a)| a.clone()));
    let mut out = json!({ "ok": all_ok, "results": results, "main": main, "main_artifact": main_art, "main_target": main.as_ref().and_then(|m| pf.target_of(m)) });
    if !disketten.is_empty() && all_ok {
        match make_disks_auswahl(c.root, c.data, pf, disketten, &arts) {
            // `disk` ist immer die erste Diskette des Projekts
            Ok(mut v) => { if disketten.contains(&0) && !v.is_empty() { out["disk"] = v.remove(0); } if !v.is_empty() { out["disks"] = json!(v); } }
            Err(e) => { out["ok"] = json!(false); out["disk_error"] = json!(e); }
        }
    }
    // Turbo BASIC XL: Diskette des Anwenders + übersetztes Hauptprogramm als AUTORUN.BAS → build/<name>.atr (auch beim Build nur des Hauptprogramms, das der Start braucht)
    if all_ok && crate::turbo::is_turbo_project(pf) {
        if let (Some(m), Some(a)) = (&main, &main_art) {
            match crate::turbo::make_turbo_disk(c.root, pf, m, a) {
                Ok(b) => { let mut j = b.to_json(); j["line"] = json!(b.line()); out["turbo"] = j; }
                Err(crate::turbo::TurboErr::Missing(msg)) => out["turbo_missing"] = json!(msg),
                Err(crate::turbo::TurboErr::Fail(msg)) => { out["ok"] = json!(false); out["turbo_error"] = json!(msg); }
            }
        }
    }
    out
}

/// Build aus der Oberfläche: das Programm `rel` wie bisher; hat das Projekt eine Diskette (`disk`, `disks`), wird wie bei `vcc build` das ganze
/// Projekt per Build erzeugt und die Diskette geschrieben. Ergebnis = Build-Ergebnis von `rel` plus `disk`/`disks` (Datei, Größe, Programme) oder `disk_error` / `disk_skipped`
pub fn build_gui(c: &Ctx, pf: Option<&ProjectFile>, rel: &str) -> Result<Value, String> {
    // Ohne Diskette: Build des Programms mit dem Ziel und Dialekt seiner Quellgruppe (wie `vcc build`), nicht stillschweigend für den C64
    let Some(pf) = pf.filter(|p| p.all_disks().next().is_some()) else {
        return match pf.filter(|p| p.source_files().iter().any(|s| s.0 == rel)) {
            Some(pf) => { let all = build_project(c, pf, Some(rel)); match all["results"].as_array().and_then(|a| a.first()) { Some(x) => Ok(x.clone()), None => crate::build::build(c, rel, None) } }
            None => crate::build::build(c, rel, None),
        };
    };
    let all = build_project(c, pf, None);
    let mut v = match all["results"].as_array().and_then(|a| a.iter().find(|x| x["file"] == rel)) { Some(x) => x.clone(), None => crate::build::build(c, rel, None)? };
    if let Some(d) = all.get("disk") { v["disk"] = d.clone(); }
    if let Some(d) = all.get("disks") { v["disks"] = d.clone(); }
    if let Some(e) = all.get("disk_error") { v["disk_error"] = e.clone(); }
    else if all["disk"].is_null() { v["disk_skipped"] = json!(vc_i18n::t!("projfile-diskette-nicht-erstellt-nicht-alle-programme")); }
    Ok(v)
}

/// „Build der aktiven Datei“: nur das Programm `rel`; steht es auf Disketten, auch deren übrige Programme, und genau diese Disketten werden neu
/// geschrieben. `start`: danach wird gestartet, dann auch die Disketten, die dabei eingelegt werden.
pub fn build_einzeln(c: &Ctx, pf: Option<&ProjectFile>, rel: &str, start: bool) -> Result<Value, String> {
    let Some(pf) = pf.filter(|p| p.source_files().iter().any(|s| s.0 == rel)) else { return crate::build::build(c, rel, None) };
    let (disketten, programme) = einzelauswahl(pf, rel, start);
    let all = bauen(c, pf, Some(&programme), &disketten);
    let mut v = match all["results"].as_array().and_then(|a| a.iter().find(|x| x["file"] == rel)) { Some(x) => x.clone(), None => crate::build::build(c, rel, None)? };
    for k in ["disk", "disks", "disk_error"] { if let Some(d) = all.get(k) { v[k] = d.clone(); } }
    if !disketten.is_empty() && all.get("disk_error").is_none() && all.get("disk").is_none() && all.get("disks").is_none() {
        v["disk_skipped"] = json!(vc_i18n::t!("projfile-diskette-nicht-erstellt-nicht-alle-programme"));
    }
    Ok(v)
}

/// Disketten (Nummern) und Programme, die der Einzel-Build von `rel` braucht
fn einzelauswahl(pf: &ProjectFile, rel: &str, start: bool) -> (Vec<usize>, Vec<String>) {
    let alle: Vec<String> = pf.source_files().into_iter().map(|s| s.0).collect();
    let stamm = |p: &str| Path::new(p).file_stem().map(|s| pfad_schluessel(&s.to_string_lossy()));
    let gebaut = |p: &str| pfad_schluessel(p).starts_with("build/");
    let ohne_liste = |d: &DiskSpec| d.entries.is_empty() && d.files.is_empty();
    let enthaelt = |d: &DiskSpec| ohne_liste(d) || d.verweist_auf(rel) || d.entries.iter().any(|e| gebaut(&e.file) && stamm(&e.file) == stamm(rel));
    let beim_start = start && pf.all_disks().any(|d| d.drive != 0);
    let disketten: Vec<(usize, &DiskSpec)> = pf.all_disks().enumerate().filter(|(i, d)| enthaelt(d) || (beim_start && (*i == 0 || d.drive != 0))).collect();
    // Eine Liste mit fertigen Dateien aus `build/` kann jedes Programm meinen: dann der Build aller
    let jedes = disketten.iter().any(|(_, d)| ohne_liste(d) || d.entries.iter().any(|e| gebaut(&e.file)));
    let programme = alle.into_iter().filter(|f| jedes || f == rel || disketten.iter().any(|(_, d)| d.files.contains(f) || d.entries.iter().any(|e| &e.source == f))).collect();
    (disketten.into_iter().map(|(i, _)| i).collect(), programme)
}

/// Einstellung `key` (Text) des Projekt-Targets `tid` (nach `id` oder `system`) aus der `.vcprj` im Ordner `root`, z. B. `memory` beim VC-20
pub fn target_setting(root: &Path, tid: &str, key: &str) -> Option<String> {
    let file = std::fs::read_dir(root).ok()?.flatten().map(|e| e.path()).find(|p| p.extension().map_or(false, |e| e == "vcprj"))?;
    let v: Value = serde_json::from_str(&vc_core::textfile::read_source(file).ok()?).ok()?;
    vc_target::project_target(&v, tid).and_then(|t| t[key].as_str().map(String::from))
}

/// Einstellungen des Abschnitts `basic` der Projektdatei (natives BASIC): Nummerierung, Build-Option „kompakt“, Syntaxprüfung.
/// ```json
/// "basic": { "start": 100, "step": 10, "compact": true, "stripRem": true, "check": false, "disabled": ["B152"] }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct BasicSettings {
    pub numbering: vc_basic::numbering::Numbering,
    /// Build-Option „kompakt“ (Leerzeichen innerhalb der Anweisungen entfernen; nur Commodore)
    pub compact: bool,
    /// Build-Option „REM weglassen“ (Standard aus)
    pub strip_rem: bool,
    /// Syntaxprüfung ganz auslassen (`"check": false`)
    pub check_off: bool,
    /// abgeschaltete Prüfcodes (Warnungen und Hinweise)
    pub disabled: Vec<String>,
}
impl Default for BasicSettings { fn default() -> Self { BasicSettings { numbering: Default::default(), compact: false, strip_rem: false, check_off: false, disabled: vec![] } } }
impl BasicSettings {
    /// Aus dem Objekt `basic` (fehlende oder unlesbare Werte bleiben beim Standard)
    pub fn from_json(v: &Value) -> BasicSettings {
        BasicSettings {
            numbering: vc_basic::numbering::Numbering::from_json(v),
            compact: v["compact"].as_bool().unwrap_or(false),
            strip_rem: v["stripRem"].as_bool().unwrap_or(false),
            check_off: v["check"].as_bool() == Some(false),
            disabled: v["disabled"].as_array().map(|a| a.iter().filter_map(|c| c.as_str()).map(|c| c.trim().to_ascii_uppercase()).filter(|c| !c.is_empty()).collect()).unwrap_or_default(),
        }
    }
    /// Für das Objekt `basic`; nur abweichende Werte (Standard: leeres Objekt)
    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        let d = vc_basic::numbering::Numbering::default();
        if self.numbering.start != d.start { m.insert("start".into(), json!(self.numbering.start)); }
        if self.numbering.step != d.step { m.insert("step".into(), json!(self.numbering.step)); }
        if self.compact { m.insert("compact".into(), json!(true)); }
        if self.strip_rem { m.insert("stripRem".into(), json!(true)); }
        if self.check_off { m.insert("check".into(), json!(false)); }
        if !self.disabled.is_empty() { m.insert("disabled".into(), json!(self.disabled)); }
        Value::Object(m)
    }
    pub fn check_options(&self) -> vc_basic::check::CheckOptions { vc_basic::check::CheckOptions { disabled: self.disabled.clone(), off: self.check_off } }
}

/// Die BASIC-Einstellungen des Projekts im Ordner `root` (ohne Projektdatei: Standard)
pub fn basic_settings(root: &Path) -> BasicSettings {
    let Some(file) = find(root) else { return BasicSettings::default() };
    let Some(v) = vc_core::textfile::read_source(file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { return BasicSettings::default() };
    BasicSettings::from_json(&v["basic"])
}

#[cfg(test)]
mod override_tests {
    use super::*;

    #[test]
    fn ueberschreibungen_gehen_ohne_formatwechsel_hin_und_zurueck() {
        let alt = r#"{ "format": 1, "project": {"name": "x"}, "targets": [{"id": "c64", "system": "c64", "emulator": "vice"}] }"#;
        let pf: ProjectFile = serde_json::from_str(alt).unwrap();
        assert!(pf.overrides().is_empty());
        let mut pf = pf;
        assert_eq!(pf.format, 1);
        pf.targets[0].default_emulator = "c64-x64sc".into();
        pf.targets[0].start_on = "m1".into();
        assert_eq!(pf.overrides(), vec![crate::targets::ProjectOverride { system: "c64".into(), default_emulator: "c64-x64sc".into(), start_on: "m1".into() }]);
        let t = serde_json::to_string(&pf).unwrap();
        assert!(t.contains("\"default_emulator\":\"c64-x64sc\"") && t.contains("\"start_on\":\"m1\"") && t.contains("\"format\":1"));
        assert_eq!(serde_json::from_str::<ProjectFile>(&t).unwrap(), pf);
        assert!(pf.clear_override("c64"));
        assert!(!pf.clear_override("c64"));
        let t = serde_json::to_string(&pf).unwrap();
        assert!(!t.contains("default_emulator") && !t.contains("start_on"));
    }
}

#[cfg(test)]
mod wizard_override_tests {
    use super::*;
    use crate::settings::Settings;

    fn global() -> Settings {
        let mut s = Settings::default();
        s.add_target("atari8");
        s.target_mut("atari8").unwrap().add_emulator("atari800");
        s.add_machine("atari8", "ultimate64");
        s
    }
    fn project() -> ProjectFile {
        serde_json::from_str(r#"{ "format": 1, "project": {"name": "x"}, "targets": [{"id": "atari8", "system": "atari8"}, {"id": "c64", "system": "c64"}] }"#).unwrap()
    }

    #[test]
    fn ohne_abweichung_wird_nichts_geschrieben() {
        let (g, mut pf) = (global(), project());
        let std_id = g.target("atari8").unwrap().standard_emulator().unwrap().id.clone();
        assert!(!pf.set_overrides_if_differs("atari8", &g, &std_id, ""));
        assert!(!pf.set_overrides_if_differs("atari8", &g, "", ""));
        let t = serde_json::to_string(&pf).unwrap();
        assert!(!t.contains("default_emulator") && !t.contains("start_on"), "{t}");
    }

    #[test]
    fn abweichender_emulator_und_startziel() {
        let (g, mut pf) = (global(), project());
        let other = g.target("atari8").unwrap().emulators.iter().find(|e| !e.standard).unwrap().id.clone();
        assert!(pf.set_overrides_if_differs("atari8", &g, &other, "m1"));
        assert_eq!(pf.targets[0].default_emulator, other);
        assert_eq!(pf.targets[0].start_on, "m1");
        assert!(pf.targets[1].default_emulator.is_empty() && pf.targets[1].start_on.is_empty());   // anderes System unberührt
        // Hin und zurück über die Datei
        let back: ProjectFile = serde_json::from_str(&serde_json::to_string_pretty(&pf).unwrap()).unwrap();
        assert_eq!(back.overrides(), vec![crate::targets::ProjectOverride { system: "atari8".into(), default_emulator: other, start_on: "m1".into() }]);
    }

    #[test]
    fn global_maschine_projekt_emulator_und_unbekannte_kennungen() {
        let mut g = global();
        g.target_mut("atari8").unwrap().start_on = "m1".into();
        let mut pf = project();
        // Global startet auf der Maschine, das Projekt will den Emulator: ausdrücklich eintragen
        assert!(pf.set_overrides_if_differs("atari8", &g, "", ""));
        assert_eq!(pf.targets[0].start_on, "@emulator");
        // gleiche Wahl wie global: kein Eintrag
        assert!(!pf.set_overrides_if_differs("atari8", &g, "", "m1"));
        assert!(pf.targets[0].start_on.is_empty());
        // unbekannte Kennungen zählen nicht
        assert!(!pf.set_overrides_if_differs("atari8", &g, "gibt-es-nicht", "m9"));
        assert!(pf.overrides().is_empty());
    }
}

#[cfg(test)]
mod editors_off_tests {
    use super::*;
    #[test]
    fn standard_alle_an_und_alte_projekte_unveraendert() {
        let p: ProjectFile = serde_json::from_str(r#"{"project":{"name":"x"},"targets":[{"id":"c64"}]}"#).unwrap();
        assert!(p.editors_off.is_empty() && EDITOREN.iter().all(|e| p.editor_an(e)));
        assert!(!serde_json::to_string(&p).unwrap().contains("editors_off"), "leer wird nicht geschrieben");
    }
    #[test]
    fn abschalten_speichern_laden() {
        let mut p = ProjectFile::default();
        p.set_editors_off(&["tracker".into(), "sprite".into(), "tracker".into()]).unwrap();
        assert_eq!(p.editors_off, ["sprite", "tracker"]);
        assert!(!p.editor_an("sprite") && p.editor_an("disk"));
        let back: ProjectFile = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back.editors_off, ["sprite", "tracker"]);
        assert!(p.set_editors_off(&["code".into()]).is_err() && p.set_editors_off(&["debug".into()]).is_err());
        assert_eq!(p.editors_off, ["sprite", "tracker"], "Fehler ändert nichts");
        p.set_editors_off(&[]).unwrap(); assert!(p.editors_off.is_empty());
    }
}
#[cfg(test)]
mod restore_tabs_tests {
    use super::*;

    #[test]
    fn dateien_wiederherstellen_ist_standardmaessig_aus_und_wird_gespeichert() {
        let p: ProjectFile = serde_json::from_str(r#"{"targets":[{"id":"c64"}]}"#).unwrap();
        assert!(!p.restore_tabs);
        assert!(!serde_json::to_string(&p).unwrap().contains("restore_tabs"));
        let mut p = p; p.restore_tabs = true;
        let back: ProjectFile = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert!(back.restore_tabs);
    }
}

#[cfg(test)]
mod basic_settings_tests {
    use super::*;
    #[test]
    fn basic_einstellungen_hin_und_zurueck() {
        assert_eq!(BasicSettings::default().to_json(), json!({}));
        let v = json!({ "start": 100, "step": 5, "compact": true, "check": false, "disabled": ["b152", " "] });
        let s = BasicSettings::from_json(&v);
        assert_eq!((s.numbering.start, s.numbering.step, s.compact, s.check_off), (100, 5, true, true));
        assert_eq!(s.disabled, vec!["B152".to_string()]);
        assert_eq!(BasicSettings::from_json(&s.to_json()), s);
    }
}

#[cfg(test)]
mod build_gui_tests {
    use super::*;

    /// Ohne Diskette läuft der Build der Oberfläche mit dem Ziel der Quellgruppe (früher immer C64: C128-BASIC lief als C64-Programm)
    #[test]
    fn basic_ohne_diskette_nimmt_das_projektziel() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/c128/hello_basic");
        let tmp = std::env::temp_dir().join(format!("vc-buildgui-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp); std::fs::create_dir_all(&tmp).unwrap();
        for f in ["hello_basic.bas", "hello_basic.vcprj"] { std::fs::copy(src.join(f), tmp.join(f)).unwrap(); }
        let pf = ProjectFile::load(&tmp.join("hello_basic.vcprj")).unwrap();
        let r = build_gui(&crate::build::Ctx { root: &tmp, data: &data }, Some(&pf), "hello_basic.bas").unwrap();
        let _ = std::fs::remove_dir_all(&tmp);
        assert_eq!(r["ok"], true, "{r}");
        assert_eq!(r["target"], "c128", "{r}");
    }
    fn kopiere(von: &Path, nach: &Path) {
        std::fs::create_dir_all(nach).unwrap();
        for e in std::fs::read_dir(von).unwrap().flatten() {
            let (a, b) = (e.path(), nach.join(e.file_name()));
            if a.is_dir() { if e.file_name() != "build" { kopiere(&a, &b); } } else { std::fs::copy(&a, &b).unwrap(); }
        }
    }
    fn projekte(dir: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() { projekte(&p, out); } else if p.extension().map_or(false, |x| x == "vcprj") { out.push(p); }
        }
    }

    /// Regressionstest zu Issue #24: Der Build der Oberflaeche erzeugt jede Quelle jedes mitgelieferten Beispiels (de und en) **ohne Diskette** mit dem Ziel,
    /// das die Projektdatei fuer diese Quelle vorgibt. Der Start richtet sich nach diesem Ziel (mega65 -> Xemu, sonst VICE/Atari-Emulator);
    /// läuft `build_gui` mit dem falschen Ziel (frueher immer C64), startet der falsche Emulator.
    #[test]
    fn jedes_beispiel_wird_ohne_diskette_mit_dem_projektziel_gebaut() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let ex = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let mut alle = vec![]; projekte(&ex, &mut alle); alle.sort();
        assert!(alle.len() >= 20, "zu wenige Beispielprojekte gefunden: {}", alle.len());
        let mut geprueft = 0; let mut basic = 0; let mut fehler = vec![];
        for (n, vcprj) in alle.iter().enumerate() {
            let tmp = std::env::temp_dir().join(format!("vc-buildgui-alle-{}-{n}", std::process::id()));
            let _ = std::fs::remove_dir_all(&tmp);
            kopiere(vcprj.parent().unwrap(), &tmp);
            let mut pf = ProjectFile::load(&tmp.join(vcprj.file_name().unwrap())).unwrap();
            pf.disk = None; pf.disks.clear(); pf.turbo = None;   // gerade der Weg ohne Diskette war fehlerhaft
            for (file, kind, soll) in pf.source_files().into_iter().map(|s| (s.0.clone(), s.1.clone(), s.2.clone())) {
                let Some(soll) = soll else { continue };
                // BASIC: jede Quelle; Assembler: nur das Startprogramm (die Build-Zeit der uebrigen Quellen bringt hier nichts)
                if !(kind == "basic" || (kind == "asm" && pf.main_file().as_deref() == Some(file.as_str()))) { continue; }
                let r = match build_gui(&crate::build::Ctx { root: &tmp, data: &data }, Some(&pf), &file) { Ok(r) => r, Err(_) => continue };
                let ist = r["target"].as_str().unwrap_or("").to_string();
                if kind == "basic" { basic += 1; }
                geprueft += 1;
                if ist != soll { fehler.push(format!("{}: {file} gebaut fuer \"{ist}\", Projekt sagt \"{soll}\"", vcprj.strip_prefix(&ex).unwrap().display())); }
            }
            let _ = std::fs::remove_dir_all(&tmp);
        }
        assert!(basic >= 10, "zu wenige BASIC-Quellen geprueft: {basic}");
        assert!(geprueft >= 20, "zu wenige Quellen geprueft: {geprueft}");
        assert!(fehler.is_empty(), "Ziel beim Bauen aus der Oberflaeche weicht vom Projekt ab (Issue #24):\n{}", fehler.join("\n"));
    }
}

#[cfg(test)]
mod geos_tests {
    use super::*;

    /// Selbst erzeugtes VLIR-Abbild im CVT-Format (zwei Records)
    fn cvt() -> Vec<u8> {
        let mut b = vec![0u8; 3 * 254];
        b[0] = 0x83; b[3..19].copy_from_slice(b"geoNotes\xa0\xa0\xa0\xa0\xa0\xa0\xa0\xa0"); b[21] = 1; b[22] = 6;
        b[30..58].copy_from_slice(b"PRG formatted GEOS file V1.0");
        b[254..256].copy_from_slice(&[3, 0x15]);
        b[508..512].copy_from_slice(&[2, 3, 1, 5]);
        b.extend(vec![1u8; 254]); b.extend([2u8, 3].iter().chain([0u8; 252].iter()));
        b.extend([9u8, 8, 7, 6]);
        b
    }

    #[test]
    fn cvt_kommt_als_geos_datei_auf_die_diskette_ausser_bei_ausdruecklichem_typ() {
        let root = std::env::temp_dir().join(format!("vc_geos_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root); std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("notes.cvt"), cvt()).unwrap();
        for format in ["d64", "d71", "d81"] {
            let pf = ProjectFile::default();
            let e = DiskEntry { file: "notes.cvt".into(), ..Default::default() };
            let mut spec = DiskSpec { format: format.into(), file: format!("build/a.{format}"), entries: vec![e.clone()], ..Default::default() };
            assert_eq!(disk_geos(&root, format, &e), Some(("geoNotes".into(), 1 + 1 + 2 + 1)), "{format}");
            assert_eq!(disk_blocks_eintrag(&root, &root, format, &e, "notes.cvt"), Some(5));
            let r = make_disk(&root, &root, &pf, &spec, &[]).unwrap();
            assert_eq!(r["programs"], serde_json::json!(["geoNotes"]));
            let abbild = std::fs::read(root.join(&spec.file)).unwrap();
            let d = vc_disk::AnyDisk::from_file_bytes(&spec.file, &abbild).unwrap();
            assert!(d.check().is_empty(), "{format}: {:?}", d.check());
            assert_eq!(d.files()[0].kind, "USR");
            // aus dem Abbild wieder ins Projekt: als .cvt, inhaltlich gleich
            let img = crate::diskimage::Image::from_bytes(&spec.file, &abbild).unwrap();
            assert_eq!(img.suggested_name(&img.entries[0]), "geonotes.cvt");
            assert_eq!(&img.entries[0].data.as_ref().unwrap()[254..], &cvt()[254..]);
            // eigener Name bleibt wie geschrieben
            spec.entries[0].name = "geoNeu".into();
            assert_eq!(make_disk(&root, &root, &pf, &spec, &[]).unwrap()["programs"], serde_json::json!(["geoNeu"]));
            // ausdrücklicher Typ: die Datei unverändert
            spec.entries[0].name.clear(); spec.entries[0].ftype = "seq".into();
            make_disk(&root, &root, &pf, &spec, &[]).unwrap();
            let abbild = std::fs::read(root.join(&spec.file)).unwrap();
            let img = crate::diskimage::Image::from_bytes(&spec.file, &abbild).unwrap();
            assert_eq!((img.entries[0].kind.as_str(), img.entries[0].data.as_ref().unwrap()), ("SEQ", &cvt()), "{format}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
