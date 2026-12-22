// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import type { ProjektStruktur } from "./api";
import { alleSchluessel, artVon, einpassen, graph, kantenPfad, nachbarn, wurzelSchluessel, wurzeln, zahlen, zeilen } from "./struktur";

const k = (von: string, nach: string, zeile: number, fehlt = false, zyklus = false) => ({ von, nach, zeile, fehlt, zyklus });
const s: ProjektStruktur = {
  programme: ["intro.asm", "main.asm"], main: "main.asm",
  dateien: [{ datei: "intro.asm", art: "quelle" }, { datei: "main.asm", art: "quelle" }, { datei: "hal.asm", art: "quelle" }, { datei: "lib/a.inc", art: "quelle" }, { datei: "lib/b.inc", art: "quelle" }, { datei: "held.vcsprite", art: "medium" }],
  kanten: [k("intro.asm", "hal.asm", 1), k("lib/a.inc", "lib/b.inc", 1, false, true), k("lib/b.inc", "lib/a.inc", 1, false, true),
    k("main.asm", "hal.asm", 2), k("main.asm", "lib/a.inc", 3), k("main.asm", "fehlt.inc", 4, true), k("main.asm", "held.vcsprite", 5)],
};
const i = { mainEffective: "main.asm", sources: [{ file: "main.asm" }, { file: "intro.asm" }] };

describe("struktur", () => {
  it("Zustände und Wurzeln: Start-Programm zuerst", () => {
    expect(wurzeln(s, i)).toEqual(["main.asm", "intro.asm"]);
    expect(artVon("main.asm", s, i)).toBe("start"); expect(artVon("intro.asm", s, i)).toBe("prg");
    expect(artVon("hal.asm", s, i)).toBe("inc"); expect(artVon("held.vcsprite", s, i)).toBe("medium");
  });
  it("Zeilen: zugeklappt nur Programme, aufgeklappt Include-Beziehungen mit Zeile, Fehlendes, Medium und Zyklus", () => {
    expect(zeilen(s, i, new Set()).map((z) => z.datei)).toEqual(["main.asm", "intro.asm"]);
    const z = zeilen(s, i, alleSchluessel(s, i));
    expect(z.map((r) => `${r.tiefe}:${r.datei}:${r.art}${r.zyklus ? ":zyklus" : ""}`)).toEqual([
      "0:main.asm:start", "1:hal.asm:inc", "1:lib/a.inc:inc", "2:lib/b.inc:inc", "3:lib/a.inc:inc:zyklus", "1:fehlt.inc:missing", "1:held.vcsprite:medium",
      "0:intro.asm:prg", "1:hal.asm:inc"]);
    expect(z[0]!.hatKinder && z[0]!.offen).toBe(true);
    expect(z.find((r) => r.datei === "fehlt.inc")!.zeile).toBe(4);
    expect(z.find((r) => r.zyklus)!.hatKinder).toBe(false);
  });
  it("Wurzeln aufgeklappt: nur Programme mit Includes", () => {
    expect([...wurzelSchluessel(s, i)].sort()).toEqual(["intro.asm", "main.asm"]);
    expect(zeilen(s, i, wurzelSchluessel(s, i)).length).toBe(2 + 4 + 1);
  });
  it("selbst eingebundene Datei endet nach einer Ebene", () => {
    const t: ProjektStruktur = { programme: ["a.asm"], main: "a.asm", dateien: [{ datei: "a.asm", art: "quelle" }], kanten: [k("a.asm", "a.asm", 1, false, true)] };
    const z = zeilen(t, null, alleSchluessel(t, null));
    expect(z.map((r) => r.zyklus)).toEqual([false, true]);
  });
  it("Nachbarn und Zahlen", () => {
    expect(nachbarn(s, "hal.asm").eingebundenVon.map((x) => x.von)).toEqual(["intro.asm", "main.asm"]);
    expect(nachbarn(s, "main.asm").bindetEin.length).toBe(4);
    expect(zahlen(s, i)).toEqual({ programme: 2, eingebunden: 4, fehlend: 1, zyklen: 2 });
  });
  it("Graph: Spalten nach Tiefe, fehlende Datei als Knoten, nicht aktive extra, nichts überlappt", () => {
    const g = graph(s, i, (a) => a.toUpperCase(), ["old/test.asm"]);
    const sp = (d: string) => g.knoten.find((n) => n.id === d)!.spalte;
    expect(sp("main.asm")).toBe(0); expect(sp("intro.asm")).toBe(0); expect(sp("hal.asm")).toBe(1); expect(sp("lib/a.inc")).toBe(1); expect(sp("lib/b.inc")).toBe(2);
    expect(g.knoten.find((n) => n.id === "!fehlt.inc")!.art).toBe("missing"); expect(g.knoten.find((n) => n.id === "old/test.asm")!.art).toBe("off");
    for (const a of g.knoten) { expect(a.x).toBeGreaterThanOrEqual(0); expect(a.x + a.w).toBeLessThanOrEqual(g.breite); expect(a.y + a.h).toBeLessThanOrEqual(g.hoehe);
      for (const b of g.knoten) if (a !== b && a.spalte === b.spalte) expect(a.y + a.h <= b.y || b.y + b.h <= a.y).toBe(true); }
    expect(g.kanten.length).toBe(s.kanten.length);
    for (const e of g.kanten) { const a = g.knoten.find((n) => n.id === e.von)!, b = g.knoten.find((n) => n.id === e.nach)!; expect(kantenPfad(a, b)).toMatch(/^M/); }
  });
  it("Einpassen: Mitte, höchstens 1,5-fach", () => {
    const g = graph(s, i, (a) => a);
    const e = einpassen(g, 4000, 3000); expect(e.zoom).toBe(1.5);
    const f = einpassen(g, 200, 100); expect(f.zoom).toBeLessThan(1); expect(f.zoom).toBeGreaterThanOrEqual(0.2);
  });
});
