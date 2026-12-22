// SPDX-License-Identifier: GPL-3.0-or-later
// Speichern über eine außerhalb geänderte Datei: nie ungefragt. Der Text-Editor prüft selbst, die Grafik-, Musik- und Disk-Editoren
// bekommen vom Kern den Fehler `datei-extern-geaendert` und schicken dieselbe Absicht nach einem Ja mit `force`.
import { CoreError } from "./api";
import { t } from "./i18n.svelte";
import { waehlen } from "./rueckfrage.svelte";

export const istExtern = (e: unknown): boolean => e instanceof CoreError && e.code === "datei-extern-geaendert";
/** `ok`: meine Fassung speichern, `alt`: fremde Fassung laden */
export const externFrage = (name: string): Promise<"ok" | "alt" | "cancel"> => waehlen(t("extern-titel"), t("extern-text", { name }), t("extern-meine"), t("extern-fremde"));
/** Rückfrage für ein Dokument im Kern; `true`, wenn danach nichts Ungespeichertes mehr offen ist */
export async function externDokument(name: string, speichern: () => Promise<boolean>, neuLaden: () => Promise<boolean>): Promise<boolean> {
  const w = await externFrage(name);
  return w === "ok" ? speichern() : w === "alt" ? neuLaden() : false;
}
