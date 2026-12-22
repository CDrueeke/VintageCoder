// SPDX-License-Identifier: GPL-3.0-or-later
// Daten einer Leiste des Rahmens (Kopfzeile ② und Werkzeugleiste ③): Gruppen von Aktionen. Was nicht passt, wandert in das Menü „⋯“ (DESIGN.md §4).

export interface Aktion {
  id: string;
  /** Name der Aktion: Beschriftung für Hilfstechnik, Tooltip und Menüeintrag */
  label: string;
  /** Symbolknopf */ icon?: string;
  /** Sichtbarer Text eines Textknopfs (sonst Symbolknopf) */ text?: string;
  /** Kürzel für den Tooltip */ taste?: string;
  /** Zusätzlicher Tooltip eines Textknopfs */ tipp?: string;
  /** Ein/Aus-Zustand (aria-pressed) */ an?: boolean;
  gesperrt?: boolean;
  /** Grund der Sperre, steht im Tooltip */ grund?: string;
  haupt?: boolean;
  /** Reine Anzeige (z. B. Zoomstufe), kein Knopf */ anzeige?: boolean;
  /** Je höher, desto länger bleibt die Aktion sichtbar; ohne Angabe bleibt sie immer */ rang?: number;
  /** Mit `icon` und `text`: Knopf aus Symbol **und** Text. Je höher `textRang`, desto länger bleibt der Text stehen (danach nur das Symbol); ohne Angabe bleibt er immer */ textRang?: number;
  /** Zeigt das Kürzel (`taste`) im Knopf, solange der Platz reicht; es weicht als Erstes (Tooltip nennt es immer) */ kuerzel?: boolean;
  /** Steht immer nur im Menü „⋯“ */ nurMenue?: boolean;
  /** data-…-Attribute für Ablauftests */ data?: Record<string, string>;
  run?: () => void;
}
export interface Gruppe { id: string; label?: string; rechts?: boolean; aktionen: Aktion[] }

/** Welche Aktionen müssen weichen? `breiten` in Reihenfolge der Anzeige; `passt` prüft eine Auswahl der versteckten Kennungen. Niedrigster Rang zuerst; Aktionen gleichen Rangs weichen gemeinsam (zusammengehörige Knöpfe bleiben zusammen). */
export function weichen(aktionen: readonly Pick<Aktion, "id" | "rang">[], passt: (versteckt: ReadonlySet<string>) => boolean): Set<string> {
  const weg = new Set<string>();
  const raenge = [...new Set(aktionen.flatMap((a) => (a.rang === undefined ? [] : [a.rang])))].sort((a, b) => a - b);
  for (const r of raenge) { if (passt(weg)) break; for (const a of aktionen) if (a.rang === r) weg.add(a.id); }
  return weg;
}

/** Stufen des Weichens einer Leiste mit beschrifteten Knöpfen (DESIGN.md 4, ③): zuerst die Kürzel im Knopf, dann die Texte nach `textRang` (niedrigster zuerst, gleiche gemeinsam), zuletzt das Menü „⋯“ nach `rang` wie [`weichen`]. */
export interface Weichung { ohneKuerzel: boolean; ohneText: ReadonlySet<string>; weg: ReadonlySet<string> }
export function weichenStufen(aktionen: readonly Pick<Aktion, "id" | "rang" | "textRang" | "kuerzel" | "taste" | "text" | "icon">[], passt: (w: Weichung) => boolean): Weichung {
  const w = { ohneKuerzel: false, ohneText: new Set<string>(), weg: new Set<string>() };
  if (passt(w)) return w;
  if (aktionen.some((a) => a.kuerzel && a.taste)) { w.ohneKuerzel = true; if (passt(w)) return w; }
  const mitText = aktionen.filter((a) => a.icon && a.text && a.textRang !== undefined);
  for (const r of [...new Set(mitText.map((a) => a.textRang!))].sort((x, y) => x - y)) { for (const a of mitText) if (a.textRang === r) w.ohneText.add(a.id); if (passt(w)) return w; }
  for (const r of [...new Set(aktionen.flatMap((a) => (a.rang === undefined ? [] : [a.rang])))].sort((x, y) => x - y)) { for (const a of aktionen) if (a.rang === r) w.weg.add(a.id); if (passt(w)) return w; }
  return w;
}
