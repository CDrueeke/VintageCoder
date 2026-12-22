// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest „Editoren je Projekt abschalten“: Checkboxen in Projekt ▸ Einstellungen ▸ Editoren, Navigation und Befehlspalette filtern,
// Rückfall auf Code, Datei eines abgeschalteten Typs öffnet als Text, Wahl steht in der Projektdatei (`editors_off`) und bleibt nach erneutem Öffnen.
// Projekt: Kopie von testdata/beispiele/c64/sprite_demo (wird verändert). Aufruf: node tools/e2e-editoren.mjs <Projektordner> [Bilderordner]
import { webkit } from "playwright";
import { mkdirSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-editoren.mjs <Projektordner> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
const warte = (ms = 400) => page.waitForTimeout(ms);
const vcprj = () => readFileSync(join(proj, readdirSync(proj).find((f) => f.endsWith(".vcprj"))), "utf8");
const hauptNav = async () => (await page.locator("nav[aria-label] .seg button:visible .nl").allInnerTexts()).map((x) => x.trim());
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async () => { await window.__vc.setLanguage("de"); });
await page.evaluate((p) => window.__vc.openProject(p), proj); await warte(800);

// 1) Standard: alle an, nichts in der Projektdatei
ok(!/editors_off/.test(vcprj()), "Ein altes Projekt hat kein Feld editors_off (alle Editoren an)");
let nav = await hauptNav(); ok(["Grafik", "Musik", "Daten"].every((x) => nav.includes(x)), "Navigation zeigt Grafik, Musik, Daten: " + nav.join(" | "));

// 2) Karte „Editoren“ in Projekt ▸ Einstellungen
await page.evaluate(() => window.__vc.runCommand("projekt_einstellungen")); await warte(800);
const karte = page.locator("[data-pj-karte=editoren]");
ok(await karte.isVisible(), "Projekt ▸ Einstellungen hat die Karte „Editoren“");
ok((await karte.locator("[role=switch]").count()) === 9 && (await karte.locator("[role=switch][aria-checked=true]").count()) === 9, "Neun Schalter, alle an");
ok(/immer sichtbar/.test(await page.locator("[data-pj=editoren-immer]").innerText()), "Hinweis: Code, Projekt, Debug, Einstellungen, Hilfe bleiben immer sichtbar");
await snap("editoren-1-karte");

// 3) Tracker und Disk abwählen: Musik entfällt, Daten behält Hex und Speicher
await karte.locator("[data-pj-editor=tracker]").click(); await warte(500);
await karte.locator("[data-pj-editor=disk]").click(); await warte(500);
ok(/"editors_off": \[\s*"tracker",\s*"disk"\s*\]/.test(vcprj()), "Die Wahl steht in der Projektdatei (editors_off: tracker, disk)");
nav = await hauptNav(); ok(!nav.includes("Musik") && nav.includes("Daten") && nav.includes("Grafik"), "Musik ist ausgeblendet, Daten und Grafik bleiben: " + nav.join(" | "));
await page.evaluate(() => window.__vc.runCommand("nav:daten")); await warte(300);
const subMenu = async () => { await page.locator("nav[aria-label] .seg button[aria-haspopup=menu]:visible").click(); await page.waitForSelector("[role=menu] [role=menuitemradio]"); const t = await page.locator("[role=menu] [role=menuitemradio]").allInnerTexts(); await page.keyboard.press("Escape"); await page.waitForTimeout(150); return t; };   // Unterseiten stehen im Menü des aktiven Hauptpunkts (Kopfzeile Variante A)
let subs = await subMenu(); ok(subs.map((x) => x.trim()).join() === "Hex,Speicher,Register", "Daten zeigt ohne Disk nur noch Hex, Speicher und Register: " + subs.join(" | "));
// Befehlspalette: Orte und Befehle der abgeschalteten Editoren fehlen
const orte = await page.evaluate(async () => { const { places } = await import("/src/lib/commands.ts"); return places().map((p) => p.id); });
ok(!orte.includes("nav:musik") && !orte.includes("nav:daten:disk") && orte.includes("nav:daten:hex"), "Befehlspalette: kein Ort für Musik und Disk, Hex bleibt");
ok(await page.evaluate(() => { const f = window.__vc.ui; return f.commands.some((c) => c.editor === "tracker"); }), "Die Befehlstabelle kennt die Tracker-Befehle (sie werden gefiltert, nicht gelöscht)");
await page.keyboard.press("Control+k"); await warte(300); await page.keyboard.type("Tracker"); await warte(300);
const treffer = await page.locator("#pal-list [role=option]").allInnerTexts(); ok(!treffer.some((x) => /Tracker/.test(x)), "Befehlspalette findet bei „Tracker“ keinen Tracker-Befehl: " + treffer.join(" | ").slice(0, 120));
await page.keyboard.press("Escape"); await warte(200);

// 4) Aktiver Bereich wird abgeschaltet: Rückfall auf Code
await page.evaluate(() => window.__vc.runCommand("nav:grafik:sprites")); await warte(400);
ok(await page.evaluate(() => window.__vc.ui.mode) === "grafik", "Grafik ▸ Sprites ist aktiv");
await page.evaluate(() => window.__vc.runCommand("projekt_einstellungen")); await warte(500);
await page.evaluate(() => { window.__vc.ui.mode = "grafik"; });   // Zustand „Editor aktiv“ vor dem Abschalten
for (const e of ["sprite", "char", "tiles", "screen", "palette"]) { await page.locator(`[data-pj-editor=${e}]`).evaluate((el) => 0).catch(() => {}); }
await page.evaluate(async () => { const { setzeProjekt } = await import("/src/lib/projekt.svelte.ts"); await setzeProjekt({ editorsOff: ["sprite", "char", "tiles", "screen", "palette", "tracker", "disk"] }); }); await warte(600);
ok(await page.evaluate(() => window.__vc.ui.mode) === "code", "Wird der aktive Bereich abgeschaltet, springt die Oberfläche auf Code");
nav = await hauptNav(); ok(!nav.includes("Grafik") && !nav.includes("Musik") && nav.includes("Code") && nav.includes("Projekt") && nav.includes("Debug"), "Nur Code, Projekt, Debug und Daten (Hex, Speicher) bleiben: " + nav.join(" | "));
await snap("editoren-2-ohne-grafik");

// 5) Datei eines abgeschalteten Typs öffnet als Text im Code-Editor
await page.evaluate(() => window.__vc.openFile("graphics/hero.vcsprite")); await warte(800);
ok(await page.evaluate(() => window.__vc.ui.mode) === "code" && await page.evaluate(() => window.__vc.ed.active) === "graphics/hero.vcsprite", "hero.vcsprite öffnet im Code-Editor (als Text)");
ok(/abgeschaltet/.test(await page.locator("[role=status], .toast, [data-toast]").allInnerTexts().then((a) => a.join(" "))), "Eine Meldung sagt, dass der Sprite-Editor in diesem Projekt abgeschaltet ist");
// Befehl eines abgeschalteten Editors läuft nicht
await page.evaluate(() => window.__vc.runCommand("nav:grafik:sprites")); await warte(300);
ok(await page.evaluate(() => window.__vc.ui.mode) === "code", "nav:grafik:sprites bleibt wirkungslos, solange der Editor aus ist");

// 6) Hilfe bleibt, Themen der abgeschalteten Editoren fehlen
await page.evaluate(() => { window.__vc.ui.extra = "help"; }); await warte(1200);
const themen = (await page.locator("[data-hp=themen] button").allInnerTexts()).join(" | ");
ok(themen.length > 0 && !/Sprite|Tracker/.test(themen), "Hilfe ist erreichbar; Themen von Sprite-Editor und Tracker fehlen: " + themen.slice(0, 100));
await page.evaluate(() => { window.__vc.ui.extra = null; });

// 7) Nach erneutem Öffnen gilt die Wahl aus der Projektdatei
await page.evaluate((p) => window.__vc.openProject(p), proj); await warte(900);
nav = await hauptNav(); ok(!nav.includes("Grafik") && !nav.includes("Musik"), "Nach erneutem Öffnen sind die Editoren weiter aus: " + nav.join(" | "));
// 8) Alle wieder an
await page.evaluate(() => window.__vc.runCommand("projekt_einstellungen")); await warte(600);
await page.evaluate(async () => { const { setzeProjekt } = await import("/src/lib/projekt.svelte.ts"); await setzeProjekt({ editorsOff: [] }); }); await warte(500);
ok(!/editors_off/.test(vcprj()), "Alle wieder an: das Feld verschwindet aus der Projektdatei");
nav = await hauptNav(); ok(["Grafik", "Musik", "Daten"].every((x) => nav.includes(x)), "Navigation zeigt wieder alle Bereiche");
await page.evaluate((p) => window.__vc.closeProject?.(), 0).catch(() => {});

console.log(`${n} Prüfungen, ${fails.length} Fehler`); await browser.close(); process.exit(fails.length ? 1 : 0);
