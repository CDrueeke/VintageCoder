<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  // Kasten „Touren“ auf der Startseite und in der Hilfe (DESIGN.md §5 und §11.19): die Schnellübersicht, eine unterbrochene Tour zum Fortsetzen,
  // „Neu in …“ (nur wenn es Ungesehenes gibt) und darunter die Bereiche als kleine Knöpfe.
  import Icon from "./Icon.svelte";
  import Kasten from "./Kasten.svelte";
  import Tooltip from "./Tooltip.svelte";
  import { t } from "../i18n.svelte";
  import { KAPITEL, fortsetzenBei, merken, neueVersion, stand, stationen, tour, tourName, tourStarten, unterbrochen } from "../tour/tour.svelte";

  const bei = $derived(fortsetzenBei("schnell"));
  const fertig = $derived((n: string) => !!stand.daten?.fertig.includes(n));
  const lage = $derived(bei ? t("tour-kasten-fortsetzen-bei", { n: bei, von: stationen("schnell").length }) : fertig("schnell") ? t("tour-kasten-fertig") : t("tour-schnell-dauer"));
  const andere = $derived.by(() => { const u = unterbrochen(); return u && u.name !== "schnell" ? u : null; });
  const neu = $derived(stationen("neu").length);
  const bereiche = $derived(["alles", ...KAPITEL].filter((n) => stationen(n).length));
</script>

<Kasten titel={t("tour-kasten")} tour={null} data={{ "data-tour-kasten": "" }}>
  <p class="name">{t("tour-name-schnell")}</p>
  <p class="lage">{lage}</p>
  <div class="bt">
    {#if bei}
      <button type="button" class="btn pri" data-tour-start="fortsetzen" disabled={tour.aktiv} onclick={() => void tourStarten("schnell", true)}>{t("tour-kasten-fortsetzen")}</button>
      <button type="button" class="btn" data-tour-start="start" disabled={tour.aktiv} onclick={() => void tourStarten("schnell")}>{t("tour-kasten-neu")}</button>
    {:else}
      <button type="button" class="btn" data-tour-start="start" disabled={tour.aktiv} onclick={() => void tourStarten("schnell")}>{t("tour-kasten-starten")}</button>
    {/if}
  </div>
  {#if andere}
    <div class="zeile" data-tour-unterbrochen>
      <p class="lage">{t("tour-kasten-unterbrochen", { name: tourName(andere.name), n: andere.bei, von: andere.von })}</p>
      <button type="button" class="btn" data-tour-start="weiterfahren" disabled={tour.aktiv} onclick={() => void tourStarten(andere.name, true)}>{t("tour-kasten-fortsetzen")}</button>
    </div>
  {/if}
  {#if neu}
    <div class="zeile" data-tour-neu>
      <p class="name"><span class="punkt" aria-hidden="true"></span>{t("tour-name-neu", { version: neueVersion() })}<span class="lage">{t("tour-kasten-neu-lage", { n: neu })}</span></p>
      <span class="paar">
        <button type="button" class="btn" data-tour-start="neu" disabled={tour.aktiv} onclick={() => void tourStarten("neu")}>{t("tour-kasten-starten")}</button>
        <Tooltip text={t("tour-kasten-ausblenden")}><button type="button" class="ibtn" data-tour-start="neu-weg" aria-label={t("tour-kasten-ausblenden")} onclick={() => void merken({ gesehen: true })}><Icon name="x" size={14} /></button></Tooltip>
      </span>
    </div>
  {/if}
  <div class="zeile bereiche" role="group" aria-label={t("tour-kasten-bereiche")}>
    {#each bereiche as n (n)}
      <button type="button" class="chip" data-tour-start={n} disabled={tour.aktiv} aria-label={t(fertig(n) ? "tour-kasten-chip-fertig" : "tour-kasten-chip-starten", { name: tourName(n) })} onclick={() => void tourStarten(n)}>{tourName(n)}{#if fertig(n)}<span aria-hidden="true"> ✓</span>{/if}</button>
    {/each}
  </div>
</Kasten>

<style>
  .name { margin: 0; font-size: var(--fs-3); font-weight: 600; }
  .lage { display: block; margin: 2px 0 8px; font-size: var(--fs-2); font-weight: 400; color: var(--dim); }
  .bt { display: flex; flex-wrap: wrap; gap: var(--s-1); }
  .zeile { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: var(--s-1); margin-top: var(--s-2); padding-top: var(--s-2); border-top: 1px solid var(--line); }
  .zeile .lage, .zeile .name .lage { margin: 0; }
  .punkt { display: inline-block; width: 8px; height: 8px; border-radius: 50%; background: var(--accent); margin-right: var(--s-1); }
  .paar { display: flex; align-items: center; gap: var(--s-1); margin-left: auto; }
  .bereiche { justify-content: flex-start; }
  .chip { cursor: pointer; font: inherit; font-size: var(--fs-2); color: var(--text); }
  .chip:disabled { cursor: default; opacity: .5; }
  @media (forced-colors: active) { .punkt { background: CanvasText; } }
</style>
