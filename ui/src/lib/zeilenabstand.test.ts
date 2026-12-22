// SPDX-License-Identifier: GPL-3.0-or-later
// Zeilenabstand des Editors: Stufen, Vorgabe, gemerkter Wert
import { describe, expect, it } from "vitest";
import { ZEILENABSTAENDE, ZEILENABSTAND_STANDARD, ZEILENHOEHE, zeilenabstandAus } from "./zeilenabstand";

describe("Zeilenabstand", () => {
  it("hat die drei Stufen mit den bestätigten Zeilenhöhen", () => {
    expect(ZEILENABSTAENDE).toEqual(["locker", "standard", "kompakt"]);
    expect(ZEILENHOEHE).toEqual({ locker: 1.55, standard: 1.35, kompakt: 1.25 });
    expect(ZEILENABSTAND_STANDARD).toBe("standard");
  });
  it("nimmt gemerkte Werte an und fällt sonst auf Standard zurück", () => {
    expect(zeilenabstandAus("locker")).toBe("locker");
    expect(zeilenabstandAus("kompakt")).toBe("kompakt");
    expect(zeilenabstandAus(null)).toBe("standard");
    expect(zeilenabstandAus("")).toBe("standard");
    expect(zeilenabstandAus("1.55")).toBe("standard");
  });
});
