// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest dev#123: Umbenennen und Verschieben geöffneter, unveränderter Mediendateien (Sprite, Tileset, Bildschirm, Palette, Song) im Projektbaum.
// Das Dokument muss seiner Datei folgen (Ansicht und Speicherziel), ohne dass die Ansicht wechselt; Speichern legt keine Datei unter dem alten Namen an.
// Auch ein Sprite im eigenen Fenster (dev#116) folgt. Aufruf über tools/e2e-umzug.sh: node tools/e2e-umzug.mjs <jumprun-Kopie>
import { webkit } from "playwright";
import { existsSync } from "node:fs";
import { join } from "node:path";

if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const [proj] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-umzug.mjs <Projektordner>"); process.exit(2); }
const BASIS = `http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}`, BR = process.env.VC_E2E_BRIDGE ?? 17420;
const browser = await webkit.launch();
const kontext = await browser.newContext({ viewport: { width: 1440, height: 900 } });
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
const haupt = await kontext.newPage();
haupt.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const warte = (p, ms = 500) => p.waitForTimeout(ms);
await haupt.goto(`${BASIS}/?bridge=${BR}`); await haupt.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await haupt.evaluate(async (p) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); }, proj); await warte(haupt, 1200);
const kern = (cmd, args) => haupt.evaluate(([c, a]) => window.__vc.call(c, a), [cmd, args]);
const oeffne = (rel) => haupt.evaluate((r) => window.__vc.openFile(r), rel);
const rel = (store) => haupt.evaluate((s) => window.__vc[s].view?.rel ?? null, store);
/** Bis zu 6 s warten, bis die Ansicht des Speichers den erwarteten Pfad trägt (das Ereignis des Kerns kommt asynchron) */
const abwarten = async (store, soll) => { for (let i = 0; i < 30 && (await rel(store)) !== soll; i++) await warte(haupt, 200); };
const modus = () => haupt.evaluate(() => JSON.stringify([window.__vc.ui.mode, window.__vc.ui.sub]));
const da = (r) => existsSync(join(proj, r));
const aufmachen = [["sp", "graphics/hero_base.vcsprite"], ["kc", "graphics/hg.vctiles"], ["bs", "graphics/title.vcscreen"], ["tk", "music/tune.vcsong"], ["pal", "graphics/pal65.vcpal"]];
for (const [s, r] of aufmachen) { await oeffne(r); await warte(haupt, 600); ok((await rel(s)) === r, `${r} ist geöffnet (${s})`); }
await oeffne("graphics/hero_base.vcsprite"); await warte(haupt, 500);   // Sprites zuletzt gezeigt
const vorher = await modus();

// 1) Umbenennen
await haupt.evaluate(() => window.__vc.renameFile("graphics/hero_base.vcsprite", "graphics/held_base.vcsprite")); await abwarten("sp", "graphics/held_base.vcsprite");
ok((await rel("sp")) === "graphics/held_base.vcsprite", "Sprite: die Ansicht trägt den neuen Pfad: " + (await rel("sp")));
ok((await modus()) === vorher, "Die Ansicht wechselt nicht: " + (await modus()));
const id = await haupt.evaluate(() => window.__vc.sp.docId);
await kern("pixel_apply", { docId: id, op: { kind: "stroke", points: [[1, 1], [3, 3]] } });
await kern("pixel_apply", { docId: id, op: { kind: "save" } }); await warte(haupt, 400);
ok(da("graphics/held_base.vcsprite") && !da("graphics/hero_base.vcsprite"), "Speichern schreibt in die neue Datei und legt den alten Namen nicht neu an");

// 2) Verschieben aus dem Ordner in die Wurzel, dann Rückgängig im Baum
await haupt.evaluate(() => window.__vc.moveInto("graphics/hg.vctiles", "file", "")); await warte(haupt, 800);
ok((await rel("kc")) === "hg.vctiles", "Tileset folgt dem Verschieben: " + (await rel("kc")));
await haupt.evaluate(() => window.__vc.treeUndo()); await warte(haupt, 800);
ok((await rel("kc")) === "graphics/hg.vctiles", "Tileset folgt dem Rückgängig im Baum: " + (await rel("kc")));
await kern("pixel_apply", { docId: await haupt.evaluate(() => window.__vc.kc.docId), op: { kind: "save" } }); await warte(haupt, 300);
ok(da("graphics/hg.vctiles") && !da("hg.vctiles"), "Tileset: Speichern legt die Datei nicht im Wurzelordner an");

// 3) Ordner umbenennen: alle offenen Dateien darin folgen
await haupt.evaluate(() => window.__vc.renameDir("graphics", "grafik")); await warte(haupt, 1000);
const r = await Promise.all(["sp", "kc", "bs", "pal"].map(rel));
ok(r.every((x) => x?.startsWith("grafik/")), "Ordner umbenannt: Sprite, Tileset, Bildschirm und Palette folgen: " + r.join(", "));
ok((await rel("tk")) === "music/tune.vcsong", "Der Song in einem anderen Ordner bleibt unberührt");
await kern("pixel_apply", { docId: await haupt.evaluate(() => window.__vc.bs.docId), op: { kind: "save" } }); await warte(haupt, 300);
ok(da("grafik/title.vcscreen") && !da("graphics/title.vcscreen") && !da("graphics"), "Bildschirm: Speichern schreibt in den umbenannten Ordner, der alte entsteht nicht neu");

// 4) Song umbenennen
await haupt.evaluate(() => window.__vc.renameFile("music/tune.vcsong", "music/lied.vcsong")); await warte(haupt, 800);
ok((await rel("tk")) === "music/lied.vcsong", "Song folgt dem Umbenennen: " + (await rel("tk")));
await kern("pixel_apply", { docId: await haupt.evaluate(() => window.__vc.tk.docId), op: { kind: "save" } }); await warte(haupt, 300);
ok(da("music/lied.vcsong") && !da("music/tune.vcsong"), "Song: Speichern schreibt in die neue Datei");

// 5) Sprite im eigenen Fenster
await oeffne("grafik/held_base.vcsprite"); await warte(haupt, 600);
await haupt.evaluate(() => window.__vc.runCommand("fenster_herausloesen")); await warte(haupt, 1500);
const sw = await kontext.newPage(); sw.on("pageerror", (e) => { fails.push("Seitenfehler Fenster " + e.message); });
await sw.setViewportSize({ width: 1040, height: 720 });
await sw.goto(`${BASIS}/fenster.html?bridge=${BR}&fenster=fenster-sprites`);
await sw.locator("[data-testid=editor-fenster][data-bereit=true]").waitFor({ timeout: 15000 }); await warte(sw, 800);
ok(/held_base/.test(await sw.locator("[data-rahmen=kopf]").innerText()), "Sprite steht im eigenen Fenster: " + (await sw.locator("[data-rahmen=kopf]").innerText()).replace(/\s+/g, " "));
await haupt.evaluate(() => window.__vc.renameFile("grafik/held_base.vcsprite", "grafik/recke_base.vcsprite")); await warte(haupt, 1200);
ok(/recke_base/.test(await sw.locator("[data-rahmen=kopf]").innerText()), "Das Fenster zeigt den neuen Namen: " + (await sw.locator("[data-rahmen=kopf]").innerText()).replace(/\s+/g, " "));
await sw.close();
await kern("fenster_zurueck", { art: "sprites", zeigen: true }); await warte(haupt, 1000);
ok((await rel("sp")) === "grafik/recke_base.vcsprite", "Zurückgeholt trägt das Hauptfenster den neuen Pfad: " + (await rel("sp")));
ok(!da("grafik/held_base.vcsprite") && da("grafik/recke_base.vcsprite"), "Nur die umbenannte Datei existiert");

console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close();
process.exit(fails.length ? 1 : 0);
