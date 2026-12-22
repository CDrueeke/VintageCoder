// SPDX-License-Identifier: GPL-3.0-or-later
// Sitzung: zuletzt offene Reiter je Projekt merken und (wenn das Projekt es wünscht) beim Öffnen wiederherstellen; Zwischenkopie unbenannter Reiter.
// Gespeichert wird im Kern (`session.json`, `scratch.json`), nicht in der Oberfläche; so gelten beide Dateien auch für die alte Oberfläche.
import { call } from "./api";
import { ed, findNode, oeffnungLaeuft, projektReiter, openFile, activate, restoreScratch, scratchTexts, sessionHooks, markierungenAlle, markierungenLaden, marksRev } from "./editor.svelte";
import { fail, ui } from "./state.svelte";
import { kannProgramm } from "./programme";
import type { TreeNode } from "./api";

export const sess = $state({ ready: false, root: null as string | null, lastKey: "", enabled: false, offer: null as null | { name: string; text: string; note: boolean }[] });

let timer: ReturnType<typeof setTimeout> | null = null;
const keyOf = (rels: string[], active: string | null, marks: unknown = null): string => rels.join("\n") + "\u0000" + (active ?? "") + "\u0000" + JSON.stringify(marks);

/** Offene Dateien des Projekts (ohne unbenannte Reiter) und aktive Datei */
function snapshot(): { open: string[]; active: string | null; marks: ReturnType<typeof markierungenAlle> } {
  const open = ed.tabs.filter(projektReiter).map((x) => x.rel);
  const a = ed.active && open.includes(ed.active) ? ed.active : null;
  void marksRev.n;   // Haltepunkte und Lesezeichen gehören zur Sitzung und bleiben über einen Neustart
  return { open, active: a, marks: markierungenAlle() };
}

/** Ein Auftrag, der beim Öffnen des Projekts schon eine eigene Datei vorsieht (Startparameter `--open`, „danach“ nach dem Kopieren): dann öffnet das Projekt keine eigene */
export const vorrang = { an: false };
let laufend: Promise<void> = Promise.resolve();
/** Wartet, bis die Sitzung des gerade geöffneten Projekts eingelesen und die Startdatei geöffnet ist */
export const sitzungFertig = (): Promise<void> => laufend;

const istQuelle = (n: TreeNode | null): boolean => !!n && n.kind === "file" && (n.tag === "ASM" || n.tag === "BAS") && !n.rel.startsWith("build/");
function ersteQuelle(ns: TreeNode[]): string | null { for (const n of ns) { if (n.kind === "dir") { const r = ersteQuelle(n.children ?? []); if (r) return r; } else if (istQuelle(n)) return n.rel; } return null; }

/** Nach dem Öffnen eines Projekts zeigt der Code eine Quelldatei: 1. das Start-Programm, 2. die zuletzt geöffnete Quelldatei des Projekts (aus der Sitzung, Benutzerdaten),
 *  3. das erste Programm des Projekts, sonst die erste Quelldatei im Projektbaum. Ohne Quelldatei bleibt der Code leer. Wechselt die Ansicht nicht (Startparameter `--view` bleibt gültig). */
async function startDatei(root: string, s: { open: string[]; active: string | null }): Promise<void> {
  const p = ui.project; if (!p || p.root !== root || p.uebung || ed.active) return;   // wiederhergestellte Reiter (Schalter im Projekt) gelten als ausdrücklicher Wunsch
  let start: string | null = null, quellen: string[] = [];
  try { const i = await call("projekt_info"); start = i.mainEffective; quellen = i.sources.map((q) => q.file); } catch { /* ohne Angaben: weiter mit b und c */ }
  if (ui.project?.root !== root) return;
  const da = (rel: string | null | undefined): rel is string => !!rel && istQuelle(findNode(p.tree, rel));
  let rel: string | null = null;
  if (da(start) && kannProgramm(start)) rel = start;
  else rel = [s.active, ...[...s.open].reverse()].find(da) ?? quellen.find(da) ?? ersteQuelle(p.tree);
  if (rel && !ed.active && !oeffnungLaeuft()) await openFile(rel);   // hat inzwischen jemand eine Datei geöffnet oder angefordert, bleibt es dabei
}

/** Nach dem Öffnen eines Projekts: Sitzung lesen, wenn eingeschaltet die Reiter wieder öffnen, sonst die Startdatei zeigen */
export function restoreSession(root: string): Promise<void> { return (laufend = restoreSessionEcht(root)); }
async function restoreSessionEcht(root: string): Promise<void> {
  sess.ready = false; sess.root = root;
  try {
    const s = await call("session_get");
    if (ui.project?.root !== root) return;
    sess.enabled = s.enabled; markierungenLaden(s.marks ?? {});
    const eigene = vorrang.an || ed.active !== null || oeffnungLaeuft(); vorrang.an = false;
    if (s.enabled) { for (const rel of s.open) { await openFile(rel); if (ui.project?.root !== root) return; } if (s.active) activate(s.active); }
    if (!eigene) await startDatei(root, s);
  } catch (e) { fail(e); }
  if (ui.project?.root !== root) return;
  { const sn = snapshot(); sess.lastKey = keyOf(sn.open, sn.active, sn.marks); } sess.ready = true;
}

/** Sofort schreiben (vor dem Beenden oder Projektwechsel) */
export async function flushSession(): Promise<void> {
  if (timer) { clearTimeout(timer); timer = null; }
  if (!sess.ready || !ui.project) return;
  const s = snapshot(); const k = keyOf(s.open, s.active, s.marks); if (k === sess.lastKey) return;
  sess.lastKey = k;
  try { await call("session_set", s); } catch { /* die Sitzung ist nur eine Bequemlichkeit */ }
}

export async function setRestoreTabs(on: boolean): Promise<void> {
  try { await call("restore_tabs_set", { on }); sess.enabled = on; } catch (e) { fail(e); }
}

/** Zwischenkopie: unbenannte Reiter mit Inhalt sichern (verzögert); beim Beenden mit Verwerfen löscht `clearScratch` sie */
let stimer: ReturnType<typeof setTimeout> | null = null;
export function scheduleScratch(): void {
  if (stimer) clearTimeout(stimer);
  stimer = setTimeout(() => { stimer = null; void writeScratch(); }, 1500);
}
export async function writeScratch(): Promise<void> {
  if (stimer) { clearTimeout(stimer); stimer = null; }
  try { await call("scratch_set", { entries: scratchTexts() }); } catch { /* ohne Kern nichts */ }
}
export async function clearScratch(): Promise<void> { if (stimer) { clearTimeout(stimer); stimer = null; } try { await call("scratch_set", { entries: [] }); } catch { /* weiter */ } }

/** Beim Start: gibt es gesicherte unbenannte Reiter einer früheren Sitzung? Dann fragt ein Dialog */
export async function checkScratch(): Promise<void> {
  try { const r = await call("scratch_get"); if (r.enabled && r.entries.length) sess.offer = r.entries.map((e) => ({ name: e.name, text: e.text, note: e.note })); } catch { /* ohne Kern nichts */ }
}
export async function scratchAnswer(restore: boolean): Promise<void> {
  const o = sess.offer; sess.offer = null; if (!o) return;
  if (restore) { for (const e of o) restoreScratch(e.text, e.note); ui.mode = "code"; await writeScratch(); } else await clearScratch();
}

export function startSitzung(): void {
  sessionHooks.scratch = scheduleScratch; sessionHooks.discard = () => void clearScratch(); sessionHooks.flush = () => void flushSession();
  $effect.root(() => {
    $effect(() => {
      const s = snapshot(); const k = keyOf(s.open, s.active, s.marks);
      if (!sess.ready || !ui.project || k === sess.lastKey) return;
      if (timer) clearTimeout(timer);
      timer = setTimeout(() => void flushSession(), 300);
    });
  });
}
