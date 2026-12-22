// SPDX-License-Identifier: GPL-3.0-or-later
// Wertmodell des Register-Designers (reine Funktionen, ohne Oberfläche): je Register die bestimmten Bits (`mask`) und ihr Wert (`value`).
// Was der Inhaber nicht angefasst hat, ist unbestimmt; angezeigt wird dafür der Standardwert aus den Daten (sonst 0), erzeugt wird davon nichts.
import type { RegBit, RegDef } from "./api";

export interface RegWert { mask: number; value: number }
export const LEER: RegWert = { mask: 0, value: 0 };

export const maske = (b: Pick<RegBit, "lo" | "width">): number => (((1 << Math.max(1, Math.min(8, b.width))) - 1) << b.lo) & 0xff;
export const hex2 = (n: number): string => "$" + (n & 0xff).toString(16).toUpperCase().padStart(2, "0");
export const hex4 = (n: number): string => "$" + (n & 0xffff).toString(16).toUpperCase().padStart(4, "0");
export const bin8 = (n: number): string => "%" + (n & 0xff).toString(2).padStart(8, "0");

/** Angezeigter Wert: bestimmte Bits aus dem Modell, die übrigen aus dem Standardwert (sonst 0) */
export function angezeigt(d: RegDef, w: RegWert = LEER): number { return (((d.default ?? 0) & ~w.mask) | (w.value & w.mask)) & 0xff; }

/** Wert eines Felds (angezeigt) */
export function feldWert(d: RegDef, w: RegWert, b: Pick<RegBit, "lo" | "width">): number { return (angezeigt(d, w) & maske(b)) >> b.lo; }

/** Feld setzen: alle Bits des Felds sind danach bestimmt */
export function feldSetzen(d: RegDef, w: RegWert, b: Pick<RegBit, "lo" | "width">, v: number): RegWert {
  const m = maske(b); const neu = ((v << b.lo) & m) & 0xff;
  const mask = (w.mask | m) & 0xff;
  return { mask, value: (((angezeigt(d, w) & ~m) | neu) & mask) & 0xff };
}

/** Ein einzelnes Bit eines Registers (auch ohne Beschreibung) setzen */
export function bitSetzen(d: RegDef, w: RegWert, bit: number, an: boolean): RegWert { return feldSetzen(d, w, { lo: bit, width: 1 }, an ? 1 : 0); }

/** Zahl über das ganze Byte (Hex, Dezimal, Binär): alle acht Bits sind danach bestimmt */
export function byteSetzen(v: number): RegWert { return { mask: 0xff, value: v & 0xff }; }

export const geaendert = (w: RegWert | undefined): boolean => !!w && w.mask !== 0;

/** Das Feld, das das Bit (0–7) enthält; sonst null (Bit ohne Beschreibung) */
export function feldVonBit(d: RegDef, bit: number): RegBit | null { return d.bits.find((b) => (maske(b) >> bit) & 1) ?? null; }

/** Eingabe als Zahl 0–255: `$3B`, `0x3B`, `%00111011`, `59` (wie der Zahlenpass); sonst null */
export function leseZahl(s: string): number | null {
  const t = s.trim(); let n: number;
  if (/^\$[0-9a-f]{1,2}$/i.test(t)) n = parseInt(t.slice(1), 16);
  else if (/^0x[0-9a-f]{1,2}$/i.test(t)) n = parseInt(t.slice(2), 16);
  else if (/^%[01]{1,8}$/.test(t)) n = parseInt(t.slice(1), 2);
  else if (/^\d{1,3}$/.test(t)) n = parseInt(t, 10);
  else return null;
  return n >= 0 && n <= 255 ? n : null;
}

/** Zahl in der Schreibweise eines vorhandenen Literals (`$1B`, `0x1b`, `%00011011`, `27`), für das Ersetzen im Quelltext */
export function inSchreibweise(alt: string, n: number): string {
  const b = n & 0xff;
  if (alt.startsWith("%")) return "%" + b.toString(2).padStart(8, "0");
  const praefix = alt.startsWith("$") ? "$" : /^0x/i.test(alt) ? alt.slice(0, 2) : "";
  if (!praefix) return String(b);
  const hex = b.toString(16).padStart(2, "0");
  return praefix + (/[a-f]/.test(alt.slice(praefix.length)) ? hex : hex.toUpperCase());
}

/** Bits als Muster von 7 nach 0; unbestimmte Bits als `-` */
export const muster = (w: RegWert): string => Array.from({ length: 8 }, (_, i) => 7 - i).map((n) => ((w.mask >> n) & 1 ? String((w.value >> n) & 1) : "-")).join("");

/** Wert über mehrere Register (`split`): Teile aus den angezeigten Werten zusammensetzen */
export function teileLesen(parts: { reg: string; bit: number; width: number; at: number }[], wert: (reg: string) => number): number {
  return parts.reduce((s, p) => s | (((wert(p.reg) >> p.bit) & ((1 << p.width) - 1)) << p.at), 0);
}
