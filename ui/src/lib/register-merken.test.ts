// SPDX-License-Identifier: GPL-3.0-or-later
// Register-Designer: die Wahl der Ausgabeeinstellungen bleibt über einen Neustart, „Gesperrte Register erzeugen“ und die Werte nicht
import { describe, expect, it, vi } from "vitest";

const speicher = new Map<string, string>();
vi.stubGlobal("localStorage", { getItem: (k: string) => speicher.get(k) ?? null, setItem: (k: string, v: string) => void speicher.set(k, v), removeItem: (k: string) => void speicher.delete(k) });
vi.mock("./api", () => ({ call: vi.fn() }));
vi.mock("./editor.svelte", () => ({ ed: { tabs: [] }, stateOf: () => undefined, einfuegenInDatei: vi.fn(), ersetzeInDatei: vi.fn() }));
vi.mock("./i18n.svelte", () => ({ t: (k: string) => k, currentLang: () => "de" }));
vi.mock("./state.svelte", () => ({ fail: vi.fn(), setSub: vi.fn(), toast: vi.fn(), ui: {} }));

/** frisch geladen wie beim Programmstart */
const start = async () => { vi.resetModules(); return await import("./register.svelte"); };

describe("Ausgabeeinstellungen des Register-Designers", () => {
  it("kommen nach einem Neustart wieder, Gesperrtes und Werte nicht", async () => {
    const a = await start();
    a.rg.art = "basic"; a.merkeAusgabe("art");
    a.rg.variante.basic = "vars"; a.merkeAusgabe("variante");
    a.rg.zahlen.asm = "hex"; a.merkeAusgabe("zahlen");
    for (const k of ["kommentare", "namen", "fremdeBits", "schatten", "freischalten"] as const) { a.rg[k] = false; a.merkeAusgabe(k); }
    a.rg.gesperrtErlauben = true; a.rg.vals = { "vic2.border": { mask: 255, value: 1 } };
    const b = await start();
    expect(b.rg).toMatchObject({ art: "basic", variante: { asm: "single", basic: "vars" }, zahlen: { asm: "hex", basic: "dec" }, kommentare: false, namen: false, fremdeBits: false, schatten: false, freischalten: false, gesperrtErlauben: false, vals: {} });
  });
  it("was nicht gewählt wurde, wird nicht gemerkt", async () => {
    speicher.clear();
    const a = await start();
    a.rg.schatten = false; a.merkeAusgabe("schatten");
    a.rg.schatten = true; a.rg.art = "basic";   // wie nach der Übernahme aus dem Quelltext
    const b = await start();
    expect([b.rg.schatten, b.rg.art]).toEqual([false, "asm"]);
  });
  it("Unbrauchbares lässt die Vorgabe", async () => {
    speicher.set("register-ausgabe", JSON.stringify({ art: "c", variante: { asm: "vars" }, zahlen: { basic: "bin" }, kommentare: "nein" }));
    const b = await start();
    expect(b.rg).toMatchObject({ art: "asm", variante: { asm: "single", basic: "single" }, zahlen: { asm: "bin", basic: "dec" }, kommentare: true });
    speicher.set("register-ausgabe", "kein json");
    expect((await start()).rg.art).toBe("asm");
  });
});
