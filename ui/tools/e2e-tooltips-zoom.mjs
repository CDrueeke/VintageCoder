// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest „Tooltips und Menüs unter Zoom“ (dev#89, dev#90): bei 900 × 600 und Zoom 1,0 / 1,5 / 1,75 / 2,0 (CSS-`zoom` auf <html> wie `setZoom`) liegt jeder Tooltip
// (Baustein Tooltip und Aktion `hinweis`) vollständig im Fenster und dicht am Auslöser; das Menü „Weitere Aktionen“ der Debugger-Leiste liegt im Fenster, und
// jeder gesperrte Eintrag nennt seinen Grund im Eintrag selbst (DESIGN.md 11.10), unverkürzt. Gemessen wird in Fensterpixeln (getBoundingClientRect).
// Aufruf: node tools/e2e-tooltips-zoom.mjs <vice|ohne> <Kopie von examples/c64/jumprun> [Bilderordner]
//   vice: Attrappe VC_TEST_FAKE_DEBUG=1;  ohne: VC_TEST_FAKE_DEBUG=ultimate (Gerät ohne Register und Bild, Takte und Bild gesperrt)
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const [modus, proj, shots] = process.argv.slice(2);
if (!modus || !proj) { console.error("Aufruf: node tools/e2e-tooltips-zoom.mjs <vice|ohne> <c64 jumprun> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const W = 900, H = 600;
const page = await (await browser.newContext({ viewport: { width: W, height: H } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const THEMA = process.env.VC_E2E_THEME ?? "dark";
const warte = (ms = 450) => page.waitForTimeout(ms);
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async (p) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); }, proj); await warte(900);
await page.evaluate((th) => window.__vc.setTheme(th), THEMA);
await page.evaluate(() => window.__vc.runCommand("nav:debug")); await warte();
await page.locator("[data-dbg=start]").click();
try { await page.waitForSelector(modus === "vice" ? "[data-dbg=register]" : "[data-dbg=ohne-register]", { timeout: 120000 }); } catch { /* wird unten gemeldet */ }
await warte(900);

const zoomen = async (z) => { await page.evaluate((z) => document.documentElement.style.setProperty("zoom", z === 1 ? "" : String(z)), z); await warte(700); };

/** Auslöser mit Tooltip: Hüllen des Bausteins (span[aria-describedby]) und Elemente mit `use:hinweis` (data-tip); nur die ganz sichtbaren */
const ausloeser = () => page.evaluate(([W, H]) => {
  const liste = [];
  const sicht = (r) => r.width > 0 && r.height > 0 && r.left >= 0 && r.top >= 0 && r.right <= W && r.bottom <= H;
  for (const el of document.querySelectorAll("span[aria-describedby], [data-tip]")) {
    const id = el.getAttribute("aria-describedby"); if (id === "vc-tip-global" && !el.dataset.tip) continue;
    const r = el.getBoundingClientRect(); if (!sicht(r)) continue;
    const t = id && id !== "vc-tip-global" ? document.getElementById(id)?.textContent ?? "" : el.dataset.tip ?? "";
    if (!t.trim()) continue;
    el.dataset.tzi = String(liste.length); liste.push({ i: liste.length, x: r.left + r.width / 2, y: r.top + r.height / 2, r: [r.left, r.top, r.right, r.bottom], hoch: r.height / (parseFloat(document.documentElement.style.zoom) || 1) > 48, text: t.slice(0, 30) });
  }
  return liste;
}, [W, H]);

for (const z of [1, 1.5, 1.75, 2]) {
  await zoomen(z);
  const alle = await ausloeser();
  // gleichmäßig höchstens 40 Auslöser, die rechten und unteren immer dabei
  const wahl = alle.length <= 40 ? alle : [...alle].sort((a, b) => b.r[2] + b.r[3] - (a.r[2] + a.r[3])).slice(0, 20).concat(alle.filter((_, i) => i % Math.ceil(alle.length / 20) === 0));
  const schlecht = []; let gezeigt = 0;
  for (const a of new Set(wahl)) {
    await page.mouse.move(2, H - 2); await warte(60);
    await page.mouse.move(a.x, a.y); await page.waitForSelector(".tip", { timeout: 1500 }).catch(() => {}); await warte(80);
    const mm = await page.evaluate(() => { const t = document.querySelector(".tip"); if (!t) return null; const r = t.getBoundingClientRect(); return { r: [r.left, r.top, r.right, r.bottom], ab: t.scrollWidth > t.clientWidth + 1 || t.scrollHeight > t.clientHeight + 1 }; });
    const m = mm && mm.r;
    if (!m) { const verdeckt = await page.evaluate(([x, y, i]) => { const e = document.elementFromPoint(x, y); const t = document.querySelector(`[data-tzi="${i}"]`); return !e || !t || !(t.contains(e) || e.contains(t)); }, [a.x, a.y, a.i]); if (verdeckt) continue;   // Auslöser von etwas anderem überdeckt: kein Tooltip-Fehler
    if (!/^Meldung/.test(a.text)) schlecht.push(`${a.text}: kein Tooltip`); continue; }   // Meldungen (Toasts) verschwinden von selbst
    gezeigt++;
    const [l, t, r, b] = m, [al, at, ar, ab] = a.r;
    const im = l >= 0 && t >= 0 && r <= W && b <= H;
    // dicht am Auslöser: links bündig (oder am Rand verschoben), darunter (oder umgeklappt darüber); hohe Auslöser: am Zeiger
    const nahX = a.hoch ? Math.abs(l - a.x) < 40 || r >= W - 14 : Math.abs(l - al) < 8 || r >= W - 14 || l <= 8 || (l <= ar && r >= al);
    const nahY = a.hoch ? Math.abs(t - a.y) < 60 || b >= a.y - 70 : Math.abs(t - (ab + 6)) < 10 || Math.abs(b - (at - 8)) < 10 || (b <= at && t >= 0) || (t >= ab);
    if (mm.ab) schlecht.push(`${a.text}: Tooltip-Text abgeschnitten`);
    if (!im || !nahX || !nahY) schlecht.push(`${a.text}: Tooltip [${m.map(Math.round)}] Auslöser [${a.r.map(Math.round)}]${im ? "" : " ausserhalb"}${nahX && nahY ? "" : " weit weg"}`);
  }
  ok(gezeigt >= 8, `${W}×${H} Zoom ${z}: ${gezeigt} Tooltips gemessen (von ${alle.length} sichtbaren Auslösern)`);
  ok(schlecht.length === 0, `${W}×${H} Zoom ${z}: jeder Tooltip liegt ganz im Fenster und am Auslöser${schlecht.length ? " – " + schlecht.slice(0, 6).join(" | ") : ""}`);
  if (z === 1.5) await snap(`tooltips-zoom15-${modus}-${THEMA}`);

  // Menü „Weitere Aktionen“ der Werkzeugleiste: im Fenster; gesperrte Einträge mit Grund im Eintrag, nichts abgeschnitten
  await page.mouse.move(2, H - 2); await warte(100);
  const mehr = page.locator("[data-rahmen=leiste] [aria-haspopup=menu]").first();
  if (await mehr.isVisible().catch(() => false)) {
    await mehr.click(); await page.waitForSelector("[role=menu]", { timeout: 3000 }).catch(() => {}); await warte(250);
    const pop = await page.evaluate(() => {
      const p = document.querySelector(".popup"); if (!p) return null; const r = p.getBoundingClientRect();
      const eintraege = [...p.querySelectorAll("[role^=menuitem]")].map((e) => ({ t: e.textContent.trim().replace(/\s+/g, " "), gesperrt: e.getAttribute("aria-disabled") === "true", grund: e.querySelector(".mgrund")?.textContent.trim() ?? "", abgeschnitten: e.scrollWidth > e.clientWidth + 1 || [...e.querySelectorAll("*")].some((c) => c.scrollWidth > c.clientWidth + 1 && getComputedStyle(c).overflow !== "visible") }));
      return { r: [r.left, r.top, r.right, r.bottom], eintraege };
    });
    ok(pop && pop.r[0] >= 0 && pop.r[1] >= 0 && pop.r[2] <= W && pop.r[3] <= H, `${W}×${H} Zoom ${z}: Menü „Weitere Aktionen“ liegt im Fenster ${pop ? "[" + pop.r.map(Math.round) + "]" : ""}`);
    if (pop) {
      const gesperrt = pop.eintraege.filter((e) => e.gesperrt);
      ok(gesperrt.every((e) => e.grund.length > 3), `${W}×${H} Zoom ${z}: jeder gesperrte Menüeintrag nennt den Grund${gesperrt.length ? " (" + gesperrt.map((e) => e.t).join(" | ") + ")" : " (keiner gesperrt)"}`);
      ok(pop.eintraege.every((e) => !e.abgeschnitten), `${W}×${H} Zoom ${z}: kein Menüeintrag ist abgeschnitten`);
      if (modus === "ohne" && z >= 1.5) ok(gesperrt.length >= 1, `${W}×${H} Zoom ${z}: im Menü steht mindestens ein gesperrter Eintrag (Bild/Takte), Bild: ${gesperrt.map((e) => e.t).join(" | ")}`);
    }
    if (z === 1.5) await snap(`menue-zoom15-${modus}-${THEMA}`);
    await page.keyboard.press("Escape"); await warte(150);
  } else console.log(`Zoom ${z}: kein Menü „Weitere Aktionen“ sichtbar (alles passt in die Leiste)`);
}
// 1440 × 900 zum Ansehen (Zoom 1): Tooltip am Rückblick-Knopf
await zoomen(1); await page.setViewportSize({ width: 1440, height: 900 }); await warte(500);
const rb = page.locator("[data-dbg=rueckblick]"); if (await rb.count()) { const b = await rb.boundingBox(); if (b) { await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2); await page.waitForSelector(".tip", { timeout: 2000 }).catch(() => {}); await warte(150); await snap(`tooltip-1440-${modus}-${THEMA}`); } }
console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close(); process.exit(fails.length ? 1 : 0);
