<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { hinweis } from "../lib/tip";
  import { openExport } from "../lib/export.svelte";
  import { answerAsk, askNo, askYes, bit7, brushColor, brushMode, charsetAdd, charsetRemove, clearTile, copyTile, flipTile, kachelDateien, kachelRedo, kachelUndo, kc, openKacheln, paint, pasteTile, pickCell, pickKacheln, propNew, renameTile, rollTile, rotateTile, saveKacheln, selCell, selTile, setBg, setChar, setColorMode, setProp, setSize, setTab, tileColor, tileDelete, tileDup, tileMerge, tileNew } from "../lib/kachel.svelte";
  import ColorGrid from "../lib/components/ColorGrid.svelte";
  import Dialog from "../lib/components/Dialog.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import Segment from "../lib/components/Segment.svelte";
  import Switch from "../lib/components/Switch.svelte";
  import Tooltip from "../lib/components/Tooltip.svelte";
  import Rahmen from "../lib/components/Rahmen.svelte";
  import Kasten from "../lib/components/Kasten.svelte";
  import Auswahl from "../lib/components/Auswahl.svelte";
  import Zahlenfeld from "../lib/components/Zahlenfeld.svelte";
  import { dateiaktionen } from "../lib/components/dateiaktionen";
  import type { Aktion, Gruppe } from "../lib/components/leiste";
  import { singleKeyOk, ui } from "../lib/state.svelte";
  import { t } from "../lib/i18n.svelte";
  // Tile-Editor im gemeinsamen Rahmen (DESIGN.md §4): Datei-Aktionen in der Kopfzeile, eine Werkzeugleiste, Liste (Tiles mit Verwendungszähler), großes Tile,
  // Seitenspalte (Zeichen und Farbe = Werkzeug, Tileset = Dokument, Speicher = Info), Fußzeile (Tile, Zelle). Die Dateien wählt der Projektbaum.
  const v = $derived(kc.view);
  const dateien = $derived(kachelDateien(ui.project?.tree));
  const hex = (i: number) => "$" + i.toString(16).toUpperCase().padStart(2, "0");
  let askOpen = $state(false);
  $effect(() => { askOpen = kc.ask !== null; });
  $effect(() => { if (!askOpen && kc.ask) void answerAsk("cancel"); });
  const frageOffen = $derived(v?.ask != null);

  // Tile-Liste: Roving Focus, Pfeile
  let tfokus = $state(0); let tzellen: HTMLElement[] = [];
  $effect(() => { if (v) tfokus = v.sel; });
  function tWaehle(i: number, fok: boolean) { if (!v || i < 0 || i >= v.count) return; tfokus = i; if (fok) tzellen[i]?.focus(); if (i !== v.sel) void selTile(i); }
  function spalten(): number { const z = tzellen.filter(Boolean); if (z.length < 2) return 1; const top = z[0]!.offsetTop; let n = 0; for (const e of z) { if (e.offsetTop === top) n++; else break; } return Math.max(1, n); }
  function tTaste(e: KeyboardEvent) {
    if (!v) return; const c = spalten();
    const d = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : e.key === "ArrowDown" ? c : e.key === "ArrowUp" ? -c : e.key === "Home" ? -tfokus : e.key === "End" ? v.count - 1 - tfokus : 0;
    if (!d) return; e.preventDefault(); e.stopPropagation(); tWaehle(Math.max(0, Math.min(v.count - 1, tfokus + d)), true);
  }

  // großes Tile: Zellen als Auswahlliste; Zug über mehrere Zellen = eine Absicht
  let zfokus = $state(0); let zz: HTMLElement[] = []; let zug: Set<number> | null = null;
  $effect(() => { if (v) zfokus = v.cur; });
  function zelleAn(e: PointerEvent): number | null { const el = document.elementFromPoint(e.clientX, e.clientY) as HTMLElement | null; const k = el?.closest("[data-k]")?.getAttribute("data-k"); return k == null ? null : Number(k); }
  function zDown(e: PointerEvent, k: number) {
    if (e.button === 2 || e.altKey) { e.preventDefault(); void pickCell(k); return; }
    if (e.button !== 0) return; (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId); zug = new Set([k]); zfokus = k; zz[k]?.focus();
  }
  function zMove(e: PointerEvent) { if (!zug) return; const k = zelleAn(e); if (k !== null) zug.add(k); }
  function zUp() { if (!zug) return; const z = [...zug]; zug = null; void paint(z); }
  function zTaste(e: KeyboardEvent) {
    if (!v) return;
    const dx = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0, dy = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : 0;
    if (dx || dy) { e.preventDefault(); e.stopPropagation(); const x = Math.max(0, Math.min(v.tw - 1, (zfokus % v.tw) + dx)), y = Math.max(0, Math.min(v.th - 1, Math.floor(zfokus / v.tw) + dy)); const k = y * v.tw + x; zfokus = k; zz[k]?.focus(); void selCell(k); return; }
    if (e.key === "Enter" || e.key === " ") { e.preventDefault(); e.stopPropagation(); void paint([zfokus]); }
    else if ((e.key === "i" || e.key === "I") && singleKeyOk(e)) { e.preventDefault(); e.stopPropagation(); void pickCell(zfokus); }
  }

  // Zeichentafel
  let cfokus = $state(0); let cz: HTMLElement[] = [];
  $effect(() => { if (v) cfokus = v.brush.code; });
  function cWaehle(c: number, fok: boolean) { if (!v || c < 0 || c >= v.tafel.n) return; cfokus = c; if (fok) cz[c]?.focus(); void setChar(c); }
  function cTaste(e: KeyboardEvent) {
    if (!v) return;
    const d = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : e.key === "ArrowDown" ? 16 : e.key === "ArrowUp" ? -16 : e.key === "Home" ? -cfokus : e.key === "End" ? v.tafel.n - 1 - cfokus : 0;
    if (!d) return; e.preventDefault(); e.stopPropagation(); cWaehle(Math.max(0, Math.min(v.tafel.n - 1, cfokus + d)), true);
  }

  let nameText = $state(""); $effect(() => { if (v?.tile) nameText = v.tile.name; });
  let neueProp = $state(""); let gw = $state(2), gh = $state(2); $effect(() => { if (v) { gw = v.tw; gh = v.th; } });
  const modi = $derived([{ id: "tile", label: t("kacheln-farbe-je-kachel") }, { id: "cell", label: t("kacheln-farbe-je-zelle") }, { id: "none", label: t("kacheln-farbe-ohne") }]);
  const pmodi = $derived([{ id: "both", label: t("kacheln-pinsel-beides") }, { id: "char", label: t("kacheln-pinsel-zeichen") }, { id: "color", label: t("kacheln-pinsel-farbe") }]);
  const fuellProzent = $derived(v?.fill && !v.fill.err && v.fill.max ? Math.min(100, Math.round((v.fill.used / v.fill.max) * 100)) : 0);
  const feld = $derived(!v ? 18 : v.palette.length > 64 ? 11 : v.palette.length > 16 ? 18 : 27);
  const quadratisch = $derived(!!v && v.tw === v.th && v.tw > 1);
  let angebotSel = $state(""); $effect(() => { if (v && !v.angebot.includes(angebotSel)) angebotSel = v.angebot[0] ?? ""; });
  // Die im Baum gewählte Datei ist die geöffnete (auch nach „Abbrechen“ der Rückfrage)
  const rel = $derived(v?.rel ?? null);
  $effect(() => { if (rel && kc.ask === null) ui.selected = rel; });
  const masse = $derived(v ? t("kacheln-chip", { w: v.tw, h: v.th, cs: (v.charsets[v.reiter] ?? "").split("/").pop() ?? "" }) : "");
  const rollen = [{ id: "l", icon: "shiftl", dx: -1, dy: 0, label: "kacheln-rollen-links" }, { id: "r", icon: "shiftr", dx: 1, dy: 0, label: "kacheln-rollen-rechts" }, { id: "u", icon: "shiftu", dx: 0, dy: -1, label: "kacheln-rollen-oben" }, { id: "d", icon: "shiftd", dx: 0, dy: 1, label: "kacheln-rollen-unten" }];
  /** ② Datei-Aktionen: nur hier (DESIGN.md §4) */
  const datei = $derived<Gruppe[]>(!v ? [] : dateiaktionen({
    rel: v.rel, dirty: v.dirty,
    oeffnen: { label: t("kacheln-leer-oeffnen"), run: () => void pickKacheln() },
    exportieren: () => { if (kc.docId !== null) void openExport(kc.docId); },
    speichern: () => void saveKacheln(),
  }));
  /** ③ Werkzeugleiste: Umformen · Rückgängig */
  const werkzeuge = $derived<Gruppe[]>(!v ? [] : [
    { id: "umformen", label: t("sprite-gruppe-umformen"), aktionen: [
      { id: "fliph", label: t("sprite-spiegeln-h"), icon: "fliph", rang: 40, data: { "data-act": "fliph" }, run: () => void flipTile("h") },
      { id: "flipv", label: t("sprite-spiegeln-v"), icon: "flipv", rang: 40, data: { "data-act": "flipv" }, run: () => void flipTile("v") },
      { id: "rotate", label: t("kacheln-drehen"), text: "90°", rang: 35, gesperrt: !quadratisch, grund: t("kacheln-drehen-grund"), data: { "data-act": "rotate", "aria-label": t("kacheln-drehen") }, run: () => void rotateTile() },
      ...rollen.map((p): Aktion => ({ id: `roll-${p.id}`, label: t(p.label), icon: p.icon, rang: 20, data: { "data-act": `roll-${p.id}` }, run: () => void rollTile(p.dx, p.dy) })),
      { id: "leeren", label: t("kacheln-leeren"), icon: "clear", rang: 30, data: { "data-act": "clear" }, run: () => void clearTile() },
      { id: "copy", label: t("cmd-kopieren"), text: t("cmd-kopieren"), rang: 50, data: { "data-act": "copy" }, run: () => void copyTile() },
      { id: "paste", label: t("cmd-einfuegen"), text: t("cmd-einfuegen"), rang: 50, gesperrt: !v.hasClip, data: { "data-act": "paste" }, run: () => void pasteTile() },
    ] },
    { id: "verlauf", aktionen: [
      { id: "undo", label: t("cmd-rueckgaengig"), icon: "undo", rang: 80, gesperrt: !v.canUndo, data: { "data-act": "undo" }, run: () => void kachelUndo() },
      { id: "redo", label: t("cmd-wiederholen"), icon: "redo", rang: 80, gesperrt: !v.canRedo, data: { "data-act": "redo" }, run: () => void kachelRedo() },
    ] },
  ]);
</script>

{#if !v}
  <div class="blank">
    <Icon name="layers" size={28} />
    <h2>{t("kacheln-leer-titel")}</h2>
    {#if !ui.project}<p>{t("kacheln-leer-kein-projekt")}</p>
    {:else}
      <p>{t("kacheln-leer-text")}</p>
      {#if dateien.length}<ul class="files" aria-label={t("kacheln-dateien")}>{#each dateien as f (f)}<li><button type="button" class="btn" data-kc="open" onclick={() => void openKacheln(f)}>{f}</button></li>{/each}</ul>
      {:else}<p class="dim small">{t("kacheln-keine-dateien")}</p>{/if}
      <div class="row"><button type="button" class="btn pri" onclick={() => void pickKacheln()}>{t("kacheln-leer-oeffnen")}</button></div>
    {/if}
  </div>
{:else}
  <Rahmen fenster="kacheln" label={t("view-title-kacheln")} art={t("kacheln-marke")} name={v.title} ungespeichert={v.dirty} {masse} {datei} {werkzeuge} listeTitel={t("kacheln-liste-titel")} flaecheLabel={t("kacheln-flaeche-label")}>
    {#snippet liste()}
      <div class="rk-kopf"><h3 class="kapitel">{t("kacheln-liste-titel")}</h3><span class="rk-anzahl">{v.count}</span></div>
      <div class="kacheln" role="listbox" aria-label={t("kacheln-liste-label", { n: v.count })} tabindex="-1" onkeydown={tTaste} data-kc="liste">
        {#each v.tiles as k (k.i)}
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <div role="option" class="kt" class:on={k.i === v.sel} bind:this={tzellen[k.i]} tabindex={k.i === tfokus ? 0 : -1} aria-selected={k.i === v.sel} aria-setsize={v.count} aria-posinset={k.i + 1}
            aria-label={t("kacheln-ansage", { n: k.i, name: k.name, uses: k.uses })} use:hinweis={k.name} data-kc="kachel" data-i={k.i} onclick={() => tWaehle(k.i, true)}>
            <img src={k.img} alt="" /><span class="kn">{k.name}</span><span class="ku mono">{k.uses}×{#if k.double !== null} <span class="dbl" use:hinweis={t("kacheln-doppelt", { j: k.double })}>=</span>{/if}</span>
          </div>
        {/each}
      </div>
      <div class="rk-reihe" role="group" aria-label={t("kacheln-satz-aktionen")}>
        <Tooltip text={t("kacheln-neu")}><button type="button" class="btn sym" aria-label={t("kacheln-neu")} data-act="tile-new" onclick={() => void tileNew()}><Icon name="plus" size={15} /></button></Tooltip>
        <Tooltip text={t("kacheln-duplizieren")}><button type="button" class="btn sym" aria-label={t("kacheln-duplizieren")} data-act="tile-dup" onclick={() => void tileDup()}><Icon name="copy" size={15} /></button></Tooltip>
        <Tooltip text={t("kacheln-loeschen")}><button type="button" class="btn sym" aria-label={t("kacheln-loeschen")} data-act="tile-delete" disabled={v.count < 2} onclick={() => void tileDelete()}><Icon name="trash" size={15} /></button></Tooltip>
        <button type="button" class="btn" data-act="tile-merge" disabled={v.tiles[v.sel]?.double == null} onclick={() => void tileMerge()}>{t("kacheln-zusammenfuehren")}</button>
      </div>
    {/snippet}

    {#snippet flaeche()}
      {#if v.tile}
        <div class="rk-pass">
          <div class="gross" style={`aspect-ratio:${v.tile.w}/${v.tile.h};width:min(100cqw, 100cqh * ${v.tile.w / v.tile.h}, 640px)`} data-kc="gross">
            <img src={v.tile.img} alt="" draggable="false" />
            <div class="cells" role="listbox" aria-label={t("kacheln-zellen-label", { w: v.tw, h: v.th })} tabindex="-1" style={`grid-template-columns:repeat(${v.tw}, 1fr);grid-template-rows:repeat(${v.th}, 1fr)`} onkeydown={zTaste} onpointermove={zMove} onpointerup={zUp} oncontextmenu={(e) => e.preventDefault()}>
              {#each v.cells as c, k (k)}
                <div role="option" class="zl" class:on={k === v.cur} bind:this={zz[k]} tabindex={k === zfokus ? 0 : -1} aria-selected={k === v.cur} aria-setsize={v.cells.length} aria-posinset={k + 1}
                  aria-label={t("kacheln-zelle-ansage", { x: (k % v.tw) + 1, y: Math.floor(k / v.tw) + 1, code: c.code, hex: hex(c.code) })} data-kc="zelle" data-k={k} onpointerdown={(e) => zDown(e, k)}></div>
              {/each}
            </div>
          </div>
        </div>
      {/if}
    {/snippet}

    {#snippet seite()}
      <Kasten titel={t("kacheln-kasten-zeichen")} art="werkzeug">
        {#if v.charsets.length > 1}<div class="rk-reihe" role="group" aria-label={t("kacheln-zeichensaetze")}>{#each v.charsets as cs, i (cs)}<button type="button" class="btn tgl" class:on={i === v.reiter} aria-pressed={i === v.reiter} data-kc="reiter" onclick={() => void setTab(i)}>{cs.split("/").pop()}</button>{/each}</div>{/if}
        <div class="tbox" style={`aspect-ratio:${v.tafel.w}/${v.tafel.h}`} data-kc="tafel">
          <img src={v.tafel.img} alt="" draggable="false" />
          <div class="tcells" role="listbox" aria-label={t("kacheln-tafel-label", { n: v.tafel.n })} tabindex="-1" onkeydown={cTaste}>
            {#each Array.from({ length: v.tafel.n }, (_, i) => i) as c (c)}
              <!-- svelte-ignore a11y_click_events_have_key_events -->
              <div role="option" class="tz" class:on={c === v.brush.code} bind:this={cz[c]} tabindex={c === cfokus ? 0 : -1} aria-selected={c === v.brush.code} aria-setsize={v.tafel.n} aria-posinset={c + 1}
                aria-label={t("zeichensatz-ansage", { n: c, hex: hex(c) })} use:hinweis={t("zeichensatz-ansage", { n: c, hex: hex(c) })} data-kc="zeichen" data-c={c} onclick={() => cWaehle(c, true)}></div>
            {/each}
          </div>
        </div>
        <p class="rk-text dim">{t("kacheln-tafel-hinweis")}</p>
        {#if v.colorMode === "cell"}
          <hr />
          <div class="rk-feld umbruch"><span class="rk-dim">{t("kacheln-pinsel-label")}</span><Segment small label={t("kacheln-pinsel-label")} items={pmodi} value={v.brush.mode} onselect={(id) => void brushMode(id)} /></div>
          <p class="rk-text dim">{t("kacheln-pinselfarbe")}</p><ColorGrid palette={v.palette} value={v.brush.color} label={t("kacheln-pinselfarbe")} size={feld} onselect={(i) => void brushColor(i)} />
        {/if}
        {#if v.target === "atari8" || v.target === "c64" || v.target === "mega65"}<Switch checked={v.brush.sel} label={t("kacheln-bit7")} onchange={(on) => void bit7(on)} />{/if}
      </Kasten>

      <Kasten titel={t("kacheln-marke")} art="dokument">
        <label class="rk-feld"><span class="rk-dim">{t("kacheln-name")}</span><input class="inp" data-kc="name" bind:value={nameText} onchange={(e) => void renameTile(e.currentTarget.value)} /></label>
        <div class="rk-feld"><span class="rk-dim">{t("kacheln-farbmodus")}</span><Segment small label={t("kacheln-farbmodus")} items={modi} value={v.colorMode} onselect={(id) => void setColorMode(id)} /></div>
        {#if v.colorMode === "tile" && v.tile}<p class="rk-text dim">{t("kacheln-kachelfarbe")}</p><ColorGrid palette={v.palette} value={v.tile.col} label={t("kacheln-kachelfarbe")} size={feld} onselect={(i) => void tileColor(i)} />{/if}
        <p class="rk-text dim">{t("kacheln-hintergrund")}</p><ColorGrid palette={v.palette} value={v.bg} label={t("kacheln-hintergrund")} size={feld} onselect={(i) => void setBg(i)} />
        <hr />
        <h4 class="kapitel">{t("kacheln-eigenschaften")}</h4>
        {#each v.propDefs as p (p.bit)}<div data-kc="prop"><Switch checked={!!v.tile && (v.tile.props & (1 << p.bit)) !== 0} label={p.name} onchange={(on) => void setProp(p.bit, on)} /></div>
        {:else}<p class="rk-text dim">{t("kacheln-keine-eigenschaften")}</p>{/each}
        {#if v.propDefs.length < 8}<div class="rk-reihe"><input class="inp wachs" data-kc="prop-neu" aria-label={t("kacheln-eigenschaft-neu")} placeholder={t("kacheln-eigenschaft-neu")} bind:value={neueProp} onkeydown={(e) => { if (e.key === "Enter") { void propNew(neueProp); neueProp = ""; } }} />
          <button type="button" class="btn" data-act="prop-neu" disabled={!neueProp.trim()} onclick={() => { void propNew(neueProp); neueProp = ""; }}>{t("kacheln-hinzufuegen")}</button></div>{/if}
        <hr />
        <h4 class="kapitel">{t("kacheln-groesse")}</h4>
        <div class="rk-reihe"><span class="rk-text dim">{t("kacheln-breite")}</span><Zahlenfeld value={gw} min={1} max={16} label={t("kacheln-breite")} breite={44} data={{ "data-kc": "gw" }} onchange={(n) => (gw = n)} />
          <span class="rk-text dim">{t("kacheln-hoehe")}</span><Zahlenfeld value={gh} min={1} max={16} label={t("kacheln-hoehe")} breite={44} data={{ "data-kc": "gh" }} onchange={(n) => (gh = n)} /></div>
        <div class="rk-reihe"><button type="button" class="btn" data-act="size" disabled={gw === v.tw && gh === v.th} onclick={() => void setSize(gw, gh)}>{t("kacheln-uebernehmen")}</button></div>
        {#if v.angebot.length || v.charsets.length > 1}
          <hr />
          <h4 class="kapitel">{t("kacheln-zeichensaetze-kurz")}</h4>
          {#if v.angebot.length}<div class="rk-reihe"><span class="wachs" data-kc="angebot-feld"><Auswahl value={angebotSel} label={t("kacheln-zeichensatz-hinzu")} data={{ "data-kc": "angebot" }} optionen={v.angebot.map((a) => ({ id: a, label: a }))} onchange={(a) => (angebotSel = String(a))} /></span><button type="button" class="btn" data-act="cs-add" onclick={() => void charsetAdd(angebotSel)}>{t("kacheln-hinzufuegen")}</button></div>{/if}
          {#if v.charsets.length > 1}<div class="rk-reihe">{#each v.charsets as cs, i (cs)}<button type="button" class="btn" data-act="cs-remove" disabled={v.usedCharset[i]} use:hinweis={v.usedCharset[i] ? t("kacheln-zeichensatz-benutzt") : ""} onclick={() => void charsetRemove(i)}>{t("kacheln-entfernen", { name: cs.split("/").pop() ?? cs })}</button>{/each}</div>{/if}
        {/if}
      </Kasten>

      <Kasten titel={t("kacheln-kasten-speicher")} art="info">
        {#if v.fill}
          <h4 class="kapitel">{t("kacheln-zielzeichensatz")}</h4>
          {#if v.fill.err}<p class="rk-text bad" data-kc="fill">{v.fill.err}</p>
          {:else}<div class="bar2" role="progressbar" aria-valuemin="0" aria-valuemax={v.fill.max} aria-valuenow={v.fill.used} aria-label={t("kacheln-fuellstand-label")}><div style={`width:${fuellProzent}%`}></div></div>
            <p class="rk-text" data-kc="fill"><b>{v.fill.used}</b> {t("kacheln-fuellstand", { max: v.fill.max, frei: v.fill.max - v.fill.used })}</p>{/if}
          <p class="rk-text dim">{t("kacheln-fuellstand-hinweis")}</p>
        {/if}
        {#if v.banks.length}<p class="rk-text dim" data-kc="banken">{t("kacheln-banken", { n: v.banks.length })}</p>{/if}
      </Kasten>
    {/snippet}

    {#snippet fuss()}
      <span data-kc="fuss">{t("kacheln-fuss", { n: v.sel, count: v.count })}</span>
      {#if v.tile}<span data-kc="chip"><b>{v.tile.name}</b></span><span>{t("kacheln-fuss-zelle", { x: (v.cur % v.tw) + 1, y: Math.floor(v.cur / v.tw) + 1 })}</span>{/if}
    {/snippet}
  </Rahmen>
{/if}

{#if frageOffen && v?.ask}
  <Dialog open={true} title={v.ask.kind === "delete" ? t("kacheln-loeschen-titel") : t("kacheln-groesse-titel")}>
    {#snippet children()}<p data-kc="frage">{v.ask?.kind === "delete" ? t("kacheln-loeschen-text", { i: v.ask.i, uses: v.ask.uses }) : t("kacheln-groesse-text", { w: v.ask?.kind === "size" ? v.ask.w : 0, h: v.ask?.kind === "size" ? v.ask.h : 0 })}</p>{/snippet}
    {#snippet footer()}
      <button type="button" class="btn" data-ask="no" onclick={() => void askNo()}>{t("dialog-abbrechen")}</button>
      <button type="button" class="btn pri" data-ask="yes" onclick={() => void askYes()}>{v.ask?.kind === "delete" ? t("kacheln-loeschen") : t("kacheln-uebernehmen")}</button>
    {/snippet}
  </Dialog>
{/if}

{#if askOpen}
  <Dialog bind:open={askOpen} title={t("kacheln-frage-titel")}>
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
  .blank h2 { color: var(--text); font-size: var(--fs-5); } .blank p { max-width: 420px; } .row { display: flex; gap: var(--s-2); flex-wrap: wrap; align-items: center; }
  .files { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--s-1); overflow: auto; }
  .dim { color: var(--dim); } .small { font-size: var(--fs-2); }
  .kacheln { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: var(--s-1); align-content: start; flex: 0 1 auto; min-height: 0; overflow: auto; padding: var(--s-1); }
  .kt { display: flex; flex-direction: column; align-items: center; gap: var(--s-1); padding: var(--s-1); border-radius: var(--r-ctl); border: 1px solid transparent; cursor: pointer; min-width: 0; } .kt:hover { background: var(--hover); } .kt.on { border-color: var(--accent); background: var(--accentbg); } .kt:focus-visible { outline: 2px solid var(--accent2); }
  .kt img { width: 100%; max-width: 48px; image-rendering: pixelated; border-radius: var(--s-1); } .kn { font-size: var(--fs-1); max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } .ku { font-size: var(--fs-1); color: var(--dim); } .dbl { color: var(--warn); font-weight: 600; }
  .gross { position: relative; background: var(--schwarz); border-radius: var(--r-sm); overflow: hidden; touch-action: none; } .gross img { display: block; width: 100%; height: 100%; image-rendering: pixelated; }
  .cells { position: absolute; inset: 0; display: grid; } .zl { border: 1px solid var(--weiss-14); cursor: crosshair; } .zl.on { outline: 2px solid var(--accent); outline-offset: -2px; } .zl:focus-visible { outline: 3px solid var(--accent2); outline-offset: -3px; }
  .tbox { position: relative; width: 100%; flex: none; background: var(--schwarz); border-radius: var(--r-sm); overflow: hidden; } .tbox img { display: block; width: 100%; height: 100%; image-rendering: pixelated; }
  .tcells { position: absolute; inset: 0; display: grid; grid-template-columns: repeat(16, 1fr); } .tz { cursor: pointer; box-shadow: inset 0 0 0 0.5px var(--weiss-14); } .tz.on { outline: 2px solid var(--accent); outline-offset: -2px; } .tz:hover { background: var(--weiss-18); } .tz:focus-visible { outline: 2px solid var(--accent2); outline-offset: -2px; }
  .umbruch :global(.seg) { flex-wrap: wrap; } .umbruch :global(.seg button) { flex: 1 0 auto; justify-content: center; }
  .wachs { flex: 1; min-width: 0; } .wachs > :global(.aw) { width: 100%; }
  .bar2 { height: 8px; border-radius: var(--r-pill); background: var(--card); overflow: hidden; } .bar2 > div { height: 100%; background: var(--accent); }
</style>
