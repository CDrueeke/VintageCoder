<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../i18n.svelte";
  // Farbtafel für Register mit Farbton und Helligkeit (DESIGN.md §4, Register): Atari mit den Farbtönen als Zeilen, TED mit den Farbtönen als Spalten.
  // Die Felder füllen die Breite, sie läuft nie über. Ein Tabstopp für die ganze Tafel, Pfeiltasten wandern.
  let { farben, ton, hell, hellstufen, tonSpalten, label, gesperrt = false, onselect }: {
    /** alle Farben der Palette; Atari: Farbton·8+Helligkeit, TED: Helligkeit·16+Farbton */ farben: string[];
    ton: number; hell: number; hellstufen: number; tonSpalten: boolean; label: string; gesperrt?: boolean; onselect: (ton: number, hell: number) => void;
  } = $props();
  const zeilen = $derived(tonSpalten ? hellstufen : 16);
  const spalten = $derived(tonSpalten ? 16 : hellstufen);
  const zellen = $derived(Array.from({ length: zeilen * spalten }, (_, i) => {
    const z = Math.floor(i / spalten), s = i % spalten; const f = tonSpalten ? s : z, h = tonSpalten ? z : s;
    return { i, ton: f, hell: h, farbe: farben[tonSpalten ? h * 16 + f : f * hellstufen + h] ?? "#000000" };
  }));
  const gewaehlt = $derived(tonSpalten ? hell * spalten + ton : ton * spalten + hell);
  let wurzel: HTMLDivElement;
  async function taste(e: KeyboardEvent) {
    const d = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : e.key === "ArrowDown" ? spalten : e.key === "ArrowUp" ? -spalten : 0;
    if (!d || gesperrt) return; e.preventDefault();
    const n = zellen[gewaehlt + d]; if (!n) return;
    onselect(n.ton, n.hell); await tick(); wurzel.querySelector<HTMLElement>("[tabindex='0']")?.focus();
  }
</script>

<!-- svelte-ignore a11y_interactive_supports_focus -->
<div bind:this={wurzel} class="ft" role="radiogroup" aria-label={label} data-rg="farbtafel" style={`grid-template-columns: repeat(${spalten}, minmax(0, 1fr))`} onkeydown={taste}>
  {#each zellen as z (z.i)}
    <button type="button" role="radio" class="f" class:on={z.i === gewaehlt} aria-checked={z.i === gewaehlt} tabindex={z.i === gewaehlt ? 0 : -1} disabled={gesperrt}
      aria-label={t("regview-farbe-ansage", { ton: z.ton, hell: z.hell, farbe: z.farbe.toUpperCase() })} data-ton={z.ton} data-hell={z.hell} style={`background:${z.farbe}`} onclick={() => onselect(z.ton, z.hell)}></button>
  {/each}
</div>

<style>
  .ft { display: grid; gap: var(--s-1); max-width: 560px; width: 100%; }
  .f { height: 16px; min-width: 0; padding: 0; border: 1px solid var(--swborder); border-radius: var(--r-sm); cursor: pointer; }
  .f.on { outline: 2px solid var(--accent); outline-offset: 0; box-shadow: inset 0 0 0 2px var(--bg); }
  .f:focus-visible { outline: 2px solid var(--text); outline-offset: 1px; }
  .f:disabled { cursor: default; opacity: 0.45; }
</style>
