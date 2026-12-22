<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { hinweis } from "../lib/tip";
  import { flaecheAnmelden } from "../lib/ansicht";
  import { openExport } from "../lib/export.svelte";
  import { answerAsk, clearImage, flip, loadPng, loadTemplate, openSprite, pickSprite, resetChar, saveSprite, selectFrame, setColor, setNorm, setTool, shift, sp, spriteRedo, spriteUndo, zeichenBereiche, zeichensatzDateien, zoomFit, zoomStep } from "../lib/sprite.svelte";
  import NewSpriteDialog from "../lib/components/NewSpriteDialog.svelte";
  import CharGrid from "../lib/components/CharGrid.svelte";
  import FrameThumb from "../lib/components/FrameThumb.svelte";
  import PixelCanvas from "../lib/components/PixelCanvas.svelte";
  import Dialog from "../lib/components/Dialog.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import Segment from "../lib/components/Segment.svelte";
  import Rahmen from "../lib/components/Rahmen.svelte";
  import Kasten from "../lib/components/Kasten.svelte";
  import Auswahl from "../lib/components/Auswahl.svelte";
  import Zahlenfeld from "../lib/components/Zahlenfeld.svelte";
  import ColorGrid from "../lib/components/ColorGrid.svelte";
  import Farbwerte from "../lib/components/Farbwerte.svelte";
  import { dateiaktionen } from "../lib/components/dateiaktionen";
  import type { Aktion, Gruppe } from "../lib/components/leiste";
  import { ui } from "../lib/state.svelte";
  import { t } from "../lib/i18n.svelte";
  // Zeichensatz-Editor im gemeinsamen Rahmen (DESIGN.md §4): Datei-Aktionen in der Kopfzeile, eine Werkzeugleiste, Liste (alle Zeichen, Bereiche), 8×8-Raster mit den Nachbarzeichen,
  // Seitenspalte (Zeichenfarbe = Werkzeug, Zeichensatz = Dokument, Vorschau und Belegung = Info), Fußzeile (Zelle, Zeichen, Auswahl). Die Dateien wählt der Projektbaum.
  const v = $derived(sp.view?.kind === "charset" ? sp.view : null);
  const dateien = $derived(zeichensatzDateien(ui.project?.tree));
  let fit = $state(8);
  // Menübefehle zu dieser Fläche (dieselben Handlungen wie die Knöpfe der Werkzeugleiste)
  $effect(() => { if (!v) return; return flaecheAnmelden("zeichensatz", { zoom: (d) => zoomStep(d, fit), einpassen: zoomFit, raster: () => (sp.grid = !sp.grid) }); });
  const zoomPct = $derived((sp.zoom ?? fit) * 100);
  let askOpen = $state(false);
  $effect(() => { askOpen = sp.ask !== null; });
  $effect(() => { if (!askOpen && sp.ask) void answerAsk("cancel"); });
  const tools = [{ id: "pen", icon: "pen", key: "D", label: "pixel-werkzeug-stift" }, { id: "erase", icon: "eraser", key: "E", label: "pixel-werkzeug-radierer" }, { id: "pick", icon: "pipette", key: "I", label: "pixel-werkzeug-pipette" },
    { id: "fill", icon: "fill", key: "F", label: "pixel-werkzeug-fuellen" }, { id: "line", icon: "line", key: "L", label: "pixel-werkzeug-linie" }, { id: "rect", icon: "rect", key: "R", label: "pixel-werkzeug-rechteck" }, { id: "select", icon: "select", key: "S", label: "pixel-werkzeug-auswahl" }];
  const pfeile = [{ d: "l", icon: "shiftl", label: "sprite-links" }, { d: "r", icon: "shiftr", label: "sprite-rechts" }, { d: "u", icon: "shiftu", label: "sprite-oben" }, { d: "d", icon: "shiftd", label: "sprite-unten" }] as const;
  const normen = $derived([{ id: "project", label: t("sprite-ansicht-projekt") }, { id: "pal", label: "PAL" }, { id: "ntsc", label: "NTSC" }]);
  const hex = (i: number) => "$" + i.toString(16).toUpperCase().padStart(2, "0");
  const cur = $derived(v?.values[v.pv]);
  const nachbarn = $derived(v ? [v.fi - 1, v.fi, v.fi + 1].filter((i) => i >= 0 && i < v.frames) : []);

  // Bereiche: markieren einen Teil des Satzes in der Übersicht und springen zu dessen erstem Zeichen; „Frei“ nimmt von/bis
  let neu = $state(false);
  let bereichAnsage = $state(""); let bereich = $state<string | null>(null); let custom = $state<[number, number]>([0, 0]);
  const bereiche = $derived(v ? zeichenBereiche(v.target, v.frames) : []);
  const aktiv = $derived.by((): [number, number] | null => { if (!v || bereich === null) return null; if (bereich === "custom") return [Math.max(0, Math.min(custom[0], custom[1])), Math.min(v.frames - 1, Math.max(custom[0], custom[1]))]; const b = bereiche.find((x) => x.id === bereich); return b ? [b.von, b.bis] : null; });
  const marked = $derived(aktiv ? Array.from({ length: aktiv[1] - aktiv[0] + 1 }, (_, i) => aktiv[0] + i) : []);
  function waehleBereich(id: string, name: string) {
    bereich = bereich === id ? null : id; if (!v) return;
    if (bereich === "custom") custom = [v.fi, v.fi];
    if (aktiv) { void selectFrame(aktiv[0]); bereichAnsage = t("zeichensatz-bereich-ansage", { name, von: aktiv[0], bis: aktiv[1] }); }
  }
  let vorlageSel = $state("");
  $effect(() => { const c = v?.charset; if (c && !c.vorlagen.some((x) => x.ref === vorlageSel && !x.missing)) vorlageSel = c.vorlage || c.vorlagen.find((x) => !x.missing)?.ref || ""; });
  const abweichend = $derived(v?.charset?.geaendert ? v.charset.geaendert.filter(Boolean).length : 0);

  // Die im Baum gewählte Datei ist die geöffnete (auch nach „Abbrechen“ der Rückfrage)
  const rel = $derived(v?.rel ?? null);
  $effect(() => { if (rel && sp.ask === null) ui.selected = rel; });
  const masse = $derived(v ? [`${v.width} × ${v.height}`, v.modes?.[v.multicolor ? 1 : 0]?.label, t("zeichensatz-anzahl", { n: v.frames })].filter(Boolean).join(" · ") : "");
  const zeichen = $derived(v ? String.fromCharCode(v.target === "atari8" ? v.fi + 32 : v.fi >= 1 && v.fi <= 26 ? v.fi + 64 : v.fi >= 32 && v.fi < 64 ? v.fi : 63) : "");
  const rolle = $derived(cur?.role ? v?.slots.find((s) => s.key === cur.role) : undefined);

  /** ② Datei-Aktionen: nur hier (DESIGN.md §4) */
  const datei = $derived<Gruppe[]>(!v ? [] : dateiaktionen({
    rel: v.rel, dirty: v.dirty,
    neu: { label: t("zeichensatz-neu"), run: () => (neu = true) },
    oeffnen: { label: t("zeichensatz-leer-oeffnen"), run: () => void pickSprite(true) },
    importieren: { id: "png", label: t("sprite-png"), text: t("sprite-png"), tipp: t("sprite-png-tipp"), rang: 30, data: { "data-act": "png" }, run: () => void loadPng() },
    exportieren: () => { if (sp.docId !== null) void openExport(sp.docId); },
    speichern: () => void saveSprite(),
  }));
  /** ③ Werkzeugleiste: Zeichnen · Umformen · Rückgängig, rechts die Ansicht */
  const werkzeuge = $derived<Gruppe[]>(!v ? [] : [
    { id: "zeichnen", label: t("sprite-werkzeuge"), aktionen: tools.map((tl): Aktion => ({ id: tl.id, label: t(tl.label), icon: tl.icon, taste: tl.key, an: v.tool === tl.id, data: { "data-tool": tl.id }, run: () => void setTool(tl.id) })) },
    { id: "umformen", label: t("sprite-gruppe-umformen"), aktionen: [
      { id: "fliph", label: t("sprite-spiegeln-h"), icon: "fliph", taste: "X", rang: 40, data: { "data-act": "fliph" }, run: () => void flip("h") },
      { id: "flipv", label: t("sprite-spiegeln-v"), icon: "flipv", taste: "Y", rang: 40, data: { "data-act": "flipv" }, run: () => void flip("v") },
      ...pfeile.map((p): Aktion => ({ id: `shift-${p.d}`, label: t(p.label), icon: p.icon, rang: 20, data: { "data-shift": p.d }, run: () => void shift(p.d) })),
      { id: "leeren", label: t("zeichensatz-zeichen-leeren"), icon: "clear", rang: 15, data: { "data-act": "clear" }, run: () => void clearImage() },
    ] },
    { id: "verlauf", aktionen: [
      { id: "undo", label: t("cmd-rueckgaengig"), icon: "undo", rang: 80, gesperrt: !v.canUndo, data: { "data-act": "undo" }, run: () => void spriteUndo() },
      { id: "redo", label: t("cmd-wiederholen"), icon: "redo", rang: 80, gesperrt: !v.canRedo, data: { "data-act": "redo" }, run: () => void spriteRedo() },
    ] },
    { id: "ansicht", label: t("sprite-gruppe-ansicht"), rechts: true, aktionen: [
      { id: "grid", label: t("sprite-raster"), icon: "grid", taste: "G", rang: 65, an: sp.grid, data: { "data-act": "grid" }, run: () => (sp.grid = !sp.grid) },
      { id: "zoomout", label: t("sprite-zoom-minus"), icon: "zoomout", taste: "−", rang: 70, data: { "data-act": "zoomout" }, run: () => zoomStep(-1, fit) },
      { id: "zoomwert", label: t("sprite-kurz-zoom"), text: t("sprite-zoom-text", { z: String(zoomPct) }), anzeige: true, rang: 70, data: { "data-sp": "zoom" } },
      { id: "zoomin", label: t("sprite-zoom-plus"), icon: "zoomin", taste: "+", rang: 70, data: { "data-act": "zoomin" }, run: () => zoomStep(1, fit) },
      { id: "fit", label: t("sprite-zoom-einpassen"), icon: "max", taste: "0", rang: 60, an: sp.zoom === null, data: { "data-act": "fit" }, run: zoomFit },
    ] },
  ]);

  // Vorschau im Bild: ein Text in den Zeichen dieses Satzes (Bildschirmcodes: Atari nach ANTIC-Reihenfolge, die übrigen Systeme nach Commodore-Art)
  let text = $state(t("zeichensatz-vorschau-text"));
  let pv: HTMLCanvasElement | undefined = $state();
  const code = (ch: string, atari: boolean): number => { const a = ch.toUpperCase().charCodeAt(0); if (atari) return a >= 32 && a <= 95 ? a - 32 : 0; return a >= 65 && a <= 90 ? a - 64 : a >= 32 && a <= 63 ? a : 32; };
  $effect(() => {
    void [text, v?.thumbs, v?.scene, ui.theme, pv]; if (!pv || !v) return;
    const zeilen = text.split("\n").slice(0, 6); const cols = Math.max(14, ...zeilen.map((z) => z.length)); const k = 4; const zz = 8 * k, W = Math.min(cols, 40) * zz + 24, H = Math.max(zeilen.length, 2) * zz + 24; const dpr = window.devicePixelRatio || 1;
    pv.width = Math.round(W * dpr); pv.height = Math.round(H * dpr); pv.style.width = `${W}px`; pv.style.height = `${H}px`;
    const g = pv.getContext("2d"); if (!g) return; g.setTransform(dpr, 0, 0, dpr, 0, 0); g.fillStyle = v.scene.sky ?? "#3a3a7a"; g.fillRect(0, 0, W, H);
    const atari = v.target === "atari8"; const fg = v.thumbs[0]?.colors[1] ?? "#ffffff";
    zeilen.forEach((zl, r) => { [...zl.slice(0, 40)].forEach((ch, c) => { const th = v.thumbs[code(ch, atari)]; if (!th) return; g.fillStyle = th.colors[1] ?? fg; for (let y = 0; y < 8; y++) for (let x = 0; x < th.w; x++) if ((th.pixels[y * th.w + x] ?? 0) !== 0) g.fillRect(12 + c * zz + x * k * th.aspect, 12 + r * zz + y * k, k * th.aspect, k); }); });
  });
</script>

{#if !v}
  <div class="blank">
    <Icon name="chip" size={28} />
    <h2>{t("zeichensatz-leer-titel")}</h2>
    {#if !ui.project}<p>{t("zeichensatz-leer-kein-projekt")}</p>
    {:else}
      <p>{t("zeichensatz-leer-text")}</p>
      {#if dateien.length}<ul class="files" aria-label={t("zeichensatz-dateien")}>{#each dateien as f (f)}<li><button type="button" class="btn" data-cs="open" onclick={() => void openSprite(f)}>{f}</button></li>{/each}</ul>
      {:else}<p class="dim small">{t("zeichensatz-keine-dateien")}</p>{/if}
      <div class="row"><button type="button" class="btn pri" onclick={() => void pickSprite(true)}>{t("zeichensatz-leer-oeffnen")}</button><button type="button" class="btn" data-act="new" onclick={() => (neu = true)}>{t("zeichensatz-neu")}</button></div>
    {/if}
  </div>
{:else}
  <Rahmen fenster="zeichensatz" label={t("view-title-zeichensatz")} art={t("zeichensatz-marke")} name={v.title} ungespeichert={v.dirty} {masse} {datei} {werkzeuge} listeTitel={t("zeichensatz-uebersicht-titel")} flaecheLabel={t("zeichensatz-flaeche-label")}>
    {#snippet liste()}
      <div class="rk-kopf"><h3 class="kapitel">{t("zeichensatz-uebersicht-kurz")}</h3><span class="rk-anzahl">{t("zeichensatz-anzahl", { n: v.frames })}</span></div>
      <div class="gitter"><CharGrid view={v} {marked} changed={v.charset?.geaendert ?? null} /></div>
      <div class="rk-kopf"><h3 class="kapitel">{t("zeichensatz-bereiche")}</h3></div>
      <div class="rk-reihe" role="group" aria-label={t("zeichensatz-bereiche")} data-cs="bereiche">
        {#each bereiche as b (b.id)}<button type="button" class="btn tgl" class:on={bereich === b.id} aria-pressed={bereich === b.id} data-bereich={b.id} onclick={() => waehleBereich(b.id, t(b.label))}>{t(b.label)}</button>{/each}
        <button type="button" class="btn tgl" class:on={bereich === "custom"} aria-pressed={bereich === "custom"} data-bereich="custom" onclick={() => waehleBereich("custom", t("zeichensatz-bereich-frei"))}>{t("zeichensatz-bereich-frei")}</button>
      </div>
      <span class="sr-only" role="status" aria-live="polite">{bereichAnsage}</span>
      {#if bereich === "custom"}<div class="rk-reihe vonbis">
        <span class="rk-text dim">{t("zeichensatz-bereich-von")}</span><Zahlenfeld value={custom[0]} min={0} max={v.frames - 1} label={t("zeichensatz-bereich-von")} breite={48} data={{ "data-cs": "from" }} onchange={(n) => (custom = [n, custom[1]])} />
        <span class="rk-text dim">{t("zeichensatz-bereich-bis")}</span><Zahlenfeld value={custom[1]} min={0} max={v.frames - 1} label={t("zeichensatz-bereich-bis")} breite={48} data={{ "data-cs": "to" }} onchange={(n) => (custom = [custom[0], n])} />
      </div>{/if}
    {/snippet}

    {#snippet flaeche()}
      <PixelCanvas view={v} bind:fit marke={false} />
      <div class="rk-streifen" role="group" aria-label={t("zeichensatz-umgebung")}>
        <span class="kapitel">{t("zeichensatz-umgebung")}</span>
        {#each nachbarn as i (i)}{@const th = v.thumbs[i]!}
          <button type="button" class="nbtn" class:on={i === v.fi} data-cs="nachbar" data-i={i} aria-label={t("zeichensatz-ansage", { n: i, hex: hex(i) })} onclick={() => void selectFrame(i)}>
            <FrameThumb pixels={th.pixels} w={th.w} h={th.pixels.length / th.w} aspect={th.aspect} colors={th.colors} boxW={36} boxH={36} /><span class="rk-dim mono">{i}</span></button>{/each}
      </div>
    {/snippet}

    {#snippet seite()}
      <Kasten titel={t("sprite-kasten-zeichenfarbe")} art="werkzeug">
        <Farbwerte view={v} />
        {#if v.normChoice}<div class="rk-zeile"><span class="rk-dim">{t("sprite-ansicht")}</span><Segment items={normen} value={v.norm} onselect={(id) => void setNorm(id)} label={t("sprite-ansicht")} small /></div>{/if}
      </Kasten>

      <Kasten titel={t("zeichensatz-marke")} art="dokument">
        {#if cur?.role}
          <p class="rk-text dim">{t("sprite-farbe-fuer", { name: rolle?.label ?? cur.name })}</p>
          <div data-sp="palette"><ColorGrid palette={v.palette} value={rolle?.index ?? -1} label={t("sprite-farbe-fuer", { name: rolle?.label ?? cur.name })} size={v.palette.length > 64 ? 11 : v.palette.length > 16 ? 18 : 27} onselect={(i) => void setColor(cur.role!, i)} /></div>
        {/if}
        {#if v.charset}
          <hr />
          <div class="rk-feld" data-cs="vorlage"><span class="rk-dim">{t("zeichensatz-vorlage-titel")}</span>
            <Auswahl value={vorlageSel} label={t("zeichensatz-vorlage-label")} data={{ "data-cs": "vorlage-wahl" }} optionen={v.charset.vorlagen.map((x) => ({ id: x.ref, label: x.missing ? `${x.label} – ${t("zeichensatz-vorlage-fehlt")}` : x.label, gesperrt: x.missing }))} onchange={(r) => (vorlageSel = String(r))} />
            <button type="button" class="btn" data-act="vorlage" disabled={!vorlageSel} onclick={() => void loadTemplate(vorlageSel)}>{t("zeichensatz-vorlage-laden")}</button>
          </div>
          <p class="rk-text dim">{t("zeichensatz-vorlage-hinweis")}</p>
          {#if v.charset.herkunft}
            <div class="rk-zeile" style="align-items:flex-start" data-cs="herkunft"><span><b>{t("zeichensatz-herkunft")}</b><br />{#each v.charset.herkunft.lines as z (z)}<span class="rk-dim">{z}<br /></span>{/each}</span><span class="mono marke">{v.charset.herkunft.label}</span></div>
          {:else}<p class="rk-text dim" data-cs="herkunft">{t("zeichensatz-vorlage-keine")}</p>{/if}
          {#if v.charset.geaendert}
            <div class="rk-feld" data-cs="abweichung"><span data-cs="abweichung-text">{#if v.charset.geaendert[v.fi]}<b>{t("zeichensatz-geaendert")}</b>{:else}{t("zeichensatz-wie-vorlage")}{/if}<br /><span class="rk-dim">{t("zeichensatz-aenderungen", { n: abweichend })}</span></span>
              <button type="button" class="btn wrap" data-act="original" disabled={!v.charset.geaendert[v.fi]} onclick={() => void resetChar(v.fi)}>{t("zeichensatz-original-zurueck")}</button></div>
          {/if}
        {/if}
      </Kasten>

      <Kasten titel={t("zeichensatz-kasten-vorschau")} art="info">
        <canvas bind:this={pv} class="pvc" data-cs="vorschau" aria-label={t("zeichensatz-vorschau-label")}></canvas>
        <textarea class="inp txt" rows="2" data-cs="text" aria-label={t("zeichensatz-text-label")} bind:value={text}></textarea>
        <dl class="rk-werte">
          <dt use:hinweis={t("zeichensatz-nummer-hinweis")}>{t("zeichensatz-nummer")}</dt><dd data-cs="nummer">{v.fi} · {hex(v.fi)}</dd>
          <dt>{t("zeichensatz-position")}</dt><dd data-cs="position">+{hex(v.fi * 8)}</dd>
        </dl>
        <p class="rk-text dim">{t("zeichensatz-position-hinweis", { n: v.blockBytes })}</p>
      </Kasten>
    {/snippet}

    {#snippet fuss()}
      {#if sp.cursor}<span class="zellmarke mono" data-sp="zelle" aria-hidden="true">{t("sprite-zelle", { x: sp.cursor[0], y: sp.cursor[1] })}</span>{/if}
      <span data-sp="fuss"><span data-cs="chip"><b class="mono">{zeichen}</b> {t("zeichensatz-chip", { n: v.fi, hex: hex(v.fi) })}</span>{#if v.sel} · {t("sprite-auswahl-ansage", { w: v.sel[2] - v.sel[0] + 1, h: v.sel[3] - v.sel[1] + 1 })}{/if}</span>
    {/snippet}
  </Rahmen>
{/if}

<NewSpriteDialog bind:open={neu} kinds={["charset"]} title="zeichensatz-neu-titel" defaultName={t("zeichensatz-neu-name")} />

{#if askOpen}
  <Dialog bind:open={askOpen} title={t("zeichensatz-frage-titel")}>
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
  .blank h2 { color: var(--text); font-size: var(--fs-5); } .blank p { max-width: 420px; } .row { display: flex; gap: var(--s-2); flex-wrap: wrap; }
  .files { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--s-1); overflow: auto; }
  .dim { color: var(--dim); } .small { font-size: var(--fs-2); }
  .gitter { flex: none; }
  .vonbis > .rk-text { margin-right: 0; }
  .nbtn { display: flex; flex-direction: column; align-items: center; gap: 0; padding: var(--s-1); border-radius: var(--r-ctl); background: var(--raise); border: 1px solid var(--line2); font-size: var(--fs-1); }
  .nbtn.on { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent); }
  .marke { padding: 2px var(--s-2); border-radius: var(--r-sm); border: 1px solid var(--line2); font-size: var(--fs-1); white-space: nowrap; }
  .pvc { max-width: 100%; height: auto; border-radius: var(--r-ctl); image-rendering: pixelated; align-self: flex-start; } .txt { width: 100%; resize: vertical; font-family: var(--font-mono); text-transform: uppercase; }
  .zellmarke { min-width: 80px; }
</style>
