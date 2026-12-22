<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  // Die Debug-Ansicht in ihrem eigenen Fenster (dev#116, E3c): dieselbe Ansicht wie im Hauptfenster, ohne Navigation und Projektbaum. Die Sitzung lebt im Kern und
  // endet nie, weil dieses Fenster zugeht; hier läuft nur die Abfrage und die Anzeige. Haltepunkte und Ausführungszeile führt der Kern (Marken aus E3a).
  // Was nur das Hauptfenster kann (Bauen, Starten, Projekt), wird dorthin gereicht, ohne es nach vorn zu holen.
  import { onMount } from "svelte";
  import DebugView from "./views/DebugView.svelte";
  import Toasts from "./lib/components/Toasts.svelte";
  import Rueckfrage from "./lib/components/Rueckfrage.svelte";
  import DragGhost from "./lib/components/DragGhost.svelte";
  import { call, on, transportKind, CoreError, type DebugKurz, type HauptAuftrag, type OpenedProject } from "./lib/api";
  import { loadLanguage, t } from "./lib/i18n.svelte";
  import { meinFenster } from "./lib/fenster";
  import { fensterWirt } from "./lib/fensterwirt";
  import { runCommand } from "./lib/commands";
  import { abfrageStarten, aktiv, standEreignis, standGeben, standNehmen, werteEreignis, werteLesen } from "./lib/debug.svelte";
  import { fremdeMarkenSetzen } from "./lib/editor.svelte";
  import { bau } from "./lib/bau.svelte";
  import { laedtNeu, learnLayout, matchesSpec, isMac, isWindows } from "./lib/keys";
  import { startKontext } from "./lib/kontext";
  import { farbenSetzen } from "./lib/syntaxfarben.svelte";
  import { fail, initPrefs, initZoom, themeAnwenden, ui, zoomAnwenden, type Theme } from "./lib/state.svelte";
  import { kontextFremd } from "./lib/kontextwache";

  interface Kontext { editorsOff?: string[]; projekt?: OpenedProject | null }
  let tauri = true;
  let bereit = $state(false);

  function kontextSetzen(k: Kontext | null | undefined): void {
    if (!k || kontextFremd(k, !!ui.project)) return;
    ui.editorsOff = k.editorsOff ?? [];
    ui.project = k.projekt ? { ...k.projekt, readonly: false } : null;
  }
  function designSetzen(d: { theme?: string | null; zoom?: number | null; farben?: unknown } | null | undefined): void {
    if (!d) return;
    if (d.farben !== undefined) farbenSetzen(d.farben);
    if (d.theme === "system" || d.theme === "light" || d.theme === "dark" || d.theme === "contrast") themeAnwenden(d.theme as Theme);
    if (typeof d.zoom === "number") zoomAnwenden(d.zoom);
  }
  const stand = () => ({ debug: standGeben() });
  /** Zurück ins Hauptfenster: die Sitzung läuft weiter, der Anzeigezustand reist mit */
  const insHaupt = (): Promise<void> => call("fenster_zurueck", { art: "debugger", stand: stand(), zeigen: true }).then(() => {}, fail);
  const anHaupt = (auftrag: HauptAuftrag): Promise<void> => call("fenster_an_haupt", { auftrag: { ...auftrag, vorn: false } }).then(() => {}, fail);
  Object.assign(fensterWirt, { zurueck: () => void insHaupt() });

  /** Befehle, die hier selbst wirken (Gegenstück: `fensterbuch.rs`, `IM_FENSTER_DEBUGGER`); Starten und Bauen gehören dem Hauptfenster */
  const SCHRITTE = ["debug_pause", "debug_ueber", "debug_hinein", "debug_raus", "debug_rueckblick", "debug_takte", "debug_rasterhalt"];
  const ANS_HAUPT = ["bauen", "bauen_aktiv", "starten", "starten_aktiv", "debuggen", "debuggen_aktiv"];
  const EIGENE = ["studio_vergroessern", "studio_verkleinern", "zoom_plus", "zoom_minus", "zoom_normal"];
  function hier(id: string): boolean {
    if (ANS_HAUPT.includes(id)) { void anHaupt({ befehl: id }); return true; }
    // ohne Sitzung gibt es hier nichts zu steuern: „Weiter“ startet sie, „Beenden“ hält den Emulator an (beides geschieht im Hauptfenster)
    if (id === "debug_weiter" || id === "starten_ende") { if (aktiv()) void runCommand(id); else void anHaupt({ befehl: id === "debug_weiter" ? "debuggen" : id }); return true; }
    if (SCHRITTE.includes(id) || EIGENE.includes(id)) { void runCommand(id); return true; }
    if (id === "datei_schliessen") { void call("fenster_schliessen", { art: "debugger" }).catch(fail); return true; }
    if (id === "fenster_herausloesen" || id === "fenster_einfuegen") { void insHaupt(); return true; }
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
      if (feld && ZWISCHENABLAGE.includes(c.id)) return;
      if (mac && c.needs !== "none") return;
      e.preventDefault();
      ausfuehren(c.id); return;
    }
    if (laedtNeu(e)) e.preventDefault();
  }

  // Anzeigezustand spiegeln: wird das Fenster geschlossen, nimmt das Hauptfenster ihn mit zurück
  let spiegel: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const s = stand();
    void JSON.stringify(s);
    if (!bereit) return;
    clearTimeout(spiegel); spiegel = setTimeout(() => void call("fenster_stand", { art: "debugger", stand: stand() }).catch(() => {}), 200);
  });

  onMount(async () => {
    startKontext(); initPrefs(); initZoom();
    ui.mode = "debug"; ui.extra = null;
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
      // Haltepunkte und Lesezeichen aller Dateien kommen vom Kern, egal in welchem Fenster sie stehen
      await on("text:marken", (p) => { const x = p as { rel: string; breakpoints?: number[]; bookmarks?: number[] }; fremdeMarkenSetzen(x.rel, { breakpoints: x.breakpoints ?? [], bookmarks: x.bookmarks ?? [] }); });
      await on("debug:stand", (p) => standEreignis(p as DebugKurz));
      await on("debug:werte", (p) => werteEreignis(p as Parameters<typeof werteEreignis>[0]));   // Schrittwerte gehören zur Sitzung, nicht zum Fenster
      // Bauen geschieht im Hauptfenster; hier nur der Zustand, den die Ansicht braucht (Start gesperrt während des Baus, Zielprogramm)
      await on("build:started", () => { bau.running = true; });
      await on("build:done", (p) => {
        bau.running = false; const ok = !!(p as { result?: { ok?: boolean } }).result?.ok;
        void call("build_info").then((i) => { bau.info = i; bau.last = { ok, rel: (p as { rel: string }).rel, at: Date.now(), info: i, errors: 0, warnings: 0 }; }, () => { bau.last = { ok, rel: (p as { rel: string }).rel, at: Date.now(), info: bau.info, errors: 0, warnings: 0 }; });
      });
      const r = await call("fenster_bereit", { art: "debugger" });
      kontextSetzen(r.kontext as Kontext | null); designSetzen(r.design as { theme?: string; zoom?: number } | null);
      standNehmen((r.stand as { debug?: Parameters<typeof standNehmen>[0] } | null)?.debug);
      try { const m = await call("text_marken_alle"); for (const [rel, v] of Object.entries(m)) fremdeMarkenSetzen(rel, v); } catch { /* weiter */ }
      try { bau.info = await call("build_info"); } catch { /* noch kein Bau */ }
      await werteLesen();
      await abfrageStarten();
      bereit = true;
    } catch (e) { if (e instanceof CoreError && e.code === "keine-verbindung") return; fail(e); bereit = true; }
  });
</script>

<svelte:window onkeydown={keydown} />

<div class="app zusatz" data-testid="debugger-fenster" data-bereit={bereit}>
  <main class="inhalt" aria-label={t("fenster-titel-debugger")}>
    {#if bereit}<DebugView />{/if}
  </main>
</div>
<Toasts />
<Rueckfrage />
<DragGhost />

<style>
  .inhalt { flex: 1; min-height: 0; min-width: 0; display: flex; flex-direction: column; }
</style>
