// SPDX-License-Identifier: GPL-3.0-or-later
// CodeMirror-Anbindung der Sprachdienste (E1.2): Wellenlinien für Diagnosen (das Zeichen links der Zeilennummer setzt cm.ts), Karte beim Daraufzeigen (Fehlerkarte mit „Korrigieren“ und Befehlshilfe),
// Vervollständigung, Gehe zu Definition. Alles fragt den Kern (`lsp_*`); der Kern kennt Zeichen, hier gelten UTF-16-Einheiten.
import { autocompletion, type Completion, type CompletionContext, type CompletionResult } from "@codemirror/autocomplete";
import { isolateHistory } from "@codemirror/commands";
import { closeSearchPanel } from "@codemirror/search";
import { forEachDiagnostic, linter, nextDiagnostic, previousDiagnostic, type Diagnostic } from "@codemirror/lint";
import { StateEffect, StateField, type Extension } from "@codemirror/state";
import { closeHoverTooltips, EditorView, hoverTooltip, keymap, showTooltip, tooltips, type Tooltip } from "@codemirror/view";
import { altIstGedrueckt, befehlshilfe, hilfeErlaubt, ruheMs, setzeAlt } from "./befehlshilfe";
import { deprecatedField } from "./cm-deprecated";
import { UPPERCASE, uppercaseFixes } from "./basic-fix";
import { call, type LspFix,type LspHover, type LspItem, type TextLang } from "./api";
import { t } from "./i18n.svelte";
import { lspFlush } from "./lsp.svelte";
import { hoverKarte, renderMd, zerlegeHover } from "./md";

import { includePfadAn, relativerPfad, systemPfadAn } from "./include-sprung";
import { SYSTEM } from "./system";
export interface LspHooks {
  /** Pfad des gezeigten Reiters, wenn er Sprachdienste hat (Assembler), sonst null */
  rel(state?: import("@codemirror/state").EditorState): string | null;
  /** Pfad (bei unbenannten Reitern leer) und Art des gezeigten Reiters, wenn Karten und Zeichennamen möglich sind (Assembler, BASIC), sonst null */
  target(state?: import("@codemirror/state").EditorState): { rel: string; lang: TextLang } | null;
  /** Zu Datei, Zeile (ab 0) und Spalte springen */
  jump(rel: string, line: number, col: number): void;
  /** Befehl der Befehlstabelle ausführen (Kontextmenü) */
  run(id: string): void;
  /** Meldung zeigen (Fehler sichtbar) */
  say(text: string, error?: boolean): void;
  /** Fehler des Kerns zeigen */
  fail(e: unknown): void;
  /** Eingebundene Datei öffnen (Medium im Editor, Quelltext im Code-Editor) oder im Projektbaum zeigen; `from` ist die einbindende Datei */
  includeOpen(from: string, path: string, how: "open" | "reveal"): void;
  /** Datei der Systembibliothek (Pfad wie in `#include <…>`) als eigene Kopie ins Projekt legen; Pfad im Projekt oder null (Fehler sind gemeldet), `neu` false: gab es schon */
  systemKopieren(pfad: string): Promise<{ rel: string; neu: boolean } | null>;
}

const posOf = (view: EditorView, pos: number): { line: number; col: number } => { const ln = view.state.doc.lineAt(pos); return { line: ln.number - 1, col: pos - ln.from }; };

/** Quick-Fix anwenden: alle Änderungen in einem Schritt (ein Rückgängig) */
export function applyFix(view: EditorView, fix: LspFix): void {
  const doc = view.state.doc;
  const changes = fix.edits.filter((e) => e.line + 1 <= doc.lines).map((e) => { const ln = doc.line(e.line + 1); const le = doc.line(Math.min(e.endLine + 1, doc.lines)); return { from: ln.from + Math.min(e.from, ln.length), to: le.from + Math.min(e.to, le.length), insert: e.text }; });
  if (changes.length) view.dispatch({ changes, userEvent: "fix", annotations: isolateHistory.of("full") });   // eigener Rückgängig-Schritt (nicht mit dem Tippen davor verbunden)
}

/** Korrekturen ohne Sprachdienst (natives BASIC): Großbuchstaben in Zeichenketten (B202) */
const basicFixes = (view: EditorView, from: number, to: number): LspFix[] => uppercaseFixes(view.state, from, to, (all, n) => (all ? t("basicfix-klein-alle", { n }) : t("basicfix-klein")));

export async function fixesAt(view: EditorView, rel: string, line: number): Promise<LspFix[]> {
  await lspFlush(rel);
  return call("lsp_fixes", { rel, from: line, to: line });
}

function card(): HTMLDivElement { const d = document.createElement("div"); d.className = "vc-card"; return d; }

function diagCard(view: EditorView, hooks: LspHooks, d: Diagnostic, fixes: LspFix[]): HTMLElement {
  const c = document.createElement("div"); const sevNr = ({ error: 1, warning: 2, info: 3, hint: 4 } as Record<string, number>)[d.severity] ?? 1; c.className = `vc-diag vc-diag-${sevNr}`;
  const h = document.createElement("div"); h.className = "vc-diag-head";
  const sev = document.createElement("span"); sev.className = "vc-diag-sev"; sev.textContent = t(`diag-sev-${sevNr}`);
  const code = document.createElement("span"); code.className = "vc-diag-code"; code.textContent = d.source ?? "";
  h.append(sev, code); c.appendChild(h);
  const m = document.createElement("div"); m.className = "vc-diag-msg"; m.textContent = d.message; c.appendChild(m);
  if (fixes.length) c.appendChild(fixRow(view, fixes));
  void hooks; return c;
}

function fixRow(view: EditorView, fixes: LspFix[]): HTMLElement {
  const row = document.createElement("div"); row.className = "vc-diag-actions";
  for (const f of fixes) {
    const b = document.createElement("button"); b.type = "button"; b.className = "btn"; b.textContent = f.title;
    b.onclick = () => { applyFix(view, f); view.focus(); };
    row.appendChild(b);
  }
  return row;
}

import { popupMenu } from "./popupmenu";
export { popupMenu };
export type { MenuItem } from "./popupmenu";

/** Korrigieren (⌘.): Vorschläge zur Cursorzeile in einem kleinen Menü am Cursor; ohne Vorschlag eine sichtbare Meldung */
export async function quickFix(view: EditorView, hooks: LspHooks): Promise<void> {
  const rel = hooks.rel(); if (!rel && hooks.target()?.lang !== "basic") { hooks.say(t("lsp-keine-dienste"), true); return; }
  const sel = view.state.selection.main; const doc = view.state.doc;
  const from = doc.lineAt(sel.from).number - 1, to = doc.lineAt(sel.to).number - 1;
  let fixes: LspFix[];
  try { if (rel) { await lspFlush(rel); fixes = await call("lsp_fixes", { rel, from, to }); } else fixes = basicFixes(view, from, to); } catch (e) { hooks.fail(e); return; }
  if (!fixes.length) { hooks.say(t("lsp-keine-korrektur"), true); return; }
  const at = view.coordsAtPos(sel.head) ?? { left: 100, bottom: 100 };
  popupMenu(view, at.left, at.bottom + 4, t("cmd-korrigieren"), fixes.map((f) => ({ label: f.title, run: () => applyFix(view, f) })));
}

/** Zuletzt gesehene Mausposition: die Ruhezeit der Maus misst die Karte selbst, damit sich die Stufe der Befehlshilfe ohne Neuaufbau ändern lässt */
const maus: { x: number; y: number; zeit: number; ziel: Element | null } = { x: 0, y: 0, zeit: 0, ziel: null };
let installiert = false;
const wartePause = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));
/** Wartet, bis die Maus `ms` lang geruht hat; `false`, wenn sie in der Zwischenzeit weggezogen ist */
async function ruheAbwarten(view: EditorView, ms: number): Promise<boolean> {
  for (let i = 0; i < 40; i++) {
    const rest = ms - (Date.now() - maus.zeit); if (rest <= 0) return true;
    await wartePause(rest + 5);
    if (!view.dom.isConnected) return false;
  }
  return true;
}
const hilfeKartenDa = () => !!document.querySelector(".cm-tooltip-hover .vc-card[data-hilfe]");
const kartenDa = () => !!document.querySelector(".cm-tooltip-hover");
/** Editor unter der Maus (oder null) */
function mausEditor(): EditorView | null { const z = maus.ziel; if (!z || !z.isConnected) return null; const c = z.closest(".cm-content"); return c ? EditorView.findFromDOM(c as HTMLElement) : null; }
/** Hover neu anstoßen, ohne dass die Maus sich bewegt (Taste gedrückt oder losgelassen): derselbe Weg wie eine Mausbewegung */
function hoverAnstossen(alt: boolean): void {
  const z = maus.ziel; if (!z || !z.isConnected || !mausEditor()) return;
  z.dispatchEvent(new MouseEvent("mousemove", { clientX: maus.x, clientY: maus.y, bubbles: true, cancelable: true, altKey: alt }));
}
/** Alt oder Option gedrückt oder losgelassen: nur in der Stufe „Mit Alt / Option“ ändert sich die Karte (Befehlshilfe kommt oder geht; eine Fehlerkarte bleibt als Fehlerkarte) */
function altGeaendert(an: boolean): void {
  if (befehlshilfe() !== "alt") return;
  const v = mausEditor(); if (!v) return;
  if (an ? kartenDa() && !hilfeKartenDa() : hilfeKartenDa()) v.dispatch({ effects: closeHoverTooltips });
  hoverAnstossen(an);
}
function installiere(): void {
  if (installiert || typeof window === "undefined") return; installiert = true;
  window.addEventListener("mousemove", (e) => { maus.x = e.clientX; maus.y = e.clientY; maus.zeit = Date.now(); maus.ziel = e.target as Element | null; }, true);
  document.addEventListener("mouseleave", () => { maus.ziel = null; });
  window.addEventListener("keydown", (e) => { if (e.key === "Alt" && !altIstGedrueckt()) { setzeAlt(true); altGeaendert(true); } }, true);
  window.addEventListener("keyup", (e) => { if (e.key === "Alt" && altIstGedrueckt()) { setzeAlt(false); altGeaendert(false); } }, true);
  window.addEventListener("blur", () => { if (altIstGedrueckt()) { setzeAlt(false); altGeaendert(false); } });
}

interface Sammlung { diags: Diagnostic[]; info: LspHover | null; fixes: LspFix[]; from: number; to: number }
function diagnosenAn(view: EditorView, pos: number): { diags: Diagnostic[]; from: number; to: number } {
  const diags: Diagnostic[] = []; let from = pos, to = pos;
  forEachDiagnostic(view.state, (d, f, t2) => { if (pos >= f && pos <= Math.max(t2, f + 1)) { diags.push(d); from = Math.min(from === pos ? f : from, f); to = Math.max(to, t2); } });
  return { diags, from, to };
}
/** Inhalt der Karte holen: Fehlermeldungen der Wellenlinie, Vorschläge und (wenn gewünscht) die Befehlshilfe des Sprachdienstes bzw. `text_hover` */
async function sammle(view: EditorView, hooks: LspHooks, pos: number, mitHilfe: boolean): Promise<Sammlung | null> {
  const rel = hooks.rel(view.state); const tg = hooks.target(view.state); if (!tg) return null;
  const dg = diagnosenAn(view, pos);
  let info: LspHover | null = null; let fixes: LspFix[] = [];
  const p = posOf(view, pos);
  // Die Fehlerkarte darf nie an der Befehlshilfe hängen: scheitert eine Anfrage, bleibt die Meldung der Wellenlinie trotzdem stehen (und der Fehler wird sichtbar gemeldet)
  if (mitHilfe) {
    try {
      if (rel) { await lspFlush(rel); info = await call("lsp_hover", { rel, line: p.line, col: p.col }); }
    } catch (e) { hooks.fail(e); }
  }
  if (mitHilfe || dg.diags.length) { try { if (rel) fixes = await call("lsp_fixes", { rel, from: p.line, to: p.line }); else if (tg.lang === "basic") fixes = basicFixes(view, p.line, p.line); } catch (e) { hooks.fail(e); } }
  if (mitHilfe) {
    try {
      // Zeichenangaben {clr} in Zeichenketten und Zahlen, Register und Wertzerlegung im BASIC kommen nicht vom Sprachdienst
      if (!info) info = await call("text_hover", { rel: tg.rel, lang: tg.lang, text: view.state.doc.toString(), line: p.line, col: p.col });
    } catch (e) { hooks.fail(e); }
  }
  if (!dg.diags.length && !info) return null;
  let from = pos, to = pos;
  if (info) { const doc = view.state.doc; if (info.line + 1 <= doc.lines) { const ln = doc.line(info.line + 1); from = ln.from + Math.min(info.from, ln.length); to = ln.from + Math.min(info.to, ln.length); } }
  if (dg.diags.length) { from = Math.min(from, dg.from); to = Math.max(to, dg.to); }
  return { diags: dg.diags, info, fixes, from, to };
}
/** Karte bauen; `data-hilfe` markiert, dass die Befehlshilfe darin steht (nur die verschwindet beim Loslassen von Alt) */
function baueKarte(view: EditorView, hooks: LspHooks, s: Sammlung): HTMLElement {
  const dom = card();
  // ohne Sprachdienst gehören die Korrekturen nur zu B202 und stehen einmal in der Karte
  const ohneDienst = !hooks.rel(view.state), erste = s.diags.findIndex((d) => d.source === UPPERCASE);
  s.diags.forEach((d, i) => dom.appendChild(diagCard(view, hooks, d, !ohneDienst || i === erste ? s.fixes : [])));
  if (s.info) { dom.dataset.hilfe = "1"; dom.appendChild(hoverKarte(s.info.markdown, t("hover-karte-label", { name: zerlegeHover(s.info.markdown).title || t("hover-karte-hilfe") }))); }
  const hoverFixes = s.diags.length ? [] : s.fixes;   // Vorschläge ohne Meldung (alter Direktivenname) hängen an der Befehlshilfe
  if (s.info && hoverFixes.length) dom.appendChild(fixRow(view, hoverFixes));
  return dom;
}

function hover(hooks: LspHooks): Extension {
  installiere();
  // Die Ruhezeit steuert `ruheAbwarten` nach der gewählten Stufe; CodeMirror fragt früh an (100 ms), damit die Stufe ohne Neuaufbau der Editoren wechseln kann
  return hoverTooltip(async (view, pos): Promise<Tooltip | null> => {
    if (!hooks.target(view.state)) return null;
    const hatDiag = diagnosenAn(view, pos).diags.length > 0;
    let hilfe = hilfeErlaubt(); if (!hatDiag && !hilfe) return null;   // Fehlerkarten erscheinen immer, die Befehlshilfe nach der Stufe
    if (!await ruheAbwarten(view, ruheMs(hatDiag, hilfe))) return null;
    hilfe = hilfeErlaubt(); if (!hatDiag && !hilfe) return null;       // Taste inzwischen losgelassen
    const s = await sammle(view, hooks, pos, hilfe); if (!s) return null;
    return { pos: s.from, end: s.to, above: true, create: () => ({ dom: baueKarte(view, hooks, s) }) };
  }, { hoverTime: 100 });
}

/** Karte am Cursor, ausgelöst durch den Befehl „Hilfe zum Wort am Cursor“ (unabhängig von der Stufe) */
const hilfeKarteSetzen = StateEffect.define<Tooltip | null>();
const hilfeKarteFeld = StateField.define<Tooltip | null>({
  create: () => null,
  update(v, tr) { for (const e of tr.effects) if (e.is(hilfeKarteSetzen)) return e.value; return v && (tr.docChanged || tr.selection) ? null : v; },
  provide: (f) => showTooltip.from(f),
});
export async function hilfeAmCursor(view: EditorView, hooks: LspHooks): Promise<void> {
  if (!hooks.target(view.state)) { hooks.say(t("lsp-keine-dienste"), true); return; }
  const head = view.state.selection.main.head; const ln = view.state.doc.lineAt(head);
  let s = await sammle(view, hooks, head, true);
  if (!s && head > ln.from) s = await sammle(view, hooks, head - 1, true);   // Cursor direkt hinter dem Wort
  if (!s) { hooks.say(t("hilfe-cursor-keine"), true); return; }
  const karte = s;
  view.dispatch({ effects: hilfeKarteSetzen.of({ pos: karte.from, end: karte.to, above: true, create: () => { const dom = document.createElement("div"); dom.className = "vc-hilfekarte"; dom.appendChild(baueKarte(view, hooks, karte)); return { dom }; } }) });   // Rahmen wie bei der Hover-Karte (die liefert CodeMirror selbst)
}

const KIND: Record<number, string> = { 14: "keyword", 5: "property", 6: "variable", 21: "constant", 3: "function" };

function toCompletion(it: LspItem): Completion {
  const first = (it.sortText ?? "5")[0] ?? "5";
  const boost = ({ "0": 20, "1": 10, "2": 0, "3": -10, "9": -40 } as Record<string, number>)[first] ?? 0;
  const c: Completion = { label: it.label, type: KIND[it.kind ?? 0] ?? "text", boost };
  if (it.detail) c.detail = it.detail;
  if (it.documentation) { const doc = it.documentation; c.info = () => { const d = document.createElement("div"); d.className = "vc-cinfo"; d.appendChild(renderMd(doc)); return d; }; }
  return c;
}

function completionSource(hooks: LspHooks) {
  return async (ctx: CompletionContext): Promise<CompletionResult | null> => {
    const rel = hooks.rel(ctx.state); const tg = hooks.target(ctx.state); if (!tg) return null;
    const line = ctx.state.doc.lineAt(ctx.pos);
    const before = line.text.slice(0, ctx.pos - line.from);
    // Nach `{` in einer Zeichenkette: Namen der Zeichen und Farben (`{clr}`, `{rvs on}` …)
    const br = /\{[\w $*-]*$/.exec(before);
    if (br && (before.match(/"/g)?.length ?? 0) % 2 === 1) {
      try {
        const names = await call("char_names", { rel: tg.rel, lang: tg.lang, line_text: line.text, col: ctx.pos - line.from });
        if (ctx.aborted || !names.length) return null;
        return { from: line.from + br.index + 1, options: names.map(([label, detail], i) => ({ label, detail, type: "constant", boost: -i / 1000 + 5, apply: (v: EditorView, _c: Completion, from: number, to: number) => { const next = v.state.sliceDoc(to, to + 1) === "}"; v.dispatch({ changes: { from, to, insert: next ? label : label + "}" }, selection: { anchor: from + label.length + 1 }, userEvent: "input.complete" }); } })), validFor: /^[\w $*-]*$/ };
      } catch (e) { hooks.fail(e); return null; }
    }
    if (!rel) return null;
    const w = ctx.matchBefore(/[\w.$@]*/); if (!w || (w.from === w.to && !ctx.explicit)) return null;
    if (before.includes(";") && !/["']/.test(before)) return null;   // im Kommentar nichts vorschlagen
    try {
      await lspFlush(rel);
      const items = await call("lsp_complete", { rel, line: line.number - 1, col: ctx.pos - line.from });
      if (ctx.aborted) return null;
      const typed = w.text;
      // Alte Namen von Direktiven erscheinen erst, wenn man sie schon tippt (und stehen weit unten); die kanonischen kommen zuerst
      const keep = items.filter((i) => !(i.sortText ?? "").startsWith("9") || (typed.length >= 2 && i.label.toLowerCase().startsWith(typed.toLowerCase())));
      return { from: w.from, options: keep.map(toCompletion), validFor: /^[\w.$@]*$/ };
    } catch (e) { hooks.fail(e); return null; }
  };
}

/** `#include <system/datei>` auf eine Kopie im Projekt umstellen: Datei kopieren (nie überschreiben), die Zeile zeigt danach auf `lib/…` (rückgängig machbar) */
export async function systemKopieren(view: EditorView, hooks: LspHooks, ziel: { pfad: string; von: number; bis: number; kopf: number }): Promise<void> {
  const von = hooks.target(view.state)?.rel; if (!von) return;
  const r = await hooks.systemKopieren(ziel.pfad); if (!r) return;
  if (view.state.doc.sliceString(ziel.von, ziel.bis) !== `<${ziel.pfad}>`) return;   // die Zeile hat sich inzwischen geändert: nichts anfassen
  // `#include <…>` kennt nur die Systembibliothek; eine Datei im Projekt heißt `.include "…"`
  view.dispatch({ changes: { from: ziel.kopf, to: ziel.bis, insert: [".include \"", relativerPfad(von, r.rel), "\""].join("") }, userEvent: "input", scrollIntoView: true });
  hooks.say(t(r.neu ? "system-kopiert" : "system-kopie-schon-da", { path: r.rel }));
}

/** Zum Namen unter dem Cursor (oder an `pos`) springen; ohne Fund eine sichtbare Meldung */
export async function gotoDefinition(view: EditorView, hooks: LspHooks, at?: number): Promise<void> {
  const rel = hooks.rel(); if (!rel) { hooks.say(t("lsp-keine-dienste"), true); return; }
  const p = posOf(view, at ?? view.state.selection.main.head);
  try {
    await lspFlush(rel);
    const d = await call("lsp_definition", { rel, line: p.line, col: p.col });
    if (!d) { hooks.say(t("lsp-keine-definition"), true); return; }
    hooks.jump(d.rel, d.line, d.col);
  } catch (e) { hooks.fail(e); }
}

/** Alle Erweiterungen der Sprachdienste für einen Editorzustand */
export function lspExtensions(hooks: LspHooks): Extension[] {
  return [
    // Die Diagnosen kommen vom Kern; CodeMirror zeichnet nur die Wellenlinie, das Randzeichen kommt aus `setDiagLines` (lsp.svelte.ts), die Karte macht `hover`
    linter(null, { tooltipFilter: () => [] }),
    deprecatedField,
    hover(hooks),
    hilfeKarteFeld,
    // Der Editor schneidet an seinem Rand ab: Karten und Vorschläge richten sich nach seiner Fläche und klappen nach unten, wenn oben der Platz fehlt
    tooltips({ tooltipSpace: (view) => { const r = view.scrollDOM.getBoundingClientRect(); return { top: r.top, bottom: r.bottom, left: r.left, right: r.right }; } }),
    autocompletion({ override: [completionSource(hooks)], activateOnTyping: true, activateOnTypingDelay: 120, icons: true, maxRenderedOptions: 60 }),
    EditorView.domEventHandlers({
      contextmenu: (e, view) => {
        if (e.button !== 2 && e.type !== "contextmenu") return false;
        e.preventDefault(); closeSearchPanel(view);       // die Suchleiste schließt, wenn man im Text rechtsklickt
        const pos = view.posAtCoords({ x: e.clientX, y: e.clientY });
        const sel = view.state.selection.main;
        if (pos !== null && (pos < sel.from || pos > sel.to)) view.dispatch({ selection: { anchor: pos } });
        const has = !view.state.selection.main.empty;
        const inc = pos !== null ? includePfadAn(view, pos) : null, von = hooks.target(view.state)?.rel ?? "";
        const sys = pos !== null ? systemPfadAn(view, pos) : null;
        popupMenu(view, e.clientX, e.clientY, t("editor-kontextmenu"), [
          ...(sys && von ? [
            { label: t("include-system-oeffnen"), run: () => hooks.jump(SYSTEM + sys.pfad, 0, 0) },
            { label: t("include-system-kopieren"), run: () => void systemKopieren(view, hooks, sys) },
          ] : []),
          ...(inc && von ? [
            { label: t("include-oeffnen"), run: () => hooks.includeOpen(von, inc, "open") },
            { label: t("include-im-baum-zeigen"), run: () => hooks.includeOpen(von, inc, "reveal") },
          ] : []),
          { label: t("cmd-ausschneiden"), disabled: !has, run: () => { view.focus(); document.execCommand("cut"); } },
          { label: t("cmd-kopieren"), disabled: !has, run: () => { view.focus(); document.execCommand("copy"); } },
          { label: t("cmd-einfuegen"), run: () => { navigator.clipboard.readText().then((x) => { view.dispatch(view.state.replaceSelection(x), { userEvent: "input.paste", scrollIntoView: true }); }, (er) => hooks.fail(er)); } },
          { label: t("cmd-alle_auswaehlen"), run: () => hooks.run("alle_auswaehlen") },
          { label: t("cmd-gehe_zu_definition"), disabled: !hooks.rel(), run: () => hooks.run("gehe_zu_definition") },
          { label: t("cmd-korrigieren"), disabled: !hooks.rel() && hooks.target(view.state)?.lang !== "basic", run: () => hooks.run("korrigieren") },
          { label: t("cmd-kommentar_umschalten"), run: () => hooks.run("kommentar_umschalten") },
          { label: t("cmd-gehe_zu_zeile"), run: () => hooks.run("gehe_zu_zeile") },
          { label: t("cmd-lesezeichen_umschalten"), run: () => hooks.run("lesezeichen_umschalten") },
          { label: t("cmd-alles_falten"), run: () => hooks.run("alles_falten") },
          { label: t("cmd-alles_entfalten"), run: () => hooks.run("alles_entfalten") },
          { label: t("cmd-haltepunkt_umschalten"), run: () => hooks.run("haltepunkt_umschalten") },
          ...(hooks.target(view.state)?.rel ? [{ label: t("cmd-register_uebernehmen"), run: () => hooks.run("register_uebernehmen") }] : []),
          ...(hooks.target(view.state)?.lang === "basic" && hooks.target(view.state)?.rel ? [
            { label: t("cmd-basic_in_labels"), run: () => hooks.run("basic_in_labels") },
            { label: t("cmd-basic_in_nummern"), run: () => hooks.run("basic_in_nummern") },
            { label: t("cmd-basic_neu_nummerieren"), run: () => hooks.run("basic_neu_nummerieren") },
          ] : []),
        ]);
        return true;
      },
      dblclick: (e, view) => {
        if (e.button !== 0) return false;
        const pos = view.posAtCoords({ x: e.clientX, y: e.clientY }); const von = hooks.target(view.state)?.rel;
        const sys = pos !== null ? systemPfadAn(view, pos) : null;
        if (sys) { e.preventDefault(); hooks.jump(SYSTEM + sys.pfad, 0, 0); return true; }   // Systembibliothek: öffnet schreibgeschützt
        const inc = pos !== null ? includePfadAn(view, pos) : null; if (!inc || !von) return false;   // sonst wählt der Doppelklick wie bisher das Wort
        e.preventDefault(); hooks.includeOpen(von, inc, "open"); return true;
      },
      mousedown: (e, view) => {
        if (!(e.metaKey || e.ctrlKey) || e.button !== 0) return false;
        const pos = view.posAtCoords({ x: e.clientX, y: e.clientY }); if (pos === null) return false;
        e.preventDefault(); void gotoDefinition(view, hooks, pos); return true;
      },
    }),
    keymap.of([
      { key: "F12", run: (v) => { void gotoDefinition(v, hooks); return true; } },
      { key: "F8", run: nextDiagnostic, shift: previousDiagnostic },
      { key: "Mod-.", run: (v) => { void quickFix(v, hooks); return true; } },
      { key: "Escape", run: (v) => { if (v.state.field(hilfeKarteFeld, false)) { v.dispatch({ effects: hilfeKarteSetzen.of(null) }); return true; } if (!document.querySelector(".cm-tooltip-hover")) return false; v.dispatch({ effects: closeHoverTooltips }); return true; } },   // Esc schließt die Hover-Karte (sonst bleibt Esc dem Editor)
    ]),
  ];
}
