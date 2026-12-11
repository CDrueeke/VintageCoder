// SPDX-License-Identifier: GPL-3.0-or-later
import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { deprecatedField, setDeprecated } from "./cm-deprecated";

function spans(state: EditorState): [number, number][] {
  const out: [number, number][] = [];
  state.field(deprecatedField).between(0, state.doc.length, (from, to) => { out.push([from, to]); });
  return out;
}

describe("veraltete Direktiven-Namen", () => {
  it("setzt die Stellen, verwirft Ungültiges, wandert mit dem Text und lässt sich leeren", () => {
    let st = EditorState.create({ doc: ".rta a\nnop\n", extensions: [deprecatedField] });
    st = st.update({ effects: setDeprecated.of([{ line: 0, from: 0, to: 4 }, { line: 9, from: 0, to: 4 }, { line: 1, from: 7, to: 9 }]) }).state;
    expect(spans(st)).toEqual([[0, 4]]);
    st = st.update({ changes: { from: 0, insert: "  " } }).state;
    expect(spans(st)).toEqual([[2, 6]]);
    st = st.update({ effects: setDeprecated.of([]) }).state;
    expect(spans(st)).toEqual([]);
  });
});
