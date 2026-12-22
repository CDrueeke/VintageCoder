// SPDX-License-Identifier: GPL-3.0-or-later
// Mit der Maus herausziehen (dev#116): Kopf oder Reiter fassen, aus dem Fenster ziehen und loslassen. Die Zeigerereignisse laufen mit
// `setPointerCapture` auch außerhalb des Fensters weiter. Ziehen hat immer auch eine Befehlsform (Knopf, Befehl, Kürzel).

/** Weg, ab dem ein Druck als Ziehen gilt, und Rand um das Fenster, der noch als „drinnen“ zählt */
export const ZIEH_WEG = 6, RAND = 8;

/** Liegt der Zeiger außerhalb des Fensters? Alle Werte in derselben Einheit */
export const draussen = (x: number, y: number, breite: number, hoehe: number): boolean => x < -RAND || y < -RAND || x > breite + RAND || y > hoehe + RAND;

/** Liegt der Zeiger (clientX/clientY) außerhalb des Fensters? Gemessen am Wurzelelement: unter Oberflächen-Zoom ist die Einheit je Engine verschieden.
 *  Nur Client-Koordinaten (unter Wayland sind Bildschirmkoordinaten nicht global), nie die Lage eines anderen Fensters. */
export const ausserhalb = (x: number, y: number): boolean => { const r = document.documentElement.getBoundingClientRect(); return draussen(x, y, r.width, r.height); };

/** Wohin ein Reiter geht, wenn er außerhalb losgelassen wird (E3b): `eigenes` = neues Code-Fenster, `code` = offenes Code-Fenster, `haupt` = Hauptfenster,
 *  `letzter` = Hauptfenster, und das Code-Fenster schließt sich, weil es keinen Reiter mehr hat */
export type ZugZiel = "eigenes" | "code" | "haupt" | "letzter";
export function zugZiel(imCodeFenster: boolean, codeOffen: boolean, reiterHier: number): ZugZiel {
  if (imCodeFenster) return reiterHier <= 1 ? "letzter" : "haupt";
  return codeOffen ? "code" : "eigenes";
}

export interface Herausziehen {
  /** außerhalb losgelassen */
  los: () => void;
  /** Zustand für die Anzeige: `ruht`, `zieht` (im Fenster), `raus` (außerhalb) */
  zustand?: (z: "ruht" | "zieht" | "raus") => void;
}

export function herausziehbar(node: HTMLElement, opt: Herausziehen): { update(o: Herausziehen): void; destroy(): void } {
  let o = opt, start: { x: number; y: number; id: number } | null = null, zieht = false;
  // Maße des Fensters in der Einheit der Zeigerkoordinaten (unter Oberflächen-Zoom je nach Engine verschieden): am Wurzelelement gemessen
  const raus = (e: PointerEvent): boolean => ausserhalb(e.clientX, e.clientY);
  const ende = () => { start = null; zieht = false; o.zustand?.("ruht"); };
  const down = (e: PointerEvent) => { if (e.button !== 0) return; start = { x: e.clientX, y: e.clientY, id: e.pointerId }; zieht = false; node.setPointerCapture?.(e.pointerId); };
  const move = (e: PointerEvent) => {
    if (!start || e.pointerId !== start.id) return;
    if (!zieht && Math.hypot(e.clientX - start.x, e.clientY - start.y) < ZIEH_WEG) return;
    zieht = true; o.zustand?.(raus(e) ? "raus" : "zieht");
  };
  const up = (e: PointerEvent) => { if (!start || e.pointerId !== start.id) return; const los = zieht && raus(e); ende(); if (los) o.los(); };
  const taste = (e: KeyboardEvent) => { if (e.key === "Escape" && start) { e.preventDefault(); e.stopPropagation(); ende(); } };
  node.addEventListener("pointerdown", down); node.addEventListener("pointermove", move); node.addEventListener("pointerup", up); node.addEventListener("pointercancel", ende);
  window.addEventListener("keydown", taste, true);
  return {
    update: (n) => { o = n; },
    destroy: () => { node.removeEventListener("pointerdown", down); node.removeEventListener("pointermove", move); node.removeEventListener("pointerup", up); node.removeEventListener("pointercancel", ende); window.removeEventListener("keydown", taste, true); },
  };
}
