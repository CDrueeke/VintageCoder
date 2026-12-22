<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  // Eine Daten-Ansicht in ihrem eigenen Fenster (dev#116, E4): Hex, Speicher-Karte oder Register-Designer. Dieselbe Ansicht wie im Hauptfenster, ohne Navigation und
  // Projektbaum. Sie haben kein Dokument im Kern, nur Anzeigezustand (`ansichten.ts`): er zieht beim Herauslösen mit und kommt beim Schließen ins Hauptfenster zurück.
  // Was nur das Hauptfenster kann (Quelltext-Reiter, Projekt, Bauen), wird dorthin gereicht.
  import { onMount, type Component } from "svelte";
  import HexView from "./views/HexView.svelte";
  import SpeicherView from "./views/SpeicherView.svelte";
  import RegisterView from "./views/RegisterView.svelte";
  import Toasts from "./lib/components/Toasts.svelte";
  import Rueckfrage from "./lib/components/Rueckfrage.svelte";
  import DragGhost from "./lib/components/DragGhost.svelte";
  import Icon from "./lib/components/Icon.svelte";
  import { call, on, transportKind, CoreError, type AnsichtArt, type FensterAuftrag, type HauptAuftrag, type HauptFrage, type HauptFrageInhalt, type OpenedProject } from "./lib/api";
  import { loadLanguage, t } from "./lib/i18n.svelte";
  import { meinFenster } from "./lib/fenster";
  import { fensterWirt } from "./lib/fensterwirt";
  import { ansichtAnschluss } from "./lib/ansichten";
  import { hx, openHex, spk } from "./lib/daten.svelte";
  import { chipDef, merkeAktiveVon, regDef, rg, uebernehmenAus } from "./lib/register.svelte";
  import { bau } from "./lib/bau.svelte";
  import { runCommand } from "./lib/commands";
  import { laedtNeu, learnLayout, matchesSpec, isMac, isWindows } from "./lib/keys";
  import { startKontext } from "./lib/kontext";
  import { farbenSetzen } from "./lib/syntaxfarben.svelte";
  import { fail, initPrefs, initZoom, themeAnwenden, ui, zoomAnwenden, type Theme } from "./lib/state.svelte";
  import { kontextFremd } from "./lib/kontextwache";

  let { art }: { art: AnsichtArt } = $props();
  const ANSICHTEN = { hex: HexView, speicher: SpeicherView, register: RegisterView } as unknown as Record<AnsichtArt, Component>;
  const a = $derived(ansichtAnschluss(art));
  const Ansicht = $derived(ANSICHTEN[art]);
  interface Kontext { editorsOff?: string[]; projekt?: OpenedProject | null; quelltext?: { asm: string[]; basic: string[] }; aktiv?: { rel: string; lang: string } | null }
  let reiter = $state.raw({ asm: [] as string[], basic: [] as string[] });
  let tauri = true;
  let bereit = $state(false);
  let wurzel = "";

  /** Hat die Ansicht gerade ihren Rahmen? Ohne ihn (Leerzustand) trägt die Zeile oben den Rückweg und ist am Mac die Titelleiste */
  const hatRahmen = $derived(art === "hex" ? hx.page !== null : art === "speicher" ? !!spk.info?.built : !!ui.project && !!rg.info && rg.info.chips.length > 0 && !!chipDef() && !!regDef());

  function kontextSetzen(k: Kontext | null | undefined): void {
    if (!k || kontextFremd(k, !!ui.project)) return;
    ui.editorsOff = k.editorsOff ?? [];
    reiter = k.quelltext ?? { asm: [], basic: [] };
    ui.project = k.projekt ? { ...k.projekt, readonly: false } : null;
    if (art === "register") merkeAktiveVon(k.aktiv);
    // anderes Projekt (das Fenster blieb stehen, weil das neue Projekt es gemerkt hat): der letzte Build gehört zum alten
    if ((ui.project?.root ?? "") !== wurzel) { wurzel = ui.project?.root ?? ""; bau.info = null; void call("build_info").then((i) => { bau.info = i; }, () => {}); }
  }
  function designSetzen(d: { theme?: string | null; zoom?: number | null; farben?: unknown } | null | undefined): void {
    if (!d) return;
    if (d.farben !== undefined) farbenSetzen(d.farben);
    if (d.theme === "system" || d.theme === "light" || d.theme === "dark" || d.theme === "contrast") themeAnwenden(d.theme as Theme);
    if (typeof d.zoom === "number") zoomAnwenden(d.zoom);
  }
  const stand = () => a.geben() ?? {};
  const insHaupt = (): Promise<void> => call("fenster_zurueck", { art, stand: stand(), zeigen: true }).then(() => {}, fail);
  const anHaupt = (auftrag: HauptAuftrag): Promise<void> => call("fenster_an_haupt", { auftrag }).then(() => {}, fail);

  // Fragen an das Hauptfenster (Register-Designer): dort liegen die Quelltext-Reiter, die Schreibmarke und die Auswahl; die Dateien im Code-Fenster erreicht es über das andere Fenster
  let fragen = 0;
  const offen = new Map<number, (wert: unknown) => void>();
  function frage(f: HauptFrageInhalt): Promise<unknown> {
    const id = ++fragen;
    return new Promise((res) => { offen.set(id, res); void anHaupt({ frage: { ...f, id, von: art }, vorn: false }); setTimeout(() => { if (offen.delete(id)) res(null); }, 8000); });
  }
  // svelte-ignore state_referenced_locally — das Fenster wird für genau eine Art eingehängt, `art` ändert sich nie
  if (art === "register") {
    Object.assign(fensterWirt.codeDatei, {
      liste: (lang: "asm" | "basic") => (lang === "basic" ? reiter.basic : reiter.asm),
      text: async (rel: string) => (await frage({ was: "text", ziel: rel })) as string | null,
      einfuegen: async (rel: string, text: string, wo: "cursor" | "ende") => (wo === "cursor" ? ((await frage({ was: "cursor", ziel: rel, text })) as number | null) : (await frage({ was: "einfuegen", ziel: rel, text, amEnde: true })) === true),
      ersetzen: async (rel: string, line: number, from: number, alt: string, neu: string) => (await frage({ was: "ersetzen", ziel: rel, line, spalte: from, alt, text: neu })) === true,
    });
    Object.assign(fensterWirt, { quellAuswahl: async () => ((await frage({ was: "auswahl" })) as Awaited<ReturnType<typeof fensterWirt.quellAuswahl>> | null) ?? { auswahl: null, system: null } });
  }
  Object.assign(fensterWirt, { zurueck: () => void insHaupt() });

  /** Befehle, die hier selbst wirken (Gegenstück: `fensterbuch.rs`, `IM_FENSTER` und `IM_FENSTER_REGISTER`) */
  function hier(id: string): boolean {
    if (id === "register_uebernehmen" && art === "register") { void runCommand(id); return true; }
    if (id === "datei_schliessen") { void call("fenster_schliessen", { art }).catch(fail); return true; }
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
      if (feld && ZWISCHENABLAGE.includes(c.id)) return;    // gehört dem Textfeld
      if (mac && c.needs !== "none") return;
      e.preventDefault();
      ausfuehren(c.id); return;
    }
    if (laedtNeu(e)) e.preventDefault();
  }

  // Stand spiegeln: wird das Fenster geschlossen oder lädt es neu, weiß der Kern, was offen war (auch die Datei, die Hex zeigt, für das Wiederöffnen im Projekt)
  let spiegel: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const s = stand();
    void JSON.stringify(s);
    if (!bereit) return;
    clearTimeout(spiegel); spiegel = setTimeout(() => void call("fenster_stand", { art, stand: stand() }).catch(() => {}), 200);
  });

  async function auftrag(x: FensterAuftrag): Promise<void> {
    if (x.antwort) { const r = offen.get(x.antwort.id); offen.delete(x.antwort.id); r?.(x.antwort.wert); return; }
    if (art === "hex" && x.rel) await openHex(x.rel, x.off);
    else if (art === "register" && x.registerLesen) await uebernehmenAus(x.registerLesen);
  }

  onMount(async () => {
    startKontext(); initPrefs(); initZoom();
    ui.mode = "daten"; ui.sub.daten = art; ui.extra = null;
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
      // Speicher-Karte: folgt jedem Build; gebaut wird im Hauptfenster, hier nur der Zustand, den die Ansicht braucht
      await on("build:started", () => { bau.running = true; });
      await on("build:done", () => { bau.running = false; void call("build_info").then((i) => { bau.info = i; }, () => {}); });
      await on("fenster:auftrag", (p) => { const x = p as { art: AnsichtArt; auftrag: FensterAuftrag }; if (x.art === art) void auftrag(x.auftrag); });
      const r = await call("fenster_bereit", { art });
      kontextSetzen(r.kontext as Kontext | null); designSetzen(r.design as { theme?: string; zoom?: number } | null);
      try { bau.info = await call("build_info"); } catch { /* noch kein Build */ }
      await a.nehmen(r.stand);
      const au = (r.stand as { auftrag?: FensterAuftrag } | null)?.auftrag; if (au) await auftrag(au);
      bereit = true;
    } catch (e) { if (e instanceof CoreError && e.code === "keine-verbindung") return; fail(e); bereit = true; }
  });
</script>

<svelte:window onkeydown={keydown} />

<div class="app zusatz" data-testid="ansicht-fenster" data-art={art} data-bereit={bereit}>
  <!-- ohne Rahmen (Leerzustand) trägt diese Zeile den Rückweg (und ist am Mac die Titelleiste) -->
  {#if !hatRahmen}
    <div class="leerkopf" data-tauri-drag-region>
      <span data-tauri-drag-region>{t(`fenster-titel-${art}`)}</span>
      <button type="button" class="btn" data-rahmen="ins-haupt" onclick={() => void insHaupt()}><Icon name="popin" size={14} /> {t("cmd-fenster_einfuegen")}</button>
    </div>
  {/if}
  <main class="inhalt" aria-label={t(`fenster-titel-${art}`)}>
    {#if bereit}<Ansicht />{/if}
  </main>
</div>
<Toasts />
<Rueckfrage />
<DragGhost />

<style>
  .inhalt { flex: 1; min-height: 0; min-width: 0; display: flex; flex-direction: column; }
  .leerkopf { flex: none; height: var(--h-kopf); display: flex; align-items: center; justify-content: space-between; gap: var(--s-2); padding: 0 var(--s-3); border-bottom: 1px solid var(--line); font-weight: 600; }
  :global(:root[data-platform="mac"]) .leerkopf { padding-left: calc(78px / var(--zoom)); }
</style>
