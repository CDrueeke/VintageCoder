<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Kasten from "../../lib/components/Kasten.svelte";
  import { pj, setzeProjekt } from "../../lib/projekt.svelte";
  import { bs, loadBasic } from "../../lib/basic.svelte";
  import { call } from "../../lib/api";
  import { t } from "../../lib/i18n.svelte";
  import { toast, ui } from "../../lib/state.svelte";
  import Segment from "../../lib/components/Segment.svelte";
  import Auswahl from "../../lib/components/Auswahl.svelte";
  import BasicCard from "../../lib/components/BasicCard.svelte";
  import Umbenennen from "./Umbenennen.svelte";
  import { projektUmbenennen } from "../../lib/umbenennen.svelte";
  import { neueProgramme } from "../../lib/programme";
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
    // Quellgruppen nennen Ziel-Kennungen: für die Dialekte zählt das System dahinter (ein altes `c16`-Ziel ist `plus4`)
    const ziele = g.targets.length ? g.targets.map((id) => i.targets.find((x) => x.id === id)?.system ?? id) : i.targets.map((x) => x.system);
    const l = dialekte.filter((d) => !d.systems?.length || d.systems.some((s) => ziele.includes(s)));
    return g.dialect && !l.some((d) => d.id === g.dialect) ? [...l, { id: g.dialect, name: g.dialect, systems: null }] : l;
  });
  // Dateien im Baum, die noch kein Programm sind und darum in der Auswahl „Start-Programm“ fehlen
  const nochKeineProgramme = $derived(neueProgramme(ui.project?.tree ?? [], i));
  const startZielName = $derived(z?.globalStart || t("projekt-startziel-emulator"));
</script>

{#if i}
  <div class="e" data-pj="einstellungen">
    <div class="sp1">
      <Kasten seite titel={t("projekt-karte-projekt")} data={{ "data-pj-karte": "projekt" }}>
        <label class="pjfld"><span class="l">{t("projekt-name")}</span>
          <input class="inp" data-pj-feld="name" bind:value={name} aria-invalid={!name.trim()} onchange={() => void benennen()} /></label>
        <p class="small dim">{t("projekt-name-hinweis-ordner")}</p>
        <label class="pjfld"><span class="l">{t("projekt-beschreibung")}</span>
          <textarea class="inp" rows="3" data-pj-feld="beschreibung" bind:value={beschr} onchange={(e) => void speichern({ description: e.currentTarget.value })}></textarea></label>
        <p class="small dim" role="status" aria-live="polite" data-pj="status">{status}</p>
      </Kasten>
      <Kasten seite titel={t("projekt-karte-system")} data={{ "data-pj-karte": "system" }}>
        {#if z}
          <div class="zwei">
            <div class="pjfld"><span class="l">{t("projekt-zielsystem")}</span><span class="wert" data-pj="zielsystem">{z.name}{i.targets.length > 1 ? " " + t("projekt-weitere-ziele", { n: i.targets.length - 1 }) : ""}</span></div>
            <div class="pjfld"><span class="l">{t("projekt-videonorm")}</span>
              {#if z.variants.length}<Segment small label={t("projekt-videonorm")} items={z.variants.map((v) => ({ id: v, label: v.toUpperCase() }))} value={z.variant || z.variants[0]!} onselect={(v) => void speichern({ variant: { id: z.id, variant: v } })} />
              {:else}<span class="wert dim">{t("projekt-keine-variante")}</span>{/if}</div>
            {#if z.memories.length}
              <div class="pjfld breit" data-pj="speicher"><span class="l">{t("projekt-speicher")}</span>
                <Segment small label={t("projekt-speicher")} items={z.memories} value={z.memory} onselect={(v) => void speichern({ memory: { id: z.id, memory: v } })} />
                {#if z.system === "plus4" && z.memory === "16k"}<span class="small dim" data-pj="speicher-hinweis">{t("projekt-speicher-hinweis-16k")}</span>{/if}</div>
            {/if}
            <label class="pjfld breit"><span class="l">{t("projekt-emulator")}</span>
              <Auswahl value={z.defaultEmulator} label={t("projekt-emulator")} data={{ "data-pj": "emulator" }} onchange={(v) => void speichern({ targetSet: { id: z.id, defaultEmulator: String(v) } })}
                optionen={[{ id: "", label: t("projekt-aus-einstellungen-klammer", { e: z.globalEmulator || "–" }) }, ...z.emulators.map((e) => ({ id: e.id, label: e.name })), ...(z.defaultEmulator && !z.emulators.some((e) => e.id === z.defaultEmulator) ? [{ id: z.defaultEmulator, label: z.defaultEmulator }] : [])]} /></label>
            <label class="pjfld breit"><span class="l">{t("projekt-startziel-f5")}</span>
              <Auswahl value={z.startOn} label={t("projekt-startziel-f5")} data={{ "data-pj": "startziel" }} onchange={(v) => void speichern({ targetSet: { id: z.id, startOn: String(v) } })}
                optionen={[{ id: "", label: t("projekt-aus-einstellungen-klammer", { e: startZielName }) }, { id: "@emulator", label: t("projekt-startziel-emulator") }, ...z.machines.map((m) => ({ id: m.id, label: m.name }))]} /></label>
          </div>
        {:else}<p class="dim">{t("projekt-kein-ziel")}</p>{/if}
        <div class="zwei">
          <label class="pjfld breit"><span class="l">{t("projekt-startdatei")}</span>
            <Auswahl value={i.main ?? ""} label={t("projekt-startdatei")} data={{ "data-pj-feld": "main" }} onchange={(v) => void speichern({ main: String(v) || null })}
              optionen={[{ id: "", label: t("projekt-startdatei-auto", { f: i.sources[0]?.file ?? t("projekt-kein-programm") }) }, ...i.sources.map((q) => ({ id: q.file, label: q.file }))]} /></label>
          {#if nochKeineProgramme.length}<p class="small dim breit" data-pj="startdatei-hinweis">{t("projekt-startdatei-fehlt-hinweis")}</p>{/if}
          {#if bs.state?.present && basicGruppe >= 0}
            <label class="pjfld"><span class="l">{t("projekt-gruppe-dialekt")}</span>
              <Auswahl value={i.sourceGroups[basicGruppe]?.dialect ?? ""} label={t("projekt-gruppe-dialekt")} data={{ "data-pj": "dialekt" }} onchange={(v) => void speichern({ groupSet: { i: basicGruppe, dialect: String(v) } })}
                optionen={[{ id: "", label: t("projekt-dialekt-auto") }, ...dialektWahl.map((d) => ({ id: d.id, label: d.name }))]} /></label>
          {/if}
        </div>
      </Kasten>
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
  .zwei { display: grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: var(--s-2) var(--s-3); }
  .breit { grid-column: 1 / -1; }   /* Auswahlfelder mit langen Einträgen (Emulatorname) über die ganze Karte, sonst wird der Text abgeschnitten */
  .wert { display: inline-flex; align-items: center; min-height: 30px; font-size: var(--fs-3); }
</style>
