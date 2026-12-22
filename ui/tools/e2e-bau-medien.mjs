// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest dev#124: Bauen und Starten fragen nach, wenn ein Medien-Editor ungespeicherte Änderungen hat (Speichern und bauen / Ohne Speichern bauen / Abbrechen).
// Aufruf über tools/e2e-bau-medien.sh (Prüfbrücke des echten Kerns, eigene Projektkopie): node tools/e2e-bau-medien.mjs <Projektkopie jumprun> [Bilderordner]
import { webkit } from "playwright";
import { chmodSync, mkdirSync, statSync } from "node:fs";
import { join } from "node:path";

const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-bau-medien.mjs <Projektkopie> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; const ok = (c, m) => { if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
const sprite = join(proj, "graphics/hero_base.vcsprite");
const mtime = () => statSync(sprite).mtimeMs;
const bauZeit = () => page.evaluate(() => window.__vc.bau.last?.at ?? 0);
const dirty = () => page.evaluate(() => window.__vc.sp.view?.dirty === true);
const frage = () => page.locator("dialog[open] [data-rf=text]");
async function male() {
  for (let i = 0; i < 24 && !(await dirty()); i++) {
    const g = await page.evaluate(() => { const c = document.querySelector("canvas[data-cw]"); const r = c.getBoundingClientRect(); return { l: r.left + +c.dataset.ox, t: r.top + +c.dataset.oy, cw: +c.dataset.cw, ch: +c.dataset.ch }; });
    await page.mouse.click(g.l + ((i * 3) % 8 + 0.5) * g.cw, g.t + ((i * 5) % 8 + 0.5) * g.ch); await page.waitForTimeout(400);
  }
}
const warteBau = (vor) => page.waitForFunction((v) => !window.__vc.bau.running && !!window.__vc.bau.last && window.__vc.bau.last.at !== v, vor, { timeout: 60000 }).catch(() => {});

await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`);
await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async ([p]) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); await window.__vc.openFile("jumprun.asm"); }, [proj]);
await page.waitForSelector(".cm-content");

// 1) Nichts Ungespeichertes: kein Dialog
let vor = await bauZeit(); await page.evaluate(() => { void window.__vc.runCommand("bauen"); }); await warteBau(vor);
ok((await page.locator("dialog[open]").count()) === 0 && (await bauZeit()) !== vor, "Ohne ungespeicherte Medien: kein Dialog, der Build läuft");

// 2) Sprite ändern, F7-Weg („bauen“): Dialog mit Dateiname und drei Wegen
await page.evaluate(async () => { await window.__vc.openFile("graphics/hero_base.vcsprite"); }); await page.waitForTimeout(900);
await male(); ok(await dirty(), "Sprite ist ungespeichert");
const m0 = mtime(); vor = await bauZeit();
await page.evaluate(() => { void window.__vc.runCommand("starten"); }); await page.waitForSelector("dialog[open] [data-rf=text]");
const text = await frage().innerText();
ok(/hero_base\.vcsprite/.test(text) && /^Diese Datei|ungespeicherte/.test(text), "Dialog nennt die Datei: " + text.replace(/\s+/g, " ").slice(0, 140));
ok((await page.locator("dialog[open] .dh").first().innerText()).includes("Ungespeicherte Änderungen in Medien-Editoren"), "Titel: Ungespeicherte Änderungen in Medien-Editoren");
const knoepfe = await page.locator("dialog[open] .df button").allInnerTexts();
ok(JSON.stringify(knoepfe.map((x) => x.trim())) === JSON.stringify(["Abbrechen", "Ohne Speichern bauen", "Speichern und bauen"]), "Knöpfe: " + knoepfe.join(" | "));
ok((await page.locator("dialog[open] [data-rf=confirm]").evaluate((e) => e.classList.contains("pri"))), "„Speichern und bauen“ ist der Primärknopf");
await snap("f5-medien-1-dialog");
// Abbrechen (Esc): nichts passiert
await page.keyboard.press("Escape"); await page.waitForTimeout(400);
ok((await page.locator("dialog[open]").count()) === 0 && (await bauZeit()) === vor && (await dirty()) && mtime() === m0, "Esc/Abbrechen: kein Build, Sprite bleibt ungespeichert, Datei unverändert");

// 3) Ohne Speichern bauen
await page.evaluate(() => { void window.__vc.runCommand("bauen"); }); await page.waitForSelector("dialog[open] [data-rf=alt]");
await page.locator("dialog[open] [data-rf=alt]").click(); await warteBau(vor);
ok((await bauZeit()) !== vor && (await dirty()) && mtime() === m0, "Ohne Speichern bauen: Build läuft, Sprite bleibt ungespeichert, Datei unverändert");

// 4) Speichern und bauen
vor = await bauZeit();
await page.evaluate(() => { void window.__vc.runCommand("bauen"); }); await page.waitForSelector("dialog[open] [data-rf=confirm]");
await page.locator("dialog[open] [data-rf=confirm]").click(); await warteBau(vor);
ok((await bauZeit()) !== vor && !(await dirty()) && mtime() > m0, "Speichern und bauen: Datei gespeichert, Sprite sauber, Build läuft");

// 5) Speichern scheitert (schreibgeschützte Datei): kein Build, Fehler sichtbar
await male(); ok(await dirty(), "Sprite wieder ungespeichert");
chmodSync(sprite, 0o444); chmodSync(join(proj, "graphics"), 0o555); vor = await bauZeit();
await page.evaluate(() => { void window.__vc.runCommand("bauen"); }); await page.waitForSelector("dialog[open] [data-rf=confirm]");
await page.locator("dialog[open] [data-rf=confirm]").click(); await page.waitForTimeout(1500);
const nochDirty = await dirty();
if (await page.locator("dialog[open]").count()) await page.keyboard.press("Escape");
ok((await bauZeit()) === vor && nochDirty, "Speichern gescheitert: es wird nicht gebaut (dirty=" + nochDirty + ")");
chmodSync(join(proj, "graphics"), 0o755); chmodSync(sprite, 0o644);

// 6) Bei 900 x 600 und Zoom 1,5 sichtbar
await page.evaluate(() => { void window.__vc.runCommand("bauen"); }); await page.waitForSelector("dialog[open] [data-rf=confirm]");
await page.setViewportSize({ width: 900, height: 600 }); await page.evaluate(() => window.__vc.setZoom(1.5)); await page.waitForTimeout(500);
const lage = await page.evaluate(() => { const d = document.querySelector("dialog[open]").getBoundingClientRect(); const knopf = [...document.querySelectorAll("dialog[open] .df button")].map((x) => { const r = x.getBoundingClientRect(); return r.left >= 0 && r.right <= innerWidth && r.bottom <= innerHeight; }); return { l: d.left, r: d.right, t: d.top, u: d.bottom, w: innerWidth, h: innerHeight, knopf }; });
ok(lage.l >= 0 && lage.t >= 0 && lage.r <= lage.w + 1 && lage.u <= lage.h + 1 && lage.knopf.every(Boolean), "900x600, Zoom 1,5: Dialog und Knöpfe liegen im sichtbaren Bereich " + JSON.stringify(lage));
await snap("f5-medien-2-900x600-zoom15");
await page.keyboard.press("Escape");
await page.evaluate(() => window.__vc.setZoom(1)); await page.setViewportSize({ width: 1440, height: 900 });
await browser.close();
console.log(fails.length ? `${fails.length} Fehler` : "alle ok"); process.exit(fails.length ? 1 : 0);
