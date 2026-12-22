<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Tooltip from "./Tooltip.svelte";
  import type { Group } from "../groups";
  import { activate, closeEvery, closeOthers, closeTab, copyPath, ed, moveTab, revealIn, shiftTab, tabName } from "../editor.svelte";
  import { t } from "../i18n.svelte";
  import { platz } from "../popuppos";
  import { dragSource, dropTarget } from "../dnd.svelte";
  import AreaButton from "./AreaButton.svelte";
  import Icon from "./Icon.svelte";
  import { aktivenUmziehen, tf, umziehen } from "../textfenster.svelte";
  import { zugZiel } from "../herausziehen";
  import { hinweis } from "../tip";
  import { watchWidth } from "../breite";
  import { ui } from "../state.svelte";
  import { sperrText } from "../system";
  // Reiterleiste: role=tablist, Pfeiltasten wechseln, Ziehen ordnet um, Mittelklick und × schließen, Punkt = ungespeichert
  let { group = 0, zusatz = false }: { group?: Group; zusatz?: boolean } = $props();   // `zusatz`: im Code-Fenster (dev#116)
  const mine = $derived(ed.tabs.filter((x) => x.group === group));
  let drag = $state<string | null>(null);
  /** Reiter, der gerade mehr als 8 px aus dem Fenster gezogen wird (E3b): Rückmeldung am Reiter und im Hinweisstreifen */
  let aussen = $state<string | null>(null);
  let leisteBreite = $state(900);
  const schmal = $derived(leisteBreite < 560);
  const ziel = $derived(zugZiel(zusatz, tf.offen, ed.tabs.length));
  const zugText = $derived(t(`tab-zug-${ziel}`));
  const zugAnsage = $derived(aussen ? `${t("tab-zug-ansage", { name: tabName(aussen) })} ${zugText.replaceAll(" · ", ". ")}.` : "");
  /** Nur Projektreiter ziehen aus dem Fenster; Systembibliothek und erzeugte Dateien bleiben (der Kern lehnt sie ohnehin ab) */
  const ziehbar = (rel: string) => { const x = ed.tabs.find((y) => y.rel === rel); return !!ui.project && !!x && !x.system; };
  const tipText = (tb: { rel: string; title?: string; system?: boolean }) => {
    if (tb.system) return t(sperrText(tb.rel, "reiter"), { name: tb.title ?? "" });
    const pfad = tb.title ?? tb.rel;
    return ziehbar(tb.rel) ? `${pfad}\n${t(zusatz ? "tab-ziehen-tip-haupt" : tf.offen ? "tab-ziehen-tip-code" : "tab-ziehen-tip")}` : pfad;
  };
  let over = $state<string | null>(null);
  let menu = $state<{ x: number; y: number; rel: string } | null>(null);
  $effect(() => { const zu = () => { menu = null; }; window.addEventListener("vc:closemenus", zu); return () => window.removeEventListener("vc:closemenus", zu); });
  let menuEl = $state<HTMLElement | undefined>();
  const eigene = (rel: string) => { const x = ed.tabs.find((y) => y.rel === rel); return !!x && !x.scratch && !x.system; };
  function show(rel: string, x: number, y: number) { menu = { x, y, rel }; activate(rel); queueMicrotask(() => menuEl?.querySelector<HTMLElement>('[role="menuitem"]')?.focus()); }
  function run(f: () => void) { f(); menu = null; }
  function mkey(e: KeyboardEvent) {
    const items = [...(menuEl?.querySelectorAll<HTMLElement>('[role="menuitem"]') ?? [])]; const i = items.indexOf(document.activeElement as HTMLElement);
    if (e.key === "ArrowDown") { e.preventDefault(); items[(i + 1) % items.length]?.focus(); } else if (e.key === "ArrowUp") { e.preventDefault(); items[(i - 1 + items.length) % items.length]?.focus(); } else if (e.key === "Escape") { e.preventDefault(); menu = null; }
  }
  function key(e: KeyboardEvent, rel: string) {
    const i = ed.tabs.findIndex((x) => x.rel === rel);
    const go = (j: number) => { const n = ed.tabs[(j + ed.tabs.length) % ed.tabs.length]; if (n) { activate(n.rel); queueMicrotask(() => (e.currentTarget as HTMLElement).parentElement?.querySelector<HTMLElement>(`[data-rel="${CSS.escape(n.rel)}"]`)?.focus()); } };
    if (e.key === "ArrowRight") { e.preventDefault(); go(i + 1); } else if (e.key === "ArrowLeft") { e.preventDefault(); go(i - 1); }
    else if (e.key === "Delete") { e.preventDefault(); closeTab(rel); }
    else if (e.key === "ContextMenu" || (e.key === "F10" && e.shiftKey)) { e.preventDefault(); const r = (e.currentTarget as HTMLElement).getBoundingClientRect(); show(rel, r.left, r.bottom); }
  }
</script>

<div class="tbar" class:schmal class:focus={ed.focus === group && ed.tabs.some((x) => x.group === 1)} data-area="dokument" data-tour="code.reiter" data-tauri-drag-region={zusatz || undefined} use:watchWidth={(w) => (leisteBreite = w)}>
<div class="tabs" role="tablist" aria-label={t("tabs-label")}>
  {#each mine as tb (tb.rel)}
    <!-- design-ok: Dateiname des Reiters --><div class="tab" class:on={tb.rel === ed.active} class:over={over === tb.rel} class:matt={drag === tb.rel && aussen !== tb.rel} class:zieh={aussen === tb.rel} role="tab" tabindex={tb.rel === ed.active ? 0 : -1} data-rel={tb.rel} data-zug={aussen === tb.rel ? ziel : undefined} aria-selected={tb.rel === ed.active} data-zeilen use:hinweis={tipText(tb)} oncontextmenu={(e) => { e.preventDefault(); show(tb.rel, e.clientX, e.clientY); }}
      use:dragSource={() => ({ kind: "tab", id: tb.rel, label: tabName(tb.rel), onstart: () => { drag = tb.rel; ed.dragRel = tb.rel; }, onend: () => { drag = null; over = null; aussen = null; ed.dragRel = null; },
        ...(ziehbar(tb.rel) ? { aussen: (a: boolean) => { aussen = a ? tb.rel : null; }, losAussen: () => { void umziehen(tb.rel, undefined, !zusatz); } } : {}) })}
      use:dropTarget={() => ({ accept: (p) => p.kind === "tab" && p.id !== tb.rel, enter: () => (over = tb.rel), leave: () => { if (over === tb.rel) over = null; }, drop: (p) => { moveTab(p.id, tb.rel); drag = null; over = null; ed.dragRel = null; } })}
      onclick={() => activate(tb.rel)} onauxclick={(e) => { if (e.button === 1) closeTab(tb.rel); }} onkeydown={(e) => key(e, tb.rel)}>
      {#if aussen === tb.rel}<span class="zsym" aria-hidden="true"><Icon name="popout" size={13} /></span>{/if}
      {#if tb.system}<span class="schloss" role="img" aria-label={t("system-nur-lesen")}><Icon name="lock" size={12} /></span>{/if}
      <span class="nm">{tabName(tb.rel)}</span>
      {#if tb.dirty}<span class="dot" role="img" aria-label={t("tab-ungespeichert")}></span>{/if}
      <Tooltip text={t("tab-schliessen", { name: tabName(tb.rel) })}><button type="button" class="x" data-nodrag tabindex="-1" aria-label={t("tab-schliessen", { name: tabName(tb.rel) })} onclick={(e) => { e.stopPropagation(); closeTab(tb.rel); }}><Icon name="close" size={12} /></button></Tooltip>
    </div>
  {/each}
</div>
  <!-- Hinweisstreifen beim Ziehen (E3b, 11.27): steht immer da (Statusbereich), hat nur Inhalt, solange ein Reiter aus dem Fenster gezogen wird -->
  <span class="zug" class:an={!!aussen} role="status" data-zug-streifen>{#if aussen}<Icon name="popout" size={13} /><span aria-hidden="true">{zugText}</span><span class="sr-only">{zugAnsage}</span>{/if}</span>
  {#if group === 0 || !ed.tabs.some((x) => x.group === 1)}<span class="tact">
    {#if zusatz}<Tooltip text={t("code-fenster-ins-haupt")}><button type="button" class="ibtn sm" data-rahmen="ins-haupt" aria-label={t("code-fenster-ins-haupt")} disabled={!ed.active} onclick={() => void aktivenUmziehen()}><Icon name="popin" size={14} /></button></Tooltip>
    {:else}{#if ui.project}<Tooltip text={t("code-fenster-eigenes")}><button type="button" class="ibtn sm" data-rahmen="herausloesen" aria-label={t("code-fenster-eigenes")} disabled={!ed.active} onclick={() => void aktivenUmziehen()}><Icon name="popout" size={14} /></button></Tooltip>{/if}<AreaButton area="dokument" />{/if}
  </span>{/if}
</div>
<svelte:window onpointerdown={(e) => { if (menu && !menuEl?.contains(e.target as Node)) menu = null; }} />
{#if menu}
  {@const mrel = menu?.rel ?? ""}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div class="ctx" role="menu" tabindex="-1" aria-label={t("tabs-label")} bind:this={menuEl} oncontextmenu={(e) => { e.preventDefault(); e.stopPropagation(); }} use:platz={{ x: menu?.x ?? 0, y: menu?.y ?? 0 }} onkeydown={mkey}>
    <button type="button" role="menuitem" onclick={() => run(() => closeTab(mrel))}>{t("tab-schliessen", { name: tabName(mrel) })}</button>
    <button type="button" role="menuitem" onclick={() => run(() => closeOthers(mrel))}>{t("tab-andere-schliessen")}</button>
    <button type="button" role="menuitem" onclick={() => run(() => closeEvery())}>{t("tab-alle-schliessen")}</button>
    <button type="button" role="menuitem" onclick={() => run(() => shiftTab(-1))}>{t("tab-nach-links")}</button>
    <button type="button" role="menuitem" onclick={() => run(() => shiftTab(1))}>{t("tab-nach-rechts")}</button>
    {#if ui.project && !ed.tabs.find((x) => x.rel === mrel)?.system}<button type="button" role="menuitem" data-tab="umziehen" onclick={() => run(() => void umziehen(mrel))}>{t(zusatz ? "tab-ins-hauptfenster" : "tab-eigenes-fenster")}</button>{/if}
    {#if eigene(mrel)}
      <button type="button" role="menuitem" onclick={() => run(() => void copyPath(mrel))}>{t("tree-pfad-kopieren")}</button>
      <button type="button" role="menuitem" onclick={() => run(() => void revealIn(mrel))}>{t("tree-im-ordner-zeigen")}</button>
    {/if}
  </div>
{/if}

<style>
  .tbar { display: flex; flex-wrap: wrap; align-items: flex-end; flex: none; border-bottom: 1px solid var(--line); }
  .tbar .tabs { flex: 1; min-width: 0; border-bottom: 0; }
  /* Hinweisstreifen: neben den Reitern, bei schmaler Leiste in einer eigenen Zeile darunter; bricht um, wird nie abgeschnitten (DESIGN 14 Grundregel 1) */
  .zug { display: flex; align-items: center; gap: var(--s-1); flex: 0 1 auto; min-width: 0; max-width: 62%; font-size: var(--fs-1); line-height: 1.3; color: var(--accent2); overflow-wrap: anywhere; }
  .zug.an { padding: var(--s-1) var(--s-2) var(--s-1); }
  .zug :global(svg) { flex: none; }
  .schmal .zug.an { order: 3; flex: 1 0 100%; max-width: none; border-top: 1px solid var(--line); }
  .schmal .tact { order: 2; }
  .tact { padding: 0 var(--s-2) var(--s-1) 0; display: flex; align-items: center; gap: var(--s-1); }
  .ctx { position: fixed; z-index: 1000; min-width: 200px; padding: var(--s-1); background: var(--card); border: 1px solid var(--line2); border-radius: var(--r-ctl); box-shadow: var(--shadow); display: flex; flex-direction: column; }
  .ctx button { text-align: left; padding: var(--s-2) var(--s-2); border: 0; border-radius: var(--r-sm); background: none; color: var(--text); font: inherit; font-size: var(--fs-3); cursor: pointer; }
  .ctx button:hover, .ctx button:focus-visible { background: var(--hover); outline: none; }
  .tabs { display: flex; gap: var(--s-1); padding: 0 8px; height: 38px; align-items: flex-end; overflow-x: auto; flex: none; border-bottom: 1px solid var(--line); scrollbar-width: thin; }
  .tab { -webkit-user-drag: none; -webkit-user-select: none; user-select: none; display: flex; align-items: center; gap: var(--s-1); height: 31px; padding: 0 8px 0 12px; border-radius: var(--r-ctl) var(--r-ctl) 0 0; color: var(--dim); font-size: var(--fs-2); cursor: pointer; white-space: nowrap; border: 1px solid transparent; border-bottom: 0; }
  .tab:hover { background: var(--hover); }
  .tab.on { background: var(--codebg); color: var(--text); border-color: var(--line); }
  .tab.matt { opacity: .55; }
  .tab.zieh { border: 1px dashed var(--accent); border-bottom: 0; color: var(--accent2); background: var(--accentbg); }
  .zsym { display: grid; place-items: center; flex: none; }
  .tab.over { box-shadow: inset 2px 0 0 var(--accent); }
  .tab:focus-visible { box-shadow: var(--focus); outline: none; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--accent2); flex: none; }
  .schloss { display: grid; place-items: center; flex: none; color: var(--faint); }
  .x { display: grid; place-items: center; width: 18px; height: 18px; border: 0; border-radius: var(--r-sm); background: none; color: var(--faint); cursor: pointer; }
  .x:hover { background: var(--hover); color: var(--text); }
</style>
