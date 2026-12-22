// SPDX-License-Identifier: GPL-3.0-or-later
//! Wo steht der Rasterstrahl im Bild des Emulators? Zuordnung von (Rasterzeile, Zyklus) laut VICE-Monitor (`LIN`/`CYC`) zu einem Punkt
//! im Rohbild (Binärmonitor-Befehl 0x84).
//!
//! **Gemessen** (2026-12-12, VICE x64sc 3.10, macOS arm64, PAL; Messprogramme: Farbwechsel in Rahmen und Hintergrund, Anhalten per
//! Ausführungs-Haltepunkt mit Bedingung `RL == $nn`, danach Bild lesen):
//!
//! - Das Rohbild ist 504 × 312 Punkte: 63 Zyklen zu 8 Punkten je Zeile, 312 Zeilen. Der sichtbare Teil ist 384 × 272 Punkte ab (104, 15).
//! - **Zeile:** Während der Monitor `LIN = n` meldet, zeichnet VICE die Bildzeile **n − 1** (Textfenster: erste Textzeile im Rohbild bei y = 50,
//!   obwohl die Hardware sie in Rasterzeile 51 beginnt; Sprite mit Y-Register 100 beginnt bei y = 100, X-Register 100 bei x = 212).
//! - **Spalte:** Eine Wirkung auf Zyklus `c` des Monitors (`CYC`, 0 bis 62) erscheint bei x = 8 · c + 8, auf einen Takt (8 Punkte) genau.
//!   Zyklus 62 ist damit bereits die erste Spalte der nächsten Bildzeile.
//! - **Unter dem Strahl** steht noch das vorige Bild; VICE schreibt eine Zeile erst ins Rohbild, wenn sie fertig ist: beim Halt in Zeile `n`
//!   sind die Bildzeilen bis `n − 2` neu, Bildzeile `n − 1` (die des Strahls) und alles darunter noch vom vorigen Bild.
//!
//! Andere Videonormen (NTSC, PAL-N), andere VICE-Versionen und andere Rechner (x128, xplus4, xvic) sind **nicht gemessen**: dafür gibt es keine
//! Geometrie, der Strahl wird dort nicht eingezeichnet.

/// Maße des Rohbildes und Zuordnung des Strahls. Zahlen für PAL x64sc: [`VICE_X64SC_PAL`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameGeometry {
    /// Rohbild: Breite und Höhe in Punkten
    pub raw_w: usize, pub raw_h: usize,
    /// sichtbarer Ausschnitt im Rohbild (Ursprung und Größe)
    pub crop_x: usize, pub crop_y: usize, pub crop_w: usize, pub crop_h: usize,
    /// Zyklen je Zeile und Zeilen je Bild
    pub per_line: u32, pub lines: u32,
    /// Bildpunkte je Zyklus
    pub px_per_cycle: usize,
    /// Versatz der Bildzeile zur Rasterzeile des Monitors (gemessen: −1)
    pub row_offset: i32,
    /// Spalte, bei der Zyklus 0 im Rohbild erscheint (gemessen: 8)
    pub x_origin: usize,
    /// Rohbild-Spalte und -Zeile der linken oberen Ecke des Textfensters (40 × 25 Zeichen, Standardwerte RSEL/CSEL = 1)
    pub text_x: usize, pub text_y: usize,
}

/// VICE 3.10, x64sc, PAL (gemessen, siehe Kopf der Datei)
pub const VICE_X64SC_PAL: FrameGeometry = FrameGeometry {
    raw_w: 504, raw_h: 312, crop_x: 104, crop_y: 15, crop_w: 384, crop_h: 272,
    per_line: 63, lines: 312, px_per_cycle: 8, row_offset: -1, x_origin: 8, text_x: 136, text_y: 50,
};

impl FrameGeometry {
    /// Punkt im **Rohbild**, an dem der Strahl bei `(line, cycle)` steht (Zeile und Spalte; Wert hinter dem Zeilenende läuft in die nächste Zeile über).
    pub fn beam(&self, line: u32, cycle: u32) -> (usize, usize) {
        let total = (self.raw_w * self.raw_h) as i64;
        let p = (line as i64 + self.row_offset as i64) * self.raw_w as i64 + (cycle as i64 * self.px_per_cycle as i64 + self.x_origin as i64);
        let p = p.rem_euclid(total) as usize;
        (p % self.raw_w, p / self.raw_w)
    }
    /// Punkt des Strahls im **sichtbaren Ausschnitt**; `None`, wenn er außerhalb liegt (Austastlücke)
    pub fn beam_in_crop(&self, line: u32, cycle: u32) -> Option<(usize, usize)> {
        let (x, y) = self.beam(line, cycle);
        (x >= self.crop_x && y >= self.crop_y && x < self.crop_x + self.crop_w && y < self.crop_y + self.crop_h).then(|| (x - self.crop_x, y - self.crop_y))
    }
    /// Rasterzeile (Zählung des Monitors) der Bildzeile `row` im Rohbild
    pub fn line_of_row(&self, row: usize) -> u32 { (row as i64 - self.row_offset as i64).rem_euclid(self.lines as i64) as u32 }
    /// Zyklus (Zählung des Monitors), in dem die Bildspalte `x` des Rohbildes gezeichnet wird
    pub fn cycle_of_x(&self, x: usize) -> u32 { ((x as i64 - self.x_origin as i64).rem_euclid(self.raw_w as i64) as usize / self.px_per_cycle) as u32 }
    /// Schneidet den sichtbaren Ausschnitt aus einem Rohbild (RGBA); `None`, wenn die Größe nicht passt
    pub fn crop_rgba(&self, w: usize, h: usize, rgba: &[u8]) -> Option<Vec<u8>> {
        if w != self.raw_w || h != self.raw_h || rgba.len() < w * h * 4 { return None; }
        let mut out = Vec::with_capacity(self.crop_w * self.crop_h * 4);
        for y in self.crop_y..self.crop_y + self.crop_h { out.extend_from_slice(&rgba[(y * w + self.crop_x) * 4..(y * w + self.crop_x + self.crop_w) * 4]); }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const G: FrameGeometry = VICE_X64SC_PAL;

    /// Messwerte: Wirkung des `sta $d021` bei Zyklus 18 bzw. 23 + 7 in Zeile 101 stand im Rohbild in Zeile 100 bei x = 208 bzw. 248
    #[test] fn gemessene_strahlpunkte() {
        assert_eq!(G.beam(101, 25), (208, 100));
        assert_eq!(G.beam(101, 30), (248, 100));
        // Textfenster: erste Textzeile in Rasterzeile 51 liegt im Rohbild bei y = 50; Zyklus 16 ist der Beginn des Textfensters (x = 136)
        assert_eq!(G.beam(51, 16).1, 50);
        assert_eq!(G.beam(51, 16).0, 136);
    }
    #[test] fn zeilenende_und_bildanfang_laufen_um() {
        assert_eq!(G.beam(100, 62), (504 % 504, 100)); // Zyklus 62 = Spalte 504: schon die nächste Zeile
        assert_eq!(G.beam(0, 0), (8, 311));            // Rasterzeile 0 liegt unter der letzten Bildzeile
        assert_eq!(G.beam(311, 62), (0, 311));
    }
    #[test] fn ausschnitt() {
        assert_eq!(G.beam_in_crop(120, 30), Some((248 - 104, 119 - 15)));
        assert_eq!(G.beam_in_crop(5, 10), None);
        assert_eq!(G.beam_in_crop(120, 2), None, "Spalte 24 liegt links vom Ausschnitt");
    }
    #[test] fn umkehrung() {
        assert_eq!(G.line_of_row(50), 51);
        assert_eq!(G.line_of_row(311), 0);
        assert_eq!(G.cycle_of_x(8), 0); assert_eq!(G.cycle_of_x(248), 30); assert_eq!(G.cycle_of_x(0), 62);
    }
    #[test] fn zuschneiden() {
        let (w, h) = (504, 312); let mut px = vec![0u8; w * h * 4];
        px[(15 * w + 104) * 4] = 7; px[(286 * w + 487) * 4 + 3] = 9;
        let c = G.crop_rgba(w, h, &px).unwrap();
        assert_eq!(c.len(), 384 * 272 * 4); assert_eq!(c[0], 7); assert_eq!(c[c.len() - 1], 9);
        assert!(G.crop_rgba(10, 10, &[0; 400]).is_none());
    }
}
