// SPDX-License-Identifier: GPL-3.0-or-later
// Anzeige von Größe und Zeit der erzeugten Dateien (Seiten Übersicht und Ausgabe).
export const groesse = (b: number): string => (b < 1024 ? `${b} B` : `${Math.round(b / 1024)} KiB`);

export function uhr(ms: number, sekunden = false): string {
  return new Date(ms).toLocaleTimeString([], sekunden ? { hour: "2-digit", minute: "2-digit", second: "2-digit" } : { hour: "2-digit", minute: "2-digit" });
}
/** Heute: nur die Uhrzeit (der Aufrufer ergänzt „heute“), sonst Datum davor */
export const heute = (ms: number, jetzt = Date.now()): boolean => new Date(ms).toDateString() === new Date(jetzt).toDateString();
