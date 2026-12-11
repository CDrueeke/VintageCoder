<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { pj, setzeProjekt } from "../../lib/projekt.svelte";
  import { t } from "../../lib/i18n.svelte";
  import Switch from "../../lib/components/Switch.svelte";
  import Segment from "../../lib/components/Segment.svelte";
  // „Erweitert“ (zugeklappt): Angaben je Zielsystem (illegale Opcodes; bei alten Projekten mit mehreren Zielen alle Angaben und „Ziel entfernen“),
  // Sitzung und Projektbild. Beim einzigen Ziel stehen Videonorm, Emulator und Startziel nur links.
  const i = $derived(pj.info);
  let offen = $state(false);
</script>

{#if i}
  <section class="pjc" data-pj-karte="erweitert" aria-label={t("projekt-erweitert")}>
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
          {/if}
          <label class="pjfld"><span class="l">{t("projekt-illegale")}</span><select class="pjin" data-pj="illegale" value={z.illegals} onchange={(e) => void setzeProjekt({ targetSet: { id: z.id, illegals: e.currentTarget.value } })}><option value="">{t("projekt-illegale-auto")}</option><option value="deny">{t("projekt-illegale-deny")}</option><option value="warn">{t("projekt-illegale-warn")}</option><option value="allow">{t("projekt-illegale-allow")}</option></select></label>
          {#if i.targets.length > 1}
            <label class="pjfld"><span class="l">{t("projekt-emulator")}</span><select class="pjin" data-pj="ziel-emulator" value={z.defaultEmulator} onchange={(e) => void setzeProjekt({ targetSet: { id: z.id, defaultEmulator: e.currentTarget.value } })}><option value="">{t("projekt-aus-einstellungen")}</option>{#each z.emulators as e (e.id)}<option value={e.id}>{e.name}</option>{/each}{#if z.defaultEmulator && !z.emulators.some((e) => e.id === z.defaultEmulator)}<option value={z.defaultEmulator}>{z.defaultEmulator}</option>{/if}</select></label>
            <label class="pjfld"><span class="l">{t("projekt-startziel-f5")}</span><select class="pjin" data-pj="ziel-startziel" value={z.startOn} onchange={(e) => void setzeProjekt({ targetSet: { id: z.id, startOn: e.currentTarget.value } })}><option value="">{t("projekt-aus-einstellungen")}</option><option value="@emulator">{t("projekt-startziel-emulator")}</option>{#each z.machines as m (m.id)}<option value={m.id}>{m.name}</option>{/each}</select></label>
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
  </section>
{/if}

<style>
  .kopf { display: flex; gap: 8px; align-items: baseline; background: none; border: 0; padding: 0; color: var(--text); font: inherit; font-size: 13.5px; text-align: left; cursor: pointer; flex-wrap: wrap; }
  h4 { margin: 6px 0 0; font-size: 11px; letter-spacing: .05em; text-transform: uppercase; color: var(--dim); }
  .block { display: flex; flex-direction: column; gap: 8px; padding: 10px; border: 1px solid var(--line); border-radius: 10px; }
  .schalter { display: flex; flex-direction: column; gap: 8px; } .sp { flex: 1; }
</style>
