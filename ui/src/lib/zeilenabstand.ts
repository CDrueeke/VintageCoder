// SPDX-License-Identifier: GPL-3.0-or-later
// Zeilenabstand des Quelltext-Editors (Einstellungen › Aussehen). Wird als Zeilenhöhe (Vielfaches der Schrift) gesetzt.

export type Zeilenabstand = "locker" | "standard" | "kompakt";

/** Zeilenhöhe je Stufe: Locker ist der Stand bis 0.4.0, Standard ist die Vorgabe */
export const ZEILENHOEHE: Record<Zeilenabstand, number> = { locker: 1.55, standard: 1.35, kompakt: 1.25 };
export const ZEILENABSTAND_STANDARD: Zeilenabstand = "standard";
export const ZEILENABSTAENDE: Zeilenabstand[] = ["locker", "standard", "kompakt"];

/** Gemerkten Wert prüfen; unbekannt oder leer ergibt die Vorgabe */
export function zeilenabstandAus(v: string | null | undefined): Zeilenabstand {
  return v === "locker" || v === "standard" || v === "kompakt" ? v : ZEILENABSTAND_STANDARD;
}
