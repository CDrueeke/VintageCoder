// SPDX-License-Identifier: GPL-3.0-or-later
// Herauslösen und Zurückholen schnell hintereinander (Seite des Hauptfensters): ein Auftrag je Umzug, und erst nach der Übernahme wieder heraus
import { beforeEach, describe, expect, it, vi } from "vitest";

const k = vi.hoisted(() => ({
  aufrufe: [] as { cmd: string; args: any }[],
  horcher: new Map<string, (p: unknown) => void>(),
  sprites: { id: null as number | null },
  hilfeFertig: [] as (() => void)[],
  genommen: [] as { art: string; stand: unknown }[],
  ui: { extra: null as string | null, mode: "grafik", sub: { grafik: "sprites" }, editorsOff: new Set<string>(), project: null },
}));
vi.mock("./api", () => ({
  call: vi.fn(async (cmd: string, args?: unknown) => { k.aufrufe.push({ cmd, args }); return cmd === "fenster_liste" ? [] : null; }),
  on: vi.fn(async (name: string, f: (p: unknown) => void) => void k.horcher.set(name, f)),
}));
vi.mock("./editoren", () => ({
  anschluss: () => ({
    mode: "grafik", sub: "sprites",
    docId: () => k.sprites.id,
    offen: () => (k.sprites.id === null ? null : { rel: "a.vcsprite", dirty: true }),
    unterwegs: () => false, ansicht: () => ({}), ansichtSetzen: () => {},
    uebernehmen: async (id: number) => { await new Promise((r) => setTimeout(r, 30)); k.sprites.id = id; },
    abgeben: () => { k.sprites.id = null; },
  }),
}));
vi.mock("./state.svelte", () => ({ ui: k.ui, fail: vi.fn(), toast: vi.fn(), setMode: vi.fn(), setSub: vi.fn() }));
vi.mock("./i18n.svelte", () => ({ t: (s: string) => s }));
vi.mock("./hilfe.svelte", () => ({ hilfeStand: () => ({}), hilfeStandSetzen: () => new Promise<void>((r) => k.hilfeFertig.push(r)), hilfeWirt: { ziel: () => "" } }));
vi.mock("./hilfe-haupt", () => ({ reiterSprache: () => "asm" }));
vi.mock("./settings.svelte", () => ({ cfg: {} }));
vi.mock("./export.svelte", () => ({ quelltext: { reiter: () => [] } }));
vi.mock("./fensterwirt", () => ({ fensterWirt: {}, loesbar: (a?: string) => !!a && !["hex", "speicher", "register"].includes(a), istAnsicht: (a?: string) => ["hex", "speicher", "register"].includes(a ?? "") }));
vi.mock("./ansichten", () => ({ ansichtAnschluss: (art: string) => ({ geben: () => ({ [art]: { projekt: "", gegeben: true } }), nehmen: async (stand: unknown) => { k.genommen.push({ art, stand }); } }) }));
vi.mock("./sprite.svelte", () => ({ sp: {} }));
vi.mock("./palette.svelte", () => ({ pal: {} }));
vi.mock("./kachel.svelte", () => ({ kc: {} }));
vi.mock("./karten.svelte", () => ({ kt: {} }));
vi.mock("./bildschirm.svelte", () => ({ bs: {} }));
vi.mock("./tracker.svelte", () => ({ tk: {} }));
vi.mock("./disk.svelte", () => ({ dk: {} }));
vi.mock("./editor.svelte", () => ({ ed: { active: null, tabs: [] } }));
vi.mock("./textfenster.svelte", () => ({ aktivenUmziehen: async () => {}, codeUngespeichert: async () => [], fragenAnderes: async () => null, tf: { offen: false, fremd: [] }, besitzLesen: async () => {} }));

const { herausloesen, startFenster, zf } = await import("./fenster-haupt.svelte");
await startFenster();
const zustand = (p: unknown) => k.horcher.get("fenster:zustand")!(p);
const oeffnen = () => k.aufrufe.filter((a) => a.cmd === "fenster_oeffnen");

beforeEach(() => { k.aufrufe.length = 0; zf.offen = []; zf.unterwegs = []; k.sprites.id = null; k.ui.extra = null; k.hilfeFertig.length = 0; });

describe("schnell hintereinander", () => {
  it("Doppelklick: ein Auftrag zum Öffnen", async () => {
    k.ui.extra = "help";
    await Promise.all([herausloesen("hilfe"), herausloesen("hilfe")]);
    expect(oeffnen()).toHaveLength(1);
  });
  it("sofort wieder heraus, solange das Hauptfenster noch übernimmt: das Dokument zieht mit", async () => {
    zf.offen = ["sprites"];
    zustand({ art: "sprites", offen: false, doc: 5, zeigen: true });
    await herausloesen("sprites");
    expect(oeffnen().map((a) => a.args.stand.docId)).toEqual([5]);
  });
  it("Hilfe sofort wieder heraus: der verspätete Rückweg zeigt sie nicht zusätzlich im Hauptfenster", async () => {
    zf.offen = ["hilfe"];
    zustand({ art: "hilfe", offen: false, zeigen: true });
    await herausloesen("hilfe");
    k.hilfeFertig.forEach((f) => f());
    await new Promise((r) => setTimeout(r, 0));
    expect(k.ui.extra).toBeNull();
  });
});

describe("Daten-Ansichten (E4)", () => {
  it("Herauslösen gibt den Anzeigezustand mit, ohne Dokument", async () => {
    await herausloesen("hex");
    expect(oeffnen().map((a) => [a.args.art, a.args.stand])).toEqual([["hex", { hex: { projekt: "", gegeben: true } }]]);
  });
  it("eine Datei beim Wiederöffnen (Hex) geht dem Stand vor", async () => {
    await herausloesen("hex", false, { rel: "build/a.prg" });
    expect(oeffnen()[0]!.args.stand.hex.rel).toBe("build/a.prg");
  });
  it("Rückkehr: das Hauptfenster übernimmt den Stand, die Ansicht erscheint nur auf ausdrücklichen Wunsch", async () => {
    zf.offen = ["speicher"]; k.genommen.length = 0;
    zustand({ art: "speicher", offen: false, stand: { speicher: { filter: "ram" } }, zeigen: false });
    await new Promise((r) => setTimeout(r, 20));
    expect(k.genommen).toEqual([{ art: "speicher", stand: { speicher: { filter: "ram" } } }]);
    expect(zf.offen).toEqual([]);
  });
  it("Öffnen meldet die Art als offen, ohne dem Hauptfenster etwas abzunehmen", () => {
    zf.offen = []; zustand({ art: "register", offen: true, doc: null });
    expect(zf.offen).toEqual(["register"]);
  });
});
