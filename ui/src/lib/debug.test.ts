// SPDX-License-Identifier: GPL-3.0-or-later
// Debugger: eine Zustandsabfrage, die erst nach dem Beenden ankommt, darf die Sitzung nicht wiederbeleben (der Kern ist nachgestellt)
import { beforeAll, describe, expect, it, vi } from "vitest";

let liefern: (s: unknown) => void = () => {};
vi.mock("./api", () => {
  class CoreError extends Error { constructor(public code: string, public args: Record<string, unknown> = {}) { super(code); } }
  const call = (cmd: string) => (cmd === "debug_state" ? new Promise((r) => { liefern = r; }) : Promise.resolve(null));
  return { call, callAny: call, CoreError, on: async () => () => {}, isTauri: () => false };
});
const speicher = new Map<string, string>();
vi.stubGlobal("localStorage", { getItem: (k: string) => speicher.get(k) ?? null, setItem: (k: string, v: string) => void speicher.set(k, v), removeItem: (k: string) => void speicher.delete(k) });

let D: typeof import("./debug.svelte");
beforeAll(async () => { D = await import("./debug.svelte"); });

describe("Abfrage und Beenden", () => {
  it("verwirft die Antwort einer beendeten Sitzung", async () => {
    const offen = D.abfrage();
    await D.debugEnde();
    liefern({ active: true, running: false, meldungen: [], points: [] });
    await offen;
    expect(D.dbg.s).toBeNull();
  });
});

describe("Debugger-Fenster (E3c)", () => {
  it("der Anzeigezustand reist beim Umzug mit und kommt unverändert zurück", () => {
    D.dq.ansicht = "bild" as typeof D.dq.ansicht; D.dq.strahl = true; D.dbg.watches = ["$d020", "irq_count"]; D.dbg.slow = true;
    const x = D.standGeben();
    D.dq.ansicht = "disasm" as typeof D.dq.ansicht; D.dq.strahl = false; D.dbg.watches = []; D.dbg.slow = false;
    D.standNehmen(JSON.parse(JSON.stringify(x)));
    expect([D.dq.ansicht, D.dq.strahl, D.dbg.watches, D.dbg.slow]).toEqual(["bild", true, ["$d020", "irq_count"], true]);
    D.standNehmen(null); D.standNehmen({});   // ohne Stand bleibt alles, wie es ist
    expect(D.dq.ansicht).toBe("bild");
  });
  it("ohne eigene Abfrage zeigt Statuszeile und Gelöst-Kasten den Kurzzustand des Kerns", async () => {
    await D.abfrageWechsel(false);
    expect(D.kurzText()).toBeNull();
    D.standEreignis({ active: true, running: true });
    expect(D.aktiv()).toBe(true); expect(D.kurzText()).toContain("dbgui-status-laeuft");
    D.standEreignis({ active: false });
    expect(D.aktiv()).toBe(false); expect(D.kurzText()).toBeNull();
    D.dbg.fern = null;
  });
});

describe("E3-Nachbesserung", () => {
  it("Maschine-Panel bei offenem Debugger-Fenster: Läuft, Angehalten bei PC, Beendet, Keine Sitzung", async () => {
    await D.abfrageWechsel(false); D.dbg.fern = null; D.dbg.fernEnde = false;
    expect(D.fernText()).toContain("machine-fern-keine");
    D.standEreignis({ active: true, running: true });
    expect(D.fernText()).toContain("dbgui-status-laeuft");
    D.standEreignis({ active: true, running: false, pc: 0x0aae });
    expect(D.fernText()).toContain("machine-fern-halt");
    D.standEreignis({ active: true, running: false, basicNr: 120 });
    expect(D.fernText()).toContain("machine-fern-basic");
    D.standEreignis({ active: false });
    expect(D.fernText()).toContain("machine-fern-beendet");
    D.standEreignis({ active: true, running: true });
    expect(D.fernText()).toContain("dbgui-status-laeuft"); expect(D.dbg.fernEnde).toBe(false);
    D.dbg.fern = null; D.dbg.fernEnde = false;
  });
  it("Schrittwerte kommen aus dem Kern und gelten für beide Fenster", () => {
    D.werteEreignis({ werte: { "a.asm:3": { text: "A = $01", geaendert: true } }, zugriffe: [{ text: "lda $d020", addr: 0xd020, schreibt: false }] });
    expect(D.dq.werte["a.asm:3"]?.text).toBe("A = $01"); expect(D.dq.zugriffe).toHaveLength(1);
    D.werteEreignis({ werte: {}, zugriffe: [] });   // Sitzung beendet: der Kern leert
    expect(Object.keys(D.dq.werte)).toHaveLength(0); expect(D.dq.zugriffe).toHaveLength(0);
    D.werteEreignis(null);
  });
  it("Punkte auf Zeilen unbekannter Dateien gelten nur für die Sitzung", () => {
    expect(D.nurSitzung({ kind: "exec", line: { file: "fremd/x.asm", line: 7 } })).toBe(true);
    expect(D.nurSitzung({ kind: "exec", line: null })).toBe(false);
    expect(D.nurSitzung({ kind: "raster" })).toBe(false);
  });
});


describe("Zeitlupe: aktuelle Zeile mitlaufen lassen (dev#158)", () => {
  const probe = { pc: 0x1000, seq: 3, ort: { file: "a.asm", line: 7 }, label: null, disasm: [] };
  const setze = (s: Record<string, unknown> | null, slow: boolean, pc: boolean) => { D.dbg.s = s as typeof D.dbg.s; D.dbg.slow = slow; D.dbg.zeitPc = pc; };
  it("die Stichprobe gilt nur bei laufender Maschine mit Zeitlupe und eingeschaltetem Schalter", () => {
    setze({ active: true, running: true, zeitlupe: probe }, true, true); expect(D.zeitlupe()).toEqual(probe);
    setze({ active: true, running: true, zeitlupe: probe }, false, true); expect(D.zeitlupe()).toBeNull();
    setze({ active: true, running: true, zeitlupe: probe }, true, false); expect(D.zeitlupe()).toBeNull();
    setze({ active: true, running: false, zeitlupe: probe }, true, true); expect(D.zeitlupe()).toBeNull();
    setze({ active: true, running: true }, true, true); expect(D.zeitlupe()).toBeNull();
    setze(null, true, true); expect(D.zeitlupe()).toBeNull();
  });
  it("der Schalter ist gesperrt, wenn das Gerät den PC nicht mitliefert; sonst frei", () => {
    setze({ active: true, running: true, frame: { can: true, canPc: false } }, true, true); expect(D.zeitPcGrund()).toContain("dbgui-zeit-pc-grund-geraet");
    setze({ active: true, running: true, frame: { can: true, canPc: true } }, true, true); expect(D.zeitPcGrund()).toBeNull();
    setze(null, true, true); expect(D.zeitPcGrund()).not.toBeNull();
  });
  it("Vorgabe: an; der Schalter reist beim Umzug mit", () => {
    D.dbg.zeitPc = true; const x = D.standGeben(); expect(x.zeitPc).toBe(true);
    D.dbg.zeitPc = false; D.standNehmen(JSON.parse(JSON.stringify(x))); expect(D.dbg.zeitPc).toBe(true);
  });
});
