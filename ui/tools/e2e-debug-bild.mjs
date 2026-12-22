// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Debugger, Etappe E2 „Bild“: Playwright (WebKit) gegen die Prüfbrücke des echten Kerns. Statt eines Emulators läuft die Attrappe:
//   Modus „vice“  (VC_TEST_FAKE_DEBUG=1, VC_TEST_FAKE_BILD=vice): Bild 504 × 312 wie VICE 3.10 PAL mit Strahl und VIC-II-Zustand
//   Modus „ohne“  (VC_TEST_FAKE_DEBUG=ultimate): Gerät ohne Bild
// Aufruf: node tools/e2e-debug-bild.mjs <vice|ohne> <Kopie von examples/c64/jumprun> [Bilderordner]
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const [modus, proj, shots] = process.argv.slice(2);
if (!modus || !proj) { console.error("Aufruf: node tools/e2e-debug-bild.mjs <vice|ohne> <c64 jumprun> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
const warte = (ms = 450) => page.waitForTimeout(ms);
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async (p) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); }, proj); await page.waitForTimeout(900);
if (process.env.VC_E2E_THEME) await page.evaluate((th) => window.__vc.setTheme?.(th), process.env.VC_E2E_THEME);
await page.evaluate(() => window.__vc.runCommand("nav:debug")); await warte();
await page.locator("[data-dbg=start]").click();
try { await page.waitForSelector(modus === "vice" ? "[data-dbg=register]" : "[data-dbg=bild-kein]", { timeout: 120000 }); } catch { /* wird unten gemeldet */ }
await warte(900);

if (modus === "ohne") {
  ok(await page.locator("[data-dbg=bild-kein]").first().isVisible(), "Gerät ohne Bild: ruhiger Hinweis „Kein Bild von diesem Gerät“ im Kasten");
  ok(/Kein Bild von diesem Gerät/.test(await page.locator("[data-dbg=bild-kein]").first().innerText()), "Der Hinweis sagt es mit den Worten des Konzepts");
  ok((await page.locator("[data-dbg=ansicht-bild]").count()) === 1 && await page.locator("[data-dbg=ansicht-bild]").isDisabled(), "Die Ansicht „Bild“ ist gesperrt, nicht verschwunden");
  ok((await page.locator("[data-dbg=bild] img").count()) === 0 && (await page.locator("[data-dbg=qzeile], [data-dbg=disasm]").count()) > 0, "Kein Bild, aber der Quelltext bleibt die Hauptansicht");
  ok(await page.evaluate(() => !window.__vc.dbg.s.frame.can), "Kern meldet: kein Bild möglich");
  await snap("debug-bild-ohne");
} else {
  const s0 = await page.evaluate(() => window.__vc.dbg.s);
  ok(s0.active && !s0.running && s0.haveRegs, "Sitzung steht an der ersten Zeile");
  // 1) Bild kommt beim Halt von selbst (Vorgabe „bei jedem Halt“), klein, mit Strahl
  await page.waitForSelector("[data-dbg=bild] img", { timeout: 15000 }).catch(() => {});
  ok((await page.locator("[data-dbg=bild] img").count()) === 1, "Das Bild erscheint beim Halt ohne Knopfdruck");
  const f = await page.evaluate(() => { const f = window.__vc.dbg.frame; return f && { w: f.w, h: f.h, geo: f.geo, strahl: f.strahl, vic: !!f.vic }; });
  ok(f && f.w === 384 && f.h === 272 && f.geo && f.vic, "Das Bild ist auf den sichtbaren Ausschnitt (384 × 272) zugeschnitten und trägt Geometrie und VIC-II-Zustand: " + JSON.stringify(f && { w: f.w, h: f.h, vic: f.vic }));
  // Attrappe: LIN = 100 + A mod 150, CYC = 20 + X mod 30; A, X = 0 am Anfang → Bildzeile 100 - 1 - 15 = 84, Spalte 8 · 20 + 8 - 104 = 64
  ok(f?.strahl && f.strahl.line === 100 && f.strahl.cycle === 20 && f.strahl.x === 64 && f.strahl.y === 84, "Strahl (Zeile 100, Zyklus 20) liegt im Bild bei (64, 84): " + JSON.stringify(f?.strahl));
  ok((await page.locator("[data-dbg=bild-strahl]").count()) === 1 && /Zeile 100/.test(await page.locator("[data-dbg=strahl-zeile]").innerText()), "Linie im Bild und Text „Strahl: Zeile 100 · Zyklus 20“");
  const top = await page.locator("[data-dbg=bild-strahl]").evaluate((e) => e.style.top); ok(Math.abs(parseFloat(top) - (100 * 84) / 272) < 0.01, "Die Linie steht bei 84/272 der Höhe: " + top);
  await snap("debug-bild-klein");
  // 2) Strahl abschalten
  await page.locator("[data-dbg=strahl-an]").click().catch(() => {}); await warte(200);
  ok((await page.locator("[data-dbg=bild-strahl]").count()) === 0, "„Strahl anzeigen“ aus: keine Linie");
  await page.locator("[data-dbg=strahl-an]").click(); await warte(200);
  ok((await page.locator("[data-dbg=bild-strahl]").count()) === 1, "„Strahl anzeigen“ an: Linie wieder da");
  // 3) Schritt: neuer Halt, neues Bild und neuer Strahl (A zählt hoch)
  const seq0 = await page.evaluate(() => window.__vc.dbg.frame.seq);
  await page.locator("[data-dbg=hinein]").click(); await warte(1200);
  const f2 = await page.evaluate(() => ({ seq: window.__vc.dbg.frame.seq, strahl: window.__vc.dbg.frame.strahl, a: window.__vc.dbg.s.regs.a, sseq: window.__vc.dbg.s.frame.seq }));
  ok(f2.seq > seq0 && f2.strahl && f2.strahl.line === 101, "Nach dem Schritt kommt ein neues Bild mit neuem Strahl (Zeile 101): " + JSON.stringify(f2));
  // 4) Vergrößern: Knopf, Ansicht „Bild“, Esc zurück
  await page.locator("[data-dbg=bild-vergroessern]").click(); await warte(500);
  ok(await page.locator("[data-dbg=bild-ansicht]").isVisible() && (await page.locator("[data-dbg=bild-gross]").count()) === 1, "Vergrößern öffnet die Ansicht „Bild“ in der Fläche");
  ok((await page.locator("[data-dbg=ansicht-bild][aria-pressed=true]").count()) === 1, "Die Ansicht „Bild“ steht in der Werkzeugleiste auf an");
  ok((await page.locator("[data-dbg=strahl-kasten]").count()) === 1 && /101 von 312/.test(await page.locator("[data-dbg=strahl-kasten]").innerText()), "Kasten „Strahl“ nennt Zeile und Zyklus");
  ok(/Unter der Linie steht noch das vorige Bild/.test(await page.locator("main, body").first().innerText()), "Die Oberfläche sagt: unter der Linie steht noch das vorige Bild");
  const stage = page.locator("[data-dbg=bild-gross]"); const box = await stage.boundingBox();
  ok(!!box && box.height > 400 && Math.abs(box.width / box.height - 384 / 272) < 0.02, "Das große Bild füllt die Fläche im richtigen Seitenverhältnis: " + JSON.stringify(box));
  await snap("debug-bild-gross");
  // 5) Zeigen: Zelle (Spalte 4, Zeile 12) → Bildschirm $05E4, Zeichen $E4
  const auf = (cx, cy) => page.mouse.move(box.x + ((cx + 0.5) / 384) * box.width, box.y + ((cy + 0.5) / 272) * box.height);
  await auf(32 + 32 + 3, 35 + 96 + 2); await warte(250);
  const was = await page.locator("[data-dbg=was-liegt]").innerText();
  ok(/Spalte 4, Zeile 12/.test(was) && /\$E4/.test(was) && /\$05E4/.test(was) && /\$D9E4 = \$05 · Grün/.test(was), "Unter dem Zeiger: Zelle, Zeichencode, Bildschirm- und Farb-RAM-Adresse: " + was.replace(/\s+/g, " "));
  ok((await page.locator("[data-dbg=bild-zelle]").count()) === 1, "Die Zelle ist im Bild umrahmt");
  ok(/Zeile\s+\d+/.test(await page.locator("[data-dbg=fuss-bild]").innerText()), "Die Fußzeile meldet die Rasterzeile unter dem Zeiger");
  await snap("debug-bild-zeiger");
  // 6) Klicken hält fest; „Halte an, wenn das jemand ändert“ beobachtet Bildschirm und Farb-RAM
  await page.mouse.click(box.x + ((32 + 32 + 3 + 0.5) / 384) * box.width, box.y + ((35 + 96 + 2 + 0.5) / 272) * box.height); await page.mouse.move(5, 5); await warte(300);
  ok((await page.locator("[data-dbg=bild-wahl]").count()) === 1 && await page.locator("[data-dbg=bild-beobachten]").isVisible(), "Klick hält den Punkt fest und zeigt „Halte an, wenn das jemand ändert“");
  await page.locator("[data-dbg=bild-beobachten]").click(); await warte(700);
  const pts = await page.evaluate(() => window.__vc.dbg.s.points.map((p) => p.kind + ":" + p.start.toString(16)));
  ok(pts.includes("write:5e4") && pts.includes("write:d9e4"), "Zwei Schreib-Beobachtungspunkte stehen in der Liste: " + pts.join(" "));
  ok(/Beobachtet Schreibzugriffe auf \$05E4 und \$D9E4/.test(await page.locator("[data-dbg=bild-beobachtet]").innerText()), "Die Oberfläche bestätigt, was beobachtet wird");
  await snap("debug-bild-wahl");
  Object.assign(box, await stage.boundingBox());   // die Bestätigungszeile verschiebt das Bild: Lage neu messen
  // 7) Sprite: Sprite 0 bei X=100, Y=100 liegt im Bild bei (108, 85)
  await auf(112, 90); await warte(250);
  ok(/0 \(x 100, y 100, Zeiger \$0D → \$0340\)/.test(await page.locator("[data-dbg=was-liegt]").innerText()), "Unter dem Zeiger liegt Sprite 0 mit Zeiger und Datenadresse");
  // 8) Rahmen: keine Zelle, Farbe des Rahmens
  await auf(5, 5); await warte(250);
  ok(/Rahmen/.test(await page.locator("[data-dbg=was-liegt]").innerText()), "Im Rahmen gibt es keine Zelle, nur die Rahmenfarbe");
  ok(/Zustand von jetzt/.test(await page.locator("[data-dbg=was-grenze]").innerText()), "Die Grenze (Zustand von jetzt, Raster-Splits) steht offen in der Oberfläche");
  // 9) Tastatur: Pfeile bewegen, Esc geht zurück
  await page.locator("[data-dbg=bild-gross]").focus(); await page.keyboard.press("ArrowRight"); await page.keyboard.press("ArrowDown"); await warte(200);
  const z = await page.locator("[data-dbg=was-liegt]").innerText(); ok(/Bildpunkt\s+x \d+ · y \d+/.test(z), "Pfeiltasten wählen einen Bildpunkt: " + z.replace(/\s+/g, " ").slice(0, 60));
  await page.keyboard.press("Escape"); await page.keyboard.press("Escape"); await warte(300);
  ok((await page.locator("[data-dbg=bild-ansicht]").count()) === 0 && (await page.locator("[data-dbg=qzeile]").count()) > 0, "Esc führt zurück zum Quelltext");
  // 10) Doppelklick auf das kleine Bild vergrößert ebenfalls
  await page.locator("[data-dbg=bild] img").dblclick(); await warte(400);
  ok(await page.locator("[data-dbg=bild-ansicht]").isVisible(), "Doppelklick auf das kleine Bild öffnet die Ansicht „Bild“");
  await page.locator("[data-dbg=ansicht-code]").click(); await warte(300);
  ok((await page.locator("[data-dbg=bild-ansicht]").count()) === 0, "Die Ansicht „Code“ ersetzt das große Bild");
  // 11) Beim Laufen: Bild bleibt, Strahl wird erst beim Halt gelesen
  await page.locator("[data-dbg=weiter]").click(); await warte(300);
  ok((await page.locator("[data-dbg=bild] img").count()) === 1, "Beim Laufen bleibt das letzte Bild stehen");
  await page.locator("[data-dbg=pause]").click().catch(() => {}); await warte(600);
}
console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close(); process.exit(fails.length ? 1 : 0);
