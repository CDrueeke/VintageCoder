// SPDX-License-Identifier: GPL-3.0-or-later
// Ziehen innerhalb des Fensters mit Zeigerereignissen statt HTML5-Ziehen. Grund: Damit Dateien aus dem Dateimanager in das Fenster gezogen werden können,
// muss Tauris natives Drop-Ereignis eingeschaltet sein; es ersetzt das HTML5-Ziehen im Fenster (auf allen Systemen). Die Quellen (`dragSource`) und
// Ziele (`dropTarget`) hier arbeiten mit `pointerdown/move/up`, haben dieselbe Wirkung und laufen auch in den Ablauftests mit echten Mausfolgen.

import { ausserhalb, ZIEH_WEG } from "./herausziehen";

export interface DragPayload { kind: string; id: string }
export const dnd = $state({ active: false, payload: null as DragPayload | null, x: 0, y: 0, label: "" });

/** `aussen` meldet, ob der Zeiger mehr als 8 px aus dem Fenster ist (nur Client-Koordinaten); `losAussen` läuft, wenn dort losgelassen wird (dann gilt kein Ziel im Fenster).
 *  Mit `losAussen` hält die Quelle den Zeiger (setPointerCapture), damit pointermove/pointerup auch außerhalb des Fensters ankommen (E3b, dev#116). */
interface Source { kind: string; id: string; label?: string; onstart?: () => void; onend?: () => void; aussen?: (a: boolean) => void; losAussen?: () => void }
interface Target { accept: (p: DragPayload) => boolean; enter?: () => void; leave?: () => void; drop: (p: DragPayload) => void }
const targets = new WeakMap<Element, () => Target>();

let cur: Element | null = null;   // Ziel unter dem Zeiger
const THRESHOLD = ZIEH_WEG;

/** Element als Ziehquelle: erst nach 6 Pixel Bewegung beginnt das Ziehen (ein Klick bleibt ein Klick) */
export function dragSource(node: HTMLElement, getOpts: () => Source): void {
  let down: { x: number; y: number; id: number } | null = null; let src: Source | null = null; let aussen = false;
  const move = (e: PointerEvent) => {
    if (!down) return;
    if (!dnd.active) { if (Math.hypot(e.clientX - down.x, e.clientY - down.y) < THRESHOLD) return; src = getOpts(); dnd.active = true; dnd.payload = { kind: src.kind, id: src.id }; dnd.label = src.label ?? ""; document.body.classList.add("vc-dragging"); src.onstart?.(); if (src.losAussen) { try { node.setPointerCapture(down.id); } catch { /* ohne Erfassung bleibt es beim Ziehen im Fenster */ } } }
    dnd.x = e.clientX; dnd.y = e.clientY;
    if (src?.losAussen || src?.aussen) { const a = ausserhalb(e.clientX, e.clientY); if (a !== aussen) { aussen = a; src.aussen?.(a); } }
    if (aussen) hit(0, 0, true); else hit(e.clientX, e.clientY);
  };
  const finish = (cancel: boolean) => {
    document.removeEventListener("pointermove", move, true); document.removeEventListener("pointerup", up, true); document.removeEventListener("pointercancel", cancelUp, true); document.removeEventListener("keydown", esc, true);
    const was = dnd.active; const p = dnd.payload; const t = cur ? targets.get(cur)?.() : null; const los = was && !cancel && aussen ? src?.losAussen : undefined;
    if (aussen) src?.aussen?.(false);
    aussen = false;
    try { if (down && node.hasPointerCapture(down.id)) node.releasePointerCapture(down.id); } catch { /* schon frei */ }
    if (was) {
      if (los) los(); else if (!cancel && p && t && t.accept(p)) t.drop(p);
      if (cur) targets.get(cur)?.().leave?.();
      cur = null; dnd.active = false; dnd.payload = null; document.body.classList.remove("vc-dragging"); src?.onend?.();
      const swallow = (ev: Event) => { ev.stopPropagation(); ev.preventDefault(); }; document.addEventListener("click", swallow, { capture: true, once: true }); setTimeout(() => document.removeEventListener("click", swallow, true), 0);   // das Loslassen ist kein Klick
    }
    down = null; src = null;
  };
  const up = () => finish(false); const cancelUp = () => finish(true);
  const esc = (e: KeyboardEvent) => { if (e.key !== "Escape") return; if (dnd.active) { e.preventDefault(); e.stopPropagation(); } finish(true); };   // Esc bricht nur das Ziehen ab und schließt nie etwas anderes
  node.addEventListener("pointerdown", (e) => {
    const blocked = (e.target as HTMLElement).closest("input, select, textarea, [data-nodrag]");
    if (e.button !== 0 || (blocked && blocked !== node)) return;   // Eingabefelder und ausgenommene Knöpfe (z. B. Schließen im Reiter) starten kein Ziehen
    down = { x: e.clientX, y: e.clientY, id: e.pointerId };
    document.addEventListener("pointermove", move, true); document.addEventListener("pointerup", up, true); document.addEventListener("pointercancel", cancelUp, true); document.addEventListener("keydown", esc, true);
  });
}

/** Element als Ziel: `accept` sagt, ob die gezogene Sache hier abgelegt werden darf (das innerste annehmende Ziel gewinnt) */
export function dropTarget(node: HTMLElement, getOpts: () => Target): void { targets.set(node, getOpts); }

function hit(x: number, y: number, keins = false): void {
  const p = dnd.payload; let found: Element | null = null;
  if (p && !keins) for (let el = document.elementFromPoint(x, y); el; el = el.parentElement) { const g = targets.get(el); if (g && g().accept(p)) { found = el; break; } }
  if (found === cur) return;
  if (cur) targets.get(cur)?.().leave?.();
  cur = found; if (cur) targets.get(cur)?.().enter?.();
}
