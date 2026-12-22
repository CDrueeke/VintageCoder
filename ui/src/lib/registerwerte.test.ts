// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import type { RegDef } from "./api";
import { angezeigt, bitSetzen, byteSetzen, feldSetzen, feldVonBit, feldWert, geaendert, leseZahl, maske, LEER, inSchreibweise, muster, teileLesen } from "./registerwerte";

const bit = (name: string, lo: number, width = 1) => ({ name, lo, width, doc: "", widget: null, min: null, max: null, unit: null, palette: null, mode: null, enums: [], warn: "", verified: true });
const d = (def: number | null, bits = [bit("BMM", 5), bit("YSCROLL", 0, 3)]): RegDef => ({ name: "ctrl1", label: "vic2.ctrl1", addr: 0xd011, access: "rw", doc: "", group: null, default: def, defaultSource: null, shadow: null, bits, pair: null, sideEffect: null, guard: null, see: [], warn: "", verified: true, split: null, shadowAddr: null, rmw: true });

describe("registerwerte", () => {
  it("Maske eines Felds", () => { expect(maske(bit("A", 5))).toBe(0x20); expect(maske(bit("Y", 0, 3))).toBe(0x07); expect(maske(bit("Z", 4, 4))).toBe(0xf0); });
  it("angezeigt: Standardwert für Unbestimmtes, sonst 0", () => { expect(angezeigt(d(0x1b))).toBe(0x1b); expect(angezeigt(d(null))).toBe(0); });
  it("ein Bit setzen bestimmt nur dieses Bit; der Rest bleibt der Standardwert", () => {
    const w = bitSetzen(d(0x1b), LEER, 5, true);
    expect(w).toEqual({ mask: 0x20, value: 0x20 }); expect(angezeigt(d(0x1b), w)).toBe(0x3b); expect(geaendert(w)).toBe(true);
    expect(bitSetzen(d(0x1b), w, 5, false)).toEqual({ mask: 0x20, value: 0 });
  });
  it("Mehrbitfeld setzen bestimmt alle Bits des Felds und begrenzt den Wert", () => {
    const y = bit("YSCROLL", 0, 3); const w = feldSetzen(d(0x1b), LEER, y, 9);
    expect(w).toEqual({ mask: 0x07, value: 0x01 }); expect(feldWert(d(0x1b), w, y)).toBe(1);
    expect(feldWert(d(0x1b), feldSetzen(d(0x1b), w, y, 5), y)).toBe(5);
  });
  it("ganzes Byte", () => { expect(byteSetzen(0x1ff)).toEqual({ mask: 0xff, value: 0xff }); });
  it("Bit gehört zu Feld oder zu keinem", () => { expect(feldVonBit(d(0), 1)?.name).toBe("YSCROLL"); expect(feldVonBit(d(0), 6)).toBeNull(); });
  it("Zahlen wie der Zahlenpass", () => {
    expect([leseZahl("$3B"), leseZahl("0x3b"), leseZahl("%00111011"), leseZahl("59"), leseZahl(" 59 ")]).toEqual([59, 59, 59, 59, 59]);
    expect([leseZahl("256"), leseZahl("$100"), leseZahl("abc"), leseZahl("")]).toEqual([null, null, null, null]);
  });
});

describe("Rückweg und Werte über mehrere Register", () => {
  it("behält die Schreibweise des Literals", () => {
    expect(inSchreibweise("$1b", 0x3f)).toBe("$3f");
    expect(inSchreibweise("$1B", 0x3f)).toBe("$3F");
    expect(inSchreibweise("%00011011", 5)).toBe("%00000101");
    expect(inSchreibweise("0x1B", 2)).toBe("0x02");
    expect(inSchreibweise("27", 200)).toBe("200");
  });
  it("zeigt unbestimmte Bits als Strich", () => { expect(muster({ mask: 0x30, value: 0x10 })).toBe("--01----"); });
  it("setzt einen Wert aus Teilen zusammen", () => {
    const parts = [{ reg: "lo", bit: 0, width: 8, at: 0 }, { reg: "hi", bit: 2, width: 1, at: 8 }];
    expect(teileLesen(parts, (r) => (r === "lo" ? 0x40 : 0b100))).toBe(0x140);
  });
});
