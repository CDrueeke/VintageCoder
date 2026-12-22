// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest: Rundumlauf zeigt am Ende der Map die ersten Spalten und am Anfang die letzten, abgedunkelt (DESIGN.md §11.26).
// Aufruf: node tools/e2e-karten-umlauf.mjs <Projektkopie> [Bilderordner]   (Vite und Prüfbrücke wie bei e2e-lsp)
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-karten-umlauf.mjs <Projektkopie> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
const page = await (await browser.newContext({ viewport: { width: 1280, height: 800 } })).newPage();
page.on("pageerror", (e) => fails.push("Seitenfehler " + e.message));
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`);
await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async ([p]) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); await window.__vc.openFile("graphics/level.vcscreen"); }, [proj]);
await page.waitForSelector("[data-ka=buehne]"); await page.waitForTimeout(800);
ok((await page.locator("[data-ka=gegenrand]").count()) === 0, "ohne Rundumlauf gibt es keinen Gegenrand");
await page.getByRole("switch", { name: "Rundumlauf" }).click(); await page.waitForTimeout(900);
const g = page.locator("[data-ka=gegenrand]");
ok((await g.count()) === 2, `mit Rundumlauf links und rechts je ein Gegenrand (${await g.count()})`);
const zahlen = await page.evaluate(() => {
  const r = document.querySelector("[data-ka=rolle]"), b = document.querySelector("[data-ka=buehne]").getBoundingClientRect(), gl = document.querySelector(".gl").getBoundingClientRect(), gr = document.querySelector(".gr").getBoundingClientRect(), rr = r.getBoundingClientRect();
  return { gl: gl.width, gr: gr.width, bl: b.left - rr.left, sl: r.scrollLeft, sb: r.scrollWidth, cw: r.clientWidth, glx: gl.left - rr.left, bild: document.querySelectorAll(".gr img").length };
});
ok(zahlen.gl > 100 && Math.abs(zahlen.gl - zahlen.gr) < 1, `beide Gegenränder gleich breit (${Math.round(zahlen.gl)} px)`);
ok(zahlen.bl >= 0 && zahlen.bl < zahlen.cw, `die Map beginnt sichtbar am Anfang, der Gegenrand liegt davor (Bühne ${Math.round(zahlen.bl)} px)`);
if (shots) await page.screenshot({ path: join(shots, "umlauf-anfang.png") });
await page.evaluate(() => { const r = document.querySelector("[data-ka=rolle]"); r.scrollLeft = r.scrollWidth; });
await page.waitForTimeout(1200);
const ende = await page.evaluate(() => { const r = document.querySelector("[data-ka=rolle]").getBoundingClientRect(), gr = document.querySelector(".gr").getBoundingClientRect(); return { sicht: Math.min(gr.right, r.right) - Math.max(gr.left, r.left), bilder: document.querySelectorAll(".gr img").length }; });
ok(ende.sicht > 50, `am Ende ist der Gegenrand rechts sichtbar (${Math.round(ende.sicht)} px)`);
ok(ende.bilder > 0, `rechts stehen Bilder der ersten Spalten (${ende.bilder})`);
if (shots) await page.screenshot({ path: join(shots, "umlauf-ende.png") });
await page.getByRole("switch", { name: "Rundumlauf" }).click(); await page.waitForTimeout(600);
ok((await g.count()) === 0, "ohne Rundumlauf verschwindet der Gegenrand wieder");
await browser.close();
console.log(`${n} Prüfungen, ${fails.length} Fehler`);
process.exit(fails.length ? 1 : 0);
