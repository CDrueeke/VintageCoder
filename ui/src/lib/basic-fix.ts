// SPDX-License-Identifier: GPL-3.0-or-later
// Quick-Fix zu B202 (Großbuchstaben in einer Zeichenkette, dev#51). BASIC-Reiter laufen nicht über den Sprachdienst; die Korrektur rechnet die
// Oberfläche aus der markierten Stelle, so stimmt sie auch, wenn seit der Meldung weitergetippt wurde.
import { forEachDiagnostic } from "@codemirror/lint";
import type { EditorState } from "@codemirror/state";
import type { LspFix } from "./api";

export const UPPERCASE = "B202";

/** Buchstaben klein, `{CLR}` und andere Angaben in geschweiften Klammern bleiben */
export const lowerString = (s: string): string => s.replace(/\{[^}]*\}|[A-Z]+/g, (m) => (m.startsWith("{") ? m : m.toLowerCase()));

/**
 * Korrekturen für die Zeilen `from..=to` (ab 0): die Zeichenketten dieser Zeilen und, wenn es weitere gibt, alle der Datei.
 * `title(all, count)` liefert die Beschriftung.
 */
export function uppercaseFixes(state: EditorState, from: number, to: number, title: (all: boolean, count: number) => string): LspFix[] {
  const doc = state.doc;
  const alle: LspFix["edits"] = [];
  forEachDiagnostic(state, (d, a, b) => {
    if (d.source !== UPPERCASE) return;
    const ln = doc.lineAt(a); const alt = doc.sliceString(a, Math.min(b, ln.to));
    if (!alt.startsWith('"') || lowerString(alt) === alt) return;
    alle.push({ line: ln.number - 1, endLine: ln.number - 1, from: a - ln.from, to: a - ln.from + alt.length, text: lowerString(alt) });
  });
  const hier = alle.filter((e) => e.line >= from && e.line <= to);
  if (!hier.length) return [];
  const out: LspFix[] = [{ title: title(false, hier.length), edits: hier }];
  if (alle.length > hier.length) out.push({ title: title(true, alle.length), edits: alle });
  return out;
}
