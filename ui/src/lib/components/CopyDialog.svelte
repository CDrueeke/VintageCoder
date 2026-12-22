<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { humanBytes, kop, pickCopyDir, runCopy, setCopy } from "../kopieren.svelte";
  import { t } from "../i18n.svelte";
  import Dialog from "./Dialog.svelte";
  import Switch from "./Switch.svelte";
  import Auswahl from "./Auswahl.svelte";
  // Projekt kopieren: Name der Kopie, Speicherort, Build-Ordner und Versionsgeschichte mitkopieren, danach öffnen
  function key(e: KeyboardEvent) { if (e.key === "Enter" && (e.target as HTMLElement).tagName === "INPUT" && !kop.problem) { e.preventDefault(); void runCopy(); } }
</script>

<Dialog bind:open={kop.open} title={t("kopierdlg-projekt-kopieren")}>
  {#snippet children()}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="kp" onkeydown={key}>
      <p class="mono small">{t("kopierdlg-quelle-p1", { p1: kop.src })}</p>
      <label class="fld"><span>{t("kopierdlg-name-der-kopie")}</span><input class="inp" value={kop.name} aria-invalid={!!kop.problem} oninput={(e) => setCopy("name", e.currentTarget.value)} /></label>
      <div class="fld"><span>{t("kopierdlg-speicherort")}</span><div class="row"><!-- design-ok: Zielpfad, abgeschnitten --><span class="mono small grow" title={kop.dir}>{kop.dir}</span><button type="button" class="btn" onclick={() => void pickCopyDir()}>{t("kopierdlg-waehlen")}</button></div></div>
      {#if kop.systems.length}
      <div class="fld"><span>{t("kopierdlg-system")}</span><Auswahl value={kop.system} optionen={[{ id: "", label: t("kopierdlg-system-wie-original") }, ...kop.systems.map((x) => ({ id: x.id, label: x.name }))]} label={t("kopierdlg-system")} onchange={(id) => setCopy("system", String(id))} data={{ "data-kop": "system" }} /></div>
      {#if kop.system}<p class="dim small" data-kop="system-hinweis">{t("kopierdlg-system-hinweis-lang")}</p>{/if}
      {/if}
      <Switch checked={kop.withBuild} gesteuert label={t("kopierdlg-bauordner-build-mitkopieren")} onchange={(on) => setCopy("withBuild", on)} data={{ "data-kop": "build" }} />
      <Switch checked={kop.withGit} gesteuert label={t("kopierdlg-versionsgeschichte-git-mitkopieren")} onchange={(on) => setCopy("withGit", on)} data={{ "data-kop": "git" }} />
      <Switch checked={kop.after} gesteuert label={t("kopierdlg-danach-die-kopie-oeffnen")} onchange={(on) => setCopy("after", on)} data={{ "data-kop": "danach" }} />
      {#if kop.problem}<p class="err" role="alert">{kop.problem}</p>
      {:else if kop.info}<p class="dim small">{t("kopierdlg-n-dateien-p2-werden-kopiert", { n: kop.info.files, p2: humanBytes(kop.info.bytes) })}</p>{/if}
      {#if kop.error}<p class="err" role="alert">{kop.error}</p>{/if}
    </div>
  {/snippet}
  {#snippet footer()}
    <button type="button" class="btn" disabled={kop.busy} onclick={() => (kop.open = false)}>{t("kopierdlg-abbrechen")}</button>
    <button type="button" class="btn pri" disabled={!!kop.problem || kop.busy} onclick={() => void runCopy()}>{kop.busy ? t("kopierdlg-kopiert") : t("kopierdlg-kopieren")}</button>
  {/snippet}
</Dialog>

<style>
  .kp { color: var(--text); min-width: min(440px, var(--dlg-innen)); }
  .fld { display: flex; flex-direction: column; gap: 4px; margin: 0 0 var(--s-2); } .fld > span { font-size: var(--fs-1); color: var(--dim); }
  .row { display: flex; align-items: center; gap: 8px; } .grow { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .small { font-size: var(--fs-1); margin: 0 0 8px; } .dim { color: var(--dim); } .err { color: var(--err); margin: var(--s-1) 0 0; }
</style>
