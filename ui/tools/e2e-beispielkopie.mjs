// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest dev#60: Beispiele öffnen sich als Arbeitskopie. Öffnen legt die Kopie unter <HOME>/VintageCoder/Beispiele/<System>/<Name> an (auch aus einem
// schreibgeschützten Beispielordner und bei Leerzeichen/Umlauten im Namen), zweites Öffnen nimmt dieselbe Kopie, Eigenänderungen bleiben, F5 startet den Build ohne Fehler,
// „Beispiel zurücksetzen“ fragt, sichert die Kopie daneben und legt das Original neu an; ein gewöhnliches Projekt hat den Befehl nicht.
// Aufruf: node tools/e2e-beispielkopie.mjs <Beispielordner der Installation (examples/, wird schreibgeschützt gesetzt und danach zurück)> <HOME des Kerns> <gewöhnliches Projekt> [Bilderordner]
//   Kern mit HOME=<leer> VC_DATA=<…/inst/data> (inst/examples daneben) VC_NO_WIZARD=1 VC_TESTBRIDGE=<Port> VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1   (Ports: VC_E2E_VITE, VC_E2E_BRIDGE)
import { webkit } from "playwright";
import { appendFileSync, chmodSync, existsSync, mkdirSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
const [exdir, home, normal, shots] = process.argv.slice(2);
if (!exdir || !home || !normal) { console.error("Aufruf: node tools/e2e-beispielkopie.mjs <examples> <HOME> <Projekt> [Bilder]"); process.exit(2); }
if (process.platform === "win32") { console.log("übersprungen unter Windows (chmod)\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const VITE = process.env.VC_E2E_VITE ?? "1420", BRIDGE = process.env.VC_E2E_BRIDGE ?? "17420";
const sperren = (m) => { for (const d of ["", "c64", "c64/jumprun", "c64/übung mit leerzeichen"]) { try { chmodSync(join(exdir, d), m); } catch { /* fehlt */ } } };
const kopie = join(home, "VintageCoder/Beispiele/c64/jumprun"), kopie2 = join(home, "VintageCoder/Beispiele/c64/übung mit leerzeichen");
sperren(0o555);
const browser = await webkit.launch(); const page = await (await browser.newContext({ viewport: { width: 1400, height: 900 } })).newPage();
const fails = []; let n = 0; const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const warte = (ms = 500) => page.waitForTimeout(ms);
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
const toasts = () => page.evaluate(() => window.__vc.ui.toasts.map((x) => x.text).join(" | "));
const nachBau = async () => { const vor = await page.evaluate(() => window.__vc.bau.last?.at ?? 0); await page.evaluate(() => { void window.__vc.buildRun(); }); await page.waitForFunction((v) => !window.__vc.bau.running && !!window.__vc.bau.last && window.__vc.bau.last.at !== v, vor, { timeout: 60000 }).catch(() => {}); await warte(300); };
if (shots) mkdirSync(shots, { recursive: true });
try {
  await page.goto(`http://127.0.0.1:${VITE}/?bridge=${BRIDGE}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
  await page.evaluate(async () => { await window.__vc.setLanguage("de"); window.__vc.setTheme("dark"); }); await warte(800);
  // nur die C64-Beispiele: „jumprun“ gibt es auch für andere Systeme
  const nurC64 = () => page.locator("[data-start=filter]").filter({ hasText: /^c64$/i }).click();
  await nurC64();
  const karte = page.locator("[data-start=beispiel-karte]", { hasText: "jumprun" }).first();
  ok(await karte.count() === 1, "Startseite zeigt die Beispielkarte jumprun");
  ok(await karte.locator("[data-start=beispiel-oeffnen]").count() === 1 && await karte.locator("[data-start=beispiel-kopieren]").count() === 1, "Auch das schreibgeschützte Beispiel hat „Öffnen“ und (zweiter Weg) „Kopieren …“");
  ok(/Kopie in deinem Ordner/.test(await page.locator("[data-start=beispiel-hinweis]").innerText()), "Hinweiszeile erklärt, dass „Öffnen“ eine Kopie anlegt");
  await snap("beispielkopie-1-start");
  const ex = await page.evaluate(() => window.__vc.call("examples_list"));
  ok(ex.some((e) => e.name === "c64 / jumprun" && e.path.startsWith(exdir)), "Das Beispiel liegt im (schreibgeschützten) Beispielordner der Installation");
  ok(!existsSync(kopie), "Vor dem Öffnen gibt es keine Kopie");
  await karte.locator("[data-start=beispiel-oeffnen]").click(); await page.waitForFunction(() => window.__vc.ui.project, null, { timeout: 20000 }).catch(() => {}); await warte(600);
  const p = await page.evaluate(() => window.__vc.ui.project);
  ok(p && p.root === kopie, "Öffnen öffnet die Kopie unter Beispiele/c64/jumprun: " + p?.root);
  ok(p.readonly === false && p.beispiel === true, "Kopie ist schreibbar und als Beispielkopie erkannt");
  ok(/Beispiel in deinen Ordner kopiert: .*Beispiele\/c64\/jumprun/.test(await toasts()), "Meldung nennt den Pfad der Kopie: " + (await toasts()).slice(0, 120));
  ok(existsSync(join(kopie, "jumprun.asm")) && !existsSync(join(kopie, "build")), "Kopie enthält die Quellen, kein build/");
  await snap("beispielkopie-2-geoeffnet");
  // Eigenänderung, schließen, erneut öffnen: dieselbe Kopie, keine neue Meldung, Änderung bleibt
  appendFileSync(join(kopie, "jumprun.asm"), "\n; MEINE-AENDERUNG\n");
  await page.evaluate(() => { void window.__vc.runCommand("projekt_schliessen"); }); await warte(600);
  await page.evaluate(() => { window.__vc.ui.toasts = []; });
  await nurC64(); await page.locator("[data-start=beispiel-karte]", { hasText: "jumprun" }).first().locator("[data-start=beispiel-oeffnen]").click(); await page.waitForFunction(() => window.__vc.ui.project, null, { timeout: 20000 }).catch(() => {}); await warte(600);
  ok(await page.evaluate(() => window.__vc.ui.project?.root) === kopie, "Zweites Öffnen öffnet dieselbe Kopie");
  ok(!/kopiert/.test(await toasts()), "Keine zweite Meldung");
  ok(readFileSync(join(kopie, "jumprun.asm"), "utf8").includes("MEINE-AENDERUNG"), "Eigenänderung bleibt, nichts wird überschrieben");
  // F5 / Build aus dem schreibgeschützten Beispiel (jetzt in der Kopie): ohne Fehler und ohne Schreibschutz-Meldung
  await nachBau();
  ok(existsSync(join(kopie, "build/jumprun.prg")), "Build in der Kopie legt build/jumprun.prg an");
  ok(await page.locator("dialog[open]").count() === 0 && !/os error 13/.test(await page.evaluate(() => JSON.stringify(window.__vc.bau?.log ?? []) + document.body.innerText)), "Kein Schreibschutz-Hinweis, kein „os error 13“");
  // Zurücksetzen
  await page.evaluate(() => { window.__vc.ui.toasts = []; void window.__vc.runCommand("beispiel_zuruecksetzen"); }); await page.waitForSelector("dialog[open] [data-rf=text]"); await warte(200);
  const text = await page.locator("dialog[open]").innerText();
  ok(/Beispiel zurücksetzen/.test(text) && /sicherung-\d{4}-\d\d-\d\d/.test(text) && /Zurücksetzen/.test(text) && /Abbrechen/.test(text), "Rückfrage nennt die Sicherung und hat „Abbrechen“ und „Zurücksetzen“: " + text.replace(/\s+/g, " ").slice(0, 160));
  await snap("beispielkopie-3-zuruecksetzen");
  await page.getByRole("button", { name: "Abbrechen" }).click(); await warte(400);
  ok(readFileSync(join(kopie, "jumprun.asm"), "utf8").includes("MEINE-AENDERUNG"), "Abbrechen ändert nichts");
  await page.evaluate(() => { void window.__vc.runCommand("beispiel_zuruecksetzen"); }); await page.waitForSelector("dialog[open] [data-rf=confirm]");
  await page.locator("[data-rf=confirm]").click(); await warte(2500);
  const sich = readdirSync(join(home, "VintageCoder/Beispiele/c64")).filter((x) => x.startsWith("jumprun.sicherung-"));
  ok(sich.length === 1 && readFileSync(join(home, "VintageCoder/Beispiele/c64", sich[0], "jumprun.asm"), "utf8").includes("MEINE-AENDERUNG"), "Die alte Kopie liegt als jumprun.sicherung-<Datum> daneben: " + sich.join(","));
  ok(!readFileSync(join(kopie, "jumprun.asm"), "utf8").includes("MEINE-AENDERUNG"), "Die Kopie ist wieder das Original");
  ok(await page.evaluate(() => window.__vc.ui.project?.root) === kopie, "Das zurückgesetzte Beispiel ist geöffnet");
  ok(/Beispiel zurückgesetzt/.test(await toasts()), "Meldung nach dem Zurücksetzen: " + (await toasts()).slice(0, 120));
  await snap("beispielkopie-4-zurueckgesetzt");
  // Leerzeichen und Umlaute im Namen
  await page.evaluate(() => { void window.__vc.runCommand("projekt_schliessen"); }); await warte(500);
  const ex2 = (await page.evaluate(() => window.__vc.call("examples_list"))).find((e) => /leerzeichen/.test(e.name));
  ok(!!ex2, "Beispiel „übung mit leerzeichen“ ist aufgelistet");
  await page.evaluate(async (pf) => { await window.__vc.openBeispiel(pf); }, ex2.path); await warte(800);
  ok(await page.evaluate(() => window.__vc.ui.project?.root) === kopie2, "Name mit Leerzeichen und Umlaut: Kopie unter " + kopie2);
  await nachBau(); ok(existsSync(join(kopie2, "build")), "…und sie baut");
  // gewöhnliches Projekt: kein Beispiel
  await page.evaluate(async (pf) => { await window.__vc.openBeispiel(pf); }, normal); await warte(800);
  ok(await page.evaluate(() => window.__vc.ui.project?.root) === normal && await page.evaluate(() => !window.__vc.ui.project.beispiel), "Ein gewöhnliches Projekt öffnet sich unverändert und ist keine Beispielkopie");
  await page.evaluate(() => { window.__vc.ui.toasts = []; void window.__vc.runCommand("beispiel_zuruecksetzen"); }); await warte(500);
  ok(/gilt nur für Kopien von Beispielen/.test(await toasts()), "„Beispiel zurücksetzen“ sagt, dass es nur für Beispielkopien gilt");
  // Befehlspalette: der Befehl ist nur in der Beispielkopie aktiv
  await page.evaluate(() => { window.__vc.ui.palette = true; }); await warte(400);
  await page.keyboard.type("zurücksetzen"); await warte(300);
  const pal = page.locator("li[role=option]").filter({ hasText: "Beispiel zurücksetzen" }).first();
  ok(await pal.count() === 1 && (await pal.getAttribute("aria-disabled")) === "true", "Befehlspalette: „Beispiel zurücksetzen“ ist ohne Beispielkopie gesperrt");
  await page.keyboard.press("Escape");
} finally { sperren(0o755); }
console.log("\n" + n + " Prüfungen, " + fails.length + " Fehler"); await browser.close(); process.exit(fails.length ? 1 : 0);
