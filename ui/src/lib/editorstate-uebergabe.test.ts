// SPDX-License-Identifier: GPL-3.0-or-later
// Probe zu den abdockbaren Fenstern (dev#116): Lässt sich der Zustand eines Code-Reiters an ein anderes Fenster übergeben? Der Code-Editor ist
// noch nicht abdockbar; die Probe hält fest, was `toJSON`/`fromJSON` mitnimmt und was das empfangende Fenster selbst nachsetzen muss. Das Zeilenende
// (LF/CRLF) steckt nicht im Zustand, sondern am Reiter (`Tab.eol`) und muss neben ihm mitreisen.
import { history, historyField, redo, redoDepth, undo, undoDepth } from "@codemirror/commands";
import { EditorSelection, EditorState, type Transaction } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { extensions, marksEffect, readMarks, type Hooks } from "./cm";

const felder = { history: historyField };
const hooks = { onBreakpointClick: () => {}, onGoto: () => {}, wrap: false, cycles: true, lsp: {}, fmt: {}, commentToken: () => ";" } as unknown as Hooks;

/** Zustand verschicken wie über die Brücke: nur Text */
function hinueber(st: EditorState, ext: Parameters<typeof EditorState.create>[0]): { zustand: EditorState; bytes: number } {
  const text = JSON.stringify(st.toJSON(felder));
  return { zustand: EditorState.fromJSON(JSON.parse(text), ext, felder), bytes: text.length };
}
const schreib = (st: EditorState, from: number, insert: string, userEvent = "input.paste") => st.update({ changes: { from, insert }, userEvent }).state;
function zurueck(st: EditorState, was: typeof undo): EditorState {
  let neu = st; was({ state: st, dispatch: (tr: Transaction) => { neu = tr.state; } }); return neu;
}

describe("Übergabe eines EditorState", () => {
  it("nimmt Text, Auswahl und den Rückgängig-Verlauf in beide Richtungen mit", () => {
    const ext = { extensions: [history(), EditorState.allowMultipleSelections.of(true)] };
    let st = EditorState.create({ doc: "lda #1\nsta $d020\nrts\n", ...ext });
    st = schreib(st, 0, "; eins\n"); st = schreib(st, st.doc.length, "; zwei\n"); st = schreib(st, 7, "; drei\n");
    st = zurueck(st, undo);
    st = st.update({ selection: EditorSelection.create([EditorSelection.range(2, 5), EditorSelection.cursor(9)], 1) }).state;
    const { zustand } = hinueber(st, ext);
    expect(zustand.doc.toString()).toBe(st.doc.toString());
    expect(zustand.selection.toJSON()).toEqual(st.selection.toJSON());
    expect([undoDepth(zustand), redoDepth(zustand)]).toEqual([undoDepth(st), redoDepth(st)]);
    expect([undoDepth(zustand), redoDepth(zustand)]).toEqual([2, 1]);
    let a = st, b = zustand;
    for (const was of [redo, undo, undo, undo, redo]) { a = zurueck(a, was); b = zurueck(b, was); expect(b.doc.toString()).toBe(a.doc.toString()); }
  });

  it("geht mit den Erweiterungen des Code-Editors; Haltepunkte und Lesezeichen setzt das Ziel selbst", () => {
    const ext = { extensions: extensions("asm", "Probe", hooks) };
    let st = EditorState.create({ doc: "start:\n\tlda #1\n\tsta $d020\n\trts\n", ...ext });
    st = st.update({ effects: marksEffect([2, 4], [3]) }).state;
    st = schreib(st, 0, "; Kopf\n");
    const marken = readMarks(st);
    expect(marken).toEqual({ breakpoints: [3, 5], bookmarks: [4] });
    const { zustand } = hinueber(st, ext);
    // Decorations und Ränder sind nicht Teil von toJSON: ohne Nachsetzen wären die Marken weg
    expect(readMarks(zustand)).toEqual({ breakpoints: [], bookmarks: [] });
    const nach = zustand.update({ effects: marksEffect(marken.breakpoints, marken.bookmarks) }).state;
    expect(readMarks(nach)).toEqual(marken);
    expect(undoDepth(nach)).toBe(1);
    expect(zurueck(nach, undo).doc.toString()).toBe("start:\n\tlda #1\n\tsta $d020\n\trts\n");
  });

  it("bleibt bei einer großen Datei mit langem Verlauf handlich", () => {
    const ext = { extensions: [history()] };
    let st = EditorState.create({ doc: "\tlda #$00\t; Zeile mit etwas Kommentar\n".repeat(10_000), ...ext });
    for (let i = 0; i < 500; i++) st = schreib(st, (i * 997) % st.doc.length, "; x\n");
    const { zustand, bytes } = hinueber(st, ext);
    expect(zustand.doc.length).toBe(st.doc.length);
    expect(undoDepth(zustand)).toBe(undoDepth(st));
    console.info(`EditorState: ${st.doc.length} Zeichen Text, ${undoDepth(st)} Schritte Verlauf, ${bytes} Zeichen JSON`);
  });
});
