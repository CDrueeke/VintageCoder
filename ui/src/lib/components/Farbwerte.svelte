<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { hinweis } from "../tip";
  import type { PixelView } from "../api";
  import { setValue } from "../sprite.svelte";
  import { t } from "../i18n.svelte";
  // Zeichenfarbe (Kasten „Werkzeug“): die Farbwerte des Bildes als Auswahlgruppe, Nummer = Kürzel auf der Zeichenfläche
  let { view }: { view: PixelView } = $props();
</script>

<div class="vals" role="radiogroup" aria-label={t("sprite-kurz-wert")}>
  {#each view.values as w (w.v)}
    <button type="button" class="val" class:on={w.v === view.pv} role="radio" aria-checked={w.v === view.pv} data-val={w.v} use:hinweis={w.name} onclick={() => void setValue(w.v)}>
      <span class="wsw" class:tr={!w.color} style={w.color ? `background:${w.color}` : ""}></span><span class="k mono">{w.v + 1}</span><span class="vn">{(w.name || t("sprite-wert", { n: w.v + 1 })).split(" (")[0]}</span></button>
  {/each}
</div>

<style>
  .vals { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--s-1); }
  .val { display: flex; align-items: center; gap: var(--s-1); min-height: var(--h-ctl); padding: 0 var(--s-2); border-radius: var(--r-ctl); background: var(--card); border: 1px solid var(--line2); color: var(--text); font-size: var(--fs-2); text-align: left; min-width: 0; }
  .val.on { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent); }
  .wsw { width: 16px; height: 16px; border-radius: var(--s-1); border: 1px solid var(--swborder); flex: none; } .wsw.tr { background: repeating-conic-gradient(var(--check1) 0 25%, var(--check2) 0 50%) 0 0 / 8px 8px; }
  .k { color: var(--dim); } .vn { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>
