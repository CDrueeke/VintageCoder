// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest „Rand der Farbfelder“: weiße Farbfelder (Zeichensatz-Farbwahl, Tile-Farbleisten, Palette-Editor) sind in allen drei Farbschemata gegen ihre Umgebung abgegrenzt sichtbar (Rand mit Kontrast ≥ 2 : 1 oder Füllung selbst ≥ 2 : 1 zur Umgebung).
// Aufruf: node tools/e2e-farbfeld.mjs <Kopie von testdata/beispiele/c64/gfx_demo> <Kopie von testdata/beispiele/mega65/pal_demo> [Bilderordner]   (Vite :1420, vintagecoder mit VC_TESTBRIDGE=17420 VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1)
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
const [gfx, pal, bilder] = process.argv.slice(2);
if (!gfx || !pal) { console.error("Aufruf: node tools/e2e-farbfeld.mjs <gfx_demo-Kopie> <pal_demo-Kopie> [Bilder]"); process.exit(2); }
if (bilder) mkdirSync(bilder, { recursive: true });
const browser = await webkit.launch(); const page = await (await browser.newContext({ viewport: { width: 1280, height: 720 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async () => { await window.__vc.setLanguage("de"); });
const messen = (sel) => page.evaluate((sel) => {
  const rgba = (s) => { const m = (s.match(/[\d.]+/g) ?? [0, 0, 0, 0]).map(Number); return { r: m[0], g: m[1], b: m[2], a: m[3] ?? 1 }; };
  const mix = (f, b) => ({ r: f.r * f.a + b.r * (1 - f.a), g: f.g * f.a + b.g * (1 - f.a), b: f.b * f.a + b.b * (1 - f.a), a: 1 });
  const lum = (c) => { const q = [c.r, c.g, c.b].map((v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126 * q[0] + 0.7152 * q[1] + 0.0722 * q[2]; };
  const kon = (a, b) => { const x = lum(a), y = lum(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
  const grund = (el) => { let e = el.parentElement; while (e) { const c = rgba(getComputedStyle(e).backgroundColor); if (c.a > 0.5) return c; e = e.parentElement; } return { r: 255, g: 255, b: 255, a: 1 }; };
  const els = [...document.querySelectorAll(sel)].filter((e) => { const b = e.getBoundingClientRect(); const c = rgba(getComputedStyle(e).backgroundColor); return b.width > 8 && c.r === 255 && c.g === 255 && c.b === 255 && c.a === 1; });
  if (!els.length) return null;
  const e = els[0], cs = getComputedStyle(e), umg = grund(e), fuell = { r: 255, g: 255, b: 255, a: 1 }, rand = mix(rgba(cs.borderTopColor), umg);
  const bw = parseFloat(cs.borderTopWidth);
  return { gefunden: els.length, fuellZuUmgebung: kon(fuell, umg), randZuFuellung: kon(rand, fuell), randZuUmgebung: kon(rand, umg), rand: cs.borderTopColor, bw };
}, sel);
const pruefen = (name, theme, r) => {
  ok(r !== null, `${theme}: ${name}: weißes Farbfeld gefunden`);
  if (!r) return;
  const sichtbar = r.fuellZuUmgebung >= 2 || (r.bw >= 1 && r.randZuFuellung >= 2 && r.randZuUmgebung >= 2);
  ok(sichtbar, `${theme}: ${name}: Farbfeld grenzt sich ab (Füllung/Umgebung ${r.fuellZuUmgebung.toFixed(1)}, Rand ${r.rand} zu Füllung ${r.randZuFuellung.toFixed(1)}, zu Umgebung ${r.randZuUmgebung.toFixed(1)})`);
};
const szenen = [
  ["zeichensatz", gfx, "graphics/font.vcchar", ".cg button.f"],
  ["kacheln", gfx, "graphics/level_tiles.vctiles", ".cg button.f"],
  ["palette", pal, "graphics/pal65.vcpal", "div.fz"],
];
for (const [theme, name] of [["dark", "dunkel"], ["light", "hell"], ["contrast", "kontrast"]]) {
  await page.evaluate((t) => { window.__vc.setTheme(t); }, theme); await page.waitForTimeout(400);
  for (const [id, proj, datei, sel] of szenen) {
    await page.evaluate(async ([p, f]) => { await window.__vc.openProject(p); await window.__vc.openFile(f); }, [proj, datei]); await page.waitForTimeout(1300);
    pruefen(id, name, await messen(sel));
    if (bilder) await page.screenshot({ path: join(bilder, `farbfeld-${id}-${name}.png`) });
  }
}
console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close(); process.exit(fails.length ? 1 : 0);
