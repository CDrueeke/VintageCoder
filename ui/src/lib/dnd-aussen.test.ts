// SPDX-License-Identifier: GPL-3.0-or-later
// Zeigerablauf von `dragSource` mit den Haken `aussen`/`losAussen` (E3b): innen ordnen, außen (> 8 px) loslassen, Esc, Rückkehr ins Fenster, nur Client-Koordinaten.
import { beforeEach, describe, expect, it, vi } from "vitest";

type L = (e: any) => void;
class Ziel { l = new Map<string, L[]>(); erfasst: number | null = null;
  addEventListener(t: string, f: L) { this.l.set(t, [...(this.l.get(t) ?? []), f]); }
  removeEventListener(t: string, f: L) { this.l.set(t, (this.l.get(t) ?? []).filter((x) => x !== f)); }
  senden(t: string, e: any) { for (const f of [...(this.l.get(t) ?? [])]) f(e); }
  setPointerCapture(id: number) { this.erfasst = id; } releasePointerCapture() { this.erfasst = null; } hasPointerCapture() { return this.erfasst !== null; } }
const doc = new Ziel() as Ziel & Record<string, unknown>;
Object.assign(doc, { documentElement: { getBoundingClientRect: () => ({ width: 900, height: 600 }) }, body: { classList: { add() {}, remove() {} } }, elementFromPoint: () => null });
vi.stubGlobal("document", doc);
vi.stubGlobal("setTimeout", (f: () => void) => { void f; return 0; });
const { dragSource, dnd } = await import("./dnd.svelte");

const maus = (x: number, y: number, extra: object = {}) => ({ clientX: x, clientY: y, button: 0, pointerId: 1, target: { closest: () => null }, ...extra });
let knoten: Ziel; let ereignisse: string[]; let los: number;
function anlegen(mitAussen = true) {
  knoten = new Ziel(); ereignisse = []; los = 0;
  dragSource(knoten as unknown as HTMLElement, () => ({ kind: "tab", id: "a.asm", onstart: () => ereignisse.push("start"), onend: () => ereignisse.push("ende"),
    ...(mitAussen ? { aussen: (a: boolean) => ereignisse.push(a ? "aussen" : "innen"), losAussen: () => { los++; } } : {}) }));
}
const down = () => knoten.senden("pointerdown", maus(50, 20));
const move = (x: number, y: number) => doc.senden("pointermove", maus(x, y));
const up = (x = 0, y = 0) => doc.senden("pointerup", maus(x, y));
beforeEach(() => { doc.l.clear(); });

describe("dragSource mit Außen-Haken", () => {
  it("beginnt erst nach 6 px und erfasst den Zeiger", () => {
    anlegen(); down(); move(54, 20); expect(dnd.active).toBe(false); move(57, 20); expect(dnd.active).toBe(true); expect(knoten.erfasst).toBe(1); up(57, 20);
  });
  it("innerhalb losgelassen: kein losAussen", () => {
    anlegen(); down(); move(200, 20); up(200, 20); expect(los).toBe(0); expect(ereignisse).toEqual(["start", "ende"]); expect(knoten.erfasst).toBeNull();
  });
  it("innerhalb des 8-px-Randes zählt noch als innen", () => {
    anlegen(); down(); move(900 + 8, 20); expect(ereignisse).toEqual(["start"]); up(908, 20); expect(los).toBe(0);
  });
  it("mehr als 8 px außerhalb: Zustand außen; Loslassen dort ruft losAussen genau einmal", () => {
    anlegen(); down(); move(300, 20); move(912, 20); expect(ereignisse).toEqual(["start", "aussen"]); up(912, 20);
    expect(los).toBe(1); expect(ereignisse).toEqual(["start", "aussen", "innen", "ende"]);
  });
  it("oben, links und unten außerhalb gelten ebenso", () => {
    for (const [x, y] of [[100, -9], [-9, 100], [100, 609]] as [number, number][]) { anlegen(); down(); move(x, y); expect(ereignisse).toContain("aussen"); up(x, y); expect(los).toBe(1); }
  });
  it("zurück ins Fenster und dort loslassen: kein losAussen", () => {
    anlegen(); down(); move(950, 20); move(400, 20); expect(ereignisse).toEqual(["start", "aussen", "innen"]); up(400, 20); expect(los).toBe(0);
  });
  it("Esc bricht ab, auch außerhalb: kein losAussen, Erfassung frei, Esc wird verschluckt", () => {
    anlegen(); down(); move(950, 20); const esc = { key: "Escape", stopped: false, preventDefault() {}, stopPropagation() { this.stopped = true; } };
    doc.senden("keydown", esc); expect(esc.stopped).toBe(true); expect(los).toBe(0); expect(dnd.active).toBe(false); expect(knoten.erfasst).toBeNull(); expect(ereignisse[ereignisse.length - 1]).toBe("ende");
    up(950, 20); expect(los).toBe(0);
  });
  it("pointercancel zählt als Abbruch", () => {
    anlegen(); down(); move(950, 20); doc.senden("pointercancel", maus(950, 20)); expect(los).toBe(0); expect(dnd.active).toBe(false);
  });
  it("Esc ohne begonnenes Ziehen wird nicht verschluckt", () => {
    anlegen(); down(); const esc = { key: "Escape", stopped: false, preventDefault() {}, stopPropagation() { this.stopped = true; } };
    doc.senden("keydown", esc); expect(esc.stopped).toBe(false);
  });
  it("ohne Haken (andere Quellen) ändert sich nichts: keine Erfassung, kein Außen", () => {
    anlegen(false); down(); move(950, 20); expect(knoten.erfasst).toBeNull(); expect(ereignisse).toEqual(["start"]); up(950, 20); expect(los).toBe(0);
  });
});
