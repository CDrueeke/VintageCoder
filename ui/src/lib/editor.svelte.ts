// SPDX-License-Identifier: GPL-3.0-or-later
// Zustand des Code-Editors (E1.1): offene Reiter, Text und Verlauf je Reiter als CodeMirror-Zustand, Speichern, Schließen, Dateiverwaltung im Projektbaum.
// Dokumentmodell: Text und Verlauf (Rückgängig) liegen im EditorState der Oberfläche; Rust liest und schreibt die Datei und liefert Färbung und Faltung.
import { fensterWirt } from "./fensterwirt";
import { externFrage } from "./extern";
import { nachVorn } from "./vorn";
import { closeDisk, dk, openDisk, saveDisk } from "./disk.svelte";
import { closeSong, istSongDatei, openSong, saveSong, tk } from "./tracker.svelte";
import { closeBildschirm, istBildschirmDatei, openBildschirm, bs, saveBildschirm } from "./bildschirm.svelte";
import { closeKacheln, istKachelDatei, kc, openKacheln, saveKacheln } from "./kachel.svelte";
import { closeKarten, kt, saveKarten } from "./karten.svelte";
import { closePalette, istPaletteDatei, openPalette, pal, savePalette } from "./palette.svelte";
import { closeSprite, istSpriteDatei, istZeichensatzDatei, openSprite, saveSprite, sp } from "./sprite.svelte";
import { historyField } from "@codemirror/commands";
import { EditorState, Text, type Extension } from "@codemirror/state";
import { tick } from "svelte";
import { EditorView } from "@codemirror/view";
import { activateIn, isSplit, moveTo, removeTab, toggleSplit, toOtherHalf, type GState, type Group } from "./groups";
import { call, CoreError, type BasicInfo, type FileContent, type FileMarks, type MarkEntry, type Eol, type TextLang, type TreeNode, type TreeResult } from "./api";
import type { FormatHooks } from "./cm-format";
import { hexStattExtern, openHex } from "./daten.svelte";
import { extensions, jumpBookmark, langCompartment, langExtension, setDebugLine, marksEffect, setCycles, cycCompartment, cycExtension, wrapCompartment, wrapExtension, readMarks, setColors, setExcluded, setFolds, toggleLineMark, toggleLineMarkSay, ohneHaltepunkte } from "./cm";
import { befehlshilfeAus, setzeBefehlshilfe, type Befehlshilfe } from "./befehlshilfe";
import { ZEILENHOEHE, zeilenabstandAus, type Zeilenabstand } from "./zeilenabstand";
import { setBasicInfo } from "./basicinfo.svelte";
import { loadProjekt } from "./projekt.svelte";
import { onLangChange, t } from "./i18n.svelte";
import { ERZEUGT, SYSTEM, erzeugtPfad, istErzeugt, istSystem, nurLesen, sperrText, systemName } from "./system";
import { bindHost, lspChanged, lspClose, lspHas, lspOpen, lspReset, lspVergessen, setBlockDiags, startLsp } from "./lsp.svelte";
import { fail, featureOn, imProjektAus, schreibschutzMelden, setMode, toast, ui } from "./state.svelte";
import { fragen } from "./rueckfrage.svelte";
import { resetTests, startTests } from "./tests.svelte";
import { resetBau, startBau } from "./bau.svelte";
import { bindSearchTexts, resetSearch, startSuche } from "./suche.svelte";
import { bindTodoTexts, todoSoon } from "./todo.svelte";

export interface Tab { group: Group; eolDirty?: boolean; rel: string; lang: TextLang; eol: Eol; dirty: boolean; scratch?: "text" | "note"; /** Datei der Systembibliothek: schreibgeschützt, nicht Teil des Projekts */ system?: boolean; title?: string; conflict?: boolean }
export interface Prompt { art?: string; title: string; label: string; value: string; ok: string; validate?: (v: string) => string | null; onok: (v: string, art?: string) => void | Promise<void>; oncancel?: () => void; arts?: { id: string; label: string; ext: string }[] }

export const ed = $state({
  tabs: [] as Tab[],
  active: null as string | null,
  cursor: { line: 1, col: 1, lines: 1, selected: 0 },
  closing: null as string | null,   // Reiter mit ungespeicherten Änderungen, der geschlossen werden soll (Nachfrage)
  prompt: null as Prompt | null,
  leaving: null as null | { names: string; items: { name: string; scratch: boolean }[] },
  fontSize: 13,
  befehlshilfe: "alt" as Befehlshilfe,   // Befehlshilfe beim Darüberfahren (Mit Alt / Option, Verzögert, Sofort, Aus)
  zeilenabstand: "standard" as Zeilenabstand,   // Zeilenhöhe im Editor (Locker, Standard, Kompakt)
  wrap: true,                        // Zeilenumbruch (Standard an)
  cycles: false,                     // Zyklen im Rand anzeigen (Standard aus; nur wer sie eingeschaltet hat, behält sie: gespeichert „1“)
  prettyLine: true,                  // Zeile beim Verlassen formatieren
  dock: null as null | "problems" | "output" | "tests" | "search" | "outline" | "todo",   // Ablage unter dem Editor (Probleme, Suche, Gliederung)
  nonces: [0, 0] as [number, number], // zählt je Hälfte hoch, wenn der Editor den Zustand seines aktiven Reiters neu laden muss
  activeBy: [null, null] as [string | null, string | null],   // aktiver Reiter je Hälfte (geteilte Ansicht); `active` ist der der fokussierten Hälfte
  focus: 0 as Group,                 // fokussierte Hälfte
  dragRel: null as string | null,    // Reiter, der gerade gezogen wird (zeigt die Ablagezonen der geteilten Ansicht)
});

/** Haken für die Sitzung (Modul `sitzung.svelte.ts` setzt sie; so bleibt die Abhängigkeit einseitig) */
export const sessionHooks = { scratch: (): void => {}, discard: (): void => {}, flush: (): void => {} };
/** Haken für die zwei Gefäße der Text-Reiter, Hauptfenster und Code-Fenster (`textfenster.svelte.ts` setzt sie, dev#116 E3a) */
export const textHooks = {
  /** Ausführungszeile des Debuggers hier gesetzt: den anderen Fenstern melden */
  zeile: (_rel: string | null, _line: number | null): void => {},
  /** Datei im Baum umbenannt, ohne dass hier ein Reiter dazu steht: das andere Fenster führt seinen Reiter nach */
  umbenannt: (_alt: string, _neu: string): void => {},
  /** Text gespeichert, verworfen oder Reiter geschlossen: die Zwischenkopie soll gleich nachziehen */
  geaendert: (): void => {},
  /** Beenden mit Verwerfen: die Zwischenkopie löschen */
  leeren: (): void => {},
};

const states = new Map<string, EditorState>();
const saved = new Map<string, Text>();
/** Ein Editorfenster je Hälfte; `view` ist das der fokussierten Hälfte */
const views: [EditorView | null, EditorView | null] = [null, null];
let view: EditorView | null = null;
export function attachView(g: Group, v: EditorView | null): void { views[g] = v; view = views[ed.focus] ?? views[0] ?? views[1]; }
export function getView(): EditorView | null { return views[ed.focus] ?? view; }
/** Das Fenster, das den Zustand des Reiters gerade zeigt (in welcher Hälfte auch immer) */
function viewOf(rel: string): EditorView | null { const st = states.get(rel); return st ? (views.find((v) => v && v.state === st) ?? null) : null; }
/** Nachladen anstoßen: für die Hälfte, die den Reiter zeigt (ohne Angabe für beide) */
function bump(rel?: string): void { const g = rel ? tabOf(rel)?.group : undefined; if (g === undefined) { ed.nonces[0]++; ed.nonces[1]++; } else ed.nonces[g]++; }
export function stateOf(rel: string): EditorState | undefined { return states.get(rel); }
const tabOf = (rel: string): Tab | undefined => ed.tabs.find((x) => x.rel === rel);
/** Reiter mit einer Datei des Projekts (nicht unbenannt, nicht aus der Systembibliothek): nur solche werden gemerkt, gebaut und beschrieben */
export const projektReiter = (tb: Tab): boolean => !tb.scratch && !tb.system;
export const systemAktiv = (): boolean => !!ed.active && istSystem(ed.active);

/** Reiter, dessen Zustand `st` ist (so findet ein Fenster der unfokussierten Hälfte seinen Reiter); sonst der aktive */
const relOfState = (st?: EditorState): string | null => { if (st) for (const [rel, s] of states) if (s === st) return rel; return ed.active; };
export const lspHooks = {
  rel: (st?: EditorState): string | null => { const r = relOfState(st); return r && lspHas(r) && tabOf(r)?.lang === "asm" ? r : null; },
  target: (st?: EditorState): { rel: string; lang: TextLang } | null => { const r = relOfState(st); const tb = r ? tabOf(r) : undefined; return tb && (tb.lang === "asm" || tb.lang === "basic") ? { rel: projektReiter(tb) ? tb.rel : "", lang: tb.lang } : null; },
  jump: (rel: string, line: number, col: number): void => { void jumpTo(rel, line, col); },
  run: (id: string): void => { void import("./commands").then((m) => m.runCommand(id)); },
  say: (text: string, error = false): void => toast(text, error),
  fail,
  includeOpen: (from: string, path: string, how: "open" | "reveal"): void => { void includeOeffnen(from, path, how); },  systemKopieren: async (pfad: string): Promise<{ rel: string; neu: boolean } | null> => {
    try { await schreibschutzMelden(); const r = await call("system_kopieren", { rel: SYSTEM + pfad }); applyTree(r); return { rel: r.rel as string, neu: r.neu }; } catch (e) { fail(e); return null; }
  },
};
/** Absprung auf den Pfad einer Include-Zeile: Kern löst auf; Medium öffnet im passenden Editor (openFile), Quelltext als Reiter; fehlt die Datei, steht eine Meldung da */
async function includeOeffnen(from: string, path: string, how: "open" | "reveal"): Promise<void> {
  try {
    const r = await call("include_resolve", { from, path });
    if (r.status === "legacy") { toast(t("include-altpfad", { path }), true); return; }
    if (r.status !== "ok" || !r.rel) { toast(t("include-nicht-gefunden", { path }), true); return; }
    if (how === "reveal") { ui.sidebar = true; ui.selected = r.rel; return; }
    await openFile(r.rel);
  } catch (e) { fail(e); }
}
/** Prettyprint: nur Assembler und BASIC; „beim Verlassen der Zeile“ ist wählbar und gemerkt (Einstellungen kommen mit E12) */
export const fmtHooks: FormatHooks = {
  target: (st?: EditorState) => { const r = relOfState(st); const tb = r ? tabOf(r) : undefined; return tb && !tb.system && (tb.lang === "asm" || tb.lang === "basic") ? { rel: tb.scratch ? "" : tb.rel, lang: tb.lang } : null; },
  onLeave: () => ed.prettyLine,
  fail,
};
const commentToken = (): string | null => { const tb = ed.active ? tabOf(ed.active) : undefined; return !tb ? null : tb.lang === "asm" ? ";" : tb.lang === "basic" && tb.rel.toLowerCase().endsWith(".sbas") ? "'" : tb.lang === "markdown" || tb.lang === "plain" ? null : null; };
export function toggleWrap(): void {
  ed.wrap = !ed.wrap; try { localStorage.setItem("ed-wrap", ed.wrap ? "1" : "0"); } catch { /* weiter */ }
  const eff = wrapCompartment.reconfigure(wrapExtension(ed.wrap));
  for (const [rel, st] of [...states]) { const v = viewOf(rel); if (v) v.dispatch({ effects: eff }); else states.set(rel, st.update({ effects: eff }).state); }
}
/** Zyklen-Rand ein/aus: wirkt sofort in allen offenen Editoren (ohne Neuaufbau, Cursor und Scrollstand bleiben) und bleibt erhalten */
export function setZyklenAnzeige(on: boolean): void {
  ed.cycles = on; try { localStorage.setItem("ed-cycles", on ? "1" : "0"); } catch { /* weiter */ }
  for (const [rel, st] of [...states]) { const eff = cycCompartment.reconfigure(cycExtension(on && tabOf(rel)?.lang === "asm")); const v = viewOf(rel); if (v) v.dispatch({ effects: eff }); else states.set(rel, st.update({ effects: eff }).state); }
}
export function toggleCycles(): void { setZyklenAnzeige(!ed.cycles); }
/** Sprachwechsel: Suchleistentexte und Feldbeschriftung aller offenen Reiter neu setzen */
export function sprachenNeu(): void {
  for (const [rel, st] of [...states]) {
    const eff = langCompartment.reconfigure(langExtension(t("editor-aria", { name: tabOf(rel)?.title ?? rel })));
    const v = viewOf(rel); if (v) v.dispatch({ effects: eff }); else states.set(rel, st.update({ effects: eff }).state);
  }
}
onLangChange(sprachenNeu);
/** Zeilenende der Datei umschalten (LF ↔ CRLF); gilt beim nächsten Speichern, der Reiter ist bis dahin ungespeichert */
export function toggleEol(): void { const tb = ed.active ? tabOf(ed.active) : undefined; if (!tb || !projektReiter(tb)) return; tb.eol = tb.eol === "crlf" ? "lf" : "crlf"; tb.eolDirty = true; tb.dirty = true; }
export function setPrettyLine(on: boolean): void { ed.prettyLine = on; try { localStorage.setItem("ed-pretty", on ? "1" : "0"); } catch { /* weiter */ } }
function makeConfig(rel: string, lang: TextLang, name = rel): { extensions: Extension } {
  const fest = istSystem(rel);
  const klick = (line: number, shift: boolean): void => { if (fest && !shift) { toast(t(sperrText(rel, "haltepunkt")), true); return; } const v = viewOf(rel) ?? view; if (v) toggleLineMark(v, shift ? "bookmark" : "breakpoint", line); };
  const ext = extensions(lang, t("editor-aria", { name }), { onBreakpointClick: klick, onGoto: gotoLineAsk, wrap: ed.wrap, cycles: ed.cycles, lsp: lspHooks, fmt: fmtHooks, commentToken });
  return { extensions: fest ? [ext, nurLesen, ohneHaltepunkte.of(sperrText(rel, "haltepunkt"))] : ext };
}
function makeState(rel: string, text: string, lang: TextLang, name = rel): EditorState { return EditorState.create({ doc: text, ...makeConfig(rel, lang, name) }); }

// Sprachdienste: Reiter mit Assembler und Datei melden sich beim Kern an (Text als Ganzes), jede Änderung geht gebündelt hinterher
bindHost({
  text: (rel) => states.get(rel)?.doc.toString(),
  apply: (rel, spec) => { const st = states.get(rel); if (!st) return; const v = viewOf(rel); if (v) v.dispatch(spec(st)); else states.set(rel, st.update(spec(st)).state); },
});
export function lspSyncTab(rel: string): void {
  const tab = tabOf(rel); const st = states.get(rel); if (!tab || !st) return;
  if (tab.lang === "asm" && !tab.scratch) { if (!lspHas(rel)) { lspOpen(rel, st.doc.toString()); } } else if (lspHas(rel)) lspClose(rel);
}
/** Ausführungszeile (ab 1) der Debug-Sitzung in `rel` markieren, in allen anderen Dateien löschen; `rel` null: überall löschen */
let debugZeile: { rel: string; line: number } | null = null;
export function setDebugZeile(rel: string | null, line: number | null, vonAussen = false): void {
  debugZeile = rel && line ? { rel, line } : null;
  if (!vonAussen) textHooks.zeile(rel, line);
  for (const [r, st] of [...states]) {
    const eff = setDebugLine.of(r === rel ? line : null); const v = viewOf(r);
    if (v) { const zeigen = r === rel && line && line <= v.state.doc.lines ? [EditorView.scrollIntoView(v.state.doc.line(line).from, { y: "nearest", yMargin: 60 })] : []; v.dispatch({ effects: [eff, ...zeigen] }); }
    else states.set(r, st.update({ effects: eff }).state);
  }
}
/** Haltepunkte (Zeilen ab 1) aller geladenen Dateien */
/** Lesezeichen (Zeilen ab 1) aller geladenen Dateien (für die Quellansicht des Debuggers) */
/** Marken der Dateien, die dem anderen Fenster gehören (Haltepunkte und Lesezeichen für den Debugger) */
const fremdeMarken = new Map<string, { breakpoints: number[]; bookmarks: number[] }>();
export function fremdeMarkenSetzen(rel: string, m: { breakpoints: number[]; bookmarks: number[] } | null): void { if (m && (m.breakpoints.length || m.bookmarks.length)) fremdeMarken.set(rel, m); else fremdeMarken.delete(rel); marksRev.n++; }
export function alleLesezeichen(): Record<string, number[]> { const o: Record<string, number[]> = {}; for (const [rel, m] of fremdeMarken) if (!states.has(rel) && m.bookmarks.length) o[rel] = m.bookmarks; for (const [rel, g] of gemerkt) { if (!states.has(rel) && g.bookmarks.length) o[rel] = g.bookmarks.map((e) => e.line); } for (const [rel, st] of states) { const b = readMarks(st).bookmarks; if (b.length) o[rel] = b; } return o; }
export function alleHaltepunkte(): Record<string, number[]> { const o: Record<string, number[]> = {}; for (const [rel, m] of fremdeMarken) if (!states.has(rel) && m.breakpoints.length) o[rel] = m.breakpoints; for (const [rel, g] of gemerkt) { if (!states.has(rel) && g.breakpoints.length) o[rel] = g.breakpoints.map((e) => e.line); } for (const [rel, st] of states) { const b = readMarks(st).breakpoints; if (b.length) o[rel] = b; } return o; }
/** Zu Zeile (ab 0) und Spalte einer Datei springen (Datei bei Bedarf öffnen), Zeile mittig */
export async function jumpTo(rel: string, line: number, col = 0): Promise<void> {
  if (!tabOf(rel) && (await fensterWirt.text(rel, { line, col }))) return;   // die Datei gehört dem anderen Fenster
  if (ed.active !== rel) { await openFile(rel); await tick(); }   // Wechsel setzt den Zustand des Reiters ein; erst danach springen
  const v = getView(); const st = states.get(rel); if (!v || ed.active !== rel || !st) return;
  const doc = v.state.doc; const ln = doc.line(Math.min(Math.max(line, 0) + 1, doc.lines));
  v.dispatch({ selection: { anchor: ln.from + Math.min(col, ln.length) }, effects: EditorView.scrollIntoView(ln.from, { y: "center" }) }); v.focus();
}
/** Nach einem Build haben sich Dateien auf der Platte geändert (z. B. build/export/*.asm): Sprachdienst für alle Assembler-Reiter neu abgleichen */
/** Zyklenzahl je Zeile des letzten Builds in die Reiter eintragen (Assembler, ungeänderte Reiter) */
export async function refreshCycles(only?: string): Promise<void> {
  for (const tb of ed.tabs) {
    if (!projektReiter(tb) || tb.lang !== "asm" || (only && tb.rel !== only)) continue;
    let z: [number, number, number][]; try { z = await call("build_cycles", { rel: tb.rel }); } catch { continue; }
    if (tb.dirty) continue;
    const eff = setCycles.of(z); const st = states.get(tb.rel); if (!st) continue;
    const v = viewOf(tb.rel); if (v) v.dispatch({ effects: eff }); else states.set(tb.rel, st.update({ effects: eff }).state);
  }
}
export function lspNeuAbgleichen(): void { for (const tb of ed.tabs) if (lspHas(tb.rel)) { lspClose(tb.rel); lspSyncTab(tb.rel); } }
export async function startSprachdienste(): Promise<void> { bindSearchTexts(dirtyTexts); bindTodoTexts(dirtyTexts); await startLsp(); await startSuche(); await startBau(); await startTests(); }
export const lspTransactions = lspChanged;

const oeffnet = new Map<string, Promise<void>>();
/** Läuft gerade eine Öffnung (jemand hat eine Datei angefordert, sie ist noch nicht da)? */
export const oeffnungLaeuft = (): boolean => oeffnet.size > 0;
const alsText = new Set<string>();
/** Datei ausdrücklich als Text öffnen (zum Beispiel einen Tile-Bildschirm, den der Bildschirm-Editor nicht bearbeitet) */
export async function openAlsText(rel: string): Promise<void> {
  if (await fensterWirt.anderswo(rel, true)) return;
  alsText.add(rel); setMode("code"); return openFile(rel);
}
/** Datei öffnen; derselbe Pfad nie zweimal: eine laufende Öffnung wird wiederverwendet (zwei schnelle Klicks, Enter, Befehle würden sonst zwei Reiter mit gleichem Pfad anlegen) */
export function openFile(rel: string): Promise<void> {
  const laeuft = oeffnet.get(rel); if (laeuft) return laeuft;
  const p = openFileEcht(rel).finally(() => { oeffnet.delete(rel); });
  oeffnet.set(rel, p); return p;
}
/** Öffnen aus dem Dateibaum: Medien wechseln selbst in ihren Editor, Textdateien führen zum Code */
export async function oeffneAusBaum(rel: string): Promise<void> {
  await openFile(rel);
  if (ed.active === rel && tabOf(rel)) { ui.mode = "code"; ui.extra = null; }
}
/** Fremde Kodierung: kurzer Hinweis; auf der Platte ändert sich erst beim Speichern etwas */
function kodierungMelden(f: FileContent): void {
  if (f.kodierung === "utf8-bom") toast(t("editor-kodierung-bom", { name: baseOf(f.rel) }));
  else if (f.kodierung === "windows-1252") toast(t("editor-kodierung-1252", { name: baseOf(f.rel) }));
}
/** Datei der Systembibliothek oder erzeugte Build-Datei lesen; erzeugte Dateien werden nur als Assembler oder Text gefärbt (ein `.lst` ist kein BASIC) */
async function liesGeschuetzt(rel: string): Promise<FileContent & { titel: string }> {
  if (!istErzeugt(rel)) { const f = await call("system_read", { rel }); return { ...f, titel: systemName(rel) }; }
  const pfad = erzeugtPfad(rel); const f = await call("file_read", { rel: pfad });
  return { ...f, lang: pfad.toLowerCase().endsWith(".asm") ? "asm" : "plain", titel: baseOf(pfad) };
}
/** Schreibgeschützten Reiter öffnen */
async function openSystem(rel: string): Promise<void> {
  if (tabOf(rel)) { activate(rel); return; }
  try {
    const f = await liesGeschuetzt(rel);
    if (tabOf(rel)) { activate(rel); return; }
    const st = makeState(rel, f.text, f.lang, f.titel); states.set(rel, st); saved.set(rel, st.doc);
    ed.tabs.push({ rel, lang: f.lang, eol: f.eol, dirty: false, system: true, title: f.titel, group: ed.focus });
    if (!istErzeugt(rel)) lspSyncTab(rel);   // erzeugte Dateien gehören nicht zum Sprachdienst (keine doppelten Meldungen)
    activate(rel);
  } catch (e) { fail(e); }
}
/** Offene erzeugte Dateien neu lesen (nach einem Build oder beim erneuten Öffnen) */
export async function erzeugteNeu(nur?: string): Promise<void> {
  for (const tb of [...ed.tabs]) {
    if (!istErzeugt(tb.rel) || (nur && tb.rel !== nur)) continue;
    let f: FileContent & { titel: string }; try { f = await liesGeschuetzt(tb.rel); } catch { continue; }   // nicht mehr da: der alte Stand bleibt lesbar
    const alt = states.get(tb.rel); if (!alt || alt.doc.toString() === f.text) continue;
    const v = viewOf(tb.rel); const st = makeState(tb.rel, f.text, f.lang, f.titel);
    states.set(tb.rel, st); saved.set(tb.rel, st.doc); v?.setState(st);
    bump(tb.rel);
  }
}
/** Textdatei aus `build/` nur lesend im Editor zeigen (Seite *Projekt ▸ Ausgabe*) */
export async function oeffneErzeugt(pfad: string): Promise<void> {
  const rel = ERZEUGT + pfad;
  await erzeugteNeu(rel); await openFile(rel);
  if (ed.active === rel) { ui.mode = "code"; ui.extra = null; }
}
async function openFileEcht(rel: string): Promise<void> {
  if (await fensterWirt.anderswo(rel)) return;   // Editorfenster: Dateien öffnet das Hauptfenster (dev#116)
  if (istSystem(rel)) { await openSystem(rel); return; }
  const ohne = (f: string) => { toast(t(imProjektAus(f) ? "projekt-ohne-editor" : "release-ohne-editor", { name: baseOf(rel), editor: t(`release-editor-${f}`) })); };   // Editor nicht im Release oder im Projekt abgeschaltet: Datei öffnet als Text
  const nurText = alsText.delete(rel);
  if (nurText) { /* ausdrücklich als Text */ }
  else if (/\.(d64|d71|d81|atr)$/i.test(rel)) { if (featureOn("disk")) { await openDisk({ rel }); return; } ohne("disk"); }   // Diskettenabbilder öffnen im Disk-Editor
  else if (istZeichensatzDatei(rel)) { if (featureOn("char")) { await openSprite(rel); return; } ohne("char"); }   // Zeichensatz-Dateien im Zeichensatz-Editor
  else if (istSongDatei(rel)) { if (featureOn("tracker")) { await openSong(rel); return; } ohne("tracker"); }   // Songs im Tracker
  else if (istBildschirmDatei(rel)) { if (featureOn("screen")) { if (await openBildschirm(rel)) return; } else ohne("screen"); }   // Textbildschirme im Bildschirm-Editor (Banken öffnen als Text)
  else if (istKachelDatei(rel)) { if (featureOn("tiles")) { await openKacheln(rel); return; } ohne("tiles"); }   // Tilesets im Tile-Editor
  else if (istPaletteDatei(rel)) { if (featureOn("palette")) { await openPalette(rel); return; } ohne("palette"); }   // Palettendateien im Palette-Editor
  else if (istSpriteDatei(rel)) { if (featureOn("sprite")) { await openSprite(rel); return; } ohne("sprite"); }   // Sprite-Dateien im Sprite-Editor
  if (tabOf(rel)) { activate(rel); return; }
  if (await fensterWirt.text(rel)) return;   // Code-Fenster: die Datei gehört dem anderen Fenster oder soll dorthin (dev#116)
  try {
    const f = await call("file_read", { rel });
    if (tabOf(f.rel)) { activate(f.rel); return; }   // inzwischen anderweitig geöffnet
    let st = makeState(f.rel, f.text, f.lang);
    const gm = gemerkt.get(f.rel);
    if (gm) { const an = (v: MarkEntry[]) => v.map((e) => markAnker(st.doc, e)).filter((l): l is number => l !== null); st = st.update({ effects: marksEffect(an(gm.breakpoints), an(gm.bookmarks)), selection: { anchor: Math.min(gm.head, st.doc.length) } }).state; }
    if (debugZeile?.rel === f.rel) st = st.update({ effects: setDebugLine.of(debugZeile.line) }).state;
    states.set(f.rel, st); saved.set(f.rel, st.doc); platte.set(f.rel, { text: f.text, eol: f.eol });
    ed.tabs.push({ rel: f.rel, lang: f.lang, eol: f.eol, dirty: false, group: ed.focus });
    lspSyncTab(f.rel);
    activate(f.rel);
    stat(f.rel);
    kodierungMelden(f);
  } catch (e) {
    if (e instanceof CoreError && e.code === "datei-nichttext" && hexStattExtern(rel)) { await openHex(rel); }
    else if (e instanceof CoreError && e.code === "datei-nichttext") { await oeffneExtern(rel, () => toast(t("editor-nichttext-extern", { name: baseOf(rel) }))); }
    else fail(e);
  }
}

/** Gruppen der geteilten Ansicht als Sicht auf `ed` (die Logik steht in `groups.ts`) */
const gstate: GState = {
  get tabs() { return ed.tabs; }, set tabs(v) { ed.tabs = v as Tab[]; },
  get active() { return ed.activeBy; }, set active(v) { ed.activeBy = v; },
  get focus() { return ed.focus; }, set focus(v) { ed.focus = v; },
};
/** `ed.active` und die Auswahl im Baum folgen der fokussierten Hälfte */
function syncActive(): void { const a = ed.activeBy[ed.focus]; ed.active = a; const tb = a ? tabOf(a) : undefined; if (tb && projektReiter(tb)) ui.selected = tb.rel; }
export const splitOn = (): boolean => isSplit(gstate);

export function activate(rel: string): void { const tb = tabOf(rel); if (!tb) return; void refreshCycles(rel); activateIn(gstate, rel); syncActive(); bump(rel); if (debugZeile?.rel === rel) setTimeout(() => debugZeile && setDebugZeile(debugZeile.rel, debugZeile.line), 0); }
/** Fokus auf eine Hälfte setzen (Klick oder Tastatur im Fenster); der Editor zeigt dort schon den richtigen Reiter */
export function focusGroup(g: Group): void { if (ed.focus === g || !ed.activeBy[g]) return; ed.focus = g; syncActive(); const v = views[g], a = ed.activeBy[g]; if (v && a) onState(a, v.state); }
/** Nach einer Änderung der Gruppen: `active` angleichen und die Hälften neu laden, deren aktiver Reiter sich geändert hat (oder alle, wenn sich die Teilung geändert hat) */
function afterGroups(before: { act: [string | null, string | null]; split: boolean }): void {
  syncActive();
  if (before.split !== isSplit(gstate)) bump(); else for (const g of [0, 1] as const) if (before.act[g] !== ed.activeBy[g]) ed.nonces[g]++;
}
const snapshotGroups = (): { act: [string | null, string | null]; split: boolean } => ({ act: [ed.activeBy[0], ed.activeBy[1]], split: isSplit(gstate) });
/** Teilen (aktiver Reiter in die rechte Hälfte) oder Teilung aufheben (Cmd+Alt+T) */
export function splitToggle(): void { const b = snapshotGroups(); if (!toggleSplit(gstate)) toast(t("split-zu-wenig"), true); afterGroups(b); setTimeout(() => getView()?.focus(), 80); }
/** Aktiven Reiter in die andere Hälfte schieben */
export function otherHalf(): void { const b = snapshotGroups(); if (!toOtherHalf(gstate)) toast(t("split-zu-wenig"), true); afterGroups(b); }
/** Reiter an eine Hälfte übergeben (Ziehen an den Rand der Fläche) */
export function moveToGroup(rel: string, g: Group, before: string | null = null): void { const b = snapshotGroups(); if (!moveTo(gstate, rel, g, before)) { toast(t("split-zu-wenig"), true); return; } afterGroups(b); }
export const tabName = (rel: string): string => tabOf(rel)?.title ?? baseOf(rel);

/** Der Editor meldet einen geänderten Zustand des aktiven Reiters */
const diagZaehler = { onState: 0, geaendert: 0, speichern: 0, letzter: "" };
/** Diagnose des Editorzustands (nur über `localStorage.vcDiag = "1"` im echten Fenster abrufbar, siehe App.svelte): je Reiter Punkt, Längen und Vergleich mit dem gespeicherten Stand */
export function diagEditor(): unknown {
  return { zaehler: { ...diagZaehler }, aktiv: ed.active, fokus: ed.focus, reiter: ed.tabs.map((x) => { const st = states.get(x.rel), sv = saved.get(x.rel); return { rel: x.rel, dirty: x.dirty, eolDirty: !!x.eolDirty, conflict: !!x.conflict, scratch: x.scratch ?? null, eol: x.eol, docLen: st?.doc.length ?? null, savedLen: sv?.length ?? null, gleich: st && sv ? st.doc.eq(sv) : null }; }) };
}
export function onState(rel: string, st: EditorState): void {
  diagZaehler.onState++; diagZaehler.letzter = rel;
  const vorher = states.get(rel); if (vorher && !vorher.doc.eq(st.doc)) docRev.n++;   // die Markdown-Vorschau folgt jeder Textänderung (auch Rückgängig im verborgenen Editor)
  states.set(rel, st);
  { const mk = JSON.stringify(readMarks(st)); if (markKeys.get(rel) !== mk) { markKeys.set(rel, mk); marksRev.n++; } }   // Marken geändert (oder mit dem Text verschoben): die Sitzung speichert sie
  const tab = tabOf(rel); if (!tab) return;
  const s = saved.get(rel);
  tab.dirty = (s ? !st.doc.eq(s) : true) || !!tab.eolDirty;
  if (s && !st.doc.eq(s)) { diagZaehler.geaendert++; { const h = st.selection.main, ln = st.doc.lineAt(h.head); void schreibschutzMelden(() => jumpTo(rel, ln.number - 1, h.head - ln.from)); } }
  if (tab.scratch) sessionHooks.scratch();
  if (rel === ed.active) {
    const h = st.selection.main; const ln = st.doc.lineAt(h.head);
    ed.cursor = { line: ln.number, col: h.head - ln.from + 1, lines: st.doc.lines, selected: Math.abs(h.to - h.from) };
  }
}

/** Nach geänderten BASIC-Einstellungen (Syntaxprüfung): Meldungen der BASIC-Reiter neu holen */
/** Alle offenen Reiter neu färben lassen (nach geänderten ToDo-Marken) */
export function refreshAlle(): void { for (const tb of ed.tabs) void refresh(tb.rel); }
export function refreshBasic(): void { for (const tb of ed.tabs) if (tb.lang === "basic") void refresh(tb.rel); }

/** Färbung und Faltbereiche des Textes neu vom Kern holen und in den Zustand setzen (verworfen, wenn der Text inzwischen ein anderer ist) */
export async function refresh(rel: string): Promise<void> {
  todoSoon();   // geänderter Text: ToDo-Liste und Zähler neu (entprellt)
  const st = states.get(rel); const tab = tabOf(rel); if (!st || !tab || tab.lang === "plain") return;
  const doc = st.doc; const text = doc.toString();
  try {
    const [colors, folds] = await Promise.all([call("syntax_color", { text, lang: tab.lang, rel: tab.scratch ? "" : rel }), call("fold_ranges", { text, lang: tab.lang, rel: tab.scratch ? "" : rel })]);
    const cur = states.get(rel); if (!cur || cur.doc !== doc) return;
    // natives BASIC: Dialekt, Gliederung und ausgeschlossene Zeilen (`#if`) vom Kern
    let info: BasicInfo | null = null;
    if (tab.lang === "basic" && !tab.scratch && !rel.toLowerCase().endsWith(".sbas")) { try { info = await call("basic_info", { rel, text }); } catch { info = null; } }
    const cur2 = states.get(rel); if (!cur2 || cur2.doc !== doc) return;
    setBasicInfo(rel, info);
    if (info) setBlockDiags(rel, info.diagnostics ?? []);
    const effects = [setColors.of(colors), setFolds.of(folds), ...(info ? [setExcluded.of(info.excluded)] : [])];
    const v = viewOf(rel); if (v && v.state.doc === doc) v.dispatch({ effects }); else states.set(rel, cur.update({ effects }).state);
  } catch { /* ohne Kern keine Färbung */ }
}

/** Inhalt und Zeilenenden, wie sie beim letzten Laden oder Speichern in der Datei standen */
const platte = new Map<string, { text: string; eol: Eol }>();
const geschrieben = (text: string, eol: Eol): { text: string; eol: Eol } => ({ text, eol: eol === "crlf" && text.includes("\n") ? "crlf" : "lf" });
/** Hat inzwischen jemand anderes die Datei geändert? Eine gelöschte Datei zählt nicht (Speichern legt sie wieder an). */
async function externGeaendert(rel: string, mein: string): Promise<boolean> {
  const alt = platte.get(rel); if (!alt) return false;
  try { const f = await call("file_read", { rel }); return f.text !== mein && (f.text !== alt.text || f.eol !== alt.eol); }
  catch { try { const [s] = await call("file_stats", { rels: [rel] }); return !!s; } catch { return false; } }   // vorhanden, aber nicht mehr als Text lesbar
}

export async function saveTab(rel: string): Promise<boolean> {
  const tab = tabOf(rel); let st = states.get(rel); if (!tab || !st) return false;
  if (tab.system) { toast(t(sperrText(rel, "schreibgeschuetzt")), true); return false; }
  if (tab.scratch) return saveScratchAs(rel);   // wartet auf die Namensabfrage; `false` bei Abbruch
  try {
    if (await externGeaendert(rel, st.doc.toString())) {
      if (!tab.dirty) { await reloadFile(rel); toast(t("editor-extern-neu", { name: baseOf(rel) })); return true; }
      await nachVorn();
      const w = await externFrage(baseOf(rel));
      if (w === "cancel") { tab.conflict = true; return false; }
      if (w === "alt") return reloadFile(rel);
    }
    st = states.get(rel); if (!st) return false;
    const gemischt = tab.eol === "gemischt";
    diagZaehler.speichern++;
    await call("file_write", { rel, text: st.doc.toString(), eol: gemischt ? "lf" : tab.eol });
    if (/\.(asm|inc|s|bas|tur|sbas|lst)$/i.test(rel)) void loadProjekt();   // die Marken „eingebunden“ im Projektbaum hängen an den #include-Zeilen
    if (gemischt) { tab.eol = "lf"; toast(t("editor-eol-vereinheitlicht", { name: rel })); }
    saved.set(rel, st.doc); platte.set(rel, geschrieben(st.doc.toString(), gemischt ? "lf" : tab.eol)); tab.dirty = false; tab.eolDirty = false; tab.conflict = false; await stat(rel);
    textHooks.geaendert();
    return true;
  } catch (e) { fail(e); return false; }
}
/** Speichern des aktiven Reiters; bei einem unbenannten kehrt der Befehl sofort zurück (die Namensabfrage läuft weiter) */
export const saveActive = async (): Promise<void> => { const rel = ed.active; if (!rel) return; const p = saveTab(rel); if (!tabOf(rel)?.scratch) await p; };
export async function saveAll(): Promise<void> { for (const tb of [...ed.tabs]) if (tb.dirty) await saveTab(tb.rel); }

/** Bildlauf je Reiter: bleibt beim Wechsel der Reiter und der Bereiche erhalten (das Editorfenster wird beim Bereichswechsel abgebaut) */
/** Zählt Textänderungen aller Reiter (die Markdown-Vorschau liest ihn, um sich neu zu zeichnen) */
export const docRev = $state({ n: 0 });
const scrolls = new Map<string, number>();
export function scrollMerken(rel: string, top: number): void { if (states.has(rel)) scrolls.set(rel, top); }
export function scrollHolen(rel: string): number | undefined { return scrolls.get(rel); }
/** Haltepunkte, Lesezeichen und Cursor geschlossener Reiter (je Projekt): beim Wiederöffnen der Datei sind sie wieder da */
const gemerkt = new Map<string, { breakpoints: MarkEntry[]; bookmarks: MarkEntry[]; head: number }>();
/** Marken eines Zustands mit dem Text ihrer Zeile (zum Wiederfinden nach Änderungen der Datei) */
function markEntries(st: EditorState): { breakpoints: MarkEntry[]; bookmarks: MarkEntry[] } {
  const m = readMarks(st); const mk = (l: number): MarkEntry => ({ line: l, text: st.doc.line(l).text.trim() });
  return { breakpoints: m.breakpoints.filter((l) => l >= 1 && l <= st.doc.lines).map(mk), bookmarks: m.bookmarks.filter((l) => l >= 1 && l <= st.doc.lines).map(mk) };
}
/** Gemerkte Zeile in einem (möglicherweise geänderten) Text wiederfinden: gleiche Zeile mit gleichem Text, sonst die nächste Zeile mit gleichem Text (bis 200 Zeilen weit), sonst verworfen */
export function markAnker(doc: Text, e: MarkEntry): number | null {
  const gleich = (l: number): boolean => l >= 1 && l <= doc.lines && doc.line(l).text.trim() === e.text;
  if (gleich(e.line)) return e.line;
  if (!e.text) return e.line >= 1 && e.line <= doc.lines ? e.line : null;   // leere Zeile: Nummer behalten
  for (let d = 1; d <= 200; d++) { if (gleich(e.line - d)) return e.line - d; if (gleich(e.line + d)) return e.line + d; }
  return null;
}
/** Haltepunkte und Lesezeichen aller Dateien des Projekts (offene und geschlossene) zum Speichern in der Sitzung */
export function markierungenAlle(): Record<string, FileMarks> {
  const o: Record<string, FileMarks> = {};
  for (const [rel, g] of gemerkt) if (g.breakpoints.length || g.bookmarks.length) o[rel] = { breakpoints: g.breakpoints, bookmarks: g.bookmarks };
  for (const [rel, st] of states) { if (tabOf(rel)?.scratch || istSystem(rel)) continue; const m = markEntries(st); if (m.breakpoints.length || m.bookmarks.length) o[rel] = m; else delete o[rel]; }
  return o;
}
/** Beim Projektöffnen: gespeicherte Marken einsetzen (sie wirken beim Öffnen der Dateien und beim Debuggen) */
export function markierungenLaden(m: Record<string, FileMarks>): void {
  gemerkt.clear(); for (const [rel, v] of Object.entries(m)) gemerkt.set(rel, { ...v, head: 0 }); markKeys.clear();
  // Dateien, die schon offen sind (Start mit --open läuft neben dem Lesen der Sitzung): die Marken jetzt einsetzen, sonst blieben sie leer und überschrieben die gespeicherten
  for (const [rel, st] of [...states]) {
    const g = gemerkt.get(rel); if (!g || tabOf(rel)?.scratch) continue; const m0 = readMarks(st); if (m0.breakpoints.length || m0.bookmarks.length) continue;
    const an = (v: MarkEntry[]) => v.map((e) => markAnker(st.doc, e)).filter((l): l is number => l !== null);
    const eff = marksEffect(an(g.breakpoints), an(g.bookmarks)); const v = viewOf(rel);
    if (v) v.dispatch({ effects: eff }); else states.set(rel, st.update({ effects: eff }).state);
  }
  marksRev.n++;
}
/** Zählt Änderungen der Marken (die Sitzung speichert sie dann) */
export const marksRev = $state({ n: 0 });
const markKeys = new Map<string, string>();
export function gemerktLeeren(): void { gemerkt.clear(); markKeys.clear(); scrolls.clear(); }

function drop(rel: string, umzug = false): void {
  const i = ed.tabs.findIndex((x) => x.rel === rel); if (i < 0) return;
  const wasScratch = !!ed.tabs[i]!.scratch; const b = snapshotGroups();
  if (umzug) { gemerkt.delete(rel); markKeys.delete(rel); marksRev.n++; }
  else if (projektReiter(ed.tabs[i]!)) { const st0 = states.get(rel); if (st0) { const m = markEntries(st0); if (m.breakpoints.length || m.bookmarks.length || st0.selection.main.head > 0) gemerkt.set(rel, { ...m, head: st0.selection.main.head }); else gemerkt.delete(rel); markKeys.delete(rel); marksRev.n++; } }
  scrolls.delete(rel);
  removeTab(gstate, rel); if (umzug) lspVergessen(rel); else lspClose(rel); setBlockDiags(rel, []); states.delete(rel); saved.delete(rel); platte.delete(rel); stats.delete(rel);
  afterGroups(b);
  if (wasScratch) sessionHooks.scratch();
  textHooks.geaendert();
}
/** Reiter schließen; bei ungespeicherten Änderungen erst nachfragen */
export function closeTab(rel: string): void { const tb = tabOf(rel); if (!tb) return; if (tb.dirty) ed.closing = rel; else drop(rel); }
export async function closeDecision(what: "save" | "discard" | "cancel"): Promise<void> {
  const rel = ed.closing; ed.closing = null; if (!rel) return;
  if (what === "cancel") return;
  if (what === "save" && !(await saveTab(rel))) return;
  drop(rel);
}
/** Gibt es irgendwo Ungespeichertes? Textreiter, Diskette, Grafik-Editoren und Tracker (Fenster schließen, Umbenennen, Verschieben) */
export const hasDirty = (): boolean => ed.tabs.some((x) => x.dirty) || [dk, sp, pal, kc, kt, bs, tk].some((x) => !!x.view?.dirty);
/** Wie `hasDirty`, dazu die Dateien in eigenen Fenstern (dev#116) */
export const ungespeichert = async (): Promise<boolean> => hasDirty() || (await fensterWirt.fremd()).length > 0;

/** Reiter verschieben (Ziehen): `rel` kommt an die Stelle von `before` */
export function moveTab(rel: string, before: string | null): void {
  const i = ed.tabs.findIndex((x) => x.rel === rel); if (i < 0) return;
  const target = before ? tabOf(before) : undefined;
  if (target && target.group !== ed.tabs[i]!.group) { moveToGroup(rel, target.group, before); return; }
  const [tb] = ed.tabs.splice(i, 1); const j = before ? ed.tabs.findIndex((x) => x.rel === before) : ed.tabs.length;
  ed.tabs.splice(j < 0 ? ed.tabs.length : j, 0, tb!);
}

/** Text vor die Zeile mit der Schreibmarke einer geladenen Quelldatei setzen (Register-Designer): ein Rückgängig-Schritt, die Datei wird nicht gespeichert.
 *  Die Datei muss nicht sichtbar sein; zeigt gerade ein Fenster ihren Zustand, schreibt es, sonst der gespeicherte Zustand. Liefert die Zeile ab 1 oder null (Datei nicht geladen). */
export function einfuegenInDatei(rel: string, text: string): number | null {
  const st = states.get(rel); if (!st || istSystem(rel)) return null;
  const ln = st.doc.lineAt(st.selection.main.head); const insert = text.endsWith("\n") ? text : text + "\n";
  const spec = { changes: { from: ln.from, insert }, selection: { anchor: ln.from + insert.length }, scrollIntoView: true, userEvent: "input" };
  const v = viewOf(rel);
  if (v) v.dispatch(spec); else { onState(rel, st.update(spec).state); if (lspHas(rel)) { lspClose(rel); lspSyncTab(rel); } }
  return ln.number;
}

/** Ein Zahlenliteral einer geladenen Quelldatei ersetzen (Register-Designer): nur wenn an der Stelle noch `alt` steht; ein Rückgängig-Schritt, ohne zu speichern.
 *  Zeile ab 1, Spalten in UTF-16. `false`: Datei nicht geladen oder Stelle geändert. */
export function ersetzeInDatei(rel: string, line: number, from: number, alt: string, neu: string): boolean {
  const st = states.get(rel); if (!st || istSystem(rel) || line > st.doc.lines) return false;
  const ln = st.doc.line(line); const a = ln.from + from; const b = a + alt.length;
  if (b > ln.to || st.doc.sliceString(a, b) !== alt) return false;
  const spec = { changes: { from: a, to: b, insert: neu }, userEvent: "input" };
  const v = viewOf(rel);
  if (v) v.dispatch(spec); else { onState(rel, st.update(spec).state); if (lspHas(rel)) { lspClose(rel); lspSyncTab(rel); } }
  return true;
}

/** Haltepunkte und Lesezeichen eines Reiters (Zeilen ab 1) */
/** Ist der Text der Datei im Editor geladen (dann gilt dort der Stand der Haltepunkte)? */
export const dateiGeladen = (rel: string): boolean => states.has(rel);
export function markersOf(rel: string): { breakpoints: number[]; bookmarks: number[] } { const st = states.get(rel); return st ? readMarks(st) : { breakpoints: [], bookmarks: [] }; }
export function setMarkers(rel: string, breakpoints: number[], bookmarks: number[]): void { const st = states.get(rel); if (st) states.set(rel, st.update({ effects: marksEffect(breakpoints, bookmarks) }).state); }
/** Haltepunkt einer Zeile (ab 1) aus dem Editor nehmen, auch bei Dateien ohne offenen Reiter (gemerkte Marken); ohne Wirkung, wenn dort keiner steht */
export function haltepunktEntfernen(rel: string, line: number): void {
  const st = states.get(rel);
  if (st) {
    const m = readMarks(st); if (!m.breakpoints.includes(line)) return;
    const eff = marksEffect(m.breakpoints.filter((l) => l !== line), m.bookmarks); const v = viewOf(rel);
    if (v) v.dispatch({ effects: eff }); else states.set(rel, st.update({ effects: eff }).state);
    return;
  }
  const g = gemerkt.get(rel); if (g) g.breakpoints = g.breakpoints.filter((e) => e.line !== line);
}

// Dateiverwaltung im Projektbaum

function applyTree(r: TreeResult): void { if (ui.project) ui.project.tree = r.tree; }
export const parentOf = (rel: string): string => (rel.includes("/") ? rel.slice(0, rel.lastIndexOf("/")) : "");
export const baseOf = (rel: string): string => rel.slice(rel.lastIndexOf("/") + 1);

export function findNode(nodes: TreeNode[], rel: string): TreeNode | null { for (const n of nodes) { if (n.rel === rel) return n; const c = n.children && findNode(n.children, rel); if (c) return c; } return null; }

export async function createFile(rel: string): Promise<void> { void schreibschutzMelden(); try { const r = await call("file_create", { rel }); applyTree(r); await oeffneAusBaum(r.rel!); } catch (e) { fail(e); } }
export async function createDir(rel: string): Promise<void> { void schreibschutzMelden(); try { applyTree(await call("dir_create", { rel })); } catch (e) { fail(e); } }

function rekey(oldRel: string, newRel: string): void {
  const tb = tabOf(oldRel); if (!tb) { textHooks.umbenannt(oldRel, newRel); return; }
  const st = states.get(oldRel), sv = saved.get(oldRel);
  const ss = stats.get(oldRel); stats.delete(oldRel); if (ss !== undefined) stats.set(newRel, ss);
  const pl = platte.get(oldRel); platte.delete(oldRel); if (pl) platte.set(newRel, pl);
  states.delete(oldRel); saved.delete(oldRel);
  if (st) states.set(newRel, st);
  if (sv) saved.set(newRel, sv);
  lspClose(oldRel);
  tb.rel = newRel; ed.activeBy = ed.activeBy.map((x) => (x === oldRel ? newRel : x)) as [string | null, string | null]; if (ed.active === oldRel) { ed.active = newRel; ui.selected = newRel; }
  lspSyncTab(newRel);
}
/** Nach Umbenennen oder Verschieben: Reiter umbenennen und die Dateien neu lesen, in denen Include-Pfade angepasst wurden */
async function nachUmzug(r: TreeResult): Promise<void> {
  for (const [a, b] of r.moved ?? []) rekey(a, b);
  for (const [f] of r.rewritten ?? []) if (tabOf(f)) await reloadFile(f);
  const n = (r.rewritten ?? []).reduce((s, x) => s + x[1], 0);
  if (n > 0) toast(t("tree-includes-angepasst", { n }));
}
export async function renameFile(old: string, neu: string): Promise<void> {
  if (await ungespeichert()) { toast(t("tree-umbenennen-erst-speichern"), true); return; }
  void schreibschutzMelden();
  try { const r = await call("file_rename", { old, new: neu }); applyTree(r); await nachUmzug(r); if (ui.selected === old) ui.selected = r.rel!; } catch (e) { fail(e); }
}
export async function renameDir(old: string, neu: string): Promise<void> {
  if (await ungespeichert()) { toast(t("tree-umbenennen-erst-speichern"), true); return; }
  void schreibschutzMelden();
  try { const r = await call("dir_rename", { old, new: neu }); applyTree(r); await nachUmzug(r); if (ui.selected?.startsWith(old + "/")) ui.selected = null; } catch (e) { fail(e); }
}
export async function deleteFile(rel: string, trash = true): Promise<void> {
  try {
    void schreibschutzMelden();
    const r = await call("file_delete", { rel, trash }); applyTree(r); drop(rel);
    if (r.trashed) toast(t("tree-geloescht-papierkorb", { name: baseOf(rel) })); else toast(t("tree-geloescht-endgueltig", { name: baseOf(rel) }));
  } catch (e) {
    // Papierkorb nicht verfügbar: die Datei ist noch da; endgültig nur nach ausdrücklichem Ja (Vorgabe: Abbrechen)
    if (trash && e instanceof CoreError && e.code === "fileops-papierkorb-fehlgeschlagen") { if (await fragen(t("rf-papierkorb-titel"), t("rf-papierkorb-text", { name: baseOf(rel) }), t("rf-endgueltig-loeschen"))) await deleteFile(rel, false); }
    else fail(e);
  }
}
/** Datei im Standardprogramm des Systems öffnen; Programme (.exe, .sh, .app …) nur nach ausdrücklichem Ja (Vorgabe: Abbrechen) */
export async function oeffneExtern(rel: string, danach?: () => void): Promise<void> {
  try { await call("file_external", { rel }); danach?.(); }
  catch (e) {
    if (e instanceof CoreError && e.code === "extern-ausfuehrbar") {
      if (!(await fragen(t("rf-programm-titel"), t("rf-programm-text", { name: baseOf(rel) }), t("rf-trotzdem-oeffnen")))) return;
      try { await call("file_external", { rel, confirmed: true }); danach?.(); } catch (e2) { fail(e2); }
    } else fail(e);
  }
}
/** Datei oder Ordner in einen Zielordner ziehen (`""` = Projektwurzel): Include-Pfade und Projektverweise ziehen mit, vorher wird gesichert */
export async function moveInto(rel: string, kind: "file" | "dir", folder: string): Promise<void> {
  const neu = folder ? `${folder}/${baseOf(rel)}` : baseOf(rel);
  if (neu === rel || (kind === "dir" && (folder === rel || folder.startsWith(rel + "/")))) return;
  if (await ungespeichert()) { toast(t("tree-verschieben-erst-speichern"), true); return; }
  try {
    void schreibschutzMelden();
    const r = await call("tree_move", { from: rel, folder }); applyTree(r);
    for (const [a, b] of r.moved) rekey(a, b);
    for (const [f] of r.rewritten) if (tabOf(f)) await reloadFile(f);
    toast(t("tree-verschoben", { name: baseOf(rel), n: r.rewritten.reduce((s, x) => s + x[1], 0) }));
  } catch (e) { fail(e); }
}
export async function treeUndo(): Promise<void> {
  if (await ungespeichert()) { toast(t("tree-verschieben-erst-speichern"), true); return; }
  try {
    const r = await call("tree_undo"); applyTree(r);
    for (const [a, b] of r.moves) rekey(b, a);
    for (const tb of [...ed.tabs]) if (projektReiter(tb)) await reloadFile(tb.rel);
    toast(t("tree-rueckgaengig-gemacht", { n: r.n }));
  } catch (e) { fail(e); }
}
export async function reloadTree(): Promise<void> { try { applyTree(await call("tree_reload")); } catch (e) { fail(e); } }
export async function copyPath(rel: string): Promise<void> {
  try { const p = await call("abs_path", { rel }); await navigator.clipboard.writeText(p); toast(t("tree-pfad-kopiert", { path: p })); } catch (e) { fail(e); }
}
export async function revealIn(rel: string): Promise<void> { try { await call("file_reveal", { rel }); } catch (e) { fail(e); } }

// Eingabe eines Namens (Neu, Umbenennen, Löschen-Nachfrage)
export function askName(p: Prompt): void { ed.prompt = p; }
export function nameError(v: string): string | null {
  const s = v.trim();
  if (!s) return t("tree-name-leer");
  if (/[\\:*?"<>|]/.test(s)) return t("tree-name-zeichen");
  return null;
}
const ARTS = [{ id: "asm", label: "tree-art-asm", ext: ".asm" }, { id: "basic", label: "tree-art-basic", ext: ".bas" }, { id: "text", label: "tree-art-text", ext: ".txt" }, { id: "notiz", label: "tree-art-notiz", ext: ".md" }, { id: "none", label: "tree-art-keine", ext: "" }];
/** Art zu einem eingegebenen Namen (nach der Endung); `null`, solange keine Endung dasteht */
export function artOfName(name: string): string | null {
  const m = /\.([A-Za-z0-9]+)$/.exec(name.trim()); if (!m) return null;
  const e = m[1]!.toLowerCase();
  return ["asm", "inc", "s"].includes(e) ? "asm" : ["bas", "sbas", "lst", "tur"].includes(e) ? "basic" : e === "txt" ? "text" : ["md", "markdown"].includes(e) ? "notiz" : "none";
}
/** Freier Name im Ordner: `name`, sonst `name-2.ext`, `name-3.ext` … */
export function freeName(folder: string, name: string): string {
  const tree = ui.project?.tree ?? []; const taken = (n: string) => !!findNode(tree, folder ? `${folder}/${n}` : n);
  if (!taken(name)) return name;
  const m = /^(.*?)(\.[^.]+)?$/.exec(name)!; const base = m[1]!, ext = m[2] ?? "";
  for (let i = 2; i < 1000; i++) { const n = `${base}-${i}${ext}`; if (!taken(n)) return n; }
  return name;
}
const withExt = (name: string, ext: string) => (/\.[A-Za-z0-9]+$/.test(name) ? name : name + ext);
export function newFileIn(folder: string, art = "asm"): void {
  const arts = ARTS.map((a) => ({ id: a.id, label: t(a.label), ext: a.ext }));
  askName({ title: t("tree-neue-datei"), label: t("tree-name-label"), value: "", ok: t("dialog-anlegen"), validate: nameError, arts, art,
    onok: (v, id) => { const ext = ARTS.find((a) => a.id === id)?.ext ?? ".asm"; const n = withExt(v.trim(), ext); return createFile(folder ? `${folder}/${n}` : n); } });
}
export function newNoteIn(folder: string): void {
  askName({ title: t("tree-neue-notiz"), label: t("tree-name-label"), value: freeName(folder, "notiz.md"), ok: t("dialog-anlegen"), validate: nameError, onok: (v) => { const n = withExt(v.trim(), ".md"); return createFile(folder ? `${folder}/${n}` : n); } });
}
export function newDirIn(folder: string): void { askName({ title: t("tree-neuer-ordner"), label: t("tree-name-label"), value: "", ok: t("dialog-anlegen"), validate: nameError, onok: (v) => createDir(folder ? `${folder}/${v.trim()}` : v.trim()) }); }
export function renameAsk(rel: string, kind: "file" | "dir"): void {
  askName({ title: t("tree-umbenennen"), label: t("tree-name-label"), value: baseOf(rel), ok: t("dialog-umbenennen"), validate: nameError, onok: (v) => { const n = parentOf(rel) ? `${parentOf(rel)}/${v.trim()}` : v.trim(); return kind === "file" ? renameFile(rel, n) : renameDir(rel, n); } });
}
export async function deleteAsk(rel: string): Promise<void> {
  let korb = true; try { korb = await call("tree_can_trash"); } catch { /* weiter mit Papierkorb */ }
  askName({ title: t("tree-loeschen"), label: korb ? t("tree-loeschen-frage", { name: baseOf(rel) }) : t("tree-loeschen-endgueltig-frage", { name: baseOf(rel) }), value: "", ok: t("dialog-loeschen"), onok: () => deleteFile(rel, korb) });
}

/** Beim Projektwechsel oder Schließen alles zurücksetzen */
/** Texte der ungespeicherten Reiter (Datei → Text), für die Projektsuche */
/** Aktueller (auch ungespeicherter) Text eines offenen Reiters */
export function textOf(rel: string): string | null { return states.get(rel)?.doc.toString() ?? null; }
/** Offene Quelltext-Reiter einer Sprache (`asm` oder `basic`), der aktive zuerst; unbenannte Reiter zählen nicht */
export function sourceTabs(lang: "asm" | "basic"): string[] { const t = ed.tabs.filter((x) => x.lang === lang && projektReiter(x)).map((x) => x.rel); return t.sort((a, b) => (b === ed.active ? 1 : 0) - (a === ed.active ? 1 : 0)); }
/** Text unter der Cursorzeile des Reiters `rel` einfügen (am Zeilenanfang: davor, sonst hinter der Zeile); wechselt dazu in die Code-Ansicht */
export async function insertAtCursorLine(rel: string, text: string): Promise<boolean> {
  activate(rel); ui.mode = "code"; ui.extra = null;
  let v: EditorView | null = null;
  for (let i = 0; i < 30 && !v; i++) { await new Promise((r) => requestAnimationFrame(() => r(null))); const c = getView(); if (c && ed.active === rel) v = c; }
  if (!v) return false;
  const head = v.state.selection.main.head; const ln = v.state.doc.lineAt(head); const front = head === ln.from; const at = front ? ln.from : ln.to;
  const ins = front ? `${text}\n` : `\n${text}`;
  v.dispatch({ changes: { from: at, insert: ins }, selection: { anchor: at + ins.length }, scrollIntoView: true }); v.focus(); return true;
}
/** Text als eigener Block ans Ende des Reiters `rel` anhängen (nach einer Leerzeile); wechselt dazu in die Code-Ansicht */
export async function appendAtEnd(rel: string, text: string): Promise<boolean> {
  activate(rel); ui.mode = "code"; ui.extra = null;
  let v: EditorView | null = null;
  for (let i = 0; i < 30 && !v; i++) { await new Promise((r) => requestAnimationFrame(() => r(null))); const c = getView(); if (c && ed.active === rel) v = c; }
  if (!v) return false;
  const end = v.state.doc.length; const alt = v.state.doc.toString();
  const vor = !alt ? "" : alt.endsWith("\n\n") ? "" : alt.endsWith("\n") ? "\n" : "\n\n";
  v.dispatch({ changes: { from: end, insert: `${vor}${text}\n` }, selection: { anchor: end + vor.length }, scrollIntoView: true }); v.focus(); return true;
}
export function dirtyTexts(): Record<string, string> { const o: Record<string, string> = {}; for (const tb of ed.tabs) if (tb.dirty && !tb.scratch) { const st = states.get(tb.rel); if (st) o[tb.rel] = st.doc.toString(); } return o; }
export function resetEditor(): void { lspReset(); resetSearch(); resetBau(); resetTests(); ed.tabs = []; ed.active = null; ed.activeBy = [null, null]; ed.focus = 0; gemerktLeeren(); states.clear(); saved.clear(); platte.clear(); stats.clear(); ed.closing = null; ed.prompt = null; bump(); }

/** Gehe zu Zeile: eigener Dialog (statt der CodeMirror-Leiste, die beim Reiterwechsel stört) */
export function gotoLineAsk(): void {
  const v = getView(); if (!v) return; const max = v.state.doc.lines;
  const bad = (s: string) => { const n = Number(s.trim()); return Number.isInteger(n) && n >= 1 && n <= max ? null : t("editor-goto-invalid", { max }); };
  askName({ title: t("editor-goto-title"), label: t("editor-goto-label", { max }), value: String(ed.cursor.line), ok: t("editor-goto-ok"), validate: bad,
    onok: (s) => { const ln = v.state.doc.line(Number(s.trim())); v.dispatch({ selection: { anchor: ln.from }, scrollIntoView: true }); v.focus(); } });
}

// Abfrage ungespeicherter Änderungen vor Projektwechsel und Beenden
let leaveResolve: ((go: boolean) => void) | null = null;
/** `true`, wenn fortgefahren werden darf (nichts offen, gespeichert oder verworfen); sonst `false` (Abbrechen) */
export async function confirmLeave(ohneScratch = false): Promise<boolean> {
  if (ui.project?.uebung) return schliesseDokumente().then(() => true);   // Übungsprojekt der geführten Tour: nichts zu speichern
  const fremd = await fensterWirt.fremd();   // auch Dateien in eigenen Fenstern (dev#116)
  const dirty = ed.tabs.filter((x) => x.dirty && !(ohneScratch && x.scratch)); const disk = [...(dk.view?.dirty ? [{ name: `${dk.view.title} (${dk.view.format})`, scratch: false }] : []), ...(kt.view?.dirty ? [{ name: kt.view.title, scratch: false }] : []), ...(sp.view?.dirty ? [{ name: sp.view.title, scratch: false }] : []), ...(pal.view?.dirty ? [{ name: pal.view.title, scratch: false }] : []), ...(kc.view?.dirty ? [{ name: kc.view.title, scratch: false }] : []), ...(bs.view?.dirty ? [{ name: bs.view.title, scratch: false }] : []), ...(tk.view?.dirty ? [{ name: tk.view.title, scratch: false }] : [])];
  disk.push(...fremd.map((f) => ({ name: fensterWirt.name(f), scratch: false })));
  if (!dirty.length && !disk.length) { void closeSprite(); void closePalette(); void closeKacheln(); void closeKarten(); void closeBildschirm(); void closeSong(); return Promise.resolve(true); }
  ed.leaving = { names: [...dirty.map((x) => tabName(x.rel)), ...disk.map((x) => x.name)].join(", "), items: [...dirty.map((x) => ({ name: tabName(x.rel), scratch: !!x.scratch })), ...disk] };
  return new Promise((res) => { leaveResolve = res; });
}
/** Alle Dokument-Editoren schließen, ohne zu speichern */
export async function schliesseDokumente(): Promise<void> {
  if (dk.view) await closeDisk(); await closeSprite(); await closePalette(); await closeKacheln(); await closeKarten(); await closeBildschirm(); await closeSong();
}
export async function leaveDecision(what: "save" | "discard" | "cancel"): Promise<void> {
  const r = leaveResolve; leaveResolve = null;
  ed.leaving = null;
  // saveAll wartet auch auf die Namensabfragen unbenannter Reiter
  if (what === "save") { await saveAll(); for (const f of await fensterWirt.fremd()) if (!(await fensterWirt.speichern(f))) { r?.(false); return; } if (dk.view?.dirty) await saveDisk(); if (sp.view?.dirty) await saveSprite(); if (pal.view?.dirty) await savePalette(); if (kc.view?.dirty) await saveKacheln(); if (kt.view?.dirty) await saveKarten(); if (bs.view?.dirty) await saveBildschirm(); if (tk.view?.dirty) await saveSong(); if (hasDirty() || sp.view?.dirty || pal.view?.dirty || kc.view?.dirty || bs.view?.dirty || tk.view?.dirty) { r?.(false); return; } }
  if (what === "discard") { for (const f of await fensterWirt.fremd()) await fensterWirt.verwerfen(f); sessionHooks.discard(); textHooks.leeren(); if (dk.view?.dirty) await closeDisk(); } if (what !== "cancel") { await closeSprite(); await closePalette(); await closeKacheln(); await closeKarten(); await closeBildschirm(); await closeSong(); sessionHooks.flush(); } r?.(what !== "cancel");
}

// Änderungen von außen: beim Zurückkehren ins Fenster Größe und Zeit der offenen Dateien vergleichen
const stats = new Map<string, [number, number] | null>();
async function stat(rel: string): Promise<void> { try { const [s] = await call("file_stats", { rels: [rel] }); stats.set(rel, s ?? null); } catch { /* ohne Kern nichts */ } }
export async function reloadFile(rel: string): Promise<boolean> {
  const tab = tabOf(rel); if (!tab || tab.system) return false;
  try {
    const f = await call("file_read", { rel }); const old = states.get(rel); const mk = markersOf(rel); const head = old?.selection.main.head ?? 0;
    const st = makeState(rel, f.text, f.lang); states.set(rel, st); saved.set(rel, st.doc); platte.set(rel, { text: f.text, eol: f.eol });
    tab.eol = f.eol; tab.lang = f.lang; tab.dirty = false; tab.conflict = false;
    setMarkers(rel, mk.breakpoints, mk.bookmarks);
    const s2 = states.get(rel)!; states.set(rel, s2.update({ selection: { anchor: Math.min(head, s2.doc.length) } }).state);
    lspClose(rel); lspSyncTab(rel);
    await stat(rel); bump(rel);
    kodierungMelden(f);
    return true;
  } catch (e) { fail(e); return false; }
}
export async function checkExternal(): Promise<void> {
  if (ui.project) { try { const r = await call("tree_reload"); if (JSON.stringify(r.tree) !== JSON.stringify(ui.project.tree)) ui.project.tree = r.tree; } catch { /* Projekt schon zu */ } }   // von außen angelegte oder gelöschte Dateien erscheinen beim Zurückkehren ins Fenster
  const rels = ed.tabs.filter(projektReiter).map((x) => x.rel); if (!rels.length) return;
  let cur; try { cur = await call("file_stats", { rels }); } catch { return; }
  for (let i = 0; i < rels.length; i++) {
    const rel = rels[i]!, now = cur[i] ?? null, was = stats.get(rel);
    if (was === undefined) { stats.set(rel, now); continue; }
    if ((now === null && was === null) || (now && was && now[0] === was[0] && now[1] === was[1])) continue;
    stats.set(rel, now); const tab = tabOf(rel); if (!tab) continue;
    if (now === null) { toast(t("editor-extern-geloescht", { name: baseOf(rel) }), true); tab.dirty = true; continue; }
    if (tab.dirty) { if (!tab.conflict) { tab.conflict = true; toast(t("editor-extern-konflikt", { name: baseOf(rel) }), true); } }
    else { await reloadFile(rel); toast(t("editor-extern-neu", { name: baseOf(rel) })); }
  }
}

// Unbenannte Reiter und Notizen (noch ohne Datei; „Speichern“ fragt nach dem Namen)
let scratchN = 0;
/** Unbenannte Reiter mit Inhalt (für die Zwischenkopie) */
export function scratchTexts(): { name: string; text: string; note: boolean }[] {
  const o: { name: string; text: string; note: boolean }[] = [];
  for (const tb of ed.tabs) if (tb.scratch) { const st = states.get(tb.rel); const text = st?.doc.toString() ?? ""; if (text.trim()) o.push({ name: tb.title ?? tb.rel, text, note: tb.scratch === "note" }); }
  return o;
}
/** Einen gesicherten unbenannten Reiter wieder anlegen (mit Inhalt, als ungespeichert) */
export function restoreScratch(text: string, note: boolean): void {
  newScratch(note);
  const rel = ed.active!; const st = states.get(rel); if (!st) return;
  states.set(rel, st.update({ changes: { from: 0, to: st.doc.length, insert: text } }).state); bump(rel);
  const tb = tabOf(rel); if (tb) tb.dirty = true;
}
export function newScratch(note: boolean): void {
  scratchN++; const id = `\u0001scratch:${scratchN}`; const lang: TextLang = note ? "markdown" : "asm"; const title = t(note ? "editor-notiz" : "editor-unbenannt", { n: scratchN });
  const st = makeState(id, "", lang, title); states.set(id, st); saved.set(id, st.doc);
  ed.tabs.push({ rel: id, lang, eol: "lf", dirty: false, scratch: note ? "note" : "text", title, group: ed.focus }); activate(id);
}
const langOf = (rel: string): TextLang => { const l = rel.toLowerCase(); return /\.(asm|inc|s)$/.test(l) ? "asm" : /\.(sbas|bas|lst|tur)$/.test(l) ? "basic" : /\.(md|markdown)$/.test(l) ? "markdown" : "plain"; };
function saveScratchAs(rel: string): Promise<boolean> {
  const tab = tabOf(rel); const st = states.get(rel); if (!tab || !st) return Promise.resolve(false);
  const note = tab.scratch === "note"; const arts = ARTS.map((a) => ({ id: a.id, label: t(a.label), ext: a.ext }));
  return new Promise<boolean>((res) => {
    askName({ title: t("editor-speichern-unter"), label: t("tree-name-label"), value: freeName("", note ? "notiz.md" : "neu.asm"), ok: t("close-speichern"), validate: nameError, arts, art: note ? "notiz" : "asm",
      oncancel: () => res(false),
      onok: async (v, id) => {
        try {
          const name = withExt(v.trim(), ARTS.find((a) => a.id === id)?.ext ?? "");
          const r = await call("file_create", { rel: name }); applyTree(r); const nrel = r.rel!;
          await call("file_write", { rel: nrel, text: st.doc.toString(), eol: "lf" });
          rekey(rel, nrel); const nt = tabOf(nrel)!; nt.scratch = undefined; sessionHooks.scratch(); nt.title = undefined; nt.lang = langOf(nrel);
          saved.set(nrel, st.doc); platte.set(nrel, geschrieben(st.doc.toString(), "lf")); nt.dirty = false; await stat(nrel); ui.selected = nrel; void refresh(nrel);
          res(true);
        } catch (e) { fail(e); res(false); }
      } });
  });
}

// Art des Reiters (Text, Assembler, BASIC) umschalten: bestimmt Färbung und Faltung
export function setLang(lang: TextLang): void {
  const rel = ed.active; const tab = rel ? tabOf(rel) : undefined; if (!rel || !tab || tab.system) return;
  tab.lang = lang; lspSyncTab(rel);
  if (lang === "plain" || lang === "markdown") { const eff = [setColors.of([]), setFolds.of([])]; const v0 = viewOf(rel); if (v0) v0.dispatch({ effects: eff }); else { const s = states.get(rel); if (s) states.set(rel, s.update({ effects: eff }).state); } }
  else void refresh(rel);
}

// Schriftgröße des Editors (9 bis 28 Punkt), bleibt erhalten
export function initEditor(): void { try { const v = Number(localStorage.getItem("ed-size")); if (v >= 9 && v <= 28) ed.fontSize = v; ed.prettyLine = localStorage.getItem("ed-pretty") !== "0"; ed.wrap = localStorage.getItem("ed-wrap") !== "0"; ed.cycles = localStorage.getItem("ed-cycles") === "1"; ed.zeilenabstand = zeilenabstandAus(localStorage.getItem("ed-lh")); ed.befehlshilfe = befehlshilfeAus(localStorage.getItem("ed-hilfe")); } catch { /* weiter */ } setzeBefehlshilfe(ed.befehlshilfe); applyFont(); }
function applyFont(): void { const st = document.documentElement.style; st.setProperty("--ed-size", `${ed.fontSize}px`); st.setProperty("--ed-lh", String(ZEILENHOEHE[ed.zeilenabstand])); }
/** Zeilenabstand wählen: wirkt sofort in allen offenen Editoren und bleibt erhalten */
export function setZeilenabstand(z: Zeilenabstand): void { ed.zeilenabstand = z; try { localStorage.setItem("ed-lh", z); } catch { /* weiter */ } applyFont(); for (const v of views) v?.requestMeasure(); }
/** Befehlshilfe wählen: wirkt sofort in allen offenen Editoren (die Karte liest die Stufe bei jeder Anfrage) und bleibt erhalten */
export function setBefehlshilfe(b: Befehlshilfe): void { ed.befehlshilfe = b; setzeBefehlshilfe(b); try { localStorage.setItem("ed-hilfe", b); } catch { /* weiter */ } }
export function fontStep(d: number): void { ed.fontSize = Math.max(9, Math.min(28, ed.fontSize + d)); try { localStorage.setItem("ed-size", String(ed.fontSize)); } catch { /* weiter */ } applyFont(); for (const v of views) v?.requestMeasure(); }

// Reiter: nächster, voriger, verschieben
export function stepTab(d: number): void { const l = ed.tabs.filter((x) => x.group === ed.focus); const i = l.findIndex((x) => x.rel === ed.active); if (i < 0 || !l.length) return; activate(l[(i + d + l.length) % l.length]!.rel); }
export function shiftTab(d: number): void {
  const l = ed.tabs.filter((x) => x.group === ed.focus); const i = l.findIndex((x) => x.rel === ed.active); const j = i + d; if (i < 0 || j < 0 || j >= l.length) return;
  const a = ed.tabs.indexOf(l[i]!), b = ed.tabs.indexOf(l[j]!); const [tb] = ed.tabs.splice(a, 1); ed.tabs.splice(b, 0, tb!);
}
export function closeOthers(rel: string): void { for (const tb of [...ed.tabs]) if (tb.rel !== rel) closeTab(tb.rel); }
export function closeEvery(): void { for (const tb of [...ed.tabs]) closeTab(tb.rel); }

export function bookmarkStep(dir: 1 | -1): void { const v = getView(); if (v) jumpBookmark(v, dir); }
export function bookmarkToggle(): void { const v = getView(); if (v) toggleLineMarkSay(v, "bookmark", (x) => toast(x)); }

// Übergabe von Reitern zwischen Hauptfenster und Code-Fenster (dev#116, E3a): Text, Auswahl und Rückgängig-Verlauf reisen als CodeMirror-Zustand,
// Haltepunkte und Lesezeichen setzt das Ziel selbst nach (siehe `editorstate-uebergabe.test.ts`); das Zeilenende steckt am Reiter

/** Alles, was ein Reiter beim Umzug mitnimmt */
export interface ReiterPaket {
  rel: string; lang: TextLang; eol: Eol; dirty: boolean; eolDirty: boolean; scratch?: "text" | "note"; title?: string;
  state: unknown;
  /** gespeicherter Stand, nur wenn der Reiter ungespeichert ist (daran erkennt der Editor, was sich geändert hat) */
  gespeichert: string | null;
  platte: { text: string; eol: Eol } | null;
  marken: { breakpoints: number[]; bookmarks: number[] };
  scroll: number | null;
}
export const reiterDa = (rel: string): boolean => tabOf(rel) !== undefined;
/** Reiter für den Umzug einpacken; `null`: dieser Reiter zieht nicht um (Systembibliothek, erzeugte Datei, wird noch geladen) */
export function reiterPaket(rel: string): ReiterPaket | null {
  const tb = tabOf(rel), st = states.get(rel);
  if (!tb || !st || tb.system || istSystem(rel) || istErzeugt(rel) || oeffnet.has(rel)) return null;
  const sv = saved.get(rel);
  return { rel, lang: tb.lang, eol: tb.eol, dirty: tb.dirty, eolDirty: !!tb.eolDirty, scratch: tb.scratch, title: tb.title, state: st.toJSON({ history: historyField }),
    gespeichert: tb.dirty && sv && !sv.eq(st.doc) ? sv.toString() : null, platte: platte.get(rel) ?? null, marken: readMarks(st), scroll: scrolls.get(rel) ?? null };
}
/** Reiter aus einem Paket anlegen (ein unbenannter bekommt eine eigene Nummer); liefert seinen Namen hier, `null` bei einem kaputten Paket */
export function reiterAufnehmen(p: ReiterPaket): string | null {
  let rel = p.rel;
  if (p.scratch) { scratchN++; rel = `\u0001scratch:${scratchN}`; }
  else if (tabOf(rel)) { activate(rel); return rel; }   // schon da (das Paket kam zweimal an)
  let st: EditorState;
  try { st = EditorState.fromJSON(p.state, makeConfig(rel, p.lang, p.title ?? rel), { history: historyField }); } catch { return null; }
  st = st.update({ effects: marksEffect(p.marken.breakpoints, p.marken.bookmarks) }).state;
  if (debugZeile?.rel === rel) st = st.update({ effects: setDebugLine.of(debugZeile.line) }).state;
  states.set(rel, st); saved.set(rel, p.gespeichert !== null ? Text.of(p.gespeichert.split("\n")) : st.doc);
  if (p.platte) platte.set(rel, p.platte);
  if (p.scroll !== null) scrolls.set(rel, p.scroll);
  ed.tabs.push({ rel, lang: p.lang, eol: p.eol, dirty: p.dirty, eolDirty: p.eolDirty || undefined, scratch: p.scratch, title: p.title, group: ed.focus });
  markKeys.set(rel, JSON.stringify(readMarks(st))); marksRev.n++;
  lspSyncTab(rel);
  activate(rel);
  if (p.scratch) sessionHooks.scratch(); else void stat(rel);
  return rel;
}
/** Der Umzug ist gelungen: der Reiter verschwindet hier, ohne dass der Sprachdienst sein Dokument schließt (das hat inzwischen das andere Fenster) */
export function reiterVergessen(rel: string): void { drop(rel, true); }
/** Reiter ohne Rückfrage entfernen (Antwort „verwerfen“ von dem anderen Fenster) */
export function reiterVerwerfen(rel: string): void { lspClose(rel); drop(rel, true); }
/** Dateien der Reiter, die dieses Fenster besitzt (ohne unbenannte und Systemreiter) */
export const besitzListe = (): string[] => ed.tabs.filter((x) => projektReiter(x) && !istErzeugt(x.rel)).map((x) => x.rel);
/** Reiter mit ungespeicherten Änderungen (für die Rückfrage beim Beenden, die auch das andere Fenster fragt) */
export const ungespeicherteReiter = (): { rel: string; name: string; scratch: boolean }[] => ed.tabs.filter((x) => x.dirty).map((x) => ({ rel: x.rel, name: tabName(x.rel), scratch: !!x.scratch }));
/** Marken der Dateien dieses Fensters (Haltepunkte und Lesezeichen, Zeilen ab 1) */
export function eigeneMarken(): Record<string, { breakpoints: number[]; bookmarks: number[] }> {
  const o: Record<string, { breakpoints: number[]; bookmarks: number[] }> = {};
  for (const tb of ed.tabs) { if (!projektReiter(tb)) continue; const st = states.get(tb.rel); if (st) o[tb.rel] = readMarks(st); }
  // Marken geschlossener Reiter bleiben Haltepunkte des Projekts: der Kern führt sie (Debugger), sie dürfen mit dem Reiter nicht verschwinden
  for (const [rel, g] of gemerkt) if (!(rel in o) && !states.has(rel) && (g.breakpoints.length || g.bookmarks.length)) o[rel] = { breakpoints: g.breakpoints.map((e) => e.line), bookmarks: g.bookmarks.map((e) => e.line) };
  return o;
}
/** Marken, die der Kern ändert (Debugger setzt oder löscht einen Haltepunkt, `von: "kern"`): gehört die Datei diesem Fenster, in den Editor einsetzen, sonst als fremde Marke merken */
export function markenVonAussen(rel: string, m: { breakpoints: number[]; bookmarks: number[] }): void {
  if (states.has(rel)) { setMarkers(rel, m.breakpoints, m.bookmarks); marksRev.n++; return; }
  const g = gemerkt.get(rel);
  if (g) { const mk = (l: number) => ({ line: l, text: g.breakpoints.find((e) => e.line === l)?.text ?? "" }); g.breakpoints = m.breakpoints.map(mk); }
  fremdeMarkenSetzen(rel, m);
}
/** Ungespeicherter Text für die Zwischenkopie: benannte Dateien, auf Wunsch auch unbenannte Reiter mit Inhalt */
export function spiegelEintraege(mitUnbenannten: boolean): { rel: string; text: string; lang: TextLang; eol: Eol; scratch?: boolean; title?: string }[] {
  const o: { rel: string; text: string; lang: TextLang; eol: Eol; scratch?: boolean; title?: string }[] = [];
  for (const tb of ed.tabs) {
    if (!tb.dirty || tb.system) continue; const st = states.get(tb.rel); if (!st) continue;
    if (tb.scratch) { if (mitUnbenannten && st.doc.length) o.push({ rel: tb.rel, text: st.doc.toString(), lang: tb.lang, eol: tb.eol, scratch: true, title: tb.title }); }
    else o.push({ rel: tb.rel, text: st.doc.toString(), lang: tb.lang, eol: tb.eol });
  }
  return o;
}
/** Text einer Datei als ungespeicherte Änderung einsetzen (Wiederherstellen aus der Zwischenkopie); die Datei ist schon als Reiter offen */
export function textErsetzen(rel: string, text: string): boolean {
  const st = states.get(rel); if (!st) return false;
  if (st.doc.toString() === text) return false;
  const nst = st.update({ changes: { from: 0, to: st.doc.length, insert: text } }).state;
  const v = viewOf(rel); if (v) v.setState(nst);
  states.set(rel, nst); onState(rel, nst); bump(rel); return true;
}
/** Wurde die Datei ausdrücklich als Text angefordert (dann bleibt sie auch im Code-Fenster Text)? */
export const istAlsText = (rel: string): boolean => alsText.has(rel);
/** Alles Ungespeicherte speichern, ohne die Namensabfrage unbenannter Reiter abzuwarten; `true`, wenn nichts mehr offen ist */
export async function speichernBenannte(): Promise<boolean> { for (const tb of [...ed.tabs]) if (tb.dirty && !tb.scratch) await saveTab(tb.rel); return !ed.tabs.some((x) => x.dirty && !x.scratch); }
/** Das andere Fenster hat eine Datei im Baum umbenannt oder verschoben: den Reiter hier nachführen */
export function reiterUmbenennen(alt: string, neu: string): void { if (tabOf(alt)) rekey(alt, neu); }
