// SPDX-License-Identifier: GPL-3.0-or-later
import { setDiagnostics } from "@codemirror/lint";
import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { lowerString, uppercaseFixes } from "./basic-fix";

describe("B202: in Kleinbuchstaben umwandeln", () => {
  it("lässt Angaben in geschweiften Klammern stehen", () => {
    expect(lowerString('"{CLR}Hallo {Down*3}DU"')).toBe('"{CLR}hallo {Down*3}du"');
  });

  it("korrigiert die Zeile und bietet die ganze Datei an", () => {
    const doc = '10 PRINT "AB";"Cd"\n20 PRINT "EF"\n';
    let st = EditorState.create({ doc });
    const d = (text: string) => ({ from: doc.indexOf(text), to: doc.indexOf(text) + text.length, severity: "warning" as const, message: "", source: "B202" });
    st = st.update(setDiagnostics(st, [d('"AB"'), d('"Cd"'), d('"EF"')])).state;
    const fixes = uppercaseFixes(st, 0, 0, (all, n) => `${all}-${n}`);
    expect(fixes.map((f) => f.title)).toEqual(["false-2", "true-3"]);
    expect(fixes[0]!.edits.map((e) => [e.line, e.from, e.to, e.text])).toEqual([[0, 9, 13, '"ab"'], [0, 14, 18, '"cd"']]);
    expect(uppercaseFixes(st, 2, 2, () => "")).toEqual([]);
  });
});
