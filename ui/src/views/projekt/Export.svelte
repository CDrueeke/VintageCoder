<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { runCommand } from "../../lib/commands";
  import { t } from "../../lib/i18n.svelte";
  // Export: als Paket sichern, Paket öffnen, Projekt kopieren. Der Export von Grafik, Zeichensätzen und Musik steht in den jeweiligen Editoren.
</script>

<div class="w" data-pj="export">
  <section class="pjc" data-pj-karte="paket" aria-label={t("paketui-karte-sichern")}>
    <h3>{t("paketui-karte-sichern")}</h3>
    <p class="dim">{t("paketui-karte-sichern-text")}</p>
    <div class="pjrow"><button type="button" class="btn pri" data-pj="paket-sichern" onclick={() => void runCommand("paket_sichern")}>{t("paketui-karte-sichern-knopf")}</button></div>
  </section>
  <section class="pjc" data-pj-karte="oeffnen" aria-label={t("paketui-karte-oeffnen")}>
    <h3>{t("paketui-karte-oeffnen")}</h3>
    <p class="dim">{t("paketui-karte-oeffnen-text")}</p>
    <div class="pjrow"><button type="button" class="btn" data-pj="paket-oeffnen" onclick={() => void runCommand("paket_oeffnen")}>{t("paketui-karte-oeffnen-knopf")}</button></div>
  </section>
  <section class="pjc" data-pj-karte="kopieren" aria-label={t("projekt-kopieren-titel")}>
    <h3>{t("projekt-kopieren-titel")}</h3>
    <p class="dim">{t("projekt-kopieren-text")}</p>
    <div class="pjrow"><button type="button" class="btn" data-pj="kopieren-knopf" onclick={() => void runCommand("projekt_kopieren")}>{t("projekt-kopieren-knopf")}</button></div>
  </section>
  <p class="dim" data-pj="export-hinweis">{t("projekt-export-text")}</p>
</div>

<style>
  .w { display: flex; flex-direction: column; gap: 12px; max-width: 980px; } .dim { color: var(--dim); font-size: 12.5px; margin: 0; }
</style>
