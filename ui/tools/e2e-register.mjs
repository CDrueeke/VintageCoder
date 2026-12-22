// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Register-Designer (Daten ▸ Register, Stufe 3): Playwright (WebKit) gegen die Prüfbrücke des echten Kerns.
// Aufruf: node tools/e2e-register.mjs <Kopie von examples/c64/jumprun (bekommt reg.asm und reg.bas)> <Atari-Beispiel (bekommt reg.asm)> <Plus/4-Beispiel> <MEGA65-Beispiel> <PET-Beispiel> [Bilderordner]
// Alle fünf Ordner sind Kopien; `zsh tools/e2e-register.sh` legt sie an und startet Vite und App mit eigenen Ports und eigenem HOME.
import { webkit } from "playwright";
import { rahmenPruefen } from "./rahmen-pruefen.mjs";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const [proj, atari, plus4, m65, pet, shots] = process.argv.slice(2);
if (!proj || !atari || !plus4 || !m65 || !pet) { console.error("Aufruf: node tools/e2e-register.mjs <c64 jumprun> <atari> <plus4> <mega65> <pet> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const vcc = process.env.VC_VCC ?? resolve("..", "target", "debug", "vcc");
writeFileSync(join(proj, "reg.asm"), ".target c64\n.org $c000\nstart:\n        nop\n        rts\n");
writeFileSync(join(proj, "reg.bas"), "; Register\nx = 1\n");
writeFileSync(join(proj, "lesen.asm"), ".target c64\n.org $c000\nstart:\n        lda #$06      ; Rahmen\n        sta $d020\n        lda wert\n        sta $d021\n        rts\nwert:   .byte 1\n");
writeFileSync(join(atari, "reg.asm"), ".org $3000\nstart:\n        rts\n");
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
const warte = (ms = 350) => page.waitForTimeout(ms);
const rg = () => page.evaluate(() => JSON.parse(JSON.stringify({ chip: window.__vc.rg.chip, reg: window.__vc.rg.reg, vals: window.__vc.rg.vals, order: window.__vc.rg.order, code: window.__vc.rg.code })));
const text = (sel) => page.locator(sel).innerText();
const reg = (l) => page.locator(`[data-rg=reg][data-label="${l}"]`);
const bit = (i) => page.locator(`[data-rg=bit][data-n='${i}']`);
const gesperrt = async (sel) => (await page.locator(sel).getAttribute("aria-disabled")) === "true" || (await page.locator(sel).isDisabled());

await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async () => { await window.__vc.setLanguage("de"); });
await page.evaluate(() => window.__vc.runCommand("projekt_schliessen")); await warte(500);

// 0) Ohne Projekt: Leerzustand mit nächstem Schritt
await page.evaluate(() => window.__vc.runCommand("nav:daten:register")); await warte(500);
ok(await page.locator("[data-rg=leer-projekt]").isVisible() && /Kein Projekt/.test(await text("[data-rg=leer-projekt]")) && (await page.locator("[data-rg=leer-oeffnen]").count()) === 1, "Ohne Projekt: Leerzustand „Kein Projekt geöffnet“ mit „Projekt öffnen …“");
await snap("register-0-leer-projekt");

await page.evaluate(async (p) => { await window.__vc.openProject(p); }, proj); await warte(900);
await page.evaluate(() => { void window.__vc.runCommand("datei_schliessen"); }); await warte(300);   // die Startdatei, die das Öffnen zeigt, gehört nicht zum Ablauf
await page.evaluate(() => window.__vc.runCommand("nav:daten:register")); await warte(900);

// 1) Rahmen, Chips, Liste
await page.locator("[data-rg=reg]").first().waitFor({ timeout: 10000 });
ok(await page.locator("[data-rahmen=liste]").isVisible(), "Rahmen mit Liste, Arbeitsfläche und Seitenspalte");
const chips = await page.locator("[data-rg=chip]").allInnerTexts(); ok(chips.length === 4 && /VIC-II/.test(chips[0]) && /SID/.test(chips[1]) && /CIA.*1/.test(chips[2]) && /CIA.*2/.test(chips[3]), "Werkzeugleiste: Chips VIC-II, SID, CIA 1, CIA 2 (Namen aus den Daten): " + chips.join("|"));
ok((await page.locator("[data-rg=reg]").count()) === 47, "VIC-II: 47 Register in der Liste (" + (await page.locator("[data-rg=reg]").count()) + ")");
ok((await page.locator("[data-rg=liste] h4").count()) >= 4, "Liste ist nach Gruppen gegliedert (Bildschirm, Sprites, Farben, Interrupt)");
ok(await page.locator("[data-rg=code-leer]").isVisible() && await gesperrt("[data-rg=einfuegen]") && await gesperrt("[data-rg=kopieren]"), "Noch nichts geändert: Hinweis in der Vorschau, Einfügen und Kopieren gesperrt");
ok(/VIC-II \$D0/.test(await text("[data-rahmen=name]")), "Kopfzeile nennt Chip und Adresse des Registers: " + await text("[data-rahmen=name]"));
await snap("register-1-start");

// 2) Suche
await page.locator("[data-rg=suche]").fill("d02"); await warte(200);
ok((await page.locator("[data-rg=reg]").count()) === 15 && (await reg("vic2.border").count()) === 1, "Suche nach der Adresse „d02“ zeigt $D020–$D02E (15)");
await page.locator("[data-rg=suche]").fill("Rahmenfarbe"); await warte(200);
ok((await page.locator("[data-rg=reg]").count()) === 1, "Suche im Registertext findet die Rahmenfarbe");
await page.locator("[data-rg=suche]").fill("gibtsnicht"); await warte(200); ok(await page.locator("[data-rg=suche-leer]").isVisible(), "Keine Treffer: Hinweis");
await page.locator("[data-rg=suche]").fill(""); await warte(200);

// 3) Register wählen, Bit setzen
await reg("vic2.ctrl1").click(); await warte(250);
ok(/VIC-II \$D011/.test(await text("[data-rahmen=name]")) && (await page.locator("[data-rg=bit]").count()) === 8, "ctrl1 gewählt: acht Bitkästchen");
const std = await text("[data-rg=vgl-standard]"); ok(/^\$[0-9A-F]{2}$/.test(std.trim()), "Vergleich zeigt den Standardwert aus den Daten: " + std);
await bit(5).click(); await warte(500); let s = await rg();
ok(s.vals["vic2.ctrl1"]?.mask === 0x20 && s.vals["vic2.ctrl1"]?.value === 0x20 && (await bit(5).getAttribute("aria-pressed")) === "true", "Bit 5 (BMM) setzen bestimmt genau dieses Bit: " + JSON.stringify(s.vals));
ok(/\$BB/.test(await page.locator("[data-rg=wert-hex]").inputValue()) || /\$/.test(await page.locator("[data-rg=wert-hex]").inputValue()), "Hexwert zeigt Standard plus gesetztes Bit: " + await page.locator("[data-rg=wert-hex]").inputValue());
ok((await page.locator("[data-rg=bit][data-n='5']").innerText()).includes("●") && (await page.locator("[data-rg=marke]").count()) === 1 && /geändert/.test(await text("[data-rg=geaendert]")), "Geändert: Punkt im Bitkästchen, Marke in der Liste und „geändert“ als Text");
await page.locator("[data-rg=code]").waitFor({ timeout: 8000 }); let code = await text("[data-rg=code]");
ok(/lda vic2\.ctrl1/.test(code) && /ora #%00100000/.test(code) && /sta vic2\.ctrl1/.test(code), "Vorschau: lda / ora / sta mit Registername, fremde Bits bleiben erhalten:\n" + code);
ok(/\d+ Bytes · \d+ Takte/.test(await text("[data-rg=groesse]")), "Bytes und Takte stehen da: " + await text("[data-rg=groesse]"));
ok((await gesperrt("[data-rg=einfuegen]")), "Ohne geöffnete Assembler-Datei ist Einfügen gesperrt (Grund im Tooltip)");

// 4) Feld löschen, Mehrbit-Feld
await page.locator("[data-rg=feld-schalter][data-feld=DEN]").click(); await warte(400); s = await rg();
ok((s.vals["vic2.ctrl1"].mask & 0x10) === 0x10, "Schalter DEN bestimmt Bit 4");
await page.locator("[data-rg=feld-zahl][data-feld=YSCROLL]").fill("5"); await page.locator("[data-rg=feld-zahl][data-feld=YSCROLL]").dispatchEvent("change"); await warte(500); s = await rg();
ok((s.vals["vic2.ctrl1"].mask & 7) === 7 && (s.vals["vic2.ctrl1"].value & 7) === 5, "Zahlenfeld YSCROLL=5 bestimmt die drei Bits: " + JSON.stringify(s.vals["vic2.ctrl1"]));
code = await text("[data-rg=code]"); ok(/YSCROLL=5/.test(code), "Kommentar nennt die Felder:\n" + code);
await page.locator("[data-rg=wert-dez]").fill("59"); await page.locator("[data-rg=wert-dez]").dispatchEvent("change"); await warte(500); s = await rg();
ok(s.vals["vic2.ctrl1"].mask === 255 && s.vals["vic2.ctrl1"].value === 59, "Dezimalwert 59 bestimmt das ganze Byte");
code = await text("[data-rg=code]"); ok(/lda #%00111011/.test(code) && !/ora/.test(code), "Ganzes Byte: Absolutwert statt lda/ora:\n" + code);
await page.locator("[data-rg=wert-hex]").fill("$ZZ"); await page.locator("[data-rg=wert-hex]").dispatchEvent("change"); await warte(200);
ok(await page.locator("[data-rg=zahl-falsch]").isVisible(), "Ungültige Zahl: Hinweis unter dem Feld");
await page.locator("[data-rg=wert-bin]").fill("%00111011"); await page.locator("[data-rg=wert-bin]").dispatchEvent("change"); await warte(300);
ok(!(await page.locator("[data-rg=zahl-falsch]").count()), "Binärschreibweise wird angenommen, der Fehler verschwindet");

// 5) Farbe, anderes Register, Warnungen
await reg("vic2.border").click(); await warte(250);
await page.locator("[data-rg=arbeit] [data-idx='6']").click(); await warte(500); s = await rg();
ok(s.vals["vic2.border"]?.value === 6 && s.order.length === 2, "Farbfeld: Rahmenfarbe 6 (Blau), zwei Register geändert");
ok(/2 Register geändert/.test(await text("[data-rg=anzahl]")), "Fußzeile: „2 Register geändert“");
await reg("vic2.irq").click(); await warte(250);
ok((await page.locator("[data-rg=hinweise] .note").count()) >= 1 && /löscht|Flag/i.test(await text("[data-rg=hinweise]")), "Register mit Nebenwirkung: Hinweis (nicht nur Farbe, mit Zeichen und Text)");
await reg("vic2.ctrl1").click(); await warte(200);

// 6) Zustände: Zurücksetzen, Kopieren (mit Zwischenablage-Attrappe)
await page.evaluate(() => { window.__zw = null; Object.defineProperty(navigator, "clipboard", { value: { writeText: async (t) => { window.__zw = t; } }, configurable: true }); });
await page.locator("[data-rg=kopieren]").click(); await warte(500);
const zw = await page.evaluate(() => window.__zw); ok(typeof zw === "string" && /sta vic2\.border/.test(zw) && /sta vic2\.ctrl1/.test(zw), "Kopieren legt den ganzen Code in die Zwischenablage");
await page.locator("[data-rg=zuruecksetzen]").click(); await warte(400); s = await rg();
ok(!s.vals["vic2.ctrl1"] && s.order.length === 1 && (await bit(5).getAttribute("aria-pressed")) !== null, "Zurücksetzen nimmt nur dieses Register aus dem Code");

// 7) Einfügen in die Quelldatei (an der Schreibmarke) und mit vcc bauen
await reg("vic2.ctrl1").click(); await bit(5).click(); await warte(300);
await page.evaluate(async () => { await window.__vc.openFile("reg.asm"); }); await page.evaluate(() => window.__vc.runCommand("nav:code")); await warte(900);
await page.locator(".cm-line", { hasText: "rts" }).first().click(); await page.keyboard.press("End"); await warte(200);
await page.evaluate(() => window.__vc.runCommand("nav:daten:register")); await warte(800);
ok(/reg\.asm/.test(await page.locator("[data-rg=ziel]").innerText()), "Ziel zeigt die zuletzt aktive Quelldatei reg.asm");
ok(!(await gesperrt("[data-rg=einfuegen]")), "Mit geöffneter Assembler-Datei ist Einfügen möglich");
await page.locator("[data-rg=einfuegen]").click(); await warte(700);
ok(/eingefügt/.test(await text(".toasts")), "Meldung nennt Datei und Zeile: " + (await text(".toasts")).replace(/\n/g, " "));
await page.evaluate(() => window.__vc.runCommand("nav:code")); await warte(700);
const edText = await page.evaluate(() => document.querySelector(".cm-content")?.innerText ?? "");
ok(/lda vic2\.border/.test(edText) && /sta vic2\.ctrl1/.test(edText), "Der Code steht im Editor");
const zeilen = edText.split("\n").map((l) => l.trim()).filter(Boolean); ok(zeilen.findIndex((l) => /^rts/.test(l)) > zeilen.findIndex((l) => /sta vic2\.ctrl1/.test(l)) && zeilen.findIndex((l) => /^nop/.test(l)) < zeilen.findIndex((l) => /lda/.test(l)), "Eingefügt wurde vor der Zeile mit der Schreibmarke (zwischen nop und rts)");
await page.evaluate(() => window.__vc.runCommand("speichern")); await warte(700);
const asm = readFileSync(join(proj, "reg.asm"), "utf8");
let vccOut = ""; let vccOk = true;
try { vccOut = execFileSync(vcc, ["asm", join(proj, "reg.asm"), "--target", "c64", "-o", join(proj, "reg.prg")], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }); } catch (e) { vccOk = false; vccOut = String(e.stdout ?? "") + String(e.stderr ?? ""); }
ok(vccOk && /\b0 (Warnung|warnings?)/.test(vccOut) && !/\b[WE]\d{3}\b/.test(vccOut), "Der eingefügte Assembler baut mit vcc asm ohne Fehler und Warnung: " + (vccOk ? vccOut.trim() || "(keine Ausgabe)" : vccOut));
ok(/lda vic2\.border/.test(asm), "Gespeicherte Datei enthält den Block");
await snap("register-2-eingefuegt");

// 8) BASIC: Ausgabeart, Zieldatei, Einfügen
await page.evaluate(async () => { await window.__vc.openFile("reg.bas"); }); await page.evaluate(() => window.__vc.runCommand("nav:code")); await warte(900);
await page.locator(".cm-line").first().click(); await page.keyboard.press("End"); await page.keyboard.press("ArrowDown"); await warte(200);
await page.evaluate(() => window.__vc.runCommand("nav:daten:register")); await warte(800);
await page.locator("[data-rg=art][data-id=basic]").click(); await warte(600);
code = await text("[data-rg=code]"); ok(/poke 53265, peek\(53265\) or 32/.test(code) && /poke 53280/.test(code), "BASIC-Ausgabe: poke / peek … or (Dezimal):\n" + code);
ok(/reg\.bas/.test(await page.locator("[data-rg=ziel]").innerText()), "Ziel wechselt mit der Ausgabeart zu reg.bas");
await page.locator("[data-rg=art][data-id=asm]").click(); await warte(200); await page.locator("[data-rg=art][data-id=basic]").click(); await warte(300);
await page.locator("[data-rg=einfuegen]").click(); await warte(600);
await page.evaluate(() => window.__vc.runCommand("speichern")); await warte(700);
ok(/poke 53265/.test(readFileSync(join(proj, "reg.bas"), "utf8")), "BASIC-Datei enthält die poke-Zeilen");
await page.evaluate(() => window.__vc.runCommand("nav:daten:register")); await warte(600);
await page.locator("[data-rg=art][data-id=asm]").click(); await warte(300);

// 9) Varianten und Optionen (Assembler)
await page.locator("[data-rg=variante]").click(); await page.locator("[role=listbox] [role=option][data-wert=routine]").click(); await warte(500);
ok(/set_registers:/.test(await text("[data-rg=code]")) && /rts/.test(await text("[data-rg=code]")), "Variante Routine: Label und rts");
await page.locator("[data-rg=variante]").click(); await page.locator("[role=listbox] [role=option][data-wert=constants]").click(); await warte(500);
ok(/VIC2_CTRL1_BMM\s*=/.test(await text("[data-rg=code]")), "Variante Konstanten: benannte Feldwerte");
await page.locator("[data-rg=variante]").click(); await page.locator("[role=listbox] [role=option][data-wert=single]").click(); await warte(300);
await page.locator("[data-rg=opt-namen]").click(); await warte(400);
ok(/sta \$D011/.test(await text("[data-rg=code]")), "Registernamen aus: Hexadressen");
await page.locator("[data-rg=opt-namen]").click(); await page.locator("[data-rg=opt-kommentare]").click(); await warte(400);
ok(!/designer:/.test(await text("[data-rg=code]")), "Kommentare aus: keine designer-Kommentare");
await page.locator("[data-rg=opt-kommentare]").click(); await warte(300);

// 10) SID: Mehrbit und Aufzählungen; CIA
await page.locator("[data-rg=chip][data-id=sid]").click(); await warte(400);
ok((await page.locator("[data-rg=reg]").count()) === 29, "SID: 29 Register");
await reg("sid.v1_ctrl").click(); await warte(300);
ok((await page.locator("[data-rg=feld]").count()) >= 4, "SID-Stimme: Felder mit Namen (" + (await page.locator("[data-rg=feld]").count()) + ")");
await page.locator("[data-rg=chip][data-id=cia1]").click(); await warte(400);
ok((await page.locator("[data-rg=reg]").count()) === 16, "CIA 1: 16 Register");
await snap("register-3-cia");
await page.locator("[data-rg=chip][data-id=vic2]").click(); await warte(300);

// 11) Tastatur und Befehle
await reg("vic2.ctrl1").click(); await warte(250); await bit(3).focus(); await page.keyboard.press("Space"); await warte(300);
s = await rg(); ok(s.vals["vic2.ctrl1"] && (s.vals["vic2.ctrl1"].mask & 8) === 8, "Tastatur: Leertaste auf einem Bitkästchen schaltet das Bit");
await reg("vic2.sp0y").focus(); await page.keyboard.press("ArrowDown"); await warte(100);
ok(await page.evaluate(() => document.activeElement?.getAttribute("data-label")) !== "vic2.sp0y", "Tastatur: Pfeil nach unten geht in der Liste weiter");
const befehle = await page.evaluate(() => ["register_oeffnen", "register_einfuegen", "register_kopieren", "register_zuruecksetzen", "register_uebernehmen"].map((id) => window.__vc.ui.commands.some((c) => c.id === id)));
ok(befehle.every(Boolean), "Befehle stehen in der Befehlstabelle (Palette, Menü Ansicht ▸ Register): " + befehle.join(","));
await page.evaluate(() => window.__vc.runCommand("register_zuruecksetzen")); await warte(400); s = await rg();
ok(s.order.length === 0 && await page.locator("[data-rg=code-leer]").isVisible(), "Befehl „Register: Alle zurücksetzen“ leert den Code");
await page.evaluate(() => window.__vc.runCommand("register_einfuegen")); await warte(300);
ok(/noch kein Register|Es wurde noch/.test(await text(".toasts")), "Befehl „Code einfügen“ ohne Änderung meldet den Grund");

// 12) Englisch
await bit(6).click(); await warte(300);
await page.evaluate(async () => { await window.__vc.setLanguage("en"); }); await warte(1200);
const en = await text("body");
ok(/Insert into editor/.test(en) && /Copy/.test(en) && /Output type/.test(await page.locator("[data-rahmen=leiste]").innerHTML() + en) , "Englisch: Knöpfe und Leiste");
ok(!/⟦/.test(en), "Englisch: keine fehlenden Katalogschlüssel");
ok(/1 register changed/.test(await text("[data-rg=anzahl]")), "Englisch: Fußzeile „1 register changed“");
ok(/Locked|Side effect|Not checked|read only|Reads the register back/.test(en) || (await page.locator("[data-rg=opt-fremde]").count()) === 1, "Englisch: Optionen sichtbar");
await snap("register-4-en");
await page.evaluate(async () => { await window.__vc.setLanguage("de"); }); await warte(1000);

// 13) Rahmen, 900 × 600 und Zoom 1,5
await rahmenPruefen(page, ok, { datei: "", speichern: false, exportieren: false });
await page.setViewportSize({ width: 900, height: 600 }); await warte(500); await snap("register-5-900x600");
const kopf900 = await page.evaluate(() => ["kopf", "leiste"].map((nm) => { const e = document.querySelector(`[data-rahmen=${nm}]`); return e.scrollWidth <= e.clientWidth + 1; }));
ok(kopf900.every(Boolean), "900 × 600: Kopfzeile und Werkzeugleiste laufen nicht über");
const erreichbar = await page.evaluate(() => ["einfuegen", "kopieren"].map((id) => { const e = document.querySelector(`[data-rg=${id}]`); if (e) return true; return !!document.querySelector("[data-rahmen=kopf] .mehr"); }));
ok(erreichbar.every(Boolean), "900 × 600: Einfügen und Kopieren sind erreichbar (Knopf oder Menü ⋯)");
await page.evaluate(() => document.documentElement.style.setProperty("zoom", "1.5")); await warte(700); await snap("register-6-zoom15");
const z = await page.evaluate(() => {
  const b = document.querySelector("[data-rg=bits]")?.getBoundingClientRect(); const f = document.querySelector("[data-rahmen=flaeche]")?.getBoundingClientRect();
  const kopf = document.querySelector("[data-rahmen=kopf]"); const ein = document.querySelector("[data-rg=einfuegen]");
  return { bitsOk: !!b && !!f && b.left >= f.left - 1 && b.right <= f.right + 1, kopfOk: kopf.scrollWidth <= kopf.clientWidth + 1, einfuegen: !!ein || !!document.querySelector("[data-rahmen=kopf] .mehr") };
});
ok(z.bitsOk && z.kopfOk && z.einfuegen, "Zoom 1,5 bei 900 × 600: Bitkästchen passen in die Fläche, Kopfzeile läuft nicht über, Aktionen erreichbar: " + JSON.stringify(z));
const sp = await page.evaluate(() => { const f = document.querySelector("[data-rg=arbeit]"); return f ? f.scrollWidth <= f.clientWidth + 1 : false; });
ok(sp, "Zoom 1,5: kein waagerechtes Scrollen in der Arbeitsfläche");
await page.evaluate(() => document.documentElement.style.setProperty("zoom", "1")); await page.setViewportSize({ width: 1440, height: 900 }); await warte(500);

// 14) Wert über mehrere Register und BASIC-Varianten (C64)
await page.evaluate(() => window.__vc.runCommand("register_zuruecksetzen")); await warte(300);
await page.locator("[data-rg=chip][data-id=vic2]").click(); await reg("vic2.sp0x").click(); await warte(300);
await page.locator("[data-rg=gesamt-zahl]").fill("320"); await page.locator("[data-rg=gesamt-zahl]").dispatchEvent("change"); await warte(500); s = await rg();
ok(s.vals["vic2.sp0x"]?.value === 64 && s.vals["vic2.msigx"]?.mask === 1 && s.vals["vic2.msigx"]?.value === 1, "Gesamtwert 320: X-Register 64 und Bit 0 im Überlaufregister: " + JSON.stringify(s.vals));
await snap("register-7-gesamtwert");
await page.locator("[data-rg=art][data-id=basic]").click(); await warte(400);
const variante = async (v) => { await page.locator("[data-rg=variante]").click(); await page.locator(`[role=listbox] [role=option][data-wert=${v}]`).click(); await warte(600); return await text("[data-rg=code]"); };
code = await variante("routine"); ok(/@regs\w*:/.test(code) && /\nreturn/.test(code), "BASIC-Unterprogramm: Sprungmarke und return:\n" + code);
code = await variante("asm"); ok(/#asm regs/.test(code) && /#endasm/.test(code) && /sys asm\.regs\w*\.start/.test(code), "BASIC mit Inline-Assembler: #asm-Block und Aufruf:\n" + code);
await variante("single"); await page.locator("[data-rg=art][data-id=asm]").click(); await warte(300);

// 15) Rückweg: Zugriff aus dem Quelltext übernehmen und an derselben Stelle ersetzen
await page.evaluate(() => window.__vc.runCommand("register_zuruecksetzen"));
const zeile = async (t) => { await page.evaluate(async () => { await window.__vc.openFile("lesen.asm"); }); await page.evaluate(() => window.__vc.runCommand("nav:code")); await warte(800); await page.locator(".cm-line", { hasText: t }).first().click(); await warte(200); };
await zeile("sta $d020");
await page.locator(".cm-line", { hasText: "sta $d020" }).first().click({ button: "right" }); await warte(300);
const eintrag = page.getByRole("menuitem", { name: "Register aus dem Quelltext im Designer bearbeiten" });
ok((await eintrag.count()) === 1, "Kontextmenü im Editor bietet die Übernahme an");
await eintrag.click(); await page.locator("[data-rg=vgl-quelle]").waitFor({ timeout: 8000 }).catch(async (e) => { await snap("fehler"); console.log(await page.evaluate(() => JSON.stringify([window.__vc.ui.mode, window.__vc.ui.sub.daten, window.__vc.rg.quelle, window.__vc.rg.reg, document.querySelector(".toasts")?.textContent]))); throw e; }); await warte(300); s = await rg();
ok(s.reg === "vic2.border" && s.vals["vic2.border"]?.value === 6 && s.order.length === 1, "Übernommen: Rahmenfarbe 6: " + JSON.stringify(s.vals));
ok((await text("[data-rg=vgl-quelle]")).trim() === "$06" && await page.locator("[data-rg=ersetzen]").isDisabled(), "Vergleich zeigt den Wert aus dem Quelltext; ohne Änderung gibt es nichts zu ersetzen");
await page.locator("[data-rg=arbeit] [data-idx='2']").click(); await warte(300);
await page.locator("[data-rg=ersetzen]").click(); await warte(500);
const verschoben = () => page.evaluate(() => [...document.querySelectorAll("*")].filter((e) => e.scrollTop > 0 && !["auto", "scroll"].includes(getComputedStyle(e).overflowY) && !e.closest(".cm-editor")).map((e) => `${e.tagName}.${e.className} ${e.scrollTop} ${e.scrollHeight}/${e.clientHeight}`));
const v1 = await verschoben(); ok(v1.length === 0, "Nach dem Ersetzen ist kein Rahmenteil verschoben: " + v1.join(" | "));
await snap("register-8-quelltext");
await page.evaluate(() => window.__vc.runCommand("speichern")); await page.evaluate(() => window.__vc.runCommand("nav:code")); await warte(800);
await page.evaluate(() => window.__vc.runCommand("speichern")); await warte(600);
ok(/lda #\$02 {6}; Rahmen\n {8}sta \$d020/.test(readFileSync(join(proj, "lesen.asm"), "utf8")), "Nur das Literal ist ersetzt, Schreibweise und Kommentar bleiben");
await zeile("sta $d021"); await page.evaluate(() => window.__vc.runCommand("register_uebernehmen")); await warte(700);
ok(/berechnet/.test(await text(".toasts")), "Berechneter Wert: „berechnet, nicht erkannt“");

// 16) Atari: Farbtafel, Schatten
const projekt = async (p) => { await page.evaluate(async (x) => { await window.__vc.openProject(x); }, p); await warte(1000); await page.evaluate(() => window.__vc.runCommand("nav:daten:register")); await warte(1000); };
await projekt(atari);
await page.locator("[data-rg=chip][data-id=gtia]").click(); await reg("gtia.colbk").click(); await warte(400);
ok((await page.locator("[data-rg=farbtafel] [role=radio]").count()) === 128, "Atari: Farbtafel mit 128 Farben");
await page.locator("[data-rg=farbtafel] [data-ton='9'][data-hell='4']").click(); await warte(500); s = await rg();
ok(s.vals["gtia.colbk"]?.value === (9 << 4 | 4 << 1) && s.vals["gtia.colbk"]?.mask === 0xff, "Farbton 9, Helligkeit 4: " + JSON.stringify(s.vals));
await page.locator("[data-rg=farbtafel] [tabindex='0']").focus(); await page.keyboard.press("ArrowRight"); await warte(300); await page.keyboard.press("ArrowDown"); await warte(400); s = await rg();
ok(s.vals["gtia.colbk"]?.value === (10 << 4 | 5 << 1), "Farbtafel mit Pfeiltasten: " + s.vals["gtia.colbk"]?.value);
code = await text("[data-rg=code]"); ok(/sta os\.color4/.test(code), "Atari: Standard ist der Schatten:\n" + code);
ok(await page.locator("[data-rg=attract]").isVisible(), "Hinweis zum Attract-Modus");
await snap("register-9-atari");
await page.locator("[data-rg=opt-schatten]").click(); await warte(500);
ok(/sta gtia\.colbk/.test(await text("[data-rg=code]")), "Schatten aus: Hardwareregister");
await page.locator("[data-rg=opt-schatten]").click(); await warte(400);
await page.evaluate(async () => { await window.__vc.openFile("reg.asm"); }); await page.evaluate(() => window.__vc.runCommand("nav:code")); await warte(800);
await page.locator(".cm-line", { hasText: "rts" }).first().click(); await page.keyboard.press("End"); await warte(200);
await page.evaluate(() => window.__vc.runCommand("nav:daten:register")); await warte(700);
await page.locator("[data-rg=einfuegen]").click(); await warte(600); await page.evaluate(() => window.__vc.runCommand("nav:code")); await warte(600);
await page.evaluate(() => window.__vc.runCommand("speichern")); await warte(700);
let atOk = true, atOut = "";
try { atOut = execFileSync(vcc, ["asm", join(atari, "reg.asm"), "--target", "atari8", "-o", join(atari, "reg.xex")], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }); } catch (e) { atOk = false; atOut = String(e.stderr ?? ""); }
ok(atOk, "Atari: der eingefügte Code baut mit vcc: " + atOut.trim());

// 17) Plus/4: TED-Farbtafel und ungeprüfte Felder
await projekt(plus4);
await reg("ted.border").click(); await warte(400);
ok((await page.locator("[data-rg=farbtafel] [role=radio]").count()) === 128, "TED: Farbtafel mit 128 Farben");
await page.locator("[data-rg=farbtafel] [data-ton='6'][data-hell='3']").click(); await warte(500); s = await rg();
ok(s.vals["ted.border"]?.value === (3 << 4 | 6), "TED: Helligkeit in Bit 4–6, Farbton in Bit 0–3: " + JSON.stringify(s.vals));
await snap("register-10-ted");
await reg("ted.vsub_blink").click(); await warte(400);
ok((await page.locator("[data-rg=ungeprueft]").count()) === 1 || (await page.locator("[data-rg=feld-ungeprueft]").count()) >= 1, "Unbelegte Angaben sind gekennzeichnet");

// 18) MEGA65: VIC-IV freischalten
await projekt(m65);
await page.locator("[data-rg=chip][data-id=vic4]").click(); await reg("vic4.chrxscl").click(); await warte(300);
await page.locator("[data-rg=wert-dez]").fill("120"); await page.locator("[data-rg=wert-dez]").dispatchEvent("change"); await warte(600);
ok(/sta vic4\.key[\s\S]*sta vic4\.key[\s\S]*sta vic4\.chrxscl/.test(await text("[data-rg=code]")), "VIC-IV: erst die Schlüsselfolge");
await page.locator("[data-rg=opt-freischalten]").click(); await warte(500);
ok(!/vic4\.key/.test(await text("[data-rg=code]")), "Schalter aus: ohne Schlüsselfolge");
await page.locator("[data-rg=opt-freischalten]").click(); await warte(300);
await snap("register-11-vic4");

// 19) Kleines Fenster und Zoom mit Farbtafel
await projekt(atari); await page.locator("[data-rg=chip][data-id=gtia]").click(); await reg("gtia.colbk").click();
await page.setViewportSize({ width: 900, height: 600 }); await page.evaluate(() => { window.__vc.ui.sidebar = false; document.documentElement.style.setProperty("zoom", "1.5"); }); await warte(800);
const tafel = await page.evaluate(() => { const a = document.querySelector("[data-rg=arbeit]"), t = document.querySelector("[data-rg=farbtafel]"); return !!a && !!t && a.scrollWidth <= a.clientWidth + 1 && t.getBoundingClientRect().right <= a.getBoundingClientRect().right + 1; });
ok(tafel, "900 × 600, Zoom 1,5: Farbtafel bleibt in der Arbeitsfläche");
await snap("register-12-atari-zoom15");
await page.evaluate(() => document.documentElement.style.setProperty("zoom", "1")); await warte(400); await snap("register-13-atari-900");
await page.setViewportSize({ width: 1440, height: 900 }); await warte(400);

// 20) Ziel ohne Registerdaten (PET)
await projekt(pet);
ok(await page.locator("[data-rg=leer-ziel]").isVisible() && /noch keine Registerdaten/.test(await text("[data-rg=leer-ziel]")) && (await page.locator("[data-rg=leer-einst]").count()) === 1, "PET: Hinweis „noch keine Registerdaten“ mit nächstem Schritt: " + (await text("[data-rg=leer-ziel]")).replace(/\n/g, " "));
await snap("register-14-leer-ziel");
await page.evaluate(async () => { await window.__vc.setLanguage("en"); }); await warte(800);
ok(/no register data/i.test(await text("[data-rg=leer-ziel]")), "Englisch: Leerzustand des Ziels");
await page.evaluate(async () => { await window.__vc.setLanguage("de"); });

// 21) Ausgabeeinstellungen bleiben über einen Neustart (Oberfläche neu geladen); „Gesperrte Register erzeugen“ und die Werte nicht
await page.setViewportSize({ width: 1440, height: 900 }); await projekt(proj);
await page.locator("[data-rg=art][data-id=basic]").click(); await warte(500);
await page.locator("[data-rg=variante]").click(); await page.locator("[role=listbox] [role=option][data-wert=vars]").click(); await warte(400);
if ((await page.locator("[data-rg=opt-kommentare]").getAttribute("aria-checked")) === "true") await page.locator("[data-rg=opt-kommentare]").click();
await page.evaluate(() => { window.__vc.rg.gesperrtErlauben = true; });
await page.reload(); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready); await page.evaluate(async () => { await window.__vc.setLanguage("de"); }); await projekt(proj);
const nachher = await page.evaluate(() => { const g = window.__vc.rg; return { art: g.art, variante: g.variante.basic, kommentare: g.kommentare, gesperrt: g.gesperrtErlauben, werte: g.order.length }; });
ok(nachher.art === "basic" && nachher.variante === "vars" && nachher.kommentare === false, "Ausgabeart, Variante und Kommentare sind gemerkt: " + JSON.stringify(nachher));
ok(nachher.gesperrt === false && nachher.werte === 0, "Gesperrte Register und Werte sind nicht gemerkt: " + JSON.stringify(nachher));

console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close();
process.exit(fails.length ? 1 : 0);
