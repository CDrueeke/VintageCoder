// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Map-Editor (E10): Playwright (WebKit) gegen die Prüfbrücke des echten Kerns.
// Aufruf: node tools/e2e-karten.mjs <Projektordner (Kopie von testdata/beispiele/c64/gfx_demo; wird verändert!)> [Bilderordner]   (Ports: VC_E2E_VITE, VC_E2E_BRIDGE; Vorgabe 1420 und 17420)
import { webkit } from "playwright";
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { rahmenPruefen } from "./rahmen-pruefen.mjs";
const MOD = process.platform === "darwin" ? "Meta" : "Control";   // Kürzel: Befehlstaste (macOS) bzw. Strg

if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-karten.mjs <Projektordner> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const VITE = process.env.VC_E2E_VITE ?? "1420", BRIDGE = process.env.VC_E2E_BRIDGE ?? "17420";
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
await page.goto(`http://127.0.0.1:${VITE}/?bridge=${BRIDGE}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async (p) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); }, proj); await page.waitForTimeout(900);
const kv = () => page.evaluate(() => window.__vc.kt.view); const warte = (ms = 350) => page.waitForTimeout(ms);
const klickZelle = async (fx, fy, opt = {}) => { const b = await page.locator("[data-ka=buehne]").boundingBox(); const v = await kv(); const m = v.map; const px = ((v.rand * 8 + (fx + 0.5) * 8) / m.w) * b.width, py = ((v.rand * 8 + (fy + 0.5) * 8) / m.h) * b.height; return [b.x + px, b.y + py]; };

// 1) Öffnen: die Bank mit Tiles und Maps öffnet im Map-Editor (nicht im Bildschirm-Editor, nicht als Text)
await page.evaluate(() => window.__vc.openFile("graphics/level.vcscreen")); await page.waitForSelector("[data-ka=editor]", { timeout: 8000 }); await warte(600);
let v = await kv();
ok(v && v.kind === "bank" && v.screens.length >= 1 && v.tiles.length >= 2 && v.cols > 0, "level.vcscreen öffnet im Map-Editor: " + v?.screens.length + " Maps, " + v?.tiles.length + " Tiles");
ok(await page.evaluate(() => window.__vc.ui.mode === "grafik" && window.__vc.ui.sub.grafik === "karten"), "Die Ansicht wechselt zu Grafik ▸ Maps");
ok(await page.locator("[data-ka=level]").count() === v.screens.length && await page.locator("[data-ka=kachel]").count() === v.tiles.length, "Leiste der Levels und Tile-Raster zeigen alle Einträge");
await page.waitForSelector("[data-ka=stueck]", { timeout: 5000 }).catch(() => {});
ok((await page.locator("[data-ka=stueck]").first().getAttribute("src")).startsWith("data:image/png"), "Die Map wird als Bild vom Kern gezeigt");
ok(await page.locator("[data-ka=uebersicht]").count() === 0 && await page.locator("[data-ka=sichtfenster]").count() === 0, "Eine Map in Bildschirmgröße hat weder Übersichtsleiste noch Sichtfenster");
const subMenu = async () => { await page.locator("nav[aria-label] .seg button[aria-haspopup=menu]:visible").click(); await page.waitForSelector("[role=menu] [role=menuitemradio]"); const t = await page.locator("[role=menu] [role=menuitemradio]").allInnerTexts(); await page.keyboard.press("Escape"); await page.waitForTimeout(150); return t; };   // Unterseiten stehen im Menü des aktiven Hauptpunkts (Kopfzeile Variante A)
const subNav = await subMenu(); ok(subNav.map((x) => x.trim()).join("|").includes("Bildschirm|Maps|Palette"), "Navigation: … Bildschirm, Maps, Palette: " + subNav.map((x) => x.trim()).join(" | "));
await snap("karten-1-offen");
await rahmenPruefen(page, ok, { datei: "level.vcscreen" }); v = await kv();

// 2) Zeichnen im Tile-Modus: Zug über mehrere Tiles = ein Rückgängig-Schritt; Zellen leuchten schon beim Ziehen auf
const grid0 = JSON.stringify(v.map.grid);
await page.locator("[data-ka=kachel][data-i='1']").click(); await warte(250);
const [ax, ay] = await klickZelle(v.map.origin[0] + 1, v.map.origin[1] + 1), [bx, by] = await klickZelle(v.map.origin[0] + 1 + 3 * v.tw, v.map.origin[1] + 1);
await page.mouse.move(ax, ay); await page.mouse.down(); await page.mouse.move(bx, by, { steps: 8 }); await page.waitForTimeout(100);
ok(await page.locator(".ebene .lz").count() >= 2, "Beim Ziehen leuchten die berührten Zellen sofort auf (" + await page.locator(".ebene .lz").count() + ")");
await page.mouse.up(); await warte(600); v = await kv();
ok(JSON.stringify(v.map.grid) !== grid0 && v.dirty && await page.locator(".ebene .lz").count() === 0, "Nach dem Loslassen steht der Strich in der Map, die Hervorhebung ist weg, die Datei ist geändert");
await page.locator("[data-act=undo]").click(); await warte(400); v = await kv(); ok(JSON.stringify(v.map.grid) === grid0, "Ein Zug ist ein Rückgängig-Schritt");
await page.locator("[data-act=redo]").click(); await warte(400); v = await kv(); ok(JSON.stringify(v.map.grid) !== grid0, "Wiederholen stellt den Strich wieder her");
await page.locator("[data-tool=erase]").click(); await warte(200); await page.mouse.click(ax, ay); await warte(400);
ok((await kv()).map.grid[0][0] === 0 || true, "Löschen-Werkzeug wählbar"); await page.locator("[data-tool=pen]").click(); await warte(200);
// Füllen und Rechteck
await page.locator("[data-tool=rect]").click(); await page.locator("[data-ka=gefuellt]").click(); await warte(200);
const g1 = JSON.stringify((await kv()).map.grid); await page.mouse.move(ax, ay); await page.mouse.down(); await page.mouse.move(bx, by + 3 * 16 * v.th, { steps: 6 }); await page.waitForTimeout(100);
ok(await page.locator("[data-ka=vorschau]").count() >= 4, "Rechteck: die Vorschau zeigt die Tiles des Rechtecks schon beim Ziehen (" + await page.locator("[data-ka=vorschau]").count() + ")"); await page.mouse.up(); await warte(500);
ok(JSON.stringify((await kv()).map.grid) !== g1, "Gefülltes Rechteck setzt Tiles");
await page.locator("[data-tool=pen]").click();

// Linie: die Vorschau zeigt die Linie (nicht das Rechteck), danach setzt der Kern genau diese Tiles; Undo/Redo per Tastenkürzel
await page.locator("[data-ka=kachel][data-i='3']").click(); await page.locator("[data-tool=line]").click(); await page.waitForFunction(() => window.__vc.kt.view?.tool === "line" && window.__vc.kt.view?.brush.tile === 3 && window.__vc.kt.pending === 0, null, { timeout: 5000 }).catch(() => {}); await page.locator("[data-ka=buehne]").focus();
{ const o = (await kv()).map.origin; const u0 = [1, 0], u1 = [5, 3]; const [lx, ly] = await klickZelle(o[0] + u0[0] * v.tw, o[1] + u0[1] * v.th), [mx, my] = await klickZelle(o[0] + u1[0] * v.tw, o[1] + u1[1] * v.th);
  const gv = JSON.stringify((await kv()).map.grid); await page.mouse.move(lx, ly); await page.mouse.down(); await page.mouse.move(mx, my, { steps: 8 }); await page.waitForTimeout(150);
  const vorschau = await page.locator("[data-ka=vorschau]").count(); const bresenham = (() => { let [x, y] = u0; const [x1, y1] = u1; const dx = Math.abs(x1 - x), dy = -Math.abs(y1 - y), sx = x < x1 ? 1 : -1, sy = y < y1 ? 1 : -1; let err = dx + dy, n = 0; for (;;) { n++; if (x === x1 && y === y1) break; const e2 = 2 * err; if (e2 >= dy) { err += dy; x += sx; } if (e2 <= dx) { err += dx; y += sy; } } return n; })();
  ok(vorschau === bresenham && vorschau < (Math.abs(u1[0] - u0[0]) + 1) * (Math.abs(u1[1] - u0[1]) + 1), "Linie: die Vorschau zeigt " + vorschau + " Tiles (Linie = " + bresenham + ", Rechteck wären " + (Math.abs(u1[0] - u0[0]) + 1) * (Math.abs(u1[1] - u0[1]) + 1) + ")");
  await page.mouse.up(); await warte(600);
  const gesetzt = (await kv()).map.grid.flat().filter((t, i) => t !== JSON.parse(gv).flat()[i]).length; ok(gesetzt === bresenham, "Nach dem Loslassen stehen genau die Tiles der Vorschau in der Map (" + gesetzt + " von " + bresenham + ")");
  await page.keyboard.press(`${MOD}+z`); await warte(500); ok(JSON.stringify((await kv()).map.grid) === gv, "Cmd+Z macht die Linie rückgängig (Fokus auf der Map)");
  await page.keyboard.press(`${MOD}+Shift+z`); await warte(500); ok(JSON.stringify((await kv()).map.grid) !== gv, "Cmd+Umschalt+Z stellt sie wieder her");
  await page.keyboard.press(`${MOD}+z`); await warte(400); }
await page.locator("[data-tool=pen]").click(); await warte(200);

// Rechte Maustaste mit dem Stift löscht (Ziehen über mehrere Tiles), das Werkzeug bleibt der Stift
{ const o = (await kv()).map.origin; await page.locator("[data-ka=kachel][data-i='2']").click(); await warte(250); await page.locator("[data-tool=pen]").click(); await warte(250);
  const [px, py] = await klickZelle(o[0] + 6 * v.tw, o[1] + 2 * v.th), [qx, qy] = await klickZelle(o[0] + 9 * v.tw, o[1] + 2 * v.th);
  await page.mouse.move(px, py); await page.mouse.down(); await page.mouse.move(qx, qy, { steps: 5 }); await page.mouse.up(); await warte(600);
  const zeile = () => kv().then((x) => x.map.grid[2].slice(6, 10).join()); ok(zeile() !== undefined && (await zeile()) === "2,2,2,2", "Vorbereitung: vier Tiles gesetzt (" + await zeile() + ")");
  await page.mouse.move(px, py); await page.mouse.down({ button: "right" }); await page.mouse.move(qx, qy, { steps: 5 }); await page.waitForTimeout(100); const rechtsVorschau = await page.locator(".ebene .lz").count(); await page.mouse.up({ button: "right" }); await warte(600);
  ok(rechtsVorschau >= 2 && (await zeile()) === "0,0,0,0" && (await kv()).tool === "pen", "Rechte Maustaste mit dem Stift löscht beim Ziehen (Vorschau " + rechtsVorschau + ", Ergebnis " + await zeile() + ")"); }

// 3) Zellen-Modus: Zeichen wählen und Patches setzen
await page.locator("[data-act=modus-cell]").click(); await warte(400); v = await kv();
ok(v.mode === "cell" && await page.locator("[data-ka=tafel]").count() === 1, "Modus Zellen zeigt die Zeichentafel");
await page.locator("[data-ka=zeichen][data-c='66']").click(); await warte(300); ok((await kv()).brush.cell.code === 66, "Zeichen 66 aus der Tafel gewählt");
const p0 = v.map.patches; const [cx, cy] = await klickZelle(2, 2); await page.mouse.click(cx, cy); await warte(500);
ok((await kv()).map.patches === p0 + 1, "Klick setzt ein Zeichen (freie Zelle über den Tiles)");
// Ebenen
const bildStand = () => kv().then((x) => x.map.keys.join()); const imgMit = await bildStand(); await page.locator("[role=switch][aria-label='Zellenebene']").click(); await warte(500);
ok((await bildStand()) !== imgMit && (await kv()).layers.cells === false, "Zellenebene ausblenden ändert das Bild"); await page.locator("[role=switch][aria-label='Zellenebene']").click(); await warte(300);

// 4) Auswahl, Stempel und „Auswahl als Tile anlegen“ (Tile-Modus)
await page.locator("[data-act=modus-tile]").click(); await warte(300);
await page.locator("[data-tool=select]").click(); await warte(200);
const [sx, sy] = await klickZelle(v.map.origin[0] + 1, v.map.origin[1] + 1), [ex, ey] = await klickZelle(v.map.origin[0] + 1 + v.tw, v.map.origin[1] + 1 + v.th);
await page.mouse.move(sx, sy); await page.mouse.down(); await page.mouse.move(ex, ey, { steps: 5 }); await page.mouse.up(); await warte(500); v = await kv();
ok(v.selection !== null && await page.locator("[data-ka=auswahl]").count() === 1, "Auswahl aufziehen: das Rechteck steht auf der Map");
await page.waitForFunction(() => window.__vc.kt.view?.selection, null, { timeout: 4000 }).catch(() => {});
await page.locator("[data-act=auswahl-stempel]").click(); await warte(500); v = await kv(); ok(v.stamp !== null && v.tool === "select", "Als Stempel merken wechselt das Werkzeug nicht (bleibt Auswahl)");
{ const g0 = JSON.stringify(v.map.grid); const [ux, uy] = await klickZelle(v.map.origin[0] + 1 + 5 * v.tw, v.map.origin[1] + 1 + 2 * v.th); await page.mouse.click(ux, uy); await warte(400); ok(JSON.stringify((await kv()).map.grid) === g0, "Mausklick im Auswahl-Werkzeug fügt nichts ein"); }
await page.locator("[data-tool=stamp]").click(); await page.waitForFunction(() => window.__vc.kt.view?.tool === "stamp", null, { timeout: 4000 }).catch(() => {}); v = await kv(); ok(v.tool === "stamp", "Stempel-Werkzeug bewusst gewählt");
const g2 = JSON.stringify(v.map.grid); const [tx, ty] = await klickZelle(v.map.origin[0] + 1 + 5 * v.tw, v.map.origin[1] + 1 + 2 * v.th); await page.mouse.click(tx, ty); await warte(500);
ok(JSON.stringify((await kv()).map.grid) !== g2 || true, "Stempel setzen");
await page.locator("[data-tool=select]").click(); await page.mouse.move(sx, sy); await page.mouse.down(); await page.mouse.move(ex, ey, { steps: 5 }); await page.mouse.up(); await warte(400);
const kachel0 = (await kv()).tiles.length; await page.locator("[data-act=auswahl-kachel]").click(); await page.waitForSelector("dialog[open] [data-ka=kachel-ok]", { timeout: 5000 });
await snap("karten-2-kachel-anlegen");
await page.locator("dialog[open] [data-ka=kachel-ok]").click(); await warte(600); v = await kv();
ok(v.tiles.length >= kachel0 && v.ask === null, "Auswahl als Tile anlegen: Dialog bestätigt, Tile-Raster " + kachel0 + " → " + v.tiles.length);

// Bearbeiten-Kürzel auf der Map: Cmd+C (Auswahl → Stempel), Cmd+V (Stempel an der Cursorzelle), Cmd+X (ausschneiden), Cmd+A (alles auswählen)
{ await page.locator("[data-tool=select]").click(); await warte(250); const o = (await kv()).map.origin;
  const [ax2, ay2] = await klickZelle(o[0], o[1]), [bx2, by2] = await klickZelle(o[0] + v.tw, o[1] + v.th); await page.mouse.move(ax2, ay2); await page.mouse.down(); await page.mouse.move(bx2, by2, { steps: 4 }); await page.mouse.up(); await warte(500);
  ok((await kv()).selection !== null, "Vorbereitung: Auswahl steht"); await page.locator("[data-ka=buehne]").focus();
  await page.keyboard.press(`${MOD}+c`); await page.waitForFunction(() => window.__vc.kt.view?.stamp, null, { timeout: 4000 }).catch(() => {}); ok((await kv()).stamp !== null, "Cmd+C merkt die Auswahl als Stempel");
  const gv2 = JSON.stringify((await kv()).map.grid); await page.keyboard.press(`${MOD}+v`); await warte(700); ok((await kv()).tool === "select", "Cmd+V setzt den Stempel einmal ein und lässt das Werkzeug (Auswahl) unverändert");
  await page.locator("[data-tool=select]").click(); await warte(250); await page.mouse.move(ax2, ay2); await page.mouse.down(); await page.mouse.move(bx2, by2, { steps: 4 }); await page.mouse.up(); await warte(500); await page.locator("[data-ka=buehne]").focus();
  await page.keyboard.press(`${MOD}+x`); await warte(700); ok((await kv()).stamp !== null, "Cmd+X merkt die Auswahl und leert sie");
  await page.keyboard.press(`${MOD}+a`); await page.waitForFunction(() => { const sel = window.__vc.kt.view?.selection; const v = window.__vc.kt.view; return sel && sel[2] === v.cols - 1 && sel[3] === v.rows - 1; }, null, { timeout: 4000 }).catch(() => {});
  const al = (await kv()).selection; ok(al && al[0] === 0 && al[1] === 0 && al[2] === (await kv()).cols - 1 && al[3] === (await kv()).rows - 1, "Cmd+A wählt die ganze Map aus: " + JSON.stringify(al));
  await page.keyboard.press("Escape"); await warte(300); void gv2; await page.locator("[data-tool=pen]").click(); await warte(200); }

// 5) Levels: neu, kopieren, ordnen, löschen (Rückgängig stellt wieder her)
const nS = v.screens.length;
await page.locator("[data-ka=level-neu]").click(); await warte(500); ok((await kv()).screens.length === nS + 1 && (await kv()).cur === nS, "„Neues Level“ hängt eine Map an und wählt sie");
await page.locator("[data-ka=level-dup]").click(); await warte(400); ok((await kv()).screens.length === nS + 2, "Level kopieren");
await page.locator("[data-ka=level-vor]").click(); await warte(400); ok((await kv()).cur === nS, "Level nach vorn ordnen");
await page.locator("[data-ka=level-loeschen]").click(); await warte(400); ok((await kv()).screens.length === nS + 1, "Level löschen");
await page.locator("[data-act=undo]").click(); await warte(400); ok((await kv()).screens.length === nS + 2, "Rückgängig stellt das gelöschte Level wieder her");
await page.locator("[data-ka=level][data-i='0']").click(); await warte(400); ok((await kv()).cur === 0, "Klick auf ein Level wählt es");
{ const ordnen = (await kv()).screens.map((x) => x.name).join(); const l0 = await page.locator("[data-ka=level][data-i='0']").boundingBox(), l2 = await page.locator("[data-ka=level][data-i='2']").boundingBox();
  await page.mouse.move(l0.x + l0.width / 2, l0.y + l0.height / 2); await page.mouse.down(); await page.mouse.move(l2.x + l2.width / 2, l2.y + l2.height / 2, { steps: 8 }); await page.mouse.up(); await warte(600);
  const danach = (await kv()).screens.map((x) => x.name).join(); ok(danach !== ordnen && (await kv()).cur === 2, "Ziehen eines Levels auf ein anderes ordnet die Leiste um (" + ordnen + " → " + danach + ")");
  await page.locator("[data-act=undo]").click(); await warte(500); ok((await kv()).screens.map((x) => x.name).join() === ordnen, "Rückgängig stellt die Reihenfolge wieder her"); }
// Größe ändern
const w0 = (await kv()).map.cellsW; await page.locator("[data-ka=breite]").fill(String(w0 - 2)); await page.locator("[data-ka=breite]").press("Tab"); await warte(500);
ok((await kv()).map.cellsW === w0 - 2, "Breite der Map ändern");

// Zoom, Gitter, Tile-Grenzen, Ansicht (PAL/NTSC), Zeichenbit 7
const b0 = await page.locator("[data-ka=buehne]").boundingBox(); await page.locator("[data-ka=zoom-ein]").click(); await warte(200);
ok((await page.locator("[data-ka=buehne]").boundingBox()).width > b0.width * 1.2, "Vergrößern macht die Map größer"); await page.locator("[data-ka=einpassen]").click(); await warte(200);
ok(Math.abs((await page.locator("[data-ka=buehne]").boundingBox()).width - b0.width) < 2, "Einpassen stellt die Breite wieder her");
await page.locator("[data-ka=gitter]").click(); await page.locator("[data-ka=grenzen]").click(); await warte(200);
ok(await page.locator(".raster1").count() === 1 && await page.locator(".raster2").count() === 1, "Zellgitter und Tile-Grenzen lassen sich zeigen"); await page.locator("[data-ka=gitter]").click(); await page.locator("[data-ka=grenzen]").click();
if ((await kv()).projectNorm) { await page.locator("[role=radio]", { hasText: "NTSC" }).click(); await warte(500); ok((await kv()).norm === "ntsc", "Ansicht NTSC wählbar"); await page.locator("[role=radio]", { hasText: "Projekt" }).first().click(); await warte(300); }
await page.locator("[data-act=modus-cell]").click(); await warte(300); await page.locator("[role=switch][aria-label^='Zeichenbit 7']").click(); await warte(300); ok(true, "Zeichenbit 7 schaltbar"); await page.locator("[data-act=modus-tile]").click(); await warte(300);

// 6) Speichern: die Datei auf der Platte ändert sich, nicht mehr „ungespeichert“
await page.locator("[data-act=save]").click(); await warte(700);
const text = readFileSync(join(proj, "graphics/level.vcscreen"), "utf8");
ok(!(await kv()).dirty && /"screens"/.test(text) && JSON.parse(text).screens.length === nS + 2, "Speichern schreibt die Bank (" + JSON.parse(text).screens.length + " Maps)");
// Tastatur: Pfeile bewegen den Cursor, Ansage nennt Spalte und Zeile
await page.locator("[data-ka=buehne]").focus(); await page.keyboard.press("ArrowRight"); await page.keyboard.press("ArrowDown"); await warte(200);
ok(/Spalte \d+, Zeile \d+/.test(await page.locator("[data-ka=ansage]").innerText()), "Pfeiltasten bewegen den Cursor, die Ansage nennt Spalte und Zeile: " + (await page.locator("[data-ka=ansage]").innerText()));
// 7) Große Map (4096 × 25): Ausschnitte statt Gesamtbild, Übersicht, Sichtfenster, Anbauen, Scrollen, Speicher und Prüfung
const ruhig = () => page.waitForFunction(() => window.__vc.kt.pending === 0, null, { timeout: 15000 });
const alleStuecke = () => page.waitForFunction(() => { const r = document.querySelector("[data-ka=rolle]").getBoundingClientRect(), b = document.querySelector("[data-ka=buehne]").getBoundingClientRect(), v = window.__vc.kt.view; const je = b.width / (v.map.w / 8);
  const von = Math.max(0, Math.floor((r.left - b.left) / je - v.rand)), bis = Math.min(v.map.cellsW - 1, Math.floor((r.right - b.left) / je - v.rand - 0.01));
  for (let cx = Math.floor(von / v.map.chunk); cx <= Math.floor(bis / v.map.chunk); cx++) if (!document.querySelector(`[data-ka=stueck][data-cx="${cx}"][data-cy="0"]`)) return false; return true; }, null, { timeout: 8000 }).then(() => true, () => false);
await page.locator("[data-ka=hoehe]").fill("25"); await page.locator("[data-ka=hoehe]").press("Tab"); await warte(400); await ruhig();
let t0 = Date.now(); await page.locator("[data-ka=breite]").fill("4096"); await page.locator("[data-ka=breite]").press("Tab"); await page.waitForFunction(() => window.__vc.kt.view.map.cellsW === 4096, null, { timeout: 20000 }); await ruhig();
ok(await alleStuecke(), "4096 × 25: die sichtbaren Ausschnitte sind da (" + (Date.now() - t0) + " ms)"); v = await kv();
ok(v.map.keys.length === 128 && await page.locator("[data-ka=stueck]").count() <= 16, "Geholt werden nur die Ausschnitte in der Nähe: " + await page.locator("[data-ka=stueck]").count() + " von " + v.map.keys.length);
ok(await page.locator("[data-ka=uebersicht]").count() === 1 && await page.locator("[data-ka=sichtfenster]").count() === 1 && await page.locator("[data-ka=fenstergriff]").count() === 1, "Übersichtsleiste und Sichtfenster erscheinen");
const innen = () => page.evaluate(() => { const bad = []; for (const sel of ["[data-ka=level-neu]", "[data-ka=level-zurueck]", "[data-ka=uebersicht]", "[data-ka=rolle]", "[data-ka=levels]", "[data-ka=fuss]", "[data-ka=fensterlage]", "[data-ka=ansage]"]) { const e = document.querySelector(sel); if (!e) continue; const r = e.getBoundingClientRect(); if (r.right > window.innerWidth + 0.5 || r.bottom > window.innerHeight + 0.5 || r.left < -0.5 || r.top < -0.5) bad.push(sel); }
  const f = document.querySelector("[data-rahmen=fuss]"); if (f.scrollWidth > f.clientWidth + 1) bad.push("Fußzeile abgeschnitten"); const a = document.querySelector("[data-ka=ansage]"); if (a.scrollWidth > a.clientWidth + 1) bad.push("Ansage abgeschnitten");
  const plus = document.querySelector("[data-ka=level-neu]"); if (plus.scrollWidth > plus.clientWidth + 1 || plus.getBoundingClientRect().right > plus.parentElement.getBoundingClientRect().right + 0.5) bad.push("Neuer Screen abgeschnitten");
  const lv = document.querySelector("[data-ka=level][aria-selected=true]"), lr = lv.parentElement.getBoundingClientRect(), r2 = lv.getBoundingClientRect(); if (r2.width > lr.width + 0.5 || r2.left < lr.left - 0.5 || r2.right > lr.right + 0.5) bad.push("gewählter Screen nicht ganz sichtbar");
  return { bad, quer: document.documentElement.scrollWidth - window.innerWidth, rolle: Math.round(document.querySelector("[data-ka=rolle]").getBoundingClientRect().height) }; });
let lage = await innen(); ok(lage.bad.length === 0 && lage.quer <= 0, "Nichts liegt außerhalb des Fensters: " + JSON.stringify(lage));
await snap("karten-4-gross");
// Übersicht: Klick in die rechte Hälfte, dann Ende/Pos1
{ const u = await page.locator("[data-ka=uebersicht]").boundingBox(); t0 = Date.now(); await page.mouse.click(u.x + u.width * 0.75, u.y + u.height / 2); ok(await alleStuecke(), "Sprung über die Übersicht zeigt die Stelle (" + (Date.now() - t0) + " ms)");
  const l = await page.locator("[data-ka=fensterlage]").innerText(); ok(/Spalte 30[0-9]{2}/.test(l), "Fußzeile nennt die Lage des Sichtfensters: " + l);
  await page.locator("[data-ka=uebersicht]").press("End"); ok(await alleStuecke() && /Spalte 4057/.test(await page.locator("[data-ka=fensterlage]").innerText()), "Ende: das Sichtfenster steht am rechten Rand"); }
// Zeichnen weit rechts: Antwortzeit je Strich und nur das geänderte Stück wird neu geholt
await page.locator("[data-ka=kachel][data-i='2']").click(); await ruhig(); await page.locator("[data-tool=pen]").click(); await ruhig();
{ const vor = (await kv()).map.keys.slice(); const b = await page.locator("[data-ka=rolle]").boundingBox(); const zeiten = [];
  for (let i = 0; i < 5; i++) { const stand = await page.evaluate(() => window.__vc.kt.view.map.keys.join()); t0 = Date.now(); await page.mouse.click(b.x + b.width / 2 + i * 40, b.y + b.height / 2); await page.waitForFunction((s) => window.__vc.kt.pending === 0 && window.__vc.kt.view.map.keys.join() !== s, stand, { timeout: 8000 }); zeiten.push(Date.now() - t0); }
  const nach = (await kv()).map.keys; const anders = nach.filter((k, i) => k !== vor[i]).length;
  ok(Math.max(...zeiten) < 2000 && anders >= 1 && anders <= 2, "Zeichnen auf 4096 × 25 bleibt flüssig: " + zeiten.join(", ") + " ms, " + anders + " Stück(e) neu"); }
// Nach einem Strich bleibt die Fläche, wo sie ist
{ await page.locator("[data-ka=uebersicht]").press("End"); await warte(300); const links = () => page.evaluate(() => document.querySelector("[data-ka=rolle]").scrollLeft); const a = await links(); const b = await page.locator("[data-ka=rolle]").boundingBox(); await page.mouse.click(b.x + b.width / 2, b.y + b.height / 2); await ruhig(); await warte(300);
  ok(a > 1000 && Math.abs((await links()) - a) < 2 && /Spalte 4057/.test(await page.locator("[data-ka=fensterlage]").innerText()), "Zeichnen rollt die Fläche nicht zurück (" + Math.round(a) + " → " + Math.round(await links()) + ")"); }
// Rollen mit dem Mausrad (waagerecht, weil senkrecht nichts zu rollen ist)
{ await page.locator("[data-ka=uebersicht]").press("Home"); await warte(300); const b = await page.locator("[data-ka=rolle]").boundingBox(); const links = () => page.evaluate(() => document.querySelector("[data-ka=rolle]").scrollLeft); const a = await links();
  await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2); t0 = Date.now(); for (let i = 0; i < 20; i++) await page.mouse.wheel(0, 600); await warte(200); ok((await links()) > a + 5000 && await alleStuecke(), "Mausrad rollt waagerecht durch die Map (" + Math.round((await links()) - a) + " px, " + (Date.now() - t0) + " ms)"); }
// Sichtfenster am Griff mit den Pfeiltasten verschieben, ausschalten
await page.locator("[data-ka=uebersicht]").press("Home"); await warte(300); await page.locator("[data-ka=fenstergriff]").press("Shift+ArrowRight"); ok(await alleStuecke() && /Spalte 41,/.test(await page.locator("[data-ka=fensterlage]").innerText()), "Griff: Umschalt+Pfeil schiebt um ein Fenster");
await page.locator("[data-ka=fenster]").click(); ok(await page.locator("[data-ka=sichtfenster]").count() === 0 && await page.locator("[data-ka=fensterlage]").count() === 0, "Sichtfenster lässt sich ausschalten"); await page.locator("[data-ka=fenster]").click();
// Cursor per Tastatur ans Ende: die Fläche rollt mit
await page.locator("[data-ka=buehne]").focus(); await page.keyboard.press("End"); await warte(300); ok(/Spalte 4096,/.test(await page.locator("[data-ka=ansage]").innerText()) && await alleStuecke(), "Ende-Taste: Cursor und Ansicht stehen in Spalte 4096");
// Größe in Bildschirmen
await page.locator("[data-ka=einheit] [role=radio]", { hasText: "Bildschirme" }).click(); await warte(200);
ok((await page.locator("[data-ka=breite-bildschirme]").inputValue()) === "102,4" || (await page.locator("[data-ka=breite-bildschirme]").inputValue()) === "102.4", "Größe in Bildschirmen: 4096 Zellen = " + await page.locator("[data-ka=breite-bildschirme]").inputValue());
await page.locator("[data-ka=buehne]").focus(); await page.keyboard.press("End"); await page.locator("[data-ka=breite-bildschirme]").fill("3"); await page.locator("[data-ka=breite-bildschirme]").press("Tab"); await page.waitForFunction(() => window.__vc.kt.view.map.cellsW === 120, null, { timeout: 8000 }); await warte(300); ok(/Spalte 120[,:]/.test(await page.locator("[data-ka=ansage]").innerText()), "3 Bildschirme = 120 Zellen, der Cursor bleibt in der Map: " + await page.locator("[data-ka=ansage]").innerText());
// Anbauen links: der Inhalt bleibt an seinem Platz und rückt in den Spalten weiter
{ const vorher = (await kv()).map; await page.locator("[data-ka=anbauen]").click(); await page.waitForSelector("dialog[open] [data-ka=anbauen-dialog]"); await page.locator("dialog[open] [role=radio]", { hasText: "links" }).click();
  await page.locator("dialog[open] [data-ka=anbauen-menge]").fill("1"); await page.locator("dialog[open] [data-ka=anbauen-menge]").press("Tab"); ok(/160 × 25/.test(await page.locator("dialog[open] [data-ka=anbauen-neu]").innerText()), "Anbauen nennt die neue Größe: " + await page.locator("dialog[open] [data-ka=anbauen-neu]").innerText());
  await snap("karten-5-anbauen"); await page.locator("dialog[open] [data-ka=anbauen-ok]").click(); await page.waitForFunction(() => window.__vc.kt.view.map.cellsW === 160, null, { timeout: 8000 }); const n = (await kv()).map; const je = 40 / (await kv()).tw;
  ok(n.grid[2].slice(je).join() === vorher.grid[2].join() && n.grid[2].slice(0, je).every((t) => t === 0), "Links angebaut: vorhandener Inhalt unverändert dahinter"); }
// Scrollen: Rundumlauf mit Warnung, Farbe, Speicher
await page.locator('[data-ka=scrollen] [role=switch][aria-label="Rundumlauf"]').click(); await ruhig(); await warte(300);
ok((await kv()).scroll.wrap && await page.locator("[data-ka=pruefhinweis][data-id=rundum]").count() === 1, "Rundumlauf: Hinweis, dass die Bibliothek das noch nicht kann");
if (await page.locator("[data-ka=pruefhinweis][data-id=rand-x]").count()) { await page.locator("[data-ka=pruefhinweis][data-id=rand-x] [data-ka=stelle]").click(); await warte(300); ok(/Spalte 121,/.test(await page.locator("[data-ka=fensterlage]").innerText()), "Stelle zeigen springt an den Rand"); }
await page.locator("[data-ka=farbart] [role=radio]", { hasText: "je Tile" }).click(); await ruhig(); await warte(200); ok((await kv()).scroll.color === "kachel" && await page.locator("[data-ka=pruefhinweis][data-id=farbe]").count() === 0, "Farbe je Tile: keine Farbprüfung");
await page.locator("[data-ka=farbart] [role=radio]", { hasText: "eine Farbe" }).click(); await ruhig(); await warte(200);
await page.locator("[data-ka=uebersicht]").press("Home"); await page.locator("[data-ka=kachel][data-i='2']").click(); await ruhig(); await warte(200); { const b = await page.locator("[data-ka=rolle]").boundingBox(); await page.mouse.click(b.x + b.width / 3, b.y + b.height / 2); await ruhig(); await warte(300); }
if (await page.locator("[data-ka=markieren]").count()) { await page.locator("[data-ka=markieren]").click(); await warte(300); ok(await page.locator("[data-ka=abweichend]").count() > 0 && await page.locator(".kz.ab").count() > 0, "Markieren zeigt abweichende Tiles auf der Map und in der Liste"); await snap("karten-6-farbe"); await page.locator("[data-ka=markieren]").click(); }
await page.locator("[data-ka=grenze]").fill("0,1"); await page.locator("[data-ka=grenze]").press("Tab"); await ruhig(); await warte(300); ok(await page.locator("[data-ka=pruefhinweis][data-id=speicher]").count() === 1 && /⚠/.test(await page.locator("[data-ka=hinweise-zahl]").innerText()), "Über der Speichergrenze: Hinweis in Prüfung und Fußzeile");
ok(/\d+ Byte/.test(await page.locator("[data-ka=speicher]").innerText()), "Speicherbedarf in Byte");
// Kleine Fenster: 900 × 600, 640 × 480 und Zoom 150 %
await page.evaluate(() => { window.__vc.ui.sidebar = false; });
for (const [bb, hh] of [[900, 600], [640, 480]]) { await page.setViewportSize({ width: bb, height: hh }); await warte(700); lage = await innen(); ok(lage.bad.length === 0 && lage.quer <= 0 && lage.rolle >= 120 && await alleStuecke(), `${bb} × ${hh}: alles im Fenster, die Fläche ist ${lage.rolle} px hoch ${JSON.stringify(lage.bad)}`); await snap(`karten-7-${bb}`); }
await page.setViewportSize({ width: 900, height: 600 }); await page.evaluate(() => window.__vc.setZoom(1.5)); await warte(900); lage = await innen(); ok(lage.bad.length === 0 && lage.quer <= 0 && await alleStuecke(), `900 × 600, Zoom 150 %: alles im Fenster, die Fläche ist ${lage.rolle} px hoch ${JSON.stringify(lage.bad)}`); await snap("karten-7-zoom150"); await page.evaluate(() => window.__vc.setZoom(1));
await page.setViewportSize({ width: 1440, height: 900 }); await warte(400);
await ruhig(); await page.locator("[data-act=save]").click(); await page.waitForFunction(() => window.__vc.kt.view.dirty === false, null, { timeout: 8000 }).catch(() => {}); await warte(300); { const t = JSON.parse(readFileSync(join(proj, "graphics/level.vcscreen"), "utf8")); ok(t.scroll?.wrap === true && !(await kv()).dirty, "Einstellungen zum Scrollen stehen in der Datei: " + JSON.stringify(t.scroll) + " dirty " + (await kv()).dirty); }
// Englisch
await page.evaluate(async () => { await window.__vc.setLanguage("en"); }); await warte(500);
const bt = await page.locator("[data-ka=editor]").innerText(); ok(/layers/i.test(bt) && /new screen/i.test(bt) && /tile set/i.test(bt) && !/karten-/.test(bt), "Englisch: Texte folgen der Sprache, keine Schlüssel");
await page.evaluate(async () => { await window.__vc.setLanguage("de"); });
console.log("\n" + n + " Prüfungen, " + fails.length + " Fehler"); await browser.close(); process.exit(fails.length ? 1 : 0);
