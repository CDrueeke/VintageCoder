// SPDX-License-Identifier: GPL-3.0-or-later
// Umzug eines Reiters zwischen Hauptfenster und Code-Fenster (dev#116, E3a): Paket schnüren, über JSON schicken, im Ziel wieder aufbauen.
// Beide Fenster sind hier derselbe Editor: erst geht der Reiter weg, dann kommt er aus dem Paket zurück.
import { beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { undo, undoDepth } from "@codemirror/commands";
import type { Transaction } from "@codemirror/state";

const platte = new Map<string, string>(); const aufrufe: string[] = [];
vi.mock("./api", () => {
  class CoreError extends Error { constructor(public code: string, public args: Record<string, unknown> = {}) { super(code); } }
  const call = async (cmd: string, a: Record<string, never> & { rel?: string; rels?: string[] }) => {
    aufrufe.push(cmd);
    if (cmd === "file_read") { const text = platte.get(a.rel!); if (text === undefined) throw new CoreError("datei-fehler"); return { rel: a.rel, text, eol: "lf", lang: "asm", bytes: 0, kodierung: "utf8" }; }
    if (cmd === "build_cycles") return [];
    if (cmd === "file_stats") return a.rels!.map((r) => (platte.has(r) ? [platte.get(r)!.length, 0] : null));
    return null;
  };
  return { call, callAny: call, CoreError, on: async () => () => {}, isTauri: () => false };
});
vi.stubGlobal("localStorage", { getItem: () => null, setItem: () => {}, removeItem: () => {} });

let E: typeof import("./editor.svelte"); let C: typeof import("./cm");
beforeAll(async () => { E = await import("./editor.svelte"); C = await import("./cm"); });
beforeEach(() => { E.resetEditor(); platte.clear(); aufrufe.length = 0; });

const schreib = (rel: string, from: number, insert: string) => E.onState(rel, E.stateOf(rel)!.update({ changes: { from, insert }, userEvent: "input.type" }).state);
const ueberJson = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;

describe("Reiter-Umzug", () => {
  it("nimmt Text, Rückgängig-Verlauf, Marken und den Zustand „ungespeichert“ mit", async () => {
    platte.set("a.asm", "start:\n\tlda #1\n\trts\n"); await E.openFile("a.asm");
    E.setMarkers("a.asm", [2], [3]);
    schreib("a.asm", 0, "; Kopf\n"); schreib("a.asm", 0, "; zwei\n");
    expect(E.ed.tabs[0]!.dirty).toBe(true);
    const paket = ueberJson(E.reiterPaket("a.asm")!);
    expect(paket.gespeichert).toBe("start:\n\tlda #1\n\trts\n");
    expect(paket.marken).toEqual({ breakpoints: [4], bookmarks: [5] });
    E.reiterVergessen("a.asm");
    expect(E.reiterDa("a.asm")).toBe(false); expect(E.stateOf("a.asm")).toBeUndefined();
    expect(aufrufe).not.toContain("doc_close");   // der Sprachdienst gehört jetzt dem anderen Fenster
    expect(E.reiterAufnehmen(paket)).toBe("a.asm");
    const st = E.stateOf("a.asm")!;
    expect(st.doc.toString()).toBe("; zwei\n; Kopf\nstart:\n\tlda #1\n\trts\n");
    expect(E.markersOf("a.asm")).toEqual({ breakpoints: [4], bookmarks: [5] });
    expect(E.ed.tabs[0]!.dirty).toBe(true);
    expect(undoDepth(st)).toBeGreaterThan(0);
    // Rückgängig bis zum gespeicherten Stand: der Reiter gilt wieder als gespeichert
    let s = st; for (let i = 0; i < 4 && undoDepth(s) > 0; i++) undo({ state: s, dispatch: (tr: Transaction) => { s = tr.state; } });
    E.onState("a.asm", s);
    expect(s.doc.toString()).toBe("start:\n\tlda #1\n\trts\n"); expect(E.ed.tabs[0]!.dirty).toBe(false);
  });
  it("ein gespeicherter Reiter bleibt gespeichert, ein zweites Paket derselben Datei legt keinen zweiten Reiter an", async () => {
    platte.set("b.asm", "nop\n"); await E.openFile("b.asm");
    const paket = ueberJson(E.reiterPaket("b.asm")!); expect(paket.gespeichert).toBeNull(); expect(paket.dirty).toBe(false);
    E.reiterVergessen("b.asm"); E.reiterAufnehmen(paket); E.reiterAufnehmen(paket);
    expect(E.ed.tabs.filter((x) => x.rel === "b.asm")).toHaveLength(1);
    expect(E.ed.tabs[0]!.dirty).toBe(false);
  });
  it("ein unbenannter Reiter bekommt im Ziel eine eigene Nummer und behält Titel und Inhalt", () => {
    E.newScratch(false); const rel = E.ed.active!; schreib(rel, 0, "; Notiz");
    const paket = ueberJson(E.reiterPaket(rel)!); expect(paket.scratch).toBe("text");
    E.newScratch(false);   // im Ziel gibt es schon einen unbenannten Reiter
    const neu = E.reiterAufnehmen(paket)!;
    expect(neu).not.toBe(rel); expect(E.stateOf(neu)!.doc.toString()).toBe("; Notiz"); expect(E.ed.tabs.find((x) => x.rel === neu)!.title).toBe(paket.title);
  });
  it("Systembibliothek und erzeugte Dateien ziehen nicht um", () => {
    expect(E.reiterPaket("<system/x.asm>")).toBeNull(); expect(E.reiterPaket("fehlt.asm")).toBeNull();
  });
  it("Marken des anderen Fensters zählen für den Debugger, solange die Datei nicht hier offen ist", () => {
    E.fremdeMarkenSetzen("c.asm", { breakpoints: [3], bookmarks: [7] });
    expect(E.alleHaltepunkte()["c.asm"]).toEqual([3]); expect(E.alleLesezeichen()["c.asm"]).toEqual([7]);
    E.fremdeMarkenSetzen("c.asm", null); expect(E.alleHaltepunkte()["c.asm"]).toBeUndefined();
    void C;
  });
});
