<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  // Ankreuzfeld (DESIGN.md §11.3): eckig, nur zum Auswählen mehrerer Einträge. Ein/Aus, das sofort wirkt, ist ein Schalter (`Switch.svelte`).
  // Leertaste schaltet um (Knopf mit Rolle checkbox). `hinweis` steht gedämpft unter der Beschriftung.
  // `versteckt`: die Beschriftung bleibt als Name für Hilfstechnik, steht aber nicht daneben (Tabellenzeile, Aufgabenliste mit eigenem Text). `stopp`: der Klick erreicht die Zeile darum nicht.
  let { checked = $bindable(false), label, onchange, hinweis = "", data = {}, disabled = false, versteckt = false, stopp = false }: { checked?: boolean; label: string; onchange?: (an: boolean) => void; hinweis?: string; data?: Record<string, string>; disabled?: boolean; versteckt?: boolean; stopp?: boolean } = $props();
  function um(e: MouseEvent) { if (stopp) e.stopPropagation(); checked = !checked; onchange?.(checked); }
</script>

<label class="row" style="display:inline-flex;align-items:flex-start;gap:var(--s-2)">
  <button type="button" role="checkbox" class="ak" aria-checked={checked} aria-label={label} {disabled} {...data} onclick={um}></button>
  {#if !versteckt}<span style="display:flex;flex-direction:column;min-width:0"><span>{label}</span>{#if hinweis}<span style="color:var(--dim);font-size:var(--fs-1)">{hinweis}</span>{/if}</span>{/if}
</label>

<style>
  /* Marke 16 × 16, Ecke 3 px (Haarlinien und Marken bis 3 px, §8.2); Haken aus zwei Rahmenlinien, in Systemfarbe bei forced-colors */
  .ak { position: relative; flex: none; width: 16px; height: 16px; margin-top: 2px; margin-bottom: 2px; border: 2px solid var(--swborder); border-radius: 3px; background: transparent; transition: background 0.12s, border-color 0.12s; }
  .ak:hover:not(:disabled) { background: var(--hover); }
  .ak[aria-checked="true"] { background: var(--accent); border-color: var(--accent); }
  .ak[aria-checked="true"]::after { content: ""; position: absolute; left: 3px; top: 0; width: 4px; height: 8px; border: solid var(--on-accent); border-width: 0 2px 2px 0; transform: rotate(45deg); }
  .ak:focus-visible { border-radius: 3px; }
  .ak:disabled { opacity: 0.45; }
  @media (forced-colors: active) {
    .ak { border-color: ButtonText; }
    .ak[aria-checked="true"] { background: Highlight; border-color: Highlight; }
    .ak[aria-checked="true"]::after { border-color: HighlightText; }
  }
</style>
