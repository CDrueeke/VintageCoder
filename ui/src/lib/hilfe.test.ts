// SPDX-License-Identifier: GPL-3.0-or-later
// Zuletzt gelesenes Hilfethema: über einen Neustart gemerkt, unbekanntes Thema fällt still auf die Vorgabe zurück
import { beforeEach, describe, expect, it, vi } from "vitest";

const speicher = new Map<string, string>();
vi.stubGlobal("localStorage", { getItem: (k: string) => speicher.get(k) ?? null, setItem: (k: string, v: string) => void speicher.set(k, v), removeItem: (k: string) => void speicher.delete(k) });
const themen = new Set(["debugger", "registers"]);
vi.mock("./api", () => ({
  call: vi.fn(async (cmd: string, a?: { key: string }) => (cmd === "help_open" && a && themen.has(a.key) ? { id: a.key, title: a.key, markdown: "#" } : cmd === "help_open" ? null : { topics: [] })),
  CoreError: class extends Error {},
}));
vi.mock("./state.svelte", () => ({ fail: vi.fn(), ui: {} }));
vi.mock("./i18n.svelte", () => ({ onLangChange: () => {}, currentLang: () => "de" }));

const { hp, thema, letztesThema, hilfeOeffnen, hilfeWirt } = await import("./hilfe.svelte");

beforeEach(() => { speicher.clear(); themen.add("registers"); hp.doc = null; hp.nichts = ""; hp.verlauf = []; });

describe("zuletzt gelesenes Thema", () => {
  it("kommt nach einem Neustart wieder", async () => {
    await thema("registers");
    hp.doc = null;
    await letztesThema();
    expect(hp.doc).toMatchObject({ id: "registers" });
  });
  it("gibt es nicht mehr: Vorgabe, keine Meldung", async () => {
    await thema("registers");
    hp.doc = null; themen.delete("registers");
    await letztesThema();
    expect(hp.doc).toBeNull();
    expect(hp.nichts).toBe("");
  });
  it("nicht gefundene Wörter werden nicht gemerkt", async () => {
    await thema("debugger");
    await thema("gibtesnicht");
    hp.doc = null;
    await letztesThema();
    expect(hp.doc).toMatchObject({ id: "debugger" });
  });
});

describe("Hilfe im eigenen Fenster (dev#156)", () => {
  it("F1 auf einem Wort reicht „ohne Fokus“ an das Fenster, die Hilfe ohne Wort nicht", async () => {
    const woanders = vi.fn(async () => true);
    hilfeWirt.woanders = woanders;
    await hilfeOeffnen("lda", true);
    await hilfeOeffnen();
    expect(woanders.mock.calls).toEqual([["lda", true], [undefined, false]]);
    hilfeWirt.woanders = null;
  });
});
