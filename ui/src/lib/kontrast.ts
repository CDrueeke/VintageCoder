// SPDX-License-Identifier: GPL-3.0-or-later
// Farbrechnung für die Syntaxfarben (dev#115): Hex lesen, Kontrast nach WCAG 2, lesbare Farbe vorschlagen. Reine Funktionen.

export interface Rgb { r: number; g: number; b: number }

/** `#rgb` oder `#rrggbb` (mit oder ohne `#`, Groß-/Kleinschreibung egal); sonst `null` */
export function hexLesen(s: string): Rgb | null {
  const m = /^#?([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(s.trim()); if (!m) return null;
  let h = m[1]!.toLowerCase(); if (h.length === 3) h = [...h].map((c) => c + c).join("");
  return { r: parseInt(h.slice(0, 2), 16), g: parseInt(h.slice(2, 4), 16), b: parseInt(h.slice(4, 6), 16) };
}
const h2 = (n: number): string => Math.round(Math.max(0, Math.min(255, n))).toString(16).padStart(2, "0");
export const hexSchreiben = (c: Rgb): string => `#${h2(c.r)}${h2(c.g)}${h2(c.b)}`;
/** Einheitliche Schreibweise `#rrggbb` klein, oder `null` */
export const hexNorm = (s: string): string | null => { const c = hexLesen(s); return c ? hexSchreiben(c) : null; };

/** Relative Leuchtdichte nach WCAG 2 */
export function leuchtdichte(c: Rgb): number {
  const f = (v: number) => { const x = v / 255; return x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4; };
  return 0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b);
}
/** Kontrastverhältnis (1 bis 21) zweier Farben */
export function kontrast(a: Rgb, b: Rgb): number { const x = leuchtdichte(a), y = leuchtdichte(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); }
/** Auf eine Nachkommastelle, wie in DESIGN.md 6.3 (abgerundet, damit „4,5“ nie ein 4,46 verdeckt) */
export const kontrastText = (v: number): string => (Math.floor(v * 10) / 10).toFixed(1).replace(".", ",");
/** Mindestwert für lesbaren Text (DESIGN.md 6.3) */
export const MINDEST = 4.5;

export interface Hsl { h: number; s: number; l: number }
export function zuHsl(c: Rgb): Hsl {
  const r = c.r / 255, g = c.g / 255, b = c.b / 255; const mx = Math.max(r, g, b), mn = Math.min(r, g, b); const l = (mx + mn) / 2; const d = mx - mn;
  if (d === 0) return { h: 0, s: 0, l };
  const s = l > 0.5 ? d / (2 - mx - mn) : d / (mx + mn);
  const h = mx === r ? ((g - b) / d + (g < b ? 6 : 0)) : mx === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return { h: h * 60, s, l };
}
export function ausHsl(c: Hsl): Rgb {
  const h = ((c.h % 360) + 360) % 360 / 360; const { s, l } = c;
  if (s === 0) { const v = l * 255; return { r: v, g: v, b: v }; }
  const q = l < 0.5 ? l * (1 + s) : l + s - l * s; const p = 2 * l - q;
  const f = (t0: number) => { let t = t0; if (t < 0) t += 1; if (t > 1) t -= 1; return t < 1 / 6 ? p + (q - p) * 6 * t : t < 1 / 2 ? q : t < 2 / 3 ? p + (q - p) * (2 / 3 - t) * 6 : p; };
  return { r: f(h + 1 / 3) * 255, g: f(h) * 255, b: f(h - 1 / 3) * 255 };
}

/** Nächste Farbe gleichen Farbtons (und gleicher Sättigung) mit mindestens `ziel` gegen `grund`: die Helligkeit wird so wenig wie möglich verschoben, erst in Richtung des größeren Abstands zum Grund. Ist die Farbe schon gut, kommt sie unverändert zurück. */
export function lesbareFarbe(farbe: Rgb, grund: Rgb, ziel = MINDEST): Rgb {
  if (kontrast(farbe, grund) >= ziel) return farbe;
  const hsl = zuHsl(farbe); const heller = leuchtdichte(grund) < 0.18;   // dunkler Grund: heller machen
  const versuche = (richtung: 1 | -1): Rgb | null => {
    for (let k = 1; k <= 100; k++) { const l = hsl.l + richtung * k * 0.01; if (l < 0 || l > 1) return null; const u = ausHsl({ ...hsl, l }); const c = { r: Math.round(u.r), g: Math.round(u.g), b: Math.round(u.b) }; if (kontrast(c, grund) >= ziel) return c; }
    return null;
  };
  return versuche(heller ? 1 : -1) ?? versuche(heller ? -1 : 1) ?? (heller ? { r: 255, g: 255, b: 255 } : { r: 0, g: 0, b: 0 });
}
