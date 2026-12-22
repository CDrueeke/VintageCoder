// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import type { DebugVerlauf, TakteAuswertung, VerlaufZeile } from "./api";
import { aenderungen, danach, eintragVor, prozent, rasterzeilen, schrittText, segmente, seitVorigemHalt, stand, zeileVor, zeilenTakte } from "./rueckblick";

const z = (pc: number, a: number, fl: number, rel: number, text = "nop", fi = -1, line = 0): VerlaufZeile => [pc, a, 6, 0, 0xf0, fl, rel, text, fi, line];
// Älteste zuerst: $1021 adc #$80 (A $00 → $80?), hier vereinfacht: A vor dem Befehl
const v: DebugVerlauf = { seq: 1, fehler: null, n: 3, dateien: ["lib/core.asm"], eintraege: [z(0x1021, 0x80, 0x24, -10, "adc #$80", 0, 648), z(0x1023, 0x00, 0x25, -8, "sta hx_f", 0, 649), z(0x1025, 0x00, 0x25, -5, "lda hx_l", 0, 650)] };

describe("Rückblick", () => {
  it("der n-te Befehl vor dem Halt, 1 = zuletzt ausgeführt", () => {
    expect(eintragVor(v, 1)![0]).toBe(0x1025); expect(eintragVor(v, 3)![0]).toBe(0x1021);
    expect(eintragVor(v, 0)).toBeNull(); expect(eintragVor(v, 4)).toBeNull(); expect(eintragVor(null, 1)).toBeNull();
  });
  it("der Zustand danach ist der des nächsten Eintrags, beim jüngsten der Halt", () => {
    const jetzt = { pc: 0x1027, a: 0x3d, x: 6, y: 0, sp: 0xf0, flags: 0x24 };
    expect(danach(v, 3, jetzt)).toEqual(stand(v.eintraege![1]!));
    expect(danach(v, 1, jetzt)).toEqual(jetzt);
    expect(danach(v, 9, jetzt)).toBeNull();
  });
  it("Änderungen: Register und Flags, ohne den PC und ohne B", () => {
    const vor = { pc: 0x1021, a: 0x80, x: 6, y: 0, sp: 0xf0, flags: 0x24 }, nach = { pc: 0x1023, a: 0x00, x: 6, y: 0, sp: 0xf0, flags: 0x27 };
    expect(aenderungen(vor, nach)).toEqual([{ name: "A", von: "$80", nach: "$00" }, { name: "Z", von: "0", nach: "1" }, { name: "C", von: "0", nach: "1" }]);
    expect(aenderungen(vor, { ...vor, pc: 0x2000, flags: 0x34 })).toEqual([]); // nur PC und Bit 4 (B)
    expect(aenderungen(vor, { ...vor, sp: 0xee }).map((x) => x.name)).toEqual(["SP"]);
  });
  it("Quellzeile des Eintrags", () => {
    expect(zeileVor(v, 3)).toEqual({ file: "lib/core.asm", line: 648 });
    expect(zeileVor({ ...v, eintraege: [z(0xe000, 0, 0, -3)] }, 1)).toBeNull();
    expect(zeileVor(v, 0)).toBeNull();
  });
  it("Beschriftung mit richtigem Minuszeichen", () => { expect(schrittText(0, "jetzt")).toBe("jetzt"); expect(schrittText(4, "jetzt")).toBe("−4"); });
});

describe("Takte", () => {
  const a: TakteAuswertung = { fenster: 100, gezaehlt: 100, befehle: 30, luecken: 0, zeilen: { "a.asm:3": 12 }, routinen: [
    { name: "irq", start: 0x1100, aufrufe: 2, befehle: 10, takte: 50, zeile: null }, { name: "main", start: 0x1000, aufrufe: 1, befehle: 10, takte: 30, zeile: null },
    { name: null, start: 0, aufrufe: 0, befehle: 5, takte: 15, zeile: null }, { name: "kleinkram", start: 0x1200, aufrufe: 1, befehle: 5, takte: 5, zeile: null }] };
  it("Segmente: die größten und der Rest, Summe 100 %", () => {
    const s = segmente(a, 2);
    expect(s.map((x) => [x.name, x.takte, x.rest, x.nr])).toEqual([["irq", 50, false, 1], ["main", 30, false, 2], [null, 20, true, 0]]);
    expect(s.reduce((t, x) => t + x.anteil, 0)).toBeCloseTo(100);
    expect(segmente(a, 9).filter((x) => x.rest)).toEqual([]);
    expect(segmente({ ...a, gezaehlt: 0 })).toEqual([]); expect(segmente(null)).toEqual([]);
  });
  it("Rasterzeilen, Prozent, Zeilentakte", () => {
    expect(rasterzeilen(126, 63)).toBe(2); expect(rasterzeilen(126, null)).toBeNull();
    expect(prozent(1, 4)).toBe(25); expect(prozent(1, 0)).toBe(0);
    expect(zeilenTakte(a, "a.asm", 3)).toBe(12); expect(zeilenTakte(a, "a.asm", 4)).toBeNull();
  });
  it("seit dem vorigen Halt", () => {
    expect(seitVorigemHalt(1000, 1250)).toBe(250); expect(seitVorigemHalt(null, 5)).toBeNull(); expect(seitVorigemHalt(500, 100)).toBeNull();
  });
});
