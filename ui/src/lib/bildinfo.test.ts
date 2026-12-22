// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import type { BildGeo, BildVic } from "./api";
import { beobachtAdressen, bereichDerZeile, bildzeileVon, modusVon, punktInfo, rasterzeileAn, spritesAn, zyklusAn } from "./bildinfo";

// Maße wie VICE x64sc PAL (gemessen): Ausschnitt ab (104, 15), Bildzeile = Rasterzeile − 1, Zyklus 0 bei Spalte 8
const geo: BildGeo = { rowOffset: -1, cropX: 104, cropY: 15, xOrigin: 8, pxPerCycle: 8, perLine: 63, lines: 312 };
const vic = (o: Partial<BildVic> = {}, regs: Record<number, number> = {}): BildVic => {
  const r = new Array(0x2f).fill(0); r[0x11] = 0x1b; r[0x16] = 0xc8; r[0x18] = 0x15; r[0x20] = 14; r[0x21] = 6;
  for (const [k, v] of Object.entries(regs)) r[Number(k)] = v;
  const screenRam = Array.from({ length: 1024 }, (_, i) => i & 0xff);
  return { regs: r, cia2: 3, bank: 0, screen: 0x400, screenRam, colorRam: Array.from({ length: 1000 }, (_, i) => (i % 15) + 1), sprites: [], textX: 136 - 104, textY: 50 - 15, spriteX: 8, spriteY: -15, ...o };
};

describe("Strahl und Bildpunkt", () => {
  it("Zeile und Zyklus im Bild (gemessene Zuordnung)", () => {
    // Zeile 101, Zyklus 30 stand im Rohbild bei (248, 100), im Ausschnitt bei (144, 85)
    expect(rasterzeileAn(geo, 85)).toBe(101); expect(zyklusAn(geo, 144)).toBe(30);
    expect(bildzeileVon(geo, 101)).toBe(85);
    expect(rasterzeileAn(geo, 36)).toBe(52 - 0); // Textzeile 0 liegt im Rohbild in Zeile 50 = Rasterzeile 51: 35 + 15 + 1
  });
  it("Bereich der Rasterzeile", () => {
    expect(bereichDerZeile(20).bereich).toBe("oben"); expect(bereichDerZeile(100)).toEqual({ bereich: "text", textzeile: 6 }); expect(bereichDerZeile(260).bereich).toBe("unten");
    expect(bereichDerZeile(52, vic()).textzeile).toBe(0);
    expect(bereichDerZeile(52, vic({}, { 0x11: 0x13 })).bereich).toBe("oben"); // 24 Zeilen: Fenster beginnt erst bei 55
  });
});

describe("Was liegt dort?", () => {
  it("erkennt die Betriebsart", () => {
    expect(modusVon(vic())).toBe("text"); expect(modusVon(vic({}, { 0x16: 0xd8 }))).toBe("mehrfarbtext"); expect(modusVon(vic({}, { 0x11: 0x3b }))).toBe("bitmap");
    expect(modusVon(vic({}, { 0x11: 0x5b }))).toBe("ecm"); expect(modusVon(vic({}, { 0x11: 0x7b }))).toBe("ungueltig");
  });
  it("Zelle, Zeichen, Farbe und Adressen im Textmodus", () => {
    const v = vic(); const p = punktInfo(v, geo, 32 + 32 + 3, 35 + 8 * 12 + 2); // Spalte 4, Zeile 12
    expect(p.bereich).toBe("text"); expect([p.spalte, p.zeile]).toEqual([4, 12]);
    const i = 12 * 40 + 4; expect(p.code).toBe(i & 0xff); expect(p.bildschirmAdresse).toBe(0x400 + i); expect(p.farbAdresse).toBe(0xd800 + i); expect(p.farbe).toBe((i % 15) + 1);
    expect(p.formAdresse).toBe(0x1000 + (i & 0xff) * 8); expect(p.formRom).toBe(true);
    expect(beobachtAdressen(p)).toEqual([0x400 + i, 0xd800 + i]);
  });
  it("Rahmen hat keine Zelle", () => {
    const p = punktInfo(vic(), geo, 5, 5); expect(p.bereich).toBe("rand"); expect(p.code).toBeNull(); expect(beobachtAdressen(p)).toEqual([]); expect(p.rahmenFarbe).toBe(14);
  });
  it("Bank, Bildschirm- und Zeichensatzlage folgen den Registern", () => {
    const v = vic({ bank: 0xc000, screen: 0xc800 }, { 0x18: 0x2a }); // Zeichensatz bei Versatz 5 · $800 = $2800 in Bank 3: RAM
    const p = punktInfo(v, geo, 32, 35); expect(p.bildschirmAdresse).toBe(0xc800); expect(p.formAdresse).toBe(0x2800); expect(p.formRom).toBe(false);
  });
  it("Scroll verschiebt das Raster der Zeichen, 24 Zeilen decken den Rand ab", () => {
    expect(punktInfo(vic({}, { 0x11: 0x1c }), geo, 32, 35 + 7).zeile).toBe(0); // Y-Scroll 4: Zeile 0 reicht eine Zeile tiefer
    expect(punktInfo(vic({}, { 0x11: 0x1c }), geo, 32, 35 + 8).zeile).toBe(0);
    expect(punktInfo(vic({}, { 0x11: 0x13 }), geo, 32, 35 + 1).bereich).toBe("rand");
    expect(punktInfo(vic({}, { 0x16: 0xc0 }), geo, 32 + 2, 35 + 100).bereich).toBe("rand"); // 38 Spalten: links 7 Punkte verdeckt
  });
  it("Sprite: nur gesetzte Bildpunkte zählen, Maße folgen Vergrößerung", () => {
    const daten = new Array(63).fill(0); daten[0] = 0x80;                 // oberstes linkes Pixel
    const v = vic({ sprites: [{ n: 2, ptr: 0x0d, addr: 0x340, data: daten }] }, { 0x04: 100, 0x05: 100, 0x15: 4, 0x29: 5 });
    expect(spritesAn(v, 108, 85)).toHaveLength(1); expect(spritesAn(v, 109, 85)).toHaveLength(0); expect(spritesAn(v, 108, 86)).toHaveLength(0);
    const t = spritesAn(v, 108, 85)[0]!; expect([t.n, t.x, t.y, t.zeiger, t.daten, t.farbe]).toEqual([2, 100, 100, 0x0d, 0x340, 5]);
    const breit = vic({ sprites: [{ n: 2, ptr: 0x0d, addr: 0x340, data: daten }] }, { 0x04: 100, 0x05: 100, 0x1d: 4 });
    expect(spritesAn(breit, 109, 85)).toHaveLength(1);
    const msb = vic({ sprites: [{ n: 2, ptr: 0x0d, addr: 0x340, data: daten }] }, { 0x04: 10, 0x05: 100, 0x10: 4 });
    expect(spritesAn(msb, 266 + 8, 85)).toHaveLength(1);                   // X = 256 + 10
  });
  it("Mehrfarbiges Sprite: Bitpaare zählen, Paar 00 ist durchsichtig", () => {
    const daten = new Array(63).fill(0); daten[0] = 0b01000000;
    const v = vic({ sprites: [{ n: 0, ptr: 1, addr: 0x40, data: daten }] }, { 0x00: 100, 0x01: 100, 0x15: 1, 0x1c: 1 });
    expect(spritesAn(v, 108, 85)).toHaveLength(1); expect(spritesAn(v, 109, 85)).toHaveLength(1); expect(spritesAn(v, 110, 85)).toHaveLength(0);
  });
});
