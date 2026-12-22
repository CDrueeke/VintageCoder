// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Wortkarten im BASIC-Editor: Maus über einem Befehl zeigt Schreibweise, Beschreibung, Beispiel und Dialekte; je Datei ein anderer Dialekt (#dialect), #longnames, Englisch.
// Aufruf: node tools/e2e-basichover.mjs <Projektkopie examples/c64/hello_basic> [Bilderordner]
import { webkit } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-basichover.mjs <Projekt> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1280, height: 820 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const snap = async (name) => { if (!shots) return; for (const th of ["light", "dark"]) { await page.evaluate((x) => window.__vc.setTheme(x), th); await page.waitForTimeout(250); await page.screenshot({ path: join(shots, `${name}-${th === "light" ? "hell" : "dunkel"}.png`) }); } await page.evaluate((x) => window.__vc.setTheme(x), "light"); };
await page.addInitScript(() => { try { localStorage.setItem("ed-hilfe", "sofort"); } catch { /* weiter */ } });   // Befehlshilfe sofort: Standard ist „Mit Alt / Option“ (siehe e2e-befehlshilfe)
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? process.env.VC_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? process.env.VC_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async () => { await window.__vc.setLanguage("de"); }); await page.waitForTimeout(300);
await page.evaluate(async (p) => { await window.__vc.openProject(p); }, proj); await page.waitForTimeout(600);

const open = async (name, text) => {
  writeFileSync(join(proj, name), text);
  await page.evaluate(async (f) => { window.__vc.ui.extra = null; const t = await window.__vc.call("tree_reload"); window.__vc.ui.project.tree = t.tree; await window.__vc.openFile(f); }, name);
  await page.waitForSelector(".cm-editor .cm-content"); await page.waitForTimeout(700);
};
const where = (sub, off, lineHas) => page.evaluate(([sub, off, lineHas]) => {
  for (const line of document.querySelectorAll(".cm-content .cm-line")) {
    if (!line.textContent.includes(lineHas)) continue;
    let i = line.textContent.indexOf(sub); if (i < 0) continue; i += off;
    const w = document.createTreeWalker(line, NodeFilter.SHOW_TEXT); let t;
    while ((t = w.nextNode())) { if (i < t.textContent.length) { const r = document.createRange(); r.setStart(t, i); r.setEnd(t, i + 1); const b = r.getBoundingClientRect(); return { x: b.x + b.width / 2, y: b.y + b.height / 2 }; } i -= t.textContent.length; }
  }
  return null;
}, [sub, off, lineHas]);
// Trifft eine Aktualisierung des Editors (Diagnosen) den Mauszeiger, verwirft er die Karte: dann neu ansetzen
const hover = async (sub, off, lineHas, versuche = 3) => {
  for (let v = 0; v < versuche; v++) {
    await page.mouse.move(5, 5); await page.waitForTimeout(400);
    const pt = await where(sub, off, lineHas); if (!pt) return "(Stelle nicht gefunden)";
    await page.mouse.move(pt.x - 1, pt.y); await page.mouse.move(pt.x, pt.y);
    await page.waitForSelector(".cm-tooltip .vc-card", { timeout: 2500 }).catch(() => {});
    const c = (await page.locator(".cm-tooltip .vc-card").first().innerText({ timeout: 500 }).catch(() => "")).replace(/\n/g, " ");
    if (c) return c;
  }
  return "";
};
const card = async (sub, off, lineHas, re, was) => { const c = await hover(sub, off, lineHas); if (!c && shots) await page.screenshot({ path: join(shots, `fehler-${n}.png`) }); ok(re.every((r) => r.test(c)), `${was}: ${c.slice(0, 160)}`); };
const none = async (sub, off, lineHas, was) => { const c = await hover(sub, off, lineHas, 1); ok(c === "", `${was}: ${c.slice(0, 80)}`); };

await open("v2.bas", '10 fori=1to3:print "poke"\n20 nexti\n30 do\n40 rem poke 1,2\n');
await card("print", 1, "print", [/PRINT/, /BASIC V2/, /Dialekte:/], "BASIC V2, mehrzeilig, PRINT");
ok((await page.locator(".cm-tooltip .vc-card pre code").count()) === 1, "Beispiel steht als Codeblock in der Karte");
await snap("hover-1-v2");
await card("fori", 1, "fori", [/FOR/], "geklebtes FOR");
await card("do", 0, "30 do", [/Gibt es in BASIC V2 nicht/, /BASIC 3\.5/], "Wort eines anderen Dialekts");
await none("poke", 1, "print", "in der Zeichenkette keine Karte");
await none("poke", 1, "rem", "im Kommentar keine Karte");

// Karte bleibt ganz im Editor, auch wenn über der Zeile kein Platz ist (Zeile 3 klappt nach unten)
await open("oben.bas", "poke 53280,0\npoke 53281,6\nfor zaehler = 1 to 10\nprint zaehler\nnext\n");
for (const [wort, zeile] of [["poke", "53280"], ["poke", "53281"], ["for", "for zaehler"], ["print", "print"]]) {
  await hover(wort, 1, zeile);
  const lage = await page.evaluate(() => { const k = document.querySelector(".cm-tooltip-hover")?.getBoundingClientRect(); const e = document.querySelector(".cm-scroller").getBoundingClientRect(); const c = document.querySelector(".cm-tooltip-hover .vc-card"); if (!k || !c) return null; const r = c.getBoundingClientRect(); return { k: [Math.round(k.top), Math.round(k.bottom)], c: [Math.round(r.top), Math.round(r.bottom)], e: [Math.round(e.top), Math.round(e.bottom)], voll: c.scrollHeight, hoch: c.clientHeight }; });
  ok(lage && lage.k[0] >= lage.e[0] - 1 && lage.k[1] <= lage.e[1] + 1 && lage.c[1] <= lage.k[1] + 1, `Karte ganz im Editor (${zeile}): ${JSON.stringify(lage)}`);
  if (zeile === "for zaehler") await snap("hover-0-oben");
}

// Sehr niedriges Fenster: passt die Karte weder oben noch unten, wird sie niedriger und rollt
await page.setViewportSize({ width: 1280, height: 330 }); await page.waitForTimeout(400);
await hover("for", 1, "for zaehler");
const eng = await page.evaluate(() => { const k = document.querySelector(".cm-tooltip-hover")?.getBoundingClientRect(); const e = document.querySelector(".cm-scroller").getBoundingClientRect(); const c = document.querySelector(".cm-tooltip-hover .vc-card"); if (!k || !c) return null; return { k: [Math.round(k.top), Math.round(k.bottom)], c: [Math.round(c.getBoundingClientRect().top), Math.round(c.getBoundingClientRect().bottom)], e: [Math.round(e.top), Math.round(e.bottom)], voll: c.scrollHeight, hoch: c.clientHeight }; });
ok(eng && eng.k[0] >= eng.e[0] - 1 && eng.k[1] <= eng.e[1] + 1 && eng.c[1] <= eng.k[1] + 1, `Karte im niedrigen Editor: ${JSON.stringify(eng)}`);
await page.setViewportSize({ width: 1280, height: 820 }); await page.waitForTimeout(400);

await open("lang.bas", '#longnames\nscore = 1\nprint score\n');
await none("score", 2, "print score", "langer Name ohne Karte (kein OR)");
await card("print", 1, "print score", [/PRINT/], "#longnames, PRINT");

await open("b35.bas", '#dialect basic35\ngraphic 1,1\n');
await card("graphic", 2, "graphic", [/GRAPHIC/, /BASIC 3\.5/], "BASIC 3.5");
await open("b7.bas", '#dialect basic7\nmovspr 1,100,100\n');
await card("movspr", 2, "movspr", [/MOVSPR/, /BASIC 7/], "BASIC 7.0");
await open("b65.bas", '#dialect basic65\nscreen 320,200,2\n');
await card("screen", 2, "screen", [/SCREEN/, /BASIC 65/], "BASIC 65");
await open("atari.bas", '#dialect atari_basic\n10 graphics 8\n20 pr. "a"\n');
await card("graphics", 2, "graphics", [/GRAPHICS/, /Atari/], "Atari BASIC");
await card("pr.", 0, "pr.", [/PRINT/], "Atari-Abkürzung PR.");
await open("turbo.bas", '#dialect turbo_basic_xl\ndpoke 88,0\n*f +\n');
await card("dpoke", 1, "dpoke", [/DPOKE/, /Turbo/], "Turbo BASIC XL");
await card("*f", 0, "*f", [/\*F/], "Turbo-Zeichenbefehl *F");
await snap("hover-2-turbo");

await page.evaluate(async () => { await window.__vc.setLanguage("en"); }); await page.waitForTimeout(400);
await card("dpoke", 1, "dpoke", [/DPOKE/, /Dialects:/], "Englisch");
await snap("hover-3-englisch");
console.log(`${n} Prüfungen, ${fails.length} Fehler`);
await browser.close();
process.exit(fails.length ? 1 : 0);
