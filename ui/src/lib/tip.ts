// SPDX-License-Identifier: GPL-3.0-or-later
// Tooltip als Aktion (`use:hinweis={text}`) für Raster, Zellen und Marken, an denen ein Tooltip-Baustein mit Hülle das Layout ändern würde (DESIGN.md §11.11).
// Gleiche Darstellung (`.tip`) und gleiches Verhalten wie `Tooltip.svelte`: Verzögerung bei Zeiger, sofort bei Tastaturfokus, Esc schließt,
// Text hängt per `aria-describedby` am Element, weicht Fensterrändern aus. Der Text steht zusätzlich als `data-tip` am Element (für Ablauftests).
import { platziereTip, cssFaktor } from "./popuppos";
let el: HTMLElement | null = null;
let aktuell: HTMLElement | null = null;
let timer: ReturnType<typeof setTimeout> | undefined;
const ID = "vc-tip-global";

function holen(): HTMLElement {
  if (!el) {
    el = document.createElement("div");
    el.id = ID; el.className = "tip"; el.setAttribute("role", "tooltip");
    document.body.appendChild(el);
  }
  return el;
}

function zu(): void {
  clearTimeout(timer);
  if (aktuell) { aktuell.removeAttribute("aria-describedby"); aktuell = null; }
  if (el) { el.remove(); el = null; }   // aus dem Baum nehmen: ohne Tooltip gibt es kein .tip
}

function auf(node: HTMLElement, text: () => string, zeiger: PointerEvent | null): void {
  clearTimeout(timer);
  const wirklich = () => {
    const s = text();
    if (!s || !node.isConnected) return;
    const e = holen(); e.textContent = s;
    e.style.whiteSpace = node.dataset.zeilen !== undefined ? "pre-line" : "";   // mehrzeilig nur auf Wunsch (`data-zeilen`)
    const r = node.getBoundingClientRect(), hoch = zeiger && r.height / cssFaktor() > 48;   // Schwelle in CSS-Pixeln: Fensterpixel wuchsen mit dem Zoom darüber (Zoom 1,75: 28 px = 49)
    platziereTip(e, hoch ? zeiger!.clientX + 14 : r.left, hoch ? zeiger!.clientY + 18 : r.bottom + 6, hoch ? zeiger!.clientY : r.top);   // Fensterpixel → CSS-Pixel unter Zoom (popuppos.ts, dev#89)
    aktuell = node; node.setAttribute("aria-describedby", ID);
  };
  if (zeiger) timer = setTimeout(wirklich, 350); else wirklich();
}

export function hinweis(node: HTMLElement, text: string | null | undefined) {
  let s = text ?? "";
  const setze = () => { if (s) node.dataset.tip = s; else delete node.dataset.tip; };
  setze();
  const ein = (e: Event) => auf(node, () => s, e instanceof PointerEvent ? e : null);
  const fokus = (e: Event) => { if (node.matches(":focus-visible")) ein(e); };
  const aus = () => { if (aktuell === node || timer) zu(); };
  const taste = (e: KeyboardEvent) => { if (e.key === "Escape" && aktuell === node) zu(); };
  node.addEventListener("pointerenter", ein); node.addEventListener("pointerleave", aus); node.addEventListener("pointerdown", aus);
  node.addEventListener("focusin", fokus); node.addEventListener("focusout", aus); node.addEventListener("keydown", taste);
  return {
    update(neu: string | null | undefined) { s = neu ?? ""; setze(); if (aktuell === node) { if (s) holen().textContent = s; else zu(); } },
    destroy() {
      aus(); delete node.dataset.tip;
      node.removeEventListener("pointerenter", ein); node.removeEventListener("pointerleave", aus); node.removeEventListener("pointerdown", aus);
      node.removeEventListener("focusin", fokus); node.removeEventListener("focusout", aus); node.removeEventListener("keydown", taste);
    },
  };
}
