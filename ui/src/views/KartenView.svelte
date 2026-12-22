<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { hinweis } from "../lib/tip";
  import { flaecheAnmelden } from "../lib/ansicht";
  import { openExport } from "../lib/export.svelte";
  import { answerAsk, askName, askNo, askReplace, askYes, brushColor, kt, kartenRedo, kartenUndo, pointer, saveKarten, screenColor, screenDelete, screenDup, screenMove, screenNew, screenOrder, screenRename, screenSize, selChar, selScreen, selTile,
    selectionClear, selectionCopy, selectionMove, selectionNone, setBit7, setFilled, setLayers, setNorm, setMode2, setTab, setTileSet, setTool, showProp, textBack, textNewline, tileFromSelection, typeText } from "../lib/karten.svelte";
  import { bildschirmDateien } from "../lib/bildschirm.svelte";
  import { openKarten } from "../lib/karten.svelte";
  import { pickBildschirm } from "../lib/bildschirm.svelte";
  import ColorGrid from "../lib/components/ColorGrid.svelte";
  import Dialog from "../lib/components/Dialog.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import Segment from "../lib/components/Segment.svelte";
  import Switch from "../lib/components/Switch.svelte";
  import Rahmen from "../lib/components/Rahmen.svelte";
  import Kasten from "../lib/components/Kasten.svelte";
  import Auswahl from "../lib/components/Auswahl.svelte";
  import Zahlenfeld from "../lib/components/Zahlenfeld.svelte";
  import Tooltip from "../lib/components/Tooltip.svelte";
  import { dateiaktionen } from "../lib/components/dateiaktionen";
  import type { Aktion, Gruppe } from "../lib/components/leiste";
  import { dragSource, dropTarget } from "../lib/dnd.svelte";
  import { untrack } from "svelte";
  import { ka, scrollSetzen } from "../lib/karten.svelte";
  import { ausschnitte, fensterKlemmen, groesserAlsFenster, sichtbar, uebersichtMasse, zellGroesse, type Bereich, type Masse } from "../lib/kartengeo";
  import { Stuecke } from "../lib/kartenstuecke.svelte";
  import KartenAnbauen from "../lib/components/KartenAnbauen.svelte";
  import KartenScroll from "../lib/components/KartenScroll.svelte";
  import KartenUebersicht from "../lib/components/KartenUebersicht.svelte";
  import type { KartenHinweis } from "../lib/api";
  import { currentLang } from "../lib/i18n.svelte";
  import { dezimal } from "../lib/i18n";
  import { singleKeyOk, ui } from "../lib/state.svelte";
  import { t } from "../lib/i18n.svelte";
  // Map-Editor im gemeinsamen Rahmen (DESIGN.md §4): Datei-Aktionen in der Kopfzeile, eine Werkzeugleiste, Liste (Tiles oder Zeichentafel, Dateien), die Map mit der Leiste aller Maps („Levels“)
  // der Bank, Seitenspalte (Auswahl, Pinsel, Ebenen = Werkzeug, Map = Dokument, Speicher und Prüfung = Info). Die Map ist ein Bild vom Kern; ein Zug mit der Maus wird als eine Absicht geschickt
  // (ein Rückgängig-Schritt), die berührten Zellen leuchten schon beim Ziehen auf.
  const v = $derived(kt.view);
  const hex = (i: number) => "$" + i.toString(16).toUpperCase().padStart(2, "0");
  const dateien = $derived(bildschirmDateien(ui.project?.tree));
  let askOpen = $state(false); let neuOpen = $state(false);
  $effect(() => { askOpen = kt.ask !== null; });
  $effect(() => { if (!askOpen && kt.ask) void answerAsk("cancel"); });
  $effect(() => { neuOpen = !!v?.ask; });
  $effect(() => { if (!neuOpen && v?.ask) void askNo(); });
  const WERKZEUGE: Record<string, { icon: string; key: string }> = { pen: { icon: "pen", key: "D" }, line: { icon: "line", key: "L" }, rect: { icon: "rect", key: "R" }, fill: { icon: "fill", key: "F" }, pick: { icon: "pipette", key: "I" }, select: { icon: "select", key: "A" }, stamp: { icon: "stamp", key: "S" }, text: { icon: "file", key: "T" }, erase: { icon: "eraser", key: "E" } };

  let zoom = $state(1);

  // --- Map: Zellen unter dem Zeiger ---------------------------------------------------------------------------------------------------------------------------------------------
  // Die Bühne ist so groß wie die ganze Map (samt Rand) in CSS-Pixeln, bei großen Maps größer als die Fläche (dann rollt sie). Bilder kommen nur für den sichtbaren Teil.
  let buehne = $state<HTMLElement | undefined>();
  let rolle = $state<HTMLElement | undefined>();
  let zug: [number, number][] | null = null; let rechts = false;
  let live = $state<[number, number][]>([]);      // Zellen des laufenden Zugs (sofort sichtbar)
  let gummi = $state<{ a: [number, number]; b: [number, number] } | null>(null);   // Linie, Rahmen und Auswahl: Anfang und Ende
  let cursor = $state<[number, number]>([0, 0]);
  const POLSTER = 12;   // Innenabstand der Rollfläche (`.rk-pass`)
  const masse2 = $derived.by((): Masse | null => (v?.map ? { w: v.map.cellsW, h: v.map.cellsH, rand: v.rand, fenster: v.scroll.window } : null));
  let platz = $state({ b: 600, h: 400 }); let kf = $state({ b: 600, h: 400 });
  // Größe samt Rollleisten (sonst schaukeln sich Einpassen und Leiste auf), gemeldet im nächsten Bild
  function beobachten(node: HTMLElement, set: (b: number, h: number) => void) { let id = 0; const ro = new ResizeObserver(() => { cancelAnimationFrame(id); id = requestAnimationFrame(() => set(node.offsetWidth, node.offsetHeight)); }); id = requestAnimationFrame(() => ro.observe(node)); return { destroy: () => { cancelAnimationFrame(id); ro.disconnect(); } }; }   // erst im nächsten Bild beobachten: sonst meldet WebKit „ResizeObserver loop“
  const zelle = $derived(masse2 ? zellGroesse(masse2, platz.b, platz.h, zoom) : 16);
  const gross = $derived(!!masse2 && groesserAlsFenster(masse2));
  const mitFenster = $derived(gross && (ka.fenster ?? true));
  // Rundumlauf: an den Enden der Map steht der Gegenrand abgedunkelt (Fensterbreite bzw. -höhe), damit man sieht, was beim Scrollen anschließt
  const gx = $derived(masse2 && gross && v?.scroll.wrap && v.scroll.dir !== "y" ? Math.min(masse2.fenster[0], masse2.w) : 0);
  const gy = $derived(masse2 && gross && v?.scroll.wrap && v.scroll.dir !== "x" ? Math.min(masse2.fenster[1], masse2.h) : 0);
  const fpos = $derived<[number, number]>(masse2 ? fensterKlemmen(masse2, ka.fx, ka.fy) : [0, 0]);
  let sicht = $state<Bereich>({ x0: 0, y0: 0, x1: 40, y1: 25 });
  function messen() {
    const m = masse2; if (!m || !buehne || !rolle) return;
    const s = buehne.getBoundingClientRect(), r = rolle.getBoundingClientRect(); if (!s.width || !s.height) return;
    const fx = (m.w + 2 * m.rand) / s.width, fy = (m.h + 2 * m.rand) / s.height;
    const n = sichtbar(m, (r.left - s.left) * fx, (r.top - s.top) * fy, r.width * fx, r.height * fy);
    if (n.x0 !== sicht.x0 || n.y0 !== sicht.y0 || n.x1 !== sicht.x1 || n.y1 !== sicht.y1) sicht = n;
  }
  $effect(() => { void zelle; void masse2; void platz; void buehne; const id = requestAnimationFrame(messen); return () => cancelAnimationFrame(id); });
  const stuecke = new Stuecke();
  let vorGl = 0, vorGt = 0;   // Bildlauf mitnehmen, wenn links/oben ein Gegenrand dazukommt oder wegfällt: der Ausschnitt bleibt stehen
  $effect(() => { const gl = gx * zelle, gt = gy * zelle; const id = requestAnimationFrame(() => { if (rolle) { rolle.scrollLeft += gl - vorGl; rolle.scrollTop += gt - vorGt; } vorGl = gl; vorGt = gt; messen(); }); return () => cancelAnimationFrame(id); });
  $effect(() => {
    const m = masse2; const map = v?.map; if (!v || !m || !map || kt.docId === null) return;
    const keys = map.keys, s = sicht, id = kt.docId, name = `${id}:${v.cur}:${map.cellsW}x${map.cellsH}`;
    const gxx = gx, gyy = gy, w = m.w, h = m.h, brauche = ausschnitte(m, s, map.chunk);
    if (gxx) { brauche.push(...ausschnitte(m, { x0: 0, y0: s.y0, x1: gxx, y1: s.y1 }, map.chunk, 0), ...ausschnitte(m, { x0: w - gxx, y0: s.y0, x1: w, y1: s.y1 }, map.chunk, 0)); }
    if (gyy) { brauche.push(...ausschnitte(m, { x0: s.x0, y0: 0, x1: s.x1, y1: gyy }, map.chunk, 0), ...ausschnitte(m, { x0: s.x0, y0: h - gyy, x1: s.x1, y1: h }, map.chunk, 0)); }
    untrack(() => stuecke.holen(id, name, keys, Math.ceil(map.cellsW / map.chunk), brauche));
  });
  /** Fläche so rollen, dass die Zelle (auch gebrochen) in der Mitte steht */
  function rolleZu(x: number, y: number) { const m = masse2; if (!m || !rolle) return; rolle.scrollLeft = (gx + m.rand + x) * zelle + POLSTER - rolle.clientWidth / 2; rolle.scrollTop = (gy + m.rand + y) * zelle + POLSTER - rolle.clientHeight / 2; messen(); }
  /** Zelle in den sichtbaren Teil holen (Tastatur) */
  function zeigeZelle([x, y]: [number, number]) {
    const m = masse2; if (!m || !rolle) return;
    const l = (gx + m.rand + x) * zelle + POLSTER, o = (gy + m.rand + y) * zelle + POLSTER;
    if (l < rolle.scrollLeft) rolle.scrollLeft = l - POLSTER; else if (l + zelle > rolle.scrollLeft + rolle.clientWidth) rolle.scrollLeft = l + zelle - rolle.clientWidth + POLSTER;
    if (o < rolle.scrollTop) rolle.scrollTop = o - POLSTER; else if (o + zelle > rolle.scrollTop + rolle.clientHeight) rolle.scrollTop = o + zelle - rolle.clientHeight + POLSTER;
    messen();
  }
  /** Sichtfenster setzen (Übersicht, Griff) und die Fläche mitnehmen */
  function fensterSetzen(x: number, y: number, mitrollen = true) { const m = masse2; if (!m) return; [ka.fx, ka.fy] = fensterKlemmen(m, x, y); if (mitrollen) rolleZu(ka.fx + Math.min(m.fenster[0], m.w) / 2, ka.fy + Math.min(m.fenster[1], m.h) / 2); }
  // Ohne senkrechten Rollweg rollt das Mausrad waagerecht
  function rad(node: HTMLElement) {
    const f = (e: WheelEvent) => { if (e.ctrlKey || e.metaKey || e.shiftKey || e.deltaX !== 0 || node.scrollHeight > node.clientHeight || node.scrollWidth <= node.clientWidth) return; e.preventDefault(); node.scrollLeft += e.deltaY; };
    node.addEventListener("wheel", f, { passive: false }); return { destroy: () => node.removeEventListener("wheel", f) };
  }
  /** Zeiger am Rand der Fläche (oder darüber hinaus): beim Ziehen mitrollen */
  function mitrollen(e: PointerEvent) {
    if (!rolle) return; const r = rolle.getBoundingClientRect(); const d = Math.max(zelle, 8), k = 24;
    if (e.clientX > r.right - k) rolle.scrollLeft += d; else if (e.clientX < r.left + k) rolle.scrollLeft -= d;
    if (e.clientY > r.bottom - k) rolle.scrollTop += d; else if (e.clientY < r.top + k) rolle.scrollTop -= d;
  }
  /** Zelle unter dem Zeiger; `null` außerhalb der Map */
  function zelleAn(e: PointerEvent | MouseEvent, klemmen = false): [number, number] | null {
    const m = masse2; if (!buehne || !m) return null; const r = buehne.getBoundingClientRect();
    let fx = Math.floor(((e.clientX - r.left) / r.width) * (m.w + 2 * m.rand) - m.rand), fy = Math.floor(((e.clientY - r.top) / r.height) * (m.h + 2 * m.rand) - m.rand);
    if (fx < 0 || fy < 0 || fx >= m.w || fy >= m.h) { if (!klemmen) return null; fx = Math.max(0, Math.min(m.w - 1, fx)); fy = Math.max(0, Math.min(m.h - 1, fy)); }
    return [fx, fy];
  }
  // Griff des Sichtfensters: ziehen (Maus) oder Pfeiltasten
  let griff: [number, number] | null = null;
  function griffUnten(e: PointerEvent) { if (e.button !== 0) return; e.preventDefault(); e.stopPropagation(); const z = zelleAn(e, true); if (!z) return; griff = [z[0] - fpos[0], z[1] - fpos[1]]; (e.currentTarget as HTMLElement).focus(); (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId); }
  function griffZug(e: PointerEvent) { if (!griff) return; e.stopPropagation(); mitrollen(e); const z = zelleAn(e, true); if (z) fensterSetzen(z[0] - griff[0], z[1] - griff[1], false); }
  function griffTaste(e: KeyboardEvent) {
    const m = masse2; if (!m) return; const s = e.shiftKey ? m.fenster : [1, 1];
    const d = ({ ArrowLeft: [-s[0]!, 0], ArrowRight: [s[0]!, 0], ArrowUp: [0, -s[1]!], ArrowDown: [0, s[1]!] } as Record<string, [number, number]>)[e.key];
    if (!d) return; e.preventDefault(); e.stopPropagation(); fensterSetzen(fpos[0] + d[0], fpos[1] + d[1]);
  }
  /** Rechteck in Zellen als Lage in Pixeln der Ebene */
  const px = (x: number, y: number, w: number, h: number) => `left:${x * zelle}px;top:${y * zelle}px;width:${w * zelle}px;height:${h * zelle}px`;
  const formWerkzeug = $derived(v ? ["line", "rect", "select"].includes(v.tool) : false);
  function down(e: PointerEvent) {
    if (!v || (e.button !== 0 && e.button !== 2)) return; e.preventDefault(); rechts = e.button === 2; const z = zelleAn(e, true); if (!z) return;
    cursor = z; buehne?.focus({ preventScroll: true }); (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
    if (v.tool === "text" && !rechts) { void textAt(z); return; }
    const loeschZug = rechts && (v.tool === "pen" || v.tool === "erase");   // rechte Maustaste mit Stift: löschen (Hervorhebung wie beim Zeichnen)
    zug = [z]; live = formWerkzeug || (rechts && !loeschZug) ? [] : [z]; gummi = formWerkzeug && !rechts ? { a: z, b: z } : null;
  }
  function move(e: PointerEvent) {
    if (zug) mitrollen(e);
    const z = zelleAn(e, !!zug); if (z) cursor = z; if (!zug || !z) return;
    const last = zug[zug.length - 1]!; if (last[0] === z[0] && last[1] === z[1]) return;
    zug.push(z); if (gummi) gummi = { a: gummi.a, b: z }; else if (!rechts || v?.tool === "pen" || v?.tool === "erase") live = [...live, z];
  }
  function up(e: PointerEvent) {
    if (!zug) return; const z = zelleAn(e, true) ?? zug[zug.length - 1]!; const pts = zug; zug = null;
    if (pts[pts.length - 1]![0] !== z[0] || pts[pts.length - 1]![1] !== z[1]) pts.push(z);
    const wasForm = gummi !== null; gummi = null;
    void pointer(wasForm ? [pts[0]!, pts[pts.length - 1]!] : pts, rechts).finally(() => { live = []; });
  }
  async function textAt(z: [number, number]) { const { kartenOp } = await import("../lib/karten.svelte"); await kartenOp({ kind: "text_at", x: z[0], y: z[1] }); }
  const liveSet = $derived(new Set(live.map(([x, y]) => `${x},${y}`)));
  const einheit = $derived(v ? (v.mode === "tile" ? [v.tw, v.th] : [1, 1]) : [1, 1]);
  /** Kästchen (in Prozent der Map) für ein Rechteck von Zellen; im Tile-Modus rasten die Ecken am Tile-Raster ein */
  function kasten(a: [number, number], b: [number, number]) {
    const m = v!.map!; let [x0, y0, x1, y1] = [Math.min(a[0], b[0]), Math.min(a[1], b[1]), Math.max(a[0], b[0]), Math.max(a[1], b[1])];
    if (v!.mode === "tile") { const [ox, oy] = m.origin; x0 = ox + Math.floor((x0 - ox) / einheit[0]!) * einheit[0]!; y0 = oy + Math.floor((y0 - oy) / einheit[1]!) * einheit[1]!; x1 = ox + Math.floor((x1 - ox) / einheit[0]!) * einheit[0]! + einheit[0]! - 1; y1 = oy + Math.floor((y1 - oy) / einheit[1]!) * einheit[1]! + einheit[1]! - 1; }
    return { l: (x0 / m.cellsW) * 100, t: (y0 / m.cellsH) * 100, w: ((x1 - x0 + 1) / m.cellsW) * 100, h: ((y1 - y0 + 1) / m.cellsH) * 100 };
  }
  const auswahlKasten = $derived(v?.selection && v.map ? (() => { const [x0, y0, x1, y1] = v.selection!; return v.mode === "tile" ? gitterKasten(x0, y0, x1, y1) : kasten([x0, y0], [x1, y1]); })() : null);
  /** Auswahl im Tile-Modus: Koordinaten sind Tiles des Rasters */
  function gitterKasten(x0: number, y0: number, x1: number, y1: number) { const m = v!.map!; const [ox, oy] = m.origin; return { l: ((ox + x0 * v!.tw) / m.cellsW) * 100, t: ((oy + y0 * v!.th) / m.cellsH) * 100, w: (((x1 - x0 + 1) * v!.tw) / m.cellsW) * 100, h: (((y1 - y0 + 1) * v!.th) / m.cellsH) * 100 }; }
  // Vorschau von Linie und Rechteck: genau die Einheiten (Tiles bzw. Zellen), die der Kern beim Loslassen setzt (gleiche Algorithmen wie `line_points` und `rect_points` des Modells)
  function aufEinheit(z: [number, number]): [number, number] {
    const m = v!.map!; if (v!.mode !== "tile") return z;
    const gx = Math.floor((z[0] - m.origin[0]) / v!.tw), gy = Math.floor((z[1] - m.origin[1]) / v!.th);
    return [Math.max(0, Math.min(v!.cols - 1, gx)), Math.max(0, Math.min(v!.rows - 1, gy))];
  }
  function linienEinheiten(a: [number, number], b: [number, number]): [number, number][] {
    let [x, y] = a; const [x1, y1] = b; const dx = Math.abs(x1 - x), dy = -Math.abs(y1 - y), sx = x < x1 ? 1 : -1, sy = y < y1 ? 1 : -1; let err = dx + dy; const out: [number, number][] = [];
    for (let i = 0; i < 100000; i++) { out.push([x, y]); if (x === x1 && y === y1) break; const e2 = 2 * err; if (e2 >= dy) { err += dy; x += sx; } if (e2 <= dx) { err += dx; y += sy; } }
    return out;
  }
  function rahmenEinheiten(a: [number, number], b: [number, number], gefuellt: boolean): [number, number][] {
    const [x0, x1, y0, y1] = [Math.min(a[0], b[0]), Math.max(a[0], b[0]), Math.min(a[1], b[1]), Math.max(a[1], b[1])]; const out: [number, number][] = [];
    for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) if (gefuellt || x === x0 || x === x1 || y === y0 || y === y1) out.push([x, y]);
    return out;
  }
  const formEinheiten = $derived.by((): [number, number][] => {
    if (!gummi || !v?.map || (v.tool !== "line" && v.tool !== "rect")) return [];
    const a = aufEinheit(gummi.a), b = aufEinheit(gummi.b); const alle = v.tool === "line" ? linienEinheiten(a, b) : rahmenEinheiten(a, b, v.filled);
    const [ew, eh] = einheit as [number, number]; const [ox, oy] = v.mode === "tile" ? v.map.origin : [0, 0];
    return alle.filter(([x, y]) => ox + (x + 1) * ew > sicht.x0 && ox + x * ew < sicht.x1 && oy + (y + 1) * eh > sicht.y0 && oy + y * eh < sicht.y1);
  });
  const einheitKasten = (u: [number, number]) => v!.mode === "tile" ? gitterKasten(u[0], u[1], u[0], u[1]) : { l: (u[0] / v!.map!.cellsW) * 100, t: (u[1] / v!.map!.cellsH) * 100, w: 100 / v!.map!.cellsW, h: 100 / v!.map!.cellsH };
  const gummiKasten = $derived(gummi && v?.tool === "select" ? kasten(gummi.a, gummi.b) : null);
  /** Tiles des sichtbaren Teils, die `passt` erfüllen, als Lage in Zellen (bei großen Maps wird nur gezeichnet, was zu sehen ist) */
  function sichtbareTiles(passt: (ti: number) => boolean): { x: number; y: number }[] {
    const m = v?.map; if (!v || !m) return []; const [ox, oy] = m.origin; const out: { x: number; y: number }[] = [];
    const gx0 = Math.max(0, Math.floor((sicht.x0 - ox) / v.tw)), gy0 = Math.max(0, Math.floor((sicht.y0 - oy) / v.th)), gx1 = Math.ceil((sicht.x1 - ox) / v.tw), gy1 = Math.ceil((sicht.y1 - oy) / v.th);
    for (let gy = gy0; gy < Math.min(gy1, m.grid.length); gy++) for (let gx = gx0; gx < Math.min(gx1, m.grid[gy]!.length); gx++) if (passt(m.grid[gy]![gx]!)) out.push({ x: ox + gx * v.tw, y: oy + gy * v.th });
    return out;
  }
  // Eigenschaften zeigen: Tiles mit der gewählten Eigenschaft werden eingefärbt
  const eigenKaesten = $derived.by(() => { const bit = v?.brush.prop; return bit === null || bit === undefined ? [] : sichtbareTiles((ti) => ((v!.tiles[ti]?.props ?? 0) & (1 << bit)) !== 0); });
  // Farbprüfung „eine Farbe“: abweichende Tiles markieren (Schraffur und Zeichen in der Tile-Liste, nie nur Farbe)
  const abweichend = $derived(new Set(v && ka.markieren ? v.scroll.deviating : []));
  const abweichKaesten = $derived(abweichend.size ? sichtbareTiles((ti) => abweichend.has(ti)) : []);
  const ansage = $derived.by(() => {
    if (!v?.map) return ""; const [x, y] = cursor; const m = v.map;
    if (v.mode === "tile") { const gx = Math.floor((x - m.origin[0]) / v.tw), gy = Math.floor((y - m.origin[1]) / v.th); const ti = m.grid[gy]?.[gx]; return ti === undefined ? t("karten-ansage-aussen", { x: String(x + 1), y: String(y + 1) }) : t("karten-ansage-kachel", { x: String(x + 1), y: String(y + 1), n: ti, name: v.tiles[ti]?.name ?? "" }); }
    return t("karten-ansage-zelle", { x: String(x + 1), y: String(y + 1) });
  });
  const ansageKurz = $derived(v?.map ? t("karten-ansage-zelle", { x: String(cursor[0] + 1), y: String(cursor[1] + 1) }) : "");
  function bewege(dx: number, dy: number) { const m = v?.map; if (!m) return; cursor = [Math.max(0, Math.min(m.cellsW - 1, cursor[0] + dx)), Math.max(0, Math.min(m.cellsH - 1, cursor[1] + dy))]; zeigeZelle(cursor); }
  /** Bearbeiten-Befehle der Map: c = Auswahl als Stempel merken, x = ausschneiden (merken und leeren), v = Stempel an der Cursorzelle einsetzen, a = alles auswählen */
  async function bearbeiten(was: string) {
    if (!v?.map) return;
    if (was === "c" || was === "x") { if (!v.selection || v.mode !== "tile") return; await selectionCopy(); if (was === "x") await selectionClear(); }
    else if (was === "v") { if (!v.stamp) return; const alt = v.tool; await setTool("stamp"); await pointer([cursor]); if (alt !== "stamp") await setTool(alt); }   // einmal einsetzen, das Werkzeug bleibt
    else if (was === "a") { await setTool("select"); if (v.selection) await selectionNone(); await pointer([[0, 0], [v.map.cellsW - 1, v.map.cellsH - 1]]); }
  }
  function taste(e: KeyboardEvent) {
    if (!v) return; const ctrl = e.metaKey || e.ctrlKey;
    if (v.tool === "text" && v.mode === "cell" && !ctrl && !e.altKey) {
      if (e.key.length === 1) { e.preventDefault(); void typeText(e.key); return; } if (e.key === "Backspace") { e.preventDefault(); void textBack(); return; } if (e.key === "Enter") { e.preventDefault(); void textNewline(); return; }
    }
    if (ctrl && !e.altKey && e.key.toLowerCase() === "z") { e.preventDefault(); void (e.shiftKey ? kartenRedo() : kartenUndo()); return; }   // Cmd/Strg+Z und +Umschalt+Z auch bei Fokus auf der Map
    if (ctrl && !e.altKey && !e.shiftKey && "cxva".includes(e.key.toLowerCase()) && e.key.length === 1) { e.preventDefault(); void bearbeiten(e.key.toLowerCase()); return; }   // Kopieren, Ausschneiden, Einfügen, Alles auswählen
    if (ctrl && !e.altKey && e.key.toLowerCase() === "y") { e.preventDefault(); void kartenRedo(); return; }
    const pfeil = ({ ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] } as Record<string, [number, number]>)[e.key];
    if (pfeil) { e.preventDefault(); if (e.altKey && v.selection) { void selectionMove(pfeil[0], pfeil[1]); return; } bewege(pfeil[0] * (e.shiftKey ? 4 : 1), pfeil[1] * (e.shiftKey ? 4 : 1)); return; }
    if (!ctrl && !e.altKey && v.map && (e.key === "Home" || e.key === "End")) { e.preventDefault(); bewege(e.key === "Home" ? -v.map.cellsW : v.map.cellsW, 0); return; }
    if (!ctrl && !e.altKey && (e.key === "PageUp" || e.key === "PageDown")) { e.preventDefault(); const d = e.key === "PageUp" ? -1 : 1; const hoch = v.map && v.map.cellsH > v.scroll.window[1]; bewege(hoch ? 0 : d * v.scroll.window[0], hoch ? d * v.scroll.window[1] : 0); return; }
    if (e.key === "Enter" || e.key === " ") { e.preventDefault(); void pointer([cursor], e.key === " " && e.shiftKey); return; }
    if (e.key === "Tab") { e.preventDefault(); void setMode2(v.mode === "tile" ? "cell" : "tile"); return; }
    if (e.key === "Delete" || e.key === "Backspace") { if (v.selection) { e.preventDefault(); void selectionClear(); } return; }
    if (e.key === "Escape") { if (v.selection) { e.preventDefault(); void selectionNone(); } return; }
    if (!singleKeyOk(e) || ctrl || e.altKey) return;
    const werkzeug = Object.entries(WERKZEUGE).find(([, w]) => w.key.toLowerCase() === e.key.toLowerCase())?.[0];
    if (werkzeug && v.tools.some((w) => w.id === werkzeug)) { e.preventDefault(); void setTool(werkzeug); }
  }
  // Zeichentafel (Zellenmodus) mit Roving Focus
  let cfokus = $state(0); let cz: HTMLElement[] = [];
  $effect(() => { if (v) cfokus = v.brush.cell.code; });
  function cWaehle(c: number, fok: boolean) { if (!v || c < 0 || c >= v.tafel.n) return; cfokus = c; if (fok) cz[c]?.focus(); void selChar(c); }
  function cTaste(e: KeyboardEvent) {
    if (!v) return; const d = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : e.key === "ArrowDown" ? 16 : e.key === "ArrowUp" ? -16 : e.key === "Home" ? -cfokus : e.key === "End" ? v.tafel.n - 1 - cfokus : 0;
    if (!d) return; e.preventDefault(); e.stopPropagation(); cWaehle(Math.max(0, Math.min(v.tafel.n - 1, cfokus + d)), true);
  }
  // Größe der Map (rechts): Eingaben gelten beim Verlassen des Feldes
  let gw = $state(0), gh = $state(0), gox = $state(0), goy = $state(0), nameFeld = $state("");
  $effect(() => { const m = v?.map; if (m) { gw = m.cellsW; gh = m.cellsH; gox = m.origin[0]; goy = m.origin[1]; nameFeld = m.name; } });
  // Größe in Zellen oder Bildschirmen des Zielsystems
  const schirm = $derived(v?.scroll.screen ?? [40, 25]);
  const inSchirmen = (zellen: number, je: number) => Math.round((zellen / je) * 100) / 100;
  let anbauenOffen = $state(false);
  const groesseSetzen = () => { if (v && (gw !== v.map?.cellsW || gh !== v.map?.cellsH || gox !== v.map?.origin[0] || goy !== v.map?.origin[1])) void screenSize(Math.max(1, gw | 0), Math.max(1, gh | 0), Math.max(0, gox | 0), Math.max(0, goy | 0)); };
  const umbenennen = () => { if (v?.map && nameFeld.trim() && nameFeld.trim() !== v.map.name) void screenRename(nameFeld.trim()); };
  const rollen = [{ id: "bg", label: "karten-farbe-hintergrund" }, { id: "border", label: "karten-farbe-rand" }, { id: "fg", label: "karten-farbe-zeichen" }];
  let bit7 = $state(false); let gitter = $state(false); let grenzen = $state(false);
  const normen = $derived([{ id: "project", label: t("sprite-ansicht-projekt") }, { id: "pal", label: "PAL" }, { id: "ntsc", label: "NTSC" }]);
  const zoomStufen = [0.25, 0.5, 0.75, 1, 1.5, 2, 3];
  const zoomSchritt = (d: number) => { const i = Math.max(0, Math.min(zoomStufen.length - 1, zoomStufen.indexOf(zoom) + d)); zoom = zoomStufen[i]!; };
  // Menübefehle zu dieser Fläche (dieselben Handlungen wie die Knöpfe der Werkzeugleiste)
  $effect(() => { if (!v?.map) return; return flaecheAnmelden("karten", { zoom: zoomSchritt, einpassen: () => (zoom = 1), raster: () => (gitter = !gitter) }); });
  let askName_ = $state("");
  $effect(() => { askName_ = v?.ask?.name ?? ""; });
  // Die im Baum gewählte Datei ist die geöffnete (auch nach „Abbrechen“ der Rückfrage)
  const rel = $derived(v?.rel ?? null);
  $effect(() => { if (rel && kt.ask === null) ui.selected = rel; });
  // Sichtfenster und Markierung gelten je Datei, die Lage je Map
  const curNr = $derived(v?.cur);   // eigener Wert: der Effekt darf nicht bei jedem neuen Stand laufen (sonst springt die Fläche nach jedem Strich zurück)
  $effect(() => { const r = rel; void curNr; if (!r) return; untrack(() => { if (ka.rel !== r) { ka.rel = r; ka.fenster = null; ka.markieren = false; } ka.fx = 0; ka.fy = 0; cursor = [0, 0]; if (rolle) { rolle.scrollLeft = 0; rolle.scrollTop = 0; } }); });
  // der gewählte Screen steht in der Leiste immer ganz da
  let leiste = $state<HTMLElement | undefined>();
  $effect(() => { void curNr; void flach; void kf; const l = leiste; if (!l) return; const id = requestAnimationFrame(() => { const e = l.querySelector<HTMLElement>("[aria-selected=true]"); if (!e) return; const a = e.offsetLeft - l.offsetLeft; if (a < l.scrollLeft) l.scrollLeft = a; else if (a + e.offsetWidth > l.scrollLeft + l.clientWidth) l.scrollLeft = a + e.offsetWidth - l.clientWidth; }); return () => cancelAnimationFrame(id); });
  // wird die Map kleiner, bleiben Cursor und Ansage in ihr
  const mapB = $derived(v?.map?.cellsW ?? 0), mapH = $derived(v?.map?.cellsH ?? 0);
  $effect(() => { const b = mapB, h = mapH; if (!b || !h) return; untrack(() => { if (cursor[0] >= b || cursor[1] >= h) cursor = [Math.min(cursor[0], b - 1), Math.min(cursor[1], h - 1)]; }); });
  const feld = $derived(!v ? 18 : v.palette.length > 64 ? 11 : v.palette.length > 16 ? 18 : 27);
  const masse = $derived(v?.map ? t("karten-groesse-chip", { w: String(v.mode === "tile" ? v.cols : v.map.cellsW), h: String(v.mode === "tile" ? v.rows : v.map.cellsH) }) : "");
  // Übersichtsleiste: nur für Maps, die größer als das Sichtfenster sind
  const ub = $derived(masse2 && gross ? uebersichtMasse(masse2, kf.b - 2 * POLSTER, kf.h < 340 ? kf.h - 60 : kf.h - 110) : null);
  const flach = $derived(kf.h < 340 || kf.b < 640);   // niedrig oder schmal: die Screens nur mit Namen
  // Hinweise der Prüfung (Scrollen, Speicher, Farbe): Sätze und die Stelle, zu der „Stelle zeigen“ springt
  const zahl = (n: number) => dezimal(n, currentLang());
  function hinweisText(h: KartenHinweis): string {
    const liste = (h.ranges ?? []).slice(0, 4).map(([a, b]) => (a === b ? String(a + 1) : `${a + 1}–${b + 1}`)).join(", ") + ((h.ranges?.length ?? 0) > 4 ? " …" : "");
    return t(`karten-hinweis-${h.id}`, { bytes: zahl(h.bytes ?? 0), limit: zahl(h.limit ?? 0), w: String(h.w ?? 0), h: String(h.h ?? 0), n: h.count ?? 0, zellen: (h.ranges ?? []).reduce((a, [von, bis]) => a + (bis - von + 1), 0), liste });
  }
  function zeige(h: KartenHinweis) { if (h.x === undefined || h.y === undefined || !masse2) return; cursor = [h.x, h.y]; fensterSetzen(h.x - masse2.fenster[0] / 2, h.y - masse2.fenster[1] / 2); }
  const hinweiseAnzahl = $derived(v?.hints.filter((h) => h.id !== "rundum").length ?? 0);
  const auswahlAlsKachel = () => { if (!v?.selection) return; const [x, y] = v.selection; void tileFromSelection(v.mode === "tile" ? (v.map?.origin[0] ?? 0) + x * v.tw : x, v.mode === "tile" ? (v.map?.origin[1] ?? 0) + y * v.th : y); };
  /** ② Datei-Aktionen: nur hier (DESIGN.md §4) */
  const datei = $derived<Gruppe[]>(!v ? [] : dateiaktionen({
    rel: v.rel, dirty: v.dirty,
    oeffnen: { label: t("karten-datei-oeffnen"), run: () => void pickBildschirm() },
    exportieren: () => { if (kt.docId !== null) void openExport(kt.docId); },
    speichern: () => void saveKarten(),
  }));
  /** ③ Werkzeugleiste: Modus · Setzen · Rückgängig, rechts die Ansicht */
  const werkzeuge = $derived<Gruppe[]>(!v ? [] : [
    { id: "modus", label: t("karten-modus"), aktionen: (["tile", "cell"] as const).map((m): Aktion => { const text = t(m === "tile" ? "karten-modus-kacheln" : "karten-modus-zellen"); return { id: `modus-${m}`, label: `${t("karten-modus")}: ${text}`, text, an: v.mode === m, data: { "data-act": `modus-${m}` }, run: () => void setMode2(m) }; }) },
    { id: "zeichnen", label: t("karten-werkzeuge"), aktionen: [
      ...v.tools.map((w): Aktion => ({ id: w.id, label: w.label, icon: WERKZEUGE[w.id]?.icon ?? "pen", taste: WERKZEUGE[w.id]?.key, an: v.tool === w.id, data: { "data-tool": w.id }, run: () => void setTool(w.id) })),
      ...(v.tool === "rect" ? [{ id: "gefuellt", label: t("karten-gefuellt"), icon: "rectfill", rang: 50, an: v.filled, data: { "data-ka": "gefuellt" }, run: () => void setFilled(!v.filled) } satisfies Aktion] : []),
    ] },
    { id: "verlauf", aktionen: [
      { id: "undo", label: t("cmd-rueckgaengig"), icon: "undo", rang: 80, gesperrt: !v.canUndo, data: { "data-act": "undo" }, run: () => void kartenUndo() },
      { id: "redo", label: t("cmd-wiederholen"), icon: "redo", rang: 80, gesperrt: !v.canRedo, data: { "data-act": "redo" }, run: () => void kartenRedo() },
    ] },
    { id: "ansicht", label: t("sprite-gruppe-ansicht"), rechts: true, aktionen: [
      ...(gross ? [{ id: "fenster", label: t("karten-fenster"), text: t("karten-fenster"), rang: 65, an: mitFenster, data: { "data-ka": "fenster" }, run: () => (ka.fenster = !mitFenster) } satisfies Aktion] : []),
      { id: "gitter", label: t("karten-gitter"), icon: "grid", rang: 60, an: gitter, data: { "data-ka": "gitter" }, run: () => (gitter = !gitter) },
      { id: "grenzen", label: t("karten-kachelgrenzen"), icon: "tilegrid", rang: 40, an: grenzen, data: { "data-ka": "grenzen" }, run: () => (grenzen = !grenzen) },
      { id: "zoomaus", label: t("karten-zoom-aus"), icon: "zoomout", rang: 70, data: { "data-ka": "zoom-aus" }, run: () => zoomSchritt(-1) },
      { id: "zoomwert", label: t("sprite-kurz-zoom"), text: t("sprite-zoom-text", { z: String(Math.round(zoom * 100)) }), anzeige: true, rang: 30, data: { "data-ka": "zoom-wert" } },
      { id: "zoomein", label: t("karten-zoom-ein"), icon: "zoomin", rang: 70, data: { "data-ka": "zoom-ein" }, run: () => zoomSchritt(1) },
      { id: "einpassen", label: t("karten-einpassen"), icon: "max", rang: 55, an: zoom === 1, data: { "data-ka": "einpassen" }, run: () => (zoom = 1) },
    ] },
  ]);
</script>

{#if !v}
  <div class="blank" data-ka="start">
    <Icon name="grid" size={28} />
    <h2>{t("karten-leer-titel")}</h2>
    {#if !ui.project}<p>{t("karten-leer-kein-projekt")}</p>
    {:else}
      <p>{t("karten-leer-text")}</p>
      {#if dateien.length}<ul class="files" aria-label={t("karten-dateien")}>{#each dateien as f (f)}<li><button type="button" class="btn" data-ka="open" onclick={() => void openKarten(f)}>{f}</button></li>{/each}</ul>{:else}<p class="dim small">{t("karten-keine-dateien")}</p>{/if}
      <div class="row"><button type="button" class="btn pri" onclick={() => void pickBildschirm()}>{t("karten-datei-oeffnen")}</button></div>
    {/if}
  </div>
{:else}
  <div class="huelle" data-ka="editor">
  <Rahmen fenster="karten" label={t("view-title-karten")} art={t("karten-karte-titel")} name={v.title} ungespeichert={v.dirty} {masse} {datei} {werkzeuge} listeTitel={t(v.mode === "tile" ? "karten-kacheln" : "karten-zeichen")} flaecheLabel={t("karten-flaeche-label")}>
    {#snippet liste()}
      {#if v.mode === "tile"}
        <div class="rk-kopf"><h3 class="kapitel">{t("karten-kacheln")}</h3><span class="rk-anzahl">{v.setRel ? v.setRel.split("/").pop() : "–"}</span></div>
        {#if v.setError}<p class="rk-text bad" role="alert" data-ka="satzfehler">{v.setError}</p>{/if}
        <div class="raster" role="listbox" aria-label={t("karten-kachelliste", { n: v.tiles.length })} data-ka="kacheln">
          {#each v.tiles as k (k.i)}{@const ab = abweichend.has(k.i)}{@const text = t(ab ? "karten-tile-abweichend" : "karten-kachel-ansage", { n: k.i, name: k.name })}<button type="button" role="option" class="kz" class:ab class:on={k.i === v.brush.tile} aria-selected={k.i === v.brush.tile} aria-label={text} use:hinweis={ab ? text : `${k.i} · ${k.name}`} data-ka="kachel" data-i={k.i} onclick={() => void selTile(k.i)}><img src={k.img} alt="" draggable="false" />{#if ab}<span class="marke" aria-hidden="true">!</span>{/if}</button>{/each}
        </div>
      {:else}
        <div class="rk-kopf"><h3 class="kapitel">{t("karten-zeichen")}</h3><span class="rk-anzahl">{v.charsets[v.reiter]?.split("/").pop() ?? "–"}</span></div>
        {#if v.charsets.length > 1}<Segment small label={t("karten-zeichensatz")} items={v.charsets.map((c, i) => ({ id: String(i), label: c.split("/").pop() ?? String(i) }))} value={String(v.reiter)} onselect={(id) => void setTab(Number(id))} />{/if}
        <div class="tbox" data-ka="tafel"><img src={v.tafel.img} alt="" draggable="false" />
          <div class="tcells" role="listbox" aria-label={t("karten-tafel-label", { n: v.tafel.n })} tabindex="-1" onkeydown={cTaste}>
            {#each Array.from({ length: v.tafel.n }, (_, i) => i) as c (c)}
              <!-- svelte-ignore a11y_click_events_have_key_events -->
              <div role="option" class="tz" class:on={c === v.brush.cell.code} bind:this={cz[c]} tabindex={c === cfokus ? 0 : -1} aria-selected={c === v.brush.cell.code} aria-setsize={v.tafel.n} aria-posinset={c + 1} aria-label={t("karten-zeichen-ansage", { n: c, hex: hex(c) })} use:hinweis={t("karten-zeichen-ansage", { n: c, hex: hex(c) })} data-ka="zeichen" data-c={c} onclick={() => cWaehle(c, true)}></div>
            {/each}
          </div>
        </div>
      {/if}
      {#if dateien.length > 1}
        <div class="rk-kopf"><h3 class="kapitel">{t("karten-dateien")}</h3><span class="rk-anzahl">{dateien.length}</span></div>
        <ul class="files" data-ka="files">{#each dateien as f (f)}<li><!-- design-ok: Dateiname, abgeschnitten --><button type="button" class="fbtn" class:on={f === v.rel} aria-current={f === v.rel ? "true" : undefined} onclick={() => void openKarten(f)} title={f}><Icon name="memory" size={14} /><span class="nm">{f.split("/").pop()}</span>{#if f === v.rel && v.dirty}<span class="udot" use:hinweis={t("sprite-ungespeichert")}>●</span>{/if}</button></li>{/each}</ul>
      {/if}
    {/snippet}

    {#snippet flaeche()}
      <div class="kf" data-ka="kf" use:beobachten={(b, h) => (kf = { b, h })}>
      {#if ub && !ub.senkrecht && v.map && masse2}
        <div class="ub-oben"><KartenUebersicht bild={v.map.overview} m={masse2} x={fpos[0]} y={fpos[1]} {mitFenster} {sicht} senkrecht={false} breite={ub.b} hoehe={ub.h} onfenster={(x, y) => fensterSetzen(x, y)} /></div>
      {/if}
      <div class="mitte">
      <div class="rk-pass rolle" class:gross data-ka="rolle" bind:this={rolle} onscroll={messen} use:rad use:beobachten={(b, h) => (platz = { b: b - 2 * POLSTER, h: h - 2 * POLSTER })}>
      {#if v.map && masse2}
        {@const cs = v.map.chunk}
        <div class="umlauf" data-ka="umlauf" style={`grid-template-columns:${gx * zelle}px auto ${gx * zelle}px;grid-template-rows:${gy * zelle}px auto ${gy * zelle}px`}>
        {#snippet geist(klasse: string, ox: number, oy: number, cw: number, rh: number)}
          <div class="geist {klasse}" data-ka="gegenrand" aria-hidden="true" style={`width:${cw * zelle}px;height:${rh * zelle}px;background:${v.map!.border}`}>
            <div class="grund" style={`left:${-ox * zelle}px;top:${-oy * zelle}px;width:${masse2!.w * zelle}px;height:${masse2!.h * zelle}px;background:${v.map!.bg}`}></div>
            {#each Object.values(stuecke.bilder) as st (`${st.cx}:${st.cy}`)}
              {@const l = (st.cx * cs - ox) * zelle}{@const o = (st.cy * cs - oy) * zelle}{@const bw = Math.min(cs, masse2!.w - st.cx * cs) * zelle}{@const bh = Math.min(cs, masse2!.h - st.cy * cs) * zelle}
              {#if l < cw * zelle && l + bw > 0 && o < rh * zelle && o + bh > 0}<img src={st.img} alt="" draggable="false" style={`left:${l}px;top:${o}px;width:${bw}px;height:${bh}px`} />{/if}
            {/each}
            <span class="dunkel geist-ab"></span>
          </div>
        {/snippet}
        {#if gx}<div class="gz gl">{@render geist("gl", masse2.w - gx, -masse2.rand, gx, masse2.h + 2 * masse2.rand)}</div>{/if}
        {#if gy}<div class="gz go">{@render geist("go", -masse2.rand, masse2.h - gy, masse2.w + 2 * masse2.rand, gy)}</div>{/if}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
        <div class="buehne" data-ka="buehne" style={`width:${(masse2.w + 2 * masse2.rand) * zelle}px;height:${(masse2.h + 2 * masse2.rand) * zelle}px;background:${v.map.border}`} bind:this={buehne} role="application" tabindex="0" aria-label={t("karten-flaeche-aria", { w: v.map.cellsW, h: v.map.cellsH })}
          onpointerdown={down} onpointermove={move} onpointerup={up} onkeydown={taste} oncopy={(e) => { e.preventDefault(); void bearbeiten("c"); }} oncut={(e) => { e.preventDefault(); void bearbeiten("x"); }} onpaste={(e) => { e.preventDefault(); void bearbeiten("v"); }} oncontextmenu={(e) => e.preventDefault()}>
          <div class="grund" style={`${px(masse2.rand, masse2.rand, masse2.w, masse2.h)};background:${v.map.bg}`}></div>
          {#each Object.values(stuecke.bilder) as st (`${st.cx}:${st.cy}`)}
            <img data-ka="stueck" data-cx={st.cx} data-cy={st.cy} src={st.img} alt="" draggable="false" style={px(masse2.rand + st.cx * v.map.chunk, masse2.rand + st.cy * v.map.chunk, Math.min(v.map.chunk, masse2.w - st.cx * v.map.chunk), Math.min(v.map.chunk, masse2.h - st.cy * v.map.chunk))} />
          {/each}
          <div class="ebene" style={px(masse2.rand, masse2.rand, masse2.w, masse2.h)} aria-hidden="true">
            {#if gitter}<span class="raster1" style={`background-size:${zelle}px ${zelle}px`}></span>{/if}
            {#if grenzen && v.mode === "tile"}<span class="raster2" style={`left:${v.map.origin[0] * zelle}px;top:${v.map.origin[1] * zelle}px;right:0;bottom:0;background-size:${v.tw * zelle}px ${v.th * zelle}px`}></span>{/if}
            {#each eigenKaesten as k (`${k.x},${k.y}`)}<span class="ek" style={px(k.x, k.y, v.tw, v.th)}></span>{/each}
            {#each abweichKaesten as k (`${k.x},${k.y}`)}<span class="abw" data-ka="abweichend" style={px(k.x, k.y, v.tw, v.th)}></span>{/each}
            {#each live as [x, y], i (i)}<span class="lz" style={px(x, y, 1, 1)}></span>{/each}
            {#each formEinheiten as u (u[0] + "," + u[1])}{@const k = einheitKasten(u)}<span class="lz fz" data-ka="vorschau" style={`left:${k.l}%;top:${k.t}%;width:${k.w}%;height:${k.h}%`}></span>{/each}
            {#if gummiKasten}<span class="gk" style={`left:${gummiKasten.l}%;top:${gummiKasten.t}%;width:${gummiKasten.w}%;height:${gummiKasten.h}%`}></span>{/if}
            {#if auswahlKasten}<span class="ak" data-ka="auswahl" style={`left:${auswahlKasten.l}%;top:${auswahlKasten.t}%;width:${auswahlKasten.w}%;height:${auswahlKasten.h}%`}></span>{/if}
            {#if mitFenster}
              {@const fw = Math.min(masse2.fenster[0], masse2.w)}{@const fh = Math.min(masse2.fenster[1], masse2.h)}
              <span class="dunkel" style={px(0, 0, masse2.w, fpos[1])}></span><span class="dunkel" style={px(0, fpos[1] + fh, masse2.w, masse2.h - fpos[1] - fh)}></span>
              <span class="dunkel" style={px(0, fpos[1], fpos[0], fh)}></span><span class="dunkel" style={px(fpos[0] + fw, fpos[1], masse2.w - fpos[0] - fw, fh)}></span>
              <span class="sf" data-ka="sichtfenster" style={px(fpos[0], fpos[1], fw, fh)}></span>
            {/if}
            <span class="cu" style={px(cursor[0], cursor[1], 1, 1)}></span>
          </div>
          {#if mitFenster}
            <button type="button" class="sf-griff" data-ka="fenstergriff" style={`left:${(masse2.rand + fpos[0]) * zelle}px;top:${(masse2.rand + fpos[1]) * zelle}px`} aria-label={t("karten-fenster-griff", { w: masse2.fenster[0], h: masse2.fenster[1] })}
              onpointerdown={griffUnten} onpointermove={griffZug} onpointerup={(e) => { griff = null; e.stopPropagation(); }} onpointercancel={() => (griff = null)} onkeydown={griffTaste}><Icon name="select" size={12} />{masse2.fenster[0]} × {masse2.fenster[1]}</button>
          {/if}
        </div>
        {#if gx}<div class="gz gr">{@render geist("gr", 0, -masse2.rand, gx, masse2.h + 2 * masse2.rand)}</div>{/if}
        {#if gy}<div class="gz gu">{@render geist("gu", -masse2.rand, 0, masse2.w + 2 * masse2.rand, gy)}</div>{/if}
        </div>
      {/if}
      </div>
      {#if ub && ub.senkrecht && v.map && masse2}
        <div class="ub-rechts"><KartenUebersicht bild={v.map.overview} m={masse2} x={fpos[0]} y={fpos[1]} {mitFenster} {sicht} senkrecht breite={ub.b} hoehe={Math.max(40, platz.h)} onfenster={(x, y) => fensterSetzen(x, y)} /></div>
      {/if}
      </div>
      <div class="streifen" class:flach>
        <div class="levels" bind:this={leiste} role="listbox" aria-label={t("karten-levels-label")} data-ka="levels">
          {#each v.screens as s (s.i)}
            <button type="button" role="option" class="lv" class:on={s.i === v.cur} aria-selected={s.i === v.cur} data-ka="level" data-i={s.i} use:hinweis={`${s.name} · ${s.w} × ${s.h}`} onclick={() => void selScreen(s.i)} use:dragSource={() => ({ kind: "level", id: String(s.i), label: s.name })} use:dropTarget={() => ({ accept: (p) => p.kind === "level" && Number(p.id) !== s.i, drop: (p) => void screenOrder(Number(p.id), s.i) })}>{#if !flach}<img src={s.img} alt="" draggable="false" />{/if}<span>{s.name}</span></button>
          {/each}
        </div>
        <button type="button" class="lv plus" data-ka="level-neu" onclick={() => void screenNew()}><Icon name="plus" size={14} /><span>{t("karten-neues-level")}</span></button>
        <span class="luecke"></span>
        <div class="aktionen">
          {#each [{ k: "level-dup", icon: "copy", text: "karten-level-dupl", aus: false, run: screenDup }, { k: "level-loeschen", icon: "trash", text: "karten-level-loeschen", aus: v.screens.length < 2, run: screenDelete },
            { k: "level-vor", icon: "arrl", text: "karten-level-vor", aus: v.cur < 1, run: () => screenMove(-1) }, { k: "level-zurueck", icon: "arrr", text: "karten-level-zurueck", aus: v.cur >= v.screens.length - 1, run: () => screenMove(1) }] as a (a.k)}
            <Tooltip text={t(a.text)}><button type="button" class="ibtn" data-ka={a.k} aria-label={t(a.text)} disabled={a.aus} onclick={() => void a.run()}><Icon name={a.icon} size={16} /></button></Tooltip>
          {/each}
        </div>
      </div>
      </div>
    {/snippet}

    {#snippet seite()}
      <Kasten titel={t("karten-kasten-werkzeug")} art="werkzeug">
        {#if v.tool === "select" || v.selection}
          <div class="rk-reihe" role="group" aria-label={t("karten-auswahl")}>
            {#if v.tool === "select"}<button type="button" class="btn" data-act="alles-waehlen" onclick={() => void bearbeiten("a")}>{t("karten-alles-auswaehlen")}</button>{/if}
            {#if v.selection}
              <button type="button" class="btn" data-act="auswahl-stempel" disabled={v.mode !== "tile"} onclick={() => void selectionCopy()}>{t("karten-auswahl-stempel")}</button>
              <button type="button" class="btn" data-act="auswahl-kachel" onclick={auswahlAlsKachel}>{t("karten-auswahl-kachel")}</button>
              <button type="button" class="btn" data-act="auswahl-leeren" onclick={() => void selectionClear()}>{t("karten-auswahl-leeren")}</button>
            {/if}
          </div>
          <hr />
        {/if}
        {#if v.mode === "cell"}
          {#if v.colorMode !== "none"}<p class="rk-text dim">{t("karten-zeichenfarbe")}</p><ColorGrid palette={v.palette} value={v.brush.color} label={t("karten-zeichenfarbe")} onselect={(i) => void brushColor(i)} size={feld} />{/if}
          <Switch checked={bit7} label={t("karten-bit7")} onchange={(on) => { bit7 = on; void setBit7(on); }} />
          <hr />
        {/if}
        <h4 class="kapitel">{t("karten-ebenen")}</h4>
        <Switch checked={v.layers.tiles} label={t("karten-ebene-kacheln")} onchange={(on) => void setLayers(on, undefined)} />
        <Switch checked={v.layers.cells} label={t("karten-ebene-zellen")} onchange={(on) => void setLayers(undefined, on)} />
        {#if v.propDefs.length}
          <Switch checked={v.brush.prop !== null} label={t("karten-eigenschaften-zeigen")} onchange={(on) => void showProp(on ? v.propDefs[0]!.bit : null)} />
          {#if v.brush.prop !== null}<div class="umbruch"><Segment small label={t("karten-eigenschaft")} items={v.propDefs.map((p) => ({ id: String(p.bit), label: p.name }))} value={String(v.brush.prop)} onselect={(id) => void showProp(Number(id))} /></div>{/if}
        {/if}
        {#if v.projectNorm}<div class="rk-zeile"><span class="rk-dim">{t("karten-ansicht")}</span><Segment small label={t("sprite-ansicht")} items={normen} value={v.norm} onselect={(id) => void setNorm(id)} /></div>{/if}
      </Kasten>

      <Kasten titel={t("karten-karte-titel")} art="dokument">
        {#if v.map}
          <label class="rk-feld"><span class="rk-dim">{t("karten-name")}</span><input class="inp" data-ka="name" bind:value={nameFeld} onblur={umbenennen} onkeydown={(e) => e.key === "Enter" && umbenennen()} /></label>
          <div class="rk-feld"><span class="rk-dim">{t("karten-kachelsatz")}</span>
            <Auswahl value={v.setRel ?? ""} label={t("karten-kachelsatz")} data={{ "data-ka": "satz" }} optionen={v.sets.map((s) => ({ id: s, label: s }))} onchange={(s) => void setTileSet(String(s))} /></div>
          <div class="rk-feld"><span class="rk-dim">{t("karten-groesse")}</span>
            <div class="umbruch" data-ka="einheit"><Segment small label={t("karten-einheit")} items={[{ id: "zellen", label: t("karten-einheit-zellen") }, { id: "bildschirme", label: t("karten-einheit-bildschirme") }]} value={ka.einheit} onselect={(e) => (ka.einheit = e as "zellen" | "bildschirme")} /></div>
            <div class="rk-reihe">
              {#if ka.einheit === "zellen"}<Zahlenfeld value={gw} min={1} max={4096} label={t("karten-breite")} breite={56} data={{ "data-ka": "breite" }} onchange={(n) => { gw = Math.round(n); groesseSetzen(); }} />×<Zahlenfeld value={gh} min={1} max={4096} label={t("karten-hoehe")} breite={56} data={{ "data-ka": "hoehe" }} onchange={(n) => { gh = Math.round(n); groesseSetzen(); }} />
              {:else}<Zahlenfeld value={inSchirmen(gw, schirm[0]!)} min={0.1} max={Math.floor(4096 / schirm[0]!)} label={t("karten-breite-bildschirme")} breite={56} data={{ "data-ka": "breite-bildschirme" }} onchange={(n) => { gw = Math.round(n * schirm[0]!); groesseSetzen(); }} />×<Zahlenfeld value={inSchirmen(gh, schirm[1]!)} min={0.1} max={Math.floor(4096 / schirm[1]!)} label={t("karten-hoehe-bildschirme")} breite={56} data={{ "data-ka": "hoehe-bildschirme" }} onchange={(n) => { gh = Math.round(n * schirm[1]!); groesseSetzen(); }} />{/if}
            </div>
            <div class="rk-reihe"><button type="button" class="btn" data-ka="anbauen" onclick={() => (anbauenOffen = true)}>{t("karten-anbauen")}</button></div></div>
          <div class="rk-feld"><span class="rk-dim">{t("karten-ursprung")}</span>
            <div class="rk-reihe"><Zahlenfeld value={gox} min={0} max={4096} label={t("karten-ursprung-x")} breite={56} data={{ "data-ka": "ursprung-x" }} onchange={(n) => { gox = n; groesseSetzen(); }} />,<Zahlenfeld value={goy} min={0} max={4096} label={t("karten-ursprung-y")} breite={56} data={{ "data-ka": "ursprung-y" }} onchange={(n) => { goy = n; groesseSetzen(); }} /></div></div>
          <h4 class="kapitel">{t("karten-farben")}</h4>
          {#each rollen as r (r.id)}{#if v.map.colors[r.id] !== undefined}<p class="rk-text dim">{t(r.label)}</p><ColorGrid palette={v.palette} value={v.map.colors[r.id]!} label={t(r.label)} onselect={(i) => void screenColor(r.id, i)} size={feld} />{/if}{/each}
        {/if}
      </Kasten>

      <KartenScroll {v} {feld} />

      <Kasten titel={t("karten-kasten-speicher")} art="info">
        <p class="rk-text" data-ka="bank">{v.title}<span class="rk-dim"> · {t("karten-bank-levels", { n: v.screens.length })}</span></p>
        <dl class="rk-werte" data-ka="speicher">
          <dt>{t("karten-speicher-map")}</dt><dd>{t("karten-byte", { n: zahl(v.memory.map) })}</dd>
          <dt>{t("karten-speicher-maps")}</dt><dd>{t("karten-byte", { n: zahl(v.memory.maps) })}</dd>
          <dt>{t("karten-speicher-satz")}</dt><dd>{t("karten-byte", { n: zahl(v.memory.tileset) })}</dd>
          <dt>{t("karten-speicher-summe")}</dt><dd data-ka="summe">{t("karten-byte", { n: zahl(v.memory.maps + v.memory.tileset) })}</dd>
        </dl>
        {#if v.scroll.limit > 0}
          <div class="balken" class:ueber={v.memory.maps + v.memory.tileset > v.scroll.limit} aria-hidden="true"><span style={`width:${Math.min(100, ((v.memory.maps + v.memory.tileset) / v.scroll.limit) * 100)}%`}></span></div>
          <p class="small dim">{t("karten-speicher-grenze", { n: zahl(Math.round(v.scroll.limit / 102.4) / 10) })}</p>
        {/if}
        <p class="small dim">{t("karten-speicher-ohne")}</p>
        <h4 class="kapitel">{t("karten-pruefung")}</h4>
        <ul class="pruef" data-ka="pruefung">
          {#if v.setError}<li class="bad">{v.setError}</li>{:else}<li class="ok">{t("karten-pruefung-satz-ok")}</li>{/if}
          {#if v.map && v.map.patches > 0}<li class="rk-dim">{t("karten-pruefung-patches", { n: v.map.patches })}</li>{/if}
          {#each v.hints as h (h.id)}
            <li class:warn={h.id !== "rundum"} data-ka="pruefhinweis" data-id={h.id}><span>{#if h.id !== "rundum"}<span aria-hidden="true">⚠&nbsp;</span>{/if}{hinweisText(h)}</span>
              {#if h.x !== undefined}<button type="button" class="btn" data-ka="stelle" onclick={() => zeige(h)}>{t("karten-stelle-zeigen")}</button>{/if}
              {#if h.id === "farbe"}<button type="button" class="btn tgl" class:on={ka.markieren} aria-pressed={ka.markieren} data-ka="markieren" onclick={() => (ka.markieren = !ka.markieren)}>{t("karten-markieren")}</button>{/if}
            </li>
          {/each}
        </ul>
      </Kasten>
    {/snippet}

    {#snippet fuss()}
      <span class="ansage karten-fuss" role="status" aria-live="polite" data-ka="ansage"><span class="lang">{ansage}</span><span class="kurz">{ansageKurz}</span></span>
      {#if mitFenster}<span class="lage" data-ka="fensterlage"><span class="lang">{t("karten-fenster-lage", { x: String(fpos[0] + 1), y: String(fpos[1] + 1) })}</span><span class="kurz">{t("karten-fenster-lage-kurz", { x: String(fpos[0] + 1), y: String(fpos[1] + 1) })}</span></span>{/if}
      <span class="nr" class:weicht={mitFenster} data-ka="fuss">{t("karten-fuss", { n: v.cur + 1, m: v.screens.length })}{#if v.status}{" · " + v.status}{/if}</span>
      {#if hinweiseAnzahl}<span class="rk-warn nr" data-ka="hinweise-zahl">⚠ {t("karten-hinweise", { n: hinweiseAnzahl })}</span>{/if}
    {/snippet}
  </Rahmen>
  </div>
{/if}

{#if anbauenOffen && v?.map}<KartenAnbauen bind:open={anbauenOffen} {v} bind:einheit={ka.einheit} />{/if}

{#if neuOpen && v?.ask}
  <Dialog bind:open={neuOpen} title={t("karten-neue-kachel-titel")}>
    {#snippet children()}
      {#if v!.ask!.dup !== null}<p class="small" data-ka="dup">{t("karten-neue-kachel-dup", { n: v!.ask!.dup })}</p>
      {:else}<label class="rk-feld"><span class="rk-dim">{t("karten-neue-kachel-name")}</span><input class="inp" data-ka="kachel-name" bind:value={askName_} onchange={() => void askName(askName_)} /></label>{/if}
      {#if v!.ask!.aligned}<Switch checked={v!.ask!.replace} label={t("karten-neue-kachel-ersetzen")} onchange={(on) => void askReplace(on)} />
      {:else}<p class="small dim">{t("karten-neue-kachel-nicht-ausgerichtet")}</p>{/if}
    {/snippet}
    {#snippet footer()}
      <button type="button" class="btn" data-ka="kachel-abbrechen" onclick={() => void askNo()}>{t("dialog-abbrechen")}</button>
      <button type="button" class="btn pri" data-ka="kachel-ok" onclick={() => void askYes()}>{t("karten-neue-kachel-ok")}</button>
    {/snippet}
  </Dialog>
{/if}

{#if askOpen}
  <Dialog bind:open={askOpen} title={t("karten-frage-titel")}>
    {#snippet children()}<p>{t("sprite-frage-text", { name: v?.title ?? "" })}</p>{/snippet}
    {#snippet footer()}
      <button type="button" class="btn" onclick={() => void answerAsk("cancel")}>{t("dialog-abbrechen")}</button>
      <button type="button" class="btn" data-ask="discard" onclick={() => void answerAsk("discard")}>{t("close-verwerfen")}</button>
      <button type="button" class="btn pri" data-ask="save" onclick={() => void answerAsk("save")}>{t("close-speichern")}</button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .blank { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: var(--s-2); color: var(--dim); text-align: center; padding: var(--s-4); }
  .blank h2 { color: var(--text); font-size: var(--fs-5); } .blank p { max-width: 420px; } .row { display: flex; gap: var(--s-2); flex-wrap: wrap; } .files { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--s-1); }
  .huelle { flex: 1; min-width: 0; min-height: 0; display: flex; }
  .raster { display: grid; grid-template-columns: repeat(auto-fill, minmax(52px, 1fr)); gap: var(--s-1); padding: var(--s-1); flex: none; }
  .kz { padding: var(--s-1); border-radius: var(--r-ctl); background: var(--raise); border: 2px solid transparent; cursor: pointer; } .kz img { display: block; width: 100%; image-rendering: pixelated; border-radius: var(--s-1); } .kz.on { border-color: var(--accent); } .kz:hover { background: var(--hover); }
  .tbox { position: relative; width: 100%; flex: none; background: var(--schwarz); border-radius: var(--r-sm); overflow: hidden; } .tbox img { display: block; width: 100%; height: auto; image-rendering: pixelated; }
  .tcells { position: absolute; inset: 0; display: grid; grid-template-columns: repeat(16, 1fr); grid-auto-rows: 1fr; } .tz { cursor: pointer; } .tz.on { outline: 2px solid var(--accent); outline-offset: -2px; } .tz:hover { background: var(--weiss-18); } .tz:focus-visible { outline: 2px solid var(--accent2); outline-offset: -2px; }
  .fbtn { display: flex; align-items: center; gap: var(--s-2); width: 100%; min-height: var(--h-ctl); padding: 0 var(--s-2); border-radius: var(--r-ctl); color: var(--text); text-align: left; } .fbtn:hover { background: var(--hover); } .fbtn.on { background: var(--accentbg); color: var(--accent2); }
  .nm { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } .udot { color: var(--warn); }
  /* Fläche: Übersichtsleiste (nur große Maps), Rollbereich mit der Map (der einzige), Leiste der Maps */
  .kf { flex: 1; min-width: 0; min-height: 0; display: flex; flex-direction: column; }
  .ub-oben { flex: none; display: flex; justify-content: center; padding: var(--s-2) var(--s-3) 0; min-width: 0; }
  .mitte { flex: 1; min-width: 0; min-height: 0; display: flex; }
  .ub-rechts { flex: none; display: flex; align-items: center; padding: var(--s-3) var(--s-3) var(--s-3) 0; }
  .rolle { overflow-anchor: none; } .rolle.gross:focus-within { box-shadow: inset 0 0 0 2px var(--accent2); }
  .buehne { position: relative; border-radius: var(--r-sm); overflow: hidden; touch-action: none; outline: none; cursor: crosshair; }
  .grund { position: absolute; }
  .umlauf { display: grid; } .umlauf > .buehne { grid-column: 2; grid-row: 2; }
  .gz { overflow: hidden; border-radius: var(--r-sm); } .gl { grid-column: 1; grid-row: 2; } .gr { grid-column: 3; grid-row: 2; } .go { grid-column: 2; grid-row: 1; } .gu { grid-column: 2; grid-row: 3; }
  .geist { position: relative; overflow: hidden; pointer-events: none; } .geist img { position: absolute; display: block; image-rendering: pixelated; } .geist-ab { position: absolute; inset: 0; }
  .buehne img { position: absolute; display: block; image-rendering: pixelated; pointer-events: none; }
  .dunkel { background: color-mix(in srgb, var(--schwarz) 40%, transparent); }
  .sf { border: 2px solid var(--accent); box-shadow: 0 0 0 1px var(--weiss); }
  .sf-griff { position: absolute; display: inline-flex; align-items: center; gap: var(--s-1); padding: 0 var(--s-2); height: 20px; font-size: var(--fs-1); white-space: nowrap; background: var(--accent-fill); color: var(--on-accent); border-radius: 0 0 var(--r-sm) 0; cursor: move; touch-action: none; }
  .abw { background: repeating-linear-gradient(45deg, var(--warn) 0 2px, transparent 2px 6px); outline: 2px solid var(--warn); outline-offset: -2px; }
  @media (forced-colors: active) { .sf { border-color: Highlight; } .abw { outline-color: CanvasText; } }
  .ebene { position: absolute; pointer-events: none; } .ebene span { position: absolute; box-sizing: border-box; }
  .lz { background: color-mix(in srgb, var(--accent) 55%, transparent); outline: 1px solid var(--accent); outline-offset: -1px; } .gk { border: 2px dashed var(--accent2); background: color-mix(in srgb, var(--accent) 18%, transparent); } .ak { border: 2px solid var(--weiss); mix-blend-mode: difference; }
  .ek { background: color-mix(in srgb, var(--warn) 45%, transparent); outline: 1px solid var(--warn); outline-offset: -1px; } .cu { outline: 1px solid var(--weiss-85); outline-offset: -1px; }
  .raster1 { inset: 0; background-image: linear-gradient(to right, var(--weiss-18) 1px, transparent 1px), linear-gradient(to bottom, var(--weiss-18) 1px, transparent 1px); } .raster2 { background-image: linear-gradient(to right, rgba(255,214,10,0.7) 1px, transparent 1px), linear-gradient(to bottom, rgba(255,214,10,0.7) 1px, transparent 1px); } /* design-ok: Rasterfarbe der Map-Zellen (Datenfarbe, gelb auf allen Tile-Farben sichtbar) */
  .streifen { flex: none; display: flex; align-items: center; gap: var(--s-2); padding: var(--s-2) var(--s-3); background: var(--card); min-width: 0; border-top: 1px solid var(--line); }
  .levels { flex: 0 1 auto; min-width: 0; display: flex; gap: var(--s-2); overflow-x: auto; }
  .luecke { flex: 1; }
  .aktionen { flex: none; display: flex; gap: var(--s-1); }
  .flach { padding-top: var(--s-1); padding-bottom: var(--s-1); } .flach .lv { width: auto; max-width: 140px; min-height: var(--h-ctl); justify-content: center; padding: 0 var(--s-2); } .flach .lv.plus { max-width: none; flex-direction: row; gap: var(--s-1); }
  .lv { flex: none; width: 96px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: var(--s-1); padding: var(--s-1); border-radius: var(--r-ctl); border: 2px solid transparent; background: transparent; color: var(--dim); cursor: pointer; font-size: var(--fs-1); } .lv img { width: 100%; max-height: 46px; object-fit: contain; border-radius: var(--r-sm); image-rendering: pixelated; display: block; }
  .lv span { max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .lv.on { border-color: var(--accent); color: var(--text); } .lv:hover { background: var(--hover); } .lv.plus { justify-content: center; border: 1px dashed var(--line2); }
  .umbruch :global(.seg) { flex-wrap: wrap; }
  .kz { position: relative; } .kz.ab { border-style: dashed; border-color: var(--warn); } .marke { position: absolute; top: 1px; right: 1px; min-width: 14px; border-radius: var(--r-pill); background: var(--card); color: var(--warn); font-size: var(--fs-1); font-weight: 700; line-height: 14px; text-align: center; }
  .balken { height: 6px; border-radius: var(--r-pill); background: var(--card); overflow: hidden; } .balken span { display: block; height: 100%; background: var(--accent); } .balken.ueber span { background: var(--warn); }
  .warn { color: var(--warn); } .pruef li { display: flex; flex-direction: column; align-items: flex-start; gap: var(--s-1); } p.small { margin: 0; }
  /* Die Fußzeile ist eine Zeile: bei wenig Breite stehen die kurzen Fassungen da, „Screen n von m“ weicht dem Sichtfenster (die Leiste darüber zeigt ihn). Als Container-Abfrage, ohne Messung. */
  :global([data-rahmen="fuss"]:has(.karten-fuss)) { container: kartenfuss / inline-size; }
  .kurz { display: none; }
  @container kartenfuss (max-width: 719px) { .lang, .nr.weicht { display: none; } .kurz { display: inline; } }
  .ansage { flex: 0 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; } .nr { flex: none; } .lage { flex: none; }
  .small { font-size: var(--fs-2); margin: 0; } .dim { color: var(--dim); } .bad { color: var(--err); } .ok { color: var(--ok); }
  .pruef { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--s-1); font-size: var(--fs-2); }
</style>
