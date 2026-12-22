// SPDX-License-Identifier: GPL-3.0-or-later
//! Datendatei je BASIC-ROM: Adressen und Token, die der Debugger braucht. Es stehen keine ROM-Bytes darin, nur Prüfsummen.
use serde_json::Value;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signatur { pub addr: u16, pub len: usize, pub crc32: u32 }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token { pub for_: u8, pub data: u8, pub gosub: u8, pub rem: u8, pub on: u8, pub then: u8 }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Daten {
    /// Kennung in `data/roms/known.json`
    pub rom: String,
    pub crc32: u32,
    pub rom_base: u16,
    pub rom_len: usize,
    /// Haltepunkt-Ort: Verteiler der Anweisungsschleife (`TXTPTR` zeigt auf das erste Zeichen der Anweisung)
    pub anweisung: u16,
    /// Ausgabe von `READY.`: Programmende und Fehler
    pub ende: u16,
    pub signatur: Signatur,
    pub txttab: u16, pub vartab: u16, pub arytab: u16, pub strend: u16, pub fretop: u16, pub memsiz: u16, pub curlin: u16, pub txtptr: u16,
    pub token: Token,
}

fn zahl(v: &Value, k: &str) -> Result<u32, String> {
    let x = &v[k];
    if let Some(n) = x.as_u64() { return Ok(n as u32); }
    x.as_str().and_then(|s| u32::from_str_radix(s.strip_prefix('$')?, 16).ok()).ok_or_else(|| format!("basicdbg: `{k}`"))
}
fn hex(v: &Value, k: &str) -> Result<u32, String> { v[k].as_str().and_then(|s| u32::from_str_radix(s, 16).ok()).ok_or_else(|| format!("basicdbg: `{k}`")) }

impl Daten {
    pub fn parse(text: &str) -> Result<Daten, String> {
        let v: Value = serde_json::from_str(text).map_err(|e| format!("basicdbg: {e}"))?;
        let (z, t, s) = (&v["zeropage"], &v["tokens"], &v["signature"]);
        let w = |o: &Value, k: &str| zahl(o, k).map(|n| n as u16);
        let b = |k: &str| zahl(t, k).map(|n| n as u8);
        Ok(Daten {
            rom: v["rom"].as_str().ok_or("basicdbg: `rom`")?.to_string(), crc32: hex(&v, "crc32")?, rom_base: w(&v, "rom_base")?, rom_len: zahl(&v, "rom_len")? as usize,
            anweisung: w(&v, "statement")?, ende: w(&v, "end")?,
            signatur: Signatur { addr: w(s, "addr")?, len: zahl(s, "len")? as usize, crc32: hex(s, "crc32")? },
            txttab: w(z, "txttab")?, vartab: w(z, "vartab")?, arytab: w(z, "arytab")?, strend: w(z, "strend")?, fretop: w(z, "fretop")?, memsiz: w(z, "memsiz")?, curlin: w(z, "curlin")?, txtptr: w(z, "txtptr")?,
            token: Token { for_: b("for")?, data: b("data")?, gosub: b("gosub")?, rem: b("rem")?, on: b("on")?, then: b("then")? },
        })
    }

    /// Datendateien eines Systems (`data/sys/<system>/basicdbg/*.json`), in Namensreihenfolge
    pub fn laden(data: &Path, system: &str) -> Result<Vec<Daten>, String> {
        let dir = data.join("sys").join(system).join("basicdbg");
        let mut files: Vec<_> = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
        files.sort();
        files.iter().map(|f| Daten::parse(&std::fs::read_to_string(f).map_err(|e| format!("{}: {e}", f.display()))?)).collect()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    pub(crate) fn c64() -> Daten { Daten::laden(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data")), "c64").unwrap().remove(0) }

    #[test]
    fn c64_datendatei_passt_zu_known_json() {
        let d = c64();
        assert_eq!((d.anweisung, d.ende, d.curlin, d.txtptr), (0xA7ED, 0xA474, 0x39, 0x7A));
        let text = include_str!("../../../../data/roms/known.json");
        let v: serde_json::Value = serde_json::from_str(text).unwrap();
        let e = v["roms"].as_array().unwrap().iter().find(|r| r["id"] == d.rom.as_str()).expect("ROM steht in known.json");
        assert_eq!(u32::from_str_radix(e["crc32"].as_str().unwrap(), 16).unwrap(), d.crc32);
    }
}
