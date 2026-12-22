<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  // An der Stelle des Dokumentenfelds, wenn alle Text-Reiter im Code-Fenster stehen (DESIGN.md 11.25, Variante für Code; dev#116, E3a)
  import Icon from "./Icon.svelte";
  import { fensterZeigen } from "../fenster-haupt.svelte";
  import { tf, fragenAnderes } from "../textfenster.svelte";
  import { t } from "../i18n.svelte";
</script>

<div class="geloest" data-testid="geloest" data-art="code">
  <Icon name="popout" size={28} />
  <h2>{t("code-fenster-leer-titel", { n: tf.fremd.length })}</h2>
  <p>{t("code-fenster-leer-text")}</p>
  <div class="reihe">
    <button type="button" class="btn pri" data-geloest="zeigen" onclick={() => void fensterZeigen("code")}>{t("fenster-geloest-zeigen")}</button>
    <button type="button" class="btn" data-geloest="zurueck" onclick={() => void fragenAnderes("alle-abgeben")}>{t("code-fenster-alle-holen")}</button>
  </div>
</div>

<style>
  .geloest { flex: 1; min-height: 0; overflow: auto; display: flex; flex-direction: column; align-items: center; justify-content: safe center; gap: var(--s-2); color: var(--dim); text-align: center; padding: var(--s-4); }
  h2 { color: var(--text); font-size: var(--fs-5); }
  p { max-width: 420px; }
  .reihe { display: flex; gap: var(--s-2); flex-wrap: wrap; justify-content: center; }
</style>
