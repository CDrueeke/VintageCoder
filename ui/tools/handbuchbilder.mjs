// SPDX-License-Identifier: GPL-3.0-or-later
// Handbuchbilder aus der neuen Oberfläche: Playwright (WebKit) über die Prüfbrücke gegen den echten Kern, 1600×1007, Deutsch, dunkel, ohne Marken.
// Jede Szene hat die Kennung aus docs/handbuch/bilder/manifest.json; geschrieben wird `<Ausgabe>/<kennung>.png` (nie in docs/ – die Übernahme ins Handbuch ist eine eigene Entscheidung).
// Aufruf: node tools/handbuchbilder.mjs <Ausgabe> <Arbeitsordner> [kennung …]
//   Arbeitsordner: wird angelegt und mit Kopien der Beispielprojekte gefüllt. Kern mit eigenem HOME, VC_NO_WIZARD=1, VC_TEST_FAKE_DEBUG=1 (Debug-Bilder sind Beispielansichten ohne Emulator),
//   VC_TESTBRIDGE=17420 VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1; Vite mit VC_CSP=release auf Port 1420. Siehe ui/tools/handbuchbilder.sh.
import { webkit } from "playwright";
import { execFileSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { auswahlSetzen } from "./rahmen-pruefen.mjs";
const [out, arbeit, ...nur] = process.argv.slice(2);
// Ports (Vorgabe 1420/17420) lassen sich umstellen, wenn eine andere Sitzung sie belegt
const URL = `http://127.0.0.1:${process.env.HB_PORT ?? 1420}/?bridge=${process.env.HB_BRIDGE ?? 17420}`;
// Sprache der Bilder: HB_SPRACHE=de (Vorgabe) oder en; Beschriftungen, nach denen Szenen suchen, kommen aus dem Katalog der gewählten Sprache
const SPRACHE = process.env.HB_SPRACHE === "en" ? "en" : "de";
const KATALOG = Object.fromEntries(readFileSync(resolve(import.meta.dirname, `../../crates/vc-i18n/catalog/${SPRACHE}/ui.ftl`), "utf8").split(/\r?\n/).map((z) => z.match(/^([a-z0-9_.-]+)\s*=\s*(.*)$/)).filter(Boolean).map((m) => [m[1], m[2]]));
const T = (k) => KATALOG[k] ?? k;
if (!out || !arbeit) { console.error("Aufruf: node tools/handbuchbilder.mjs <Ausgabe> <Arbeitsordner> [kennung …]"); process.exit(2); }
mkdirSync(out, { recursive: true });
const EX = resolve(import.meta.dirname, "../../examples"); const P = (n) => join(arbeit, n); const VORLAGEN = resolve(import.meta.dirname, "../../tools/paket-vorlagen");
if (existsSync(arbeit)) rmSync(arbeit, { recursive: true, force: true });
for (const [von, nach] of [["c64/programmtest", "tests"], ["c64/jumprun", "jumprun"], ["c64/musik", "music"], ["c64/figur", "sprites"], ["c64/jumprun", "gfx"], ["mega65/hello", "pal65"], ["c64/hello_basic", "basic"], ["atari/musik", "amusic"], ["atari/figur", "pmg"], ["mega65/hello", "play"], ["mega65/hello", "hello65"], ["atari/hello", "acolor"], ["c64/hello", "hello"], ["../testdata/beispiele/c64/basic_langenamen", "langnamen"], ["c64/troxx", "troxx"], ["c64/muenzpfad", "muenzpfad"], ["c64/jumprun", "todoproj"], ["../testdata/beispiele/atari/turbo_basic", "turbo"], ["../testdata/beispiele/atari/gfx_demo", "agfx"]]) { cpSync(join(EX, von), P(nach), { recursive: true });
  // englische Bilder mit englischen Beispieltexten: der Spiegel examples/en überlagert die übersetzten Dateien
  if (process.env.HB_SPRACHE === "en" && existsSync(join(EX, "en", von))) cpSync(join(EX, "en", von), P(nach), { recursive: true }); }
cpSync(join(P("basic"), "hello_basic.bas"), P("sprites/hello_basic.bas"));
// Zeichensatz (hires, Vorlage des Systems), Palette und PLAY-Song gibt es in keinem Beispiel: wie im Handbuch mit vcc anlegen
const VCC = resolve(import.meta.dirname, "../../target/debug/vcc"); const neu = (n, ...a) => execFileSync(VCC, ["media", "new", ...a], { cwd: P(n), stdio: "ignore" });
cpSync(resolve(import.meta.dirname, "../../testdata/beispiele/c64/gfx_demo/graphics/font.vcchar"), P("gfx/graphics/font.vcchar"));   // selbst gemalter Satz, keine ROM-Zeichen im Handbuch
neu("pal65", "pal", "--profile", "mega65.palette");
cpSync(resolve(import.meta.dirname, "../../testdata/beispiele/mega65/play_demo/music"), P("play/music"), { recursive: true });
cpSync(join(VORLAGEN, "c64/basic_test"), P("basictest"), { recursive: true });
const einstSeite = async (seite) => { if (!(await page.locator("[data-es=pagebtn]").count())) { await page.locator("[data-act=einstellungen]").click(); await w(600); } await page.locator(`[data-es=pagebtn][data-s=${seite}]`).click(); await w(700); };
const ersteZeile = (datei, muster) => readFileSync(P(datei), "utf8").split("\n").findIndex((z) => muster.test(z)) + 1;
const browser = await webkit.launch(); const ctx = await browser.newContext({ viewport: { width: 1600, height: 1007 }, colorScheme: "dark" }); const page = await ctx.newPage();
const ergebnis = []; const w = (ms = 500) => page.waitForTimeout(ms);
const V = (f, x) => Promise.race([page.evaluate(f, x), new Promise((_, rej) => setTimeout(() => rej(new Error("Zeitüberschreitung in page.evaluate: " + String(f).slice(0, 120))), 90000))]);
const L = SPRACHE;
const neutral = () => V(() => { const r = /(\/private)?\/tmp\/vc-demo\.\w+/g; for (const e of document.querySelectorAll("input, textarea")) if (e.value.match(r)) e.value = e.value.replace(r, "/tmp/demo"); const t = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT); for (let n; (n = t.nextNode());) if (n.nodeValue.match(r)) n.nodeValue = n.nodeValue.replace(r, "/tmp/demo"); });
const zeigen = async (id, f) => {
  if (nur.length && !nur.includes(id)) return;
  try { const r = await f(); if (!r?.fertig) { await page.mouse.move(5, 5); await w(450); await V(() => { window.__vc.ui.toasts.splice(0); }); await w(100); await V(() => { for (const e of document.querySelectorAll("input, textarea")) if (/\/tmp\/vc-demo\.\w+/.test(e.value)) e.value = e.value.replace(/(\/private)?\/tmp\/vc-demo\.\w+/g, "/tmp/demo"); });   // auch in Eingabefeldern
    await V(() => { const k = document.querySelector('[data-area=kopf], header, .titlebar') ?? document.body; const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT); for (let n; (n = w.nextNode());) if (/\/tmp\/vc-demo\.\w+|\/private\/tmp\/vc-demo\.\w+/.test(n.nodeValue)) n.nodeValue = n.nodeValue.replace(/(\/private)?\/tmp\/vc-demo\.\w+/g, "/tmp/demo"); });
  await (r?.crop ?? page).screenshot({ path: join(out, id + ".png") }); } ergebnis.push([id, "ok"]); console.log("ok:", id); }
  catch (e) { await page.screenshot({ path: join(out, "_fehler-" + id + ".png") }).catch(() => {}); ergebnis.push([id, "FEHLER " + String(e.message).split("\n")[0]]); console.log("FEHLER:", id, String(e.message).split("\n")[0]); }
  if (process.env.HB_MODUS !== "assistent") await page.keyboard.press("Escape").catch(() => {});   // im Assistenten würde Esc ihn abbrechen
  await w(150);
};
const start = async () => { await page.addInitScript(() => { try { localStorage.setItem("ed-hilfe", "sofort"); } catch { /* weiter */ } });   // Befehlshilfe sofort: Standard ist „Mit Alt / Option“ (siehe e2e-befehlshilfe)
await page.goto(URL); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready); await V(async (l) => { await window.__vc.setLanguage(l); window.__vc.setTheme("dark"); }, L); await w(500); };
const projekt = async (n, datei) => {
  let fertig = false; const pr = V(async ([p, f]) => {
    // Ursache der „Szene geht nur einzeln“-Fehler: ein von Vorszenen geänderter Song/Sprite/… ist „dirty“, dann stellt openFile nur eine unsichtbare Rückfrage (x.ask) und öffnet nichts: Zustand der Editoren zurücksetzen
    for (const k of ["tk", "sp", "bs", "kc", "kt", "pal", "dk"]) { const v = window.__vc[k]; if (v) { if (v.view) v.view.dirty = false; v.ask = null; } }
    await window.__vc.openProject(p); if (f) await window.__vc.openFile(f); }, [P(n), datei]).finally(() => { fertig = true; });
  pr.catch(() => {}); let zn = 0;
  while (!fertig) { await w(400); if (++zn === 40) { console.log("HAENGER projekt", zn, await page.locator("dialog[open]").allInnerTexts().catch(() => "?")); await page.screenshot({ path: join(out, "_haenger.png") }).catch(() => {}); } const d = page.locator("dialog[open] button, [data-ask=discard]").filter({ hasText: /^Verwerfen$|^Nicht speichern$|Änderungen verwerfen|^Discard$|^Don't save$/ }); if (await d.count().catch(() => 0)) await d.first().click().catch(() => {}); }
  await pr; await w(900);
  // Der Wechsel zwischen Projekten kann das zuletzt geöffnete Editorfenster nachträglich zurücksetzen (Sprite/Song „nicht geöffnet“): Datei nach kurzer Ruhe ein zweites Mal öffnen (idempotent)
  if (datei) { await V(async (f) => { await window.__vc.openFile(f); }, datei); await w(500); } };
const nav = (id) => V(async (i) => { await window.__vc.runCommand(i); }, id).then(() => w(500));
// Hilfen für den Debugger im Rahmen (Formulare hinter „+“, Disassembly nur in „Code + Disassembly“, Momentaufnahme im Dialog)
const offen = async (knopf, feld) => { if (!(await page.locator(`[data-dbg=${feld}]`).count())) { await page.locator(`[data-dbg=${knopf}]`).click(); await w(200); } };
const disasmAn = async () => { await page.locator("[data-dbg=ansicht-codedis]").click().catch(() => {}); await w(400); };
const momentHalt = async () => { if (await page.locator("[data-dbg=pause]").isEnabled().catch(() => false)) { await page.locator("[data-dbg=pause]").click(); await page.waitForSelector("[data-dbg=register]", { timeout: 30000 }); await w(400); } };   // ein Haltepunkt mit falscher Bedingung lässt die Attrappe weiterlaufen: für Schnappschuss und Formular erst anhalten
const momentAuf = async () => { await momentHalt(); if (!(await page.locator("[data-dbg=erkennen]").isVisible())) { await page.locator("[data-dbg=moment-auf]").click(); await w(400); } };
const abschnitt = (sel) => page.locator(sel).first().locator(sel.includes("register") ? "xpath=ancestor::section[1]" : sel.includes("erkennen") ? "xpath=ancestor::dialog[1]" : "xpath=.");
const zeile = async (text) => { const l = page.locator(".cm-line", { hasText: text }).first(); await l.scrollIntoViewIfNeeded(); return l; };

if (process.env.HB_MODUS === "echt") {
  // Debugger mit echtem Emulator (kein Attrappen-Zustand): Programm laufen lassen und anhalten, dann zeigen Register, Speicher und Bild wirkliche Werte
  await start();
  const bauen = async () => { await nav("bauen"); await page.waitForFunction(() => !window.__vc.bs?.running, null, { timeout: 60000 }).catch(() => {}); await w(2000); };
  const sitzung = async (n, f, sek = 4000) => { await projekt(n, f); await nav("nav:code"); await bauen(); await nav("nav:debug"); await page.locator("[data-dbg=start]").click(); await page.waitForSelector("[data-dbg=pause]", { timeout: 90000 }); await w(sek); await page.locator("[data-dbg=pause]").click(); await page.waitForSelector("[data-dbg=register]", { timeout: 30000 }); await page.mouse.move(5, 5); await w(2000); await V(() => { window.__vc.ui.toasts.splice(0); }); };
  const beobachte = async (was) => { for (const a of was) { await offen("beob-plus", "beob"); await page.locator("[data-dbg=beob]").fill(a); await page.locator("[data-dbg=beob]").press("Enter"); await w(500); } await page.mouse.move(5, 5); await w(500); };
  // Formulare liegen hinter dem „+“ (Rahmen, Etappe 2); Disassembly nur in der Ansicht „Code + Disassembly“; Momentaufnahme im Dialog
  const bild = async () => { await page.locator("[data-dbg=bild-neu]").click().catch(() => {}); await w(3000); };
  await zeigen("debug-ueberblick", async () => { await sitzung("jumprun", "jumprun.asm", 14000); await bild(); });
  await zeigen("live-bild", async () => ({ crop: page.locator("[data-rahmen=seite] section.kasten").first() }));   // Kasten Bildschirm der Seitenspalte
  await page.locator("[data-dbg=ende]").click().catch(() => {}); await w(1500);
  await zeigen("ui-modus-debug", async () => { await sitzung("tests", "programmtest.asm", 7000); });
  await zeigen("debug-pc-zeile", async () => { await disasmAn(); return { crop: page.locator("[data-dbg=disasm]") }; });
  await zeigen("debug-disassembler", async () => { await disasmAn(); return { crop: page.locator("[data-dbg=disasm]") }; });
  await zeigen("debug-register", async () => ({ crop: abschnitt("[data-dbg=register]") }));
  await zeigen("debug-speicher", async () => ({ crop: page.locator("section.speicher") }));   // ganze Ablage mit Reitern
  await zeigen("debug-beobachten", async () => { await beobachte(["a", "x", "$d020"]); return { crop: page.locator("[data-rahmen=liste]") }; });
  await zeigen("debug-bedingung", async () => { await offen("punkt-plus", "adr"); await page.locator("[data-dbg=adr]").fill("$080D"); await page.locator("[data-dbg=bed]").fill("($fb) == 9"); await page.locator("[data-dbg=punkt-neu]").click(); await w(900); await offen("punkt-plus", "adr"); await page.locator("[data-dbg=adr]").fill(""); return { crop: page.locator("[data-rahmen=liste]") }; });
  await zeigen("debug-momentaufnahme", async () => { await momentAuf(); await page.locator("[data-dbg=erkennen]").click(); await w(2000); return { crop: abschnitt("[data-dbg=erkennen]") }; });
  await page.locator("[data-dbg=ende]").click().catch(() => {}); await w(1500);
  await zeigen("debug-test-sitzung", async () => { await projekt("tests", "programmtest.asm"); await nav("nav:code"); await nav("bauen"); await page.waitForFunction(() => !window.__vc.bs?.running, null, { timeout: 60000 }).catch(() => {}); await w(2500); await V(async () => { await window.__vc.runCommand("tests_ausfuehren"); }); await w(4000); await V(() => { window.__vc.ed.dock = "tests"; }); await w(800); await page.getByText(/^next_color: /).first().click(); await w(500); await page.locator("[data-tests=debuggen]").click(); await page.waitForSelector("[data-dbg=register]", { timeout: 90000 }); await page.waitForSelector("[data-dbg=register]", { timeout: 60000 }); await w(300); await page.mouse.move(5, 5); await V(() => { window.__vc.ui.toasts.splice(0); }); });
} else if (process.env.HB_MODUS === "assistent") {
  // Erstkonfiguration in einem Kern ohne Einstellungen: Startbild und die Schritte des Einrichtungsassistenten
  await start(); await zeigen("start-splash", async () => { await page.goto(`${URL}&splash=1`); await page.waitForSelector("[data-splash]"); await page.waitForFunction((t) => document.querySelector("[data-splash] p")?.textContent?.trim() === t, KATALOG["splash-text"].trim(), { timeout: 5000 }).catch(() => {}); });   // die Sprache lädt kurz nach dem Startbild nach
  await start(); await w(1200);   // der Assistent öffnet sich nicht von selbst: die Willkommenskarte der Startseite startet ihn
  await page.locator("[data-start=welcome-setup]").click({ timeout: 15000 }); await w(800);
  await page.waitForSelector("[data-wz=assistent]", { timeout: 20000 });
  const THEMEN = [["assistent-design", "design"], ["assistent-systeme", "systems"], ["assistent-toolchain", "toolchain"], ["assistent-projekte", "projects"], ["assistent-zusammenfassung", "summary"]];
  const weg = page.locator("[data-wz=weg-schnell]"); await zeigen("assistent-weg-waehlen", async () => { await w(300); });
  if (await weg.count()) { await weg.click(); await w(400); }
  for (const [id, thema] of THEMEN) {
    for (let i = 0; i < 8 && !(await page.locator(`[data-wz=thema-${thema}]`).isVisible().catch(() => false)); i++) { await page.locator("[data-wz=weiter]").click().catch(() => {}); await w(500); }
    await zeigen(id, async () => { await w(400); });
  }
  await page.locator("[data-wz=uebernehmen]").click().catch(() => {}); await page.waitForSelector("[data-wz=angewandt]", { timeout: 20000 }).catch(() => {});
  await page.locator("[data-wz=weiter]").click().catch(() => {}); await w(500);
  await zeigen("assistent-fertig", async () => { await w(300); });
} else {
await start();
await zeigen("willkommen-seite", async () => { await w(300); });
await zeigen("neues-projekt-dialog", async () => { await nav("projekt_neu"); await w(900); });
await page.keyboard.press("Escape"); await w(200);
await projekt("jumprun", "jumprun.asm");
await zeigen("editor-syntax", async () => { await V(() => { window.__vc.ed.dock = null; }); });
await zeigen("editor-hilfe-f1", async () => { await V(async () => { await window.__vc.runCommand("nav:code"); await window.__vc.openFile("jumprun.asm"); window.__vc.ed.dock = null; }); await w(600); await page.locator(".cm-content").click(); await V(async () => { await window.__vc.runCommand("gehe_zu_zeile"); }); await w(300); await page.keyboard.type(String(ersteZeile("jumprun/jumprun.asm", /^\s+jsr /))); await page.keyboard.press("Enter"); await w(300); const mn = page.locator(".tok-mnemonic", { hasText: "jsr" }).first(); await mn.scrollIntoViewIfNeeded(); await mn.click(); await w(300); await V(async () => { await window.__vc.runCommand("hilfe"); }); await w(1200); await page.mouse.move(5, 5); await w(300); });   // F1 = Befehl „hilfe“: öffnet die Hilfeseite zum Wort am Cursor
await page.mouse.move(5, 5); await w(300);
await zeigen("editor-suchen", async () => { await page.locator(".cm-content").click(); await page.keyboard.press("Meta+f"); await page.keyboard.type("jsr"); await w(400); });
await zeigen("editor-gehe-zu", async () => { await nav("gehe_zu_zeile"); });
await zeigen("editor-kontextmenue", async () => { await projekt("basic", "hello_basic.bas"); await V(async () => { await window.__vc.openFile("hello_basic.bas"); await window.__vc.runCommand("nav:code"); }); await w(900); const l = page.locator(".cm-line").nth(30); await l.click({ button: "right" }); await w(400); });
await page.keyboard.press("Escape"); await projekt("jumprun", "jumprun.asm");
await zeigen("editor-vervollstaendigung", async () => { await page.locator(".cm-content").click(); await page.keyboard.press("Meta+ArrowDown"); await page.keyboard.type("\n  lda"); await w(900); });
await page.keyboard.press("Escape"); for (let i = 0; i < 8; i++) await page.keyboard.press("Meta+z"); await w(300);   // die Szene darf den Text nicht verändern
await zeigen("befehlspalette", async () => { await V(() => { window.__vc.ui.palette = true; }); await w(400); });
await V(() => { window.__vc.ui.palette = false; });
await zeigen("bauprotokoll", async () => { await nav("bauen"); await page.waitForFunction(() => !window.__vc.bs?.running, null, { timeout: 60000 }).catch(() => {}); await w(1500); await V(() => { window.__vc.ed.dock = "output"; }); await w(600); });
await zeigen("ui-gesamt", async () => { await V(() => { window.__vc.ui.panel = true; window.__vc.ed.dock = "output"; }); await w(700); });   // mit Ablage (Ausgabe) und Panel Maschine
await zeigen("panel-maschine", async () => ({ crop: page.locator("[data-area=panel]") }));
await zeigen("probleme-panel", async () => { await V(() => { window.__vc.ed.dock = "problems"; }); });
await V(() => { window.__vc.ed.dock = null; });
await zeigen("projekt-uebersicht", async () => { await nav("nav:projekt:uebersicht"); });
await zeigen("projekt-einstellungen", async () => { await nav("nav:projekt:allgemein"); });
await zeigen("einstellungen", async () => { await page.locator("[data-act=einstellungen]").click(); await w(600); await page.locator("[data-es=pagebtn][data-s=allgemein]").click(); });
await zeigen("einstellungen-emulator", async () => { await einstSeite("ziele"); await page.locator("[data-zl=system]").first().click().catch(() => {}); await w(3500); });
await zeigen("argumente", async () => { await page.getByText(T("ziele-args-titel")).first().click(); await w(700); });
await zeigen("einstellungen-roms", async () => { await einstSeite("roms"); await w(200); await page.evaluate(() => { document.querySelectorAll("[data-rm=orte]").forEach((e) => { (e.closest(".card") ?? e).style.display = "none"; }); }); });
await zeigen("einstellungen-sicherung", async () => { await page.locator("[data-es=pagebtn][data-s=sicherung]").click(); await w(700); });
await zeigen("einstellungen-info", async () => { await einstSeite("info"); await w(300); });
await zeigen("einstellungen-update", async () => { if (!(await page.locator("[data-es=pagebtn]").count())) { await page.locator("[data-act=einstellungen]").click(); await w(600); } await page.locator("[data-es=pagebtn][data-s=allgemein]").click(); await w(600); return { crop: page.locator("section.kasten", { has: page.locator("h3", { hasText: T("einst-updates") }) }).first() }; });
await zeigen("feedback-dialog", async () => { await einstSeite("info"); await page.locator("[data-info=feedback]").click({ timeout: 15000 }); await w(900);
  // Commit-Hash und Systemversion des Entwicklungsrechners bleiben aus dem Bild (nur Anzeige, wie bei den Suchpfaden)
  await V(() => { for (const e of document.querySelectorAll("dialog[open] input, dialog[open] textarea")) { const v = e.value; if (typeof v !== "string") continue; e.value = v.replace(/ \(Commit [0-9a-f]+\)/g, "").replace(/^Commit: .*\n/gm, "").replace(/macOS [\d.]+ arm64|macOS [\d.]+/g, "macOS").replace(/^System: .*$/gm, "System: macOS").replace(/^(Installationsordner|Konfigurationsordner|Datenordner|Installation folder|Settings folder|Data folder):\s*.*$/gm, "$1: ~/VintageCoder"); } }); await w(300); });   // der Knopf liegt auf der Seite Info; die Vorszene lässt „Allgemein“ offen
await page.keyboard.press("Escape"); await w(300);
await V(async () => { await window.__vc.runCommand("startseite"); }); await start();
await projekt("sprites", "graphics/bit.vcsprite");
await zeigen("sprite-c64", async () => { await w(500); });
await projekt("gfx", "graphics/chars.vcchar");
await zeigen("zeichensatz-ueberblick", async () => { await page.locator("[data-cs=zelle][data-i='1']").click(); await page.mouse.move(5, 5); await w(500); });   // ein belegtes Zeichen wählen
await V(async () => { await window.__vc.openFile("graphics/title.vcscreen"); }); await w(800);
await zeigen("bildschirm-editor", async () => { await w(300); });
await V(async () => { await window.__vc.openFile("graphics/hg.vctiles"); }); await w(800);
await zeigen("kachel-editor", async () => { await page.getByText("ziegel", { exact: true }).first().click(); await page.mouse.move(5, 5); await w(500); });
await projekt("pal65", "graphics/pal.vcpal");
await zeigen("palette-mega65", async () => { await w(300); });
await projekt("music", "music/tune.vcsong");
await zeigen("tracker-ueberblick", async () => { await w(300); });
await zeigen("tracker-muster", async () => { await page.locator("[data-tk=zelle]").nth(5).click().catch(() => {}); });
// --- zweite Batch: Dialoge, Fehler, Tracker, Disk, Tests, Export ---
await projekt("jumprun", "jumprun.asm");
await zeigen("datei-neu-dialog", async () => { await V(async () => { await window.__vc.runCommand("neue_datei"); }); await w(500); });
await page.keyboard.press("Escape"); await w(200);
await zeigen("datei-umbenennen-dialog", async () => { await V(() => { window.__vc.ui.selected = "hal_c64.asm"; }); await V(async () => { await window.__vc.runCommand("datei_umbenennen"); }); await w(500); });
await page.keyboard.press("Escape"); await w(200);
await V(async () => { await window.__vc.openFile("jumprun.asm"); await window.__vc.runCommand("nav:code"); }); await w(500);
await zeigen("asm-fehler", async () => { await page.locator(".cm-content").click(); await page.keyboard.press("Meta+ArrowDown"); await page.keyboard.type("\n  lda #$zz\n  xyz 5\n"); await w(1500); await V(() => { window.__vc.ed.dock = "problems"; }); await w(500); });
await zeigen("editor-fehlerzeile", async () => { await V(() => { window.__vc.ed.dock = null; }); await w(300); });
await page.keyboard.press("Escape"); for (let i = 0; i < 12; i++) await page.keyboard.press("Meta+z"); await w(400);
await V(async () => { await window.__vc.openFile("graphics/bit.vcsprite").catch(() => {}); }); await projekt("sprites", "graphics/bit.vcsprite");
await zeigen("sprite-animation", async () => { await page.locator("[data-frame='0']").click(); await page.locator("[data-frame='1']").click({ modifiers: ["Shift"] }); await w(300); await page.locator("[data-act=anim-from]").click(); await page.waitForSelector("dialog[open] [data-anim-from=name]"); await page.locator("[data-anim-from=name]").fill("laufen"); await page.locator("[data-anim-from=create]").click(); await w(1200); });   // Animation aus den markierten Bildern, Vorschau läuft
await zeigen("grafik-exportieren", async () => { await V(async () => { await window.__vc.openFile("figur.asm"); await window.__vc.openFile("graphics/bit.vcsprite"); }); await w(900); await page.getByRole("button", { name: new RegExp(T("export-titel")) }).first().click(); await w(900); });
await page.keyboard.press("Escape"); await w(200);
await projekt("music", "music/tune.vcsong");
await zeigen("tracker-instrument", async () => { await page.locator("[data-tk=instrumente] [role=option]").nth(1).click(); await w(600); });   // Bass: Sägezahn, zeigt die Instrumentkarte (anders als tracker-muster)
await zeigen("tracker-huellkurve", async () => { await page.locator("[data-tk=instrumente] [role=option]").first().click(); await w(600); });   // Instrument 00 (Puls): Klangform und Hüllkurvenregler
await zeigen("tracker-hoerprobe", async () => { await page.locator("[data-tk=zelle]").nth(3).click(); await page.keyboard.press("KeyZ"); await w(120); await page.screenshot({ path: join(out, "tracker-hoerprobe.png") }); return { fertig: true }; });   // Taste leuchtet nur kurz
await zeigen("kachel-karte", async () => { await projekt("gfx", "graphics/levels.vcscreen"); await V(async () => { window.__vc.ui.toasts.splice(0); await window.__vc.openFile("graphics/levels.vcscreen"); window.__vc.ui.toasts.splice(0); }); await w(900); });   // Map-Editor (Bank mit Levels), ohne Meldungen früherer Szenen
// Disk: Abbild mit vcc erzeugen und im Disk-Editor öffnen
try { const vcc = resolve(import.meta.dirname, "../../target/debug/vcc"); cpSync(P("jumprun"), P("diskproj"), { recursive: true }); const arg = ["disk", "d64", "-o", P("diskproj/beispiel.d64"), "--name", "HUGO", "--id", "01"];
  for (const [i, n] of ["HUGO", "GUMBO", "MUSIK"].entries()) { writeFileSync(P(`diskproj/d${i}.bin`), Buffer.alloc(700 * (i + 1), i + 1)); arg.push("--add", `${P(`diskproj/d${i}.bin`)}:${n}`); }
  execFileSync(vcc, arg, { stdio: "ignore" }); } catch { /* ohne vcc keine Disk-Bilder */ }
await projekt("diskproj", "beispiel.d64");
await zeigen("disk-studio", async () => { await w(500); });
await projekt("tests", "programmtest.asm"); await nav("nav:code");
await zeigen("tests-panel", async () => { await nav("bauen"); await page.waitForFunction(() => !window.__vc.bs?.running, null, { timeout: 60000 }).catch(() => {}); await w(2500); await V(async () => { await window.__vc.runCommand("tests_ausfuehren"); }); await w(4000); await V(() => { window.__vc.ed.dock = "tests"; }); await w(800); });   // Tests nach einem Lauf: Liste mit Ergebnissen
await zeigen("tests-ergebnis", async () => { await V(() => { window.__vc.ed.dock = "tests"; }); const z = page.getByText(/next_color ≤ 18/).first(); if (await z.count()) { await z.scrollIntoViewIfNeeded(); await z.click(); } else await page.getByText(/ irq/).first().click(); await w(800); });   // ein Test gewählt: Erwartung und Register rechts
await projekt("jumprun", "jumprun.asm");
await zeigen("debug-ueberblick", async () => { await nav("nav:debug"); await page.locator("[data-dbg=start]").click(); await page.waitForSelector("[data-dbg=register]", { timeout: 90000 }); await w(1200); });
await zeigen("debug-register", async () => ({ crop: abschnitt("[data-dbg=register]") }));
await zeigen("debug-disassembler", async () => { await disasmAn(); return { crop: page.locator("[data-dbg=disasm]") }; });
await zeigen("debug-speicher", async () => ({ crop: page.locator("section.speicher") }));
await V(async () => { await window.__vc.beobachtenSetzen(["a", "x", "$d020"]); }); await w(1200);
await zeigen("debug-beobachten", async () => ({ crop: page.locator("[data-rahmen=liste]") }));
await page.locator("[data-dbg=ende]").click().catch(() => {}); await w(700);
await nav("nav:daten:speicher"); await zeigen("memory-map", async () => { await w(900); });
await nav("nav:daten:hex"); await zeigen("hex-ansicht", async () => { await page.locator("[data-hx=file]", { hasText: "jumprun.prg" }).click(); await w(900); });
await projekt("basictest", "test.bas"); await V(() => { window.__vc.ed.dock = null; window.__vc.ui.panel = false; });
await zeigen("basic-asm-direktive", async () => { await page.locator(".cm-content").click(); await page.keyboard.press("Meta+ArrowDown"); await page.keyboard.type("\n\n\n\n\n\n#asm \"code.asm\""); await w(600); const l = page.locator(".cm-line", { hasText: "#asm" }).last(); await l.scrollIntoViewIfNeeded(); const b = await l.boundingBox(); await page.mouse.move(b.x + 200, b.y + b.height / 2); await w(200); await page.mouse.move(b.x + 14, b.y + b.height / 2, { steps: 8 }); await page.waitForSelector(".cm-tooltip .vc-card", { timeout: 8000 }).catch(() => {}); await w(500); });   // #asm am Dateiende nach Leerzeilen: die Karte verdeckt nur leere Zeilen
await page.mouse.move(5, 5); await w(300);
await page.mouse.move(5, 5); await page.keyboard.press("Escape"); for (let i = 0; i < 12; i++) await page.keyboard.press("Meta+z"); await w(300);
await zeigen("basic-umwandeln-dialog", async () => { await V(async () => { await window.__vc.runCommand("basic_in_nummern"); }); await w(900); });
// --- dritte Batch (Paket 5): Oberfläche, Editor, Debug ---
const code = async (n, f) => { await projekt(n, f); await V(async () => { await window.__vc.runCommand("nav:code"); window.__vc.ed.dock = null; window.__vc.ui.panel = false; window.__vc.ui.sidebar = true; }); await w(500); };
const einst = async (seite) => { if (!(await page.locator("[data-es=pagebtn]").count())) { await page.locator("[data-act=einstellungen]").click(); await w(600); } await page.locator(`[data-es=pagebtn][data-s=${seite}]`).click(); await w(700); };
await zeigen("editor-falten", async () => { await code("jumprun", "jumprun.asm"); await page.locator(".cm-content").click(); await page.keyboard.press("Meta+ArrowUp"); await page.keyboard.press("Meta+Alt+["); await w(500); await page.mouse.move(5, 5); });
await zeigen("ui-zonen", async () => { await code("jumprun", "jumprun.asm"); await V(() => { window.__vc.ui.sidebar = false; window.__vc.ui.panel = false; window.__vc.ed.dock = null; }); await w(600); });
await V(() => { window.__vc.ui.sidebar = true; });
await zeigen("ui-reiter", async () => { await code("jumprun", "jumprun.asm"); await V(async () => { await window.__vc.openFile("hal_c64.asm"); await window.__vc.openFile("README.md"); await window.__vc.openFile("jumprun.asm"); }); await w(600); await page.locator(".cm-content").click(); await page.keyboard.type(" "); await w(400); return { crop: page.locator(".tbar").first() }; });
await page.keyboard.press("Meta+z"); await w(300);
await zeigen("projektbaum", async () => { await code("jumprun", "jumprun.asm"); const lib = page.locator("[data-area=seitenleiste]").getByText("lib", { exact: true }).first(); await lib.click().catch(() => {}); await w(500); return { crop: page.locator("section[data-area=seitenleiste]").first() }; });
await zeigen("ui-modus-code", async () => { await code("jumprun", "jumprun.asm"); await nav("bauen"); await page.waitForFunction(() => !window.__vc.bs?.running, null, { timeout: 60000 }).catch(() => {}); await w(1500); await V(() => { window.__vc.ui.panel = true; window.__vc.ed.dock = "output"; }); await w(700); });
await zeigen("segmente-baenke", async () => { await code("jumprun", "jumprun.asm"); await nav("bauen"); await page.waitForFunction(() => !window.__vc.bs?.running, null, { timeout: 60000 }).catch(() => {}); await w(1500); await V(() => { window.__vc.ui.panel = true; }); await w(700); return { crop: page.locator("[data-area=panel]") }; });
await zeigen("ausgabe-panel", async () => { await V(() => { window.__vc.ed.dock = "output"; }); await w(500); return { crop: page.locator("[data-area=schublade]") }; });
await zeigen("editor-ersetzen", async () => { await code("jumprun", "jumprun.asm"); await page.locator(".cm-content").click(); await V(async () => { await window.__vc.runCommand("ersetzen"); }); await w(500); await page.locator(".cm-search input[name=search]").fill("jsr"); await page.locator(".cm-search input[name=replace]").fill("call_"); await w(400); });
await zeigen("theme-hell-dunkel", async () => {
  await code("jumprun", "jumprun.asm"); await V(() => { window.__vc.ui.panel = true; window.__vc.ed.dock = "output"; }); await V(async () => { await window.__vc.setTheme("dark"); }); await w(700);
  const d = (await page.screenshot()).toString("base64"); await V(async () => { await window.__vc.setTheme("light"); }); await w(900); const h = (await page.screenshot()).toString("base64");
  await V(async () => { await window.__vc.setTheme("dark"); }); await w(500);
  const p2 = await ctx.newPage(); await p2.setViewportSize({ width: 1600, height: 1007 });
  await p2.setContent(`<body style="margin:0"><canvas id=c width=1600 height=1007></canvas></body>`);
  await p2.evaluate(async ([d, h]) => { const li = (s) => new Promise((r) => { const i = new Image(); i.onload = () => r(i); i.src = "data:image/png;base64," + s; }); const c = document.getElementById("c").getContext("2d"); const a = await li(d), b = await li(h); c.drawImage(a, 0, 0, 1600, 1007); c.save(); c.beginPath(); c.moveTo(1000, 0); c.lineTo(1600, 0); c.lineTo(1600, 1007); c.lineTo(600, 1007); c.closePath(); c.clip(); c.drawImage(b, 0, 0, 1600, 1007); c.restore(); c.strokeStyle = "#8b7cf6"; c.lineWidth = 3; c.beginPath(); c.moveTo(1000, 0); c.lineTo(600, 1007); c.stroke(); }, [d, h]);
  await p2.locator("#c").screenshot({ path: join(out, "theme-hell-dunkel.png") }); await p2.close(); return { fertig: true }; });
const orteWeg = () => page.evaluate(() => { document.querySelectorAll("[data-rm=orte]").forEach((e) => { (e.closest(".card") ?? e).style.display = "none"; }); });   // Suchpfade enthalten den Ordner des Entwicklungsrechners: nicht ins Bild
await zeigen("rom-verzeichnis", async () => { await einst("roms"); await orteWeg(); await w(300); });
await zeigen("roms-einrichten", async () => { await einst("allgemein"); await page.getByRole("button", { name: T("wiz-teil-roms") }).click(); await page.waitForSelector("[data-wz=assistent]", { timeout: 20000 }); await page.locator("[data-wz=weiter]").click(); await w(1200); await orteWeg(); await w(300); });
const debugStart = async () => { await code("tests", "programmtest.asm"); await nav("bauen"); await page.waitForFunction(() => !window.__vc.bs?.running, null, { timeout: 60000 }).catch(() => {}); await w(1500); await nav("nav:debug"); await page.locator("[data-dbg=start]").click(); await page.waitForSelector("[data-dbg=register]", { timeout: 90000 }); await w(1200); };
const karteVon = (sel) => page.locator(sel).first().locator(sel.includes("erkennen") ? "xpath=ancestor::dialog[1]" : sel.includes("adr") ? "xpath=ancestor::*[@data-dbg='punkt-form'][1]" : "xpath=.");
await zeigen("ui-modus-debug", async () => { await debugStart(); });
await zeigen("debug-pc-zeile", async () => { await disasmAn(); return { crop: page.locator("[data-dbg=disasm]") }; });
await zeigen("debug-bedingung", async () => { await offen("punkt-plus", "adr"); await page.locator("[data-dbg=adr]").fill("$080D"); await page.locator("[data-dbg=bed]").fill("($fb) == 9"); await page.locator("[data-dbg=punkt-neu]").click(); await w(800); await offen("punkt-plus", "adr"); await page.locator("[data-dbg=adr]").fill(""); return { crop: karteVon("[data-dbg=adr]") }; });
await zeigen("debug-datenhaltepunkt", async () => { await momentHalt(); await page.locator("[data-dbg=art]").click(); await V(async () => { const d = window.__vc.dbg.s; if (d?.caps) d.caps = { ...d.caps, watch: true }; await new Promise((r) => setTimeout(r, 80)); document.querySelector('[role=listbox] [role=option][data-wert="write"]').click(); }); await w(200);   // die Attrappe meldet keine Datenhaltepunkte: der Eintrag ist gesperrt, für das Bild freischalten (Auswahl offen, dann Zustand ändern und gleich wählen)
   await offen("punkt-plus", "adr"); await page.locator("[data-dbg=adr]").fill("$fb"); await page.locator("[data-dbg=bed]").fill(""); await w(500); return { crop: karteVon("[data-dbg=adr]") }; });
await zeigen("debug-momentaufnahme", async () => { await momentAuf(); await page.locator("[data-dbg=erkennen]").click(); await w(1200); return { crop: karteVon("[data-dbg=erkennen]") }; });
await zeigen("emulator-reiter", async () => { await nav("nav:code"); await V(() => { window.__vc.ui.panel = true; }); await w(500); await page.locator("[data-mp=bild]").click().catch(() => {}); await w(600); return { crop: page.locator("[data-area=panel]") }; });
await page.locator("[data-dbg=ende]").click().catch(() => {}); await w(700);
await zeigen("debug-haltepunkt-gutter", async () => { await code("jumprun", "jumprun.asm"); const n = ersteZeile("jumprun/jumprun.asm", /^start:/); await nav("gehe_zu_zeile"); await page.locator("dialog[open] input").fill(String(n)); await page.keyboard.press("Enter"); await w(700); await V(() => { const r = document.querySelector(".cm-scroller"); if (r) r.scrollTop += 260; }); await w(400); await page.locator(".cm-gutter.cm-lineNumbers .cm-gutterElement", { hasText: new RegExp("^" + n + "$") }).first().click(); await w(500); await page.mouse.move(5, 5); await w(300); });
await zeigen("debug-test-sitzung", async () => { await projekt("tests", "programmtest.asm"); await nav("nav:code"); await nav("bauen"); await page.waitForFunction(() => !window.__vc.bs?.running, null, { timeout: 60000 }).catch(() => {}); await w(2500); await V(async () => { await window.__vc.runCommand("tests_ausfuehren"); }); await w(4000); await V(() => { window.__vc.ed.dock = "tests"; }); await w(800); await page.getByText(/^next_color: /).first().click(); await w(500); await page.locator("[data-tests=debuggen]").click(); await page.waitForSelector("[data-dbg=register]", { timeout: 90000 }); await w(1200); });
await page.locator("[data-dbg=ende]").click().catch(() => {}); await w(700);
// --- Grafik, Musik, Disk, Projekt ---
await zeigen("zeichensatz-standard", async () => { await projekt("gfx", "graphics/font.vcchar"); await V(() => { document.querySelector("[data-cs=vorlage]")?.scrollIntoView({ block: "center" }); }); await w(400); await page.locator("[data-cs=zelle][data-i='1']").click(); await page.mouse.move(5, 5); await w(500); });
await zeigen("zeichensatz-multicolor", async () => { await projekt("jumprun", "graphics/chars.vcchar"); await w(700); await page.locator("[data-cs=zelle][data-i='1']").click(); await page.mouse.move(5, 5); await w(500); });
await zeigen("sprite-c64-multicolor", async () => { await projekt("sprites", "graphics/bit.vcsprite"); await w(500); const m = page.locator("[data-flag=mc]").first(); await m.scrollIntoViewIfNeeded().catch(() => {}); return { crop: m.locator("xpath=ancestor::*[contains(@class,'card') or self::aside or self::section][1]") }; });
await zeigen("sprite-atari-pmg", async () => { await projekt("pmg", "graphics/bit1.vcpmg"); await w(800); });
await zeigen("palette-atari", async () => { await projekt("pmg", "graphics/bit1.vcpmg"); await w(800); return { crop: page.locator("[data-sp=palette]").first().locator("xpath=ancestor::aside[1] | ancestor::section[1]") }; });
await zeigen("kachel-bank", async () => { await projekt("gfx", "graphics/hg.vctiles"); await w(800); });
await zeigen("tracker-pokey", async () => { await projekt("amusic", "music/tune_pokey.vcsong"); await w(600); await page.locator("[data-tk=instrumente] [role=option]").first().click(); await w(600); });
await zeigen("play-tracker", async () => { await projekt("play", "music/tune_play.vcplay"); await w(900); });
await zeigen("tracker-sid-pokey", async () => { await projekt("music", "music/tune.vcsong"); await w(500); await page.locator("[data-act=konvertieren]").first().click(); await w(900); });
await zeigen("disk-neu", async () => { await projekt("diskproj", "beispiel.d64"); await w(600); await page.locator("[data-act=new]").first().click(); await w(800); });
await zeigen("disk-validieren", async () => { await projekt("diskproj", "beispiel.d64"); await w(600); await page.locator("[data-dk=pruefen]").first().click(); await w(800); });
await zeigen("disk-editor-uebernahme", async () => { await projekt("diskproj", "beispiel.d64"); await w(600); await page.locator("tbody [role=checkbox]").first().check(); await w(300); await page.locator("[data-dk=uebernehmen]").first().click(); await w(1200); });
await zeigen("basic-marken", async () => { await projekt("basic", "hello_basic.bas"); await V(() => { window.__vc.ed.dock = null; window.__vc.ui.panel = false; }); await w(500); });
await zeigen("basic-langenamen", async () => { if (process.env.HB_SPRACHE === "en") { cpSync(join(import.meta.dirname, "punkte.en.bas"), P("langnamen/punkte.bas")); const pj = P("langnamen/basic_langenamen.vcprj"); writeFileSync(pj, readFileSync(pj, "utf8").replace("Lange BASIC-Namen", "Long BASIC names")); } await projekt("langnamen", "punkte.bas"); await w(500); });
await zeigen("asm-makro", async () => { await projekt("troxx", "hud.asm"); await V(() => { window.__vc.ed.dock = null; }); const l = page.locator(".cm-line", { hasText: /\.macro/ }).first(); await l.scrollIntoViewIfNeeded(); await w(500); });
await zeigen("system-vergleich-c64", async () => { await code("hello", "hello.asm"); });
await zeigen("system-vergleich-atari", async () => { await code("acolor", "hello.asm"); });
await zeigen("system-vergleich-mega65", async () => { await code("hello65", "hello.asm"); });
// --- Dialoge, Ziehen, Projekt ---
const dialogKarte = async (id, von, bis) => { const b = await page.locator("dialog[open]").first().boundingBox(); const x0 = b.x + b.width * von, x1 = b.x + b.width * bis; await page.screenshot({ path: join(out, id + ".png"), clip: { x: x0, y: b.y, width: x1 - x0, height: b.height } }); return { fertig: true }; };
await zeigen("wizard-system", async () => { await nav("projekt_neu"); await w(900); return dialogKarte("wizard-system", 0, 0.232); });
await page.keyboard.press("Escape"); await w(200);
await zeigen("wizard-sprache", async () => { await nav("projekt_neu"); await w(900); return dialogKarte("wizard-sprache", 0.236, 0.562); });
await page.keyboard.press("Escape"); await w(200);
await zeigen("wizard-details", async () => { await nav("projekt_neu"); await w(900); return dialogKarte("wizard-details", 0.565, 1); });
await page.keyboard.press("Escape"); await w(200);
await zeigen("drag-drop-rueckfrage", async () => { await code("jumprun", "jumprun.asm"); await V((a) => { void window.__vc.handleDrop(a); }, [P("gfx/graphics/font.vcchar"), P("sprites/graphics/bit.vcsprite")]); await w(1200); });
await zeigen("bauen-knopf", async () => { await code("jumprun", "jumprun.asm"); await page.screenshot({ path: join(out, "bauen-knopf.png"), clip: { x: 940, y: 0, width: 495, height: 56 } }); return { fertig: true }; });
await zeigen("editor-zweiter-bereich", async () => { await code("jumprun", "lib/music.inc"); await V(async () => { await window.__vc.runCommand("teilen"); }); await w(700); await V(async () => { await window.__vc.openFile("jumprun.asm"); }); await w(900); });
await zeigen("basic-karte-nummerierung", async () => { await projekt("basic", "hello_basic.bas"); await nav("nav:projekt:quellen"); await w(900); return { crop: page.locator("[data-testid=basic-card]").first().locator("xpath=..") }; });
await zeigen("turbo-karte-diskette", async () => { await projekt("turbo", "balken.tur"); await nav("nav:projekt:diskette"); await w(1200); });
await zeigen("turbo-diskette-assistent", async () => { await V(async () => { await window.__vc.runCommand("turbo_bereitstellen"); }); await w(1000); });
await zeigen("projekt-neu-ergebnis", async () => { await nav("projekt_neu"); await w(900); await page.locator("dialog[open] input.inp").first().fill("hallo"); await page.locator("dialog[open] button").last().click(); await w(2500); await V(async () => { await window.__vc.runCommand("nav:code"); await window.__vc.openFile("main.asm"); window.__vc.ui.panel = false; window.__vc.ed.dock = "output"; }); await w(1200); });
await zeigen("asm-erstes-programm", async () => { await V(async () => { window.__vc.ed.dock = null; await window.__vc.openFile("main.asm"); }); await w(900); });
await zeigen("assistent-wiederaufruf", async () => { await einst("allgemein"); await page.locator("[data-es=wiz-schnell]").click(); await page.waitForSelector("[data-wz=assistent]", { timeout: 20000 }); await page.locator("[data-wz=weg-schnell]").click().catch(() => {}); await w(400); for (let i = 0; i < 9 && !(await page.locator("[data-wz=thema-summary]").isVisible().catch(() => false)); i++) { await page.locator("[data-wz=weiter]").click().catch(() => {}); await w(500); } await w(500); });
await zeigen("basic-medium-include", async () => { await projekt("sprites", "hello_basic.bas"); await V(async () => { await window.__vc.openFile("graphics/bit.vcsprite"); }); await w(800); await page.getByRole("button", { name: new RegExp(T("export-titel")) }).first().click(); await w(900); await page.locator("dialog[open]").getByText("BASIC DATA", { exact: true }).first().click(); await w(1000); });
// Zwei Disketten (Übung zweidisk, Kapitel 18)
await zeigen("disketten-zwei-reiter", async () => { mkdirSync(P("zweidisk"), { recursive: true });
  writeFileSync(P("zweidisk/zweidisk.vcprj"), JSON.stringify({ format: 1, project: { name: "zweidisk" }, targets: [{ id: "c64", system: "c64", variant: "pal" }], sources: [{ targets: ["c64"], kind: "basic", files: ["main.bas"] }], main: "main.bas", disk: { format: "d64", name: "ZWEIDISK" }, disks: [{ format: "d64", name: process.env.HB_SPRACHE === "en" ? "DATA" : "DATEN", file: "build/zweidisk-2.d64", drive: 9, entries: [{ file: "gruss.txt", name: "GRUSS", type: "seq" }] }] }, null, 2) + "\n");
  writeFileSync(P("zweidisk/main.bas"), 'open 2,9,2,"gruss,s,r"\n@lesen:\nget#2,a$ : s=st\nprint a$;\nif s=0 then @lesen\nclose 2\nprint\nprint "fertig."\n'); writeFileSync(P("zweidisk/gruss.txt"), "HALLO VON DER ZWEITEN DISKETTE!\n");
  await projekt("zweidisk"); await nav("nav:projekt:diskette"); await page.locator("[data-pj-reiter='2']").click({ timeout: 15000 }); await page.mouse.move(5, 5); await w(900); });
// Include-Zeile mit Meldung (Kapitel Assembler): die Meldung bleibt im Bild
await zeigen("include-eingefuegt", async () => { cpSync(P("gfx/graphics/font.vcchar"), P("sprites/graphics/schrift.vcchar")); await code("sprites", "figur.asm"); await V(() => { window.__vc.ui.toasts.splice(0); }); await page.locator(".cm-line", { hasText: /^\s*\.org/ }).first().click(); await V(async () => { window.__vc.ui.selected = "graphics/schrift.vcchar"; await window.__vc.runCommand("als_include"); }); await w(500); await neutral(); await page.screenshot({ path: join(out, "include-eingefuegt.png") }); return { fertig: true }; });
// Maschinenkarten (Kapitel Echte Hardware): Beispielwerte, nichts wird gespeichert oder verbunden
const maschine = async (system, art) => { await einst("ziele"); await page.locator(`[data-zl=system][data-s=${system}]`).click(); await w(500); await page.locator(`[data-zl=hw-hinzu]${art ? `[data-h=${art}]` : ""}`).first().click(); await w(900); const k = page.locator("[data-zl=maschine]").first(); await k.scrollIntoViewIfNeeded(); return k; };
await zeigen("einstellungen-mega65-hardware", async () => { await page.setViewportSize({ width: 1600, height: 1500 }); const k = await maschine("mega65"); await w(400); return { crop: k }; });
await zeigen("einstellungen-ultimate", async () => { await page.setViewportSize({ width: 1600, height: 1500 }); const k = await maschine("c64"); await k.locator("[data-zl=host]").fill("192.168.1.50"); await k.locator("[data-zl=passwort]").fill("geheim"); await page.mouse.move(5, 5); await w(500); return { crop: k }; });
await page.setViewportSize({ width: 1600, height: 1007 });
// --- 0.5.0: abgelöste Fenster, Zeitlupe, Register-Designer, Tour, scrollende Karte, Syntaxfarben/ToDo, Startziel Denise, DATA-Loader ---
// Zusatzfenster sind eigene Seiten (fenster.html) im selben Kern; wie bei e2e-codefenster/e2e-debugfenster
const FENSTER = (art) => URL.replace("/?bridge=", "/fenster.html?bridge=") + "&fenster=" + art;
const zusatzfenster = async (art, testid, breite, hoehe) => { const p = await ctx.newPage(); await p.setViewportSize({ width: breite, height: hoehe }); await p.goto(FENSTER(art)); await p.locator(`[data-testid=${testid}][data-bereit=true]`).waitFor({ timeout: 20000 }); await p.evaluate(async (l) => { await window.__vc?.setLanguage?.(l); window.__vc?.setTheme?.("dark"); }, L).catch(() => {}); await w(1500); return p; };
// Die Attrappe der Prüfbrücke nennt sich „Attrappe“ und blendet einen Testhinweis ein: im Bild steht, was ein echter Emulator zeigt (VICE), der Hinweis entfällt
const attrappeWeg = (p) => p.evaluate(() => { document.querySelectorAll("[data-dbg=attrappe]").forEach((e) => e.remove()); const t = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT); for (let n; (n = t.nextNode());) if (n.nodeValue.trim() === "Attrappe") n.nodeValue = "VICE"; });
const zurueck = async (p) => { await p.locator("[data-rahmen=ins-haupt]").first().click().catch(() => {}); await w(900); await p.close(); await w(500); };
await zeigen("code-fenster", async () => { await code("jumprun", "jumprun.asm"); await page.locator("[data-rahmen=herausloesen]").first().click(); await w(900);
  const f = await zusatzfenster("fenster-code", "code-fenster", 1100, 760); await f.evaluate(() => { const r = document.querySelector(".cm-scroller"); if (r) r.scrollTop = 1450; }); await f.mouse.move(5, 5); await w(500); await f.screenshot({ path: join(out, "code-fenster.png") }); await zurueck(f); return { fertig: true }; });
await code("jumprun", "jumprun.asm");
await zeigen("debugger-fenster", async () => { await code("jumprun", "jumprun.asm"); await nav("nav:debug"); await page.locator("[data-dbg=start]").click(); await page.waitForSelector("[data-dbg=register]", { timeout: 90000 }); await w(1200);
  await page.locator("[data-dbg=ansicht-code]").click().catch(() => {}); await w(300); await V(async () => { await window.__vc.runCommand("fenster_herausloesen"); }); await w(900);
  const f = await zusatzfenster("fenster-debugger", "debugger-fenster", 1300, 820); await attrappeWeg(f); await f.mouse.move(5, 5); await w(400); await f.screenshot({ path: join(out, "debugger-fenster.png") }); await zurueck(f); return { fertig: true }; });
await page.locator("[data-dbg=ende]").click().catch(() => {}); await w(700);
await zeigen("debug-zeitlupe", async () => { await code("jumprun", "jumprun.asm"); await nav("nav:debug"); await page.locator("[data-dbg=start]").click(); await page.waitForSelector("[data-dbg=register]", { timeout: 90000 }); await w(1000);
  await V(async () => { const s = window.__vc.dbg.s; for (const p of (s?.points ?? []).filter((q) => q.kind === "exec")) await window.__vc.call("debug_cmd", { kind: "delpoint", id: p.id }).catch(() => {}); });   // ohne Haltepunkte läuft die Sitzung weiter
  await page.locator("[data-dbg=bild-mehr]").click(); await w(300); await page.getByRole("switch", { name: T("dbgui-bild-live") }).click(); await w(300);
  await page.locator("[data-dbg=ansicht-code]").click(); await w(300); await page.locator("[data-dbg=weiter]").click();
  await page.waitForFunction(() => { const s = window.__vc.dbg.s; return s?.running && !!s.zeitlupe; }, null, { timeout: 30000 }); await page.waitForSelector(".qz.zeit", { timeout: 15000 }); await attrappeWeg(page); await w(300); });
await page.locator("[data-dbg=pause]").click().catch(() => {}); await w(500); await page.locator("[data-dbg=ende]").click().catch(() => {}); await w(700);
await zeigen("register-designer", async () => { await projekt("jumprun", "jumprun.asm"); await nav("nav:daten:register"); await w(600); await page.locator('[data-rg=reg][data-label="vic2.ctrl1"]').click(); await w(300); await page.locator("[data-rg=bit][data-n='5']").click(); await w(500); await page.locator("[data-rg=code]").waitFor({ timeout: 8000 }); await w(300); });
await zeigen("scroll-karte", async () => { await projekt("muenzpfad", "graphics/level.vcscreen"); await V(() => { window.__vc.ui.toasts.splice(0); }); await w(900); });
await zeigen("einstellungen-syntaxfarben", async () => { await einst("syntaxfarben"); await w(400); });
await zeigen("editor-todo", async () => { writeFileSync(P("todoproj/notizen.asm"), (L === "en" ? ["; TODO: add the second jump sound", "start:", "        lda #$00", "; FIXME: the border flickers here", "        sta $d020", "; NOTE: the timing is checked at the raster line", "        rts", ""] : ["; TODO: den zweiten Sprungton ergänzen", "start:", "        lda #$00", "; FIXME: hier flackert der Rahmen", "        sta $d020", "; NOTE: das Timing prüft die Rasterzeile", "        rts", ""]).join("\n")); await projekt("todoproj", "notizen.asm"); await V(async () => { await window.__vc.runCommand("nav:code"); window.__vc.ui.panel = false; await window.__vc.openFile("notizen.asm"); await window.__vc.runCommand("todos_zeigen"); }); await w(1000); await page.getByRole("switch", { name: T("todo-nur-datei") }).click().catch(() => {}); await w(500); });
await V(() => { window.__vc.ed.dock = null; });
await zeigen("ziel-menue-denise", async () => { await code("hello", "hello.asm"); await page.locator("header .chip").click(); await page.locator("header .popup [role=menuitemradio]").first().waitFor(); await w(500); await V(() => { window.__vc.ui.toasts.splice(0); }); return { crop: { screenshot: (o) => page.screenshot({ ...o, clip: { x: 930, y: 0, width: 670, height: 135 } }) } }; });
await page.keyboard.press("Escape"); await w(300);
await zeigen("export-data-loader", async () => { await projekt("sprites", "hello_basic.bas"); await V(async () => { await window.__vc.openFile("graphics/bit.vcsprite"); }); await w(800); await page.getByRole("button", { name: new RegExp(T("export-titel")) }).first().click(); await w(900); await page.getByRole("radio", { name: "BASIC DATA" }).click(); await w(400); await page.locator("[data-ex=loader]").click(); await page.waitForSelector("[data-ex=belegung]", { timeout: 15000 }); await w(600); return { crop: page.locator("dialog[open]").first() }; });
await page.keyboard.press("Escape"); await w(300);
await zeigen("tour-schritt", async () => { await V(async () => { await window.__vc.runCommand("startseite"); }); await w(500); await V(async () => { await window.__vc.runCommand("tour_start"); }); await page.waitForSelector("[data-tour-karte]", { timeout: 20000 }); await w(1500); await page.locator('[data-tour-knopf="weiter"]').click(); await w(1500); await page.mouse.move(5, 5); await w(300); });
await page.locator('[data-tour-knopf="schliessen"]').click().catch(() => {}); await w(600);
}
writeFileSync(join(out, "STAND.md"), "# Handbuchbilder aus der neuen Oberfläche (Stand dieses Laufs, Sprache " + SPRACHE + ")\n\n" + ergebnis.map(([i, e]) => `- ${i}: ${e}`).join("\n") + "\n");
console.log(ergebnis.filter((x) => x[1] === "ok").length + " von " + ergebnis.length + " Bildern"); await browser.close();
