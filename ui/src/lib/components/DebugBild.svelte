<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { bildAnsicht, dbg, dq } from "../debug.svelte";
  import { bildzeileVon, punktInfo } from "../bildinfo";
  import { t } from "../i18n.svelte";
  // Emulatorbild des Debuggers (Konzept E2, Idee 5 und 6): klein im Kasten „Bildschirm“ der Seitenspalte, groß in der Ansicht „Bild“.
  // Über dem Bild liegen die Strahllinie (Linie und Punkt; darunter steht noch das vorige Bild, abgedunkelt) und, groß, der Rahmen um die Zelle
  // oder das Sprite unter dem Zeiger. Zeigen und Pfeiltasten wählen einen Bildpunkt (dq.bildZeiger), Klick und Eingabe halten ihn fest (dq.bildWahl).
  let { gross = false }: { gross?: boolean } = $props();
  const f = $derived(dbg.frame);
  const strahl = $derived(dq.strahl && f?.strahl && f.strahl.x !== null && f.strahl.y !== null ? f.strahl : null);
  const pct = (v: number, n: number) => `${(100 * v) / n}%`;
  // Zelle oder Sprite unter dem Zeiger bzw. der Wahl: Rahmen im Bild
  const aktiv = $derived(dq.bildZeiger ?? dq.bildWahl);
  const rahmen = $derived.by(() => {
    if (!gross || !f?.vic || !f.geo || !aktiv) return null;
    const p = punktInfo(f.vic, f.geo, aktiv.x, aktiv.y);
    if (p.sprites[0]) { const sp = p.sprites[0]; const bx = sp.x + f.vic.spriteX, by = sp.y + f.vic.spriteY; return { x: bx, y: by, w: sp.breit ? 48 : 24, h: sp.hoch ? 42 : 21 }; }
    if (p.spalte === null || p.zeile === null) return null;
    const xs = (f.vic.regs[0x16] ?? 0) & 7, ys = (f.vic.regs[0x11] ?? 3) & 7;
    return { x: f.vic.textX + xs + p.spalte * 8, y: f.vic.textY + ys - 3 + p.zeile * 8, w: 8, h: 8 };
  });
  let stage: HTMLDivElement | undefined = $state();
  function punktAus(e: MouseEvent): { x: number; y: number } | null {
    if (!stage || !f) return null; const r = stage.getBoundingClientRect(); if (!r.width || !r.height) return null;
    return { x: Math.min(f.w - 1, Math.max(0, Math.floor(((e.clientX - r.left) / r.width) * f.w))), y: Math.min(f.h - 1, Math.max(0, Math.floor(((e.clientY - r.top) / r.height) * f.h))) };
  }
  const kannWaehlen = $derived(gross && !!f?.vic && !!f.geo);
  function bewegen(e: PointerEvent) { if (!gross) return; const p = punktAus(e); if (p) dq.bildZeiger = p; }
  function klick(e: MouseEvent) { if (!gross) return; const p = punktAus(e); if (p) { dq.bildWahl = p; dq.bildZeiger = null; } }
  function taste(e: KeyboardEvent) {
    if (!gross || !f) return;
    const schritt = e.shiftKey ? 1 : 8; const b = dq.bildZeiger ?? dq.bildWahl ?? { x: Math.floor(f.w / 2), y: Math.floor(f.h / 2) };
    const d: Record<string, [number, number]> = { ArrowLeft: [-schritt, 0], ArrowRight: [schritt, 0], ArrowUp: [0, -schritt], ArrowDown: [0, schritt] };
    if (d[e.key]) { e.preventDefault(); dq.bildZeiger = { x: Math.min(f.w - 1, Math.max(0, b.x + d[e.key]![0])), y: Math.min(f.h - 1, Math.max(0, b.y + d[e.key]![1])) }; }
    else if (e.key === "Enter" || e.key === " ") { e.preventDefault(); dq.bildWahl = dq.bildZeiger ?? b; dq.bildZeiger = null; }
    else if (e.key === "Escape") { e.stopPropagation(); if (dq.bildWahl) dq.bildWahl = null; else bildAnsicht(false); }
  }
</script>

{#if f}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex a11y_no_noninteractive_element_interactions -->
  <div class="stage" class:gross bind:this={stage} style={`aspect-ratio: ${f.w} / ${f.h}`} data-dbg={gross ? "bild-gross" : "bild"} role={gross ? "group" : undefined} tabindex={gross ? 0 : undefined}
    aria-label={gross ? t("dbgui-bild-gross-label") : undefined} onpointermove={bewegen} onpointerleave={() => { if (gross) dq.bildZeiger = null; }} onclick={klick} onkeydown={taste}
    ondblclick={() => { if (!gross) bildAnsicht(true); }} class:waehlbar={kannWaehlen}>
    <img src={f.img} alt={t("dbgui-bild-alt")} draggable="false" />
    {#if strahl}
      <div class="alt" style={`top: ${pct(strahl.y! + 1, f.h)}`} data-dbg="bild-alt"></div>
      <div class="linie" style={`top: ${pct(strahl.y!, f.h)}`} data-dbg="bild-strahl"></div>
      <div class="punkt" style={`left: ${pct(strahl.x!, f.w)}; top: ${pct(strahl.y!, f.h)}`}></div>
    {/if}
    {#if rahmen}<div class="zelle" data-dbg="bild-zelle" style={`left: ${pct(rahmen.x, f.w)}; top: ${pct(rahmen.y, f.h)}; width: ${pct(rahmen.w, f.w)}; height: ${pct(rahmen.h, f.h)}`}></div>{/if}
    {#if gross && dq.bildWahl && f.vic}<div class="wahl" style={`left: ${pct(dq.bildWahl.x, f.w)}; top: ${pct(dq.bildWahl.y, f.h)}`} data-dbg="bild-wahl"></div>{/if}
  </div>
{/if}

<style>
  .stage { position: relative; width: 100%; background: var(--canvas); border-radius: var(--r-ctl); overflow: hidden; line-height: 0; }
  .stage.gross { width: auto; height: 100%; max-width: 100%; max-height: 100%; }
  .stage.gross.waehlbar { cursor: crosshair; }
  .stage img { width: 100%; height: 100%; display: block; image-rendering: pixelated; }
  /* Unter der Strahllinie steht noch das vorige Bild: abgedunkelt; die Linie ist durchgezogen, der Punkt zeigt den Zyklus */
  .alt { position: absolute; left: 0; right: 0; bottom: 0; background: color-mix(in srgb, var(--canvas) 55%, transparent); pointer-events: none; }
  .linie { position: absolute; left: 0; right: 0; height: 0; border-top: 2px solid var(--accent2); pointer-events: none; }
  .punkt { position: absolute; width: 9px; height: 9px; margin: -4px 0 0 -4px; border-radius: 50%; background: var(--card); border: 2px solid var(--accent2); pointer-events: none; }
  .zelle { position: absolute; outline: 2px solid var(--accent2); outline-offset: 1px; background: var(--accentbg); pointer-events: none; }
  .wahl { position: absolute; width: 11px; height: 11px; margin: -5px 0 0 -5px; border: 2px dashed var(--warn); border-radius: 2px; pointer-events: none; }
</style>
