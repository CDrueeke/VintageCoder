// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Erststart (ohne VC_NO_WIZARD, leeres HOME): der Assistent öffnet sich NICHT von selbst; Startseite mit Willkommenskarte → „Einrichtung starten“ öffnet den Assistenten wieder
// (nie den zuletzt benutzten Bereich); Start ohne Projekt zeigt immer die Startseite, auch wenn zuvor ein anderer Bereich gemerkt wurde; „Rückgängig“ im Assistenten stellt auch den Erststart-Zustand her.
// Aufruf: node tools/e2e-erststart.mjs <HOME des Kerns (leer, ohne Einstellungen)> <Ordner für Beispiele> <Projektkopie>
import { webkit } from "playwright";
import { existsSync, readFileSync, readdirSync, writeFileSync, unlinkSync } from "node:fs";
import { join } from "node:path";
const [home, proj, projekt] = process.argv.slice(2);
if (!home || !proj || !projekt) { console.error("Aufruf: node tools/e2e-erststart.mjs <HOME> <Ordner für Beispiele> <Projektkopie>"); process.exit(2); }
const browser = await webkit.launch(); const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 } }); const page = await ctx.newPage();
const fails = []; let n = 0; const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const warte = (ms = 500) => page.waitForTimeout(ms);
const laden = async () => { await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready); await page.evaluate(async () => { await window.__vc.setLanguage("de"); }); await warte(1200); };
const neuerStart = async () => { await page.evaluate(() => { sessionStorage.removeItem("willkommen-weg"); }); await laden(); };   // neuer Programmstart: Sitzungsspeicher leer
const wizFile = join(home, ".config", "vintagecoder", "wizard.json");
// Ein früherer Besuch im Bereich Musik bleibt im Webview-Speicher gemerkt (wie im Handtest)
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.evaluate(() => { localStorage.setItem("mode", "musik"); localStorage.setItem("sub-grafik", "kacheln"); });
await laden();
// Erststart: der Assistent öffnet sich NICHT von selbst; die Startseite zeigt die Willkommenskarte (Entscheidung des Inhabers)
ok(await page.locator("[data-wz=assistent]").count() === 0, "Erststart: der Assistent öffnet sich nicht von selbst");
ok(await page.locator("[data-start=welcome-card]").count() === 1 && /Willkommen bei VintageCoder/.test(await page.locator("dialog[open]").innerText()) && await page.locator("[data-start=welcome-setup]").count() === 1, "Die Startseite zeigt die Willkommenskarte mit „Einrichtung starten“ (trotz gemerktem Bereich Musik)");
ok(await page.evaluate(() => window.__vc.ui.mode) === "code", "Ohne Projekt steht der Bereich auf Code (Startseite), nicht auf dem gemerkten");
ok(await page.evaluate(() => { const d = document.querySelector("dialog[open]"); return !!d && !!d.querySelector("[data-start=welcome-card]") && d.matches(":modal") && d.contains(document.activeElement) && !!d.getAttribute("aria-labelledby"); }), "Die Willkommenskarte ist ein modales Popup (Fokus im Fenster, benannt)");
await page.locator("[data-start=welcome-setup]").click(); await warte(900);
ok(await page.locator("[data-wz=assistent]").count() === 1 && await page.evaluate(() => window.__vc.ui.extra) === "wizard", "„Einrichtung starten“ öffnet den Assistenten (nicht „Kein Song geöffnet“)");
// Schnelleinrichtung übernehmen und rückgängig machen (frischer Erststart): wizard.json verschwindet wieder, die Karte kommt beim nächsten Start wieder
await page.evaluate(async (p) => { const d = await window.__vc.call("wiz_set", { examples: { copy: true, dest: p } }); window.__vc.wz.data = d; }, proj); await warte(400);
await page.evaluate(async () => { await window.__vc.call("wiz_apply", { deselected: [] }); }); await warte(800);
const nachher = existsSync(wizFile) ? JSON.parse(readFileSync(wizFile, "utf8")) : {};
ok(nachher.first_run_done === true && nachher.completed === true, "Nach „Übernehmen“: wizard.json hat first_run_done und completed" + ((nachher.examples_copied ?? []).length ? " und die kopierten Beispiele" : ""));
await page.evaluate(async () => { await window.__vc.call("wiz_undo", { deselected: [] }); }); await warte(800);
ok(!existsSync(wizFile), "Nach „Rückgängig“ beim Erststart gibt es wizard.json nicht mehr (Stand wie vor „Übernehmen“)");
ok(!existsSync(proj) || readdirSync(proj).length === 0, "Rückgängig räumt kopierte Beispiele und leere Ordner weg");
await neuerStart();   // Neustart (Fenster neu laden), ohne den Assistenten zu schließen
ok(await page.locator("[data-wz=assistent]").count() === 0 && await page.locator("[data-start=welcome-card]").count() === 1, "Neustart nach Rückgängig: wieder die Willkommenskarte, der Assistent öffnet sich nicht");
// Esc = „Später“: das Popup geht zu
await page.keyboard.press("Escape"); await warte(400);
ok(await page.locator("[data-start=welcome-card]").count() === 0 && await page.locator("dialog[open]").count() === 0, "Esc schließt das Willkommensfenster („Später“)");
// Mit Projekt: der Assistent öffnet sich nicht von selbst, dafür ein Hinweis in der Statuszeile
await page.evaluate(async (p) => { await window.__vc.openProject(p); }, projekt); await warte(1200);
ok(await page.locator("[data-wz=assistent]").count() === 0, "Start mit Projekt: der Assistent öffnet sich nicht von selbst");
ok(await page.locator("[data-status=einrichtung]").count() === 1, "… statt dessen steht ein Hinweis in der Statuszeile");
await page.locator("[data-status=einrichtung]").click(); await warte(900);
ok(await page.locator("[data-wz=assistent]").count() === 1, "Der Hinweis in der Statuszeile öffnet den Assistenten");
await page.locator("[data-wz=spaeter]").click(); await warte(600);
await page.evaluate(async () => { await window.__vc.runCommand("startseite"); }); await warte(800);
// „Später“ blendet das Fenster nur bis zum nächsten Programmstart aus
ok(await page.locator("[data-start=welcome-card]").count() === 0, "Nach „Später“ kommt das Fenster im selben Programmlauf nicht wieder");
await laden();
ok(await page.locator("[data-start=welcome-card]").count() === 0 && await page.evaluate(() => window.__vc.ui.mode) === "code", "Neu laden im selben Programmlauf: die Karte bleibt weg, ohne Projekt gilt Startseite (nicht der zuletzt benutzte Bereich)");
// Neuer Programmstart (Sitzungsspeicher leer): Schließen ohne Abschluss zählt nicht, die Karte kommt wieder
await neuerStart();
ok(await page.locator("[data-start=welcome-card]").count() === 1, "Neuer Start nach „Später“/Esc ohne Abschluss: das Willkommensfenster erscheint wieder");
await page.locator("[data-start=welcome-later]").click(); await warte(400);
ok(await page.locator("[data-start=welcome-card]").count() === 0, "Knopf „Später“ schließt das Fenster");
await neuerStart();
ok(await page.locator("[data-start=welcome-card]").count() === 1, "… und beim nächsten Start ist es wieder da");
// Assistent öffnen und schließen, ohne zu übernehmen: zählt nicht
await page.locator("[data-start=welcome-setup]").click(); await warte(900);
await page.locator("[data-wz=spaeter]").click(); await warte(600);
await page.evaluate(async () => { await window.__vc.runCommand("startseite"); }); await neuerStart();
ok(await page.locator("[data-start=welcome-card]").count() === 1 && !(existsSync(wizFile) && JSON.parse(readFileSync(wizFile, "utf8")).completed), "Assistent geschlossen ohne Übernahme: Karte erscheint beim nächsten Start wieder, completed ist nicht gesetzt");
// „Nicht mehr fragen“ auf der Karte
await page.locator("[data-start=welcome-never]").click(); await warte(500);
ok(await page.locator("[data-start=welcome-card]").count() === 0 && JSON.parse(readFileSync(wizFile, "utf8")).disabled === true, "„Nicht mehr fragen“: die Karte verschwindet, wizard.json hat disabled");
await neuerStart();
ok(await page.locator("[data-start=welcome-card]").count() === 0 && await page.locator("[data-status=einrichtung]").count() === 0, "Neuer Start nach „Nicht mehr fragen“: keine Karte");
// Wieder einschalten (Einstellungen ▸ Allgemein)
await page.evaluate(async () => { await window.__vc.runCommand("einstellungen"); }); await warte(900);
const sw = page.locator("[data-es=einrichtung-fragen] [role=switch], [data-es=einrichtung-fragen] input[type=checkbox], [data-es=einrichtung-fragen] button").first();
ok(await page.locator("[data-es=einrichtung-fragen]").count() === 1, "Einstellungen ▸ Allgemein hat den Schalter „Beim Start nach der Einrichtung fragen“");
await sw.click(); await warte(600);
const w2 = JSON.parse(readFileSync(wizFile, "utf8")); ok(w2.disabled === false && !w2.completed, "Schalter ein: disabled aus, die Einrichtung wird wieder verlangt");
await page.evaluate(async () => { await window.__vc.runCommand("startseite"); }); await neuerStart();
ok(await page.locator("[data-start=welcome-card]").count() === 1, "Nach dem Einschalten erscheint die Karte beim Start wieder");
// Abschluss: Übernehmen (Schnellweg) → Karte weg
await page.evaluate(async (p) => { await window.__vc.call("wiz_start", { mode: "quick" }); await window.__vc.call("wiz_set", { examples: { copy: false, dest: p } }); await window.__vc.call("wiz_apply", { deselected: [] }); await window.__vc.call("wiz_end"); }, proj); await warte(600);
ok(JSON.parse(readFileSync(wizFile, "utf8")).completed === true, "Nach Übernehmen steht completed in wizard.json");
await neuerStart();
ok(await page.locator("[data-start=welcome-card]").count() === 0, "Nach dem Abschluss erscheint die Karte nicht mehr");
// Bestandsdatei ohne die neuen Felder: kein Aufdrängen
writeFileSync(wizFile, JSON.stringify({ version: 1, first_run_done: true, mode: "quick" }) + "\n");
await neuerStart();
ok(await page.locator("[data-start=welcome-card]").count() === 0 && await page.locator("[data-status=einrichtung]").count() === 0, "Bestandsdatei (ohne completed/disabled): keine Karte, kein Aufdrängen");

console.log("\n" + n + " Prüfungen, " + fails.length + " Fehler"); await browser.close(); process.exit(fails.length ? 1 : 0);
