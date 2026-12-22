<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { dbg, dq, hex, punktHinzu, punktWeg, zeitlupe } from "../debug.svelte";
  import { t } from "../i18n.svelte";
  // Disassembly des Debuggers (Konzept E1): Adresse, Bytes, Befehl, Zeile und Takte; ab dem Halt. Die Zeilen der gewählten Quelltextzeile sind mitmarkiert (ein Klick wählt die Zeile links),
  // das Aussehen folgt der Quelltext-Ansicht. `schmal` blendet Bytes und Takte aus (Platz neben dem Quelltext).
  let { ohne = false, schmal = false }: { ohne?: boolean; schmal?: boolean } = $props();
  const s = $derived(dbg.s);
  const halt = $derived(!!s && !s.running && !!s.haveRegs);
  // Zeitlupe (dev#158): ab der Stichprobe des PC; die erste Zeile trägt die hohle Marke (gestrichelt), kein Halt
  const zl = $derived(zeitlupe());
  const zeilen = $derived(halt ? (s?.disasm ?? []) : (zl?.disasm ?? []));
  const marke = $derived(halt ? s?.regs?.pc : zl?.pc);
  const bytes = (b: number[]) => b.map((x) => hex(x, 2)).join(" ");
  /** Mnemonic und Rest des Befehls; mit „Namen“ steht im Operanden der Name statt der Zahl */
  const befehl = (l: { text: string; named?: string | null }): [string, string] => { const x = dq.namen && l.named ? l.named : l.text; const i = x.indexOf(" "); return i < 0 ? [x, ""] : [x.slice(0, i), x.slice(i)]; };
  const gewaehlt = $derived(dq.fokus);
  let liste: HTMLDivElement | undefined = $state();
  $effect(() => {
    const pc = marke; void zeilen.length; if (pc === undefined || !liste) return;
    queueMicrotask(() => {
      const el = liste?.querySelector<HTMLElement>(`[data-a='${pc}']`); if (!el || !liste) return;
      const r = el.getBoundingClientRect(), l = liste.getBoundingClientRect();
      if (r.top < l.top + 24 || r.bottom > l.bottom - 24) liste.scrollTop += r.top - l.top - (l.height - r.height) / 2;
    });
  });
</script>

<div class="dis" class:aus={ohne} class:schmal data-dbg="disasm" role="list" aria-label={t("dbgui-disasm")} bind:this={liste}>
  {#if ohne}<p class="dim small pad">{t("dbgui-disasm")}: {t("dbgui-nicht-verfuegbar")}</p>{:else if !halt && !zl}<p class="dim small pad">{s?.running ? t("dbgui-laeuft-hinweis") : t("dbgui-status-wartet")}</p>{/if}
  {#each zeilen as l (l.addr)}
    {#if l.label}<div class="lab mono" role="listitem">{l.label}:</div>{/if}
    <div class="dz mono" class:cur={halt && l.addr === s?.regs?.pc} class:zeit={!halt && l.addr === zl?.pc} data-zeit={!halt && l.addr === zl?.pc ? "" : undefined} class:ill={l.illegal} class:sel={!!gewaehlt && l.line?.file === gewaehlt.file && l.line.line === gewaehlt.line && l.addr !== marke} role="listitem" data-dbg="row" data-a={l.addr}>
      <button type="button" class="bp" class:an={l.bp} aria-pressed={l.bp} aria-label={t("dbgui-haltepunkt-bei", { a: hex(l.addr, 4) })} data-dbg="bp"
        onclick={() => void (l.bp ? punktWeg(s?.points?.find((p) => p.kind === "exec" && p.start === l.addr)?.id ?? 0) : punktHinzu({ pkind: "exec", start: `$${hex(l.addr, 4)}` }))}></button>
      <button type="button" class="wahl" data-dbg="dwahl" aria-label={l.line ? t("dbgui-zeile-waehlen", { n: l.line.line }) : t("dbgui-haltepunkt-bei", { a: hex(l.addr, 4) })} onclick={() => { if (l.line) dq.fokus = { file: l.line.file, line: l.line.line }; }}>
        <span class="ad">{hex(l.addr, 4)}</span>{#if !schmal}<span class="by dim">{bytes(l.bytes)}</span>{/if}<span class="tx" data-dbg="dtext"><span class="tok-mnemonic">{befehl(l)[0]}</span>{befehl(l)[1]}</span>
        <span class="zl dim">{l.line ? l.line.line : ""}</span>{#if !schmal}<span class="cy dim">{l.cycles ? `${l.cycles}${l.extra ? "+" : ""}` : ""}</span>{/if}
      </button>
    </div>
  {/each}
</div>

<style>
  .dis { flex: 1; min-width: 0; min-height: 0; background: var(--codebg); border: 1px solid var(--line); border-radius: var(--r-card); padding: var(--s-1) 0; overflow: auto; }
  .dis.aus { flex: 0; }
  .small { font-size: var(--fs-2); margin: 0; } .dim { color: var(--dim); } .pad { padding: var(--s-3); }
  .dz { display: grid; grid-template-columns: 22px minmax(0, 1fr); align-items: center; height: 22px; font-size: var(--fs-3); border-left: 3px solid transparent; }
  .dz.zeit { outline: 1px dashed var(--accent); outline-offset: -1px; }   /* Zeitlupe: hohl und gestrichelt, kein Halt */
  .dz.cur { background: var(--accentbg); border-left-color: var(--accent); } .dz.sel { background: var(--hover); border-left-color: var(--line2); } .dz.ill .tx { color: var(--err); }
  .wahl { display: grid; grid-template-columns: 44px auto minmax(0, 1fr) 32px auto; gap: var(--s-2); align-items: center; text-align: left; background: none; border: 0; padding: 0 var(--s-2) 0 0; color: var(--text); font: inherit; height: 100%; min-width: 0; cursor: default; }
  .schmal .wahl { grid-template-columns: 44px minmax(0, 1fr) 32px; }
  .by { white-space: pre; } .tx { white-space: pre; overflow: hidden; text-overflow: ellipsis; } .zl, .cy { text-align: right; font-size: var(--fs-2); }
  .lab { color: var(--accent2); font-weight: 700; margin: var(--s-2) 0 0 28px; font-size: var(--fs-2); }
  .bp { width: 12px; height: 12px; border-radius: 50%; border: 1px solid transparent; background: transparent; padding: 0; margin: 0 auto; }
  .dz:hover .bp { border-color: var(--line2); } .bp.an { background: var(--mk-bp); border-color: var(--mk-bp); }
  .bp:focus-visible, .wahl:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
</style>
