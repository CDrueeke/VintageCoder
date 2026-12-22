// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { nachSchritt, vorschau, wirkadresse, zeigerZugriff, type Regs } from "./debugwerte";

const T = { springt: "springt", springtNicht: "springt nicht" };
const r = (o: Partial<Regs> = {}): Regs => ({ pc: 0x1000, a: 0, x: 0, y: 0, flags: 0x24, ...o });

describe("Werte an der Zeile", () => {
  it("Vorschau: Verzweigung nach Flag", () => {
    expect(vorschau("bne $1010", r({ flags: 0x26 }), T)).toMatchObject({ text: "Z=1 → springt nicht", sprung: false });
    expect(vorschau("bne $1010", r(), T)).toMatchObject({ text: "Z=0 → springt", sprung: true });
    expect(vorschau("bcs +", r({ flags: 0x25 }), T)?.sprung).toBe(true);
  });
  it("Vorschau: Speicherbefehl zeigt das Geschriebene, Ladebefehl nichts", () => {
    expect(vorschau("sta $1C", r({ a: 0x3d }), T)?.text).toBe("→ $3D");
    expect(vorschau("lda $1C", r(), T)).toBeNull();
  });
  it("nach dem Schritt: Register und Carry, Änderung markiert", () => {
    const w = nachSchritt("adc #$80", r({ a: 0 }), r({ a: 0, flags: 0x25 }), 2, T)!;
    expect(w.text).toBe("A = $00 · C = 1"); expect(w.geaendert).toBe(true);
    expect(nachSchritt("clc", r(), r(), 1, T)).toMatchObject({ text: "C = 0", geaendert: false });
  });
  it("nach dem Schritt: genommene Verzweigung erkennt man am PC", () => {
    expect(nachSchritt("bne $1010", r({ pc: 0x1000 }), r({ pc: 0x1010 }), 2, T)?.sprung).toBe(true);
    expect(nachSchritt("bne $1010", r({ pc: 0x1000 }), r({ pc: 0x1002 }), 2, T)?.sprung).toBe(false);
  });
  it("Befehle ohne greifbare Wirkung liefern nichts", () => { expect(nachSchritt("jsr $2000", r(), r(), 3, T)).toBeNull(); });
  it("Wirkadresse: absolut, Zeropage mit Umlauf, indiziert, Sprünge ohne", () => {
    expect(wirkadresse("sta $001d", r())).toEqual({ addr: 0x1d, schreibt: true });
    expect(wirkadresse("lda $1000,x", r({ x: 5 }) as never)).toEqual({ addr: 0x1005, schreibt: false });
    expect(wirkadresse("lda $f0,x", r({ x: 0x20 }) as never)).toEqual({ addr: 0x10, schreibt: false });
    expect(wirkadresse("inc $20", r())?.schreibt).toBe(true);
    expect(wirkadresse("jsr $2000", r())).toBeNull(); expect(wirkadresse("lda #$20", r())).toBeNull(); expect(wirkadresse("lda ($fb),y", r())).toBeNull();
  });
  it("Zeiger-Zugriff: (zp),y und (zp,x)", () => {
    expect(zeigerZugriff("lda ($fb),y", { x: 0, y: 3 })).toEqual({ zp: 0xfb, add: 3, schreibt: false });
    expect(zeigerZugriff("sta ($fe,x)", { x: 4, y: 0 })).toEqual({ zp: 0x02, add: 0, schreibt: true });
    expect(zeigerZugriff("lda $fb", { x: 0, y: 0 })).toBeNull();
  });
});
