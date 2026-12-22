<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  // Tour-Karte und Markierung (DESIGN.md §11.19): nicht modal, nichts wird abgedunkelt oder gesperrt. Die Karte steht in einer unteren Ecke;
  // ginge das nur über der markierten Stelle oder ist das Fenster eng, wird sie ein Streifen im Layout und verdeckt so nichts.
  // Die App setzt sie zwischen Arbeitsfläche und Statuszeile (dort steht der Streifen).
  import { tick } from "svelte";
  import Icon from "./Icon.svelte";
  import Tooltip from "./Tooltip.svelte";
  import { t } from "../i18n.svelte";
  import { ui } from "../state.svelte";
  import { ed } from "../editor.svelte";
  import { wz } from "../wiz.svelte";
  import { isMac } from "../keys";
  import { cssFaktor } from "../popuppos";
  import { fokusAufStelle, naechstesKapitel, stelle, tour, tourFertig, tourKapitelWeiter, tourName, tourGehen, tourPausieren, tourSchliessen, tourSpaeter, zeigen } from "../tour/tour.svelte";
  import { lage, rahmenUm, type Lage, type Rechteck } from "../tour/platz";

  let karte: HTMLElement | undefined = $state();
  let wo = $state<Lage>("rechts");
  let rahmen = $state<Rechteck | null>(null);
  let weg = $state(false);   // Dialog, Rückfrage oder Willkommensfenster offen
  let mehr = $state(false);
  let unten = $state(46);
  let groesse = { w: 340, h: 260 };   // zuletzt gemessene Größe der Eckkarte

  const s = $derived(tour.aktiv ? tour.schritte[tour.nr] : undefined);
  const letzter = $derived(tour.nr === tour.schritte.length - 1);
  const kuerzel = (id: string): string => ui.commands.find((c) => c.id === id)?.keysDisplay ?? "";
  const werte = $derived({
    taste: isMac ? "Option (⌥)" : "Alt",
    build: kuerzel("bauen"), start: kuerzel("starten"), palette: kuerzel("palette"),
    teilen: kuerzel("teilen") || t("cmd-teilen"), rueck: kuerzel("debug_rueckblick") || t("cmd-debug_rueckblick"),
    hilfe: kuerzel("hilfe_am_cursor") || t("cmd-hilfe_am_cursor"),
  });
  const key = $derived(s ? `tour-${s.tour}-${s.id}` : "");
  const text = $derived(!s ? "" : t(s.id === "editor" ? `${key}-text-${ed.befehlshilfe}` : `${key}-text`, werte));
  const fort = $derived(ui.mode !== s?.ansicht.mode || (!!s?.ansicht.sub && ui.sub[s.ansicht.mode] !== s.ansicht.sub) || ui.extra !== null || !rahmen);

  // Steht die Stelle in einer Spalte außerhalb des Ausschnitts (schmales oder niedriges Fenster), rollt nur diese Spalte – einmal je Station
  let gerollt = "";
  function einrollen(el: HTMLElement, k: number): void {
    let p = el.parentElement;
    while (p && !(/auto|scroll/.test(getComputedStyle(p).overflowY) && p.scrollHeight > p.clientHeight + 1)) p = p.parentElement;
    if (!p) return;
    const a = el.getBoundingClientRect(), b = p.getBoundingClientRect();
    if (a.top < b.top - 1 || a.bottom > b.bottom + 1) p.scrollTop += (a.top - b.top) / k - 8;
  }
  /** Sichtbarer Teil der Stelle: der Rahmen endet, wo eine Spalte sie abschneidet */
  function sichtbar(el: HTMLElement): { left: number; top: number; width: number; height: number } {
    const r = el.getBoundingClientRect(); let l = r.left, o = r.top, re = r.right, u = r.bottom;
    for (let p = el.parentElement; p && p !== document.body; p = p.parentElement) {
      const st = getComputedStyle(p); if (st.overflowY === "visible" && st.overflowX === "visible") continue;
      const b = p.getBoundingClientRect(); l = Math.max(l, b.left); o = Math.max(o, b.top); re = Math.min(re, b.right); u = Math.min(u, b.bottom);
    }
    return re > l && u > o ? { left: l, top: o, width: re - l, height: u - o } : r;
  }
  function messen(): void {
    if (!s) return;
    weg = wz.popup || !!document.querySelector('dialog[open], [aria-modal="true"]');
    const k = cssFaktor(), vw = window.innerWidth / k, vh = window.innerHeight / k;
    const el = stelle(s);
    // Erst messen, wenn die Stelle Höhe hat: aufklappende Listen kommen einen Takt später
    if (el && gerollt !== `${tour.nr}-${wo}` && el.getBoundingClientRect().height > 0) { gerollt = `${tour.nr}-${wo}`; einrollen(el, k); }
    const r = el ? sichtbar(el) : undefined;
    const z = r ? { x: r.left / k, y: r.top / k, w: r.width / k, h: r.height / k } : null;
    const neu = z ? rahmenUm(z, vw, vh) : null;
    if (JSON.stringify(neu) !== JSON.stringify(rahmen)) rahmen = neu;
    const fuss = (document.querySelector("footer.status")?.getBoundingClientRect().height ?? 0) / k;
    unten = fuss + 12;
    if (karte && wo !== "streifen") { const c = karte.getBoundingClientRect(); groesse = { w: c.width / k, h: c.height / k }; }
    // Im Streifen ist die Arbeitsfläche niedriger: die Stelle für die Entscheidung auf die volle Höhe zurückrechnen
    const hoch = wo === "streifen" && karte ? karte.getBoundingClientRect().height / k : 0;
    const voll = z && hoch && z.y + z.h > vh - fuss - hoch - 20 ? { ...z, h: z.h + hoch } : z;
    const l = lage(voll, groesse, vw, vh, fuss);
    if (l !== wo) wo = l;
    // Meldungen rücken über den Streifen, damit sie seine Knöpfe nicht zudecken
    document.documentElement.style.setProperty("--tour-streifen", wo === "streifen" && karte ? `${Math.ceil(karte.getBoundingClientRect().height / k) + 8}px` : "0px");
  }
  $effect(() => {
    if (!tour.aktiv) return;
    void [tour.nr, ui.mode, ui.extra, ui.zoom];
    const id = setInterval(messen, 150);
    window.addEventListener("resize", messen);
    void tick().then(messen);
    return () => { clearInterval(id); window.removeEventListener("resize", messen); document.documentElement.style.removeProperty("--tour-streifen"); };
  });
  $effect(() => { void tour.nr; mehr = false; });
  // Fokus in die Karte: beim Start und über „Tour: zur Karte“
  $effect(() => { if (tour.fokus && tour.aktiv) void tick().then(() => requestAnimationFrame(() => karte?.focus())); });
  // Anderes Projekt geöffnet oder keines mehr: die Tour pausiert still
  $effect(() => { const r = ui.project?.root ?? null; if (tour.aktiv && !tour.wechselt && r !== tour.root) tourPausieren(); });

  async function gehen(d: number): Promise<void> {
    const drin = karte?.contains(document.activeElement);
    await tourGehen(d);
    if (drin) { await tick(); if (!karte?.contains(document.activeElement)) karte?.focus(); }
  }
  async function springen(): Promise<void> {
    if (!s) return;
    if (fort) { await zeigen(); await tick(); messen(); }
    const el = stelle(s); if (el) fokusAufStelle(el);
  }
  function taste(e: KeyboardEvent): void {
    e.stopPropagation();   // Tasten in der Karte erreichen weder Editor noch Befehlstabelle
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    if (e.key === "Escape") { e.preventDefault(); void tourSpaeter(); }
    else if (e.key === "ArrowRight") { e.preventDefault(); void gehen(1); }
    else if (e.key === "ArrowLeft") { e.preventDefault(); void gehen(-1); }
  }
</script>

{#if tour.aktiv && s && !weg}
  {#if rahmen}
    <div class="tour-rahmen" data-tour-rahmen aria-hidden="true" style={`left:${rahmen.x}px;top:${rahmen.y}px;width:${rahmen.w}px;height:${rahmen.h}px`}>
      <span class="tour-marke" class:unten={rahmen.y < 12} class:innen={rahmen.x < 12}>{tour.nr + 1}</span>
    </div>
  {/if}
  <div class="tour-karte {wo}" class:offen={mehr} data-tour-karte role="dialog" aria-label={t("tour-karte-name")} tabindex="-1" bind:this={karte} onkeydown={taste} style={wo === "streifen" ? "" : `bottom:${unten}px`}>
    <div class="tk-kopf">
      <span class="tk-wo"><b>{tourName(tour.name)}</b>{#if tour.name === "alles" || tour.name === "neu"}: {t(`tour-name-${s.tour}`)}{/if} · <span data-testid="tour-schritt">{t("tour-schritt", { n: tour.nr + 1, von: tour.schritte.length })}</span></span>
      <span class="sp"></span>
      {#if tour.name === "alles" && (void tour.nr, naechstesKapitel()) >= 0}<button type="button" class="tk-kapitel" data-tour-knopf="kapitel" onclick={() => void tourKapitelWeiter()}>{t("tour-kapitel-weiter")}</button>{/if}
      <Tooltip text={t("tour-schliessen")}><button type="button" class="ibtn" data-tour-knopf="schliessen" aria-label={t("tour-schliessen")} onclick={() => void tourSchliessen()}><Icon name="x" size={14} /></button></Tooltip>
    </div>
    <div class="tk-inhalt" aria-live="polite">
      <h2>{t(`${key}-titel`)}</h2>
      {#if wo === "streifen" && !mehr}
        <p class="tk-kurz">{t(`${key}-kurz`, werte)}</p>
      {:else}
        <p>{text}</p>
        {#if s.aktion}<p class="tk-aktion">{t(`${key}-aktion`)}</p>{/if}
      {/if}
    </div>
    <div class="tk-fuss">
      {#if wo === "streifen"}<button type="button" class="btn" data-tour-knopf="mehr" aria-expanded={mehr} onclick={() => (mehr = !mehr)}>{mehr ? t("tour-weniger") : t("tour-mehr")}</button>{/if}
      <button type="button" class="btn" data-tour-knopf="springen" onclick={() => void springen()}>{fort ? t("tour-zurueck-zur-stelle") : t("tour-springen")}</button>
      <span class="sp"></span>
      <button type="button" class="btn" data-tour-knopf="spaeter" onclick={() => void tourSpaeter()}>{t("tour-spaeter")}</button>
      <button type="button" class="btn" data-tour-knopf="zurueck" disabled={tour.nr === 0} onclick={() => void gehen(-1)}>{t("tour-zurueck")}</button>
      <button type="button" class="btn pri" data-tour-knopf="weiter" onclick={() => void (letzter ? tourFertig() : gehen(1))}>{letzter ? t("tour-fertig") : t("tour-weiter")}</button>
    </div>
  </div>
{/if}

<style>
  /* Ebene 300: über Arbeitsfläche und aufgelegten Leisten, unter Menüs (400), Tooltips und Dialogen */
  .tour-rahmen { position: fixed; z-index: 300; border: 2px solid var(--accent); border-radius: var(--r-ctl); pointer-events: none; box-sizing: border-box; }
  .tour-marke { position: absolute; left: -9px; top: -9px; min-width: 18px; height: 18px; border-radius: var(--r-pill); background: var(--accent-fill); color: var(--on-accent); font-size: var(--fs-1); font-weight: 700; display: grid; place-items: center; }
  .tour-marke.unten { top: auto; bottom: -9px; }   /* am oberen Rand: die Marke deckt sonst das Symbol der Stelle zu */
  .tour-marke.innen { left: 2px; }
  .tour-karte { background: var(--card); color: var(--text); border: 1px solid var(--line2); display: flex; flex-direction: column; gap: 8px; box-sizing: border-box; min-width: 0; }
  .tour-karte.rechts, .tour-karte.links { position: fixed; z-index: 300; width: 380px; max-height: calc(100% - 80px); overflow-y: auto; padding: var(--s-3) var(--s-3); border-radius: var(--r-card); box-shadow: var(--shadow); }
  .tour-karte.rechts { right: 12px; }
  .tour-karte.links { left: 12px; }
  .tour-karte.streifen { flex: none; margin: var(--gap) var(--s-2) 0; padding: 8px 12px; border-radius: var(--r-card); max-height: 45%; overflow-y: auto; }
  .tk-kopf { display: flex; align-items: center; justify-content: space-between; gap: 8px; color: var(--dim); font-size: var(--fs-2); }
  .tk-wo { min-width: 0; } .tk-wo b { color: var(--text); font-weight: 600; }
  .tk-kopf .sp { flex: 1; }
  .tk-kapitel { flex: none; border: 0; background: none; padding: 2px 4px; color: var(--accent2); font: inherit; cursor: pointer; border-radius: var(--r-sm); }
  .tk-kapitel:hover { background: var(--hover); }
  h2 { margin: 0; font-size: var(--fs-4); }
  p { margin: 4px 0 0; font-size: var(--fs-3); line-height: 1.45; overflow-wrap: anywhere; }
  .tk-aktion { color: var(--dim); }
  .tk-fuss { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-1); }
  .tk-fuss .sp { flex: 1 1 0; min-width: 0; }
  /* Streifen: Kopf, Text und Knöpfe nebeneinander sparen Höhe */
  .streifen { display: grid; grid-template-columns: minmax(0, 1fr) auto; grid-template-areas: "kopf kopf" "inhalt inhalt" "fuss fuss"; row-gap: 4px; }
  .streifen .tk-kopf { grid-area: kopf; } .streifen .tk-inhalt { grid-area: inhalt; } .streifen .tk-fuss { grid-area: fuss; }
  .streifen h2 { display: inline; font-size: var(--fs-3); margin-right: 8px; }
  .streifen .tk-kurz { display: inline; }
  @media (forced-colors: active) { .tour-rahmen { border-color: Highlight; } .tour-marke { background: Highlight; color: HighlightText; } .tour-karte { border-color: CanvasText; } }
</style>
