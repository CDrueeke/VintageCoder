// SPDX-License-Identifier: GPL-3.0-or-later
// Welche Dateien eines Projekts Programme sein können, welche es schon sind (Projektdatei, Liste `sources`) und welches das Start-Programm ist.
// Gemeinsam für die Karte „Weitere Programme“, die Auswahl „Start-Programm“ und das Kontextmenü des Projektbaums.
import type { ProjektInfo, TreeNode } from "./api";

/** Dateien, die der Kern als Programm annimmt (Assembler und BASIC) */
const ENDUNG = /\.(asm|s|bas|tur|sbas|lst)$/i;

/** Kann die Datei ein Programm des Projekts sein? Nicht aus `build/`; andere Endungen (zum Beispiel `.inc`) sind Include-Dateien oder Daten. */
export const kannProgramm = (rel: string): boolean => ENDUNG.test(rel) && !rel.startsWith("build/");

type Quellen = Pick<ProjektInfo, "sources" | "mainEffective">;

/** Stand einer Datei: `new` (noch kein Programm), `weitere` (Programm, nicht Start), `start` (Start-Programm), `keins` (kann kein Programm sein) */
export type ProgrammStand = "new" | "weitere" | "start" | "keins";
export function programmStand(rel: string, i: Quellen | null | undefined): ProgrammStand {
  if (!i || !kannProgramm(rel)) return "keins";
  if (!i.sources.some((q) => q.file === rel)) return "new";
  return rel === i.mainEffective ? "start" : "weitere";
}

/** Alle Quelldateien im Baum, die noch kein Programm des Projekts sind (in Baumreihenfolge) */
export function neueProgramme(tree: TreeNode[], i: Pick<ProjektInfo, "sources"> | null | undefined): string[] {
  const o: string[] = [];
  const lauf = (ns: TreeNode[]) => { for (const n of ns) { if (n.kind === "dir") lauf(n.children ?? []); else if (kannProgramm(n.rel) && !i?.sources.some((q) => q.file === n.rel)) o.push(n.rel); } };
  lauf(tree);
  return o;
}

/** Aktivzustand einer Quelldatei im Projektbaum: Start-Programm, Programm, eingebunden (`inc`) oder nicht aktiv (`off`); `null` für Dateien anderer Art und für `build/` */
export type AktivStand = "start" | "prg" | "inc" | "off";
export function aktivStand(rel: string, tag: string | undefined, i: (Quellen & { included?: string[] }) | null | undefined): AktivStand | null {
  if (!i || (tag !== "ASM" && tag !== "BAS") || rel.startsWith("build/")) return null;
  if (rel === i.mainEffective) return "start";
  if (i.sources.some((q) => q.file === rel)) return "prg";
  return i.included?.includes(rel) ? "inc" : "off";
}
