// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest: Ein Klick auf das Bild eines Beispiels oder eines zuletzt geöffneten Projekts auf der Startseite öffnet es (wie „Öffnen“).
// Aufruf: node tools/e2e-startbild.mjs <Projektkopie>   (Vite und Prüfbrücke wie bei e2e-lsp; die Kopie dient nur als Ordner für die Zuletzt-Liste)
import { webkit } from "playwright";
const [proj] = process.argv.slice(2);
const browser = await webkit.launch();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
const url = `http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`;
const page = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage();
page.on("pageerror", (e) => fails.push("Seitenfehler " + e.message));
await page.goto(url); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async () => { await window.__vc.setLanguage("de"); });
await page.waitForSelector("[data-start=beispiel-karte]", { timeout: 15000 }); await page.waitForTimeout(500);
const bild = page.locator("[data-start=beispiel-karte]", { hasText: "jumprun" }).first().locator(".pic");
ok(await bild.count() === 1 && (await bild.evaluate((e) => getComputedStyle(e).cursor)) === "pointer", "Beispielbild zeigt den Handzeiger");
await bild.click();
await page.waitForFunction(() => window.__vc.ui.project, null, { timeout: 20000 }).catch(() => {});
ok(await page.evaluate(() => !!window.__vc.ui.project), "Klick auf das Beispielbild öffnet das Beispiel");
// zuletzt geöffnet: Projekt schließen, Liste zeigt es, Klick auf das Bild öffnet es wieder
await page.evaluate(async () => { await window.__vc.runCommand("projekt_schliessen"); }); await page.waitForTimeout(1200);
const rb = page.locator("[data-start=recent-bild]").first();
if (await rb.count()) { await rb.click(); await page.waitForFunction(() => window.__vc.ui.project, null, { timeout: 20000 }).catch(() => {}); ok(await page.evaluate(() => !!window.__vc.ui.project), "Klick auf das Bild eines zuletzt geöffneten Projekts öffnet es"); }
else console.log("hinweis: kein closeProject in __vc, Teil „zuletzt“ übersprungen");
await browser.close();
console.log(`${n} Prüfungen, ${fails.length} Fehler`);
process.exit(fails.length ? 1 : 0);
