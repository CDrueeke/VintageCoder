// SPDX-License-Identifier: GPL-3.0-or-later
// Anzeigezustand der Daten-Ansichten (E4): er reist beim Herauslösen mit und gilt nur im selben Projekt
import { beforeEach, describe, expect, it, vi } from "vitest";

const k = vi.hoisted(() => ({
  ui: { project: { root: "/p/a" } as { root: string } | null },
  hx: { rel: null as string | null, page: null as { page: number } | null, width: 16, sel: null as null | { a: number; b: number }, query: "", status: "x" },
  spk: { preset: undefined as string | undefined, filter: "all", info: null as { sel?: number } | null },
  rg: { projekt: "", system: "", chip: "", reg: "", vals: {}, order: [] as string[], art: "asm", variante: {}, zahlen: {}, kommentare: true, fremdeBits: true, namen: true, gesperrtErlauben: false, schatten: true, freischalten: true, quelle: {}, zuletzt: {}, ziel: {} } as Record<string, unknown>,
  seite: [] as number[], speicher: [] as (number | undefined)[], geladen: 0,
}));
vi.mock("./state.svelte", () => ({ ui: k.ui }));
vi.mock("./daten.svelte", () => ({ hx: k.hx, spk: k.spk, hexSeite: async (p: number) => { k.seite.push(p); }, loadHexFiles: async () => {}, loadSpeicher: async (s?: number) => { k.speicher.push(s); } }));
vi.mock("./register.svelte", () => ({ rg: k.rg, ladeRegister: async () => { k.geladen++; k.rg.vals = {}; } }));

const { ansichtAnschluss } = await import("./ansichten");
beforeEach(() => { k.ui.project = { root: "/p/a" }; Object.assign(k.hx, { rel: null, page: null, width: 16, sel: null, query: "" }); k.seite.length = 0; k.speicher.length = 0; k.geladen = 0; Object.assign(k.spk, { preset: undefined, filter: "all", info: null }); });

describe("Hex", () => {
  it("ohne geöffnete Datei gibt es nichts zu übergeben", () => { expect(ansichtAnschluss("hex").geben()).toBeNull(); });
  it("Datei, Seite, Breite, Auswahl und Suche ziehen mit und kommen im selben Projekt wieder an", async () => {
    Object.assign(k.hx, { rel: "build/a.prg", page: { page: 3 }, width: 8, sel: { a: 4, b: 9 }, query: "A9" });
    const s = ansichtAnschluss("hex").geben();
    expect(s).toEqual({ hex: { projekt: "/p/a", rel: "build/a.prg", page: 3, width: 8, sel: { a: 4, b: 9 }, query: "A9" } });
    Object.assign(k.hx, { rel: null, width: 16, sel: null, query: "" });
    await ansichtAnschluss("hex").nehmen(s);
    expect([k.hx.rel, k.hx.width, k.hx.sel, k.hx.query, k.seite]).toEqual(["build/a.prg", 8, { a: 4, b: 9 }, "A9", [3]]);
  });
  it("ein Stand aus einem anderen Projekt wird verworfen", async () => {
    await ansichtAnschluss("hex").nehmen({ hex: { projekt: "/p/b", rel: "x.prg", page: 0, width: 16, sel: null, query: "" } });
    expect([k.hx.rel, k.seite]).toEqual([null, []]);
  });
});

describe("Speicher", () => {
  it("Bankumschaltung, Filter und gewählte Seite ziehen mit", async () => {
    k.spk.preset = "alles-ram"; k.spk.filter = "rom"; k.spk.info = { sel: 12 };
    const s = ansichtAnschluss("speicher").geben();
    expect(s).toEqual({ speicher: { projekt: "/p/a", preset: "alles-ram", filter: "rom", sel: 12 } });
    k.spk.preset = undefined; k.spk.filter = "all";
    await ansichtAnschluss("speicher").nehmen(s);
    expect([k.spk.preset, k.spk.filter, k.speicher]).toEqual(["alles-ram", "rom", [12]]);
  });
  it("unbekannte Filter und fremde Projekte werden nicht übernommen", async () => {
    await ansichtAnschluss("speicher").nehmen({ speicher: { projekt: "/p/b", preset: "x", filter: "ram", sel: 1 } });
    expect([k.spk.preset, k.spk.filter, k.speicher]).toEqual([undefined, "all", []]);
    await ansichtAnschluss("speicher").nehmen({ speicher: { projekt: "/p/a", preset: null, filter: "irgendwas", sel: null } });
    expect([k.spk.filter, k.speicher]).toEqual(["all", [undefined]]);
  });
});

describe("Register", () => {
  it("lädt zuerst das Ziel und legt dann die bestimmten Bits und die Auswahl darüber", async () => {
    Object.assign(k.rg, { system: "c64", chip: "vic", reg: "vic.D020", vals: { "vic.D020": { mask: 15, value: 6 } }, order: ["vic.D020"], art: "basic" });
    const s = ansichtAnschluss("register").geben() as { register: Record<string, unknown> };
    expect(s.register.projekt).toBe("/p/a");
    Object.assign(k.rg, { vals: {}, order: [], chip: "", reg: "", art: "asm", system: "" });
    await ansichtAnschluss("register").nehmen(s);
    expect([k.geladen, k.rg.system, k.rg.chip, k.rg.reg, k.rg.order, k.rg.vals, k.rg.art, k.rg.projekt]).toEqual([1, "c64", "vic", "vic.D020", ["vic.D020"], { "vic.D020": { mask: 15, value: 6 } }, "basic", "/p/a"]);
  });
  it("der Stand ist eine Kopie: spätere Änderungen im Fenster verändern ihn nicht", () => {
    k.rg.order = ["a"]; const s = ansichtAnschluss("register").geben() as { register: { order: string[] } };
    (k.rg.order as string[]).push("b");
    expect(s.register.order).toEqual(["a"]);
  });
});
