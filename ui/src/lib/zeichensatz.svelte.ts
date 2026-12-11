// SPDX-License-Identifier: GPL-3.0-or-later
// Dialog „Zeichensatz hinzufügen“ (Datei-Menü): welcher Reiter offen ist; Listen, Prüfung und Anlegen macht der Kern (`zeichensatz_*`).
export type ZsatzReiter = "standard" | "rom" | "png";
export const zs = $state({ offen: false, reiter: "standard" as ZsatzReiter });
export function zeichensatzOeffnen(reiter: ZsatzReiter): void { zs.reiter = reiter; zs.offen = true; }
