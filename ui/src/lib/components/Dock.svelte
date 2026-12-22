<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Tooltip from "./Tooltip.svelte";
  import { ed } from "../editor.svelte";
  import { dockSetzen, lay, setSize, toggleMax } from "../layout.svelte";
  import { bau } from "../bau.svelte";
  import { counts } from "../lsp.svelte";
  import { SIZES } from "../layout";
  import AreaButton from "./AreaButton.svelte";
  import Splitter from "./Splitter.svelte";
  import { t } from "../i18n.svelte";
  import Icon from "./Icon.svelte";
  import OutlinePanel from "./OutlinePanel.svelte";
  import OutputPanel from "./OutputPanel.svelte";
  import ProblemsPanel from "./ProblemsPanel.svelte";
  import TestsPanel from "./TestsPanel.svelte";
  import SearchPanel from "./SearchPanel.svelte";
  import TodoPanel from "./TodoPanel.svelte";
  import { td } from "../todo.svelte";
  // Ablage unter dem Editor: Probleme, Suche im Projekt, Gliederung (Reiter mit Pfeiltasten)
  const tabs = ["problems", "todo", "output", "tests", "search", "outline"] as const;
  // Eingeklappt: ein schmaler Streifen mit Stand (Probleme, letzte Meldung); Klick, Enter und Leertaste öffnen die Ablage am passenden Reiter
  const zahl = $derived.by(() => { const c = counts(); return c.errors + c.warnings; });
  const letzte = $derived(bau.log.length > 0 ? bau.log[bau.log.length - 1]!.text.trim() : "");
  const streifenZiel = $derived(zahl > 0 ? "problems" : bau.log.length > 0 ? "output" : "problems");
  function key(e: KeyboardEvent, i: number) {
    const go = (j: number) => { const id = tabs[(j + tabs.length) % tabs.length]!; dockSetzen(id); queueMicrotask(() => (e.currentTarget as HTMLElement).parentElement?.querySelector<HTMLElement>(`[data-tab="${id}"]`)?.focus()); };
    if (e.key === "ArrowRight") { e.preventDefault(); go(i + 1); } else if (e.key === "ArrowLeft") { e.preventDefault(); go(i - 1); }
  }
</script>

{#if ed.dock}
  {#if lay.max !== "schublade"}<Splitter value={lay.dockH} min={SIZES.dockH.min} max={SIZES.dockH.max} label={t("splitter-dock")} dir="up" reset={SIZES.dockH.def} onchange={(v) => setSize("dockH", v)} />{/if}
  <section class="dock" class:full={lay.max === "schublade"} style={lay.max === "schublade" ? "" : `height:${lay.dockH}px`} data-area="schublade" data-tour="code.ablage" aria-label={t("dock-label")}>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <header ondblclick={(e) => { if (!(e.target as HTMLElement).closest("button")) toggleMax("schublade"); }}>
      <div role="tablist" aria-label={t("dock-label")}>
        {#each tabs as id, i (id)}
          <button type="button" role="tab" class="dt" data-tab={id} aria-selected={ed.dock === id} tabindex={ed.dock === id ? 0 : -1} onclick={() => dockSetzen(id)} onkeydown={(e) => key(e, i)}>{t(`dock-${id}`)}{#if id === "todo" && td.enabled && td.items.length > 0} <span class="zn" data-testid="todo-zaehler-reiter">{td.items.length}</span>{/if}</button>
        {/each}
      </div>
      <span class="acts"><AreaButton area="schublade" /><Tooltip text={t("dock-close")}><button type="button" class="ibtn" aria-label={t("dock-close")} onclick={() => { if (lay.max === "schublade") lay.max = null; dockSetzen(null); }}><Icon name="close" size={12} /></button></Tooltip></span>
    </header>
    <div class="body" role="tabpanel">
      {#if ed.dock === "problems"}<ProblemsPanel />{:else if ed.dock === "todo"}<TodoPanel />{:else if ed.dock === "output"}<OutputPanel />{:else if ed.dock === "tests"}<TestsPanel />{:else if ed.dock === "search"}<SearchPanel />{:else}<OutlinePanel />{/if}
    </div>
  </section>
{:else}
  <button type="button" class="dockstrip" data-testid="dock-streifen" aria-expanded="false" aria-label={t("dock-open")} onclick={() => dockSetzen(streifenZiel)}>
    <Icon name="chevr" size={12} />
    <span class="st-name">{zahl > 0 ? t("dock-strip-probleme", { n: zahl }) : t("dock-strip-name")}</span>
    {#if td.enabled && td.items.length > 0}<span class="st-todo" data-testid="todo-zaehler-streifen">{t("dock-strip-todo", { n: td.items.length })}</span>{/if}
    {#if letzte}<span class="st-last">{letzte}</span>{/if}
  </button>
{/if}

<style>
  .dockstrip { flex: none; display: flex; align-items: center; gap: 8px; height: 28px; width: 100%; padding: 0 12px; border: 0; border-top: 1px solid var(--line); background: var(--raise); color: var(--dim); font: inherit; font-size: var(--fs-2); text-align: left; cursor: pointer; }
  .dockstrip :global(svg) { transform: rotate(-90deg); flex: none; }
  .dockstrip:hover { background: var(--accentbg); color: var(--text); }
  .dockstrip:focus-visible { outline: none; box-shadow: var(--focus); }
  .st-name { flex: none; color: var(--text); }
  .st-todo { flex: none; color: var(--text); }
  .zn { color: var(--dim); font-size: var(--fs-1); }
  .st-last { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .st-last::before { content: "· "; }
  .dock.full { flex: 1; height: auto; }
  .acts { display: flex; align-items: center; gap: var(--s-1); }
  .dock { border-top: 1px solid var(--line); background: var(--raise); min-height: 90px; display: flex; flex-direction: column; flex: 0 1 auto; }
  header { display: flex; align-items: center; justify-content: space-between; padding: var(--s-1) var(--s-2) 0 var(--s-1); border-bottom: 1px solid var(--line); }
  [role="tablist"] { display: flex; gap: var(--s-1); }
  .dt { border: 0; background: none; color: var(--dim); font: inherit; font-size: var(--fs-2); padding: var(--s-1) var(--s-2); border-bottom: 2px solid transparent; cursor: pointer; }
  .dt[aria-selected="true"] { color: var(--text); border-bottom-color: var(--accent); }
  .dt:focus-visible { outline: none; box-shadow: var(--focus); border-radius: var(--r-sm); }
  .body { flex: 1; min-height: 0; display: flex; flex-direction: column; }
</style>
