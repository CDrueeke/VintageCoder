// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { problemZeile } from "./problemtext";

describe("Meldung als Zeile", () => {
  it("Schweregrad, Code, Text, Datei und Zeile", () => {
    expect(problemZeile({ sev: "Warnung", code: "B169", text: "Lange Namen bleiben aus.", file: "main.bas", zeile: "Zeile 3" })).toBe("Warnung B169: Lange Namen bleiben aus. (main.bas, Zeile 3)");
  });
  it("ohne Code und ohne Zeile", () => {
    expect(problemZeile({ sev: "Fehler", text: "Datei fehlt", file: "x.asm" })).toBe("Fehler: Datei fehlt (x.asm)");
    expect(problemZeile({ sev: "Hinweis", code: "", text: "t", file: "a.bas", zeile: "" })).toBe("Hinweis: t (a.bas)");
  });
  it("englisch", () => {
    expect(problemZeile({ sev: "Error", code: "E101", text: "Unknown label", file: "a.asm", zeile: "line 7" })).toBe("Error E101: Unknown label (a.asm, line 7)");
  });
});
