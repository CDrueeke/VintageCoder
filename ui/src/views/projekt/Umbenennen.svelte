<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Dialog from "../../lib/components/Dialog.svelte";
  import { umb, umbenennenAntwort } from "../../lib/umbenennen.svelte";
  import { t } from "../../lib/i18n.svelte";
  // Rückfrage vor dem Umbenennen: nennt, was sich am Ordner und an der Projektdatei ändert. Abbrechen ist die Vorgabe.
  let abbrechen = $state<HTMLButtonElement | null>(null);
  $effect(() => { if (!umb.open && umb.pending) umbenennenAntwort(false); });
  $effect(() => { if (umb.open && abbrechen) { const b = abbrechen; setTimeout(() => b.focus(), 0); } });
</script>

<Dialog bind:open={umb.open} title={t("projekt-umbenennen-titel", { name: umb.plan?.name ?? "" })}>
  {#snippet children()}
    {#if umb.plan}
      <div class="u" data-pj="umbenennen">
        <p>{t("projekt-umbenennen-text")}</p>
        <dl>
          {#if umb.plan.oldDir !== umb.plan.newDir}<dt>{t("projekt-umbenennen-ordner")}</dt><dd class="mono">{umb.plan.oldDir} → {umb.plan.newDir}</dd>{/if}
          {#if umb.plan.oldFile !== umb.plan.newFile}<dt>{t("projekt-umbenennen-datei")}</dt><dd class="mono">{umb.plan.oldFile} → {umb.plan.newFile}</dd>{/if}
        </dl>
        <p class="dim">{t("projekt-umbenennen-nie")}</p>
      </div>
    {/if}
  {/snippet}
  {#snippet footer()}
    <button type="button" class="btn" bind:this={abbrechen} data-pj="umbenennen-abbrechen" onclick={() => umbenennenAntwort(false)}>{t("projekt-abbrechen")}</button>
    <button type="button" class="btn pri" data-pj="umbenennen-ok" onclick={() => umbenennenAntwort(true)}>{t("projekt-umbenennen-knopf")}</button>
  {/snippet}
</Dialog>

<style>
  .u { display: flex; flex-direction: column; gap: var(--s-2); max-width: 500px; font-size: var(--fs-3); } p { margin: 0; } .dim { color: var(--dim); font-size: var(--fs-2); }
  dl { display: grid; grid-template-columns: max-content 1fr; gap: 4px var(--s-3); margin: 0; } dt { color: var(--dim); } dd { margin: 0; overflow-wrap: anywhere; }
</style>
