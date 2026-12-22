// SPDX-License-Identifier: GPL-3.0-or-later
// CodeMirror-6-Bausteine des Code-Editors (E1.1): Färbung und Faltbereiche kommen aus dem Kern (vc-ide-model), Rand mit Haltepunkten und Lesezeichen,
// Suchen/Ersetzen/Gehe zu Zeile mit Oberflächentexten aus dem Katalog. Der Text selbst und sein Verlauf liegen im EditorState.
import { acceptCompletion, closeBrackets, closeBracketsKeymap, completionKeymap } from "@codemirror/autocomplete";
import { cursorMatchingBracket, defaultKeymap, toggleLineComment, history, historyKeymap, indentLess, insertNewlineKeepIndent, insertTab } from "@codemirror/commands";
import { bracketMatching, foldGutter, foldKeymap, foldService, indentUnit } from "@codemirror/language";
import { highlightSelectionMatches, search, searchKeymap } from "@codemirror/search";
import { Compartment, EditorState, Facet, RangeSet, StateEffect, StateField, type Extension } from "@codemirror/state";
import { Decoration, type DecorationSet, drawSelection, EditorView, GutterMarker, gutter, gutters, highlightActiveLine, highlightActiveLineGutter, keymap, lineNumberMarkers, lineNumbers, placeholder } from "@codemirror/view";
import type { ColorLines, TextLang } from "./api";
import { formatOnLeave, type FormatHooks } from "./cm-format";
import { setDiagLines } from "./cm-diag-lines";
import { lspExtensions, type LspHooks } from "./cm-lsp";
import { t } from "./i18n.svelte";

/** Neue Färbung (vom Kern) einsetzen */
export const setColors = StateEffect.define<ColorLines>();
/** Neue Faltbereiche (Zeile ab 0 → letzte Zeile) einsetzen */
export const setFolds = StateEffect.define<[number, number][]>();
/** Zyklenzahl je Zeile (nach einem Build): `[Zeile ab 1, kleinste, größte]` */
export const setCycles = StateEffect.define<[number, number, number][]>();
/** Durch `#if` ausgeschlossene Zeilen (ab 0) grau zeigen (natives BASIC) */
export const setExcluded = StateEffect.define<number[]>();
/** Zeile (ab 1) der Programmausführung bei einer Debug-Sitzung markieren; `null` löscht */
export const setDebugLine = StateEffect.define<number | null>();
const debugField = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(v, tr) { v = v.map(tr.changes); for (const e of tr.effects) if (e.is(setDebugLine)) v = e.value && e.value >= 1 && e.value <= tr.state.doc.lines ? Decoration.set([Decoration.line({ class: "cm-debugline", attributes: { "data-debugline": "1" } }).range(tr.state.doc.line(e.value).from)]) : Decoration.none; return v; },
  provide: (f) => EditorView.decorations.from(f),
});
const toggleMark = StateEffect.define<{ line: number; kind: MarkKind }>();
const replaceMarks = StateEffect.define<{ breakpoints: number[]; bookmarks: number[] }>();

export type MarkKind = "breakpoint" | "bookmark";

const decoCache = new Map<string, Decoration>();
const deco = (kind: string) => { let d = decoCache.get(kind); if (!d) { d = Decoration.mark({ class: `tok-${kind}` }); decoCache.set(kind, d); } return d; };

const colorField = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(v, tr) {
    v = v.map(tr.changes);
    for (const e of tr.effects) if (e.is(setColors)) {
      const doc = tr.state.doc; const out: ReturnType<ReturnType<typeof deco>["range"]>[] = [];
      for (const [i, toks] of e.value) {
        if (i + 1 > doc.lines) break;
        const ln = doc.line(i + 1);
        for (const [a, b, k] of toks) { const from = ln.from + Math.min(a, ln.length), to = ln.from + Math.min(b, ln.length); if (to > from) out.push(deco(k).range(from, to)); }
      }
      v = Decoration.set(out, true);
    }
    return v;
  },
  provide: (f) => EditorView.decorations.from(f),
});

const excludedLine = Decoration.line({ class: "cm-excluded" });
const excludedField = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(v, tr) {
    v = v.map(tr.changes);
    for (const e of tr.effects) if (e.is(setExcluded)) {
      const doc = tr.state.doc;
      v = Decoration.set([...new Set(e.value)].filter((i) => i >= 0 && i < doc.lines).sort((a, b) => a - b).map((i) => excludedLine.range(doc.line(i + 1).from)), true);
    }
    return v;
  },
  provide: (f) => EditorView.decorations.from(f),
});

const foldField = StateField.define<Map<number, number>>({
  create: () => new Map(),
  update(v, tr) { for (const e of tr.effects) if (e.is(setFolds)) v = new Map(e.value); return v; },
});

const foldFromCore = foldService.of((state, lineStart, lineEnd) => {
  const last = state.field(foldField).get(state.doc.lineAt(lineStart).number - 1);
  if (last === undefined || last + 1 > state.doc.lines) return null;
  const to = state.doc.line(last + 1).to;
  return to > lineEnd ? { from: lineEnd, to } : null;
});

// Zeilennummer als Träger der Zustände (DESIGN 6.2): Haltepunkt = rote Kapsel hinter der Nummer, Lesezeichen = Balken unter den Ziffern, Fehler = Wellenlinie, Warnung = Doppellinie, Debug-Zeile = Pfeil rechts der Nummer.
// Die Marken haben kein eigenes DOM; sie setzen nur eine Klasse an die Zelle der Nummer (`elementClass`), das Aussehen steht im Theme unten. Je Zeile höchstens je eines von Haltepunkt und Lesezeichen.
class Mark extends GutterMarker {
  elementClass: string;
  constructor(readonly kind: MarkKind) { super(); this.elementClass = kind === "breakpoint" ? "vc-bp" : "vc-bm"; }
  eq(o: GutterMarker) { return o instanceof Mark && o.kind === this.kind; }
}
const marks = { breakpoint: new Mark("breakpoint"), bookmark: new Mark("bookmark") };

/** Zustand der Nummer: Fehler (Wellenlinie), Warnung (Doppellinie), aktuelle Debug-Zeile (Pfeil) */
class Sign extends GutterMarker {
  elementClass: string;
  constructor(readonly sign: "err" | "warn" | "dbg") { super(); this.elementClass = `vc-${sign}`; }
  eq(o: GutterMarker) { return o instanceof Sign && o.sign === this.sign; }
}
const signs = { err: new Sign("err"), warn: new Sign("warn"), dbg: new Sign("dbg") };
const debugSign = lineNumberMarkers.compute([debugField], (st) => { const c = st.field(debugField).iter(); return c.value ? RangeSet.of([signs.dbg.range(c.from)]) : RangeSet.empty; });
const diagField = StateField.define<RangeSet<Sign>>({
  create: () => RangeSet.empty,
  update(v, tr) {
    v = v.map(tr.changes);
    for (const e of tr.effects) if (e.is(setDiagLines)) {
      const doc = tr.state.doc; const worst = new Map<number, "error" | "warning">();
      for (const [l, sev] of e.value) if (l >= 1 && l <= doc.lines && worst.get(l) !== "error") worst.set(l, sev);
      v = RangeSet.of([...worst].sort((a, b) => a[0] - b[0]).map(([l, sev]) => signs[sev === "error" ? "err" : "warn"].range(doc.line(l).from)), true);
    }
    return v;
  },
  provide: (f) => lineNumberMarkers.from(f),
});

const markField = StateField.define<RangeSet<Mark>>({
  create: () => RangeSet.empty,
  update(v, tr) {
    v = v.map(tr.changes);
    for (const e of tr.effects) {
      if (e.is(replaceMarks)) {
        const doc = tr.state.doc; const r = [] as ReturnType<Mark["range"]>[];
        for (const l of e.value.breakpoints) if (l >= 1 && l <= doc.lines) r.push(marks.breakpoint.range(doc.line(l).from));
        for (const l of e.value.bookmarks) if (l >= 1 && l <= doc.lines) r.push(marks.bookmark.range(doc.line(l).from));
        v = RangeSet.of(r, true);
      } else if (e.is(toggleMark)) {
        const pos = tr.state.doc.line(e.value.line).from; let had = false;
        v = v.update({ filter: (from, _to, val) => { if (from === pos && val.kind === e.value.kind) { had = true; return false; } return true; } });
        if (!had) v = v.update({ add: [marks[e.value.kind].range(pos)] });
      }
    }
    return v;
  },
  provide: (f) => lineNumberMarkers.from(f),
});

// Rand: Zyklenzahl je Zeile (aus dem letzten Build), klein und blass, bewegt sich mit dem Text
class Cyc extends GutterMarker {
  constructor(readonly text: string) { super(); }
  eq(o: GutterMarker) { return o instanceof Cyc && o.text === this.text; }
  toDOM() { const s = document.createElement("span"); s.className = "cyc"; s.textContent = this.text; return s; }
}
const cycField = StateField.define<RangeSet<Cyc>>({
  create: () => RangeSet.empty,
  update(v, tr) {
    v = v.map(tr.changes);
    for (const e of tr.effects) if (e.is(setCycles)) {
      const doc = tr.state.doc; const r = [] as ReturnType<Cyc["range"]>[];
      for (const [l, a, b] of e.value) if (l >= 1 && l <= doc.lines) r.push(new Cyc(a === b ? String(a) : `${a}–${b}`).range(doc.line(l).from));
      v = RangeSet.of(r, true);
    }
    return v;
  },
});

/** Zeilen (ab 1) der Haltepunkte und Lesezeichen eines Zustands */
export function readMarks(state: EditorState): { breakpoints: number[]; bookmarks: number[] } {
  const out = { breakpoints: [] as number[], bookmarks: [] as number[] };
  const c = state.field(markField).iter();
  while (c.value) { const l = state.doc.lineAt(c.from).number; (c.value.kind === "breakpoint" ? out.breakpoints : out.bookmarks).push(l); c.next(); }
  return out;
}
/** Gesetzt in Dateien, die keine Haltepunkte nehmen (Systembibliothek, erzeugte Dateien, dev#134): Textschlüssel des Hinweises. Gilt für jeden Weg (F9, Menü, Rand) */
export const ohneHaltepunkte = Facet.define<string, string | null>({ combine: (v) => v[0] ?? null });
/** Haltepunkt oder Lesezeichen in Zeile `line` (Vorgabe: Cursorzeile) umschalten; liefert, ob die Marke jetzt gesetzt ist */
export function toggleLineMark(view: EditorView, kind: MarkKind, line?: number): boolean {
  const l = line ?? view.state.doc.lineAt(view.state.selection.main.head).number;
  if (kind === "breakpoint" && view.state.facet(ohneHaltepunkte)) return false;
  view.dispatch({ effects: toggleMark.of({ line: l, kind }) });
  return readMarks(view.state)[kind === "breakpoint" ? "breakpoints" : "bookmarks"].includes(l);
}
/** Wie `toggleLineMark`, sagt das Ergebnis aber als Text an (Statusmeldung, Bildschirmleser): der Rand selbst ist für Bildschirmleser verborgen (DESIGN 15) */
export function toggleLineMarkSay(view: EditorView, kind: MarkKind, say: (text: string) => void, line?: number): void {
  const sperre = kind === "breakpoint" ? view.state.facet(ohneHaltepunkte) : null;
  if (sperre) { say(t(sperre)); return; }
  const l = line ?? view.state.doc.lineAt(view.state.selection.main.head).number;
  const on = toggleLineMark(view, kind, l);
  say(t(kind === "breakpoint" ? (on ? "rand-haltepunkt-gesetzt" : "rand-haltepunkt-entfernt") : (on ? "rand-lesezeichen-gesetzt" : "rand-lesezeichen-entfernt"), { n: l }));
}

/** Texte der Such-, Ersetzen- und Gehe-zu-Leiste (CodeMirror fragt sie über `phrases`) */
function phrases(): Record<string, string> {
  return {
    Find: t("cm-find"), Replace: t("cm-replace"), next: t("cm-next"), previous: t("cm-previous"), all: t("cm-all"), "match case": t("cm-match-case"),
    regexp: t("cm-regexp"), "by word": t("cm-by-word"), replace: t("cm-replace-one"), "replace all": t("cm-replace-all"), close: t("cm-close"),
    "current match": t("cm-current-match"), "on line": t("cm-on-line"), "replaced $ matches": t("cm-replaced-n"), "replaced match on line $": t("cm-replaced-one"),
    "Go to line": t("cm-goto-line"), go: t("cm-go"), "Folded lines": t("cm-folded-lines"), "Unfolded lines": t("cm-unfolded-lines"), to: t("cm-to"),
    "folded code": t("cm-folded-code"), unfold: t("cm-unfold"), "Fold line": t("cm-fold-line"), "Unfold line": t("cm-unfold-line"),
    "Selection deleted": t("cm-selection-deleted"), "Control character": t("cm-control-char"),
  };
}

/** Faltmarke im Rand: kräftiges Winkelsymbol (offen: nach unten, gefaltet: nach rechts, farbig hinterlegt) */
function foldMarker(open: boolean): HTMLElement {
  const s = document.createElement("span"); s.className = open ? "vc-fold" : "vc-fold vc-fold-closed"; s.title = open ? t("cm-fold-line") : t("cm-unfold-line");
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg"); svg.setAttribute("viewBox", "0 0 16 16"); svg.setAttribute("width", "14"); svg.setAttribute("height", "14"); svg.setAttribute("aria-hidden", "true");
  const p = document.createElementNS("http://www.w3.org/2000/svg", "path"); p.setAttribute("d", open ? "M3.5 6l4.5 4.5L12.5 6" : "M6 3.5l4.5 4.5L6 12.5"); p.setAttribute("fill", "none"); p.setAttribute("stroke", "currentColor"); p.setAttribute("stroke-width", "2.4"); p.setAttribute("stroke-linecap", "round"); p.setAttribute("stroke-linejoin", "round");
  svg.appendChild(p); s.appendChild(svg); return s;
}

/** Debug-Pfeil als Maske (die Form trägt die Bedeutung, die Farbe kommt aus der Rolle) */
const SIGN_DBG = `url("data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'><path d='M1 1v14l14-7z'/></svg>")`;

/** Randregeln der Zeilennummer-Zelle (DESIGN 6.2): Nummer rechtsbündig, Zelle nur 4 px links und 6 px rechts der Ziffern (kein reservierter Streifen für Zeichen).
 *  Die Zustände tragen Form an der Nummer selbst, nie nur Farbe: Haltepunkt = Kapsel hinter den Ziffern (Ziffern schwarz, halbfett), Lesezeichen = Balken unter den Ziffern,
 *  Fehler = Wellenlinie, Warnung = Doppellinie (beides unter den Ziffern), Debug-Zeile = Pfeil zwischen Nummer und Code.
 *  `zelle` ist der Selektor der Zelle; der Code-Editor setzt damit sein Theme, die Quellansicht des Debuggers ihr Stylesheet (`randCss`): eine Quelle für beide. */
export function randRegeln(zelle: string): Record<string, Record<string, string>> {
  return {
    [zelle]: { position: "relative", zIndex: "0", minWidth: "0", padding: "0 6px 0 4px", textAlign: "right", fontVariantNumeric: "tabular-nums", cursor: "pointer" },
    // Debug-Pfeil: im Abstand zwischen letzter Ziffer und Code (6 px Innenabstand rechts), die Fläche der Zelle und das Zeilenband bleiben
    [`${zelle}::before`]: { content: '""', display: "none", position: "absolute", right: "0", top: "50%", width: "4px", height: "9px", marginTop: "-4.5px", backgroundColor: "var(--debug-pfeil)", WebkitMask: `${SIGN_DBG} center/100% 100% no-repeat`, mask: `${SIGN_DBG} center/100% 100% no-repeat` },
    [`${zelle}.vc-dbg::before`]: { display: "block" },
    [`${zelle}.vc-dbg`]: { backgroundColor: "var(--debugzeile)", color: "var(--text)", fontWeight: "600" },
    // Fehler und Warnung: Linie unter den Ziffern (Form: Welle bzw. Striche), Ziffern in Textfarbe
    [`${zelle}.vc-err, ${zelle}.vc-warn`]: { color: "var(--text)", textDecorationLine: "underline", textDecorationThickness: "2px", textUnderlineOffset: "2px" },
    [`${zelle}.vc-err`]: { textDecorationStyle: "wavy", textDecorationColor: "var(--err)" },
    [`${zelle}.vc-warn`]: { textDecorationStyle: "double", textDecorationThickness: "1px", textDecorationColor: "var(--warn)" },
    // Haltepunkt: Kapsel hinter der Nummer; Vorschau (Zeiger darüber): nur der Umriss
    [`${zelle}::after`]: { content: '""', display: "none", position: "absolute", left: "0", right: "2px", top: "1px", bottom: "1px", borderRadius: "999px", zIndex: "-1" },
    [`${zelle}:hover::after`]: { display: "block", boxShadow: "inset 0 0 0 1px var(--mk-bp)", opacity: "0.7" },
    [`${zelle}.vc-bp::after`]: { display: "block", backgroundColor: "var(--mk-bp)", boxShadow: "none", opacity: "1" },
    [`${zelle}.vc-bp.vc-dbg::after`]: { right: "4px" },   // Kapsel gibt dem Debug-Pfeil rechts daneben Platz
    [`${zelle}.vc-bp`]: { color: "var(--schwarz)", fontWeight: "600" },
    [`${zelle}.vc-bp.vc-err, ${zelle}.vc-bp.vc-warn`]: { textDecorationColor: "var(--schwarz)" },   // auf der roten Kapsel zeichnet die Linie in Ziffernfarbe
    // Lesezeichen: 2-px-Balken unter den Ziffern (Fläche statt Textlinie, damit Fehler und Warnung ihre Linie daneben behalten)
    [`${zelle}.vc-bm:not(.vc-bp)`]: { color: "var(--text)", backgroundImage: "linear-gradient(var(--mk-bm), var(--mk-bm))", backgroundRepeat: "no-repeat", backgroundPosition: "4px calc(100% - 1px)", backgroundSize: "calc(100% - 10px) 2px" },
    [`${zelle}.vc-bp.vc-bm::after`]: { boxShadow: "0 0 0 2px var(--mk-bm)" },
  };
}
/** Dieselben Regeln als CSS-Text (für Ansichten außerhalb von CodeMirror) */
export function randCss(zelle: string): string {
  const kebab = (k: string) => k.replace(/[A-Z]/g, (c) => "-" + c.toLowerCase());
  return Object.entries(randRegeln(zelle)).map(([sel, r]) => `${sel}{${Object.entries(r).map(([k, v]) => `${kebab(k)}:${v}`).join(";")}}`).join("\n");
}

const theme = EditorView.theme({
  "&": { height: "100%", color: "var(--text)", backgroundColor: "var(--codebg)", fontSize: "var(--ed-size, 13px)" },
  ".cm-scroller": { fontFamily: "var(--font-mono)", lineHeight: "var(--ed-lh, 1.35)", fontVariantLigatures: "none" },
  ".cm-content": { caretColor: "var(--accent2)", padding: "6px 0" },
  ".cm-cursor, .cm-dropCursor": { borderLeftColor: "var(--accent2)", borderLeftWidth: "2px" },
  "&.cm-focused": { outline: "none" },
  ".cm-gutters": { backgroundColor: "var(--codebg)", color: "var(--faint)", border: "none" },
  ".cm-excluded": { opacity: "0.42" },
  ".cm-activeLine": { backgroundColor: "var(--accentbg)" },
  ".cm-debugline": { backgroundColor: "var(--debugzeile)", boxShadow: "inset 3px 0 0 var(--debugzeile-rand)" },
  ".cm-activeLineGutter": { backgroundColor: "transparent", color: "var(--text)" },
  "&.cm-focused .cm-selectionBackground, .cm-selectionBackground, ::selection": { backgroundColor: "var(--selbg) !important" },
  ".cm-selectionMatch": { backgroundColor: "var(--line2)" },
  ".cm-matchingBracket": { outline: "1px solid var(--accent)", backgroundColor: "transparent" },
  ".cm-nonmatchingBracket": { outline: "1px solid var(--err)" },
  ".cm-foldPlaceholder": { backgroundColor: "var(--accentbg)", border: "1px solid var(--accent)", color: "var(--text)", fontWeight: "700", padding: "0 8px", margin: "0 4px", borderRadius: "4px", cursor: "pointer" },
  // Karten und Listen der Sprachdienste folgen dem Farbschema (Standardfarben von CodeMirror sind hell und gewinnen sonst)
  ".cm-tooltip": { backgroundColor: "var(--raise)", color: "var(--text)", border: "1px solid var(--line2)" },
  ".cm-tooltip.cm-tooltip-autocomplete > ul": { fontFamily: "var(--font-mono)", color: "var(--text)" },
  ".cm-tooltip.cm-tooltip-autocomplete > ul > li": { color: "var(--text)" },
  ".cm-tooltip.cm-tooltip-autocomplete > ul > li[aria-selected]": { backgroundColor: "var(--accentbg)", color: "var(--text)" },
  ".cm-completionDetail": { color: "var(--dim)" },
  ".cm-completionInfo": { backgroundColor: "var(--raise)", color: "var(--text)" },
  ".cm-panels": { backgroundColor: "var(--raise)", color: "var(--text)", borderBottom: "1px solid var(--line)" },
  ".cm-panel.cm-search": { padding: "6px 8px 6px 8px", fontFamily: "var(--font-ui)", fontSize: "12.5px" },
  ".cm-panel.cm-search input, .cm-panel.cm-search button": { fontFamily: "var(--font-ui)", fontSize: "12.5px", borderRadius: "6px", border: "1px solid var(--line2)", background: "var(--card)", color: "var(--text)", padding: "3px 8px" },
  ".cm-panel.cm-search input:focus-visible, .cm-panel.cm-search button:focus-visible": { boxShadow: "var(--focus)", outline: "none" },
  // Treffer der Suche: gelbe Fläche, Text darauf immer dunkel bzw. hell genug (WCAG AA), auch über gefärbtem Kommentar- und Befehlstext
  ".cm-searchMatch": { backgroundColor: "var(--find-bg)", outline: "1px solid var(--find-line)", borderRadius: "2px", color: "var(--text) !important", fontStyle: "normal !important" },
  ".cm-searchMatch span": { color: "var(--text) !important", fontStyle: "normal !important" },
  ".cm-searchMatch-selected": { backgroundColor: "var(--find-sel)", outline: "2px solid var(--text)", color: "var(--find-sel-text) !important" },
  ".cm-searchMatch-selected, .cm-searchMatch-selected span": { color: "var(--find-sel-text) !important", fontStyle: "normal !important" },
  // Ränder (DESIGN 6.2, Variante V1 „Faltpfeil links“): Zyklen (nur auf Wunsch) | Faltpfeil | Zeilennummer (rechtsbündig, direkt am Code, kein Streifen für Zeichen) | Code. Die Nummer trägt Haltepunkt, Lesezeichen, Fehler, Warnung und Debug-Zeile.
  ".cm-foldGutter": { width: "16px", overflow: "hidden" },
  ".cm-foldGutter .cm-gutterElement": { cursor: "pointer", display: "flex", alignItems: "flex-start", justifyContent: "center", paddingTop: "1px" },
  ".vc-fold": { display: "inline-flex", alignItems: "center", justifyContent: "center", width: "16px", height: "18px", color: "var(--dim)", borderRadius: "5px", padding: "0 !important" },
  ".vc-fold:hover": { color: "var(--accent2)", backgroundColor: "var(--accentbg)" },
  ".vc-fold-closed": { color: "var(--accent2)", backgroundColor: "var(--accentbg)", boxShadow: "inset 0 0 0 1px var(--accent)" },
  ".cm-gutter-cyc": { color: "var(--faint)", fontSize: "11px", textAlign: "right" },
  ".cm-gutter-cyc .cyc": { opacity: "0.85" },
  ".cm-gutter-cyc .cyc:not(:empty)": { paddingRight: "4px" },   // Abstand zur Zeilennummer nur, wenn Zyklen da sind: ohne Zyklen ist der Rand 0 px breit
  ".cm-line": { padding: "0 2px 0 2px" },   // 2 px Innenabstand + 6 px rechts der Nummer = 8 px (ein Zeichen) zwischen Nummer und Code
  ...randRegeln(".cm-lineNumbers .cm-gutterElement"),   // Zeilennummer samt Zeichen, Kapsel und Unterstrich: gemeinsam mit der Quellansicht des Debuggers
});

/** Zeilenumbruch (ansicht-weit, je Zustand umkonfigurierbar) */
export const wrapCompartment = new Compartment();
/** Sprachabhängiges: Texte der Suchleiste (`phrases`) und die Beschriftung des Eingabefelds; wird beim Sprachwechsel neu gesetzt */
export const langCompartment = new Compartment();
export const langExtension = (aria: string): Extension => [EditorState.phrases.of(phrases()), EditorView.contentAttributes.of({ "aria-label": aria, spellcheck: "false", autocorrect: "off", autocapitalize: "off", "aria-multiline": "true" })];
// Mit Umbruch gibt es kein waagerechtes Scrollen: die Ränder brauchen dann nicht zu kleben (`position: sticky`), das spart beim Scrollen unter WebKitGTK Zeichenarbeit (dev#54)
export const wrapExtension = (on: boolean): Extension => (on ? [EditorView.lineWrapping, gutters({ fixed: false })] : []);
/** Zyklen-Rand ein/aus, nur für Assembler-Quelltext (Ansicht ▸ Zyklen anzeigen); der Rand liegt ganz links, vor den Zeilennummern, damit der Codeanfang nicht wandert */
export const cycCompartment = new Compartment();
export const cycExtension = (on: boolean): Extension => (on ? gutter({ class: "cm-gutter-cyc", markers: (v) => v.state.field(cycField), initialSpacer: () => new Cyc("00–00") }) : []);   // feste Breite von Anfang an (auch vor dem ersten Build und bei Zeilen ohne Zyklen): der Codeanfang wandert nach einem Build nicht

export interface Hooks { onBreakpointClick: (line: number, shift: boolean) => void; onGoto: () => void; wrap: boolean; cycles: boolean; lsp: LspHooks; fmt: FormatHooks; commentToken: () => string | null }

/** Alle Erweiterungen eines Textes; `aria` ist die Beschriftung des Eingabefelds */
export function extensions(lang: TextLang, aria: string, hooks: Hooks): Extension {
  return [
    wrapCompartment.of(wrapExtension(hooks.wrap)), theme, colorField, excludedField, foldField, foldFromCore, markField, debugField, diagField, debugSign,
    history(), drawSelection(), highlightActiveLine(), highlightActiveLineGutter(), highlightSelectionMatches(),
    cycField, cycCompartment.of(cycExtension(hooks.cycles && lang === "asm")),   // Zyklen ganz links, vor den Zeilennummern
    foldGutter({ foldingChanged: (u) => u.transactions.some((tr) => tr.effects.some((e) => e.is(setFolds))), markerDOM: (open) => foldMarker(open) }),   // Faltpfeil links der Nummer, immer sichtbar
    lineNumbers({ domEventHandlers: { mousedown: (v, b, e) => { if ((e as MouseEvent).button !== 0) return false; e.preventDefault(); hooks.onBreakpointClick(v.state.doc.lineAt(b.from).number, (e as MouseEvent).shiftKey); return true; } } }),   // Klick auf die Zeilennummer setzt/entfernt den Haltepunkt, Umschalt-Klick das Lesezeichen
    bracketMatching(), closeBrackets(),
    EditorState.languageData.of(() => [{ closeBrackets: { brackets: ["(", "[", "{", '"'], before: ")]}:;>,.'\" \t+-*/<=#&|" } }]),
    ...lspExtensions(hooks.lsp), formatOnLeave(hooks.fmt),
    EditorState.languageData.of(() => { const c = hooks.commentToken(); return c ? [{ commentTokens: { line: c } }] : []; }),
    indentUnit.of("\t"), EditorState.tabSize.of(4), langCompartment.of(langExtension(aria)),
    search({ top: true }),
    keymap.of([
      { key: "Enter", run: insertNewlineKeepIndent },
      { key: "Tab", run: (v) => acceptCompletion(v) || insertTab(v), shift: indentLess },
      { key: "Mod-F2", run: (v) => { toggleLineMarkSay(v, "bookmark", hooks.lsp.say); return true; } },
      { key: "Mod-Alt-k", run: (v) => { toggleLineMarkSay(v, "bookmark", hooks.lsp.say); return true; } },
      { key: "Mod-Alt-j", run: (v) => { jumpBookmark(v, 1); return true; } },
      { key: "Mod-Alt-h", run: (v) => { jumpBookmark(v, -1); return true; } },
      { key: "F2", run: (v) => { jumpBookmark(v, 1); return true; } },
      { key: "Shift-F2", run: (v) => { jumpBookmark(v, -1); return true; } },
      { key: "F9", run: (v) => { toggleLineMarkSay(v, "breakpoint", hooks.lsp.say); return true; } },
      { key: "Mod-/", run: toggleLineComment },
      { key: "Mod-Alt-c", run: toggleLineComment },
      { key: "Ctrl-m", run: cursorMatchingBracket },
      { key: "Mod-l", run: () => { hooks.onGoto(); return true; } },
      ...closeBracketsKeymap, ...completionKeymap, ...foldKeymap, ...searchKeymap, ...historyKeymap, ...defaultKeymap,
    ]),
    placeholder(""),
  ];
}

/** Zum nächsten (dir = 1) oder vorigen Lesezeichen springen, rundum */
export function jumpBookmark(view: EditorView, dir: 1 | -1): boolean {
  const lines = readMarks(view.state).bookmarks.sort((a, b) => a - b);
  if (!lines.length) return false;
  const cur = view.state.doc.lineAt(view.state.selection.main.head).number;
  const next = dir === 1 ? (lines.find((l) => l > cur) ?? lines[0]!) : ([...lines].reverse().find((l) => l < cur) ?? lines[lines.length - 1]!);
  const pos = view.state.doc.line(next).from;
  view.dispatch({ selection: { anchor: pos }, scrollIntoView: true });
  return true;
}

export function marksEffect(breakpoints: number[], bookmarks: number[]): StateEffect<unknown> { return replaceMarks.of({ breakpoints, bookmarks }); }
