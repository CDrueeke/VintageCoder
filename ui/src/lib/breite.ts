// SPDX-License-Identifier: GPL-3.0-or-later
// Breite eines Bereichs beobachten. Eigenes Modul, damit das schlanke Zusatzfenster (dev#116) dafür nicht den Editor lädt.

/** Aktion `use:watchWidth`: meldet `clientWidth` (CSS-Pixel) sofort und bei jeder Änderung */
export function watchWidth(node: HTMLElement, set: (w: number) => void): { destroy(): void } {
  const ro = new ResizeObserver(() => set(Math.round(node.clientWidth))); ro.observe(node); set(Math.round(node.clientWidth));
  return { destroy: () => ro.disconnect() };
}
