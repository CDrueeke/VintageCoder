// SPDX-License-Identifier: GPL-3.0-or-later
// Die Tour läuft in einem eigenen, gesperrten Übungsprojekt (Kern: `tour_uebung_start`). Vorher wird der Stand des Anwenders festgehalten,
// danach wieder hergestellt: Projekt (ohne Eintrag in „Zuletzt geöffnet“), Reiter, unbenannte Reiter, Bereich und Layout.
import { tick } from "svelte";
import { call } from "../api";
import { activate, confirmLeave, ed, openFile, projektReiter, restoreScratch, schliesseDokumente, scratchTexts } from "../editor.svelte";
import { lay, overlay } from "../layout.svelte";
import { flushSession, sess } from "../sitzung.svelte";
import { fail, ui, type ExtraView } from "../state.svelte";
import type { Mode } from "../nav";

export interface Umgebung { root: string | null }

interface Gesichert {
  root: string | null; open: string[]; active: string | null; scratch: ReturnType<typeof scratchTexts>;
  mode: Mode; sub: Record<string, string>; extra: ExtraView; selected: string | null;
  sidebar: boolean; panel: boolean; debugBaum: boolean; zen: boolean; dock: typeof ed.dock; max: typeof lay.max;
}
let gesichert: Gesichert | null = null;

function festhalten(): Gesichert {
  return {
    root: ui.project?.root ?? null, open: ed.tabs.filter(projektReiter).map((x) => x.rel), active: ed.tabs.find((x) => x.rel === ed.active && projektReiter(x))?.rel ?? null, scratch: scratchTexts(),
    mode: ui.mode, sub: { ...ui.sub }, extra: ui.extra, selected: ui.selected,
    sidebar: ui.sidebar, panel: ui.panel, debugBaum: ui.debugBaum, zen: ui.zen, dock: ed.dock, max: lay.max,
  };
}

/** Nach dem Projektwechsel: warten, bis die Oberfläche die Reiter zurückgesetzt und die Sitzung gelesen hat */
async function projektBereit(root: string | null): Promise<void> {
  for (let i = 0; i < 200; i++) {
    await tick();
    if (root === null || (sess.ready && sess.root === root)) return;
    await new Promise((r) => setTimeout(r, 25));
  }
}

export async function betreten(): Promise<Umgebung | null> {
  if (!(await confirmLeave(true))) return null;   // die übliche Nachfrage; „Abbrechen“: keine Tour
  await flushSession();
  const g = festhalten();
  let p;
  try { p = await call("tour_uebung_start"); } catch (e) { fail(e); return null; }
  gesichert = g;
  ui.project = p; ui.editorsOff = p.editorsOff ?? []; ui.selected = null; ui.extra = null; ui.mode = "code";
  ui.zen = false; lay.max = null;
  await projektBereit(p.root);
  ui.sidebar = !overlay(); ui.panel = false;
  return { root: p.root };
}

export async function verlassen(): Promise<void> {
  const g = gesichert; gesichert = null; if (!g) return;
  await schliesseDokumente();
  let p = null;
  if (g.root) { try { p = await call("project_open", { path: g.root, merken: false }); } catch (e) { fail(e); } }
  if (!p) { try { await call("tour_uebung_ende"); } catch (e) { fail(e); } }
  ui.project = p; ui.editorsOff = p?.editorsOff ?? [];
  await projektBereit(p?.root ?? null);
  if (p) for (const rel of g.open) await openFile(rel);
  for (const e of g.scratch) restoreScratch(e.text, e.note);
  if (p && g.active) activate(g.active);
  Object.assign(ui.sub, g.sub);
  ui.mode = g.mode; ui.extra = g.extra; ui.selected = g.selected;
  ui.sidebar = g.sidebar; ui.panel = g.panel; ui.debugBaum = g.debugBaum; ui.zen = g.zen; ed.dock = g.dock; lay.max = g.max;
}

/** Ein anderes Projekt ist schon offen: nichts zurückstellen. Unbenannte Reiter von vorher kommen trotzdem wieder, damit kein Text verloren geht. */
export function aufgeben(): void {
  const g = gesichert; gesichert = null; if (!g) return;
  void (async () => {
    await schliesseDokumente();
    await projektBereit(ui.project?.root ?? null);
    for (const e of g.scratch) restoreScratch(e.text, e.note);
  })();
}
