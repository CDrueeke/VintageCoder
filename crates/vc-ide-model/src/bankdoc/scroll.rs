// SPDX-License-Identifier: GPL-3.0-or-later
//! Scrollende Maps (Konzept „Scrollende Spielflächen“, Editor): Einstellungen der Bank (Schlüssel `scroll` der `.vcscreen`; der Export und die
//! Bibliothek lesen ihn nicht), Anbauen an jeder Seite, Speicherbedarf, Farbprüfung für die Betriebsart `fest`, Ränder beim Rundumlauf und die
//! Grenzen der Bibliothek `c64/scroll.asm`.
use super::{color_index, BankDoc};
use serde_json::{json, Value};
use vc_media::tiles::{self, ColorMode, Screen, TilesLayout};

/// Vorgabe der Speichergrenze in Byte (0 = keine Grenze)
pub const GRENZE_VORGABE: usize = 8192;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Seite { Links, Rechts, Oben, Unten }
impl Seite {
    pub fn aus(s: &str) -> Option<Seite> { Some(match s { "left" => Seite::Links, "right" => Seite::Rechts, "top" => Seite::Oben, "bottom" => Seite::Unten, _ => return None }) }
}

/// Einstellungen für das Scrollen; steht in der Datei unter `"scroll"` (fehlt, solange alles Vorgabe ist)
#[derive(Clone, Debug, PartialEq)]
pub struct Scroll {
    pub x: bool, pub y: bool, pub wrap: bool,
    /// Farbe je Tile (`SCROLL_KACHEL`) statt einer Farbe für das Fenster (`SCROLL_FEST`)
    pub je_tile: bool,
    /// Farbe des Fensters in der Betriebsart `fest`; ohne Angabe die häufigste Farbe der benutzten Tiles
    pub farbe: Option<u8>,
    pub fenster: (usize, usize),
    pub grenze: usize,
}

impl BankDoc {
    /// Größe eines Bildschirms des Zielsystems (Vorgabe des Sichtfensters)
    pub fn bildschirm(&self) -> (usize, usize) { self.dim }

    pub fn scroll(&self) -> Scroll {
        let v = &self.media["scroll"]; let dir = v["dir"].as_str().unwrap_or("x");
        let seite = |i: usize, max: usize| v["window"][i].as_u64().map_or(max, |n| (n as usize).clamp(1, max));
        Scroll { x: dir != "y", y: dir == "y" || dir == "xy", wrap: v["wrap"].as_bool().unwrap_or(false), je_tile: v["color"] == "kachel",
            farbe: v["viewColor"].as_u64().map(|n| n.min(255) as u8), fenster: (seite(0, self.dim.0), seite(1, self.dim.1)),
            grenze: v["limit"].as_u64().map_or(GRENZE_VORGABE, |n| n as usize) }
    }

    /// Eine Einstellung ändern (`dir`, `wrap`, `color`, `viewColor`, `window`, `limit`); ein Rückgängig-Schritt, ohne Änderung keiner.
    pub fn scroll_setzen(&mut self, schluessel: &str, wert: Value) -> bool {
        let ok = match schluessel {
            "dir" => matches!(wert.as_str(), Some("x" | "y" | "xy")),
            "wrap" => wert.is_boolean(),
            "color" => matches!(wert.as_str(), Some("fest" | "kachel")),
            "viewColor" => wert.as_u64().is_some_and(|n| n <= 255),
            "window" => wert[0].as_u64().is_some_and(|w| w >= 1 && w as usize <= self.dim.0) && wert[1].as_u64().is_some_and(|h| h >= 1 && h as usize <= self.dim.1),
            "limit" => wert.as_u64().is_some_and(|n| n <= 1 << 20),
            _ => false,
        };
        if !ok { return false }
        let mut neu = if self.media["scroll"].is_object() { self.media["scroll"].clone() } else { json!({}) };
        neu[schluessel] = wert;
        if neu != self.media["scroll"] { self.undo_punkt(); self.media["scroll"] = neu; }
        true
    }

    /// An einer Seite der gewählten Map `n` Zellen anbauen, ohne Inhalt zu verschieben; neue Felder bekommen das Tile `fuellen`.
    /// Links und oben rückt der Inhalt in den Koordinaten weiter; was nicht in ein ganzes Tile passt, wandert in den Ursprung.
    /// `false`: nichts geändert (n = 0 oder die Map würde zu groß).
    pub fn anbauen(&mut self, seite: Seite, n: usize, fuellen: usize) -> bool {
        let (Some(s), Some(ts)) = (self.screen(), self.ts.as_ref()) else { return false };
        let quer = matches!(seite, Seite::Links | Seite::Rechts);
        let (w, h) = if quer { (s.w.saturating_add(n), s.h) } else { (s.w, s.h.saturating_add(n)) };
        if n == 0 || w > tiles::MAX_SCREEN_SIDE || h > tiles::MAX_SCREEN_SIDE || w * h > tiles::MAX_SCREEN_CELLS { return false }
        let (tw, th, anzahl) = (ts.tw, ts.th, ts.tiles.len());
        let fuellen = if fuellen < anzahl { fuellen } else { 0 };
        self.undo_punkt();
        if let Some(s) = self.screen_mut() {
            (s.w, s.h) = (w, h);
            match seite {
                Seite::Links => { s.origin.0 += n % tw; for r in s.grid.iter_mut() { r.splice(0..0, std::iter::repeat_n(fuellen, n / tw)); } for p in s.patches.iter_mut() { p.x += n } }
                Seite::Oben => { let breite = s.grid.first().map_or(0, |r| r.len()); s.origin.1 += n % th; s.grid.splice(0..0, std::iter::repeat_n(vec![fuellen; breite], n / th)); for p in s.patches.iter_mut() { p.y += n } }
                Seite::Rechts | Seite::Unten => {}
            }
            let (spalten, zeilen) = (s.w.saturating_sub(s.origin.0) / tw, s.h.saturating_sub(s.origin.1) / th);
            s.grid.resize(zeilen, vec![]);
            for r in s.grid.iter_mut() { r.resize(spalten, fuellen) }
        }
        self.auswahl = None; self.neue_kachel = None; self.uebernehmen();
        true
    }

    /// Byte der Tabellen des Exports ohne Zeichensatz: (gewählte Map, alle Maps, Tileset)
    pub fn speicherbedarf(&self) -> (usize, usize, usize) {
        let lay = TilesLayout::aus_medium(&self.media); let je = if lay.index16 { 2 } else { 1 };
        let farbig = self.ts.as_ref().is_some_and(|t| t.color_mode != ColorMode::None);
        let map = |s: &Screen| s.grid.len() * s.grid.first().map_or(0, |r| r.len()) * je + if s.patches.is_empty() { 0 } else { 1 + s.patches.len() * (3 + farbig as usize) };
        let satz = self.ts.as_ref().map_or(0, |t| {
            let n = t.tiles.len(); let zellen = n * t.tw * t.th;
            zellen + match t.color_mode { ColorMode::Tile => n, ColorMode::Cell => zellen, ColorMode::None => 0 } + if t.prop_defs.is_empty() { 0 } else { n }
        });
        (self.screen().map_or(0, map), self.bank.screens.iter().map(map).sum(), satz)
    }

    /// Ist das Zeichen der Zelle leer (nur Hintergrund)? Dann ist seine Farbe nie zu sehen.
    fn leeres_zeichen(&self, cs: usize, code: u8) -> bool {
        self.glyphs.get(cs).and_then(|g| g.as_ref()).and_then(|g| g.zeilen.get(code as usize)).is_some_and(|z| z.iter().all(|r| r.chars().all(|c| c == '0')))
    }

    /// Farbprüfung für `fest`: die eine Farbe des Fensters und die Tiles, die davon abweichen, mit der Angabe, ob eine Map sie benutzt.
    /// Ohne Farbspeicher (Farbmodus „ohne“) gibt es nichts zu prüfen.
    pub fn farbpruefung(&self) -> Option<(u8, Vec<(usize, bool)>)> {
        let (ts, s) = (self.ts.as_ref()?, self.screen()?);
        if ts.color_mode == ColorMode::None { return None }
        let mut benutzt = vec![0usize; ts.tiles.len()];
        for sc in &self.bank.screens { for &t in sc.grid.iter().flatten() { if let Some(n) = benutzt.get_mut(t) { *n += 1 } } }
        let farben: Vec<Vec<usize>> = ts.tiles.iter().map(|t| t.cells.iter().filter(|c| !self.leeres_zeichen(c.cs, c.code)).map(|c| color_index(ts, s, Some(t), c)).collect()).collect();
        let farbe = self.scroll().farbe.unwrap_or_else(|| {
            let mut summe = [0usize; 256];
            for (i, f) in farben.iter().enumerate() { for &c in f { summe[c & 255] += benutzt[i] } }
            // Gleichstand: die kleinere Farbnummer; ganz ohne sichtbare Zeichen Weiß
            summe.iter().enumerate().filter(|(_, n)| **n > 0).max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(&a.0))).map_or(1, |(i, _)| i as u8)
        });
        Some((farbe, farben.iter().enumerate().filter(|(_, f)| f.iter().any(|&c| c != farbe as usize)).map(|(i, _)| (i, benutzt[i] > 0)).collect()))
    }

    /// Zellbereiche (von, bis, beide eingeschlossen), an denen sich gegenüberliegende Ränder unterscheiden: `quer` vergleicht die linke mit der
    /// rechten Spalte (Ergebnis sind Zeilen), sonst die obere mit der unteren Zeile (Ergebnis sind Spalten).
    pub fn raender(&self, quer: bool) -> Vec<(usize, usize)> {
        let (Some(s), Some(ts)) = (self.screen(), self.ts.as_ref()) else { return vec![] };
        let (zeilen, spalten) = (s.grid.len(), s.grid.first().map_or(0, |r| r.len()));
        if zeilen == 0 || spalten == 0 { return vec![] }
        let (n, ab, schritt) = if quer { (zeilen, s.origin.1, ts.th) } else { (spalten, s.origin.0, ts.tw) };
        let mut out: Vec<(usize, usize)> = vec![];
        for i in 0..n {
            let gleich = if quer { s.grid[i][0] == s.grid[i][spalten - 1] } else { s.grid[0][i] == s.grid[zeilen - 1][i] };
            if gleich { continue }
            let (von, bis) = (ab + i * schritt, ab + (i + 1) * schritt - 1);
            match out.last_mut() { Some(l) if l.1 + 1 == von => l.1 = bis, _ => out.push((von, bis)) }
        }
        out
    }

    /// Hinweise zur gewählten Map und den Einstellungen: Kennung und Werte, die Sätze stehen im Katalog der Oberfläche
    pub fn scroll_hinweise(&self) -> Vec<Value> {
        let (Some(s), true) = (self.screen(), self.ts.is_some()) else { return vec![] };
        let e = self.scroll(); let mut out = vec![];
        let (_, alle, satz) = self.speicherbedarf();
        if e.grenze > 0 && alle + satz > e.grenze { out.push(json!({ "id": "speicher", "bytes": alle + satz, "limit": e.grenze })) }
        if self.target != "c64" { return out }
        if (e.x && s.w < e.fenster.0) || (e.y && s.h < e.fenster.1) { out.push(json!({ "id": "kleiner", "w": e.fenster.0, "h": e.fenster.1 })) }
        if e.wrap {
            out.push(json!({ "id": "rundum" }));
            if e.x { let r = self.raender(true); if !r.is_empty() { out.push(json!({ "id": "rand-x", "ranges": r, "x": s.w - 1, "y": r[0].0 })) } }
            if e.y { let r = self.raender(false); if !r.is_empty() { out.push(json!({ "id": "rand-y", "ranges": r, "x": r[0].0, "y": s.h - 1 })) } }
        }
        if !e.je_tile { if let Some((farbe, tiles)) = self.farbpruefung() {
            let n = tiles.iter().filter(|t| t.1).count();
            if n > 0 { out.push(json!({ "id": "farbe", "count": n, "color": farbe })) }
        } }
        if e.je_tile && e.y && e.fenster.1 > 18 { out.push(json!({ "id": "hoehe18", "h": e.fenster.1 })) }
        let lay = TilesLayout::aus_medium(&self.media);
        if lay.index16 || lay.map_columns { out.push(json!({ "id": "layout" })) }
        if let Some(p) = s.patches.first() { out.push(json!({ "id": "zellen", "count": s.patches.len(), "x": p.x, "y": p.y })) }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::effective;
    use std::path::PathBuf;

    /// Projekt mit Tileset (leer, a in Farbe 5, b in Farbe 7) und einer Map 8 × 5 Zellen
    fn doc(name: &str) -> (PathBuf, BankDoc) {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let dir = std::env::temp_dir().join(format!("vc-scroll-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir); std::fs::create_dir_all(dir.join("graphics")).unwrap();
        std::fs::copy(repo.join("testdata/beispiele/c64/gfx_demo/graphics/font.vcchar"), dir.join("graphics/font.vcchar")).unwrap();
        let t = |name: &str, c: [u8; 4], col: u8| json!({ "name": name, "cells": c, "col": col });
        let satz = json!({ "format": 1, "kind": "tileset", "profile": "c64.tileset", "name": "hg", "size": { "w": 2, "h": 2 }, "colorMode": "tile", "charsets": ["graphics/font.vcchar"],
            "tiles": [t("leer", [32, 32, 32, 32], 1), t("a", [1, 2, 3, 4], 5), t("b", [5, 6, 7, 8], 7)] });
        std::fs::write(dir.join("graphics/hg.vctiles"), vc_media::project::format_media(&satz)).unwrap();
        let bank = json!({ "format": 1, "kind": "screen", "profile": "c64.screen.text", "name": "lv", "tilesets": ["graphics/hg.vctiles"], "screens": [
            { "name": "eins", "w": 8, "h": 5, "tiles": { "set": 0, "origin": [0, 0], "grid": [[1, 1, 1, 2], [1, 0, 0, 1]] }, "cells": { "patches": [[3, 4, 72]] } } ] });
        std::fs::write(dir.join("graphics/lv.vcscreen"), vc_media::project::format_media(&bank)).unwrap();
        let d = BankDoc::oeffnen(&dir, "graphics/lv.vcscreen", &repo.join("data")).unwrap();
        (dir, d)
    }
    /// Alle sichtbaren Zellen als (Zeichen, Farbe)
    fn bild(d: &BankDoc) -> Vec<Vec<Option<(u8, usize)>>> {
        let (s, ts) = (d.screen().unwrap(), d.ts.as_ref().unwrap());
        (0..s.h).map(|y| (0..s.w).map(|x| effective(s, ts, x, y).map(|(c, f)| (c.code, f))).collect()).collect()
    }

    #[test]
    fn anbauen_verschiebt_nichts_auch_wenn_es_nicht_in_ganze_tiles_passt() {
        for (seite, n) in [(Seite::Links, 40), (Seite::Links, 3), (Seite::Rechts, 5), (Seite::Oben, 25), (Seite::Oben, 2), (Seite::Unten, 7)] {
            let (dir, mut d) = doc("anbau"); let vorher = bild(&d);
            assert!(d.anbauen(seite, n, 0), "{seite:?} {n}");
            let nachher = bild(&d); let (dx, dy) = match seite { Seite::Links => (n, 0), Seite::Oben => (0, n), _ => (0, 0) };
            for (y, r) in vorher.iter().enumerate() { for (x, z) in r.iter().enumerate() {
                if z.is_some() { assert_eq!(nachher[y + dy][x + dx], *z, "{seite:?} {n}: Zelle {x},{y}") }
            } }
            let s = d.screen().unwrap();
            assert_eq!((s.w, s.h), match seite { Seite::Links | Seite::Rechts => (8 + n, 5), _ => (8, 5 + n) });
            assert!(tiles::parse_bank(&d.media).is_ok());
            d.speichern().unwrap(); let neu = BankDoc::oeffnen(&dir, "graphics/lv.vcscreen", &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap();
            assert_eq!(bild(&neu), nachher, "nach dem Speichern dasselbe");
            d.rueckgaengig(); assert_eq!(bild(&d), vorher, "Rückgängig");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn anbauen_mit_fuelltile_und_an_der_grenze() {
        let (dir, mut d) = doc("fuell");
        assert!(d.anbauen(Seite::Rechts, 4, 2)); assert_eq!(d.screen().unwrap().grid[0], vec![1, 1, 1, 2, 2, 2]);
        assert!(!d.anbauen(Seite::Rechts, 0, 0));
        assert!(!d.anbauen(Seite::Rechts, tiles::MAX_SCREEN_SIDE, 0), "breiter als 4096 geht nicht");
        assert!(d.anbauen(Seite::Rechts, tiles::MAX_SCREEN_SIDE - 12, 0)); assert_eq!(d.screen().unwrap().w, tiles::MAX_SCREEN_SIDE);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn einstellungen_stehen_in_der_datei_und_lassen_sich_zuruecknehmen() {
        let (dir, mut d) = doc("einst");
        assert_eq!(d.scroll(), Scroll { x: true, y: false, wrap: false, je_tile: false, farbe: None, fenster: (40, 25), grenze: GRENZE_VORGABE });
        assert!(d.scroll_setzen("dir", json!("xy")) && d.scroll_setzen("window", json!([40, 24])) && d.scroll_setzen("color", json!("kachel")));
        assert!(!d.scroll_setzen("window", json!([41, 24])) && !d.scroll_setzen("dir", json!("z")) && !d.scroll_setzen("unsinn", json!(1)));
        assert!(d.dirty()); d.speichern().unwrap();
        let neu = BankDoc::oeffnen(&dir, "graphics/lv.vcscreen", &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap();
        let e = neu.scroll(); assert!(e.x && e.y && e.je_tile && e.fenster == (40, 24));
        d.rueckgaengig(); assert!(!d.scroll().je_tile);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn speicher_farbe_raender_und_hinweise() {
        let (dir, mut d) = doc("pruef");
        // Map 4 × 2 Tiles + eine freie Zelle (Zähler + x, y, Zeichen, Farbe); Satz 3 Tiles × (4 Zeichen + Farbe)
        assert_eq!(d.speicherbedarf(), (8 + 5, 13, 15));
        // häufigste Farbe: Tile a (5) steht fünfmal, b (7) einmal; das leere Tile zählt nicht
        assert_eq!(d.farbpruefung(), Some((5, vec![(2, true)])));
        assert!(d.scroll_setzen("viewColor", json!(7))); assert_eq!(d.farbpruefung(), Some((7, vec![(1, true)])));
        assert_eq!(d.raender(true), vec![(0, 1)], "nur die erste Tile-Zeile unterscheidet links und rechts");
        assert_eq!(d.raender(false), vec![(2, 7)]);
        let ids = |d: &BankDoc| d.scroll_hinweise().iter().map(|h| h["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        assert_eq!(ids(&d), ["kleiner", "farbe", "zellen"]);
        assert!(d.scroll_setzen("wrap", json!(true)) && d.scroll_setzen("dir", json!("xy")) && d.scroll_setzen("color", json!("kachel")) && d.scroll_setzen("limit", json!(20)));
        assert_eq!(ids(&d), ["speicher", "kleiner", "rundum", "rand-x", "rand-y", "hoehe18", "zellen"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
