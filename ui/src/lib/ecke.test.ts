// SPDX-License-Identifier: GPL-3.0-or-later
// Die erwarteten Werte sind kodiert wie der Inhalt (tools/ecke.py).
import { afterEach, describe, expect, it, vi } from "vitest";
import { render } from "svelte/server";
import Zeichnung from "./components/Ecke.svelte";
import zeichnung from "./components/Ecke.svelte?raw";
import editor from "./components/CodeEditor.svelte?raw";
import { auspacken, beobachteTag, beobachteUeber, bisMitternacht, datumKurz, eintragAm, inhalt, stichtag } from "./ecke";

const PRUEF = `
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
`;

interface Pruefung { eintraege: number; tage: [number, number, number, number | null][]; jahre: [number, number[]][]; stichtage: [number, number, number][] }
const p = auspacken<Pruefung>(PRUEF);
const am = (j: number, m: number, t: number, h = 12) => eintragAm(new Date(j, m - 1, t, h));

describe("Auswahl nach Datum", () => {
  it("Prüftage samt Nachbartagen, Jahreswechsel und Schaltjahren", () => {
    expect(p.tage.length).toBeGreaterThan(50);
    for (const [j, m, t, soll] of p.tage) for (const stunde of [0, 23]) expect(am(j, m, t, stunde), `${j}-${m}-${t} ${stunde} Uhr`).toBe(soll);
  });
  it("in jedem Jahr genau die erwartete Zahl von Tagen je Eintrag, sonst nichts", () => {
    for (const [jahr, soll] of p.jahre) {
      const zahl = new Array<number>(soll.length).fill(0);
      for (let d = new Date(jahr, 0, 1, 12); d.getFullYear() === jahr; d.setDate(d.getDate() + 1)) { const i = eintragAm(d); if (i !== null) zahl[i]!++; }
      expect(zahl, String(jahr)).toEqual(soll);
    }
  });
  it("berechneter Stichtag nach bekannten Terminen", () => {
    for (const [j, monat, tag] of p.stichtage) expect(stichtag(j), String(j)).toEqual({ monat, tag });
  });
  it("Datum in der Sprache der Oberfläche", () => {
    expect(datumKurz(new Date(2027, 0, 5), "de")).toBe("5. Januar");
    expect(datumKurz(new Date(2027, 0, 5), "en")).toBe("January 5");
  });
  it("jeder Eintrag hat Zeichnung, Name und Zeile auf Deutsch und Englisch", () => {
    const { e, f } = inhalt();
    expect(e.length).toBe(p.eintraege);
    for (const x of e) {
      expect(f[x.f]!.length).toBeGreaterThan(0);
      for (const text of [...x.de, ...x.en]) expect(text.length).toBeGreaterThan(0);
    }
  });
});

describe("kein Einfluss", () => {
  afterEach(() => vi.useRealTimers());
  const ziel = () => { const hoert = new Map<string, (e?: any) => void>(); return { hoert, addEventListener: (t: string, f: (e?: any) => void) => void hoert.set(t, f), removeEventListener: (t: string) => void hoert.delete(t) }; };

  it("Fehler in Uhr, Datum oder Inhalt ergeben „nichts“, nie eine Ausnahme oder enge Schleife", () => {
    expect(eintragAm(new Date(Number.NaN))).toBeNull();
    expect(eintragAm(null as unknown as Date)).toBeNull();
    expect(eintragAm(new Date(2027, 5, 10), () => { throw new Error("Inhalt kaputt"); })).toBeNull();
    expect(bisMitternacht(new Date(Number.NaN))).toBe(3_600_000);
    const gemeldet: (number | null)[] = [];
    expect(() => beobachteTag((n) => gemeldet.push(n), ziel(), ziel(), () => { throw new Error("Uhr kaputt"); })()).not.toThrow();
    expect(gemeldet).toEqual([null]);
  });
  it("eine einzige Zeitschaltung bis Mitternacht, sonst nur Fokus und Sichtbarkeit; Beenden räumt alles ab", () => {
    const [j, m, t, soll] = p.tage.find((x, i) => x[3] !== null && p.tage[i - 1]?.[3] === null)!;
    vi.useFakeTimers(); vi.setSystemTime(new Date(j, m - 1, t - 1, 23, 59, 0));
    const f = ziel(), d = ziel(), gemeldet: (number | null)[] = [];
    const ende = beobachteTag((n) => gemeldet.push(n), f, d);
    expect([...f.hoert.keys(), ...d.hoert.keys()]).toEqual(["focus", "visibilitychange"]);   // keine Tastatur, keine Maus, kein Scrollen
    expect(vi.getTimerCount()).toBe(1);
    vi.advanceTimersByTime(59_000); expect(gemeldet).toEqual([null]);
    vi.advanceTimersByTime(2_000); expect(gemeldet).toEqual([null, soll]);
    f.hoert.get("focus")!(); expect(vi.getTimerCount()).toBe(1);
    ende(); expect([vi.getTimerCount(), f.hoert.size, d.hoert.size]).toEqual([0, 0, 0]);
  });
  it("Zeit bis Mitternacht", () => {
    expect(bisMitternacht(new Date(2027, 5, 10, 23, 0, 0))).toBe(3601_000);
    expect(bisMitternacht(new Date(2027, 5, 10, 12, 0, 0))).toBe(12 * 3600_000 + 1000);
  });
  it("die Zeichnung ist für Screenreader ausgeblendet und hat weder Fokus noch Text noch Ereignisse", () => {
    for (let nr = 0; nr < inhalt().e.length; nr++) {
      const html = render(Zeichnung, { props: { nr } }).body;
      expect(html).toContain('aria-hidden="true"'); expect(html).toContain('focusable="false"'); expect(html).toContain("<path");
      expect(html).not.toMatch(/tabindex|<title|<text|role=|\son[a-z]+=/);
    }
    expect(zeichnung).not.toContain("@html");
  });
  it("die Maus geht durch die Zeichnung hindurch: Überfahren wird nur beobachtet, nie mit gedrückter Taste oder unter Kärtchen", () => {
    const flaeche = ziel(), log: string[] = [];
    const ende = beobachteUeber(flaeche, () => ({ left: 100, right: 120, top: 200, bottom: 230 }), () => log.push("ein"), () => log.push("aus"));
    expect([...flaeche.hoert.keys()]).toEqual(["pointermove", "pointerleave", "pointerdown"]);   // kein Mausrad, keine Tastatur, kein Klick
    const zeige = (x: number, y: number, buttons = 0, target: unknown = null) => flaeche.hoert.get("pointermove")!({ clientX: x, clientY: y, buttons, target });
    zeige(10, 10); zeige(110, 210); zeige(111, 211); expect(log).toEqual(["ein"]);
    zeige(130, 210); expect(log).toEqual(["ein", "aus"]);
    zeige(110, 210, 1); zeige(110, 210, 0, { closest: () => ({}) }); expect(log).toEqual(["ein", "aus"]);
    zeige(110, 210); flaeche.hoert.get("pointerdown")!(); expect(log).toEqual(["ein", "aus", "ein", "aus"]);
    ende(); expect(flaeche.hoert.size).toBe(0);
  });
  it("Stil: außerhalb des Flusses, ohne Zeiger-Ereignisse, ohne Stapelkontext", () => {
    const stil = /\.ecke \{([^}]*)\}/.exec(zeichnung)![1]!;
    for (const regel of ["position: absolute", "pointer-events: none", "user-select: none"]) expect(stil).toContain(regel);
    expect(stil).not.toMatch(/z-index|transform|filter|opacity|isolation|will-change|animation|transition|contain/);
  });
  it("am Editor selbst ändert sich nichts; an allen anderen Tagen gibt es gar kein Element", () => {
    expect(editor).toContain("{#if ecke !== null && tab && !preview}<Ecke nr={ecke} />{/if}");
    expect(editor).toContain('<div class="cmhost" class:weg={preview} bind:this={host}></div>');
    expect(editor.slice(editor.indexOf("<style>"))).not.toMatch(/ecke/i);
  });
});
