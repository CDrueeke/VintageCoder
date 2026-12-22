// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Projektpaket (.vcpack) und Karte „ROMs im Projekt“. Nur erfundene ROM-Dateien.
// Aufruf: node tools/e2e-paket.mjs <Projektordner> <Arbeitsordner> [Bilderordner]
// Der Kern braucht: VC_TEST_PAKET_OUT=<Arbeit>/out/jumprun.vcpack VC_TEST_PAKET=<dieselbe Datei> VC_TEST_DIR=<Arbeit>/ziel VC_TEST_PROJROM_PICK="<Arbeit>/src/kernal.rom|<Arbeit>/src/notiz.bin"
import { webkit } from "playwright";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [proj, work, shots] = process.argv.slice(2);
if (!proj || !work) { console.error("Aufruf: node tools/e2e-paket.mjs <Projektordner> <Arbeitsordner> [Bilder]"); process.exit(2); }
for (const d of ["src", "out", "ziel/belegt"]) mkdirSync(join(work, d), { recursive: true });
if (shots) mkdirSync(shots, { recursive: true });
const paket = join(work, "out", "jumprun.vcpack");
rmSync(paket, { force: true });
writeFileSync(join(work, "src", "kernal.rom"), Buffer.alloc(8192, 7));
writeFileSync(join(work, "src", "notiz.bin"), Buffer.alloc(100, 1));
writeFileSync(join(proj, "notiz.txt"), "Testrechner: ftp://192.168.0.10/ablage\n");

const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
const warte = (ms = 600) => page.waitForTimeout(ms);
const befehl = async (id) => { await page.evaluate((x) => { void window.__vc.runCommand(x); }, id); await warte(); };
const dlg = () => page.locator("dialog[open]");

await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async () => { await window.__vc.setLanguage("de"); });
ok((await page.locator("[data-start=paket]").count()) === 1, "Startseite: Karte „Paket öffnen“");
await snap("paket-startseite");
await page.evaluate(async (p) => { await window.__vc.openProject(p); }, proj); await warte(900);

// ROMs im Projekt
await befehl("nav:projekt:einstellungen");
const karte = page.locator("[data-pj-karte=roms]");
ok((await karte.count()) === 1 && (await karte.locator("[data-pj=keine-roms]").count()) === 1, "Karte „ROMs im Projekt“, anfangs leer");
await karte.locator("[data-pj=rom-hinzu]").click(); await warte(900);
const zeile = karte.locator("[data-pj-rom='roms/c64/kernal.rom']");
ok((await zeile.count()) === 1 && /KERNAL/i.test(await zeile.innerText()) && /unbekannt/.test(await zeile.innerText()), "ROM kopiert, mit Rolle und Revision");
ok((await karte.locator("[data-pj-rom]").count()) === 1 && /notiz\.bin/.test(await page.locator("body").innerText()), "Fremde Datei abgelehnt und genannt");
ok(readFileSync(join(proj, ".gitignore"), "utf8").split("\n").includes("roms/"), ".gitignore nennt roms/");
await karte.scrollIntoViewIfNeeded(); await snap("paket-roms-karte");

// Export
await befehl("nav:projekt:export");
ok((await page.locator("[data-pj-karte=paket]").count()) === 1 && (await page.locator("[data-pj-karte=oeffnen]").count()) === 1 && (await page.locator("[data-pj-karte=kopieren]").count()) === 1, "Export: drei Karten");
await snap("paket-export-seite");
await page.locator("[data-pj=paket-sichern]").click(); await warte(900);
ok(/Projekt als Paket sichern/.test(await dlg().innerText()) && /ROM-Dateien sind im Paket enthalten\./.test(await dlg().innerText()), "Dialog mit ROM-Satz");
ok(await dlg().locator("[data-pk=roms]").isChecked(), "„ROMs mitnehmen“ ist an");
ok(/roms\/c64\/kernal\.rom/.test(await dlg().locator("[data-pk=liste]").innerText()), "ROM steht in der Dateiliste");
ok((await dlg().locator("[data-pk-befund=network]").count()) === 1 && (await dlg().locator("[data-pk=save]").isDisabled()), "Warnung sperrt das Speichern bis zur Bestätigung");
await dlg().locator("[data-pk=roms]").uncheck(); await warte(700);
ok(!/kernal\.rom/.test(await dlg().locator("[data-pk=liste]").innerText()), "Ohne ROMs fehlt die Datei in der Liste");
await dlg().locator("[data-pk=roms]").check(); await warte(700);
await dlg().locator("[data-pk-vorgabe=fehlerbericht]").click(); await warte(700);
ok((await dlg().locator("[data-pk=bericht]").count()) === 1 && (await dlg().locator("[data-pk=build]").isChecked()), "Fehlerbericht: Textfeld und Build-Ergebnisse");
await snap("paket-dialog-fehlerbericht");
await dlg().locator("[data-pk-vorgabe=weitergabe]").click(); await warte(700);
await dlg().locator("[data-pk=bestaetigt]").check(); await snap("paket-dialog-export");
await dlg().locator("[data-pk=save]").click(); await warte(1500);
ok(existsSync(paket) && readFileSync(paket).subarray(0, 2).toString() === "PK" && (await dlg().count()) === 0, "Paket gespeichert");

// Import
await befehl("paket_oeffnen"); await warte(900);
ok(/Paket öffnen/.test(await dlg().innerText()) && /noch nichts entpackt/.test(await dlg().innerText()) && /roms\/c64/.test(await dlg().innerText()), "Importdialog mit Angaben und ROM-Hinweis");
await snap("paket-dialog-import");
await dlg().locator("[data-pk=dir]").click(); await warte(700);
await dlg().locator("[data-pk=name]").fill("belegt"); await warte(700);
ok(await dlg().locator("[data-pk=entpacken]").isDisabled(), "Vorhandener Ordner: Entpacken gesperrt");
await dlg().locator("[data-pk=name]").fill("zweites"); await warte(700);
await dlg().locator("[data-pk=entpacken]").click(); await warte(2000);
const neu = join(work, "ziel", "zweites");
ok(existsSync(join(neu, "zweites.vcprj")) && existsSync(join(neu, "roms/c64/kernal.rom")), "Entpackt unter neuem Namen, mit ROM");
ok(await page.evaluate(() => window.__vc.ui.project?.name) === "zweites", "Das entpackte Projekt ist geöffnet");
ok(!/start_on/.test(readFileSync(join(neu, "zweites.vcprj"), "utf8")), "Startziel entfernt");

// Entfernen mit Rückfrage
await befehl("nav:projekt:einstellungen"); await warte(700);
await page.locator("[data-pj-rom='roms/c64/kernal.rom'] button").click(); await warte();
ok(/endgültig gelöscht/.test(await dlg().innerText()), "Rückfrage vor dem Löschen");
await dlg().getByRole("button", { name: "Entfernen", exact: true }).click(); await warte(900);
ok(!existsSync(join(neu, "roms/c64/kernal.rom")) && existsSync(join(work, "src", "kernal.rom")), "Nur die Kopie im Projekt ist gelöscht");

// Englisch
await page.evaluate(async () => { await window.__vc.setLanguage("en"); }); await warte(900);
ok(/ROMs in the project/i.test(await page.locator("[data-pj-karte=roms]").innerText()), "Englisch: ROM-Karte");
await befehl("nav:projekt:export");
await page.locator("[data-pj=paket-sichern]").click(); await warte(900);
ok(/Save project as package/.test(await dlg().innerText()) && !/paketui-/.test(await dlg().innerText()), "Englisch: Exportdialog");
await snap("paket-dialog-export-en");
await page.evaluate(async () => { await window.__vc.setLanguage("de"); });

console.log(`${n - fails.length}/${n} Prüfungen bestanden`);
await browser.close();
process.exit(fails.length ? 1 : 0);
