// SPDX-License-Identifier: GPL-3.0-or-later
// Kleine Zeichnung am Rand des Code-Editors an einzelnen Tagen (DESIGN.md §10). Der Inhalt ist kodiert; zum Bearbeiten: tools/ecke.py.
// Ohne Oberfläche und ohne Importe: hier kann nichts den Editor stören, jeder Fehler endet in „nichts“.

export type Strich = [d: string, breite?: number];
type Regel = ["t", number, number] | ["o" | "j", number];
export interface Eintrag { w: Regel[]; f: number; de: [string, string]; en: [string, string] }
export interface Inhalt { e: Eintrag[]; f: Strich[][] }

const BLOCK = `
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
`;

export function auspacken<T>(block: string): T {
  const k = "vc-6510-raster", roh = atob(block);
  return JSON.parse(new TextDecoder().decode(Uint8Array.from(roh, (z, i) => z.charCodeAt(0) ^ k.charCodeAt(i % k.length)))) as T;
}

let gemerkt: Inhalt | undefined;
export function inhalt(): Inhalt {
  if (!gemerkt) { try { gemerkt = auspacken<Inhalt>(BLOCK); } catch { gemerkt = { e: [], f: [] }; } }
  return gemerkt;
}

export function stichtag(jahr: number): { monat: number; tag: number } {
  const a = jahr % 19, b = Math.floor(jahr / 100), c = jahr % 100;
  const h = (19 * a + b - Math.floor(b / 4) - Math.floor((b - Math.floor((b + 8) / 25) + 1) / 3) + 15) % 30;
  const l = (32 + 2 * (b % 4) + 2 * Math.floor(c / 4) - h - (c % 4)) % 7;
  const n = h + l - 7 * Math.floor((a + 11 * h + 22 * l) / 451) + 114;
  return { monat: Math.floor(n / 31), tag: (n % 31) + 1 };
}

const gleich = (a: Date, b: Date): boolean => a.getMonth() === b.getMonth() && a.getDate() === b.getDate();

function trifft(r: Regel, d: Date): boolean {
  const j = d.getFullYear();
  if (r[0] === "t") return d.getMonth() + 1 === r[1] && d.getDate() === r[2];
  if (r[0] === "j") return gleich(d, new Date(j, 0, r[1]));
  const s = stichtag(j);
  return gleich(d, new Date(j, s.monat - 1, s.tag + r[1]));
}

/** Nummer des Eintrags für diesen Tag (Ortszeit des Rechners); an den meisten Tagen `null` */
export function eintragAm(d: Date, quelle: () => Inhalt = inhalt): number | null {
  try {
    if (!Number.isFinite(d.getTime())) return null;
    const i = quelle().e.findIndex((e) => e.w.some((r) => trifft(r, d)));
    return i < 0 ? null : i;
  } catch { return null; }
}

export const datumKurz = (d: Date, sprache: string): string => new Intl.DateTimeFormat(sprache, { day: "numeric", month: "long" }).format(d);

/** Millisekunden bis zur nächsten Mitternacht (mit 1 s Zugabe); nie kürzer als 1 s und bei unbrauchbarer Uhr eine Stunde, damit keine enge Schleife entsteht */
export function bisMitternacht(d: Date): number {
  const ms = new Date(d.getFullYear(), d.getMonth(), d.getDate() + 1, 0, 0, 1).getTime() - d.getTime();
  return Number.isFinite(ms) && ms >= 1000 ? ms : 3_600_000;
}

interface Ziel { addEventListener(typ: string, f: EventListener, o?: { passive: boolean }): void; removeEventListener(typ: string, f: EventListener): void }

/** Meldet den Eintrag sofort, um Mitternacht und bei der Rückkehr ins Fenster (nach dem Ruhezustand läuft die Zeitschaltung spät). Rückgabe: beenden */
export function beobachteTag(setze: (nr: number | null) => void, fenster: Ziel, dokument: Ziel, uhr: () => Date = () => new Date()): () => void {
  let zeit: ReturnType<typeof setTimeout> | undefined;
  const pruefen = (): void => {
    clearTimeout(zeit);
    try { const jetzt = uhr(); setze(eintragAm(jetzt)); zeit = setTimeout(pruefen, bisMitternacht(jetzt)); }
    catch { setze(null); }
  };
  pruefen();
  fenster.addEventListener("focus", pruefen); dokument.addEventListener("visibilitychange", pruefen);
  return () => { clearTimeout(zeit); fenster.removeEventListener("focus", pruefen); dokument.removeEventListener("visibilitychange", pruefen); };
}

interface Zeiger { clientX: number; clientY: number; buttons: number; target: unknown }

/** Überfahren erkennen, OHNE dass die Zeichnung die Maus annimmt (Klick, Markieren und Mausrad bleiben beim Editor): nur die Zeigerbewegung der Fläche
 *  mit dem Rechteck der Zeichnung vergleichen. Nicht, solange eine Taste gedrückt ist oder der Zeiger auf einem Kärtchen oder einer Leiste des Editors steht.
 *  Rückgabe: beenden */
export function beobachteUeber(flaeche: Ziel, rechteck: () => { left: number; right: number; top: number; bottom: number }, ein: (e: Zeiger) => void, aus: () => void): () => void {
  let drin = false;
  const raus = (): void => { if (drin) { drin = false; aus(); } };
  const bewegt = ((e: Zeiger): void => {
    const r = rechteck(), verdeckt = !!(e.target as { closest?: (s: string) => unknown } | null)?.closest?.(".cm-tooltip, .cm-panels");
    if (e.buttons !== 0 || verdeckt || e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom) { raus(); return; }
    if (!drin) { drin = true; ein(e); }
  }) as unknown as EventListener;
  flaeche.addEventListener("pointermove", bewegt, { passive: true });
  flaeche.addEventListener("pointerleave", raus, { passive: true }); flaeche.addEventListener("pointerdown", raus, { passive: true });
  return () => { raus(); flaeche.removeEventListener("pointermove", bewegt); flaeche.removeEventListener("pointerleave", raus); flaeche.removeEventListener("pointerdown", raus); };
}
