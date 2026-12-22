// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Medien-Editoren im eigenen Fenster (dev#116, E2): Playwright (WebKit) gegen die Prüfbrücke. Das Hauptfenster ist eine Seite, jedes
// Editorfenster eine weitere (`fenster.html?fenster=fenster-<art>`); der Kern prüft Rechte und führt sein Fensterbuch wie im Programm.
// Aufruf über tools/e2e-editorfenster.sh. Mit VC_E2E_NEUSTART=1 ein zweiter Lauf nach einem Neustart des Kerns (gleiches HOME).
import { webkit } from "playwright";
import { mkdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const [proj, anderes, shots] = process.argv.slice(2);
if (!anderes) { console.error("Aufruf: node tools/e2e-editorfenster.mjs <jumprun> <zweites Projekt> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const BASIS = `http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}`, BR = process.env.VC_E2E_BRIDGE ?? 17420;
const browser = await webkit.launch();
const kontext = await browser.newContext({ viewport: { width: 1440, height: 900 } });
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
const beobachten = (p, wo) => p.on("pageerror", (e) => { fails.push("Seitenfehler " + wo + " " + e.message); console.log("Seitenfehler", wo, e.message); });
const warte = (p, ms = 500) => p.waitForTimeout(ms);
const snap = async (p, name) => { if (shots) await p.screenshot({ path: join(shots, name + ".png") }); };

const haupt = await kontext.newPage(); beobachten(haupt, "Hauptfenster");
await haupt.goto(`${BASIS}/?bridge=${BR}`); await haupt.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await haupt.evaluate(async (p) => { await window.__vc.setLanguage("de"); window.__vc.setTheme("dark"); window.__vc.setZoom(1); await window.__vc.openProject(p); }, proj); await warte(haupt, 1200);
const befehl = (id) => haupt.evaluate((i) => window.__vc.runCommand(i), id);
const kern = (cmd, args) => haupt.evaluate(([c, a]) => window.__vc.call(c, a), [cmd, args]);
const oeffne = (rel) => haupt.evaluate((r) => window.__vc.openFile(r), rel);
const liste = async () => (await kern("fenster_liste")).map((x) => x.art);
const meldungen = (p) => p.locator(".toast, [data-testid=toast]").allInnerTexts();
// Eine Meldung verschwindet nach 4,5 s echter Zeit (VC_E2E_SLOW streckt nur waitForTimeout): deshalb in echter Zeit auf sie warten, nicht fest.
const bisMeldung = async (p, re, ms = 4000) => { const t0 = Date.now(); let s = ""; while (Date.now() - t0 < ms) { s = (await meldungen(p)).join(" | ").replace(/\s+/g, " "); if (re.test(s)) return s; await new Promise((r) => setTimeout(r, 50)); } return s; };
const meldungenLeeren = (p) => p.evaluate(() => { window.__vc.ui.toasts = []; });

async function fenster(art) {
  const p = await kontext.newPage(); beobachten(p, art);
  await p.setViewportSize({ width: 1040, height: 720 });
  await p.goto(`${BASIS}/fenster.html?bridge=${BR}&fenster=fenster-${art}`);
  await p.locator("[data-testid=editor-fenster][data-bereit=true]").waitFor({ timeout: 15000 }); await warte(p, 700);
  return p;
}
const ueberlauf = (p) => p.evaluate(() => {
  const W = document.documentElement.getBoundingClientRect().width, H = document.documentElement.getBoundingClientRect().height, out = [];
  for (const el of document.querySelectorAll("[data-rahmen=kopf] button, [data-rahmen=leiste] button, [data-rahmen=fuss], [data-rahmen=ins-haupt]")) {
    const r = el.getBoundingClientRect(); if (!r.width || !r.height || !el.checkVisibility({ visibilityProperty: true })) continue;
    // was eine Leiste ganz wegschneidet (es steht im Menü „Weitere Aktionen“), ist nicht sichtbar
    let weg = false; for (let q = el.parentElement; q; q = q.parentElement) { if (getComputedStyle(q).overflowX === "visible") continue; const c = q.getBoundingClientRect(); if (r.left >= c.right - 1 || r.right <= c.left + 1) { weg = true; break; } }
    if (weg) continue;
    if (r.left < -0.5 || r.right > W + 0.5 || r.top < -0.5 || r.bottom > H + 0.5) out.push("außerhalb " + el.outerHTML.slice(0, 160) + " " + JSON.stringify([r.left, r.top, r.right, r.bottom, W, H].map(Math.round)));
    if (el.matches("button") && el.scrollWidth > el.clientWidth + 1) out.push("abgeschnitten " + el.textContent.trim());
  }
  if (document.documentElement.scrollWidth > document.documentElement.clientWidth + 1) out.push("Seite rollt quer");
  return out;
});
const geloest = (art) => haupt.locator(`[data-testid=geloest][data-art=${art}]`);
/** das Hauptfenster in üblicher und kleinster Größe, mit Zoom 1 und 1,5: nichts abgeschnitten, Bild ablegen */
async function hauptGroessen(name) {
  for (const [w, h, z] of [[1440, 900, 1], [900, 600, 1], [900, 600, 1.5]]) {
    await haupt.setViewportSize({ width: w, height: h }); await haupt.evaluate((x) => window.__vc.setZoom(x), z); await warte(haupt, 700);
    const u = await ueberlauf(haupt);
    u.push(...(await haupt.evaluate(() => { const k = document.querySelector("[data-testid=geloest]"); if (!k) return []; const out = []; for (const b of k.querySelectorAll("button, p, h2, h3")) { const r = b.getBoundingClientRect(); if (r.right > innerWidth + 0.5 || r.left < -0.5 || r.bottom > innerHeight + 0.5 || b.scrollWidth > b.clientWidth + 1) out.push("Kasten: " + b.textContent.trim().slice(0, 40)); } return out; })));
    ok(u.length === 0, `Hauptfenster ${name} ${w} × ${h}, Zoom ${z}: nichts abgeschnitten ${u.join(", ")}`);
    await snap(haupt, `haupt-${name}-${w}-${z}`);
  }
  await haupt.setViewportSize({ width: 1440, height: 900 }); await haupt.evaluate(() => window.__vc.setZoom(1)); await warte(haupt, 500);
}
const schmutzig = async (p) => (await p.locator("[data-rahmen=dirty]").count()) === 1;
/** im Fenster etwas ändern: ein Punkt auf die Zeichenfläche */
async function male(p, x = 1, y = 1) {
  if (!(await p.locator("canvas[data-cw]").count())) { await snap(p, "fehler-ohne-flaeche"); console.log("ohne Zeichenfläche:", (await p.locator("body").innerText()).replace(/\s+/g, " ").slice(0, 600)); }
  const g = await p.evaluate(() => { const c = document.querySelector("canvas[data-cw]"); const r = c.getBoundingClientRect(); return { l: r.left + +c.dataset.ox, t: r.top + +c.dataset.oy, cw: +c.dataset.cw, ch: +c.dataset.ch }; });
  await p.mouse.click(g.l + (x + 0.5) * g.cw, g.t + (y + 0.5) * g.ch); await warte(p, 500);
}

if (process.env.VC_E2E_NEUSTART) {
  await warte(haupt, 1000);
  ok((await liste()).includes("sprites"), "Nach dem Neustart öffnet das Projekt sein Sprite-Fenster wieder");
  const p = await fenster("sprites");
  ok(/hero_over/.test(await p.locator("[data-rahmen=kopf]").innerText()), "… mit derselben Datei: " + (await p.locator("[data-rahmen=kopf]").innerText()).replace(/\s+/g, " "));
  ok((await geloest("sprites").count()) <= 1, "Hauptfenster zeigt höchstens den Gelöst-Kasten");
  console.log(`\n${n} Prüfungen, ${fails.length} Fehler`); await browser.close(); process.exit(fails.length ? 1 : 0);
}

// 1) Sprite: herauslösen in zwei Schritten
await oeffne("graphics/hero_base.vcsprite"); await warte(haupt, 900);
ok((await haupt.locator("[data-rahmen=herausloesen]").count()) === 1, "Kopfzeile des Sprite-Editors hat den Knopf „In eigenem Fenster öffnen“");
await hauptGroessen("kopfzeile");
await haupt.locator("[data-rahmen=herausloesen]").click(); await warte(haupt, 600);
ok((await geloest("sprites").count()) === 0, "Solange das Fenster nicht bereit ist, bleibt der Editor im Hauptfenster");
let f = await fenster("sprites"); await warte(haupt, 600);
ok((await geloest("sprites").count()) === 1, "Nach „bereit“ steht im Hauptfenster der Gelöst-Kasten");
ok(await haupt.evaluate(() => window.__vc.sp.view === null && window.__vc.sp.docId === null), "Das Hauptfenster hält die Datei nicht mehr");
ok((await f.locator("canvas[data-cw]").count()) === 1 && /hero_base/.test(await f.locator("[data-rahmen=kopf]").innerText()), "Das Fenster zeigt dieselbe Datei");
ok((await f.locator("[data-rahmen=herausloesen]").count()) === 0 && (await f.locator("[data-rahmen=ins-haupt]").count()) === 1, "Im Fenster: nur „Ins Hauptfenster“");
ok((await f.locator("[data-area=seitenleiste]").count()) === 0, "Kein Projektbaum im Fenster");
await snap(haupt, "1-geloest"); await snap(f, "2-sprites");
await hauptGroessen("geloest");
for (const [w, h, z] of [[1040, 720, 1], [640, 480, 1], [640, 480, 1.5]]) {
  await haupt.evaluate((x) => window.__vc.setZoom(x), z); await f.setViewportSize({ width: w, height: h }); await warte(f, 600);
  const u = await ueberlauf(f); ok(u.length === 0, `sprites ${w} × ${h}, Zoom ${z}: nichts abgeschnitten ${u.join(", ")}`);
  await snap(f, `5-sprites-${w}-${z}`);
}
await haupt.evaluate(() => window.__vc.setZoom(1)); await f.setViewportSize({ width: 1040, height: 720 }); await warte(f, 600);

// 2) Ändern, Rückgängig, Sperren, Rückfrage beim Beenden
await male(f); ok(await schmutzig(f), "Ein Punkt im Fenster: ungespeichert");
await f.keyboard.press("Meta+KeyZ"); await f.keyboard.press("Control+KeyZ"); await warte(f, 600);
ok(!(await schmutzig(f)), "Rückgängig wirkt im Fenster");
await male(f);
ok((await kern("fenster_dokumente", { eigene: [] })).length === 1, "Der Kern kennt eine ungespeicherte Datei im Fenster");
await haupt.evaluate(() => { void window.__vc.runCommand("beenden"); }); await warte(haupt, 900);
const frage = await haupt.locator("dialog[open]").innerText().catch(() => "");
ok(/hero_base/.test(frage) && /Sprite-Editor/.test(frage), "Beenden fragt und nennt Datei und Fenster: " + frage.replace(/\s+/g, " ").slice(0, 120));
await snap(haupt, "3-beenden");
await haupt.keyboard.press("Escape"); await warte(haupt, 500);
ok((await liste()).includes("sprites"), "Abbrechen lässt das Fenster stehen");
const vorher = statSync(join(proj, "graphics/hero_base.vcsprite")).mtimeMs;
await befehl("alle_speichern"); await warte(haupt, 900); await warte(f, 500);
ok(statSync(join(proj, "graphics/hero_base.vcsprite")).mtimeMs > vorher && !(await schmutzig(f)), "„Alle speichern“ im Hauptfenster speichert die Datei des Fensters");

// 3) Klick im Baum öffnet im Fenster; Schließen des Fensters verliert nichts
await oeffne("graphics/hero_over.vcsprite"); await warte(f, 900);
ok(/hero_over/.test(await f.locator("[data-rahmen=kopf]").innerText()), "Eine Sprite-Datei aus dem Hauptfenster öffnet im Sprite-Fenster");
ok((await geloest("sprites").count()) === 1, "… das Hauptfenster zeigt weiter den Kasten");
await male(f, 2, 2);
await kern("fenster_schliessen", { art: "sprites" }); await warte(haupt, 900); await f.close();
ok(await haupt.evaluate(() => window.__vc.sp.view?.dirty === true && /hero_over/.test(window.__vc.sp.view.rel)), "Fenster geschlossen: die ungespeicherte Datei ist im Hauptfenster");
await befehl("rueckgaengig"); await warte(haupt, 600);
ok(await haupt.evaluate(() => window.__vc.sp.view?.dirty === false), "… samt Rückgängig-Verlauf");

// 4) Zurück über den Knopf; Projektwechsel
await befehl("fenster_herausloesen"); f = await fenster("sprites"); await warte(haupt, 500);
await f.locator("[data-rahmen=ins-haupt]").click(); await warte(haupt, 900); await f.close();
ok((await geloest("sprites").count()) === 0 && (await haupt.locator("canvas[data-cw]").count()) === 1, "„Ins Hauptfenster“ bringt den Editor zurück");

// 5) Jede Art: herauslösen, ansehen, zurückholen
const disk = await kern("disk_new", { format: "D64", name: "PRUEF", id: "01" });
await kern("disk_apply", { docId: disk.docId, op: { kind: "save_as", path: join(proj, "pruef.d64") } }); await kern("disk_close", { docId: disk.docId });
await haupt.evaluate(async () => { const m = window.__vc; const t = await m.call("tree_reload"); m.ui.project.tree = t.tree; });
const ARTEN = [["zeichensatz", "graphics/chars.vcchar"], ["kacheln", "graphics/hg.vctiles"], ["karten", "graphics/levels.vcscreen"], ["bildschirm", "graphics/title.vcscreen"], ["palette", "graphics/pal65.vcpal"], ["tracker", "music/tune.vcsong"], ["disk", "pruef.d64"]];
for (const [art, rel] of ARTEN) {
  await oeffne(rel); await warte(haupt, 1000);
  const knopf = haupt.locator("[data-rahmen=herausloesen]");
  ok((await knopf.count()) === 1, `${art}: Knopf in der Kopfzeile`);
  if (!(await knopf.count())) continue;
  await knopf.click(); await warte(haupt, 500);
  const p = await fenster(art); await warte(haupt, 700);
  ok((await geloest(art).count()) === 1, `${art}: Gelöst-Kasten im Hauptfenster`);
  ok((await p.locator("[data-rahmen=kopf]").count()) === 1, `${art}: das Fenster zeigt den Editor mit Datei`);
  ok((await meldungen(p)).length === 0, `${art}: keine Meldung im Fenster ${(await meldungen(p)).join(" | ")}`);
  await snap(p, `4-${art}`);
  for (const [w, h, z] of [[1040, 720, 1], [640, 480, 1], [640, 480, 1.5]]) {
    await haupt.evaluate((x) => window.__vc.setZoom(x), z); await p.setViewportSize({ width: w, height: h }); await warte(p, 600);
    const u = await ueberlauf(p); ok(u.length === 0, `${art} ${w} × ${h}, Zoom ${z}: nichts abgeschnitten ${u.join(", ")}`);
    await snap(p, `5-${art}-${w}-${z}`);
  }
  await haupt.evaluate(() => window.__vc.setZoom(1)); await p.setViewportSize({ width: 1040, height: 720 }); await warte(p, 400);
  await p.locator("[data-rahmen=ins-haupt]").click();
  const t0 = Date.now(); let zurueck = false;
  while (!zurueck && Date.now() - t0 < 10000) { await warte(haupt, 200); zurueck = (await geloest(art).count()) === 0 && (await haupt.locator("[data-rahmen=kopf]").count()) === 1; }
  await warte(haupt, 500); await p.close();
  ok(zurueck, `${art}: wieder im Hauptfenster (${Date.now() - t0} ms)`);
  if (!zurueck) { await snap(haupt, `fehler-zurueck-${art}`); console.log("Hauptfenster:", (await haupt.locator("body").innerText()).replace(/\s+/g, " ").slice(0, 700), await liste()); }
}

// 5b) Disk-Editor im eigenen Fenster: Dateien aus dem Projektbaum auf den Gelöst-Kasten ziehen (echte Mausfolge)
await oeffne("pruef.d64"); await warte(haupt, 900);
await haupt.locator("[data-rahmen=herausloesen]").click(); await warte(haupt, 500);
const dw = await fenster("disk"); await warte(haupt, 700);
ok((await geloest("disk").locator("[data-geloest=ablegen]").count()) === 1, "Kasten des Disk-Editors nennt das Ziehen aus dem Projektbaum");
await hauptGroessen("geloest-disk");
let letzte = "";
async function ziehe(rel, re = /./) {
  await meldungenLeeren(haupt);
  const zeile = haupt.locator(`[data-area=seitenleiste] [role=treeitem][data-rel="${rel}"]`); await zeile.scrollIntoViewIfNeeded();
  const von = await zeile.boundingBox(), nach = await geloest("disk").boundingBox();
  await haupt.mouse.move(von.x + 30, von.y + von.height / 2); await haupt.mouse.down();
  await haupt.mouse.move(nach.x + nach.width / 2, nach.y + 40, { steps: 8 }); await warte(haupt, 200);
  const rahmen = await geloest("disk").evaluate((e) => e.classList.contains("zieh"));
  await haupt.mouse.up(); letzte = await bisMeldung(haupt, re); await warte(haupt, 900); await warte(dw, 500);
  return rahmen;
}
const meldung = async () => letzte;
ok(await ziehe("jumprun.asm", /hinzugefügt/), "Beim Ziehen darüber trägt der Kasten den Rahmen");
ok(/pruef\.d64: .*jumprun.*hinzugefügt.*noch nicht gespeichert/i.test(await meldung()), "Das Hauptfenster meldet, was hinzugefügt wurde: " + await meldung());
ok((await schmutzig(dw)) && /jumprun/i.test(await dw.locator("body").innerText()), "Die Datei steht auf der Diskette im Disk-Fenster, ungespeichert");
await snap(haupt, "7-abgelegt-haupt"); await snap(dw, "7-abgelegt-fenster");
ok(await haupt.evaluate(() => window.__vc.dk.view === null), "Das Hauptfenster hält weiter keine Diskette");
await ziehe("pruef.d64", /wird im Disk-Fenster geöffnet/);
ok(/wird im Disk-Fenster geöffnet/.test(await meldung()), "Ein Abbild wird im Disk-Fenster geöffnet: " + await meldung());
const askd = dw.locator("dialog[open]");
if (await askd.count()) { await askd.getByRole("button", { name: "Verwerfen" }).click(); await warte(dw, 700); }
// die Diskette im Disk-Fenster schließen (ein sauberes Dokument steht nicht unter den ungespeicherten)
await kern("disk_close", { docId: (await kern("fenster_bereit", { art: "disk" })).doc }); await warte(haupt, 500);
await ziehe("jumprun.asm", /Diskette/);
ok(/Diskette/.test(await meldung()) && !/hinzugefügt \(noch/.test(letzte), "Ohne offene Diskette sagt das Hauptfenster, warum nichts passiert: " + await meldung());
await geloest("disk").locator("[data-geloest=zurueck]").click(); await warte(haupt, 1200); await dw.close();
ok((await geloest("disk").count()) === 0, "Disk-Editor wieder im Hauptfenster");

// 6) Alle speichern: aus Editorfenster, Hilfefenster und Hauptfenster – Code-Reiter, Editoren im Hauptfenster und alle Editorfenster
const DATEIEN = ["jumprun.asm", "graphics/chars.vcchar", "graphics/hero_base.vcsprite", "graphics/hg.vctiles"];
const zeiten = () => DATEIEN.map((r) => statSync(join(proj, r)).mtimeMs);
const offeneDateien = async () => (await kern("fenster_dokumente", { eigene: [] })).length;
await oeffne("graphics/hero_base.vcsprite"); await warte(haupt, 900);
await befehl("fenster_herausloesen"); const sw = await fenster("sprites"); await warte(haupt, 700);
await oeffne("graphics/hg.vctiles"); await warte(haupt, 900);
await befehl("fenster_herausloesen"); const kw = await fenster("kacheln"); await warte(haupt, 700);
const hilfe = await kontext.newPage(); beobachten(hilfe, "Hilfe");
await befehl("hilfe_reiter"); await warte(haupt, 900);
await haupt.locator("[data-hp=herausloesen]").click(); await warte(haupt, 500);
await hilfe.goto(`${BASIS}/fenster.html?bridge=${BR}&fenster=fenster-hilfe`); await hilfe.locator("[data-testid=hilfe-fenster][data-bereit=true]").waitFor({ timeout: 15000 });
const codeOeffnen = async () => { await haupt.locator("nav[aria-label] button", { hasText: "Code" }).first().click(); await warte(haupt, 300); await oeffne("jumprun.asm"); await warte(haupt, 900); };
let zug = 0;
/** ändern, bis der Punkt da ist: ein Klick auf eine schon so gefärbte Stelle ändert nichts */
async function maleNeu(p, dirty) { for (let i = 0; i < 24 && !(await dirty()); i++, zug++) await male(p, zug % 4, (zug * 3) % 8); }
/** im Kachel-Fenster: ein Zeichen wählen und in eine Zelle des Tiles setzen */
async function setzeZelle(p) {
  await p.locator("[data-kc=kachel][data-i='1']").click(); await warte(p, 200);
  for (let i = 0; i < 12 && !(await schmutzig(p)); i++, zug++) {
    await p.locator(`[data-kc=zeichen][data-c='${(zug % 5) + 1}']`).click(); await warte(p, 150);
    await p.locator(`[data-kc=zelle][data-k='${zug % 4}']`).click(); await warte(p, 500);
  }
}
async function allesAendern() {
  await maleNeu(sw, () => schmutzig(sw)); await setzeZelle(kw);
  await oeffne("graphics/chars.vcchar"); await warte(haupt, 900); await maleNeu(haupt, () => haupt.evaluate(() => window.__vc.sp.view?.dirty === true));
  await codeOeffnen(); await haupt.locator(".cm-content").first().click(); await haupt.keyboard.type(" "); await warte(haupt, 500);
  const lage = { sprites: await schmutzig(sw), kacheln: await schmutzig(kw), ...(await haupt.evaluate(() => ({ zeichensatz: window.__vc.sp.view?.dirty === true, code: window.__vc.ed.tabs.some((x) => x.dirty) }))) };
  if (!Object.values(lage).every(Boolean)) { await snap(haupt, "fehler-unveraendert"); console.log("Hauptfenster:", JSON.stringify(await haupt.evaluate(() => { const v = window.__vc.sp.view; return v && { rel: v.rel, dirty: v.dirty, tool: v.tool, color: v.color, extra: window.__vc.ui.extra, mode: window.__vc.ui.mode }; })), (await meldungen(haupt)).join(" | ")); }
  ok(Object.values(lage).every(Boolean), "Vier Dateien sind ungespeichert (zwei Fenster, Editor und Code im Hauptfenster) " + JSON.stringify(lage));
}
async function allesGespeichert(vorher, wo) {
  await warte(haupt, 1500); await warte(sw, 600);
  const nachher = zeiten(), alt = DATEIEN.filter((_, i) => nachher[i] <= vorher[i]);
  ok(alt.length === 0, `„Alle speichern“ ${wo}: alle Dateien geschrieben ${alt.join(", ")}`);
  ok((await offeneDateien()) === 0 && !(await schmutzig(sw)) && !(await schmutzig(kw)) && (await haupt.evaluate(() => window.__vc.sp.view?.dirty === false && !window.__vc.ed.tabs.some((x) => x.dirty))), `… ${wo}: nirgends mehr ein Punkt`);
}
for (const [wo, los] of [["per Kürzel aus dem Sprite-Fenster", () => sw.keyboard.press(`${process.platform === "darwin" ? "Meta" : "Control"}+Alt+KeyS`)], ["per Kürzel aus dem Kachel-Fenster", () => kw.keyboard.press(`${process.platform === "darwin" ? "Meta" : "Control"}+Alt+KeyS`)], ["per Kürzel aus dem Hilfefenster", () => hilfe.keyboard.press(`${process.platform === "darwin" ? "Meta" : "Control"}+Alt+KeyS`)], ["per Befehl im Hauptfenster", () => befehl("alle_speichern")], ["per Kürzel im Hauptfenster", () => haupt.keyboard.press(`${process.platform === "darwin" ? "Meta" : "Control"}+Alt+KeyS`)]]) {
  await allesAendern(); const vorher = zeiten(); await warte(haupt, 300); await los(); await allesGespeichert(vorher, wo);
}

// 7) Export aus dem Editorfenster: der Dialog steht im Fenster, die Quelltexte liegen im Hauptfenster
await codeOeffnen();
await sw.locator("[data-act=export]").click(); await warte(sw, 900);
ok((await sw.locator("dialog[open]").count()) === 1 && (await haupt.locator("dialog[open]").count()) === 0, "Export-Dialog im Sprite-Fenster, nicht im Hauptfenster");
ok((await sw.locator("dialog[open] [data-ex=copy]").isEnabled()), "… mit den Quelltext-Reitern des Hauptfensters");
for (const [w, h, z] of [[1040, 720, 1], [640, 480, 1], [640, 480, 1.5]]) {
  await haupt.evaluate((x) => window.__vc.setZoom(x), z); await sw.setViewportSize({ width: w, height: h }); await warte(sw, 600);
  const u = await sw.evaluate(() => { const d = document.querySelector("dialog[open]"), W = innerWidth, H = innerHeight, r = d.getBoundingClientRect(), out = [];
    if (r.left < -0.5 || r.right > W + 0.5 || r.top < -0.5 || r.bottom > H + 0.5) out.push(`Dialog außerhalb ${Math.round(r.width)}×${Math.round(r.height)}`);
    for (const b of d.querySelectorAll("button")) { const q = b.getBoundingClientRect(); if (!q.width) continue; if (q.right > r.right + 0.5 || q.left < r.left - 0.5) out.push("Knopf außerhalb " + b.textContent.trim()); if (b.scrollWidth > b.clientWidth + 1) out.push("abgeschnitten " + b.textContent.trim()); }
    const c = d.querySelector("[data-ex=copy]").getBoundingClientRect(); if (c.bottom > H + 0.5) out.push("Fußzeile unter dem Rand");
    return out; });
  ok(u.length === 0, `Export-Dialog ${w} × ${h}, Zoom ${z}: ganz sichtbar ${u.join(", ")}`);
  await snap(sw, `6-export-${w}-${z}`);
}
await haupt.evaluate(() => window.__vc.setZoom(1)); await sw.setViewportSize({ width: 1040, height: 720 }); await warte(sw, 500);
await sw.locator("dialog[open] [data-ex=save]").click(); await warte(sw, 900);
ok(/hero_base/.test(await sw.locator("[data-ex=meldung]").innerText().catch(() => "")), "Export „ins Projekt speichern“ aus dem Fenster");
await sw.locator("dialog[open] [data-ex=copy]").click(); await warte(haupt, 1200); await warte(sw, 600);
ok((await sw.locator("dialog[open]").count()) === 0 && (await haupt.evaluate(() => window.__vc.ed.tabs.some((x) => x.rel === "jumprun.asm" && x.dirty))), "„In Quelltext kopieren“ schreibt in den Reiter des Hauptfensters und schließt den Dialog");
await befehl("alle_speichern"); await warte(haupt, 900);
await kern("fenster_schliessen", { art: "kacheln" }); await kern("fenster_schliessen", { art: "sprites" }); await kern("fenster_schliessen", { art: "hilfe" }); await warte(haupt, 900); await sw.close(); await kw.close(); await hilfe.close();

// 8) Projektwechsel: jedes Projekt merkt sich seine Fenster
await oeffne("graphics/hero_base.vcsprite"); await warte(haupt, 900);
await befehl("fenster_herausloesen"); f = await fenster("sprites"); await warte(haupt, 500);
await oeffne("graphics/hg.vctiles"); await warte(haupt, 700);
await befehl("fenster_herausloesen"); let g = await fenster("kacheln"); await warte(haupt, 700);
await haupt.evaluate((p) => window.__vc.openProject(p), anderes); await warte(haupt, 1800);
ok((await liste()).filter((a) => a !== "hilfe").length === 0, "Projektwechsel schließt die unveränderten Fenster: " + (await liste()).join()); await f.close(); await g.close();
await haupt.evaluate((p) => window.__vc.openProject(p), proj); await warte(haupt, 1800);
ok((await liste()).includes("sprites") && (await liste()).includes("kacheln"), "Zurück im ersten Projekt sind beide Fenster wieder da: " + (await liste()).join());
f = await fenster("sprites"); g = await fenster("kacheln"); await warte(haupt, 700);
ok(/hero_base/.test(await f.locator("[data-rahmen=kopf]").innerText()) && /hg/.test(await g.locator("[data-rahmen=kopf]").innerText()), "… mit ihren Dateien");
await g.locator("[data-rahmen=ins-haupt]").click(); await warte(haupt, 900); await g.close();
await oeffne("graphics/hero_over.vcsprite"); await warte(f, 900);
ok((await kern("fenster_gemerkt")).some((x) => x.art === "sprites" && /hero_over/.test(x.datei ?? "")) && !(await kern("fenster_gemerkt")).some((x) => x.art === "kacheln"), "Gemerkt: Sprite-Fenster mit Datei; das selbst zurückgeholte Fenster nicht mehr");

console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close();
process.exit(fails.length ? 1 : 0);
