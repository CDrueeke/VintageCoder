// SPDX-License-Identifier: GPL-3.0-or-later
// Bilder und Messwerte zum Rand des Code-Editors (DESIGN 6.2, Variante V1): alle Zustände (Haltepunkt, Lesezeichen, beides, Debug-Zeile, Warnung, Fehler, gefalteter Block, Zyklen links nach Build)
// in dunkel, hell und hohem Kontrast, 1400 × 900 und 900 × 600, dazu Detailbilder (Zoom 3×) und Messwerte (messwerte.json).
// Aufruf: node tools/bilder-rand.mjs <Projektkopie mit raender.asm (wird verändert!)> <Bilderordner>   (Prüfbrücke und Vite laufen; VC_E2E_VITE, VC_E2E_BRIDGE)
import { webkit } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const [proj, shots] = process.argv.slice(2);
if (!shots) { console.error("Aufruf: node tools/bilder-rand.mjs <Projektkopie> <Bilder>"); process.exit(2); }
mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const THEMES = [["dunkel", "dark"], ["hell", "light"], ["kontrast", "contrast"]];
const GROESSEN = [[1400, 900], [900, 600]];
const messwerte = {};

async function aufbauen(theme, w, h, dsf) {
  const page = await (await browser.newContext({ viewport: { width: w, height: h }, deviceScaleFactor: dsf })).newPage();
  page.on("pageerror", (e) => console.log("Seitenfehler", e.message));
  await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`);
  await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
  await page.evaluate(async ([p, th]) => { await window.__vc.setLanguage("de"); window.__vc.setTheme(th); await window.__vc.openProject(p); await window.__vc.openFile("raender.asm"); }, [proj, theme]);
  await page.waitForSelector(".cm-content"); await page.waitForTimeout(1200);
  await page.addStyleTag({ content: ".toast,.toasts{display:none !important}" });
  // Build: Zyklen erscheinen links der Nummern
  const vor = await page.evaluate(() => window.__vc.bau.last?.at ?? 0);
  await page.evaluate(() => { void window.__vc.runCommand("bauen"); });
  await page.waitForFunction((v) => !window.__vc.bau.running && !!window.__vc.bau.last && window.__vc.bau.last.at !== v, vor, { timeout: 60000 }).catch(() => {});
  await page.waitForTimeout(800);
  await page.evaluate(() => { window.__vc.ed.dock = null; }); await page.waitForTimeout(300);
  const nummer = (k) => page.locator(".cm-lineNumbers .cm-gutterElement", { hasText: new RegExp("^" + k + "$") }).first();
  // Fehler: Operand von „jmp .frame“ (Zeile 29) entfernen (getippt, damit die Sprachdienste es melden)
  await nummer(29).evaluate(() => {}); await page.locator(".cm-line", { hasText: "jmp .frame" }).click(); await page.keyboard.press("End"); for (let i = 0; i < 7; i++) await page.keyboard.press("Backspace");
  await page.waitForSelector(".cm-lineNumbers .vc-err", { timeout: 8000 }).catch(() => {});
  // Haltepunkt 22, Lesezeichen 24, beides 25, Debug-Zeile 27, gefalteter Block ab 15
  // Marken gehören dem Projekt: frühere Läufe lassen sie stehen, deshalb nur setzen, was noch fehlt (und das Übrige entfernen)
  const soll = { "vc-bp": [22, 25], "vc-bm": [24, 25] };
  for (const [kl, zeilen] of Object.entries(soll)) {
    const shift = kl === "vc-bm";
    for (const k of await page.evaluate((kl) => [...document.querySelectorAll(".cm-lineNumbers ." + kl)].map((e) => Number(e.textContent)), kl)) if (!zeilen.includes(k)) { if (shift) await page.keyboard.down("Shift"); await nummer(k).click(); if (shift) await page.keyboard.up("Shift"); }
    for (const k of zeilen) if (!(await nummer(k).getAttribute("class")).includes(kl)) { if (shift) await page.keyboard.down("Shift"); await nummer(k).click(); if (shift) await page.keyboard.up("Shift"); }
  }
  await page.evaluate(() => window.__vc.setDebugZeile("raender.asm", 27));
  const fy = await nummer(15).evaluate((e) => e.getBoundingClientRect().top + 8); const fx = await page.evaluate(() => { const r = document.querySelector(".cm-foldGutter").getBoundingClientRect(); return r.left + r.width / 2; });
  await page.mouse.click(fx, fy); await page.waitForTimeout(300);
  await page.locator(".cm-line", { hasText: "daten:" }).click();   // Cursor weg von den Zeilen mit Zuständen
  await page.mouse.move(w / 2, h - 5); await page.waitForTimeout(500);
  return page;
}

const messen = (page) => page.evaluate(() => {
  const nums = [...document.querySelectorAll(".cm-lineNumbers .cm-gutterElement")].filter((e) => e.textContent.trim());
  const n = nums.find((e) => e.textContent.trim() === "21") ?? nums[nums.length - 1];
  const rn = document.createRange(); rn.selectNodeContents(n); const zr = rn.getBoundingClientRect();
  const line = [...document.querySelectorAll(".cm-line")].find((l) => Math.abs(l.getBoundingClientRect().top - n.getBoundingClientRect().top) < 3);
  const tw = document.createTreeWalker(line, NodeFilter.SHOW_TEXT); const t = tw.nextNode(); const rc = document.createRange(); rc.setStart(t, 0); rc.setEnd(t, 1);
  const g = document.querySelector(".cm-gutters").getBoundingClientRect(); const c = document.querySelector(".cm-content").getBoundingClientRect();
  const br = (s) => { const e = document.querySelector(s); return e ? +e.getBoundingClientRect().width.toFixed(1) : 0; };
  const cs = getComputedStyle(document.querySelector(".cm-content"));
  return { zeile: Number(n.textContent), abstand: +(rc.getBoundingClientRect().left - zr.right).toFixed(1), zeichenbreite: +(parseFloat(getComputedStyle(line).fontSize) * 0.6).toFixed(2),
    randbreite: +(c.left - g.left).toFixed(1), spalten: { zyklen: br(".cm-gutter-cyc"), falten: br(".cm-foldGutter"), zeilennummer: br(".cm-lineNumbers") }, numzelle: { b: +n.getBoundingClientRect().width.toFixed(1), h: +n.getBoundingClientRect().height.toFixed(1) },
    zyklenSichtbar: [...document.querySelectorAll(".cm-gutter-cyc .cyc")].filter((e) => e.textContent).length, zustaende: { bp: document.querySelectorAll(".cm-lineNumbers .vc-bp").length, bm: document.querySelectorAll(".cm-lineNumbers .vc-bm").length, err: document.querySelectorAll(".cm-lineNumbers .vc-err").length, warn: document.querySelectorAll(".cm-lineNumbers .vc-warn").length, dbg: document.querySelectorAll(".cm-lineNumbers .vc-dbg").length } };
});

for (const [name, theme] of THEMES) {
  for (const [w, h] of GROESSEN) {
    const page = await aufbauen(theme, w, h, 1); const m = (messwerte[`${name}-${w}x${h}`] = await messen(page));
    console.log(name, w + "x" + h, JSON.stringify(m));
    await page.screenshot({ path: join(shots, `rand-${name}-${w}x${h}.png`) });
    await page.context().close();
  }
  const page = await aufbauen(theme, 1400, 900, 3);
  const clip = await page.evaluate(() => { const nums = [...document.querySelectorAll(".cm-lineNumbers .cm-gutterElement")].filter((e) => e.textContent.trim()); const a = nums.find((e) => e.textContent.trim() === "15") ?? nums[0]; const b = nums[nums.length - 1]; const x = document.querySelector(".cm-gutters").getBoundingClientRect().left; return { x: Math.floor(x) - 4, y: Math.floor(a.getBoundingClientRect().top) - 6, width: 520, height: Math.min(Math.ceil(b.getBoundingClientRect().bottom - a.getBoundingClientRect().top) + 12, 420) }; });
  await page.screenshot({ path: join(shots, `rand-${name}-detail-x3.png`), clip });
  await page.context().close();
}
writeFileSync(join(shots, "messwerte.json"), JSON.stringify(messwerte, null, 1));
await browser.close();
