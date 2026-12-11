<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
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
          <label class="pjfld breit"><span class="l">{t("paketui-beschreibung")}</span><input class="pjin" data-pk="beschreibung" bind:value={exp.o.description} /></label>
          <label class="pjfld"><span class="l">{t("paketui-lizenz")}</span><input class="pjin" data-pk="lizenz" bind:value={exp.o.license} /></label>
        </div>
        {#if exp.vorgabe === "fehlerbericht"}
          <label class="pjfld"><span class="l">{t("paketui-bericht")}</span><textarea class="pjin" rows="2" data-pk="bericht" bind:value={exp.o.report}></textarea></label>
        {/if}
        <div class="spalten">
          <section class="pjc" aria-label={t("paketui-umfang")}>
            <h3>{t("paketui-umfang")}</h3>
            <label class="chk"><input type="checkbox" checked disabled />{t("paketui-immer")}</label>
            <label class="chk"><input type="checkbox" data-pk="build" checked={exp.o.build} onchange={(e) => setUmfang("build", e.currentTarget.checked)} />{t("paketui-bauergebnisse")}</label>
            <label class="chk"><input type="checkbox" data-pk="disks" checked={exp.o.disks} disabled={p.disks === 0} onchange={(e) => setUmfang("disks", e.currentTarget.checked)} />{t("paketui-disketten", { n: p.disks })}</label>
            <label class="chk"><input type="checkbox" data-pk="roms" checked={exp.o.roms && p.roms.n > 0} disabled={p.roms.n === 0} onchange={(e) => setUmfang("roms", e.currentTarget.checked)} />{t("paketui-roms", { n: p.roms.n, groesse: humanBytes(p.roms.bytes) })}</label>
            {#if exp.o.roms && p.roms.n > 0}<p class="dim small" data-pk="rom-hinweis">{t("paketui-roms-enthalten")}</p>{/if}
            {#if p.projectDir}<p class="small" data-pk="extern-hinweis">{t("paketui-extern-hinweis", { ordner: p.projectDir })}</p>{/if}
            <p class="dim small">{t("paketui-nicht-enthalten")}</p>
          </section>
          <section class="pjc" aria-label={t("paketui-dateien")}>
            <h3>{t("paketui-dateien")}<span class="sp"></span><span class="dim small" data-pk="summe">{t("paketui-summe", { n: p.files.length, groesse: humanBytes(p.total) })}</span></h3>
            <ul class="liste mono" data-pk="liste">
              {#each p.files.slice(0, MAX_ZEILEN) as [f, g] (f)}<li><span>{f}</span><span class="dim">{humanBytes(g)}</span></li>{/each}
              {#if p.files.length > MAX_ZEILEN}<li class="dim">{t("paketui-weitere", { n: p.files.length - MAX_ZEILEN })}</li>{/if}
            </ul>
          </section>
        </div>
        <section class="pjc" data-pk="pruefliste" aria-label={t("paketui-pruefliste")}>
          <h3>{t("paketui-pruefliste")}<span class="dim small">{t("paketui-zaehler", { w: warnZahl(), f: fehlerZahl() })}</span></h3>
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
          {#if warnZahl() && !fehlerZahl()}<label class="chk"><input type="checkbox" data-pk="bestaetigt" bind:checked={exp.accepted} />{t("paketui-bestaetigen")}</label>{/if}
        </section>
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
  .pkg { display: flex; flex-direction: column; gap: 10px; color: var(--text); }
  .kopf { display: flex; justify-content: space-between; align-items: center; gap: 10px; flex-wrap: wrap; }
  .felder { display: flex; gap: 12px; flex-wrap: wrap; } .felder .pjfld { flex: 1 1 200px; } .felder .breit { flex: 3 1 320px; }
  .spalten { display: grid; grid-template-columns: repeat(auto-fit, minmax(290px, 1fr)); gap: 12px; }
  .chk { display: flex; gap: 8px; align-items: center; font-size: 13px; }
  .sp, .grow { flex: 1; min-width: 0; }
  .liste, .befunde { list-style: none; margin: 0; padding: 0; overflow: auto; max-height: 200px; font-size: 12.5px; }
  .liste li { display: flex; justify-content: space-between; gap: 12px; padding: 3px 0; border-bottom: 1px solid var(--line); overflow-wrap: anywhere; }
  .befunde li { display: flex; gap: 8px; align-items: center; padding: 2px 0; overflow-wrap: anywhere; }
  .ziel { margin-right: auto; align-self: center; color: var(--dim); font-size: 12px; overflow-wrap: anywhere; }
</style>
