// SPDX-License-Identifier: GPL-3.0-or-later
// Ansicht „Projektstruktur“ (dev#79): Anzeigezustand und Laden der Include-Kanten vom Kern (`projekt_struktur`). Gemerkt werden Ansicht (Liste oder Graph) und
// „Nicht aktive zeigen“; Auswahl und Aufgeklapptes gelten nur für die Sitzung. Der Kern ist die Quelle der Wahrheit, hier steht nur, was angezeigt wird.
import { call, type ProjektStruktur } from "./api";
import { alleSchluessel, wurzelSchluessel, zeilen } from "./struktur";
import { loadProjekt, pj } from "./projekt.svelte";
import { fail, setSub, ui } from "./state.svelte";

const gemerkt = (k: string, v: string): string => { try { return localStorage.getItem(k) ?? v; } catch { return v; } };
const merke = (k: string, v: string): void => { try { localStorage.setItem(k, v); } catch { /* ohne Speicher weiter */ } };

export const sg = $state({
  daten: null as ProjektStruktur | null, root: "" as string, laedt: false,
  ansicht: (gemerkt("struktur-ansicht", "liste") === "graph" ? "graph" : "liste") as "liste" | "graph",
  nichtAktive: gemerkt("struktur-nicht-aktive", "0") === "1",
  /** groß: die Struktur füllt den ganzen Hauptbereich (ohne Titel und Einzelheiten) */
  gross: false,
  offen: {} as Record<string, boolean>,
  wahl: null as string | null,
});

export function setzeAnsicht(a: "liste" | "graph"): void { sg.ansicht = a; merke("struktur-ansicht", a); }
export function setzeNichtAktive(an: boolean): void { sg.nichtAktive = an; merke("struktur-nicht-aktive", an ? "1" : "0"); }
export function setzeOffen(keys: Set<string>): void { sg.offen = Object.fromEntries([...keys].map((k) => [k, true])); }
export const offenSet = (): Set<string> => new Set(Object.keys(sg.offen).filter((k) => sg.offen[k]));

/** Liest die Kanten neu (Projektwechsel, Änderung im Baum, Build). Beim ersten Lesen eines Projekts sind die Programme aufgeklappt. */
export async function ladeStruktur(): Promise<void> {
  if (!ui.project) { sg.daten = null; sg.root = ""; return; }
  const root = ui.project.root; const neu = sg.root !== root;
  sg.laedt = true;
  try {
    if (!pj.info || pj.root !== root) await loadProjekt();
    const d = await call("projekt_struktur");
    if (ui.project?.root !== root) return;
    sg.daten = d;
    if (neu) { sg.root = root; sg.wahl = null; sg.gross = false; setzeOffen(wurzelSchluessel(d, pj.info)); }
  } catch (e) { fail(e); } finally { sg.laedt = false; }
}

/** Schaltet „groß“ um (Befehl `struktur_gross`): zeigt dabei den Graph, beim Verkleinern bleibt die Ansicht */
export function strukturGross(): void {
  setSub("projekt", "struktur");
  sg.gross = !sg.gross;
  if (sg.gross) setzeAnsicht("graph");
}

/** „In Projektstruktur zeigen“ (Kontextmenü des Projektbaums): öffnet die Ansicht und wählt die Datei; sie wird sichtbar gemacht (Baum aufgeklappt, nicht aktive Dateien eingeblendet) */
export async function inStrukturZeigen(rel: string | null): Promise<void> {
  if (!rel || !ui.project) return;
  setSub("projekt", "struktur"); sg.gross = false;
  await ladeStruktur();
  const d = sg.daten; if (!d) return;
  sg.wahl = rel;
  const inDaten = d.dateien.some((x) => x.datei === rel);
  if (!inDaten) setzeNichtAktive(true);
  else if (sg.ansicht === "liste" && !zeilen(d, pj.info, offenSet()).some((z) => z.datei === rel)) setzeOffen(alleSchluessel(d, pj.info));
}
