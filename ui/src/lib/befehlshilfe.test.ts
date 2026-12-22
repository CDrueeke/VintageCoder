// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { BEFEHLSHILFE_STANDARD, BEFEHLSHILFEN, DIAGNOSE_MS, HILFE_MS, befehlshilfeAus, hilfeErlaubt, ruheMs } from "./befehlshilfe";

describe("Befehlshilfe", () => {
  it("Standard ist „Mit Alt / Option“; Unbekanntes und Leeres ergeben den Standard", () => {
    expect(BEFEHLSHILFE_STANDARD).toBe("alt");
    for (const v of [null, undefined, "", "x", "ALT"]) expect(befehlshilfeAus(v)).toBe("alt");
    for (const s of BEFEHLSHILFEN) expect(befehlshilfeAus(s)).toBe(s);
  });
  it("je Stufe: erscheint die Karte beim Darüberfahren?", () => {
    expect(hilfeErlaubt("alt", false)).toBe(false);
    expect(hilfeErlaubt("alt", true)).toBe(true);
    expect(hilfeErlaubt("verzoegert", false)).toBe(true);
    expect(hilfeErlaubt("sofort", false)).toBe(true);
    expect(hilfeErlaubt("off", false)).toBe(false);
    expect(hilfeErlaubt("off", true)).toBe(false);   // auch mit Taste nicht: nur der Befehl öffnet die Hilfe
  });
  it("Ruhezeiten: Fehlerkarte immer 350 ms, Hilfe nach Stufe (Verzögert 800, Sofort 350)", () => {
    expect(DIAGNOSE_MS).toBe(350);
    expect(HILFE_MS.verzoegert).toBe(800);
    expect(HILFE_MS.sofort).toBe(350);
    expect(ruheMs(true, false, "verzoegert")).toBe(350);   // Fehlerkarte ohne Hilfe: unabhängig von der Stufe
    expect(ruheMs(true, true, "verzoegert")).toBe(350);    // beides: die Fehlerkarte darf nicht warten
    expect(ruheMs(false, true, "verzoegert")).toBe(800);
    expect(ruheMs(false, true, "sofort")).toBe(350);
    expect(ruheMs(false, true, "alt")).toBeLessThan(350);
  });
});
