// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Debugger, Etappe E3 „Zeit“ (Rückblick und Takte, Versionssperre dev#83): Playwright (WebKit) gegen die Prüfbrücke des echten Kerns. Die Attrappe liefert:
//   Modus „vice“  (VC_TEST_FAKE_DEBUG=1, VC_TEST_FAKE_BILD=vice): CPU-Verlauf wie VICE 3.10 (3000 Befehle) - Rückblick und Takte gehen
//   Modus „alt“   (VC_TEST_FAKE_DEBUG=vice-alt, VC_TEST_FAKE_BILD=vice): VICE 3.8 - Takte und Rückblick gesperrt, mit Grund
//   Modus „ohne“  (VC_TEST_FAKE_DEBUG=ultimate): anderes Gerät - gesperrt, ruhig, mit Grund
// Aufruf: node tools/e2e-debug-zeit.mjs <vice|alt|ohne> <Kopie von examples/c64/jumprun> [Bilderordner]
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const [modus, proj, shots] = process.argv.slice(2);
if (!modus || !proj) { console.error("Aufruf: node tools/e2e-debug-zeit.mjs <vice|alt|ohne> <c64 jumprun> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const th = process.env.VC_E2E_THEME ?? "dark";
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, `${name}-${th}.png`) }); };
const warte = (ms = 450) => page.waitForTimeout(ms);
const text = (sel) => page.locator(sel).first().innerText();
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async (p) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); }, proj); await page.waitForTimeout(900);
if (process.env.VC_E2E_THEME) await page.evaluate((x) => window.__vc.setTheme?.(x), process.env.VC_E2E_THEME);
await page.evaluate(() => window.__vc.runCommand("nav:debug")); await warte();
await page.locator("[data-dbg=start]").click();
try { await page.waitForSelector(modus === "ohne" ? "[data-dbg=bild-kein]" : "[data-dbg=register]", { timeout: 120000 }); } catch { /* wird unten gemeldet */ }
await warte(900);
const gross = { width: 1440, height: 900 }, klein = { width: 600, height: 400 };   // 900 × 600 bei Zoom 1,5 sind 600 × 400 CSS-Pixel
const groesse = async (v, name) => { await page.setViewportSize(v); await warte(400); await snap(name); };
// Nichts ragt aus dem sichtbaren Bereich und nichts wird abgeschnitten (Kontrolle der Hauptflächen)
const passt = async (sel, m) => {
  const r = await page.locator(sel).first().evaluate((e) => { const b = e.getBoundingClientRect(); return { r: b.right, b: b.bottom, sw: e.scrollWidth, cw: e.clientWidth, vw: window.innerWidth, vh: window.innerHeight }; });
  ok(r.r <= r.vw + 1 && r.b <= r.vh + 1 && r.sw <= r.cw + 1, `${m}: passt in den sichtbaren Bereich ohne Querlauf ${JSON.stringify(r)}`);
};

if (modus === "vice") {
  const sp = await page.evaluate(() => window.__vc.dbg.s.sperren);
  ok(sp && sp.takte.gesperrt === false && sp.rueckblick.gesperrt === false && sp.bild_strahl.gesperrt === false, "VICE 3.10: nichts gesperrt: " + JSON.stringify(sp));
  ok((await page.locator("[data-dbg=ansicht-takte]").isEnabled()) && (await page.locator("[data-dbg=rueckblick]").isEnabled()), "Takte und Rückblick sind bedienbar");
  // Der Grundlauf holt 1 Eintrag für „Seit dem vorigen Halt“
  await page.locator("[data-dbg=hinein]").click(); await warte(1200);
  ok(/Takte/.test(await text("[data-dbg=takte-kasten]")) && /\d/.test(await text("[data-dbg=takte-seit]")), "Kasten „Takte“: seit dem vorigen Halt steht eine Zahl: " + (await text("[data-dbg=takte-seit]")));

  // 1) Rückblick: Knopf, Liste, Auswahl, Quellzeile, Register von damals
  await page.locator("[data-dbg=rueckblick]").click(); await page.waitForFunction(() => document.querySelectorAll("[data-dbg=rb-zeile]").length > 20, null, { timeout: 20000 }).catch(() => {}); await warte(300);
  ok(await page.locator("[data-dbg=rueckblick-ablage]").isVisible(), "Rückblick öffnet den Verlauf unter dem Quelltext");
  { const nl = await text("[data-dbg=rb-nur-lesen]"); ok(/Nichts wird zurückgespult/.test(nl), "Die Oberfläche sagt: nur lesen, nichts wird zurückgespult: " + nl); }
  const zeilen = await page.locator("[data-dbg=rb-zeile]").count();
  ok(zeilen > 20 && zeilen <= 200, "Die Liste zeigt die letzten Befehle (höchstens 200): " + zeilen);
  ok(/Geladen: [\d.]+ Befehle/.test(await text("[data-dbg=rb-puffer]")), "Hinweis zur Puffergröße: " + (await text("[data-dbg=rb-puffer]")));
  await page.locator("[data-dbg=rb-zeile][data-schritt='3']").click(); await warte(500);
  ok((await text("[data-dbg=rb-stand]")) === "−3", "Auswahl: Schritt −3");
  ok(await page.locator("[data-dbg=rb-damals-befehl]").isVisible() && await page.locator("[data-dbg=rb-regs]").isVisible(), "Kasten „CPU damals“ mit Registern");
  ok(/Rückblick 3 von/.test(await text("[data-dbg=fuss-rueck]")), "Fußzeile: Rückblick 3 von N");
  if (await page.locator("[data-dbg=quelle-feld]").count()) ok((await page.locator("[data-dbg=quelle-rueck]").count()) === 1 || (await page.locator("[data-dbg=rb-ohne-zeile]").count()) === 1, "Quelle trägt die Beschriftung „Rückblick“ oder sagt, dass keine Quellzeile existiert");
  await snap("rueckblick");
  await passt("[data-dbg=rueckblick-ablage]", "Rückblick");
  // Tastatur: Pfeil hoch weiter zurück, Pos1 zum Halt, Esc
  await page.locator("[data-dbg=rb-regler]").focus(); await page.keyboard.press("ArrowUp"); await warte(250);
  await page.locator("[data-dbg=rb-regler]").press("Home"); await warte(250);
  ok((await text("[data-dbg=rb-stand]")) === "jetzt", "Pos1 geht zum Halt");
  await page.locator("[data-dbg=rb-zeile][data-schritt='5']").click(); await warte(300);
  await page.keyboard.press("Escape"); await warte(300);
  ok((await text("[data-dbg=rb-stand]")) === "jetzt" && (await page.locator("[data-dbg=rueckblick-ablage]").count()) === 1, "Esc: erst zurück zum Jetzt, Rückblick bleibt offen");
  await page.locator("[data-dbg=rb-zeile][data-schritt='2']").click(); await warte(300);
  await page.locator("[data-dbg=rb-jetzt]").click(); await warte(300);
  ok((await text("[data-dbg=rb-stand]")) === "jetzt" && (await page.locator("[data-dbg=fuss-rueck]").count()) === 0, "„Zurück zum Jetzt“");
  // Schritt: neuer Halt, neuer Verlauf, Rückblick beginnt wieder beim Halt
  await page.locator("[data-dbg=rb-zeile][data-schritt='4']").click(); await warte(300);
  await page.locator("[data-dbg=hinein]").click();
  await page.waitForFunction(() => document.querySelector("[data-dbg=rb-stand]")?.textContent === "jetzt", null, { timeout: 15000 }).catch(() => {}); await warte(300);
  ok((await text("[data-dbg=rb-stand]")) === "jetzt", "Nach einem Schritt steht der Rückblick wieder beim Halt");
  await page.locator("[data-dbg=rb-zeile][data-schritt='3']").click(); await warte(300);
  await groesse(klein, "rueckblick-klein"); await passt("[data-dbg=rueckblick-ablage]", "Rückblick bei 900 × 600, Zoom 1,5");
  await groesse(gross, "rueckblick");
  await page.locator("[data-dbg=rueckblick]").click(); await warte(300);
  ok((await page.locator("[data-dbg=rueckblick-ablage]").count()) === 0 && (await page.locator("[data-dbg=fuss-rueck]").count()) === 0, "Rückblick aus: Ablage zeigt wieder den Speicher");

  // 2) Takte
  await page.locator("[data-dbg=ansicht-takte]").click(); await warte(1800);
  ok(await page.locator("[data-dbg=takte-ansicht]").isVisible(), "Ansicht „Takte“ öffnet sich in der Fläche");
  await page.waitForFunction(() => (window.__vc.dbg.verlauf?.eintraege?.length ?? 0) > 100 && document.querySelector("[data-dbg=takte-zeile]"), null, { timeout: 20000 }).catch(() => {});
  const zl = await page.locator("[data-dbg=takte-zeile]").count();
  ok(zl >= 2, "Routinentabelle: " + zl + " Zeilen");
  ok(/\d+ Befehle · [\d.,]+ Takte/.test(await text("[data-dbg=takte-statistik]")), "Statistik: " + (await text("[data-dbg=takte-statistik]")));
  ok((await page.locator("[data-dbg=takte-leiste] > span").count()) >= 2, "Balken mit Segmenten");
  ok(/VICE merkt sich höchstens [\d.]+ Befehle/.test(await text("[data-dbg=takte-puffer]")), "Hinweis zur Puffergröße");
  await snap("takte"); await passt("[data-dbg=takte-ansicht]", "Takte");
  await groesse(klein, "takte-klein"); await passt("[data-dbg=takte-ansicht]", "Takte bei 900 × 600, Zoom 1,5");
  await groesse(gross, "takte");
  await page.locator("[data-dbg=takte-zeilen-an]").click(); await warte(300);
  await page.keyboard.press("Escape"); await warte(500);
  ok((await page.locator("[data-dbg=takte-ansicht]").count()) === 0, "Esc verlässt die Ansicht „Takte“");
  ok((await page.locator("[data-dbg=zeilentakte]").count()) > 0, "„Takte an der Zeile“: Zahlen an den Zeilen im Quelltext");
  await snap("takte-zeile");
  // Im Lauf werden keine Takte gelesen
  await page.locator("[data-dbg=weiter]").click(); await warte(500);
  await page.locator("[data-dbg=ansicht-takte]").click(); await warte(300);
  ok(await page.locator("[data-dbg=takte-laeuft]").isVisible(), "Beim Laufen: „Die Takte werden beim nächsten Halt gelesen“");
  await page.locator("[data-dbg=pause]").click().catch(() => {}); await warte(1500);
  await page.locator("[data-dbg=ansicht-code]").click(); await warte(300);
} else {
  const sp = await page.evaluate(() => window.__vc.dbg.s.sperren);
  ok(sp && sp.takte.gesperrt && sp.rueckblick.gesperrt && sp.takte.text, "Kern: Takte und Rückblick gesperrt, mit Grund: " + JSON.stringify(sp?.takte));
  ok((await page.locator("[data-dbg=ansicht-takte]").count()) === 1 && await page.locator("[data-dbg=ansicht-takte]").isDisabled(), "Die Ansicht „Takte“ ist gesperrt, nicht verschwunden");
  ok((await page.locator("[data-dbg=rueckblick]").count()) === 1 && await page.locator("[data-dbg=rueckblick]").isDisabled(), "Der Rückblick-Knopf ist gesperrt, nicht verschwunden");
  const box = await text("[data-dbg=sperre][data-funktion=takte]");
  ok(modus === "alt" ? /3\.10/.test(box) && /3\.8/.test(box) : /Nicht verfügbar mit diesem Gerät|Not available with this device/.test(box) && !/3\.10/.test(box), "Der Kasten nennt den Grund: " + box.replace(/\s+/g, " "));
  // dev#88: die gesperrten Knöpfe (Rückblick, Takte, Bild) zeigen den Grund im Tooltip, derselbe Wortlaut wie der Kasten; der Tooltip liegt ganz im Fenster
  for (const k of ["rueckblick", "ansicht-takte"]) {
    await page.locator(`[data-dbg=${k}]`).hover({ force: true }); await warte(700);
    const tip = await page.evaluate(() => { const e = document.querySelector(".tip"); if (!e) return null; const r = e.getBoundingClientRect(); return { text: e.textContent, in: r.left >= 0 && r.top >= 0 && r.right <= window.innerWidth && r.bottom <= window.innerHeight }; });
    ok(!!tip && tip.in && (modus === "alt" ? /3\.10/.test(tip.text) : /Nicht verfügbar mit diesem Gerät|Not available with this device/.test(tip.text)), `Tooltip am gesperrten Knopf ${k}: ` + JSON.stringify(tip));
    await page.mouse.move(5, 300); await warte(200);
  }
  ok(modus === "alt" ? (await page.locator("[data-dbg=vice-einrichten]").count()) === 1 : (await page.locator("[data-dbg=vice-einrichten]").count()) === 0, "Knopf „VICE einrichten“ nur bei zu alter VICE");
  ok((await page.locator("[data-dbg=hinein]").isEnabled()) || modus === "ohne", "Alles andere im Debugger bleibt bedienbar");
  await page.evaluate(async () => { await window.__vc.runCommand("debug_rueckblick"); });
  await warte(300);
  ok((await page.locator("[data-dbg=rueckblick-ablage]").count()) === 0, "Der gesperrte Befehl öffnet nichts");
  await snap("sperre"); await passt("[data-dbg=sperre][data-funktion=takte]", "Sperre");
  await groesse(klein, "sperre-klein");
  await page.locator("[data-dbg=ansicht-takte]").hover({ force: true }).catch(() => {}); await warte(700);
  { const tip = await page.evaluate(() => { const e = document.querySelector(".tip"); if (!e) return null; const r = e.getBoundingClientRect(); return r.left >= 0 && r.top >= 0 && r.right <= window.innerWidth && r.bottom <= window.innerHeight; });
    ok(tip === true || tip === null, "Tooltip bei 900 × 600, Zoom 1,5 liegt im Fenster"); }
  await groesse(gross, "sperre");
}
console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close(); process.exit(fails.length ? 1 : 0);
