// SPDX-License-Identifier: GPL-3.0-or-later
// Bilder und Messung zum Zyklen-Rand im Editor (dunkel, 1400 × 900): Abstand Zeilennummer → Codeanfang mit Zyklen, ohne Zyklen und vor der Umstellung.
// Aufruf: node tools/bilder-zyklen.mjs <vorher|nachher> <Ordner mit c64/jumprun und common/ (Kopie!)> <Bilderordner>   (Prüfbrücke und Vite laufen; VC_E2E_VITE, VC_E2E_BRIDGE)
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

const [modus, base, shots] = process.argv.slice(2);
if (!shots) { console.error("Aufruf: node tools/bilder-zyklen.mjs <vorher|nachher> <Ordner> <Bilder>"); process.exit(2); }
mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1400, height: 900 } })).newPage();
page.on("pageerror", (e) => console.log("Seitenfehler", e.message));
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`);
await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async ([p]) => { await window.__vc.setLanguage("de"); window.__vc.setTheme("dark"); await window.__vc.openProject(p); await window.__vc.openFile("jumprun.asm"); }, [join(base, "c64/jumprun")]);
await page.waitForSelector(".cm-content");
// Abstand vom rechten Rand der Zeilennummer (Text) zum linken Rand des ersten Zeichens der Zeile (Text), in px
const messen = () => page.evaluate(() => {
  const rechts = (el) => { const r = document.createRange(); r.selectNodeContents(el); return r.getBoundingClientRect().right; };
  const links = (el) => {
    const w = document.createTreeWalker(el, NodeFilter.SHOW_TEXT); let t;
    while ((t = w.nextNode())) { const s = t.textContent ?? ""; const i = s.length - s.trimStart().length; if (s.trim()) { const r = document.createRange(); r.setStart(t, i); r.setEnd(t, i + 1); return r.getBoundingClientRect().left; } }
    return NaN;
  };
  const zeilen = [...document.querySelectorAll(".cm-line")].filter((l) => (l.textContent ?? "").trim());
  const nums = [...document.querySelectorAll(".cm-lineNumbers .cm-gutterElement")].filter((e) => /^\d+$/.test(e.textContent ?? ""));
  const num = nums.find((e) => zeilen.some((l) => Math.abs(l.getBoundingClientRect().top - e.getBoundingClientRect().top) < 2));
  const zeile = zeilen.find((l) => Math.abs(l.getBoundingClientRect().top - (num?.getBoundingClientRect().top ?? 0)) < 2);
  const cyc = document.querySelector(".cm-gutter-cyc"); const cr = cyc?.getBoundingClientRect(); const nl = document.querySelector(".cm-lineNumbers")?.getBoundingClientRect();
  return { zeile: Number(num?.textContent), abstand: +(links(zeile) - rechts(num)).toFixed(1), cycBreite: cr ? +cr.width.toFixed(1) : 0, cycLinks: cr ? +cr.left.toFixed(1) : null, nummernLinks: nl ? +nl.left.toFixed(1) : null, codeLinks: +(document.querySelector(".cm-content")?.getBoundingClientRect().left ?? 0).toFixed(1) };
});
console.log(modus, "vor dem Build (kein Zyklenwert)", JSON.stringify(await messen())); await page.locator(".cm-editor").first().screenshot({ path: join(shots, `${modus}-vor-bau.png`) });
const vor = await page.evaluate(() => window.__vc.bau.last?.at ?? 0);
await page.getByRole("button", { name: "Build" }).first().click();
await page.waitForFunction((v) => !window.__vc.bau.running && !!window.__vc.bau.last && window.__vc.bau.last.at !== v, vor, { timeout: 60000 });
await page.mouse.move(700, 450); await page.mouse.wheel(0, 1500);
await page.waitForFunction(() => [...document.querySelectorAll(".cm-gutter-cyc .cyc")].some((c) => c.textContent), null, { timeout: 8000 });
await page.waitForTimeout(800);
const bild = async (n) => { await page.locator(".cm-editor").first().screenshot({ path: join(shots, n + ".png") }); };
console.log(modus, "mit Zyklen", JSON.stringify(await messen())); await bild(`${modus}-mit-zyklen`);
if (modus === "nachher") {
  await page.evaluate(() => window.__vc.runCommand("zyklen_anzeigen")); await page.waitForTimeout(400);
  console.log(modus, "ohne Zyklen", JSON.stringify(await messen())); await bild("nachher-ohne-zyklen");
}
await browser.close();
