<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { t } from "../i18n.svelte";
  import type { Bereich, Masse } from "../kartengeo";
  // Übersichtsleiste des Map-Editors (Konzept Scrollende Karten, E2): die ganze Map klein, Sichtfenster (durchgezogen) und gezeigter Ausschnitt (gestrichelt).
  // Klicken oder Ziehen legt die Mitte des Fensters dorthin; Pfeiltasten verschieben es (mit Umschalt um ein Fenster), Pos1/Ende zum Anfang und Ende.
  let { bild, m, x, y, mitFenster, sicht, senkrecht, breite, hoehe, onfenster }: {
    bild: string; m: Masse; x: number; y: number; mitFenster: boolean; sicht: Bereich; senkrecht: boolean; breite: number; hoehe: number;
    /** neue linke obere Ecke des Fensters */ onfenster: (x: number, y: number) => void;
  } = $props();
  let zieht = false;
  const pz = (v: number, ganz: number) => `${(v / ganz) * 100}%`;
  function zeiger(e: PointerEvent) {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    onfenster(((e.clientX - r.left) / r.width) * m.w - m.fenster[0] / 2, ((e.clientY - r.top) / r.height) * m.h - m.fenster[1] / 2);
  }
  function unten(e: PointerEvent) { if (e.button !== 0) return; e.preventDefault(); (e.currentTarget as HTMLElement).focus(); (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId); zieht = true; zeiger(e); }
  function taste(e: KeyboardEvent) {
    const [w, h] = m.fenster; const s = e.shiftKey ? [w, h] : [1, 1];
    const d = ({ ArrowLeft: [-s[0]!, 0], ArrowRight: [s[0]!, 0], ArrowUp: [0, -s[1]!], ArrowDown: [0, s[1]!] } as Record<string, [number, number]>)[e.key];
    if (d) { e.preventDefault(); onfenster(x + d[0], y + d[1]); }
    else if (e.key === "Home") { e.preventDefault(); onfenster(0, 0); }
    else if (e.key === "End") { e.preventDefault(); onfenster(m.w, m.h); }
  }
</script>

<div class="ub" class:senkrecht style={`width:${breite}px;height:${hoehe}px`} data-ka="uebersicht" role="slider" tabindex="0" aria-label={t("karten-uebersicht-aria", { w: m.w, h: m.h })} aria-orientation={senkrecht ? "vertical" : "horizontal"}
  aria-valuemin={1} aria-valuemax={senkrecht ? m.h : m.w} aria-valuenow={(senkrecht ? y : x) + 1} aria-valuetext={t("karten-fenster-lage", { x: x + 1, y: y + 1 })}
  onpointerdown={unten} onpointermove={(e) => { if (zieht) zeiger(e); }} onpointerup={() => (zieht = false)} onpointercancel={() => (zieht = false)} onkeydown={taste}>
  <img src={bild} alt="" draggable="false" />
  <span class="sicht" data-ka="ub-sicht" style={`left:${pz(sicht.x0, m.w)};top:${pz(sicht.y0, m.h)};width:${pz(sicht.x1 - sicht.x0, m.w)};height:${pz(sicht.y1 - sicht.y0, m.h)}`}></span>
  {#if mitFenster}<span class="fe" data-ka="ub-fenster" style={`left:${pz(x, m.w)};top:${pz(y, m.h)};width:${pz(Math.min(m.fenster[0], m.w), m.w)};height:${pz(Math.min(m.fenster[1], m.h), m.h)}`}></span>{/if}
</div>

<style>
  .ub { position: relative; flex: none; background: var(--schwarz); border-radius: var(--r-sm); overflow: hidden; cursor: pointer; touch-action: none; }
  .ub img { display: block; width: 100%; height: 100%; pointer-events: none; }
  .ub span { position: absolute; box-sizing: border-box; pointer-events: none; min-width: 4px; min-height: 4px; }
  .sicht { border: 1px dashed var(--weiss-85); }
  .fe { border: 2px solid var(--accent); box-shadow: 0 0 0 1px var(--weiss); }
  @media (forced-colors: active) { .fe { border-color: Highlight; } .sicht { border-color: CanvasText; } }
</style>
