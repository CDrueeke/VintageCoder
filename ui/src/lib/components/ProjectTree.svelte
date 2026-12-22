<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script module lang="ts">
  // Zuletzt sichtbar gemachte Auswahl; überlebt das Aus- und Einblenden des Baums (#50)
  let gezeigt = "";
</script>
<script lang="ts">
  import Switch from "./Switch.svelte";
  import { hinweis } from "../tip";
  import { untrack } from "svelte";
  import { elternOrdner } from "../projektfmt";
  import { dropTarget } from "../dnd.svelte";
  import type { TreeNode } from "../api";
  import { copyPath, deleteAsk, findNode, moveInto, newDirIn, newFileIn, newNoteIn, oeffneAusBaum, parentOf, reloadTree, renameAsk, revealIn, treeUndo } from "../editor.svelte";
  import { runCommand } from "../commands";
  import { t } from "../i18n.svelte";
  import { platz } from "../popuppos";
  import { featureOn, ui } from "../state.svelte";
  import FileTree from "./FileTree.svelte";
  import AreaButton from "./AreaButton.svelte";
  import Icon from "./Icon.svelte";
  import Tooltip from "./Tooltip.svelte";
  import { openHex } from "../daten.svelte";
  import { alsInclude, includeGrund } from "../include.svelte";
  import { loaderMedium, openLoader } from "../export.svelte";
  import { loadProjekt, pj } from "../projekt.svelte";
  import { aktivStand, programmStand } from "../programme";
  import { alsProgramm } from "../programme.svelte";
  import { inStrukturZeigen } from "../struktur.svelte";
  // Projektbaum mit Dateiverwaltung: Knöpfe „Neue Datei/Ordner“, Kontextmenü, Ziehen in Ordner oder in die Wurzel
  let { open = $bindable({}) }: { open?: Record<string, boolean> } = $props();
  let menu = $state<{ x: number; y: number; node: TreeNode | null } | null>(null);
  $effect(() => { const zu = () => { menu = null; }; window.addEventListener("vc:closemenus", zu); return () => window.removeEventListener("vc:closemenus", zu); });
  // Die Projektdatei kennt die Programme: für die Einträge „Als Programm aufnehmen“ und „Als Start-Programm“ steht sie schon beim Öffnen des Projekts bereit
  // und bleibt aktuell, wenn sich der Baum ändert (die eingebundenen Dateien ändern sich mit Anlegen, Umbenennen, Löschen; beim Speichern lädt der Editor neu)
  $effect(() => { void ui.project?.tree; if (ui.project?.root) untrack(() => void loadProjekt()); });
  const aktiv = (n: TreeNode) => aktivStand(n.rel, n.tag, pj.root === ui.project?.root ? pj.info : null);
  // „Nur aktive“ blendet die nicht aktiven Quelldateien aus; die Wahl bleibt erhalten
  const gemerkt = () => { try { return localStorage.getItem("tree-nur-aktive") === "1"; } catch { return false; } };
  let nurAktive = $state(gemerkt());
  $effect(() => { try { localStorage.setItem("tree-nur-aktive", nurAktive ? "1" : "0"); } catch { /* ohne Speicher weiter */ } });
  let rootOver = $state(false);
  let menuEl = $state<HTMLElement | undefined>();
  let filter = $state("");
  let showFilter = $state(gemerkt());
  // Zustand der Ordner je Projekt merken
  let restored: string | null = null;
  $effect(() => {
    const root = ui.project?.root ?? null; if (root === restored) return; restored = root;
    for (const k of Object.keys(open)) delete open[k];
    try { const s = root ? localStorage.getItem(`tree:${root}`) : null; if (s) Object.assign(open, JSON.parse(s)); } catch { /* ohne Speicher weiter */ }
  });
  $effect(() => { const root = ui.project?.root; const s = JSON.stringify(open); if (root && root === restored) { try { localStorage.setItem(`tree:${root}`, s); } catch { /* weiter */ } } });
  function filtered(nodes: TreeNode[], q: string, aktive: boolean): TreeNode[] {
    const out: TreeNode[] = [];
    for (const n of nodes) {
      if (n.kind === "dir") { const c = filtered(n.children ?? [], q, aktive); if (c.length || (!aktive && n.name.toLowerCase().includes(q))) out.push({ ...n, children: c }); }
      else if (n.name.toLowerCase().includes(q) && !(aktive && aktiv(n) === "off")) out.push(n);
    }
    return out;
  }
  const shown = $derived(ui.project ? (filter.trim() || nurAktive ? filtered(ui.project.tree, filter.trim().toLowerCase(), nurAktive) : ui.project.tree) : []);
  function dirs(nodes: TreeNode[], acc: Record<string, boolean> = {}): Record<string, boolean> { for (const n of nodes) if (n.kind === "dir") { acc[n.rel] = true; dirs(n.children ?? [], acc); } return acc; }
  const effOpen = $derived(filter.trim() ? dirs(shown) : open);
  function collapseAll() { for (const k of Object.keys(open)) delete open[k]; }
  // Gewählte Datei sichtbar machen: übergeordnete Ordner aufklappen
  // Nur beim Wechsel der Auswahl: open wird untracked gelesen, sonst klappt der Ordner nach dem Zuklappen sofort wieder auf (#50).
  // Ein neu eingeblendeter Baum ist kein Wechsel: ein zugeklappter Ordner bleibt zu
  $effect(() => { const s = ui.selected; untrack(() => { const k = s ? `${ui.project?.root}\n${s}` : ""; if (k === gezeigt) return; gezeigt = k; if (s) for (const p of elternOrdner(s)) if (!open[p]) open[p] = true; }); });

  /** Zielordner für „Neu“: gewählter Ordner, sonst Ordner der gewählten Datei, sonst Wurzel */
  export function targetFolder(): string {
    const sel = ui.selected; if (!sel || !ui.project) return "";
    const n = findNode(ui.project.tree, sel); return n?.kind === "dir" ? n.rel : parentOf(sel);
  }
  function show(n: TreeNode | null, x: number, y: number) { menu = { x, y, node: n }; queueMicrotask(() => menuEl?.querySelector<HTMLElement>('[role="menuitem"]')?.focus()); }
  function folderOf(n: TreeNode | null) { return n ? (n.kind === "dir" ? n.rel : parentOf(n.rel)) : ""; }
  function run(f: () => void) { f(); menu = null; }
  function key(e: KeyboardEvent) {
    const items = [...(menuEl?.querySelectorAll<HTMLElement>('[role="menuitem"]') ?? [])]; const i = items.indexOf(document.activeElement as HTMLElement);
    if (e.key === "ArrowDown") { e.preventDefault(); items[(i + 1) % items.length]?.focus(); } else if (e.key === "ArrowUp") { e.preventDefault(); items[(i - 1 + items.length) % items.length]?.focus(); }
    else if (e.key === "Escape") { e.preventDefault(); menu = null; }
  }
  function waehlen(rel: string): void { ui.selected = rel; void oeffneAusBaum(rel); }
</script>

<svelte:window onpointerdown={(e) => { if (menu && !menuEl?.contains(e.target as Node)) menu = null; }} />

<div class="h"><span>{t("tree-heading")}</span><span style="flex:1"></span>
  <Tooltip text={t("tree-filter-label")}><button type="button" class="ibtn sm" aria-label={t("tree-filter-label")} aria-pressed={showFilter} onclick={() => { showFilter = !showFilter; if (!showFilter) { filter = ""; nurAktive = false; } }}><Icon name="search" size={15} /></button></Tooltip>
  <Tooltip text={t("tree-neue-datei")}><button type="button" class="ibtn sm" aria-label={t("tree-neue-datei")} onclick={() => newFileIn(targetFolder())}><Icon name="plus" size={15} /></button></Tooltip>
  <Tooltip text={t("tree-neuer-ordner")}><button type="button" class="ibtn sm" aria-label={t("tree-neuer-ordner")} onclick={() => newDirIn(targetFolder())}><Icon name="newfolder" size={15} /></button></Tooltip>
  <Tooltip text={t("cmd-projekt_schliessen")}><button type="button" class="ibtn sm" aria-label={t("cmd-projekt_schliessen")} onclick={() => void runCommand("projekt_schliessen")}><Icon name="close" size={15} /></button></Tooltip>
<AreaButton area="seitenleiste" /></div>
{#if showFilter}<div style="padding:0 var(--s-2) var(--s-1)"><input class="fi" type="search" bind:value={filter} placeholder={t("tree-filter-label")} aria-label={t("tree-filter-label")} autocomplete="off" spellcheck="false" onkeydown={(e) => { if (e.key === "Escape") { filter = ""; showFilter = false; nurAktive = false; } }} />
  <div class="cbaktive"><Switch bind:checked={nurAktive} label={t("tree-nur-aktive")} data={{ "data-tree": "nur-aktive" }} /></div></div>{/if}
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="treebox" class:over={rootOver}
  use:dropTarget={() => ({ accept: (p) => p.kind === "tree", enter: () => (rootOver = true), leave: () => (rootOver = false), drop: (p) => { rootOver = false; const n = ui.project ? findNode(ui.project.tree, p.id) : null; if (n) void moveInto(n.rel, n.kind, ""); } })}
  oncontextmenu={(e) => { if (e.target === e.currentTarget) { e.preventDefault(); show(null, e.clientX, e.clientY); } }}>
  {#if ui.project}
    {#if shown.length}
      <FileTree nodes={shown} selected={ui.selected} onselect={waehlen} open={effOpen} stand={aktiv}
        oncontext={(n, x, y) => show(n, x, y)} onrename={(n) => renameAsk(n.rel, n.kind)} ondelete={(n) => { if (n.kind === "file") void deleteAsk(n.rel); }}
        onmove={(n, folder) => void moveInto(n.rel, n.kind, folder)} />
    {:else}<p style="padding:var(--s-2) var(--s-3);color:var(--faint)">{filter.trim() ? t("tree-filter-keine") : t("tree-empty")}</p>{/if}
  {/if}
</div>

{#if menu}
  {@const node = menu?.node ?? null}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div class="ctx" role="menu" tabindex="-1" aria-label={t("tree-menu")} bind:this={menuEl} oncontextmenu={(e) => { e.preventDefault(); e.stopPropagation(); }} use:platz={{ x: menu?.x ?? 0, y: menu?.y ?? 0 }} onkeydown={key}>
    {#if node?.kind === "file"}<button type="button" role="menuitem" onclick={() => run(() => void oeffneAusBaum(node!.rel))}>{t("tree-oeffnen")}</button>{/if}
    {#if node?.kind === "file" && featureOn("hex")}<button type="button" role="menuitem" data-tree-aktion="als-hex" onclick={() => run(() => { ui.selected = node!.rel; void openHex(node!.rel); })}>{t("cmd-hex_ansicht")}</button>{/if}
    <button type="button" role="menuitem" onclick={() => run(() => newFileIn(folderOf(node)))}>{t("tree-neue-datei")}</button>
    <button type="button" role="menuitem" onclick={() => run(() => newNoteIn(folderOf(node)))}>{t("tree-neue-notiz")}</button>
    <button type="button" role="menuitem" onclick={() => run(() => newDirIn(folderOf(node)))}>{t("tree-neuer-ordner")}</button>
    {#if node}
      <button type="button" role="menuitem" onclick={() => run(() => renameAsk(node!.rel, node!.kind))}>{t("tree-umbenennen")}</button>
      {#if node.kind === "file"}<button type="button" role="menuitem" onclick={() => run(() => void deleteAsk(node!.rel))}>{t("tree-loeschen")}</button>{/if}
      {#if node.kind === "file"}{@const grund = includeGrund(node.rel, true)}<button type="button" role="menuitem" aria-disabled={grund ? "true" : undefined} class:grau={!!grund} use:hinweis={grund ?? undefined} onclick={() => { if (!grund) run(() => alsInclude(node!.rel, true)); }}>{t("tree-als-include")}</button>{/if}
      {#if node.kind === "file" && loaderMedium(node.rel)}<button type="button" role="menuitem" data-tree-aktion="mit-loader" onclick={() => run(() => void openLoader(node!.rel))}>{t("tree-mit-loader")}</button>{/if}
      {#if node.kind === "file"}{@const stand = programmStand(node.rel, pj.root === ui.project?.root ? pj.info : null)}
        {#if stand === "new"}<button type="button" role="menuitem" data-tree-aktion="als-programm" onclick={() => run(() => void alsProgramm(node!.rel, false))}>{t("tree-als-programm")}</button>{/if}
        {#if stand === "new" || stand === "weitere"}<button type="button" role="menuitem" data-tree-aktion="als-start-programm" onclick={() => run(() => void alsProgramm(node!.rel, true))}>{t("tree-als-start-programm")}</button>{/if}
        {#if stand === "start"}<button type="button" role="menuitem" class="gesperrt" aria-disabled="true" data-tree-aktion="ist-start-programm" onclick={() => run(() => void alsProgramm(node!.rel, true))}>{t("tree-ist-start-programm")}</button>{/if}
      {/if}
      {#if node.kind === "file" && aktiv(node)}<button type="button" role="menuitem" data-tree-aktion="in-struktur" onclick={() => run(() => { ui.selected = node!.rel; void inStrukturZeigen(node!.rel); })}>{t("tree-in-struktur-zeigen")}</button>{/if}
      <button type="button" role="menuitem" onclick={() => run(() => void copyPath(node!.rel))}>{t("tree-pfad-kopieren")}</button>
      <button type="button" role="menuitem" onclick={() => run(() => void revealIn(node!.rel))}>{t("tree-im-ordner-zeigen")}</button>
    {:else}
      <button type="button" role="menuitem" onclick={() => run(collapseAll)}>{t("tree-alle-zuklappen")}</button>
      <button type="button" role="menuitem" onclick={() => run(() => void reloadTree())}>{t("tree-neu-einlesen")}</button>
      <button type="button" role="menuitem" onclick={() => run(() => void treeUndo())}>{t("tree-rueckgaengig")}</button>
    {/if}
  </div>
{/if}

<style>
  .treebox { flex: 1; min-height: 0; overflow: auto; border-radius: var(--r-ctl); }
  .treebox.over { box-shadow: inset 0 0 0 2px var(--accent); }
  .ctx { position: fixed; z-index: 1000; min-width: 200px; padding: var(--s-1); background: var(--card); border: 1px solid var(--line2); border-radius: var(--r-ctl); box-shadow: var(--shadow); display: flex; flex-direction: column; }
  .ctx button { text-align: left; padding: var(--s-2) var(--s-2); border: 0; border-radius: var(--r-sm); background: none; color: var(--text); font: inherit; font-size: var(--fs-3); cursor: pointer; }
  .ctx button.grau { color: var(--muted, var(--text)); opacity: .5; cursor: default; }
  .ctx button.gesperrt { color: var(--faint); cursor: default; }
  .ctx button.gesperrt:hover { background: none; }
  .ctx button:hover, .ctx button:focus-visible { background: var(--hover); outline: none; }
  :global(.tree .it.over) { box-shadow: inset 0 0 0 2px var(--accent); }
  .fi { width: 100%; height: 28px; padding: 0 8px; border-radius: var(--r-sm); border: 1px solid var(--line2); background: var(--raise); color: var(--text); font: inherit; font-size: var(--fs-2); }
  .cbaktive { padding-top: var(--s-2); font-size: var(--fs-2); color: var(--dim); }
  .fi:focus-visible { box-shadow: var(--focus); outline: none; }
  :global(.ibtn.sm) { width: 26px; height: 26px; }
</style>
