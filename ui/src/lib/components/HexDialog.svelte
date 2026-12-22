<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Ankreuzfeld from "./Ankreuzfeld.svelte";
  import Dialog from "./Dialog.svelte";
  import { t } from "../i18n.svelte";
  import { hx, hexUebernehmen } from "../hexv.svelte";
  // „Hex-Vorschläge“: je Zeile ein Haken; ohne Haken ändert sich nichts
  const n = $derived(hx.wahl.filter(Boolean).length);
</script>

{#if hx.offen}
  <Dialog bind:open={hx.offen} title={t("hexdlg-basic-hex-vorschlaege-fuer-adressen")} wide>
    {#snippet children()}
      <div class="f" data-hx="dialog">
        <p class="h">{t("hexdlg-dezimaladressen-bekannter-register-als-hex-schreiben")}</p>
        <div class="liste">
          {#each hx.liste as v, i (i)}
            <div class="z" data-hx="row"><Ankreuzfeld bind:checked={hx.wahl[i]} label={t("hexdlg-zeile-p1", { p1: v.line + 1 })} data={{ "data-hx": "haken" }} /><span class="mono um">{v.from} → {v.to}</span><span class="mono src">{v.source}</span></div>
          {/each}
        </div>
        <div class="kn"><button type="button" class="btn" data-hx="all" onclick={() => (hx.wahl = hx.liste.map(() => true))}>{t("hexdlg-alle")}</button><button type="button" class="btn" onclick={() => (hx.wahl = hx.liste.map(() => false))}>{t("hexdlg-keine")}</button></div>
        <p class="h">{t("hexdlg-rechenausdruecke-data-zeilen-und-zeichenketten-kommen")}</p>
        {#if hx.fehler}<p class="h bad" role="alert">{hx.fehler}</p>{/if}
      </div>
    {/snippet}
    {#snippet footer()}
      <button type="button" class="btn" onclick={() => (hx.offen = false)}>{t("dialog-abbrechen")}</button>
      <button type="button" class="btn pri" data-hx="ok" disabled={!n} onclick={() => void hexUebernehmen()}>{t("hexdlg-n-uebernehmen", { n })}</button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .f { display: flex; flex-direction: column; gap: var(--s-2); min-width: min(620px, 100%); } .h { margin: 0; font-size: var(--fs-2); color: var(--dim); } .bad { color: var(--err); }
  .liste { max-height: 280px; overflow: auto; display: flex; flex-direction: column; gap: 4px; padding: var(--s-1); }
  .z { display: grid; grid-template-columns: 112px 150px 1fr; gap: var(--s-2); align-items: center; font-size: var(--fs-2); }
  .um { white-space: nowrap; } .src { color: var(--dim); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; } .kn { display: flex; gap: 8px; }
</style>
