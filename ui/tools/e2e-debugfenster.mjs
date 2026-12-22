// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Debugger-Fenster (dev#116, E3c): Playwright (WebKit) gegen die Prüfbrücke des echten Kerns, die Sitzung ist die Attrappe (VC_TEST_FAKE_DEBUG=1).
// Das Hauptfenster ist eine Seite, das Debugger-Fenster eine weitere (`fenster.html?fenster=fenster-debugger`). Aufruf über tools/e2e-debugfenster.sh.
import { webkit } from "playwright";
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-debugfenster.mjs <jumprun> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const BASIS = `http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}`, BR = process.env.VC_E2E_BRIDGE ?? 17420;
const BREITE = Number(process.env.VC_E2E_BREITE ?? 900), HOEHE = Number(process.env.VC_E2E_HOEHE ?? 600), ZOOM = Number(process.env.VC_E2E_ZOOM ?? 1);
const browser = await webkit.launch();
const kontext = await browser.newContext({ viewport: { width: 1440, height: 900 } });
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
const beobachten = (p, wo) => p.on("pageerror", (e) => { fails.push("Seitenfehler " + wo + " " + e.message); console.log("Seitenfehler", wo, e.message); });
const warte = (p, ms = 500) => p.waitForTimeout(ms);
const snap = async (p, name) => { if (shots) await p.screenshot({ path: join(shots, name + ".png") }); };
const bis = async (p, f, ms = 30000) => { const ende = Date.now() + ms; for (;;) { if (await f().catch(() => false)) return true; if (Date.now() > ende) return false; await p.waitForTimeout(50); } };

const haupt = await kontext.newPage(); beobachten(haupt, "Hauptfenster");
await haupt.goto(`${BASIS}/?bridge=${BR}`); await haupt.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await haupt.evaluate(async ([p, z]) => { await window.__vc.setLanguage("de"); window.__vc.setTheme("dark"); window.__vc.setZoom(z); await window.__vc.openProject(p); }, [proj, ZOOM]); await warte(haupt, 1200);
const befehl = (id) => haupt.evaluate((i) => window.__vc.runCommand(i), id);
const kern = (cmd, args) => haupt.evaluate(([c, a]) => window.__vc.call(c, a), [cmd, args]);
const liste = async () => (await kern("fenster_liste")).map((x) => x.art);
const sitzung = () => kern("debug_state");
// der PC steht in der Kopfzeile („Angehalten bei $080D …“); das Registerfeld liegt bei kleiner Höhe in der Ablage
const pc = (p) => p.locator("[data-rahmen=masse]").innerText().then((x) => (x.match(/\$[0-9A-F]{4}/) ?? [""])[0]);
const ueberlauf = (p) => p.evaluate(() => {
  const W = document.documentElement.getBoundingClientRect().width, H = document.documentElement.getBoundingClientRect().height, out = [];
  for (const el of document.querySelectorAll("[data-rahmen=kopf] button, [data-rahmen=ins-haupt], [data-rahmen=fuss] button")) {
    const r = el.getBoundingClientRect(); if (!r.width || !r.height || !el.checkVisibility({ visibilityProperty: true })) continue;
    if (r.left < -0.5 || r.right > W + 0.5 || r.top < -0.5 || r.bottom > H + 0.5) out.push("außerhalb " + el.outerHTML.slice(0, 100));
  }
  if (document.documentElement.scrollWidth > document.documentElement.clientWidth + 1) out.push("Seite rollt quer");
  if (document.documentElement.scrollHeight > document.documentElement.clientHeight + 1) {
    // nur, was kein Vorfahre beschneidet (ein Rollbereich darf länger sein als das Fenster)
    const frei = (e) => { for (let x = e.parentElement; x && x !== document.documentElement; x = x.parentElement) { const o = getComputedStyle(x); if (o.overflowY !== "visible" || o.contain.includes("paint")) return false; } return true; };
    const k = [...document.querySelectorAll("body *")].filter((e) => e.getBoundingClientRect().bottom > H + 1 && e.checkVisibility() && frei(e)).slice(0, 3).map((e) => e.tagName + "." + e.className + "@" + Math.round(e.getBoundingClientRect().bottom));
    const doc = getComputedStyle(document.documentElement).overflowY + "/" + getComputedStyle(document.body).overflowY;
    if (k.length) out.push("Seite rollt senkrecht " + k.join(" ")); else console.log("Hinweis: scrollHeight " + document.documentElement.scrollHeight + " > " + document.documentElement.clientHeight + ", aber nichts Unbeschnittenes darunter; overflow " + doc);
  }
  return out;
});
async function fenster() {
  const p = await kontext.newPage(); beobachten(p, "Debugger-Fenster");
  await p.setViewportSize({ width: BREITE, height: HOEHE });
  await p.goto(`${BASIS}/fenster.html?bridge=${BR}&fenster=fenster-debugger`);
  await p.locator("[data-testid=debugger-fenster][data-bereit=true]").waitFor({ timeout: 15000 }); await warte(p, 700);
  return p;
}

// 1) Sitzung im Hauptfenster starten, Datei mit einem Haltepunkt öffnen
await haupt.evaluate(() => window.__vc.openFile("jumprun.asm")); await warte(haupt, 600);
await befehl("nav:debug"); await warte(haupt, 400);
await haupt.locator("[data-dbg=start]").click(); await haupt.waitForSelector("[data-dbg=register]", { timeout: 60000 }); await warte(haupt, 500);
let s = await sitzung(); ok(s.active && !s.running, "Sitzung läuft und ist angehalten (Hauptfenster)");
const pc0 = await pc(haupt);

// 2) Herauslösen: die Debug-Ansicht zieht ins Fenster, die Sitzung bleibt
await befehl("fenster_herausloesen"); await warte(haupt, 500);
ok((await liste()).includes("debugger"), "Der Kern kennt das Debugger-Fenster");
const d = await fenster(); await warte(haupt, 900);
ok(await d.locator("[data-dbg=ueber]").count() === 1 && (await pc(d)) === pc0, "Das Fenster zeigt dieselbe Sitzung (PC " + pc0 + ")");
ok(await haupt.locator("[data-testid=geloest][data-art=debugger]").count() === 1, "Hauptfenster: Gelöst-Kasten statt der Debug-Ansicht");
ok(/Angehalten|\$[0-9A-F]{4}|Debug/.test(await haupt.locator("[data-geloest=status]").innerText()), "Gelöst-Kasten nennt den Stand: " + (await haupt.locator("[data-geloest=status]").innerText()));
ok(await haupt.evaluate(() => window.__vc.dbg?.s === null || window.__vc.dbg?.s === undefined), "Das Hauptfenster fragt die Sitzung nicht mehr ab");
ok((await haupt.locator("[data-status=debug-pc]").count()) === 1, "Statuszeile zeigt weiter den Stand der Sitzung");
ok((await ueberlauf(d)).length === 0, `Fenster ${BREITE}x${HOEHE} Zoom ${ZOOM}: nichts abgeschnitten ${(await ueberlauf(d)).join("; ")}`);
ok((await d.locator("[data-rahmen=ins-haupt]").count()) === 1 && (await d.locator("[data-rahmen=herausloesen]").count()) === 0, "Fenster trägt „Ins Hauptfenster“, nicht „Herauslösen“");
await snap(d, "1-debugger-fenster"); await snap(haupt, "2-haupt-geloest");

// 3) Schritte: im Fenster, aus dem Hauptfenster (Befehl) und als Menübefehl; das Hauptfenster bleibt, wo es ist
await d.locator("[data-dbg=ueber]").click(); await bis(d, async () => (await pc(d)) !== pc0);
const pc1 = await pc(d); ok(pc1 !== pc0, "Schritt im Fenster: PC wechselt " + pc0 + " → " + pc1);
await befehl("debug_ueber"); await bis(d, async () => (await pc(d)) !== pc1);
const pc2 = await pc(d); ok(pc2 !== pc1, "Befehl im Hauptfenster (F-Taste) wirkt über das Debugger-Fenster: " + pc1 + " → " + pc2);
await kern("fenster_befehl", { id: "debug_hinein", von: "main" }); await bis(d, async () => (await pc(d)) !== pc2);
ok((await pc(d)) !== pc2, "Menübefehl „Hinein“ geht an das Debugger-Fenster");
ok(await haupt.evaluate(() => window.__vc.dbg?.s == null), "Während der Schritte fragt das Hauptfenster nicht ab");

// 4) Ausführungszeile und Haltepunkt über den Kern
const z = await kern("text_zeile_lesen"); s = await sitzung();
ok(Array.isArray(z) && z[0] === s.ort.file && z[1] === s.ort.line, "Der Kern führt die Ausführungszeile: " + JSON.stringify(z));
const datei = s.ort.file, ziel = s.ort.line + 2;
await haupt.evaluate((f) => window.__vc.openFile(f), datei); await warte(haupt, 700); await warte(d, 500);
const rand = d.locator(`[data-dbg=qzeile][data-zeile='${ziel}'] [data-dbg=qbp]`);
if (await rand.count()) {
  const hat = async () => (await sitzung()).points.some((p) => p.line?.file === datei && p.line?.line === ziel);
  await rand.click(); await bis(d, hat);
  ok(await hat(), "Haltepunkt im Debugger-Fenster erreicht die Sitzung (" + datei + ":" + ziel + ")");
  const m = await kern("text_marken_alle"); ok((m[datei]?.breakpoints ?? []).includes(ziel), "… und steht als Marke im Kern: " + JSON.stringify(m));
  ok(await haupt.evaluate(([f, l]) => window.__vc.ed.tabs.some((t) => t.rel === f) && true, [datei, ziel]), "Datei ist im Hauptfenster offen (Besitzer der Marke)");
  const imEditor = await haupt.evaluate(async ([f]) => { const m = await import("/src/lib/editor.svelte.ts"); return m.markersOf(f).breakpoints; }, [datei]);
  ok(imEditor.includes(ziel), "Der Besitzer zeigt die Marke im Editor: " + JSON.stringify(imEditor));
  await rand.click(); await bis(d, async () => !(await hat()));
  ok(!(await hat()), "Zweiter Klick löscht ihn wieder");
} else ok(false, "Quelltextzeile " + ziel + " fehlt im Fenster");

// 4b) E3-Nachbesserung: Maschine-Panel im Hauptfenster zeigt bei offenem Debugger-Fenster nur den Kurzzustand
await haupt.evaluate(() => { window.__vc.ui.panel = true; }); await befehl("nav:code"); await warte(haupt, 700);
const fern = haupt.locator("[data-mp=fern]");
ok(await bis(haupt, async () => (await fern.count()) === 1), "Maschine-Panel: Kurzzustand statt Leere (data-mp=fern)");
const fernText = (await fern.innerText()).trim();
ok(/^Angehalten bei \$[0-9A-F]{4}$/.test(fernText), "… „" + fernText + "“ nennt den PC der Sitzung");
ok(fernText.endsWith((await pc(d)).slice(1)) || (await pc(d)).includes(fernText.slice(-4)), "… und er stimmt mit dem Fenster überein (" + (await pc(d)) + ")");
ok((await haupt.locator("[data-mp=regs]").count()) === 0 && (await haupt.locator("[data-mp=fern-hinweis]").count()) === 1 && (await haupt.locator("[data-mp=fern-zeigen]").count()) === 1, "… Register bleiben im Fenster; Hinweis und „Debugger zeigen“ stehen im Panel");
ok(!/Während einer Debug-Sitzung zeigt dieses Panel/.test(await haupt.locator("[data-area=panel]").innerText()), "… der Hinweis „zeigt dieses Panel Register“ entfällt");
await snap(haupt, "4b-maschine-kurz");
await befehl("debug_weiter"); await bis(haupt, async () => /^Läuft$/.test((await fern.innerText()).trim()), 8000);
ok(/^Läuft$/.test((await fern.innerText()).trim()) || /^Angehalten/.test((await fern.innerText()).trim()), "Nach „Weiter“ steht im Panel: " + (await fern.innerText()).trim());
await befehl("debug_pause"); await bis(haupt, async () => /^Angehalten/.test((await fern.innerText()).trim()), 8000); await warte(d, 400);

// 4c) Schrittwerte gehören zur Sitzung: ein gemeinsamer Wert im Kern, den beide Fenster lesen und schreiben
const MOD = "/src/lib/debug.svelte.ts";
const werteIn = (p) => p.evaluate(async (m) => { const mod = await import(m); return JSON.stringify([mod.dq.werte, mod.dq.zugriffe]); }, MOD);
const roh = { werte: { "x.asm:3": { text: "A = $01", geaendert: true } }, zugriffe: [{ text: "lda $d020", addr: 0xd020, schreibt: false }] };
await kern("debug_werte", roh);
ok(await bis(d, async () => (await werteIn(d)).includes("x.asm:3")), "Der Kern setzt die Werte: das Debugger-Fenster liest sie");
ok(await bis(haupt, async () => (await werteIn(haupt)).includes("x.asm:3")), "… und das Hauptfenster ebenso");
// ein Fenster schreibt (so, wie ein selbst gegangener Schritt es tut), der Kern und das andere Fenster folgen
await d.evaluate(async ([m, v]) => { const mod = await import(m); mod.dq.werte = v.werte; mod.dq.zugriffe = v.zugriffe; }, [MOD, { werte: { "y.asm:9": { text: "X = $02", geaendert: true } }, zugriffe: [] }]);
await d.evaluate(async () => { const { call } = await import("/src/lib/api.ts"); const mod = await import("/src/lib/debug.svelte.ts"); await call("debug_werte", { werte: { ...mod.dq.werte }, zugriffe: mod.dq.zugriffe.map((z) => ({ ...z })) }); });
ok(await bis(haupt, async () => (await werteIn(haupt)).includes("y.asm:9") && !(await werteIn(haupt)).includes("x.asm:3")), "Was das Debugger-Fenster schreibt, gilt im Hauptfenster");
ok(JSON.stringify((await kern("debug_werte")).werte) === JSON.stringify({ "y.asm:9": { text: "X = $02", geaendert: true } }), "… und steht im Kern");
// Schritte aus beiden Fenstern: der Wert im Kern ist der gemeinsame (kein Fenster hält einen eigenen)
await d.locator("[data-dbg=ueber]").click(); await warte(d, 700);
const kernWerte = JSON.stringify((await kern("debug_werte")).werte);
ok((await werteIn(haupt)).startsWith("[" + kernWerte) && (await werteIn(d)).startsWith("[" + kernWerte), "Nach einem Schritt im Fenster sehen Kern, Haupt- und Debugger-Fenster dieselben Werte");
await befehl("debug_ueber"); await warte(d, 700);
const kernWerte2 = JSON.stringify((await kern("debug_werte")).werte);
ok((await werteIn(haupt)).startsWith("[" + kernWerte2) && (await werteIn(d)).startsWith("[" + kernWerte2), "… ebenso nach einem Schritt aus dem Hauptfenster (Befehl)");

// 4d) Haltepunkt in einer unbekannten Datei gilt nur für die Sitzung und trägt den Hinweis
const listeAuf = async () => { const a = d.locator("[data-rahmen=liste-auf]"); if ((await a.count()) && (await a.getAttribute("aria-expanded")) === "false") { await a.click(); await warte(d, 300); } };
const sitzMarken = async () => { await listeAuf(); return d.locator("[data-dbg=nur-sitzung]").count(); };
const unbekannt = "lib/core.asm";
const bekannt0 = await kern("text_marken_alle");
ok(!(unbekannt in bekannt0), unbekannt + " ist dem Kern unbekannt (keine Marken, nicht offen)");
const zeilenVon = readFileSync(join(proj, unbekannt), "utf8").split(/\r?\n/);
let gesetzt = null;
for (let i = 0; i < zeilenVon.length && !gesetzt; i++) {
  if (!/^\s+(lda|sta|ldx|ldy|jsr|rts|inc|dec|cmp|bne|beq)\b/i.test(zeilenVon[i])) continue;
  const gut = await d.evaluate(async ([f, l]) => { const { call } = await import("/src/lib/api.ts"); try { await call("debug_cmd", { kind: "bpzeile", rel: f, line: l }); return true; } catch { return false; } }, [unbekannt, i + 1]);
  if (gut) gesetzt = i + 1;
}
ok(gesetzt !== null, "Ein Haltepunkt in " + unbekannt + " (Zeile " + gesetzt + ") gelangt in die Sitzung");
if (gesetzt !== null) {
  await bis(d, async () => (await sitzung()).points.some((p) => p.line?.file === unbekannt && p.line?.line === gesetzt));
  ok(await bis(d, async () => (await sitzMarken()) >= 1), "Die Punktliste trägt „Nur in dieser Sitzung“ am Haltepunkt");
  const txt = (await d.locator("[data-dbg=nur-sitzung]").first().innerText()).trim();
  ok(txt === "Nur in dieser Sitzung", "… Wortlaut „" + txt + "“");
  ok(/nicht zum Projekt/.test(await d.locator("[data-dbg=nur-sitzung]").first().getAttribute("data-tip") ?? ""), "… mit Tooltip, der den Grund nennt");
  ok((await ueberlauf(d)).length === 0, "Mit dem Hinweis ist nichts abgeschnitten " + (await ueberlauf(d)).join("; "));
  await d.locator("[data-dbg=nur-sitzung]").first().scrollIntoViewIfNeeded(); await warte(d, 300);
  await snap(d, "4d-nur-sitzung");
  await kern("debug_cmd", { kind: "bpzeile", rel: unbekannt, line: gesetzt });   // wieder löschen (umschalten)
  await bis(d, async () => (await sitzMarken()) === 0);
  ok((await sitzMarken()) === 0 && (await kern("text_marken_alle"))[unbekannt] === undefined, "Er ist weg und hat keine Marke hinterlassen (gilt nur für die Sitzung)");
}
ok((await sitzMarken()) === 0, "Haltepunkte bekannter Dateien tragen den Hinweis nicht");

// 5) Rechte: das Fenster darf Sitzung abfragen, aber nicht starten
const frei = await d.evaluate(async () => { const { call } = await import("/src/lib/api.ts"); try { await call("debug_start", { watches: [] }); return true; } catch { return false; } });
ok(!frei, "Starten bleibt dem Hauptfenster vorbehalten (Rechte des Fensters)");

// 6) Zurück: Sitzung läuft weiter, das Hauptfenster fragt wieder ab und zeigt die Ansicht
await d.locator("[data-rahmen=ins-haupt]").click(); await bis(haupt, async () => !(await liste()).includes("debugger")); await warte(haupt, 900);
ok(!(await liste()).includes("debugger"), "Nach „Ins Hauptfenster“ ist das Fenster zu");
await haupt.waitForSelector("[data-dbg=ueber]", { timeout: 15000 });
ok((await haupt.locator("[data-testid=geloest]").count()) === 0 && (await pc(haupt)) === "$" + (await sitzung()).regs.pc.toString(16).toUpperCase().padStart(4, "0"), "Hauptfenster zeigt die Ansicht mit dem Stand der Sitzung");
ok((await sitzung()).active, "Die Sitzung lief weiter");
await snap(haupt, "3-haupt-zurueck");

// 7) Fenster schließen mit der Sitzung: sie bleibt (kein Rückfrage-Dialog), das Hauptfenster übernimmt
await befehl("nav:debug"); await warte(haupt, 300); await befehl("fenster_herausloesen"); await warte(haupt, 400); const d2 = await fenster(); await warte(haupt, 800);
await kern("fenster_zurueck", { art: "debugger", zeigen: false }); await warte(haupt, 900);
ok(!(await liste()).includes("debugger") && (await sitzung()).active, "Fenster zu: die Sitzung läuft, es gab keine Rückfrage");
await d2.close();
await befehl("starten_ende"); await bis(haupt, async () => !(await sitzung()).active);
ok(!(await sitzung()).active, "Debuggen beenden endet die Sitzung");

// 8) Sitzung endet bei offenem Debugger-Fenster: das Maschine-Panel sagt „Beendet“, die Schrittwerte gehen mit der Sitzung
await befehl("nav:debug"); await warte(haupt, 400);
await haupt.locator("[data-dbg=start]").click(); await haupt.waitForSelector("[data-dbg=register]", { timeout: 60000 }); await warte(haupt, 500);
await befehl("fenster_herausloesen"); await warte(haupt, 500); const d3 = await fenster(); await warte(haupt, 900);
await kern("debug_werte", roh); await warte(haupt, 300);
await befehl("nav:code"); await warte(haupt, 500);
ok(/^Angehalten bei \$[0-9A-F]{4}$/.test((await haupt.locator("[data-mp=fern]").innerText()).trim()), "Zweite Sitzung: das Panel zeigt den Halt");
await befehl("starten_ende"); await bis(haupt, async () => !(await sitzung()).active); await warte(haupt, 800);
ok(/^Beendet$/.test((await haupt.locator("[data-mp=fern]").innerText()).trim()), "Nach dem Ende steht im Panel: " + (await haupt.locator("[data-mp=fern]").innerText()).trim());
ok(Object.keys((await kern("debug_werte")).werte).length === 0, "Die Schrittwerte gingen mit der Sitzung");
await snap(haupt, "8-maschine-beendet");
await d3.close();

await browser.close();
console.log(`${n} Prüfungen, ${fails.length} Fehler`);
process.exit(fails.length ? 1 : 0);
