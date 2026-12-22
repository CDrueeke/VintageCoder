// SPDX-License-Identifier: GPL-3.0-or-later
// Hilfe (E13): Themenliste, Suche, Thema öffnen (mit Zurück), Handbuchbilder (nur mit Zustimmung aus dem Netz). Der Kern liefert Themen und Markdown.
// Dieses Modul läuft im Hauptfenster und im Hilfefenster (dev#116) und kennt darum keinen Editor: was nur das Hauptfenster weiß (Wort unter dem
// Cursor, Zielsystem, Sprache des Reiters), steht in `hilfe-haupt.ts` und kommt über `hilfeWirt`.
import { onLangChange, currentLang } from "./i18n.svelte";
import { call } from "./api";
import { fail, ui } from "./state.svelte";

export interface HThema { id: string; group: string; title: string; /** Editoren des Projekts, zu denen das Thema gehört (leer: immer sichtbar) */ editors?: string[] }
export interface HTreffer { id: string; title: string; snippet: string }
export const hp = $state({ themen: [] as HThema[], suche: "", treffer: [] as HTreffer[], doc: null as null | { title: string; markdown: string; id: string }, verlauf: [] as string[], busy: false, nichts: "", ask: null as null | (() => void), /** Scrollstand des Themas (wandert beim Umzug mit) */ rolle: 0 });

export type HilfeSprache = "asm" | "basic";
/** Was das Fenster beisteuert: Zielsystem und Sprache für `help_open`; `woanders` übernimmt F1, wenn die Hilfe in ihrem eigenen Fenster steht */
export const hilfeWirt = {
  ziel: (): string => (ui.project?.systems?.[0] ?? "").toLowerCase(),
  sprache: (): HilfeSprache => "asm",
  woanders: null as null | ((key?: string, ohneFokus?: boolean) => Promise<boolean>),
  /** Zustimmung zu den Handbuchbildern merken: das Hauptfenster geht über die Einstellungen, das Hilfefenster darf nur diesen einen Wert setzen */
  bilderWahl: (immer: boolean): Promise<unknown> => call("help_bilder_wahl", { immer }),
};

onLangChange(async () => { if (!hp.themen.length) return; try { hp.themen = (await call("help_topics")).topics; } catch { /* alte Liste bleibt */ } if (hp.doc) await thema(hp.doc.id); });
export async function hilfeOeffnen(key?: string, ohneFokus = false): Promise<void> {
  if (hilfeWirt.woanders && (await hilfeWirt.woanders(key, ohneFokus))) return;
  ui.extra = "help";
  await hilfeLaden(key);
}
/** Themenliste holen und, falls genannt, ein Thema öffnen */
export async function hilfeLaden(key?: string): Promise<void> {
  if (!hp.themen.length) { try { hp.themen = (await call("help_topics")).topics; } catch (e) { fail(e); } }
  if (key !== undefined) await thema(key);
}
/** Zuletzt gelesenes Thema, über Programmstarts hinweg (wie die anderen Oberflächen-Einstellungen im Webview-Speicher) */
const LETZTES = "hilfe-thema";
function themaMerken(key: string, id: string): void { try { localStorage.setItem(LETZTES, JSON.stringify({ key, id })); } catch { /* ohne Speicher weiter */ } }
/** Das gemerkte Thema zeigen (Hilfefenster, das nach einem Neustart wieder erscheint). Gibt es das Thema nicht mehr, bleibt es bei der Themenliste, ohne Meldung. */
export async function letztesThema(): Promise<void> {
  let m: { key?: unknown; id?: unknown };
  try { m = JSON.parse(localStorage.getItem(LETZTES) ?? "null") ?? {}; } catch { return; }
  if (typeof m.key !== "string" || !m.key) return;
  try {
    const d = await call("help_open", { key: m.key, target: hilfeWirt.ziel(), lang: hilfeWirt.sprache() });
    if (d && !hp.doc && (!m.id || d.id === m.id)) hp.doc = d;   // inzwischen Gewähltes geht vor
  } catch { /* Vorgabe */ }
}
export async function thema(key: string, merken = true): Promise<void> {
  hp.nichts = "";
  try {
    const d = await call("help_open", { key, target: hilfeWirt.ziel(), lang: hilfeWirt.sprache() });
    if (!d) { hp.nichts = key; return; }
    if (merken && hp.doc?.id) hp.verlauf.push(hp.doc.id); if (hp.doc?.id !== d.id) hp.rolle = 0; hp.doc = d; themaMerken(key, d.id);
  } catch (e) { fail(e); }
}

/** Stand der Hilfe zum Umziehen in ein anderes Fenster (dev#116) */
export interface HilfeStand { doc: string | null; verlauf: string[]; suche: string; rolle: number }
export const hilfeStand = (): HilfeStand => ({ doc: hp.doc?.id ?? null, verlauf: [...hp.verlauf], suche: hp.suche, rolle: hp.rolle });
export async function hilfeStandSetzen(roh: unknown): Promise<void> {
  const s = roh as Partial<HilfeStand> | null;
  if (!s || typeof s !== "object") return;
  await hilfeLaden();
  if (s.doc) { if (hp.doc?.id !== s.doc) await thema(s.doc, false); } else { hp.doc = null; hp.nichts = ""; }
  hp.verlauf = Array.isArray(s.verlauf) ? s.verlauf.filter((x): x is string => typeof x === "string") : [];
  hp.rolle = typeof s.rolle === "number" ? s.rolle : 0;
  suchen(typeof s.suche === "string" ? s.suche : "");
}
export async function zurueck(): Promise<void> { const k = hp.verlauf.pop(); if (k) await thema(k, false); else hp.doc = null; }
let timer: ReturnType<typeof setTimeout> | null = null;
export function suchen(q: string): void { hp.suche = q; if (timer) clearTimeout(timer); timer = setTimeout(async () => { if (!q.trim()) { hp.treffer = []; return; } try { hp.treffer = await call("help_search", { q, target: hilfeWirt.ziel() }); } catch (e) { fail(e); } }, 150); }
// -- Bilder ------------------------------------------------------------------------------------------------------------------------------------------------------------------------
const cache = new Map<string, string>();
/** Bild nachladen; `ask`: die Zustimmung zum Laden aus dem Netz fehlt (Rückfrage), `never`: abgelehnt */
export async function bildLaden(id: string, hole = false): Promise<{ state: string; img?: string; error?: string }> {
  const k = `${currentLang()}:${id}`;   // englische Oberfläche hat eigene Bilder
  const c = cache.get(k); if (c) return { state: "ok", img: c };
  try { const r = (await call("help_image", { id, fetch: hole })) as { state: string; img?: string; error?: string }; if (r.state === "ok" && r.img) cache.set(k, r.img); return r; } catch (e) { return { state: "error", error: String((e as Error).message ?? e) }; }
}
export async function bilderErlauben(immer: boolean): Promise<void> { try { await hilfeWirt.bilderWahl(immer); } catch (e) { fail(e); } }
