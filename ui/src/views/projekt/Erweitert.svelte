<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Kasten from "../../lib/components/Kasten.svelte";
  import { pj, setzeProjekt } from "../../lib/projekt.svelte";
  import { t } from "../../lib/i18n.svelte";
  import Switch from "../../lib/components/Switch.svelte";
  import Segment from "../../lib/components/Segment.svelte";
  import Auswahl from "../../lib/components/Auswahl.svelte";
  // „Erweitert“ (zugeklappt): Angaben je Zielsystem (illegale Opcodes; bei alten Projekten mit mehreren Zielen alle Angaben und „Ziel entfernen“),
  // Sitzung und Projektbild. Beim einzigen Ziel stehen Videonorm, Emulator und Startziel nur links.
  const i = $derived(pj.info);
  let offen = $state(false);
</script>

{#if i}
  <Kasten seite label={t("projekt-erweitert")} data={{ "data-pj-karte": "erweitert" }}>
    <button type="button" class="kopf" data-pj="erweitert" aria-expanded={offen} onclick={() => (offen = !offen)}>
      <span aria-hidden="true">{offen ? "⌄" : "›"}</span><b>{t("projekt-erweitert")}</b><span class="dim small">{t("projekt-erweitert-inhalt")}</span>
    </button>
    {#if offen}
      {#if i.targets.length > 1}<h4>{t("projekt-ziele-dieses-projekts")}</h4>{/if}
      {#each i.targets as z (z.id)}
        <div class="block" data-pj-ziel={z.id}>
          {#if i.targets.length > 1}
            <div class="pjrow"><b>{z.name}</b>{#if z.id !== z.system}<span class="dim">({z.id})</span>{/if}<span class="sp"></span>
              <button type="button" class="btn sm" data-pj="ziel-weg" onclick={() => void setzeProjekt({ removeTarget: z.id })}>{t("projekt-ziel-entfernen")}</button></div>
            {#if z.variants.length}<div class="pjfld"><span class="l">{t("projekt-videonorm")}</span><Segment small label={t("projekt-variante-von", { s: z.name })} items={z.variants.map((v) => ({ id: v, label: v.toUpperCase() }))} value={z.variant || z.variants[0]!} onselect={(v) => void setzeProjekt({ variant: { id: z.id, variant: v } })} /></div>{/if}
            {#if z.memories.length}<div class="pjfld" data-pj="ziel-speicher"><span class="l">{t("projekt-speicher")}</span><Segment small label={t("projekt-speicher-von", { s: z.name })} items={z.memories} value={z.memory} onselect={(v) => void setzeProjekt({ memory: { id: z.id, memory: v } })} />{#if z.system === "plus4" && z.memory === "16k"}<span class="small dim">{t("projekt-speicher-hinweis-16k")}</span>{/if}</div>{/if}
          {/if}
          <label class="pjfld"><span class="l">{t("projekt-illegale")}</span><Auswahl value={z.illegals} label={t("projekt-illegale")} data={{ "data-pj": "illegale" }} onchange={(v) => void setzeProjekt({ targetSet: { id: z.id, illegals: String(v) } })} optionen={[{ id: "", label: t("projekt-illegale-auto") }, { id: "deny", label: t("projekt-illegale-deny") }, { id: "warn", label: t("projekt-illegale-warn") }, { id: "allow", label: t("projekt-illegale-allow") }]} /></label>
          {#if i.targets.length > 1}
            <label class="pjfld"><span class="l">{t("projekt-emulator")}</span><Auswahl value={z.defaultEmulator} label={t("projekt-emulator")} data={{ "data-pj": "ziel-emulator" }} onchange={(v) => void setzeProjekt({ targetSet: { id: z.id, defaultEmulator: String(v) } })} optionen={[{ id: "", label: t("projekt-aus-einstellungen") }, ...z.emulators.map((e) => ({ id: e.id, label: e.name })), ...(z.defaultEmulator && !z.emulators.some((e) => e.id === z.defaultEmulator) ? [{ id: z.defaultEmulator, label: z.defaultEmulator }] : [])]} /></label>
            <label class="pjfld"><span class="l">{t("projekt-startziel-f5")}</span><Auswahl value={z.startOn} label={t("projekt-startziel-f5")} data={{ "data-pj": "ziel-startziel" }} onchange={(v) => void setzeProjekt({ targetSet: { id: z.id, startOn: String(v) } })} optionen={[{ id: "", label: t("projekt-aus-einstellungen") }, { id: "@emulator", label: t("projekt-startziel-emulator") }, ...z.machines.map((m) => ({ id: m.id, label: m.name }))]} /></label>
          {/if}
          {#if z.emulator}<p class="small dim">{t("projekt-emulator-dieses-ziels", { e: z.emulator })}</p>{/if}
        </div>
      {/each}
      {#if i.targets.length > 1}<p class="small dim">{t("projekt-ziele-hinweis")}</p>{/if}
      <div class="schalter">
        <span data-pj="reiter"><Switch checked={i.restoreTabs} label={t("projekt-sitzung-wiederherstellen")} onchange={(on) => void setzeProjekt({ restoreTabs: on })} /></span>
        <span data-pj="projektbild"><Switch checked={!i.noPreview} label={t("projekt-projektbild")} onchange={(on) => void setzeProjekt({ noPreview: !on })} /></span>
        <p class="small dim" data-pj="projektbild-hinweis">{i.previewPossible ? t("projekt-projektbild-hinweis") : t("projekt-projektbild-nicht-moeglich")}</p>
      </div>
    {/if}
  </Kasten>
{/if}

<style>
  .kopf { display: flex; gap: 8px; align-items: baseline; background: none; border: 0; padding: 0; color: var(--text); font: inherit; font-size: var(--fs-3); text-align: left; cursor: pointer; flex-wrap: wrap; }
  h4 { margin: 6px 0 0; font-size: var(--fs-1); letter-spacing: .05em; text-transform: uppercase; color: var(--dim); }
  .block { display: flex; flex-direction: column; gap: 8px; padding: var(--s-2); border: 1px solid var(--line); border-radius: var(--r-ctl); }
  .schalter { display: flex; flex-direction: column; gap: 8px; } .sp { flex: 1; }
</style>
