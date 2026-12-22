// SPDX-License-Identifier: GPL-3.0-or-later
// Bilder des Debuggers (Etappe 2): Leerzustand, Quelltext, Quelltext + Disassembly, kleinstes Fenster. Aufruf über bilder-debug.sh (Attrappe, eigene Ports).
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
const [proj, out, thema = "dunkel"] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const browser = await webkit.launch(); const page = await (await browser.newContext({ viewport: { width: 1400, height: 900 } })).newPage();
page.on("pageerror", (e) => console.log("Seitenfehler", e.message));
const w = (ms = 500) => page.waitForTimeout(ms);
const bild = async (name) => { await page.mouse.move(2, 2); await w(500); await page.screenshot({ path: join(out, name + ".png") }); console.log("Bild", name); };
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE}/?bridge=${process.env.VC_E2E_BRIDGE}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async ([p, t]) => { await window.__vc.setLanguage("de"); window.__vc.setTheme(t === "hell" ? "light" : "dark"); await window.__vc.openProject(p); }, [proj, thema]); await w(900);
const groessen = [[1400, 900, "1400x900"], [900, 600, "900x600"]];
const alle = async (name) => { for (const [b, h, g] of groessen) { await page.setViewportSize({ width: b, height: h }); await w(400); await bild(`${name}-${g}`); } await page.setViewportSize({ width: 1400, height: 900 }); await w(300); };
await page.evaluate(() => window.__vc.runCommand("nav:debug")); await w(500);
await alle("01-leerzustand");
await page.locator("[data-dbg=start]").click();
if (process.env.VC_FAKE === "ultimate") {
  await page.waitForSelector("[data-dbg=ohne-register]", { timeout: 120000 }); await w(1200);
  await page.locator("[data-dbg=mem-neu]").click().catch(() => {}); await w(600);
  await alle("05-sperre-ultimate");
  await browser.close(); process.exit(0);
}
await page.waitForSelector("[data-dbg=register]", { timeout: 120000 }); await w(1200);
if (process.env.VC_FAKE === "vice-alt") {
  await page.locator("[data-dbg=hinein]").click(); await w(700); await alle("05-sperre-vice-alt");
  await browser.close(); process.exit(0);
}
await alle("02-quelltext");
for (let k = 0; k < 3; k++) { await page.locator("[data-dbg=hinein]").click(); await w(600); }
await alle("03-werte-an-der-zeile");
await page.locator("[data-dbg=ansicht-codedis]").click(); await w(500);
await alle("04-namen-und-disassembly");
await page.locator("[data-dbg=ansicht-code]").click(); await page.locator("[data-dbg=ebene][data-i='1']").click(); await w(500);
await page.locator("[data-dbg=tab-stack]").click(); await w(400);
await alle("05-aufrufkette-und-stack");
await page.locator("[data-dbg=zurueck-pc]").click(); await page.locator("[data-dbg=tab-speicher]").click(); await w(300);
for (let k = 0; k < 8 && !(await page.locator("[data-dbg=folge-text]").count()); k++) { await page.locator("[data-dbg=hinein]").click(); await w(700); }
await w(800); await alle("06-speicher-folgt");
await page.locator("[data-dbg=mem]").fill("0400"); await page.locator("[data-dbg=mem-los]").click(); await w(700);
await alle("07-speicher-eigene-adresse");
await page.setViewportSize({ width: 900, height: 600 }); await w(400); await page.locator("[data-rahmen=liste-auf]").click(); await w(400);
await bild("08-kleinstes-fenster-liste-offen-900x600");
await browser.close();
