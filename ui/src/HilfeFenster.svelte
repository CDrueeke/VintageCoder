<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  // Die Hilfe in ihrem eigenen Fenster (dev#116): keine Hauptnavigation, kein Projektbaum. Sprache, Farbschema und Zoom folgen dem Hauptfenster.
  // Kürzel, die dem Hauptfenster gelten, reicht der Kern dorthin weiter; der Fensterknopf „Schließen“ liegt beim Kern (`zusatz.rs`).
  import { onMount, tick } from "svelte";
  import HelpView from "./views/HelpView.svelte";
  import Toasts from "./lib/components/Toasts.svelte";
  import { call, on, transportKind, CoreError } from "./lib/api";
  import { loadLanguage, t } from "./lib/i18n.svelte";
  import { meinFenster } from "./lib/fenster";
  import { hilfeLaden, hilfeStand, hilfeStandSetzen, hilfeWirt, hp, letztesThema, thema, type HilfeSprache } from "./lib/hilfe.svelte";
  import { laedtNeu, learnLayout, matchesSpec, isMac, isWindows } from "./lib/keys";
  import { startKontext } from "./lib/kontext";
  import { farbenSetzen } from "./lib/syntaxfarben.svelte";
  import { fail, initZoom, themeAnwenden, ui, zoomAnwenden, type Theme } from "./lib/state.svelte";
  import { kontextFremd } from "./lib/kontextwache";

  interface Kontext { target?: string; lang?: HilfeSprache; project?: boolean; editorsOff?: string[] }
  let kontext: Kontext = {};
  let tauri = true;
  let bereit = $state(false);
  hilfeWirt.ziel = () => kontext.target ?? "";
  hilfeWirt.sprache = () => kontext.lang ?? "asm";

  function kontextSetzen(k: Kontext | null | undefined): void { if (!k || kontextFremd(k, !!kontext.project)) return; kontext = k; ui.editorsOff = k.editorsOff ?? []; }
  function designSetzen(d: { theme?: string | null; zoom?: number | null; farben?: unknown } | null | undefined): void {
    if (!d) return;
    if (d.farben !== undefined) farbenSetzen(d.farben);
    if (d.theme === "system" || d.theme === "light" || d.theme === "dark" || d.theme === "contrast") themeAnwenden(d.theme as Theme);
    if (typeof d.zoom === "number") zoomAnwenden(d.zoom);
  }
  async function suchfeld(): Promise<void> { await tick(); const f = document.querySelector<HTMLInputElement>("[data-hp=suche]"); if (f) f.focus(); else document.querySelector<HTMLElement>("[data-hp=themen-knopf]")?.focus(); }
  const insHaupt = () => void call("fenster_zurueck", { art: "hilfe", stand: hilfeStand(), zeigen: true }).catch(fail);

  /** Befehle, die hier selbst wirken (Gegenstück: `fensterbuch.rs`, `IM_FENSTER`) */
  function hier(id: string): boolean {
    if (id === "hilfe" || id === "hilfe_reiter") { void suchfeld(); return true; }
    if (id === "datei_schliessen") { void call("fenster_schliessen", { art: "hilfe" }).catch(fail); return true; }
    if (id === "fenster_herausloesen" || id === "fenster_einfuegen") { insHaupt(); return true; }
    return false;
  }
  const zuletzt = new Map<string, number>();
  function einmal(id: string): boolean { const n = Date.now(); if (n - (zuletzt.get(id) ?? 0) < 150) return false; zuletzt.set(id, n); return true; }
  const anHaupt = (id: string) => void call("fenster_befehl", { id, von: meinFenster() }).catch(fail);
  const ausfuehren = (id: string) => { if (einmal(id) && !hier(id)) anHaupt(id); };
  const ZWISCHENABLAGE = ["ausschneiden", "kopieren", "einfuegen", "alle_auswaehlen", "rueckgaengig", "wiederholen"];

  /** Windows und Linux haben hier keine Menüleiste: die Oberfläche führt die Kürzel selbst aus. Am Mac wirkt das Menü. */
  function keydown(e: KeyboardEvent): void {
    learnLayout(e);
    if (e.defaultPrevented) return;
    const mac = tauri && isMac;
    if ((e.metaKey || e.ctrlKey) && !e.altKey && (e.key === "+" || e.key === "=")) { e.preventDefault(); ausfuehren("zoom_plus"); return; }
    for (const c of ui.commands) {
      if (!c.keys || !matchesSpec(e, c.keys)) continue;
      if (isWindows && e.getModifierState("AltGraph")) return;   // AltGr ist für Windows Strg+Alt und muss tippbar bleiben
      if (ZWISCHENABLAGE.includes(c.id)) return;    // gehört dem Textfeld
      if (mac && c.needs !== "none") return;
      e.preventDefault();
      if (c.needs === "editor" && c.id !== "datei_schliessen") return;
      if (c.needs === "project" && !kontext.project) return;
      ausfuehren(c.id); return;
    }
    if (laedtNeu(e)) e.preventDefault();
  }

  // Stand spiegeln: schließt jemand das Fenster, geht nichts verloren
  let spiegel: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const s = hilfeStand();
    void [s.doc, s.suche, s.rolle, s.verlauf.length];
    if (!bereit) return;
    clearTimeout(spiegel); spiegel = setTimeout(() => void call("fenster_stand", { art: "hilfe", stand: hilfeStand() }).catch(() => {}), 200);
  });

  onMount(async () => {
    startKontext(); initZoom();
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
      await on("fenster:hilfe", (p) => { const key = (p as { key?: string | null }).key; if (key) void thema(key); else void suchfeld(); });
      const r = await call("fenster_bereit", { art: "hilfe" });
      kontextSetzen(r.kontext as Kontext | null); designSetzen(r.design as { theme?: string; zoom?: number } | null);
      await hilfeStandSetzen(r.stand);
      if (!hp.themen.length) await hilfeLaden();
      if (!r.stand && !hp.doc) await letztesThema();   // nach einem Neustart gibt es keinen Stand aus dem Hauptfenster
      bereit = true;
    } catch (e) { if (e instanceof CoreError && e.code === "keine-verbindung") return; fail(e); }
  });
</script>

<svelte:window onkeydown={keydown} />

<div class="app" data-testid="hilfe-fenster" data-bereit={bereit}>
  <main class="inhalt" aria-label={t("view-title-hilfe")}>
    <HelpView fenster onzurueck={insHaupt}>
      {#snippet tour()}<button type="button" class="btn wrap tour" data-hp="tour" onclick={() => anHaupt("tour_start")}>{t("fenster-tour")}</button>{/snippet}
    </HelpView>
  </main>
</div>
<Toasts />

<style>
  .inhalt { flex: 1; min-height: 0; display: flex; flex-direction: column; }
  /* die Themenspalte ist eine Flex-Spalte mit mehr Inhalt als Platz: ohne dies staucht sie den umbrochenen Knopf auf seine Mindesthöhe (dev#130) */
  .tour { flex: none; }
</style>
