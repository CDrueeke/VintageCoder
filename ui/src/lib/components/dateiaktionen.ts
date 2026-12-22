// SPDX-License-Identifier: GPL-3.0-or-later
// Datei-Aktionen der Kopfzeile ② in der festen Reihenfolge Neu, Öffnen, Importieren, Exportieren, Speichern (Hauptknopf), danach „⋯“ (DESIGN.md §4).
import type { Aktion, Gruppe } from "./leiste";
import { copyPath, revealIn } from "../editor.svelte";
import { t } from "../i18n.svelte";

export interface Dateiaktionen {
  rel: string; dirty: boolean;
  neu?: { label: string; run: () => void };
  oeffnen: { label: string; run: () => void };
  /** Eine oder mehrere Import-Aktionen (z. B. „PNG laden …“, „Konvertieren …“) */
  importieren?: Aktion | Aktion[];
  /** Fehlt bei schreibgeschützten Ansichten (Hex, Speicher) */
  exportieren?: () => void;
  speichern?: () => void;
  /** Weitere Datei-Aktionen, stehen immer im Menü „⋯“ (vor „Pfad kopieren“) */
  weitere?: Aktion[];
}
export function dateiaktionen(d: Dateiaktionen): Gruppe[] {
  const out: Aktion[] = [];
  if (d.neu) out.push({ id: "new", label: d.neu.label, text: t("rahmen-neu"), rang: 20, data: { "data-act": "new" }, run: d.neu.run });
  out.push({ id: "oeffnen", label: d.oeffnen.label, text: t("rahmen-oeffnen"), rang: 10, data: { "data-act": "open" }, run: d.oeffnen.run });
  if (d.importieren) out.push(...(Array.isArray(d.importieren) ? d.importieren : [d.importieren]));
  const exportText = `${t("export-titel")} …`;
  if (d.exportieren) out.push({ id: "export", label: exportText, text: exportText, rang: 40, data: { "data-act": "export" }, run: d.exportieren });
  if (d.speichern) out.push({ id: "save", label: t("cmd-speichern"), text: t("cmd-speichern"), haupt: true, gesperrt: !d.dirty, data: { "data-act": "save" }, run: d.speichern });
  for (const a of d.weitere ?? []) out.push({ ...a, nurMenue: true });
  if (d.rel) {   // ohne Pfad im Projekt (Abbild von außerhalb) gibt es beides nicht
    out.push({ id: "pfad", label: t("tree-pfad-kopieren"), nurMenue: true, run: () => void copyPath(d.rel) });
    out.push({ id: "zeigen", label: t("tree-im-ordner-zeigen"), nurMenue: true, run: () => void revealIn(d.rel) });
  }
  return [{ id: "file", aktionen: out }];
}
