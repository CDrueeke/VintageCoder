// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Zusatzfenster (dev#116, E1 Hilfe): Playwright (WebKit) gegen die Prüfbrücke. Das Hauptfenster ist eine Seite, das Hilfefenster eine
// zweite Seite (`fenster.html?fenster=fenster-hilfe`); der Kern führt sein Fensterbuch wie im Programm, baut in der Brücke aber kein echtes Fenster.
// Aufruf: node tools/e2e-fenster.mjs <Kopie von examples/c64/jumprun> <HOME des Kerns> [Bilderordner]
// Zweiter Lauf mit VC_E2E_NEUSTART=1 nach einem Neustart des Kerns (gleiches HOME): das zuletzt gelesene Thema steht wieder im Hilfefenster.
import { webkit } from "playwright";
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const MAC = process.platform === "darwin", MOD = MAC ? "Meta" : "Control", DOC_END = MAC ? "Meta+ArrowDown" : "Control+End";   // die App wertet auf dem Mac metaKey, sonst ctrlKey (lib/keys.ts comboFromEvent)
const [proj, home, shots] = process.argv.slice(2);
if (!home) { console.error("Aufruf: node tools/e2e-fenster.mjs <jumprun> <HOME des Kerns> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const BASIS = `http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}`, BR = process.env.VC_E2E_BRIDGE ?? 17420;
const browser = await webkit.launch();
const NEUSTART = !!process.env.VC_E2E_NEUSTART, GEMERKT = join(home, "e2e-speicher.json");
const vorher = NEUSTART ? JSON.parse(readFileSync(GEMERKT, "utf8")) : null;   // der Speicher des Webviews überlebt den Neustart, hier über eine Datei nachgestellt
const kontext = await browser.newContext({ viewport: { width: 1440, height: 900 }, ...(vorher ? { storageState: vorher.speicher } : {}) });   // eine Sitzung: beide Seiten teilen den gemerkten Speicher wie im Programm
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
const beobachten = (p, wo) => p.on("pageerror", (e) => { fails.push("Seitenfehler " + wo + " " + e.message); console.log("Seitenfehler", wo, e.message); });
const warte = (p, ms = 400) => p.waitForTimeout(ms);
const snap = async (p, name) => { if (shots) await p.screenshot({ path: join(shots, name + ".png") }); };

/** `fenster.json` im Konfigurationsordner des Kerns (Lage des Ordners je System) */
function merkbuch() {
  const suche = (d, t = 0) => { if (t > 4) return null; for (const e of readdirSync(d, { withFileTypes: true })) { const p = join(d, e.name); if (e.isFile() && e.name === "fenster.json") return p; if (e.isDirectory()) { const r = suche(p, t + 1); if (r) return r; } } return null; };
  const f = existsSync(home) ? suche(home) : null; return f ? JSON.parse(readFileSync(f, "utf8")) : {};
}
/** Ragt etwas Sichtbares aus dem Fenster oder ist ein Knopf abgeschnitten? */
const ueberlauf = (p) => p.evaluate(() => {
  const W = document.documentElement.getBoundingClientRect().width, H = document.documentElement.getBoundingClientRect().height, out = [];
  for (const el of document.querySelectorAll(".hv button, .hv input, .hv .griff, .hv .col, .hv .leiste")) {
    const r = el.getBoundingClientRect(); if (!r.width || !r.height) continue;
    const col = el.closest(".col"); const c = col && col !== el ? col.getBoundingClientRect() : null;
    if (r.left < -0.5 || r.right > W + 0.5) out.push("breit " + (el.dataset.hp ?? el.className));
    else if (!c && (r.top < -0.5 || r.bottom > H + 0.5)) out.push("hoch " + (el.dataset.hp ?? el.className));
    else if (c && (r.left < c.left - 0.5 || r.right > c.right + 0.5)) out.push("Spalte " + (el.dataset.hp ?? el.className));
    if (el.matches("button:not(.eintrag)") && el.scrollWidth > el.clientWidth + 1) out.push("Text abgeschnitten " + el.textContent.trim());
  }
  if (document.documentElement.scrollWidth > document.documentElement.clientWidth + 1) out.push("Seite rollt quer");
  return out;
});

const haupt = await kontext.newPage(); beobachten(haupt, "Hauptfenster");
await haupt.goto(`${BASIS}/?bridge=${BR}`); await haupt.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await haupt.evaluate(async (p) => { await window.__vc.setLanguage("de"); window.__vc.setTheme("dark"); window.__vc.setZoom(1); await window.__vc.openProject(p); }, proj); await warte(haupt, 900);
const extra = () => haupt.evaluate(() => window.__vc.ui.extra);
/** auf den Zustand warten statt auf eine feste Zeit (unter Last dauert der Weg über den Kern länger) */
const bisExtra = async (v) => { try { await haupt.waitForFunction((x) => window.__vc.ui.extra === x, v, { timeout: 10000 }); } catch { /* die Prüfung danach meldet es */ } await warte(haupt, 500); };
const befehl = (id) => haupt.evaluate((i) => window.__vc.runCommand(i), id);
const kern = (cmd, args) => haupt.evaluate(([c, a]) => window.__vc.call(c, a), [cmd, args]);

async function hilfeSeite() {
  const p = await kontext.newPage(); beobachten(p, "Hilfefenster");
  await p.setViewportSize({ width: 760, height: 760 });
  await p.goto(`${BASIS}/fenster.html?bridge=${BR}&fenster=fenster-hilfe`); await p.locator("[data-testid=hilfe-fenster][data-bereit=true]").waitFor({ timeout: 15000 }); await warte(p, 500);
  return p;
}
const titel = (p) => p.locator("[data-hp=doc] h2, [data-hp=doc] h3").first().innerText();

if (NEUSTART) {
  ok((await kern("fenster_liste")).some((x) => x.art === "hilfe"), "Nach dem Neustart wird das Hilfefenster wieder geöffnet");
  const p = await hilfeSeite();
  ok((await titel(p)) === vorher.titel, "Nach dem Neustart steht das zuletzt gelesene Thema da: " + vorher.titel);
  await snap(p, "8-nach-neustart");
  console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
  await browser.close();
  process.exit(fails.length ? 1 : 0);
}

// 1) Hauptfenster: Hilfe öffnen, zwei Themen lesen, suchen
await befehl("hilfe_reiter"); await warte(haupt, 900);
ok((await haupt.locator("[data-hp=herausloesen]").count()) === 1, "Kopf der Themenspalte hat den Knopf „In eigenem Fenster öffnen“");
ok((await haupt.locator("[data-hp=griff]").count()) === 1, "Kopf der Themenspalte lässt sich fassen");
const ids = await haupt.evaluate(() => window.__vc.hp.themen.map((t) => t.id));
await haupt.locator(`[data-hp=thema][data-id='${ids[0]}']`).click(); await warte(haupt, 500);
await haupt.locator(`[data-hp=thema][data-id='${ids[1]}']`).click(); await warte(haupt, 500);
const thema2 = await titel(haupt);
ok(await haupt.evaluate(() => [...document.querySelectorAll("[data-hp=thema]")].every((e) => parseFloat(getComputedStyle(e).paddingLeft) <= 10)), "Themenliste ohne den Rand der Kopfzeile des Programms");
await snap(haupt, "1-haupt-hilfe");

// 2) Herauslösen in zwei Schritten
await haupt.locator("[data-hp=herausloesen]").click(); await warte(haupt, 600);
ok((await extra()) === "help", "Solange das neue Fenster nicht bereit ist, bleibt die Hilfe im Hauptfenster");
let hf = await hilfeSeite(); await warte(haupt, 500);
ok((await extra()) === null, "Nach „bereit“ gibt das Hauptfenster die Hilfe ab, die Arbeit steht wieder da");
ok((await titel(hf)) === thema2, "Das Hilfefenster zeigt dasselbe Thema: " + thema2);
ok((await haupt.locator("[data-status=fenster]").innerText()).includes("1 Fenster"), "Statuszeile: „1 Fenster“");
ok(merkbuch().hilfe?.offen === true, "fenster.json: Hilfe ist als offen gemerkt");
ok((await hf.locator("[data-hp=schliessen], [data-hp=herausloesen], [data-hp=griff]").count()) === 0 && (await hf.locator("[data-hp=ins-haupt]").count()) === 1, "Im eigenen Fenster: nur „Ins Hauptfenster“");
ok((await hf.locator("[data-hp=zurueck]").count()) === 1, "Der Zurück-Weg ist mitgewandert");
await hf.locator("[data-hp=zurueck]").click(); await warte(hf, 500);
ok((await titel(hf)) !== thema2, "Zurück führt im Hilfefenster zum vorigen Thema");
// dev#130: bricht die Beschriftung um (Linux, lange Sprachen), wächst der Knopf mit, auch wenn die Themenspalte überläuft
const tourKnopf = await hf.evaluate(() => { const b = document.querySelector("[data-hp=tour]"); const alt = b.textContent; b.textContent = alt + " " + alt; const r = { hoehe: b.clientHeight, inhalt: b.scrollHeight }; b.textContent = alt; return r; });
ok(tourKnopf.hoehe > 30 && tourKnopf.inhalt <= tourKnopf.hoehe, "umbrochener Tour-Knopf wächst mit " + JSON.stringify(tourKnopf));
await snap(hf, "2-fenster"); ok((await ueberlauf(hf)).length === 0, "760 × 760: nichts abgeschnitten " + (await ueberlauf(hf)).join(", "));

// 3) F1 aus dem Hauptfenster wirkt im Hilfefenster
await haupt.evaluate(() => window.__vc.openFile("jumprun.asm")); await warte(haupt, 900);
await haupt.locator(".cm-content").click(); await haupt.keyboard.press(DOC_END); await haupt.keyboard.type("\n        lda #1");
for (let i = 0; i < 4; i++) await haupt.keyboard.press("ArrowLeft"); await warte(haupt, 200);
await befehl("hilfe"); await warte(haupt, 700);
ok((await extra()) === null, "F1 öffnet im Hauptfenster nichts");
ok(/lda/i.test(await hf.locator("[data-hp=doc]").innerText()), "F1 schlägt das Wort unter dem Cursor im Hilfefenster nach");
await befehl("hilfe_reiter"); await warte(haupt, 500);
ok((await extra()) === null, "Menü „Hilfe“ öffnet ebenfalls nichts im Hauptfenster");

// 4) Darstellung und Sprache gelten für beide Fenster
await haupt.evaluate(() => window.__vc.setTheme("light")); await warte(haupt, 400);
ok((await hf.evaluate(() => document.documentElement.getAttribute("data-theme"))) === "light", "Farbschema folgt");
await haupt.evaluate(() => window.__vc.setZoom(1.5)); await warte(haupt, 500);
ok((await hf.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue("--zoom").trim())) === "1.5", "Zoom folgt");
ok((await hf.locator("[data-hp=themen-knopf]").count()) === 1, "Zoom 1,5 bei 760 px: schmale Fassung mit „Themen“");
await snap(hf, "3-fenster-hell-zoom");
await haupt.evaluate(() => window.__vc.setLanguage("en")); await warte(haupt, 900);
ok(/To main window/.test(await hf.locator("[data-hp=ins-haupt]").innerText()), "Sprache folgt (Englisch)");
ok((await ueberlauf(hf)).length === 0, "englisch, Zoom 1,5: nichts abgeschnitten " + (await ueberlauf(hf)).join(", "));
await haupt.evaluate(async () => { await window.__vc.setLanguage("de"); window.__vc.setTheme("dark"); window.__vc.setZoom(1); }); await warte(haupt, 700);
// Kürzel im Hilfefenster: Zoom gilt dem Hauptfenster und kommt von dort zurück
await hf.locator("[data-hp=doc], [data-hp=leiste]").first().click(); await hf.keyboard.press(`${MOD}+Equal`); await warte(haupt, 700);
const zoomH = await haupt.evaluate(() => window.__vc.ui.zoom);
ok(zoomH > 1 && (await hf.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue("--zoom").trim())) === String(zoomH), "Cmd/Strg+Plus im Hilfefenster vergrößert beide (" + zoomH + ")");
await haupt.evaluate(() => window.__vc.setZoom(1)); await warte(haupt, 400);

// 5) Schmale Fassung bei der kleinsten Fenstergröße
for (const [w, h, z] of [[420, 360, 1], [420, 360, 1.5], [640, 480, 1]]) {
  await haupt.evaluate((x) => window.__vc.setZoom(x), z); await hf.setViewportSize({ width: w, height: h }); await warte(hf, 600);
  const u = await ueberlauf(hf); ok(u.length === 0, `${w} × ${h}, Zoom ${z}: nichts abgeschnitten ${u.join(", ")}`);
  const zeile = await hf.evaluate(() => { const tops = [...document.querySelectorAll("[data-hp=leiste] button")].map((b) => Math.round(b.getBoundingClientRect().top)); return Math.max(...tops) - Math.min(...tops); });
  ok(zeile <= 2, `${w} × ${h}, Zoom ${z}: die Leiste bleibt einzeilig`);
  ok((await hf.locator("[data-hp=themen-knopf]").count()) === 1 && (await hf.locator("[data-hp=doc]").count()) === 1 && (await hf.locator("[data-hp=themen]").count()) === 0, `${w} × ${h}: Text allein, Themen hinter dem Knopf`);
  await snap(hf, `4-schmal-${w}x${h}-${z}`);
  await hf.locator("[data-hp=themen-knopf]").click(); await warte(hf, 400);
  ok((await hf.locator("[data-hp=themen]").count()) > 0 && (await hf.locator("[data-hp=doc]").count()) === 0, "„Themen“ zeigt die Liste über die ganze Breite");
  const u2 = await ueberlauf(hf); ok(u2.length === 0, `Themenliste ${w} × ${h}: nichts abgeschnitten ${u2.join(", ")}`);
  await snap(hf, `4-themen-${w}x${h}-${z}`);
  await hf.keyboard.press("Escape"); await warte(hf, 300);
  ok((await hf.locator("[data-hp=doc]").count()) === 1 && !hf.isClosed(), "Esc schließt die Themenliste, nie das Fenster");
}
await haupt.evaluate(() => window.__vc.setZoom(1)); await hf.setViewportSize({ width: 760, height: 760 }); await warte(hf, 500);

// 6) „Ins Hauptfenster“
await hf.locator(`[data-hp=thema][data-id='${ids[2]}']`).click(); await warte(hf, 600);
const thema3 = await titel(hf);
await hf.locator("[data-hp=ins-haupt]").click(); await bisExtra("help");
ok((await extra()) === "help" && (await titel(haupt)) === thema3, "„Ins Hauptfenster“: die Hilfe steht wieder im Hauptfenster, mit dem Thema aus dem Fenster");
ok((await haupt.locator("[data-status=fenster]").count()) === 0, "Statuszeile ohne Fensterzähler");
ok(merkbuch().hilfe?.offen === false, "fenster.json: nicht mehr offen");
await hf.close();

// 7) Kürzel zum Umschalten, in beide Richtungen
await haupt.keyboard.press(`${MOD}+Alt+KeyA`); await warte(haupt, 600);
hf = await hilfeSeite(); await warte(haupt, 500);
ok((await extra()) === null, "Cmd/Strg+Alt+A löst die sichtbare Hilfe heraus");
await hf.keyboard.press(`${MOD}+Alt+KeyA`); await bisExtra("help");
ok((await extra()) === "help", "Cmd/Strg+Alt+A im Hilfefenster holt sie zurück");
await hf.close();

// 8) Schließen-Knopf des Fensters (im Kern `fenster_schliessen`): die Hilfe schließt, ihr Stand bleibt
await befehl("fenster_herausloesen"); hf = await hilfeSeite(); await warte(haupt, 500);
await hf.locator(`[data-hp=thema][data-id='${ids[0]}']`).click(); await warte(hf, 700);
const thema0 = await titel(hf);
await kern("fenster_schliessen", { art: "hilfe" }); await warte(haupt, 800); await hf.close();
ok((await extra()) === null && (await haupt.locator("[data-status=fenster]").count()) === 0, "Fenster geschlossen: nichts schiebt sich über die Arbeit");
await befehl("hilfe_reiter"); await warte(haupt, 700);
ok((await titel(haupt)) === thema0, "Beim nächsten Öffnen steht das Thema aus dem Fenster da");

// 9) Statuszeile: zeigen und zurückholen; „Alle Fenster zurückholen“
await befehl("fenster_herausloesen"); hf = await hilfeSeite(); await warte(haupt, 500);
await haupt.locator("[data-status=fenster] button").click(); await warte(haupt, 300);
const eintraege = await haupt.locator("[data-status=fenster] [role=menuitem]").allInnerTexts();
ok(eintraege.length === 2 && /Hilfe/.test(eintraege[0]), "Liste der Fenster: " + eintraege.join(" | "));
await snap(haupt, "5-status-liste");
await haupt.locator("[data-status=fenster] [role=menuitem]").nth(1).click(); await bisExtra("help"); await hf.close();
ok((await extra()) === "help", "„ins Hauptfenster holen“ aus der Statuszeile");
await befehl("fenster_herausloesen"); hf = await hilfeSeite(); await warte(haupt, 500);
await befehl("fenster_alle"); await bisExtra("help"); await hf.close();
ok((await extra()) === "help" && (await haupt.locator("[data-status=fenster]").count()) === 0, "„Alle Fenster zurückholen“");

// 10) Mit der Maus herausziehen (Kopf der Themenspalte)
const griff = await haupt.locator("[data-hp=griff]").boundingBox();
await haupt.mouse.move(griff.x + 6, griff.y + 6); await haupt.mouse.down(); await haupt.mouse.move(griff.x + 90, griff.y + 60, { steps: 4 }); await haupt.mouse.up(); await warte(haupt, 600);
ok((await kern("fenster_liste", undefined)).length === 0, "Ziehen und im Fenster loslassen öffnet nichts");
await haupt.mouse.move(griff.x + 6, griff.y + 6); await haupt.mouse.down(); await haupt.mouse.move(griff.x + 300, griff.y + 100, { steps: 4 }); await haupt.mouse.move(1600, 300, { steps: 6 }); await warte(haupt, 200);
const beimZiehen = await haupt.locator("[data-hp=griff]").innerText();
await haupt.mouse.up(); await warte(haupt, 600);
ok(/Loslassen/.test(beimZiehen), "Außerhalb sagt der Kopf, was beim Loslassen geschieht: " + beimZiehen);
ok((await kern("fenster_liste", undefined)).length === 1, "Außerhalb losgelassen: das Hilfefenster wird geöffnet");
hf = await hilfeSeite(); await warte(haupt, 500);

// 11) Hauptfenster neu geladen: das Fenster bleibt bekannt
await haupt.reload(); await haupt.waitForFunction(() => window.__vc && window.__vc.ui.ready); await warte(haupt, 900);
ok((await haupt.locator("[data-status=fenster]").count()) === 1, "Nach dem Neuladen kennt das Hauptfenster das Hilfefenster");
await kern("fenster_schliessen", { art: "hilfe" }); await warte(haupt, 600); await hf.close();

// 11b) Einstellung „Hilfe immer im eigenen Fenster öffnen“: an, F1 und Menü öffnen das Hilfefenster, aus, die Hilfe steht wieder in der Seite
await befehl("einstellungen"); await warte(haupt, 700);
const schalter = haupt.getByRole("switch", { name: "Hilfe immer im eigenen Fenster öffnen" });
ok((await schalter.count()) === 1 && (await schalter.getAttribute("aria-checked")) === "false", "Einstellung „Hilfe immer im eigenen Fenster öffnen“ ist vorgabemäßig aus");
await haupt.evaluate(() => { window.__vc.ui.extra = null; }); await befehl("hilfe_reiter"); await warte(haupt, 700);
ok((await extra()) === "help" && (await kern("fenster_liste")).length === 0, "Aus: „Hilfe“ öffnet die Hilfe in der Seite, kein Fenster");
await haupt.evaluate(() => { window.__vc.ui.extra = null; });
await befehl("einstellungen"); await warte(haupt, 500); await schalter.click(); await warte(haupt, 600);
ok((await kern("settings_get")).settings.help?.always_window === true, "Der Schalter wird in der Einstellungsdatei des Kerns gespeichert");
await haupt.evaluate(() => { window.__vc.ui.extra = null; }); await warte(haupt, 200);
await befehl("hilfe_reiter"); await warte(haupt, 900);
ok((await extra()) === null && (await kern("fenster_liste")).some((x) => x.art === "hilfe"), "An: „Hilfe“ öffnet das Hilfefenster, auch wenn es noch nicht offen war");
hf = await hilfeSeite(); await warte(haupt, 500);
await kern("fenster_schliessen", { art: "hilfe" }); await warte(haupt, 600); await hf.close();
await haupt.evaluate(async (p) => { await window.__vc.openProject(p); window.__vc.ui.extra = null; await window.__vc.openFile("jumprun.asm"); }, proj); await warte(haupt, 1200);   // nach dem Neuladen (11) ist kein Projekt offen
await befehl("hilfe"); await warte(haupt, 900);
ok((await extra()) === null && (await kern("fenster_liste")).some((x) => x.art === "hilfe"), "An: F1 öffnet das Hilfefenster, nicht die Seite");
hf = await hilfeSeite(); await warte(haupt, 500);
await kern("fenster_schliessen", { art: "hilfe" }); await warte(haupt, 600); await hf.close();
await befehl("einstellungen"); await warte(haupt, 500); await schalter.evaluate((e) => e.click()); await warte(haupt, 600);
ok((await kern("settings_get")).settings.help?.always_window !== true, "Aus gespeichert: der Schlüssel entfällt");
await haupt.evaluate(() => { window.__vc.ui.extra = null; }); await befehl("hilfe_reiter"); await warte(haupt, 700);
ok((await extra()) === "help" && (await kern("fenster_liste")).length === 0, "Wieder aus: die Hilfe steht in der Seite");
await haupt.evaluate(() => { window.__vc.ui.extra = null; }); await warte(haupt, 300);

// 12) Schmale Fassung auch im Hauptfenster (900 × 600, Zoom 1,5)
await haupt.setViewportSize({ width: 900, height: 600 }); await haupt.evaluate(() => window.__vc.setZoom(1.5)); await warte(haupt, 700);
await befehl("hilfe_reiter"); await warte(haupt, 700);
ok((await haupt.locator("[data-hp=leiste]").count()) === 1, "900 × 600, Zoom 1,5: eine Leiste, Themen hinter dem Knopf");
const u3 = await ueberlauf(haupt); ok(u3.length === 0, "Hauptfenster schmal: nichts abgeschnitten " + u3.join(", "));
await snap(haupt, "6-haupt-schmal");
await haupt.evaluate(() => window.__vc.setZoom(1)); await warte(haupt, 500);
ok((await haupt.locator("[data-hp=leiste]").count()) === 0, "900 × 600 ohne Zoom: zwei Spalten");
await snap(haupt, "7-haupt-900");

// 13) Für den Neustart: ein Thema im Hilfefenster lesen, Fenster offen lassen, Webview-Speicher sichern
await haupt.setViewportSize({ width: 1440, height: 900 }); await warte(haupt, 500);
await befehl("fenster_herausloesen"); hf = await hilfeSeite(); await warte(haupt, 500);
await hf.locator(`[data-hp=thema][data-id='${ids[2]}']`).click(); await warte(hf, 700);
const zuletztTitel = await titel(hf);
ok(zuletztTitel !== thema2 && merkbuch().hilfe?.offen === true, "Hilfefenster offen mit drittem Thema: " + zuletztTitel);
writeFileSync(GEMERKT, JSON.stringify({ titel: zuletztTitel, speicher: await kontext.storageState() }));

console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close();
process.exit(fails.length ? 1 : 0);
