// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest „Tooltips der Kopfzeile“: Mouse-over über Sprache (Globus) und Farbschema (Sonne/Mond) zeigt den Text, auch auf Englisch; bei offenem Menü ist der Tooltip weg; Schließknöpfe der Schublade haben einen Tooltip.
// Aufruf: node tools/e2e-tooltips.mjs <Kopie von examples/c64/jumprun> [Bilderordner]   (Vite :1420, vintagecoder mit VC_TESTBRIDGE=17420 VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1)
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
const [proj, bilder] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-tooltips.mjs <Projektkopie> [Bilder]"); process.exit(2); }
if (bilder) mkdirSync(bilder, { recursive: true });
const browser = await webkit.launch(); const page = await (await browser.newContext({ viewport: { width: 1700, height: 720 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async ([p]) => { await window.__vc.openProject(p); await window.__vc.openFile("jumprun.asm"); await window.__vc.runCommand("nav:code"); }, [proj]);
const tip = async (label) => {
  await page.mouse.move(5, 300); await page.waitForTimeout(200);
  const b = page.locator(`header button[aria-label="${label}"]`); await b.hover(); await page.waitForSelector(".tip", { timeout: 4000 }).catch(() => {});
  const t = await page.locator(".tip").first().innerText().catch(() => null); return t;
};
for (const [lang, sprache, schema] of [["de", "Sprache", "Farbschema"], ["en", "Language", "Color scheme"]]) {
  await page.evaluate(async (l) => { await window.__vc.setLanguage(l); }, lang); await page.waitForTimeout(400);
  const s = sprache, f = schema;
  ok(await tip(s) === s, `${lang}: Mouse-over über dem Globus zeigt „${s}“`);
  if (bilder && lang === "de") await page.screenshot({ path: join(bilder, "tooltip-sprache.png"), clip: { x: 880, y: 0, width: 400, height: 90 } });
  ok(await tip(f) === f, `${lang}: Mouse-over über Sonne/Mond zeigt „${f}“`);
  if (bilder && lang === "de") await page.screenshot({ path: join(bilder, "tooltip-farbschema.png"), clip: { x: 880, y: 0, width: 400, height: 90 } });
  // offenes Menü: kein Tooltip
  await page.locator(`header button[aria-label="${f}"]`).click(); await page.waitForTimeout(400);
  ok((await page.locator(".tip").count()) === 0 && (await page.locator('[role=menu]').count()) >= 1, `${lang}: bei geöffnetem Menü verdeckt kein Tooltip die Einträge`);
  await page.keyboard.press("Escape"); await page.waitForTimeout(200);
}
await page.evaluate(async () => { await window.__vc.setLanguage("de"); window.__vc.ed.dock = "output"; window.__vc.ui.panel = true; }); await page.waitForTimeout(500);
const dk = page.locator('button[aria-label="Ablage schließen"]').first(); await page.mouse.move(5, 300);
ok(await dk.count() === 1, "Schließknopf der Ablage ist da"); await dk.hover(); await page.waitForSelector(".tip", { timeout: 4000 }).catch(() => {});
ok((await page.locator(".tip").first().innerText().catch(() => "")) === "Ablage schließen", "Schließknopf der Ablage zeigt den Tooltip „Ablage schließen“");

// Lückenlos: jeder Icon-Knopf (Klasse ibtn, Tab-Schließen, Format-Knöpfe) mit aria-label steckt in einem Tooltip; Ansichten nacheinander
await page.evaluate(async ([p]) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); }, [proj]);
const luecken = () => page.evaluate(() => [...document.querySelectorAll("button.ibtn[aria-label], .tab button.x[aria-label], button.fb[aria-label]")].filter((b) => b.getBoundingClientRect().width > 0).filter((b) => {
  const w = b.closest("span[aria-describedby]"); const t = w && document.getElementById(w.getAttribute("aria-describedby")); return !t || !t.textContent.trim(); }).map((b) => b.getAttribute("aria-label") + " [" + (b.dataset.act ?? b.dataset.hx ?? b.dataset.dbg ?? b.className) + "]"));
const ansichten = [
  ["Code-Editor mit Tabs", async () => { await page.evaluate(async () => { await window.__vc.openFile("jumprun.asm"); await window.__vc.runCommand("nav:code"); }); }],
  ["Markdown mit Format-Knöpfen", async () => { await page.evaluate(async () => { await window.__vc.openFile("README.md"); }); }],
  ["Tracker", async () => { await page.evaluate(async () => { await window.__vc.openFile("music/tune.vcsong"); }); }],
  ["Hex", async () => { await page.evaluate(async () => { await window.__vc.runCommand("nav:daten:hex"); }); }],
  ["Projekt ▸ Einstellungen", async () => { await page.evaluate(async () => { await window.__vc.runCommand("nav:projekt:einstellungen"); }); }],
  ["Debug", async () => { await page.evaluate(async () => { await window.__vc.runCommand("nav:debug"); }); }],
  ["Zeichensatz-Editor", async () => { await page.evaluate(async () => { await window.__vc.openFile("graphics/chars.vcchar"); }); }],
  ["Tile-Editor", async () => { await page.evaluate(async () => { await window.__vc.openFile("graphics/hg.vctiles"); }); }],
  ["Bildschirm-Editor", async () => { await page.evaluate(async () => { await window.__vc.openFile("graphics/title.vcscreen"); }); }],
  ["Map-Editor", async () => { await page.evaluate(async () => { await window.__vc.openFile("graphics/levels.vcscreen"); }); }],
  ["Sprite-Editor mit Animationen", async () => { await page.evaluate(async () => { await window.__vc.openFile("graphics/hero_base.vcsprite"); }); await page.locator("[data-act=anim-open]").click(); await page.waitForTimeout(300); }],
];
for (const [name, f] of ansichten) { await f(); await page.waitForTimeout(700); const l = await luecken(); ok(l.length === 0, `${name}: alle Icon-Knöpfe haben einen Tooltip${l.length ? " – fehlt: " + l.join("; ") : ""}`); }
// Mouse-over zeigt den Text: Tracker-Pfeil und Hex-Blättern
await page.evaluate(async () => { await window.__vc.openFile("music/tune.vcsong"); }); await page.waitForTimeout(700); await page.mouse.move(5, 300);
await page.locator("[data-act=ord-up]").hover(); await page.waitForSelector(".tip", { timeout: 4000 }).catch(() => {});
ok((await page.locator(".tip").first().innerText().catch(() => "")) === (await page.locator("[data-act=ord-up]").getAttribute("aria-label")), "Tracker: Mouse-over über dem Pfeil der Reihenfolge zeigt den Tooltip");
console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close(); process.exit(fails.length ? 1 : 0);
