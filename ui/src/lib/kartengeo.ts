// SPDX-License-Identifier: GPL-3.0-or-later
// Reine Rechnung für große Maps im Map-Editor (ohne DOM): Zellgröße beim Einpassen, sichtbarer Bereich, Ausschnitte, Übersichtsleiste.

export interface Masse { w: number; h: number; rand: number; fenster: [number, number] }
export interface Bereich { x0: number; y0: number; x1: number; y1: number }

/** Größte Breite der Map beim Einpassen (CSS-Pixel), wie bisher */
export const BREITE_MAX = 1280;

/** CSS-Pixel je Zelle bei „Einpassen“: die ganze Map samt Rand, bei Maps größer als das Sichtfenster ein Fenster (der Rest rollt). Ab 4 px ganze Pixel (keine Fugen zwischen den Ausschnitten). */
export function zellGroesse(m: Masse, flaecheB: number, flaecheH: number, zoom: number): number {
  const b = Math.min(m.w, m.fenster[0]) + 2 * m.rand, h = Math.min(m.h, m.fenster[1]) + 2 * m.rand;
  const passt = Math.min(flaecheB / b, flaecheH / h, BREITE_MAX / b) * zoom;
  return passt >= 4 ? Math.floor(passt) : Math.max(1, passt);
}

/** Sichtbare Zellen (halb offen) aus der Lage der Bühne: `links`/`oben` = Abstand des sichtbaren Ausschnitts vom linken/oberen Rand der Bühne in Zellen (mit Rand) */
export function sichtbar(m: Masse, links: number, oben: number, breite: number, hoehe: number): Bereich {
  const k = (v: number, max: number) => Math.max(0, Math.min(max, v));
  return { x0: k(Math.floor(links - m.rand), m.w), y0: k(Math.floor(oben - m.rand), m.h), x1: k(Math.ceil(links - m.rand + breite), m.w), y1: k(Math.ceil(oben - m.rand + hoehe), m.h) };
}

/** Ausschnitte (Spalte, Zeile) der Kantenlänge `kante`, die den Bereich samt `vorrat` Ausschnitten ringsum abdecken */
export function ausschnitte(m: Masse, b: Bereich, kante: number, vorrat = 1): [number, number][] {
  const nx = Math.ceil(m.w / kante), ny = Math.ceil(m.h / kante); const out: [number, number][] = [];
  const cx0 = Math.max(0, Math.floor(b.x0 / kante) - vorrat), cx1 = Math.min(nx - 1, Math.floor(Math.max(b.x0, b.x1 - 1) / kante) + vorrat);
  const cy0 = Math.max(0, Math.floor(b.y0 / kante) - vorrat), cy1 = Math.min(ny - 1, Math.floor(Math.max(b.y0, b.y1 - 1) / kante) + vorrat);
  for (let cy = cy0; cy <= cy1; cy++) for (let cx = cx0; cx <= cx1; cx++) out.push([cx, cy]);
  return out;
}

/** Ist die Map größer als das Sichtfenster (dann Übersichtsleiste und Sichtfenster)? */
export const groesserAlsFenster = (m: Masse): boolean => m.w > m.fenster[0] || m.h > m.fenster[1];

/** Übersichtsleiste: senkrecht rechts für Maps, die im Verhältnis zum Fenster höher als breit sind, sonst waagerecht oben. `b`/`h` = Größe in CSS-Pixeln innerhalb der Fläche `platzB` × `platzH`. */
export function uebersichtMasse(m: Masse, platzB: number, platzH: number): { senkrecht: boolean; b: number; h: number } {
  const senkrecht = m.h / m.fenster[1] > m.w / m.fenster[0];
  // Querseite: so hoch (breit) wie das Seitenverhältnis verlangt, begrenzt; in niedrigen Flächen schmaler
  const max = platzH < 260 ? 32 : 72, min = platzH < 260 ? 20 : 28;
  if (senkrecht) {
    const h = Math.max(0, platzH), natur = h * (m.w / m.h);
    return { senkrecht, h, b: Math.round(Math.max(min, Math.min(max, natur))) };
  }
  const natur = platzB * (m.h / m.w);
  if (natur > max && max * (m.w / m.h) >= platzB / 2) return { senkrecht, b: Math.round(max * (m.w / m.h)), h: max };   // Verhältnis behalten, schmaler
  return { senkrecht, b: platzB, h: Math.round(Math.max(min, Math.min(max, natur))) };
}

/** Sichtfenster so verschieben, dass es ganz in der Map liegt (kleinere Maps: links oben) */
export function fensterKlemmen(m: Masse, x: number, y: number): [number, number] {
  return [Math.max(0, Math.min(Math.round(x), m.w - m.fenster[0])), Math.max(0, Math.min(Math.round(y), m.h - m.fenster[1]))];
}
