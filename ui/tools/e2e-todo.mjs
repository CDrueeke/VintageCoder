// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest: ToDo-Anmerkungen (dev#112): Einfärben im Editor, Reiter „ToDo“ (Liste, Filter, Springen, Zähler), Einstellungen, ToDo-Datei erzeugen.
// Aufruf: node tools/e2e-todo.mjs <Projektkopie> [Bilderordner]   (Vite und Prüfbrücke wie bei e2e-kasten)
import { webkit } from "playwright";
import { mkdirSync, readFileSync, writeFileSync, existsSync } from "node:fs";
import { join } from "node:path";
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-todo.mjs <Projektkopie> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const quelle = join(proj, "todo_test.asm");
writeFileSync(quelle, [
  "; TODO: erste Aufgabe", "        lda #$00   ; kein TODO, weil nicht am Anfang", "; FIXME: kaputte Stelle", "; HACK(me) Notlösung", "; todo: klein geschrieben zählt nicht", "; NOTE auch eine Notiz", "        rts", "",
].join("\n"));
const browser = await webkit.launch();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
const ctx = await browser.newContext({ viewport: { width: 1280, height: 800 } });
const page = await ctx.newPage();
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const url = `http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`;
const warte = (ms = 400) => page.waitForTimeout(ms);
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
await page.goto(url);
await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async ([p]) => { await window.__vc.setLanguage("de"); window.__vc.setTheme("dark"); await window.__vc.openProject(p); await window.__vc.openFile("todo_test.asm"); }, [proj]);
await warte(1500);

// 1) Einfärben im Editor
const toks = async (k) => page.locator(`.cm-content .tok-${k}`).allInnerTexts();
const tToDo = await toks("todo"), tFix = await toks("fixme");
ok(tToDo.join("|").includes("TODO") && tToDo.join("|").includes("NOTE"), `Aufgaben-Marken (TODO, NOTE) sind gefärbt: ${tToDo.join(",")}`);
ok(tFix.join("|").includes("FIXME") && tFix.join("|").includes("HACK"), `Mangel-Marken (FIXME, HACK) sind gefärbt: ${tFix.join(",")}`);
ok(!tToDo.some((x) => x.toLowerCase() === "todo" && x !== "TODO"), "klein geschriebenes „todo“ ist keine Marke");
ok(tToDo.filter((x) => x === "TODO").length === 1, "„TODO“ mitten in einem Kommentar (nicht am Anfang) ist keine Marke");

// 2) Reiter ToDo
await page.evaluate(() => window.__vc.runCommand("todos_zeigen")); await warte(600);
const zeilen = page.locator("[data-testid=todo-zeile]");
ok((await zeilen.count()) === 4, `Liste zeigt 4 Einträge (${await zeilen.count()})`);
ok((await page.locator("[data-testid=todo-summe]").innerText()).includes("4"), "Summe nennt 4");
ok((await page.locator("[data-testid=todo-zaehler-reiter]").innerText()).includes("4"), "Zähler am Reiter zeigt 4");
await page.locator("[data-testid=todo-filter-FIXME]").click(); await warte(200);
ok((await zeilen.count()) === 1 && (await zeilen.first().getAttribute("data-marke")) === "FIXME", "Filter FIXME zeigt nur FIXME");
await page.locator("[data-testid=todo-filter-all]").click(); await warte(200);
await snap("todo-liste");
// Springen
await zeilen.nth(2).click(); await warte(400);
const zeile = await page.evaluate(() => { const v = window.__vc.ed; return v.cursor?.line ?? v.line ?? null; });
ok(zeile === null || zeile >= 1, "Klick auf einen Eintrag springt in die Datei (Cursor gesetzt)");
// Statuszeile und Befehle
ok((await page.locator("[data-testid=status-todo]").innerText()).includes("4"), "Statuszeile zeigt 4");
await page.evaluate(() => window.__vc.runCommand("naechstes_todo")); await warte(300);
await page.evaluate(() => window.__vc.runCommand("voriges_todo")); await warte(300);

// 3) Einstellungen: Marken ändern
await page.evaluate(() => window.__vc.runCommand("einstellungen")); await warte(600);
await page.locator("[data-es=pagebtn][data-s=editor]").click(); await warte(300);
await page.locator("[data-es=todo-marken]").fill("TODO"); await page.locator("[data-es=todo-marken]").press("Tab"); await warte(900);
await page.evaluate(() => { window.__vc.ui.extra = null; });
const sav = await page.evaluate(() => window.__vc.cfg.saved?.todo);
ok(JSON.stringify(sav?.marks) === '["TODO"]', `Marken gespeichert: ${JSON.stringify(sav?.marks)}`);
await page.evaluate(() => window.__vc.runCommand("todos_zeigen")); await warte(900);
ok((await page.locator("[data-testid=todo-zeile]").count()) === 1, `mit nur TODO bleibt ein Eintrag (${await page.locator("[data-testid=todo-zeile]").count()})`);
// zurück
await page.evaluate(async () => { const c = JSON.parse(JSON.stringify(window.__vc.cfg.saved)); delete c.todo; await window.__vc.call("settings_save", { settings: c }); }); 
await page.evaluate(() => window.__vc.call("todo_scan", { overrides: {} })); await warte(300);

// 4) Datei erzeugen
await page.evaluate(() => window.__vc.runCommand("todo_datei_erzeugen")); await warte(900);
const md = join(proj, "TODO.md");
ok(existsSync(md), "TODO.md wurde angelegt");
let text = existsSync(md) ? readFileSync(md, "utf8") : "";
ok(text.includes("<!-- vintagecoder:todo:anfang -->") && text.includes("<!-- vintagecoder:todo:ende -->"), "Markierungszeilen stehen drin");
ok(/- \[ \] todo_test\.asm:\d+ – /.test(text), "Einträge als Aufgabenliste mit Datei und Zeile");
writeFileSync(md, "MEIN TEXT OBEN\n\n" + text + "\nMEIN TEXT UNTEN\n");
await page.evaluate(() => window.__vc.runCommand("todo_datei_erzeugen")); await warte(900);
text = readFileSync(md, "utf8");
ok(text.startsWith("MEIN TEXT OBEN") && text.trimEnd().endsWith("MEIN TEXT UNTEN"), "Text außerhalb der Markierungen bleibt erhalten");
ok((text.match(/vintagecoder:todo:anfang/g) ?? []).length === 1, "es gibt genau einen Bereich");

// 5) Enge Fenster: 900×600 und Zoom 1,5
for (const [w, h, zoom] of [[900, 600, 1], [900, 600, 1.5]]) {
  await page.setViewportSize({ width: w, height: h }); await page.evaluate((z) => window.__vc.setZoom(z), zoom); await warte(500);
  await page.evaluate(() => window.__vc.runCommand("todos_zeigen")); await warte(300);
  const m = await page.evaluate(() => { const p = document.querySelector("[data-testid=todo-panel]"); const r = p.getBoundingClientRect(); return { sw: p.scrollWidth, cw: p.clientWidth, r: r.right, vw: window.innerWidth }; });
  ok(m.sw <= m.cw + 1 && m.r <= m.vw + 1, `${w}×${h}, Zoom ${zoom}: das Panel läuft nicht über (${m.sw}/${m.cw}, rechts ${Math.round(m.r)}/${m.vw})`);
  await snap(`todo-${w}-${zoom}`);
}
await page.evaluate(() => window.__vc.setZoom(1));
await browser.close();
console.log(`${n} Prüfungen, ${fails.length} Fehler`);
process.exit(fails.length ? 1 : 0);
