// SPDX-License-Identifier: GPL-3.0-or-later
// Pfad nach verfügbarer Breite in der Mitte kürzen (Anfang und Ende bleiben lesbar, „…“ dazwischen; dev#72)

/** Kürzt `voll` so, dass `breite(text) <= platz`; Anfang ~40 %, Ende ~60 % der behaltenen Zeichen (das Ende trägt den Projektordner). `breite` misst einen Text in Pixeln. */
export function pfadKuerzen(voll: string, platz: number, breite: (s: string) => number): string {
  if (breite(voll) <= platz) return voll;
  const bau = (n: number): string => { const kopf = Math.ceil(n * 0.4), fuss = n - kopf; return `${voll.slice(0, kopf)}…${fuss > 0 ? voll.slice(voll.length - fuss) : ""}`; };
  let lo = 1, hi = voll.length - 1, best = 1;   // größtes n, das passt (die Breite wächst mit n)
  while (lo <= hi) { const mid = (lo + hi) >> 1; if (breite(bau(mid)) <= platz) { best = mid; lo = mid + 1; } else hi = mid - 1; }
  return bau(best);
}

/** Aktion für den Behälter des Pfads in der Statuszeile: setzt den Text des Kindes `[data-pfad-text]` passend zur Breite des Behälters (ResizeObserver, Messung im echten Layout, daher auch bei Zoom und Schriftwechsel genau). */
export function pfadPassend(node: HTMLElement, voll: string): { update(v: string): void; destroy(): void } {
  let cur = voll, raf = 0;
  const fit = (): void => {
    const el = node.querySelector<HTMLElement>("[data-pfad-text]"); if (!el) return;
    const platz = node.clientWidth;
    el.textContent = pfadKuerzen(cur, platz, (s) => { el.textContent = s; return el.scrollWidth; });
  };
  const plan = (): void => { cancelAnimationFrame(raf); raf = requestAnimationFrame(fit); };
  const ro = new ResizeObserver(plan); ro.observe(node);
  fit();
  void document.fonts?.ready.then(plan);
  return { update(v) { cur = v; fit(); }, destroy() { ro.disconnect(); cancelAnimationFrame(raf); } };
}
