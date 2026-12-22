<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  // Ruhige Hinweiszeile beim ersten Mal (DESIGN.md §11.19): kein Dialog, kein Fokus; nie neben dem Willkommensfenster.
  import { t } from "../i18n.svelte";
  import { hinweisNein, hinweisSichtbar, hinweisSpaeter, tourStarten } from "../tour/tour.svelte";
</script>

{#if hinweisSichtbar()}
  <div class="th" role="note" data-tour-hinweis>
    <p><b>{t("tour-hinweis-frage")}</b> <span>{t("tour-hinweis-text", { dauer: t("tour-schnell-dauer") })}</span></p>
    <div class="bt">
      <button type="button" class="btn pri" data-tour-hinweis-knopf="start" onclick={() => void tourStarten("schnell")}>{t("tour-hinweis-start")}</button>
      <button type="button" class="btn" data-tour-hinweis-knopf="spaeter" onclick={() => void hinweisSpaeter()}>{t("tour-hinweis-spaeter")}</button>
      <button type="button" class="btn" data-tour-hinweis-knopf="weg" onclick={() => void hinweisNein()}>{t("tour-hinweis-nein")}</button>
    </div>
  </div>
{/if}

<style>
  .th { /* design-ok: Hinweisband der Tour, DESIGN 11.30 */ display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 16px; padding: var(--s-2) var(--s-3); background: var(--accentbg); border: 1px solid var(--line2); border-radius: var(--r-card); }
  p { margin: 0; font-size: var(--fs-3); min-width: 0; } span { color: var(--dim); }
  .bt { display: flex; flex-wrap: wrap; gap: var(--s-1); }
</style>
