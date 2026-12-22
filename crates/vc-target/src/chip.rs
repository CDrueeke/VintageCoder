// SPDX-License-Identifier: GPL-3.0-or-later
//! Chipdaten (`data/chips/<id>.chip.json`): der **eine** Lader für alle Nutzer (Assembler-Symbole, Hover, `ChipMap` der IDE,
//! Register-Designer). Format `chip-1` (Name, Adresse, Zugriff, Text, Bitfelder) und `chip-2`: dieselbe Datei mit weiteren, alle
//! **optionalen** Feldern (Konzept `Konzept-Register-Designer.md`, Abschnitt 5). Fehlt ein Feld, gilt der Wert „unbekannt“ – nichts wird
//! erfunden. Der Lader ist nachsichtig: ein falsch geformtes optionales Feld wird übergangen; streng prüft der Datentest
//! (`tests/chipdaten.rs`).
use serde_json::Value;
use std::path::Path;

/// Ein Wert einer Aufzählung (`enum`): Wert, kurzer technischer Name, Text
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumVal { pub value: u32, pub name: String, pub doc: String }

/// Ein Bitfeld eines Registers (`bits`): Lage, Breite, Text und Hinweise für die Bedienung
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Bit {
    pub name: String,
    /// niedrigstes Bit
    pub lo: u8,
    pub width: u8,
    pub doc: String,
    /// Bedienelement: `switch`, `select`, `slider`, `color` …
    pub widget: Option<String>,
    pub min: Option<u32>,
    pub max: Option<u32>,
    pub unit: Option<String>,
    /// Palette des Zielsystems (`c64`), für Farbfelder
    pub palette: Option<String>,
    /// Betriebsart, die das Feld wählt (`bmm`, `ecm`, `mcm`)
    pub mode: Option<String>,
    pub enums: Vec<EnumVal>,
    pub warn: String,
    /// `Some(false)`: nicht geprüft; `None`: gilt wie beim Register bzw. Chip
    pub verified: Option<bool>,
}

impl Bit {
    /// Maske des Felds im Register
    pub fn mask(&self) -> u8 { (((1u16 << self.width.clamp(1, 8)) - 1) << self.lo.min(7)) as u8 }
}

/// Die andere Richtung einer Adresse, die beim Lesen etwas anderes bedeutet als beim Schreiben (`pair`)
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Pair { pub access: String, pub doc: String, pub bits: Vec<Bit> }

/// Teil eines Werts über mehrere Register (`split`): `width` Bit des Registers `reg` ab Bit `lo` landen ab Bit `at` im Gesamtwert
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitPart { pub reg: String, pub lo: u8, pub width: u8, pub at: u8 }

/// Wert über mehrere Register (Sprite-X mit `msigx`, SID-Frequenz): steht am niederwertigen Register
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Split { pub name: String, pub width: u8, pub parts: Vec<SplitPart>, pub doc: String, pub unit: Option<String> }

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Reg {
    pub name: String,
    pub addr: u32,
    /// `r`, `w`, `rw` (ohne Angabe `rw`)
    pub access: String,
    pub doc: String,
    /// Gruppe (`screen`, `sprites` …), Beschriftung in [`Chip::groups`]
    pub group: Option<String>,
    /// Wert nach dem Start (KERNAL, Reset) und seine Quelle (`kernal`, `reset`)
    pub default: Option<u32>,
    pub default_source: Option<String>,
    pub bits: Vec<Bit>,
    /// Atari: Schattenregister des Betriebssystems
    pub shadow: Option<String>,
    pub pair: Option<Pair>,
    /// Nebenwirkung: `read-clears`, `write1-clears`
    pub side_effect: Option<String>,
    /// Sperre (Register, dessen Schreiben Bänke oder ROM umschaltet): Grund
    pub guard: Option<String>,
    /// Hinweise auf verwandte Register (`chip.reg`)
    pub see: Vec<String>,
    pub warn: String,
    pub split: Option<Split>,
    pub verified: Option<bool>,
}

impl Reg {
    /// Das Register lässt sich lesen, ändern und zurückschreiben, ohne dass das Lesen etwas auslöst oder der Lesewert etwas anderes
    /// bedeutet als der Schreibwert: nur dann dürfen fremde Bits per `lda`/`and`/`ora`/`sta` erhalten werden.
    pub fn read_modify_write(&self) -> bool { self.access != "w" && self.access != "r" && self.pair.is_none() && self.side_effect.is_none() }
}

/// Beschriftete Gruppe (`groups` am Chip)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group { pub id: String, pub label: String }

#[derive(Debug, Clone, Default)]
pub struct Chip {
    pub id: String,
    pub name: String,
    pub regs: Vec<Reg>,
    /// Adressfenster `(Anfang, Ende)` des Chips (leer: nicht angegeben)
    pub window: Option<(u32, u32)>,
    /// Spiegelgröße: Register wiederholen sich im Fenster alle `mirror` Adressen (0: keine)
    pub mirror: u32,
    pub groups: Vec<Group>,
    /// Quellen der Angaben (Bücher, Datenblätter, ROM-Tabellen)
    pub source: Vec<String>,
    /// Chip insgesamt gegen die Quellen abgeglichen; Einzelstellen mit `verified: false` ausgenommen
    pub verified: bool,
    /// `chip-1` oder `chip-2`
    pub format: String,
}

impl Chip {
    pub fn reg(&self, name: &str) -> Option<&Reg> { self.regs.iter().find(|r| r.name == name) }
    /// Ist das Register (oder seine Stelle) als ungeprüft gekennzeichnet?
    pub fn is_verified(&self, r: &Reg) -> bool { r.verified.unwrap_or(self.verified) }
}

fn num(v: &Value) -> Option<i64> {
    match v { Value::String(s) => crate::parse_num(s), Value::Number(n) => n.as_i64(), _ => None }
}
fn text(v: &Value) -> String { v.as_str().unwrap_or("").to_string() }
fn opt_text(v: &Value) -> Option<String> { v.as_str().map(String::from) }

fn parse_bit(b: &Value) -> Option<Bit> {
    let width = b["width"].as_u64().unwrap_or(1).clamp(1, 8) as u8;
    Some(Bit {
        name: b["name"].as_str()?.into(),
        lo: b["bit"].as_u64()?.min(7) as u8,
        width,
        doc: text(&b["doc"]),
        widget: opt_text(&b["widget"]),
        min: num(&b["min"]).map(|n| n as u32),
        max: num(&b["max"]).map(|n| n as u32),
        unit: opt_text(&b["unit"]),
        palette: opt_text(&b["palette"]),
        mode: opt_text(&b["mode"]),
        enums: b["enum"].as_array().map(|a| a.iter().filter_map(|e| Some(EnumVal { value: num(&e["value"])? as u32, name: text(&e["name"]), doc: text(&e["doc"]) })).collect()).unwrap_or_default(),
        warn: text(&b["warn"]),
        verified: b["verified"].as_bool(),
    })
}

fn parse_bits(v: &Value) -> Vec<Bit> { v.as_array().map(|a| a.iter().filter_map(parse_bit).collect()).unwrap_or_default() }

fn parse_split(s: &Value) -> Option<Split> {
    let parts: Vec<SplitPart> = s["parts"].as_array()?.iter().filter_map(|p| Some(SplitPart {
        reg: p["reg"].as_str()?.into(), lo: p["bit"].as_u64().unwrap_or(0).min(7) as u8, width: p["width"].as_u64().unwrap_or(8).clamp(1, 8) as u8, at: p["at"].as_u64().unwrap_or(0).min(63) as u8,
    })).collect();
    Some(Split { name: s["name"].as_str()?.into(), width: s["width"].as_u64()?.min(32) as u8, parts, doc: text(&s["doc"]), unit: opt_text(&s["unit"]) })
}

fn parse_reg(r: &Value) -> Result<Reg, String> {
    Ok(Reg {
        name: r["name"].as_str().ok_or_else(|| vc_i18n::t!("target-chip-reg-name-missing"))?.into(),
        addr: r["addr"].as_str().and_then(crate::parse_num).ok_or_else(|| vc_i18n::t!("target-chip-reg-addr-invalid"))? as u32,
        access: r["access"].as_str().unwrap_or("rw").into(),
        doc: text(&r["doc"]),
        group: opt_text(&r["group"]),
        default: num(&r["default"]).filter(|n| (0..=255).contains(n)).map(|n| n as u32),
        default_source: opt_text(&r["defaultSource"]),
        bits: parse_bits(&r["bits"]),
        shadow: opt_text(&r["shadow"]),
        pair: r.get("pair").filter(|p| p.is_object()).map(|p| Pair { access: p["access"].as_str().unwrap_or("r").into(), doc: text(&p["doc"]), bits: parse_bits(&p["bits"]) }),
        side_effect: opt_text(&r["sideEffect"]),
        guard: opt_text(&r["guard"]),
        see: r["see"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default(),
        warn: text(&r["warn"]),
        split: r.get("split").and_then(parse_split),
        verified: r["verified"].as_bool(),
    })
}

/// Chip aus einem bereits geladenen (und übersetzten) JSON-Dokument
pub fn chip_from_json(v: &Value, id: &str) -> Result<Chip, String> {
    let regs = v["regs"].as_array().ok_or_else(|| vc_i18n::t!("target-chip-regs-missing"))?.iter().map(parse_reg).collect::<Result<Vec<_>, String>>()?;
    let window = match (v["window"]["start"].as_str().and_then(crate::parse_num), v["window"]["end"].as_str().and_then(crate::parse_num)) {
        (Some(a), Some(b)) if a >= 0 && b >= a => Some((a as u32, b as u32)),
        _ => None,
    };
    Ok(Chip {
        id: v["id"].as_str().unwrap_or(id).into(),
        name: v["name"].as_str().unwrap_or(id).into(),
        regs,
        window,
        mirror: v["mirror"].as_str().and_then(crate::parse_num).filter(|n| *n > 0).unwrap_or(0) as u32,
        groups: v["groups"].as_array().map(|a| a.iter().filter_map(|g| Some(Group { id: g["id"].as_str()?.into(), label: text(&g["label"]) })).collect()).unwrap_or_default(),
        source: match &v["source"] { Value::String(s) => vec![s.clone()], Value::Array(a) => a.iter().filter_map(|x| x.as_str().map(String::from)).collect(), _ => vec![] },
        verified: v["verified"].as_bool().unwrap_or(false),
        format: if v["$schema"].as_str().is_some_and(|s| s.contains("chip-2")) { "chip-2".into() } else { "chip-1".into() },
    })
}

/// Lädt `data/chips/<id>.chip.json` in der aktuellen Sprache (Überlagerung `data/i18n/en/chips/`)
pub fn load_chip(data_dir: &Path, id: &str) -> Result<Chip, String> { load_chip_in(vc_i18n::language(), data_dir, id) }

/// Wie [`load_chip`], aber in der Sprache `lang` (für Dienste, die mehrere Sprachen bedienen, etwa den Sprachserver)
pub fn load_chip_in(lang: vc_i18n::Lang, data_dir: &Path, id: &str) -> Result<Chip, String> {
    let path = data_dir.join("chips").join(format!("{id}.chip.json"));
    let text = vc_core::read_static(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut v: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    vc_i18n::localize_json_in(lang, &mut v, &format!("chips/{id}.chip.json"));
    chip_from_json(&v, id).map_err(|e| format!("{}: {e}", path.display()))
}
