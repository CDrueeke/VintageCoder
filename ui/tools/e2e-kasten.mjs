// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest: Kästen der Seitenspalte lassen sich einzeln zuklappen, der Zustand wird gemerkt (DESIGN.md §4 ⑥, §11.6).
// Aufruf: node tools/e2e-kasten.mjs <Projektkopie> [Bilderordner]   (Vite und Prüfbrücke wie bei e2e-lsp)
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-kasten.mjs <Projektkopie> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
const ctx = await browser.newContext({ viewport: { width: 1280, height: 800 } });
const page = await ctx.newPage();
page.on("pageerror", (e) => fails.push("Seitenfehler " + e.message));
const url = `http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`;
async function oeffnen() {
  await page.goto(url);
  await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
  await page.evaluate(async ([p]) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); await window.__vc.openFile("graphics/hero_base.vcsprite"); }, [proj]);
  await page.waitForSelector(".kasten[data-art]"); await page.waitForTimeout(500);
}
await oeffnen();
const koepfe = page.locator(".kasten > header [data-kasten=kopf]");
const anz = await koepfe.count();
ok(anz >= 2, `Seitenspalte hat mehrere zuklappbare Kästen (${anz})`);
const erster = koepfe.first(), kasten = page.locator(".kasten[data-art]").first();
const hoeheOffen = (await kasten.boundingBox()).height;
ok((await erster.getAttribute("aria-expanded")) === "true", "Kasten ist zuerst offen");
await erster.click(); await page.waitForTimeout(200);
const hoeheZu = (await kasten.boundingBox()).height;
ok((await erster.getAttribute("aria-expanded")) === "false", "nach Klick ist er zu (aria-expanded=false)");
ok(hoeheZu < hoeheOffen - 20, `zugeklappt ist er niedriger (${Math.round(hoeheOffen)} → ${Math.round(hoeheZu)} px)`);
ok(await kasten.locator(".kk").evaluate((e) => getComputedStyle(e).display === "none"), "Inhalt ist verborgen");
const zweiter = koepfe.nth(1);
ok((await zweiter.getAttribute("aria-expanded")) === "true", "der zweite Kasten bleibt offen (einzeln einklappbar)");
if (shots) await page.screenshot({ path: join(shots, "kasten-zu.png") });
await oeffnen();
ok((await page.locator(".kasten > header [data-kasten=kopf]").first().getAttribute("aria-expanded")) === "false", "Zustand bleibt nach dem Neuladen zugeklappt");
await page.locator(".kasten > header [data-kasten=kopf]").first().focus(); await page.keyboard.press("Enter"); await page.waitForTimeout(150);
ok((await page.locator(".kasten > header [data-kasten=kopf]").first().getAttribute("aria-expanded")) === "true", "Eingabetaste klappt wieder auf");
await browser.close();
console.log(`${n} Prüfungen, ${fails.length} Fehler`);
process.exit(fails.length ? 1 : 0);
