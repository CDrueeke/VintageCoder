// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Rand des Code-Editors (DESIGN 6.2, Variante V1): Zeilennummer rechtsbündig am Code (Abstand höchstens ein Zeichen), Haltepunkt als Kapsel,
// Lesezeichen als Balken unter den Ziffern, Fehler (Wellenlinie), Warnung (Doppellinie) und Debug-Zeile (Pfeil rechts der Nummer) ohne reservierten Streifen links der Nummer, Faltpfeil klickbar, Codeanfang springt nie.
// Aufruf: node tools/e2e-rand.mjs <Projektkopie mit jumprun.asm (wird verändert!)> [Bilderordner]
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
const MAC = process.platform === "darwin", DOC_END = MAC ? "Meta+ArrowDown" : "Control+End", DOC_START = MAC ? "Meta+ArrowUp" : "Control+Home";
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-rand.mjs <Projektkopie> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch(); const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`);
await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async ([p]) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); await window.__vc.openFile("jumprun.asm"); }, [proj]);
await page.waitForSelector(".cm-content"); await page.waitForTimeout(1500);
const nummer = (k) => page.locator(".cm-lineNumbers .cm-gutterElement", { hasText: new RegExp("^" + k + "$") }).first();
const codeLinks = () => page.evaluate(() => document.querySelector(".cm-content").getBoundingClientRect().left);
/** Abstand letzte Ziffer der Nummer → erstes Zeichen des Codes in derselben Zeile */
const abstand = (k) => page.evaluate((k) => {
  const z = [...document.querySelectorAll(".cm-lineNumbers .cm-gutterElement")].find((e) => e.textContent.trim() === String(k)); if (!z) return null;
  const rn = document.createRange(); rn.selectNodeContents(z); const nr = rn.getBoundingClientRect();
  const line = [...document.querySelectorAll(".cm-line")].find((l) => Math.abs(l.getBoundingClientRect().top - z.getBoundingClientRect().top) < 3); if (!line) return null;
  const tw = document.createTreeWalker(line, NodeFilter.SHOW_TEXT); const t = tw.nextNode(); if (!t) return null;
  const rc = document.createRange(); rc.setStart(t, 0); rc.setEnd(t, 1); const ch = document.createRange(); ch.setStart(t, 0); ch.setEnd(t, Math.min(2, t.length));
  return { abstand: +(rc.getBoundingClientRect().left - nr.right).toFixed(1), zeichen: +(ch.getBoundingClientRect().width / Math.min(2, t.length)).toFixed(2) };
}, k);
const pseudo = (k, was, prop) => nummer(k).evaluate((e, [w, p]) => getComputedStyle(e, w)[p], [was, prop]);
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
const sichtbar = async () => (await page.locator(".cm-lineNumbers .cm-gutterElement").allInnerTexts()).map((x) => x.trim()).filter((x) => /^\d+$/.test(x)).map(Number);

const zeilen = await sichtbar(); const z0 = zeilen.find((k) => k > 3) ?? 5;
const x0 = await codeLinks();
const ab = await abstand(z0);
ok((await pseudo(z0, "", "paddingLeft")) === "4px" && (await pseudo(z0, "", "paddingRight")) === "6px", "Zeilennummer-Zelle: 4 px links, 6 px rechts der Ziffern (kein Streifen für Zeichen)");
ok(ab && ab.abstand <= 12 && ab.abstand >= 4, "Abstand Zeilennummer → Code höchstens ein Zeichen: " + ab?.abstand + " px (Zeichen " + ab?.zeichen + " px)");
ok(await page.locator(".cm-gutter-marks, .cm-gutter-lint").count() === 0, "Kein eigener Markierungsrand und keine Diagnosespalte mehr");
const ordn = await page.evaluate(() => [...document.querySelectorAll(".cm-gutters > .cm-gutter")].map((g) => g.className.replace(/\s+/g, " ").replace(/cm-gutter ?/, "")));
ok(/cm-foldGutter/.test(ordn.join()) && ordn.findIndex((c) => /foldGutter/.test(c)) < ordn.findIndex((c) => /lineNumbers/.test(c)), "Reihenfolge: Faltpfeil vor Zeilennummer (" + ordn.join(" | ") + ")");

// Haltepunkt: Klick auf die Nummer
const bp0 = await page.locator(".cm-lineNumbers .vc-bp").count();
await nummer(z0).click(); await page.waitForTimeout(200);
ok(await page.locator(".cm-lineNumbers .vc-bp").count() === bp0 + 1, "Klick auf die Nummer setzt den Haltepunkt");
const kap = await pseudo(z0, "::after", "backgroundColor"), kapD = await pseudo(z0, "::after", "display");
ok(kapD === "block" && kap !== "rgba(0, 0, 0, 0)" && /^rgb/.test(kap), "Haltepunkt ist eine gefüllte Kapsel hinter der Nummer (" + kap + ")");
ok(Math.abs((await codeLinks()) - x0) < 0.5, "Codeanfang springt beim Haltepunkt nicht");
ok((await abstand(z0)).abstand === ab.abstand, "Abstand bleibt mit Haltepunkt gleich");
await snap("rand-haltepunkt");
// Lesezeichen: Umschalt-Klick
const z1 = z0 + 1;
await page.keyboard.down("Shift"); await nummer(z1).click(); await page.keyboard.up("Shift"); await page.waitForTimeout(200);
ok(await page.locator(`.cm-lineNumbers .vc-bm`).count() >= 1 && (await nummer(z1).getAttribute("class")).includes("vc-bm"), "Umschalt-Klick setzt das Lesezeichen (Unterstrich)");
ok((await pseudo(z1, "", "backgroundImage")).includes("linear-gradient") && (await pseudo(z1, "", "backgroundSize")).includes("2px"), "Lesezeichen: 2-px-Balken unter den Ziffern");
// beides
await page.keyboard.down("Shift"); await nummer(z0).click(); await page.keyboard.up("Shift"); await page.waitForTimeout(200);
const kl = await nummer(z0).getAttribute("class");
ok(kl.includes("vc-bp") && kl.includes("vc-bm"), "Haltepunkt und Lesezeichen in einer Zeile: " + kl);
ok((await pseudo(z0, "::after", "boxShadow")).includes("0px 0px 0px 2px"), "beides: Kapsel mit Ring");
await snap("rand-beides");
// Entfernen
await nummer(z0).click(); await page.waitForTimeout(150);
await page.keyboard.down("Shift"); await nummer(z0).click(); await nummer(z1).click(); await page.keyboard.up("Shift"); await page.waitForTimeout(200);
ok(await page.locator(".cm-lineNumbers .vc-bp").count() === bp0, "Zweiter Klick entfernt den Haltepunkt");
ok(!(await nummer(z0).getAttribute("class")).includes("vc-bm"), "Zweiter Umschalt-Klick entfernt das Lesezeichen");
// Tastatur und Text
await page.evaluate((k) => { const v = document.querySelector(".cm-content").cmTile.view; v.dispatch({ selection: { anchor: v.state.doc.line(k).from } }); v.focus(); }, z0);
await page.keyboard.press("F9"); await page.waitForTimeout(250);
ok(await page.locator(".cm-lineNumbers .vc-bp").count() === bp0 + 1 && new RegExp("Haltepunkt in Zeile " + z0 + " gesetzt").test(await page.locator(".toasts").innerText()), "F9 setzt den Haltepunkt und sagt es als Text (Statusmeldung)");
await page.keyboard.press("F9"); await page.waitForTimeout(250);
ok(await page.locator(".cm-lineNumbers .vc-bp").count() === bp0, "F9 entfernt ihn wieder");
await page.evaluate(() => window.__vc.runCommand("lesezeichen_umschalten")); await page.waitForTimeout(250);
ok(new RegExp("Lesezeichen in Zeile " + z0 + " gesetzt").test(await page.locator(".toasts").innerText()), "Befehl „Lesezeichen umschalten“ meldet es als Text");
await page.evaluate(() => window.__vc.runCommand("lesezeichen_umschalten")); await page.waitForTimeout(250);

// Faltpfeil: immer sichtbar, klickbar, kein Springen des Codeanfangs
const pf = page.locator(".cm-foldGutter .vc-fold:visible").first();   // das erste Element des Rands ist der unsichtbare Platzhalter
ok(await pf.count() === 1 && await pf.isVisible(), "Faltpfeil ist sichtbar (nicht nur beim Darüberfahren)");
const fb = await pf.boundingBox(); ok(fb.width >= 16 && fb.height >= 18, "Faltpfeil mindestens 16 × 18 px: " + fb.width + " × " + fb.height);
await pf.click(); await page.waitForTimeout(300);
ok(await page.locator(".cm-foldPlaceholder").count() >= 1, "Klick auf den Faltpfeil faltet");
ok(Math.abs((await codeLinks()) - x0) < 0.5, "Codeanfang springt beim Falten nicht");
await page.evaluate(() => window.__vc.runCommand("alles_entfalten")); await page.waitForTimeout(200);

// Warnung und Fehler als Zeichen links der Nummer (getippt wie vom Anwender; die Sprachdienste melden sie dann selbst)
await page.locator(".cm-line").first().click(); await page.keyboard.press(DOC_END);
await page.keyboard.type("\n.cpu 6510 { illegals = warn }\n         lax $d020\n");
await page.waitForSelector(".cm-lineNumbers .vc-warn", { timeout: 20000 }).catch(() => {});
ok(await page.locator(".cm-lineNumbers .vc-warn").count() >= 1, "Warnung: Doppellinie unter der Nummer");
ok((await page.locator(".cm-lineNumbers .vc-warn").first().evaluate((e) => { const c = getComputedStyle(e); return c.textDecorationLine + " " + c.textDecorationStyle; })) === "underline double", "Warnung ist als Doppellinie unterstrichen (Form, nicht nur Farbe)");
await page.keyboard.type("         lda nirgendwo2");
await page.waitForSelector(".cm-lineNumbers .vc-err", { timeout: 20000 }).catch(() => {});
ok(await page.locator(".cm-lineNumbers .vc-err").count() >= 1, "Fehler: Wellenlinie unter der Nummer");
ok((await page.locator(".cm-lineNumbers .vc-err").first().evaluate((e) => { const c = getComputedStyle(e); return c.textDecorationLine + " " + c.textDecorationStyle; })) === "underline wavy", "Fehler ist als Wellenlinie unterstrichen (Form, nicht nur Farbe)");
ok(Math.abs((await codeLinks()) - x0) < 0.5, "Codeanfang springt bei Fehler und Warnung nicht");
await snap("rand-fehler");
await page.keyboard.press("Backspace", { delay: 5 }); for (let i = 0; i < 22; i++) await page.keyboard.press("Backspace");
await page.waitForFunction(() => document.querySelectorAll(".cm-lineNumbers .vc-err").length === 0, null, { timeout: 8000 }).then(() => ok(true, "Fehler behoben: Zeichen verschwindet"), () => ok(false, "Fehlerzeichen bleibt stehen"));

// Debug-Zeile
await page.keyboard.press(DOC_START); await page.waitForTimeout(300);
await page.evaluate((k) => window.__vc.setDebugZeile("jumprun.asm", k), z0);
await page.waitForTimeout(600);
ok(await page.locator(".cm-lineNumbers .vc-dbg").count() === 1 && await page.locator(".cm-debugline").count() === 1, "Debug-Zeile: Pfeil rechts der Nummer und Zeilenband");
ok((await pseudo(z0, "::before", "display")) === "block", "Debug-Pfeil ist sichtbar");
await snap("rand-debug");
await page.evaluate(() => window.__vc.setDebugZeile(null, null)); await page.waitForTimeout(200);
ok(await page.locator(".cm-lineNumbers .vc-dbg").count() === 0, "Debug-Zeile aufgehoben: Pfeil weg");
ok(await page.evaluate(() => document.querySelector(".cm-gutters").getAttribute("aria-hidden") === "true"), "Rand bleibt für Bildschirmleser verborgen (Zustände stehen als Text bereit)");
ok(Math.abs((await codeLinks()) - x0) < 0.5, "Codeanfang am Ende unverändert");

console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close(); process.exit(fails.length ? 1 : 0);
