<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import type { TreeNode } from "../../lib/api";
  import { runCommand } from "../../lib/commands";
  import { copyPath, oeffneAusBaum, revealIn } from "../../lib/editor.svelte";
  import { t } from "../../lib/i18n.svelte";
  import { platz } from "../../lib/popuppos";
  import { loadProjekt, pj } from "../../lib/projekt.svelte";
  import { aktivStand, programmStand } from "../../lib/programme";
  import { alsProgramm } from "../../lib/programme.svelte";
  import { toast, ui } from "../../lib/state.svelte";
  import { alleSchluessel, artVon, einpassen, graph, kantenPfad, nachbarn, SEP, wurzelSchluessel, zahlen, zeilen, type Art, type GKnoten } from "../../lib/struktur";
  import { ladeStruktur, offenSet, setzeAnsicht, setzeNichtAktive, setzeOffen, sg, strukturGross } from "../../lib/struktur.svelte";
  import { hinweis } from "../../lib/tip";
  import Icon from "../../lib/components/Icon.svelte";
  import Kasten from "../../lib/components/Kasten.svelte";
  import Segment from "../../lib/components/Segment.svelte";
  import Switch from "../../lib/components/Switch.svelte";
  import Tooltip from "../../lib/components/Tooltip.svelte";
  // Projektstruktur (dev#79): wer bindet wen ein. Baum nach Einbindung (Programm → Include → Include …) oder Graph (Spalten nach Tiefe), groß im ganzen Hauptbereich.
  // Zustand wie im Projektbaum (START, PRG, INC, AUS) plus MED (Medium) und FEHLT (Datei nicht gefunden); Zyklen tragen „ZYKLUS“. Nur textliche Includes (Grenzen: Fußzeile).
  let bw = $state(0); let bh = $state(0);   // Größe der Zeichenfläche (CSS-Pixel)
  // Schmal wird am Platz der Ansicht gemessen, nicht am Fenster: der Zoom der Oberfläche ändert die Fensterbreite in CSS-Pixeln nicht (Media-Abfragen sähen ihn nicht)
  let kw = $state(1000);
  const schmal = $derived(kw < 700);
  let grenzenOffen = $state(false);
  const stand = $derived(pj.info && pj.root === ui.project?.root ? pj.info : null);
  const d = $derived(sg.daten);
  $effect(() => { void ui.project?.root; void ui.project?.tree; void pj.info?.sources; untrack(() => void ladeStruktur()); });
  $effect(() => { if (ui.project && (!pj.info || pj.root !== ui.project.root)) untrack(() => void loadProjekt()); });

  const SYMBOL: Record<Art, string> = { start: "★", prg: "▶", inc: "↳", off: "○", medium: "◆", missing: "✕" };
  const tag = (a: Art): string => t(a === "medium" || a === "missing" ? `struktur-marke-${a}` : `tree-marke-${a}`);
  const tipp = (a: Art): string => t(a === "start" || a === "prg" || a === "inc" || a === "off" ? `tree-tip-${a}` : `struktur-tip-${a}`);

  // Nicht aktive Quelldateien (kein Programm, nirgends eingebunden): aus dem Projektbaum, wie die Marke AUS dort
  const nichtAktive = $derived.by((): string[] => {
    const o: string[] = [];
    const lauf = (ns: TreeNode[]) => { for (const n of ns) { if (n.kind === "dir") lauf(n.children ?? []); else if (aktivStand(n.rel, n.tag, stand) === "off") o.push(n.rel); } };
    if (ui.project) lauf(ui.project.tree);
    return o.filter((r) => !d?.dateien.some((x) => x.datei === r)).sort();
  });
  const zeigeOff = $derived(sg.nichtAktive ? nichtAktive : []);
  const liste = $derived(d ? zeilen(d, stand, offenSet()) : []);
  const zn = $derived(d ? zahlen(d, stand) : null);
  const g = $derived(d ? graph(d, stand, tag, zeigeOff, bw > 50 && bh > 50 ? { w: bw, h: bh } : undefined) : null);
  const artDatei = (rel: string): Art => (d ? (d.dateien.some((x) => x.datei === rel) ? artVon(rel, d, stand) : "off") : "off");
  const teile = (p: string) => { const k = p.lastIndexOf("/"); return k < 0 ? { name: p, ordner: "" } : { name: p.slice(k + 1), ordner: p.slice(0, k + 1) }; };

  // Auswahl: `wahl` ist ein Dateipfad (bei einer fehlenden Datei „!pfad“)
  const wahlDatei = $derived(sg.wahl && !sg.wahl.startsWith("!") ? sg.wahl : null);
  const nb = $derived(d && sg.wahl ? nachbarn(d, sg.wahl.startsWith("!") ? "\u0000" : sg.wahl) : null);
  const fehltVon = $derived(d && sg.wahl?.startsWith("!") ? d.kanten.filter((k) => k.fehlt && k.nach === sg.wahl!.slice(1)) : []);
  function waehle(id: string): void { sg.wahl = id; }
  function oeffnen(rel: string): void { if (rel.startsWith("!")) { toast(t("struktur-fehlt-meldung", { f: rel.slice(1) }), true); return; } ui.selected = rel; void oeffneAusBaum(rel); }

  // ---- Baum ----
  let fokusKey = $state<string | null>(null);
  function listeKey(e: KeyboardEvent, i: number) {
    const z = liste[i]!; const items = [...(e.currentTarget as HTMLElement).closest('[role="tree"]')!.querySelectorAll<HTMLElement>('[role="treeitem"]')];
    const geh = (n: number) => { const el = items[Math.max(0, Math.min(items.length - 1, n))]; el?.focus(); };
    if (e.key === "ArrowDown") { e.preventDefault(); geh(i + 1); }
    else if (e.key === "ArrowUp") { e.preventDefault(); geh(i - 1); }
    else if (e.key === "Home") { e.preventDefault(); geh(0); }
    else if (e.key === "End") { e.preventDefault(); geh(items.length); }
    else if (e.key === "ArrowRight") { e.preventDefault(); if (z.hatKinder && !z.offen) sg.offen[z.key] = true; else geh(i + 1); }
    else if (e.key === "ArrowLeft") { e.preventDefault(); if (z.offen) sg.offen[z.key] = false; else { const e2 = [...liste.slice(0, i)].reverse().findIndex((x) => x.tiefe < z.tiefe); if (e2 >= 0) geh(i - 1 - e2); } }
    else if (e.key === "Enter") { e.preventDefault(); oeffnen(z.art === "missing" ? `!${z.datei}` : z.datei); }
    else if (e.key === " ") { e.preventDefault(); waehle(z.art === "missing" ? `!${z.datei}` : z.datei); }
    else if (e.key === "ContextMenu" || (e.key === "F10" && e.shiftKey)) { e.preventDefault(); const r = (e.currentTarget as HTMLElement).getBoundingClientRect(); menuZeigen(z.art === "missing" ? `!${z.datei}` : z.datei, r.left + 24, r.bottom); }
  }
  const alleAuf = () => d && setzeOffen(alleSchluessel(d, stand));
  const alleZu = () => setzeOffen(new Set());
  const alleOffen = $derived(!!d && alleSchluessel(d, stand).size > 0 && [...alleSchluessel(d, stand)].every((k) => sg.offen[k]));

  // ---- Kontextmenü (wie im Projektbaum) ----
  let menu = $state<{ x: number; y: number; id: string } | null>(null);
  let menuEl = $state<HTMLElement | undefined>();
  function menuZeigen(id: string, x: number, y: number) { waehle(id); menu = { x, y, id }; queueMicrotask(() => menuEl?.querySelector<HTMLElement>('[role="menuitem"]')?.focus()); }
  function lauf(f: () => void) { f(); menu = null; }
  function menuKey(e: KeyboardEvent) {
    const items = [...(menuEl?.querySelectorAll<HTMLElement>('[role="menuitem"]') ?? [])]; const i = items.indexOf(document.activeElement as HTMLElement);
    if (e.key === "ArrowDown") { e.preventDefault(); items[(i + 1) % items.length]?.focus(); } else if (e.key === "ArrowUp") { e.preventDefault(); items[(i - 1 + items.length) % items.length]?.focus(); }
    else if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); menu = null; }
  }
  $effect(() => { const zu = () => { menu = null; }; window.addEventListener("vc:closemenus", zu); return () => window.removeEventListener("vc:closemenus", zu); });

  // ---- Graph: Zoom und Verschieben ----
  let flaeche = $state<HTMLElement | undefined>();
  let ansicht = $state({ zoom: 1, x: 0, y: 0 });
  let eingepasst = "";
  const passt = () => { if (g) ansicht = einpassen(g, bw, bh); };
  // Beim ersten Zeigen und bei neuer Form des Graphen einpassen; danach bleibt, was der Inhaber eingestellt hat
  $effect(() => {
    if (!g || bw < 50 || bh < 50 || sg.ansicht !== "graph") return;
    const k = `${g.breite}x${g.hoehe}:${g.knoten.length}:${sg.gross}`;
    if (k !== eingepasst) { eingepasst = k; untrack(passt); }
  });
  function rel(e: { clientX: number; clientY: number }): { x: number; y: number } {   // Zeigerposition in CSS-Pixeln der Fläche (auch bei gezoomter Oberfläche)
    const r = flaeche!.getBoundingClientRect(); const f = r.width ? bw / r.width : 1; return { x: (e.clientX - r.left) * f, y: (e.clientY - r.top) * f };
  }
  function zoomUm(faktor: number, mx = bw / 2, my = bh / 2) {
    const z = Math.max(0.2, Math.min(3, ansicht.zoom * faktor)); const k = z / ansicht.zoom;
    ansicht = { zoom: z, x: mx - (mx - ansicht.x) * k, y: my - (my - ansicht.y) * k };
  }
  const schieben = (dx: number, dy: number) => { ansicht = { ...ansicht, x: ansicht.x + dx, y: ansicht.y + dy }; };
  function rad(node: HTMLElement) {
    const h = (e: WheelEvent) => { e.preventDefault(); const p = rel(e); zoomUm(Math.exp(-e.deltaY * 0.0015), p.x, p.y); };
    node.addEventListener("wheel", h, { passive: false }); return { destroy: () => node.removeEventListener("wheel", h) };
  }
  let zieht = $state<{ x: number; y: number; ax: number; ay: number; bewegt: boolean } | null>(null);
  function runter(e: PointerEvent) {
    if ((e.target as Element).closest("[data-gk], .zoom") || e.button !== 0) return;
    const p = rel(e); zieht = { x: p.x, y: p.y, ax: ansicht.x, ay: ansicht.y, bewegt: false }; (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function bewegt(e: PointerEvent) { if (!zieht) return; const p = rel(e); if (Math.abs(p.x - zieht.x) + Math.abs(p.y - zieht.y) > 3) zieht.bewegt = true; ansicht = { ...ansicht, x: zieht.ax + p.x - zieht.x, y: zieht.ay + p.y - zieht.y }; }
  function hoch(e: PointerEvent) { if (zieht && !zieht.bewegt && !(e.target as Element).closest("[data-gk]")) sg.wahl = null; zieht = null; }
  function flaecheKey(e: KeyboardEvent) {
    if (e.target !== e.currentTarget) return;
    const s = e.shiftKey ? 120 : 40;
    if (e.key === "ArrowLeft") { e.preventDefault(); schieben(s, 0); } else if (e.key === "ArrowRight") { e.preventDefault(); schieben(-s, 0); }
    else if (e.key === "ArrowUp") { e.preventDefault(); schieben(0, s); } else if (e.key === "ArrowDown") { e.preventDefault(); schieben(0, -s); }
    else if (e.key === "+" || e.key === "=") { e.preventDefault(); zoomUm(1.25); } else if (e.key === "-") { e.preventDefault(); zoomUm(0.8); }
    else if (e.key === "0") { e.preventDefault(); passt(); }
  }
  const kn = (id: string): GKnoten | undefined => g?.knoten.find((n) => n.id === id);
  async function sichtbar(n: GKnoten) {   // Knoten ins Bild schieben, wenn er aussen liegt
    const z = ansicht.zoom; const l = n.x * z + ansicht.x, r = (n.x + n.w) * z + ansicht.x, o = n.y * z + ansicht.y, u = (n.y + n.h) * z + ansicht.y; let dx = 0, dy = 0;
    if (l < 8) dx = 8 - l; else if (r > bw - 8) dx = bw - 8 - r; if (o < 8) dy = 8 - o; else if (u > bh - 8) dy = bh - 8 - u;
    if (dx || dy) schieben(dx, dy);
  }
  async function zuKnoten(id: string | undefined) {
    const n = id ? kn(id) : undefined; if (!n) return; waehle(n.id); await tick(); flaeche?.querySelector<SVGElement>(`[data-gk="${CSS.escape(n.id)}"]`)?.focus(); void sichtbar(n);
  }
  function knotenKey(e: KeyboardEvent, n: GKnoten) {
    if (!g) return;
    const kinder = g.kanten.filter((k) => k.von === n.id && !k.zyklus).map((k) => k.nach); const eltern = g.kanten.filter((k) => k.nach === n.id && !k.zyklus).map((k) => k.von);
    const spalte = g.knoten.filter((x) => x.spalte === n.spalte).sort((a, b) => a.y - b.y); const i = spalte.indexOf(n);
    if (e.key === "ArrowRight") { e.preventDefault(); void zuKnoten(kinder[0] ?? g.kanten.find((k) => k.von === n.id)?.nach); }
    else if (e.key === "ArrowLeft") { e.preventDefault(); void zuKnoten(eltern[0]); }
    else if (e.key === "ArrowDown") { e.preventDefault(); void zuKnoten(spalte[i + 1]?.id); }
    else if (e.key === "ArrowUp") { e.preventDefault(); void zuKnoten(spalte[i - 1]?.id); }
    else if (e.key === "Enter") { e.preventDefault(); oeffnen(n.id); }
    else if (e.key === " ") { e.preventDefault(); waehle(n.id); }
    else if (e.key === "Escape") { (e.currentTarget as HTMLElement).closest<HTMLElement>("[data-gflaeche]")?.focus(); }
    else if (e.key === "ContextMenu" || (e.key === "F10" && e.shiftKey)) { e.preventDefault(); const r = (e.currentTarget as Element).getBoundingClientRect(); menuZeigen(n.id, r.left + 12, r.bottom); }
  }
  const hervor = (von: string, nach: string) => !!sg.wahl && (von === sg.wahl || nach === sg.wahl);
  function escape(e: KeyboardEvent) { if (e.key === "Escape" && sg.gross && !menu) { sg.gross = false; } }
  const eingebundenZahl = $derived(zn?.eingebunden ?? 0);
</script>

<svelte:window onpointerdown={(e) => { if (menu && !menuEl?.contains(e.target as Node)) menu = null; }} onkeydown={escape} />

{#snippet marke(a: Art, zyklus: boolean)}
  <span class="tag akt {a}" data-aktiv={a} use:hinweis={tipp(a)}>{tag(a)}</span>{#if zyklus}<span class="tag akt zyklus" data-zyklus use:hinweis={t("struktur-tip-zyklus")}>↻ {t("struktur-marke-zyklus")}</span>{/if}
{/snippet}

{#snippet einzelheiten()}
            {#if sg.wahl && (wahlDatei || sg.wahl.startsWith("!"))}
    {@const p = teile(sg.wahl.startsWith("!") ? sg.wahl.slice(1) : sg.wahl)} {@const a = sg.wahl.startsWith("!") ? "missing" : artDatei(sg.wahl)}
              <div class="dt" data-st="detail">
                <div class="dn mono" data-st="detail-name"><span class="ord">{p.ordner}</span>{p.name}</div>
                <div class="dz"><span class="st-sym" aria-hidden="true">{SYMBOL[a]}</span> {@render marke(a, false)} <span class="dim">{t(`struktur-zustand-${a}`)}</span></div>
                {#if nb && !fehltVon.length}<span class="kurz dim">{t("struktur-bindet-ein")} {nb.bindetEin.length} · {t("struktur-eingebunden-von")} {nb.eingebundenVon.length}</span>{/if}
                {#if a !== "missing"}<div class="knoepfe"><button type="button" class="btn" data-st="oeffnen" onclick={() => oeffnen(sg.wahl!)}>{t("tree-oeffnen")}</button></div>{/if}
                {#if fehltVon.length}
                  <h4>{t("struktur-eingebunden-von")}</h4>
                  <ul class="nl">{#each fehltVon as k (k.von + k.zeile)}<li><button type="button" class="lk mono" onclick={() => waehle(k.von)}>{k.von}</button> <span class="dim">{t("struktur-zeile", { n: k.zeile })}</span></li>{/each}</ul>
                {:else if nb}
                  <h4>{t("struktur-bindet-ein")} ({nb.bindetEin.length})</h4>
                  {#if nb.bindetEin.length}<ul class="nl" data-st="bindet-ein">{#each nb.bindetEin as k (k.nach + k.zeile)}<li><button type="button" class="lk mono" onclick={() => waehle(k.fehlt ? `!${k.nach}` : k.nach)}>{k.fehlt ? "✕ " : ""}{k.nach}</button> <span class="dim">{t("struktur-zeile", { n: k.zeile })}</span></li>{/each}</ul>{:else}<p class="dim">{t("struktur-nichts")}</p>{/if}
                  <h4>{t("struktur-eingebunden-von")} ({nb.eingebundenVon.length})</h4>
                  {#if nb.eingebundenVon.length}<ul class="nl" data-st="eingebunden-von">{#each nb.eingebundenVon as k (k.von + k.zeile)}<li><button type="button" class="lk mono" onclick={() => waehle(k.von)}>{k.von}</button> <span class="dim">{t("struktur-zeile", { n: k.zeile })}</span></li>{/each}</ul>{:else}<p class="dim">{t("struktur-nichts")}</p>{/if}
                {/if}
              </div>
            {:else}
              <p class="dim" data-st="detail-empty">{t("struktur-detail-leer")}</p>
            {/if}
{/snippet}

<div class="st" data-pj="struktur" data-gross={sg.gross ? "1" : undefined} class:schmal bind:clientWidth={kw}>
  {#if !d}
    <p class="dim" data-pj="struktur-laedt">{t("struktur-laedt")}</p>
  {:else if d.programme.length === 0}
    <div class="empty" data-pj="struktur-empty">
      <h3>{t("struktur-leer-titel")}</h3>
      <p>{t("struktur-leer-text")}</p>
      <button type="button" class="btn" onclick={() => void runCommand("projekt_einstellungen")}>{t("struktur-leer-knopf")}</button>
    </div>
  {:else}
    <div class="leiste" role="toolbar" aria-label={t("struktur-leiste")}>
      {#if !sg.gross}<h2 class="titel" class:sr-only={schmal} data-projekt-titel>{t("nav-projekt-struktur")}</h2>{/if}
      <Segment kind="radio" small label={t("struktur-ansicht")} value={sg.ansicht} onselect={(v) => setzeAnsicht(v as "liste" | "graph")}
        items={[{ id: "liste", label: t("struktur-ansicht-liste") }, { id: "graph", label: t("struktur-ansicht-graph") }]} />
      <Switch label={t("struktur-nicht-aktive")} checked={sg.nichtAktive} onchange={(an) => setzeNichtAktive(an)} data={{ "data-st": "nicht-aktive" }} />
      {#if sg.ansicht === "liste"}
        <button type="button" class="btn" data-st={alleOffen ? "alle-zu" : "alle-auf"} onclick={alleOffen ? alleZu : alleAuf}>{t(alleOffen ? "struktur-alles-zu" : "struktur-alles-auf")}</button>
      {/if}
      <span class="platz"></span>
      <Tooltip text={`${t(sg.gross ? "struktur-klein" : "struktur-gross")}${sg.gross ? " (Esc)" : ""}`}>
        <button type="button" class="btn" data-st="gross" aria-pressed={sg.gross} onclick={strukturGross}><Icon name={sg.gross ? "restore" : "max"} size={14} /> {t(sg.gross ? "struktur-klein" : "struktur-gross")}</button>
      </Tooltip>
    </div>

    <div class="koerper">
      <section class="kasten haupt" aria-label={t(sg.ansicht === "liste" ? "struktur-label" : "struktur-graph-label")}>
        {#if sg.ansicht === "liste"}
          <ul class="tree liste" role="tree" aria-label={t("struktur-label")} data-st="liste">
            {#each liste as z, i (z.key)}
              {@const id = z.art === "missing" ? `!${z.datei}` : z.datei}
              <li role="none">
                <div class="it" class:gew={sg.wahl === id} role="treeitem" tabindex={fokusKey === z.key || (fokusKey === null && i === 0) ? 0 : -1} aria-level={z.tiefe + 1} aria-selected={sg.wahl === id}
                  aria-expanded={z.hatKinder ? z.offen : undefined} data-rel={z.datei} data-art={z.art} data-tiefe={z.tiefe} style={`padding-left:${8 + z.tiefe * 16}px`}
                  onfocus={() => (fokusKey = z.key)} onclick={(e) => { waehle(id); if (z.hatKinder && (e.target as Element).closest(".wg")) sg.offen[z.key] = !z.offen; }}
                  ondblclick={() => oeffnen(id)} onkeydown={(e) => listeKey(e, i)} oncontextmenu={(e) => { e.preventDefault(); menuZeigen(id, e.clientX, e.clientY); }}>
                  {#if z.hatKinder}<span class="wg" aria-hidden="true"><Icon name={z.offen ? "chevd" : "chevr"} size={14} /></span>{:else}<span class="wg versteckt"></span>{/if}
                  <span class="st-sym" aria-hidden="true">{SYMBOL[z.art]}</span>
                  <span class="nm" class:inaktiv={z.art === "off"} class:missing={z.art === "missing"}><span class="ord">{z.ordner}</span>{z.name}</span>
                  {#if z.zeile}<span class="zl">{t("struktur-zeile", { n: z.zeile })}</span>{/if}
                  {@render marke(z.art, z.zyklus)}
                </div>
              </li>
            {/each}
            {#each zeigeOff as r (r)}
              {@const p = teile(r)}
              <li role="none">
                <div class="it" class:gew={sg.wahl === r} role="treeitem" tabindex={-1} aria-level={1} aria-selected={sg.wahl === r} data-rel={r} data-art="off" style="padding-left:8px"
                  onfocus={() => (fokusKey = `off${SEP}${r}`)} onclick={() => waehle(r)} ondblclick={() => oeffnen(r)}
                  onkeydown={(e) => { if (e.key === "Enter") { e.preventDefault(); oeffnen(r); } else if (e.key === " ") { e.preventDefault(); waehle(r); } else if (e.key === "ContextMenu" || (e.key === "F10" && e.shiftKey)) { e.preventDefault(); const b = (e.currentTarget as HTMLElement).getBoundingClientRect(); menuZeigen(r, b.left + 24, b.bottom); } else if (e.key === "ArrowUp" || e.key === "ArrowDown") { e.preventDefault(); const all = [...(e.currentTarget as HTMLElement).closest('[role=tree]')!.querySelectorAll<HTMLElement>('[role=treeitem]')]; all[all.indexOf(e.currentTarget as HTMLElement) + (e.key === "ArrowDown" ? 1 : -1)]?.focus(); } }}
                  oncontextmenu={(e) => { e.preventDefault(); menuZeigen(r, e.clientX, e.clientY); }}>
                  <span class="wg versteckt"></span><span class="st-sym" aria-hidden="true">{SYMBOL.off}</span>
                  <span class="nm inaktiv"><span class="ord">{p.ordner}</span>{p.name}</span>{@render marke("off", false)}
                </div>
              </li>
            {/each}
          </ul>
          {#if d.kanten.length === 0}<p class="dim hint" data-st="keine-includes">{t("struktur-keine-includes")}</p>{/if}
        {:else if g}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
          <div class="gfl" bind:this={flaeche} bind:clientWidth={bw} bind:clientHeight={bh} data-gflaeche tabindex="0" role="group" aria-label={t("struktur-graph-label")} aria-describedby="struktur-graph-tasten"
            use:rad onpointerdown={runter} onpointermove={bewegt} onpointerup={hoch} onpointercancel={hoch} onkeydown={flaecheKey} class:zieht={!!zieht}>
            <svg width={bw} height={bh} role="presentation">
              <defs>
                <marker id="pf" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse"><path d="M0,1 L9,5 L0,9 z" class="pf" /></marker>
                <marker id="pfh" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse"><path d="M0,1 L9,5 L0,9 z" class="pf hl" /></marker>
                <marker id="pfe" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse"><path d="M0,1 L9,5 L0,9 z" class="pf err" /></marker>
              </defs>
              <g transform={`translate(${ansicht.x},${ansicht.y}) scale(${ansicht.zoom})`}>
                {#each g.kanten as k (`${k.von}>${k.nach}:${k.zeile}`)}
                  {@const a = kn(k.von)} {@const b = kn(k.nach)}
                  {#if a && b}<path class="kante" class:zyk={k.zyklus} class:fehl={k.fehlt} class:hl={hervor(k.von, k.nach)} d={kantenPfad(a, b)} marker-end={k.fehlt ? "url(#pfe)" : hervor(k.von, k.nach) ? "url(#pfh)" : "url(#pf)"} data-kante={`${k.von}>${k.nach}`} />{/if}
                {/each}
                {#each g.knoten as n (n.id)}
                  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
                  <g class="gk {n.art}" class:gew={sg.wahl === n.id} transform={`translate(${n.x},${n.y})`} data-gk={n.id} data-art={n.art} role="button" tabindex={sg.wahl === n.id || (!sg.wahl && n === g.knoten[0]) ? 0 : -1}
                    aria-label={`${n.ordner}${n.name}, ${tag(n.art)}`} aria-pressed={sg.wahl === n.id}
                    onclick={() => waehle(n.id)} ondblclick={() => oeffnen(n.id)} onkeydown={(e) => knotenKey(e, n)} onfocus={() => waehle(n.id)}
                    oncontextmenu={(e) => { e.preventDefault(); menuZeigen(n.id, e.clientX, e.clientY); }}>
                    <rect width={n.w} height={n.h} rx="8" />
                    <text x="10" y="16" class="gn"><tspan class="sym">{SYMBOL[n.art]}</tspan> {n.name}</text>
                    <text x="10" y="31" class="gd">{tag(n.art)}{n.ordner ? ` · ${n.ordner}` : ""}</text>
                  </g>
                {/each}
              </g>
            </svg>
            <div class="zoom" role="group" aria-label={t("struktur-zoom")}>
              <Tooltip text={`${t("struktur-zoom-plus")} (+)`}><button type="button" class="ibtn" aria-label={t("struktur-zoom-plus")} data-st="zoom-plus" onclick={() => zoomUm(1.25)}><Icon name="zoomin" size={16} /></button></Tooltip>
              <Tooltip text={`${t("struktur-zoom-minus")} (−)`}><button type="button" class="ibtn" aria-label={t("struktur-zoom-minus")} data-st="zoom-minus" onclick={() => zoomUm(0.8)}><Icon name="zoomout" size={16} /></button></Tooltip>
              <Tooltip text={`${t("struktur-einpassen")} (0)`}><button type="button" class="ibtn" aria-label={t("struktur-einpassen")} data-st="einpassen" onclick={passt}><Icon name="grid" size={16} /></button></Tooltip>
            </div>
            <span id="struktur-graph-tasten" class="sr-only">{t("struktur-graph-tasten")}</span>
          </div>
        {/if}
      </section>

      {#if !sg.gross}
        <aside class="info" aria-label={t("struktur-detail-titel")}>
          {#if schmal}<div class="kasten streifen">{@render einzelheiten()}</div>
          {:else}<Kasten titel={t("struktur-detail-titel")}>{@render einzelheiten()}</Kasten>{/if}
        </aside>
      {/if}
    </div>

    <p class="fuss dim" data-st="fuss">
      <span class="zahlen" data-st="zahlen" aria-live="polite">{t("struktur-zahlen", { p: zn!.programme, e: eingebundenZahl, n: nichtAktive.length })}{#if zn!.fehlend}{" · "}<span class="fehlt-z">✕ {t("struktur-zahl-fehlend", { n: zn!.fehlend })}</span>{/if}{#if zn!.zyklen}{" · "}<span>↻ {t("struktur-zahl-zyklen", { n: zn!.zyklen })}</span>{/if}</span>
      {#if sg.ansicht === "graph"}<span class="leg">→ {t("struktur-leg-pfeil")}</span> <span class="leg">- - ↻ {t("struktur-leg-zyklus")}</span> <span class="leg">· · ✕ {t("struktur-leg-fehlt")}</span>{/if}
      {#if schmal}<button type="button" class="lk" data-st="grenzen-knopf" aria-expanded={grenzenOffen} onclick={() => (grenzenOffen = !grenzenOffen)}>{t("struktur-grenzen-knopf")}</button>{/if}
      {#if !schmal || grenzenOffen}<span data-st="grenzen">{t("struktur-grenzen")}</span>{/if}
    </p>
  {/if}

  {#if menu}
    {@const id = menu.id}
    {@const fehlt = id.startsWith("!")}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div class="ctx" role="menu" tabindex="-1" aria-label={t("tree-menu")} bind:this={menuEl} oncontextmenu={(e) => { e.preventDefault(); e.stopPropagation(); }} use:platz={{ x: menu.x, y: menu.y }} onkeydown={menuKey}>
      {#if !fehlt}
        <button type="button" role="menuitem" onclick={() => lauf(() => oeffnen(id))}>{t("tree-oeffnen")}</button>
        {@const ps = programmStand(id, stand)}
        {#if ps === "new"}<button type="button" role="menuitem" data-tree-aktion="als-programm" onclick={() => lauf(() => void alsProgramm(id, false))}>{t("tree-als-programm")}</button>{/if}
        {#if ps === "new" || ps === "weitere"}<button type="button" role="menuitem" data-tree-aktion="als-start-programm" onclick={() => lauf(() => void alsProgramm(id, true))}>{t("tree-als-start-programm")}</button>{/if}
        {#if ps === "start"}<button type="button" role="menuitem" class="gesperrt" aria-disabled="true" data-tree-aktion="ist-start-programm" onclick={() => lauf(() => void alsProgramm(id, true))}>{t("tree-ist-start-programm")}</button>{/if}
        <button type="button" role="menuitem" onclick={() => lauf(() => void copyPath(id))}>{t("tree-pfad-kopieren")}</button>
        <button type="button" role="menuitem" onclick={() => lauf(() => void revealIn(id))}>{t("tree-im-ordner-zeigen")}</button>
      {:else}
        <button type="button" role="menuitem" onclick={() => lauf(() => oeffnen(id))}>{t("struktur-fehlt-pruefen")}</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .st { display: flex; flex-direction: column; flex: 1; min-height: 0; gap: var(--s-3); }
  .dim { color: var(--dim); margin: 0; } .mono { font-family: var(--font-mono); }
  .leiste { display: flex; align-items: center; gap: var(--s-3); flex-wrap: wrap; }
  .platz { flex: 1; } .zahlen { color: var(--dim); font-size: var(--fs-2); } .fehlt-z { color: var(--err); }
  .koerper { display: flex; gap: var(--s-3); flex: 1; min-height: 0; }
  .haupt { flex: 1; min-width: 0; min-height: 0; overflow: auto; padding: 0; gap: 0; }
  .info { width: 280px; flex: none; overflow: auto; }
  /* schmal (Platz unter 700 px, etwa Fenster 900 px mit Zoom 1,5): Einzelheiten als eine Zeile unter der Fläche, die Listen darin entfallen (Zahlen bleiben) */
  .kurz { display: none; } .streifen { padding: var(--s-2) var(--s-3); gap: 0; } .titel { margin: 0; font-size: var(--fs-4); font-weight: 600; }
  .schmal .koerper { flex-direction: column; } .schmal .info { width: auto; flex: none; overflow: visible; }
  .schmal .dt { flex-direction: row; flex-wrap: wrap; align-items: center; column-gap: var(--s-3); } .schmal .dt h4, .schmal .dt .nl, .schmal .dt > p { display: none; } .schmal .kurz { display: inline; font-size: var(--fs-2); }
  .liste { list-style: none; margin: 0; padding: var(--s-1); }
  .hint { padding: var(--s-2) var(--s-3); }
  .it { min-width: max-content; display: flex; align-items: center; gap: var(--s-2); min-height: 28px; padding-right: var(--s-2); border-radius: var(--r-sm); cursor: default; white-space: nowrap; font-size: var(--fs-3); }
  .it:hover { background: var(--hover); } .it.gew { background: var(--accentbg); }
  .it:focus-visible { box-shadow: var(--focus); outline: none; }
  .wg { width: 14px; flex: none; display: inline-flex; color: var(--dim); } .wg.versteckt { visibility: hidden; }
  .st-sym { width: 12px; flex: none; text-align: center; font-size: var(--fs-1); color: var(--dim); }
  .nm { flex: 1; } .nm.inaktiv { color: var(--faint); } .nm.missing { color: var(--err); }
  .ord { color: var(--dim); } .nm.inaktiv .ord { color: var(--faint); }
  .zl { color: var(--dim); font-size: var(--fs-1); font-variant-numeric: tabular-nums; }
  .tag { padding: 0 var(--s-1); border-radius: var(--r-sm); border: 1px solid var(--line2); color: var(--dim); font-size: var(--fs-1); letter-spacing: .04em; margin-left: var(--s-1); white-space: nowrap; }
  .tag.start { color: var(--accent2); border-color: var(--accent); background: var(--accentbg); } .tag.prg { color: var(--text); } .tag.inc { border-style: dashed; }
  .tag.off { color: var(--faint); border-style: dotted; } .tag.medium { border-style: double; border-width: 3px; padding: 0 4px; } .tag.missing { color: var(--err); border-color: var(--err); border-style: dotted; }
  .tag.zyklus { color: var(--warn); border-color: var(--warn); border-style: dashed; }
  .gfl { position: relative; flex: 1; min-height: 160px; overflow: hidden; background: var(--canvas); border-radius: var(--r-card); cursor: grab; touch-action: none; }
  .gfl.zieht { cursor: grabbing; } .gfl:focus-visible { box-shadow: inset 0 0 0 2px var(--accent); }
  svg { display: block; }
  .kante { fill: none; stroke: var(--dim); stroke-width: 1.3; } .kante.hl { stroke: var(--accent2); stroke-width: 2.4; }
  .kante.zyk { stroke-dasharray: 6 4; stroke: var(--warn); } .kante.fehl { stroke-dasharray: 2 4; stroke: var(--err); }
  .pf { fill: var(--dim); } .pf.hl { fill: var(--accent2); } .pf.err { fill: var(--err); }
  .gk { cursor: pointer; } .gk rect { fill: var(--card); stroke: var(--line2); stroke-width: 1.2; }
  .gk.start rect { stroke: var(--accent); stroke-width: 2; fill: var(--accentbg); } .gk.prg rect { stroke: var(--dim); stroke-width: 1.6; }
  .gk.inc rect { stroke-dasharray: 5 3; } .gk.off rect { stroke-dasharray: 2 3; } .gk.medium rect { stroke-dasharray: 8 2 2 2; } .gk.missing rect { stroke: var(--err); stroke-dasharray: 2 3; }
  .gk.gew rect { stroke: var(--accent2); stroke-width: 3; } .gk:hover rect { fill: var(--hover); }
  .gk:focus-visible { outline: none; } .gk:focus-visible rect { stroke: var(--accent2); stroke-width: 3.5; }
  .gk text { font: 11px var(--font-mono); fill: var(--text); } .gk .gd { fill: var(--dim); } .gk.off text, .gk.off .gd { fill: var(--faint); } .gk.missing text, .gk.missing .gd { fill: var(--err); }
  .gk .sym { fill: var(--dim); }
  .zoom { position: absolute; right: var(--s-2); bottom: var(--s-2); display: flex; gap: var(--s-1); background: var(--card); border: 1px solid var(--line2); border-radius: var(--r-ctl); padding: var(--s-1); }
  .dt { display: flex; flex-direction: column; gap: var(--s-2); } .dn { word-break: break-all; font-size: var(--fs-3); } .dz { display: flex; align-items: center; gap: var(--s-1); flex-wrap: wrap; font-size: var(--fs-2); }
  h4 { margin: var(--s-1) 0 0; font-size: var(--fs-1); text-transform: uppercase; letter-spacing: .06em; color: var(--dim); font-weight: 600; }
  .nl { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--s-1); font-size: var(--fs-2); }
  .lk { background: none; border: 0; padding: 0; color: var(--accent2); cursor: pointer; text-align: left; font-size: var(--fs-2); word-break: break-all; } .lk:hover { text-decoration: underline; }
  .knoepfe { display: flex; gap: var(--s-2); }
  .fuss { font-size: var(--fs-1); display: flex; flex-wrap: wrap; gap: 0 var(--s-3); } .leg { white-space: nowrap; }
  .empty { max-width: 560px; margin: auto; text-align: center; display: flex; flex-direction: column; gap: var(--s-3); align-items: center; } .empty h3 { margin: 0; font-size: var(--fs-5); } .empty p { margin: 0; color: var(--dim); font-size: var(--fs-3); line-height: 1.45; }
  .ctx { position: fixed; z-index: 1000; min-width: 200px; padding: var(--s-1); background: var(--card); border: 1px solid var(--line2); border-radius: var(--r-ctl); box-shadow: var(--shadow); display: flex; flex-direction: column; }
  .ctx button { text-align: left; padding: var(--s-2); border: 0; border-radius: var(--r-sm); background: none; color: var(--text); font: inherit; font-size: var(--fs-3); cursor: pointer; }
  .ctx button.gesperrt { color: var(--faint); cursor: default; } .ctx button.gesperrt:hover { background: none; }
  .ctx button:hover, .ctx button:focus-visible { background: var(--hover); outline: none; }
</style>
