// SPDX-License-Identifier: GPL-3.0-or-later
// Schutz der Zusatzfenster vor einem fremden Kontext: ein `fenster:kontext` ohne Projekt leert ein Fenster nur, wenn das Hauptfenster das Projekt wirklich geschlossen hat (`projektEnde`).
// Meldet ein zweites, nie mit einem Projekt belegtes Fenster „kein Projekt“ (zum Beispiel ein frisch geladenes), bleibt das Fenster, wie es ist.
export interface KontextMarke { projekt?: unknown; project?: boolean; projektEnde?: boolean }
/** `true`: den Kontext nicht übernehmen. `hatProjekt`: das Zusatzfenster hat gerade ein Projekt */
export const kontextFremd = (k: KontextMarke, hatProjekt: boolean): boolean => hatProjekt && !k.projekt && !k.project && !k.projektEnde;
