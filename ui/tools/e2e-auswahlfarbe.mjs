// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest „Auswahlfarbe im Code-Editor“: Textauswahl und aktuelle Zeile haben in jedem Farbschema verschiedene Farben, die Auswahl ist deutlich stärker, der Text bleibt lesbar (WCAG-Kontrast ≥ 4,5).
// Aufruf: node tools/e2e-auswahlfarbe.mjs <Kopie von examples/c64/jumprun> [Bilderordner]   (Vite :1420, vintagecoder mit VC_TESTBRIDGE=17420 VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1)
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
const [proj, bilder] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-auswahlfarbe.mjs <Projektkopie> [Bilder]"); process.exit(2); }
if (bilder) mkdirSync(bilder, { recursive: true });
const MOD = process.platform === "darwin" ? "Meta" : "Control";
const browser = await webkit.launch(); const page = await (await browser.newContext({ viewport: { width: 1280, height: 720 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async ([p]) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); await window.__vc.openFile("jumprun.asm"); await window.__vc.runCommand("nav:code"); }, [proj]); await page.waitForTimeout(1000);
for (const [theme, name] of [["dark", "dunkel"], ["light", "hell"], ["contrast", "kontrast"]]) {
  await page.evaluate((t) => { window.__vc.setTheme(t); }, theme); await page.waitForTimeout(400);
  await page.locator(".cm-content").click(); await page.keyboard.press(`${MOD}+ArrowDown`); await page.keyboard.press("ArrowUp"); await page.keyboard.press("ArrowUp");
  await page.keyboard.press("Home"); await page.keyboard.press("Shift+ArrowDown"); await page.keyboard.press("Shift+ArrowDown"); await page.keyboard.press("Shift+ArrowRight"); await page.waitForTimeout(300);
  const r = await page.evaluate(() => {
    const rgba = (s) => { const m = s.match(/[\d.]+/g).map(Number); return { r: m[0], g: m[1], b: m[2], a: m[3] ?? 1 }; };
    const mix = (f, b) => ({ r: f.r * f.a + b.r * (1 - f.a), g: f.g * f.a + b.g * (1 - f.a), b: f.b * f.a + b.b * (1 - f.a) });
    const lum = (c) => { const q = [c.r, c.g, c.b].map((v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126 * q[0] + 0.7152 * q[1] + 0.0722 * q[2]; };
    const sel = document.querySelector(".cm-selectionBackground"), act = document.querySelector(".cm-activeLine"), ed = document.querySelector(".cm-editor"), line = document.querySelector(".cm-line");
    if (!sel || !act) return null;
    const basis = rgba(getComputedStyle(ed).backgroundColor.startsWith("rgba(0, 0, 0, 0)") ? getComputedStyle(document.querySelector(".cm-gutters") ?? ed).backgroundColor : getComputedStyle(ed).backgroundColor); basis.a = 1;
    const cs = rgba(getComputedStyle(sel).backgroundColor), ca = rgba(getComputedStyle(act).backgroundColor), txt = rgba(getComputedStyle(line).color); txt.a = 1;
    const l1 = lum(mix(cs, basis)), l2 = lum(txt), kontrast = (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
    return { sel: getComputedStyle(sel).backgroundColor, act: getComputedStyle(act).backgroundColor, as: cs.a, aa: ca.a, kontrast };
  });
  ok(r !== null, `${name}: Auswahl und aktuelle Zeile sind im Editor vorhanden`);
  if (r) {
    ok(r.sel !== r.act, `${name}: Auswahl (${r.sel}) und aktuelle Zeile (${r.act}) haben verschiedene Farben`);
    ok(r.as >= r.aa * 1.8, `${name}: die Auswahl ist deutlich stärker (Deckkraft ${r.as} gegen ${r.aa})`);
    ok(r.kontrast >= 4.5, `${name}: Text auf der Auswahl bleibt lesbar (Kontrast ${r.kontrast.toFixed(1)} : 1)`);
  }
  if (bilder) await page.screenshot({ path: join(bilder, `auswahl-${name}.png`) });
}
console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close(); process.exit(fails.length ? 1 : 0);
