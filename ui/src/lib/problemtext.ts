// SPDX-License-Identifier: GPL-3.0-or-later
// Eine Meldung der Ablage „Probleme“ als eine Textzeile für die Zwischenablage: `Warnung B169: Text (main.bas, Zeile 3)`.
// Reihenfolge und Wörter wie in der Liste (Schweregrad, Code, Text, Datei, Zeile); ohne Code fällt der Code samt Leerzeichen weg,
// ohne Zeilennummer (Zeile 0 oder keine) fällt die Zeile weg.

export interface ProblemZeile {
  /** Schweregrad als Wort der Oberfläche („Fehler“, „Warnung“, „Hinweis“) */
  sev: string;
  code?: string;
  text: string;
  file: string;
  /** Zeile als Text der Oberfläche („Zeile 3“); leer, wenn die Meldung an keiner Zeile hängt */
  zeile?: string;
}

export function problemZeile(p: ProblemZeile): string {
  const ort = p.zeile ? `${p.file}, ${p.zeile}` : p.file;
  return `${p.sev}${p.code ? " " + p.code : ""}: ${p.text} (${ort})`;
}
