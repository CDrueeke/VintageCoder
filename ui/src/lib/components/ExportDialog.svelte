<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { copyIntoSource, close, ex, includeIntoSource, mitLoader, mitRoutine, preview, saveToProject, setFormat, testInEmulator, braucht, ziele } from "../export.svelte";
  import Dialog from "./Dialog.svelte";
  import Leiste from "./Leiste.svelte";
  import type { Gruppe } from "./leiste";
  import Switch from "./Switch.svelte";
  import Auswahl from "./Auswahl.svelte";
  import Segment from "./Segment.svelte";
  import Kasten from "./Kasten.svelte";
  import { hinweis } from "../tip";
  import { t } from "../i18n.svelte";
  // Export (Mockup 12): Format, Name, Adresse, Umfang und Vorschau; „Als Include einfügen“ bindet die erzeugte Datei ein, „In Quelltext kopieren“ schreibt den Text selbst
  // an die Cursorzeile (ohne Include). Bei BASIC DATA auf Wunsch mit DATA-Loader: dann links die Einstellungen samt Belegung, rechts die Vorschau.
  let open = $state(false);
  $effect(() => { open = ex.open; });
  $effect(() => { if (!open && ex.open) close(); });
  // PLAY-Songs gibt es nur als BASIC-Programm (Format „data“ im Kern, eigene Beschriftung); alle anderen Medien bieten die fünf Formate
  const formats = $derived(ex.kind === "play" ? [{ id: "data", label: t("export-format-play") }] : ["asm", "inc", "bin", "prg", "data"].map((f) => ({ id: f, label: t(`export-format-${f}`) })));
  const tabs = $derived([{ id: "text", label: t("export-tab-text") }, ...(ex.format === "data" ? [] : [{ id: "hex", label: t("export-tab-hex") }])]);
  const gesamt = $derived(ex.files.reduce((a, f) => a + f[1], 0));
  const ok = $derived(ex.error === null && ex.name.trim() !== "");
  const zieleListe = $derived(ziele());
  const geladen = $derived(mitLoader());
  // zwei Spalten nur, wo es den Loader gibt; sonst der Schalter für die Einleseroutine
  const zwei = $derived(ex.format === "data" && ex.kind !== "play" && !!ex.info && !ex.info.routine);
  const alt = $derived(ex.format === "data" && !!ex.info?.routine);
  const b = $derived(ex.info);
  // Fuß: „Abbrechen“ (ohne Rang) weicht nie; die Aktionen stehen in einer Leiste (11.20): eine Zeile, was nicht passt (Zoom, schmales Fenster), weicht ins Menü „⋯“,
  // zuerst „Als Include einfügen“, dann „Im Emulator testen“, zuletzt „In Projekt speichern“; der Hauptknopf „In Quelltext kopieren“ bleibt (dev#148)
  const mitQuelltext = $derived(ex.format === "asm" || ex.format === "data");
  const fussAktionen: Gruppe[] = $derived([{ id: "export", aktionen: [
    { id: "abbrechen", label: t("dialog-abbrechen"), text: t("dialog-abbrechen"), run: close },
    { id: "test", label: t("export-testen"), text: t("export-testen"), rang: 2, gesperrt: !ok, data: { "data-ex": "test" }, run: () => void testInEmulator() },
    { id: "save", label: t("export-speichern"), text: t("export-speichern"), rang: 3, gesperrt: !ok, data: { "data-ex": "save" }, run: () => void saveToProject() },
    ...(mitQuelltext ? [
      { id: "include", label: t("export-include"), text: t("export-include"), rang: 1, gesperrt: !ok || !zieleListe.length, data: { "data-ex": "include" }, run: () => void includeIntoSource() },
      { id: "copy", label: t("export-kopieren"), text: t("export-kopieren"), haupt: true, gesperrt: !ok || !zieleListe.length, data: { "data-ex": "copy" }, run: () => void copyIntoSource() },
    ] : []),
  ] }]);
</script>

{#snippet zielFeld()}
  <div class="fld"><span class="lbl">{t("export-ziel")}</span>
    {#if zieleListe.length}<Auswahl value={ex.target} optionen={zieleListe.map((z) => ({ id: z, label: z }))} label={t("export-ziel")} onchange={(id) => { ex.target = String(id); void preview(); }} data={{ "data-ex": "ziel" }} />
    {:else}<span class="small warn">{t("export-kein-ziel")}</span>{/if}</div>
{/snippet}

{#if ex.open}
  <Dialog bind:open title={t("export-titel")} wide>
    {#snippet children()}
      <p class="small dim mono">{ex.rel}</p>
      <div class="fld"><span class="lbl">{t("export-format")}</span><Segment items={formats} value={ex.format} onselect={(id) => setFormat(id)} label={t("export-format")} small /></div>
      <div class="teile" class:zwei>
        <div class="links">
          <div class="row2">
            <label class="fld"><span class="lbl">{t("export-name")}</span><input class="inp mono" data-ex="name" bind:value={ex.name} oninput={() => void preview()} /></label>
            {#if braucht(ex.format) || mitRoutine()}
              <label class="fld"><span class="lbl">{ex.format === "prg" ? t("export-ladeadresse") : t("export-adresse")}</span><input class="inp mono" data-ex="addr" bind:value={ex.addr} oninput={() => void preview()} aria-invalid={ex.error !== null && /dresse/.test(ex.error)} /></label>
            {/if}
            <!-- mit den Loader-Einstellungen steht das Ziel oben, damit es auch in kleinen Fenstern sichtbar bleibt -->
            {#if zwei}{@render zielFeld()}{/if}
          </div>
          {#if alt}
            <Switch checked={ex.routine} gesteuert label={t("export-routine")} onchange={(on) => { ex.routine = on; void preview(); }} data={{ "data-ex": "routine" }} />
            {#if ex.routine}<p class="small dim">{t("export-routine-hinweis")}</p>{/if}
            <!-- über „Mit Loader einfügen …“ geöffnet: sagen, warum es hier keinen Loader gibt -->
            {#if ex.loader && b?.locked}<p class="small dim" data-ex="kein-loader">{b.locked}</p>{/if}
          {/if}
          {#if zwei}
          <div class="schalter">
            <span use:hinweis={b?.locked ?? undefined}><Switch checked={geladen} gesteuert disabled={!!b?.locked} label={t("export-loader")} onchange={(on) => { ex.loader = on; void preview(); }} data={{ "data-ex": "loader" }} /></span>
          {#if geladen}
            <Switch checked={ex.activate} gesteuert label={t("export-loader-aktivieren")} onchange={(on) => { ex.activate = on; void preview(); }} data={{ "data-ex": "aktivieren" }} />
          {/if}
          </div>
          {/if}
          {#if geladen}
            <p class="small dim" data-ex="experimentell">{t("export-loader-experimentell")}</p>
            <div class="fld"><span class="lbl">{t("export-loader-platz")}</span><Segment items={[{ id: "auto", label: t("export-loader-platz-auto") }, { id: "eigen", label: t("export-loader-platz-eigen") }]} value={ex.platz} onselect={(id) => { ex.platz = id as "auto" | "eigen"; void preview(); }} label={t("export-loader-platz")} small /></div>
            {#if ex.platz === "eigen"}
              <label class="fld"><span class="lbl">{t("export-adresse")}</span><input class="inp mono" data-ex="at" bind:value={ex.at} oninput={() => void preview()} aria-invalid={!!b?.addrError} />
                {#if b?.addrError}<span class="small bad" data-ex="at-fehler">● {b.addrError}</span>{/if}</label>
            {/if}
            {#if b?.targets}
              <div data-ex="belegung"><Kasten titel={t("export-loader-belegung")}>
                <dl class="bel">
                  <dt>{t("export-loader-ziel")}</dt><dd class="mono">{b.targets.join(", ")}</dd>
                  <dt>{t("export-loader-schutz")}</dt><dd class="mono">{b.protect ?? t("export-loader-ohne-schutz")}</dd>
                  {#if b.chars}<dt>{t("export-loader-zeichen")}</dt><dd data-ex="zeichen">{t("export-loader-zeichen-gekuerzt", { n: b.chars })}</dd>{/if}
                  <dt>{t("export-loader-frei")}</dt><dd>{t("export-loader-byte", { n: b.free ?? 0 })}</dd>
                  <dt>{t("export-loader-zuwachs")}</dt><dd>+ {t("export-loader-byte", { n: b.growth ?? 0 })}</dd>
                  <dt>{t("export-loader-ladezeit")}</dt><dd>{t("export-loader-sekunden", { n: b.seconds ?? 0 })}</dd>
                  <dt>{t("export-loader-aufruf")}</dt><dd class="mono">{b.call}</dd>
                </dl>
                {#if b.estimated}<p class="small dim">{t("export-loader-geschaetzt")}</p>{/if}
                {#each b.warnings ?? [] as w (w)}<p class="small warn" data-ex="warn">▲ {t("export-loader-warnung")}: {w}</p>{/each}
              </Kasten></div>
            {/if}
          {/if}
        </div>
        <div class="rechts">
          <div class="tabs"><Segment items={tabs} value={ex.tab} onselect={(id) => (ex.tab = id as "text" | "hex")} label={t("export-vorschau")} small /></div>
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <pre class="vor mono" data-ex="vorschau" tabindex="0" aria-label={t("export-vorschau")}>{ex.tab === "hex" ? (ex.hex || t("export-keine-binaer")) : ex.text}</pre>
          <!-- ein Fehler zur eigenen Adresse steht schon unter ihrem Feld -->
          {#if !(geladen && b?.addrError)}<p class="small" class:bad={ex.error !== null} data-ex="status" role="status">{ex.error ? `● ${ex.error}` : t("export-bereit", { n: ex.files.length, bytes: gesamt })}</p>{/if}
          {#if ex.files.length}<ul class="small dim files">{#each ex.files as f (f[0])}<li class="mono">{f[0]} · {f[1]} B</li>{/each}</ul>{/if}
          {#if !zwei}{@render zielFeld()}{/if}
          {#if ex.message}<p class="small" class:bad={!ex.ok} role="status" data-ex="meldung">{ex.message}</p>{/if}
        </div>
      </div>
  {/snippet}
    {#snippet footer()}
      <Leiste gruppen={fussAktionen} label={t("export-aktionen")} rechtsbuendig />
    {/snippet}
  </Dialog>
{/if}

<style>
  .fld { display: flex; flex-direction: column; gap: 4px; margin: 8px 0; min-width: 0; } .lbl { color: var(--dim); font-size: var(--fs-1); letter-spacing: 0.05em; text-transform: uppercase; }
  .row2 { display: flex; gap: 12px; flex-wrap: wrap; } .row2 .fld { flex: 1; min-width: 140px; }
  .inp { width: 100%; } .small { font-size: var(--fs-2); margin: 4px 0; } .dim { color: var(--dim); } .bad { color: var(--err); } .warn { color: var(--warn); }
  .tabs { margin: 8px 0 4px; } .vor { margin: 0; background: var(--codebg); border: 1px solid var(--line2); border-radius: var(--r-ctl); padding: var(--s-2); max-height: 240px; min-height: 90px; overflow: auto; font-size: var(--fs-2); white-space: pre; }
  .files { margin: 4px 0; padding-left: 16px; }
  .teile, .links, .rechts { display: flex; flex-direction: column; min-width: 0; }
  .schalter { display: flex; flex-direction: column; align-items: flex-start; gap: var(--s-2); }
  .bel { display: grid; grid-template-columns: max-content minmax(0, 1fr); gap: var(--s-1) var(--s-3); margin: 0; font-size: var(--fs-2); } .bel dt { color: var(--dim); } .bel dd { margin: 0; color: var(--text); overflow-wrap: anywhere; }
  /* mit Loader-Einstellungen: zwei Spalten, die Vorschau bekommt den Rest und die Höhe der linken Spalte; reicht die Breite nicht (auch durch den Oberflächen-Zoom,
     den Media-Abfragen nicht sehen), bricht die Vorschau darunter um */
  .teile.zwei { flex-direction: row; flex-wrap: wrap; column-gap: 16px; align-items: stretch; }
  .zwei .links { flex: 1 0 340px; }
  .zwei .rechts { flex: 999 1 260px; }
  .zwei .vor { flex: 1 1 240px; max-height: none; min-height: 240px; height: 0; }
</style>
