// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { hexLesen, hexNorm, hexSchreiben, kontrast, kontrastText, lesbareFarbe, MINDEST, zuHsl, ausHsl } from "./kontrast";

describe("Hex", () => {
  it("liest #rgb und #rrggbb, auch ohne Raute und in Großbuchstaben", () => {
    expect(hexLesen("#fff")).toEqual({ r: 255, g: 255, b: 255 }); expect(hexLesen("A5D6A7")).toEqual({ r: 165, g: 214, b: 167 }); expect(hexLesen(" #0b6bb5 ")).toEqual({ r: 11, g: 107, b: 181 });
  });
  it("lehnt Unsinn ab", () => { for (const s of ["", "#", "#ff", "#ffff", "#12345", "#gggggg", "rot", "#1234567", "##fff"]) expect(hexLesen(s), s).toBeNull(); });
  it("schreibt einheitlich", () => { expect(hexNorm("#ABC")).toBe("#aabbcc"); expect(hexNorm("x")).toBeNull(); expect(hexSchreiben({ r: 300, g: -4, b: 7.6 })).toBe("#ff0008"); });
});
describe("Kontrast", () => {
  const dunkel = hexLesen("#12141a")!, hell = hexLesen("#ffffff")!;
  it("Weiß auf Schwarz ist 21", () => { expect(kontrast(hexLesen("#fff")!, hexLesen("#000")!)).toBeCloseTo(21, 5); });
  it("ist symmetrisch", () => { expect(kontrast(dunkel, hell)).toBeCloseTo(kontrast(hell, dunkel), 10); });
  it("Vorgabefarben von DESIGN.md 6.2 erreichen 4,5 auf ihrem Grund (außer die dort genannten Ausnahmen)", () => {
    // Dunkel auf --codebg #12141a
    for (const c of ["#7d8590", "#a5d6a7", "#ffb86c", "#f78fb3", "#b3a8ff", "#7cc4ff", "#e9ebef", "#5eead4", "#ff9e7a"]) expect(kontrast(hexLesen(c)!, dunkel), c).toBeGreaterThanOrEqual(MINDEST);
    // Hell auf #ffffff
    for (const c of ["#6b7280", "#1f7a3a", "#b45309", "#b0286a", "#4636c4", "#0b6bb5", "#16181d", "#0f766e", "#b4361b"]) expect(kontrast(hexLesen(c)!, hell), c).toBeGreaterThanOrEqual(MINDEST);
  });
  it("Text mit einer Stelle, abgerundet", () => { expect(kontrastText(4.49)).toBe("4,4"); expect(kontrastText(21)).toBe("21,0"); expect(kontrastText(4.5)).toBe("4,5"); });
});
describe("lesbare Farbe", () => {
  const dunkel = hexLesen("#12141a")!, hell = hexLesen("#ffffff")!;
  it("lässt gute Farben unverändert", () => { const c = hexLesen("#a5d6a7")!; expect(lesbareFarbe(c, dunkel)).toEqual(c); });
  it("hellt auf dunklem Grund auf und behält den Farbton", () => {
    const c = hexLesen("#222a66")!; const v = lesbareFarbe(c, dunkel); expect(kontrast(v, dunkel)).toBeGreaterThanOrEqual(MINDEST);
    expect(Math.abs(zuHsl(v).h - zuHsl(c).h)).toBeLessThan(6);
  });
  it("dunkelt auf hellem Grund ab", () => { const v = lesbareFarbe(hexLesen("#ffee99")!, hell); expect(kontrast(v, hell)).toBeGreaterThanOrEqual(MINDEST); expect(zuHsl(v).l).toBeLessThan(zuHsl(hexLesen("#ffee99")!).l); });
  it("findet für jeden Grau- und Farbwert eine Lösung", () => { for (let i = 0; i < 360; i += 15) for (const g of [dunkel, hell]) expect(kontrast(lesbareFarbe(ausHsl({ h: i, s: 0.8, l: 0.5 }), g), g)).toBeGreaterThanOrEqual(MINDEST); });
});
