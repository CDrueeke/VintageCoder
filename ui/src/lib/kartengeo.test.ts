// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { ausschnitte, fensterKlemmen, groesserAlsFenster, sichtbar, uebersichtMasse, zellGroesse, type Masse } from "./kartengeo";

const gross: Masse = { w: 4096, h: 25, rand: 2, fenster: [40, 25] };
const klein: Masse = { w: 40, h: 25, rand: 2, fenster: [40, 25] };

describe("große Maps", () => {
  it("passt ein Fenster ein, nicht die ganze Breite", () => {
    expect(zellGroesse(gross, 704, 464, 1)).toBe(16);
    expect(zellGroesse(klein, 704, 464, 1)).toBe(16);
    expect(zellGroesse(gross, 704, 464, 0.5)).toBe(8);
    expect(zellGroesse(gross, 100, 60, 0.5)).toBeGreaterThanOrEqual(1);
  });
  it("holt nur die Ausschnitte in der Nähe", () => {
    const b = sichtbar(gross, 2000, 0, 44, 29);
    expect(b).toEqual({ x0: 1998, y0: 0, x1: 2042, y1: 25 });
    expect(ausschnitte(gross, b, 32)).toEqual([[61, 0], [62, 0], [63, 0], [64, 0]]);
    expect(ausschnitte(gross, sichtbar(gross, 4090, 0, 44, 29), 32).at(-1)).toEqual([127, 0]);
  });
  it("zeigt die Übersicht waagerecht oder senkrecht und nur bei Bedarf", () => {
    expect(groesserAlsFenster(klein)).toBe(false);
    expect(groesserAlsFenster(gross)).toBe(true);
    expect(uebersichtMasse(gross, 600, 400)).toEqual({ senkrecht: false, b: 600, h: 28 });
    expect(uebersichtMasse({ ...gross, w: 40, h: 4096 }, 600, 400)).toEqual({ senkrecht: true, b: 28, h: 400 });
    // gleich viele Fenster in beide Richtungen: waagerecht, Seitenverhältnis bleibt
    expect(uebersichtMasse({ ...gross, w: 120, h: 75 }, 120, 400)).toEqual({ senkrecht: false, b: 115, h: 72 });
    expect(uebersichtMasse(gross, 600, 200).h).toBe(20);
  });
  it("hält das Sichtfenster in der Map", () => {
    expect(fensterKlemmen(gross, 9999, 7)).toEqual([4056, 0]);
    expect(fensterKlemmen(klein, -3, -3)).toEqual([0, 0]);
  });
});
