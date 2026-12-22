// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest „nichts verdeckt, alles anklickbar“ (dev#92): bei 900 × 600 und Zoom 1,0 / 1,5 / 1,75 / 2,0 (CSS-`zoom` auf <html> wie `setZoom`) liegt jedes sichtbare
// Bedienelement jeder Ansicht im Fenster, nicht unter der Statuszeile, und `elementFromPoint` trifft es selbst. Was in einem Scrollbereich liegt (overflow auto/scroll),
// wird vorher dorthin gerollt; abgeschnittene Bereiche (overflow hidden) werden nicht gerollt, denn dorthin kommt auch der Inhaber nicht.
// Debugger: im Halt, im Lauf mit dem langen Hinweis zur Schrittsperre (VICE 3.9 unter Windows) und bei einem Gerät ohne Register (Ultimate, Modus `ohne`).
// Aufruf: node tools/e2e-verdeckt.mjs <vice|ohne> <Kopie von examples/c64/jumprun> [Bilderordner]   (vice: VC_TEST_FAKE_DEBUG=1, ohne: =ultimate)
// (Vite und `vintagecoder` mit VC_TESTBRIDGE, VC_TEST_NO_SPAWN=1, VC_TEST_FAKE_DEBUG=1, VC_NO_SAVE=1 müssen laufen; Ports VC_E2E_VITE / VC_E2E_BRIDGE; VC_E2E_BROWSER=chromium misst wie WebView2)
import * as pw from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const [modus, proj, shots] = process.argv.slice(2);
if (!modus || !proj) { console.error("Aufruf: node tools/e2e-verdeckt.mjs <vice|ohne> <c64 jumprun> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const ENGINE = process.env.VC_E2E_BROWSER ?? "webkit";
const browser = await pw[ENGINE].launch();
const W = 900, H = 600;
const page = await (await browser.newContext({ viewport: { width: W, height: H } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const warte = (ms = 400) => page.waitForTimeout(ms);
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async (p) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); await window.__vc.openFile("jumprun.asm"); window.__vc.setTheme("dark"); }, proj); await warte(900);

/** Alle sichtbaren Bedienelemente: liefert die, die nicht ganz erreichbar sind */
const pruefen = () => page.evaluate(() => {
  const status = document.querySelector(".status");
  const oben = status ? status.getBoundingClientRect().top : window.innerHeight;
  const rollbar = (e) => { const s = getComputedStyle(e); return /(auto|scroll)/.test(s.overflowX + s.overflowY); };
  const sel = "button, input:not([type=hidden]), select, textarea, a[href], summary, [role=tab], [role=switch], [role=separator][tabindex], [tabindex='0']";
  const schlecht = []; let gezaehlt = 0; const gleich = new Map();   // lange Listen (Quelltextzeilen): je Art reichen die ersten zwölf
  const name = (el) => (el.getAttribute("aria-label") || el.textContent?.trim().replace(/\s+/g, " ") || el.getAttribute("placeholder") || el.tagName).slice(0, 40) + (el.dataset.dbg ? ` (${el.dataset.dbg})` : "");
  const modal = [...document.querySelectorAll("dialog[open], [role=dialog]")].find((d) => d.getClientRects().length);
  for (const el of document.querySelectorAll(sel)) {
    if (modal && !modal.contains(el)) continue;
    if (el.closest("[inert], .sr-only, .toasts, .cm-content, .cm-gutters")) continue;
    const cs = getComputedStyle(el); if (cs.visibility !== "visible" || Number(cs.opacity) === 0 || cs.pointerEvents === "none") continue;
    let r = el.getBoundingClientRect(); if (!el.getClientRects().length || r.width <= 1 || r.height <= 1) continue;
    if (el.closest(".qz, .dz")) { const art = el.className; const k = (gleich.get(art) ?? 0) + 1; gleich.set(art, k); if (k > 12) continue; }
    gezaehlt++;
    const kette = []; for (let p = el.parentElement; p; p = p.parentElement) kette.push([p, p.scrollLeft, p.scrollTop]);
    el.scrollIntoView({ block: "nearest", inline: "nearest" });
    for (const [p, l, t] of kette) if (!rollbar(p) || p === document.documentElement || p === document.body) { p.scrollLeft = l; p.scrollTop = t; }
    r = el.getBoundingClientRect();
    // Mitte, bei kleinen Elementen dazu die vier Kantenmitten (2 px innen): der ganze Knopf ist frei, nicht nur ein Streifen
    const cx = r.left + r.width / 2, cy = r.top + r.height / 2;
    const punkte = [[cx, cy]]; if (r.width < 240 && r.height < 120) punkte.push([cx, r.top + 2], [cx, r.bottom - 2], [r.left + 2, cy], [r.right - 2, cy]);
    const darunter = !el.closest(".status") && r.top + r.height / 2 >= oben;
    let grund = "";
    for (const [x, y] of punkte) {
      const h = document.elementFromPoint(x, y);
      if (h && (el === h || el.contains(h) || h.closest("label")?.contains(el) || h.closest(".toasts"))) continue;
      grund = h ? `trifft ${h.tagName.toLowerCase()}.${[...h.classList].filter((c) => !c.startsWith("s-") && !c.startsWith("svelte-")).join(".")}` : "ausserhalb des Fensters"; break;
    }
    if (grund || darunter) schlecht.push(`${name(el)} [${Math.round(r.left)},${Math.round(r.top)}–${Math.round(r.right)},${Math.round(r.bottom)}] ${darunter ? "unter der Statuszeile" : grund}`);
    for (const [p, l, t] of kette) { p.scrollLeft = l; p.scrollTop = t; }
  }
  return { schlecht, gezaehlt };
});

const ansicht = async (nameV, z) => {
  await warte(500);
  const { schlecht, gezaehlt } = await pruefen();
  ok(schlecht.length === 0, `${W}×${H} Zoom ${z} ${nameV}: alle ${gezaehlt} Bedienelemente frei und anklickbar${schlecht.length ? ` – ${schlecht.length} nicht: ${schlecht.slice(0, 12).join(" | ")}` : ""}`);
  if (shots && z >= 1.5) await page.screenshot({ path: join(shots, `${ENGINE}-${modus}-zoom${z}-${nameV.replace(/[^a-z0-9]+/gi, "-")}.png`) });
};
const zoomen = async (z) => { await page.evaluate((z) => document.documentElement.style.setProperty("zoom", z === 1 ? "" : String(z)), z); await warte(600); };
// Seitenleiste und Panel liegen bei schmaler Fläche als Überlagerung über der Arbeit (DESIGN.md §14) und werden hier zugemacht
const geh = async (cmd) => { await page.evaluate((c) => window.__vc.runCommand(c), cmd); await page.evaluate(() => { window.__vc.ui.sidebar = false; window.__vc.ui.debugBaum = false; }); await warte(300); };
const ANSICHTEN = ["nav:projekt:uebersicht", "nav:projekt:einstellungen", "nav:projekt:ausgabe", "nav:projekt:export", "nav:projekt:struktur", "nav:code",
  "nav:grafik:sprites", "nav:grafik:zeichensatz", "nav:grafik:kacheln", "nav:grafik:bildschirm", "nav:grafik:karten", "nav:grafik:palette",
  "nav:musik", "nav:daten:disk", "nav:daten:hex", "nav:daten:speicher", "nav:daten:register"];
const nur = process.env.VC_E2E_ANSICHT;   // nur Ansichten, deren Befehl diesen Text enthält
const ZOOM = (process.env.VC_E2E_ZOOM ?? "1,1.5,1.75,2").split(",").map(Number);

for (const z of modus === "ohne" ? [] : ZOOM) {
  await zoomen(z);
  for (const a of ANSICHTEN) { if (nur && !a.includes(nur)) continue; await geh(a); await ansicht(a, z); }
}

// Debugger: ohne Sitzung, dann im Halt mit zu- und aufgeklappter Ablage und allen Ansichten
if (!nur || "nav:debug".includes(nur)) {
  await zoomen(1); await geh("nav:debug");
  for (const z of ZOOM) { await zoomen(z); await ansicht("debug leer", z); }
  await zoomen(1); await page.locator("[data-dbg=start]").click(); await page.waitForSelector(modus === "vice" ? "[data-dbg=register]" : "[data-dbg=ohne-register]", { state: "attached", timeout: 120000 }); await warte(900);
  for (const z of ZOOM) {
    const halt = modus === "vice" ? "debug halt" : "debug ohne Register";
    await zoomen(z); await ansicht(halt, z);
    // der Knopf der Ablage selbst: nicht verdeckt, und ein Klick klappt sie auf und wieder zu
    const knopf = page.locator("[data-dbg=mem-auf]");
    if (z === ZOOM[0] && H / z < 700) ok((await knopf.getAttribute("aria-expanded")) === "false", `${W}×${H} Zoom ${z}: ohne eigene Wahl ist die Ablage zugeklappt`);
    for (const soll of ["auf", "zu"]) {
      const vor = await knopf.getAttribute("aria-expanded"), b = await knopf.boundingBox();
      const frei = await page.evaluate(([x, y]) => !!document.elementFromPoint(x, y)?.closest("[data-dbg=mem-auf]"), [b.x + b.width / 2, b.y + b.height / 2]);
      ok(frei, `${W}×${H} Zoom ${z}: „Ablage ${soll}klappen“ ist nicht verdeckt (elementFromPoint), Knopf [${[b.x, b.y, b.x + b.width, b.y + b.height].map(Math.round)}]`);
      await page.mouse.click(b.x + b.width / 2, b.y + b.height / 2); await warte(500);
      const nach = await knopf.getAttribute("aria-expanded");
      ok(nach !== vor, `${W}×${H} Zoom ${z}: ein Mausklick klappt die Ablage ${soll} (${vor} → ${nach})`);
      if (soll === "auf") await ansicht(`${halt}, Ablage offen`, z);
    }
    // Im Halt steht mindestens eine Zeile Quelltext sichtbar (ohne zu rollen): die aktuelle Zeile ist das Wichtigste
    if (modus === "vice") { await zoomen(z); const zeile = await page.evaluate(() => { const c = document.querySelector("[data-dbg=quelle] .qz.cur, .qz.cur"); if (!c) return null; const r = c.getBoundingClientRect(); const h = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2); return { frei: !!h && c.contains(h) }; });
      ok(zeile?.frei === true, `${W}×${H} Zoom ${z}: die angehaltene Zeile ist im Quelltext zu sehen`); }
    for (const a of ["codedis", "bild", "takte"]) {
      const k = page.locator(`[data-dbg=ansicht-${a}]:visible`); if (!(await k.count()) || !(await k.first().isEnabled())) continue;
      await k.first().click(); await warte(500); await ansicht(`debug ${a}`, z);
      await geh("nav:debug"); await page.evaluate(() => { const b = document.querySelector("[data-dbg=ansicht-code]"); b?.click(); }); await warte(300);
    }
  }
  // Im Lauf mit dem langen Hinweis zur Schrittsperre (nur Windows mit VICE 3.9; hier als gleich gebauter Absatz eingesetzt, weil die Sperre am Mac nicht entsteht)
  if (modus === "vice") {
    await zoomen(1); await page.locator("[data-dbg=weiter]").click(); await warte(900);
    for (const z of ZOOM) {
      await zoomen(z);
      await page.evaluate(() => { const o = document.querySelector("[data-dbg-test]") ?? document.createElement("p"); const ziel = document.querySelector(".oben") ?? document.querySelector(".code").parentElement;
        o.dataset.dbgTest = ""; o.className = "warn small hin " + [...ziel.classList].find((c) => c.startsWith("svelte-")); o.textContent = "VICE 3.9 stürzt unter Windows beim Einzelschritt ab – bitte VICE 3.10 oder neuer verwenden"; ziel.prepend(o); }); await warte(200);
      ok(await page.locator("[data-dbg-test]").count() === 1, `${W}×${H} Zoom ${z}: Hinweis zur Schrittsperre steht da`);
      await ansicht("debug läuft, Schrittsperre", z);
    }
  }
  await zoomen(1);
}
await browser.close();
console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
process.exit(fails.length ? 1 : 0);
