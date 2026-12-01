<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Dialog from "./Dialog.svelte";
  import { t } from "../i18n.svelte";
  import { wz, willkommenSpaeter, wizFragen, wizStarten } from "../wiz.svelte";
  // Willkommensfenster (Popup): erscheint bei jedem Start, bis die Einrichtung einmal bis zur Übernahme durchlief oder „Nicht mehr fragen“ gewählt wurde.
  // Esc, Schließen und „Später“ blenden es nur bis zum nächsten Start aus; die Logik (Zustand in `wizard.json`) liegt im Kern.
  let open = $state(false);
  $effect(() => { open = wz.popup; });
  $effect(() => { if (!open && wz.popup) willkommenSpaeter(); });   // Esc/Schließen = „Später“
  async function einrichten() { willkommenSpaeter(); await wizStarten("quick"); }
  async function nichtMehr() { await wizFragen("never"); }
</script>

<Dialog bind:open title={t("startui-willkommen")}>
  {#if open}<div data-start="welcome-card">
    <p>{t("startui-willkommen-text")}</p>
    <p class="small dim">{t("startui-willkommen-nie-hinweis")}</p>
  </div>{/if}
  {#snippet footer()}
    {#if open}<button type="button" class="btn sm" data-start="welcome-never" onclick={() => void nichtMehr()}>{t("startui-willkommen-nie")}</button>
    <button type="button" class="btn sm" data-start="welcome-later" onclick={willkommenSpaeter}>{t("startui-willkommen-spaeter")}</button>
    <button type="button" class="btn pri sm" data-start="welcome-setup" onclick={() => void einrichten()}>{t("startui-willkommen-einrichten")}</button>{/if}
  {/snippet}
</Dialog>
