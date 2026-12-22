// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { draussen, RAND, zugZiel } from "./herausziehen";

describe("herausziehen", () => {
  it("gilt erst jenseits des Randes als draußen", () => {
    expect(draussen(10, 10, 900, 600)).toBe(false);
    expect(draussen(900 + RAND, 600 + RAND, 900, 600)).toBe(false);
    expect(draussen(900 + RAND + 1, 100, 900, 600)).toBe(true);
    expect(draussen(100, 600 + RAND + 1, 900, 600)).toBe(true);
    expect(draussen(-RAND - 1, 100, 900, 600)).toBe(true);
    expect(draussen(100, -RAND - 1, 900, 600)).toBe(true);
  });
});

describe("zugZiel (E3b: wohin ein außen losgelassener Reiter geht)", () => {
  it("Hauptfenster: eigenes Fenster, oder das offene Code-Fenster", () => {
    expect(zugZiel(false, false, 3)).toBe("eigenes");
    expect(zugZiel(false, true, 3)).toBe("code");
  });
  it("Code-Fenster: ins Hauptfenster; beim letzten Reiter schließt sich das Fenster", () => {
    expect(zugZiel(true, true, 2)).toBe("haupt");
    expect(zugZiel(true, true, 1)).toBe("letzter");
    expect(zugZiel(true, true, 0)).toBe("letzter");
  });
});
