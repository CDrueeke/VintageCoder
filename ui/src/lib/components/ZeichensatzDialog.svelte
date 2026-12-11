<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { call } from "../api";
  import Dialog from "./Dialog.svelte";
  import Segment from "./Segment.svelte";
  import { openFile, reloadTree } from "../editor.svelte";
  import { fail, toast } from "../state.svelte";
  import { t } from "../i18n.svelte";
  import { zs, type ZsatzReiter } from "../zeichensatz.svelte";
  // Zeichensatz ins Projekt legen: Standard (Verweis aufs eigene ROM oder VC-Standard), aus einer ROM-Datei oder aus einem PNG-Raster
  let info = $state<{ standard: { kind: "rom" | "eigen"; key: string; profile: string; label: string; present: boolean }[]; profile: { id: string; name: string }[] }>({ standard: [], profile: [] });
  let wahl = $state(0); let embed = $state(false);
  let rom = $state(""); let erkannt = $state<{ label: string | null; sets: { label: string; profile: string; offset: number }[] } | null>(null); let satz = $state(0);
  let png = $state(""); let profil = $state(""); let invert = $state(false);
  let name = $state(""); let meldung = $state("");
  const nameOk = $derived(/^[A-Za-z0-9_-]+$/.test(name));
  const problem = $derived.by(() => {
    if (zs.reiter === "standard") return info.standard.length ? "" : t("zeichendlg-fuer-dieses-projekt-gibt-es-keinen");
    if (zs.reiter === "rom") { if (!rom) return t("zeichendlg-waehle-eine-rom-datei"); if (!erkannt?.sets.length) return t("zeichendlg-in-dieser-datei-wurde-kein-zeichensatz"); }
    else { if (!png) return t("zeichendlg-waehle-ein-png-bild"); if (!info.profile.length) return t("zeichendlg-kein-zeichensatzprofil-fuer-dieses-projekt"); }
    return nameOk ? "" : t("zeichendlg-name-nur-buchstaben-ziffern-und");
  });
  $effect(() => { if (zs.offen) { wahl = 0; embed = false; rom = ""; png = ""; erkannt = null; name = ""; meldung = ""; invert = false;
    void call("zeichensatz_info").then((i) => { info = i; profil = i.profile[0]?.id ?? ""; }).catch(fail); } });
  const stamm = (p: string) => (p.split(/[\\/]/).pop() ?? "").replace(/\.[^.]*$/, "").replace(/[^A-Za-z0-9_-]/g, "_");
  async function waehlen(art: "rom" | "png") {
    try {
      const p = await call("zeichensatz_pick", { art }); if (!p) return;
      meldung = ""; if (!name) name = stamm(p);
      if (art === "png") png = p; else { rom = p; satz = 0; erkannt = await call("zeichensatz_erkennen", { file: p }); }
    } catch (e) { fail(e); }
  }
  async function ok() {
    if (problem) return;
    try {
      const e = info.standard[wahl]; const s = erkannt?.sets[satz]; if (zs.reiter === "standard" && !e) return;
      const r = await call("zeichensatz_add", zs.reiter === "standard" && e ? { art: "standard", kind: e.kind, key: e.key, profile: e.profile, embed }
        : zs.reiter === "rom" ? { art: "rom", file: rom, profile: s?.profile, offset: s?.offset, name } : { art: "png", file: png, profile: profil, invert, name });
      zs.offen = false; toast(t("zeichendlg-zeichensatz-hinzugefuegt-rel", { rel: r.path })); if (r.warning) toast(r.warning, true);
      await reloadTree(); await openFile(r.path);
    } catch (e) { meldung = (e as { args?: { detail?: string } }).args?.detail ?? ""; if (!meldung) fail(e); }
  }
  const zeile = (e: { kind: string; label: string; present: boolean }) => t(e.kind === "rom" ? "zeichendlg-p1-dein-rom" : "zeichendlg-vc-standard-p1-eigen-cc0", { p1: e.kind === "rom" ? e.label : e.label.replace(/^VC-Standard:?\s+/, "") }) + (e.present ? "" : ` ${t("zeichendlg-rom-fehlt-verweis-trotzdem-moeglich")}`);
</script>

{#if zs.offen}
  <Dialog bind:open={zs.offen} title={t("zeichendlg-zeichensatz-hinzufuegen")} wide>
    {#snippet children()}
      <div class="f" data-zs="dialog">
        <Segment small label={t("zeichendlg-zeichensatz-hinzufuegen")} items={[{ id: "standard", label: t("zeichendlg-standardzeichensatz") }, { id: "rom", label: t("zeichendlg-aus-rom") }, { id: "png", label: t("zeichendlg-aus-png-raster") }]} value={zs.reiter} onselect={(v) => { zs.reiter = v as ZsatzReiter; meldung = ""; }} />
        {#if zs.reiter === "standard"}
          <p class="h">{t("zeichendlg-ein-verweis-nimmt-die-schrift-aus")}</p>
          <select class="inp liste" size="8" data-zs="liste" aria-label={t("zeichendlg-standardzeichensatz")} bind:value={wahl}>{#each info.standard as e, i (e.kind + e.key + e.profile)}<option value={i}>{zeile(e)}</option>{/each}</select>
          <label class="check"><input type="checkbox" bind:checked={embed} disabled={info.standard[wahl]?.kind !== "rom"} /> {t("zeichendlg-zeichen-stattdessen-einbetten-nur-rom-saetze")}</label>
        {:else}
          <p class="h">{t(zs.reiter === "rom" ? "zeichendlg-liest-den-zeichensatz-aus-einer-rom" : "zeichendlg-16-zeichen-je-zeile-in-leserichtung")}</p>
          <div class="pfad"><span class="mono" data-zs="file">{(zs.reiter === "rom" ? rom : png) || t("zeichendlg-keine-datei-gewaehlt")}</span><button type="button" class="btn" data-zs="waehlen" onclick={() => void waehlen(zs.reiter === "rom" ? "rom" : "png")}>{t("zeichendlg-waehlen")}</button></div>
          {#if zs.reiter === "rom" && erkannt}
            <p class="h" role="status">{erkannt.label ? t("zeichendlg-erkannt-l", { l: erkannt.label }) : t("zeichendlg-nicht-erkannt-vorschlaege-nach-dateigroesse")}</p>
            {#if erkannt.sets.length}<select class="inp" data-zs="satz" aria-label={t("zeichendlg-aus-rom")} bind:value={satz}>{#each erkannt.sets as s, i (i)}<option value={i}>{t("zeichendlg-beschr-prof-ab-off", { beschr: s.label, prof: s.profile, off: s.offset.toString(16).toUpperCase().padStart(4, "0") })}</option>{/each}</select>{/if}
          {/if}
          {#if zs.reiter === "png"}
            <label class="fld"><span class="l">{t("zeichendlg-profil")}</span><select class="inp" data-zs="profil" bind:value={profil}>{#each info.profile as p (p.id)}<option value={p.id}>{p.name}</option>{/each}</select></label>
            <label class="check"><input type="checkbox" bind:checked={invert} /> {t("zeichendlg-dunkle-pixel-sind-gesetzt-statt-heller")}</label>
          {/if}
          <label class="fld"><span class="l">{t("zeichendlg-name")}</span><input class="inp mono" data-zs="name" bind:value={name} aria-invalid={!nameOk} onkeydown={(e) => { if (e.key === "Enter") void ok(); }} /></label>
        {/if}
        <p class="h">{t("zeichendlg-legt-eine-zeichensatzdatei-im-ordner-graphics")}</p>
        {#if problem}<p class="h warn" role="status" data-zs="problem">{problem}</p>{/if}
        {#if meldung}<p class="h bad" role="alert" data-zs="meldung">{meldung}</p>{/if}
      </div>
    {/snippet}
    {#snippet footer()}
      <button type="button" class="btn" onclick={() => (zs.offen = false)}>{t("dialog-abbrechen")}</button>
      <button type="button" class="btn pri" data-zs="ok" disabled={!!problem} onclick={() => void ok()}>{t("zeichendlg-hinzufuegen")}</button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .f { display: flex; flex-direction: column; gap: 10px; min-width: min(560px, 80vw); } .h { margin: 0; font-size: 12px; color: var(--dim); } .warn { color: var(--warn); } .bad { color: var(--err); }
  .liste { width: 100%; height: auto; } .pfad { display: flex; gap: 10px; align-items: center; justify-content: space-between; } .pfad .mono { overflow-wrap: anywhere; font-size: 12px; }
  .fld { display: flex; flex-direction: column; gap: 4px; } .l { font-size: 11.5px; color: var(--dim); } .inp { width: 100%; } .check { display: flex; gap: 8px; align-items: center; font-size: 12.5px; }
</style>
