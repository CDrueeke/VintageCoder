<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  // Mehrzeilenliste (DESIGN.md §11.4): Liste mit mehreren sichtbaren Zeilen und Einfachauswahl, Optik wie die Einträge von `Auswahl.svelte`.
  // Pfeiltasten, Pos1/Ende und Anfangsbuchstabe wählen (die Auswahl folgt dem Fokus); ein Tabstopp, Tab verlässt die Liste. Lange Einträge brechen um.
  let { value, optionen, label, onchange, zeilen = 8, data = {} }: { value: string | number; optionen: { id: string | number; label: string; gesperrt?: boolean }[]; label: string; onchange: (id: string | number) => void; zeilen?: number; data?: Record<string, string | number> } = $props();
  let liste = $state<HTMLElement | undefined>();
  const eintraege = (): HTMLElement[] => [...(liste?.querySelectorAll<HTMLElement>("[role=option]:not([aria-disabled=true])") ?? [])];
  const hatWahl = $derived(optionen.some((o) => o.id === value && !o.gesperrt));
  const erster = $derived(optionen.find((o) => !o.gesperrt)?.id);
  function waehlen(el: HTMLElement | undefined) {
    if (!el) return; el.focus();
    const o = optionen.find((x) => String(x.id) === el.dataset.wert); if (o && o.id !== value) onchange(o.id);
  }
  function taste(e: KeyboardEvent) {
    const l = eintraege(); const i = l.indexOf(document.activeElement as HTMLElement);
    const ziel = e.key === "ArrowDown" ? Math.min(l.length - 1, i + 1) : e.key === "ArrowUp" ? Math.max(0, i - 1) : e.key === "Home" ? 0 : e.key === "End" ? l.length - 1 : -1;
    if (ziel >= 0) { e.preventDefault(); waehlen(l[ziel]); }
    else if (e.key.length === 1 && e.key !== " " && !e.metaKey && !e.ctrlKey && !e.altKey) { const z = e.key.toLowerCase(); waehlen([...l.slice(i + 1), ...l.slice(0, i + 1)].find((x) => x.textContent?.trim().replace(/^✓\s*/, "").toLowerCase().startsWith(z))); }
  }
</script>

<div bind:this={liste} class="ml" role="listbox" aria-label={label} style:--zl={zeilen} onkeydown={taste} {...data}>
  {#each optionen as o (o.id)}
    <button type="button" role="option" aria-selected={o.id === value} aria-disabled={o.gesperrt ? "true" : undefined} tabindex={o.id === value || (!hatWahl && o.id === erster) ? 0 : -1} data-wert={o.id}
      onclick={(e) => { if (!o.gesperrt) waehlen(e.currentTarget); }}><span class="haken" aria-hidden="true">{o.id === value ? "✓" : ""}</span><span class="t">{o.label}</span></button>
  {/each}
</div>

<style>
  .ml { height: calc(var(--zl) * var(--h-ctl) + 2 * var(--s-1) + 2px); display: block; width: 100%; box-sizing: border-box; overflow-y: auto; padding: var(--s-1); background: var(--raise); border: 1px solid var(--line2); border-radius: var(--r-ctl); }
  .ml button { display: flex; align-items: flex-start; gap: var(--s-2); width: 100%; min-height: var(--h-ctl); text-align: left; padding: var(--s-1) var(--s-3); border-radius: var(--r-sm); font-size: var(--fs-3); color: var(--text); }
  .ml button:hover { background: var(--hover); }
  .ml button[aria-selected="true"] { background: var(--accentbg); }
  .ml button[aria-disabled="true"] { color: var(--faint); }
  .ml button:focus-visible { box-shadow: inset 0 0 0 2px var(--accent); border-radius: var(--r-sm); }
  .haken { width: 12px; flex: none; color: var(--accent); }
  .t { min-width: 0; overflow-wrap: anywhere; }
</style>
