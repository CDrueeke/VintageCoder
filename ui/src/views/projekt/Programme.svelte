<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Tooltip from "../../lib/components/Tooltip.svelte";
  import { pj, setzeProjekt } from "../../lib/projekt.svelte";
  import { runCommand } from "../../lib/commands";
  import { ui } from "../../lib/state.svelte";
  import { t } from "../../lib/i18n.svelte";
  import type { TreeNode } from "../../lib/api";
  import Dateiwahl from "./Dateiwahl.svelte";
  // Karte „Weitere Programme“: alle Programme außer dem Start-Programm, in Baureihenfolge; fehlende stehen mit Wort und Farbe
  const i = $derived(pj.info);
  const weitere = $derived(i?.sources.filter((q) => q.file !== i.mainEffective) ?? []);
  const fehlt = (f: string) => i?.missing.includes(f) ?? false;
  const wahl = $derived.by(() => {
    const o: string[] = [];
    const lauf = (ns: TreeNode[]) => { for (const n of ns) { if (n.kind === "dir") lauf(n.children ?? []); else if (/\.(asm|s|bas|tur|sbas|lst)$/i.test(n.rel) && !n.rel.startsWith("build/") && !i?.sources.some((q) => q.file === n.rel)) o.push(n.rel); } };
    lauf(ui.project?.tree ?? []); return o;
  });
  const tausche = (a: number, b: number) => void setzeProjekt({ programSwap: { a: weitere[a]!.file, b: weitere[b]!.file } });
</script>

{#if i}
  <section class="pjc" data-pj-karte="programme" aria-label={t("projekt-weitere-programme")}>
    <h3>{t("projekt-weitere-programme")}</h3>
    {#if weitere.length}
      <p class="small dim">{t("projekt-weitere-programme-text")}</p>
      <div class="pjscroll"><table class="pjt">
        <thead><tr><th>{t("projekt-spalte-nr")}</th><th>{t("projekt-spalte-datei")}</th><th>{t("projekt-spalte-art")}</th><th></th></tr></thead>
        <tbody>
          {#each weitere as q, n (q.file)}
            <tr data-pj-quelle={q.file}>
              <td class="dim">{n + 1}</td>
              <td><button type="button" class="nm mono" class:bad={fehlt(q.file)} onclick={() => void runCommand(`file:${q.file}`)} title={t("projekt-datei-oeffnen")}>{q.file}</button>{#if fehlt(q.file)} <span class="bad mw">{t("projekt-fehlt")}</span>{/if}</td>
              <td>{q.kind === "basic" ? t("projekt-art-basic") : t("projekt-art-asm")}</td>
              <td class="act">
                <button type="button" class="btn sm" data-pj-start={q.file} disabled={fehlt(q.file)} onclick={() => void setzeProjekt({ main: q.file })}>{t("projekt-als-start")}</button>
                <Tooltip text={t("projekt-nach-oben", { f: q.file })}><button type="button" class="btn sm" data-pj-hoch={q.file} aria-label={t("projekt-nach-oben", { f: q.file })} disabled={n === 0} onclick={() => tausche(n, n - 1)}>↑</button></Tooltip>
                <Tooltip text={t("projekt-nach-unten", { f: q.file })}><button type="button" class="btn sm" data-pj-runter={q.file} aria-label={t("projekt-nach-unten", { f: q.file })} disabled={n === weitere.length - 1} onclick={() => tausche(n, n + 1)}>↓</button></Tooltip>
                <Tooltip text={t("projekt-quelle-entfernen", { f: q.file })}><button type="button" class="btn sm" data-pj-weg={q.file} aria-label={t("projekt-quelle-entfernen", { f: q.file })} onclick={() => void setzeProjekt({ fileRemove: q.file })}>✕</button></Tooltip>
              </td>
            </tr>
          {/each}
        </tbody>
      </table></div>
    {:else}<p class="small dim" data-pj="keine-programme">{t("projekt-keine-weiteren-programme")}</p>{/if}
    <div class="pjrow"><Dateiwahl id="programm" label={t("projekt-programm-hinzu")} files={wahl} onpick={(f) => setzeProjekt({ programAdd: f })} /></div>
  </section>
{/if}

<style>
  .nm { background: none; border: 0; color: var(--text); padding: 0; text-align: left; cursor: pointer; overflow-wrap: anywhere; } .nm:hover { text-decoration: underline; } .nm.bad { color: var(--err); }
  .mw { font-size: 11px; font-weight: 600; }
</style>
