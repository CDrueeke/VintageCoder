// SPDX-License-Identifier: GPL-3.0-or-later
// Projektstruktur (dev#79): Aus den Kanten des Kerns (`projekt_struktur`: Datei bindet Datei ein) entstehen die Zeilen des Baums „nach Einbindung“
// und der Graph (Spalten nach Tiefe). Reine Funktionen ohne Zustand; die Ansicht (`views/projekt/Struktur.svelte`) und die Tests benutzen sie.
import type { ProjektStruktur, StrukturKante } from "./api";

/** Zustand einer Datei in der Struktur; wie im Projektbaum (START, PRG, INC, AUS) dazu Medium (`MED`) und fehlende Datei (`FEHLT`) */
export type Art = "start" | "prg" | "inc" | "off" | "medium" | "missing";
export interface Stand { mainEffective: string | null; sources: { file: string }[] }

export function artVon(datei: string, s: ProjektStruktur, i: Stand | null): Art {
  if (i && datei === i.mainEffective) return "start";
  if (i ? i.sources.some((q) => q.file === datei) : s.programme.includes(datei)) return "prg";
  return s.dateien.find((d) => d.datei === datei)?.art === "medium" ? "medium" : "inc";
}

/** Programme als Wurzeln: Start-Programm zuerst, dann die übrigen nach Name */
export function wurzeln(s: ProjektStruktur, i: Stand | null): string[] {
  const main = i?.mainEffective ?? s.main;
  return [...s.programme].sort((a, b) => (a === main ? -1 : b === main ? 1 : a.localeCompare(b)));
}

const von = (s: ProjektStruktur): Map<string, StrukturKante[]> => {
  const m = new Map<string, StrukturKante[]>();
  for (const k of s.kanten) { const l = m.get(k.von); if (l) l.push(k); else m.set(k.von, [k]); }
  return m;
};

export interface Zeile {
  /** Pfad vom Programm bis hierher (eindeutig; Schlüssel für Auf- und Zuklappen) */
  key: string; datei: string; name: string; ordner: string; tiefe: number; art: Art;
  /** Zeile der Include-Anweisung in der einbindenden Datei (0 bei Wurzeln) */
  zeile: number;
  /** Datei bindet sich selbst oder einen Vorfahren ein: nicht weiter aufklappbar */
  zyklus: boolean; kinder: number; offen: boolean; hatKinder: boolean;
}
export const SEP = "␟";
const teile = (d: string) => { const k = d.lastIndexOf("/"); return k < 0 ? { name: d, ordner: "" } : { name: d.slice(k + 1), ordner: d.slice(0, k + 1) }; };

/** Zeilen des Baums nach Einbindung; `offen` enthält die Schlüssel der aufgeklappten Zeilen. Obergrenze gegen Ausufern bei stark verflochtenen Projekten. */
export function zeilen(s: ProjektStruktur, i: Stand | null, offen: ReadonlySet<string>, grenze = 4000): Zeile[] {
  const kanten = von(s); const aus: Zeile[] = [];
  const rein = (datei: string, key: string, tiefe: number, zeile: number, vorfahren: string[], art: Art, fehlt = false) => {
    if (aus.length >= grenze) return;
    const ks = fehlt ? [] : kanten.get(datei) ?? [];
    const zyklus = !fehlt && vorfahren.includes(datei);
    const hat = !zyklus && ks.length > 0; const auf = hat && offen.has(key);
    aus.push({ key, datei, ...teile(datei), tiefe, art, zeile, zyklus, kinder: zyklus ? 0 : ks.length, offen: auf, hatKinder: hat });
    if (!auf) return;
    for (const k of ks) {
      const nachKey = `${key}${SEP}${k.fehlt ? "!" : ""}${k.nach}${SEP}${k.zeile}`;
      rein(k.nach, nachKey, tiefe + 1, k.zeile, [...vorfahren, datei], k.fehlt ? "missing" : artVon(k.nach, s, i), k.fehlt);
    }
  };
  for (const w of wurzeln(s, i)) rein(w, w, 0, 0, [], artVon(w, s, i));
  return aus;
}

/** Schlüssel aller Zeilen, die Kinder haben (für „Alles aufklappen“); begrenzt wie [`zeilen`] */
export function alleSchluessel(s: ProjektStruktur, i: Stand | null): Set<string> {
  const o = new Set<string>();
  for (let n = 0; n < 12; n++) {   // jede Runde klappt eine Ebene weiter auf; Zyklen enden an `zyklus`
    const z = zeilen(s, i, o); const vorher = o.size;
    for (const r of z) if (r.hatKinder) o.add(r.key);
    if (o.size === vorher) break;
  }
  return o;
}
export const wurzelSchluessel = (s: ProjektStruktur, i: Stand | null): Set<string> => new Set(wurzeln(s, i).filter((w) => (von(s).get(w)?.length ?? 0) > 0));

/** Wer bindet `datei` ein (Vorgänger) und was bindet sie ein (Nachfolger), je mit Zeile der Anweisung */
export function nachbarn(s: ProjektStruktur, datei: string): { bindetEin: StrukturKante[]; eingebundenVon: StrukturKante[] } {
  return { bindetEin: s.kanten.filter((k) => k.von === datei), eingebundenVon: s.kanten.filter((k) => k.nach === datei && !k.fehlt) };
}

/** Zusammenfassung für die Kopfzeile: Programme, eingebundene Dateien, fehlende Includes */
export function zahlen(s: ProjektStruktur, i: Stand | null): { programme: number; eingebunden: number; fehlend: number; zyklen: number } {
  const prg = new Set(s.programme);
  return { programme: prg.size, eingebunden: s.dateien.filter((d) => !prg.has(d.datei) && artVon(d.datei, s, i) !== "prg" && artVon(d.datei, s, i) !== "start").length,
    fehlend: s.kanten.filter((k) => k.fehlt).length, zyklen: s.kanten.filter((k) => k.zyklus).length };
}

// ---- Graph ----
export interface GKnoten { id: string; datei: string; name: string; ordner: string; art: Art; spalte: number; x: number; y: number; w: number; h: number }
export interface GKante { von: string; nach: string; zyklus: boolean; fehlt: boolean; zeile: number }
export interface Graph { knoten: GKnoten[]; kanten: GKante[]; breite: number; hoehe: number }

export const KNOTEN_H = 40; const LUECKE_X = 56; const LUECKE_Y = 14; const RAND = 16;
/** Breite eines Knotens aus seinem Text (Festschrift 11 px, rund 6,8 px je Zeichen), damit nichts abgeschnitten wird */
export const knotenBreite = (name: string, ordner: string, tag: string): number => Math.ceil(Math.max(name.length + 2, ordner.length + 1 + tag.length + 3, 14) * 6.9) + 20;

/** Einfacher Schichtenaufbau: Spalte = längster Weg von einem Programm (Rückkanten eines Zyklus zählen nicht), Reihenfolge je Spalte nach dem Mittel der Vorgänger.
 *  `flaeche`: Größe der Zeichenfläche; lange Spalten brechen dann so um, dass der Graph sie möglichst groß füllt. `extra`: weitere Dateien ohne Verbindung (nicht aktive), kommen als letzte Spalte-0-Knoten unten. Fehlende Includes sind eigene Knoten (`!pfad`). */
export function graph(s: ProjektStruktur, i: Stand | null, tag: (a: Art) => string, extra: string[] = [], flaeche?: { w: number; h: number }): Graph {
  const kanten = von(s);
  const id = (k: StrukturKante) => (k.fehlt ? `!${k.nach}` : k.nach);
  const ids = new Map<string, { datei: string; art: Art }>();
  for (const w of wurzeln(s, i)) ids.set(w, { datei: w, art: artVon(w, s, i) });
  for (const k of s.kanten) { ids.set(id(k), { datei: k.nach, art: k.fehlt ? "missing" : artVon(k.nach, s, i) }); if (!ids.has(k.von)) ids.set(k.von, { datei: k.von, art: artVon(k.von, s, i) }); }
  for (const e of extra) if (!ids.has(e)) ids.set(e, { datei: e, art: "off" });
  // Tiefenlauf: Rückkanten (Ziel liegt auf dem aktuellen Weg) bestimmen, Nachordnung für die Schichtung
  const rueck = new Set<StrukturKante>(); const stand = new Map<string, 0 | 1 | 2>(); const nach: string[] = [];
  const dfs = (n: string) => {
    stand.set(n, 1);
    for (const k of kanten.get(n) ?? []) { if (k.fehlt) continue; const z = stand.get(k.nach); if (z === 1) rueck.add(k); else if (z === undefined) dfs(k.nach); }
    stand.set(n, 2); nach.push(n);
  };
  for (const w of wurzeln(s, i)) if (!stand.has(w)) dfs(w);
  for (const [n] of ids) if (!n.startsWith("!") && !stand.has(n)) dfs(n);
  const spalte = new Map<string, number>(); for (const [n] of ids) spalte.set(n, 0);
  for (const n of [...nach].reverse()) for (const k of kanten.get(n) ?? []) { if (rueck.has(k)) continue; const t = id(k); spalte.set(t, Math.max(spalte.get(t) ?? 0, (spalte.get(n) ?? 0) + 1)); }
  const spalten: string[][] = [];
  for (const [n, c] of spalte) (spalten[c] ??= []).push(n);
  // Anfangsreihenfolge: Wurzeln wie im Baum, sonst nach Namen; dann ein Durchlauf nach dem Mittel der Vorgänger
  const rang = new Map<string, number>(); const wz = wurzeln(s, i); wz.forEach((w, n) => rang.set(w, n));
  const vorg = new Map<string, string[]>(); for (const k of s.kanten) if (!rueck.has(k)) { const l = vorg.get(id(k)); if (l) l.push(k.von); else vorg.set(id(k), [k.von]); }
  spalten.forEach((sp, c) => {
    if (!sp) return;
    if (c === 0) sp.sort((a, b) => (rang.get(a) ?? 1e6) - (rang.get(b) ?? 1e6) || a.localeCompare(b));
    else {
      const mitte = (n: string) => { const v = (vorg.get(n) ?? []).map((x) => rang.get(x) ?? 0); return v.length ? v.reduce((a, b) => a + b, 0) / v.length : 1e6; };
      sp.sort((a, b) => mitte(a) - mitte(b) || a.localeCompare(b));
    }
    sp.forEach((n, r) => rang.set(n, r));
  });
  const breite = (n: string) => { const e = ids.get(n)!; const p = teile(e.datei); return knotenBreite(p.name, p.ordner, tag(e.art)); };
  const gk: GKante[] = s.kanten.map((k) => ({ von: k.von, nach: id(k), zyklus: k.zyklus, fehlt: k.fehlt, zeile: k.zeile }));
  const maxN = Math.max(1, ...spalten.map((sp) => sp?.length ?? 0));
  // Anordnung mit höchstens `r` Knoten je Spalte; längere Spalten brechen in Teilspalten um (sonst wird der Graph hoch und schmal und unlesbar klein)
  const bau = (r: number): Graph => {
    const sub: string[][] = [];
    for (const sp of spalten) { if (!sp) continue; for (let k = 0; k < sp.length; k += r) sub.push(sp.slice(k, k + r)); }
    const breiten = sub.map((sp) => Math.max(0, ...sp.map(breite)));
    const xs: number[] = []; let x = RAND; breiten.forEach((b, c) => { xs[c] = x; x += b + LUECKE_X; });
    const n = Math.min(maxN, r); const hoehe = RAND * 2 + n * KNOTEN_H + (n - 1) * LUECKE_Y;
    const knoten: GKnoten[] = [];
    sub.forEach((sp, c) => {
      const h = sp.length * KNOTEN_H + (sp.length - 1) * LUECKE_Y; const y0 = RAND + (hoehe - RAND * 2 - h) / 2;
      sp.forEach((id2, k) => { const e = ids.get(id2)!; const p = teile(e.datei); knoten.push({ id: id2, datei: e.datei, ...p, art: e.art, spalte: c, x: xs[c]!, y: y0 + k * (KNOTEN_H + LUECKE_Y), w: breite(id2), h: KNOTEN_H }); });
    });
    return { knoten, kanten: gk, breite: x - LUECKE_X + RAND, hoehe };
  };
  if (!flaeche || flaeche.w <= 0 || flaeche.h <= 0) return bau(maxN);
  // Umbruch wählen, bei dem der Graph die Fläche am größten ausnutzt (kleinster Zoomverlust); bei Gleichstand die kleinere Spaltenhöhe
  let beste = bau(maxN); let bestZoom = Math.min(flaeche.w / beste.breite, flaeche.h / beste.hoehe);
  for (let r = maxN - 1; r >= 3; r--) { const g = bau(r); const z = Math.min(flaeche.w / g.breite, flaeche.h / g.hoehe); if (z > bestZoom * 1.02) { beste = g; bestZoom = z; } }
  return beste;
}

/** Pfad einer Kante als Kurve von der rechten Mitte des einen zur linken Mitte des anderen Knotens (Rückkanten laufen von links nach links herum) */
export function kantenPfad(a: GKnoten, b: GKnoten): string {
  if (a.id === b.id) { const x = a.x + a.w, y = a.y + a.h / 2; return `M${x},${y - 6} C${x + 28},${y - 22} ${x + 28},${y + 22} ${x},${y + 6}`; }
  if (b.spalte > a.spalte) { const x1 = a.x + a.w, y1 = a.y + a.h / 2, x2 = b.x, y2 = b.y + b.h / 2, d = Math.max(24, (x2 - x1) / 2); return `M${x1},${y1} C${x1 + d},${y1} ${x2 - d},${y2} ${x2},${y2}`; }
  const x1 = a.x + a.w / 2, y1 = a.y + (b.y >= a.y ? a.h : 0), x2 = b.x + b.w / 2, y2 = b.y + (b.y >= a.y ? 0 : b.h), my = (y1 + y2) / 2;
  return `M${x1},${y1} C${x1},${my} ${x2},${my} ${x2},${y2}`;
}

/** Ausschnitt (Zoom und Verschiebung) so, dass der Graph in die Fläche passt; nie größer als 1,5-fach */
export function einpassen(g: Graph, w: number, h: number): { zoom: number; x: number; y: number } {
  if (w <= 0 || h <= 0) return { zoom: 1, x: 0, y: 0 };
  const zoom = Math.min(Math.max(0.2, Math.min(w / g.breite, h / g.hoehe)), 1.5);
  return { zoom, x: (w - g.breite * zoom) / 2, y: (h - g.hoehe * zoom) / 2 };
}
