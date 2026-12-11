<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { pj, setzeProjekt } from "../../lib/projekt.svelte";
  import { bs, loadBasic } from "../../lib/basic.svelte";
  import { call } from "../../lib/api";
  import { t } from "../../lib/i18n.svelte";
  import { toast, ui } from "../../lib/state.svelte";
  import Segment from "../../lib/components/Segment.svelte";
  import BasicCard from "../../lib/components/BasicCard.svelte";
  import Umbenennen from "./Umbenennen.svelte";
  import { projektUmbenennen } from "../../lib/umbenennen.svelte";
  import Programme from "./Programme.svelte";
  import Erweitert from "./Erweitert.svelte";
  import Editoren from "./Editoren.svelte";
  import Roms from "./Roms.svelte";
  // Einstellungen: links Projekt sowie System und Start, rechts BASIC (nur bei BASIC-Projekten), weitere Programme und „Erweitert“.
  // Jede Änderung wird sofort geprüft und gespeichert; ein abgelehnter Wert wird gemeldet und die Anzeige springt auf die Datei zurück.
  const i = $derived(pj.info);
  const z = $derived(i?.targets[0]);
  let name = $state(""); let beschr = $state(""); let status = $state("");
  $effect(() => { if (i) { name = i.name; beschr = i.description; } });
  $effect(() => { void ui.project?.root; void i; void loadBasic(); });
  let dialekte = $state<{ id: string; name: string; systems: string[] | null }[]>([]);
  $effect(() => { void call("ziele_info").then((r) => (dialekte = r.dialects)).catch(() => {}); });
  // Der Name ist auch der Name von Ordner und Projektdatei: Ändern fragt nach; bei Nein oder Ablehnung steht wieder der alte Name da
  async function benennen() {
    const neu = name.trim().normalize("NFC");
    if (!neu || neu === i?.name.normalize("NFC")) { if (!neu) toast(t("projekt-name-fehlt"), true); name = i?.name ?? ""; return; }
    if (!(await projektUmbenennen(neu))) name = i?.name ?? "";
  }
  const speichern = async (a: Parameters<typeof setzeProjekt>[0]) => { status = (await setzeProjekt(a)) ? t("projekt-gespeichert") : ""; };
  // Dialekt: der Gruppe des Start-Programms (sonst der ersten BASIC-Gruppe); Auswahl nur die Dialekte, die zu ihren Zielen passen
  const basicGruppe = $derived.by(() => {
    if (!i) return -1;
    const g = i.sourceGroups.findIndex((x) => x.kind === "basic" && x.files.some((f) => f.file === i.mainEffective));
    return g >= 0 ? g : i.sourceGroups.findIndex((x) => x.kind === "basic");
  });
  const dialektWahl = $derived.by(() => {
    const g = i?.sourceGroups[basicGruppe]; if (!i || !g) return [];
    const ziele = g.targets.length ? g.targets : i.targets.map((x) => x.system);
    const l = dialekte.filter((d) => !d.systems?.length || d.systems.some((s) => ziele.includes(s)));
    return g.dialect && !l.some((d) => d.id === g.dialect) ? [...l, { id: g.dialect, name: g.dialect, systems: null }] : l;
  });
  const startZielName = $derived(z?.globalStart || t("projekt-startziel-emulator"));
</script>

{#if i}
  <div class="e" data-pj="einstellungen">
    <div class="sp1">
      <section class="pjc" data-pj-karte="projekt" aria-label={t("projekt-karte-projekt")}>
        <h3>{t("projekt-karte-projekt")}</h3>
        <label class="pjfld"><span class="l">{t("projekt-name")}</span>
          <input class="pjin" data-pj-feld="name" bind:value={name} aria-invalid={!name.trim()} onchange={() => void benennen()} /></label>
        <p class="small dim">{t("projekt-name-hinweis-ordner")}</p>
        <label class="pjfld"><span class="l">{t("projekt-beschreibung")}</span>
          <textarea class="pjin" rows="3" data-pj-feld="beschreibung" bind:value={beschr} onchange={(e) => void speichern({ description: e.currentTarget.value })}></textarea></label>
        <p class="small dim" role="status" aria-live="polite" data-pj="status">{status}</p>
      </section>
      <section class="pjc" data-pj-karte="system" aria-label={t("projekt-karte-system")}>
        <h3>{t("projekt-karte-system")}</h3>
        {#if z}
          <div class="zwei">
            <div class="pjfld"><span class="l">{t("projekt-zielsystem")}</span><span class="wert" data-pj="zielsystem">{z.name}{i.targets.length > 1 ? " " + t("projekt-weitere-ziele", { n: i.targets.length - 1 }) : ""}</span></div>
            <div class="pjfld"><span class="l">{t("projekt-videonorm")}</span>
              {#if z.variants.length}<Segment small label={t("projekt-videonorm")} items={z.variants.map((v) => ({ id: v, label: v.toUpperCase() }))} value={z.variant || z.variants[0]!} onselect={(v) => void speichern({ variant: { id: z.id, variant: v } })} />
              {:else}<span class="wert dim">{t("projekt-keine-variante")}</span>{/if}</div>
            <label class="pjfld breit"><span class="l">{t("projekt-emulator")}</span>
              <select class="pjin" data-pj="emulator" value={z.defaultEmulator} onchange={(e) => void speichern({ targetSet: { id: z.id, defaultEmulator: e.currentTarget.value } })}>
                <option value="">{t("projekt-aus-einstellungen-klammer", { e: z.globalEmulator || "–" })}</option>
                {#each z.emulators as e (e.id)}<option value={e.id}>{e.name}</option>{/each}
                {#if z.defaultEmulator && !z.emulators.some((e) => e.id === z.defaultEmulator)}<option value={z.defaultEmulator}>{z.defaultEmulator}</option>{/if}
              </select></label>
            <label class="pjfld breit"><span class="l">{t("projekt-startziel-f5")}</span>
              <select class="pjin" data-pj="startziel" value={z.startOn} onchange={(e) => void speichern({ targetSet: { id: z.id, startOn: e.currentTarget.value } })}>
                <option value="">{t("projekt-aus-einstellungen-klammer", { e: startZielName })}</option>
                <option value="@emulator">{t("projekt-startziel-emulator")}</option>
                {#each z.machines as m (m.id)}<option value={m.id}>{m.name}</option>{/each}
              </select></label>
          </div>
        {:else}<p class="dim">{t("projekt-kein-ziel")}</p>{/if}
        <div class="zwei">
          <label class="pjfld breit"><span class="l">{t("projekt-startdatei")}</span>
            <select class="pjin" data-pj-feld="main" value={i.main ?? ""} onchange={(e) => void speichern({ main: e.currentTarget.value || null })}>
              <option value="">{t("projekt-startdatei-auto", { f: i.sources[0]?.file ?? t("projekt-kein-programm") })}</option>
              {#each i.sources as q (q.file)}<option value={q.file}>{q.file}</option>{/each}
            </select></label>
          {#if bs.state?.present && basicGruppe >= 0}
            <label class="pjfld"><span class="l">{t("projekt-gruppe-dialekt")}</span>
              <select class="pjin" data-pj="dialekt" value={i.sourceGroups[basicGruppe]?.dialect ?? ""} onchange={(e) => void speichern({ groupSet: { i: basicGruppe, dialect: e.currentTarget.value } })}>
                <option value="">{t("projekt-dialekt-auto")}</option>
                {#each dialektWahl as d (d.id)}<option value={d.id}>{d.name}</option>{/each}
              </select></label>
          {/if}
        </div>
      </section>
    </div>
    <div class="sp1">
      {#if bs.state?.present}<BasicCard />{/if}
      <Programme />
      <Roms />
      <Editoren />
      <Erweitert />
    </div>
  </div>
{/if}
<Umbenennen />

<style>
  .e { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(420px, 100%), 1fr)); gap: 12px; align-items: start; max-width: 1180px; }
  .sp1 { display: flex; flex-direction: column; gap: 12px; min-width: 0; }
  .zwei { display: grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: 10px 14px; }
  .breit { grid-column: 1 / -1; }   /* Auswahlfelder mit langen Einträgen (Emulatorname) über die ganze Karte, sonst wird der Text abgeschnitten */
  .wert { display: inline-flex; align-items: center; min-height: 30px; font-size: 13px; }
</style>
