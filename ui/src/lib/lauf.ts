// SPDX-License-Identifier: GPL-3.0-or-later
// Zustand der Lauf-Gruppe in der Kopfzeile (DESIGN.md 11.28): welche Knöpfe sind gesperrt und warum, wo steht „Beenden“.
// Reine Funktionen ohne Oberfläche, damit sich die Regeln prüfen lassen (`lauf.test.ts`).

/** Warum ein Lauf-Knopf gesperrt ist; der Text steht im Tooltip und als Meldung bei Klick oder Kürzel */
export type LaufGrund = "building" | "starting" | "running" | "session" | "nodebug";

export interface LaufEingabe {
  /** ein Build läuft */ baut: boolean;
  /** ein Programm oder eine Debug-Sitzung wird gerade gestartet */ startet: boolean;
  /** ein Programm läuft im Emulator oder Gerät */ laeuft: boolean;
  /** eine Debug-Sitzung besteht */ sitzung: boolean;
  /** Das Startziel oder das Programm kann nicht debuggen (Text des Kerns), sonst `null` */ debugGrund: string | null;
}
export interface LaufZustand {
  bauen: { baut: boolean; gesperrt: LaufGrund | null };
  /** `beenden`: der Hauptknopf zeigt „Beenden“ (Programm läuft) */
  starten: { beenden: boolean; gesperrt: LaufGrund | null };
  /** `beenden`: der Knopf zeigt „Beenden“ (Debug-Sitzung) */
  debuggen: { beenden: boolean; gesperrt: LaufGrund | null };
}

export function laufZustand(e: LaufEingabe): LaufZustand {
  const bauen = { baut: e.baut, gesperrt: e.sitzung ? "session" as const : e.baut ? "building" as const : null };
  const starten = e.laeuft
    ? { beenden: true, gesperrt: null }
    : { beenden: false, gesperrt: e.sitzung ? "session" as const : e.baut ? "building" as const : e.startet ? "starting" as const : null };
  const debuggen = e.sitzung
    ? { beenden: true, gesperrt: null }
    : { beenden: false, gesperrt: e.laeuft ? "running" as const : e.baut ? "building" as const : e.startet ? "starting" as const : e.debugGrund ? "nodebug" as const : null };
  return { bauen, starten, debuggen };
}

/** Kürzel aus der Anzeige des Kerns („⌘⌥R“, „Strg+Alt+R“, „⇧F5“) in Teile für `Kbd`: je Taste ein Kasten */
export function kuerzelTeile(anzeige: string): string[] {
  if (!anzeige) return [];
  if (anzeige.includes("+") && anzeige.length > 1) return anzeige.split("+").filter((x) => x !== "");
  const mods = "⌘⌥⇧⌃", out: string[] = []; let i = 0;
  while (i < anzeige.length && mods.includes(anzeige.charAt(i))) out.push(anzeige.charAt(i++));
  if (i < anzeige.length) out.push(anzeige.slice(i));
  return out;
}

/** Stufen der Kopfzeile in der Reihenfolge, in der sie weichen: [Stufe der übrigen Kopfzeile, Stufe der Lauf-Gruppe].
 *  Lauf-Gruppe L0 voll, L1 ohne Kürzel, L2 Text nur an Starten, L3 nur Symbole, L4 nur Starten/Beenden mit Menü ▾ (Build und Debuggen darin).
 *  Reihenfolge nach Messung (DESIGN.md 14): erst Zielname (Stufe 1) und Sprache/Farbschema/Suche im „⋯“ (Stufe 2), dann die Gruppe bis L3, dann Ziel kurz, Navigation kleiner und als Menü (Stufen 3 bis 7), zuletzt L4.
 *  So steht schon bei 1440 px (Mac) der Text an Starten; mit der Reihenfolge „Gruppe zuerst“ wären es dort nur Symbole. */
export const KOPF_SCHRITTE: readonly (readonly [number, number])[] = [[0, 0], [1, 0], [2, 0], [2, 1], [2, 2], [2, 3], [3, 3], [4, 3], [5, 3], [6, 3], [7, 3], [7, 4]];
