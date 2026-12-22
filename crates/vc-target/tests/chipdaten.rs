// SPDX-License-Identifier: GPL-3.0-or-later
//! Datenprüftest für `data/chips/*.chip.json` (Konzept Register-Designer, Abschnitt 5 und 13): Bitbreiten, Überschneidungen, Verweise,
//! Aufzählungen, Standardwerte, Quellen und die englischen Texte (`data/i18n/en/chips`). Chips im Format `chip-2` werden streng geprüft
//! (auch unbekannte Schlüssel), `chip-1` nur auf Bitfelder und Namen.
use serde_json::Value;
use std::collections::{BTreeSet, HashSet};
use std::path::PathBuf;

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }

fn raw(id: &str) -> Value { serde_json::from_str(&std::fs::read_to_string(data().join("chips").join(format!("{id}.chip.json"))).unwrap()).unwrap() }

fn all_ids() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(data().join("chips")).unwrap().flatten().filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".chip.json").map(String::from)).collect();
    v.sort();
    v
}

fn is_v2(v: &Value) -> bool { v["$schema"].as_str().is_some_and(|s| s.contains("chip-2")) }

const CHIP_KEYS: &[&str] = &["$schema", "id", "name", "window", "mirror", "source", "verified", "groups", "regs"];
const REG_KEYS: &[&str] = &["name", "addr", "access", "group", "doc", "default", "defaultSource", "bits", "pair", "sideEffect", "split", "see", "warn", "verified", "shadow", "guard"];
const BIT_KEYS: &[&str] = &["name", "bit", "width", "doc", "widget", "min", "max", "unit", "palette", "mode", "enum", "warn", "verified"];
const WIDGETS: &[&str] = &["switch", "select", "slider", "color", "number"];
const MODES: &[&str] = &["ecm", "bmm", "mcm"];
const SIDE_EFFECTS: &[&str] = &["read-clears", "write1-clears"];
const DEFAULT_SOURCES: &[&str] = &["kernal", "reset"];

fn num(v: &Value) -> Option<i64> { match v { Value::String(s) => vc_target::parse_num(s), Value::Number(n) => n.as_i64(), _ => None } }

fn check_bits(ctx: &str, bits: &Value, v2: bool, palettes: &BTreeSet<String>, out: &mut Vec<String>) {
    let Some(arr) = bits.as_array() else { return };
    let mut used = 0u16;
    let mut names = HashSet::new();
    for b in arr {
        let name = b["name"].as_str().unwrap_or("");
        let w = b["width"].as_u64().unwrap_or(1);
        let lo = b["bit"].as_u64();
        let here = format!("{ctx}.{name}");
        if name.is_empty() { out.push(format!("{ctx}: Bitfeld ohne Namen")); continue; }
        if !names.insert(name.to_string()) { out.push(format!("{here}: Name doppelt")); }
        let Some(lo) = lo else { out.push(format!("{here}: ohne bit")); continue };
        if w == 0 || lo + w > 8 { out.push(format!("{here}: Bits {lo}+{w} liegen nicht in 0-7")); continue; }
        let m = (((1u16 << w) - 1) << lo) as u16;
        if used & m != 0 { out.push(format!("{here}: überschneidet sich mit einem anderen Feld")); }
        used |= m;
        if b["doc"].as_str().unwrap_or("").trim().is_empty() && !b["enum"].is_array() { out.push(format!("{here}: ohne Text")); }
        if !v2 { continue; }
        for k in b.as_object().unwrap().keys() { if !BIT_KEYS.contains(&k.as_str()) { out.push(format!("{here}: unbekannter Schlüssel {k}")); } }
        let maxv = (1i64 << w) - 1;
        let (mn, mx) = (num(&b["min"]), num(&b["max"]));
        if let (Some(a), Some(c)) = (mn, mx) { if a > c { out.push(format!("{here}: min > max")); } }
        if mx.is_some_and(|c| c > maxv) || mn.is_some_and(|a| a < 0) { out.push(format!("{here}: min/max außerhalb 0..{maxv}")); }
        if let Some(wd) = b["widget"].as_str() { if !WIDGETS.contains(&wd) { out.push(format!("{here}: unbekanntes widget {wd}")); } if wd == "switch" && w != 1 { out.push(format!("{here}: switch braucht 1 Bit")); } }
        if let Some(p) = b["palette"].as_str() { if !palettes.contains(p) { out.push(format!("{here}: Palette {p} gibt es nicht")); } if (1i64 << w) > 16 && p == "c64" { out.push(format!("{here}: c64-Palette hat 16 Farben")); } }
        if let Some(m) = b["mode"].as_str() { if !MODES.contains(&m) { out.push(format!("{here}: unbekannter mode {m}")); } }
        if let Some(e) = b["enum"].as_array() {
            let mut vals = HashSet::new();
            for x in e {
                match num(&x["value"]) { Some(n) if (0..=maxv).contains(&n) => { if !vals.insert(n) { out.push(format!("{here}: Aufzählungswert {n} doppelt")); } } _ => out.push(format!("{here}: Aufzählungswert außerhalb 0..{maxv}")) }
                if x["name"].as_str().unwrap_or("").is_empty() { out.push(format!("{here}: Aufzählungswert ohne name")); }
            }
        }
    }
}

fn palette_ids() -> BTreeSet<String> {
    std::fs::read_dir(data().join("palettes")).unwrap().flatten().filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".json").map(String::from)).filter(|n| n != "index").collect()
}

#[test]
fn alle_chips_bitfelder_und_namen() {
    let pal = palette_ids();
    let mut out = vec![];
    for id in all_ids() {
        let v = raw(&id);
        let v2 = is_v2(&v);
        let mut names = HashSet::new();
        for r in v["regs"].as_array().unwrap() {
            let rn = r["name"].as_str().unwrap_or("");
            let ctx = format!("{id}.{rn}");
            let a = r["addr"].as_str().and_then(vc_target::parse_num);
            if a.is_none() { out.push(format!("{ctx}: Adresse ungültig")); }
            if !names.insert(format!("{rn}/{}", r["access"].as_str().unwrap_or("rw"))) { out.push(format!("{ctx}: Name doppelt")); }
            check_bits(&ctx, &r["bits"], v2, &pal, &mut out);
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}

/// Die vier Chips des C64 sind `chip-2` und vollständig beschrieben
const C64_V2: &[(&str, usize)] = &[("vic2", 47), ("sid", 29), ("cia1", 16), ("cia2", 16)];

#[test]
fn chip2_streng() {
    let pal = palette_ids();
    let ids: HashSet<String> = all_ids().into_iter().collect();
    let mut out = vec![];
    for id in all_ids() {
        let v = raw(&id);
        if !is_v2(&v) { continue; }
        for k in v.as_object().unwrap().keys() { if !CHIP_KEYS.contains(&k.as_str()) { out.push(format!("{id}: unbekannter Schlüssel {k}")); } }
        if v["source"].as_array().map_or(true, |a| a.is_empty() || a.iter().any(|s| s.as_str().unwrap_or("").trim().is_empty())) { out.push(format!("{id}: Quelle fehlt")); }
        if !v["verified"].is_boolean() { out.push(format!("{id}: verified fehlt")); }
        let groups: HashSet<String> = v["groups"].as_array().map(|g| g.iter().filter_map(|x| x["id"].as_str().map(String::from)).collect()).unwrap_or_default();
        let regs = v["regs"].as_array().unwrap();
        let (ws, we) = (v["window"]["start"].as_str().and_then(vc_target::parse_num).unwrap(), v["window"]["end"].as_str().and_then(vc_target::parse_num).unwrap());
        let by_name = |n: &str| regs.iter().find(|r| r["name"] == n);
        let mut used_groups = HashSet::new();
        for r in regs {
            let rn = r["name"].as_str().unwrap();
            let ctx = format!("{id}.{rn}");
            for k in r.as_object().unwrap().keys() { if !REG_KEYS.contains(&k.as_str()) { out.push(format!("{ctx}: unbekannter Schlüssel {k}")); } }
            let a = vc_target::parse_num(r["addr"].as_str().unwrap()).unwrap();
            if a < ws || a > we { out.push(format!("{ctx}: Adresse außerhalb des Fensters")); }
            if r["doc"].as_str().unwrap_or("").is_empty() { out.push(format!("{ctx}: ohne Text")); }
            if let Some(g) = r["group"].as_str() { used_groups.insert(g.to_string()); if !groups.contains(g) { out.push(format!("{ctx}: Gruppe {g} nicht in groups")); } }
            else if !groups.is_empty() { out.push(format!("{ctx}: ohne Gruppe")); }
            if let Some(d) = r.get("default") {
                match num(d) { Some(n) if (0..=255).contains(&n) => {} _ => out.push(format!("{ctx}: default ungültig")) }
                if !r["defaultSource"].as_str().is_some_and(|s| DEFAULT_SOURCES.contains(&s)) { out.push(format!("{ctx}: default ohne bekannte defaultSource")); }
                if r["access"] == "r" { out.push(format!("{ctx}: Leseregister mit default")); }
            } else if r.get("defaultSource").is_some() { out.push(format!("{ctx}: defaultSource ohne default")); }
            if let Some(s) = r["sideEffect"].as_str() { if !SIDE_EFFECTS.contains(&s) { out.push(format!("{ctx}: unbekannter sideEffect {s}")); } }
            if let Some(p) = r.get("pair") {
                if p["doc"].as_str().unwrap_or("").is_empty() { out.push(format!("{ctx}: pair ohne Text")); }
                if r["access"] != "rw" { out.push(format!("{ctx}: pair nur bei rw")); }
                check_bits(&format!("{ctx}.pair"), &p["bits"], true, &pal, &mut out);
            }
            for s in r["see"].as_array().into_iter().flatten() {
                let s = s.as_str().unwrap_or("");
                match s.split_once('.') { Some((c, n)) if ids.contains(c) && raw(c)["regs"].as_array().unwrap().iter().any(|x| x["name"] == n) => {} _ => out.push(format!("{ctx}: see {s} verweist ins Leere")) }
            }
            if let Some(sp) = r.get("split") {
                let name = sp["name"].as_str().unwrap_or("");
                let width = sp["width"].as_u64().unwrap_or(0);
                let mut covered = 0u64;
                let mut first = false;
                for (i, p) in sp["parts"].as_array().into_iter().flatten().enumerate() {
                    let (pw, at, plo) = (p["width"].as_u64().unwrap_or(8), p["at"].as_u64().unwrap_or(0), p["bit"].as_u64().unwrap_or(0));
                    if plo + pw > 8 { out.push(format!("{ctx}: split {name} Teil {i} liegt nicht in 0-7")); }
                    let m = ((1u64 << pw) - 1) << at;
                    if covered & m != 0 { out.push(format!("{ctx}: split {name} Teile überschneiden sich")); }
                    covered |= m;
                    if p["reg"] == rn { first = true; }
                    if by_name(p["reg"].as_str().unwrap_or("")).is_none() { out.push(format!("{ctx}: split {name} verweist auf unbekanntes Register")); }
                }
                if width == 0 || covered != (1u64 << width) - 1 { out.push(format!("{ctx}: split {name}: Teile ergeben nicht genau {width} Bit")); }
                if !first { out.push(format!("{ctx}: split {name} muss das eigene Register enthalten")); }
                if sp["doc"].as_str().unwrap_or("").is_empty() { out.push(format!("{ctx}: split {name} ohne Text")); }
            }
        }
        for g in &groups { if !used_groups.contains(g) { out.push(format!("{id}: Gruppe {g} ohne Register")); } }
        let _ = &pal;
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}

#[test]
fn c64_chips_vollstaendig_und_mit_bitfeldern() {
    for (id, n) in C64_V2 {
        let c = vc_target::load_chip(&data(), id).unwrap();
        assert_eq!(c.format, "chip-2", "{id}");
        assert_eq!(c.regs.len(), *n, "{id}: Registerzahl");
        assert!(c.verified && !c.source.is_empty(), "{id}");
        assert!(c.window.is_some());
    }
    // Stichproben, die Hover und Generator brauchen
    let v = vc_target::load_chip(&data(), "vic2").unwrap();
    let ctrl1 = v.reg("ctrl1").unwrap();
    assert_eq!(ctrl1.default, Some(0x9B));
    assert_eq!(ctrl1.bits.iter().find(|b| b.name == "YSCROLL").map(|b| (b.lo, b.width)), Some((0, 3)));
    assert!(v.reg("irq").unwrap().side_effect.as_deref() == Some("write1-clears") && !v.reg("irq").unwrap().read_modify_write());
    assert!(v.reg("border").unwrap().read_modify_write());
    let s = vc_target::load_chip(&data(), "sid").unwrap();
    assert_eq!(s.reg("v1_ctrl").unwrap().bits.len(), 8);
    assert_eq!(s.reg("v1_freq_lo").unwrap().split.as_ref().map(|x| x.width), Some(16));
    let c1 = vc_target::load_chip(&data(), "cia1").unwrap();
    assert!(c1.reg("icr").unwrap().pair.is_some() && !c1.reg("icr").unwrap().read_modify_write());
    // Abwärtskompatibilität: ein chip-1 ohne neue Felder lädt mit leeren Zusätzen
    let g = vc_target::load_chip(&data(), "pia").unwrap();
    assert_eq!(g.format, "chip-1");
    assert!(g.regs.iter().all(|r| r.group.is_none() && r.default.is_none()));
}

fn wortlos(s: &str) -> bool {
    let t = s.trim();
    if !t.chars().any(|c| c.is_alphabetic()) { return true; }
    let h = t.strip_prefix('$').or_else(|| t.strip_prefix('%')).unwrap_or(t);
    !h.is_empty() && h.chars().all(|c| c.is_ascii_hexdigit())
}

fn texts(v: &Value, ptr: String, out: &mut Vec<(String, String)>) {
    match v {
        Value::Object(m) => for (k, x) in m {
            let p = format!("{ptr}/{}", k.replace('~', "~0").replace('/', "~1"));
            if ["doc", "warn", "label", "guard"].contains(&k.as_str()) { if let Some(s) = x.as_str() { if !wortlos(s) { out.push((p, s.to_string())); } } } else { texts(x, p, out); }
        },
        Value::Array(a) => for (i, x) in a.iter().enumerate() { texts(x, format!("{ptr}/{i}"), out); },
        _ => {}
    }
}

#[test]
fn chip2_uebersetzungen_de_en() {
    let mut out = vec![];
    for id in all_ids() {
        let v = raw(&id);
        if !is_v2(&v) { continue; }
        let ov: Value = match std::fs::read_to_string(data().join("i18n/en/chips").join(format!("{id}.chip.json"))) { Ok(t) => serde_json::from_str(&t).unwrap(), Err(_) => { out.push(format!("{id}: Überlagerung fehlt")); continue } };
        let mut t = vec![];
        texts(&v, String::new(), &mut t);
        for (p, de) in t {
            let e = &ov["entries"][&p];
            if e.is_null() { out.push(format!("{id}{p}: Übersetzung fehlt")); continue; }
            if e["de"] != de.as_str() { out.push(format!("{id}{p}: deutscher Text weicht ab")); }
            if e["en"].as_str().unwrap_or("").is_empty() { out.push(format!("{id}{p}: englischer Text leer")); }
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}

#[test]
fn chip2_englisch_wird_geladen() {
    let mut v = raw("vic2");
    vc_i18n::localize_json_in(vc_i18n::Lang::En, &mut v, "chips/vic2.chip.json");
    let ctrl1 = v["regs"].as_array().unwrap().iter().find(|r| r["name"] == "ctrl1").unwrap();
    assert!(ctrl1["bits"].as_array().unwrap().iter().any(|b| b["doc"] == "Bitmap mode"), "{ctrl1}");
    assert_eq!(v["groups"][1]["label"], "Sprites");
    let c = vc_target::chip_from_json(&v, "vic2").unwrap();
    assert!(c.reg("sp0x").unwrap().split.as_ref().unwrap().doc.contains("position"));
}

/// Stufe 6 des Register-Designers: diese Chips sind `chip-2` (Registerzahl, ob der Chip insgesamt geprüft ist)
const STUFE6: &[(&str, usize, bool)] = &[("ted", 34, true), ("vic1", 16, true), ("antic", 15, true), ("gtia", 53, true), ("pokey", 29, true), ("vic4", 59, true)];

#[test]
fn stufe6_chips_sind_chip2_mit_bitfeldern() {
    for (id, n, ok) in STUFE6 {
        let c = vc_target::load_chip(&data(), id).unwrap();
        assert_eq!(c.format, "chip-2", "{id}");
        assert_eq!(c.regs.len(), *n, "{id}: Registerzahl");
        assert_eq!(c.verified, *ok, "{id}: verified");
        assert!(!c.source.is_empty() && !c.groups.is_empty() && c.window.is_some(), "{id}");
        assert!(c.regs.iter().any(|r| !r.bits.is_empty()), "{id}: keine Bitfelder");
        // ein nicht geprüfter Chip sagt es in seiner Quelle
        if !c.verified { assert!(c.source.iter().any(|s| s.contains("verified:false")), "{id}: Quelle nennt die fehlende Prüfung nicht"); }
    }
    let t = vc_target::load_chip(&data(), "ted").unwrap();
    assert_eq!(t.reg("ctrl1").unwrap().bits.iter().find(|b| b.name == "YSCROLL").map(|b| (b.lo, b.width)), Some((0, 3)));
    assert_eq!(t.reg("border").unwrap().bits[0].palette.as_deref(), Some("ted"));
    assert!(t.reg("rom_on").unwrap().guard.is_some() && t.reg("irq_status").unwrap().side_effect.as_deref() == Some("write1-clears"));
    assert_eq!(t.reg("snd1_lo").unwrap().split.as_ref().map(|s| s.width), Some(10));
    let g = vc_target::load_chip(&data(), "gtia").unwrap();
    assert_eq!(g.reg("sizep0").unwrap().bits[0].enums.len(), 3);
    assert_eq!(g.reg("colpf0").unwrap().bits.iter().map(|b| (b.lo, b.width)).collect::<Vec<_>>(), vec![(4, 4), (1, 3)]);
    let v = vc_target::load_chip(&data(), "vic4").unwrap();
    assert!(v.reg("ctrla").unwrap().guard.is_some());
    assert_eq!(v.reg("palsel").unwrap().bits.len(), 4);
    assert_eq!(v.reg("tbdrpos").unwrap().split.as_ref().map(|s| s.width), Some(12));
    // Bits, die in der Quelle nur im Text stehen, tragen verified:false
    assert_eq!(v.reg("rascmpmsb").unwrap().bits.iter().filter(|b| b.verified == Some(false)).count(), 3);
}

/// Ein Farbfeld darf nicht mehr Werte zulassen, als die Palette Farben hat
#[test]
fn farbfelder_passen_zur_palette() {
    let mut out = vec![];
    for id in all_ids() {
        let v = raw(&id);
        if !is_v2(&v) { continue; }
        for r in v["regs"].as_array().unwrap() {
            for b in r["bits"].as_array().into_iter().flatten() {
                let Some(p) = b["palette"].as_str() else { continue };
                let pal: Value = serde_json::from_str(&std::fs::read_to_string(data().join("palettes").join(format!("{p}.json"))).unwrap()).unwrap();
                let n = pal.get("colors").or_else(|| pal.get("pal")).and_then(|a| a.as_array()).map_or(0, |a| a.len());   // die Atari-Palette führt PAL und NTSC
                let w = b["width"].as_u64().unwrap_or(1);
                if n == 0 { out.push(format!("{id}.{}.{}: Palette {p} hat keine Farbliste", r["name"], b["name"])); }
                else if (1usize << w) > n { out.push(format!("{id}.{}.{}: {w} Bit lassen mehr Werte zu als {n} Farben", r["name"], b["name"])); }
            }
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}
