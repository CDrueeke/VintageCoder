// SPDX-License-Identifier: GPL-3.0-or-later
// #59: Ein schreibgeschütztes Projekt wird beim Öffnen still angezeigt; die Meldung mit „Kopie anlegen …“ kommt erst beim Build oder bei der ersten Änderung,
// einmal je Projekt und Sitzung. Der Kern ist nachgestellt.
import { beforeAll, describe, expect, it, vi } from "vitest";

let readonly = true; const aufrufe: string[] = [];
vi.mock("./api", () => {
  class CoreError extends Error { constructor(public code: string, public args: Record<string, unknown> = {}) { super(code); } }
  const call = async (cmd: string, a?: Record<string, unknown>) => {
    aufrufe.push(cmd);
    if (cmd === "project_open") return { root: a!.path, pretty: "p", name: "Demo", systems: [], tree: [], readonly };
    if (cmd === "copy_dir") return "/home/x/VintageCoder";
    if (cmd === "copy_suggest") return "Demo-Kopie";
    if (cmd === "copy_check") return null;
    if (cmd === "copy_plan") return { files: 1, bytes: 1 };
    if (cmd === "newproj_info") return { systems: [] };
    if (cmd === "copy_run") { readonly = false; return { root: "/home/x/Demo-Kopie", files: 1, bytes: 1, skipped: [], turboDisk: false }; }
    return null;
  };
  return { call, callAny: call, CoreError, on: async () => () => {}, isTauri: () => false };
});
const speicher = new Map<string, string>();
vi.stubGlobal("localStorage", { getItem: (k: string) => speicher.get(k) ?? null, setItem: (k: string, v: string) => void speicher.set(k, v), removeItem: (k: string) => void speicher.delete(k) });

let S: typeof import("./state.svelte"); let R: typeof import("./rueckfrage.svelte"); let K: typeof import("./kopieren.svelte");
beforeAll(async () => { S = await import("./state.svelte"); R = await import("./rueckfrage.svelte"); K = await import("./kopieren.svelte"); });
const warte = (ms = 20) => new Promise((r) => setTimeout(r, ms));

describe("Schreibgeschütztes Projekt", () => {
  it("Öffnen allein meldet nichts; die erste Änderung fragt, „Kopie anlegen …“ öffnet den Kopier-Dialog", async () => {
    readonly = true;
    await S.openProject("/usr/share/vintagecoder/examples/c64/asm_block");
    await warte();
    expect(R.rf.open).toBe(false);
    const r = S.schreibschutzMelden();
    await warte();
    expect(R.rf.open).toBe(true);
    expect(R.rf.alt).toBeTruthy();
    R.antwort(true);
    expect(await r).toBe(false);
    await warte(50);
    expect(K.kop.open).toBe(true);
    expect(K.kop.src).toBe("/usr/share/vintagecoder/examples/c64/asm_block");
  });
  it("einmal je Projekt: danach keine Frage mehr", async () => {
    K.kop.open = false;
    expect(await S.schreibschutzMelden()).toBe(true);
    expect(R.rf.open).toBe(false);
  });
  it("„Nur ansehen“ lässt die Handlung laufen, „Abbrechen“ nicht", async () => {
    await S.openProject("/usr/share/b");
    const a = S.schreibschutzMelden(); await warte(); R.antwort("alt"); expect(await a).toBe(true);
    await S.openProject("/usr/share/c");
    const b = S.schreibschutzMelden(); await warte(); R.antwort(false); expect(await b).toBe(false);
    expect(K.kop.open).toBe(false);
  });
  it("Rückfrage ist nicht zerstörend: Bestätigung Primär statt rot; fragen() bleibt rot", async () => {
    readonly = true;
    await S.openProject("/usr/share/d");
    void S.schreibschutzMelden(); await warte();
    expect(R.rf.gefahr).toBe(false); R.antwort(false); await warte();
    void R.fragen("t", "x", "Endgültig löschen"); await warte();
    expect(R.rf.gefahr).toBe(true); R.antwort(false); await warte();
  });
  it("„Kopie anlegen …“ setzt den auslösenden Vorgang in der Kopie fort; „Nur ansehen“ und „Abbrechen“ nicht", async () => {
    readonly = true; let n = 0;
    await S.openProject("/usr/share/e");
    const r = S.schreibschutzMelden(() => { n++; }); await warte(); R.antwort(true); expect(await r).toBe(false); await warte(50);
    expect(K.kop.open).toBe(true); expect(n).toBe(0);
    await K.runCopy(); await warte(50);
    expect(n).toBe(1); expect(S.ui.project?.root).toBe("/home/x/Demo-Kopie");
    readonly = true;
    await S.openProject("/usr/share/f");
    const a = S.schreibschutzMelden(() => { n++; }); await warte(); R.antwort("alt"); await a;
    await S.openProject("/usr/share/g");
    const b = S.schreibschutzMelden(() => { n++; }); await warte(); R.antwort(false); await b;
    expect(n).toBe(1);
  });
  it("schreibbares Projekt: nie eine Frage", async () => {
    readonly = false;
    await S.openProject("/home/x/mein");
    expect(await S.schreibschutzMelden()).toBe(true);
    expect(R.rf.open).toBe(false);
  });
});
