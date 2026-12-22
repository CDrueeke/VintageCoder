// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest „Dialoge und Überlagerungen bleiben im Fenster“ (dev#100): bei 900 × 600 und Zoom 1,0 / 1,5 / 2,0 (`setZoom` der App) liegt jeder Dialog ganz im Fenster,
// Titel und Fußknöpfe sind sichtbar und anklickbar, jedes Bedienelement ist (höchstens durch Rollen) erreichbar, nichts läuft waagerecht über.
// Dasselbe für Befehlspalette, Menüs der Kopfzeile, Auswahllisten in Dialogen, Kontextmenüs und Meldungen.
// Aufruf: node tools/e2e-zoomdialoge.mjs <Kopie testdata/beispiele/c64/sprite_demo> <Kopie examples/c64/hello_basic> [Bilderordner]
// (Vite und `vintagecoder` mit VC_TESTBRIDGE, VC_TEST_NO_SPAWN=1, VC_NO_SAVE=1 müssen laufen; Ports VC_E2E_VITE / VC_E2E_BRIDGE; VC_E2E_BROWSER=chromium misst wie WebView2)
import * as pw from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

const [proj, basic, shots] = process.argv.slice(2);
if (!proj || !basic) { console.error("Aufruf: node tools/e2e-zoomdialoge.mjs <sprite_demo> <hello_basic> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const ENGINE = process.env.VC_E2E_BROWSER ?? "webkit";
const browser = await pw[ENGINE].launch();
const W = 900, H = 600;
const page = await (await browser.newContext({ viewport: { width: W, height: H } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const warte = (ms) => page.waitForTimeout(ms);
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`);
await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
const vc = (f, a) => page.evaluate(f, a);
await vc(async () => { await window.__vc.setLanguage("de"); window.__vc.setTheme("dark"); });

/** Das oberste Überlagerungselement (`sel`) liegt ganz im Fenster; alles Bedienbare darin ist erreichbar */
const pruefen = (sel) => page.evaluate((sel) => {
  const alle = [...document.querySelectorAll(sel)].filter((e) => e.getClientRects().length);
  const d = alle.at(-1); if (!d) return { fehlt: true };
  const W = window.innerWidth, H = window.innerHeight, probleme = [];
  const r = d.getBoundingClientRect();
  const fr = (x) => `[${Math.round(x.left)},${Math.round(x.top)}–${Math.round(x.right)},${Math.round(x.bottom)}]`;
  const drin = (x) => x.left >= -1 && x.top >= -1 && x.right <= W + 1 && x.bottom <= H + 1;
  if (!drin(r)) probleme.push(`ragt aus dem Fenster ${fr(r)}`);
  for (const b of d.querySelectorAll(".db")) if (b.scrollWidth > b.clientWidth + 1) probleme.push(`Körper läuft waagerecht über (${b.scrollWidth} > ${b.clientWidth})`);
  const rollbar = (e) => { const s = getComputedStyle(e); return /(auto|scroll)/.test(s.overflowX + s.overflowY); };
  let gezaehlt = 0;
  for (const el of d.querySelectorAll(".dh, button, input:not([type=hidden]), select, textarea, a[href], [role=tab], [role=switch], [role=option], [role^=menuitem], [tabindex='0']")) {
    const cs = getComputedStyle(el); if (cs.visibility !== "visible" || Number(cs.opacity) === 0 || cs.pointerEvents === "none") continue;
    let q = el.getBoundingClientRect(); if (!el.getClientRects().length || q.width <= 1 || q.height <= 1 || el.closest(".sr-only") || (el.closest("details:not([open])") && !el.closest("summary"))) continue;
    gezaehlt++;
    const fest = !!el.closest(".dh, .df");   // Titel und Fußknöpfe: ohne Rollen sichtbar
    const kette = []; for (let p = el.parentElement; p; p = p.parentElement) kette.push([p, p.scrollLeft, p.scrollTop]);
    if (!fest) { el.scrollIntoView({ block: "nearest", inline: "nearest" }); for (const [p, l, t] of kette) if (!rollbar(p) || p === document.documentElement || p === document.body) { p.scrollLeft = l; p.scrollTop = t; } }
    q = el.getBoundingClientRect();
    const x = q.left + q.width / 2, y = q.top + Math.min(q.height / 2, 14), h = document.elementFromPoint(x, y);
    if (!(h && (el === h || el.contains(h) || h.closest("label")?.contains(el)))) probleme.push(`${(el.getAttribute("aria-label") || el.textContent?.trim().replace(/\s+/g, " ") || el.tagName).slice(0, 30)} ${fr(q)} ${h ? "verdeckt" : "außerhalb"}`);
    for (const [p, l, t] of kette) { p.scrollLeft = l; p.scrollTop = t; }
  }
  return { probleme, gezaehlt };
}, sel);

const bild = async (name, z) => { if (shots && z > 1) await page.screenshot({ path: join(shots, `${ENGINE}-zoom${z}-${name.replace(/[^a-z0-9]+/gi, "-")}.png`) }); };
const pruefe = async (name, z, sel) => {
  await warte(350);
  const m = await pruefen(sel);
  ok(!m.fehlt && m.probleme.length === 0, `${W}×${H} Zoom ${z} ${name}: ${m.fehlt ? "erscheint nicht" : `im Fenster, ${m.gezaehlt} Elemente erreichbar${m.probleme.length ? ` – ${m.probleme.slice(0, 8).join(" | ")}` : ""}`}`);
  await bild(name, z);
};
const zumachen = async () => {
  for (let i = 0; i < 3; i++) { if (!(await page.locator("dialog[open], .pal, .popup, .ctx").count())) return; await page.keyboard.press("Escape"); await warte(250); }
  await vc(() => { for (const d of document.querySelectorAll("dialog[open]")) d.close(); document.body.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true })); }); await warte(250);
};
/** Auswahllisten des offenen Dialogs: liegen im Fenster und am Knopf */
const auswahllisten = async (name, z) => {
  const k = page.locator("dialog[open] [role=combobox]:visible");
  if (!(await k.count())) return;
  await k.first().scrollIntoViewIfNeeded(); await k.first().click(); await warte(300);
  await pruefe(`${name}, Auswahlliste`, z, ".popup[role=listbox]");
  const ab = await vc(() => { const l = document.querySelector(".popup[role=listbox]"), b = document.querySelector("[role=combobox][aria-expanded=true]"); if (!l || !b) return null; const a = l.getBoundingClientRect(), c = b.getBoundingClientRect(); return { dx: Math.max(0, a.left - c.right, c.left - a.right), dy: Math.max(0, a.top - c.bottom, c.top - a.bottom) }; });
  ok(!!ab && ab.dx <= 12 && ab.dy <= 12, `${W}×${H} Zoom ${z} ${name}: die Auswahlliste steht am Knopf (Abstand ${ab ? `${Math.round(ab.dx)}/${Math.round(ab.dy)}` : "?"} px)`);
  await page.keyboard.press("Escape"); await warte(200);
};

const cmd = (c) => () => vc((c) => { void window.__vc.runCommand(c); }, c);
const klick = (sel) => () => page.locator(sel).first().click();
/** [Name, Projekt, Vorbereitung, Öffnen, Aufräumen] */
const DIALOGE = [
  ["neues Projekt", proj, null, cmd("projekt_neu")],
  ["Projekt kopieren", proj, null, cmd("projekt_kopieren")],
  ["Projekt sichern", proj, null, cmd("paket_sichern")],
  ["Zahlenwerkzeuge", proj, null, cmd("zahlenwerkzeuge")],
  ["Feedback", proj, null, cmd("feedback")],
  ["Zeichensatz (Standard)", proj, null, cmd("std_zeichensatz")],
  ["Zeichensatz (PNG)", proj, null, cmd("zeichensatz_png")],
  ["Turbo bereitstellen", proj, null, () => vc(() => { Object.assign(window.__vc.dlg, { open: true, mode: "provide", src: "", check: null, checking: false, anyway: false, reduce: true, busy: false, error: "", done: null }); })],
  ["neue Diskette", proj, "nav:daten:disk", klick("[data-act=new]")],
  ["neues Sprite", proj, "nav:grafik:sprites", klick("[data-act=new]")],
  ["Animation aus Auswahl", proj, "nav:grafik:sprites", () => vc(async () => { await window.__vc.openFile("graphics/hero.vcsprite"); window.__vc.sp.animDialog = true; })],
  ["Export", proj, "nav:grafik:sprites", async () => { await vc(async () => { await window.__vc.openFile("graphics/hero.vcsprite"); }); await warte(500); await vc(() => { void window.__vc.runCommand("exportieren"); }); }],
  ["Vorschau groß", proj, "nav:grafik:sprites", async () => {   // ohne Animation gibt es die große Vorschau nicht: eine anlegen
    await vc(async () => { await window.__vc.openFile("graphics/hero.vcsprite"); }); await warte(500);
    if (!(await vc(() => window.__vc.sp.view?.anims?.length))) { await vc(() => { window.__vc.sp.animDialog = true; }); await page.locator("dialog[open] .btn.pri").click(); await warte(700); }
    await vc(() => { window.__vc.sp.previewDialog = true; });
  }],
  ["Willkommen", proj, "nav:code", () => vc(() => { window.__vc.wz.popup = true; })],
  ["Zeile wählen", proj, "nav:code", async () => { await vc(async () => { await window.__vc.openFile("sprite_demo.asm"); }); await warte(400); await vc(() => { void window.__vc.runCommand("gehe_zu_zeile"); }); }],
  ["BASIC umnummerieren", basic, "nav:code", async () => { await vc(async () => { await window.__vc.openFile("hello_basic.bas"); }); await warte(500); await vc(() => { void window.__vc.runCommand("basic_neu_nummerieren"); }); }],
  ["Rückfrage Löschen", proj, "nav:code", () => vc(() => { window.__vc.ui.selected = "sprite_demo.asm"; void window.__vc.runCommand("datei_loeschen"); })],
  // zuletzt: schließt das Projekt
  ["Alle Beispiele", proj, null, async () => { await vc(async () => { await window.__vc.runCommand("projekt_schliessen"); }); await warte(500); offen = ""; await page.locator("[data-start=beispiel]").click(); await page.locator("dialog[open] summary").first().click(); }],
];

let offen = "";
const projekt = async (p) => { if (offen === p) return; await vc(async (p) => { await window.__vc.openProject(p); }, p); await warte(900); offen = p; };
const geh = async (c) => { if (c) await vc((c) => { void window.__vc.runCommand(c); }, c); await vc(() => { window.__vc.ui.sidebar = false; }); await warte(400); };
const nur = process.env.VC_E2E_ANSICHT;
const ZOOM = (process.env.VC_E2E_ZOOM ?? "1,1.5,2").split(",").map(Number);
const zoomen = async (z) => { await vc((z) => window.__vc.setZoom(z), z); await warte(500); };

for (const [name, p, ansicht, auf] of DIALOGE) {
  if (nur && !name.includes(nur)) continue;
  await zoomen(1); await projekt(p); await geh(ansicht);
  for (const z of ZOOM) {
    await zoomen(z);
    try { await auf(); } catch (e) { ok(false, `${name} Zoom ${z}: nicht zu öffnen (${e.message.split("\n")[0]})`); continue; }
    await page.waitForSelector("dialog[open]", { timeout: 8000 }).catch(() => {});
    await pruefe(name, z, "dialog[open]");
    if (name === "Export") {   // dev#148: die Fußleiste ist eine Zeile (Leiste mit Menü „⋯“), nie eine zweite Zeile; der Hauptknopf bleibt sichtbar
      const f = await vc(() => { const bs = [...document.querySelectorAll("dialog[open] .df button")].filter((b) => b.getClientRects().length && b.getBoundingClientRect().width > 0); const tops = new Set(bs.map((b) => Math.round(b.getBoundingClientRect().top))); return { zeilen: tops.size, haupt: !!document.querySelector("dialog[open] [data-ex=copy]")?.getClientRects().length }; });
      ok(f.zeilen === 1 && f.haupt, `${W}×${H} Zoom ${z} Export: Fußleiste in einer Zeile, „In Quelltext kopieren“ sichtbar (${f.zeilen} Zeile(n))`);
    }
    await auswahllisten(name, z);
    await zumachen();
  }
}

if (!nur || "Überlagerungen".includes(nur)) {
  await zoomen(1); await projekt(proj); await geh("nav:code");
  await vc(async () => { await window.__vc.openFile("sprite_demo.asm"); });
  for (const z of ZOOM) {
    await zoomen(z);
    await vc(() => { window.__vc.ui.palette = true; });
    await pruefe("Befehlspalette", z, ".pal"); await zumachen();
    await vc(() => { void window.__vc.runCommand("exportieren"); });   // ohne Mediendokument: eine Meldung
    await pruefe("Meldung", z, ".toasts");
    for (const x of await page.locator(".toasts button").all()) await x.click().catch(() => {});
    await vc(() => { window.__vc.ui.palette = false; });
    const menues = page.locator(".tb [aria-haspopup=menu]:visible");
    for (let i = 0; i < await menues.count(); i++) {
      const name = await menues.nth(i).getAttribute("aria-label");
      // das Zielmenü (`.vc-fixmenu`) ist kein `Menu`-Baustein und schließt nur über seinen Knopf
      await menues.nth(i).click(); await warte(200); await pruefe(`Menü ${name}`, z, ".popup, .vc-fixmenu"); await page.keyboard.press("Escape"); await warte(200);
      if (await page.locator(".vc-fixmenu").count()) { await menues.nth(i).click(); await warte(200); }
    }
    // Kontextmenü am rechten unteren Rand: Reiter des Editors
    await page.locator("[role=tab][data-rel]").first().dispatchEvent("contextmenu", { clientX: W - 5, clientY: H - 5 }); await warte(300);
    await pruefe("Kontextmenü Reiter", z, ".ctx"); await zumachen();
  }
  await zoomen(1);
}
await browser.close();
console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
process.exit(fails.length ? 1 : 0);
