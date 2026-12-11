// SPDX-License-Identifier: GPL-3.0-or-later
//! Daten aus den Editoren als Binärdateien mit Ladeadresse (für die Diskette des Projekts).
//! Es entstehen dieselben Bytes wie beim Export: Commodore mit zwei Byte Ladeadresse, Atari mit dem Kopf des DOS-Binärformats.
use crate::*;
use std::path::Path;

/// Endungen der Dateien, aus denen sich Binärdaten erzeugen lassen (PLAY-Songs sind BASIC und gehören nicht dazu)
pub const ENDUNGEN: [&str; 7] = ["vcsprite", "vcpmg", "vcchar", "vcscreen", "vctiles", "vcpal", "vcsong"];

pub fn ist_editordatei(rel: &str) -> bool { Path::new(rel).extension().map_or(false, |e| ENDUNGEN.iter().any(|x| e.eq_ignore_ascii_case(x))) }

/// Die Daten einer Editor-Datei
pub struct Daten {
    /// Art für die Vorgabeadresse (`sprite`, `charset`, `screen`, `bank`, `song` …)
    kind: String,
    /// Teile in Exportreihenfolge; der Name ist leer, wenn es nur einen Teil gibt
    pub teile: Vec<(String, Vec<u8>)>,
    /// POKEY-Song: die Bytes hängen von der Ladeadresse ab
    rmt: Option<crate::song::Rmt>,
}

pub fn laden(root: &Path, data: &Path, rel: &str) -> Result<Daten, String> {
    let text = std::fs::read_to_string(root.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
    let a = parse_media(&text)?;
    let profiles = load_profiles(data)?;
    let p = profile(&profiles, &a.profile)?;
    if p.kind == "play" { return Err(vc_i18n::t!("media-export-fuer-k-nicht-unterstuetzt", k = "play")); }
    if p.kind == "song" && p.raw["chip"] == "pokey" {
        let m = crate::song::rmt_build(&a.root, p)?;
        return Ok(Daten { kind: "song".into(), teile: vec![(String::new(), m.bytes.clone())], rmt: Some(m) });
    }
    let bank = crate::tiles::is_bank(&a.root);
    let mut teile = if p.kind == "tileset" || bank { crate::tiles::export_parts_mit(root, &a.root, &profiles, &a.name.replace('-', "_"), crate::tiles::TilesLayout::aus_medium(&a.root))?.parts } else { crate::project::parts(&a, p)? };
    teile.retain(|t| !t.1.is_empty());
    if teile.len() == 1 { teile[0].0.clear(); }
    Ok(Daten { kind: if bank { "bank".into() } else { p.kind.clone() }, teile, rmt: None })
}

impl Daten {
    /// Vorgabe der Ladeadresse eines Teils: wie beim Export, weitere Teile folgen direkt auf den vorigen
    pub fn standardadresse(&self, teil: &str) -> u16 {
        let basis: usize = match self.kind.as_str() { "screen" => 0x0400, "bank" | "tilemap" | "tileset" => 0x4000, "palette" => 0xC000, _ => 0x2000 };
        let davor: usize = self.teile.iter().take_while(|t| t.0 != teil).map(|t| t.1.len()).sum();
        (basis + davor).min(0xFFFF) as u16
    }

    /// Dateiinhalt für die Diskette. `teil` leer: alle Teile hintereinander
    pub fn datei(&self, teil: &str, adresse: u16, atari: bool) -> Result<Vec<u8>, String> {
        if let Some(m) = &self.rmt {
            if adresse as usize + m.bytes.len() > 0x1_0000 { return Err(vc_i18n::t!("media-adresse-zu-hoch", a = format!("{adresse:04X}"))); }
            let f = m.to_file(adresse);
            return Ok(if atari { f } else { export_prg(adresse, &f[6..]) });
        }
        let bytes: Vec<u8> = if teil.is_empty() { self.teile.iter().flat_map(|t| t.1.iter().copied()).collect() }
            else { self.teile.iter().find(|t| t.0 == teil).ok_or_else(|| vc_i18n::t!("media-teil-unbekannt", t = teil))?.1.clone() };
        if bytes.is_empty() || adresse as usize + bytes.len() > 0x1_0000 { return Err(vc_i18n::t!("media-adresse-zu-hoch", a = format!("{adresse:04X}"))); }
        if !atari { return Ok(export_prg(adresse, &bytes)); }
        let ende = adresse + (bytes.len() - 1) as u16;
        let mut f = vec![0xFF, 0xFF, adresse as u8, (adresse >> 8) as u8, ende as u8, (ende >> 8) as u8];
        f.extend(bytes);
        Ok(f)
    }
}
