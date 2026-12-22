// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Ablage unter dem Editor: standardmäßig eingeklappt (Streifen), klappt bei Build, Fehlern und Ausgabe von selbst auf,
// die Wahl des Inhabers bleibt gemerkt, der Editor springt beim Aufklappen nicht; misst die sichtbaren Quelltextzeilen.
// Aufruf: node tools/e2e-ablage.mjs <Kopie von examples/c64/hello_basic> <Kopie von examples/c64/jumprun> [Bilderordner]
// (Vite und `vintagecoder` mit VC_TESTBRIDGE, VC_TEST_NO_SPAWN=1, VC_NO_SAVE=1 müssen laufen; Ports VC_E2E_VITE / VC_E2E_BRIDGE)
import { webkit } from "playwright";
import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [basProj, asmProj, shots] = process.argv.slice(2);
if (!basProj || !asmProj) { console.error("Aufruf: node tools/e2e-ablage.mjs <hello_basic-Kopie> <jumprun-Kopie> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
// BASIC-Beispiel auf rund 60 Zeilen bringen (Kommentarzeilen am Ende)
let extra = ""; for (let i = 1; i <= 16; i++) extra += `; Zusatzzeile ${i} fuer die Messung der sichtbaren Zeilen\n`;
appendFileSync(join(basProj, "hello_basic.bas"), "\n" + extra);
// Fehler: eine Quelle mit unbekanntem Namen
writeFileSync(join(asmProj, "kaputt.asm"), ".target c64\n.org $0801\n  lda #1\n  lda nirgendwo\n  rts\n");

const vite = process.env.VC_E2E_VITE ?? 1420, bridge = process.env.VC_E2E_BRIDGE ?? 17420;
async function sitzung(breite, hoehe) {
  const page = await (await browser.newContext({ viewport: { width: breite, height: hoehe } })).newPage();
  page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
  const start = async () => { await page.goto(`http://127.0.0.1:${vite}/?bridge=${bridge}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready); await page.evaluate(async () => { await window.__vc.setLanguage("de"); window.__vc.setTheme("dark"); }); };
  const oeffne = async (proj, datei) => { await page.evaluate(async ([p, f]) => { await window.__vc.openProject(p); await window.__vc.openFile(f); }, [proj, datei]); await page.waitForSelector(".cm-content"); await page.waitForTimeout(700); };
  const has = async (sel) => (await page.locator(sel).count()) > 0;
  const nachBau = async (ausloesen) => { const vor = await page.evaluate(() => window.__vc.bau.last?.at ?? 0); await ausloesen(); await page.waitForFunction((v) => !window.__vc.bau.running && !!window.__vc.bau.last && window.__vc.bau.last.at > v, vor, { timeout: 60000 }); await page.waitForTimeout(500); };
  /** vollständig sichtbare Zeilen im Editor (Zeilen, die ganz im Sichtfenster des Scrollbereichs liegen) */
  const sichtbar = () => page.evaluate(() => { const sc = document.querySelector(".cm-scroller"); const r = sc.getBoundingClientRect(); return [...document.querySelectorAll(".cm-line")].filter((l) => { const b = l.getBoundingClientRect(); return b.top >= r.top - 1 && b.bottom <= r.bottom + 1; }).length; });
  const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
  return { page, start, oeffne, has, nachBau, sichtbar, snap };
}

// ---- Ablauf bei 1400 × 900
{
  const { page, start, oeffne, has, nachBau, sichtbar, snap } = await sitzung(1400, 900);
  await start(); await page.evaluate(() => { localStorage.removeItem("layout"); }); await start();
  await oeffne(basProj, "hello_basic.bas");
  ok(!(await has(".dock")) && await has("[data-testid=dock-streifen]"), "Vorgabe: Ablage eingeklappt, Streifen sichtbar");
  const sh = (await page.locator("[data-testid=dock-streifen]").boundingBox()).height;
  ok(Math.abs(sh - 28) < 2, "Streifen ist 28 px hoch (" + Math.round(sh) + ")");
  ok(/Ablage/.test(await page.locator("[data-testid=dock-streifen]").innerText()), "Streifen nennt die Ablage: " + (await page.locator("[data-testid=dock-streifen]").innerText()).replace(/\n/g, " "));
  const zu = await sichtbar();
  await snap("1-eingeklappt");
  // Streifen öffnet per Klick, Tastatur schließt/öffnet wieder
  await page.locator("[data-testid=dock-streifen]").click(); await page.waitForTimeout(300);
  ok(await has(".dock") && !(await has("[data-testid=dock-streifen]")), "Klick auf den Streifen öffnet die Ablage");
  const offen = await sichtbar();
  ok(offen < zu, `Offene Ablage lässt weniger Zeilen sichtbar (${offen}) als der Streifen (${zu})`);
  await page.waitForTimeout(500);
  ok((await page.evaluate(() => JSON.parse(localStorage.getItem("layout") ?? "null")))?.dock !== null, "Die vom Inhaber geöffnete Ablage wird gemerkt");
  await page.locator(".dock > header [aria-label='Ablage schließen']").click(); await page.waitForTimeout(500);
  ok((await page.evaluate(() => JSON.parse(localStorage.getItem("layout") ?? "null")))?.dock === null, "Schließen wird gemerkt (zu)");
  await page.locator("[data-testid=dock-streifen]").focus(); await page.keyboard.press("Enter"); await page.waitForTimeout(300);
  ok(await has(".dock"), "Enter auf dem fokussierten Streifen öffnet die Ablage");
  await page.locator(".dock > header [aria-label='Ablage schließen']").click(); await page.waitForTimeout(500);

  // Auto-Aufklappen beim Build: Cursor und Scrollposition bleiben
  await page.evaluate(() => { const v = window.__vc.ed; void v; });
  await page.locator(".cm-content").click(); await page.keyboard.press("Control+Home"); for (let i = 0; i < 9; i++) await page.keyboard.press("ArrowDown");
  await page.evaluate(() => { document.querySelector(".cm-scroller").scrollTop = 40; }); await page.waitForTimeout(200);
  const vor = await page.evaluate(() => ({ top: document.querySelector(".cm-scroller").scrollTop, cur: window.__vc.ed.cursor.line, first: document.querySelector(".cm-line")?.textContent }));
  await nachBau(() => page.evaluate(() => { void window.__vc.runCommand("bauen"); }));
  ok(await has(".dock .out"), "Der Build klappt die Ablage mit der Ausgabe von selbst auf");
  const nach = await page.evaluate(() => ({ top: document.querySelector(".cm-scroller").scrollTop, cur: window.__vc.ed.cursor.line, first: document.querySelector(".cm-line")?.textContent }));
  ok(vor.top === nach.top && vor.cur === nach.cur && vor.first === nach.first, "Beim Aufklappen springt der Editor nicht (Scroll " + vor.top + "→" + nach.top + ", Zeile " + vor.cur + "→" + nach.cur + ")");
  ok((await page.evaluate(() => JSON.parse(localStorage.getItem("layout") ?? "null")))?.dock === null, "… und das Selbstaufklappen ändert die gemerkte Wahl nicht");
  await snap("2-nach-bau-aufgeklappt");
  // manuell zu: bis zum nächsten Ereignis respektiert
  await page.locator(".dock > header [aria-label='Ablage schließen']").click(); await page.waitForTimeout(400);
  ok(!(await has(".dock")) && await has("[data-testid=dock-streifen]"), "Manuelles Einklappen gilt bis zum nächsten Ereignis");
  ok(/Build|Bytes/.test(await page.locator("[data-testid=dock-streifen]").innerText()), "Streifen zeigt die letzte Meldung: " + (await page.locator("[data-testid=dock-streifen]").innerText()).replace(/\n/g, " ").slice(0, 90));
  await snap("3-streifen-mit-meldung");
  await nachBau(() => page.evaluate(() => { void window.__vc.runCommand("bauen"); }));
  ok(await has(".dock"), "Das nächste Build klappt sie wieder auf");
  await page.locator(".dock > header [aria-label='Ablage schließen']").click(); await page.waitForTimeout(400);

  // Fehler: Probleme
  await page.evaluate(async ([p]) => { await window.__vc.openProject(p); await window.__vc.openFile("kaputt.asm"); }, [asmProj]); await page.waitForTimeout(800);
  if (await has(".dock")) await page.locator(".dock > header [aria-label='Ablage schließen']").click();
  await nachBau(() => page.evaluate(() => { void window.__vc.runCommand("bauen_aktiv"); }));
  ok(await has(".dock [data-tab=problems][aria-selected=true]"), "Ein Build mit Fehler klappt die Ablage bei „Probleme“ auf");
  await page.waitForSelector(".problems .row", { timeout: 4000 }).catch(() => {});
  await snap("4-mit-fehlern");
  await page.locator(".dock > header [aria-label='Ablage schließen']").click(); await page.waitForTimeout(400);
  const z = await page.locator("[data-testid=dock-streifen]").innerText();
  ok(/Problem/.test(z), "Streifen zählt die Probleme: " + z.replace(/\n/g, " ").slice(0, 90));
  await snap("5-streifen-mit-problemen");
  // Merken: offen lassen, neu laden, offen
  await page.locator("[data-testid=dock-streifen]").click(); await page.waitForTimeout(600);
  await start(); await oeffne(asmProj, "kaputt.asm");
  ok(await has(".dock"), "Vom Inhaber offen gelassen: nach dem Neustart offen");
  await page.locator(".dock > header [aria-label='Ablage schließen']").click(); await page.waitForTimeout(600);
  await start(); await oeffne(asmProj, "kaputt.asm");
  ok(!(await has(".dock")) && await has("[data-testid=dock-streifen]"), "Vom Inhaber zugeklappt: nach dem Neustart zu");
  // Zen: kein Streifen, keine Ablage
  await page.evaluate(() => { window.__vc.ui.zen = true; }); await page.waitForTimeout(300);
  ok(!(await has(".dock")) && !(await has("[data-testid=dock-streifen]")), "Zen zeigt weder Ablage noch Streifen");
  await page.evaluate(() => { window.__vc.ui.zen = false; });
  await page.context().close();
}

// ---- Messung der sichtbaren Quelltextzeilen
for (const [b, h] of [[1280, 800], [1400, 900]]) {
  const { page, start, oeffne, sichtbar, snap } = await sitzung(b, h);
  await start(); await page.evaluate(() => { localStorage.removeItem("layout"); }); await start();
  await oeffne(basProj, "hello_basic.bas");
  const nachher = await sichtbar(); await snap(`messung-${b}x${h}-eingeklappt`);
  await page.evaluate(() => { window.__vc.ed.dock = "output"; }); await page.waitForTimeout(500);
  const vorher = await sichtbar(); await snap(`messung-${b}x${h}-offen`);
  console.log(`MESSUNG ${b}x${h}: sichtbare Quelltextzeilen mit offener Ablage (210 px) ${vorher}, eingeklappt ${nachher}`);
  ok(nachher > vorher, `${b}×${h}: eingeklappt mehr Zeilen (${nachher}) als offen (${vorher})`);
  await page.context().close();
}
console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close();
process.exit(fails.length ? 1 : 0);
