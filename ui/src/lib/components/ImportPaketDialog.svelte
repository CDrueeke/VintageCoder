<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Kasten from "./Kasten.svelte";
  import { entpacken, imp, importGeschlossen, ordnerWaehlen, setName } from "../paket.svelte";
  import { humanBytes } from "../kopieren.svelte";
  import { t } from "../i18n.svelte";
  import Dialog from "./Dialog.svelte";
  // „Paket öffnen“: Angaben und Inhalt vor dem Entpacken; Zielordner immer neu
  const MAX_ZEILEN = 300;
  $effect(() => { if (!imp.open && imp.info) importGeschlossen(); });
  const kurz = (id: string): string => (id.length > 20 ? `${id.slice(0, 11)}…${id.slice(-4)}` : id);
  function key(e: KeyboardEvent) { if (e.key === "Enter" && (e.target as HTMLElement).tagName === "INPUT") { e.preventDefault(); void entpacken(); } }
</script>

<Dialog bind:open={imp.open} title={t("paketui-oeffnen-kopf")} wide>
  {#snippet children()}
    {#if imp.info}
      {@const i = imp.info}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="pkg" data-pk="import" onkeydown={key}>
        <p class="kopf"><span class="mono">{i.file}</span> · {t("paketui-geprueft")}</p>
        <div class="spalten">
          <Kasten seite titel={t("paketui-angaben")}>
            <dl>
              <dt>{t("paketui-name")}</dt><dd>{i.name}</dd>
              <dt>{t("paketui-zielsystem")}</dt><dd>{i.systems.map((s) => s.name).join(", ")}</dd>
              <dt>{t("paketui-erzeugt-mit")}</dt><dd>VintageCoder {i.version}</dd>
              <dt>{t("paketui-erstellt")}</dt><dd>{i.created}</dd>
              {#if i.license}<dt>{t("paketui-lizenz")}</dt><dd>{i.license}</dd>{/if}
              <dt>{t("paketui-format")}</dt><dd>{i.format}</dd>
              <dt>{t("paketui-inhalt")}</dt><dd>{t("paketui-summe", { n: i.files.length, groesse: humanBytes(i.total) })}</dd>
              <dt>{t("paketui-kennung")}</dt><!-- design-ok: Kennung, abgekürzt --><dd class="mono" title={i.id}>{kurz(i.id)}</dd>
            </dl>
            {#if i.description}<p class="dim small">{t("paketui-beschreibung-ist", { text: i.description })}</p>{/if}
          </Kasten>
          <Kasten seite titel={t("paketui-inhalt")}>
            <ul class="liste mono" data-pk="liste">
              {#each i.files.slice(0, MAX_ZEILEN) as [f, g] (f)}<li><span class="grow">{f}</span><span class="dim">{humanBytes(g)}</span><span class="dim art">{i.externals.includes(f) ? t("paketui-extern-marke") : i.romDirs.some((d) => f.startsWith(d)) ? "ROM" : ""}</span></li>{/each}
              {#if i.files.length > MAX_ZEILEN}<li class="dim">{t("paketui-weitere", { n: i.files.length - MAX_ZEILEN })}</li>{/if}
            </ul>
          </Kasten>
        </div>
        <div class="pjfld">
          <span class="l">{t("paketui-zielordner")}</span>
          <div class="pjrow">
            <!-- design-ok: Zielpfad, abgeschnitten --><span class="mono dim ort" title={imp.dir}>{imp.dirPretty}/</span>
            <input class="inp mono name" data-pk="name" aria-label={t("paketui-ordnername")} aria-invalid={!!imp.problem} value={imp.name} oninput={(e) => setName(e.currentTarget.value)} />
            <button type="button" class="btn" data-pk="dir" onclick={() => void ordnerWaehlen()}>{t("paketui-aendern")}</button>
          </div>
        </div>
        <!-- nur solange der Vorschlag im Feld steht: sonst stimmt „Vorgeschlagen ist ein freier Name“ nicht -->
        {#if i.occupied && !imp.problem && imp.dir === i.dir && imp.name === i.suggested}<p class="warn" data-pk="taken">{t("paketui-belegt", { name: i.occupied })}</p>{/if}
        {#if imp.problem}<p class="bad" role="alert">{imp.problem}</p>{/if}
        {#if i.projectDir}<p data-pk="extern">{t("paketui-extern-namen", { ordner: i.projectDir })}</p>
        {:else if imp.name !== i.name}<p>{t("paketui-neuer-name")}</p>{/if}
        {#if i.romDirs.length}<p data-pk="roms">{t("paketui-roms-landen", { ordner: i.romDirs.join(", ") })}</p>{/if}
        {#each i.systems as s (s.name)}
          <p class="dim small">{t(s.installed ? "paketui-system-da" : "paketui-system-fehlt", { name: s.name })} · {t(s.emulator ? "paketui-emulator-da" : "paketui-emulator-fehlt", { name: s.name })}</p>
        {/each}
        <p class="dim small">{t("paketui-nichts-ausgefuehrt")}</p>
        {#if imp.error}<p class="bad" role="alert">{imp.error}</p>{/if}
      </div>
    {/if}
  {/snippet}
  {#snippet footer()}
    <button type="button" class="btn" disabled={imp.busy} onclick={() => (imp.open = false)}>{t("paketui-abbrechen")}</button>
    <button type="button" class="btn pri" data-pk="entpacken" disabled={!!imp.problem || imp.busy} onclick={() => void entpacken()}>{t("paketui-entpacken")}</button>
  {/snippet}
</Dialog>

<style>
  .pkg { display: flex; flex-direction: column; gap: var(--s-2); color: var(--text); }
  p { margin: 0; overflow-wrap: anywhere; }
  .spalten { display: grid; grid-template-columns: repeat(auto-fit, minmax(290px, 1fr)); gap: 12px; }
  dl { display: grid; grid-template-columns: max-content 1fr; gap: 4px 16px; margin: 0; } dt { color: var(--dim); } dd { margin: 0; overflow-wrap: anywhere; }
  .liste { list-style: none; margin: 0; padding: 0; overflow: auto; max-height: 250px; font-size: var(--fs-2); }
  .liste li { display: flex; gap: 12px; padding: var(--s-1) 0; border-bottom: 1px solid var(--line); overflow-wrap: anywhere; }
  .grow { flex: 1; min-width: 0; } .art { min-width: 34px; }
  .ort { min-width: 0; max-width: 55%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: var(--fs-2); } .name { flex: 1; min-width: 150px; }
  .warn { color: var(--warn); } .bad { color: var(--err); } .small { font-size: var(--fs-2); } .dim { color: var(--dim); }
</style>
