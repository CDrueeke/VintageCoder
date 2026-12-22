// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { lage, rahmenUm, schneiden } from "./platz";

const karte = { w: 340, h: 260 };
describe("Platz der Tour-Karte", () => {
  it("unten rechts, sonst unten links, sonst Streifen", () => {
    expect(lage(null, karte, 1440, 900, 34)).toBe("rechts");
    expect(lage({ x: 0, y: 60, w: 280, h: 800 }, karte, 1440, 900, 34)).toBe("rechts");
    expect(lage({ x: 1100, y: 500, w: 300, h: 300 }, karte, 1440, 900, 34)).toBe("links");
    expect(lage({ x: 280, y: 60, w: 1150, h: 800 }, karte, 1440, 900, 34)).toBe("streifen");
  });
  it("eng: immer Streifen", () => {
    expect(lage(null, karte, 700, 900, 34)).toBe("streifen");
    expect(lage(null, karte, 900, 400, 34)).toBe("streifen");
  });
  it("Rahmen bleibt im Fenster", () => {
    expect(rahmenUm({ x: 100, y: 100, w: 50, h: 20 }, 900, 600)).toEqual({ x: 97, y: 97, w: 56, h: 26 });
    const r = rahmenUm({ x: 0, y: 0, w: 900, h: 54 }, 900, 600);
    expect(r).toEqual({ x: 1, y: 1, w: 898, h: 56 });
    expect(schneiden({ x: 0, y: 0, w: 10, h: 10 }, { x: 10, y: 0, w: 5, h: 5 })).toBe(false);
  });
});
