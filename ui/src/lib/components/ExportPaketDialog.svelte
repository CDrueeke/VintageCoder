<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Kasten from "./Kasten.svelte";
  import Ankreuzfeld from "./Ankreuzfeld.svelte";
  import Switch from "./Switch.svelte";
  import { exp, fehlerZahl, setUmfang, setVorgabe, speicherbar, speichern, warnZahl, zeigeBefund, type Vorgabe } from "../paket.svelte";
  import { humanBytes } from "../kopieren.svelte";
  import { t } from "../i18n.svelte";
  import Dialog from "./Dialog.svelte";
  // „Projekt als Paket sichern“: Voreinstellung, Beschreibung, Umfang, Dateiliste und Prüfliste
  const MAX_ZEILEN = 200;
  const vorgaben: Vorgabe[] = ["weitergabe", "fehlerbericht", "archiv"];
</script>

<Dialog bind:open={exp.open} title={t("paketui-sichern-kopf")} wide>
  {#snippet children()}
    {#if exp.plan}
      {@const p = exp.plan}
      <div class="pkg" data-pk="export">
        <div class="kopf">
          <span>{p.name} · {p.systems.join(", ")} · {p.projectFile}</span>
          <div class="seg" role="radiogroup" aria-label={t("paketui-voreinstellung")}>
            {#each vorgaben as v (v)}<button type="button" role="radio" aria-checked={exp.vorgabe === v} data-pk-vorgabe={v} onclick={() => setVorgabe(v)}>{t(`paketui-vorgabe-${v}`)}</button>{/each}
          </div>
        </div>
        <div class="felder">
          <label class="pjfld breit"><span class="l">{t("paketui-beschreibung")}</span><input class="inp" data-pk="beschreibung" bind:value={exp.o.description} /></label>
          <label class="pjfld"><span class="l">{t("paketui-lizenz")}</span><input class="inp" data-pk="lizenz" bind:value={exp.o.license} /></label>
        </div>
        {#if exp.vorgabe === "fehlerbericht"}
          <label class="pjfld"><span class="l">{t("paketui-bericht")}</span><textarea class="inp" rows="2" data-pk="bericht" bind:value={exp.o.report}></textarea></label>
        {/if}
        <div class="spalten">
          <Kasten seite titel={t("paketui-umfang")}>
            <div class="aks">
              <Ankreuzfeld checked disabled label={t("paketui-immer")} />
              <Ankreuzfeld checked={exp.o.build} label={t("paketui-bauergebnisse")} data={{ "data-pk": "build" }} onchange={(an) => setUmfang("build", an)} />
              <Ankreuzfeld checked={exp.o.disks} disabled={p.disks === 0} label={t("paketui-disketten", { n: p.disks })} data={{ "data-pk": "disks" }} onchange={(an) => setUmfang("disks", an)} />
              <Ankreuzfeld checked={exp.o.roms && p.roms.n > 0} disabled={p.roms.n === 0} label={t("paketui-roms", { n: p.roms.n, groesse: humanBytes(p.roms.bytes) })} data={{ "data-pk": "roms" }} onchange={(an) => setUmfang("roms", an)} />
                        </div>
            {#if exp.o.roms && p.roms.n > 0}<p class="dim small" data-pk="rom-hinweis">{t("paketui-roms-enthalten")}</p>{/if}
            {#if p.projectDir}<p class="small" data-pk="extern-hinweis">{t("paketui-extern-hinweis", { ordner: p.projectDir })}</p>{/if}
            <p class="dim small">{t("paketui-nicht-enthalten")}</p>
          </Kasten>
          <Kasten seite titel={t("paketui-dateien")}>
            <p class="dim small" data-pk="summe">{t("paketui-summe", { n: p.files.length, groesse: humanBytes(p.total) })}</p>
            <ul class="liste mono" data-pk="liste">
              {#each p.files.slice(0, MAX_ZEILEN) as [f, g] (f)}<li><span>{f}</span><span class="dim">{humanBytes(g)}</span></li>{/each}
              {#if p.files.length > MAX_ZEILEN}<li class="dim">{t("paketui-weitere", { n: p.files.length - MAX_ZEILEN })}</li>{/if}
            </ul>
          </Kasten>
        </div>
        <Kasten seite titel={t("paketui-pruefliste")} data={{ "data-pk": "pruefliste" }}>
          <p class="dim small">{t("paketui-zaehler", { w: warnZahl(), f: fehlerZahl() })}</p>
          {#if p.findings.length}
            <ul class="befunde">
              {#each p.findings as f, i (i)}
                <li data-pk-befund={f.kind}><span class={f.error ? "bad" : "warn"} aria-hidden="true">{f.error ? "●" : "▲"}</span>
                  <span class="grow">{t(`paketui-befund-${f.kind}`, { ort: `${f.extern ? "extern/" : ""}${f.file}${f.line ? `:${f.line}` : ""}`, von: f.from })}</span>
                  {#if f.line && !f.extern}<button type="button" class="btn" onclick={() => void zeigeBefund(f.file, f.line)}>{t("paketui-anzeigen")}</button>{/if}</li>
              {/each}
            </ul>
          {/if}
          <p class="dim small">{t("paketui-netz")}</p>
          {#if warnZahl() && !fehlerZahl()}<Switch bind:checked={exp.accepted} label={t("paketui-bestaetigen")} data={{ "data-pk": "bestaetigt" }} />{/if}
        </Kasten>
        {#if exp.error}<p class="bad" role="alert">{exp.error}</p>{/if}
      </div>
    {:else if exp.error}<p class="bad" role="alert">{exp.error}</p>{/if}
  {/snippet}
  {#snippet footer()}
    <span class="ziel">{t("paketui-datei", { name: exp.plan?.file ?? "" })}</span>
    <button type="button" class="btn" disabled={exp.busy} onclick={() => (exp.open = false)}>{t("paketui-abbrechen")}</button>
    <button type="button" class="btn pri" data-pk="save" disabled={!speicherbar()} onclick={() => void speichern()}>{t("paketui-speichern")}</button>
  {/snippet}
</Dialog>

<style>
  .aks { display: flex; flex-direction: column; gap: var(--s-2); font-size: var(--fs-3); }
  .pkg { display: flex; flex-direction: column; gap: var(--s-2); color: var(--text); }
  .kopf { display: flex; justify-content: space-between; align-items: center; gap: var(--s-2); flex-wrap: wrap; }
  .felder { display: flex; gap: 12px; flex-wrap: wrap; } .felder .pjfld { flex: 1 1 200px; } .felder .breit { flex: 3 1 320px; }
  .spalten { display: grid; grid-template-columns: repeat(auto-fit, minmax(290px, 1fr)); gap: 12px; }
  .grow { flex: 1; min-width: 0; }
  .liste, .befunde { list-style: none; margin: 0; padding: 0; overflow: auto; max-height: 200px; font-size: var(--fs-2); }
  .liste li { display: flex; justify-content: space-between; gap: 12px; padding: var(--s-1) 0; border-bottom: 1px solid var(--line); overflow-wrap: anywhere; }
  .befunde li { display: flex; gap: 8px; align-items: center; padding: var(--s-1) 0; overflow-wrap: anywhere; }
  .ziel { margin-right: auto; align-self: center; color: var(--dim); font-size: var(--fs-2); overflow-wrap: anywhere; }
</style>
