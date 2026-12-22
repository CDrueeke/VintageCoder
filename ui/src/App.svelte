<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { fragen } from "./lib/rueckfrage.svelte";
  import { onMount, tick, untrack } from "svelte";
  import { t, currentLang } from "./lib/i18n.svelte";
  import { MODES, type Mode } from "./lib/nav";
  import { runCommand } from "./lib/commands";
  import { init, openProject, openBeispiel, setMode, setSub, setLanguage, setTheme, toggleTheme, resolvedTheme, ui, visibleModes, visibleSubs, featureOn, setZoom } from "./lib/state.svelte";
  import { call, on, transportKind, type FensterArt } from "./lib/api";
  import CopyDialog from "./lib/components/CopyDialog.svelte";
  import ExportPaketDialog from "./lib/components/ExportPaketDialog.svelte";
  import ImportPaketDialog from "./lib/components/ImportPaketDialog.svelte";
  import NewProjectDialog from "./lib/components/NewProjectDialog.svelte";
  import Splitter from "./lib/components/Splitter.svelte";
  import TourKarte from "./lib/components/TourKarte.svelte";
  import { hinweisSichtbar, ladeStand, tour, tourStarten } from "./lib/tour/tour.svelte";
  import { dockSetzen, lay, overlay, setSize, show, stacked, startLayout, watchWidth } from "./lib/layout.svelte";
  import { SIZES } from "./lib/layout";
  import { checkScratch, restoreSession, sess, startSitzung, flushSession } from "./lib/sitzung.svelte";
  import { startKontext } from "./lib/kontext";
  import { td, todoLaden, startTodo } from "./lib/todo.svelte";
  import { farbenLaden } from "./lib/syntaxfarben.svelte";
  import { checkExternal, confirmLeave, diagEditor, ed, setBefehlshilfe, splitOn, ungespeichert, initEditor, deleteFile, renameFile, renameDir, moveInto, treeUndo, oeffneExtern, openFile, resetEditor, startSprachdienste, markierungenLaden, findNode, oeffneAusBaum, setDebugZeile } from "./lib/editor.svelte";
  import { dropTarget } from "./lib/dnd.svelte";
  import { openHex } from "./lib/daten.svelte";
  import { comboParts, isMac, isWindows, laedtNeu, learnLayout, matchesSpec, winTaste } from "./lib/keys";
  import CommandPalette from "./lib/components/CommandPalette.svelte";
  import CodeEditor from "./lib/components/CodeEditor.svelte";
  import { bau, buildRun, loadTargets, runStop, setTarget } from "./lib/bau.svelte";
  import { kop } from "./lib/kopieren.svelte";
  import MachinePanel from "./lib/components/MachinePanel.svelte";
  import MemStrip from "./lib/components/MemStrip.svelte";
  import Dock from "./lib/components/Dock.svelte";
  import { counts } from "./lib/lsp.svelte";
  import EditorDialogs from "./lib/components/EditorDialogs.svelte";
  import { bi } from "./lib/basicinfo.svelte";
  import ProjectTree from "./lib/components/ProjectTree.svelte";
  import TabBar from "./lib/components/TabBar.svelte";
  import CodeLeer from "./lib/components/CodeLeer.svelte";
  import { sicherungPruefen, textfensterStarten, tf } from "./lib/textfenster.svelte";
  import TurboBanner from "./lib/components/TurboBanner.svelte";
  import TurboDialog from "./lib/components/TurboDialog.svelte";
  import ProjektView from "./views/ProjektView.svelte";
  import { checkSource, dlg, loadTurbo, startTurbo, statusText as turboStatus, tb } from "./lib/turbo.svelte";
  import Icon from "./lib/components/Icon.svelte";
  import Kbd from "./lib/components/Kbd.svelte";
  import Laufgruppe from "./lib/components/Laufgruppe.svelte";
  import { KOPF_SCHRITTE } from "./lib/lauf";
  import { aktiv as debugSitzung } from "./lib/debug.svelte";
  import Menu from "./lib/components/Menu.svelte";
  import { cssFaktor } from "./lib/popuppos";
  import Segment from "./lib/components/Segment.svelte";
  import Rueckfrage from "./lib/components/Rueckfrage.svelte";
  import Splash from "./lib/components/Splash.svelte";
  import Toasts from "./lib/components/Toasts.svelte";
  import DragGhost from "./lib/components/DragGhost.svelte";
  import DropLayer from "./lib/components/DropLayer.svelte";
  import { handleDrop, sperreDateiDrop, startDrop, startPfade } from "./lib/ablegen.svelte";
  import Tooltip from "./lib/components/Tooltip.svelte";
  import { pfadPassend } from "./lib/pfadkurz";
  import { hinweis } from "./lib/tip";
  import GalleryView from "./views/GalleryView.svelte";
  import MeasureView from "./views/MeasureView.svelte";
  import PlaceholderView from "./views/PlaceholderView.svelte";
  import StartView from "./views/StartView.svelte";
  import DiskView from "./views/DiskView.svelte";
  import SpriteView from "./views/SpriteView.svelte";
  import ZeichensatzView from "./views/ZeichensatzView.svelte";
  import PaletteView from "./views/PaletteView.svelte";
  import KachelView from "./views/KachelView.svelte";
  import KartenView from "./views/KartenView.svelte";
  import { kt } from "./lib/karten.svelte";
  import BildschirmView from "./views/BildschirmView.svelte";
  import TrackerView from "./views/TrackerView.svelte";
  import DebugView from "./views/DebugView.svelte";
  import HexView from "./views/HexView.svelte";
  import SettingsView from "./views/SettingsView.svelte";
  import WizardView from "./views/WizardView.svelte";
  import HelpView from "./views/HelpView.svelte";
  import FeedbackDialog from "./lib/components/FeedbackDialog.svelte";
  import ZahlenDialog from "./lib/components/ZahlenDialog.svelte";
  import HexDialog from "./lib/components/HexDialog.svelte";
  import ZeichensatzDialog from "./lib/components/ZeichensatzDialog.svelte";
  import WillkommenDialog from "./lib/components/WillkommenDialog.svelte";
  import SpeicherView from "./views/SpeicherView.svelte";
  import RegisterView from "./views/RegisterView.svelte";
  import { rg } from "./lib/register.svelte";
  import { beobachtenSetzen, dbg, debugTest, kurzText } from "./lib/debug.svelte";
  import { md } from "./lib/markdown.svelte";
  import { hx, spk } from "./lib/daten.svelte";
  import { cfg, einstellungenOeffnen, inf, ri, rm, updateAutoStart } from "./lib/settings.svelte";
  import { wizAutoStart, wizNachPaket, wizStarten, wz } from "./lib/wiz.svelte";
  import { imp } from "./lib/paket.svelte";
  $effect(() => { if (wz.spaeter && !imp.open) wizNachPaket(); });
  import { hp } from "./lib/hilfe.svelte";
  import TourKasten from "./lib/components/TourKasten.svelte";
  import { HAUPT } from "./lib/fenster";
  import { ansichtArt, editorenAusraeumen, editorenEinsammeln, editorenNachProjekt, fensterName, fensterZeigen, geloest, herausloesen, kontextMelden, startFenster, zf, zurueckholen } from "./lib/fenster-haupt.svelte";
  import Geloest from "./lib/components/Geloest.svelte";
  import { tk } from "./lib/tracker.svelte";
  import { bs } from "./lib/bildschirm.svelte";
  import { pal } from "./lib/palette.svelte";
  import { kc } from "./lib/kachel.svelte";
  import { sp } from "./lib/sprite.svelte";
  import ExportDialog from "./lib/components/ExportDialog.svelte";
  import { dk } from "./lib/disk.svelte";

  let tauri = $state(true);
  let treeOpen = $state<Record<string, boolean>>({});
  const navValue = $derived(ui.extra === "settings" ? "" : ui.mode === "code" && !ui.project ? "start" : ui.mode);
  /** Hauptnavigation: Start, dann die Bereiche. Der aktive Bereich mit Unterseiten (Projekt, Grafik, Daten) zeigt seine Unterseite und öffnet beim Klick ein Menü; auf den Einstellungen der App ist keiner aktiv (Kopfzeile Variante A) */
  const navItems = $derived.by(() => {
    return [
      { id: "start", label: t("nav-main-start"), icon: "home" },
      ...visibleModes().map((m) => {
        const subs = ui.extra === null && m.id === navValue ? visibleSubs(m.id) : [];
        const cur = subs.find((s) => s.id === ui.sub[m.id]) ?? subs[0];
        if (!cur) return { id: m.id, label: t(m.label), icon: m.icon };
        return { id: m.id, label: t(m.label), icon: m.icon, sub: t(cur.label), btnLabel: `${t(m.label)}, ${t(cur.label)}`, tip: t("nav-sub-label"),
          menu: subs.map((s) => ({ id: s.id, label: t(s.label), checked: s.id === cur.id })), onmenu: (id: string) => setSub(m.id, id) };
      }),
    ];
  });
  const paletteKeys = $derived(comboParts({ code: "KeyK", cmd: true, shift: false, alt: false }, { ctrl: t("key-ctrl"), shift: t("key-shift"), alt: "Alt" }));
  const langItems = $derived([
    { id: "auto", label: t("lang-choice-auto"), checked: ui.choice === "auto" && currentLang() !== "xx" },
    { id: "de", label: "Deutsch", checked: ui.choice === "de" && currentLang() === "de" },
    { id: "en", label: "English", checked: ui.choice === "en" && currentLang() === "en" },
    // Pseudo-Sprache nur in Entwicklung und Tests (Vite-Dev-Server), nie im ausgelieferten Build
    ...(import.meta.env.DEV ? [{ id: "xx", label: t("lang-choice-pseudo"), checked: currentLang() === "xx" }] : []),
  ]);
  const themeItems = $derived([
    { id: "system", label: t("theme-system"), checked: ui.theme === "system" },
    { id: "light", label: t("theme-light"), checked: ui.theme === "light" },
    { id: "dark", label: t("theme-dark"), checked: ui.theme === "dark" },
  ]);

  // Projektwechsel: offene Reiter gehören zum alten Projekt
  let lastRoot: string | null = null;
  $effect(() => { if (ui.project?.root) untrack(() => void loadTargets()); });   // Startziel in der Kopfzeile schon beim Öffnen zeigen, nicht erst beim Start oder beim Öffnen des Menüs
  $effect(() => { void ui.project?.root; void ui.project?.tree; untrack(() => void todoLaden()); });   // ToDo-Liste: beim Öffnen und wenn sich der Baum ändert
  $effect(() => { const r = ui.project?.root ?? null; if (r !== lastRoot) { const vorher = lastRoot; lastRoot = r; resetEditor(); if (r) void restoreSession(r).then(() => sicherungPruefen()); else sess.ready = false; void loadTurbo(); untrack(() => void fensterProjekt(vorher, r)); } });
  /** Editorfenster beim Projektwechsel: die alten räumen, die zum Projekt gemerkten öffnen (dev#116) */
  let fensterDa = false;
  async function fensterProjekt(vorher: string | null, r: string | null): Promise<void> { const bleiben = vorher ? await editorenAusraeumen() : []; if (r && fensterDa) await editorenNachProjekt(r, bleiben); }
  $effect(() => { if (tour.aktiv) untrack(() => void editorenEinsammeln()); });
  const artHier = $derived(ansichtArt());
  // Die Zusatzfenster brauchen Zielsystem, Sprache des Reiters, die abgeschalteten Editoren und das Projekt samt Baum (dev#116)
  $effect(() => { void [ui.project?.systems.join(), ui.project?.tree, ed.active, ed.tabs.map((x) => `${x.rel}:${x.lang}:${x.scratch ? 1 : 0}`).join("|"), tf.fremd.join("|"), ui.editorsOff.join()]; if (ui.ready) untrack(() => kontextMelden()); });
  const fensterItems = $derived(zf.offen.flatMap((a) => [{ id: `zeigen:${a}`, label: t("fenster-zeigen", { name: fensterName(a) }) }, { id: `holen:${a}`, label: t("fenster-holen", { name: fensterName(a) }) }]));
  function fensterWahl(id: string): void { const [was, a] = id.split(":") as [string, FensterArt]; void (was === "zeigen" ? fensterZeigen(a) : zurueckholen(a)); }
  // Menüeinträge je nach Lage (Projekt offen, Editor aktiv) ein- oder ausschalten
  const spriteOn = $derived(ui.mode === "grafik" && (ui.sub.grafik === "sprites" || ui.sub.grafik === "zeichensatz") && sp.view !== null);
  /** Ein Dokument-Editor (Sprite, Zeichensatz, Tiles, Maps, Bildschirm, Palette, Tracker, Disk) ist offen und sichtbar: dann gelten Rückgängig, Speichern & Co. des Menüs (sonst sind sie gesperrt und das Kürzel erreicht den Editor nicht) */
  const docOn = $derived(spriteOn || (ui.mode === "grafik" && ((ui.sub.grafik === "kacheln" && kc.view !== null) || (ui.sub.grafik === "karten" && kt.view !== null) || (ui.sub.grafik === "bildschirm" && bs.view !== null) || (ui.sub.grafik === "palette" && pal.view !== null))) || (ui.mode === "musik" && tk.view !== null) || (ui.mode === "daten" && ui.sub.daten === "disk" && dk.view !== null));
  const editorActive = $derived(ui.mode === "code" && ui.extra === null && ed.active !== null);
  $effect(() => { const p = !!ui.project, e = editorActive; void docOn; const tu = !!tb.state?.turbo, bsp = !!ui.project?.beispiel; if (ui.ready) call("menu_context", { project: p, editor: e || docOn, turbo: tu, beispiel: bsp, editorsOff: $state.snapshot(ui.editorsOff) }).catch(() => {}); });

  // Schaltet das Projekt den Editor ab, in dem man gerade ist, geht es zurück zum Code; eine zweite Reihe springt auf ihren ersten sichtbaren Eintrag
  $effect(() => {
    void ui.editorsOff; if (!ui.project) return;
    if (ui.mode !== "code" && !visibleModes().some((m) => m.id === ui.mode)) { setMode("code"); return; }
    const s = visibleSubs(ui.mode); if (s.length && !s.some((x) => x.id === ui.sub[ui.mode])) ui.sub[ui.mode] = s[0]!.id;
  });

  /** Ziehen mit gedrückter Maustaste auf leerer Fläche startet im WebKit eine „Auswahl“ und scrollt dabei überlaufende Bereiche (Disk-Editor) von selbst: dort Standardverhalten abstellen.
   *  Eingabefelder, Editor, Knöpfe, ziehbare Elemente und Bildlaufleisten bleiben unberührt (Ziehen aus dem Finder und Zeilen-Umordnen laufen über eigene Wege). */
  function mausKeinAutoscroll(e: MouseEvent) {
    if (e.button !== 0 || e.defaultPrevented) return; const el = e.target as HTMLElement | null; if (!el?.closest) return;
    if (el.closest('input,textarea,select,option,button,a,label,summary,[contenteditable],[draggable="true"],.cm-editor,[data-drag],[data-allow-select]')) return;
    if ((el.clientWidth && e.offsetX >= el.clientWidth && el.offsetWidth > el.clientWidth) || (el.clientHeight && e.offsetY >= el.clientHeight && el.offsetHeight > el.clientHeight)) return;   // Bildlaufleiste
    e.preventDefault(); (el.closest('[tabindex]') as HTMLElement | null)?.focus({ preventScroll: true });   // Fokus wie bei einem normalen Klick (Tastenkürzel auf der Karte, Listen)
  }
  onMount(async () => {
    await init(); initEditor(); startLayout(); startSitzung(); startKontext(); void startTurbo(); void ladeStand(); void startSprachdienste(); void startTodo(); void farbenLaden(); void checkScratch(); setTimeout(() => void updateAutoStart(), 4000); setTimeout(() => void wizAutoStart(), 800);
    await on("menu:cmd", (p) => { const { id, an } = p as { id: string; an?: string }; if ((!an || an === HAUPT) && once(id)) void runCommand(id); });
    await startFenster(); await textfensterStarten("main"); fensterDa = true; if (ui.project) void editorenNachProjekt(ui.project.root);
    const kind = await transportKind();
    if (import.meta.env.VITE_SELFTEST) { const { selftest } = await import("./lib/selftest"); void selftest(); }
    tauri = kind === "tauri"; void startDrop(kind); sperreDateiDrop(); await on("app:oeffnen", () => void startPfade(kind)); void startPfade(kind);
    try { if (localStorage.getItem("vcDiag") === "1") (window as unknown as Record<string, unknown>).__vcDiag = diagEditor; } catch { /* ohne Speicher */ }   // Diagnose im echten Fenster: localStorage.vcDiag = "1", neu laden, dann window.__vcDiag()
    // Fenster schließen mit ungespeicherten Änderungen: erst nachfragen
    if (tauri) { const { getCurrentWindow } = await import("@tauri-apps/api/window"); const w = getCurrentWindow(); await w.onCloseRequested(async (e) => { await flushSession(); if ((await ungespeichert()) && !ui.project?.uebung) { e.preventDefault(); if (await confirmLeave()) await w.destroy(); } }); }
    // Nur mit Prüfbrücke: Steuerung für Bildaufnahmen und Playwright (im Auslieferungsbau gibt es keine Brücke)
    if (import.meta.env.DEV && kind === "bridge") (window as unknown as Record<string, unknown>).__vc = { call, ui, ed, rg, dk, sp, lay, runCommand, openProject, openBeispiel, setZoom, pal, kc, bs, tk, dbg, hx, spk, cfg, inf, wz, hp, setTheme, setLanguage, openFile, handleDrop, tb, dlg, checkSource, debugTest, deleteFile, renameFile, renameDir, moveInto, treeUndo, oeffneExtern, md, markierungenLaden, rm, ri, kt, beobachtenSetzen, bau, setBefehlshilfe, buildRun, kop, setDebugZeile, tour };
  });

  // Ohne natives Menü (Browser mit Prüfbrücke) übernimmt die Oberfläche die Kürzel der Befehlstabelle selbst
  // Kürzel können als Menüereignis und als Tastenereignis ankommen (oder nur als Tastenereignis): derselbe Befehl läuft innerhalb von 150 ms nur einmal
  const lastRun = new Map<string, number>();
  function once(id: string): boolean { const n = Date.now(); if (n - (lastRun.get(id) ?? 0) < 150) return false; lastRun.set(id, n); return true; }
  function keydown(e: KeyboardEvent) {
    learnLayout(e);
    const win = tauri && isWindows;
    if (e.defaultPrevented) return;   // schon vom Editor behandelt (sonst doppelt)
    // Zoom größer auch mit „+“ und „=“ (auf der deutschen Tastatur ist „+“ eine eigene Taste, deren Code nicht der des Menükürzels ist)
    if ((e.metaKey || e.ctrlKey) && !e.altKey && (e.key === "+" || e.key === "=")) { e.preventDefault(); if (once("zoom_plus")) void runCommand("zoom_plus"); return; }
    for (const c of ui.commands) {
      if (!c.keys || !matchesSpec(e, c.keys) || !featureOn(c.editor ?? undefined)) continue;
      if (win) {
        if (e.getModifierState("AltGraph")) return;   // AltGr ist für Windows Strg+Alt: „{“, „}“ und Co. müssen tippbar bleiben
        const el = e.target as HTMLElement | null; const feld = !!el?.matches?.("input, textarea, select, [contenteditable]") && !el.closest(".cm-editor");
        // Speichern auch aus anderen Bereichen, solange eine Datei offen ist (wie bisher)
        const mitEditor = c.id === "speichern" || c.id === "alle_speichern" ? ed.active !== null || docOn : editorActive || docOn;
        const w = winTaste(c, { project: !!ui.project, editor: mitEditor, turbo: !!tb.state?.turbo }, feld);
        if (w === "webview") return;
        e.preventDefault(); if (w === "ausfuehren" && once(c.id)) void runCommand(c.id); return;
      }
      // Im echten Fenster gehören Kürzel dem nativen Menü; als Rückfall laufen nur Befehle, die immer erlaubt sind (das Menü sperrt die anderen je nach Lage)
      if (tauri && c.needs !== "none") {
        // Speichern ist wiederholbar ohne Schaden: es läuft auch von hier, falls das native Menü die Taste nicht auslöst (unter Windows nicht jeder Weg zum Menü funktioniert) oder „Speichern“ dort gesperrt steht
        const lage = c.needs === "project" ? !!ui.project : ed.active !== null || docOn;
        if ((c.id === "speichern" || c.id === "alle_speichern") && lage) { e.preventDefault(); if (once(c.id)) void runCommand(c.id); }
        return;
      }
      e.preventDefault(); if (once(c.id)) void runCommand(c.id); return;
    }
    if (win && laedtNeu(e)) e.preventDefault();
  }
  void call; void toggleTheme; void resolvedTheme; void isMac;

  /** Zähler der Statuszeile für die Datei im Reiter: Fehler und Warnungen, dazu Hinweise (Schweregrad 3, z. B. Namen, die nur im Kontext einer einbindenden Datei gelten) */
  function problemText(): string {
    const c = counts(ed.active ? [ed.active] : []); const all = counts(); const others = all.errors + all.warnings + all.hints - (c.errors + c.warnings + c.hints);
    const h = c.hints > 0 ? t("status-hinweise", { h: c.hints }) : ""; const rest = others > 0 ? ` · ${t("status-andere-dateien", { n: others })}` : "";   // Die Zeile gilt der Datei im Reiter; Meldungen anderer Dateien (auch Hinweise) nennt sie ehrlich dazu
    if (c.errors + c.warnings === 0) return (h || t("status-problems", { e: 0, w: 0 })) + rest;
    return t("status-problems", { e: c.errors, w: c.warnings }) + (h ? ` · ${h}` : "") + rest;
  }

  const zielItems = $derived((bau.targets?.targets ?? []).map((z) => ({ id: z.id, label: z.name, checked: z.id === bau.targets?.current, zusatz: z.debug ? undefined : t("bar-ziel-ohne-debug") })));

  /** Hauptnavigation als ein Menü (ab Stufe 6, DESIGN.md 3 und 14): Bereiche, darunter die Unterseiten des aktuellen Bereichs */
  const navAktuell = $derived(navItems.find((i) => i.id === navValue));
  const navMenuItems = $derived([
    ...navItems.map((i) => ({ id: `bereich:${i.id}`, label: i.label, checked: i.id === navValue, group: t("nav-main-label") })),
    ...(navAktuell && "menu" in navAktuell && navAktuell.menu ? navAktuell.menu.map((s) => ({ ...s, id: `seite:${s.id}`, group: navAktuell.label })) : []),
  ]);
  function navWahl(id: string): void {
    const wert = id.slice(id.indexOf(":") + 1);
    if (id.startsWith("seite:")) setSub(navValue as Mode, wert);
    else if (wert === "start") void zurStartseite();
    else setMode(wert as Mode);
  }
  const navName = $derived(navAktuell ? ("btnLabel" in navAktuell && navAktuell.btnLabel ? navAktuell.btnLabel : navAktuell.label) : t("nav-main-label"));

  // Kopfzeile nach tatsächlicher Breite einteilen (DESIGN.md 14): Stufe 0 alles, 1 Zielname weicht, 2 Sprache/Farbschema/Suche im „⋯“-Menü, 3 Ziel nur Chip mit Kurzname, 4 aktiver Hauptpunkt ohne Unterseite im Knopf und Ziel nur Symbol, 5 Hauptpunkte nur Symbole und kein Platz mehr für den Projektnamen,
  // 6 die Hauptnavigation ist ein Menüknopf, 7 dieser zeigt nur sein Symbol (hoher Zoom).
  // Gemessen wird im echten Layout (Zoom und Fenstergröße gleichermaßen): von Stufe 0 an hochzählen, bis die rechte Gruppe in den Kopf passt und links der Projektname noch Platz hat.
  // Projektname im Kopf (DESIGN.md 14): ganz, oder mit „…“ und Tooltip, solange mindestens NAME_MIN CSS-Pixel bleiben; sonst blendet er ganz aus (nie „Üb…“)
  const NAME_MIN = 96;
  let nameEl: HTMLElement | undefined = $state();
  let nameLage = $state<"ganz" | "gekuerzt" | "weg">("ganz");
  const nameBedarf = (): number => (nameEl ? Math.min(nameEl.scrollWidth, NAME_MIN) : 0);   // CSS-Pixel
  let kopf: HTMLElement | undefined = $state();
  let stufe = $state(0), lauf = $state(0);
  let passenNr = 0;
  function kopfZuEng(): boolean {
    if (!kopf) return false;
    const links = kopf.querySelector<HTMLElement>(".tb-links"), rechts = kopf.querySelector<HTMLElement>(".tb-rechts"), nav = kopf.querySelector<HTMLElement>("nav");
    if (!links || !rechts || !nav) return false;
    // Rechtecke sind Fensterpixel, berechnete Abstände CSS-Pixel: unter Zoom umrechnen
    const k = cssFaktor(), cs = getComputedStyle(kopf), padR = (parseFloat(cs.paddingRight) || 0) * k, gap = (parseFloat(cs.columnGap) || 0) * k;
    const tb = kopf.getBoundingClientRect(), r = rechts.getBoundingClientRect(), n = nav.getBoundingClientRect(), l = links.getBoundingClientRect();
    const knopf = (links.firstElementChild as HTMLElement | null)?.getBoundingClientRect().width ?? 0;
    return r.right > tb.right - padR + 0.5 || r.left < n.right + gap - 0.5 || l.width < knopf + gap + (stufe >= 5 ? -gap : nameBedarf() * k);   // rechts ragt hinaus, berührt die Navigation, oder vom Projektnamen bleibt zu wenig
  }
  async function kopfPassen(): Promise<void> {
    const nr = ++passenNr;
    const fokus = kopf?.contains(document.activeElement) ? (document.activeElement as HTMLElement) : null;   // beim Zurücksetzen verschwindet ein verstecktes Element kurz; der Fokus soll nicht verloren gehen (zurückgegeben wird er nur, wenn er wirklich verloren ging: ein Menü, das ihn inzwischen übernommen hat, behält ihn)
    let schritt = 0; const setze = (i: number): void => { const s = KOPF_SCHRITTE[i]; if (s) { stufe = s[0]; lauf = s[1]; } }; setze(0); nameLage = "ganz";
    for (;;) {
      await tick();
      if (nr !== passenNr) return;
      if (schritt >= KOPF_SCHRITTE.length - 1 || !kopfZuEng()) { if (nameEl) nameLage = nameEl.scrollWidth <= nameEl.clientWidth ? "ganz" : nameEl.clientWidth >= nameBedarf() ? "gekuerzt" : "weg"; if (fokus && fokus.isConnected && fokus.getClientRects().length && (!document.activeElement || document.activeElement === document.body)) fokus.focus(); return; }
      schritt++; setze(schritt);
    }
  }
  let kopfBreite = 0;
  onMount(() => {
    const ro = new ResizeObserver(() => { const w = kopf?.clientWidth ?? 0; if (w !== kopfBreite) { kopfBreite = w; void kopfPassen(); } });
    if (kopf) ro.observe(kopf);
    void document.fonts?.ready.then(() => kopfPassen());
    return () => ro.disconnect();
  });
  // Inhalt der Kopfzeile geändert (Projekt, Ziel, Sprache, Navigation, Beenden-Knopf): neu messen
  $effect(() => { void [ui.project?.systems.join(), bau.targets?.name, bau.started, bau.running, bau.starting, debugSitzung(), currentLang(), navItems.map((i) => i.label + ("sub" in i ? (i.sub ?? "") : "")).join("|"), projectName, !!ui.project]; queueMicrotask(() => void kopfPassen()); });
  const mehrItems = $derived([
    ...langItems.map((i) => ({ ...i, id: `lang:${i.id}`, group: t("titlebar-language"), kind: "radio" as const })),
    ...themeItems.map((i) => ({ ...i, id: `theme:${i.id}`, group: t("titlebar-theme"), kind: "radio" as const })),
    { id: "suche", label: t("cmd-palette"), kind: "item" as const },
  ]);
  function mehrWahl(id: string): void {
    if (id === "suche") ui.palette = true;
    else if (id.startsWith("lang:")) setLanguage(id.slice(5) as "auto" | "de" | "en" | "xx");
    else if (id.startsWith("theme:")) setTheme(id.slice(6) as "system" | "light" | "dark" | "contrast");
  }
  /** Anzeige des Builds in der Statuszeile */
  const bauText = $derived(bau.kopie ? t("bar-kopiert", { p: Math.floor((bau.kopie.done * 100) / Math.max(1, bau.kopie.total)) }) : bau.running ? t("bar-baut") : bau.last ? (bau.last.ok ? t("bar-gebaut", { size: bau.last.info?.size ?? 0 }) : t("bar-fehler", { n: bau.last.errors })) : "");

  const mode = $derived(ui.mode as Mode);
  const projectName = $derived(ui.project?.name ?? t("titlebar-no-project"));
  const sideKeys = $derived(comboParts({ code: "KeyB", cmd: true, shift: false, alt: false }, { ctrl: t("key-ctrl"), shift: t("key-shift"), alt: "Alt" }).join(isMac ? "" : "+"));
  const codeView = $derived(ui.mode === "code" && !!ui.project && ui.extra === null && !ui.zen);
  const sideShow = $derived(show("seitenleiste")), panelShow = $derived(show("panel")), dockShow = $derived(show("schublade")), docShow = $derived(show("dokument"));
  // Der Dateibaum steht im Code und in den Editoren (Grafik, Musik, Daten); Panel und Schublade bleiben beim Code
  const treeView = $derived(["code", "grafik", "musik", "daten", "debug"].includes(ui.mode) && !!ui.project && ui.extra === null && !ui.zen);
  /** Im Debugger ist der Projektbaum vorgabemäßig ein Streifen (DESIGN.md §4); der Zustand ist ein eigener und wirkt nur dort */
  const baumAn = (): boolean => (ui.mode === "debug" ? ui.debugBaum : ui.sidebar);
  const baumSetzen = (v: boolean): void => { if (ui.mode === "debug") ui.debugBaum = v; else ui.sidebar = v; };
  const showTree = $derived(treeView && sideShow !== "min" && (baumAn() || lay.max === "seitenleiste"));
  const showStrip = $derived(treeView && (!showTree || overlay()));
  // Dateien aus der Projektliste auf den Editorbereich ziehen: sie öffnen sich im passenden Editor (Hex-Ansicht: als Hex). Der Disk-Editor hat ein eigenes, inneres Ziel
  let baumUeber = $state(false);
  const baumAblage = () => ({
    accept: (p: { kind: string; id: string }) => p.kind === "tree" && treeView && !!ui.project && findNode(ui.project.tree, p.id)?.kind === "file",
    enter: () => { baumUeber = true; }, leave: () => { baumUeber = false; },
    drop: (p: { id: string }) => {
      baumUeber = false;
      if (ui.mode === "daten" && ui.sub.daten === "hex") void openHex(p.id);
      else void oeffneAusBaum(p.id);
    },
  });
  const showPanel = $derived(codeView && panelShow !== "min" && (ui.panel || lay.max === "panel"));
  /** „Startseite“ in der Hauptnavigation: ohne Projekt sofort, mit Projekt erst nach Rückfrage (das Projekt wird geschlossen) */
  async function zurStartseite(): Promise<void> {
    if (ui.project) { if (!(await fragen(t("nav-start-frage-titel"), t("nav-start-frage-text", { name: ui.project.name ?? "" }), t("nav-start-frage-ok")))) return; }
    const { runCommand } = await import("./lib/commands"); await runCommand("startseite");
  }
</script>

<svelte:window onkeydown={keydown} onmousedown={mausKeinAutoscroll} onfocus={() => void checkExternal()} />

<div class="app">
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <header class="tb" data-tauri-drag-region bind:this={kopf} data-stufe={stufe} data-lauf={lauf}>
    <div class="tb-links" data-tauri-drag-region>
      <Tooltip text={t("cmd-seitenleiste")}><button type="button" class="ibtn" class:on={baumAn()} aria-pressed={baumAn()} aria-label={t("cmd-seitenleiste")} onclick={() => baumSetzen(!baumAn())}><Icon name="side" size={18} /></button></Tooltip>
      <b bind:this={nameEl} class="pname" class:gekuerzt={nameLage === "gekuerzt"} class:sr-only={nameLage === "weg"} data-ellipsis data-testid="kopf-name" data-lage={nameLage} data-tauri-drag-region use:hinweis={nameLage === "gekuerzt" ? projectName : undefined}>{projectName}</b>
    </div>
    <nav aria-label={t("nav-main-label")} data-tour="nav.haupt">
      <span class="kz-nav"><Segment kind="nav" label={t("nav-main-label")} items={navItems} value={navValue} onselect={(id) => void (id === "start" ? zurStartseite() : setMode(id as Mode))}>
        {#snippet item(it)}<Icon name={it.icon ?? "code"} size={15} /><span class="nl">{it.label}</span>{#if it.sub}<span class="sub">{it.sub}</span><Icon name="chevd" size={12} />{/if}{/snippet}
      </Segment></span>
      <span class="kz-navmenu"><span class="seg"><Menu label={t("nav-main-label")} btnLabel={`${t("nav-main-label")}: ${navName}`} items={navMenuItems} radio plain current onselect={navWahl}>
        {#snippet button()}<Icon name={navAktuell?.icon ?? "more"} size={15} /><span class="nl">{navAktuell?.label ?? t("nav-main-label")}</span><Icon name="chevd" size={12} />{/snippet}
      </Menu></span></span>
    </nav>
    <div class="tb-rechts" data-tauri-drag-region>
    {#if ui.project}
      <span class="kz-bauen" data-tour="kopf.bauen"><Laufgruppe /></span>
      <span class="kz-trenn" aria-hidden="true"></span>
      <div class="tgt" data-tour="kopf.ziel">
        <Menu plain klasse="chip" radio align="right" label={t("bar-ziel")} tip={`${t("bar-ziel")}: ${ui.project.systems.join(" · ")}${bau.targets ? ` · ${bau.targets.name}` : ""}`} items={zielItems} onopen={() => loadTargets()} onselect={(id) => void setTarget(id)}>{#snippet button()}<Icon name="chip" size={14} /><b>{ui.project?.systems.join(" · ")}</b>{#if bau.targets}<span class="tgtname" data-ellipsis>· {bau.targets.name}</span>{/if}{/snippet}</Menu>
      </div>
    {/if}
    <span class="kz-selten">
      <Menu label={t("titlebar-language")} radio align="right" items={langItems} onselect={(id) => setLanguage(id as "auto" | "de" | "en" | "xx")}>{#snippet button()}<Icon name="globe" size={17} />{/snippet}</Menu>
      <Menu label={t("titlebar-theme")} radio align="right" items={themeItems} onselect={(id) => setTheme(id as "system" | "light" | "dark" | "contrast")}>{#snippet button()}<Icon name={resolvedTheme() === "dark" ? "moon" : "sun"} size={17} />{/snippet}</Menu>
    </span>
    <Tooltip text={t("cmd-einstellungen")}><button type="button" class="ibtn" aria-label={t("cmd-einstellungen")} data-act="einstellungen" onclick={() => void einstellungenOeffnen()}><Icon name="gear" size={17} /></button></Tooltip>
    <span class="kz-selten"><span class="kz-anker" data-tour="kopf.befehle"><Tooltip text={t("cmd-palette")}><button type="button" class="ibtn" aria-label={t("cmd-palette")} onclick={() => (ui.palette = true)}><Icon name="search" size={17} /></button></Tooltip></span></span>
    <span class="kz-mehr"><span class="kz-anker" data-tour="kopf.mehr"><Menu label={t("titlebar-mehr")} align="right" items={mehrItems} onselect={mehrWahl}>{#snippet button()}<Icon name="more" size={17} />{/snippet}</Menu></span></span>
    </div>
  </header>

  <main class="body" use:watchWidth={(w) => (lay.mainW = w)}>
    {#if showTree && ui.project}
      <section class="card" class:ovl={overlay()} style={lay.max === "seitenleiste" ? "flex:1" : `width:${lay.sideW}px;flex:none`} data-area="seitenleiste" data-tour="baum.projekt" aria-label={t("tree-heading")}>
        <ProjectTree bind:open={treeOpen} />
      </section>
      {#if lay.max !== "seitenleiste" && !overlay()}<Splitter value={lay.sideW} min={SIZES.sideW.min} max={SIZES.sideW.max} label={t("splitter-seite")} dir="right" reset={SIZES.sideW.def} onchange={(v) => setSize("sideW", v)} />{/if}
    {:else if showStrip}
      <div class="sidestrip card" data-area="seitenleiste" role="toolbar" aria-orientation="vertical" aria-label={t("tree-heading")}>
        <Tooltip text={`${t("cmd-seitenleiste")} (${sideKeys})`}><button type="button" class="ibtn" aria-label={t("cmd-seitenleiste")} data-strip="open" onclick={() => { lay.max = null; baumSetzen(true); }}><Icon name="chevr" size={14} /></button></Tooltip>
        <Tooltip text={t("tree-heading")}><button type="button" class="ibtn" aria-label={t("tree-heading")} data-strip="files" onclick={() => { lay.max = null; baumSetzen(true); }}><Icon name="folder" size={17} /></button></Tooltip>
        <Tooltip text={t("dock-search")}><button type="button" class="ibtn" aria-label={t("dock-search")} data-strip="search" onclick={() => { if (lay.max && lay.max !== "schublade") lay.max = null; ui.mode = "code"; dockSetzen("search"); }}><Icon name="search" size={17} /></button></Tooltip>
      </div>
    {/if}
    {#if docShow !== "min" || lay.max === "schublade"}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <section class="card" class:baumziel={baumUeber} class:editorkarte={codeView} use:dropTarget={baumAblage} style="flex:1" data-area-wrap="dokument" onpointerdowncapture={() => { if (overlay() && (ui.sidebar || (codeView && ui.panel))) { ui.sidebar = false; if (codeView) ui.panel = false; } }} aria-label={ui.extra ? t(ui.extra === "gallery" ? "gallery-title" : "measure-title") : t(MODES.find((m) => m.id === ui.mode)!.title)}>
      {#if ui.extra === "gallery"}<GalleryView />
      {:else if ui.extra === "settings"}<SettingsView />
      {:else if ui.extra === "wizard"}<WizardView />
      {:else if ui.extra === "help"}<HelpView onherausziehen={() => void herausloesen("hilfe", true)} onherausloesen={() => void herausloesen("hilfe")}>{#snippet tour()}<TourKasten />{/snippet}</HelpView>
      {:else if ui.extra === "measure"}<MeasureView />
      {:else if artHier && artHier !== "hilfe" && artHier !== "code" && geloest(artHier)}<Geloest art={artHier} />
      {:else if ui.mode === "daten" && ui.sub.daten === "disk"}<DiskView />
      {:else if ui.mode === "daten" && ui.sub.daten === "hex"}<HexView />
      {:else if ui.mode === "daten" && ui.sub.daten === "speicher"}<SpeicherView />
      {:else if ui.mode === "daten" && ui.sub.daten === "register"}<RegisterView />
      {:else if ui.mode === "grafik" && ui.sub.grafik === "sprites"}<SpriteView />
      {:else if ui.mode === "grafik" && ui.sub.grafik === "zeichensatz"}<ZeichensatzView />
      {:else if ui.mode === "grafik" && ui.sub.grafik === "palette"}<PaletteView />
      {:else if ui.mode === "grafik" && ui.sub.grafik === "kacheln"}<KachelView />
      {:else if ui.mode === "grafik" && ui.sub.grafik === "karten"}<KartenView />
      {:else if ui.mode === "grafik" && ui.sub.grafik === "bildschirm"}<BildschirmView />
      {:else if ui.mode === "projekt"}<ProjektView />
      {:else if ui.mode === "musik"}<TrackerView />
      {:else if ui.mode === "debug"}<DebugView />
      {:else if ui.mode === "code" && !ui.project}<StartView />
      {:else if ui.mode === "code" && ui.project}
        <TurboBanner />
        <div class="docs" data-tour="code.editor" class:split={splitOn()} class:stack={splitOn() && stacked()} class:fold={lay.max === "schublade"} use:watchWidth={(w) => (lay.docsW = w)}>
          {#each splitOn() ? [0, 1] as const : [0] as const as g (g)}
            <div class="grp" class:second={g === 1} role="group" aria-label={splitOn() ? t(g === 0 ? "split-gruppe-links" : "split-gruppe-rechts") : t("split-gruppe-dokument")}>
              <TabBar group={g} />
              {#if lay.max !== "schublade"}{#if ed.activeBy[g]}<CodeEditor group={g} />{:else if g === 0 && tf.offen && tf.fremd.length}<CodeLeer />{:else}<div class="empty"><p style="max-width:380px">{t("editor-leer")}</p></div>{/if}{/if}
            </div>
          {/each}
        </div>
        {#if !ui.zen}<Dock />{/if}
      {:else}<PlaceholderView {mode} />{/if}
    </section>
    {:else if codeView}
      <button type="button" class="strip" aria-label={t("bereich-wiederherstellen")} data-max="restore" onclick={() => (lay.max = null)}><Icon name="restore" size={12} /></button>
    {/if}
    {#if showPanel}
      {#if lay.max !== "panel" && !overlay()}<Splitter value={lay.panelW} min={SIZES.panelW.min} max={SIZES.panelW.max} label={t("splitter-panel")} dir="left" reset={SIZES.panelW.def} onchange={(v) => setSize("panelW", v)} />{/if}
      <section class="card" class:ovl={overlay()} class:ovr={overlay()} style={lay.max === "panel" ? "flex:1" : `width:${lay.panelW}px;flex:none`} data-area="panel" data-tour="code.maschine" aria-label={t("machine-title")}><MachinePanel /></section>
    {/if}
  </main>

  <TourKarte />

  {#if !ui.zen}<footer class="status">
    {#if ui.project?.uebung}<span data-testid="status-uebung">{t("tour-uebung-status")}</span><span class="sp" style="flex:1"></span>{:else if ui.project}<div class="pfad" data-testid="status-pfad" role="group" aria-label={t("status-pfad-label", { pfad: ui.project.pretty })} use:pfadPassend={ui.project.pretty}><Tooltip text={ui.project.pretty}><span class="mono" data-pfad-text></span></Tooltip></div>{:else}<span>{t("tree-no-project")}</span><span class="sp"></span>{/if}
    {#if editorActive}<span style="margin-left:14px">{t(`status-lang-${ed.tabs.find((x) => x.rel === ed.active)?.lang ?? "plain"}`)}{#if ed.active && bi.byRel[ed.active]?.dialect}{" · "}<span data-testid="status-dialekt">{bi.byRel[ed.active]?.dialect?.name}</span>{/if} · {ed.tabs.find((x) => x.rel === ed.active)?.eol === "crlf" ? "CRLF" : "LF"}</span><button type="button" class="btn" style="margin-left:10px;border:0;background:none;color:var(--dim)" aria-pressed={ed.dock === "problems"} onclick={() => dockSetzen(ed.dock === "problems" ? null : "problems")}>{problemText()}</button>{#if td.enabled && td.items.length > 0}<button type="button" class="btn" style="margin-left:10px;border:0;background:none;color:var(--dim)" data-testid="status-todo" aria-pressed={ed.dock === "todo"} onclick={() => dockSetzen(ed.dock === "todo" ? null : "todo")}>{t("status-todo", { n: td.items.length })}</button>{/if}<span style="margin-left:14px" class="mono">{t("status-cursor", { line: ed.cursor.line, col: ed.cursor.col })}{#if ed.cursor.selected} · {t("status-selected", { n: ed.cursor.selected })}{/if}</span>{/if}
    {#if kurzText()}<button type="button" class="btn" style="margin-left:10px;border:0;background:none;color:var(--accent2)" data-status="debug-pc" onclick={() => (geloest("debugger") ? void fensterZeigen("debugger") : setMode("debug"))}>{kurzText()}</button>{/if}
    {#if turboStatus()}<span style="margin-left:14px" data-testid="turbo-status">{turboStatus()}</span>{/if}
    {#if bauText}<button type="button" class="btn" style="margin-left:10px;border:0;background:none;color:var(--dim)" onclick={() => dockSetzen("output")}>{bauText}{#if bau.started} · {t("bar-laeuft")}{/if}</button>{#if bau.kopie}<progress data-testid="kopie-fortschritt" style="margin-left:8px;width:120px;height:8px" max={bau.kopie.total} value={bau.kopie.done}></progress>{:else}<MemStrip />{/if}{/if}
    {#if wz.hinweis && ui.project && !ui.project.uebung && !wz.open && !wz.popup}<button type="button" class="btn" style="margin-left:10px;border:0;background:none;color:var(--accent2)" data-status="einrichtung" onclick={() => void wizStarten("quick")}>{t("status-einrichtung-hinweis")}</button>{/if}
    {#if hinweisSichtbar()}<button type="button" class="btn" style="margin-left:10px;border:0;background:none;color:var(--accent2)" data-status="tour" onclick={() => void tourStarten("schnell")}>{t("tour-status-hinweis")}</button>{/if}
    {#if inf.upd?.badge}<button type="button" class="btn" style="margin-left:10px;border:0;background:none;color:var(--accent2)" data-status="update" onclick={() => void einstellungenOeffnen("info")}>{t("info-update-hinweis", { v: inf.upd.badge })}</button>{/if}
    {#if zf.offen.length}<span style="margin-left:10px" data-status="fenster"><Menu label={t("fenster-liste")} plain klasse="chip" align="right" items={fensterItems} onselect={fensterWahl}>{#snippet button()}<Icon name="popout" size={13} />{t("fenster-status", { n: zf.offen.length })}{/snippet}</Menu></span>{/if}
    <span class="hint"><Kbd parts={paletteKeys} /><button type="button" class="btn" style="border:0;background:none;color:var(--dim)" onclick={() => (ui.palette = true)}>{t("status-keys-hint")}</button></span>
  </footer>{/if}
</div>
<CommandPalette />
<FeedbackDialog />
<ZahlenDialog />
<ZeichensatzDialog />
<HexDialog />
<EditorDialogs />
<NewProjectDialog />
<WillkommenDialog />
<CopyDialog />
<ExportPaketDialog />
<ImportPaketDialog />
<ExportDialog />
<TurboDialog />
<Toasts />
<Rueckfrage />
<Splash />
<DragGhost />
<DropLayer />
