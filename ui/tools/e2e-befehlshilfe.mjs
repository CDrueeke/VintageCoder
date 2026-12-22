// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest „Befehlshilfe“ (Einstellungen › Editor): Karte beim Darüberfahren je Stufe (Mit Alt / Option, Verzögert, Sofort, Aus), Fehlerkarten immer,
// Taste bei ruhender Maus, Wechsel ohne Neuaufbau des Editors, Befehl „Hilfe zum Wort am Cursor“ unabhängig von der Stufe.
// Aufruf: node tools/e2e-befehlshilfe.mjs <Kopie von examples/c64/jumprun (wird verändert!)> [Bilderordner]   (Vite, Prüfbrücke wie bei den anderen Ablauftests)
import { webkit } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const MAC = process.platform === "darwin", MOD = MAC ? "Meta" : "Control";
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-befehlshilfe.mjs <Projektkopie> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
writeFileSync(join(proj, "probe.asm"), [".target c64", ".org $0801", "start:   lda #$00", "         sta $d020", "         ldx #8", "loop:    dex", "         bne loop", "         jmp start", ""].join("\n"));
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1400, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`);
await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async ([p]) => { await window.__vc.setLanguage("de"); window.__vc.setTheme?.("dark"); await window.__vc.openProject(p); await window.__vc.openFile("probe.asm"); await window.__vc.runCommand("nav:code"); }, [proj]);
await page.waitForSelector(".cm-content"); await page.waitForTimeout(700);
const karte = () => page.locator(".cm-tooltip .vc-card").count();
const text = () => page.locator(".cm-tooltip .vc-card").first().innerText().catch(() => "");
const mn = page.locator(".tok-mnemonic").first(); const box = await mn.boundingBox();
const auf = { x: box.x + 4, y: box.y + 4 };
const weg = async () => { await page.mouse.move(5, 5); await page.keyboard.press("Escape").catch(() => {}); await page.waitForTimeout(250); };

// Standard: Mit Alt / Option
ok(await page.evaluate(() => window.__vc.ed.befehlshilfe) === "alt", "Standard ist „Mit Alt / Option“");
await page.mouse.move(auf.x, auf.y); await page.waitForTimeout(1300);
ok(await karte() === 0, "Mit Alt: Ruhen über dem Befehl zeigt ohne Taste keine Karte");
await page.keyboard.down("Alt"); await page.waitForSelector(".cm-tooltip .vc-card", { timeout: 3000 }).catch(() => {});
ok(/LDA/i.test(await text()), "Mit Alt: Taste gedrückt, Maus ruht: die Karte erscheint ohne Mausbewegung");
await snap("befehlshilfe-karte");
await page.keyboard.up("Alt"); await page.waitForTimeout(500);
ok(await karte() === 0, "Mit Alt: Taste losgelassen, die Karte verschwindet wieder");
await weg();
await page.keyboard.down("Alt"); await page.mouse.move(auf.x + 1, auf.y); await page.waitForSelector(".cm-tooltip .vc-card", { timeout: 3000 }).catch(() => {});
ok(/LDA/i.test(await text()), "Mit Alt: Maus bewegt sich bei gedrückter Taste auf den Befehl: Karte erscheint");
await page.keyboard.up("Alt"); await weg();

// Einstellung sichtbar, mit Beschriftung je Plattform, wirkt sofort und bleibt
await page.evaluate(async () => { await window.__vc.runCommand("einstellungen"); }); await page.waitForTimeout(400);
await page.locator("[data-es=pagebtn][data-s=editor]").click(); await page.waitForTimeout(300);
const kasten = page.locator("[data-es=befehlshilfe]");
ok(await kasten.count() === 1 && await kasten.getByRole("radio").count() === 4, "Einstellungen › Editor: Kasten „Befehlshilfe“ mit vier Stufen");
ok(await kasten.getByRole("radio", { name: MAC ? "Mit Option" : "Mit Alt" }).count() === 1, `Beschriftung der Taste je Plattform („${MAC ? "Mit Option" : "Mit Alt"}“)`);
ok(await kasten.getByRole("radio", { name: MAC ? "Mit Option" : "Mit Alt" }).getAttribute("aria-checked") === "true", "Mit Alt / Option ist gewählt");
await snap("befehlshilfe-einstellung");
const zurueck = async () => { await page.evaluate(async () => { await window.__vc.runCommand("nav:code"); }); await page.waitForSelector(".cm-content"); await page.waitForTimeout(400); };
const waehle = async (name) => { await page.evaluate(async () => { await window.__vc.runCommand("einstellungen"); }); await page.waitForTimeout(300); await page.locator("[data-es=pagebtn][data-s=editor]").click(); await kasten.getByRole("radio", { name }).click(); await page.waitForTimeout(150); await zurueck(); await page.mouse.move(5, 5); };

// Sofort
await waehle("Sofort");
ok(await page.evaluate(() => localStorage.getItem("ed-hilfe")) === "sofort", "Sofort: Wahl bleibt gemerkt");
await page.mouse.move(auf.x, auf.y); await page.waitForSelector(".cm-tooltip .vc-card", { timeout: 3000 }).catch(() => {});
ok(/LDA/i.test(await text()), "Sofort: Karte erscheint beim Darüberfahren ohne Taste");
await weg();

// Verzögert: nicht nach 350 ms, aber nach etwa 800 ms
await waehle("Verzögert");
await page.mouse.move(auf.x, auf.y); await new Promise((r) => setTimeout(r, 550));   // echte Zeit: VC_E2E_SLOW streckt waitForTimeout, die Verzögerung der Karte (rund 800 ms) aber nicht
ok(await karte() === 0, "Verzögert: nach 550 ms noch keine Karte");
await page.waitForSelector(".cm-tooltip .vc-card", { timeout: 3000 }).catch(() => {});
ok(/LDA/i.test(await text()), "Verzögert: nach längerer Ruhe erscheint die Karte");
await weg();

// Aus: keine Karte, auch nicht mit Taste
await waehle("Aus");
await page.keyboard.down("Alt"); await page.mouse.move(auf.x, auf.y); await page.waitForTimeout(1300);
ok(await karte() === 0, "Aus: keine Karte beim Darüberfahren, auch nicht mit Alt / Option");
await page.keyboard.up("Alt"); await weg();

// Befehl „Hilfe zum Wort am Cursor“: unabhängig von der Stufe (hier Aus), Cursor im Wort
await page.mouse.click(auf.x, auf.y); await page.mouse.move(5, 5); await page.waitForTimeout(300);
ok(await karte() === 0, "Aus: Klick in den Befehl öffnet keine Karte");
await page.evaluate(async () => { await window.__vc.runCommand("hilfe_am_cursor"); }); await page.waitForSelector(".cm-tooltip .vc-card", { timeout: 4000 }).catch(() => {});
{ const tx = await text(); ok(/LDA/i.test(tx), "Befehl „Hilfe zum Wort am Cursor“ öffnet die Karte, obwohl die Befehlshilfe aus ist" + (/LDA/i.test(tx) ? "" : " – Karte: " + tx.slice(0, 60) + " / " + await page.locator(".toasts").innerText().catch(() => ""))); }
await page.keyboard.press("Escape"); await page.waitForTimeout(250);
ok(await karte() === 0, "Esc schließt die Karte des Befehls");
await page.keyboard.press(`${MOD}+Alt+.`); await page.waitForSelector(".cm-tooltip .vc-card", { timeout: 4000 }).catch(() => {});
ok(/LDA/i.test(await text()), `Kürzel ${MAC ? "⌘⌥." : "Strg+Alt+."} öffnet die Karte am Cursor`);
await page.keyboard.press("ArrowRight"); await page.waitForTimeout(250);
ok(await karte() === 0, "Cursor bewegt: die Karte des Befehls schließt sich");
const info = await page.evaluate(() => window.__vc.ui.commands.find((c) => c.id === "hilfe_am_cursor"));
ok(!!info && info.menu === "Bearbeiten" && !!info.keysDisplay, "Befehl steht in der Befehlstabelle (Menü Bearbeiten, mit Kürzel): " + info?.keysDisplay);

// Fehlerkarte erscheint immer, unabhängig von der Stufe und ohne Taste
await page.locator(".cm-content").click(); await page.keyboard.press(MAC ? "Meta+ArrowDown" : "Control+End");
await page.keyboard.type("         lda nirgendwo");
await page.waitForSelector(".cm-lintRange-error", { timeout: 5000 }).catch(() => {});
const eb = await page.locator(".cm-lintRange-error").first().boundingBox();
await page.evaluate(() => { document.querySelector(".cm-content").__marke = 42; });   // Merker: bleibt nur stehen, wenn der Editor nicht neu gebaut wird
for (const name of ["off", "alt", "verzoegert", "sofort"]) {
  await page.evaluate((i) => window.__vc.setBefehlshilfe(i), name);   // direkt gesetzt: der Editor bleibt sichtbar (Merker, Cursor, Scrollposition)
  await page.mouse.move(eb.x + eb.width / 2, eb.y + eb.height / 2); await page.waitForSelector(".cm-tooltip .vc-diag", { timeout: 3000 }).catch(() => {});
  ok(await page.locator(".cm-tooltip .vc-diag").count() >= 1, `Stufe ${name}: die Fehlerkarte an der Wellenlinie erscheint ohne Taste`);
  if (name === "alt") await snap("befehlshilfe-fehlerkarte");
  await weg();
}
ok(await page.evaluate(() => document.querySelector(".cm-content").__marke) === 42, "Stufen gewechselt, ohne dass der Editor neu aufgebaut wurde (kein Verlust von Cursor und Scrollposition)");

console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close(); process.exit(fails.length ? 1 : 0);
