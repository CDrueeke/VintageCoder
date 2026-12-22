// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Kopfzeile des Debuggers (dev#91): „Debuggen beenden“ liegt bei 900 × 600 und Zoom 1,0 / 1,25 / 1,5 ganz im sichtbaren Kopf, nichts ist abgeschnitten;
// der Snapshot-Knopf weicht zuerst (steht dann im Menü „⋯“, erreichbar), der Statustext schrumpft mit „…“ statt „Debuggen beenden“ zu verdrängen.
// Aufruf: node tools/e2e-debugkopf.mjs <Kopie von examples/c64/jumprun> [Bilderordner]   (Vite und `vintagecoder` mit VC_TESTBRIDGE, VC_TEST_NO_SPAWN=1, VC_TEST_FAKE_DEBUG=1, VC_NO_SAVE=1 müssen laufen)
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-debugkopf.mjs <c64 jumprun> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
const url = `http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`;
// Misst, ob jeder sichtbare Knopf der Kopfzeile ganz im Kopf und ganz in seinem Leistenbereich liegt (sonst schneidet `overflow: hidden` ihn ab)
const messen = () => {
  const kopf = document.querySelector("[data-rahmen=kopf]"), k = kopf.getBoundingClientRect();
  const zeile = kopf.querySelector("[role=toolbar]").getBoundingClientRect();
  const sicht = [...kopf.querySelectorAll("button")].filter((b) => b.getClientRects().length && getComputedStyle(b).display !== "none").map((b) => { const r = b.getBoundingClientRect(); return { name: b.getAttribute("aria-label") ?? b.textContent.trim(), dbg: b.dataset.dbg ?? "", imMenue: !!b.closest(".mehr"), abl: !!b.closest(".ablage"), l: r.left, r: r.right, t: r.top, b: r.bottom }; });
  const ende = sicht.find((b) => b.dbg === "ende");
  const raus = sicht.filter((b) => (!b.imMenue && !b.abl && (b.l < zeile.left - 0.5 || b.r > zeile.right + 0.5)) || b.l < k.left - 0.5 || b.r > k.right + 0.5 || b.r > window.innerWidth + 0.5);
  const el = kopf.querySelector("[data-dbg=ende]");
  const masse = kopf.querySelector("[data-rahmen=masse]");
  return { ende, raus: raus.map((b) => b.name), snapshot: !!sicht.find((b) => b.dbg === "moment-auf"), mehr: !!sicht.find((b) => b.name === "Weitere Aktionen"), textGanz: el ? el.scrollWidth <= el.clientWidth : false, masseGekuerzt: masse ? masse.scrollWidth > masse.clientWidth : null, zeile: [Math.round(zeile.left), Math.round(zeile.right)] };
};
for (const [w, h, zoom] of [[1440, 900, 1], [900, 600, 1], [900, 600, 1.25], [900, 600, 1.5], [900, 600, 1.75]]) {
  const page = await (await browser.newContext({ viewport: { width: w, height: h } })).newPage();
  page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
  await page.goto(url); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
  await page.evaluate(async (p) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); }, proj); await page.waitForTimeout(700);
  if (zoom !== 1) await page.evaluate((z) => document.documentElement.style.setProperty("zoom", String(z)), zoom);
  await page.evaluate(() => window.__vc.runCommand("nav:debug")); await page.waitForTimeout(500);
  await page.locator("[data-dbg=start]").click(); await page.waitForFunction(() => window.__vc.dbg.s?.haveRegs, null, { timeout: 120000 }); await page.waitForTimeout(700);
  const tag = `${w}x${h} Zoom ${zoom}`;
  const m = await page.evaluate(messen);
  console.log(tag, JSON.stringify(m));
  ok(!!m.ende && m.raus.length === 0, `${tag}: „Debuggen beenden“ und alle sichtbaren Knöpfe der Kopfzeile liegen ganz im Kopf (außerhalb: ${m.raus.join(", ") || "-"})`);
  ok(m.textGanz, `${tag}: der Text „Debuggen beenden“ ist nicht abgeschnitten`);
  ok(m.snapshot || m.mehr, `${tag}: der Snapshot-Knopf ist sichtbar oder über das Menü „⋯“ erreichbar`);
  if (shots) await page.screenshot({ path: join(shots, `debugkopf-${w}x${h}-zoom${zoom}.png`) });
  if (!m.snapshot) {
    const mehr = page.locator("[data-rahmen=kopf] .mehr button"); await mehr.click(); await page.waitForSelector("[role=menu]");
    ok((await page.locator("[role=menu] [role=menuitem]", { hasText: "Snapshot" }).count()) === 1, `${tag}: das Menü „⋯“ nennt „Snapshot“`);
    await page.keyboard.press("Escape");
  }
  // Beenden bleibt bedienbar
  await page.locator("[data-rahmen=kopf] [data-dbg=ende]").click(); await page.waitForTimeout(700);
  ok(!(await page.evaluate(() => window.__vc.dbg.s?.active)), `${tag}: „Debuggen beenden“ beendet die Sitzung`);
  await page.close();
}
await browser.close();
console.log(`${n} Prüfungen, ${fails.length} Fehler`);
process.exit(fails.length ? 1 : 0);
