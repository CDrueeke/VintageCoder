<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { pj, setzeProjekt } from "../../lib/projekt.svelte";
  import { revealIn } from "../../lib/editor.svelte";
  import { tb } from "../../lib/turbo.svelte";
  import { t } from "../../lib/i18n.svelte";
  import type { DiskInfo } from "../../lib/api";
  import Diskliste from "./Diskliste.svelte";
  import TurboCard from "../../lib/components/TurboCard.svelte";
  import { groesse, uhr } from "../../lib/projektfmt";
  // Ausgabe: die erzeugten Dateien (mit „Im Ordner zeigen“) und die Diskette, die beim Bauen geschrieben wird; bei Turbo-BASIC-XL-Projekten die Turbo-Karte
  const i = $derived(pj.info);
  const diskFormate = ["d64", "d71", "d81", "atr"];
  const dateien = $derived(i?.outputs.filter((o) => o.kind !== "disk") ?? []);
  const abbilder = $derived(i?.outputs.filter((o) => o.kind === "disk") ?? []);
  const erstesProgramm = $derived(dateien.find((o) => o.kind === "program")?.file);
  const art = (k: string) => t(k === "program" ? "projekt-art-programm" : k === "listing" ? "projekt-art-listing" : k === "symbols" ? "projekt-art-symbole" : "projekt-art-abbild");
  const disketten = $derived(i?.disk ? [i.disk, ...i.disks] : []);
  // gezeigte Diskette (Reiter je Diskette); nach Entfernen die letzte vorhandene
  let wahl = $state(0);
  const nr = $derived(Math.max(0, Math.min(wahl, disketten.length - 1)));
  const d = $derived(disketten[nr]);
  const reiterName = (x: DiskInfo) => x.name || (x.output.split("/").pop() ?? "").replace(/\.[^.]*$/, "");
  async function hinzu() { const n = disketten.length; if (await setzeProjekt({ diskNr: n, disk: {} })) wahl = n; }
  async function alsStart() { if (await setzeProjekt({ diskStart: nr })) wahl = 0; }
  function pfeil(e: KeyboardEvent) {
    const w = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
    if (!w) return;
    e.preventDefault(); wahl = (nr + w + disketten.length) % disketten.length;
    (e.currentTarget as HTMLElement).parentElement?.querySelectorAll<HTMLElement>("[role=tab]")[wahl]?.focus();
  }
</script>

{#if i}
  <div class="a" data-pj="ausgabe">
    <section class="pjc" data-pj-karte="dateien" aria-label={t("projekt-erzeugte-dateien")}>
      <h3>{t("projekt-erzeugte-dateien")}</h3>
      {#if i.outputs.length}
        <div class="pjscroll"><table class="pjt">
          <thead><tr><th>{t("projekt-spalte-art")}</th><th>{t("projekt-spalte-datei")}</th><th class="num">{t("projekt-spalte-groesse")}</th><th class="num">{t("projekt-spalte-zeit")}</th><th></th></tr></thead>
          <tbody>
            {#each [...dateien, ...abbilder] as o (o.file)}
              <tr data-pj-ausgabe={o.file}><td>{art(o.kind)}</td><td class="mono">{o.file}</td><td class="num">{groesse(o.size)}</td><td class="num">{uhr(o.time, true)}</td>
                <td class="act">{#if o.file === erstesProgramm || o.kind === "disk"}<button type="button" class="btn sm" data-pj-zeigen={o.file} onclick={() => void revealIn(o.file)}>{t("projekt-im-ordner-zeigen")}</button>{/if}</td></tr>
            {/each}
          </tbody>
        </table></div>
      {:else}<p class="dim" data-pj="keine-dateien">{t("projekt-noch-nicht-gebaut")}</p>{/if}
    </section>
    <section class="pjc" data-pj-karte="diskette" aria-label={t("projekt-diskette")}>
      <h3>{t("projekt-diskette")}</h3>
      {#if d}
        <div class="leiste">
          <div class="reiter" role="tablist" aria-label={t("projekt-diskette")}>
            {#each disketten as x, n (n)}
              <button type="button" role="tab" class="tab" class:an={n === nr} aria-selected={n === nr} tabindex={n === nr ? 0 : -1} data-pj-reiter={n + 1} onclick={() => (wahl = n)} onkeydown={pfeil}>
                {#if x.problem}<span class="bad" aria-label={t("projekt-disk-hat-problem")}>▲</span>{/if}<strong>{reiterName(x)}</strong><span class="dim">{x.format.toUpperCase()}</span>{#if n === 0}<span class="marke">{t("projekt-diskette-start")}</span>{/if}
              </button>
            {/each}
          </div>
          <button type="button" class="btn sm" data-pj="diskette-hinzu" onclick={() => void hinzu()}>{t("projekt-diskette-hinzu")}</button>
        </div>
        {#key nr}
          <div class="disk" role="tabpanel" data-pj-disk={nr + 1}>
            {#if d.problem}<p class="meldung" role="alert" data-pj="disk-problem"><strong>▲ {d.problem}</strong> {t("projekt-disk-nicht-geschrieben")}</p>{/if}
            <div class="pjrow kopf">
              <label class="pjfld"><span class="l">{t("projekt-abbild-format")}</span><select class="pjin" data-pj="abbild-format" value={d.format} onchange={(e) => void setzeProjekt({ diskNr: nr, disk: { format: e.currentTarget.value } })}>{#each diskFormate as f (f)}<option value={f}>{f.toUpperCase()}</option>{/each}</select></label>
              <label class="pjfld"><span class="l">{t("projekt-abbild-name")}</span><input class="pjin mono" data-pj="abbild-name" value={d.name} onchange={(e) => void setzeProjekt({ diskNr: nr, disk: { name: e.currentTarget.value } })} /></label>
              <label class="pjfld ziel"><span class="l">{t("projekt-abbilddatei")}</span><input class="pjin mono" data-pj="abbild-datei" value={d.output} spellcheck="false" onchange={(e) => void setzeProjekt({ diskNr: nr, disk: { file: e.currentTarget.value } })} /></label>
              {#if nr > 0}<label class="pjfld"><span class="l">{t("projekt-disk-beim-start")}</span><select class="pjin" data-pj="disk-laufwerk" value={String(d.drive)} onchange={(e) => void setzeProjekt({ diskNr: nr, disk: { drive: Number(e.currentTarget.value) } })}>
                <option value="0">{t("projekt-disk-nicht-einlegen")}</option>{#each [9, 10, 11] as n (n)}<option value={String(n)}>{d.format === "atr" ? `D${n - 7}:` : t("projekt-disk-laufwerk", { n })}</option>{/each}</select></label>{/if}
              <span class="sp"></span>
              {#if nr > 0}<button type="button" class="btn" data-pj="diskette-start" onclick={() => void alsStart()}>{t("projekt-als-startdiskette")}</button>{/if}
              <button type="button" class="btn" data-pj="abbild-weg" onclick={() => void setzeProjekt({ diskNr: nr, disk: null })}>{t("projekt-abbild-weg")}</button>
            </div>
            {#if nr > 0 && d.drive}<p class="small dim" data-pj="disk-laufwerk-hinweis">{t(d.format === "atr" ? "projekt-disk-laufwerk-hinweis-atari" : "projekt-disk-laufwerk-hinweis")}</p>{/if}
            <div class="pjrow beleg" data-pj="belegung">
              <span class="dim">{t("projekt-belegung")}</span>
              {#if d.used !== null}
                <span class="balken" role="meter" aria-valuemin="0" aria-valuemax={d.total} aria-valuenow={d.used} aria-label={t("projekt-belegung")}><span style={`width:${d.total ? Math.min(100, (100 * d.used) / d.total) : 0}%`}></span></span>
                <span class="dim">{t(d.format === "atr" ? "projekt-belegt-sektoren" : "projekt-belegt-bloecke", { n: d.used, m: d.total })}</span>
              {:else}<span class="dim">–</span>{/if}
            </div>
            <Diskliste {d} {nr} namen={disketten.map(reiterName)} />
          </div>
        {/key}
      {:else}
        <p class="dim" data-pj="abbild-aus">{t("projekt-abbild-aus")}</p>
        <div class="pjrow">{#each diskFormate as f (f)}<button type="button" class="btn sm" data-pj="abbild-neu" data-f={f} onclick={() => void setzeProjekt({ disk: { format: f } })}>{t("projekt-abbild-neu", { f: f.toUpperCase() })}</button>{/each}</div>
      {/if}
    </section>
    {#if tb.state?.turbo}<TurboCard />{/if}
  </div>
{/if}

<style>
  .a { display: flex; flex-direction: column; gap: 12px; max-width: 1040px; }
  .kopf { align-items: flex-end; } .sp { flex: 1; } .ziel { flex: 1 1 220px; max-width: 360px; }
  .disk { display: flex; flex-direction: column; gap: 10px; }
  .leiste { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; padding-bottom: 10px; border-bottom: 1px solid var(--line2); }
  .reiter { display: flex; flex-wrap: wrap; gap: 8px; }
  .tab { display: inline-flex; align-items: center; gap: 8px; padding: 6px 12px; border-radius: 8px; border: 1px solid var(--line2); background: transparent; color: inherit; font: inherit; font-size: 12.5px; cursor: pointer; }
  .tab.an { border-color: var(--accent); }
  .marke { font-size: 11px; padding: 1px 7px; border-radius: 5px; border: 1px solid var(--line2); color: var(--accent); }
  .meldung { border: 1px solid var(--err); border-radius: 8px; padding: 9px 12px; } .meldung strong, .tab .bad { color: var(--err); }
  .balken { width: 260px; max-width: 40%; height: 6px; border-radius: 3px; background: var(--line2); overflow: hidden; } .balken > span { display: block; height: 100%; background: var(--accent); }
  :global(.tcard) { position: static; }
</style>
