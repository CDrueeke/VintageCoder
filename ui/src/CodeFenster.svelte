<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  // Das Code-Fenster (dev#116, E3a): Text-Reiter in einem eigenen Fenster, ohne Navigation, Projektbaum und Ablage, mit schmaler Fußzeile. Es teilt sich die Dateien des
  // Projekts mit dem Hauptfenster; jede Textdatei gehört genau einem von beiden (`textfenster.svelte.ts`). Was nur das Hauptfenster kann (Ablage, Bauen,
  // Debugger, Medien-Editoren), wird dorthin gereicht.
  import { onMount } from "svelte";
  import TabBar from "./lib/components/TabBar.svelte";
  import CodeEditor from "./lib/components/CodeEditor.svelte";
  import EditorDialogs from "./lib/components/EditorDialogs.svelte";
  import Toasts from "./lib/components/Toasts.svelte";
  import Rueckfrage from "./lib/components/Rueckfrage.svelte";
  import DragGhost from "./lib/components/DragGhost.svelte";
  import { call, on, transportKind, CoreError, type HauptAuftrag, type OpenedProject } from "./lib/api";
  import { ed, initEditor, istAlsText, jumpTo, openFile, reiterAufnehmen, speichernBenannte, splitOn, type ReiterPaket } from "./lib/editor.svelte";
  import { istSpriteDatei, istZeichensatzDatei } from "./lib/sprite.svelte";
  import { istSongDatei } from "./lib/tracker.svelte";
  import { istBildschirmDatei } from "./lib/bildschirm.svelte";
  import { istKachelDatei } from "./lib/kachel.svelte";
  import { istPaletteDatei } from "./lib/palette.svelte";
  import { loadLanguage, t } from "./lib/i18n.svelte";
  import { meinFenster } from "./lib/fenster";
  import { fensterWirt } from "./lib/fensterwirt";
  import { runCommand } from "./lib/commands";
  import { hilfeWirt } from "./lib/hilfe.svelte";
  import { hilfeZuWort, reiterSprache } from "./lib/hilfe-haupt";
  import { counts, startLsp } from "./lib/lsp.svelte";
  import { bi } from "./lib/basicinfo.svelte";
  import { laedtNeu, learnLayout, matchesSpec, isMac, isWindows } from "./lib/keys";
  import { startKontext } from "./lib/kontext";
  import { farbenSetzen } from "./lib/syntaxfarben.svelte";
  import { fail, initPrefs, initZoom, themeAnwenden, ui, zoomAnwenden, type Theme } from "./lib/state.svelte";
  import { kontextFremd } from "./lib/kontextwache";
  import { aktivenUmziehen, alleAbgeben, CODE, spiegelStoppen, textfensterStarten } from "./lib/textfenster.svelte";

  interface Kontext { editorsOff?: string[]; projekt?: OpenedProject | null }
  let tauri = true;
  let bereit = $state(false);
  /** Es war schon ein Reiter da: erst dann schließt sich das Fenster, wenn der letzte geht (N3) */
  let hatteReiter = false;
  let schliesst = false;
  let breite = $state(900);
  let bau = $state<{ lauft: boolean; text: string }>({ lauft: false, text: "" });

  function kontextSetzen(k: Kontext | null | undefined): void {
    if (!k || kontextFremd(k, !!ui.project)) return;
    const neu = k.projekt?.root ?? null;
    // anderes Projekt: dieses Fenster gehört zum alten und schließt sich (der Kern räumt es beim Projektwechsel ohnehin ab)
    if (bereit && ui.project && neu !== ui.project.root) { void endgueltig(true); return; }
    ui.editorsOff = k.editorsOff ?? [];
    ui.project = k.projekt ? { ...k.projekt, readonly: false } : null;
  }
  function designSetzen(d: { theme?: string | null; zoom?: number | null; farben?: unknown } | null | undefined): void {
    if (!d) return;
    if (d.farben !== undefined) farbenSetzen(d.farben);
    if (d.theme === "system" || d.theme === "light" || d.theme === "dark" || d.theme === "contrast") themeAnwenden(d.theme as Theme);
    if (typeof d.zoom === "number") zoomAnwenden(d.zoom);
  }
  const anHaupt = (auftrag: HauptAuftrag): Promise<void> => call("fenster_an_haupt", { auftrag }).then(() => {}, fail);
  /** Fenster zu: `behalten` (Projektwechsel): die Dateien bleiben für dieses Projekt vermerkt */
  async function endgueltig(behalten = false): Promise<void> {
    if (schliesst) return; schliesst = true; spiegelStoppen();
    await call("fenster_zurueck", { art: "code", zeigen: false, behalten, endgueltig: true }).catch(fail);
  }
  /** Schließknopf des Fensters oder „Alle zurückholen“: erst alle Reiter ins Hauptfenster, dann zu (der Kern wartet darauf, siehe `text:abgeben`) */
  async function allesAbgeben(): Promise<void> { await alleAbgeben(); await endgueltig(); }

  // Medien öffnet das Hauptfenster in seinen Editoren (oder deren Fenstern); hier bleibt nur Text
  const MEDIUM = (rel: string): boolean => /\.(d64|d71|d81|atr)$/i.test(rel) || istZeichensatzDatei(rel) || istSongDatei(rel) || istBildschirmDatei(rel) || istKachelDatei(rel) || istPaletteDatei(rel) || istSpriteDatei(rel);
  Object.assign(fensterWirt, {
    anderswo: async (rel: string, alsText = false) => {
      if (alsText || istAlsText(rel) || !MEDIUM(rel)) return false;
      await anHaupt({ oeffnen: rel }); return true;
    },
    zurueck: () => void aktivenUmziehen(),
  });
  // F1: die Hilfe öffnet im eigenen, abdockbaren Hilfefenster (das Hauptfenster legt es bei Bedarf an und bleibt, wo es ist) mit dem Wort unter dem Cursor;
  // die Sprache des Reiters hier geht mit, denn das Hauptfenster kennt diesen Reiter nicht
  hilfeWirt.woanders = async (key, ohneFokus) => { await anHaupt({ hilfe: key ?? "", hilfeFenster: true, hilfeSprache: reiterSprache(), hilfeOhneFokus: !!ohneFokus, vorn: false }); return true; };

  /** Befehle, die hier selbst wirken (Gegenstück: `fensterbuch.rs`, `IM_FENSTER_CODE`) */
  const BAUEN = ["bauen", "bauen_aktiv", "starten", "starten_aktiv", "debuggen", "debuggen_aktiv"];
  const EIGENE = new Set(["speichern", "rueckgaengig", "wiederholen", "ausschneiden", "kopieren", "einfuegen", "alle_auswaehlen", "suchen", "ersetzen", "gehe_zu_zeile", "gehe_zu_definition",
    "haltepunkt_umschalten", "lesezeichen_umschalten", "naechstes_lesezeichen", "voriges_lesezeichen", "alles_falten", "alles_entfalten", "vervollstaendigen", "korrigieren", "hilfe_am_cursor", "hilfe",
    "zur_klammer", "leerzeichen_entfernen", "zeilen_sortieren", "kommentar_umschalten", "zeile_formatieren", "datei_formatieren", "zeilenende", "umbruch", "zyklen_anzeigen", "teilen",
    "reiter_andere_haelfte", "reiter_links", "reiter_rechts", "naechster_reiter", "voriger_reiter", "art_text", "art_asm", "art_basic", "neuer_reiter", "neue_notiz", "editor_schrift_groesser", "editor_schrift_kleiner",
    "naechstes_problem", "voriges_problem", "debug_hierher", "datei_schliessen", "md_umschalten", "md_fett", "md_kursiv", "md_code", "md_durchgestrichen", "md_link", "md_bild", "md_tiefer", "md_hoeher",
    "md_aufzaehlung", "md_nummerierung", "md_aufgaben", "md_zitat", "md_aufgabe", "md_tabelle", "md_ausrichten", "md_als", "register_uebernehmen"]);
  async function bauen(id: string): Promise<void> {
    // erst die eigenen Reiter sichern, dann baut das Hauptfenster (dort liegen Ausgabe und Meldungen und der Debugger)
    if (!(await speichernBenannte())) return;
    await anHaupt({ befehl: id, vorn: id.startsWith("debuggen") });
  }
  function hier(id: string): boolean {
    if (id === "fenster_herausloesen" || id === "fenster_einfuegen") { void aktivenUmziehen(); return true; }
    if (id === "hilfe") { void hilfeZuWort(); return true; }
    if (BAUEN.includes(id)) { void bauen(id); return true; }
    if (EIGENE.has(id)) { void runCommand(id); return true; }
    return false;
  }
  const zuletzt = new Map<string, number>();
  function einmal(id: string): boolean { const n = Date.now(); if (n - (zuletzt.get(id) ?? 0) < 150) return false; zuletzt.set(id, n); return true; }
  const ausfuehren = (id: string) => { if (einmal(id) && !hier(id)) void call("fenster_befehl", { id, von: meinFenster() }).catch(fail); };
  const ZWISCHENABLAGE = ["ausschneiden", "kopieren", "einfuegen", "alle_auswaehlen", "rueckgaengig", "wiederholen"];

  /** Windows und Linux haben hier keine Menüleiste: die Oberfläche führt die Kürzel selbst aus. Am Mac wirkt das Menü. */
  function keydown(e: KeyboardEvent): void {
    learnLayout(e);
    if (e.defaultPrevented) return;
    const mac = tauri && isMac;
    if ((e.metaKey || e.ctrlKey) && !e.altKey && (e.key === "+" || e.key === "=")) { e.preventDefault(); ausfuehren("zoom_plus"); return; }
    const el = e.target as HTMLElement | null;
    const feld = !!el?.matches?.("input, textarea, select, [contenteditable]");
    for (const c of ui.commands) {
      if (!c.keys || !matchesSpec(e, c.keys)) continue;
      if (isWindows && e.getModifierState("AltGraph")) return;   // AltGr ist für Windows Strg+Alt und muss tippbar bleiben
      if (feld && ZWISCHENABLAGE.includes(c.id)) return;    // gehört dem Textfeld
      if (el?.closest?.(".cm-editor") && ZWISCHENABLAGE.includes(c.id)) return;   // der Editor behandelt Zwischenablage und Rückgängig selbst
      if (mac && c.needs !== "none" && c.id !== "speichern") return;
      e.preventDefault();
      ausfuehren(c.id); return;
    }
    if (laedtNeu(e)) e.preventDefault();
  }

  // Letzter Reiter weg: das Fenster schließt sich selbst (N3)
  $effect(() => { if (ed.tabs.length > 0) hatteReiter = true; else if (hatteReiter && bereit && !schliesst) void endgueltig(); });

  // Fußzeile: Zeile und Spalte, Sprache, Zeilenende, Kodierung, Probleme, Build
  const tab = $derived(ed.tabs.find((x) => x.rel === ed.active));
  const probleme = $derived.by(() => { const c = counts(ed.active ? [ed.active] : []); return c.errors + c.warnings; });
  const dialekt = $derived(ed.active ? bi.byRel[ed.active]?.dialect?.name : undefined);
  const schmal = $derived(breite < 600);

  onMount(() => {
    const ro = new ResizeObserver(() => { breite = window.innerWidth; }); ro.observe(document.documentElement); breite = window.innerWidth;
    return () => ro.disconnect();
  });
  onMount(async () => {
    startKontext(); initPrefs(); initZoom(); initEditor();
    ui.mode = "code"; ui.extra = null;
    tauri = (await transportKind()) === "tauri";
    try {
      const info = await call("app_info");
      document.documentElement.dataset.platform = info.os === "macos" ? "mac" : info.os;
      await loadLanguage((await call("lang_get")).lang);
      ui.commands = await call("commands_table");
      try { const f = await call("features_get"); ui.features = { all: f.all, on: Object.fromEntries(f.studios.map((x) => [x.id, x.on])) }; } catch { /* alles an */ }
      await on("lang:changed", async (p) => { await loadLanguage((p as { lang: "de" | "en" | "xx" }).lang); try { ui.commands = await call("commands_table"); } catch { /* Tabelle bleibt */ } });
      await on("menu:cmd", (p) => { const { id, an } = p as { id: string; an?: string }; if (an === meinFenster() && einmal(id)) hier(id); });
      await on("fenster:kontext", (p) => kontextSetzen(p as Kontext));
      await on("fenster:design", (p) => designSetzen(p as { theme?: string; zoom?: number }));
      await on("fenster:baum", () => void import("./lib/editor.svelte").then((m) => m.reloadTree()));
      await on("text:abgeben", (p) => { if ((p as { an: string }).an === CODE) void allesAbgeben(); });
      await on("build:started", () => { bau = { lauft: true, text: t("bar-baut") }; });
      await on("build:done", (p) => {
        const ev = p as { ok: boolean; result?: { size?: number; diagnostics?: unknown[] } };
        bau = { lauft: false, text: ev.ok ? t("bar-gebaut", { size: ev.result?.size ?? 0 }) : t("bar-fehler", { n: Math.max(1, ev.result?.diagnostics?.length ?? 1) }) };
      });
      const r = await call("fenster_bereit", { art: "code" });
      kontextSetzen(r.kontext as Kontext | null); designSetzen(r.design as { theme?: string; zoom?: number } | null);
      await startLsp();
      await textfensterStarten(CODE);
      const s = (r.stand ?? {}) as { pakete?: { rel: string; paket: ReiterPaket }[]; oeffnen?: { rel: string; line?: number; col?: number }[] };
      for (const p of s.pakete ?? []) { const rel = reiterAufnehmen(p.paket); await call("text_uebernommen", { rel: p.rel, ok: rel !== null }).catch(() => {}); }
      for (const o of s.oeffnen ?? []) { await openFile(o.rel); if (o.line !== undefined && o.line !== null) await jumpTo(o.rel, o.line, o.col ?? 0); }
      bereit = true;
    } catch (e) { if (e instanceof CoreError && e.code === "keine-verbindung") return; fail(e); bereit = true; }
  });
</script>

<svelte:window onkeydown={keydown} />

<div class="app zusatz code-fenster" data-testid="code-fenster" data-art="code" data-bereit={bereit}>
  <div class="docs" data-tour="code.editor" class:split={splitOn()} class:stack={splitOn() && breite < 1000}>
    {#each splitOn() ? [0, 1] as const : [0] as const as g (g)}
      <div class="grp" class:second={g === 1} role="group" aria-label={splitOn() ? t(g === 0 ? "split-gruppe-links" : "split-gruppe-rechts") : t("split-gruppe-dokument")}>
        <TabBar group={g} zusatz />
        {#if ed.activeBy[g]}<CodeEditor group={g} />{:else}<div class="empty"><p style="max-width:380px">{t("code-fenster-leer")}</p></div>{/if}
      </div>
    {/each}
  </div>
  <!-- schmale Fußzeile (26 px, DESIGN.md 2): keine Knöpfe außer den Problemen -->
  <footer class="fuss" data-rahmen="fuss" aria-label={t("code-fuss-label")}>
    {#if tab}
      <span class="mono" data-fuss="cursor">{#if schmal}{t("code-fuss-kurz", { line: ed.cursor.line, col: ed.cursor.col })}{:else}{t("status-cursor", { line: ed.cursor.line, col: ed.cursor.col })}{#if ed.cursor.selected} · {t("status-selected", { n: ed.cursor.selected })}{/if}{/if}</span>
      <span data-fuss="sprache">{t(`status-lang-${tab.lang}`)}{#if dialekt && !schmal}{" · "}{dialekt}{/if}</span>
      {#if !schmal}<span data-fuss="eol">{tab.eol === "crlf" ? "CRLF" : "LF"}</span><span data-fuss="kodierung">UTF-8</span>{/if}
    {/if}
    <span class="sp"></span>
    <button type="button" class="fbtn" data-fuss="probleme" onclick={() => void anHaupt({ dock: "problems", vorn: true })}>{t("code-fuss-probleme", { n: probleme })}</button>
    {#if bau.text && !schmal}<span data-fuss="build">{bau.text}</span>{/if}
  </footer>
</div>
<EditorDialogs />
<Toasts />
<Rueckfrage />
<DragGhost />

<style>
  .code-fenster { min-width: 0; }
  .docs { flex: 1; min-height: 0; }
  .fuss { flex: 0 0 var(--h-fuss); height: var(--h-fuss); min-height: var(--h-fuss); max-height: var(--h-fuss); box-sizing: border-box; line-height: 1; display: flex; align-items: center; gap: 12px; padding: 0 var(--s-3); border-top: 1px solid var(--line); color: var(--dim); font-size: var(--fs-1); white-space: nowrap; overflow: hidden; }
  .fuss .sp { flex: 1; min-width: 0; }
  .fbtn { border: 0; background: none; color: inherit; font: inherit; padding: 0 var(--s-1); border-radius: var(--r-sm); cursor: pointer; }
  .fbtn:hover { background: var(--hover); color: var(--text); }
  .fbtn:focus-visible { box-shadow: var(--focus); outline: none; }
  :global(:root[data-platform="mac"]) .docs > .grp:first-child :global(.tbar) { padding-left: calc(78px / var(--zoom)); }
</style>
