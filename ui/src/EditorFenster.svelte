<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  // Ein Medien-Editor in seinem eigenen Fenster (dev#116): dieselbe Ansicht wie im Hauptfenster, ohne Navigation und Projektbaum. Das Dokument liegt
  // im Kern und gehört genau diesem Fenster. Was nur das Hauptfenster kann (Code, Export-Dialog, Bauen, fremde Dateien), wird dorthin gereicht.
  import { onMount, type Component } from "svelte";
  import SpriteView from "./views/SpriteView.svelte";
  import ZeichensatzView from "./views/ZeichensatzView.svelte";
  import KachelView from "./views/KachelView.svelte";
  import KartenView from "./views/KartenView.svelte";
  import BildschirmView from "./views/BildschirmView.svelte";
  import PaletteView from "./views/PaletteView.svelte";
  import TrackerView from "./views/TrackerView.svelte";
  import DiskView from "./views/DiskView.svelte";
  import { dateienAufsLaufwerk, dk } from "./lib/disk.svelte";
  import ExportDialog from "./lib/components/ExportDialog.svelte";
  import { quelltext } from "./lib/export.svelte";
  import Toasts from "./lib/components/Toasts.svelte";
  import Rueckfrage from "./lib/components/Rueckfrage.svelte";
  import DragGhost from "./lib/components/DragGhost.svelte";
  import Icon from "./lib/components/Icon.svelte";
  import { call, on, transportKind, CoreError, type EditorArt, type FensterAuftrag, type HauptAuftrag, type HauptFrage, type OpenedProject } from "./lib/api";
  import { loadLanguage, t } from "./lib/i18n.svelte";
  import { meinFenster } from "./lib/fenster";
  import { fensterWirt } from "./lib/fensterwirt";
  import { anschluss } from "./lib/editoren";
  import { runCommand } from "./lib/commands";
  import { laedtNeu, learnLayout, matchesSpec, isMac, isWindows } from "./lib/keys";
  import { startKontext } from "./lib/kontext";
  import { farbenSetzen } from "./lib/syntaxfarben.svelte";
  import { fail, initPrefs, initZoom, themeAnwenden, ui, zoomAnwenden, type Theme } from "./lib/state.svelte";
  import { kontextFremd } from "./lib/kontextwache";

  let { art }: { art: EditorArt } = $props();
  const ANSICHTEN = { sprites: SpriteView, zeichensatz: ZeichensatzView, kacheln: KachelView, karten: KartenView, bildschirm: BildschirmView, palette: PaletteView, tracker: TrackerView, disk: DiskView } as unknown as Record<EditorArt, Component>;
  const a = $derived(anschluss(art)!);
  const Ansicht = $derived(ANSICHTEN[art]);
  interface Kontext { editorsOff?: string[]; projekt?: OpenedProject | null; quelltext?: { asm: string[]; basic: string[] } }
  let reiter = $state.raw({ asm: [] as string[], basic: [] as string[] });
  let tauri = true;
  let bereit = $state(false);

  function kontextSetzen(k: Kontext | null | undefined): void {
    if (!k || kontextFremd(k, !!ui.project)) return;
    ui.editorsOff = k.editorsOff ?? [];
    reiter = k.quelltext ?? { asm: [], basic: [] };
    // die Kopie zum Schreibschutz gehört ins Hauptfenster: hier entscheidet der Kern beim Speichern
    ui.project = k.projekt ? { ...k.projekt, readonly: false } : null;
  }
  function designSetzen(d: { theme?: string | null; zoom?: number | null; farben?: unknown } | null | undefined): void {
    if (!d) return;
    if (d.farben !== undefined) farbenSetzen(d.farben);
    if (d.theme === "system" || d.theme === "light" || d.theme === "dark" || d.theme === "contrast") themeAnwenden(d.theme as Theme);
    if (typeof d.zoom === "number") zoomAnwenden(d.zoom);
  }
  const stand = () => (a.docId() === null ? {} : { docId: a.docId(), rel: a.offen()?.rel, ansicht: a.ansicht() });
  async function insHaupt(): Promise<void> {
    while (a.unterwegs()) await new Promise((r) => setTimeout(r, 20));
    await call("fenster_zurueck", { art, stand: stand(), zeigen: true }).catch(fail);
  }
  const anHaupt = (auftrag: HauptAuftrag): Promise<void> => call("fenster_an_haupt", { auftrag }).then(() => {}, fail);

  // Fragen an das Hauptfenster: dort liegen die Quelltext-Reiter, und dort wird gebaut
  let fragen = 0;
  const offen = new Map<number, (wert: unknown) => void>();
  function frage(f: Omit<HauptFrage, "id" | "von">): Promise<unknown> {
    const id = ++fragen;
    return new Promise((res) => { offen.set(id, res); void anHaupt({ frage: { ...f, id, von: art }, vorn: false }); setTimeout(() => { if (offen.delete(id)) res(null); }, 8000); });
  }
  Object.assign(quelltext, {
    reiter: (lang: "asm" | "basic") => (lang === "basic" ? reiter.basic : reiter.asm),
    text: async (rel: string) => (await frage({ was: "text", ziel: rel })) as string | null,
    einfuegen: async (rel: string, text: string, amEnde: boolean) => (await frage({ was: "einfuegen", ziel: rel, text, amEnde })) === true,
    starten: async (datei?: string) => { await frage({ was: "starten", ziel: datei }); },
  });
  Object.assign(fensterWirt, {
    // eine Datei eines anderen Editors öffnet das Hauptfenster (oder dessen eigenes Fenster)
    umleiten: async (fuer: EditorArt, ziel: { rel?: string }) => { if (fuer === art || !ziel.rel) return false; await anHaupt({ oeffnen: ziel.rel, art: fuer }); return true; },
    anderswo: async (rel: string, alsText = false) => { await anHaupt(alsText ? { alsText: rel } : { oeffnen: rel }); return true; },
    zurueck: () => void insHaupt(),
  });

  /** Befehle, die hier selbst wirken (Gegenstück: `fensterbuch.rs`, `IM_FENSTER` und `IM_FENSTER_EDITOR`) */
  const EIGENE = ["speichern", "rueckgaengig", "wiederholen", "ausschneiden", "kopieren", "einfuegen", "alle_auswaehlen", "exportieren", "png_laden",
    "studio_vergroessern", "studio_verkleinern", "studio_einpassen", "studio_raster", "studio_zwiebel"];
  const BAUEN = ["bauen", "bauen_aktiv", "starten", "starten_aktiv"];
  async function bauen(id: string): Promise<void> {
    // erst das eigene Dokument sichern, dann baut das Hauptfenster (dort liegen Ausgabe und Meldungen)
    if (a.offen()?.dirty && !(await a.speichern())) return;
    await anHaupt({ befehl: id, vorn: false });
  }
  function hier(id: string): boolean {
    if (EIGENE.includes(id)) { void runCommand(id); return true; }
    if (BAUEN.includes(id)) { void bauen(id); return true; }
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
      if (mac && c.needs !== "none" && c.id !== "speichern") return;
      e.preventDefault();
      ausfuehren(c.id); return;
    }
    if (laedtNeu(e)) e.preventDefault();
  }

  // Stand spiegeln: lädt das Fenster neu oder wird es geschlossen, weiß der Kern, was offen war
  let spiegel: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const s = stand();
    void JSON.stringify(s);
    if (!bereit) return;
    clearTimeout(spiegel); spiegel = setTimeout(() => void call("fenster_stand", { art, stand: stand() }).catch(() => {}), 200);
  });

  /** Nach dem Export-Dialog im Hauptfenster (oder einem Speichern von dort) die Ansicht nachführen */
  async function nachlesen(): Promise<void> {
    const id = a.docId(); if (id === null || a.unterwegs()) return;
    try { await a.uebernehmen(id); } catch { /* Ansicht bleibt */ }
  }
  async function auftrag(x: FensterAuftrag): Promise<void> {
    if (x.antwort) { const r = offen.get(x.antwort.id); offen.delete(x.antwort.id); r?.(x.antwort.wert); return; }
    if (x.befehl === "speichern") { await a.speichern(); return; }
    if (x.rel || x.path) await a.oeffnen(x);
  }

  onMount(async () => {
    startKontext(); initPrefs(); initZoom();
    ui.mode = a.mode; if (a.sub) ui.sub[a.mode] = a.sub; ui.extra = null;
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
      // Disk-Fenster: Dateien aus dem Dateimanager (Tauris natives Ablegen wirkt je Fenster)
      if (art === "disk" && (await transportKind()) === "tauri") {
        try {
          const { getCurrentWebview } = await import("@tauri-apps/api/webview");
          await getCurrentWebview().onDragDropEvent((e) => { const x = e.payload; dk.dateiUeber = x.type === "enter" || x.type === "over"; if (x.type === "drop") dateienAufsLaufwerk(x.paths); });
        } catch { /* ohne natives Ereignis bleibt „Dateien hinzufügen …“ */ }
      }
      await on("fenster:auftrag", (p) => { const x = p as { art: EditorArt; auftrag: FensterAuftrag }; if (x.art === art) void auftrag(x.auftrag); });
      await on("doc:umzug", (p) => { const id = a.docId(); if (id !== null && (p as number[]).includes(id)) void nachlesen(); });   // Datei im Baum umbenannt oder verschoben (dev#123)
      await on("fenster:dokument", (p) => { const x = p as { docId: number; weg: boolean }; if (x.docId !== a.docId()) return; if (x.weg) a.abgeben(); else void nachlesen(); });
      const r = await call("fenster_bereit", { art });
      kontextSetzen(r.kontext as Kontext | null); designSetzen(r.design as { theme?: string; zoom?: number } | null);
      const s = (r.stand ?? {}) as { rel?: string; path?: string; ansicht?: Record<string, unknown>; auftrag?: FensterAuftrag };
      if (r.doc !== null) { await a.uebernehmen(r.doc); a.ansichtSetzen(s.ansicht ?? {}); }
      else if (s.rel || s.path) await a.oeffnen(s);
      if (s.auftrag) await auftrag(s.auftrag);
      bereit = true;
    } catch (e) { if (e instanceof CoreError && e.code === "keine-verbindung") return; fail(e); bereit = true; }
  });
</script>

<svelte:window onkeydown={keydown} onfocus={() => void nachlesen()} />

<div class="app zusatz" data-testid="editor-fenster" data-art={art} data-bereit={bereit}>
  <!-- ohne offene Datei gibt es keinen Rahmen: dann trägt diese Zeile den Rückweg (und ist am Mac die Titelleiste) -->
  {#if !a.offen()}
    <div class="leerkopf" data-tauri-drag-region>
      <span data-tauri-drag-region>{t(`fenster-titel-${art}`)}</span>
      <button type="button" class="btn" data-rahmen="ins-haupt" onclick={() => void insHaupt()}><Icon name="popin" size={14} /> {t("cmd-fenster_einfuegen")}</button>
    </div>
  {/if}
  <main class="inhalt" aria-label={t(`fenster-titel-${art}`)}>
    {#if bereit}<Ansicht />{/if}
  </main>
</div>
<ExportDialog />
<Toasts />
<Rueckfrage />
<DragGhost />

<style>
  .inhalt { flex: 1; min-height: 0; min-width: 0; display: flex; flex-direction: column; }
  .leerkopf { flex: none; height: var(--h-kopf); display: flex; align-items: center; justify-content: space-between; gap: var(--s-2); padding: 0 var(--s-3); border-bottom: 1px solid var(--line); font-weight: 600; }
  :global(:root[data-platform="mac"]) .leerkopf { padding-left: calc(78px / var(--zoom)); }
</style>
