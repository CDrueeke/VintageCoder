// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest dev#105: Einstellungsdatei mit alten getrennten MEGA65-Einträgen (USB ohne Schlüssel `link`, Ethernet fest) wie von einer älteren Version geschrieben:
// das Angebot „Zu einem Eintrag zusammenführen …“ erscheint, der USB-Eintrag springt nicht still auf „Automatisch“, die Seite gilt nicht als geändert.
// Aufruf: node tools/e2e-m65alt.mjs   (Einstellungsdatei vorher im Konfigurationsordner der App ablegen: siehe e2e-m65alt.sh)
import { webkit } from "playwright";
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); });
const warte = (ms = 400) => page.waitForTimeout(ms);
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async () => { await window.__vc.setLanguage("de"); }); await warte();
await page.locator("[data-act=einstellungen]").click(); await warte(600);
await page.locator("[data-es=nav-ziele], [data-es=page-ziele]").first().click().catch(() => {});
await page.getByText("Ziele und Hardware", { exact: true }).first().click(); await warte(500);
await page.locator("[data-zl=system][data-s=mega65]").click(); await warte(500);
const links = await page.evaluate(() => window.__vc.cfg.draft.machines.map((m) => m.link));
ok(JSON.stringify(links) === JSON.stringify(["", "eth"]), "Verbindungen unverändert: USB fest, Ethernet fest " + JSON.stringify(links));
ok((await page.locator("[data-zl=zusammen-knopf]").count()) === 1, "Angebot „Zu einem Eintrag zusammenführen …“ erscheint");
ok(!/Ungespeicherte Änderungen/.test(await page.locator("body").innerText()), "Seite gilt nach dem Öffnen nicht als geändert");
await browser.close();
console.log(`\n${n} Prüfungen, ${fails.length} Fehler`); process.exit(fails.length ? 1 : 0);
