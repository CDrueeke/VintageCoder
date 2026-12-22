<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Slider from "../lib/components/Slider.svelte";
  import { openExport } from "../lib/export.svelte";
  import { alleEinblenden, answerAsk, imp, importAusfuehren, importOeffnen, kl, klingt, KLAVIER, naechsteStimme, sicht, stimmeUmschalten, vorspielen, openSong, pickSong, saveSong, songDateien, songRedo, songUndo, spielen, stoppen, tk, trackerOp as op, umschaltenSpielen, wg, wiedergabeAbfrage } from "../lib/tracker.svelte";
  import Dialog from "../lib/components/Dialog.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import Segment from "../lib/components/Segment.svelte";
  import Tooltip from "../lib/components/Tooltip.svelte";
  import Rahmen from "../lib/components/Rahmen.svelte";
  import Kasten from "../lib/components/Kasten.svelte";
  import Zahlenfeld from "../lib/components/Zahlenfeld.svelte";
  import Auswahl from "../lib/components/Auswahl.svelte";
  import { dateiaktionen } from "../lib/components/dateiaktionen";
  import type { Aktion, Gruppe } from "../lib/components/leiste";
  import { singleKeyOk, ui } from "../lib/state.svelte";
  import { t } from "../lib/i18n.svelte";
  // Tracker im gemeinsamen Rahmen (DESIGN.md §4): Datei-Aktionen in der Kopfzeile, eine Werkzeugleiste (Wiedergabe, Umformen, Rückgängig), Liste (Reihenfolge, Muster, Instrumente, Songs),
  // in der Mitte das Raster des gewählten Musters (Zellen „Note Instrument“), Seitenspalte (Eingabe und Klaviatur = Werkzeug, Song und Instrument = Dokument, Überblick = Info), Fußzeile (Wiedergabe, Position).
  // Das Raster ist eine Auswahlliste: Pfeiltasten bewegen den Cursor, Umschalt erweitert die Auswahl, Klaviertasten tragen Noten ein (nach der Position der Taste). Die Dateien wählt der Projektbaum.
  const v = $derived(tk.view);
  const dateien = $derived(songDateien(ui.project?.tree));
  const hex2 = (i: number) => i.toString(16).toUpperCase().padStart(2, "0");
  let askOpen = $state(false);
  $effect(() => { askOpen = tk.ask !== null; });
  $effect(() => { if (!askOpen && tk.ask) void answerAsk("cancel"); });
  const farben = ["#8c7dff", "#7dd3fc", "#fbbf24", "#f87171", "#4ade80", "#f0abfc", "#fdba74", "#94a3b8"];

  // Wiedergabe (E5.2): Abfrage läuft nur, solange der Song spielt; die spielende Zeile wird markiert und bei „Mitscrollen“ sichtbar gehalten
  $effect(() => { wiedergabeAbfrage(!!v?.spielt); });
  // Vorhörton beim Eintragen: Taste der Klaviatur leuchtet kurz
  $effect(() => { const a = v?.audition; if (a && v) klingt(a.note - 1 - v.octave * 12); });
  const stand = $derived(v?.spielt ? wg.stand : null);
  const spielZeile = $derived(v && stand?.playing && (v.kind === "play" || v.spielModus === "pattern" || v.order[stand.ord] === v.pattern) ? stand.row : -1);
  $effect(() => { if (spielZeile >= 0 && wg.folgen) document.querySelector(`[data-tk=raster] [data-tk=zelle][data-r="${spielZeile}"][data-c="0"]`)?.scrollIntoView({ block: "nearest" }); });
  const pegel = (c: number) => Math.min(100, Math.round((stand?.peaks[c] ?? 0) * 140));
  let zfokus = $state(0); let zz: HTMLElement[] = []; let zug: [number, number] | null = null;
  const sichtbar = $derived(Array.from({ length: v?.channels ?? 0 }, (_, c) => c).filter((c) => !sicht.versteckt.includes(c)));
  const spalten = $derived(`40px repeat(${sichtbar.length}, minmax(96px, 1fr))`);
  const idx = (r: number, c: number) => r * (v?.channels ?? 1) + c;
  $effect(() => { if (v) zfokus = idx(v.cursor[0], v.cursor[1]); });
  const inSel = (r: number, c: number) => !!v?.sel && r >= v.sel[0] && r <= v.sel[2] && c >= v.sel[1] && c <= v.sel[3];
  function fokus(r: number, c: number) { zfokus = idx(r, c); zz[zfokus]?.focus(); }
  const zelleAn = (e: PointerEvent): [number, number] | null => { const el = document.elementFromPoint(e.clientX, e.clientY) as HTMLElement | null; const k = el?.closest("[data-r]"); if (!k) return null; return [Number(k.getAttribute("data-r")), Number(k.getAttribute("data-c"))]; };
  function down(e: PointerEvent, r: number, c: number) { if (e.button !== 0) return; zug = [r, c]; fokus(r, c); void op(e.shiftKey && v ? { kind: "select", r0: v.cursor[0], c0: v.cursor[1], r1: r, c1: c } : { kind: "cursor", r, c }); }
  function move(e: PointerEvent) { if (!zug) return; const p = zelleAn(e); if (p && (p[0] !== zug[0] || p[1] !== zug[1]) && e.buttons) { void op({ kind: "select", r0: zug[0], c0: zug[1], r1: p[0], c1: p[1] }); } }
  function up() { zug = null; }
  function taste(e: KeyboardEvent) {
    if (!v) return; const mod = e.metaKey || e.ctrlKey;
    const pfeil: [number, number] | null = e.key === "ArrowUp" ? [-1, 0] : e.key === "ArrowDown" ? [1, 0] : e.key === "ArrowLeft" ? [0, -1] : e.key === "ArrowRight" ? [0, 1] : null;
    const stop = () => { e.preventDefault(); e.stopPropagation(); };
    if (pfeil) { stop(); if (e.altKey && pfeil[1] === 0) { void op({ kind: "cell_instrument", dx: -pfeil[0] }); return; } void op({ kind: "move", dr: pfeil[0], dc: pfeil[1] === 0 ? 0 : naechsteStimme(v.cursor[1], pfeil[1], v.channels), extend: e.shiftKey }).then(() => fokus(tk.view!.cursor[0], tk.view!.cursor[1])); return; }
    if (e.key === "PageDown" || e.key === "PageUp") { stop(); void op({ kind: "move", dr: e.key === "PageDown" ? 8 : -8, dc: 0, extend: e.shiftKey }).then(() => fokus(tk.view!.cursor[0], tk.view!.cursor[1])); return; }
    if (e.key === "Home" || e.key === "End") { stop(); void op({ kind: "jump", r: e.key === "Home" ? 0 : v.rows - 1 }).then(() => fokus(tk.view!.cursor[0], tk.view!.cursor[1])); return; }
    if (e.key === "Delete" || e.key === "Backspace") { stop(); void op({ kind: "clear" }); return; }
    if (mod) { const k = e.key.toLowerCase(); if (k === "c") { stop(); void op({ kind: "copy" }); } else if (k === "x") { stop(); void op({ kind: "cut" }); } else if (k === "v") { stop(); void op({ kind: "paste" }); } else if (k === "a") { stop(); void op({ kind: "select_all" }); } return; }
    if (!singleKeyOk(e)) return;
    if (e.key === "[" ) { stop(); void op({ kind: "instrument_cur", d: -1 }); return; } if (e.key === "]") { stop(); void op({ kind: "instrument_cur", d: 1 }); return; }
    if (e.key === ",") { stop(); void op({ kind: "octave", d: -1 }); return; } if (e.key === ".") { stop(); void op({ kind: "octave", d: 1 }); return; }
    if (e.key === "1") { stop(); void op({ kind: "note_end" }); return; }
    if (e.code === "Space") { stop(); void umschaltenSpielen(e.shiftKey ? "pattern" : "song"); return; }
    const h = KLAVIER[e.code]; if (h !== undefined && !e.altKey) { stop(); void op({ kind: "note", halbton: h }).then(() => fokus(tk.view!.cursor[0], tk.view!.cursor[1])); }
  }
  const noteTxt = (z: string) => z.slice(0, 3); const insTxt = (z: string) => z.slice(4);
  const wellen = $derived([{ id: "triangle", label: t("tracker-welle-dreieck") }, { id: "saw", label: t("tracker-welle-saege") }, { id: "pulse", label: t("tracker-welle-rechteck") }, { id: "noise", label: t("tracker-welle-rauschen") }]);
  const dists = $derived([{ id: "pure", label: t("tracker-dist-rein") }, { id: "bass", label: t("tracker-dist-bass") }, { id: "buzz", label: t("tracker-dist-buzz") }, { id: "gritty", label: t("tracker-dist-gritty") }]);
  const ins = $derived(v?.instruments[v.insSel]);
  const adsr = $derived(ins ? [{ k: "a", label: t("tracker-anschlag"), w: ins.a ?? 0 }, { k: "d", label: t("tracker-abfall"), w: ins.d ?? 0 }, { k: "s", label: t("tracker-halten"), w: ins.s ?? 0 }, { k: "r", label: t("tracker-ausklang"), w: ins.r ?? 0 }] : []);
  // Klaviatur: zwei Oktaven plus Schlusston ab der Oktave der Eingabe; Beschriftung = Computertaste (nach Tastenposition)
  const NOTEN = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
  const taste2 = (h: number) => { const code = Object.entries(KLAVIER).find(([, x]) => x === h)?.[0] ?? ""; return code.replace(/^Key|^Digit/, ""); };
  const tasten = $derived.by(() => { let w = 0; return Array.from({ length: 25 }, (_, h) => { const schwarz = [1, 3, 6, 8, 10].includes(h % 12); if (!schwarz) w++; return { h, schwarz, links: (w / 15) * 100 - 2.6, label: ui.keyHints ? taste2(h) : "", name: `${NOTEN[h % 12]}${(v?.octave ?? 0) + Math.floor(h / 12)}` }; }); });
  let ersterZug = true; const regler = (key: string, value: number, first: boolean) => void op({ kind: "ins_value", key, value, first });
  let nameText = $state(""); $effect(() => { if (ins) nameText = ins.name; });

  // Die im Baum gewählte Datei ist die geöffnete (auch nach „Abbrechen“ der Rückfrage)
  $effect(() => { const r = v?.rel; if (r && tk.ask === null) ui.selected = r; });
  const masse = $derived(v ? `${v.channels} ${t("tracker-stimmen")} · ${v.rows} ${t("tracker-zeilen")} · ${t("tracker-tempo")} ${v.tempo}` : "");
  const imp2 = (id: string, text: string, rmt: boolean): Aktion => ({ id, label: `${text} …`, text: `${text} …`, tipp: rmt ? undefined : t("tracker-konvertieren-titel"), rang: 30, data: { "data-act": id }, run: () => void importOeffnen(rmt) });
  /** ② Datei-Aktionen: nur hier (DESIGN.md §4); einen neuen Song legt der Projektbaum an */
  const datei = $derived<Gruppe[]>(!v ? [] : dateiaktionen({
    rel: v.rel, dirty: v.dirty,
    oeffnen: { label: t("tracker-leer-oeffnen"), run: () => void pickSong() },
    importieren: v.kind === "song" ? [imp2("konvertieren", t("tracker-konvertieren"), false), ...(v.pokey ? [imp2("rmt-import", t("tracker-rmt-import"), true)] : [])] : undefined,
    exportieren: () => { if (tk.docId !== null) void openExport(tk.docId); },
    speichern: () => void saveSong(),
  }));
  /** ③ Werkzeugleiste: Wiedergabe · Umformen · Rückgängig, rechts die Ansicht */
  const werkzeuge = $derived<Gruppe[]>(!v ? [] : [
    { id: "wiedergabe", label: t("tracker-gruppe-wiedergabe"), aktionen: [
      { id: "play-song", label: t("tracker-abspielen-song"), icon: "play", an: v.spielt && v.spielModus === "song", gesperrt: v.spielt && v.spielModus === "song", data: { "data-act": "play-song" }, run: () => void spielen("song") },
      { id: "play-pattern", label: t("tracker-abspielen-muster"), text: t("tracker-muster-kurz"), an: v.spielt && v.spielModus === "pattern", data: { "data-act": "play-pattern" }, run: () => void spielen("pattern") },
      { id: "stop", label: t("tracker-stopp"), icon: "stop", gesperrt: !v.spielt, data: { "data-act": "stop" }, run: () => void stoppen() },
    ] },
    { id: "umformen", label: t("tracker-gruppe-umformen"), aktionen: [
      { id: "transpose-up", label: t("tracker-halbton-hoch"), text: t("tracker-halbton-hoch"), rang: 40, data: { "data-act": "transpose-up" }, run: () => void op({ kind: "transpose", n: 1 }) },
      { id: "transpose-down", label: t("tracker-halbton-runter"), text: t("tracker-halbton-runter"), rang: 40, data: { "data-act": "transpose-down" }, run: () => void op({ kind: "transpose", n: -1 }) },
      { id: "apply-ins", label: t("tracker-instrument-anwenden"), text: t("tracker-instrument-anwenden"), rang: 30, data: { "data-act": "apply-ins" }, run: () => void op({ kind: "apply_instrument" }) },
    ] },
    { id: "verlauf", aktionen: [
      { id: "undo", label: t("cmd-rueckgaengig"), icon: "undo", rang: 80, gesperrt: !v.canUndo, data: { "data-act": "undo" }, run: () => void songUndo() },
      { id: "redo", label: t("cmd-wiederholen"), icon: "redo", rang: 80, gesperrt: !v.canRedo, data: { "data-act": "redo" }, run: () => void songRedo() },
    ] },
    { id: "ansicht", label: t("sprite-gruppe-ansicht"), rechts: true, aktionen: [
      { id: "folgen", label: t("tracker-mitscrollen"), text: t("tracker-mitscrollen"), rang: 60, an: wg.folgen, data: { "data-tk": "folgen" }, run: () => (wg.folgen = !wg.folgen) },
    ] },
  ]);
</script>


{#if !v}
  <div class="blank">
    <Icon name="music" size={28} />
    <h2>{t("tracker-leer-titel")}</h2>
    {#if !ui.project}<p>{t("tracker-leer-kein-projekt")}</p>
    {:else}
      <p>{t("tracker-leer-text")}</p>
      {#if dateien.length}<ul class="files" aria-label={t("tracker-dateien")}>{#each dateien as f (f)}<li><button type="button" class="btn" data-tk="open" onclick={() => void openSong(f)}>{f}</button></li>{/each}</ul>
      {:else}<p class="dim small">{t("tracker-keine-dateien")}</p>{/if}
      <div class="row"><button type="button" class="btn pri" onclick={() => void pickSong()}>{t("tracker-leer-oeffnen")}</button></div>
    {/if}
  </div>
{:else}
  <Rahmen fenster="tracker" label={t("view-title-musik")} art={t(v.kind === "song" ? "tracker-marke" : "tracker-marke-play")} name={v.name || v.title.replace(/\.(vcsong|vcplay)$/i, "")} ungespeichert={v.dirty} {masse} {datei} {werkzeuge} listeTitel={t("tracker-liste-titel")} flaecheLabel={t("tracker-raster-label")}>
    {#snippet liste()}
      {#if v.kind === "song"}
        <div class="rk-kopf"><h3 class="kapitel">{t("tracker-reihenfolge")}</h3><span class="rk-anzahl">{v.order.length}</span></div>
        <div class="rk-eintraege" role="listbox" aria-label={t("tracker-reihenfolge-label", { n: v.order.length })} data-tk="reihenfolge" tabindex="-1">
          {#each v.order as p, i (i)}
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <div role="option" class="rk-eintrag" class:on={i === v.ordSel} tabindex={i === v.ordSel ? 0 : -1} aria-selected={i === v.ordSel} aria-setsize={v.order.length} aria-posinset={i + 1} aria-label={t("tracker-eintrag-ansage", { i: hex2(i), p: hex2(p) })} data-tk="eintrag" data-i={i}
              onclick={() => void op({ kind: "ord_select", i })} onkeydown={(e) => { if (e.key === "ArrowDown") { e.preventDefault(); void op({ kind: "ord_select", i: Math.min(v.order.length - 1, i + 1) }); } else if (e.key === "ArrowUp") { e.preventDefault(); void op({ kind: "ord_select", i: Math.max(0, i - 1) }); } }}>
              <span class="mono rk-dim">{hex2(i)}</span><span class="rk-nm">{t("tracker-muster-nr", { n: p + 1 })}</span>{#if i === v.loop}<Tooltip text={t("tracker-schleife")}><span class="schl" role="img" aria-label={t("tracker-schleife")}>↻</span></Tooltip>{/if}</div>
          {/each}
        </div>
        <div class="rk-reihe">
          <button type="button" class="btn" data-act="ord-append" onclick={() => void op({ kind: "ord_append" })}>{t("tracker-anhaengen")}</button>
          <button type="button" class="btn" data-act="ord-set" onclick={() => void op({ kind: "ord_set" })}>{t("tracker-setzen")}</button>
          <button type="button" class="btn" data-act="ord-remove" disabled={v.order.length < 2} onclick={() => void op({ kind: "ord_remove" })}>{t("tracker-entfernen")}</button>
          <Tooltip text={t("tracker-nach-oben")}><button type="button" class="ibtn" data-act="ord-up" aria-label={t("tracker-nach-oben")} onclick={() => void op({ kind: "ord_move", d: -1 })}><Icon name="arru" size={16} /></button></Tooltip>
          <Tooltip text={t("tracker-nach-unten")}><button type="button" class="ibtn" data-act="ord-down" aria-label={t("tracker-nach-unten")} onclick={() => void op({ kind: "ord_move", d: 1 })}><Icon name="arrd" size={16} /></button></Tooltip>
        </div>
        <div class="rk-feld"><span class="rk-dim">{t("tracker-schleife-ab")}</span><Zahlenfeld value={v.loop} min={0} max={v.order.length - 1} label={t("tracker-schleife-ab")} breite={48} data={{ "data-tk": "loop" }} onchange={(n) => void op({ kind: "loop", l: n })} /></div>
        <hr class="rk-linie" />
        <div class="rk-kopf"><h3 class="kapitel">{t("tracker-muster")}</h3>
          <Tooltip text={t("tracker-muster-neu")}><button type="button" class="ibtn" data-act="pattern-new" aria-label={t("tracker-muster-neu")} onclick={() => void op({ kind: "pattern_new" })}><Icon name="plus" size={16} /></button></Tooltip></div>
        <div class="rk-reihe" role="group" aria-label={t("tracker-muster-wahl")}>{#each Array.from({ length: v.patternCount }, (_, i) => i) as p (p)}<button type="button" class="btn tgl" class:on={p === v.pattern} aria-pressed={p === v.pattern} data-tk="muster" data-p={p} onclick={() => void op({ kind: "pattern", p })}>{t("tracker-muster-nr", { n: p + 1 })}</button>{/each}</div>
        <div class="rk-reihe"><button type="button" class="btn" data-act="pattern-dup" onclick={() => void op({ kind: "pattern_dup" })}>{t("tracker-muster-dup")}</button><button type="button" class="btn" data-act="pattern-delete" disabled={v.patternCount < 2} onclick={() => void op({ kind: "pattern_delete" })}>{t("tracker-muster-loeschen")}</button></div>
      {:else}
        <div class="rk-kopf"><h3 class="kapitel">{t("tracker-muster")}</h3>
          <Tooltip text={t("tracker-muster-neu")}><button type="button" class="ibtn" data-act="pattern-new" aria-label={t("tracker-muster-neu")} onclick={() => void op({ kind: "pattern_new" })}><Icon name="plus" size={16} /></button></Tooltip></div>
        <p class="rk-text rk-dim">{t("tracker-play-hinweis")}</p>
      {/if}
      <hr class="rk-linie" />
      <div class="rk-kopf"><h3 class="kapitel">{t("tracker-instrumente")}</h3><span class="rk-anzahl">{v.instruments.length} / {v.maxInstruments}</span></div>
      <div class="rk-eintraege" role="listbox" aria-label={t("tracker-instrumente-label", { n: v.instruments.length })} data-tk="instrumente" tabindex="-1">
        {#each v.instruments as x, i (i)}
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <div role="option" class="rk-eintrag" class:on={i === v.insSel} tabindex={i === v.insSel ? 0 : -1} aria-selected={i === v.insSel} aria-setsize={v.instruments.length} aria-posinset={i + 1} aria-label={t("tracker-instrument-ansage", { i: hex2(i), name: x.name })} data-tk="instrument" data-i={i}
            onclick={() => void op({ kind: "ins_select", i })} onkeydown={(e) => { if (e.key === "ArrowDown") { e.preventDefault(); void op({ kind: "ins_select", i: Math.min(v.instruments.length - 1, i + 1) }); } else if (e.key === "ArrowUp") { e.preventDefault(); void op({ kind: "ins_select", i: Math.max(0, i - 1) }); } }}>
            <span class="mono rk-dim">{hex2(i)}</span><i class="pkt" style={`background:${farben[i % farben.length]}`}></i><span class="rk-nm">{x.name}</span><span class="rk-dim">{x.wave ?? x.dist ?? ""}</span></div>
        {/each}
      </div>
      <div class="rk-reihe"><button type="button" class="btn" data-act="ins-new" disabled={v.instruments.length >= v.maxInstruments} onclick={() => void op({ kind: "ins_new" })}>{t("tracker-instrument-neu")}</button>
        <button type="button" class="btn" data-act="ins-dup" disabled={v.instruments.length >= v.maxInstruments} onclick={() => void op({ kind: "ins_dup" })}>{t("tracker-muster-dup")}</button>
        <Tooltip text={t("tracker-instrument-loeschen-hinweis")}><button type="button" class="btn" data-act="ins-delete" disabled={v.instruments.length < 2 || v.insSel + 1 !== v.instruments.length || !!ins?.used} onclick={() => void op({ kind: "ins_delete" })}>{t("tracker-muster-loeschen")}</button></Tooltip></div>
      {#if dateien.length > 1}
        <hr class="rk-linie" />
        <div class="rk-kopf"><h3 class="kapitel">{t("tracker-dateien")}</h3><span class="rk-anzahl">{dateien.length}</span></div>
        <ul class="rk-eintraege" data-tk="files">{#each dateien as f (f)}<li><button type="button" class="rk-eintrag" class:on={f === v.rel} aria-current={f === v.rel ? "true" : undefined} onclick={() => void openSong(f)} title={f}><Icon name="music" size={14} /><span class="rk-nm">{f.split("/").pop()}</span>{#if f === v.rel && v.dirty}<span class="rk-warn" aria-hidden="true">●</span>{/if}</button></li>{/each}</ul>
      {/if}
    {/snippet}

    {#snippet flaeche()}
      <div class="rasterbox" data-tk="raster">
        <div class="kopf" style={`grid-template-columns:${spalten}`}><span></span>{#each sichtbar as c (c)}<span class="kh"><span class="kn"><i class="pkt" style={`background:${farben[c % farben.length]}`}></i>{t("tracker-stimme", { n: c + 1 })}</span>
          <button type="button" class="ms" class:an={v.mute[c]} aria-pressed={!!v.mute[c]} aria-label={t("tracker-stumm", { n: c + 1 })} data-tk="mute" data-c={c} onclick={() => void op({ kind: "mute", c })}>M</button>
          <button type="button" class="ms" class:an={v.solo[c]} aria-pressed={!!v.solo[c]} aria-label={t("tracker-solo", { n: c + 1 })} data-tk="solo" data-c={c} onclick={() => void op({ kind: "solo", c })}>S</button>
          <i class="vu" aria-hidden="true" data-tk="pegel" data-c={c}><b style={`width:${pegel(c)}%`}></b></i></span>{/each}</div>
        <div class="rws" role="listbox" aria-label={t("tracker-raster-liste", { r: v.rows, c: v.channels })} tabindex="-1" onkeydown={taste} onpointermove={move} onpointerup={up}>
          {#each v.grid as zeile, r (r)}
            <div class="rwx" class:beat={r % 4 === 0} class:pl={r === spielZeile} style={`grid-template-columns:${spalten}`}><span class="rn mono">{hex2(r)}</span>
              {#each zeile as z, c (c)}{#if !sicht.versteckt.includes(c)}
                <div role="option" class="zl mono" class:cur={v.cursor[0] === r && v.cursor[1] === c} class:sel={inSel(r, c)} class:leer={z === "--- --"} bind:this={zz[idx(r, c)]} tabindex={idx(r, c) === zfokus ? 0 : -1} aria-selected={v.cursor[0] === r && v.cursor[1] === c} aria-setsize={v.rows * v.channels} aria-posinset={idx(r, c) + 1}
                  aria-label={t("tracker-zelle-ansage", { r: hex2(r), c: c + 1, note: noteTxt(z), ins: insTxt(z) })} data-tk="zelle" data-r={r} data-c={c} onfocus={() => (zfokus = idx(r, c))} onpointerdown={(e) => down(e, r, c)}>
                  <span class="nt">{z === "--- --" ? "···" : noteTxt(z)}</span><span class="ii">{z === "--- --" ? "··" : insTxt(z)}</span></div>{/if}
              {/each}</div>
          {/each}
        </div>
      </div>
    {/snippet}

    {#snippet seite()}
      <Kasten titel={t("tracker-kasten-eingabe")} art="werkzeug">
        <div class="rk-reihe zahlen">
          <label class="rk-feld"><span class="rk-dim">{t("tracker-oktave")}</span><Zahlenfeld value={v.octave} min={0} max={7} label={t("tracker-oktave")} breite={52} data={{ "data-tk": "oktave" }} onchange={(n) => void op({ kind: "octave", d: n - v.octave })} /></label>
          <label class="rk-feld"><span class="rk-dim">{t("tracker-schritt")}</span><Zahlenfeld value={v.step} min={0} max={16} label={t("tracker-schritt")} breite={52} data={{ "data-tk": "schritt" }} onchange={(n) => void op({ kind: "step", n })} /></label>
        </div>
        {#if v.channels > 1}
          <hr />
          <div class="rk-feld" role="group" aria-label={t("tracker-stimmen-sichtbar")} data-tk="stimmen"><span class="kapitel">{t("tracker-stimmen")}</span>
            <div class="rk-reihe">{#each Array.from({ length: v.channels }, (_, c) => c) as c (c)}<button type="button" class="btn tgl" class:on={!sicht.versteckt.includes(c)} aria-pressed={!sicht.versteckt.includes(c)} data-tk="stimme" data-c={c} onclick={() => stimmeUmschalten(c)}>{c + 1}</button>{/each}<button type="button" class="btn" data-tk="alle-stimmen" disabled={!sicht.versteckt.length} onclick={alleEinblenden}>{t("tracker-alle-einblenden")}</button></div></div>
        {/if}
        <hr />
        <span class="kapitel">{t("tracker-klaviatur")}</span>
        <div class="klav" role="group" aria-label={t("tracker-klaviatur-label", { o: v.octave })} data-tk="klaviatur">
          {#each tasten as k (k.h)}<button type="button" class="kt" class:schwarz={k.schwarz} class:klingt={kl.halbton === k.h || (stand?.notes ?? []).some((n) => n != null && n - 1 - v.octave * 12 === k.h)} style={k.schwarz ? `left:${k.links}%` : ""} data-tk="taste" data-h={k.h} aria-label={t("tracker-taste-ansage", { note: k.name })} onpointerdown={(e) => { e.preventDefault(); void vorspielen(k.h); }}><span class="tl">{k.label}</span></button>{/each}
        </div>
        <p class="rk-text rk-dim">{t("tracker-klaviatur-hinweis")}</p>
        <p class="rk-text rk-dim mono">{t("tracker-tasten-hinweis")}</p>
      </Kasten>

      <Kasten titel={t(v.kind === "song" ? "tracker-marke" : "tracker-marke-play")} art="dokument">
        <div class="rk-reihe zahlen">
          <label class="rk-feld"><span class="rk-dim">{t("tracker-tempo")}</span><Zahlenfeld value={v.tempo} min={1} max={255} label={t("tracker-tempo")} breite={52} data={{ "data-tk": "tempo" }} onchange={(n) => void op({ kind: "tempo", t: n })} /></label>
          <label class="rk-feld"><span class="rk-dim">{t("tracker-zeilen")}</span><Zahlenfeld value={v.rows} min={1} max={128} label={t("tracker-zeilen")} breite={52} data={{ "data-tk": "rows" }} onchange={(n) => void op({ kind: "rows", n })} /></label>
        </div>
        <label class="rg"><span class="rk-dim">{t("tracker-lautstaerke")}</span><Slider nur breite="voll" min={0} max={15} value={v.volume} label={t("tracker-lautstaerke")} data={{ "data-tk": "volume" }} onchange={(n) => void op({ kind: "volume", v: n })} /><span class="wert mono">{v.volume}</span></label>
        {#if ins}
          <hr />
          <h4 class="kapitel">{t("tracker-instrument-titel-n", { n: hex2(v.insSel), name: ins.name })}</h4>
          <input class="inp" data-tk="ins-name" aria-label={t("tracker-instrument-name")} bind:value={nameText} onchange={(e) => regler("name", e.currentTarget.value as unknown as number, true)} />
          {#if v.pokey}
            <div class="rk-feld zwei"><span class="rk-dim">{t("tracker-verzerrung")}</span><Segment small label={t("tracker-verzerrung")} items={dists} value={ins.dist ?? "pure"} onselect={(id) => void op({ kind: "ins_value", key: "dist", value: id })} /></div>
            <div class="rk-feld"><span class="rk-dim">{t("tracker-huellkurve")}</span>
              <div class="env" role="group" aria-label={t("tracker-huellkurve-label")} data-tk="env">
                {#each (ins.env ?? []) as w, k (k)}<div class="eb"><Slider nur senkrecht min={0} max={15} value={w} label={t("tracker-env-bild", { k: k + 1, w })} data={{ "data-tk": "env-bild", "data-k": String(k) }} oninput={(n) => void op({ kind: "envelope", k, v: n, first: false })} onchange={() => void op({ kind: "ins_select", i: v.insSel })} /><span class="mono rk-dim">{w}</span></div>{/each}
              </div></div>
            <div class="rk-feld"><span class="rk-dim">{t("tracker-env-schleife")}</span><Zahlenfeld value={ins.loop ?? 15} min={0} max={15} label={t("tracker-env-schleife")} breite={52} data={{ "data-tk": "env-loop" }} onchange={(n) => void op({ kind: "ins_value", key: "loop", value: n })} /></div>
          {:else}
            <div class="rk-feld zwei"><span class="rk-dim">{t("tracker-klangform")}</span><Segment small label={t("tracker-klangform")} items={wellen} value={ins.wave ?? "pulse"} onselect={(id) => void op({ kind: "ins_value", key: "wave", value: id })} /></div>
            {#each adsr as x (x.k)}
              <label class="rg"><span class="rk-dim">{x.label}</span><Slider nur breite="voll" min={0} max={15} value={x.w} label={x.label} data={{ "data-tk": `adsr-${x.k}` }} oninput={(n) => { regler(x.k, n, ersterZug); ersterZug = false; }} onchange={() => (ersterZug = true)} /><span class="wert mono">{x.w}</span></label>
            {/each}
            {#if (ins.wave ?? "pulse") === "pulse"}<label class="rg"><span class="rk-dim">{t("tracker-pulsbreite")}</span><Slider nur breite="voll" min={0} max={4095} value={ins.pw ?? 2048} label={t("tracker-pulsbreite")} data={{ "data-tk": "pw" }} oninput={(n) => { regler("pw", n, ersterZug); ersterZug = false; }} onchange={() => (ersterZug = true)} /><span class="wert mono">{Math.round(((ins.pw ?? 2048) / 4096) * 100)} %</span></label>{/if}
          {/if}
        {/if}
      </Kasten>

      <Kasten titel={t("tracker-kasten-info")} art="info">
        <dl class="rk-werte" data-tk="info">
          <dt>{t("tracker-stimmen")}</dt><dd>{v.channels}</dd>
          {#if v.kind === "song"}<dt>{t("tracker-muster")}</dt><dd>{v.patternCount}</dd>
          <dt>{t("tracker-reihenfolge")}</dt><dd>{v.order.length}</dd>{/if}
          <dt>{t("tracker-instrumente")}</dt><dd>{v.instruments.length} / {v.maxInstruments}</dd>
        </dl>
      </Kasten>
    {/snippet}

    {#snippet fuss()}
      <span data-tk="fuss" class="fz">{#if stand?.playing}<span class="ok" data-tk="spiel-status">▶ {t("tracker-spielt", { i: hex2(stand.ord), r: hex2(stand.row) })}</span>{/if}{#if wg.stand?.error}<span class="warn" role="alert">{wg.stand.error}</span>{/if}<span>{t("tracker-muster-nr", { n: v.pattern + 1 })}</span><span>{t("tracker-reihe", { r: hex2(v.cursor[0]) })}</span><span>{t("tracker-kanal", { c: v.cursor[1] + 1 })}</span></span>
    {/snippet}
  </Rahmen>
{/if}

{#if imp.open}
  <Dialog bind:open={imp.open} title={imp.rmt ? t("tracker-rmt-import") : t("tracker-konvertieren-titel")}>
    {#snippet children()}
      <div class="imp" data-tk="import">
        <p class="small"><b>{imp.q?.file}</b> · {imp.q?.art ?? ""}</p>
        {#if imp.q?.sid}<p class="small dim" data-tk="sid-info">{imp.q.sid.info}</p>{/if}
        {#if imp.q?.error}<p class="warn small" role="alert">{imp.q.error}</p>{:else}
          <label class="small dim">{t("tracker-import-name")}<input class="inp" data-tk="imp-name" bind:value={imp.name} /></label>
          {#if !imp.rmt}<label class="small dim">{t("tracker-import-ziel")}<Auswahl value={imp.ziel} label={t("tracker-import-ziel")} data={{ "data-tk": "imp-ziel" }} onchange={(v) => (imp.ziel = String(v))} optionen={imp.ziele.map((p) => ({ id: p.id, label: p.name }))} /></label>{/if}
          {#if imp.q?.sid}
            <label class="small dim">{t("tracker-import-subtune", { n: imp.q.sid.songs })}<Zahlenfeld value={imp.subtune} min={1} max={imp.q.sid.songs} label={t("tracker-import-subtune", { n: imp.q.sid.songs })} data={{ "data-tk": "imp-sub" }} onchange={(n) => (imp.subtune = n)} /></label>
            <label class="small dim">{t("tracker-import-sekunden")}<Zahlenfeld value={imp.sekunden} min={1} max={600} label={t("tracker-import-sekunden")} data={{ "data-tk": "imp-sek" }} onchange={(n) => (imp.sekunden = n)} /></label>
          {/if}
          {#if imp.fehler}<p class="warn small" role="alert" data-tk="imp-fehler">{imp.fehler}</p>{/if}
        {/if}
      </div>
    {/snippet}
    {#snippet footer()}
      <button type="button" class="btn" onclick={() => (imp.open = false)}>{t("dialog-abbrechen")}</button>
      <button type="button" class="btn pri" data-tk="imp-ok" disabled={imp.busy || !!imp.q?.error || !imp.name.trim()} onclick={() => void importAusfuehren()}>{imp.busy ? t("tracker-import-laeuft") : imp.rmt ? t("tracker-rmt-import") : t("tracker-konvertieren")}</button>
    {/snippet}
  </Dialog>
{/if}

{#if askOpen}
  <Dialog bind:open={askOpen} title={t("tracker-frage-titel")}>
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
  .blank h2 { color: var(--text); font-size: var(--fs-5); } .blank p { max-width: 420px; } .row { display: flex; gap: var(--s-2); flex-wrap: wrap; align-items: center; } .files { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--s-1); }
  .dim { color: var(--dim); } .small { font-size: var(--fs-2); } .warn { color: var(--warn); } .ok { color: var(--accent2); } .mono { font-family: var(--font-mono); }
  .rk-linie { border: 0; border-top: 1px solid var(--line); margin: var(--s-1) 0; flex: none; }
  .pkt { width: 9px; height: 9px; border-radius: 50%; flex: none; display: inline-block; } .schl { margin-left: auto; color: var(--accent2); }
  .zwei :global(.seg) { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); } .zwei :global(.seg button) { justify-content: center; }   /* vier Möglichkeiten passen in der Seitenspalte nur zu zweit nebeneinander */
  .zahlen { align-items: flex-end; gap: var(--s-3); }
  .rasterbox { flex: 1; min-height: 0; overflow: auto; padding: var(--s-2) var(--s-3); }
  .kopf { display: grid; gap: 0; position: sticky; top: 0; background: var(--canvas); z-index: 1; padding-bottom: var(--s-1); } .kh { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-1) var(--s-2); min-width: 0; font-size: var(--fs-2); font-weight: 600; padding: 0 var(--s-2); } .kn { display: flex; align-items: center; gap: var(--s-2); flex-basis: 100%; white-space: nowrap; }
  .rwx { display: grid; align-items: center; } .rwx.beat { background: var(--hover); } .rn { color: var(--dim); font-size: var(--fs-2); text-align: right; padding-right: var(--s-2); }
  .zl { display: flex; align-items: center; gap: var(--s-2); min-height: var(--zeile-ablage); padding: 0 var(--s-2); font-size: var(--fs-3); cursor: cell; border-radius: var(--r-sm); } .zl.leer { color: var(--faint); } .nt { color: var(--text); font-weight: 600; width: 3ch; } .ii { color: var(--warn); } .zl.leer .nt, .zl.leer .ii { color: var(--faint); font-weight: 400; }
  .rwx.pl { background: var(--accentbg); box-shadow: inset 3px 0 0 var(--accent2); }
  .ms { font-size: var(--fs-1); font-weight: 600; padding: 0 var(--s-1); border-radius: var(--r-sm); border: 1px solid var(--line2); color: var(--dim); margin-left: 2px; } .ms.an { background: var(--accent-fill); color: var(--on-accent); border-color: var(--accent); }
  .vu { display: block; flex: 1; min-width: 20px; height: 6px; border-radius: 3px; background: var(--raise); overflow: hidden; } .vu b { display: block; height: 100%; background: var(--accent2); transition: width 60ms linear; }
  .imp { display: flex; flex-direction: column; gap: var(--s-2); min-width: 320px; } .imp label { display: flex; flex-direction: column; gap: 4px; }
  .klav { position: relative; display: flex; height: 92px; user-select: none; } .kt { flex: 1; position: relative; background: #f3f3f6; border: 1px solid #888; border-top: 0; border-radius: 0 0 4px 4px; color: #333; font-size: var(--fs-1); padding: 0; display: flex; align-items: flex-end; justify-content: center; min-width: 0; } /* design-ok: Klaviertasten sind Schwarz-Weiß unabhängig vom Thema */
  .kt.schwarz { position: absolute; top: 0; width: 5.2%; height: 58%; flex: none; background: #1a1b22; border-color: #000; color: #ddd; z-index: 1; } .kt.klingt { background: var(--accent-fill); color: var(--on-accent); } .tl { pointer-events: none; padding-bottom: var(--s-1); } /* design-ok: Klaviertasten sind Schwarz-Weiß unabhängig vom Thema */
  .kt:focus-visible { outline: 2px solid var(--accent2); outline-offset: -2px; }
  .zl.sel { background: var(--accentbg); } .zl.cur { outline: 2px solid var(--accent); outline-offset: -2px; background: var(--accentbg); } .zl:focus-visible { outline: 3px solid var(--accent2); outline-offset: -3px; }
  .fz { display: flex; align-items: center; gap: var(--s-4); min-width: 0; white-space: nowrap; }
  .rg { display: grid; grid-template-columns: 74px minmax(0, 1fr) 40px; align-items: center; gap: var(--s-2); font-size: var(--fs-2); } .wert { text-align: right; font-size: var(--fs-2); }
  .env { display: grid; grid-template-columns: repeat(16, 1fr); gap: var(--s-1); } .eb { display: flex; flex-direction: column; align-items: center; gap: var(--s-1); font-size: var(--fs-1); }
  h4.kapitel { margin: 0; }
</style>
