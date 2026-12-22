// SPDX-License-Identifier: GPL-3.0-or-later
// Dateien der mitgelieferten Systembibliothek (`#include <system/datei>`, dev#68): Sie öffnen sich schreibgeschützt als Reiter, gehören nicht zum Projekt
// (nicht speichern, nicht merken, kein Build-Ziel). Ihre Kennung beginnt wie im Kern (`vc-shell/src/lsp.rs`, `SYSTEM`) mit einem Steuerzeichen.
import { EditorState, type Extension } from "@codemirror/state";

export const SYSTEM = "\u0001system/";
/** Vom Build erzeugte Textdatei unter `build/`, von der Seite *Projekt ▸ Ausgabe* geöffnet (dev#109): ebenfalls schreibgeschützt und nicht Teil des Projekts */
export const ERZEUGT = "\u0001erzeugt/";
export const istErzeugt = (rel: string): boolean => rel.startsWith(ERZEUGT);
export const erzeugtPfad = (rel: string): string => rel.slice(ERZEUGT.length);
/** Schreibgeschützter Reiter: Systembibliothek oder erzeugte Datei */
export const istSystem = (rel: string): boolean => rel.startsWith(SYSTEM) || istErzeugt(rel);
/** Textschlüssel der Hinweise (`system-…` oder `erzeugt-…`) */
export const sperrText = (rel: string, was: "leiste" | "reiter" | "schreibgeschuetzt" | "haltepunkt"): string => `${istErzeugt(rel) ? "erzeugt" : "system"}-${was}`;
/** Name, wie er im Quelltext steht: `<mega65/gs4502.asm>` */
export const systemName = (rel: string): string => `<${rel.slice(SYSTEM.length)}>`;
/** Keine Änderung am Text, gleich auf welchem Weg (Tippen, Befehl, Schnellkorrektur, Einfügen); Cursor, Auswahl und Suchen gehen */
export const nurLesen: Extension = [EditorState.readOnly.of(true), EditorState.changeFilter.of(() => false)];
