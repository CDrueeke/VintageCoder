// SPDX-License-Identifier: GPL-3.0-or-later
//! Register-Designer (Stufe 3, Konzept `Konzept-Register-Designer.md`): dünne Aufbereitung der Chipdaten (`chip-2`) und der beiden Generatoren
//! (`vc_ide::regcode`: Assembler und BASIC) als JSON für die Oberfläche. Gerechnet wird im Kern (`vc-ide`); hier steht nur das Umsetzen von
//! Wertmodell (Register, bestimmte Bits, Wert) auf [`RegWrite`] und zurück auf Text. Es werden nur Chips angeboten, deren Datei im Format
//! `chip-2` vorliegt: für andere Chips gibt es noch keine geprüften Registerdaten, und es wird nichts erfunden.
use crate::docstore::Fehler;
use serde_json::{json, Value};
use std::path::Path;
use vc_ide::chipmap::ChipMap;
use vc_ide::regcode::{self, Comment, Dialect, Numbers, Options, RegWrite, Vars};
use vc_target::{Bit, Chip, Reg};

fn bit_json(b: &Bit, reg_ok: bool) -> Value {
    json!({
        "name": b.name, "lo": b.lo, "width": b.width, "doc": b.doc, "widget": b.widget, "min": b.min, "max": b.max, "unit": b.unit, "palette": b.palette, "mode": b.mode,
        "enums": b.enums.iter().map(|e| json!({ "value": e.value, "name": e.name, "doc": e.doc })).collect::<Vec<_>>(),
        "warn": b.warn, "verified": b.verified.unwrap_or(reg_ok),
    })
}

fn reg_json(c: &Chip, r: &Reg) -> Value {
    let ok = c.is_verified(r);
    json!({
        "name": r.name, "label": format!("{}.{}", c.id, r.name), "addr": r.addr, "access": r.access, "doc": r.doc, "group": r.group,
        "default": r.default, "defaultSource": r.default_source, "shadow": r.shadow,
        "bits": r.bits.iter().map(|b| bit_json(b, ok)).collect::<Vec<_>>(),
        "pair": r.pair.as_ref().map(|p| json!({ "access": p.access, "doc": p.doc, "bits": p.bits.iter().map(|b| bit_json(b, ok)).collect::<Vec<_>>() })),
        "sideEffect": r.side_effect, "guard": r.guard, "see": r.see, "warn": r.warn, "verified": ok,
        "split": r.split.as_ref().map(|s| json!({ "name": s.name, "width": s.width, "doc": s.doc, "unit": s.unit,
            "parts": s.parts.iter().map(|p| json!({ "reg": format!("{}.{}", c.id, p.reg), "bit": p.lo, "width": p.width, "at": p.at })).collect::<Vec<_>>() })),
        "rmw": r.read_modify_write(),
    })
}

/// Chips des Zielsystems mit Registern, Bitfeldern, Gruppen und Quellen (nur `chip-2`) und die Paletten, die Farbfelder nennen.
/// `chips` ist leer, wenn das Ziel keine Daten im Format `chip-2` hat.
pub fn info(data: &Path, target: &str) -> Value {
    let id = vc_target::canonical_id(target).to_string();
    let Ok(t) = vc_target::load_target(data, &id) else { return json!({ "target": id, "chips": [], "palettes": {} }) };
    let chips: Vec<Chip> = t.chips.iter().filter_map(|c| vc_target::load_chip(data, c).ok()).filter(|c| c.format == "chip-2" && !c.regs.is_empty()).collect();
    let map = ChipMap::load(data, &id);
    let mut palettes = serde_json::Map::new();
    for c in &chips {
        for r in &c.regs { for b in &r.bits {
            let Some(p) = b.palette.as_deref() else { continue };
            if palettes.contains_key(p) || !p.chars().all(|x| x.is_ascii_alphanumeric() || x == '_') { continue }
            if let Some(v) = std::fs::read_to_string(data.join("palettes").join(format!("{p}.json"))).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()).and_then(|v| v.get("colors").or_else(|| v.get("pal")).cloned()) { palettes.insert(p.to_string(), v); }
        } }
    }
    json!({
        "target": id,
        "chips": chips.iter().map(|c| json!({
            "id": c.id, "name": c.name, "verified": c.verified, "source": c.source,
            "groups": c.groups.iter().map(|g| json!({ "id": g.id, "label": g.label })).collect::<Vec<_>>(),
            "regs": c.regs.iter().filter(|r| r.addr < 0x10000).map(|r| {
                let mut j = reg_json(c, r);
                // Atari: Adresse des Schattenregisters, damit die Oberfläche sie nennen kann
                j["shadowAddr"] = json!(r.shadow.as_deref().and_then(|l| map.by_label(l)).map(|s| s.addr));
                j
            }).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "palettes": palettes,
    })
}

/// Konstante Registerzugriffe im Quelltext erkennen (`regs_read`: `{target, lang, text}`): Funde mit Register, bestimmten Bits, Wert, Zeilen
/// (ab 1) und bei Absolutwerten der Wertstelle (Spalten in UTF-16, wie die Oberfläche zählt); `unklar` nennt Zugriffe auf Register, deren Wert
/// berechnet ist. Nur Register, die die Ansicht auch zeigt (Chips im Format `chip-2`).
pub fn lesen(data: &Path, target: &str, a: &Value) -> Result<Value, Fehler> {
    let id = vc_target::canonical_id(target).to_string();
    let map = ChipMap::load(data, &id);
    let zeigt = |label: &str| map.by_label(label).is_some_and(|r| map.chip(&r.chip).is_some_and(|c| c.format == "chip-2"));
    let text = a["text"].as_str().unwrap_or("");
    let g = if a["lang"].as_str() == Some("basic") {
        let t = vc_target::load_target(data, &id).map_err(|e| Fehler::mit("regs-ziel", json!({ "detail": e.to_string() })))?;
        let dialect = t.basic_dialect.clone().unwrap_or_else(|| "cbm_v2".into());
        let d = Dialect::load(data, &dialect).map_err(|e| Fehler::mit("regs-ziel", json!({ "detail": e })))?;
        regcode::lies_basic(text, &map, &d)
    } else { regcode::lies_asm(text, &map) };
    Ok(json!({
        "found": g.funde.iter().filter(|f| zeigt(&f.label)).map(|f| json!({
            "label": f.label, "mask": f.mask, "value": f.value, "von": f.von, "bis": f.bis, "schatten": f.schatten,
            "stelle": f.stelle.as_ref().map(|s| json!({ "line": s.line, "from": s.from, "to": s.to, "text": s.text })),
        })).collect::<Vec<_>>(),
        "unklar": g.unklar.iter().filter(|(_, l)| zeigt(l)).map(|(line, label)| json!({ "line": line, "label": label })).collect::<Vec<_>>(),
    }))
}

/// Ein Schreibvorgang des Wertmodells: Register `label`, bestimmte Bits `mask`, ihr Wert `value`. Bitfelder, die ganz in der Maske liegen, werden
/// mit Namen genannt (für Kommentare und Konstanten); alle anderen Bits stehen nur in der Maske.
fn write_of(map: &ChipMap, label: &str, mask: u8, value: u8) -> Result<RegWrite, Fehler> {
    let info = map.by_label(label).ok_or_else(|| Fehler::mit("regs-unbekannt", json!({ "reg": label })))?;
    let base = map.chip_base(&info.chip).unwrap_or(info.addr);
    let mut w = RegWrite::full(info, base, value);
    w.mask = mask;
    for b in info.bits.iter().filter(|b| b.mask() != 0 && b.mask() & mask == b.mask()) {
        w.fields.push((b.name.clone(), ((value & b.mask()) >> b.lo) as u32));
        w.pos.push((b.lo, b.width));
    }
    w = w.with_shadow(map, info);
    w.base_label = map.regs().iter().find(|r| r.chip == info.chip && r.addr == base).map(|r| r.label()).unwrap_or_default();
    Ok(w)
}

fn numbers(a: &Value) -> Numbers { match a["numbers"].as_str() { Some("hex") => Numbers::Hex, Some("bin") => Numbers::Binary, _ => Numbers::Decimal } }

/// Code für die Schreibvorgänge `writes` (`[{label, mask, value}]`) in der Ausgabeart `art` (`asm` oder `basic`) mit den Optionen der Oberfläche
pub fn erzeugen(data: &Path, target: &str, a: &Value) -> Result<Value, Fehler> {
    let id = vc_target::canonical_id(target).to_string();
    let t = vc_target::load_target(data, &id).map_err(|e| Fehler::mit("regs-ziel", json!({ "detail": e.to_string() })))?;
    let map = ChipMap::load(data, &id);
    let mut ws = vec![];
    for w in a["writes"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
        let label = w["label"].as_str().ok_or_else(|| Fehler::mit("arg-fehlt", json!({ "name": "label" })))?;
        ws.push(write_of(&map, label, w["mask"].as_u64().unwrap_or(0).min(255) as u8, w["value"].as_u64().unwrap_or(0).min(255) as u8)?);
    }
    let (comments, keep, allow) = (a["comments"].as_bool().unwrap_or(true), a["keepOthers"].as_bool().unwrap_or(true), a["allowLocked"].as_bool().unwrap_or(false));
    let (shadow, unlock) = (a["shadow"].as_bool().unwrap_or(true), a["unlock"].as_bool().unwrap_or(true));
    let name = a["label"].as_str().filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !n.starts_with(|c: char| c.is_ascii_digit()));
    let asm_block = a["art"].as_str() == Some("basic") && a["variant"].as_str() == Some("asm");
    let asm_opts = |variant| regcode::AsmOptions { variant, numbers: numbers(a), names: a["names"].as_bool().unwrap_or(true), comments, cycles: a["cycles"].as_bool().unwrap_or(true), keep_others: keep, allow_locked: allow, unlock_vic4: unlock, ..Default::default() };
    let nums = a["lineNumbers"].as_array().and_then(|n| Some((n.first()?.as_u64()? as u32, n.get(1)?.as_u64()? as u32)));
    let g = if asm_block {
        let dialect = t.basic_dialect.clone().unwrap_or_else(|| "cbm_v2".into());
        let d = Dialect::load(data, &dialect).map_err(|e| Fehler::mit("regs-ziel", json!({ "detail": e })))?;
        let cpu = vc_target::load_cpu(data, &t.cpu).map_err(|e| Fehler::mit("regs-ziel", json!({ "detail": e.to_string() })))?;
        if shadow { ws = ws.into_iter().map(RegWrite::auf_schatten).collect(); }
        // Im BASIC-Text bleiben die Zahlen so, wie die Oberfläche sie für BASIC wählt (dezimal oder Hex)
        regcode::generate_asm_block(&ws, &cpu, d.atari, &asm_opts(regcode::AsmVariant::Routine), name.unwrap_or("regs"), nums)
    } else if a["art"].as_str() == Some("basic") {
        let dialect = t.basic_dialect.clone().unwrap_or_else(|| "cbm_v2".into());
        let d = Dialect::load(data, &dialect).map_err(|e| Fehler::mit("regs-ziel", json!({ "detail": e })))?;
        let n = if numbers(a) == Numbers::Binary { Numbers::Decimal } else { numbers(a) };
        let o = Options {
            comments: if !comments { Comment::Off } else if nums.is_some() { Comment::Rem } else { Comment::Semicolon }, numbers: n,
            vars: if a["variant"].as_str() == Some("vars") { Vars::Always } else { Vars::Never }, keep_others: keep, allow_locked: allow, line_numbers: nums, atari_shadow: shadow, unlock_vic4: unlock,
            routine: matches!(a["variant"].as_str(), Some("routine" | "table")).then(|| name.unwrap_or("regs").to_string()), ..Default::default()
        };
        if a["variant"].as_str() == Some("table") { regcode::generate_table(&ws, &d, &o) } else { regcode::generate(&ws, &d, &o) }
    } else {
        let cpu = vc_target::load_cpu(data, &t.cpu).map_err(|e| Fehler::mit("regs-ziel", json!({ "detail": e.to_string() })))?;
        let variant = match a["variant"].as_str() { Some("constants") => regcode::AsmVariant::Constants, Some("table") => regcode::AsmVariant::Table, Some("routine") => regcode::AsmVariant::Routine, _ => regcode::AsmVariant::Single };
        if shadow { ws = ws.into_iter().map(RegWrite::auf_schatten).collect(); }
        regcode::generate_asm(&ws, &cpu, &asm_opts(variant))
    };
    Ok(json!({ "lines": g.lines, "text": g.text(), "warnings": g.warnings, "locked": g.locked, "bytes": g.bytes, "cycles": g.cycles, "empty": g.lines.is_empty() }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn data() -> std::path::PathBuf { std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }

    #[test]
    fn c64_hat_vier_chips_mit_chip2_und_palette() {
        let v = info(&data(), "c64");
        let ids: Vec<&str> = v["chips"].as_array().unwrap().iter().map(|c| c["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["vic2", "sid", "cia1", "cia2"]);
        assert_eq!(v["palettes"]["c64"].as_array().unwrap().len(), 16);
        let vic = &v["chips"][0];
        let r = vic["regs"].as_array().unwrap().iter().find(|r| r["label"] == "vic2.ctrl1").unwrap();
        assert_eq!(r["addr"], 0xD011);
        assert!(r["bits"].as_array().unwrap().iter().any(|b| b["name"] == "BMM" && b["lo"] == 5));
        assert!(!vic["groups"].as_array().unwrap().is_empty());
    }

    #[test]
    fn unbekannte_ziele_haben_keine_chips() {
        assert!(info(&data(), "unbekannt")["chips"].as_array().unwrap().is_empty());
    }

    /// Stufe 6: alle Chips der Zielsysteme mit `chip-2`-Daten erscheinen (Chips im Format `chip-1` bleiben draußen)
    #[test]
    fn stufe6_ziele_zeigen_ihre_chip2_chips() {
        let ids = |t: &str| -> Vec<String> { info(&data(), t)["chips"].as_array().unwrap().iter().map(|c| c["id"].as_str().unwrap().to_string()).collect() };
        assert_eq!(ids("atari8"), ["antic", "gtia", "pokey"]);
        assert_eq!(ids("plus4"), ["ted"]);
        assert_eq!(ids("c16"), ["ted"]);
        assert_eq!(ids("vic20"), ["vic1"]);
        assert_eq!(ids("mega65"), ["vic2", "vic4", "sid", "sid2", "sid3", "sid4", "cia1", "cia2"]);
        // C128: VIC-IIe und MMU (L2, L3); nichts davon beim C64
        assert_eq!(ids("c128"), ["vic2", "vic2e", "sid", "cia1", "cia2", "mmu128", "mmu128cfg"]);
        assert_eq!(ids("c64"), ["vic2", "sid", "cia1", "cia2"]);
        // PET/CBM: noch keine geprüften Registerdaten, Leerzustand
        assert!(ids("pet").is_empty());
        // TED-Farbfelder bringen die 128-Farben-Palette mit
        assert_eq!(info(&data(), "plus4")["palettes"]["ted"].as_array().unwrap().len(), 128);
        assert_eq!(info(&data(), "vic20")["palettes"]["vic20"].as_array().unwrap().len(), 16);
    }

    /// L5: SID 2-4 des MEGA65 liegen im Abstand $20 (Skill mega65, audio.md) und haben den Aufbau des SID
    #[test]
    fn mega65_sid2_bis_4_liegen_im_abstand_32() {
        let v = info(&data(), "mega65");
        let chips = v["chips"].as_array().unwrap();
        let sid = chips.iter().find(|c| c["id"] == "sid").unwrap()["regs"].as_array().unwrap().clone();
        for (n, off) in [("sid2", 0x20u64), ("sid3", 0x40), ("sid4", 0x60)] {
            let c = chips.iter().find(|c| c["id"] == n).unwrap_or_else(|| panic!("{n} fehlt"));
            let regs = c["regs"].as_array().unwrap();
            assert_eq!(regs.len(), sid.len(), "{n}");
            for (a, b) in regs.iter().zip(&sid) {
                assert_eq!(a["addr"].as_u64().unwrap(), b["addr"].as_u64().unwrap() + off, "{n} {}", a["name"]);
                assert_eq!(a["name"], b["name"]);
            }
        }
    }

    /// L2/L3: C128-Register; Register der MMU, die Bank, ROM-Sicht oder Aufteilung umschalten, sind gesperrt (`guard`)
    #[test]
    fn c128_vic2e_und_mmu_mit_sperre() {
        let v = info(&data(), "c128");
        let reg = |chip: &str, name: &str| -> Value { v["chips"].as_array().unwrap().iter().find(|c| c["id"] == chip).unwrap()["regs"].as_array().unwrap().iter().find(|r| r["name"] == name).unwrap().clone() };
        assert_eq!(reg("vic2e", "clk")["addr"], 0xD030);
        assert!(reg("vic2e", "clk")["bits"].as_array().unwrap().iter().any(|b| b["name"] == "FAST" && b["lo"] == 0));
        assert_eq!(reg("vic2e", "keys")["bits"].as_array().unwrap().len(), 3);
        for n in ["cr", "mcr", "rcr", "p0l", "p0h", "p1l", "p1h"] { assert!(reg("mmu128", n)["guard"].is_string(), "mmu128.{n}"); }
        for n in ["cr_mirror", "lcra", "lcrb", "lcrc", "lcrd"] { assert!(reg("mmu128cfg", n)["guard"].is_string(), "mmu128cfg.{n}"); }
        assert!(reg("mmu128", "vr")["guard"].is_null());
        // ohne Bestätigung wird kein Code für gesperrte Register erzeugt, mit Bestätigung schon
        let a = json!({ "art": "asm", "numbers": "hex", "comments": false, "cycles": false, "writes": [{ "label": "mmu128cfg.cr_mirror", "mask": 255, "value": 0x3E }] });
        let r = erzeugen(&data(), "c128", &a).unwrap();
        assert_eq!(r["locked"].as_array().unwrap().len(), 1);
        assert!(!r["text"].as_str().unwrap().contains("sta mmu128cfg"), "{r}");
        let mut b = a.clone(); b["allowLocked"] = json!(true);
        assert!(erzeugen(&data(), "c128", &b).unwrap()["text"].as_str().unwrap().contains("sta mmu128cfg.cr_mirror"));
    }

    #[test]
    fn assembler_fuer_ted_und_gtia() {
        let a = json!({ "art": "asm", "numbers": "hex", "comments": false, "cycles": false, "writes": [{ "label": "ted.border", "mask": 255, "value": 0x32 }] });
        assert_eq!(erzeugen(&data(), "plus4", &a).unwrap()["lines"], json!(["        lda #$32", "        sta ted.border"]));
        let a = json!({ "art": "asm", "numbers": "hex", "comments": false, "cycles": false, "writes": [{ "label": "gtia.colbk", "mask": 255, "value": 0x94 }] });
        assert_eq!(erzeugen(&data(), "atari8", &a).unwrap()["lines"], json!(["        lda #$94", "        sta os.color4"]));
    }

    #[test]
    fn assembler_einzeln_behaelt_fremde_bits() {
        let a = json!({ "art": "asm", "variant": "single", "numbers": "bin", "writes": [{ "label": "vic2.ctrl1", "mask": 0x20, "value": 0x20 }] });
        let r = erzeugen(&data(), "c64", &a).unwrap();
        let t = r["text"].as_str().unwrap();
        assert!(t.contains("lda vic2.ctrl1") && t.contains("ora #%00100000") && t.contains("sta vic2.ctrl1"), "{t}");
        assert!(r["bytes"].as_u64().unwrap() > 0 && r["cycles"].as_u64().unwrap() > 0);
    }

    #[test]
    fn basic_dezimal_und_leer() {
        let a = json!({ "art": "basic", "comments": false, "writes": [{ "label": "vic2.ctrl1", "mask": 0x20, "value": 0x20 }] });
        assert!(erzeugen(&data(), "c64", &a).unwrap()["text"].as_str().unwrap().contains("poke 53265, peek(53265) or 32"));
        let leer = erzeugen(&data(), "c64", &json!({ "art": "asm", "writes": [] })).unwrap();
        assert_eq!(leer["empty"], true);
    }

    #[test]
    fn ganzes_byte_ist_absolut_und_unbekanntes_register_ist_ein_fehler() {
        let a = json!({ "art": "asm", "numbers": "hex", "comments": false, "cycles": false, "writes": [{ "label": "vic2.border", "mask": 255, "value": 6 }] });
        assert_eq!(erzeugen(&data(), "c64", &a).unwrap()["lines"], json!(["        lda #$06", "        sta vic2.border"]));
        let f = erzeugen(&data(), "c64", &json!({ "art": "asm", "writes": [{ "label": "vic2.gibtsnicht", "mask": 1, "value": 1 }] })).unwrap_err();
        assert_eq!(f.code, "regs-unbekannt");
    }

    #[test]
    fn farbtafeln_paletten_und_werte_ueber_mehrere_register() {
        let a = info(&data(), "atari8");
        assert_eq!(a["palettes"]["atari"].as_array().unwrap().len(), 128);
        let gtia = a["chips"].as_array().unwrap().iter().find(|c| c["id"] == "gtia").unwrap();
        let colbk = gtia["regs"].as_array().unwrap().iter().find(|r| r["label"] == "gtia.colbk").unwrap();
        assert_eq!((colbk["shadow"].as_str(), colbk["shadowAddr"].as_u64()), (Some("os.color4"), Some(0x02C8)));
        let c = info(&data(), "c64");
        let sp0x = c["chips"][0]["regs"].as_array().unwrap().iter().find(|r| r["label"] == "vic2.sp0x").unwrap();
        assert_eq!(sp0x["split"]["width"], 9);
        assert!(sp0x["split"]["parts"].as_array().unwrap().iter().any(|p| p["reg"] == "vic2.msigx"));
    }

    #[test]
    fn atari_schatten_ist_auch_im_assembler_der_standard() {
        let a = json!({ "art": "asm", "numbers": "hex", "comments": false, "cycles": false, "writes": [{ "label": "gtia.colbk", "mask": 255, "value": 0x24 }] });
        assert_eq!(erzeugen(&data(), "atari8", &a).unwrap()["lines"], json!(["        lda #$24", "        sta os.color4"]));
        let mut h = a.clone(); h["shadow"] = json!(false);
        assert_eq!(erzeugen(&data(), "atari8", &h).unwrap()["lines"], json!(["        lda #$24", "        sta gtia.colbk"]));
        let b = json!({ "art": "basic", "comments": false, "writes": [{ "label": "gtia.colbk", "mask": 255, "value": 0x24 }] });
        assert!(erzeugen(&data(), "atari8", &b).unwrap()["text"].as_str().unwrap().contains("poke 712, 36"));
    }

    #[test]
    fn vic4_wird_vorher_freigeschaltet() {
        let a = json!({ "art": "asm", "numbers": "hex", "comments": false, "cycles": false, "writes": [{ "label": "vic4.chrxscl", "mask": 255, "value": 120 }] });
        let t = erzeugen(&data(), "mega65", &a).unwrap()["text"].as_str().unwrap().to_string();
        assert!(t.find("lda #$47").unwrap() < t.find("lda #$53").unwrap() && t.find("lda #$53").unwrap() < t.find("sta vic4.chrxscl").unwrap(), "{t}");
        let mut b = a.clone(); b["art"] = json!("basic"); b["numbers"] = json!("dec");
        assert!(erzeugen(&data(), "mega65", &b).unwrap()["text"].as_str().unwrap().contains("poke 53295, 71 : poke 53295, 83"));
        b["unlock"] = json!(false);
        assert!(!erzeugen(&data(), "mega65", &b).unwrap()["text"].as_str().unwrap().contains("53295"));
    }

    #[test]
    fn basic_als_unterprogramm_und_als_asm_block() {
        let w = json!([{ "label": "vic2.border", "mask": 255, "value": 6 }]);
        let a = json!({ "art": "basic", "variant": "routine", "label": "regs2", "comments": false, "writes": w });
        let l = erzeugen(&data(), "c64", &a).unwrap()["lines"].clone();
        assert_eq!(l, json!(["; vc:poke regs begin", "@regs2:", "poke 53280, 6", "return", "; vc:poke end"]));
        let a = json!({ "art": "basic", "variant": "asm", "numbers": "dec", "comments": false, "writes": w });
        assert_eq!(erzeugen(&data(), "c64", &a).unwrap()["lines"], json!(["#asm regs", "start:", "        lda #6", "        sta vic2.border", "        rts", "#endasm", "gosub @asm_regs", "sys asm.regs.start"]));
        let a = json!({ "art": "basic", "variant": "asm", "numbers": "hex", "comments": false, "lineNumbers": [100, 10], "writes": [{ "label": "gtia.colbk", "mask": 255, "value": 0x24 }] });
        assert_eq!(erzeugen(&data(), "atari8", &a).unwrap()["lines"], json!(["#asm regs", "start:", "        pla", "        lda #$24", "        sta os.color4", "        rts", "#endasm", "100 gosub @asm_regs", "110 x = usr(asm.regs.start)"]));
    }

    #[test]
    fn rueckweg_liefert_funde_nur_fuer_gezeigte_chips() {
        let r = lesen(&data(), "c64", &json!({ "lang": "asm", "text": "  lda #6\n  sta $d020\n  lda irgendwas\n  sta $d021\n" })).unwrap();
        assert_eq!(r["found"], json!([{ "label": "vic2.border", "mask": 255, "value": 6, "von": 1, "bis": 2, "schatten": false, "stelle": { "line": 1, "from": 7, "to": 8, "text": "6" } }]));
        assert_eq!(r["unklar"], json!([{ "line": 4, "label": "vic2.bg0" }]));
        let r = lesen(&data(), "plus4", &json!({ "lang": "basic", "text": "poke 65305, 94\n" })).unwrap();
        assert_eq!(r["found"][0]["label"], "ted.border");
    }

    /// L1: Auf dem MEGA65 sind $D100-$D3FF Paletten; der VIC-II-Spiegel des C64 darf dort keinen Fund erzeugen
    #[test]
    fn rueckweg_mega65_palette_ist_kein_vic2() {
        let r = lesen(&data(), "mega65", &json!({ "lang": "asm", "text": "  lda #6\n  sta $d100\n  sta $d020\n" })).unwrap();
        let labels: Vec<&str> = r["found"].as_array().unwrap().iter().map(|f| f["label"].as_str().unwrap()).collect();
        assert_eq!(labels, ["vic2.border"]);
        let r = lesen(&data(), "c64", &json!({ "lang": "asm", "text": "  lda #6\n  sta $d100\n" })).unwrap();
        assert_eq!(r["found"][0]["label"], "vic2.sp0x");
    }
}
