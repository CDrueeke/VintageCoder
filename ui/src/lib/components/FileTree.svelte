<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { hinweis } from "../tip";
  import type { TreeNode } from "../api";
  import { t } from "../i18n.svelte";
  import Icon from "./Icon.svelte";
  import { dragSource, dropTarget } from "../dnd.svelte";
  import { findNode } from "../editor.svelte";
  import { ui } from "../state.svelte";
  import FileTree from "./FileTree.svelte";
  import type { AktivStand } from "../programme";
  // Dateibaum: role=tree, Pfeiltasten wechseln Zeilen, Rechts/Links klappen auf und zu, Eingabe öffnet, F2 benennt um, Entf löscht, Kontexttaste öffnet das Menü, Ziehen verschiebt in einen Ordner
  let { nodes, selected, onselect, depth = 0, open = $bindable({}), oncontext, onrename, ondelete, onmove, stand }: { nodes: TreeNode[]; selected: string | null; onselect: (rel: string) => void; depth?: number; open?: Record<string, boolean>;
    oncontext?: (n: TreeNode, x: number, y: number) => void; onrename?: (n: TreeNode) => void; ondelete?: (n: TreeNode) => void; onmove?: (from: TreeNode, folder: string) => void;
    /** Aktivzustand einer Quelldatei (Symbol, Marke, gedämpft); ohne Angabe nur die Art-Marke */ stand?: (n: TreeNode) => AktivStand | null } = $props();
  let over = $state<string | null>(null);
  // Symbol vor dem Namen und Textmarke rechts: der Zustand ist auch ohne Farbe lesbar
  const SYMBOL: Record<AktivStand, string> = { start: "★", prg: "▶", inc: "↳", off: "○" };
  const tipp = (st: AktivStand, rel: string) => t(st === "off" && !/\.(asm|s|bas|tur|sbas|lst)$/i.test(rel) ? "tree-tip-off-inc" : `tree-tip-${st}`);
  function key(e: KeyboardEvent, n: TreeNode) {
    const items = [...(e.currentTarget as HTMLElement).closest('[role="tree"]')!.querySelectorAll<HTMLElement>('[role="treeitem"]')];
    const i = items.indexOf(e.currentTarget as HTMLElement);
    if (e.key === "ArrowDown") { e.preventDefault(); items[i + 1]?.focus(); }
    else if (e.key === "ArrowUp") { e.preventDefault(); items[i - 1]?.focus(); }
    else if (e.key === "ArrowRight" && n.kind === "dir") { e.preventDefault(); if (!open[n.rel]) open[n.rel] = true; else items[i + 1]?.focus(); }
    else if (e.key === "ArrowLeft" && n.kind === "dir" && open[n.rel]) { e.preventDefault(); open[n.rel] = false; }
    else if (e.key === "Enter" || e.key === " ") { e.preventDefault(); act(n); }
    else if (e.key === "F2") { e.preventDefault(); onrename?.(n); }
    else if (e.key === "Delete" || (e.key === "Backspace" && e.metaKey)) { e.preventDefault(); ondelete?.(n); }
    else if (e.key === "ContextMenu" || (e.key === "F10" && e.shiftKey)) { e.preventDefault(); const r = (e.currentTarget as HTMLElement).getBoundingClientRect(); oncontext?.(n, r.left + 24, r.bottom); }
  }
  // Die Symbolspalte hält nur dort Platz frei, wo im selben Ordner eine Datei ein Symbol trägt; sonst nähme sie langen Namen die Art-Marke weg (dev#133)
  const mitStand = $derived(!!stand && nodes.some((n) => n.kind === "file" && !!stand(n)));
  function act(n: TreeNode) { if (n.kind === "dir") open[n.rel] = !open[n.rel]; else onselect(n.rel); }
</script>

<ul class={depth === 0 ? "tree" : ""} role={depth === 0 ? "tree" : "group"} aria-label={depth === 0 ? t("tree-label") : undefined}>
  {#each nodes as n (n.rel)}
    {@const st = n.kind === "file" ? (stand?.(n) ?? null) : null}
    <li role="none">
      <div class="it" role="treeitem" tabindex={n.rel === selected || (selected === null && depth === 0 && n === nodes[0]) ? 0 : -1} aria-level={depth + 1} aria-selected={n.rel === selected} aria-expanded={n.kind === "dir" ? !!open[n.rel] : undefined} style={`padding-left:${8 + depth * 16}px`} class:over={over === n.rel} data-rel={n.rel}
        use:dragSource={() => ({ kind: "tree", id: n.rel, label: n.name, onend: () => { over = null; } })}
        use:dropTarget={() => ({ accept: (p) => p.kind === "tree" && n.kind === "dir" && p.id !== n.rel && !n.rel.startsWith(p.id + "/"), enter: () => { over = n.rel; }, leave: () => { if (over === n.rel) over = null; }, drop: (p) => { const d = findNode(ui.project?.tree ?? [], p.id); over = null; if (d) onmove?.(d, n.rel); } })}
        oncontextmenu={(e) => { e.preventDefault(); oncontext?.(n, e.clientX, e.clientY); }} onclick={() => act(n)} onkeydown={(e) => key(e, n)}>
        {#if n.kind === "dir"}<Icon name={open[n.rel] ? "chevd" : "chevr"} size={14} /><Icon name="folder" size={15} />{:else}<span class="lee" aria-hidden="true"></span><Icon name="file" size={15} />{/if}
        {#if st}<span class="st" aria-hidden="true">{SYMBOL[st]}</span>{:else if mitStand && n.kind === "file"}<span class="st" aria-hidden="true"></span>{/if}<span class:aus={st === "off"}>{n.name}</span>{#if st}<span class="tag akt {st}" data-aktiv={st} use:hinweis={tipp(st, n.rel)}>{t(`tree-marke-${st}`)}</span>{:else if n.mark === "turbo-disk"}<span class="tag mark" use:hinweis={t("turboui-marke-hinweis")} data-mark="turbo-disk">{t("turboui-marke-diskette")}</span>{:else if n.tag}<span class="tag">{n.tag}</span>{/if}
      </div>
      {#if n.kind === "dir" && open[n.rel] && n.children}<FileTree nodes={n.children} {selected} {onselect} depth={depth + 1} bind:open {oncontext} {onrename} {ondelete} {onmove} {stand} />{/if}
    </li>
  {/each}
</ul>

<style>
  /* Aktivzustand der Quelldateien (DESIGN.md §11.8): Symbol vor dem Namen, Textmarke rechts; ohne Farbe lesbar (Rand durchgezogen, gestrichelt, gepunktet) */
  /* Platz des Aufklappzeichens vor Dateien: schrumpft bei langen Namen nicht, sonst geht die Einrückung verloren (dev#133) */
  :global(.tree .it .lee) { width: 14px; flex: none; }
  :global(.tree .it .st) { width: 12px; flex: none; text-align: center; font-size: var(--fs-1); color: var(--dim); }
  :global(.tree .it .aus) { color: var(--faint); }
  :global(.tree .it .tag.akt) { padding: 0 var(--s-1); border-radius: var(--r-sm); border: 1px solid var(--line2); color: var(--dim); letter-spacing: .04em; }
  :global(.tree .it .tag.akt.start) { color: var(--accent); border-color: var(--accent); background: var(--accentbg); }
  :global(.tree .it .tag.akt.prg) { color: var(--text); }
  :global(.tree .it .tag.akt.inc) { border-style: dashed; }
  :global(.tree .it .tag.akt.off) { color: var(--faint); border-style: dotted; }
</style>
