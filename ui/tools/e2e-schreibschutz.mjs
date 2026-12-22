// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest #59: schreibgeschütztes Projekt. Öffnen meldet nichts; beim Build kommt die Meldung mit „Kopie anlegen …“ (einmal), „Nur ansehen“ lässt den Build laufen,
// der dann Klartext mit Pfad meldet (kein „os error 13“); „Kopie anlegen …“ öffnet den Kopier-Dialog.
// Aufruf: node tools/e2e-schreibschutz.mjs <Projektkopie (wird auf chmod -w gesetzt und danach zurück)> [Bilderordner]   (Ports: VC_E2E_VITE, VC_E2E_BRIDGE; Vorgabe 1420 und 17420)
import { webkit } from "playwright";
import { chmodSync, mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-schreibschutz.mjs <Projektkopie>"); process.exit(2); }
if (process.platform === "win32") { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const VITE = process.env.VC_E2E_VITE ?? "1420", BRIDGE = process.env.VC_E2E_BRIDGE ?? "17420";
chmodSync(proj, 0o555);
const browser = await webkit.launch(); const page = await (await browser.newContext({ viewport: { width: 1400, height: 900 } })).newPage();
const fails = []; let n = 0; const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const warte = (ms = 400) => page.waitForTimeout(ms);
if (shots) mkdirSync(shots, { recursive: true });
try {
  await page.goto(`http://127.0.0.1:${VITE}/?bridge=${BRIDGE}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
  await page.evaluate(async (p) => { await window.__vc.setLanguage("de"); window.__vc.setTheme("dark"); await window.__vc.openProject(p); }, proj); await warte(800);
  const dlg = page.locator("dialog[open]");
  ok(await page.evaluate(() => window.__vc.ui.project.readonly) === true, "Kern meldet das Projekt als schreibgeschützt");
  ok(await dlg.count() === 0, "Öffnen allein: keine Meldung");
  await page.evaluate(() => { void window.__vc.buildRun(); }); await page.waitForSelector("dialog[open] [data-rf=text]"); await warte(200);
  const text = await dlg.innerText();
  ok(/schreibgeschützten Bereich/.test(text) && text.includes(proj) && /Kopie anlegen/.test(text) && /Nur ansehen/.test(text), "Meldung nennt Pfad, „Kopie anlegen …“ und „Nur ansehen“: " + text.replace(/\s+/g, " ").slice(0, 120));
  const kl = async (sel) => page.evaluate((s) => document.querySelector(s)?.className ?? "", sel);
  ok(!/danger/.test(await kl("[data-rf=confirm]")) && /pri/.test(await kl("[data-rf=confirm]")) && !/danger/.test(await kl("[data-rf=alt]")) && !/danger/.test(await kl("[data-rf=cancel]")), "Rückfrage nicht rot: „Kopie anlegen …“ Primär, „Nur ansehen“ und „Abbrechen“ normal (DESIGN.md 11.13)");
  if (shots) await page.screenshot({ path: join(shots, "schreibschutz-meldung.png") });
  await page.locator("[data-rf=alt]").click(); await warte(2500);
  const log = await page.evaluate(() => JSON.stringify(window.__vc.bau?.log ?? []) + document.body.innerText);
  ok(!/os error 13/.test(log) && log.includes("schreibgeschützten"), "Build meldet Klartext statt „os error 13“");
  await page.evaluate(() => { void window.__vc.buildRun(); }); await warte(1500);
  ok(await dlg.count() === 0, "Zweiter Build: keine zweite Meldung (einmal je Projekt)");
  // „Kopie anlegen …“ in einem frischen Lauf: Sitzung neu laden
  await page.reload(); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
  await page.evaluate(async (p) => { await window.__vc.openProject(p); }, proj); await warte(600);
  await page.evaluate(() => { void window.__vc.buildRun(); }); await page.waitForSelector("dialog[open] [data-rf=confirm]");
  await page.locator("[data-rf=confirm]").click(); await warte(800);
  ok(await page.evaluate(() => window.__vc.kop?.open ?? document.body.innerText.includes("kopieren")), "„Kopie anlegen …“ öffnet den Kopier-Dialog");
  if (shots) await page.screenshot({ path: join(shots, "schreibschutz-kopie.png") });
  // (b) Nach dem Anlegen der Kopie läuft der Build in der Kopie weiter
  await page.locator("dialog[open] .btn.pri").click(); await page.waitForFunction((p) => window.__vc.ui.project?.root !== p && window.__vc.bau.log.length > 0, proj, { timeout: 20000 }).catch(() => {}); await warte(500);
  const kopie = await page.evaluate(() => window.__vc.ui.project);
  ok(kopie && kopie.root !== proj && kopie.readonly === false, "Kopie ist geöffnet und schreibbar: " + kopie?.root);
  const blog = await page.evaluate(() => JSON.stringify(window.__vc.bau.log));
  ok(/Build/.test(blog) && !/os error 13/.test(blog), "Build startete nach dem Anlegen der Kopie von selbst");
  if (kopie && kopie.root !== proj) rmSync(kopie.root, { recursive: true, force: true });
  // (b) Änderung: dieselbe Datei geht in der Kopie wieder auf
  await page.reload(); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
  await page.evaluate(async (p) => { await window.__vc.openProject(p); }, proj); await warte(600);
  const datei = await page.evaluate(() => { const f = (n) => n.flatMap((x) => (x.children ? f(x.children) : [x])); return f(window.__vc.ui.project.tree).map((x) => x.rel).find((r) => /\.(asm|bas)$/.test(r)); });
  await page.evaluate(async (r) => { await window.__vc.openFile(r); }, datei); await warte(600);
  await page.evaluate(() => { const v = document.querySelector(".cm-content"); v.focus(); }); await page.keyboard.type("x");
  await page.waitForSelector("dialog[open] [data-rf=confirm]"); await page.locator("[data-rf=confirm]").click(); await warte(800);
  await page.locator("dialog[open] .btn.pri").click(); await page.waitForFunction((a) => window.__vc.ui.project?.readonly === false && window.__vc.ed.active === a, datei, { timeout: 20000 }).catch(() => {}); await warte(300);
  const nach = await page.evaluate(() => ({ root: window.__vc.ui.project.root, aktiv: window.__vc.ed.active, ro: window.__vc.ui.project.readonly }));
  ok(nach.ro === false && nach.root !== proj && nach.aktiv === datei, "Änderung: Kopie geöffnet, dieselbe Datei aktiv: " + JSON.stringify(nach) + " erwartet " + datei);
  if (nach.root !== proj) rmSync(nach.root, { recursive: true, force: true });
} finally { chmodSync(proj, 0o755); }
console.log("\n" + n + " Prüfungen, " + fails.length + " Fehler"); await browser.close(); process.exit(fails.length ? 1 : 0);
