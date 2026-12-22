// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest BASIC-Debugger: Playwright (WebKit) gegen die Prüfbrücke des echten Kerns, statt VICE die BASIC-Attrappe (VC_TEST_FAKE_DEBUG=basic).
// Aufruf: node tools/e2e-basicdbg.mjs <Projektkopie (siehe e2e-basicdbg.sh)> [Bilderordner]
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { zahlSetzen } from "./rahmen-pruefen.mjs";

if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-basicdbg.mjs <Projekt> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async (p) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); }, proj); await page.waitForTimeout(900);
await page.evaluate(() => { void window.__vc.runCommand("datei_schliessen"); }); await page.waitForTimeout(300);   // die Startdatei, die das Öffnen zeigt, gehört nicht zum Ablauf (offene Dateien setzen Haltepunkte über den Editor)
const st = () => page.evaluate(() => window.__vc.dbg.s); const warte = (ms = 450) => page.waitForTimeout(ms);
// Befehle an den Debugger wirken erst mit der nächsten Abfrage, unter Last auch Sekunden später: auf den Zustand warten statt fest zu schlafen
const bis = async (f, ms = 30000) => { const ende = Date.now() + ms; for (;;) { if (await f().catch(() => false)) return true; if (Date.now() > ende) return false; await page.waitForTimeout(50); } };
const zahl = (sel) => page.locator(sel).count();
const masse = () => page.locator("[data-rahmen=masse]").innerText();
const halt = async (nr, anw) => { try { await page.waitForFunction(([nr, anw]) => { const s = window.__vc.dbg.s; return s && !s.running && s.basic?.pos?.nr === nr && s.basic.pos.anweisung === anw; }, [nr, anw], { timeout: 15000 }); } catch { console.log("Halt", nr, anw, "nicht erreicht:", JSON.stringify((await st())?.basic)); } await warte(300); };

await page.evaluate(() => window.__vc.runCommand("nav:debug")); await warte();
await page.locator("[data-dbg=start]").click();
await page.waitForFunction(() => window.__vc.dbg.s?.basic?.ebene, null, { timeout: 120000 }); await bis(async () => (await zahl("[data-dbg=qzeile]")) >= 5 && (await zahl("[data-dbg=variablen-kasten]")) === 1 && /kein Programm/.test(await masse()));
let s = await st();
ok(s.basic.rom === "bestaetigt" && /kein Programm/.test(await masse()), "BASIC-Sitzung am Start: " + (await masse()));
ok((await page.locator("[data-dbg=qzeile]").count()) >= 5, "Die Hauptdatei ist zum Setzen von Haltepunkten da");
ok((await page.locator("[data-dbg=register]").count()) === 0 && (await page.locator("[data-dbg=variablen-kasten]").count()) === 1, "Im BASIC: Variablen statt CPU");
// Haltepunkt auf Zeile 100 (Quellzeile 4) über den Rand
await page.locator("[data-dbg=qzeile][data-zeile='4'] [data-dbg=qbp]").click(); await bis(async () => { s = await st(); return s.points.some((p) => p.kind === "basic" && p.start === 100) && (await page.locator("[data-dbg=qzeile][data-zeile='4'] [data-dbg=qbp]").getAttribute("aria-pressed")) === "true"; });
ok(s.points.some((p) => p.kind === "basic" && p.start === 100 && p.line?.line === 4), "Haltepunkt nach Zeilennummer in der Liste: " + JSON.stringify(s.points));
ok((await page.locator("[data-dbg=qzeile][data-zeile='4'] [data-dbg=qbp]").getAttribute("aria-pressed")) === "true", "Kapsel am Rand");
await page.locator("[data-dbg=weiter]").click(); await halt(100, 1); s = await st();
ok(/Zeile 100, Anweisung 1/.test(await masse()), "Kopfzeile nennt Zeile und Anweisung: " + (await masse()));
ok((await page.locator("[data-dbg=qzeile].cur").getAttribute("data-zeile")) === "4" && (await page.locator("[data-dbg=qzeile].cur [data-dbg=anweisung]").allInnerTexts()).join("") === "B=1", "Ausführungszeile mit hervorgehobener Anweisung");
ok((await page.locator("[data-dbg=ebene]").count()) === 2 && /GOSUB/.test(await page.locator("[data-dbg=kette]").innerText()), "Aufrufkette: Haltestelle und GOSUB");
const namen = await page.locator("[data-dbg=variablen-kasten] [data-dbg=var]").evaluateAll((e) => e.map((x) => x.getAttribute("data-name")));
ok(["A", "B$", "N%", "D%"].every((x) => namen.includes(x)), "Variablenkasten: " + namen.join(" "));
ok(/"HI"/.test(await page.locator("[data-dbg=variablen] [data-dbg=var][data-name='B$']").innerText()) && (await page.locator("[data-dbg=feld] td").count()) === 6, "Ablage: String mit Wert, Feld als Raster");
await snap("basic-1-halt");
// Ablage ohne eigene Wahl: offen ab 700 px wirksamer Höhe (Zoom eingerechnet), sonst zu; eine eigene Wahl bleibt
const offen = () => page.locator("[data-dbg=mem-auf]").getAttribute("aria-expanded");
const groesse = async (w, h, z) => { await page.setViewportSize({ width: w, height: h }); await page.evaluate((z) => window.__vc.setZoom(z), z); await warte(600); };
ok((await offen()) === "true", "1440 × 900, Zoom 1: Ablage offen");
await groesse(1440, 900, 1.5); ok((await offen()) === "false", "1440 × 900, Zoom 1,5 (wirksam 600): Ablage zu");
await groesse(900, 600, 1.5); ok((await offen()) === "false", "900 × 600, Zoom 1,5: Ablage zu");
await snap("basic-0-900-zoom-start");
await page.locator("[data-dbg=mem-auf]").click(); await warte(300); ok((await offen()) === "true", "Der Auf-Knopf ist klickbar");
await groesse(900, 600, 1); ok((await offen()) === "true", "Eigene Wahl „offen“ bleibt bei kleiner Höhe");
await page.locator("[data-dbg=mem-auf]").click(); await warte(300);
await groesse(1440, 900, 1); ok((await offen()) === "false", "Eigene Wahl „zu“ bleibt bei großer Höhe");
await page.locator("[data-dbg=mem-auf]").click(); await warte(300);
await page.locator("[data-dbg=ebene][data-i='1']").click(); await bis(async () => (await page.locator("[data-dbg=qzeile].cur").getAttribute("data-zeile")) === "2");
ok((await page.locator("[data-dbg=qzeile].cur").getAttribute("data-zeile")) === "2", "Ebene 1: die Zeile des GOSUB");
await page.locator("[data-dbg=zurueck-pc]").click(); await bis(async () => (await zahl("[data-dbg=zurueck-pc]")) === 0);
await page.locator("[data-dbg=hinein]").click(); await halt(100, 2);
ok((await page.locator("[data-dbg=qzeile].cur [data-dbg=anweisung]").allInnerTexts()).join("") === "C=2", "Hinein: nächste Anweisung derselben Zeile");
await page.locator("[data-dbg=raus]").click(); await halt(30, 1);
ok((await page.locator("[data-dbg=qzeile].cur").getAttribute("data-zeile")) === "3" && (await page.locator("[data-dbg=raus]").isDisabled()), "Raus: hinter das GOSUB; danach ist Raus gesperrt");
await page.locator("[data-dbg=schritt-zeile]").click(); await bis(async () => (await page.locator("[data-dbg=schritt-zeile]").getAttribute("aria-pressed")) === "true");
await page.locator("[data-dbg=hinein]").click(); await halt(20, 1);
ok((await page.locator("[data-dbg=schritt-zeile]").getAttribute("aria-pressed")) === "true", "Schalter Zeile ist gedrückt");
await page.locator("[data-dbg=tab-bverlauf]").click(); await bis(async () => (await zahl("[data-dbg=bverlauf-zeile]")) >= 4);
ok((await page.locator("[data-dbg=bverlauf-zeile]").count()) >= 4, "Verlauf der Halte");
await snap("basic-2-verlauf");
ok((await page.locator("[data-dbg=rueckblick]").isDisabled()) && (await page.locator("[data-dbg=schritt-anweisung]").isVisible()), "Rückblick ist im BASIC gesperrt, die Schrittwahl sichtbar");
await page.locator("[data-dbg=basic-maschine]").click(); await bis(async () => (await zahl("[data-dbg=register]")) === 1);
ok((await page.locator("[data-dbg=register]").count()) === 1, "CPU und Chips auf Wunsch");
await page.locator("[data-dbg=basic-maschine]").click(); await warte(200);
// Bedingung und Ignorier-Zähler: den Punkt der Liste ändern (A = 1, B$ = "HI" stehen in der Attrappe)
const liste = () => page.locator("[data-dbg=punkte]").innerText();
const punkt = async (nr) => (await st()).points.find((p) => p.kind === "basic" && p.start === nr);
const form = async (zeile, bed, ign) => { if (zeile !== null) await zahlSetzen(page, "[data-dbg=basic-zeile]", String(zeile)); await page.locator("[data-dbg=punkt-form] [data-dbg=bed]").fill(bed); await zahlSetzen(page, "[data-dbg=ign]", String(ign)); await page.locator("[data-dbg=punkt-neu]").click(); };
const offenForm = () => zahl("[data-dbg=punkt-form]");
await page.locator("[data-dbg=punkt-bearbeiten]").click(); await warte(300);
ok((await page.locator("[data-dbg=basic-zeile]").inputValue()) === "100" && /Übernehmen/.test(await page.locator("[data-dbg=punkt-neu]").innerText()), "Ändern: das Formular zeigt die Zeile des Punkts");
await form(null, 'b$="HI" and a=1', 2); await bis(async () => (await offenForm()) === 0 && !!(await punkt(100))?.cond);
ok(/if b\$="HI" and a=1/.test(await liste()) && /Ignorieren 2/.test(await liste()), "Liste zeigt Bedingung und Ignorieren: " + (await liste()));
await page.locator("[data-dbg=weiter]").click(); await halt(100, 1); s = await st();
ok((await punkt(100)).hits === 3 && !s.condError, "zwei Durchläufe übersprungen, beim dritten Halt: " + JSON.stringify(await punkt(100)));
ok(/Treffer 3/.test((await liste()).replace(/[\u2068\u2069]/g, "")), "Liste zeigt die Treffer: " + (await liste()));
await snap("basic-7-bedingung");
await page.locator("[data-dbg=punkt-bearbeiten]").click(); await form(null, "a=2", 0); await bis(async () => (await punkt(100))?.cond === "a=2");
await page.locator("[data-dbg=weiter]").click(); await warte(1500); s = await st();
ok(s.running === true, "falsche Bedingung: das Programm läuft weiter");
await bis(async () => (await punkt(100)).hits > 1 && /Treffer [2-9]|Treffer \d{2,}/.test((await liste()).replace(/[\u2068\u2069.]/g, "")));
ok((await punkt(100)).hits > 1, "beim Weiterlaufen wächst die Trefferzahl in der Liste: " + (await punkt(100)).hits);
await page.locator("[data-dbg=pause]").click(); await bis(async () => (await st()).running === false);
// Fehler stehen im Formular, die Eingabe bleibt
await page.locator("[data-dbg=punkt-plus]").click(); await warte(200);
ok((await page.locator("[data-dbg=art]").getAttribute("data-wert")) === "basic", "Im BASIC beginnt das Formular mit der BASIC-Zeile");
await form(999, "", 0); await bis(async () => (await zahl("[data-dbg=punkt-form] [role=alert]")) === 1);
ok(/Zeilennummer/.test(await page.locator("[data-dbg=punkt-form] [role=alert]").innerText()), "unbekannte Zeile: Meldung im Formular");
await form(20, "q=1", 0); await bis(async () => /kommt im Programm nicht vor/.test(await page.locator("[data-dbg=punkt-form]").innerText()));
ok(/Variable q kommt im Programm nicht vor/.test((await page.locator("[data-dbg=punkt-form] [role=alert]").innerText()).replace(/[\u2068\u2069]/g, "")) && (await page.locator("[data-dbg=punkt-form] [data-dbg=bed]").inputValue()) === "q=1", "unbekannte Variable: Meldung im Formular, Eingabe bleibt");
const knopf = await page.locator("[data-dbg=punkt-neu]").boundingBox(), meld = await page.locator("[data-dbg=punkt-form] [role=alert]").boundingBox();
ok(!!meld && !!knopf && meld.y < knopf.y && meld.y + meld.height <= 900, "Die Meldung steht sichtbar unter den Feldern, über dem Knopf");
await snap("basic-8-fehler");
await form(20, "1/(a-1)", 0); await bis(async () => (await offenForm()) === 0 && !!(await punkt(20)));
await page.locator("[data-dbg=weiter]").click(); await halt(20, 1); await bis(async () => (await zahl("[data-dbg=bed-fehler]")) === 1);
ok(/Division/.test(await page.locator("[data-dbg=bed-fehler]").innerText()), "Fehler beim Auswerten: anhalten und melden");
await page.locator("[data-dbg=punkte] .pt", { hasText: "1/(a-1)" }).locator("[data-dbg=punkt-weg]").click(); await bis(async () => !(await punkt(20)));
ok(!(await punkt(20)) && !!(await punkt(100)), "Punkt gelöscht");
// ein langer Ausdruck bricht in der Liste um; das Formular bleibt für die Größenprüfung offen
await page.locator("[data-dbg=punkt-bearbeiten]").click(); await form(null, 'b$="HI" and a=1 and n%=7 and d%(2,1)=0 and len(b$)=2', 12); await bis(async () => ((await punkt(100))?.ignore) === 12);
await page.locator("[data-dbg=punkt-bearbeiten]").click(); await warte(200);
// Kleinste Größe und Zoom 1,5: nichts ragt heraus
await page.locator("[data-dbg=tab-variablen]").click(); await warte(200);
for (const [zoom, name] of [[1, "basic-3-900"], [1.5, "basic-4-900-zoom"]]) {
  await page.setViewportSize({ width: 900, height: 600 }); await page.evaluate((z) => window.__vc.setZoom?.(z) ?? (document.documentElement.style.zoom = String(z)), zoom); await warte(900);
  const raus = await page.evaluate(() => [...document.querySelectorAll("[data-rahmen=kopf] button, [data-rahmen=leiste] button, [data-dbg=variablen] .vz, [data-dbg=kette] button, [data-dbg=variablen-kasten] .vz, [data-dbg=punkte] .pt, [data-dbg=punkte] .was > *, [data-dbg=punkt-form] *:not(input):not(select):not(option)")].filter((e) => e.getClientRects().length && (e.scrollWidth > e.clientWidth + 1)).map((e) => e.getAttribute("data-dbg") ?? e.textContent?.trim().slice(0, 30)));
  ok(raus.length === 0, `900 × 600, Zoom ${zoom}: nichts abgeschnitten ${raus.join(" | ")}`);
  if (zoom === 1) ok((await page.locator("[data-dbg=schritt-zeile]").isVisible()), "Die Schrittwahl bleibt bei 900 × 600 in der Leiste");
  await snap(name);
  // schmales Fenster: die Liste öffnet sich über der Fläche
  const auf = page.locator("[data-rahmen=liste-auf]");
  if ((await auf.count()) && (await auf.getAttribute("aria-expanded")) !== "true") { await auf.click(); await warte(400); }
  if (!(await offenForm())) { await page.locator("[data-dbg=punkt-bearbeiten]").click(); await warte(200); }
  await page.locator("[data-dbg=punkt-neu]").scrollIntoViewIfNeeded(); await warte(200);
  ok(await page.locator("[data-dbg=punkt-neu]").isVisible(), `900 × 600, Zoom ${zoom}: Knopf des Formulars erreichbar`);
  const breit = await page.evaluate(() => [...document.querySelectorAll("[data-rahmen=liste], [data-rahmen=liste] .pt, [data-rahmen=liste] .was, [data-rahmen=liste] .was > *, [data-rahmen=liste] [data-dbg=punkt-form] *:not(option):not(input)")].filter((e) => e.getClientRects().length && e.scrollWidth > e.clientWidth + 1 && !e.matches(".dl, .dl *")).map((e) => e.className + " " + (e.textContent ?? "").trim().slice(0, 40)));
  ok(breit.length === 0, `900 × 600, Zoom ${zoom}: Liste und Formular ohne Abschneiden ${breit.join(" | ")}`);
  await snap(name + "-form");
  if ((await auf.count()) && (await auf.getAttribute("aria-expanded")) === "true") { await auf.click(); await warte(200); }
}
// Farbschemata und Englisch zum Ansehen
if (shots) {
  await page.setViewportSize({ width: 1440, height: 900 }); await page.evaluate(() => window.__vc.setZoom?.(1) ?? (document.documentElement.style.zoom = "1"));
  for (const th of ["dark", "contrast"]) { await page.evaluate((t) => window.__vc.setTheme(t), th); await warte(600); await snap("basic-5-" + th); }
  await page.evaluate(() => window.__vc.setTheme("light")); await page.evaluate(() => window.__vc.setLanguage("en")); await warte(900); await snap("basic-6-en");
}
await browser.close();
console.log(`${n} Prüfungen, ${fails.length} Fehler`);
process.exit(fails.length ? 1 : 0);
