// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauf der geführten Tour (DESIGN.md §11.19). Die Schritte sind Daten (`stationen.json`), die Texte liegen im Katalog (`tour.ftl`):
// eine neue Tour braucht nur Einträge dort.
import { tick } from "svelte";
import { call, type TourStand } from "../api";
import { bau, buildRun } from "../bau.svelte";
import { openHex } from "../daten.svelte";
import { attrappeAus, dbg, dq } from "../debug.svelte";
import { ed, oeffneAusBaum } from "../editor.svelte";
import { openKarten } from "../karten.svelte";
import { byteSetzenIn, ladeRegister, regDef, waehleReg } from "../register.svelte";
import { t } from "../i18n.svelte";
import { overlay, lay } from "../layout.svelte";
import { featureOn, setMode, setSub, toast, ui } from "../state.svelte";
import { wz } from "../wiz.svelte";
import type { Mode } from "../nav";
import type { Anker } from "./anker";
import { beispielZeigen } from "./beispielwerte";
import { wuenschen } from "./rahmenwunsch.svelte";
import liste from "./stationen.json";
import { betreten, verlassen, aufgeben } from "./uebung.svelte";

export interface Ansicht {
  mode: string; sub?: string; datei?: string; baum?: boolean;
  /** Liste oder Seitenspalte des gemeinsamen Rahmens aufklappen, wenn die Breite sie eingeklappt hält */ liste?: boolean; seite?: boolean;
  /** Panel Maschine zeigen; Ablage unter dem Editor mit diesem Reiter öffnen */ panel?: boolean; ablage?: "problems";
  /** vorher ein Build (Speicherbelegung) */ bauen?: boolean;
  /** Register-Designer: Register wählen und Beispielwert setzen */ register?: string; wert?: number;
  /** Beispielwerte im Bereich Debug und was davon gezeigt wird */ debug?: "asm" | "basic"; rueckblick?: boolean; bild?: boolean; raster?: boolean;
}
export interface Station { tour: string; id: string; anker: string; ersatz?: string; feature?: string; version: string; ansicht: Ansicht; aktion?: boolean }
export const STATIONEN = liste as Station[];
/** Bereichstouren in der Reihenfolge, in der „Alles“ sie zeigt */
export const KAPITEL = ["rahmen", "projekt", "code", "grafik", "musik", "daten", "debug"] as const;
/** `next` steht für die Version, die gerade entsteht (der Kern nennt sie) */
export const versionVon = (s: Station): string => (s.version === "next" ? (stand.daten?.version ?? "0.5.0") : s.version);
/** Ist Version `a` neuer als `b`? (`X.Y.Z`, ohne Zusatz) */
export function neuer(a: string, b: string): boolean {
  const z = (v: string) => v.split(/[.+-]/).slice(0, 3).map((x) => Number.parseInt(x, 10) || 0);
  const x = z(a), y = z(b);
  for (let i = 0; i < 3; i++) if ((x[i] ?? 0) !== (y[i] ?? 0)) return (x[i] ?? 0) > (y[i] ?? 0);
  return false;
}
/** Schritte einer Tour: Schnellübersicht, ein Bereich, `alles` (alle Bereiche nacheinander) oder `neu` (seit der zuletzt gesehenen Version dazugekommen) */
export function stationen(name: string): Station[] {
  const an = STATIONEN.filter((s) => featureOn(s.feature));
  if (name === "alles") return KAPITEL.flatMap((k) => an.filter((s) => s.tour === k));
  if (name === "neu") { const z = stand.daten?.zuletzt_gesehene_version; return z ? stationen("alles").filter((s) => neuer(versionVon(s), z)) : []; }
  return an.filter((s) => s.tour === name);
}
/** Höchste Version unter den neuen Schritten (Titel „Neu in …“) */
export const neueVersion = (): string => stationen("neu").reduce((v, s) => (neuer(versionVon(s), v) ? versionVon(s) : v), "0.0.0");
export const tourName = (name: string): string => (name === "neu" ? t("tour-name-neu", { version: tour.aktiv && tour.name === "neu" ? tour.neuVersion : neueVersion() }) : t(`tour-name-${name}`));
/** Kennung eines Schritts zum Fortsetzen: `tour.schritt`, bei zusammengesetzten Touren `tour.bereich.schritt` */
export const schluessel = (name: string, s: Station): string => (s.tour === name ? `${name}.${s.id}` : `${name}.${s.tour}.${s.id}`);

export const tour = $state({
  aktiv: false, wechselt: false, name: "schnell", nr: 0, schritte: [] as Station[], neuVersion: "",
  /** Projektwurzel, in der die Tour läuft */ root: null as string | null,
  /** wird hochgezählt, wenn die Karte den Fokus holen soll */ fokus: 0,
});
/** gemerkter Stand (`tour.json`) und was nur bis zum nächsten Start gilt */
export const stand = $state({ daten: null as TourStand | null, spaeter: false });

export async function ladeStand(): Promise<void> { try { stand.daten = await call("tour_stand"); } catch { /* ohne Kern nichts */ } }
export async function merken(a: Partial<Pick<TourStand, "hinweis" | "hinweis_gezeigt" | "fortsetzen">> & { fertig?: string; gesehen?: boolean }): Promise<void> {
  try { stand.daten = await call("tour_merken", a); } catch { /* der Stand ist nur eine Bequemlichkeit */ }
}

/** Der Hinweis beim ersten Mal: höchstens dreimal „Später“, nach „Nein danke“ nie mehr, nie neben dem Willkommensfenster oder dem Assistenten */
export function hinweisSichtbar(): boolean {
  const d = stand.daten;
  return !!d && !d.unterdrueckt && d.hinweis === "offen" && d.hinweis_gezeigt < 3 && !d.fertig.includes("schnell") && !d.fortsetzen && !stand.spaeter && !tour.aktiv && !wz.popup && !wz.open;
}
export async function hinweisSpaeter(): Promise<void> { stand.spaeter = true; await merken({ hinweis_gezeigt: (stand.daten?.hinweis_gezeigt ?? 0) + 1 }); }
export const hinweisNein = (): Promise<void> => merken({ hinweis: "nein" });

/** Schritt, an dem „Später“ gewählt wurde (ab 1), oder 0 */
export function fortsetzenBei(name = "schnell"): number {
  const f = stand.daten?.fortsetzen ?? "";
  return f.startsWith(`${name}.`) ? stationen(name).findIndex((s) => schluessel(name, s) === f) + 1 : 0;
}
/** Die unterbrochene Tour (Name, Schritt, Zahl der Schritte) oder `null` */
export function unterbrochen(): { name: string; bei: number; von: number } | null {
  const name = (stand.daten?.fortsetzen ?? "").split(".")[0] ?? "";
  const bei = name ? fortsetzenBei(name) : 0;
  return bei ? { name, bei, von: stationen(name).length } : null;
}

export async function tourStarten(name = "schnell", fortsetzen = false, ab?: (s: Station) => boolean): Promise<void> {
  if (tour.wechselt) return;
  if (tour.aktiv) { tour.fokus++; return; }
  if (!stand.daten) await ladeStand();
  const neuVersion = name === "neu" ? neueVersion() : "";
  if (name === "neu" && !stationen(name).length) { toast(t("tour-nichts-neu")); return; }
  const bei = fortsetzen ? Math.max(0, fortsetzenBei(name) - 1) : 0;
  tour.wechselt = true;
  try {
    const u = await betreten();
    if (!u) return;
    const schritte = stationen(name);
    if (!schritte.length) { await verlassen(); toast(t("tour-nichts-neu")); return; }
    const start = ab ? Math.max(0, schritte.findIndex(ab)) : bei;
    geoeffnet.panel = false; geoeffnet.ablage = false;
    tour.name = name; tour.neuVersion = neuVersion; tour.root = u.root ?? ui.project?.root ?? null; tour.schritte = schritte; tour.nr = Math.min(start, schritte.length - 1); tour.aktiv = true;
    await zeigen();
    tour.fokus++;
  } finally { tour.wechselt = false; }
}

/** „Tour zu dieser Ansicht“: die Bereichstour zum offenen Bereich, beginnend bei der offenen Unterseite; ohne Bereich die Schnellübersicht */
export async function tourZurAnsicht(): Promise<void> {
  const mode = ui.mode, sub = (ui.sub as Record<string, string>)[mode];
  if (ui.extra !== null || !ui.project || !(KAPITEL as readonly string[]).includes(mode)) { await tourStarten("schnell"); return; }
  await tourStarten(mode, false, sub ? (s) => s.ansicht.sub === sub : undefined);
}

/** Was die Tour selbst aufgeklappt hat, klappt sie beim nächsten Schritt wieder zu */
const geoeffnet = { panel: false, ablage: false, ablageVorher: null as typeof ed.dock };

/** Die Ansicht der Station herstellen (nur über die vorhandenen Wege) */
export async function zeigen(): Promise<void> {
  const s = tour.schritte[tour.nr]; if (!s) return;
  const a = s.ansicht;
  ui.zen = false; lay.max = null; ui.palette = false;
  if (!a.debug) attrappeAus();
  if (a.sub) setSub(a.mode as Mode, a.sub); else setMode(a.mode as Mode);
  await tick();
  // Schmales Fenster: Baum und Panel liegen über dem Dokument und kommen nur dort, wo die Station sie braucht
  if (a.baum) ui.sidebar = true; else if (overlay()) { ui.sidebar = false; ui.panel = false; }
  if (a.panel) { if (!ui.panel) { ui.panel = true; geoeffnet.panel = true; } } else if (geoeffnet.panel) { ui.panel = false; geoeffnet.panel = false; }
  if (a.datei && ui.project) {
    if (a.sub === "karten") await openKarten(a.datei);
    else if (a.sub === "hex") await openHex(a.datei);
    else if (a.mode !== "code" || ed.active !== a.datei) await oeffneAusBaum(a.datei);
  }
  if (a.ablage) { if (!geoeffnet.ablage) geoeffnet.ablageVorher = ed.dock; geoeffnet.ablage = true; ed.dock = a.ablage; }
  else if (geoeffnet.ablage) { ed.dock = geoeffnet.ablageVorher; geoeffnet.ablage = false; }
  if (a.bauen && !bau.last?.ok) await buildRun({ then: "none" });
  if (a.register) {
    await ladeRegister();
    const d = regDef(a.register);
    if (d) { waehleReg(a.register); if (a.wert !== undefined) byteSetzenIn(d, a.wert); }
  }
  if (a.debug) {
    await beispielZeigen(a.debug);
    dq.rueck.an = !!a.rueckblick; dq.rueck.schritte = a.rueckblick ? 3 : 0;
    dq.unten = a.rueckblick ? "verlauf" : a.debug === "basic" ? "variablen" : "speicher";
    // Die Bildansicht braucht die Höhe: dort bleibt die Ablage zu
    dq.speicherManuell = s.anker === "debug.ablage" ? true : a.bild ? false : null;
    dq.ansicht = a.bild ? "bild" : "code";
    dbg.tourForm = !!a.raster;
  }
  wuenschen(!!a.liste, !!a.seite);
  await tick();
}

export async function tourGehen(d: number): Promise<void> {
  if (!tour.aktiv || tour.wechselt) return;
  const n = tour.nr + d;
  if (n < 0 || n >= tour.schritte.length) return;
  tour.nr = n; await zeigen();
}

/** Beispielwerte und Aufgeklapptes abräumen (vor dem Zurückstellen der Ansicht) */
function abraeumen(): void { attrappeAus(); wuenschen(false, false); geoeffnet.panel = false; geoeffnet.ablage = false; }

/** Kapitel überspringen („Alles“): zum ersten Schritt des nächsten Bereichs */
export const naechstesKapitel = (): number => { const k = tour.schritte[tour.nr]?.tour; return tour.schritte.findIndex((s, i) => i > tour.nr && s.tour !== k); };
export async function tourKapitelWeiter(): Promise<void> {
  const n = naechstesKapitel(); if (n >= 0) await tourGehen(n - tour.nr);
}

async function beenden(art: "spaeter" | "schliessen" | "fertig"): Promise<void> {
  if (!tour.aktiv || tour.wechselt) return;
  tour.wechselt = true;
  try {
    const name = tour.name, s = tour.schritte[tour.nr];
    // eine andere unterbrochene Tour bleibt zum Fortsetzen gemerkt
    const eigen = !!stand.daten?.fortsetzen.startsWith(`${name}.`);
    tour.aktiv = false;
    abraeumen();
    await verlassen();
    await merken({
      ...(art === "spaeter" && s ? { fortsetzen: schluessel(name, s) } : eigen ? { fortsetzen: "" } : {}),
      ...(art === "fertig" ? { fertig: name } : {}),
      // „Neu“ gilt erst als gesehen, wenn die Tour zu Ende gesehen oder geschlossen wurde
      ...((name === "neu" && art !== "spaeter") || (name === "alles" && art === "fertig") ? { gesehen: true } : {}),
    });
  } finally { tour.wechselt = false; }
}
export const tourSpaeter = (): Promise<void> => beenden("spaeter");
export const tourSchliessen = (): Promise<void> => beenden("schliessen");
export const tourFertig = (): Promise<void> => beenden("fertig");

/** Ein anderes Projekt wurde geöffnet oder das Übungsprojekt geschlossen: still anhalten, nichts zurückstellen */
export function tourPausieren(): void {
  if (!tour.aktiv || tour.wechselt) return;
  const s = tour.schritte[tour.nr];
  tour.aktiv = false; abraeumen(); aufgeben();
  if (s) void merken({ fortsetzen: schluessel(tour.name, s) });
}

/** Sichtbares Element eines Ankers (ein verstecktes hat kein Rechteck) */
export function ankerElement(a: Anker | string): HTMLElement | null {
  for (const el of document.querySelectorAll<HTMLElement>(`[data-tour="${a}"]`)) { const r = el.getBoundingClientRect(); if (r.width > 0 && r.height > 0) return el; }
  return null;
}
export const stelle = (s: Station): HTMLElement | null => ankerElement(s.anker) ?? (s.ersatz ? ankerElement(s.ersatz) : null);

/** Fokus auf die markierte Stelle (erstes bedienbares Element, sonst die Stelle selbst) */
export function fokusAufStelle(el: HTMLElement): void {
  const z = el.matches("button, input, select, textarea, a[href], [tabindex]") ? el : el.querySelector<HTMLElement>('.cm-content, button:not(:disabled), input, select, textarea, a[href], [tabindex]:not([tabindex="-1"])');
  if (z) z.focus(); else { el.tabIndex = -1; el.focus(); }
}
