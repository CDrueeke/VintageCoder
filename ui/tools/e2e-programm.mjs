// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest „Als Programm aufnehmen“ und „Als Start-Programm“ im Kontextmenü des Projektbaums (#77) samt Hinweis an der Auswahl „Start-Programm“.
// Projekt: Kopie von examples/c64/jumprun (wird verändert; Verzeichnis und Datei nur im Temp-Ordner).
// Aufruf: node tools/e2e-programm.mjs <Projektordner> [Bilderordner]
import { webkit } from "playwright";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-programm.mjs <Projektordner> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async () => { await window.__vc.setLanguage("de"); });
const info = () => page.evaluate(() => window.__vc.call("projekt_info"));
const w = (ms = 400) => page.waitForTimeout(ms);
const neuLesen = async () => { await page.evaluate(async () => { const r = await window.__vc.call("tree_reload"); window.__vc.ui.project.tree = r.tree; }); await w(500); };
const menu = () => page.locator("[role=menu][aria-label]");
const eintraege = async () => (await menu().locator("[role=menuitem]").allInnerTexts()).map((x) => x.trim());
const rechtsklick = async (rel) => {
  await page.keyboard.press("Escape").catch(() => {});
  const z = page.locator(`[role=treeitem][data-rel="${rel}"]`); await z.scrollIntoViewIfNeeded(); await z.click({ button: "right" }); await w(250);
};
const eintrag = (text) => menu().locator("[role=menuitem]", { hasText: text });
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
const theme = async (t) => { await page.evaluate((x) => window.__vc.setTheme(x), t); await w(250); };

await page.evaluate(async (p) => { await window.__vc.openProject(p); }, proj); await w(900);
await page.evaluate(() => window.__vc.runCommand("nav:code")); await w(400);
const i0 = await info(); const start0 = i0.mainEffective;
ok(!!start0 && i0.sources.length >= 1, "Projekt offen, Start-Programm " + start0);

// Dateien: zwei neue Programme, eine Include-Datei, eine Notiz
writeFileSync(join(proj, "v2.bas"), "10 PRINT \"V2\"\n20 END\n"); writeFileSync(join(proj, "w2.asm"), "rts\n"); writeFileSync(join(proj, "lib.inc"), "; Include\n"); writeFileSync(join(proj, "notiz.md"), "# Notiz\n");
await neuLesen();
ok((await info()).sources.every((q) => q.file !== "v2.bas"), "v2.bas ist noch kein Programm");

// 0) Marken im Baum (#78): Start, Programm, eingebunden, nicht aktiv; Dateien anderer Art ohne Aktivzustand
for (const d of ["lib"]) { const z = page.locator(`[role=treeitem][data-rel="${d}"]`); if ((await z.count()) && (await z.getAttribute("aria-expanded")) !== "true") await z.click(); }
mkdirSync(join(proj, "old"), { recursive: true }); writeFileSync(join(proj, "old/test.asm"), "rts\n"); await neuLesen();
await page.locator(`[role=treeitem][data-rel="old"]`).click().catch(() => {});
const marke = async (rel) => { const z = page.locator(`[role=treeitem][data-rel="${rel}"]`); if (!(await z.count())) return "fehlt"; const m = z.locator("[data-aktiv]"); return (await m.count()) ? await m.getAttribute("data-aktiv") : "keine"; };
ok((await marke(start0)) === "start", "Marke: Start-Programm " + start0 + " = start");
ok((await marke("hal_c64.asm")) === "inc", "Marke: hal_c64.asm (von jumprun.asm eingebunden) = inc");
ok((await marke("lib/music.inc")) === "inc", "Marke: lib/music.inc (verschachtelt oder direkt eingebunden) = inc");
ok((await marke("w2.asm")) === "off" && (await marke("lib.inc")) === "off" && (await marke("old/test.asm")) === "off", "Marke: w2.asm, lib.inc, old/test.asm = off");
ok((await marke("README.md")) === "keine", "Marke: Notiz ohne Aktivzustand (Art-Marke bleibt)");
const zeile = page.locator(`[role=treeitem][data-rel="w2.asm"]`);
ok(/AUS/.test(await zeile.locator("[data-aktiv]").innerText()) && /○/.test(await zeile.innerText()), "Zustand ohne Farbe lesbar: Symbol ○ und Text AUS");
ok(/Rechtsklick/.test((await zeile.locator("[data-aktiv]").getAttribute("data-tip")) ?? "") && !/Rechtsklick/.test((await page.locator(`[role=treeitem][data-rel="lib.inc"] [data-aktiv]`).getAttribute("data-tip")) ?? ""), "Tooltip bei AUS nennt „Als Programm aufnehmen“ nur bei Dateien, die ein Programm sein können");
ok(/START/.test(await page.locator(`[role=treeitem][data-rel="${start0}"] [data-aktiv]`).innerText()) && /★/.test(await page.locator(`[role=treeitem][data-rel="${start0}"]`).innerText()), "Start-Programm: ★ und START");
await snap("baum-marken-dunkel-0"); await theme("light"); await snap("baum-marken-hell"); await theme("dark");
// Kontextmenü: „Als Hex ansehen“ öffnet die Datei in der Hex-Ansicht (Handbuch Kapitel 09)
await rechtsklick("w2.asm");
ok((await eintraege()).includes("Als Hex ansehen (nur Lesen)"), "Kontextmenü der Datei nennt „Als Hex ansehen (nur Lesen)“");
await snap("baum-menue-hex");
await eintrag("Als Hex ansehen").click(); await w(500);
ok(await page.evaluate(() => window.__vc.ui.mode === "daten" && window.__vc.ui.sub.daten === "hex" && window.__vc.ui.selected === "w2.asm"), "Eintrag öffnet Daten ▸ Hex mit der Datei");
await page.evaluate(() => window.__vc.runCommand("nav:code")); await w(400);
// Neue Programme und Include-Zeilen ändern die Marken
const incl = join(proj, "w2.asm"); writeFileSync(incl, '.include "lib.inc"\nrts\n'); await neuLesen();
await page.evaluate(() => window.__vc.call("projekt_set", { programAdd: "w2.asm" })); await neuLesen();
ok((await marke("w2.asm")) === "prg" && (await marke("lib.inc")) === "inc", "Programm aufgenommen: w2.asm = prg, seine Include-Datei lib.inc = inc");
await page.evaluate(() => window.__vc.call("projekt_set", { fileRemove: "w2.asm" })); await neuLesen();
ok((await marke("w2.asm")) === "off" && (await marke("lib.inc")) === "off", "Wieder herausgenommen: beide nicht aktiv");
writeFileSync(incl, "rts\n"); await neuLesen();
// Filter „Nur aktive“
await page.locator("button[aria-label='Dateien filtern']").click(); await w(200);
await page.locator("[data-tree=nur-aktive]").check(); await w(300);
ok((await page.locator(`[role=treeitem][data-rel="w2.asm"]`).count()) === 0 && (await page.locator(`[role=treeitem][data-rel="${start0}"]`).count()) === 1 && (await page.locator(`[role=treeitem][data-rel="old/test.asm"]`).count()) === 0, "„Nur aktive“ blendet nicht aktive Dateien aus, aktive bleiben");
await snap("baum-nur-aktive-dunkel");
ok(await page.evaluate(() => localStorage.getItem("tree-nur-aktive") === "1"), "Wahl „Nur aktive“ wird gemerkt");
await page.locator("[data-tree=nur-aktive]").uncheck(); await w(300);
ok((await page.locator(`[role=treeitem][data-rel="w2.asm"]`).count()) === 1, "Ohne „Nur aktive“ stehen wieder alle Dateien da");
await page.locator("button[aria-label='Dateien filtern']").click(); await w(200);

// 1) Einstellungen: v2.bas fehlt in der Auswahl, der Hinweis steht darunter
await page.evaluate(() => window.__vc.runCommand("projekt_einstellungen")); await w(500);
const optionen = async () => { await page.locator("[data-pj-feld=main]").click(); const l = await page.locator("[role=listbox] [role=option]").evaluateAll((l) => l.map((o) => o.getAttribute("data-wert"))); await page.keyboard.press("Escape"); await page.waitForTimeout(150); return l; };
ok(!(await optionen()).includes("v2.bas"), "Start-Programm-Auswahl: v2.bas fehlt noch");
const hinweis = page.locator("[data-pj=startdatei-hinweis]");
ok((await hinweis.count()) === 1 && /Als Programm aufnehmen/.test(await hinweis.innerText()) && /Rechtsklick/.test(await hinweis.innerText()), "Hinweis unter der Auswahl: " + (await hinweis.innerText().catch(() => "-")));
ok((await page.locator("[data-pj-karte=system] [data-pj-feld=main] + *, [data-pj=startdatei-hinweis]").count()) >= 1, "Hinweis liegt in der Karte „System und Start“");
await theme("dark"); await snap("hinweis-dunkel"); await theme("light"); await snap("hinweis-hell"); await theme("dark");

// 2) Kontextmenü im Baum
await page.evaluate(() => window.__vc.runCommand("nav:code")); await w(400);
await rechtsklick("v2.bas");
let e = await eintraege();
ok(e.includes("Als Programm aufnehmen") && e.includes("Als Start-Programm") && !e.includes("Ist das Start-Programm"), "v2.bas: beide Einträge: " + e.join(" | "));
await snap("baum-menue-neu-dunkel"); await theme("light"); await snap("baum-menue-neu-hell"); await theme("dark");
await rechtsklick("lib.inc"); e = await eintraege();
ok(!e.some((x) => /Programm/.test(x)), "lib.inc (Include-Datei): kein Programm-Eintrag: " + e.join(" | "));
await rechtsklick("notiz.md"); e = await eintraege();
ok(!e.some((x) => /Programm/.test(x)), "notiz.md: kein Programm-Eintrag");
await rechtsklick(start0); e = await eintraege();
ok(e.includes("Ist das Start-Programm") && !e.includes("Als Programm aufnehmen") && (await eintrag("Ist das Start-Programm").getAttribute("aria-disabled")) === "true", "Start-Programm: gesperrter Eintrag mit Grund: " + e.join(" | "));
await snap("baum-menue-start-dunkel");
const farbe = await eintrag("Ist das Start-Programm").evaluate((el) => getComputedStyle(el).color); const faint = await page.evaluate(() => { const d = document.createElement("i"); d.style.color = "var(--faint)"; document.body.append(d); const c = getComputedStyle(d).color; d.remove(); return c; });
ok(farbe === faint, "Gesperrter Eintrag in --faint (" + farbe + ")");
await eintrag("Ist das Start-Programm").click({ force: true }); await w(300);
ok(/schon das Start-Programm/.test(await page.locator(".toasts").innerText()) && (await info()).mainEffective === start0, "Klick auf den gesperrten Eintrag sagt, warum, und ändert nichts");
await page.keyboard.press("Escape");

// 3) „Als Programm aufnehmen“: Programm, aber nicht Start; Meldung
await rechtsklick("v2.bas"); await eintrag("Als Programm aufnehmen").click(); await w(700);
let i1 = await info();
ok(i1.sources.some((q) => q.file === "v2.bas") && i1.mainEffective === start0, "v2.bas ist Programm, Start-Programm bleibt " + start0);
ok(/ist jetzt ein Programm/.test(await page.locator(".toasts").innerText()), "Meldung: " + (await page.locator(".toasts").innerText()).replace(/\s+/g, " ").slice(0, 120));
await rechtsklick("v2.bas"); e = await eintraege();
ok(!e.includes("Als Programm aufnehmen") && e.includes("Als Start-Programm"), "Danach nur noch „Als Start-Programm“: " + e.join(" | "));
await snap("baum-menue-weitere-dunkel");

// 4) „Als Start-Programm“ bei einem schon aufgenommenen Programm
await eintrag("Als Start-Programm").click(); await w(700);
i1 = await info();
ok(i1.mainEffective === "v2.bas" && i1.main === "v2.bas", "v2.bas ist Start-Programm (mainEffective und main)");
await rechtsklick(start0); e = await eintraege();
ok(e.includes("Als Start-Programm") && !e.includes("Ist das Start-Programm"), "Bisheriges Start-Programm bietet nun „Als Start-Programm“ an");
await page.keyboard.press("Escape");

// 5) „Als Start-Programm“ bei einer neuen Datei: aufnehmen und setzen in einem Schritt
await rechtsklick("w2.asm"); await eintrag("Als Start-Programm").click(); await w(700);
i1 = await info();
ok(i1.sources.some((q) => q.file === "w2.asm") && i1.mainEffective === "w2.asm", "w2.asm aufgenommen und Start-Programm");
ok(/Start-Programm/.test(await page.locator(".toasts").innerText()), "Meldung nennt das Start-Programm");

// 6) Einstellungen: beide Dateien stehen in der Auswahl, der Hinweis ist weg (lib.inc und notiz.md sind keine Programme)
await page.evaluate(() => window.__vc.runCommand("projekt_einstellungen")); await w(500);
ok((await optionen()).includes("v2.bas") && (await optionen()).includes("w2.asm"), "Auswahl enthält v2.bas und w2.asm");
// jumprun bringt Quelldateien mit, die Include-Dateien sind (hal_c64.asm, lib/): die Endung kann das nicht unterscheiden, der Hinweis bleibt
const rest = await page.evaluate(() => { const o = []; const f = (ns) => { for (const n of ns) { if (n.kind === "dir") f(n.children ?? []); else if (/\.(asm|s|bas|tur|sbas|lst)$/i.test(n.rel) && !n.rel.startsWith("build/")) o.push(n.rel); } }; f(window.__vc.ui.project.tree); return o; });
const quellen = (await info()).sources.map((q) => q.file);
ok((await page.locator("[data-pj=startdatei-hinweis]").count()) === (rest.some((r) => !quellen.includes(r)) ? 1 : 0), "Hinweis steht genau dann da, wenn eine Quelldatei noch kein Programm ist (" + rest.filter((r) => !quellen.includes(r)).join(", ") + ")");
for (const r of rest.filter((x) => !quellen.includes(x))) await page.evaluate((f) => window.__vc.call("projekt_set", { programAdd: f }), r);
await page.evaluate(() => window.__vc.runCommand("nav:code")); await w(300); await page.evaluate(() => window.__vc.runCommand("projekt_einstellungen")); await w(500);
ok((await page.locator("[data-pj=startdatei-hinweis]").count()) === 0, "Hinweis verschwindet, wenn alle Quelldateien Programme sind");
ok(await page.locator("[data-pj-feld=main]").getAttribute("data-wert") === "w2.asm", "Auswahl zeigt w2.asm als Start-Programm");

// 7) Befehlspalette: Befehle sind da und wirken auf die gewählte Datei
const ids = await page.evaluate(() => window.__vc.ui.commands.map((c) => c.id));
ok(ids.includes("als_programm") && ids.includes("als_start_programm"), "Befehle als_programm und als_start_programm in der Befehlstabelle");
writeFileSync(join(proj, "x3.asm"), "rts\n"); await neuLesen();
await page.evaluate(() => window.__vc.runCommand("nav:code")); await w(300);
await page.evaluate(() => { window.__vc.ui.selected = "x3.asm"; void window.__vc.runCommand("als_programm"); }); await w(700);
ok((await info()).sources.some((q) => q.file === "x3.asm") && (await info()).mainEffective === "w2.asm", "Befehl „Als Programm aufnehmen“ nimmt die gewählte Datei auf");
await page.evaluate(() => { void window.__vc.runCommand("als_start_programm"); }); await w(700);
ok((await info()).mainEffective === "x3.asm", "Befehl „Als Start-Programm“ setzt sie");
await page.evaluate(() => { window.__vc.ui.selected = "lib.inc"; void window.__vc.runCommand("als_programm"); }); await w(500);
ok(/kein Programm/.test(await page.locator(".toasts").innerText()) && !(await info()).sources.some((q) => q.file === "lib.inc"), "Befehl bei einer Include-Datei: Meldung, keine Änderung");
const pf = JSON.parse(readFileSync(join(proj, (await info()).file), "utf8"));
ok(pf.main === "x3.asm", "Projektdatei auf der Platte: main = x3.asm");

// 8) Englisch
await page.evaluate(async () => { await window.__vc.setLanguage("en"); }); await w(300);
writeFileSync(join(proj, "y4.asm"), "rts\n"); await neuLesen();
await rechtsklick("y4.asm"); e = await eintraege();
ok(e.includes("Add as program") && e.includes("Set as start program"), "Englisch: " + e.join(" | "));
await page.keyboard.press("Escape");
await rechtsklick("x3.asm"); e = await eintraege();
ok(e.includes("Is the start program"), "Englisch: gesperrter Eintrag: " + e.join(" | "));
await page.keyboard.press("Escape");
await page.evaluate(() => window.__vc.runCommand("projekt_einstellungen")); await w(500);
ok(/Add as program/.test(await page.locator("[data-pj=startdatei-hinweis]").innerText()), "Englischer Hinweis: " + (await page.locator("[data-pj=startdatei-hinweis]").innerText()));
await page.evaluate(async () => { await window.__vc.setLanguage("de"); });

console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close(); process.exit(fails.length ? 1 : 0);
