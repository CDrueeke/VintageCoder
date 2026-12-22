// SPDX-License-Identifier: GPL-3.0-or-later
// Export-Dialog der Medien-Editoren (E3.4): Format, Name, Adresse, Vorschau; speichern ins Projekt, per Include einbinden, direkt in den Quelltext kopieren,
// im Emulator testen. Für BASIC DATA-Zeilen, auf Wunsch mit DATA-Loader (ohne Loader: mit Einleseroutine). Rust rechnet alles; hier steht nur der Dialogzustand.
import { call } from "./api";
import { buildRun } from "./bau.svelte";
import { appendAtEnd, insertAtCursorLine, sourceTabs, textOf } from "./editor.svelte";
import { t } from "./i18n.svelte";
import { fail, toast } from "./state.svelte";
import { fensterWirt } from "./fensterwirt";

/** Angaben des Kerns zum DATA-Loader (nur Format BASIC DATA): Sperrgrund oder Belegung; `routine`: hier gibt es keinen Loader */
export interface LoaderInfo { locked: string | null; routine?: boolean; addrError?: string; error?: string; include?: string; call?: string; targets?: string[]; protect?: string | null; chars?: number | null; free?: number; growth?: number; seconds?: number; estimated?: boolean; warnings?: string[] }

export const ex = $state({
  open: false, docId: null as number | null, rel: "", kind: "", name: "", addr: "$2000", format: "asm", tab: "text" as "text" | "hex", target: "",
  loader: false, routine: false, activate: true, platz: "auto" as "auto" | "eigen", at: "$3000", info: null as LoaderInfo | null,
  files: [] as [string, number][], text: "", hex: "", error: null as string | null, busy: false, message: "" as string, ok: true,
});
/** Wo die Quelltext-Reiter liegen und wo gebaut wird: im Hauptfenster hier, aus einem Editorfenster über das Hauptfenster (dev#116) */
export const quelltext = {
  // Dateien im Code-Fenster gelten wie die im Hauptfenster (E3a-Lücke): der Dialog sieht sie, liest und beschreibt sie über das andere Fenster
  reiter: (lang: "asm" | "basic"): string[] => [...sourceTabs(lang), ...fensterWirt.codeDatei.liste(lang)],
  text: async (rel: string): Promise<string | null> => textOf(rel) ?? (await fensterWirt.codeDatei.text(rel)),
  einfuegen: async (rel: string, text: string, amEnde: boolean): Promise<boolean> => (textOf(rel) !== null ? (amEnde ? appendAtEnd : insertAtCursorLine)(rel, text) : !!(await fensterWirt.codeDatei.einfuegen(rel, text, amEnde ? "ende" : "cursor"))),
  starten: async (datei?: string): Promise<void> => buildRun({ then: "run", file: datei }),
  neuEinlesen: async (): Promise<void> => { const { reloadTree } = await import("./editor.svelte"); await reloadTree(); },
};
export const braucht = (f: string): boolean => f === "inc" || f === "prg";
/** Ziel des Einfügens: BASIC bei Format DATA, sonst Assembler */
export const zielSprache = (): "asm" | "basic" => (ex.format === "data" ? "basic" : "asm");
export const ziele = (): string[] => quelltext.reiter(zielSprache());
/** Liefert der Export einen Loader? (Format BASIC DATA, Schalter an, für dieses System und Medium möglich) */
export const mitLoader = (): boolean => ex.format === "data" && ex.kind !== "play" && ex.loader && !ex.info?.locked && !ex.info?.routine;
/** Ohne Loader: DATA-Zeilen auf Wunsch mit Einleseroutine */
export const mitRoutine = (): boolean => ex.format === "data" && !!ex.info?.routine && ex.routine;
const wunsch = async () => ({ activate: ex.activate, at: ex.platz === "eigen" ? ex.at : null, target: ex.target || null, text: ex.target ? await quelltext.text(ex.target) : null });
/** Woher das Medium kommt: offenes Dokument oder Datei im Projekt */
const quelle = () => (ex.docId === null ? { rel: ex.rel } : { docId: ex.docId });

let seq = 0;
async function start(von: { docId: number } | { rel: string }, loader: boolean): Promise<void> {
  try {
    const i = await call("export_info", von);
    Object.assign(ex, { open: true, docId: "docId" in von ? von.docId : null, rel: i.rel, kind: i.kind, name: i.name, addr: i.addr, format: loader || i.kind === "play" ? "data" : "asm", tab: "text", loader, routine: false, activate: true, platz: "auto", at: "$3000", info: null, message: "", error: null, files: [], text: "", hex: "" });
    ex.target = ziele()[0] ?? ""; await preview();
  } catch (e) { fail(e); }
}
export const openExport = (docId: number): Promise<void> => start({ docId }, false);
/** Mediendateien, für die es einen DATA-Loader geben kann (Sprite, Player/Missile, Zeichensatz, Bildschirm, Palette); was das System davon lädt, sagt der Kern */
export const loaderMedium = (rel: string): boolean => /\.(vcsprite|vcpmg|vcchar|vcscreen|vcpal)$/i.test(rel);
/** „Mit Loader einfügen …“ im Projektbaum: der Dialog mit BASIC DATA und Loader für eine Mediendatei */
export const openLoader = (rel: string): Promise<void> => start({ rel }, true);
export async function preview(): Promise<void> {
  if (!ex.open) return; const my = ++seq; ex.busy = true;
  try {
    const lw = ex.format === "data" && ex.loader ? await wunsch() : null;
    const r = await call("export_preview", { ...quelle(), format: ex.format, name: ex.name, addr: ex.addr, routine: ex.format === "data" && ex.routine, target: ex.target || null, loader: lw });
    if (my !== seq) return; ex.files = r.files ?? []; ex.text = r.text ?? ""; ex.hex = r.hex ?? ""; ex.error = r.error ?? null; ex.info = r.loader ?? null;
  } catch (e) { if (my === seq) { ex.error = String(e); } } finally { if (my === seq) ex.busy = false; }
}
export function setFormat(f: string): void { ex.format = f; if (!ziele().includes(ex.target)) ex.target = ziele()[0] ?? ""; if (f === "data" && ex.tab === "hex") ex.tab = "text"; void preview(); }
export function close(): void { ex.open = false; }
const sag = (ok: boolean, text: string) => { ex.ok = ok; ex.message = text; };
const bereit = (): boolean => ex.open && ex.error === null && ex.name.trim() !== "";
const loader = async () => (mitLoader() ? await wunsch() : null);
const neuEinlesen = () => quelltext.neuEinlesen();

export async function saveToProject(): Promise<boolean> {
  if (!bereit()) return false;
  try { const r = await call("export_run", { ...quelle(), action: "save", format: ex.format, name: ex.name, addr: ex.addr, loader: await loader() }); sag(true, t("export-gespeichert", { files: (r.files ?? []).join(", ") })); await neuEinlesen(); return true; }
  catch (e) { fail(e); return false; }
}
/** `.include` (Assembler) bzw. `#include` (BASIC) an der Cursorzeile des Ziel-Reiters; mit Loader bindet die Zeile das Medium selbst ein */
export async function includeIntoSource(): Promise<void> {
  if (!bereit()) return; if (!ex.target) { sag(false, t("export-kein-ziel")); return; }
  try {
    const r = await call("export_run", { ...quelle(), action: "include", name: ex.name, addr: ex.addr, target: ex.target, text: (await quelltext.text(ex.target)) ?? "", loader: await loader() });
    await neuEinlesen();
    if (await quelltext.einfuegen(ex.target, r.line ?? "", false)) { toast(r.call ? t("export-eingefuegt-aufruf", { doc: ex.target, line: r.line ?? "", call: r.call }) : t("export-eingefuegt", { doc: ex.target, line: r.line ?? "" })); close(); } else sag(false, t("export-kein-ziel"));
  } catch (e) { fail(e); }
}
/** Den erzeugten Text selbst in den Quelltext schreiben (ohne Include): an die Cursorzeile, mit Loader ans Ende der Datei (er beginnt mit `END`) */
export async function copyIntoSource(): Promise<void> {
  if (!bereit()) return; if (!ex.target) { sag(false, t("export-kein-ziel")); return; }
  try {
    const w = await loader();
    const r = await call("export_run", { ...quelle(), action: "copy", name: ex.name, addr: ex.addr, targetBasic: ex.format === "data", routine: mitRoutine(), loader: w });
    const text = (r.text ?? "").replace(/\n+$/, "");
    if (await quelltext.einfuegen(ex.target, text, !!w)) { toast(w ? t("export-angehaengt", { doc: ex.target, call: ex.info?.call ?? "" }) : t("export-kopiert", { doc: ex.target })); close(); } else sag(false, t("export-kein-ziel"));
  } catch (e) { fail(e); }
}
/** Speichern, Build und Start: mit Loader ein kleines Testprogramm, sonst die Daten als Assembler */
export async function testInEmulator(): Promise<void> {
  if (!bereit()) return;
  const w = await loader();
  if (w) {
    try { const r = await call("export_run", { ...quelle(), action: "test", name: ex.name, addr: ex.addr, loader: w }); await neuEinlesen(); close(); await quelltext.starten(r.rel); }
    catch (e) { fail(e); }
    return;
  }
  ex.format = "asm"; if (!(await saveToProject())) return; close(); await quelltext.starten();
}
