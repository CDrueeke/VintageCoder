<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { flaecheAnmelden } from "../lib/ansicht";
  import { openExport } from "../lib/export.svelte";
  import { frameMove, markAll, markFrame, markNone, setPmgPrior, setPmgSize, animDelete, animMode, animNew, animRename, animSelect, loadPng, answerAsk, clearImage, flip, frameDelete, frameDup, frameNew, openSprite, setFlag, setFrameMode as setSpriteMode, shift, pickSprite, saveSprite, setColor, setNorm, setTool, spriteDateien, spriteRedo, spriteUndo, sp, zoomFit, zoomStep } from "../lib/sprite.svelte";
  import { copyPath, revealIn } from "../lib/editor.svelte";
  import AnimTimeline from "../lib/components/AnimTimeline.svelte";
  import { dragSource, dropTarget } from "../lib/dnd.svelte";
  import AnimPreviewDialog from "../lib/components/AnimPreviewDialog.svelte";
  import AnimSteps from "../lib/components/AnimSteps.svelte";
  import AnimFromSelectionDialog from "../lib/components/AnimFromSelectionDialog.svelte";
  import { popupMenu } from "../lib/cm-lsp";
  import NewSpriteDialog from "../lib/components/NewSpriteDialog.svelte";
  import FrameThumb from "../lib/components/FrameThumb.svelte";
  import SpriteScene from "../lib/components/SpriteScene.svelte";
  import PixelCanvas from "../lib/components/PixelCanvas.svelte";
  import Dialog from "../lib/components/Dialog.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import Segment from "../lib/components/Segment.svelte";
  import Tooltip from "../lib/components/Tooltip.svelte";
  import Rahmen from "../lib/components/Rahmen.svelte";
  import Kasten from "../lib/components/Kasten.svelte";
  import Auswahl from "../lib/components/Auswahl.svelte";
  import Switch from "../lib/components/Switch.svelte";
  import ColorGrid from "../lib/components/ColorGrid.svelte";
  import Farbwerte from "../lib/components/Farbwerte.svelte";
  import type { Aktion, Gruppe } from "../lib/components/leiste";
  import { ui } from "../lib/state.svelte";
  import { t } from "../lib/i18n.svelte";
  // Sprite-Editor im gemeinsamen Rahmen (DESIGN.md §4): Datei-Aktionen in der Kopfzeile, eine Werkzeugleiste, Liste (Bilder, Animationen), Pixelraster,
  // Seitenspalte (Zeichenfarbe = Werkzeug, Sprite = Dokument, Vorschau und Speicher = Info), Fußzeile (Zelle, Bild, Auswahl). Die Sprite-Dateien wählt der Projektbaum.
  const v = $derived(sp.view);
  const dateien = $derived(spriteDateien(ui.project?.tree));
  let fit = $state(8);
  // Menübefehle zu dieser Fläche (dieselben Handlungen wie die Knöpfe der Werkzeugleiste)
  $effect(() => { if (!v) return; return flaecheAnmelden("sprites", { zoom: (d) => zoomStep(d, fit), einpassen: zoomFit, raster: () => (sp.grid = !sp.grid), onion: () => { if (v && v.fi > 0) sp.onion = !sp.onion; } }); });
  let neu = $state(false);
  const zoomPct = $derived((sp.zoom ?? fit) * 100);
  let askOpen = $state(false);
  $effect(() => { askOpen = sp.ask !== null; });
  $effect(() => { if (!askOpen && sp.ask) void answerAsk("cancel"); });
  const tools = [{ id: "pen", icon: "pen", key: "D", label: "pixel-werkzeug-stift" }, { id: "erase", icon: "eraser", key: "E", label: "pixel-werkzeug-radierer" }, { id: "pick", icon: "pipette", key: "I", label: "pixel-werkzeug-pipette" },
    { id: "fill", icon: "fill", key: "F", label: "pixel-werkzeug-fuellen" }, { id: "line", icon: "line", key: "L", label: "pixel-werkzeug-linie" }, { id: "rect", icon: "rect", key: "R", label: "pixel-werkzeug-rechteck" }, { id: "select", icon: "select", key: "S", label: "pixel-werkzeug-auswahl" }];
  const pfeile = [{ d: "l", icon: "shiftl", label: "sprite-links" }, { d: "r", icon: "shiftr", label: "sprite-rechts" }, { d: "u", icon: "shiftu", label: "sprite-oben" }, { d: "d", icon: "shiftd", label: "sprite-unten" }] as const;
  const cur = $derived(v?.values[v.pv]);
  const rolle = $derived(cur?.role ? v?.slots.find((s) => s.key === cur.role) : undefined);
  const normen = $derived([{ id: "project", label: t("sprite-ansicht-projekt") }, { id: "pal", label: "PAL" }, { id: "ntsc", label: "NTSC" }]);
  // Die im Baum gewählte Datei ist die geöffnete (auch nach „Abbrechen“ der Rückfrage)
  const rel = $derived(v && v.kind !== "charset" ? v.rel : null);
  $effect(() => { if (rel && sp.ask === null) ui.selected = rel; });
  const artName = $derived(t(v?.kind === "pmg" ? "sprite-karte-pmg" : "sprite-karte-sprite"));
  const masse = $derived(v ? [`${v.width} × ${v.height}`, v.modes?.[v.multicolor ? 1 : 0]?.label].filter(Boolean).join(" · ") : "");

  /** ② Datei-Aktionen: nur hier (DESIGN.md §4) */
  const datei = $derived<Gruppe[]>(!v ? [] : [{ id: "file", aktionen: [
    { id: "new", label: t("sprite-neu"), text: t("rahmen-neu"), rang: 20, data: { "data-act": "new" }, run: () => (neu = true) },
    { id: "oeffnen", label: t("sprite-oeffnen"), text: t("rahmen-oeffnen"), rang: 10, data: { "data-act": "open" }, run: () => void pickSprite() },
    { id: "png", label: t("sprite-png"), text: t("sprite-png"), tipp: t("sprite-png-tipp"), rang: 30, data: { "data-act": "png" }, run: () => void loadPng() },
    { id: "export", label: `${t("export-titel")} …`, text: `${t("export-titel")} …`, rang: 40, data: { "data-act": "export" }, run: () => { if (sp.docId !== null) void openExport(sp.docId); } },
    { id: "save", label: t("cmd-speichern"), text: t("cmd-speichern"), haupt: true, gesperrt: !v.dirty, data: { "data-act": "save" }, run: () => void saveSprite() },
    { id: "pfad", label: t("tree-pfad-kopieren"), nurMenue: true, run: () => void copyPath(v.rel) },
    { id: "zeigen", label: t("tree-im-ordner-zeigen"), nurMenue: true, run: () => void revealIn(v.rel) },
  ] }]);
  /** ③ Werkzeugleiste: Zeichnen · Umformen · Rückgängig, rechts die Ansicht */
  const werkzeuge = $derived<Gruppe[]>(!v ? [] : [
    { id: "zeichnen", label: t("sprite-werkzeuge"), aktionen: tools.map((tl): Aktion => ({ id: tl.id, label: t(tl.label), icon: tl.icon, taste: tl.key, an: v.tool === tl.id, data: { "data-tool": tl.id }, run: () => void setTool(tl.id) })) },
    { id: "umformen", label: t("sprite-gruppe-umformen"), aktionen: [
      { id: "fliph", label: t("sprite-spiegeln-h"), icon: "fliph", taste: "X", rang: 40, data: { "data-act": "fliph" }, run: () => void flip("h") },
      { id: "flipv", label: t("sprite-spiegeln-v"), icon: "flipv", taste: "Y", rang: 40, data: { "data-act": "flipv" }, run: () => void flip("v") },
      ...pfeile.map((p): Aktion => ({ id: `shift-${p.d}`, label: t(p.label), icon: p.icon, rang: 20, data: { "data-shift": p.d }, run: () => void shift(p.d) })),
      { id: "leeren", label: t("sprite-leeren"), icon: "clear", rang: 15, data: { "data-act": "clear" }, run: () => void clearImage() },
    ] },
    { id: "verlauf", aktionen: [
      { id: "undo", label: t("cmd-rueckgaengig"), icon: "undo", rang: 80, gesperrt: !v.canUndo, data: { "data-act": "undo" }, run: () => void spriteUndo() },
      { id: "redo", label: t("cmd-wiederholen"), icon: "redo", rang: 80, gesperrt: !v.canRedo, data: { "data-act": "redo" }, run: () => void spriteRedo() },
    ] },
    { id: "ansicht", label: t("sprite-gruppe-ansicht"), rechts: true, aktionen: [
      { id: "onion", label: t("sprite-onion"), text: t("sprite-onion"), taste: "O", tipp: v.fi === 0 ? undefined : `${t("sprite-onion")} (O)`, rang: 50, an: sp.onion, gesperrt: v.fi === 0, grund: t("sprite-onion-grund"), data: { "data-act": "onion" }, run: () => (sp.onion = !sp.onion) },
      { id: "grid", label: t("sprite-raster"), icon: "grid", taste: "G", rang: 65, an: sp.grid, data: { "data-act": "grid" }, run: () => (sp.grid = !sp.grid) },
      { id: "zoomout", label: t("sprite-zoom-minus"), icon: "zoomout", taste: "−", rang: 70, data: { "data-act": "zoomout" }, run: () => zoomStep(-1, fit) },
      { id: "zoomwert", label: t("sprite-kurz-zoom"), text: t("sprite-zoom-text", { z: String(zoomPct) }), anzeige: true, rang: 70, data: { "data-sp": "zoom" } },
      { id: "zoomin", label: t("sprite-zoom-plus"), icon: "zoomin", taste: "+", rang: 70, data: { "data-act": "zoomin" }, run: () => zoomStep(1, fit) },
      { id: "fit", label: t("sprite-zoom-einpassen"), icon: "max", taste: "0", rang: 60, an: sp.zoom === null, data: { "data-act": "fit" }, run: zoomFit },
    ] },
  ]);

  /** Zur Animation aufklappen und sie ins Bild holen (auch nach „Animation aus Auswahl“) */
  let animTeil = $state<HTMLElement | undefined>();
  $effect(() => { if (sp.tab === "anims") animTeil?.scrollIntoView({ block: "nearest" }); });
  function animNeu() { sp.tab = "anims"; void animNew(); }
  function animWahl(i: number) { sp.tab = "anims"; void animSelect(i); }
  function framesKey(e: KeyboardEvent) { if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "a") { e.preventDefault(); markAll(); } else if (e.key === "Escape" && sp.marked.length > 1) { markNone(); } }
  function frameMenu(e: MouseEvent, i: number) {
    e.preventDefault(); if (!sp.marked.includes(i)) void markFrame(i, {});
    popupMenu(null, e.clientX, e.clientY, t("sprite-bilder"), [
      { label: t("sprite-anim-aus-auswahl-punkte"), run: () => { if (sp.marked.length < 2) markAll(); sp.animDialog = true; } },
      { label: t("sprite-alle-markieren"), run: markAll },
      { label: t("sprite-markierung-aufheben"), run: markNone },
    ]);
  }
</script>

{#if !v || v.kind === "charset"}
  <div class="blank">
    <Icon name="sprite" size={28} />
    <h2>{t("sprite-leer-titel")}</h2>
    {#if !ui.project}<p>{t("sprite-leer-kein-projekt")}</p>
    {:else}
      <p>{t("sprite-leer-text")}</p>
      {#if dateien.length}<ul class="files" aria-label={t("sprite-dateien")}>{#each dateien as f (f)}<li><button type="button" class="btn" onclick={() => void openSprite(f)}>{f}</button></li>{/each}</ul>
      {:else}<p class="dim small">{t("sprite-keine-dateien")}</p>{/if}
      <div class="row"><button type="button" class="btn pri" onclick={() => void pickSprite()}>{t("sprite-oeffnen")}</button><button type="button" class="btn" data-act="new" onclick={() => (neu = true)}>{t("sprite-neu")}</button></div>
    {/if}
  </div>
{:else}
  <Rahmen fenster="sprites" label={t("view-title-sprites")} art={artName} name={v.title} ungespeichert={v.dirty} {masse} {datei} {werkzeuge} listeTitel={t("sprite-liste-titel")} flaecheLabel={t("sprite-flaeche-label")}>
    {#snippet liste()}
      <div class="ueberschrift"><h3 class="kapitel">{t("sprite-bilder")}</h3><span class="anzahl" data-sp="anzahl" aria-label={t("sprite-bilder-n", { n: v.frames })}>{v.frames}</span></div>
      <div class="frames" role="listbox" aria-multiselectable="true" tabindex="-1" aria-label={t("sprite-bilder")} data-sp="frames" onkeydown={framesKey} oncontextmenu={(e) => e.preventDefault()}>
        {#each v.thumbs as th, i (i)}
          {@const mk = sp.marked.includes(i)}
          <button type="button" class="fr" class:on={i === v.fi} class:mk role="option" aria-selected={mk || i === v.fi} data-frame={i} data-marked={mk ? "1" : undefined} use:dragSource={() => ({ kind: "frame", id: String(i), label: String(i + 1) })} use:dropTarget={() => ({ accept: (p) => p.kind === "frame" && Number(p.id) !== i && !v.fixedFrames, drop: (p) => void frameMove(Number(p.id), i) })} title={v.frameNames[i] ?? String(i + 1)} onclick={(e) => void markFrame(i, e)} oncontextmenu={(e) => frameMenu(e, i)}>
            <FrameThumb pixels={th.pixels} w={th.w} h={th.pixels.length / th.w} aspect={th.aspect} colors={th.colors} boxW={56} boxH={48} fest /><span class="fn">{v.frameNames[i] ?? i + 1}</span>{#if mk && sp.marked.length > 1}<span class="mkdot" aria-hidden="true">✓</span>{/if}</button>
        {/each}
      </div>
      {#if !v.fixedFrames}
        <div class="reihe" role="group" aria-label={t("sprite-bild-aktionen")}>
          <Tooltip text={t("sprite-bild-neu")}><button type="button" class="btn sym" aria-label={t("sprite-bild-neu")} data-act="frame-new" onclick={() => void frameNew()}><Icon name="plus" size={15} /></button></Tooltip>
          <Tooltip text={t("sprite-bild-dupl")}><button type="button" class="btn sym" aria-label={t("sprite-bild-dupl")} data-act="frame-dup" onclick={() => void frameDup()}><Icon name="copy" size={15} /></button></Tooltip>
          <Tooltip text={t("sprite-bild-links")}><button type="button" class="btn sym" aria-label={t("sprite-bild-links")} data-act="frame-left" disabled={v.fi < 1} onclick={() => void frameMove(v.fi, v.fi - 1)}><Icon name="arrl" size={15} /></button></Tooltip>
          <Tooltip text={t("sprite-bild-rechts")}><button type="button" class="btn sym" aria-label={t("sprite-bild-rechts")} data-act="frame-right" disabled={v.fi >= v.frames - 1} onclick={() => void frameMove(v.fi, v.fi + 1)}><Icon name="arrr" size={15} /></button></Tooltip>
          <Tooltip text={t("sprite-bild-loeschen")}><button type="button" class="btn sym" aria-label={t("sprite-bild-loeschen")} data-act="frame-del" disabled={v.frames < 2} onclick={() => void frameDelete()}><Icon name="trash" size={15} /></button></Tooltip>
        </div>
      {/if}
      {#if v.anims && sp.marked.length >= 2}
        <div class="marks" data-sp="marks" role="status"><span class="small">{t("sprite-bilder-markiert", { n: sp.marked.length })}</span>
          <div class="reihe"><button type="button" class="btn" data-act="anim-from" onclick={() => (sp.animDialog = true)}>{t("sprite-anim-aus-auswahl")}</button>
            <button type="button" class="btn" data-act="mark-none" onclick={markNone}>{t("sprite-markierung-aufheben")}</button></div></div>
      {:else if v.anims && v.frames > 1}<p class="small dim" data-sp="mark-hint">{t("sprite-markier-hinweis")}</p><div class="reihe"><button type="button" class="btn" data-act="play-all" onclick={() => { markAll(); sp.animDialog = true; }}>{t("sprite-vorschau-abspielen")}</button></div>{/if}
      {#if v.anims}
        {@const an = v.anims[Math.min(v.selAnim, Math.max(0, v.anims.length - 1))]}
        <div class="anims" bind:this={animTeil}>
          <div class="ueberschrift">
            <button type="button" class="klapp" aria-expanded={sp.tab === "anims"} data-act="anim-open" onclick={() => (sp.tab = sp.tab === "anims" ? "frames" : "anims")}><Icon name={sp.tab === "anims" ? "chevd" : "chevr"} size={12} /><span class="kapitel">{t("sprite-reiter-anim")}</span></button>
            <span class="reihe">
              <Tooltip text={t("sprite-anim-neu")}><button type="button" class="ibtn" aria-label={t("sprite-anim-neu")} data-act="anim-new" onclick={animNeu}><Icon name="plus" size={15} /></button></Tooltip>
              <Tooltip text={t("sprite-anim-loeschen")}><button type="button" class="ibtn" aria-label={t("sprite-anim-loeschen")} data-act="anim-del" disabled={!an} onclick={() => void animDelete()}><Icon name="trash" size={15} /></button></Tooltip>
            </span>
          </div>
          {#if v.animError}<p class="small bad">{t("sprite-anim-fehler", { e: v.animError })}</p>{/if}
          <div class="animliste" data-sp="anims">{#each v.anims as a, i (i)}<button type="button" class="btn tgl anim" class:on={i === v.selAnim} aria-pressed={i === v.selAnim} data-anim={i} onclick={() => animWahl(i)}><span class="nm">{a.name}</span><span class="dim">{t("sprite-bilder-n", { n: a.steps.length })}</span></button>{/each}</div>
          {#if !an}<p class="small dim">{t("sprite-anim-keine")}</p>
          {:else if sp.tab === "anims"}
            <label class="fld small"><span class="dim">{t("sprite-anim-name")}</span><input class="inp" data-sp="anim-rename" value={an.name} onchange={(e) => void animRename(e.currentTarget.value)} /></label>
            <Segment items={[{ id: "loop", label: t("sprite-ablauf-loop") }, { id: "pingpong", label: t("sprite-ablauf-pingpong") }, { id: "once", label: t("sprite-ablauf-once") }]} value={an.mode} onselect={(id) => void animMode(id)} label={t("sprite-ablauf")} small />
            <AnimSteps view={v} {an} />
          {/if}
        </div>
      {/if}
    {/snippet}

    {#snippet flaeche()}
      <PixelCanvas view={v} bind:fit fest marke={false} />
      {#if v.anims}<AnimTimeline view={v} />{/if}
    {/snippet}

    {#snippet seite()}
      <Kasten titel={t("sprite-kasten-zeichenfarbe")} art="werkzeug">
        <Farbwerte view={v} />
        {#if v.normChoice}<div class="norm"><span class="small dim">{t("sprite-ansicht")}</span><Segment items={normen} value={v.norm} onselect={(id) => void setNorm(id)} label={t("sprite-ansicht")} small /></div>{/if}
      </Kasten>

      <Kasten titel={artName} art="dokument">
        <p class="small dim paar"><span>{cur?.role ? t("sprite-farbe-fuer", { name: rolle?.label ?? cur.name }) : ""}</span><span>{t("sprite-palette", { name: v.normActive.toUpperCase() })}</span></p>
        {#if cur?.role}
          <div data-sp="palette"><ColorGrid palette={v.palette} value={rolle?.index ?? -1} label={t("sprite-farbe-fuer", { name: rolle?.label ?? cur.name })} size={27} onselect={(i) => void setColor(cur.role!, i)} /></div>
        {:else}<p class="small dim">{t("sprite-durchsichtig")}</p>{/if}
        {#if v.pmg}
          <hr />
          {#each v.pmg.sizes as sz, i (i)}
            <div class="feld"><span>{t("sprite-pmg-breite", { n: i })}<br /><span class="dim reg">SIZEP{i} ${(0xd008 + i).toString(16).toUpperCase()}</span></span>
              <Auswahl value={sz} label={t("sprite-pmg-breite", { n: i })} optionen={v.pmg.sizeChoices.map((c) => ({ id: c, label: t(`sprite-pmg-breite-${c}`) }))} data={{ "data-pmg-size": i }} onchange={(c) => void setPmgSize(i, Number(c))} /></div>
          {/each}
          <div class="feld hoch"><span>{t("sprite-pmg-prior")} <span class="dim reg">PRIOR $D01B</span></span>
            <Auswahl value={v.pmg.prior} label={t("sprite-pmg-prior")} optionen={[0, ...v.pmg.priorChoices.filter((c) => c !== 0)].map((c) => ({ id: c, label: t(`sprite-pmg-prior-${c}`) }))} data={{ "data-pmg-prior": "" }} onchange={(c) => void setPmgPrior(Number(c))} /></div>
          <p class="small dim" data-pmg-sichtbar>{t("sprite-pmg-sichtbar")}</p>
        {/if}
        {#if v.modes || v.flags}
          <hr />
          {#if v.modes}<Switch gesteuert checked={v.multicolor} label={t("sprite-multicolor")} hinweis={v.modes[1]?.hint ?? ""} data={{ "data-flag": "mc" }} onchange={(on) => void setSpriteMode(on)} />{/if}
          {#if v.flags}
            <Switch gesteuert checked={v.flags.x2} label={t("sprite-doppelt-breit")} hinweis={t("sprite-im-spiel", { n: v.width * v.aspect * 2 })} data={{ "data-flag": "x2" }} onchange={(on) => void setFlag("x2", on)} />
            <Switch gesteuert checked={v.flags.y2} label={t("sprite-doppelt-hoch")} hinweis={t("sprite-im-spiel", { n: v.height * 2 })} data={{ "data-flag": "y2" }} onchange={(on) => void setFlag("y2", on)} />
            <Switch gesteuert checked={v.flags.bg} label={t("sprite-hinter-hintergrund")} data={{ "data-flag": "bg" }} onchange={(on) => void setFlag("bg", on)} />
          {/if}
        {/if}
      </Kasten>

      <Kasten titel={t("sprite-kasten-vorschau")} art="info">
        <div class="szene"><SpriteScene view={v} /></div>
        <dl class="werte" data-sp="speicher">
          <dt>{t("sprite-info-je-bild")}</dt><dd>{t("sprite-info-byte", { n: v.blockBytes })}</dd>
          <dt>{t("sprite-info-gesamt", { n: v.frames })}</dt><dd>{t("sprite-info-byte", { n: v.blockBytes * v.frames })}</dd>
        </dl>
      </Kasten>
    {/snippet}

    {#snippet fuss()}
      {#if sp.cursor}<span class="zellmarke mono" data-sp="zelle" aria-hidden="true">{t("sprite-zelle", { x: sp.cursor[0], y: sp.cursor[1] })}</span>{/if}
      <span data-sp="fuss">{t("sprite-bild-ansage", { i: v.fi + 1, n: v.frames })}{#if v.sel} · {t("sprite-auswahl-ansage", { w: v.sel[2] - v.sel[0] + 1, h: v.sel[3] - v.sel[1] + 1 })}{/if}</span>
    {/snippet}
  </Rahmen>
{/if}

<NewSpriteDialog bind:open={neu} />
<AnimFromSelectionDialog />
<AnimPreviewDialog />
{#if sp.ask}
  <Dialog bind:open={askOpen} title={t("sprite-frage-titel")}>
    {#snippet children()}<p>{t("sprite-frage-text", { name: v?.title ?? "" })}</p>{/snippet}
    {#snippet footer()}
      <button type="button" class="btn" onclick={() => void answerAsk("cancel")}>{t("dialog-abbrechen")}</button>
      <button type="button" class="btn" onclick={() => void answerAsk("discard")}>{t("close-verwerfen")}</button>
      <button type="button" class="btn pri" onclick={() => void answerAsk("save")}>{t("close-speichern")}</button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .blank { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: var(--s-2); color: var(--dim); text-align: center; padding: var(--s-4); }
  .blank h2 { color: var(--text); font-size: var(--fs-5); } .blank p { max-width: 420px; } .row { display: flex; gap: var(--s-2); flex-wrap: wrap; }
  .files { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--s-1); overflow: auto; }
  .dim { color: var(--dim); } .small { font-size: var(--fs-2); } .bad { color: var(--err); }
  .ueberschrift { display: flex; align-items: center; justify-content: space-between; gap: var(--s-2); min-height: var(--h-ctl); flex: none; }
  .anzahl { color: var(--dim); font-size: var(--fs-1); font-variant-numeric: tabular-nums; }
  .reihe { display: flex; gap: var(--s-1); flex-wrap: wrap; flex: none; }
  .btn.sym { width: 36px; padding: 0; justify-content: center; }
  .frames { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: var(--s-2); flex: none; }
  .fr { position: relative; display: flex; flex-direction: column; align-items: center; gap: var(--s-1); padding: var(--s-1); border-radius: var(--r-ctl); background: var(--raise); border: 1px solid var(--line2); color: var(--dim); font-size: var(--fs-1); min-width: 0; overflow: hidden; }
  .fr.on { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent); color: var(--text); }
  .fr.mk { outline: 2px solid var(--accent); outline-offset: -2px; } .mkdot { position: absolute; top: 2px; right: 4px; color: var(--accent2); }
  .fr :global(canvas) { background: repeating-conic-gradient(var(--check1) 0 25%, var(--check2) 0 50%) 0 0 / 8px 8px; border-radius: var(--r-sm); max-width: 100%; }
  .marks { display: flex; flex-direction: column; gap: var(--s-2); padding: var(--s-2); border-radius: var(--r-ctl); background: var(--accentbg); flex: none; }
  .anims { display: flex; flex-direction: column; gap: var(--s-2); border-top: 1px solid var(--line); padding-top: var(--s-2); flex: none; }
  .klapp { display: inline-flex; align-items: center; gap: var(--s-1); color: var(--dim); min-height: var(--h-ctl); }
  .animliste { display: flex; flex-direction: column; gap: var(--s-1); }
  .btn.anim { justify-content: space-between; width: 100%; } .anim .nm { overflow: hidden; text-overflow: ellipsis; min-width: 0; }
  .anims :global(.seg) { flex-wrap: wrap; } .anims :global(.seg button) { flex: 1 0 auto; justify-content: center; }
  .fld { display: flex; flex-direction: column; gap: var(--s-1); }
  .norm { display: flex; align-items: center; justify-content: space-between; gap: var(--s-2); flex-wrap: wrap; }
  .feld { display: flex; align-items: center; justify-content: space-between; gap: var(--s-2); font-size: var(--fs-2); }
  .feld > :global(.aw) { width: 120px; flex: none; } .feld.hoch { flex-direction: column; align-items: stretch; gap: var(--s-1); } .feld.hoch > :global(.aw) { width: 100%; }
  .reg { font-size: var(--fs-1); }
  .szene { display: flex; justify-content: center; }
  .werte { display: grid; grid-template-columns: 1fr auto; gap: var(--s-1) var(--s-2); margin: 0; font-size: var(--fs-2); } .werte dt { color: var(--dim); } .werte dd { margin: 0; text-align: right; font-family: var(--font-mono); font-variant-numeric: tabular-nums; }
  .zellmarke { min-width: 80px; }
  .paar { display: flex; justify-content: space-between; gap: var(--s-2); }
</style>
