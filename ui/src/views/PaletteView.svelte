<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Slider from "../lib/components/Slider.svelte";
  import { openExport } from "../lib/export.svelte";
  import { answerAsk, fertig, openPalette, pal, paletteDateien, paletteRedo, paletteUndo, pickPalette, savePalette, setHex, setKanal, setSel, standardPalette } from "../lib/palette.svelte";
  import Dialog from "../lib/components/Dialog.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import Rahmen from "../lib/components/Rahmen.svelte";
  import Kasten from "../lib/components/Kasten.svelte";
  import { dateiaktionen } from "../lib/components/dateiaktionen";
  import type { Gruppe } from "../lib/components/leiste";
  import { runCommand } from "../lib/commands";
  import { ui } from "../lib/state.svelte";
  import { t } from "../lib/i18n.svelte";
  // Palette-Editor im gemeinsamen Rahmen (DESIGN.md §4): Datei-Aktionen in der Kopfzeile, eine Werkzeugleiste, das Farbraster (16 Spalten, Auswahlliste mit einer Option je Farbe, Roving Focus) als
  // Arbeitsfläche, Seitenspalte (Mischer = Werkzeug, Palette = Dokument, Einsatz und Ausgabe = Info). Eine eigene Liste gibt es nicht: die Farben sind die Fläche, die Datei wählt der Projektbaum.
  const v = $derived(pal.view);
  const dateien = $derived(paletteDateien(ui.project?.tree));
  const COLS = 16;
  let askOpen = $state(false);
  $effect(() => { askOpen = pal.ask !== null; });
  $effect(() => { if (!askOpen && pal.ask) void answerAsk("cancel"); });
  const hexKurz = (i: number) => "$" + i.toString(16).toUpperCase().padStart(2, "0");
  let fokus = $state(0); let zellen: HTMLElement[] = [];
  $effect(() => { if (v) fokus = v.sel; });
  function waehle(i: number, fokussieren: boolean) { if (!v || i < 0 || i >= v.count) return; fokus = i; if (fokussieren) zellen[i]?.focus(); if (i !== v.sel) void setSel(i); }
  function taste(e: KeyboardEvent) {
    if (!v) return;
    const d = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : e.key === "ArrowDown" ? COLS : e.key === "ArrowUp" ? -COLS : e.key === "Home" ? -fokus : e.key === "End" ? v.count - 1 - fokus : e.key === "PageDown" ? COLS * 4 : e.key === "PageUp" ? -COLS * 4 : 0;
    if (!d) return; e.preventDefault(); e.stopPropagation(); waehle(Math.max(0, Math.min(v.count - 1, fokus + d)), true);
  }
  let hexText = $state(""); let hexOk = $state(true);
  $effect(() => { if (v) { hexText = v.hex.toUpperCase(); hexOk = true; } });
  const hexGueltig = (s: string) => /^#?[0-9a-fA-F]{6}$/.test(s.trim());
  function hexEingabe() { hexOk = hexGueltig(hexText); if (hexOk) void setHex(hexText.trim().startsWith("#") ? hexText.trim() : "#" + hexText.trim()); }
  const kanaele = $derived(v ? [{ k: 0, label: t("palette-rot"), farbe: "255,0,0", wert: v.rgb[0] }, { k: 1, label: t("palette-gruen"), farbe: "0,255,0", wert: v.rgb[1] }, { k: 2, label: t("palette-blau"), farbe: "0,0,255", wert: v.rgb[2] }] : []);
  const kindLabel = (k: string) => k === "sprite" ? t("palette-art-sprite") : k === "pmg" ? t("palette-art-pmg") : k === "charset" ? t("palette-art-zeichensatz") : k === "tiles" ? t("palette-art-kacheln") : t("palette-art-bildschirm");
  // Die im Baum gewählte Datei ist die geöffnete (auch nach „Abbrechen“ der Rückfrage)
  const rel = $derived(v?.rel ?? null);
  $effect(() => { if (rel && pal.ask === null) ui.selected = rel; });
  /** ② Datei-Aktionen: nur hier (DESIGN.md §4) */
  const datei = $derived<Gruppe[]>(!v ? [] : dateiaktionen({
    rel: v.rel, dirty: v.dirty,
    oeffnen: { label: t("palette-leer-oeffnen"), run: () => void pickPalette() },
    exportieren: () => { if (pal.docId !== null) void openExport(pal.docId); },
    speichern: () => void savePalette(),
  }));
  /** ③ Werkzeugleiste: Setzen · Rückgängig */
  const werkzeuge = $derived<Gruppe[]>(!v ? [] : [
    { id: "setzen", label: t("palette-werkzeuge"), aktionen: [{ id: "standard", label: t("palette-standard"), text: t("palette-standard"), data: { "data-act": "standard" }, run: () => void standardPalette() }] },
    { id: "verlauf", aktionen: [
      { id: "undo", label: t("cmd-rueckgaengig"), icon: "undo", rang: 80, gesperrt: !v.canUndo, data: { "data-act": "undo" }, run: () => void paletteUndo() },
      { id: "redo", label: t("cmd-wiederholen"), icon: "redo", rang: 80, gesperrt: !v.canRedo, data: { "data-act": "redo" }, run: () => void paletteRedo() },
    ] },
  ]);
</script>

{#if !v}
  <div class="blank" data-tour="rahmen.flaeche">
    <Icon name="grid" size={28} />
    <h2>{t("palette-leer-titel")}</h2>
    {#if !ui.project}<p>{t("palette-leer-kein-projekt")}</p>
    {:else}
      <p>{t("palette-leer-text")}</p>
      {#if dateien.length}<ul class="files" aria-label={t("palette-pal-dateien")}>{#each dateien as f (f)}<li><button type="button" class="btn" data-pal="open" onclick={() => void openPalette(f)}>{f}</button></li>{/each}</ul>
      {:else}<p class="dim small">{t("palette-keine-dateien")}</p>{/if}
      <div class="row"><button type="button" class="btn pri" onclick={() => void pickPalette()}>{t("palette-leer-oeffnen")}</button></div>
    {/if}
  </div>
{:else}
  <Rahmen fenster="palette" label={t("view-title-palette")} art={t("palette-art-marke")} name={v.name || v.title.replace(/\.vcpal$/i, "")} ungespeichert={v.dirty} masse={t("palette-anzahl", { n: v.count })} {datei} {werkzeuge} flaecheLabel={t("palette-raster-titel")}>
    {#snippet flaeche()}
      <div class="rk-pass">
        <div class="raster" role="listbox" aria-label={t("palette-raster-label", { n: v.count })} tabindex="-1" onkeydown={taste} style={`grid-template-columns:repeat(${COLS}, minmax(0, 1fr));width:min(100cqw, 100cqh * ${COLS / Math.ceil(v.count / COLS)}, 640px)`}>
          {#each v.entries as c, i (i)}
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <div role="option" class="fz" class:on={i === v.sel} bind:this={zellen[i]} tabindex={i === fokus ? 0 : -1} aria-selected={i === v.sel} aria-setsize={v.count} aria-posinset={i + 1}
              aria-label={t("palette-farbe-ansage", { n: i, hex: hexKurz(i), farbe: c.toUpperCase() })} data-pal="farbe" data-i={i} style={`background:${c}`} onclick={() => waehle(i, true)}></div>
          {/each}
        </div>
      </div>
    {/snippet}

    {#snippet seite()}
      <Kasten titel={t("palette-kasten-mischer")} art="werkzeug">
        <div class="rk-zeile"><b>{t("palette-farbe-titel", { n: v.sel })}</b><span class="mono rk-dim">{hexKurz(v.sel)}</span></div>
        <div class="swatch" data-pal="swatch" style={`background:${v.hex}`} role="img" aria-label={t("palette-farbfeld", { hex: v.hex.toUpperCase() })}></div>
        <div class="regler" role="group" aria-label={t("palette-regler")}>
          {#each kanaele as c (c.k)}
            <label class="rg"><span class="rk-dim">{c.label}</span>
              <Slider nur breite="voll" min={0} max={255} value={c.wert} label={c.label} farbe={c.farbe} data={{ "data-pal": `kanal-${c.k}` }}
                oninput={(n) => void setKanal(c.k, n)} onchange={() => void fertig()} />
              <span class="wert mono" data-pal={`wert-${c.k}`}>{c.wert}</span></label>
          {/each}
        </div>
        <label class="rk-feld"><span class="rk-dim">{t("palette-hexwert")}</span>
          <input class="inp mono" data-pal="hex" aria-label={t("palette-hexwert")} aria-invalid={!hexOk} bind:value={hexText} onchange={hexEingabe} oninput={() => (hexOk = hexGueltig(hexText))} /></label>
        {#if !hexOk}<p class="rk-text bad" role="status">{t("palette-hex-ungueltig")}</p>{/if}
      </Kasten>

      <Kasten titel={t("palette-art-marke")} art="dokument">
        <dl class="rk-werte"><dt>{t("palette-kasten-name")}</dt><dd>{v.name || v.title.replace(/\.vcpal$/i, "")}</dd><dt>{t("palette-kasten-farben")}</dt><dd>{v.count}</dd></dl>
      </Kasten>

      <Kasten titel={t("palette-kasten-werte")} art="info">
        <h4 class="kapitel">{t("palette-im-einsatz")}</h4>
        {#if v.uses.length}<ul class="uses" data-pal="einsatz">{#each v.uses as u (u.file)}<li><button type="button" class="lnk" onclick={() => void runCommand(`file:${u.file}`)}>{u.file}</button> <span class="rk-dim">{kindLabel(u.kind)}</span></li>{/each}</ul>
        {:else}<p class="rk-text dim" data-pal="einsatz">{t("palette-nicht-im-einsatz")}</p>{/if}
        <h4 class="kapitel">{t("palette-ausgabe")}</h4>
        <p class="rk-text dim">{t("palette-ausgabe-text", { n: v.bytes })}</p>
      </Kasten>
    {/snippet}

    {#snippet fuss()}
      <span data-pal="fuss">{t("palette-fuss", { name: v.title, n: v.sel, hex: hexKurz(v.sel), count: v.count })}</span>
    {/snippet}
  </Rahmen>
{/if}

{#if askOpen}
  <Dialog bind:open={askOpen} title={t("palette-frage-titel")}>
    {#snippet children()}<p>{t("sprite-frage-text", { name: v?.title ?? "" })}</p>{/snippet}
    {#snippet footer()}
      <button type="button" class="btn" onclick={() => void answerAsk("cancel")}>{t("dialog-abbrechen")}</button>
      <button type="button" class="btn" data-ask="discard" onclick={() => void answerAsk("discard")}>{t("close-verwerfen")}</button>
      <button type="button" class="btn pri" data-ask="save" onclick={() => void answerAsk("save")}>{t("close-speichern")}</button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .blank { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: var(--s-2); color: var(--dim); text-align: center; padding: var(--s-4); }
  .blank h2 { color: var(--text); font-size: var(--fs-5); } .blank p { max-width: 420px; } .row { display: flex; gap: var(--s-2); flex-wrap: wrap; } .files { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--s-1); }
  .raster { display: grid; gap: var(--s-1); } .fz { aspect-ratio: 1; border-radius: var(--r-sm); border: 1px solid var(--swborder); cursor: pointer; min-width: 0; }
  .fz.on { outline: 2px solid var(--accent); outline-offset: 2px; } .fz:focus-visible { outline: 3px solid var(--accent2); outline-offset: 2px; }
  .swatch { height: 72px; border-radius: var(--r-card); border: 1px solid var(--swborder); flex: none; }
  .regler { display: flex; flex-direction: column; gap: var(--s-2); } .rg { display: grid; grid-template-columns: 44px 1fr 34px; align-items: center; gap: var(--s-2); } .wert { text-align: right; font-size: var(--fs-2); }
  .small { font-size: var(--fs-2); margin: 0; } .dim { color: var(--dim); } .bad { color: var(--err); } .uses { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--s-1); font-size: var(--fs-2); }
  .lnk { background: none; border: 0; padding: 0; color: var(--accent2); text-decoration: underline; cursor: pointer; font: inherit; }
</style>
