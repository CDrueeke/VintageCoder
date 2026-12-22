// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest: Doppelklick auf `#include <…>` öffnet die Systembibliothek schreibgeschützt; das Kontextmenü kopiert sie ins Projekt und stellt die Zeile um (DESIGN.md §11.9).
// Aufruf: node tools/e2e-syslib.mjs <Projektkopie (wird verändert!)> [Bilderordner]   (Vite und Prüfbrücke wie bei e2e-lsp)
import { webkit } from "playwright";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
const [proj] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-syslib.mjs <Projektkopie>"); process.exit(2); }
const browser = await webkit.launch();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
const page = await (await browser.newContext({ viewport: { width: 1280, height: 800 } })).newPage();
page.on("pageerror", (e) => fails.push("Seitenfehler " + e.message));
await page.addInitScript(() => { try { localStorage.setItem("ed-hilfe", "sofort"); } catch { /* weiter */ } });   // Befehlshilfe sofort (Standard: mit Alt)
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`);
await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async ([p]) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); await window.__vc.openFile("hello.asm"); }, [proj]);
await page.waitForSelector(".cm-content"); await page.waitForTimeout(800);
const zeile = page.locator(".cm-line", { hasText: "#include <mega65/gs4502.asm>" }).first();
const box = async () => { const b = await zeile.boundingBox(); return { x: b.x + 90, y: b.y + b.height / 2 }; };
// Hover auf #include wie bei .include
const p0 = await box(); await page.mouse.move(p0.x - 78, p0.y - 1); await page.mouse.move(p0.x - 76, p0.y);
await page.waitForSelector(".cm-tooltip .vc-card", { timeout: 6000 }).catch(() => {});
await page.mouse.move(p0.x - 78, p0.y - 1); await page.mouse.move(p0.x - 76, p0.y);
const karte = await page.locator(".cm-tooltip .vc-card").first().innerText().catch(() => "");
ok(/#include/.test(karte) && /<c64\/vic2\.asm>/.test(karte), "Hover auf #include nennt #include und die Schreibweise mit <…> (" + karte.slice(0, 40).replace(/\n/g, " ") + ")");
await page.mouse.move(p0.x, p0.y + 120);
// Doppelklick auf den Pfad
await page.mouse.dblclick(p0.x, p0.y); await page.waitForTimeout(1200);
ok(await page.locator("[data-testid=system-leiste]").isVisible().catch(() => false), "Doppelklick öffnet die Systembibliothek (Hinweiszeile da)");
ok((await page.locator("[data-sys=kopieren]").count()) === 1, "Hinweiszeile hat den Knopf „Ins Projekt kopieren“");
// zurück zu hello.asm, Kontextmenü auf dem Pfad
await page.evaluate(() => window.__vc.openFile("hello.asm")); await page.waitForTimeout(800);
const p1 = await box(); await page.mouse.click(p1.x, p1.y, { button: "right" }); await page.waitForTimeout(400);
const eintrag = page.getByRole("menuitem", { name: "Systembibliothek ins Projekt kopieren" });
ok(await eintrag.isVisible().catch(() => false), "Kontextmenü bietet „Systembibliothek ins Projekt kopieren“");
await eintrag.click(); await page.waitForTimeout(1200);
ok(existsSync(join(proj, "lib/mega65/gs4502.asm")), "Kopie liegt unter lib/mega65/gs4502.asm im Projekt");
const text = await page.evaluate(() => document.querySelector(".cm-content").innerText);
ok(text.includes('.include "lib/mega65/gs4502.asm"') && !text.includes("#include <mega65/gs4502.asm>"), "Include-Zeile heißt jetzt .include und zeigt auf die Kopie");
ok(readFileSync(join(proj, "lib/mega65/gs4502.asm"), "utf8").length > 100, "Kopie hat Inhalt");
await page.keyboard.press("Control+z"); await page.waitForTimeout(300);
await browser.close();
console.log(`${n} Prüfungen, ${fails.length} Fehler`);
process.exit(fails.length ? 1 : 0);
