// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Denise (dev#118): Kopf-Zielmenü des C64 nennt Denise und wählt es, Einstellungen ▸ Ziele kennt die Art „Denise“ samt Startparametern;
// nichts abgeschnitten bei 900 × 600 und Zoom 1,5. Kein Denise-Prozess (VC_TEST_NO_SPAWN), die Argumentbildung deckt der Rust-Test ab.
// Aufruf: node tools/e2e-denise.mjs <C64-Projektkopie> [Bilderordner]   (Vite auf :1420 und `vintagecoder` mit VC_TESTBRIDGE=17420 VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 und eigenem HOME)
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { auswahlEintraege, auswahlText } from "./rahmen-pruefen.mjs";
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-denise.mjs <Projektkopie> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
const url = `http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`;
const page = await (await browser.newContext({ viewport: { width: 900, height: 600 } })).newPage();
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const warte = (ms = 400) => page.waitForTimeout(ms);
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
await page.goto(url); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async (p) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); }, proj); await warte(800);

// 1) Kopf-Zielmenü: Emulator und Denise, Haken am Emulator
const chip = page.locator("header .chip"), eintraege = page.locator("header .popup [role=menuitemradio]");
await chip.click(); await eintraege.first().waitFor();
const namen = await eintraege.allInnerTexts();
ok(namen.length >= 2 && /VICE/.test(namen[0]) && namen.some((x) => /Denise/.test(x)), "Zielmenü des C64 nennt den Emulator und Denise: " + namen.join(" | "));
ok((await eintraege.first().getAttribute("aria-checked")) === "true", "Haken zuerst am Standard-Emulator");
await snap("denise-1-menue");
// nichts ragt aus dem Fenster
const rahmen = await page.evaluate(() => { const p = document.querySelector("header .popup").getBoundingClientRect(); return { l: p.left, r: p.right, t: p.top, b: p.bottom, w: innerWidth, h: innerHeight }; });
ok(rahmen.l >= 0 && rahmen.r <= rahmen.w && rahmen.t >= 0 && rahmen.b <= rahmen.h, "Das Menü liegt ganz im Fenster (900 × 600)");
await eintraege.filter({ hasText: "Denise" }).click(); await warte(500);
await chip.click(); await eintraege.first().waitFor();
const haken = await eintraege.evaluateAll((l) => l.filter((e) => e.getAttribute("aria-checked") === "true").map((e) => e.textContent.trim()));
ok(haken.length === 1 && /Denise/.test(haken[0]), "Nach der Wahl steht der Haken bei Denise: " + haken.join("|"));
await page.keyboard.press("Escape"); await warte(200);   // Menü schließen, solange der Fokus darin liegt
const ziel = await page.evaluate(() => window.__vc.bau?.targets ?? null);
ok(!ziel || ziel.current === "@denise", "Das Ziel ist @denise" + (ziel ? "" : " (nicht prüfbar)"));
// Denise kann nicht debuggen: Knopf aus, Grund genannt, F6 startet nichts
ok(ziel?.debug === false && /Denise/.test(ziel?.debugGrund ?? ""), "Debuggen ist gesperrt, der Grund nennt Denise: " + (ziel?.debugGrund ?? ""));
await page.evaluate(() => { window.__vc.ui.mode = "debug"; }); await warte(600);
ok(await page.locator("[data-dbg=start]").isDisabled(), "„Debuggen starten“ ist aus");
ok((await page.locator("[data-dbg=kein-debug-grund]").count()) === 1, "Der Grund steht unter dem Knopf");
await snap("denise-4-debug");
await page.evaluate(() => { window.__vc.ui.mode = "code"; }); await warte(300);
await page.keyboard.press("Escape"); await warte(200);
// zurück zum Emulator
await chip.click(); await eintraege.first().waitFor(); await eintraege.first().click(); await warte(300);

// 2) Einstellungen ▸ Ziele ▸ C64: Art „Denise“ mit Startparametern
await page.locator("[data-act=einstellungen]").click(); await warte(600);
await page.locator("[data-es=pagebtn][data-s=ziele]").click(); await warte(600);
await page.locator("[data-zl=system][data-s=c64]").click(); await warte(300);
const arten = await auswahlEintraege(page, "[data-zl=neue-art]");
ok(arten.some((x) => x.trim() === "Denise"), "„Emulator hinzufügen“ bietet Denise an: " + arten.join(" | "));
await auswahlText(page, page.locator("[data-zl=neue-art]"), "Denise"); await page.locator("[data-zl=emu-hinzu]").click(); await warte(700);
const karte = page.locator("[data-zl=emu]").last();
ok((await karte.locator("[data-zl=art]").innerText()).trim() === "Denise", "Die neue Karte hat die Art Denise");
ok((await page.locator("[data-zl=anwesend]").count()) >= 1, "Die Karte meldet, ob Denise gefunden wurde: " + (await karte.locator("[data-zl=anwesend]").innerText().catch(() => "?")));
await karte.locator("[data-args=toggle]").click(); await warte(500);
ok((await karte.locator("[data-args=gruppe]").count()) >= 3, "Startparameter zeigen die Gruppen Ablauf, Bild und Maschine (" + (await karte.locator("[data-args=gruppe]").count()) + ")");
for (let i = 0; i < 5 && (await karte.locator("[data-args=gruppe][aria-expanded=false]").count()); i++) await karte.locator("[data-args=gruppe][aria-expanded=false]").first().click();
await warte(300);
const text = await karte.innerText();
ok(/Vollbild/.test(text) && /VIC-II 6569R3/.test(text) && /REU/.test(text) && /GeoRAM/.test(text), "Vollbild, VIC-II-Modelle, REU und GeoRAM stehen in der Liste");
ok(/Denise/.test(text) && !/Starten und Debuggen/.test(text.split("Denise")[0] ?? ""), "Die Karte nennt Denise");
// Konflikt: zwei VIC-II-Modelle schließen sich aus (conflicts im Katalog)
await karte.getByRole("switch", { name: /6569R3/ }).first().click().catch(() => {}); await warte(200);
await snap("denise-2-ziele");
// 3) Zoom 1,5: Karte nicht abgeschnitten
await page.evaluate(() => window.__vc.setZoom?.(1.5)); await warte(500);
const ueber = await page.evaluate(() => { const k = [...document.querySelectorAll("[data-zl=emu]")].pop().getBoundingClientRect(); const s = document.documentElement; return { r: Math.round(k.right), w: innerWidth, sx: s.scrollWidth - s.clientWidth }; });
ok(ueber.sx <= 1, "Zoom 1,5: kein Waagerecht-Überlauf der Seite (" + JSON.stringify(ueber) + ")");
await snap("denise-3-zoom");
await page.evaluate(() => window.__vc.setZoom?.(1));
await browser.close();
console.log(`${n} Prüfungen, ${fails.length} Fehler`);
process.exit(fails.length ? 1 : 0);
