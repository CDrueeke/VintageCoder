// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { kontextFremd } from "./kontextwache";

describe("kontextFremd", () => {
  it("ein Kontext ohne Projekt und ohne Schließen wird ignoriert, wenn das Fenster ein Projekt hat", () => {
    expect(kontextFremd({ project: false, projekt: null }, true)).toBe(true);
  });
  it("das Schließen des Projekts im Hauptfenster leert das Fenster weiter", () => {
    expect(kontextFremd({ project: false, projekt: null, projektEnde: true }, true)).toBe(false);
  });
  it("ein Kontext mit Projekt (auch ein anderes) wird übernommen", () => {
    expect(kontextFremd({ project: true, projekt: { root: "/x" } }, true)).toBe(false);
  });
  it("ohne eigenes Projekt gibt es nichts zu schützen", () => {
    expect(kontextFremd({ project: false, projekt: null }, false)).toBe(false);
  });
});
