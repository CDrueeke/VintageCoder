// SPDX-License-Identifier: GPL-3.0-or-later
// Wohin die Tour-Karte kommt (DESIGN.md §11.19), als reine Rechnung in CSS-Pixeln: unten rechts, sonst unten links, sonst als Streifen
// im Layout unter der Arbeitsfläche. So verdeckt die Karte ihre Stelle nie.

export interface Rechteck { x: number; y: number; w: number; h: number }
export type Lage = "rechts" | "links" | "streifen";

/** Unter dieser Fenstergröße (CSS-Pixel) ist die Karte immer ein Streifen */
export const ENG_BREITE = 760, ENG_HOEHE = 480;
/** Abstand der Karte zum Rand und zur Fußzeile */
export const RAND = 12;

export const schneiden = (a: Rechteck, b: Rechteck): boolean => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;

export function lage(ziel: Rechteck | null, karte: { w: number; h: number }, vw: number, vh: number, fuss: number): Lage {
  if (vw < ENG_BREITE || vh < ENG_HOEHE) return "streifen";
  const y = vh - fuss - RAND - karte.h;
  if (y < RAND) return "streifen";
  if (!ziel) return "rechts";
  if (!schneiden(ziel, { x: vw - RAND - karte.w, y, w: karte.w, h: karte.h })) return "rechts";
  if (!schneiden(ziel, { x: RAND, y, w: karte.w, h: karte.h })) return "links";
  return "streifen";
}

/** Rahmen um die Stelle: 3 Pixel außerhalb, aber nie über den Fensterrand hinaus (dann innen) */
export function rahmenUm(z: Rechteck, vw: number, vh: number, weite = 3): Rechteck {
  const x = Math.max(1, z.x - weite), y = Math.max(1, z.y - weite);
  return { x, y, w: Math.min(vw - 1, z.x + z.w + weite) - x, h: Math.min(vh - 1, z.y + z.h + weite) - y };
}
