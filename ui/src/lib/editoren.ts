// SPDX-License-Identifier: GPL-3.0-or-later
// Anschluss je Editor (dev#116): wie ein Fenster das Dokument eines Editors übernimmt und abgibt. Das Dokument bleibt im Kern (samt Verlauf),
// übergeben werden nur seine Nummer und der Anzeigezustand; Hauptfenster und Editorfenster benutzen dieselben Anschlüsse.
import { call, callAny, type EditorArt, type PixelView } from "./api";
import { openSprite, pickSprite, saveSprite, selectAll, copySel, loadPng, pasteAt, sp, spriteRedo, spriteUndo } from "./sprite.svelte";
import { kachelRedo, kachelUndo, kc, openKacheln, pickKacheln, saveKacheln } from "./kachel.svelte";
import { kartenRedo, kartenUndo, kt, openKarten, saveKarten } from "./karten.svelte";
import { bildschirmRedo, bildschirmUndo, bs, openBildschirm, pickBildschirm, saveBildschirm } from "./bildschirm.svelte";
import { openPalette, pal, paletteRedo, paletteUndo, pickPalette, savePalette } from "./palette.svelte";
import { openSong, pickSong, saveSong, sicht, songRedo, songUndo, stoppen, tk, wg, wiedergabeAbfrage } from "./tracker.svelte";
import { diskRedo, diskUndo, dk, openDisk, saveDisk } from "./disk.svelte";
import type { Ziel } from "./fensterwirt";
import type { Mode } from "./nav";

export interface Anschluss {
  mode: Mode; sub?: string;
  docId(): number | null;
  /** `null`: nichts geöffnet */
  offen(): { rel: string | null; dirty: boolean } | null;
  unterwegs(): boolean;
  /** Anzeigezustand, der mit umzieht */
  ansicht(): Record<string, unknown>;
  ansichtSetzen(a: Record<string, unknown>): void;
  uebernehmen(docId: number): Promise<void>;
  /** abgeben, ohne das Dokument im Kern zu schließen */
  abgeben(): void;
  oeffnen(z: Ziel): Promise<unknown>;
  speichern(): Promise<boolean>;
  rueckgaengig(): Promise<unknown>;
  wiederholen(): Promise<unknown>;
  /** nur Editoren mit eigenen Befehlen für die Zwischenablage */
  ablage?(id: "kopieren" | "ausschneiden" | "einfuegen"): Promise<unknown>;
  allesAuswaehlen?(): Promise<unknown>;
  pngLaden?(): Promise<unknown>;
  /** zurückgeholt, ohne im Hauptfenster gezeigt zu werden */
  unsichtbar?(): Promise<unknown>;
}

/** Felder eines Speichers übernehmen, die im Paket stehen und denselben Typ haben */
function setzen<T extends object>(ziel: T, a: Record<string, unknown>, felder: (keyof T & string)[]): void {
  for (const f of felder) if (f in a) (ziel as Record<string, unknown>)[f] = a[f];
}
const holen = <T extends object>(von: T, felder: (keyof T & string)[]): Record<string, unknown> => Object.fromEntries(felder.map((f) => { const v = von[f]; return [f, Array.isArray(v) ? [...v] : v]; }));

const spFelder: (keyof typeof sp & string)[] = ["zoom", "grid", "onion", "tab", "marked", "anchor"];
const sprites: Anschluss = {
  mode: "grafik", sub: "sprites",
  docId: () => sp.docId,
  offen: () => (sp.view ? { rel: sp.view.rel, dirty: sp.view.dirty } : null),
  unterwegs: () => sp.pending > 0,
  ansicht: () => holen(sp, spFelder),
  ansichtSetzen: (a) => setzen(sp, a, spFelder),
  uebernehmen: async (docId) => { const view = (await call("pixel_view", { docId })) as PixelView; sp.docId = docId; sp.view = view; sp.cursor = null; },
  abgeben: () => { sp.docId = null; sp.view = null; sp.cursor = null; sp.ask = null; sp.animDialog = false; sp.previewDialog = false; },
  oeffnen: (z) => (z.rel ? openSprite(z.rel) : pickSprite()),
  speichern: saveSprite, rueckgaengig: spriteUndo, wiederholen: spriteRedo,
  ablage: (id) => (id === "einfuegen" ? pasteAt() : copySel(id === "ausschneiden")),
  allesAuswaehlen: selectAll, pngLaden: loadPng,
};

const zeichensatz: Anschluss = { ...sprites, sub: "zeichensatz", oeffnen: (z) => (z.rel ? openSprite(z.rel) : pickSprite(true)) };

/** Gemeinsames der Speicher mit einem Dokument im Kern */
interface Speicher<V> { docId: number | null; view: V | null; pending: number; ask: unknown }
function dokument<V extends { rel: string; dirty: boolean }>(mode: Mode, sub: string | undefined, s: Speicher<V>,
  rest: Pick<Anschluss, "oeffnen" | "speichern" | "rueckgaengig" | "wiederholen">, leeren: () => void = () => {}): Anschluss {
  return {
    mode, sub,
    docId: () => s.docId,
    offen: () => (s.view ? { rel: s.view.rel, dirty: s.view.dirty } : null),
    unterwegs: () => s.pending > 0,
    ansicht: () => ({}),
    ansichtSetzen: () => {},
    uebernehmen: async (docId) => { const view = (await callAny("pixel_view", { docId })) as V; s.docId = docId; s.view = view; },
    abgeben: () => { s.docId = null; s.view = null; s.ask = null; leeren(); },
    ...rest,
  };
}
const mitRel = (f: (rel: string) => Promise<unknown>, sonst: () => Promise<unknown>) => (z: Ziel) => (z.rel ? f(z.rel) : sonst());

const kacheln = dokument("grafik", "kacheln", kc, { oeffnen: mitRel(openKacheln, pickKacheln), speichern: saveKacheln, rueckgaengig: kachelUndo, wiederholen: kachelRedo });
const karten = dokument("grafik", "karten", kt, { oeffnen: mitRel(openKarten, async () => {}), speichern: saveKarten, rueckgaengig: kartenUndo, wiederholen: kartenRedo });
const bildschirm = dokument("grafik", "bildschirm", bs, { oeffnen: mitRel(openBildschirm, pickBildschirm), speichern: saveBildschirm, rueckgaengig: bildschirmUndo, wiederholen: bildschirmRedo },
  () => { bs.kachel = null; bs.zerlegenOffen = false; });
const palette = dokument("grafik", "palette", pal, { oeffnen: mitRel(openPalette, pickPalette), speichern: savePalette, rueckgaengig: paletteUndo, wiederholen: paletteRedo });
const tracker: Anschluss = {
  ...dokument("musik", undefined, tk, { oeffnen: mitRel(openSong, pickSong), speichern: saveSong, rueckgaengig: songUndo, wiederholen: songRedo }, () => wiedergabeAbfrage(false)),
  ansicht: () => ({ versteckt: [...sicht.versteckt], folgen: wg.folgen }),
  ansichtSetzen: (a) => { setzen(sicht, a, ["versteckt"]); setzen(wg, a, ["folgen"]); },
  unsichtbar: async () => { if (tk.view?.spielt) await stoppen(); },
};
const disk: Anschluss = {
  mode: "daten", sub: "disk",
  docId: () => dk.docId,
  offen: () => (dk.view ? { rel: dk.view.path ?? null, dirty: dk.view.dirty } : null),
  unterwegs: () => false,
  ansicht: () => ({}),
  ansichtSetzen: () => {},
  uebernehmen: async (docId) => { const view = await call("disk_view", { docId }); dk.docId = docId; dk.view = view; },
  abgeben: () => { dk.docId = null; dk.view = null; dk.ask = null; },
  oeffnen: (z) => (z.rel || z.path ? openDisk(z) : Promise.resolve()),
  speichern: saveDisk, rueckgaengig: diskUndo, wiederholen: diskRedo,
};

const ALLE: Record<EditorArt, Anschluss> = { sprites, zeichensatz, kacheln, karten, bildschirm, palette, tracker, disk };
export const anschluss = (art: EditorArt): Anschluss | undefined => ALLE[art];
