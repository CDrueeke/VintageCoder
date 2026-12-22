// SPDX-License-Identifier: GPL-3.0-or-later
// Absprung aus dem Code-Editor auf den Pfad einer eingebundenen Datei (Konzept Include-von-Medien 4.5): Doppelklick, Kontextmenü, Cmd/Strg+Klick.
// Trefferfläche ist nur der Pfadstring in einer Include-Zeile (`.include`, `.incbin`, `#include`, `#asm … with`); der Kern löst den Pfad auf.
import type { EditorView } from "@codemirror/view";

const ZEILE = /(?:\.include|\.incbin|#include|#asm\b[^"\n]*?\bwith)\s+"([^"\n]+)"/gi;

/** Pfad der Include-Zeile, auf dem `pos` liegt (Anführungszeichen eingeschlossen), sonst null */
export function includePfadAn(view: EditorView, pos: number): string | null {
  const l = view.state.doc.lineAt(pos); const off = pos - l.from;
  for (const m of l.text.matchAll(ZEILE)) {
    const pfad = m[1] ?? ""; const ende = (m.index ?? 0) + m[0].length, start = ende - pfad.length - 2;
    if (off >= start && off <= ende) return pfad;
  }
  return null;
}

const SYSTEMZEILE = /(?:\.include|#include)\s+(<([^>\n]+)>)/gi;   // Treffer 0: ganze Direktive samt Pfad

/** Systembibliothek-Pfad `<mega65/gs4502.asm>` der Include-Zeile, auf dem `pos` liegt: Pfad ohne Klammern, Lage der Klammern im Text (`von`/`bis`) und Anfang der Direktive (`kopf`), sonst null */
export function systemPfadAn(view: EditorView, pos: number): { pfad: string; von: number; bis: number; kopf: number } | null {
  const l = view.state.doc.lineAt(pos); const off = pos - l.from;
  for (const m of l.text.matchAll(SYSTEMZEILE)) {
    const ende = (m.index ?? 0) + m[0].length, start = ende - (m[1] ?? "").length;
    if (off >= start && off <= ende) return { pfad: m[2] ?? "", von: l.from + start, bis: l.from + ende, kopf: l.from + (m.index ?? 0) };
  }
  return null;
}

/** Pfad von der Datei `von` (Projektpfad) zur Datei `nach` (Projektpfad), wie ihn `#include "…"` erwartet: relativ zum Ordner der einbindenden Datei */
export function relativerPfad(von: string, nach: string): string {
  const a = von.split("/").slice(0, -1), b = nach.split("/");
  let i = 0; while (i < a.length && i < b.length - 1 && a[i] === b[i]) i++;
  return [...Array(a.length - i).fill(".."), ...b.slice(i)].join("/");
}
