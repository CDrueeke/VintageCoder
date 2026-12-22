// SPDX-License-Identifier: GPL-3.0-or-later
// Anzeige von Größe und Zeit (Seiten Übersicht und Ausgabe). Ein gemeinsamer Formatierer für Datum und Uhrzeit: nach Sprache der Oberfläche,
// die Wörter („Uhr“) kommen aus dem Katalog.
import { currentLang, t } from "./i18n.svelte";

export const groesse = (b: number): string => (b < 1024 ? `${b} B` : `${Math.round(b / 1024)} KiB`);

/** Gebietsschema für Datum und Uhrzeit: Englisch 12 Apr 2026 / 24-Stunden-Uhr, sonst Deutsch 12.04.2026 */
const gebiet = (lang: string): string => (lang === "en" ? "en-GB" : "de-DE");

/** Nur das Datum: de 12.04.2026, en 12 Apr 2026 */
export function datumText(ms: number, lang: string = currentLang()): string {
  return new Date(ms).toLocaleDateString(gebiet(lang), lang === "en" ? { day: "numeric", month: "short", year: "numeric" } : { day: "2-digit", month: "2-digit", year: "numeric" });
}
/** Nur die Uhrzeit, 24 Stunden, ohne Wort „Uhr“ (der Katalog ergänzt es) */
export function uhrText(ms: number, sekunden = false, lang: string = currentLang()): string {
  return new Date(ms).toLocaleTimeString(gebiet(lang), { hour: "2-digit", minute: "2-digit", ...(sekunden ? { second: "2-digit" } : {}), hourCycle: "h23" });
}
/** Uhrzeit mit Katalogtext: de 12:56 Uhr, en 12:56 */
export const uhr = (ms: number, sekunden = false): string => t("zeit-uhr", { z: uhrText(ms, sekunden) });
/** Datum und Uhrzeit: de 12.04.2026 12:56 Uhr, en 12 Apr 2026, 12:56 */
export const zeitpunkt = (ms: number, sekunden = false): string => t("zeit-datum-uhr", { d: datumText(ms), z: uhrText(ms, sekunden) });
/** Heute: nur die Uhrzeit (der Aufrufer ergänzt „heute“), sonst Datum davor */
export const heute = (ms: number, jetzt = Date.now()): boolean => new Date(ms).toDateString() === new Date(jetzt).toDateString();

/** Elternordner eines Pfads, von außen nach innen: "a/b/c.txt" -> ["a", "a/b"] */
export function elternOrdner(rel: string): string[] {
  const out: string[] = []; let acc = "";
  for (const p of rel.split("/").slice(0, -1)) { acc = acc ? `${acc}/${p}` : p; out.push(acc); }
  return out;
}
