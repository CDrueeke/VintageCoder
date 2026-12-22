// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest breite Dialoge (Issue #23): Höhe aus dem Inhalt, Körper scrollt, Flex-Basis nicht 0.
// Unter WebKitGTK ab 2.52 fällt `flex: 1` (Basis 0%) in einer Spalte mit unbestimmter Höhe auf ~0 zusammen; Playwright-WebKit zeigt das nicht,
// darum prüft der Test zusätzlich die Ursache (berechnetes flex-basis) und die Höhen bei mehreren Fenstergrößen.
// Aufruf: node tools/e2e-dialoge.mjs <Projektkopie>   (Vite auf :1420 und `vintagecoder` mit VC_TESTBRIDGE=17420 VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1)
import { webkit } from "playwright";
const [proj] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-dialoge.mjs <Projektkopie>"); process.exit(2); }
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`);
await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async ([p]) => { await window.__vc.openProject(p); }, [proj]); await page.waitForTimeout(700);
for (const [w, h] of [[1440, 900], [1000, 600], [800, 400]]) {
  await page.setViewportSize({ width: w, height: h });
  await page.evaluate(() => { void window.__vc.runCommand("projekt_neu"); });
  await page.waitForSelector("dialog.wide[open]"); await page.waitForTimeout(300);
  const m = await page.evaluate(() => {
    const d = document.querySelector("dialog.wide[open]"), b = d.querySelector(".db");
    const r = d.getBoundingClientRect(), br = b.getBoundingClientRect();
    return { dh: r.height, bh: br.height, inh: b.scrollHeight, basis: getComputedStyle(b).flexBasis, vh: window.innerHeight };
  });
  const tag = `${w}×${h}`;
  ok(m.basis !== "0%" && m.basis !== "0px", `${tag}: Flex-Basis des Dialogkörpers ist nicht 0 (${m.basis})`);
  ok(m.dh <= m.vh * 0.92 + 2, `${tag}: Dialog passt ins Fenster (${Math.round(m.dh)} von ${m.vh} px)`);
  ok(m.bh >= Math.min(m.inh, m.vh * 0.5) - 2, `${tag}: Dialogkörper zeigt seinen Inhalt oder mindestens die halbe Fensterhöhe (${Math.round(m.bh)} px, Inhalt ${m.inh})`);
  await page.keyboard.press("Escape"); await page.waitForTimeout(200);
}
console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close();
process.exit(fails.length ? 1 : 0);
