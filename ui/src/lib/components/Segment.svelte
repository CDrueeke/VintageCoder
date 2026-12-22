<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import Menu, { type MenuItem } from "./Menu.svelte";
  // Gruppe von Alternativen. kind="radio": Auswahl (role=radiogroup); kind="nav": Navigation (aria-current). Pfeiltasten wechseln, Tab verlässt die Gruppe.
  // `spalte`: die Einträge stehen untereinander über die ganze Breite und brechen um (lange Beschriftungen in schmalen Dialogen); `data` am Eintrag landet als Attribute am Knopf.
  // Hat ein Eintrag `menu` (nur kind="nav"), öffnet ein Klick auf ihn ein Aufklappmenü unter dem Knopf (aktiver Hauptpunkt mit Unterseiten), statt zu wählen
  interface Item { id: string; label: string; icon?: string; sub?: string; menu?: MenuItem[]; menuLabel?: string; btnLabel?: string; tip?: string; onmenu?: (id: string) => void; data?: Record<string, string> }
  let { items, value, onselect, label, kind = "radio", small = false, spalte = false, item }: { items: Item[]; value: string; onselect: (id: string) => void; label: string; kind?: "radio" | "nav"; small?: boolean; spalte?: boolean; item?: Snippet<[Item]> } = $props();
  let root: HTMLElement;
  const gewaehlt = $derived(items.some((x) => x.id === value));
  function key(e: KeyboardEvent, i: number) {
    const d = e.key === "ArrowRight" || e.key === "ArrowDown" ? 1 : e.key === "ArrowLeft" || e.key === "ArrowUp" ? -1 : 0;
    if (!d) return;
    e.preventDefault();
    const n = (i + d + items.length) % items.length;
    onselect(items[n]!.id);
    queueMicrotask(() => (root.querySelectorAll(":scope > button, :scope > span > button[aria-haspopup]")[n] as HTMLElement | undefined)?.focus());
  }
</script>

<div bind:this={root} class="seg" class:small class:spalte role={kind === "radio" ? "radiogroup" : "group"} aria-label={label}>
  {#each items as it, i (it.id)}
    {#if kind === "radio"}
      <button type="button" role="radio" {...it.data} aria-checked={it.id === value} tabindex={it.id === value || (i === 0 && !gewaehlt) ? 0 : -1} onclick={(e) => { (e.currentTarget as HTMLElement).focus(); onselect(it.id); }} onkeydown={(e) => key(e, i)}>
        {#if item}{@render item(it)}{:else}{it.label}{/if}
      </button>
    {:else if it.menu}
      <Menu label={it.menuLabel ?? it.label} btnLabel={it.btnLabel} tip={it.tip} items={it.menu} radio plain current={it.id === value} onselect={(id) => it.onmenu?.(id)} btnkey={(e) => key(e, i)}>
        {#snippet button()}{#if item}{@render item(it)}{:else}{it.label}{/if}{/snippet}
      </Menu>
    {:else}
      <button type="button" aria-current={it.id === value ? "page" : undefined} onclick={(e) => { (e.currentTarget as HTMLElement).focus(); onselect(it.id); }} onkeydown={(e) => key(e, i)}>
        {#if item}{@render item(it)}{:else}{it.label}{/if}
      </button>
    {/if}
  {/each}
</div>
