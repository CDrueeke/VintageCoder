// SPDX-License-Identifier: GPL-3.0-or-later
// Menübefehle „Editor: Fläche vergrößern/verkleinern/einpassen, Raster, Onion Skin“: jeder Grafik-Editor mit solchen Knöpfen meldet an, was er kann.
import { ui } from "./state.svelte";

export interface Flaeche { zoom: (d: 1 | -1) => void; einpassen: () => void; raster: () => void; onion?: () => void }
const angemeldet = new Map<string, Flaeche>();

/** Anmelden unter der Kennung der Seite (`sprites`, `zeichensatz`, `karten`); der Rückgabewert meldet wieder ab */
export function flaecheAnmelden(sub: string, f: Flaeche): () => void { angemeldet.set(sub, f); return () => { if (angemeldet.get(sub) === f) angemeldet.delete(sub); }; }
/** Die Fläche der sichtbaren Editorseite, falls es eine gibt */
export const flaeche = (): Flaeche | undefined => (ui.mode === "grafik" && !ui.extra ? angemeldet.get(ui.sub.grafik ?? "") : undefined);
