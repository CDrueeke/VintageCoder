// SPDX-License-Identifier: GPL-3.0-or-later
// Was eine Ansicht über das Fenster wissen muss, in dem sie steht (dev#116): dieselben Editoren laufen im Hauptfenster und in ihrem eigenen Fenster.
// Die Vorgaben tun nichts; das Hauptfenster (`fenster-haupt.svelte.ts`) und das Editorfenster (`EditorFenster.svelte`) setzen ihr Verhalten ein.
// Dieses Modul lädt nichts, damit Editoren und Speicher es ohne Kreis einbinden können.
import type { AnsichtArt, EditorArt, FensterAuftrag } from "./api";

/** Editoren, die sich herauslösen lassen (Kern: `fensterbuch::Art`): nur für sie gibt es Knopf, Griff und Befehl */
export const LOESBAR: readonly EditorArt[] = ["sprites", "zeichensatz", "kacheln", "karten", "bildschirm", "palette", "tracker", "disk"];
export const loesbar = (art: EditorArt | undefined): art is EditorArt => !!art && LOESBAR.includes(art);
/** Daten-Ansichten ohne Dokument (E4): Hex, Speicher-Karte, Register-Designer; sie halten nur Anzeigezustand, der Kern rechnet */
export const ANSICHTEN: readonly AnsichtArt[] = ["hex", "speicher", "register"];
export const istAnsicht = (art: string | undefined): art is AnsichtArt => !!art && (ANSICHTEN as readonly string[]).includes(art);
/** Dazu die Debug-Ansicht als Ganzes (Debugger-Fenster, E3c): sie hat kein Dokument, nur eine Sitzung */
export type LoesArt = EditorArt | AnsichtArt | "debugger";
/** Lässt sich die Ansicht herauslösen (Editor, Debug-Ansicht oder Daten-Ansicht)? Dann gibt es Knopf, Griff und Befehl */
export const loesbarOderDebug = (art: LoesArt | undefined): art is LoesArt => art === "debugger" || istAnsicht(art) || loesbar(art as EditorArt | undefined);

export interface Ziel { rel?: string; path?: string; /** Hex: Byte, zu dem die Ansicht springt */ off?: number; /** Register-Designer: Zugriffe aus dieser Quelldatei lesen */ registerLesen?: FensterAuftrag["registerLesen"] }
/** Ungespeichertes Dokument, das nicht dem Hauptfenster gehört; `code`: ein Text-Reiter im Code-Fenster (`rel`, `docId` ist dann -1) */
export interface Fremd { docId: number; name: string; art: EditorArt | null; code?: boolean; rel?: string }

export const fensterWirt = {
  /** Gehört die Datei in ein anderes Fenster? Dann dorthin weiterreichen und `true` */
  umleiten: async (_art: EditorArt | AnsichtArt, _ziel: Ziel): Promise<boolean> => false,
  /** Editorfenster: Text- und Codedateien öffnet das Hauptfenster (`alsText`: eine Mediendatei ausdrücklich als Text) */
  anderswo: async (_rel: string, _alsText = false): Promise<boolean> => false,
  /** Text-Reiter (Hauptfenster und Code-Fenster): gehört die Datei dem anderen Fenster, oder soll sie dorthin? Dann dorthin weiterreichen und `true` */
  text: async (_rel: string, _ort?: { line?: number; col?: number }): Promise<boolean> => false,
  /** Quelltext-Reiter im anderen Fenster (Code-Fenster, E3a-Lücke aus E3c): Export-Dialog und Register-Designer sehen und beschreiben auch sie.
   *  `liste`: Dateien (Sprache `asm`/`basic`); `text`: Inhalt; `einfuegen`: `cursor` vor die Schreibmarke (liefert die Zeile ab 1) oder `ende`; `null`/`false`: nicht möglich */
  codeDatei: {
    liste: (_lang: "asm" | "basic"): string[] => [],
    text: async (_rel: string): Promise<string | null> => null,
    einfuegen: async (_rel: string, _text: string, _wo: "cursor" | "ende"): Promise<number | boolean | null> => null,
    /** Register-Designer „Ersetzen“: den Text `alt` in Zeile `line` (ab 1) ab Spalte `from` durch `neu` ersetzen; `false`: Stelle hat sich geändert oder die Datei ist nicht (mehr) dort */
    ersetzen: async (_rel: string, _line: number, _from: number, _alt: string, _neu: string): Promise<boolean> => false,
    /** Register-Designer „Aus Quelltext lesen“: der aktive Quelltext-Reiter des Code-Fensters mit Text (auch ungespeichert) und den Zeilen der Auswahl (ab 1) */
    auswahl: async (): Promise<{ rel: string; lang: "asm" | "basic"; text: string; von: number; bis: number } | null> => null,
  },
  /** Register-Fenster (E4): die Auswahl, aus der „Aus Quelltext lesen“ Zugriffe holt; sie liegt im Hauptfenster oder im Code-Fenster. `system`: der aktive Reiter ist schreibgeschützt */
  quellAuswahl: async (): Promise<{ auswahl: { rel: string; lang: "asm" | "basic"; text: string; von: number; bis: number } | null; system: string | null }> => ({ auswahl: null, system: null }),
  /** Herauslösen aus dem Hauptfenster; `zeiger`: mit der Maus herausgezogen */
  loesen: (_art: LoesArt, _zeiger?: boolean): void => {},
  /** Editorfenster: zurück ins Hauptfenster */
  zurueck: (): void => {},
  /** Ungespeichertes außerhalb des Hauptfensters (Rückfrage beim Beenden, Sperren im Baum) */
  fremd: async (): Promise<Fremd[]> => [],
  speichern: async (_f: Fremd): Promise<boolean> => true,
  verwerfen: async (_f: Fremd): Promise<void> => {},
  /** Anzeigename in der Rückfrage */
  name: (f: Fremd): string => f.name,
};
