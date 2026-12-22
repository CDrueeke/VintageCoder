// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest „Projektstruktur“ (dev#79): Kanten vom echten Kern, Baum nach Einbindung (Zustände, Zyklus, fehlende Datei, Medium), Einzelheiten, Kontextmenü,
// „In Projektstruktur zeigen“ aus dem Projektbaum, Graph (Zoom, Verschieben, Tastatur), groß, Leerzustand, Englisch, 900 × 600 und Zoom 1,5.
// Projekt: Kopie von examples/c64/jumprun (wird verändert; nur im Temp-Ordner).
// Aufruf: node tools/e2e-struktur.mjs <Projektordner> [Bilderordner]
import { webkit } from "playwright";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-struktur.mjs <Projektordner> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async () => { await window.__vc.setLanguage("de"); });
const w = (ms = 400) => page.waitForTimeout(ms);
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
const theme = async (t) => { await page.evaluate((x) => window.__vc.setTheme(x), t); await w(250); };
const neuLesen = async () => { await page.evaluate(async () => { const r = await window.__vc.call("tree_reload"); window.__vc.ui.project.tree = r.tree; }); await w(500); };
const aktiv = (rel) => page.waitForFunction((r) => window.__vc.ed.active === r, rel, { timeout: 5000 }).then(() => true, () => false);
const zeilen = () => page.locator("[data-st=liste] [role=treeitem]");
const zeile = (rel, tiefe) => page.locator(`[data-st=liste] [role=treeitem][data-rel="${rel}"]${tiefe === undefined ? "" : `[data-tiefe="${tiefe}"]`}`).first();
const marke = async (rel, tiefe) => (await zeile(rel, tiefe).locator("[data-aktiv]").first().innerText()).trim();
/** Nichts ragt aus dem sichtbaren Bereich, nichts ist abgeschnitten (Text mit Auslassung oder Überlauf) */
const messen = () => page.evaluate(() => {
  const vw = window.innerWidth, vh = window.innerHeight; const z = parseFloat(getComputedStyle(document.documentElement).zoom || "1") || 1;
  const st = document.querySelector("[data-pj=struktur]"); const aus = [];
  for (const el of st.querySelectorAll("button, [role=toolbar], .zahlen, .fuss, h4, .dn, .dz, .zoom, .info")) {
    if (el.closest(".liste, .sr-only") || (el.closest(".info") && !el.classList.contains("info"))) continue;   // Inhalte in Scrollbereichen sind erreichbar, nur der Bereich selbst muss im Fenster liegen
    const r = el.getBoundingClientRect(); if (!r.width) continue;
    if (r.right > vw + 1 || r.bottom > vh + 1 || r.left < -1 || r.top < -1) aus.push((el.getAttribute("data-st") || el.className || el.tagName) + `@${Math.round(r.right)}x${Math.round(r.bottom)}`);
  }
  const abgeschnitten = [];
  for (const el of st.querySelectorAll(".btn, .tag, .zahlen, .fuss, h4, .dn, .lk, .tree .nm, .leiste *")) {
    if (el.closest(".sr-only") || el.classList.contains("sr-only")) continue;
    const cs = getComputedStyle(el); if (cs.display === "none" || cs.visibility === "hidden") continue;
    if (el.scrollWidth > el.clientWidth + 1 && cs.overflowX !== "visible" && el.clientWidth > 0) abgeschnitten.push(el.className + ":" + el.textContent.slice(0, 20));
    if (cs.textOverflow === "ellipsis") abgeschnitten.push("ellipsis:" + el.textContent.slice(0, 20));
  }
  const haupt = document.querySelector("[data-pj=struktur] .haupt"); const hr = haupt?.getBoundingClientRect();
  return { aus, abgeschnitten, vw, vh, z, haupt: hr ? { w: Math.round(hr.width), h: Math.round(hr.height) } : null };
});

// Projekt: jumprun plus Include-Beziehungen für alle Fälle
await page.evaluate(async (p) => { await window.__vc.openProject(p); }, proj); await w(900);
writeFileSync(join(proj, "zyk_a.inc"), '.include "zyk_b.inc"\n'); writeFileSync(join(proj, "zyk_b.inc"), '; Zyklus\n.include "zyk_a.inc"\n');
writeFileSync(join(proj, "intro.asm"), '.target c64\n.include "hal_c64.asm"\n.include "zyk_a.inc"\n.include "fehlt.inc"\n.include "ein_sehr_langer_dateiname_fuer_die_breite_prüfung.inc"\n');
writeFileSync(join(proj, "ein_sehr_langer_dateiname_fuer_die_breite_prüfung.inc"), "; lang\n");
mkdirSync(join(proj, "old"), { recursive: true }); writeFileSync(join(proj, "old/test.asm"), "rts\n");
let r = await page.evaluate(() => window.__vc.call("projekt_set", { programAdd: "intro.asm" })); await neuLesen();

// 1) Kern: Kanten (Tauri-Befehl)
const kern = await page.evaluate(() => window.__vc.call("projekt_struktur"));
ok(kern.programme.length === 2 && kern.main === "jumprun.asm", "Kern: zwei Programme, Start jumprun.asm");
const hat = (v, nach) => kern.kanten.some((k) => k.von === v && k.nach === nach);
ok(hat("jumprun.asm", "hal_c64.asm") && hat("jumprun.asm", "lib/core.asm") && hat("jumprun.asm", "graphics/hg.vctiles") && hat("intro.asm", "hal_c64.asm"), "Kern: Kanten von beiden Programmen");
ok(!kern.kanten.some((k) => k.nach.includes("tiles.asm")), "Kern: Systembibliothek <c64/tiles.asm> ist keine Kante (Grenze)");
ok(kern.kanten.find((k) => k.nach === "fehlt.inc")?.fehlt === true && kern.kanten.filter((k) => k.zyklus).length === 2, "Kern: fehlende Datei und zwei Zyklus-Kanten markiert");
ok(kern.dateien.find((d) => d.datei === "graphics/hg.vctiles")?.art === "medium", "Kern: Medium als Blatt");

// 2) Ansicht über Navigation und Befehl
await page.evaluate(() => window.__vc.runCommand("nav:code")); await w(300);
await page.evaluate(() => window.__vc.runCommand("nav:projekt:struktur")); await w(900);
ok(await page.locator("[data-pj=struktur]").isVisible() && /Projektstruktur/.test(await page.locator("[data-projekt-titel]").innerText()), "Seite Projektstruktur über nav:projekt:struktur");
const ids = await page.evaluate(() => window.__vc.ui.commands.map((c) => c.id));
ok(["struktur_oeffnen", "struktur_gross", "in_struktur_zeigen"].every((i) => ids.includes(i)), "Befehle in der Tabelle und in der Palette: fehlt " + ["struktur_oeffnen", "struktur_gross", "in_struktur_zeigen"].filter((i) => !ids.includes(i)));
const zahlen = await page.locator("[data-st=zahlen]").innerText();
ok(/2 Programme/.test(zahlen) && /nicht aktiv/.test(zahlen) && /1 Datei fehlt/.test(zahlen) && /2 Zyklen/.test(zahlen), "Zahlen: " + zahlen);
const art = async (rel, tiefe) => await zeile(rel, tiefe).getAttribute("data-art");
ok((await art("jumprun.asm", 0)) === "start" && /START/.test(await marke("jumprun.asm", 0)) && /★/.test(await zeile("jumprun.asm", 0).innerText()), "Start-Programm: ★ und START");
ok((await art("intro.asm", 0)) === "prg" && /PRG/.test(await marke("intro.asm", 0)), "zweites Programm: PRG");
ok((await art("hal_c64.asm", 1)) === "inc" && /INC/.test(await marke("hal_c64.asm", 1)), "Eingebunden: hal_c64.asm = INC (unter beiden Programmen)");
ok((await page.locator("[data-st=liste] [role=treeitem][data-rel='hal_c64.asm']").count()) === 2, "hal_c64.asm steht unter beiden Programmen");
ok((await art("graphics/hg.vctiles", 1)) === "medium" && /MED/.test(await marke("graphics/hg.vctiles", 1)), "Medium: MED");
ok((await art("fehlt.inc", 1)) === "missing" && /FEHLT/.test(await marke("fehlt.inc", 1)) && /✕/.test(await zeile("fehlt.inc", 1).innerText()) && /Zeile 4/.test(await zeile("fehlt.inc", 1).innerText()), "Fehlende Datei: ✕, FEHLT, Zeile 4");
ok((await zeile("zyk_a.inc", 1).getAttribute("aria-expanded")) === "false", "zyk_a.inc ist zugeklappt, aber aufklappbar");
// Aufklappen per Tastatur und Zyklus
await zeile("zyk_a.inc", 1).focus(); await page.keyboard.press("ArrowRight"); await w(200);
ok((await zeile("zyk_b.inc", 2).count()) === 1, "Pfeil rechts klappt zyk_a.inc auf: zyk_b.inc darunter");
await zeile("zyk_b.inc", 2).focus(); await page.keyboard.press("ArrowRight"); await w(200);
const zz = zeile("zyk_a.inc", 3);
ok((await zz.count()) === 1 && (await zz.locator("[data-zyklus]").count()) === 1 && /ZYKLUS/.test(await zz.innerText()) && (await zz.getAttribute("aria-expanded")) === null, "Zyklus: zyk_a.inc unter zyk_b.inc trägt ZYKLUS und klappt nicht weiter auf");
// Einzelheiten
await zeile("hal_c64.asm", 1).click(); await w(300);
ok(/hal_c64\.asm/.test(await page.locator("[data-st=detail-name]").innerText()), "Einzelheiten nennen die gewählte Datei");
const von = await page.locator("[data-st=eingebunden-von]").innerText();
ok(/jumprun\.asm/.test(von) && /intro\.asm/.test(von) && /Zeile/.test(von), "Eingebunden von: beide Programme mit Zeile: " + von.replace(/\n/g, " | "));
await zeile("intro.asm", 0).click(); await w(300);
ok(/fehlt\.inc/.test(await page.locator("[data-st=bindet-ein]").innerText()), "Bindet ein: intro.asm nennt fehlt.inc");
await snap("struktur-liste-dunkel"); await theme("light"); await snap("struktur-liste-hell"); await theme("dark");
// Öffnen: Doppelklick und Eingabe
await zeile("hal_c64.asm", 1).dblclick(); await w(700);
ok((await aktiv("hal_c64.asm")) && (await page.evaluate(() => window.__vc.ui.mode)) === "code", "Doppelklick öffnet die Datei im Editor");
await page.evaluate(() => window.__vc.runCommand("struktur_oeffnen")); await w(500);
ok(await page.locator("[data-pj=struktur]").isVisible(), "Befehl struktur_oeffnen kehrt zur Ansicht zurück");
await zeile("lib/core.asm", 1).focus(); await page.keyboard.press("Enter"); await w(700);
ok((await aktiv("lib/core.asm")), "Eingabe öffnet die Datei");
await page.evaluate(() => window.__vc.runCommand("struktur_oeffnen")); await w(500);
// Kontextmenü wie im Baum
await zeile("hal_c64.asm", 1).click({ button: "right" }); await w(300);
let eintraege = (await page.locator(".ctx [role=menuitem]").allInnerTexts()).map((x) => x.trim());
ok(eintraege.includes("Öffnen") && eintraege.includes("Pfad kopieren") && eintraege.includes("Im Ordner zeigen") && eintraege.includes("Als Programm aufnehmen"), "Kontextmenü: " + eintraege.join(" | "));
await page.locator(".ctx [data-tree-aktion=als-programm]").click(); await w(900);
let info = await page.evaluate(() => window.__vc.call("projekt_info"));
ok(info.sources.some((q) => q.file === "hal_c64.asm"), "Als Programm aufnehmen im Kontextmenü wirkt (Projektdatei)");
await zeile("jumprun.asm", 0).click({ button: "right" }); await w(300);
eintraege = (await page.locator(".ctx [role=menuitem]").allInnerTexts()).map((x) => x.trim());
ok(eintraege.includes("Ist das Start-Programm"), "Kontextmenü des Start-Programms: gesperrter Eintrag: " + eintraege.join(" | "));
await page.keyboard.press("Escape"); await w(200);
ok((await page.locator(".ctx").count()) === 0, "Esc schließt das Kontextmenü");

// Nicht aktive zeigen
ok((await zeile("old/test.asm").count()) === 0, "old/test.asm ist zunächst nicht in der Liste");
await page.locator("[data-st=nicht-aktive]").click(); await w(300);
ok((await zeile("old/test.asm").count()) === 1 && /AUS/.test(await marke("old/test.asm")) && /○/.test(await zeile("old/test.asm").innerText()), "Nicht aktive zeigen: old/test.asm mit ○ und AUS");
// Alles auf- und zuklappen
if (await page.locator("[data-st=alle-auf]").count()) { await page.locator("[data-st=alle-auf]").click(); await w(200); }
await page.locator("[data-st=alle-zu]").click(); await w(200);
const zu = await zeilen().count();
await page.locator("[data-st=alle-auf]").click(); await w(200);
ok(zu <= 4 && (await zeilen().count()) > zu + 5, `Alles zuklappen (${zu} Zeilen) und aufklappen (${await zeilen().count()})`);

// 3) „In Projektstruktur zeigen“ aus dem Projektbaum
await page.evaluate(() => window.__vc.runCommand("nav:code")); await w(500);
if (!(await page.locator('[role=treeitem][data-rel="lib/music.inc"]').count())) { await page.locator('[role=treeitem][data-rel="lib"]').click(); await w(300); }
await page.locator('[role=treeitem][data-rel="lib/music.inc"]').click({ button: "right" }); await w(300);
await page.locator(".ctx [data-tree-aktion=in-struktur]").click(); await w(900);
ok(await page.locator("[data-pj=struktur]").isVisible() && /music\.inc/.test(await page.locator("[data-st=detail-name]").innerText()), "Projektbaum ▸ In Projektstruktur zeigen: Ansicht offen, Datei gewählt");
ok((await page.locator("[data-st=liste] [role=treeitem].gew").count()) >= 1, "Die Datei ist in der Liste markiert");
await page.evaluate(() => { window.__vc.ui.selected = "hal_c64.asm"; void window.__vc.runCommand("nav:code"); }); await w(300);
await page.evaluate(() => window.__vc.runCommand("in_struktur_zeigen")); await w(800);
ok(/hal_c64\.asm/.test(await page.locator("[data-st=detail-name]").innerText()), "Befehl in_struktur_zeigen wirkt auf die Auswahl im Baum");

// 4) Graph
await page.locator("[role=radio]", { hasText: "Graph" }).click(); await w(600);
const nk = await page.locator("[data-gk]").count();
ok(nk >= 10, "Graph zeigt Knoten: " + nk);
ok((await page.locator("[data-gk][data-art=start]").count()) === 1 && (await page.locator("[data-gk][data-art=missing]").count()) === 1 && (await page.locator("[data-gk][data-art=medium]").count()) >= 1, "Knoten: START, MISSING, MED vorhanden");
ok(/START/.test(await page.locator("[data-gk][data-art=start]").textContent()) && /FEHLT/.test(await page.locator("[data-gk][data-art=missing]").textContent()), "Knoten tragen den Zustand als Text");
const kanten0 = await page.locator("path.kante").count();
ok(kanten0 >= 12 && (await page.locator("path.kante.zyk").count()) === 2 && (await page.locator("path.kante.fehl").count()) === 1, `Kanten: ${kanten0}, davon 2 Zyklus und 1 fehlend (gestrichelt/gepunktet)`);
const tf = () => page.locator(".gfl svg > g").getAttribute("transform");
const t0 = await tf();
await page.locator("[data-st=zoom-plus]").click(); await w(200);
ok((await tf()) !== t0, "Zoom per Knopf ändert die Ansicht");
await page.locator("[data-st=einpassen]").click(); await w(200);
ok((await tf()) === t0, "Einpassen stellt den Ausschnitt wieder her");
const fl = page.locator("[data-gflaeche]"); await fl.focus(); await page.keyboard.press("ArrowLeft"); await w(150);
ok((await tf()) !== t0, "Pfeiltaste verschiebt den Graphen");
await page.keyboard.press("0"); await w(150); ok((await tf()) === t0, "Taste 0 passt ein");
await page.keyboard.press("+"); await w(150); ok((await tf()) !== t0, "Taste + zoomt");
await page.keyboard.press("0"); await w(150);
const box = await fl.boundingBox();
await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2); await page.mouse.wheel(0, -300); await w(200);
ok((await tf()) !== t0, "Mausrad zoomt");
await page.keyboard.press("0"); await w(100);
await page.mouse.move(box.x + 20, box.y + 20); await page.mouse.down(); await page.mouse.move(box.x + 120, box.y + 70, { steps: 5 }); await page.mouse.up(); await w(150);
ok((await tf()) !== t0, "Ziehen verschiebt");
await page.keyboard.press("0"); await w(100);
// Tastatur zwischen Knoten
await page.locator("[data-gk][data-art=start]").focus(); await w(150);
ok(/jumprun/.test(await page.locator("[data-st=detail-name]").innerText()), "Fokus auf einem Knoten wählt ihn (Einzelheiten)");
await page.keyboard.press("ArrowRight"); await w(250);
ok((await page.evaluate(() => document.activeElement?.hasAttribute("data-gk") && document.activeElement.getAttribute("data-gk") !== "jumprun.asm")), "Pfeil rechts springt zu einer eingebundenen Datei");
await page.keyboard.press("ArrowLeft"); await w(250);
ok((await page.evaluate(() => document.activeElement?.getAttribute("data-gk"))) === "jumprun.asm", "Pfeil links springt zurück zum einbindenden Programm");
ok((await page.locator("path.kante.hl").count()) >= 3, "Wege der gewählten Datei sind hervorgehoben (dicker)");
await snap("struktur-graph-dunkel");
await theme("light"); await snap("struktur-graph-hell"); await theme("dark");
await page.keyboard.press("Enter"); await w(700);
ok((await aktiv("jumprun.asm")), "Eingabe auf einem Knoten öffnet die Datei");
await page.evaluate(() => window.__vc.runCommand("struktur_oeffnen")); await w(500);

// 5) Groß
await page.locator("[data-st=gross]").click(); await w(500);
ok((await page.locator("[data-projekt-titel]").count()) === 0 && (await page.locator(".info").count()) === 0 && (await page.locator("[data-gk]").count()) === nk, "Groß: Titel und Einzelheiten weg, Graph bleibt");
const gr = await page.evaluate(() => { const h = document.querySelector("[data-pj=struktur] .haupt").getBoundingClientRect(); return { w: h.width, h: h.height }; });
ok(gr.w > 1300 && gr.h > 650, `Groß: der Graph füllt die Fläche (${Math.round(gr.w)} × ${Math.round(gr.h)})`);
await snap("struktur-gross-dunkel"); await theme("light"); await snap("struktur-gross-hell"); await theme("dark");
await page.keyboard.press("Escape"); await w(400);
ok((await page.locator("[data-projekt-titel]").count()) === 1 && (await page.locator(".info").count()) === 1, "Esc verkleinert wieder");
await page.evaluate(() => window.__vc.runCommand("struktur_gross")); await w(400);
ok((await page.locator("[data-projekt-titel]").count()) === 0, "Befehl struktur_gross vergrößert");
await page.evaluate(() => window.__vc.runCommand("struktur_gross")); await w(400);

// 6) Fenstergrößen und Zoom: nichts abgeschnitten, nichts außerhalb
for (const [vw, vh, zoom, an] of [[1440, 900, 1, "liste"], [900, 600, 1, "liste"], [900, 600, 1.5, "liste"], [900, 600, 1, "graph"], [900, 600, 1.5, "graph"], [900, 600, 1.5, "gross"]]) {
  await page.setViewportSize({ width: vw, height: vh });
  await page.evaluate((z) => document.documentElement.style.setProperty("zoom", String(z)), zoom);
  if (an === "liste") await page.locator("[role=radio]", { hasText: "Liste" }).click(); else await page.locator("[role=radio]", { hasText: "Graph" }).click();
  if (an === "gross" && (await page.locator("[data-projekt-titel]").count())) await page.locator("[data-st=gross]").click();
  await w(500);
  const m = await messen(); const tag = `${vw}x${vh} Zoom ${zoom} ${an}`;
  console.log(tag, JSON.stringify(m));
  ok(m.aus.length === 0, `${tag}: nichts ragt aus dem Fenster ${m.aus.slice(0, 3).join(",")}`);
  ok(m.abgeschnitten.length === 0, `${tag}: nichts abgeschnitten ${m.abgeschnitten.slice(0, 3).join(",")}`);
  ok(m.haupt && m.haupt.w >= 280 && m.haupt.h >= 120, `${tag}: Hauptfläche hat Platz (${m.haupt && m.haupt.w}×${m.haupt && m.haupt.h})`);
  for (const th of ["dark", "light"]) { await theme(th); await snap(`struktur-${vw}x${vh}-zoom${zoom}-${an}-${th === "dark" ? "dunkel" : "hell"}`); }
  await theme("dark");
  if (an === "gross") await page.locator("[data-st=gross]").click();
}
await page.evaluate(() => document.documentElement.style.setProperty("zoom", "1")); await page.setViewportSize({ width: 1440, height: 900 }); await w(300);

// 7) Englisch
await page.evaluate(async () => { await window.__vc.setLanguage("en"); }); await w(400);
await page.evaluate(() => window.__vc.runCommand("nav:projekt:struktur")); await w(500);
await page.locator("[role=radio]", { hasText: "List" }).click(); await w(300);
const en = await page.locator("[data-pj=struktur]").innerText();
ok(/Show inactive/.test(en) && /(Expand|Collapse) all/.test(en) && /programs/.test(en) && /Only include statements/.test(en), "Englisch: Beschriftungen, Zahlen und Grenzen: " + en.replace(/\n/g, " | ").slice(0, 400));
ok(/Project structure/.test(await page.locator("[data-projekt-titel]").innerText()), "Englisch: Titel");
await snap("struktur-en-dunkel");
await page.evaluate(async () => { await window.__vc.setLanguage("de"); }); await w(300);

// 8) Leerzustand: Projekt ohne Programme
const leer = mkdtempSync(join(tmpdir(), "vc-struktur-leer-"));
writeFileSync(join(leer, "leer.vcprj"), JSON.stringify({ format: 1, project: { name: "leer", description: "" }, targets: [{ id: "c64", system: "c64", variant: "pal", cpu: "6510", illegals: "deny", emulator: "vice" }], sources: [] }, null, 2));
await page.evaluate(async (p) => { await window.__vc.openProject(p); }, leer); await w(900);
await page.evaluate(() => window.__vc.runCommand("nav:projekt:struktur")); await w(700);
ok(await page.locator("[data-pj=struktur-empty]").isVisible() && /Noch keine Programme/.test(await page.locator("[data-pj=struktur-empty]").innerText()), "Leerzustand: Überschrift, Satz und Knopf");
await snap("struktur-leer-dunkel"); await theme("light"); await snap("struktur-leer-hell"); await theme("dark");

console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close(); process.exit(fails.length ? 1 : 0);
