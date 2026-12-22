// SPDX-License-Identifier: GPL-3.0-or-later
// Speichern über eine außerhalb geänderte Datei: der Kern ist nachgestellt (Dateien im Speicher)
import { beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

const platte = new Map<string, string>(); const geschrieben: string[] = [];
vi.mock("./api", () => {
  class CoreError extends Error { constructor(public code: string, public args: Record<string, unknown> = {}) { super(code); } }
  const call = async (cmd: string, a: Record<string, never> & { rel?: string; rels?: string[]; text?: string }) => {
    if (cmd === "file_read") { const text = platte.get(a.rel!); if (text === undefined) throw new CoreError("datei-fehler"); return { rel: a.rel, text, eol: "lf", lang: "plain", bytes: 0, kodierung: "utf8" }; }
    if (cmd === "file_write") { platte.set(a.rel!, a.text!); geschrieben.push(a.rel!); return null; }
    if (cmd === "file_stats") return a.rels!.map((r) => (platte.has(r) ? [platte.get(r)!.length, 0] : null));
    return null;
  };
  return { call, callAny: call, CoreError, on: async () => () => {}, isTauri: () => false };
});
const speicher = new Map<string, string>();
vi.stubGlobal("localStorage", { getItem: (k: string) => speicher.get(k) ?? null, setItem: (k: string, v: string) => void speicher.set(k, v), removeItem: (k: string) => void speicher.delete(k) });

let E: typeof import("./editor.svelte"); let R: typeof import("./rueckfrage.svelte");
beforeAll(async () => { E = await import("./editor.svelte"); R = await import("./rueckfrage.svelte"); });

describe("Speichern nach Änderung von außen", () => {
  beforeEach(async () => { R.antwort(false); await new Promise((r) => setTimeout(r, 10)); E.resetEditor(); platte.clear(); geschrieben.length = 0; });
  async function offenUndGeaendert(): Promise<void> {
    platte.set("a.txt", "alt\n"); await E.openFile("a.txt");
    const st = E.stateOf("a.txt")!; E.onState("a.txt", st.update({ changes: { from: 0, insert: "meins " } }).state);
    platte.set("a.txt", "fremd\n");
  }
  it("überschreibt die fremde Fassung nicht ungefragt", async () => {
    await offenUndGeaendert();
    void E.saveTab("a.txt"); await new Promise((r) => setTimeout(r, 20));
    expect(platte.get("a.txt")).toBe("fremd\n");
    expect(geschrieben).toEqual([]);
  });
  const warte = async (): Promise<void> => { for (let i = 0; i < 50 && !R.rf.open; i++) await new Promise((r) => setTimeout(r, 2)); expect(R.rf.open).toBe(true); };
  it.each([
    [false, "fremd\n", false, true],
    ["alt", "fremd\n", true, false],
    [true, "meins alt\n", true, false],
  ] as const)("Antwort %s: Datei danach %j", async (ja, inhalt, ok, offen) => {
    await offenUndGeaendert();
    const p = E.saveTab("a.txt"); await warte(); R.antwort(ja);
    expect(await p).toBe(ok);
    expect(platte.get("a.txt")).toBe(inhalt);
    expect(E.ed.tabs[0]!.dirty).toBe(offen);
    if (ja === "alt") expect(E.textOf("a.txt")).toBe("fremd\n");
  });
  it("ohne Änderung von außen wird ohne Frage gespeichert, auch zweimal und nach Löschen", async () => {
    await offenUndGeaendert(); platte.set("a.txt", "alt\n");
    expect(await E.saveTab("a.txt")).toBe(true); expect(await E.saveTab("a.txt")).toBe(true);
    platte.delete("a.txt"); expect(await E.saveTab("a.txt")).toBe(true);
    expect(platte.get("a.txt")).toBe("meins alt\n"); expect(R.rf.open).toBe(false);
  });
  it("ein unveränderter Reiter übernimmt beim Speichern die fremde Fassung", async () => {
    platte.set("a.txt", "alt\n"); await E.openFile("a.txt"); platte.set("a.txt", "fremd\n");
    expect(await E.saveTab("a.txt")).toBe(true);
    expect(geschrieben).toEqual([]); expect(E.textOf("a.txt")).toBe("fremd\n");
  });
  it("„Alle speichern“ fragt je Datei und lässt abgebrochene ungespeichert", async () => {
    await offenUndGeaendert();
    platte.set("b.txt", "b\n"); await E.openFile("b.txt");
    E.onState("b.txt", E.stateOf("b.txt")!.update({ changes: { from: 0, insert: "neu " } }).state);
    const p = E.saveAll(); await warte(); R.antwort(false); await p;
    expect(platte.get("a.txt")).toBe("fremd\n"); expect(platte.get("b.txt")).toBe("neu b\n");
  });
});
