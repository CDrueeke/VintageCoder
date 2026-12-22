// SPDX-License-Identifier: GPL-3.0-or-later
// Wunsch der geführten Tour an den gemeinsamen Rahmen (DESIGN.md §11.19): Liste oder Seitenspalte aufklappen, wenn die Fensterbreite sie eingeklappt hält.
// Eigene Datei, damit `Rahmen.svelte` nicht am Ablauf der Tour hängt.
export const rahmenwunsch = $state({ nr: 0, liste: false, seite: false });
export function wuenschen(liste: boolean, seite: boolean): void { rahmenwunsch.liste = liste; rahmenwunsch.seite = seite; rahmenwunsch.nr++; }
