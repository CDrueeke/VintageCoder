// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest: Syntaxfarben frei wählbar (dev#115): Seite, Farbwahl, Wirkung im Editor, Kontrastwarnung, Hoher Kontrast gesperrt, Zurücksetzen, enge Fenster.
// Aufruf: node tools/e2e-syntaxfarben.mjs <Projektkopie> [Bilderordner]   (Vite und Prüfbrücke wie bei e2e-kasten)
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-syntaxfarben.mjs <Projektkopie> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
const page = await (await browser.newContext({ viewport: { width: 1280, height: 800 } })).newPage();
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const url = `http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`;
const warte = (ms = 400) => page.waitForTimeout(ms);
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
const tokVar = (r) => page.evaluate((x) => document.documentElement.style.getPropertyValue(`--tok-${x}`), r);
const gespeichert = () => page.evaluate(() => window.__vc.call("settings_get").then((r) => r.settings.syntax_colors ?? null));
await page.goto(url);
await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async ([p]) => { await window.__vc.setLanguage("de"); window.__vc.setTheme("dark"); await window.__vc.openProject(p); await window.__vc.openFile("hello.asm"); }, [proj]);
await warte(1000);
await page.evaluate(() => window.__vc.runCommand("einstellungen")); await warte(600);
await page.locator("[data-es=pagebtn][data-s=syntaxfarben]").click(); await warte(400);
ok(await page.locator("[data-es=page-syntaxfarben]").isVisible(), "Seite „Syntaxfarben“ öffnet");
const seiten = await page.locator("[data-es=pagebtn]").evaluateAll((l) => l.map((x) => x.getAttribute("data-s")));
ok(seiten.indexOf("syntaxfarben") === seiten.indexOf("editor") + 1 && seiten.indexOf("toolchain") === seiten.indexOf("syntaxfarben") + 1, `Seite steht zwischen Editor und Toolchain (${seiten.join(",")})`);
ok((await page.locator("[data-es=sf-rolle]").count()) === 11, "elf Rollen stehen in der Liste");
await snap("sf-seite");

// Farbe ändern: Hex, Übernehmen
const feld = page.locator("[data-es=sf-feld][data-r=comment]");
await feld.click(); await page.waitForSelector("[data-testid=farbwahl]");
await page.locator("[data-testid=farbwahl-hex]").fill("#ff0000"); await page.locator("[data-testid=farbwahl-hex]").press("Enter"); await warte(200);
ok((await tokVar("comment")) === "#ff0000", "Vorschau setzt --tok-comment sofort");
await snap("sf-farbwahl");
await page.locator("[data-testid=farbwahl-ok]").click(); await warte(600);
ok((await tokVar("comment")) === "#ff0000", "nach Übernehmen gilt die Farbe");
let sc = await gespeichert();
ok(sc?.dark?.comment === "#ff0000" && !sc?.light, `in der Einstellungsdatei: ${JSON.stringify(sc)}`);
ok(await page.locator("[data-es=sf-rolle][data-r=comment] [data-es=sf-geaendert]").isVisible(), "Marke „geändert“ an der Zeile");

// Esc nimmt die Vorschau zurück
await feld.click(); await page.waitForSelector("[data-testid=farbwahl]");
await page.locator("[data-testid=farbwahl-hex]").fill("#00ff00"); await page.locator("[data-testid=farbwahl-hex]").press("Enter"); await warte(150);
ok((await tokVar("comment")) === "#00ff00", "Vorschau läuft mit");
await page.keyboard.press("Escape"); await warte(300);
ok((await tokVar("comment")) === "#ff0000" && !(await page.locator("[data-testid=farbwahl]").count()), "Esc schließt und nimmt die Vorschau zurück");

// Kontrastwarnung und Vorschlag
await feld.click(); await page.waitForSelector("[data-testid=farbwahl]");
await page.locator("[data-testid=farbwahl-hex]").fill("#1a1c22"); await page.locator("[data-testid=farbwahl-hex]").press("Enter"); await warte(200);
const kt = await page.locator("[data-testid=farbwahl-kontrast]").innerText();
ok(kt.includes("⚠") && /\d,\d/.test(kt), `Kontrastwarnung mit Zeichen, Zahl und Text: „${kt}“`);
ok(await page.locator("[data-testid=farbwahl-vorschlag]").isVisible(), "Vorschlagsknopf wird angeboten");
await page.locator("[data-testid=farbwahl-vorschlag]").click(); await warte(200);
const kt2 = await page.locator("[data-testid=farbwahl-kontrast]").innerText();
ok(kt2.includes("✓"), `nach dem Vorschlag ist der Kontrast gut: „${kt2}“`);
await page.locator("[data-testid=farbwahl-hex]").fill("#1a1c22"); await page.locator("[data-testid=farbwahl-hex]").press("Enter"); await page.locator("[data-testid=farbwahl-ok]").click(); await warte(500);
ok((await tokVar("comment")) === "#1a1c22", "schlechter Kontrast bleibt erlaubt (keine Sperre)");
ok((await page.locator("[data-es=sf-rolle][data-r=comment] [data-es=sf-kontrast]").innerText()).includes("⚠"), "die Zeile zeigt ⚠ mit Zahl");
// Zurücksetzen einer Rolle
await page.locator("[data-es=sf-rolle][data-r=comment] [data-es=sf-zurueck]").click(); await warte(500);
ok((await tokVar("comment")) === "" && (await gespeichert()) === null, "↺ stellt die Vorgabe wieder her (Datei ohne Farben)");

// Schema Hell getrennt, Hoher Kontrast gesperrt
await page.getByRole("radio", { name: "Hell" }).click(); await warte(300);
await page.locator("[data-es=sf-feld][data-r=string]").click(); await page.waitForSelector("[data-testid=farbwahl]");
await page.locator("[data-testid=farbwahl-hex]").fill("#0000aa"); await page.locator("[data-testid=farbwahl-hex]").press("Enter"); await page.locator("[data-testid=farbwahl-ok]").click(); await warte(500);
sc = await gespeichert();
ok(sc?.light?.string === "#0000aa" && !sc?.dark, `Hell wird getrennt gespeichert: ${JSON.stringify(sc)}`);
ok((await tokVar("string")) === "", "im dunklen Schema wirkt die helle Farbe nicht");
await page.getByRole("radio", { name: "Hoher Kontrast" }).click(); await warte(300);
ok(await page.locator("[data-es=sf-fest]").isVisible() && (await page.locator("[data-es=sf-rolle]").count()) === 0, "Hoher Kontrast: fest, keine Farbfelder, Begründung steht da");
await snap("sf-fest");
await page.getByRole("radio", { name: "Hell" }).click(); await warte(300);
await page.locator("[data-es=sf-schema-zurueck]").click(); await page.locator("[data-rf=confirm]").click(); await warte(500);
ok((await gespeichert()) === null, "„Dieses Schema zurücksetzen“ nach Rückfrage leert das Schema");
// alle
await page.locator("[data-es=sf-feld][data-r=label]").click(); await page.waitForSelector("[data-testid=farbwahl]");
await page.locator("[data-testid=farbwahl-hex]").fill("#112233"); await page.locator("[data-testid=farbwahl-hex]").press("Enter"); await page.locator("[data-testid=farbwahl-ok]").click(); await warte(400);
ok((await gespeichert()) !== null, "eine Farbe ist gesetzt");
await page.locator("[data-es=sf-alle-zurueck]").click(); await page.locator("[data-rf=confirm]").click(); await warte(500);
ok((await gespeichert()) === null, "„Alle Farben zurücksetzen“ leert alles");
// Darstellung zurücksetzen lässt Farben stehen
await page.getByRole("radio", { name: "Dunkel" }).click(); await warte(200);
await page.locator("[data-es=sf-feld][data-r=symbol]").click(); await page.waitForSelector("[data-testid=farbwahl]");
await page.locator("[data-testid=farbwahl-hex]").fill("#ffee00"); await page.locator("[data-testid=farbwahl-hex]").press("Enter"); await page.locator("[data-testid=farbwahl-ok]").click(); await warte(400);
await page.locator("[data-es=pagebtn][data-s=aussehen]").click(); await warte(200);
await page.locator("[data-es=darstellung-zurueck]").click(); await warte(500);
if (await page.locator("[data-rf=confirm]:visible").count()) await page.locator("[data-rf=confirm]:visible").click(); await warte(400);
ok((await gespeichert())?.dark?.symbol === "#ffee00", "„Darstellung zurücksetzen“ ändert die Syntaxfarben nicht");

// enge Fenster
await page.locator("[data-es=pagebtn][data-s=syntaxfarben]").click(); await warte(200);
for (const [w, h, zoom] of [[900, 600, 1], [900, 600, 1.5]]) {
  await page.setViewportSize({ width: w, height: h }); await page.evaluate((z) => window.__vc.setZoom(z), zoom); await warte(500);
  const m = await page.evaluate(() => {
    const sec = document.querySelector("[data-es=page-syntaxfarben]"); const r = sec.getBoundingClientRect();
    const zeilen = [...sec.querySelectorAll("[data-es=sf-rolle]")].map((z) => { const b = z.getBoundingClientRect(); return b.right <= r.right + 1 && z.scrollWidth <= z.clientWidth + 1; });
    return { alle: zeilen.every(Boolean), sw: sec.scrollWidth, cw: sec.clientWidth };
  });
  ok(m.alle && m.sw <= m.cw + 1, `${w}×${h}, Zoom ${zoom}: Zeilen laufen nicht über (${m.sw}/${m.cw})`);
  await snap(`sf-${w}-${zoom}`);
}
await page.evaluate(() => window.__vc.setZoom(1));
await browser.close();
console.log(`${n} Prüfungen, ${fails.length} Fehler`);
process.exit(fails.length ? 1 : 0);
