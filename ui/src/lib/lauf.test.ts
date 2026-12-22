// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { KOPF_SCHRITTE, kuerzelTeile, laufZustand, type LaufEingabe } from "./lauf";

const ruhe: LaufEingabe = { baut: false, startet: false, laeuft: false, sitzung: false, debugGrund: null };
const mit = (x: Partial<LaufEingabe>): ReturnType<typeof laufZustand> => laufZustand({ ...ruhe, ...x });

describe("laufZustand", () => {
  it("bereit: nichts gesperrt, nichts beendet", () => {
    expect(mit({})).toEqual({ bauen: { baut: false, gesperrt: null }, starten: { beenden: false, gesperrt: null }, debuggen: { beenden: false, gesperrt: null } });
  });
  it("Build läuft: alles gesperrt, Build zeigt „Baut …“", () => {
    const z = mit({ baut: true });
    expect(z.bauen).toEqual({ baut: true, gesperrt: "building" }); expect(z.starten.gesperrt).toBe("building"); expect(z.debuggen.gesperrt).toBe("building");
  });
  it("Programm läuft: Starten wird Beenden, Debuggen gesperrt mit Grund, Build bleibt frei", () => {
    const z = mit({ laeuft: true });
    expect(z.starten).toEqual({ beenden: true, gesperrt: null }); expect(z.debuggen.gesperrt).toBe("running"); expect(z.bauen.gesperrt).toBeNull();
  });
  it("Debug-Sitzung: Debuggen wird Beenden, Starten und Build sind gesperrt", () => {
    const z = mit({ sitzung: true });
    expect(z.debuggen).toEqual({ beenden: true, gesperrt: null }); expect(z.starten.gesperrt).toBe("session"); expect(z.bauen.gesperrt).toBe("session");
  });
  it("Startziel ohne Debuggen sperrt nur Debuggen, mit dem Grund des Kerns", () => {
    const z = mit({ debugGrund: "Mit diesem Ziel nicht." });
    expect(z.debuggen.gesperrt).toBe("nodebug"); expect(z.starten.gesperrt).toBeNull(); expect(z.bauen.gesperrt).toBeNull();
  });
  it("Starten sperrt, solange etwas startet; Build bleibt frei", () => {
    const z = mit({ startet: true }); expect(z.starten.gesperrt).toBe("starting"); expect(z.debuggen.gesperrt).toBe("starting"); expect(z.bauen.gesperrt).toBeNull();
  });
});

describe("kuerzelTeile", () => {
  it("Mac: je Zeichen ein Modifikator, die Taste als Ganzes", () => {
    expect(kuerzelTeile("⌘⌥R")).toEqual(["⌘", "⌥", "R"]); expect(kuerzelTeile("⇧F5")).toEqual(["⇧", "F5"]); expect(kuerzelTeile("F7")).toEqual(["F7"]);
  });
  it("Windows und Linux: an den Plus-Zeichen", () => {
    expect(kuerzelTeile("Strg+Alt+R")).toEqual(["Strg", "Alt", "R"]); expect(kuerzelTeile("Umschalt+F5")).toEqual(["Umschalt", "F5"]);
  });
  it("leer: keine Teile", () => { expect(kuerzelTeile("")).toEqual([]); });
});

describe("KOPF_SCHRITTE", () => {
  it("beginnt voll und endet mit L4; Stufen und Lauf-Stufe steigen nie zurück", () => {
    expect(KOPF_SCHRITTE[0]).toEqual([0, 0]); expect(KOPF_SCHRITTE.at(-1)).toEqual([7, 4]);
    for (let i = 1; i < KOPF_SCHRITTE.length; i++) { const [s, l] = KOPF_SCHRITTE[i]!, [s0, l0] = KOPF_SCHRITTE[i - 1]!; expect(s).toBeGreaterThanOrEqual(s0); expect(l).toBeGreaterThanOrEqual(l0); expect(s - s0 + (l - l0)).toBe(1); }
  });
  it("Zielname und „⋯“ weichen vor der Lauf-Gruppe, die Navigation als Menü erst nach L3, L4 zuletzt", () => {
    const erst = (pred: (s: number, l: number) => boolean): number => KOPF_SCHRITTE.findIndex(([s, l]) => pred(s, l));
    expect(erst((s) => s === 2)).toBeLessThan(erst((_s, l) => l === 1));
    expect(erst((_s, l) => l === 3)).toBeLessThan(erst((s) => s === 6));
    expect(erst((_s, l) => l === 4)).toBe(KOPF_SCHRITTE.length - 1);
  });
});
