// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest „Projekt öffnen zeigt eine Quelldatei“: Start-Programm, sonst zuletzt geöffnete Datei, sonst erste Quelldatei im Baum; Playwright (WebKit) gegen die Prüfbrücke des echten Kerns.
// Aufruf: node tools/e2e-startdatei.mjs <Projektkopie mit Start-Programm (wird verändert!)> <Ordner ohne Start (wird verändert!)> <leerer Ordner ohne Quelle (wird verändert!)>
import { webkit } from "playwright";
import { mkdirSync, unlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [mit, ohne, leer] = process.argv.slice(2);
if (!mit || !ohne || !leer) { console.error("Aufruf: node tools/e2e-startdatei.mjs <Projekt mit Start> <Ordner ohne Start> <Ordner ohne Quelle>"); process.exit(2); }
for (const d of [ohne, leer]) mkdirSync(d, { recursive: true });
writeFileSync(join(ohne, "q.vcprj"), '{"project":{"name":"Q"}}'); for (const f of ["x.asm", "y.asm", "z.asm"]) writeFileSync(join(ohne, f), ".target c64\n.org $0801\nstart: rts\n");
writeFileSync(join(leer, "r.vcprj"), '{"project":{"name":"R"}}'); writeFileSync(join(leer, "notiz.txt"), "nur Text\n");
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const start = async () => { await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready); await page.evaluate(async () => { await window.__vc.setLanguage("de"); }); };
const oeffne = async (p) => { await page.evaluate(async (p) => { await window.__vc.openProject(p); }, p); await page.waitForTimeout(1200); };
const zustand = () => page.evaluate(() => ({ aktiv: window.__vc.ed.active, tabs: window.__vc.ed.tabs.map((x) => x.rel), mode: window.__vc.ui.mode }));

await start();
// 1) Start-Programm
await oeffne(mit); let z = await zustand();
ok(z.aktiv === "jumprun.asm" && z.tabs.length === 1 && z.mode === "code", "Projekt mit Start-Programm: jumprun.asm ist offen und aktiv, Code ist sichtbar: " + JSON.stringify(z));
// 2) anderes Start-Programm; die Datei, die zuletzt offen war, zählt nicht
await page.evaluate(async () => { await window.__vc.openFile("hal_c64.asm"); }); await page.waitForTimeout(900);
await page.evaluate(async () => { await window.__vc.call("projekt_set", { programAdd: "hal_c64.asm", main: "hal_c64.asm" }); });
await start(); await oeffne(mit); z = await zustand();
ok(z.aktiv === "hal_c64.asm" && z.tabs.length === 1, "Neues Start-Programm hal_c64.asm wird geöffnet: " + JSON.stringify(z));
// 3) ohne Start, ohne gemerkte Datei: erste Quelldatei im Baum
await oeffne(ohne); z = await zustand();
ok(z.aktiv === "x.asm" && z.tabs.length === 1, "Ohne Start und ohne gemerkte Datei: erste Quelldatei im Baum (x.asm): " + JSON.stringify(z));
// 4) zuletzt geöffnete Datei
for (const r of ["y.asm", "z.asm"]) await page.evaluate(async (r) => { await window.__vc.openFile(r); }, r);
await page.waitForTimeout(900);
await start(); await oeffne(ohne); z = await zustand();
ok(z.aktiv === "z.asm" && z.tabs.length === 1, "Ohne Start: die zuletzt geöffnete Datei (z.asm) wird geöffnet: " + JSON.stringify(z));
// 5) gemerkte Datei existiert nicht mehr: weiter mit der ersten Quelldatei
unlinkSync(join(ohne, "z.asm"));
await start(); await oeffne(ohne); z = await zustand();
ok(z.aktiv !== null && z.aktiv !== "z.asm" && z.tabs.length === 1, "Gemerkte Datei fehlt: eine andere Quelldatei wird geöffnet: " + JSON.stringify(z));
// 6) keine Quelldatei: bleibt leer
await oeffne(leer); z = await zustand();
ok(z.aktiv === null && z.tabs.length === 0 && z.mode === "code", "Ohne Quelldatei bleibt der Code leer: " + JSON.stringify(z));
console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close();
process.exit(fails.length ? 1 : 0);
