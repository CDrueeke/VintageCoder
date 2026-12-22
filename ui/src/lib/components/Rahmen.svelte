<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";
  import Leiste from "./Leiste.svelte";
  import Tooltip from "./Tooltip.svelte";
  import type { Gruppe } from "./leiste";
  import { klasse } from "../layout";
  import { watchWidth } from "../layout.svelte";
  import { t } from "../i18n.svelte";
  import { rahmenwunsch } from "../tour/rahmenwunsch.svelte";
  import { fensterWirt, loesbarOderDebug, type LoesArt } from "../fensterwirt";
  import { HAUPT, meinFenster } from "../fenster";
  import { herausziehbar } from "../herausziehen";
  // Gemeinsamer Rahmen der Arbeitsansichten (DESIGN.md §4): ② Kopfzeile mit allen Datei-Aktionen, ③ eine Werkzeugleiste, ④ Liste, ⑤ Arbeitsfläche, ⑥ Seitenspalte, ⑦ Fußzeile.
  // ① Der Projektbaum gehört zum Grundgerüst (App.svelte).
  // Breitenklassen (§14): breit alles nebeneinander; mittel Liste zum Aufklappen; schmal auch die Seitenspalte zum Aufklappen. Aufgeklapptes liegt über der Arbeitsfläche.
  let { fenster, label, art, name, ungespeichert = false, masse = "", datei, werkzeuge, listeTitel, liste, flaeche, flaecheLabel, seiteTitel = t("rahmen-seitenspalte"), seite, fuss }: {
    /** Editor-Art (oder die Debug-Ansicht): lässt sie sich herauslösen, trägt ② ganz rechts den Knopf, im eigenen Fenster „Ins Hauptfenster“ (dev#116) */ fenster?: LoesArt;
    label: string; art: string; name: string; ungespeichert?: boolean; masse?: string; datei: Gruppe[]; werkzeuge: Gruppe[];
    listeTitel?: string; liste?: Snippet; flaeche: Snippet; flaecheLabel: string; seiteTitel?: string; seite: Snippet; fuss: Snippet;
  } = $props();
  const zusatz = meinFenster() !== HAUPT;
  const loesen = $derived(!zusatz && loesbarOderDebug(fenster) ? fenster : undefined);
  let zug = $state<"ruht" | "zieht" | "raus">("ruht");
  /** Art-Marke und Name fassen und aus dem Fenster ziehen */
  function griff(node: HTMLElement, a: LoesArt | undefined) {
    let h: ReturnType<typeof herausziehbar> | null = null;
    const setzen = (x: LoesArt | undefined) => {
      h?.destroy(); h = x ? herausziehbar(node, { los: () => fensterWirt.loesen(x, true), zustand: (z) => (zug = z) }) : null;
      node.classList.toggle("griff", !!x);
    };
    setzen(a);
    return { update: setzen, destroy: () => h?.destroy() };
  }
  let breite = $state(1200);
  const stufe = $derived(klasse(breite));
  let listeOffen = $state(false), seiteOffen = $state(false);
  $effect(() => { if (stufe === "breit") listeOffen = false; if (stufe !== "schmal") seiteOffen = false; });
  // Die geführte Tour klappt auf, was ihre Station zeigt, und wieder zu; dazwischen entscheidet der Klick
  let wunschNr = 0;
  $effect(() => {
    const { nr, liste: l, seite: se } = rahmenwunsch; const s = stufe;
    if (nr === 0) return;
    if (l || se || nr !== wunschNr) { listeOffen = l && s !== "breit"; seiteOffen = se && s === "schmal"; }
    wunschNr = nr;
  });
  function zu(e: KeyboardEvent) { if (e.key !== "Escape" || e.defaultPrevented || !(listeOffen || seiteOffen)) return; e.preventDefault(); listeOffen = false; seiteOffen = false; }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div class="rahmen" class:zusatz role="group" aria-label={label} data-stufe={stufe} use:watchWidth={(w) => (breite = w)} onkeydown={zu}>
  <div class="kopf" data-rahmen="kopf" data-tour="rahmen.kopfzeile" data-tauri-drag-region={zusatz ? "" : undefined}>
    <Tooltip text={loesen ? t("fenster-ziehen-tip") : ""} aus={!loesen || zug !== "ruht"}><span class="artmarke" data-rahmen="art" use:griff={loesen} data-tauri-drag-region={zusatz ? "" : undefined}>{zug === "raus" ? t("fenster-ziehen-los") : art}</span></Tooltip>
    <!-- design-ok: Dateiname, abgeschnitten --><h2 data-rahmen="name" title={name} use:griff={loesen} data-tauri-drag-region={zusatz ? "" : undefined}>{name}</h2>
    {#if ungespeichert}<span class="udot" data-rahmen="dirty"><span aria-hidden="true">●</span><span class="sr-only">{t("rahmen-ungespeichert")}</span></span>{/if}
    {#if masse}<!-- design-ok: Status, gekürzt: voller Text im Tooltip --><span class="masse" data-rahmen="masse" title={masse} data-tauri-drag-region={zusatz ? "" : undefined}>{masse}</span>{/if}
    <Leiste gruppen={datei} label={t("rahmen-dateiaktionen")} rechtsbuendig />
    {#if zusatz}<span class="ablage"><Tooltip text={t("cmd-fenster_einfuegen")}><button type="button" class="ibtn" data-rahmen="ins-haupt" aria-label={t("cmd-fenster_einfuegen")} onclick={() => fensterWirt.zurueck()}><Icon name="popin" size={16} /></button></Tooltip></span>
    {:else if loesen}<span class="ablage"><Tooltip text={t("cmd-fenster_herausloesen")}><button type="button" class="ibtn" data-rahmen="herausloesen" aria-label={t("cmd-fenster_herausloesen")} onclick={() => fensterWirt.loesen(loesen)}><Icon name="popout" size={16} /></button></Tooltip></span>{/if}
  </div>
  <div class="werk" data-rahmen="leiste" data-tour="rahmen.werkzeugleiste">
    {#if liste && stufe !== "breit"}<Tooltip text={listeTitel ?? ""}><button type="button" class="ibtn" class:on={listeOffen} aria-expanded={listeOffen} aria-label={listeTitel} data-rahmen="liste-auf" onclick={() => { listeOffen = !listeOffen; seiteOffen = false; }}><Icon name="side" size={16} /></button></Tooltip>{/if}
    <Leiste gruppen={werkzeuge} label={t("rahmen-werkzeuge")} />
    {#if stufe === "schmal"}<Tooltip text={seiteTitel}><button type="button" class="ibtn" class:on={seiteOffen} aria-expanded={seiteOffen} aria-label={seiteTitel} data-rahmen="seite-auf" onclick={() => { seiteOffen = !seiteOffen; listeOffen = false; }}><Icon name="panelr" size={16} /></button></Tooltip>{/if}
  </div>
  <div class="mitte">
    {#if liste && (stufe === "breit" || listeOffen)}
      <section class="liste" class:ueber={stufe !== "breit"} aria-label={listeTitel} data-rahmen="liste" data-tour="rahmen.liste">{@render liste()}</section>
    {/if}
    <section class="flaeche" aria-label={flaecheLabel} data-rahmen="flaeche" data-tour="rahmen.flaeche" onpointerdowncapture={() => { listeOffen = false; seiteOffen = false; }}>{@render flaeche()}</section>
    {#if stufe !== "schmal" || seiteOffen}
      <section class="seite" class:ueber={stufe === "schmal"} aria-label={seiteTitel} data-rahmen="seite" data-tour="rahmen.seitenspalte">{@render seite()}</section>
    {/if}
  </div>
  <div class="fuss" data-rahmen="fuss" data-tour="rahmen.fusszeile">{@render fuss()}</div>
</div>

<style>
  .rahmen { flex: 1; min-height: 0; min-width: 0; display: flex; flex-direction: column; }
  .kopf, .werk { height: var(--h-leiste); flex: none; display: flex; align-items: center; gap: var(--s-2); padding: 0 var(--s-3); border-bottom: 1px solid var(--line); min-width: 0; }
  .artmarke { flex: none; font-size: var(--fs-1); color: var(--accent2); border: 1px solid var(--accent); border-radius: var(--r-sm); padding: 1px var(--s-1); white-space: nowrap; }
  h2 { font-size: var(--fs-3); font-weight: 600; flex: 0 1 auto; min-width: 48px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  /* Die Aktionen der Kopfzeile bekommen zuerst ihre volle Breite; reicht der Platz nicht, weichen erst die Maße, dann die Aktionen nach Rang (Leiste.svelte) */
  .kopf :global(.leiste.rb) { flex: 1 1 auto; }
  /* Kein Teil der Datei-Aktionen: hinter einem Trennstrich, weicht nie ins Menü */
  .ablage { flex: none; display: flex; border-left: 1px solid var(--line); padding-left: var(--s-2); }
  .kopf :global(.griff) { cursor: grab; touch-action: none; }
  /* Im eigenen Fenster am Mac ist ② zugleich die Titelleiste (Fensterknöpfe des Systems wachsen nicht mit dem Zoom) */
  :global(:root[data-platform="mac"]) .zusatz .kopf { height: var(--h-kopf); padding-left: calc(78px / var(--zoom)); }
  .udot { color: var(--warn); font-size: var(--fs-1); flex: none; }
  .masse { color: var(--dim); font-size: var(--fs-2); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; flex: 0 100 auto; min-width: 0; }   /* schrumpft vor allem anderen (dev#91) */
  .mitte { flex: 1; min-height: 0; display: flex; position: relative; }
  .liste, .seite { flex: none; min-height: 0; overflow: auto; display: flex; flex-direction: column; gap: var(--s-3); padding: var(--s-3); background: var(--card); }
  .liste { width: var(--w-liste); border-right: 1px solid var(--line); gap: var(--s-2); }
  .seite { width: var(--w-seite); border-left: 1px solid var(--line); }
  .ueber { position: absolute; top: 0; bottom: 0; z-index: 5; box-shadow: var(--shadow); }
  .liste.ueber { left: 0; } .seite.ueber { right: 0; max-width: 100%; }
  .flaeche { flex: 1; min-width: 0; min-height: 0; display: flex; flex-direction: column; background: var(--canvas); }
  .flaeche > :global(.area) { border-radius: 0; }
  .fuss { height: var(--h-fuss); flex: none; display: flex; align-items: center; gap: var(--s-4); padding: 0 var(--s-3); border-top: 1px solid var(--line); color: var(--dim); font-size: var(--fs-2); white-space: nowrap; overflow: hidden; }
</style>
