// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { datumText, elternOrdner, uhrText } from "./projektfmt";

describe("projektfmt", () => {
  const ms = new Date(2026, 3, 12, 12, 56, 7).getTime();
  it("Datum und Uhrzeit nach Sprache", () => {
    expect(datumText(ms, "de")).toBe("12.04.2026");
    expect(datumText(ms, "en")).toBe("12 Apr 2026");
    expect(uhrText(ms, false, "de")).toBe("12:56");
    expect(uhrText(ms, true, "en")).toBe("12:56:07");
  });
  it("Elternordner (Projektbaum klappt nur diese beim Wechsel der Auswahl auf)", () => {
    expect(elternOrdner("a/b/c.txt")).toEqual(["a", "a/b"]);
    expect(elternOrdner("c.txt")).toEqual([]);
  });
});
