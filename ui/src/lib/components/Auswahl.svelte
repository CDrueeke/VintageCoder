<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import Icon from "./Icon.svelte";
  import { fensterRect, menueFaktoren } from "../popuppos";
  // Auswahlliste (DESIGN.md §11.4): eigenes Aussehen statt des Systemelements. Eingabetaste, Leertaste oder Pfeil öffnet; Pfeile, Pos1/Ende und Anfangsbuchstabe wählen; Esc gibt den Fokus zurück.
  let { value, optionen, label, onchange, data = {} }: { value: string | number; optionen: { id: string | number; label: string; gesperrt?: boolean }[]; label: string; onchange: (id: string | number) => void; data?: Record<string, string | number> } = $props();
  let offen = $state(false);
  let pos = $state({ top: 0, left: 0, width: 0, ready: false, k: 1 });   // CSS-Pixel; `k` = Fensterpixel je CSS-Pixel unter Zoom (dev#100)
  let wurzel: HTMLElement; let knopf: HTMLButtonElement; let liste = $state<HTMLElement | undefined>();
  const gewaehlt = $derived(optionen.find((o) => o.id === value));
  const id = `aw-${Math.random().toString(36).slice(2, 8)}`;
  const eintraege = (): HTMLElement[] => [...(liste?.querySelectorAll<HTMLElement>("[role=option]:not([aria-disabled=true])") ?? [])];
  async function oeffnen() {
    const { k, rs } = menueFaktoren(), r = fensterRect(knopf, rs); pos = { top: (r.bottom + 4) / k, left: r.left / k, width: r.width / k, ready: false, k }; offen = true; await tick();   // r in Fensterpixeln
    if (liste) { const { height: h, width: w } = fensterRect(liste, rs); if (r.bottom + 4 + h > window.innerHeight - 8) pos.top = Math.max(8, r.top - h - 4) / k; if (r.left + w > window.innerWidth - 8) pos.left = Math.max(8, r.right - w) / k; }
    pos.ready = true; await tick();
    (eintraege().find((x) => x.getAttribute("aria-selected") === "true") ?? eintraege()[0])?.focus();
  }
  function schliessen(zurueck = true) { offen = false; if (zurueck) knopf.focus(); }
  function waehlen(v: string | number) { schliessen(); if (v !== value) onchange(v); }
  function taste(e: KeyboardEvent) {
    const l = eintraege(); const i = l.indexOf(document.activeElement as HTMLElement);
    const ziel = e.key === "ArrowDown" ? Math.min(l.length - 1, i + 1) : e.key === "ArrowUp" ? Math.max(0, i - 1) : e.key === "Home" ? 0 : e.key === "End" ? l.length - 1 : -1;
    if (ziel >= 0) { e.preventDefault(); l[ziel]?.focus(); }
    else if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); schliessen(); }
    else if (e.key === "Tab") schliessen(false);
    else if (e.key.length === 1 && e.key !== " ") { const z = e.key.toLowerCase(); const folge = [...l.slice(i + 1), ...l.slice(0, i + 1)].find((x) => x.textContent?.trim().toLowerCase().startsWith(z)); folge?.focus(); }
  }
</script>

<svelte:window onpointerdown={(e) => { if (offen && !wurzel.contains(e.target as Node)) offen = false; }} onresize={() => (offen = false)} />
<span bind:this={wurzel} class="aw">
  <button bind:this={knopf} type="button" class="inp feld" role="combobox" aria-haspopup="listbox" aria-expanded={offen} aria-controls={id} aria-label={label} data-wert={value} {...data}
    onclick={() => (offen ? schliessen() : void oeffnen())} onkeydown={(e) => { if (e.key === "ArrowDown" || e.key === "ArrowUp") { e.preventDefault(); void oeffnen(); } }}>
    <span class="txt">{gewaehlt?.label ?? ""}</span><Icon name="chevd" size={12} />
  </button>
  {#if offen}
    <div bind:this={liste} {id} class="popup" role="listbox" tabindex="-1" aria-label={label} onkeydown={taste} style="position:fixed;top:{pos.top}px;left:{pos.left}px;min-width:{pos.width}px;visibility:{pos.ready ? 'visible' : 'hidden'};max-height:{(window.innerHeight - 16) / pos.k}px;overflow:auto">
      {#each optionen as o (o.id)}<button type="button" role="option" aria-selected={o.id === value} aria-disabled={o.gesperrt ? "true" : undefined} data-wert={o.id} onclick={() => { if (!o.gesperrt) waehlen(o.id); }}><span class="haken" aria-hidden="true">{o.id === value ? "✓" : ""}</span>{o.label}</button>{/each}
    </div>
  {/if}
</span>

<style>
  .aw { display: inline-flex; min-width: 0; }
  .feld { display: inline-flex; align-items: center; justify-content: space-between; gap: var(--s-2); height: var(--h-ctl); padding: 0 var(--s-2); font-size: var(--fs-3); width: 100%; text-align: left; }
  .txt { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0; }
  .haken { width: 12px; flex: none; color: var(--accent); }
</style>
