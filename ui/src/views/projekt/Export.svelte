<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Kasten from "../../lib/components/Kasten.svelte";
  import { runCommand } from "../../lib/commands";
  import { t } from "../../lib/i18n.svelte";
  // Export: als Paket sichern, Paket öffnen, Projekt kopieren. Der Export von Grafik, Zeichensätzen und Musik steht in den jeweiligen Editoren.
</script>

<div class="w" data-pj="export">
  <Kasten seite titel={t("paketui-karte-sichern")} data={{ "data-pj-karte": "paket" }}>
    <p class="dim">{t("paketui-karte-sichern-text")}</p>
    <div class="pjrow"><button type="button" class="btn pri" data-pj="paket-sichern" onclick={() => void runCommand("paket_sichern")}>{t("paketui-karte-sichern-knopf")}</button></div>
  </Kasten>
  <Kasten seite titel={t("paketui-karte-oeffnen")} data={{ "data-pj-karte": "oeffnen" }}>
    <p class="dim">{t("paketui-karte-oeffnen-text")}</p>
    <div class="pjrow"><button type="button" class="btn" data-pj="paket-oeffnen" onclick={() => void runCommand("paket_oeffnen")}>{t("paketui-karte-oeffnen-knopf")}</button></div>
  </Kasten>
  <Kasten seite titel={t("projekt-kopieren-titel")} data={{ "data-pj-karte": "kopieren" }}>
    <p class="dim">{t("projekt-kopieren-text")}</p>
    <div class="pjrow"><button type="button" class="btn" data-pj="kopieren-knopf" onclick={() => void runCommand("projekt_kopieren")}>{t("projekt-kopieren-knopf")}</button></div>
  </Kasten>
  <p class="dim" data-pj="export-hinweis">{t("projekt-export-text")}</p>
</div>

<style>
  .w { display: flex; flex-direction: column; gap: 12px; max-width: 980px; } .dim { color: var(--dim); font-size: var(--fs-2); margin: 0; }
</style>
