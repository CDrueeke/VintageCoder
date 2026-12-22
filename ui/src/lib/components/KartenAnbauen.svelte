<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Auswahl from "./Auswahl.svelte";
  import Dialog from "./Dialog.svelte";
  import Segment from "./Segment.svelte";
  import Zahlenfeld from "./Zahlenfeld.svelte";
  import { t } from "../i18n.svelte";
  import { screenAdd } from "../karten.svelte";
  import type { KartenView } from "../api";
  // „Anbauen an jeder Seite, ohne Inhalt zu verschieben“ (Konzept Scrollende Karten, E3)
  let { open = $bindable(false), v, einheit = $bindable() }: { open?: boolean; v: KartenView; einheit: "zellen" | "bildschirme" } = $props();
  const MAX_SEITE = 4096, MAX_ZELLEN = 1 << 20;
  let seite = $state<"left" | "right" | "top" | "bottom">("right"); let menge = $state(1); let tile = $state(0);
  const quer = $derived(seite === "left" || seite === "right");
  const schirm = $derived(v.scroll.screen[quer ? 0 : 1]);
  const zellen = $derived(Math.round(einheit === "bildschirme" ? menge * schirm : menge));
  const neu = $derived(v.map ? (quer ? [v.map.cellsW + zellen, v.map.cellsH] : [v.map.cellsW, v.map.cellsH + zellen]) : [0, 0]);
  const zuGross = $derived(neu[0]! > MAX_SEITE || neu[1]! > MAX_SEITE || neu[0]! * neu[1]! > MAX_ZELLEN);
  // beim Öffnen eine sinnvolle Menge für die Einheit
  $effect(() => { if (open) { menge = einheit === "bildschirme" ? 1 : v.scroll.screen[0]; tile = 0; } });
  function einheitSetzen(e: string) { if (e === einheit) return; const z = zellen; einheit = e as "zellen" | "bildschirme"; menge = einheit === "bildschirme" ? Math.max(1, Math.round(z / schirm)) : z; }
  async function ok() { if (zuGross || zellen < 1) return; if (await screenAdd(seite, zellen, tile)) open = false; }
</script>

<Dialog bind:open title={t("karten-anbauen-titel")}>
  {#snippet children()}
    <div class="ab" data-ka="anbauen-dialog">
      <span class="rk-dim">{t("karten-anbauen-seite")}</span>
      <Segment small label={t("karten-anbauen-seite")} items={(["left", "right", "top", "bottom"] as const).map((s) => ({ id: s, label: t(`karten-seite-${s}`) }))} value={seite} onselect={(s) => (seite = s as typeof seite)} />
      <span class="rk-dim">{t("karten-anbauen-wieviel")}</span>
      <div class="rk-reihe">
        <Zahlenfeld value={menge} min={1} max={einheit === "bildschirme" ? Math.ceil(MAX_SEITE / schirm) : MAX_SEITE} label={t("karten-anbauen-wieviel")} data={{ "data-ka": "anbauen-menge" }} onchange={(n) => (menge = n)} />
        <Segment small label={t("karten-einheit")} items={[{ id: "zellen", label: t("karten-einheit-zellen") }, { id: "bildschirme", label: t("karten-einheit-bildschirme") }]} value={einheit} onselect={einheitSetzen} />
      </div>
      <span class="rk-dim">{t("karten-anbauen-fuellen")}</span>
      <Auswahl value={tile} label={t("karten-anbauen-fuellen")} data={{ "data-ka": "anbauen-tile" }} optionen={v.tiles.map((k) => ({ id: k.i, label: `${k.i} · ${k.name}` }))} onchange={(i) => (tile = Number(i))} />
    </div>
    {#if zuGross}<p class="small bad" role="alert" data-ka="anbauen-zu-gross">{t("karten-anbauen-zu-gross", { n: String(MAX_ZELLEN) })}</p>
    {:else}<p class="small dim" data-ka="anbauen-neu">{t("karten-anbauen-neu", { w: String(neu[0]), h: String(neu[1]) })}</p>{/if}
  {/snippet}
  {#snippet footer()}
    <button type="button" class="btn" onclick={() => (open = false)}>{t("dialog-abbrechen")}</button>
    <button type="button" class="btn pri" data-ka="anbauen-ok" disabled={zuGross || zellen < 1} onclick={() => void ok()}>{t("karten-anbauen-ok")}</button>
  {/snippet}
</Dialog>

<style>
  .ab { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: var(--s-2) var(--s-3); align-items: center; font-size: var(--fs-2); }
  .ab :global(.seg) { flex-wrap: wrap; justify-self: start; }
  .ab :global(.aw) { justify-self: start; min-width: 160px; }
  .small { font-size: var(--fs-2); margin: var(--s-2) 0 0; } .dim { color: var(--dim); } .bad { color: var(--err); }
</style>
