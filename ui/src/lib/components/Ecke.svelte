<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import { currentLang } from "../i18n.svelte";
  import { hinweis } from "../tip";
  import { beobachteUeber, datumKurz, inhalt } from "../ecke";
  // Zeichnung mit Kärtchen (DESIGN.md §10): liegt oben, nimmt aber die Maus nicht an, hat keinen Fokus und ist für Screenreader ausgeblendet.
  // Das Kärtchen ist der Tooltip-Baustein (§11.11); ausgelöst wird er, wenn der Zeiger über dem Rechteck der Zeichnung steht.
  let { nr }: { nr: number } = $props();
  const eintrag = $derived(inhalt().e[nr]);
  const striche = $derived((eintrag && inhalt().f[eintrag.f]) || []);
  let el: SVGSVGElement;

  onMount(() => {
    const knoten = el as unknown as HTMLElement, karte = hinweis(knoten, "");
    const ende = beobachteUeber(el.parentElement!, () => el.getBoundingClientRect(), (e) => {
      if (!eintrag) return;
      const sprache = currentLang(), [name, zeile] = sprache.startsWith("de") ? eintrag.de : eintrag.en;
      karte.update(`${name} · ${datumKurz(new Date(), sprache)}\n${zeile}`);
      el.dispatchEvent(new PointerEvent("pointerenter", { clientX: e.clientX, clientY: e.clientY }));
    }, () => el.dispatchEvent(new PointerEvent("pointerleave")));
    return () => { ende(); karte.destroy(); };
  });
</script>

<svg bind:this={el} class="ecke" data-testid="ecke" data-zeilen="" aria-hidden="true" focusable="false" viewBox="0 0 40 60" width="20" height="30" fill="none" stroke="currentColor" stroke-linejoin="round" stroke-linecap="round">
  {#each striche as [d, breite] (d)}<path {d} stroke-width={breite ?? 3.6} />{/each}
</svg>

<style>
  /* Außerhalb des Flusses (kein Einfluss auf Größen und Bildlauf), ohne Zeiger-Ereignisse, ohne z-index (Vorschlags- und Hover-Kärtchen liegen darüber); in winzigen Fenstern schrumpft er mit */
  .ecke { position: absolute; right: 20px; bottom: 20px; max-width: calc(100% - 20px); max-height: calc(100% - 20px); color: var(--faint); pointer-events: none; user-select: none; }
</style>
