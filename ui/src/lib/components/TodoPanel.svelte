<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { jumpTo, ed } from "../editor.svelte";
  import { t } from "../i18n.svelte";
  import { popupMenu } from "../cm-lsp";
  import { fail, toast } from "../state.svelte";
  import { anzahl, sichtbar, td, todoErzeugen, todoLaden, todoZeile } from "../todo.svelte";
  import type { TodoItem } from "../api";
  import { einstellungenOeffnen } from "../settings.svelte";
  import Switch from "./Switch.svelte";
  import Segment from "./Segment.svelte";
  import { onMount } from "svelte";
  // ToDo: Kommentare mit Marke am Anfang (TODO, FIXME …) im ganzen Projekt, nach Datei gruppiert; Klick springt zur Stelle. Die Marke trägt Form (fett, Hinterlegung, FIXME gepunktet) zusätzlich zur Farbe.
  onMount(() => { void todoLaden(); });
  const liste = $derived(sichtbar(ed.active));
  const gruppen = $derived.by(() => { const o: { rel: string; items: TodoItem[] }[] = []; for (const i of liste) { const g = o[o.length - 1]; if (g && g.rel === i.rel) g.items.push(i); else o.push({ rel: i.rel, items: [i] }); } return o; });
  const dateien = $derived(gruppen.length);
  const marken = $derived(["", ...td.marks]);
  async function copy(text: string) { try { await navigator.clipboard.writeText(text); toast(t("todo-kopiert")); } catch (e) { fail(e); } }
  function wahl(i: TodoItem) { td.sel = td.items.indexOf(i); void jumpTo(i.rel, i.line - 1, i.col); }
  function key(e: KeyboardEvent, i: TodoItem) {
    if ((e.metaKey || e.ctrlKey) && !e.shiftKey && !e.altKey && e.key.toLowerCase() === "c" && !window.getSelection()?.toString()) { e.preventDefault(); void copy(todoZeile(i)); }
  }
  function menu(e: MouseEvent, i: TodoItem) {
    e.preventDefault(); td.sel = td.items.indexOf(i);
    popupMenu(null, e.clientX, e.clientY, t("todo-menue"), [
      { label: t("cmd-todo_springen"), run: () => wahl(i) },
      { label: t("cmd-todo_kopieren"), run: () => void copy(todoZeile(i)) },
      { label: t("cmd-todos_alle_kopieren"), run: () => void copy(liste.map(todoZeile).join("\n")) },
    ]);
  }
</script>

<div class="todo" data-testid="todo-panel">
  <div class="bar">
    <div class="filter">
      <Segment small label={t("todo-filter")} value={td.filter} items={marken.map((m) => ({ id: m, label: m || t("todo-alle") }))} onselect={(id) => (td.filter = id)}>
        {#snippet item(it)}<span data-testid="todo-filter-{it.id || 'all'}">{it.label} <span class="n mono">{anzahl(it.id, ed.active)}</span></span>{/snippet}
      </Segment>
    </div>
    <Switch bind:checked={td.nurDatei} label={t("todo-nur-datei")} data={{ "data-testid": "todo-nur-datei" }} />
    <button type="button" class="btn" data-testid="todo-erzeugen" onclick={() => void todoErzeugen()}>{t("cmd-todo_datei_erzeugen")}</button>
  </div>
  <p class="sum" role="status" data-testid="todo-summe">
    {#if !td.enabled}{t("todo-aus")}{:else if liste.length === 0}{t("todo-summe-keine")}{:else}{t("todo-summe", { n: liste.length, m: dateien })}{/if}{#if td.incomplete} · {t("todo-unvollstaendig")}{/if}{#if td.erzeugt} · {t("todo-zuletzt", { dateien: td.erzeugt })}{/if}
  </p>
  <div class="liste">
    {#if td.enabled && liste.length === 0}
      <div class="empty"><p class="titel">{t("todo-leer-titel")}</p><p>{t("todo-leer-text", { marken: td.marks.join(" ") })}</p></div>
    {:else if !td.enabled}
      <div class="empty"><p class="titel">{t("todo-aus-titel")}</p><p>{t("todo-aus-text")}</p><button type="button" class="btn" onclick={() => void einstellungenOeffnen("editor")}>{t("todo-einstellungen")}</button></div>
    {:else}
      <ul>
        {#each gruppen as g (g.rel)}
          <li class="file mono">{g.rel} ({g.items.length})</li>
          {#each g.items as i (i.rel + ":" + i.line + ":" + i.col)}
            <li><button type="button" class="row" class:sel={td.items.indexOf(i) === td.sel} data-testid="todo-zeile" data-marke={i.marke} onclick={() => wahl(i)} onkeydown={(e) => key(e, i)} oncontextmenu={(e) => menu(e, i)}>
              <span class="m m-{i.rolle} mono">{i.marke}</span><span class="msg">{i.text || "–"}</span><span class="loc mono">{t("problems-line", { line: i.line })}</span>
            </button></li>
          {/each}
        {/each}
      </ul>
    {/if}
  </div>
</div>

<style>
  .todo { flex: 1; min-height: 0; display: flex; flex-direction: column; }
  .bar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; padding: var(--s-1) var(--s-3) 0; }
  .filter { max-width: 100%; overflow-x: auto; }
  .n { color: var(--dim); font-size: var(--fs-1); }
  .sum { margin: 0; padding: var(--s-1) var(--s-3) var(--s-1); font-size: var(--fs-2); color: var(--dim); }
  .liste { flex: 1; min-height: 0; overflow: auto; }
  ul { list-style: none; margin: 0; padding: var(--s-1) 0 var(--s-3); }
  .file { padding: var(--s-1) var(--s-3) 0; font-size: var(--fs-1); color: var(--dim); overflow-wrap: anywhere; }
  .row { display: flex; align-items: baseline; gap: var(--s-2); width: 100%; text-align: left; padding: var(--s-1) var(--s-3); border: 0; background: none; color: var(--text); font: inherit; font-size: var(--fs-2); cursor: pointer; }
  .row:hover, .row.sel { background: var(--accentbg); }
  .row:focus-visible { outline: none; box-shadow: var(--focus); }
  /* Marke als Textkasten: fett und hinterlegt; „Mangel“ (FIXME, HACK, XXX) zusätzlich gepunktet unterstrichen: die Form trägt den Unterschied, nicht nur die Farbe */
  .m { flex: none; min-width: 52px; padding: 0 var(--s-1); border-radius: var(--r-sm); font-weight: 700; font-size: var(--fs-1); text-align: center; }
  .m-todo { color: var(--tok-todo); background: color-mix(in srgb, var(--tok-todo) 16%, transparent); }
  .m-fixme { color: var(--tok-fixme); background: color-mix(in srgb, var(--tok-fixme) 16%, transparent); text-decoration: underline dotted; text-underline-offset: 3px; }
  .msg { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .loc { flex: none; color: var(--dim); }
  .empty { padding: 12px; color: var(--dim); font-size: var(--fs-2); display: flex; flex-direction: column; gap: var(--s-1); align-items: flex-start; }
  .empty p { margin: 0; }
  .empty .titel { color: var(--text); font-size: var(--fs-4, 15px); font-weight: 600; }
</style>
