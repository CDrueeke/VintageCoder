// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Debug (E6): Playwright (WebKit) gegen die Prüfbrücke des echten Kerns. Statt eines Emulators läuft die Attrappe (VC_TEST_FAKE_DEBUG=1).
// Aufruf: node tools/e2e-debug.mjs <Kopie von examples/c64/jumprun> [Bilderordner]
import { webkit } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-debug.mjs <c64 jumprun> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async (p) => { await window.__vc.setLanguage("de"); await window.__vc.openProject(p); }, proj); await page.waitForTimeout(900);
await page.evaluate(() => { void window.__vc.runCommand("datei_schliessen"); }); await page.waitForTimeout(300);   // die Startdatei, die das Öffnen zeigt, gehört nicht zum Ablauf (offene Dateien setzen Haltepunkte über den Editor)
const st = () => page.evaluate(() => window.__vc.dbg.s); const warte = (ms = 450) => page.waitForTimeout(ms);
// Befehle an den Debugger wirken nicht sofort: Thread des Kerns, dann die nächste Abfrage der Oberfläche (Takt 150 ms); unter Last dauert das auch Sekunden. Darum vor jeder Prüfung auf den Zustand warten statt fest zu schlafen
const bis = async (f, ms = 30000) => { const ende = Date.now() + ms; for (;;) { if (await f().catch(() => false)) return true; if (Date.now() > ende) return false; await page.waitForTimeout(50); } };
const zahl = (sel) => page.locator(sel).count();
// Auf das Registerfeld warten; bei Zeitüberschreitung den Zustand der Sitzung (dbg.s) und die Statuszeile ausgeben (einmalige Timeouts unter Linux lassen sich sonst nicht deuten)
const registerWarten = async () => { try { await page.waitForSelector("[data-dbg=register]", { timeout: 120000 }); } catch (e) { console.log("Zeitüberschreitung beim Warten auf data-dbg=register: dbg.s =", JSON.stringify(await st().catch(() => null)), "| Status:", await page.locator("[data-rahmen=masse]").innerText().catch(() => "?")); throw e; } };
const pcText = async () => (await page.locator("[data-dbg=reg-pc]").innerText()).trim();

// 1) Leerer Zustand und Start
await page.evaluate(() => window.__vc.runCommand("nav:debug")); await warte();
ok(await page.locator("[data-dbg=empty]").isVisible(), "Debug ohne Sitzung zeigt den Hinweis und den Startknopf");
await snap("debug-1-leer");
await page.locator("[data-dbg=start]").click(); await registerWarten(); await warte(); let s = await st();
ok(s.active && !s.running && s.haveRegs && s.backend === "Attrappe", "Debuggen baut und startet die Sitzung, das Programm ist am Anfang angehalten");
ok(/Angehalten bei \$[0-9A-F]{4}/.test(await page.locator("[data-rahmen=masse]").innerText()), "Kopfzeile nennt den Haltepunkt: " + (await page.locator("[data-rahmen=masse]").innerText()));
for (const k of ["weiter", "pause", "stopp", "ueber", "hinein", "raus"]) ok(((await page.locator(`[data-dbg=${k}]`).getAttribute("aria-label")) ?? "").trim().length > 0, `Symbolknopf ${k} trägt einen Namen für Hilfstechnik und Tooltip`);
// Rahmen (DESIGN.md §4): Anker genau einmal; der Projektbaum ist ein Streifen; Kopfzeile nennt Snapshot und Beenden
const anker = await page.evaluate(() => ["rahmen.kopfzeile", "rahmen.werkzeugleiste", "rahmen.liste", "rahmen.flaeche", "rahmen.seitenspalte", "rahmen.fusszeile"].filter((a) => document.querySelectorAll(`[data-tour='${a}']`).length !== 1));
ok(anker.length === 0, "Rahmen: jeder Anker ist genau einmal da " + anker.join(", "));
ok((await page.locator("[data-area=seitenleiste].sidestrip").count()) === 1 && (await page.locator("[data-area=seitenleiste][data-tour='baum.projekt']").count()) === 0, "Der Projektbaum ist im Debugger ein eingeklappter Streifen");
ok((await page.locator("[data-rahmen=kopf] [data-dbg=ende]").count()) === 1 && (await page.locator("[data-rahmen=kopf] [data-dbg=moment-auf]").count()) === 1, "Kopfzeile: Snapshot und Debuggen beenden");
// Quelltext zuerst: die Datei des Halts mit der markierten Ausführungszeile
ok((await page.locator("[data-dbg=qzeile]").count()) > 20 && (await page.locator("[data-dbg=qzeile].cur").count()) === 1 && (await page.locator("[data-dbg=disasm]").count()) === 0, "Quelltext ist die Hauptansicht: Zeilen da, genau eine Ausführungszeile, Disassembly nicht daneben");
ok(((await page.locator("[data-dbg=qzeile].cur").getAttribute("data-zeile")) | 0) === s.ort.line && /\.asm$/.test(await page.locator("[data-dbg=quelle-datei]").innerText()), "Die Ausführungszeile ist die des Kerns (" + s.ort.file + ":" + s.ort.line + ")");
await page.locator("[data-dbg=ansicht-codedis]").click(); await warte(300);
ok((await page.locator("[data-dbg=qzeile]").count()) > 20 && (await page.locator("[data-dbg=disasm]").count()) === 1, "Code + Disassembly zeigt beide nebeneinander");
await snap("debug-2a-quelltext-und-disassembly");
// Haltepunkt über den Rand der Quelltext-Ansicht (Zeile 69: start: jsr hal_init), dann wieder löschen
const rand69 = page.locator("[data-dbg=qzeile][data-zeile='69'] [data-dbg=qbp]"); await rand69.click(); await bis(async () => { s = await st(); return s.points.some((p) => p.line?.line === 69) && (await rand69.getAttribute("aria-pressed")) === "true"; });
ok(s.points.some((p) => p.kind === "exec" && p.line?.line === 69) && (await rand69.getAttribute("aria-pressed")) === "true", "Klick auf den Rand der Quelltextzeile setzt einen Haltepunkt (mit Zeile und Label im Kern)");
ok(await page.evaluate(() => [...document.querySelectorAll("[data-dbg=punkte] .dz")].every((z) => z.scrollWidth <= z.clientWidth + 1 && z.getBoundingClientRect().right <= z.closest("[data-dbg=punkte]").getBoundingClientRect().right + 1)), "Haltepunktliste: die Zeilennummer ist nie abgeschnitten (dev#84)");
ok(((await page.locator("[data-dbg=ebene][data-i='0']").innerText().catch(() => "")).replace(/\s+/g, "")).endsWith(`:${(await st()).ort.line}`), "Aufrufkette: oberste Ebene zeigt dieselbe Zeile wie Kopfzeile und Editor (dev#84)");
ok(/jumprun\.asm\s*:69/.test(await page.locator("[data-dbg=punkte]").innerText()), "Die Liste nennt ihn mit Datei und Zeile");
// Rand der Quelltext-Ansicht ist der des Code-Editors (DESIGN 6.2, #64): Kapsel hinter der Nummer, Pfeil links der Nummer an der Ausführungszeile, kein eigener runder Knopf mehr, Abstand zum Code höchstens ein Zeichen
const rand = await page.evaluate(() => {
  const pr = document.createElement("i"); pr.style.backgroundColor = "var(--mk-bp)"; document.body.appendChild(pr); const bp = getComputedStyle(pr).backgroundColor; pr.remove();
  const z = document.querySelector("[data-dbg=qzeile][data-zeile='69'] .nr"), cur = document.querySelector("[data-dbg=qzeile].cur .nr"), tx = document.querySelector("[data-dbg=qzeile][data-zeile='69'] [data-dbg=qtext]");
  const kap = z ? getComputedStyle(z, "::after") : null, pf = cur ? getComputedStyle(cur, "::before") : null;
  const rn = document.createRange(); rn.selectNodeContents(z); const nr = rn.getBoundingClientRect(); const rt = document.createRange(); rt.selectNodeContents(tx.firstElementChild ?? tx); const tr = rt.getBoundingClientRect();
  return { kapsel: kap && kap.display === "block" && kap.backgroundColor === bp && parseFloat(kap.borderTopLeftRadius) > 8, pfeil: pf && pf.display === "block" && /url|svg/.test(pf.maskImage || pf.webkitMaskImage || pf.getPropertyValue("--sign") || ""), alt: !!document.querySelector("[data-dbg=qzeile] .bp"), rechts: getComputedStyle(z).textAlign === "right", gap: tr.left - nr.right, schwarz: getComputedStyle(z).fontWeight };
});
ok(rand.kapsel, "Quelltext-Rand: Haltepunkt als Kapsel hinter der Nummer (wie im Editor)");
ok(rand.pfeil && rand.rechts && !rand.alt, "Quelltext-Rand: Pfeil links der Nummer an der Ausführungszeile, Nummer rechtsbündig, kein eigener runder Knopf");
ok(rand.gap >= 0 && rand.gap <= 10, "Quelltext-Rand: Abstand Nummer zu Code höchstens ein Zeichen (" + rand.gap + " px)");
if (shots) { const th = await page.evaluate(() => window.__vc.ui.theme); await page.setViewportSize({ width: 1400, height: 900 }); await page.evaluate(() => window.__vc.setTheme("dark")); await warte(400); await snap("debug-quelle-rand");
  await page.evaluate((t) => window.__vc.setTheme(t), th); await page.setViewportSize({ width: 1440, height: 900 }); await warte(300); }
await rand69.click(); await bis(async () => { s = await st(); return !s.points.some((p) => p.line?.line === 69); }); ok(!s.points.some((p) => p.line?.line === 69), "Zweiter Klick löscht ihn wieder");
// Aufrufkette: Ebenen aus dem Stack (JSR vor dem Ziel geprüft), Klick zeigt den Quelltext der Ebene, „Zurück zum PC“
ok((await page.locator("[data-dbg=ebene]").count()) >= 2 && (await page.locator("[data-dbg=ebene].on").count()) === 1, "Aufrufkette: mindestens zwei Ebenen, Ebene 0 gewählt (" + (await page.locator("[data-dbg=ebene]").count()) + ")");
await page.locator("[data-dbg=ebene][data-i='1']").click(); await bis(async () => (await zahl("[data-dbg=zurueck-pc]")) === 1 && (await zahl("[data-dbg=qzeile].cur")) === 1);
ok(await page.locator("[data-dbg=zurueck-pc]").isVisible() && (await page.locator("[data-dbg=qzeile].cur").count()) === 1 && /Ebene 1 von/.test(await page.locator("[data-dbg=ebene-info]").innerText()), "Ebene 1: Quelltext der Aufrufstelle, „Zurück zum PC“ und Ebenenangabe");
await page.locator("[data-dbg=zurueck-pc]").click(); await bis(async () => (await zahl("[data-dbg=zurueck-pc]")) === 0); ok((await page.locator("[data-dbg=zurueck-pc]").count()) === 0, "Zurück zum PC");
await page.locator("[data-dbg=tab-stack]").click(); await bis(async () => (await zahl("[data-dbg=rohzeile]")) >= 2);
ok((await page.locator("[data-dbg=rohzeile]").count()) >= 2 && /JSR geprüft/.test(await page.locator("[data-dbg=rohstack]").innerText()), "Stack-Reiter: Rohbytes mit „JSR geprüft“");
await page.locator("[data-dbg=tab-speicher]").click(); await warte(200);
// Namen statt Zahlen: der Schalter wechselt
const namenVor = await page.locator("[data-dbg=namen]").getAttribute("aria-pressed"); await page.locator("[data-dbg=namen]").click(); ok((await page.locator("[data-dbg=namen]").getAttribute("aria-pressed")) !== namenVor, "Schalter „Namen“ lässt sich umlegen"); await page.locator("[data-dbg=namen]").click();
const mitName = await page.locator("[data-dbg=dtext]").allInnerTexts(); ok(mitName.some((x) => /[A-Za-z_]{3}/.test(x.replace(/^[a-z]{3}/, ""))), "Disassembly zeigt Namen statt Zahlen im Operanden (z. B. " + (mitName.find((x) => /[A-Za-z_]{3}/.test(x.replace(/^[a-z]{3}/, ""))) ?? "–") + ")");
const pc0 = await pcText(); ok(pc0 === "$" + s.regs.pc.toString(16).toUpperCase().padStart(4, "0"), "Register PC = " + pc0);
const zeilen = await page.locator("[data-dbg=row]").count(); ok(zeilen >= 10 && (await page.locator("[data-dbg=row].cur").count()) === 1, "Disassembler zeigt " + zeilen + " Zeilen, die aktuelle ist hervorgehoben");
ok((await page.locator("[data-dbg=flags] .fl").count()) === 8, "Flags: acht Bits");
await snap("debug-2-halt");

// 2) Einzelschritt, Änderungen markiert
await page.locator("[data-dbg=hinein]").click(); await bis(async () => (await pcText()) !== pc0 && (await zahl(".rg.chg")) >= 1); const pc1 = await pcText(); ok(pc1 !== pc0, "Schritt hinein: PC " + pc0 + " → " + pc1);
ok((await page.locator(".rg.chg").count()) >= 1, "Geänderte Register sind markiert");
await page.locator("[data-dbg=ueber]").click(); await bis(async () => (await pcText()) !== pc1 && (await zahl("[data-dbg=wert]")) >= 1); ok((await pcText()) !== pc1, "Schritt über bewegt den PC");
// Werte an der Zeile: nach einem eigenen Schritt steht die Wirkung an der Zeile
ok((await page.locator("[data-dbg=wert]").count()) >= 1, "Werte an der Zeile: nach einem Schritt erscheint eine Anzeige");

// 3) Haltepunkt im Disassembler, Weiter, Treffer
s = await st(); const pcJetzt = s.regs.pc; const kand = s.disasm.filter((d) => d.addr > pcJetzt && d.line && /\.asm$/.test(d.line.file)); const adrZ = (kand[2] ?? kand[0] ?? s.disasm[s.disasm.length - 1]).addr;
await page.locator(`[data-dbg=row][data-a='${adrZ}'] [data-dbg=bp]`).click(); await bis(async () => { s = await st(); return s.points.some((p) => p.kind === "exec" && p.start === adrZ) && (await zahl("[data-dbg=punkte] .pt")) >= 1; });
ok(s.points.some((p) => p.kind === "exec" && p.start === adrZ), "Klick auf den Rand setzt einen Haltepunkt bei $" + adrZ.toString(16));
ok((await page.locator("[data-dbg=punkte] .pt").count()) >= 1, "Die Haltepunkt-Liste zeigt ihn");
await page.locator("[data-dbg=weiter]").click(); await bis(async () => { s = await st(); return !s.running && s.regs.pc === adrZ; });
ok(!s.running && s.regs.pc === adrZ, "Weiter: das Programm hält am Haltepunkt ($" + s.regs.pc.toString(16) + ")");
ok(/Treffer 1(?!\d)/.test((await page.locator("[data-dbg=punkte]").innerText()).replace(/[\u2068\u2069]/g, "")) && (await page.locator("[data-dbg=punkte] [data-dbg=treffer]").count()) === 1, "Liste zeigt „Treffer 1“: " + (await page.locator("[data-dbg=punkte]").innerText()));
await snap("debug-3-haltepunkt");

// 4) Bedingung und Fehler, Punkt löschen
await page.locator("[data-dbg=punkt-plus]").click(); await page.locator("[data-dbg=adr]").fill("$0900"); await page.locator("[data-dbg=bed]").fill("a == 5"); await page.locator("[data-dbg=punkt-neu]").click(); await bis(async () => { s = await st(); return s.points.some((p) => p.start === 0x900) && (await zahl("[data-dbg=adr]")) === 0; });
ok(s.points.some((p) => p.start === 0x900 && p.cond === "a == 5"), "Haltepunkt mit Bedingung");
await page.locator("[data-dbg=punkt-plus]").click(); await page.locator("[data-dbg=adr]").fill("xyz"); await page.locator("[data-dbg=punkt-neu]").click(); await bis(async () => (await zahl(".form [role=alert]")) === 1); ok((await page.locator(".form [role=alert]").count()) === 1, "Ungültige Adresse: Hinweis mit Beispielen");
const vorSym = (await st()).points.length; await page.locator("[data-dbg=adr]").fill("start"); await page.locator("[data-dbg=bed]").fill("x == 1"); await page.locator("[data-dbg=punkt-neu]").click(); await bis(async () => { s = await st(); return s.points.length === vorSym + 1; });
ok(s.points.length === vorSym + 1 && s.points.some((p) => p.cond === "x == 1" && p.start > 0), "Haltepunkt über ein Symbol (start)");
const np = s.points.length; await page.locator("[data-dbg=punkt-weg]").first().click(); await bis(async () => (await st()).points.length === np - 1); ok((await st()).points.length === np - 1, "Punkt löschen");
// Punkt aus der Liste löschen, der aus einer Marke im Editor stammt: die Marke geht mit (sonst käme er beim nächsten Start zurück)
{ const datei = "jumprun.asm";
  await page.evaluate(() => window.__vc.runCommand("nav:code")); await warte(); await page.evaluate((f) => window.__vc.openFile(f), datei); await warte(700);
  await page.locator(".cm-content .cm-line").first().click(); await page.keyboard.press("Control+Home"); for (let i = 0; i < 150 && !/jmp\s+main/.test((await page.evaluate(() => document.querySelector(".cm-activeLine")?.textContent)) ?? ""); i++) await page.keyboard.press("ArrowDown");
  const zeile = +(await page.evaluate(() => document.querySelector(".cm-lineNumbers .cm-activeLineGutter")?.textContent)); ok(zeile > 0, "Zeile mit jmp main im Editor gefunden: " + zeile); await page.keyboard.press("F9"); await bis(async () => (await st()).points.some((p) => p.kind === "exec" && p.line?.line === zeile));
  const marken = () => page.locator(".vc-bp").count(); const vorMarken = await marken();
  const punkt71 = (await st()).points.find((p) => p.kind === "exec" && p.line?.line === zeile);
  ok(!!punkt71, "Marke im Editor (jmp main) wird ein Haltepunkt der Sitzung");
  await page.evaluate(() => window.__vc.runCommand("nav:debug")); await warte();
  await page.locator("[data-dbg=punkte] .pt", { hasText: ":" + zeile }).locator("[data-dbg=punkt-weg]").click(); await bis(async () => !(await st()).points.some((p) => p.line?.line === zeile));
  ok(!(await st()).points.some((p) => p.line?.line === zeile), "Punkt aus der Liste gelöscht");
  await page.evaluate(() => window.__vc.runCommand("nav:code")); await bis(async () => (await marken()) === vorMarken - 1);
  ok((await marken()) === vorMarken - 1, "Die Marke am Rand des Editors ist mit weg");
  await page.evaluate(() => window.__vc.runCommand("nav:debug")); await warte(); }

// 5) Beobachten
await page.locator("[data-dbg=beob-plus]").click(); await page.locator("[data-dbg=beob]").fill("a"); await page.locator("[data-dbg=beob-neu]").click(); await bis(async () => (await zahl("[data-dbg=beob-wert]")) === 1); ok((await zahl("[data-dbg=beob-wert]")) === 1, "Beobachten: Register a zeigt einen Wert: " + (await page.locator("[data-dbg=beob-wert]").innerText().catch(() => "")));
await page.locator("[data-dbg=beob-plus]").click(); await page.locator("[data-dbg=beob]").fill("d020"); await page.locator("[data-dbg=beob-neu]").click(); await bis(async () => (await zahl("[data-dbg=beob-fehler]")) === 1 && /Meinst du/.test(await page.locator("[data-dbg=beob-fehler]").innerText())); ok(/Meinst du \$d020/.test(await page.locator("[data-dbg=beob-fehler]").innerText().catch(() => "")), "Beobachten: „d020“ liefert „Meinst du $d020?“");
await page.locator("[data-dbg=beob-weg]").last().click(); await bis(async () => (await zahl("[data-dbg=beob-weg]")) === 1);
await page.locator("[data-dbg=beob-plus]").click(); await page.locator("[data-dbg=beob]").fill("$0801"); await page.locator("[data-dbg=beob-neu]").click(); await bis(async () => (await zahl("[data-dbg=beob-wert]")) === 2); ok((await zahl("[data-dbg=beob-wert]")) === 2, "Beobachten: eine Adresse zeigt ihr Byte");

// 6) Speicher
await page.locator("[data-dbg=mem]").fill("0801"); await page.locator("[data-dbg=mem-los]").click(); await bis(async () => { s = await st(); return s.mem.addr === 0x801 && (await zahl("[data-dbg=speicher] .mz")) === 16; }); ok(s.mem.addr === 0x801 && (await page.locator("[data-dbg=speicher] .mz").count()) === 16, "Speicher ab $0801: 16 Zeilen zu 16 Bytes");
await page.locator("[data-dbg=mem]").fill("zzz"); await page.locator("[data-dbg=mem-los]").click(); await bis(async () => /keine Adresse/i.test(await page.locator("body").innerText())); ok(/keine Adresse/i.test(await page.locator("body").innerText()), "Ungültige Speicheradresse: verständliche Meldung");
// Sperre VICE < 3.10 (VC_FAKE=vice-alt): Hinweiskasten mit Begründung; sonst darf er nicht erscheinen
ok((await page.locator("[data-dbg=sperre][data-funktion=takte]").count()) === (["vice-alt", "ultimate"].includes(process.env.VC_FAKE) ? 1 : 0), "Versionssperre Takte: Kasten " + (["vice-alt", "ultimate"].includes(process.env.VC_FAKE) ? "da" : "nicht da"));
// Speicher folgt (Etappe 2, M3): beim Halt ist „Folgen“ an; eine eigene Adresse schaltet es aus, der Schalter wieder an
ok((await page.locator("[data-dbg=folgen]").getAttribute("aria-checked")) === "false", "Folgen: nach eigener Adresse aus");
await page.locator("[data-dbg=folgen]").click(); await bis(async () => (await page.locator("[data-dbg=folgen]").getAttribute("aria-checked")) === "true");
ok((await page.locator("[data-dbg=folgen]").getAttribute("aria-checked")) === "true", "Folgen: Schalter schaltet wieder ein");

// 7) Momentaufnahme
await page.locator("[data-dbg=moment-auf]").click(); await warte(300); await page.locator("[data-dbg=erkennen]").click(); await bis(async () => { s = await st(); return !!s.detected; }); ok(!!s.detected, "Momentaufnahme: Erkennen liefert " + (s.detected?.error ? "eine Meldung" : "ein Ergebnis")); await page.keyboard.press("Escape"); await warte(300);

// 8) Bild
await page.locator("[data-dbg=bild-neu]").click(); await bis(async () => (await zahl("[data-dbg=bild] img")) === 1); ok((await page.locator("[data-dbg=bild] img").count()) === 1, "Bild des Emulators wird angezeigt");
await snap("debug-4-bild");

// 9) Quelltextzeile im Editor
s = await st(); if (s.ort) { await page.evaluate(() => window.__vc.runCommand("nav:code")); await warte(); await page.evaluate((f) => window.__vc.openFile(f), s.ort.file); await bis(async () => (await zahl(".cm-debugline")) === 1 && (await zahl(".cm-lineNumbers .vc-dbg")) === 1); ok((await page.locator(".cm-debugline").count()) === 1 && (await page.locator(".cm-lineNumbers .vc-dbg").count()) === 1, "Im Editor ist die Ausführungszeile markiert, mit Pfeil an der Zeilennummer (" + s.ort.file + ":" + s.ort.line + ")"); await snap("debug-5-editor"); await page.evaluate(() => window.__vc.runCommand("nav:debug")); await warte(); } else ok(true, "(kein Zeilenbezug in dieser Adresse)");

// 10) Schritt hinaus (kann dauern: der Kern wartet bis zum Rücksprung), danach beenden
await page.locator("[data-dbg=raus]").click(); await warte(300);
await page.locator("[data-dbg=ende]").click(); await bis(async () => !(await st())?.active && (await zahl("[data-dbg=empty]")) === 1 && (await zahl(".cm-debugline")) === 0); ok(!(await st())?.active && await page.locator("[data-dbg=empty]").isVisible() && (await page.locator(".cm-debugline").count()) === 0, "Beenden: Hinweis wieder da, Ausführungszeile im Editor entfernt");
// 11) Chip-Fenster, PC in der Statusleiste, Maschine-Panel, Test-Sitzung
await page.evaluate(() => window.__vc.runCommand("nav:debug")); await warte();
await page.locator("[data-dbg=start]").click(); await registerWarten(); await bis(async () => (await zahl("[data-dbg=chip-an]")) >= 2);
ok(await page.locator("[data-dbg=chip-an]").count() >= 2, "Chip-Fenster: Chips des Zielsystems stehen zur Wahl (" + await page.locator("[data-dbg=chip-an]").count() + ")");
await page.locator("[data-dbg=chip-an]").first().check(); await bis(async () => (await zahl("[data-dbg=chip]")) === 1 && (await page.locator("[data-dbg=chip-wert]").allInnerTexts()).some((x) => /^\$[0-9A-F]{2}$/.test(x)));
ok(await page.locator("[data-dbg=chip]").count() === 1 && (await page.locator("[data-dbg=chip-wert]").allInnerTexts()).some((x) => /^\$[0-9A-F]{2}$/.test(x)), "Gewählter Chip zeigt seine Register mit gelesenen Werten");
await snap("debug-11-chips"); await page.locator("[data-dbg=chip-an]").first().uncheck(); await bis(async () => (await zahl("[data-dbg=chip]")) === 0);
ok(await page.locator("[data-dbg=chip]").count() === 0, "Abwählen blendet das Fenster aus");
// 11b) Zeitlupe: aktuelle Zeile mitlaufen lassen (dev#158). Die Attrappe rückt je Bildabruf einen Befehl vor; die Stichprobe ist kein Halt
{
  // Haltepunkte aus dem Weg: sonst hielte die Attrappe nach „Weiter“ wieder an
  for (const p of (await st()).points.filter((q) => q.kind === "exec")) await page.evaluate((id) => window.__vc.call("debug_cmd", { kind: "delpoint", id }), p.id).catch(() => {});
  await page.locator("[data-dbg=bild-mehr]").click(); await warte(200);
  const sw = page.locator("[data-dbg=zeit-pc]"); const live = page.getByRole("switch", { name: "Live (Zeitlupe)" });
  ok((await sw.count()) === 1 && (await sw.getAttribute("aria-checked")) === "true", "Zeitlupe: Schalter „Aktuelle Zeile mitlaufen lassen“ neben „Live (Zeitlupe)“, Vorgabe an");
  ok((await sw.isDisabled()) && (await page.getByText("Gilt nur mit „Live (Zeitlupe)“.").count()) === 1, "Zeitlupe: ohne „Live (Zeitlupe)“ ist der Schalter gesperrt, mit Grund");
  ok((await st()).frame.canPc === true, "Zeitlupe: der Kern meldet, dass der Adapter den PC beim Bildabruf liest");
  await live.click(); await bis(async () => sw.isEnabled()); ok(await sw.isEnabled(), "Zeitlupe: mit „Live (Zeitlupe)“ ist der Schalter frei");
  await page.locator("[data-dbg=ansicht-code]").click(); await warte(200);
  await page.locator("[data-dbg=weiter]").click(); await bis(async () => { const x = await st(); return x.running && !!x.zeitlupe; });
  s = await st(); ok(s.running && !!s.zeitlupe && typeof s.zeitlupe.pc === "number" && Array.isArray(s.zeitlupe.disasm) && s.zeitlupe.disasm.length > 3, "Zeitlupe: laufend liefert der Kern PC und Disassembly der Stichprobe, getrennt vom Halt");
  ok((await page.locator("[data-dbg=zeit-marke]").count()) === 1 && /Zeitlupe/.test(await page.locator("[data-dbg=zeit-marke]").innerText()), "Zeitlupe: Code-Ansicht nennt die Stichprobe („kein Halt“)");
  await bis(async () => (await zahl(".qz.zeit")) === 1); ok((await zahl(".qz.zeit")) === 1 && (await zahl(".qz.cur")) === 0, "Zeitlupe: eine Zeile trägt die hohle Marke, keine den Halt-Balken");
  const outline = await page.locator(".qz.zeit").first().evaluate((e) => getComputedStyle(e).outlineStyle); ok(outline === "dashed", "Zeitlupe: Marke gestrichelt (Form, nicht nur Farbe): " + outline);
  const pcs = new Set(); await bis(async () => { const x = await st(); if (x.zeitlupe) pcs.add(x.zeitlupe.pc); return pcs.size >= 3; }, 15000); ok(pcs.size >= 3, "Zeitlupe: die Marke läuft mit (verschiedene PC-Werte: " + pcs.size + ")");
  await page.locator("[data-dbg=ansicht-codedis]").click(); await bis(async () => (await zahl("[data-dbg=row][data-zeit]")) === 1);
  ok((await zahl("[data-dbg=row][data-zeit]")) === 1 && (await zahl(".dz.cur")) === 0, "Zeitlupe: Code + Disassembly zeigt die Stichprobe als hohle Zeile, keinen Halt");
  await snap("debug-11b-zeitlupe");
  await sw.click(); await bis(async () => !(await st()).zeitlupe); await warte(300);
  ok(!(await st()).zeitlupe && (await zahl("[data-dbg=row][data-zeit]")) === 0 && (await zahl("[data-dbg=zeit-marke]")) === 0, "Zeitlupe: Schalter aus: keine Stichprobe, keine Marke");
  await sw.click(); await bis(async () => !!(await st()).zeitlupe);
  await page.locator("[data-dbg=pause]").click(); await bis(async () => { const x = await st(); return !x.running && !x.zeitlupe; });
  s = await st(); ok(!s.running && !s.zeitlupe && (await zahl("[data-dbg=row][data-zeit]")) === 0 && (await zahl(".dz.cur")) === 1, "Zeitlupe: Pause: die Stichprobe ist weg, der Halt zeigt seine Zeile");
  await page.locator("[data-dbg=ansicht-code]").click(); await live.click(); await warte(200);
  await page.locator("[data-dbg=bild-mehr]").click();
}
ok(/angehalten bei \$[0-9A-F]{4}/i.test(await page.locator("[data-status=debug-pc]").innerText()), "Statusleiste nennt den PC der Sitzung: " + await page.locator("[data-status=debug-pc]").innerText());
await page.evaluate(async () => { await window.__vc.runCommand("nav:code"); window.__vc.ui.panel = true; }); await bis(async () => page.locator("[data-mp=regs]").isVisible());
ok(await page.locator("[data-mp=regs]").isVisible(), "Maschine-Panel zeigt Register und Flags der Sitzung");
await snap("debug-12-panel");
if (await page.locator("[data-mp=bild-holen]").count()) { await page.locator("[data-mp=bild-holen]").click(); await bis(async () => (await zahl("[data-mp=bild] img")) === 1); ok(await page.locator("[data-mp=bild] img").count() === 1, "Panel: „Bild aktualisieren“ holt ein Einzelbild"); }
await page.evaluate(async () => { window.__vc.ui.panel = false; await window.__vc.runCommand("nav:debug"); }); await warte(500);
await page.locator("[data-dbg=ende]").click(); await bis(async () => !(await st())?.active);
await page.evaluate(async () => { await window.__vc.debugTest("jumprun.asm", "beispiel"); }); await bis(async () => { const x = await st(); return x?.active && x.test === true && /Test-Sitzung/.test(await page.locator("[data-rahmen=masse]").innerText()); });
await snap("debug-13-test-sitzung"); s = await st(); ok(s.active && s.test === true && /Test-Sitzung/.test(await page.locator("[data-rahmen=masse]").innerText()), "Test-Sitzung: angehalten am Anfang, als Test-Sitzung gekennzeichnet");
await page.locator("[data-dbg=ende]").click(); await bis(async () => !(await st())?.active); ok(!(await st())?.active, "Test-Sitzung lässt sich beenden");
console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close();
process.exit(fails.length ? 1 : 0);
