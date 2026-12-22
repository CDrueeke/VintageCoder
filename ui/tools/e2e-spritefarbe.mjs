// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest „feste dunkle Zeichenfläche im Sprite-Editor“: in allen Farbschemata hat die Zeichenfläche (und die Bilderliste) einen dunklen Hintergrund, Weiß (Standardfarbe neuer Hires-Sprites) bleibt gut sichtbar; im hellen Schema ist er nicht hell.
// Aufruf: node tools/e2e-spritefarbe.mjs <Kopie von testdata/beispiele/c64/sprite_demo> [Bilderordner]   (Vite :1420, vintagecoder mit VC_TESTBRIDGE=17420 VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1)
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
const [proj, bilder] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-spritefarbe.mjs <Projektkopie> [Bilder]"); process.exit(2); }
if (bilder) mkdirSync(bilder, { recursive: true });
const browser = await webkit.launch(); const page = await (await browser.newContext({ viewport: { width: 1280, height: 720 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async ([p]) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); await window.__vc.openFile("graphics/hero.vcsprite"); }, [proj]);
await page.waitForSelector(".area canvas", { timeout: 8000 }); await page.waitForTimeout(800);
const farben = {};
for (const [theme, name] of [["dark", "dunkel"], ["light", "hell"], ["contrast", "kontrast"]]) {
  await page.evaluate((t) => { window.__vc.setTheme(t); }, theme); await page.waitForTimeout(500);
  const r = await page.evaluate(() => {
    const lum = (s) => { const m = s.match(/[\d.]+/g).map(Number); const q = m.slice(0, 3).map((v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return { rgb: m.slice(0, 3).join(","), l: 0.2126 * q[0] + 0.7152 * q[1] + 0.0722 * q[2] }; };
    const area = lum(getComputedStyle(document.querySelector(".area")).backgroundColor);
    const th = document.querySelector("[data-sp=frames] canvas"); const thumb = th ? lum(getComputedStyle(th).backgroundColor) : null;
    return { area, thumb, kontrastWeiss: 1.05 / (area.l + 0.05) };
  });
  farben[name] = r.area.rgb;
  ok(r.area.l < 0.02, `${name}: Zeichenfläche ist dunkel (Rgb ${r.area.rgb})`);
  ok(r.kontrastWeiss >= 12, `${name}: Weiß ist auf der Zeichenfläche gut sichtbar (Kontrast ${r.kontrastWeiss.toFixed(1)} : 1)`);
  ok(r.thumb !== null && r.thumb.l < 0.02, `${name}: Bilderliste hat dunkle Vorschaukacheln`);
  if (bilder) await page.screenshot({ path: join(bilder, `sprite-${name}.png`) });
}
ok(farben.dunkel === farben.hell, `Zeichenfläche dunkel und hell gleich (${farben.dunkel} / ${farben.hell})`);
ok(farben.kontrast === "0,0,0", `Hoher Kontrast: schwarz (${farben.kontrast})`);
console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close(); process.exit(fails.length ? 1 : 0);
