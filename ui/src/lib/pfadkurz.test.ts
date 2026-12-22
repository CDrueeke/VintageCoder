// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { pfadKuerzen } from "./pfadkurz";

const px = (s: string): number => s.length * 7;
const P = "~/VintageCoder/Beispiele/mega65/troxx_sehr_langer_ordnername/spiel";

describe("pfadKuerzen", () => {
  it("lässt einen passenden Pfad unverändert", () => { expect(pfadKuerzen("~/a/b", 500, px)).toBe("~/a/b"); });
  it("kürzt in der Mitte und behält Anfang und Ende", () => {
    const k = pfadKuerzen(P, 300, px);
    expect(px(k)).toBeLessThanOrEqual(300); expect(k).toContain("…");
    expect(k.startsWith("~/Vint")).toBe(true); expect(k.endsWith("/spiel")).toBe(true);
  });
  it("nutzt den Platz aus: ein Zeichen mehr passt nicht", () => {
    const k = pfadKuerzen(P, 300, px); expect(px(k) + 7).toBeGreaterThan(300);
  });
  it("wird bei kleinerem Platz kürzer und behält immer die Ellipse", () => {
    expect(pfadKuerzen(P, 140, px).length).toBeLessThan(pfadKuerzen(P, 300, px).length);
    expect(pfadKuerzen(P, 1, px)).toContain("…");
  });
});
