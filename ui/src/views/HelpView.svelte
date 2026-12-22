<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { tick } from "svelte";
  import Tooltip from "../lib/components/Tooltip.svelte";
  import { renderHilfe } from "../lib/hilfemd";
  import { bildLaden, bilderErlauben, hilfeLaden, hp, suchen, thema, zurueck } from "../lib/hilfe.svelte";
  import { herausziehbar } from "../lib/herausziehen";
  import Icon from "../lib/components/Icon.svelte";
  import { watchWidth } from "../lib/breite";
  import { featureOn, ui } from "../lib/state.svelte";
  import { t } from "../lib/i18n.svelte";
  // Hilfe (E13): links Suche und Themen nach Gruppen (Handbuch zuerst), rechts das Thema als lesbarer Text; Links zwischen Themen wirken im selben Fenster, „Zurück“ geht den Weg zurück.
  // Handbuchbilder kommen aus dem Zwischenspeicher; aus dem Netz nur nach deiner Zustimmung.
  // Dieselbe Ansicht steht im Hauptfenster oder im eigenen Hilfefenster (`fenster`, dev#116). Unter 700 px Breite stehen die Themen hinter „Themen“.
  let { fenster = false, onherausloesen, onherausziehen, onzurueck, tour }: { fenster?: boolean; onherausloesen?: () => void; onherausziehen?: () => void; onzurueck?: () => void; tour?: Snippet } = $props();
  /** unter `ENG` trägt „Ins Hauptfenster“ nur sein Symbol, unter `WINZIG` (kleinstes Fenster mit hohem Zoom) alle Knöpfe der Leiste */
  const SCHMAL = 700, ENG = 480, WINZIG = 340;
  let box = $state<HTMLElement | null>(null); let frage = $state(false); let einmal = $state(false);
  let breite = $state(1000); let themenOffen = $state(false); let zug = $state<"ruht" | "zieht" | "raus">("ruht");
  let inhalt = $state<HTMLElement | null>(null);
  const schmal = $derived(breite < SCHMAL);
  /** eine Leiste über die ganze Breite: im eigenen Fenster (dort zugleich Titelleiste) und in der schmalen Fassung */
  const leiste = $derived(fenster || schmal);
  const winzig = $derived(fenster && breite < WINZIG);
  /** schmal: die Themenliste verdeckt den Text, solange noch nichts gewählt ist oder du „Themen“ drückst */
  const themenDa = $derived(!schmal || themenOffen || (!hp.doc && !hp.nichts));
  const textDa = $derived(!schmal || !themenDa);
  /** Treffer der Suche ohne Themen, deren Editoren das Projekt alle abgeschaltet hat */
  const treffer = $derived(hp.treffer.filter((r) => { const e = hp.themen.find((x) => x.id === r.id)?.editors; return !e?.length || e.some((x) => featureOn(x)); }));
  const gruppen = $derived.by(() => { const g: { name: string; items: typeof hp.themen }[] = []; for (const x of hp.themen.filter((y) => !y.editors?.length || y.editors.some((ed) => featureOn(ed)))) { let e = g.find((y) => y.name === x.group); if (!e) { e = { name: x.group, items: [] }; g.push(e); } e.items.push(x); } return g; });
  $effect(() => { if (!hp.themen.length) void hilfeLaden(); });
  // ein neu gewähltes oder zurückgeholtes Thema schließt die Themenliste der schmalen Fassung
  $effect(() => { void hp.doc?.id; themenOffen = false; });
  $effect(() => {
    const doc = hp.doc; const b = box; void einmal; if (!b) return; b.replaceChildren(); frage = false; if (!doc) return;
    b.appendChild(renderHilfe(doc.markdown, {
      thema: (id) => void thema(id),
      bild: (id, alt, el) => { void bildLaden(id, einmal).then((r) => { if (r.state === "ok" && r.img) { const img = document.createElement("img"); img.src = r.img; img.alt = alt; el.replaceChildren(img); el.classList.add("da"); } else { el.classList.add("missing"); if (r.state === "ask") frage = true; else if (r.state === "error") el.title = r.error ?? ""; } }); },
    }));
    void tick().then(() => { if (inhalt) inhalt.scrollTop = hp.rolle; });
  });
  /** Hilfe schließen: zurück in den Bereich, aus dem sie geöffnet wurde (der Bereich bleibt in `ui.mode` erhalten) */
  function schliessen() { ui.extra = null; }
  // Esc leert zuerst die Suche, schließt dann die Themenliste der schmalen Fassung, dann die Hilfe im Hauptfenster; ein Fenster schließt Esc nie
  function taste(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.defaultPrevented) return;
    if (hp.suche.trim()) { suchen(""); e.preventDefault(); return; }
    if (schmal && themenOffen && hp.doc) { themenOffen = false; e.preventDefault(); return; }
    if (fenster) return;
    e.preventDefault(); schliessen();
  }
  async function erlauben(immer: boolean) { frage = false; await bilderErlauben(immer); einmal = !einmal; }
  const ziehen = $derived({ los: () => onherausziehen?.(), zustand: (z: typeof zug) => (zug = z) });
</script>

<svelte:window onkeydown={taste} />

{#snippet zu()}<Tooltip text={t("hilfe-schliessen")}><button type="button" class="ibtn" data-hp="schliessen" aria-label={t("hilfe-schliessen")} onclick={schliessen}><Icon name="x" size={16} /></button></Tooltip>{/snippet}
{#snippet griff()}
  <Tooltip text={t("fenster-ziehen-tip")} aus={zug !== "ruht"}><span class="griff small dim" class:zieht={zug !== "ruht"} data-hp="griff" use:herausziehbar={ziehen}>{zug === "raus" ? t("fenster-ziehen-los") : t("view-title-hilfe")}</span></Tooltip>
{/snippet}
{#snippet loesen()}<Tooltip text={t("cmd-fenster_herausloesen")}><button type="button" class="ibtn" data-hp="herausloesen" aria-label={t("cmd-fenster_herausloesen")} onclick={() => onherausloesen?.()}><Icon name="popout" size={16} /></button></Tooltip>{/snippet}
{#snippet zurueckKnopf()}{#if hp.doc}
  {#if winzig}<Tooltip text={t("hilfe-zurueck")}><button type="button" class="ibtn" data-hp="zurueck" aria-label={t("hilfe-zurueck")} onclick={() => { themenOffen = false; void zurueck(); }}><Icon name="arrl" size={16} /></button></Tooltip>
  {:else}<button type="button" class="btn sm" data-hp="zurueck" onclick={() => { themenOffen = false; void zurueck(); }}><Icon name="arrl" size={14} /> {t("hilfe-zurueck")}</button>{/if}
{/if}{/snippet}

<div class="hv" class:fenster aria-label={t("view-title-hilfe")} data-schmal={schmal} use:watchWidth={(w) => (breite = w)}>
  {#if leiste}
    <div class="leiste" data-hp="leiste" data-tauri-drag-region={fenster ? "" : undefined}>
      {#if !fenster}{@render zu()}{/if}
      {#if schmal && winzig}<Tooltip text={t("fenster-themen")}><button type="button" class="ibtn" class:on={themenDa} aria-pressed={themenDa} aria-label={t("fenster-themen")} disabled={!hp.doc && !hp.nichts} data-hp="themen-knopf" onclick={() => (themenOffen = !themenDa)}><Icon name="side" size={16} /></button></Tooltip>
      {:else if schmal}<button type="button" class="btn sm tgl" class:on={themenDa} aria-pressed={themenDa} disabled={!hp.doc && !hp.nichts} data-hp="themen-knopf" onclick={() => (themenOffen = !themenDa)}><Icon name="side" size={14} /> {t("fenster-themen")}</button>{/if}
      {@render zurueckKnopf()}
      <span class="mitte" data-tauri-drag-region={fenster ? "" : undefined}>{#if !fenster}{@render griff()}{/if}</span>
      {#if fenster && breite >= ENG}<button type="button" class="btn sm" data-hp="ins-haupt" onclick={() => onzurueck?.()}><Icon name="popin" size={14} /> {t("fenster-ins-haupt")}</button>
      {:else if fenster}<Tooltip text={t("cmd-fenster_einfuegen")}><button type="button" class="ibtn" data-hp="ins-haupt" aria-label={t("cmd-fenster_einfuegen")} onclick={() => onzurueck?.()}><Icon name="popin" size={16} /></button></Tooltip>
      {:else}{@render loesen()}{/if}
    </div>
  {/if}
  <div class="spalten" class:schmal>
    {#if themenDa}
      <aside class="card col l" aria-label={t("hilfe-themen")}>
        {#if !leiste}<div class="kopf">{@render zu()}<span class="grow">{@render griff()}</span>{@render loesen()}</div>{/if}
        <input class="inp" type="search" data-hp="suche" aria-label={t("hilfe-suche")} placeholder={t("hilfe-suche")} value={hp.suche} oninput={(e) => suchen(e.currentTarget.value)} />
        {#if hp.suche.trim()}
          <ul class="liste" data-hp="treffer">{#each treffer as r (r.id)}<li><button type="button" class="eintrag" data-hp="treffer-eintrag" onclick={() => { themenOffen = false; void thema(r.id); }}><b>{r.title}</b><span class="small dim">{r.snippet}</span></button></li>{:else}<li class="small dim">{t("hilfe-nichts-gefunden")}</li>{/each}</ul>
        {:else}
          {@render tour?.()}
          {#each gruppen as g (g.name)}<h3>{g.name}</h3><ul class="liste" data-hp="themen">{#each g.items as x (x.id)}<li><button type="button" class="eintrag" class:on={hp.doc?.id === x.id} aria-current={hp.doc?.id === x.id ? "page" : undefined} data-hp="thema" data-id={x.id} onclick={() => { themenOffen = false; void thema(x.id); }}>{x.title}</button></li>{/each}</ul>{/each}
        {/if}
      </aside>
    {/if}
    {#if textDa}
      <section class="card col m" aria-label={hp.doc?.title ?? t("view-title-hilfe")} bind:this={inhalt} onscroll={(e) => (hp.rolle = e.currentTarget.scrollTop)}>
        {#if !leiste}<div class="bar">{@render zurueckKnopf()}</div>{/if}
        {#if frage}<div class="frage" role="group" aria-label={t("hilfe-bilder-frage")} data-hp="bilder-frage"><p class="small">{t("hilfe-bilder-text")}</p><div class="row"><button type="button" class="btn sm" data-hp="bild-einmal" onclick={() => { frage = false; einmal = true; }}>{t("hilfe-bilder-einmal")}</button><button type="button" class="btn sm" data-hp="bild-immer" onclick={() => void erlauben(true)}>{t("hilfe-bilder-immer")}</button><button type="button" class="btn sm" data-hp="bild-nie" onclick={() => void erlauben(false)}>{t("hilfe-bilder-nie")}</button></div></div>{/if}
        {#if hp.nichts}<p class="dim" role="status" data-hp="nichts-da">{t("hilfe-kein-eintrag", { w: hp.nichts })}</p>{/if}
        {#if !hp.doc && !hp.nichts}<div class="blank"><Icon name="search" size={26} /><h2>{t("hilfe-willkommen")}</h2><p>{t("hilfe-willkommen-text")}</p></div>{/if}
        <article class="doc" data-hp="doc" bind:this={box}></article>
      </section>
    {/if}
  </div>
</div>

<style>
  .kopf { display: flex; align-items: center; gap: var(--s-1); } .kopf .grow { flex: 1; min-width: 0; }
  .hv { flex: 1; min-height: 0; min-width: 0; display: flex; flex-direction: column; gap: var(--s-2); padding: var(--s-2); overflow: hidden; }
  .spalten { flex: 1; min-height: 0; display: grid; grid-template-columns: 280px minmax(0, 1fr); gap: var(--s-2); } .spalten.schmal { grid-template-columns: minmax(0, 1fr); }
  .leiste { flex: none; display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-1); min-height: var(--h-ctl); } .mitte { flex: 1; min-width: 0; display: flex; align-items: center; align-self: stretch; }
  .griff { display: block; width: 100%; padding: var(--s-1) 4px; cursor: grab; touch-action: none; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; } .griff.zieht { cursor: grabbing; color: var(--accent2); }
  /* eigenes Fenster: die Leiste ist am Mac die Titelleiste, mit Rand für die Fensterknöpfe */
  .hv.fenster .leiste { min-height: var(--h-kopf); }
  :global(:root[data-platform="mac"]) .hv.fenster .leiste { padding-left: calc(70px / var(--zoom)); }   /* die Fensterknöpfe des Systems wachsen nicht mit dem Zoom */
  .col { padding: 12px; min-width: 0; display: flex; flex-direction: column; gap: 8px; min-height: 0; overflow: auto; }
  h3 { margin: 8px 0 2px; font-size: var(--fs-1); letter-spacing: 0.07em; text-transform: uppercase; color: var(--dim); } .liste { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 0; }
  /* nicht `.tb`: so heißt die Kopfzeile des Programms (app.css), deren Mac-Rand die Einträge einrückte */
  .eintrag { height: auto; min-height: 0; flex: none; line-height: 1.35; display: flex; flex-direction: column; align-items: flex-start; width: 100%; text-align: left; padding: var(--s-1) 8px; border-radius: var(--r-ctl); color: var(--text); gap: var(--s-1); } .eintrag > b { display: block; max-width: 100%; } .eintrag > span { display: -webkit-box; -webkit-line-clamp: 3; line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden; overflow-wrap: anywhere; max-width: 100%; white-space: normal; } .eintrag:hover { background: var(--hover); } .eintrag.on { background: var(--accentbg); color: var(--accent2); }
  .bar { display: flex; gap: 8px; } .small { font-size: var(--fs-2); margin: 0; } .dim { color: var(--dim); } .row { display: flex; gap: 8px; flex-wrap: wrap; } .inp { width: 100%; }
  .blank { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 8px; color: var(--dim); text-align: center; padding: var(--s-4); flex: 1; } .blank h2 { color: var(--text); font-size: var(--fs-5); } .blank p { max-width: 420px; }
  .frage { background: var(--raise); border-radius: var(--r-ctl); padding: var(--s-2); display: flex; flex-direction: column; gap: var(--s-1); max-width: 760px; }
  .doc { max-width: 760px; line-height: 1.55; }
  .doc :global(h2) { font-size: var(--fs-5); margin: 4px 0 10px; } .doc :global(h3) { font-size: var(--fs-4); margin: 18px 0 6px; text-transform: none; letter-spacing: 0; color: var(--text); } .doc :global(h4), .doc :global(h5) { font-size: var(--fs-3); margin: 14px 0 4px; text-transform: none; letter-spacing: 0; color: var(--text); }
  .doc :global(p) { margin: 0 0 10px; } .doc :global(ul), .doc :global(ol) { margin: 0 0 10px; padding-left: var(--s-4); } .doc :global(li) { margin: 2px 0; }
  .doc :global(code) { font-family: var(--font-mono, monospace); background: var(--raise); padding: 0 var(--s-1); border-radius: var(--r-sm); font-size: 0.92em; } .doc :global(pre) { background: var(--raise); border-radius: var(--r-ctl); padding: var(--s-2); overflow: auto; margin: 0 0 12px; } .doc :global(pre code) { background: none; padding: 0; }
  .doc :global(table) { border-collapse: collapse; margin: 0 0 12px; font-size: var(--fs-3); display: block; overflow: auto; /* design-ok: Artikel der Hilfe, eigene Regeln (DESIGN 11.30) */ } .doc :global(th), .doc :global(td) { border: 1px solid var(--line2); padding: 4px 8px; text-align: left; vertical-align: top; /* design-ok: Artikel der Hilfe */ } .doc :global(th) { background: var(--raise); /* design-ok: Artikel der Hilfe */ }
  .doc :global(blockquote) { margin: 0 0 10px; padding: var(--s-1) 12px; border-left: 3px solid var(--accent); background: var(--raise); border-radius: 0 var(--r-ctl) var(--r-ctl) 0; } .doc :global(hr) { border: 0; border-top: 1px solid var(--line2); margin: 14px 0; }
  .doc :global(a.hl) { color: var(--accent2); text-decoration: underline; } .doc :global(img) { max-width: 100%; border-radius: var(--r-ctl); border: 1px solid var(--line2); display: block; margin: 8px 0; } .doc :global(.bild.missing) { color: var(--dim); font-style: italic; }
</style>
