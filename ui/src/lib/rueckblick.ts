// SPDX-License-Identifier: GPL-3.0-or-later
// Debugger, Etappe E3 „Zeit“: Rechnen mit dem CPU-Verlauf (VICE ab 3.10). Rückblick (Idee 7, nur lesen: Register und Befehle von damals, Speicher und Bild sind von jetzt)
// und Takte (Idee 9). Alles hier ist reine Rechnung auf den Daten des Kerns (`debug_verlauf`), ohne Oberfläche.
import type { DebugVerlauf, TakteAuswertung, VerlaufZeile } from "./api";

export interface RegStand { pc: number; a: number; x: number; y: number; sp: number; flags: number }
export interface Aenderung { name: string; von: string; nach: string }

const hex = (v: number, n: number) => v.toString(16).toUpperCase().padStart(n, "0");
/** Flags des 6502 von Bit 7 bis 0; B und das unbenutzte Bit 5 zeigt kein Befehl an und bleiben außen vor */
export const FLAG_NAMEN = ["N", "V", "-", "B", "D", "I", "Z", "C"] as const;

/** Register aus einem Eintrag des Verlaufs (vor dem Befehl) */
export const stand = (z: VerlaufZeile): RegStand => ({ pc: z[0], a: z[1], x: z[2], y: z[3], sp: z[4], flags: z[5] });

/** Welcher Eintrag liegt `schritte` Befehle vor dem Halt? 1 = der zuletzt ausgeführte Befehl; `null` bei 0 (das ist der Halt selbst) oder außerhalb des Verlaufs */
export function eintragVor(v: DebugVerlauf | null | undefined, schritte: number): VerlaufZeile | null {
  const e = v?.eintraege; if (!e || schritte < 1 || schritte > e.length) return null;
  return e[e.length - schritte] ?? null;
}

/** Was hat der Befehl am Eintrag `schritte` geändert? Der Zustand **danach** ist der des nächsten Eintrags, beim jüngsten der Zustand beim Halt (`jetzt`). */
export function danach(v: DebugVerlauf | null | undefined, schritte: number, jetzt: RegStand): RegStand | null {
  if (!eintragVor(v, schritte)) return null;
  const n = eintragVor(v, schritte - 1); return n ? stand(n) : jetzt;
}

/** Geänderte Register und Flags: `A $80 → $00`, `C 0 → 1`. SP und Zähler zeigt die Liste, den PC nicht (er ändert sich mit jedem Befehl). */
export function aenderungen(vor: RegStand, nach: RegStand): Aenderung[] {
  const out: Aenderung[] = [];
  for (const [n, k] of [["A", "a"], ["X", "x"], ["Y", "y"], ["SP", "sp"]] as const) if (vor[k] !== nach[k]) out.push({ name: n, von: `$${hex(vor[k], 2)}`, nach: `$${hex(nach[k], 2)}` });
  for (let b = 7; b >= 0; b--) { if (b === 5 || b === 4) continue; const v = (vor.flags >> b) & 1, n = (nach.flags >> b) & 1; if (v !== n) out.push({ name: FLAG_NAMEN[7 - b]!, von: String(v), nach: String(n) }); }
  return out;
}

/** Wie viele Befehle liegen zurück (Länge des geladenen Verlaufs)? */
export const verlaufLaenge = (v: DebugVerlauf | null | undefined): number => v?.eintraege?.length ?? 0;
/** Beschriftung eines Schritts: „jetzt“ oder „−4“ (mit richtigem Minuszeichen) */
export const schrittText = (k: number, jetzt: string): string => (k === 0 ? jetzt : `−${k}`);

/** Quellzeile des Eintrags `schritte` vor dem Halt */
export function zeileVor(v: DebugVerlauf | null | undefined, schritte: number): { file: string; line: number } | null {
  const e = eintragVor(v, schritte); if (!e || e[8] < 0 || !v?.dateien?.[e[8]]) return null; return { file: v.dateien[e[8]]!, line: e[9] };
}

// ---------------------------------------------------------------- Takte

/** Rasterzeilen, die `takte` Takte dauern (PAL: 63 je Zeile); `null`, wenn die Zeilenlänge unbekannt ist */
export const rasterzeilen = (takte: number, jeZeile: number | null | undefined): number | null => (jeZeile ? takte / jeZeile : null);
/** Anteil `teil` an `gesamt` in Prozent (0 bei leerem Ganzen) */
export const prozent = (teil: number, gesamt: number): number => (gesamt > 0 ? (100 * teil) / gesamt : 0);

export interface Segment { name: string | null; takte: number; anteil: number; rest: boolean; nr: number }
/** Die größten `n` Routinen und der Rest als Segmente einer Leiste; ohne gezählte Takte gibt es keine Segmente. `nr` ist die Reihenfolge der Tabelle (ab 1), der Rest hat 0. */
export function segmente(a: TakteAuswertung | null | undefined, n = 6): Segment[] {
  if (!a || a.gezaehlt <= 0) return [];
  const gross = a.routinen.filter((r) => r.takte > 0).slice(0, n);
  const out: Segment[] = gross.map((r, i) => ({ name: r.name, takte: r.takte, anteil: prozent(r.takte, a.gezaehlt), rest: false, nr: i + 1 }));
  const rest = a.gezaehlt - gross.reduce((s, r) => s + r.takte, 0);
  if (rest > 0) out.push({ name: null, takte: rest, anteil: prozent(rest, a.gezaehlt), rest: true, nr: 0 });
  return out;
}

/** Takte einer Quellzeile im Verlauf (`Datei:Zeile`) */
export const zeilenTakte = (a: TakteAuswertung | null | undefined, file: string, line: number): number | null => a?.zeilen[`${file}:${line}`] ?? null;

/** Takte seit dem vorigen Halt aus den Taktzählern beider Halte; `null` beim ersten Halt oder wenn der Zähler zurückgelaufen ist (Neustart des Emulators) */
export function seitVorigemHalt(vorher: number | null, jetzt: number | null): number | null { return vorher === null || jetzt === null || jetzt < vorher ? null : jetzt - vorher; }
