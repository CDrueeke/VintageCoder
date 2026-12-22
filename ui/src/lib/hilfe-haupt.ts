// SPDX-License-Identifier: GPL-3.0-or-later
// Hilfe, Anteil des Hauptfensters: Wort unter dem Cursor (F1) und die Sprache des aktiven Reiters.
import { ed, getView } from "./editor.svelte";
import { einzeln } from "./settings.svelte";
import { hilfeOeffnen, hilfeWirt, type HilfeSprache } from "./hilfe.svelte";

/** Sprache, die das Code-Fenster mitgibt, solange das Hauptfenster dessen Hilfe-Auftrag ausführt (sonst `null`): der aktive Reiter dort ist nicht der des Hauptfensters */
export const fremdeSprache = { wert: null as HilfeSprache | null };
export const reiterSprache = (): HilfeSprache => fremdeSprache.wert ?? (ed.tabs.find((x) => x.rel === ed.active)?.lang === "basic" ? "basic" : "asm");
hilfeWirt.sprache = reiterSprache;
hilfeWirt.bilderWahl = (immer) => einzeln((c) => { c.help = { ...(c.help ?? {}), images: immer ? "always" : "never" }; });

/** Wort unter dem Cursor des aktiven Editors */
export function wortUnterCursor(): string {
  const v = getView(); if (!v) return ""; const h = v.state.selection.main;
  if (!h.empty) return v.state.sliceDoc(h.from, h.to).trim().slice(0, 60);
  const ln = v.state.doc.lineAt(h.head); const txt = ln.text; let a = h.head - ln.from, b = a; const ok = (c: string) => /[A-Za-z0-9_$%.#]/.test(c);
  while (a > 0 && ok(txt[a - 1]!)) a--; while (b < txt.length && ok(txt[b]!)) b++; return txt.slice(a, b);
}
export async function hilfeZuWort(): Promise<void> { const w = wortUnterCursor(); await hilfeOeffnen(w || undefined, !!w); }   // F1 auf einem Wort: steht die Hilfe in ihrem Fenster, zeigt es das Thema, ohne den Fokus aus dem Editor zu nehmen (dev#156)
