// SPDX-License-Identifier: GPL-3.0-or-later
// Anker der geführten Tour (DESIGN.md §11.19): nur `data-tour="kennung"` am Baustein, nie Klassen, Texte oder Positionen.
// Der Test `anker.test.ts` hält fest, dass jede Kennung im Quelltext gesetzt wird und jede Station (`stationen.json`) nur diese Kennungen nutzt.
export const ANKER = [
  "nav.haupt", "kopf.bauen", "kopf.ziel", "kopf.befehle", "kopf.mehr",
  "baum.projekt", "code.editor",
  "rahmen.kopfzeile", "rahmen.werkzeugleiste", "rahmen.liste", "rahmen.flaeche", "rahmen.seitenspalte", "rahmen.fusszeile",
  "rahmen.werkzeug", "rahmen.dokument", "rahmen.info",
  "projekt.seite", "code.reiter", "code.ablage", "code.maschine", "debug.punktform", "debug.cpu", "debug.ablage",
] as const;
export type Anker = (typeof ANKER)[number];
