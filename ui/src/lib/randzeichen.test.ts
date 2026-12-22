// SPDX-License-Identifier: GPL-3.0-or-later
// Rand des Code-Editors (DESIGN 6.2): Haltepunkt, Lesezeichen, Fehler, Warnung und Debug-Zeile setzen Klassen an die Zelle der Zeilennummer
import { EditorState } from "@codemirror/state";
import { lineNumberMarkers } from "@codemirror/view";
import { describe, expect, it } from "vitest";
import { extensions, marksEffect, readMarks, setDebugLine } from "./cm";
import { setDiagLines } from "./cm-diag-lines";

const hooks = { onBreakpointClick: () => {}, onGoto: () => {}, wrap: false, cycles: false, lsp: { rel: () => null, target: () => null, jump: () => {}, run: () => {}, say: () => {}, fail: () => {}, includeOpen: () => {} }, fmt: {}, commentToken: () => null } as never;
const klassen = (st: EditorState): Map<number, string[]> => {
  const out = new Map<number, string[]>();
  for (const set of st.facet(lineNumberMarkers)) for (const c = set.iter(); c.value; c.next()) { const l = st.doc.lineAt(c.from).number; out.set(l, [...(out.get(l) ?? []), (c.value as unknown as { elementClass: string }).elementClass].sort()); }
  return out;
};
const neu = () => EditorState.create({ doc: "a\nb\nc\nd\ne\nf\n", extensions: extensions("asm", "x", hooks) });

describe("Rand: Zustände an der Zeilennummer", () => {
  it("Haltepunkt, Lesezeichen und beides", () => {
    const st = neu().update({ effects: marksEffect([2, 4], [3, 4]) }).state;
    expect(klassen(st).get(2)).toEqual(["vc-bp"]);
    expect(klassen(st).get(3)).toEqual(["vc-bm"]);
    expect(klassen(st).get(4)).toEqual(["vc-bm", "vc-bp"]);
    expect(readMarks(st)).toEqual({ breakpoints: [2, 4], bookmarks: [3, 4] });
  });
  it("Fehler vor Warnung in derselben Zeile, Debug-Zeile eigenes Zeichen", () => {
    const st = neu().update({ effects: [setDiagLines.of([[5, "warning"], [5, "error"], [6, "warning"]]), setDebugLine.of(1)] }).state;
    expect(klassen(st).get(5)).toEqual(["vc-err"]);
    expect(klassen(st).get(6)).toEqual(["vc-warn"]);
    expect(klassen(st).get(1)).toEqual(["vc-dbg"]);
    expect(klassen(st.update({ effects: setDebugLine.of(null) }).state).has(1)).toBe(false);
  });
  it("Marken wandern mit dem Text", () => {
    let st = neu().update({ effects: [marksEffect([3], []), setDiagLines.of([[3, "error"]])] }).state;
    st = st.update({ changes: { from: 0, insert: "neu\n" } }).state;
    expect(klassen(st).get(4)).toEqual(["vc-bp", "vc-err"]);
  });
});
