// SPDX-License-Identifier: GPL-3.0-or-later
// Rückfrage mit „Abbrechen“ als Vorgabe (Fokus und Esc): für Handlungen, die der Kern nur nach ausdrücklichem Ja ausführt (endgültig löschen, Programm öffnen).
/** `alt`: zweite Handlung neben dem Bestätigungsknopf (leer: keine); `gefahr`: Bestätigungsknopf rot (nur für Zerstörendes, DESIGN.md 11.13), sonst Primär */
export const rf = $state({ open: false, title: "", text: "", ok: "", alt: "", gefahr: true, pending: null as null | ((ja: Antwort) => void) });
type Antwort = boolean | "alt";
function stellen(title: string, text: string, ok: string, alt: string, gefahr: boolean): Promise<Antwort> {
  if (rf.pending) rf.pending(false);
  return new Promise((resolve) => { Object.assign(rf, { open: true, title, text, ok, alt, gefahr, pending: resolve }); });
}
export const fragen = async (title: string, text: string, ok: string): Promise<boolean> => (await stellen(title, text, ok, "", true)) === true;
/** Wahl zwischen zwei Handlungen (nichts Zerstörendes: Bestätigungsknopf Primär, `alt` normal); „Abbrechen“ (auch Esc) ist die Vorgabe */
export async function waehlen(title: string, text: string, ok: string, alt: string): Promise<"ok" | "alt" | "cancel"> {
  const a = await stellen(title, text, ok, alt, false);
  return a === "alt" ? "alt" : a ? "ok" : "cancel";
}
export function antwort(ja: Antwort): void { const p = rf.pending; rf.pending = null; rf.open = false; p?.(ja); }
