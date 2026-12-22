// SPDX-License-Identifier: GPL-3.0-or-later
// Befehlshilfe im Editor (Einstellungen › Editor): wann die Karte mit Name, Opcode und Erklärung beim Darüberfahren erscheint.
// Die Stufe gilt nur für die Befehls-, Symbol- und Zahlenhilfe; Fehler- und Warnungskarten an Wellenlinien erscheinen immer.
// Der Befehl „Hilfe zum Wort am Cursor“ ignoriert die Stufe.

export type Befehlshilfe = "alt" | "verzoegert" | "sofort" | "off";

export const BEFEHLSHILFE_STANDARD: Befehlshilfe = "alt";
export const BEFEHLSHILFEN: Befehlshilfe[] = ["alt", "verzoegert", "sofort", "off"];
/** Ruhezeit der Maus (ms) bis zur Fehlerkarte, immer */
export const DIAGNOSE_MS = 350;
/** Ruhezeit bis zur Befehlshilfe je Stufe; bei „Mit Alt“ entscheidet die Taste, die Ruhezeit ist nur kurz */
export const HILFE_MS: Record<Befehlshilfe, number> = { alt: 100, verzoegert: 800, sofort: 350, off: 0 };

/** Gemerkten Wert prüfen; unbekannt oder leer ergibt die Vorgabe */
export function befehlshilfeAus(v: string | null | undefined): Befehlshilfe {
  return v === "alt" || v === "verzoegert" || v === "sofort" || v === "off" ? v : BEFEHLSHILFE_STANDARD;
}

let stufe: Befehlshilfe = BEFEHLSHILFE_STANDARD;
let altGedrueckt = false;
export function setzeBefehlshilfe(s: Befehlshilfe): void { stufe = s; }
export function befehlshilfe(): Befehlshilfe { return stufe; }
export function setzeAlt(an: boolean): void { altGedrueckt = an; }
export function altIstGedrueckt(): boolean { return altGedrueckt; }

/** Darf die Befehlshilfe beim Darüberfahren jetzt erscheinen? */
export function hilfeErlaubt(s: Befehlshilfe = stufe, alt: boolean = altGedrueckt): boolean {
  return s === "off" ? false : s === "alt" ? alt : true;
}

/** Wie lange die Maus ruhen muss, bis die Karte kommt: nur Fehlerkarte `DIAGNOSE_MS`; mit Befehlshilfe deren Zeit (bei beidem die kürzere) */
export function ruheMs(mitDiagnose: boolean, hilfeDa: boolean, s: Befehlshilfe = stufe): number {
  if (!hilfeDa) return DIAGNOSE_MS;
  return mitDiagnose ? Math.min(DIAGNOSE_MS, HILFE_MS[s]) : HILFE_MS[s];
}
