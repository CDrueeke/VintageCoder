// SPDX-License-Identifier: GPL-3.0-or-later
// Debugger, Etappe E2 „Bild“: Rechnen mit dem Emulatorbild. Rasterstrahl und Bildpunkt (Zuordnung gemessen, siehe crates/vc-emu/src/bildgeo.rs)
// und „Was liegt dort?“ für den VIC-II des C64: Zeichen, Farbe, Adressen und Sprites unter einem Bildpunkt, aus dem Zustand von jetzt.
// Nur Text- und Bitmap-Modi mit den Standardmaßen des Textfensters; Raster-Splits und Sprite-Multiplexer sieht diese Deutung nicht.
import type { BildGeo, BildVic } from "./api";

const mod = (a: number, n: number) => ((a % n) + n) % n;

/** Rasterzeile (Zählung des Monitors) der Bildzeile `y` im zugeschnittenen Bild */
export const rasterzeileAn = (geo: BildGeo, y: number): number => mod(y + geo.cropY - geo.rowOffset, geo.lines);
/** Zyklus (Zählung des Monitors), in dem die Bildspalte `x` des zugeschnittenen Bildes gezeichnet wird */
export const zyklusAn = (geo: BildGeo, x: number): number => Math.floor(mod(x + geo.cropX - geo.xOrigin, geo.perLine * geo.pxPerCycle) / geo.pxPerCycle);
/** Bildzeile im zugeschnittenen Bild, in der der Strahl bei Rasterzeile `line` steht (kann außerhalb liegen) */
export const bildzeileVon = (geo: BildGeo, line: number): number => line + geo.rowOffset - geo.cropY;

export type Bereich = "oben" | "text" | "unten";
/** In welchem Teil des Bildes liegt die Rasterzeile? Textfenster 51–250 (25 Zeilen) bzw. 55–246 (24 Zeilen, RSEL = 0) */
export function bereichDerZeile(line: number, vic?: Pick<BildVic, "regs"> | null): { bereich: Bereich; textzeile: number | null } {
  const rsel = vic ? ((vic.regs[0x11] ?? 0x1b) & 8) !== 0 : true; const von = rsel ? 51 : 55, bis = rsel ? 250 : 246;
  if (line < von) return { bereich: "oben", textzeile: null };
  if (line > bis) return { bereich: "unten", textzeile: null };
  return { bereich: "text", textzeile: Math.floor((line - 51) / 8) };
}

export type Modus = "text" | "mehrfarbtext" | "ecm" | "bitmap" | "mehrfarbbitmap" | "ungueltig";
export interface SpriteTreffer { n: number; x: number; y: number; zeiger: number; daten: number; farbe: number; mehrfarbig: boolean; breit: boolean; hoch: boolean }
export interface PunktInfo {
  /** `text`: Zelle des 40 × 25-Textfensters; `rand`: Rahmen (oder vom Rahmen verdeckt); `ausserhalb`: außerhalb des Fensters, aber nicht Rahmen */
  bereich: "text" | "rand";
  modus: Modus; rasterzeile: number; zyklus: number;
  spalte: number | null; zeile: number | null;
  /** Wert im Bildschirmspeicher (Zeichencode, im Bitmap-Modus die Farbbytes) und seine Adresse; Farb-RAM-Wert (0–15) und Adresse */
  code: number | null; bildschirmAdresse: number | null; farbe: number | null; farbAdresse: number | null;
  /** Adresse der Zeichenform (Text) bzw. des Bitmaps (Bitmap-Modus) im Adressraum des VIC (ohne Bank) und der Rechneradresse; `rom`: dort sieht der VIC das Zeichen-ROM */
  formAdresse: number | null; formRom: boolean;
  rahmenFarbe: number; hintergrundFarbe: number;
  sprites: SpriteTreffer[];
}

const reg = (v: BildVic, i: number) => v.regs[i] ?? 0;

export function modusVon(v: BildVic): Modus {
  const ecm = (reg(v, 0x11) & 0x40) !== 0, bmm = (reg(v, 0x11) & 0x20) !== 0, mcm = (reg(v, 0x16) & 0x10) !== 0;
  if (ecm && bmm) return "ungueltig";
  if (bmm) return mcm ? "mehrfarbbitmap" : "bitmap";
  if (ecm) return mcm ? "ungueltig" : "ecm";
  return mcm ? "mehrfarbtext" : "text";
}

/** Sprites, die den Bildpunkt (x, y) des zugeschnittenen Bildes mit einem gesetzten Bildpunkt überdecken; niedrigste Nummer (vorn) zuerst */
export function spritesAn(v: BildVic, x: number, y: number): SpriteTreffer[] {
  const out: SpriteTreffer[] = [];
  for (const sp of [...v.sprites].sort((a, b) => a.n - b.n)) {
    const n = sp.n; const sx = reg(v, n * 2) | (((reg(v, 0x10) >> n) & 1) << 8), sy = reg(v, n * 2 + 1);
    const breit = ((reg(v, 0x1d) >> n) & 1) === 1, hoch = ((reg(v, 0x17) >> n) & 1) === 1, mc = ((reg(v, 0x1c) >> n) & 1) === 1;
    const bx = sx + v.spriteX, by = sy + v.spriteY, w = breit ? 48 : 24, h = hoch ? 42 : 21;
    if (x < bx || x >= bx + w || y < by || y >= by + h) continue;
    const px = Math.floor((x - bx) / (breit ? 2 : 1)), py = Math.floor((y - by) / (hoch ? 2 : 1));
    const byte = sp.data[py * 3 + (px >> 3)] ?? 0;
    const gesetzt = mc ? ((byte >> (6 - 2 * ((px & 7) >> 1))) & 3) !== 0 : ((byte >> (7 - (px & 7))) & 1) === 1;
    if (!gesetzt) continue;
    out.push({ n, x: sx, y: sy, zeiger: sp.ptr, daten: sp.addr, farbe: reg(v, 0x27 + n) & 15, mehrfarbig: mc, breit, hoch });
  }
  return out;
}

/** Was liegt unter dem Bildpunkt (x, y) des zugeschnittenen Bildes? */
export function punktInfo(v: BildVic, geo: BildGeo, x: number, y: number): PunktInfo {
  const modus = modusVon(v);
  const xscroll = reg(v, 0x16) & 7, yscroll = reg(v, 0x11) & 7, rsel = (reg(v, 0x11) & 8) !== 0, csel = (reg(v, 0x16) & 8) !== 0;
  // Textfenster: Standardlage (Y-Scroll 3, X-Scroll 0) links oben bei (textX, textY); Scroll verschiebt das Raster der Zeichen
  const cx = x - (v.textX + xscroll), cy = y - (v.textY + yscroll - 3);
  const spalte = Math.floor(cx / 8), zeile = Math.floor(cy / 8);
  const imFenster = cx >= 0 && cy >= 0 && spalte < 40 && zeile < 25;
  // 24 Zeilen / 38 Spalten: der Rahmen deckt je Seite einen Teil der Randzellen ab
  const verdeckt = (!rsel && (cy < 4 || cy >= 196)) || (!csel && (cx < 7 || cx >= 311));
  const info: PunktInfo = {
    bereich: imFenster && !verdeckt ? "text" : "rand", modus, rasterzeile: rasterzeileAn(geo, y), zyklus: zyklusAn(geo, x),
    spalte: null, zeile: null, code: null, bildschirmAdresse: null, farbe: null, farbAdresse: null, formAdresse: null, formRom: false,
    rahmenFarbe: reg(v, 0x20) & 15, hintergrundFarbe: reg(v, 0x21) & 15, sprites: spritesAn(v, x, y),
  };
  if (imFenster && !verdeckt) {
    const i = zeile * 40 + spalte; const d018 = reg(v, 0x18);
    info.spalte = spalte; info.zeile = zeile;
    info.code = v.screenRam[i] ?? null; info.bildschirmAdresse = (v.screen + i) & 0xffff;
    info.farbe = (v.colorRam[i] ?? 0) & 15; info.farbAdresse = 0xd800 + i;
    if (modus === "bitmap" || modus === "mehrfarbbitmap") { info.formAdresse = ((d018 >> 3) & 1) * 0x2000; }
    else { const off = ((d018 >> 1) & 7) * 0x800; info.formAdresse = off + (modus === "ecm" ? (info.code! & 0x3f) : info.code!) * 8; info.formRom = (v.bank === 0 || v.bank === 0x8000) && off >= 0x1000 && off < 0x2000; }
  }
  return info;
}

/** Adressen, auf die „Halte bei Änderung“ am Bildpunkt Schreibzugriffe beobachtet (Zeichen im Bildschirmspeicher, Farbe im Farb-RAM) */
export function beobachtAdressen(p: PunktInfo): number[] { return [p.bildschirmAdresse, p.farbAdresse].filter((a): a is number => a !== null); }
