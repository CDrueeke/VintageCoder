// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Kopfzeile: bei schmalem Fenster und hohem Zoom liegt jeder Knopf im Fenster oder ist über das „⋯“-Menü erreichbar (Messung), nichts überdeckt die Navigation.
// Aufruf: node tools/e2e-kopf.mjs <Projektkopie> [Bilderordner]   (Vite auf :1420 und `vintagecoder` mit VC_TESTBRIDGE=17420 VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 müssen laufen)
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-kopf.mjs <Projektkopie> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
const url = `http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`;
const messen = () => {
  const tb = document.querySelector(".tb"), r = tb.getBoundingClientRect(), nav = tb.querySelector("nav").getBoundingClientRect(), rechts = tb.querySelector(".tb-rechts").getBoundingClientRect();
  const knoepfe = [...tb.querySelectorAll("button")].filter((b) => b.getClientRects().length).map((b) => { const x = b.getBoundingClientRect(); return { name: b.getAttribute("aria-label") ?? b.textContent.trim(), l: Math.round(x.left), r: Math.round(x.right) }; });
  const aus = knoepfe.filter((k) => k.l < r.left - 0.5 || k.r > r.right + 0.5);
  return { stufe: tb.dataset.stufe, tbR: Math.round(r.right), scroll: tb.scrollWidth - tb.clientWidth, navR: Math.round(nav.right), rechtsL: Math.round(rechts.left), aus, namen: knoepfe.map((k) => k.name) };
};
/** Projektname im Kopf: ganz sichtbar, sinnvoll gekürzt (mindestens 96 CSS-Pixel, voller Name im Tooltip) oder ganz ausgeblendet; nie „Üb…“ */
const name = () => { const e = document.querySelector("[data-testid=kopf-name]"); return { lage: e.dataset.lage, client: e.clientWidth, voll: e.scrollWidth, tip: e.dataset.tip ?? null, text: e.textContent }; };
const nameOk = (x) => (x.lage === "ganz" ? x.voll <= x.client : x.lage === "gekuerzt" ? x.client >= 96 && x.tip === x.text : x.lage === "weg" && x.client <= 1);
const oeffnen = async (w, h) => {
  const page = await (await browser.newContext({ viewport: { width: w, height: h } })).newPage();
  page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
  await page.goto(url);
  await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
  await page.evaluate(async (p) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); }, proj); await page.waitForTimeout(800);
  return page;
};
for (const [w, h, zoom] of [[1440, 900, 1], [900, 600, 1], [900, 600, 1.25], [900, 600, 1.5], [1100, 700, 1.5], [900, 600, 1.75], [900, 600, 2]]) {
  for (const hell of [false, true]) {
    const page = await oeffnen(w, h);
    if (zoom !== 1) await page.evaluate((z) => { document.documentElement.style.setProperty("zoom", String(z)); }, zoom);
    await page.evaluate((t) => window.__vc.setTheme(t), hell ? "light" : "dark");
    await page.evaluate(() => window.__vc.runCommand("nav:grafik:sprites")); await page.waitForTimeout(600);
    const tag = `${w}x${h} Zoom ${zoom}${hell ? " hell" : ""}`;
    const m = await page.evaluate(messen);
    console.log(tag, JSON.stringify(m));
    ok(m.aus.length === 0 && m.scroll <= 0, `${tag}: kein Knopf außerhalb des Kopfes (Stufe ${m.stufe}, Überstand ${m.scroll})`);
    ok(m.rechtsL >= m.navR - 0.5, `${tag}: rechte Gruppe überdeckt die Navigation nicht (${m.navR} ≤ ${m.rechtsL})`);
    const kurz = await page.evaluate(() => window.__vc.ui.project.name);
    for (const probe of [kurz, "Übungsprojekt mit einem sehr langen Namen"]) {
      await page.evaluate((p) => { window.__vc.ui.project.name = p; }, probe); await page.waitForTimeout(400);
      const x = await page.evaluate(name);
      ok(nameOk(x), `${tag}: Projektname „${probe.slice(0, 20)}“ ${x.lage} (${x.client} von ${x.voll} px)`);
      if (x.lage === "gekuerzt" && !hell) { await page.locator("[data-testid=kopf-name]").hover(); await page.waitForTimeout(600); ok((await page.locator(".tip").first().innerText()) === probe, `${tag}: Tooltip zeigt den vollen Namen`); await page.mouse.move(0, h - 1); await page.waitForTimeout(200); }
    }
    await page.evaluate((p) => { window.__vc.ui.project.name = p; }, kurz); await page.waitForTimeout(400);
    for (const k of ["Build", "Starten", "Startziel", "Einstellungen"]) ok(m.namen.some((x) => x.startsWith(k)), `${tag}: Knopf „${k}“ sichtbar`);
    // Startziel-Menü: liegt im Fenster, Einträge nicht abgeschnitten, Esc schließt
    await page.locator(".tb-rechts .chip").click(); await page.waitForSelector(".tb .popup button");
    const zp = await page.locator(".tb .popup").boundingBox();
    ok(zp && zp.x >= -0.5 && zp.x + zp.width <= w + 1 && zp.y + zp.height <= h + 1, `${tag}: Startziel-Menü liegt im Fenster`);
    ok(await page.locator(".tb .popup button").evaluateAll((b) => b.every((x) => x.scrollWidth <= x.clientWidth)), `${tag}: Einträge des Startziel-Menüs nicht abgeschnitten`);
    if (shots && !hell) await page.screenshot({ path: join(shots, `kopf-${w}x${h}-zoom${zoom}-ziel.png`) });
    await page.keyboard.press("Escape"); await page.waitForTimeout(200);
    ok((await page.locator(".tb .popup").count()) === 0, `${tag}: Esc schließt das Startziel-Menü`);
    const mehr = page.locator(".tb-rechts button[aria-label='Weitere Funktionen']");
    const bild = `kopf-${w}x${h}-zoom${zoom}-${hell ? "hell" : "dunkel"}`;
    if (Number(m.stufe) >= 2) {
      ok(await mehr.isVisible() && !m.namen.includes("Sprache") && !m.namen.includes("Farbschema"), `${tag}: Sprache, Farbschema und Suche stehen im „⋯“-Menü`);
      if (shots) await page.screenshot({ path: join(shots, `${bild}-zu.png`) });
      await mehr.click(); await page.waitForSelector("[role=menu]");
      const radios = await page.locator("[role=menu] [role=menuitemradio]").count(), items = await page.locator("[role=menu] [role=menuitem]").count();
      const pop = await page.locator(".popup").boundingBox();
      ok(radios >= 6 && items === 1, `${tag}: Menü mit ${radios} Auswahleinträgen und 1 Befehl`);
      ok(pop && pop.x >= 0 && pop.y >= 0 && pop.y + pop.height <= h + 1, `${tag}: Menü liegt im Fenster`);
      ok((await page.locator("[role=menu] [role=group]").count()) === 2, `${tag}: Gruppen Sprache und Farbschema benannt`);
      if (shots) await page.screenshot({ path: join(shots, `${bild}-offen.png`) });
      if (!hell) {
        // Tastatur: Eintrag fokussieren, Eingabe wählt; das Menü schließt, der Fokus kehrt zum Knopf zurück
        await page.locator("[role=menu] [role=menuitemradio]", { hasText: "English" }).focus(); await page.keyboard.press("Enter"); await page.waitForTimeout(500);
        ok((await page.evaluate(() => window.__vc.ui.choice)) === "en" && (await page.locator("[role=menu]").count()) === 0, `${tag}: Sprache über das Menü gewählt`);
        ok(await page.evaluate(() => document.activeElement?.getAttribute("aria-haspopup") === "menu"), `${tag}: Fokus zurück am „⋯“-Knopf`);
        await page.evaluate(() => window.__vc.setLanguage("de")); await page.waitForTimeout(500);
        await mehr.click(); await page.waitForSelector("[role=menu]");
        await page.locator("[role=menu] [role=menuitemradio]", { hasText: "Hell" }).first().click(); await page.waitForTimeout(300);
        ok((await page.evaluate(() => window.__vc.ui.theme)) === "light", `${tag}: Farbschema über das Menü gewählt`);
        await page.evaluate(() => window.__vc.setTheme("dark"));
        await mehr.click(); await page.waitForSelector("[role=menu]");
        await page.locator("[role=menu] [role=menuitem]").click(); await page.waitForTimeout(300);
        ok(await page.evaluate(() => window.__vc.ui.palette === true), `${tag}: Suche über das Menü öffnet die Befehlspalette`);
        await page.keyboard.press("Escape"); await page.waitForTimeout(200);
      } else await page.keyboard.press("Escape");
    } else {
      ok(!(await mehr.isVisible()) && m.namen.includes("Sprache") && m.namen.includes("Farbschema") && m.namen.some((x) => x.startsWith("Befehl oder Datei")), `${tag}: genug Platz, Sprache, Farbschema und Suche stehen einzeln da`);
      if (shots) await page.screenshot({ path: join(shots, `${bild}.png`) });
    }
    if (Number(m.stufe) >= 6) {
      // Hauptnavigation als Menüknopf: nichts überdeckt den Seitenleisten-Knopf, das Menü liegt im Fenster und wechselt den Bereich per Tastatur
      const seite = await page.evaluate(() => { const b = document.querySelector(".tb-links button").getBoundingClientRect(), h = document.elementFromPoint(b.left + b.width / 2, b.top + b.height / 2); return !!h?.closest(".tb-links button"); });
      ok(seite, `${tag}: Seitenleisten-Knopf nicht verdeckt`);
      const nk = page.locator(".tb nav .kz-navmenu button[aria-haspopup=menu]");
      ok(await nk.isVisible() && (await nk.getAttribute("aria-label")).includes("Grafik, Sprites"), `${tag}: Menüknopf der Hauptnavigation nennt Bereich und Unterseite`);
      await nk.click(); await page.waitForSelector("[role=menu]");
      const pop = await page.locator(".popup").boundingBox();
      ok(pop && pop.x >= 0 && pop.x + pop.width <= w + 1 && pop.y + pop.height <= h + 1, `${tag}: Menü der Hauptnavigation im Fenster`);
      ok((await page.locator("[role=menu] [role=menuitemradio]").count()) >= 12, `${tag}: Bereiche und Unterseiten im Menü`);
      if (shots) await page.screenshot({ path: join(shots, `${bild}-nav.png`) });
      await page.locator("[role=menu] [role=menuitemradio]", { hasText: "Daten" }).focus(); await page.keyboard.press("Enter"); await page.waitForTimeout(500);
      ok((await page.evaluate(() => window.__vc.ui.mode)) === "daten", `${tag}: Bereich über das Menü gewechselt`);
      await page.evaluate(() => window.__vc.runCommand("nav:grafik:sprites")); await page.waitForTimeout(300);
    }
    // Befehlspalette per Kürzel geht in jeder Breite
    await page.evaluate(() => { window.__vc.ui.palette = false; });
    await page.keyboard.press(process.platform === "darwin" ? "Meta+K" : "Control+K"); await page.waitForTimeout(300);
    ok(await page.evaluate(() => window.__vc.ui.palette === true), `${tag}: Cmd/Strg+K öffnet die Befehlspalette`);
    await page.keyboard.press("Escape");
    await page.close();
  }
}
// Verbreitern: aus der engen Stufe zurück auf alles
{
  const page = await oeffnen(900, 600);
  await page.evaluate(() => document.documentElement.style.setProperty("zoom", "1.5")); await page.waitForTimeout(500);
  const eng = await page.evaluate(() => document.querySelector(".tb").dataset.stufe);
  await page.evaluate(() => document.documentElement.style.setProperty("zoom", "1")); await page.waitForTimeout(500);
  const weit = await page.evaluate(() => document.querySelector(".tb").dataset.stufe);
  ok(Number(eng) >= 2 && Number(weit) < Number(eng), `Zoom zurück: Stufe ${eng} → ${weit}`);
  await page.close();
}
await browser.close();
console.log(`${n} Prüfungen, ${fails.length} Fehler`);
process.exit(fails.length ? 1 : 0);
