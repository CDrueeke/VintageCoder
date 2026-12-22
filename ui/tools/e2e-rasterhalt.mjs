// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Debugger: Haltepunkt auf Rasterzeile (Versionssperre `rasterhalt`): Playwright (WebKit) gegen die Prüfbrücke des echten Kerns, mit der Attrappe
//   Modus „vice“ (VC_TEST_FAKE_DEBUG=1, VC_TEST_FAKE_BILD=vice): wie VICE 3.10 (x64sc, PAL, 312 Zeilen) - anlegen, halten, ersetzen, Fehler, Befehl, löschen
//   Modus „alt“  (VC_TEST_FAKE_DEBUG=vice-alt, VC_TEST_FAKE_BILD=vice): VICE 3.8 - gesperrt, Grund im Formular, Befehl nennt den Grund
//   Modus „kein“ (VC_TEST_FAKE_DEBUG=1): Rechner nicht gemessen - gesperrt mit Grund
// Aufruf: node tools/e2e-rasterhalt.mjs <vice|alt|kein> <Kopie von examples/c64/jumprun> [Bilderordner]
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { auswahlSetzen, zahlSetzen } from "./rahmen-pruefen.mjs";

if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const [modus, proj, shots] = process.argv.slice(2);
if (!modus || !proj) { console.error("Aufruf: node tools/e2e-rasterhalt.mjs <vice|alt|kein> <c64 jumprun> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, `${name}.png`) }); };
const warte = (ms = 450) => page.waitForTimeout(ms);
const st = () => page.evaluate(() => window.__vc.dbg.s);
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async (p) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); }, proj); await page.waitForTimeout(900);
await page.evaluate(() => window.__vc.runCommand("nav:debug")); await warte();
await page.locator("[data-dbg=start]").click();
await page.waitForFunction(() => window.__vc.dbg.s?.haveRegs, null, { timeout: 120000 }); await warte(700);
// Nichts abgeschnitten und nichts ragt heraus (Kontrolle des Formulars bei kleinem Fenster: 900 × 600 bei Zoom 1,5 sind 600 × 400 CSS-Pixel)
const passt = async (sel, m) => {
  const r = await page.locator(sel).first().evaluate((e) => { const b = e.getBoundingClientRect(), l = e.closest("[data-rahmen=liste]")?.getBoundingClientRect(); return { r: Math.round(b.right), lr: l ? Math.round(l.right) : null, sw: e.scrollWidth, cw: e.clientWidth }; });
  ok((r.lr === null || r.r <= r.lr + 1) && r.sw <= r.cw + 1, `${m}: passt in die Spalte ohne Abschneiden ${JSON.stringify(r)}`);
};
const art = page.locator("[data-dbg=art]");
const artRasterAktiv = async () => { await art.click(); const d = await page.locator("[role=listbox] [role=option][data-wert=raster]").getAttribute("aria-disabled"); await page.keyboard.press("Escape"); await warte(150); return d !== "true"; };
const zf = (n) => page.locator(`[data-dbg=${n}]`);
// Bei schmaler Fläche liegt die Liste hinter einem Knopf (Rahmen, DESIGN.md 14): aufklappen, wenn sie fehlt
const listeZeigen = async () => { if (!(await page.locator("[data-rahmen=liste]").count()) && await page.locator("[data-rahmen=liste-auf]").count()) { await page.locator("[data-rahmen=liste-auf]").click(); await warte(300); } };
const formOeffnen = async () => { if (!(await page.locator("[data-dbg=punkt-form]").count())) await page.locator("[data-dbg=punkt-plus]").click(); await warte(200); };

if (modus === "vice") {
  let s = await st();
  ok(s.raster === 312 && s.sperren.rasterhalt && !s.sperren.rasterhalt.gesperrt, "VICE 3.10 (Attrappe): der Kern meldet 312 Zeilen, nicht gesperrt");
  await formOeffnen();
  ok(await artRasterAktiv(), "Die Art „Rasterzeile“ ist wählbar");
  await auswahlSetzen(page, art, "raster"); await warte(200);
  ok(await page.locator("[data-dbg=raster-zeile]").isVisible() && await page.locator("[data-dbg=raster-zyklus]").isVisible() && (await page.locator("[data-dbg=adr]").count()) === 0, "Eingaben: Zeile und Zyklus statt Adresse");
  ok(/0–311/.test(await page.locator("label", { has: page.locator("[data-dbg=raster-zeile]") }).first().innerText()), "Die Zeile nennt den Bereich 0–311 (PAL)");
  ok(/nicht genau in der Zeile/.test(await page.locator("[data-dbg=raster-hinweis]").innerText()) && (await page.locator("[data-dbg=raster-gesperrt]").count()) === 0, "Ehrlicher Hinweis „hält am Befehl, der in dieser Zeile läuft“, keine Sperre");
  await passt("[data-dbg=punkt-form]", "Formular bei 1440 × 900");
  await snap("rasterhalt-1-formular");
  // zu große Zeile: das Zahlenfeld begrenzt auf den Bereich (311 und 62), nichts wird angelegt
  await zahlSetzen(page, zf("raster-zeile"), "312"); await warte(200);
  ok((await zf("raster-zeile").inputValue()) === "311" && !(await st()).points.some((p) => p.kind === "raster"), "Zeile 312 wird auf 311 begrenzt, nichts angelegt");
  await zahlSetzen(page, zf("raster-zeile"), "10"); await zahlSetzen(page, zf("raster-zyklus"), "63"); await warte(200);
  ok((await zf("raster-zyklus").inputValue()) === "62", "Zyklus 63 wird auf 62 begrenzt"); await zahlSetzen(page, zf("raster-zyklus"), "");
  await zahlSetzen(page, zf("raster-zeile"), ""); await page.locator("[data-dbg=punkt-neu]").click(); await warte(200);
  ok((await page.locator("[data-dbg=punkt-form] [role=alert]").innerText().catch(() => "")).length > 0, "Leere Zeile: Hinweis im Formular");
  // anlegen: Eingabetaste im Feld
  await zf("raster-zeile").fill("100"); await zf("raster-zeile").press("Enter"); await warte(600);
  s = await st(); const p1 = s.points.find((p) => p.kind === "raster");
  ok(p1 && p1.start === 100 && p1.end === 65535, "Haltepunkt auf Zeile 100 angelegt (ohne Zyklus)");
  ok(/Zeile 100$/.test((await page.locator("[data-dbg=raster-eintrag]").innerText()).trim()) && (await page.locator("[data-dbg=punkte] .pt .art", { hasText: "Rasterzeile" }).count()) === 1, "Die Liste nennt „Rasterzeile · Zeile 100“");
  // laufen lassen: Halt am Rasterpunkt
  await page.locator("[data-dbg=weiter]").click(); await warte(900); s = await st();
  ok(!s.running && s.points.find((p) => p.id === p1.id)?.hits === 1, "Weiter: hält am Rasterzeilen-Haltepunkt (steht, ein Treffer gezählt)");
  ok(s.regs.extra.some((e) => e.name === "LIN" && e.value === 100), "Beim Halt steht der Strahl in Zeile 100");
  // zweiter Punkt ersetzt den ersten (höchstens ein Rasterpunkt), mit Zyklus
  await formOeffnen(); await auswahlSetzen(page, art, "raster");
  await zahlSetzen(page, zf("raster-zeile"), "50"); await zahlSetzen(page, zf("raster-zyklus"), "20"); await page.locator("[data-dbg=punkt-neu]").click(); await warte(600);
  s = await st(); const r = s.points.filter((p) => p.kind === "raster");
  ok(r.length === 1 && r[0].start === 50 && r[0].end === 20, "Ein neuer Rasterpunkt ersetzt den alten (Zeile 50 ab Zyklus 20)");
  ok(/Zeile 50 ab Zyklus 20/.test(await page.locator("[data-dbg=raster-eintrag]").innerText()), "Die Liste nennt „Zeile 50 ab Zyklus 20“");
  // Befehl der Befehlstabelle: öffnet das Formular mit Fokus auf der Zeile
  await page.evaluate(() => window.__vc.runCommand("debug_rasterhalt")); await warte(500);
  ok(await page.evaluate(() => document.activeElement?.getAttribute("data-dbg") === "raster-zeile"), "Befehl „Haltepunkt auf Rasterzeile …“: Formular offen, Eingabe der Zeile hat den Fokus");
  // kleines Fenster (900 × 600 bei Zoom 1,5)
  await page.setViewportSize({ width: 600, height: 400 }); await warte(500); await listeZeigen();
  await passt("[data-dbg=punkt-form]", "Formular bei 600 × 400 CSS-Pixeln (900 × 600, Zoom 1,5)");
  await passt("[data-dbg=raster-hinweis]", "Hinweistext bei 600 × 400");
  await snap("rasterhalt-2-klein");
  await page.setViewportSize({ width: 1440, height: 900 }); await warte(300);
  // löschen
  await page.locator("[data-dbg=punkte] .pt", { hasText: "Rasterzeile" }).locator("[data-dbg=punkt-weg]").click(); await warte(600);
  ok(!(await st()).points.some((p) => p.kind === "raster"), "Der Rasterpunkt lässt sich löschen");
  await snap("rasterhalt-3-geloescht");
} else {
  await formOeffnen();
  const s = await st();
  ok(!(await artRasterAktiv()), "Die Art „Rasterzeile“ ist gesperrt");
  const grund = await page.locator("[data-dbg=raster-gesperrt]").innerText();
  if (modus === "alt") ok(/3\.10/.test(grund) && /3\.8/.test(grund) && s.sperren.rasterhalt.gesperrt, "Grund im Formular: braucht VICE 3.10 (gefunden: 3.8): " + grund.replace(/\s+/g, " "));
  else ok(/nur für den C64 mit VICE/.test(grund), "Grund im Formular: nur C64 mit VICE gemessen: " + grund.replace(/\s+/g, " "));
  await passt("[data-dbg=raster-gesperrt]", "Sperrkasten bei 1440 × 900");
  await page.setViewportSize({ width: 600, height: 400 }); await warte(400); await listeZeigen(); await passt("[data-dbg=raster-gesperrt]", "Sperrkasten bei 600 × 400"); await snap(`rasterhalt-gesperrt-${modus}`);
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.evaluate(() => window.__vc.runCommand("debug_rasterhalt")); await warte(400);
  ok((await page.locator("[data-dbg=raster-zeile]").count()) === 0 && !(await st()).points.some((p) => p.kind === "raster"), "Der Befehl öffnet kein Rasterformular und legt nichts an");
  ok((await page.locator(".toast, [role=status], [role=alert]").allInnerTexts()).some((x) => /3\.10|C64 mit VICE/.test(x)), "Der Befehl nennt den Grund als Meldung");
}
await browser.close();
console.log(`${n} Prüfungen, ${fails.length} Fehler`);
process.exit(fails.length ? 1 : 0);
