// SPDX-License-Identifier: GPL-3.0-or-later
// ToDo-Liste (dev#112): die Einträge liefert der Kern (`todo_scan`, ganzes Projekt, mit den Texten ungespeicherter Reiter); hier steht nur der Anzeigezustand.
import { call, on, type TodoItem } from "./api";
import { fail, toast, ui } from "./state.svelte";
import { errorText, t } from "./i18n.svelte";

export const td = $state({ items: [] as TodoItem[], marks: [] as string[], enabled: true, files: 0, incomplete: false, laden: false, nurDatei: false, filter: "", sel: -1, erzeugt: "" });
let texts: () => Record<string, string> = () => ({});
let timer: ReturnType<typeof setTimeout> | undefined;
let nr = 0;

/** Texte ungespeicherter Reiter liefern (sie gehen der Datei auf der Platte vor) */
export function bindTodoTexts(f: () => Record<string, string>): void { texts = f; }

/** Liste neu vom Kern holen; ältere Antworten werden verworfen */
export async function todoLaden(): Promise<void> {
  clearTimeout(timer);
  if (!ui.project) { td.items = []; td.files = 0; td.incomplete = false; return; }
  const my = ++nr; td.laden = true;
  try {
    const r = await call("todo_scan", { overrides: texts() });
    if (my !== nr) return;
    td.items = r.items; td.marks = r.marks; td.enabled = r.enabled; td.files = r.files; td.incomplete = r.incomplete;
    if (td.sel >= td.items.length) td.sel = -1;
  } catch { if (my === nr) { td.items = []; td.files = 0; } }
  finally { if (my === nr) td.laden = false; }
}
/** Nach Änderungen entprellt neu laden */
export function todoSoon(): void { clearTimeout(timer); timer = setTimeout(() => void todoLaden(), 700); }

/** Datei(en) im Projekt erzeugen (Knopf und Befehl); meldet, was geschrieben wurde */
export async function todoErzeugen(): Promise<void> {
  try {
    const r = await call("todo_erzeugen", { overrides: texts() });
    toast(r.files.length ? t("todo-erzeugt", { n: r.files.length, dateien: r.files.join(", ") }) : t("todo-unveraendert"));
    if (r.files.length) { td.erzeugt = r.files.join(", "); const { reloadTree } = await import("./editor.svelte"); await reloadTree(); }
  } catch (e) { fail(e); }
}

/** Sichtbare Einträge: Marke gewählt, „Nur diese Datei“ */
export function sichtbar(aktiv: string | null): TodoItem[] { return td.items.filter((i) => (!td.filter || i.marke === td.filter) && (!td.nurDatei || i.rel === aktiv)); }
/** Anzahl je Marke (für die Auswahl), bei „Nur diese Datei“ nur dieser Datei */
export function anzahl(marke: string, aktiv: string | null): number { return td.items.filter((i) => (!marke || i.marke === marke) && (!td.nurDatei || i.rel === aktiv)).length; }
/** Zeile für die Zwischenablage: `TODO: Text (main.asm, Zeile 4)` */
export function todoZeile(i: TodoItem): string { return t("todo-zeile", { marke: i.marke, text: i.text, rel: i.rel, line: i.line }); }

/** Nächstes oder voriges ToDo nach der Stelle des Cursors (Reihenfolge: Datei, Zeile; am Ende von vorn). */
export function nachbar(liste: TodoItem[], rel: string | null, line: number, vor: boolean): TodoItem | null {
  if (!liste.length) return null;
  const k = (i: { rel: string; line: number }) => (rel === null ? 1 : i.rel < rel ? -1 : i.rel > rel ? 1 : Math.sign(i.line - line));
  if (vor) { for (let n = liste.length - 1; n >= 0; n--) if (k(liste[n]!) < 0) return liste[n]!; return liste[liste.length - 1]!; }
  for (const i of liste) if (k(i) > 0) return i;
  return liste[0]!;
}

let listening = false;
export async function startTodo(): Promise<void> {
  if (listening) return; listening = true;
  await on("todo:erzeugt", (p) => { td.erzeugt = (p as { files: string[] }).files.join(", "); void import("./editor.svelte").then((m) => m.reloadTree()); });
  await on("todo:error", (p) => { const e = p as { code: string; args: Record<string, unknown> }; toast(errorText(e.code, e.args), true); });
}
