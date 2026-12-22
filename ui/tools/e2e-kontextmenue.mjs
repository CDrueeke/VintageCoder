// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest zu dev#137: Kontextmenüs bleiben ganz im sichtbaren Bereich und jeder Eintrag ist mit der Maus erreichbar (DESIGN.md §14).
// Aufruf: node tools/e2e-kontextmenue.mjs <Projektkopie (wird verändert!)> [Bilderordner]   (Vite und Prüfbrücke wie bei e2e-lsp)
import { webkit } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-kontextmenue.mjs <Projektkopie> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
writeFileSync(join(proj, "lang.asm"), ".target c64\n.org $0801\n" + Array.from({ length: 80 }, (_, i) => `l${i}: lda #${i % 256}`).join("\n") + "\n");
for (const [w, h, zoom] of [[1280, 720, 1], [900, 600, 1], [900, 600, 1.5]]) {
  const page = await (await browser.newContext({ viewport: { width: w, height: h } })).newPage();
  page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); });
  await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`);
  await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
  await page.evaluate(async ([p]) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); await window.__vc.openFile("lang.asm"); }, [proj]);
  await page.waitForSelector(".cm-content"); await page.waitForTimeout(600);
  if (zoom !== 1) { await page.evaluate((z) => { document.documentElement.style.zoom = String(z); }, zoom); await page.waitForTimeout(300); }
  const tag = `${w}x${h}${zoom !== 1 ? " Zoom " + zoom : ""}`;
  const c = await page.locator(".cm-scroller").boundingBox(), ymax = Math.min(c.y + c.height, h) - 8;
  for (const [name, py] of [["oben", c.y + 40], ["unten", ymax]]) {
    await page.mouse.click(c.x + c.width * 0.6, py, { button: "right" });
    await page.waitForSelector(".vc-fixmenu button", { timeout: 4000 }).catch(async () => { console.log("kein Menü", tag, name, py, JSON.stringify(c)); await page.screenshot({ path: "/private/tmp/claude-501/kb/fehl.png" }); process.exit(1); });
    const m = await page.evaluate(() => {
      const el = document.querySelector(".vc-fixmenu"), r = el.getBoundingClientRect(), bs = [...el.querySelectorAll("button")];
      return { l: r.left, t: r.top, r: r.right, b: r.bottom, vw: innerWidth, vh: innerHeight, scroll: el.scrollHeight > el.clientHeight + 1, n: bs.length };
    });
    ok(m.l >= 0 && m.t >= 0 && m.r <= m.vw && m.b <= m.vh, `${tag}, Rechtsklick ${name}: Menü liegt im Fenster ${JSON.stringify(m)}`);
    // jeder Eintrag lässt sich mit der Maus erreichen (nötigenfalls nach Bildlauf im Menü): letzter Eintrag
    const last = page.locator(".vc-fixmenu button").last(); await last.scrollIntoViewIfNeeded();
    const lb = await last.boundingBox();
    ok(lb && lb.y >= 0 && lb.y + lb.height <= h + 1, `${tag}, Rechtsklick ${name}: letzter Eintrag erreichbar (y ${lb && Math.round(lb.y)}–${lb && Math.round(lb.y + lb.height)})`);
    if (shots) await page.screenshot({ path: join(shots, `kontext-${w}x${h}-${zoom}-${name}.png`) });
    await page.keyboard.press("Escape"); await page.waitForTimeout(150);
    await page.evaluate(() => document.querySelectorAll(".vc-fixmenu").forEach((x) => x.remove()));
  }
  await page.close();
}
await browser.close();
console.log(`\n${n} Prüfungen, ${fails.length} Fehler`); process.exit(fails.length ? 1 : 0);
