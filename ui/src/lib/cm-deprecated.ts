// SPDX-License-Identifier: GPL-3.0-or-later
// Veraltete Direktiven-Namen dezent durchstreichen. Die Stellen liefert der Kern mit den Diagnosen (`lsp:diagnostics`, Feld `deprecated`);
// Hinweis („veraltet, nimm …“) und Korrektur kommen wie bei jedem alten Namen aus der Befehlshilfe.
import { StateEffect, StateField, type EditorState, type Range } from "@codemirror/state";
import { Decoration, EditorView, type DecorationSet } from "@codemirror/view";

export interface DeprecatedSpan { line: number; from: number; to: number }

export const setDeprecated = StateEffect.define<DeprecatedSpan[]>();
const mark = Decoration.mark({ class: "cm-vc-deprecated" });

function ranges(state: EditorState, spans: DeprecatedSpan[]): DecorationSet {
  const out: Range<Decoration>[] = [];
  for (const s of spans) {
    if (s.line + 1 > state.doc.lines) continue;
    const ln = state.doc.line(s.line + 1);
    const from = ln.from + Math.min(s.from, ln.length), to = ln.from + Math.min(s.to, ln.length);
    if (to > from) out.push(mark.range(from, to));
  }
  return Decoration.set(out, true);
}

/** Zwischen zwei Antworten des Kerns wandern die Striche mit dem Text mit */
export const deprecatedField = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(value, tr) {
    let next = value.map(tr.changes);
    for (const e of tr.effects) if (e.is(setDeprecated)) next = ranges(tr.state, e.value);
    return next;
  },
  provide: (f) => EditorView.decorations.from(f),
});
