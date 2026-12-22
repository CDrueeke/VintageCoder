// SPDX-License-Identifier: GPL-3.0-or-later
// Daten-Ansichten im eigenen Fenster (dev#116, E4): Hex, Speicher-Karte und Register-Designer. Sie haben kein Dokument im Kern, der Kern rechnet nur (`hex_page`,
// `speicher_info`, `regs_*`); übergeben wird der Anzeigezustand (Datei, Seite, Auswahl, Filter, bestimmte Bits). Das Hauptfenster und das Fenster benutzen dieselben
// Anschlüsse: `geben` sammelt den Stand beim Herauslösen und beim Schließen, `nehmen` setzt ihn beim Öffnen und bei der Rückkehr.
// Ein Stand gilt nur für das Projekt, in dem er entstand (`projekt`): nach einem Projektwechsel wird er verworfen.
import type { AnsichtArt } from "./api";
import { hexSeite, hx, loadHexFiles, loadSpeicher, spk } from "./daten.svelte";
import { ladeRegister, rg } from "./register.svelte";
import { ui } from "./state.svelte";

export interface Anschluss {
  /** Anzeigezustand für das andere Fenster (`null`: nichts zu übergeben) */
  geben(): Record<string, unknown> | null;
  /** Stand übernehmen und die Ansicht neu füllen */
  nehmen(stand: unknown): Promise<void>;
}
const projekt = (): string => ui.project?.root ?? "";
const feld = (stand: unknown, schluessel: string): Record<string, unknown> | null => {
  const s = (stand as Record<string, unknown> | null)?.[schluessel];
  return s && typeof s === "object" && (s as { projekt?: string }).projekt === projekt() ? (s as Record<string, unknown>) : null;
};

const HEX_FELDER = ["rel", "width", "sel", "query"] as const;
const hex: Anschluss = {
  geben: () => (hx.rel ? { hex: { projekt: projekt(), rel: hx.rel, page: hx.page?.page ?? 0, width: hx.width, sel: hx.sel ? { ...hx.sel } : null, query: hx.query } } : null),
  nehmen: async (stand) => {
    const s = feld(stand, "hex"); if (!s || typeof s.rel !== "string") return;
    for (const f of HEX_FELDER) (hx as Record<string, unknown>)[f] = s[f];
    hx.status = "";
    await hexSeite(typeof s.page === "number" ? s.page : 0); void loadHexFiles();
  },
};

const speicher: Anschluss = {
  geben: () => ({ speicher: { projekt: projekt(), preset: spk.preset ?? null, filter: spk.filter, sel: spk.info?.sel ?? null } }),
  nehmen: async (stand) => {
    const s = feld(stand, "speicher"); if (!s) return;
    spk.preset = typeof s.preset === "string" ? s.preset : undefined;
    if (s.filter === "all" || s.filter === "prog" || s.filter === "ram" || s.filter === "rom" || s.filter === "io") spk.filter = s.filter;
    await loadSpeicher(typeof s.sel === "number" ? s.sel : undefined);
  },
};

const REGISTER_FELDER = ["system", "chip", "reg", "suche", "vals", "order", "art", "variante", "zahlen", "kommentare", "fremdeBits", "namen", "gesperrtErlauben", "schatten", "freischalten", "quelle", "zuletzt", "ziel"] as const;
const register: Anschluss = {
  geben: () => ({ register: { projekt: projekt(), ...JSON.parse(JSON.stringify(Object.fromEntries(REGISTER_FELDER.map((f) => [f, rg[f]])))) } }),
  nehmen: async (stand) => {
    const s = feld(stand, "register"); if (!s) return;
    // erst das Ziel laden (das beim Wechsel von vorn beginnt), dann die bestimmten Bits und die Auswahl darüberlegen
    rg.projekt = projekt(); if (typeof s.system === "string") rg.system = s.system;
    await ladeRegister();
    for (const f of REGISTER_FELDER) if (f in s && f !== "system") (rg as Record<string, unknown>)[f] = s[f];
  },
};

const ALLE: Record<AnsichtArt, Anschluss> = { hex, speicher, register };
export const ansichtAnschluss = (art: AnsichtArt): Anschluss => ALLE[art];
