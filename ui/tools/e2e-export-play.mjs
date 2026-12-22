// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Export-Dialog für PLAY-Songs: nur das Format „BASIC-Programm (PLAY)“, vorgewählt, keine Fehlermeldung; Speichern schreibt build/export/tune_play.bas.
// Aufruf: node tools/e2e-export-play.mjs <Kopie von testdata/beispiele/mega65/play_demo (wird verändert!)>
//   Kern mit HOME=<leer unter Temp> VC_NO_SAVE=1 VC_TESTBRIDGE=17420 VC_TEST_NO_SPAWN=1 (gebaut mit --features testbridge), Vite auf Port 1420
import { webkit } from "playwright";
import { existsSync } from "node:fs";
import { join } from "node:path";
const [proj] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-export-play.mjs <Kopie play_demo>"); process.exit(2); }
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async (p) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); }, proj); await page.waitForTimeout(900);
await page.evaluate(() => window.__vc.openFile("music/tune_play.vcplay")); await page.waitForTimeout(1200);
await page.keyboard.press("Escape"); await page.waitForTimeout(400);   // Willkommensdialog der leeren Konfiguration schließen
ok(await page.evaluate(() => window.__vc.tk.view?.kind === "play"), "tune_play.vcplay öffnet im PLAY-Tracker");
await page.locator("[data-act=export]").click(); await page.waitForSelector("dialog[open] [data-ex=vorschau]");
await page.waitForFunction(() => (document.querySelector("[data-ex=vorschau]")?.textContent ?? "").length > 50, null, { timeout: 8000 }).catch(() => {});
const formate = await page.locator("dialog[open] [role=radio]").allInnerTexts();
ok(formate.length >= 1 && formate.includes("BASIC-Programm (PLAY)") && !formate.some((f) => /Assembler|Binär|PRG|BASIC DATA/.test(f)), "Formate: nur „BASIC-Programm (PLAY)“ (" + formate.join(", ") + ")");
ok(/^Bereit/.test(await page.locator("[data-ex=status]").innerText()), "Keine Fehlermeldung, Status „Bereit“");
const vor = await page.locator("[data-ex=vorschau]").innerText();
ok(/VOL/.test(vor) && /TEMPO/.test(vor) && /ENVELOPE/.test(vor) && /PLAY "/.test(vor), "Vorschau zeigt VOL, TEMPO, ENVELOPE und PLAY");
await page.locator("[data-ex=save]").click(); await page.waitForTimeout(1000);
ok(/tune_play\.bas/.test(await page.locator("[data-ex=meldung]").innerText()) && existsSync(join(proj, "build/export/tune_play.bas")), "In Projekt speichern schreibt build/export/tune_play.bas");
await browser.close();
console.log(`${n} Prüfungen, ${fails.length} Fehler`); process.exit(fails.length ? 1 : 0);
