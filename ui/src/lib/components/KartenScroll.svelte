<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import ColorGrid from "./ColorGrid.svelte";
  import Kasten from "./Kasten.svelte";
  import Segment from "./Segment.svelte";
  import Switch from "./Switch.svelte";
  import Zahlenfeld from "./Zahlenfeld.svelte";
  import { t } from "../i18n.svelte";
  import { ka, scrollSetzen } from "../karten.svelte";
  import type { KartenView } from "../api";
  // Einstellungen zum Scrollen (Dokument: stehen in der Bank-Datei). Konzept Scrollende Karten E1, E4, E7; für andere Systeme als den C64 nur Sichtfenster und Speichergrenze.
  let { v, feld }: { v: KartenView; feld: number } = $props();
  const s = $derived(v.scroll);
  const fenster = (i: 0 | 1, n: number) => { const w: [number, number] = [s.window[0], s.window[1]]; w[i] = Math.round(n); void scrollSetzen("window", w); };
</script>

<Kasten titel={t(s.library ? "karten-scroll-titel" : "karten-fenster")} art="dokument" tour={null}>
  <div class="kasten-inhalt" data-ka="scrollen">
    {#if s.library}
      <div class="rk-feld"><span class="rk-dim">{t("karten-scroll-richtung")}</span>
        <div class="umbruch" data-ka="richtung"><Segment small label={t("karten-scroll-richtung")} items={(["x", "y", "xy"] as const).map((d) => ({ id: d, label: t(`karten-scroll-${d}`) }))} value={s.dir} onselect={(d) => void scrollSetzen("dir", d)} /></div></div>
      <Switch checked={s.wrap} label={t("karten-scroll-rundum")} onchange={(on) => void scrollSetzen("wrap", on)} />
      <div class="rk-feld"><span class="rk-dim">{t("karten-scroll-farbe")}</span>
        <div class="umbruch" data-ka="farbart"><Segment small label={t("karten-scroll-farbe")} items={(["fest", "kachel"] as const).map((d) => ({ id: d, label: t(`karten-scroll-farbe-${d}`) }))} value={s.color} onselect={(d) => void scrollSetzen("color", d)} /></div></div>
      {#if s.color === "fest" && s.viewColor !== null}
        <p class="rk-text dim">{t("karten-scroll-fensterfarbe")}</p>
        <ColorGrid palette={v.palette} value={s.viewColor} label={t("karten-scroll-fensterfarbe")} onselect={(i) => void scrollSetzen("viewColor", i)} size={feld} />
        <Switch checked={ka.markieren} label={t("karten-scroll-markieren")} onchange={(on) => (ka.markieren = on)} />
      {/if}
    {:else}
      <p class="rk-text dim" data-ka="nur-c64">{t("karten-scroll-nur-c64")}</p>
    {/if}
    <div class="rk-feld"><span class="rk-dim">{t("karten-scroll-fenster")}</span>
      <div class="rk-reihe"><Zahlenfeld value={s.window[0]} min={1} max={s.screen[0]} label={t("karten-scroll-fenster-b")} breite={48} data={{ "data-ka": "fenster-b" }} onchange={(n) => fenster(0, n)} />×<Zahlenfeld value={s.window[1]} min={1} max={s.screen[1]} label={t("karten-scroll-fenster-h")} breite={48} data={{ "data-ka": "fenster-h" }} onchange={(n) => fenster(1, n)} /></div></div>
    <div class="rk-feld"><span class="rk-dim">{t("karten-scroll-grenze")}</span>
      <div class="rk-reihe"><Zahlenfeld value={Math.round(s.limit / 102.4) / 10} min={0} max={1024} label={t("karten-scroll-grenze")} breite={56} data={{ "data-ka": "grenze" }} onchange={(n) => void scrollSetzen("limit", Math.round(n * 1024))} /></div></div>
  </div>
</Kasten>

<style>
  .kasten-inhalt { display: flex; flex-direction: column; gap: var(--s-2); min-width: 0; }
  .umbruch :global(.seg) { flex-wrap: wrap; }
  .dim { color: var(--dim); } p { margin: 0; }
</style>
