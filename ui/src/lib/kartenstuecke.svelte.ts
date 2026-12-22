// SPDX-License-Identifier: GPL-3.0-or-later
// Bilder der Map in Ausschnitten (große Maps): geholt wird nur, was zu sehen ist, und nur neu, was sich geändert hat. Das alte Bild bleibt stehen, bis das neue da ist.
import { call } from "./api";

export interface Stueck { cx: number; cy: number; key: string; img: string }
const GLEICHZEITIG = 3, HOECHSTENS = 120;

export class Stuecke {
  /** Geholte Ausschnitte der gezeigten Map, Schlüssel „cx:cy“ */
  bilder = $state<Record<string, Stueck>>({});
  private map = "";
  private unterwegs = new Set<string>();
  private warten: { docId: number; cx: number; cy: number; key: string; map: string }[] = [];

  /** Sorgt dafür, dass die genannten Ausschnitte den Stand `keys` zeigen. `map` benennt Dokument und gewählte Map: ein Wechsel verwirft alles. */
  holen(docId: number, map: string, keys: readonly string[], spalten: number, brauche: readonly [number, number][]): void {
    if (map !== this.map) { this.map = map; this.bilder = {}; this.unterwegs.clear(); }
    this.warten = [];
    for (const [cx, cy] of brauche) {
      const key = keys[cy * spalten + cx]; if (key === undefined) continue;
      if (this.bilder[`${cx}:${cy}`]?.key === key || this.unterwegs.has(`${cx}:${cy}:${key}`)) continue;
      this.warten.push({ docId, cx, cy, key, map });
    }
    const namen = new Set(brauche.map(([cx, cy]) => `${cx}:${cy}`));
    const alle = Object.keys(this.bilder);
    if (alle.length > HOECHSTENS) for (const n of alle) if (!namen.has(n)) delete this.bilder[n];
    this.weiter();
  }

  private weiter(): void {
    while (this.unterwegs.size < GLEICHZEITIG && this.warten.length) {
      const w = this.warten.shift()!; const marke = `${w.cx}:${w.cy}:${w.key}`; this.unterwegs.add(marke);
      void call("karten_ausschnitt", { docId: w.docId, cx: w.cx, cy: w.cy })
        .then((r) => { if (w.map === this.map) this.bilder[`${w.cx}:${w.cy}`] = { cx: w.cx, cy: w.cy, key: w.key, img: r.img }; })
        .catch(() => { /* Map inzwischen kleiner oder geschlossen: der nächste Stand holt neu */ })
        .finally(() => { this.unterwegs.delete(marke); this.weiter(); });
    }
  }
}
