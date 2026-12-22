// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Bereich „Projekt“ (P1): erster Hauptbereich, fünf Seiten im Menü des aktiven Hauptpunkts, Befehl „Projekt-Einstellungen“, Befehlspalette, Englisch, ohne Projekt.
// Projekt: frisch angelegt mit `vcc new <ordner>/hello` (wird verändert).
// Aufruf: node tools/e2e-projekt.mjs <Projektordner> [Bilderordner]
import { webkit } from "playwright";
import { existsSync, mkdirSync, readFileSync, readdirSync, unlinkSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { auswahlSetzen } from "./rahmen-pruefen.mjs";

const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-projekt.mjs <Projektordner> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const browser = await webkit.launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const snap = async (name) => { if (shots) await page.screenshot({ path: join(shots, name + ".png") }); };
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async () => { await window.__vc.setLanguage("de"); });
const hauptNav = () => page.locator("nav[aria-label] .seg button:visible .nl").allInnerTexts();
const subNav = async () => { await page.locator("nav[aria-label] .seg button[aria-haspopup=menu]:visible").click(); await page.waitForSelector("[role=menu] [role=menuitemradio]"); const t = await page.locator("[role=menu] [role=menuitemradio]").allInnerTexts(); await page.keyboard.press("Escape"); await page.waitForTimeout(150); return t; };   // Unterseiten stehen im Menü des aktiven Hauptpunkts (Kopfzeile Variante A)
const titel = () => page.locator("[data-projekt-titel]").innerText();

// 1) Ohne Projekt: der Bereich ist da und erklärt sich
ok((await hauptNav())[0]?.trim() === "Startseite" && (await hauptNav())[1]?.trim() === "Projekt" && (await hauptNav()).length === 7, "Hauptnavigation: „Startseite“ steht ganz links, danach „Projekt“ und die sechs Bereiche: " + (await hauptNav()).map((x) => x.trim()).join(" | "));
await page.evaluate(() => window.__vc.runCommand("nav:projekt")); await page.waitForTimeout(300);
ok((await page.locator("[data-projekt=leer]").count()) === 1 && /Öffne zuerst ein Projekt/.test(await page.locator("[data-projekt=leer]").innerText()), "Ohne Projekt erklärt die Seite, was zu tun ist (nichts bleibt leer)");
ok((await subNav()).length === 5, "Menü des aktiven Hauptpunkts: fünf Seiten: " + (await subNav()).map((x) => x.trim()).join(" | "));

// 2) Mit Projekt: Seiten wechseln
await page.evaluate(async (p) => { await window.__vc.openProject(p); }, proj); await page.waitForTimeout(900);
await page.evaluate(() => window.__vc.runCommand("nav:projekt")); await page.waitForTimeout(300);
ok(await page.evaluate(() => window.__vc.ui.mode === "projekt"), "Bereich Projekt ist aktiv");
ok(/Übersicht/.test(await titel()), "Erste Seite: Übersicht (" + (await titel()) + ")");
ok(!(await page.locator("[role=group][aria-label='Unterbereiche']").count()) && /Projekt\s*Übersicht/.test(await page.locator("nav[aria-label] .seg button[aria-current=page][aria-haspopup=menu]:visible").innerText()) && (await page.locator("nav[aria-label] .seg button[aria-current=page]:visible").getAttribute("aria-label")) === "Projekt, Übersicht", "Keine zweite Reihe; der aktive Hauptpunkt zeigt „Projekt · Übersicht“ und hat den Namen „Projekt, Übersicht“");
await page.locator("nav[aria-label] .seg button[aria-haspopup=menu]:visible").click(); await page.waitForSelector("[role=menu]"); ok((await page.locator("nav[aria-label] .seg button[aria-expanded=true]:visible").count()) === 1 && (await page.locator("[role=menuitemradio][aria-checked=true]").innerText()).trim() === "Übersicht", "Klick auf den aktiven Hauptpunkt öffnet das Menü, die Übersicht trägt das Häkchen"); await page.keyboard.press("Escape"); await page.waitForTimeout(150); ok(await page.evaluate(() => document.activeElement?.getAttribute("aria-haspopup") === "menu") && (await page.locator("[role=menu]").count()) === 0, "Esc schließt das Menü und gibt den Fokus an den Knopf zurück");
for (const [id, text] of [["einstellungen", "Einstellungen"], ["ausgabe", "Ausgabe"], ["export", "Export"], ["uebersicht", "Übersicht"]]) {
  await page.locator("nav[aria-label] .seg button[aria-haspopup=menu]:visible").click(); await page.locator("[role=menuitemradio]", { hasText: new RegExp("^\\s*" + text + "\\s*$") }).click(); await page.waitForTimeout(250);
  ok((await page.locator("[data-projekt]").first().getAttribute("data-projekt")) === id && (await titel()).includes(text), "Seite „" + text + "“ öffnet (" + (await titel()) + ")");
}
// Die Projektdatei steht nicht im Baum (#65); die Einstellungen sind über den Befehl und den Bereich Projekt erreichbar
await page.evaluate(() => window.__vc.runCommand("nav:code")); await page.waitForTimeout(300);
const asmRel = await page.evaluate(() => { const f = (ns) => { for (const n of ns) { if (n.kind === "file" && /\.asm$/i.test(n.rel)) return n.rel; const r = n.children && f(n.children); if (r) return r; } return null; }; return f(window.__vc.ui.project.tree); });
await page.evaluate(async (r) => { await window.__vc.openFile(r); }, asmRel); await page.waitForTimeout(500);
ok((await page.locator("[role=treeitem][data-rel]").count()) > 0 && (await page.locator("[role=treeitem]", { hasText: /\.vcprj$/ }).count()) === 0, "Der Projektbaum zeigt keine .vcprj (#65)");
ok(await page.evaluate(() => { const g = (ns) => ns.some((n) => /\.vcprj$/i.test(n.rel) || (n.children && g(n.children))); return !g(window.__vc.ui.project.tree); }), "Auch die Baumdaten enthalten keine .vcprj (#65)");
ok(await page.evaluate((r) => window.__vc.ui.selected === r && document.querySelector('[role=treeitem][aria-selected=true]')?.getAttribute("data-rel") === r, asmRel), "Andere Dateien bleiben unverändert im Baum, die geöffnete ist markiert");
await page.evaluate(() => window.__vc.runCommand("projekt_einstellungen")); await page.waitForTimeout(400);
ok(await page.evaluate(() => window.__vc.ui.mode === "projekt" && window.__vc.ui.sub.projekt === "einstellungen"), "Der Befehl „Projekt-Einstellungen“ öffnet die Einstellungen");
for (const [alt, neu] of [["allgemein", "einstellungen"], ["ziele", "einstellungen"], ["quellen", "einstellungen"], ["bauen", "ausgabe"], ["diskette", "ausgabe"], ["weitergeben", "export"]]) {
  await page.evaluate((a) => window.__vc.runCommand("nav:projekt:" + a), alt); await page.waitForTimeout(150);
  ok(await page.evaluate(() => window.__vc.ui.sub.projekt) === neu, `Früherer Seitenname „${alt}“ führt zu „${neu}“`);
}

const info = () => page.evaluate(() => window.__vc.call("projekt_info"));
const pfile = () => JSON.parse(readFileSync(join(proj, readdirSync(proj).find((f) => f.endsWith(".vcprj"))), "utf8"));
const seite = async (s) => { await page.evaluate((x) => window.__vc.runCommand("nav:projekt:" + x), s); await page.waitForSelector(`[data-pj=${s}]`); await page.waitForTimeout(400); };

// 3) Übersicht
await seite("uebersicht");
const i0 = await info();
ok((await page.locator("[data-pj=name]").innerText()) === i0.name && /C64 · PAL/.test(await page.locator("[data-pj-karte=projekt]").innerText()), "Übersicht: Name und Zielsystem: " + i0.name);
ok((await page.locator("[data-pj=start]").innerText()).includes("★ " + i0.mainEffective) && (await page.locator("[data-pj=emulator]").innerText()).includes("aus den Einstellungen"), "Start-Programm mit Stern und Emulator aus den Einstellungen");
await page.locator("[data-pj=bauen-knopf]").click(); await page.waitForFunction(() => /Letzter Build erfolgreich/.test(document.querySelector("[data-pj=bau-ergebnis]")?.textContent ?? ""), null, { timeout: 60000 }).catch(() => {});
await page.waitForTimeout(600);
ok(/Letzter Build erfolgreich · heute/.test(await page.locator("[data-pj=bau-ergebnis]").innerText()) && (await page.locator("[data-pj-karte=bau] [data-pj-ausgabe$='.prg']").count()) === 1, "Build aus der Übersicht: Ergebnis mit Zeit und erzeugter PRG-Datei");
await snap("projekt-uebersicht");
writeFileSync(join(proj, "weg.asm"), "rts\n");
await page.evaluate(() => window.__vc.call("projekt_set", { programAdd: "weg.asm" })); unlinkSync(join(proj, "weg.asm"));
await seite("export"); await seite("uebersicht");
ok(/Datei fehlt: weg\.asm/.test(await page.locator("[data-pj-karte=hinweise]").innerText()), "Hinweise nennen die fehlende Datei");
await page.locator("[data-pj-zur=einstellungen]").first().click(); await page.waitForTimeout(500);
ok(await page.evaluate(() => window.__vc.ui.sub.projekt) === "einstellungen" && (await page.locator("[data-pj-quelle='weg.asm'] .mw").count()) === 1, "Sprung zu den Einstellungen; die Datei steht dort als „fehlt“");
await page.locator("[data-pj-weg='weg.asm']").click(); await page.waitForTimeout(500);
ok(!(await info()).sources.some((q) => q.file === "weg.asm"), "Programm entfernt");

// 4) Einstellungen
await seite("einstellungen");
ok((await page.locator("[data-pj=zielsystem]").innerText()).includes("Commodore 64"), "Zielsystem steht als Text da");
ok((await page.locator("[data-testid=basic-card]").count()) === 0 && (await page.locator("[data-pj=dialekt]").count()) === 0, "Assembler-Projekt: keine BASIC-Karte, kein Dialekt");
const sys = page.locator("[data-pj-karte=system]");
await sys.locator("button", { hasText: /^\s*NTSC\s*$/ }).click(); await page.waitForTimeout(500);
ok((await info()).targets[0].variant === "ntsc", "Videonorm NTSC gespeichert");
await sys.locator("button", { hasText: /^\s*PAL\s*$/ }).click(); await page.waitForTimeout(500);
ok((await info()).targets[0].variant === "pal", "Videonorm PAL zurück");
await auswahlSetzen(page, page.locator("[data-pj=startziel]"), "@emulator"); await page.waitForTimeout(500);
ok(pfile().targets[0].start_on === "@emulator", "Startziel des Projekts: Emulator");
await auswahlSetzen(page, page.locator("[data-pj=startziel]"), ""); await page.waitForTimeout(500);
ok(!pfile().targets[0].start_on, "Zurück auf die Einstellungen entfernt den Eintrag");
await page.locator("[data-pj-feld=name]").fill("   "); await page.locator("[data-pj-feld=name]").blur(); await page.waitForTimeout(700);
ok((await info()).name === i0.name && (await page.locator("[data-pj-feld=name]").inputValue()) === i0.name, "Leerer Name wird abgelehnt");
// Umbenennen mit Ordner und Projektdatei (Wegwerfkopie): Rückfrage, Abbrechen ändert nichts, danach hin und zurück
const alterOrdner = basename(proj), neuerName = alterOrdner + "-neu", neuPfad = join(dirname(proj), neuerName);
const benenne = async (n) => { await page.locator("[data-pj-feld=name]").fill(n); await page.locator("[data-pj-feld=name]").blur(); await page.waitForTimeout(700); };
await benenne("mit leerzeichen");
ok((await page.locator("dialog[open]").count()) === 0 && (await page.locator("[data-pj-feld=name]").inputValue()) === i0.name, "Unzulässiger Name: Meldung, keine Rückfrage, alter Name");
await benenne(neuerName);
ok((await page.locator("[data-pj=umbenennen]").count()) === 1 && (await page.locator("[data-pj=umbenennen]").innerText()).includes(neuerName + ".vcprj"), "Rückfrage nennt Ordner und Projektdatei");
await snap("projekt-umbenennen");
await page.locator("[data-pj=umbenennen-abbrechen]").click(); await page.waitForTimeout(500);
ok(existsSync(proj) && !existsSync(neuPfad) && (await page.locator("[data-pj-feld=name]").inputValue()) === i0.name, "Abbrechen ändert nichts");
await benenne(neuerName); await page.locator("[data-pj=umbenennen-ok]").click(); await page.waitForTimeout(1500);
ok(!existsSync(proj) && existsSync(join(neuPfad, neuerName + ".vcprj")) && (await info()).name === neuerName, "Umbenannt: Ordner, Projektdatei und Name");
ok(await page.evaluate(() => window.__vc.ui.mode === "projekt" && window.__vc.ui.sub.projekt === "einstellungen") && (await page.locator("[data-pj-feld=name]").inputValue()) === neuerName, "Das Projekt ist am neuen Ort offen, Seite Einstellungen");
await benenne(alterOrdner); await page.locator("[data-pj=umbenennen-ok]").click(); await page.waitForTimeout(1500);
ok(existsSync(join(proj, alterOrdner + ".vcprj")) && !existsSync(neuPfad), "Zurück umbenannt");
i0.name = alterOrdner;
await page.locator("[data-pj-feld=beschreibung]").fill("Eine Beschreibung"); await page.locator("[data-pj-feld=beschreibung]").blur(); await page.waitForTimeout(500);
ok((await info()).description === "Eine Beschreibung" && /Gespeichert/.test(await page.locator("[data-pj=status]").innerText()), "Beschreibung gespeichert und gemeldet");
await page.locator("[data-pj-feld=beschreibung]").fill(i0.description); await page.locator("[data-pj-feld=beschreibung]").blur(); await page.waitForTimeout(500);
// Weitere Programme
writeFileSync(join(proj, "zwei.asm"), "rts\n"); writeFileSync(join(proj, "drei.bas"), "10 END\n"); await page.evaluate(async () => { await window.__vc.call("tree_reload").catch(() => {}); });
const hinzu = async (f) => { await page.locator("[data-pj=programm-hinzu]").click(); await page.locator("[data-pj=programm-feld]").fill(f); await page.locator("[data-pj=programm-ok]").click(); await page.waitForTimeout(600); };
await hinzu("fehlt.asm");
ok(await page.locator(".toasts").innerText().then((x) => /fehlt/.test(x)), "Fehlende Datei wird abgelehnt (Meldung)");
await page.keyboard.press("Escape"); await page.waitForTimeout(200);
if (await page.locator("[data-pj=programm-feld]").count()) await page.locator("[data-pj=programm-feld]").press("Escape");
await hinzu("zwei.asm"); await hinzu("drei.bas");
const zeilen = () => page.locator("[data-pj-karte=programme] [data-pj-quelle]").evaluateAll((l) => l.map((e) => e.getAttribute("data-pj-quelle")));
const z1 = await zeilen();
ok(z1.slice(-2).join() === "zwei.asm,drei.bas" && !z1.includes(i0.mainEffective), "Weitere Programme: ohne Start-Programm, in Build-Reihenfolge: " + z1.join(" | "));
ok((await page.locator("[data-testid=basic-card]").count()) === 1 && (await page.locator("[data-pj=dialekt]").count()) === 1, "Mit BASIC-Quelle: BASIC-Karte und Dialekt erscheinen");
await page.locator("[data-pj-hoch='drei.bas']").click(); await page.waitForTimeout(600);
ok((await zeilen()).slice(-2).join() === "drei.bas,zwei.asm" && (await info()).mainEffective === i0.mainEffective, "Reihenfolge über Gruppen hinweg getauscht, Start-Programm bleibt");
await page.locator("[data-pj-start='zwei.asm']").click(); await page.waitForTimeout(600);
ok((await info()).main === "zwei.asm" && (await zeilen()).includes(i0.mainEffective), "„Als Start“ tauscht die Rollen");
await auswahlSetzen(page, page.locator("[data-pj-feld=main]"), i0.mainEffective); await page.waitForTimeout(600);
await snap("projekt-einstellungen");
await page.locator("[data-pj-weg='drei.bas']").click(); await page.waitForTimeout(500); await page.locator("[data-pj-weg='zwei.asm']").click(); await page.waitForTimeout(500);
await page.evaluate((m) => window.__vc.call("projekt_set", { main: m }), i0.main); await page.waitForTimeout(300);
await seite("export"); await seite("einstellungen");
// Erweitert
ok((await page.locator("[data-pj=illegale]").count()) === 0, "„Erweitert“ ist zugeklappt");
await page.locator("[data-pj=erweitert]").click(); await page.waitForTimeout(400);
ok((await page.locator("[data-pj=ziel-weg]").count()) === 0, "Ein Ziel: kein „Ziel entfernen“");
await auswahlSetzen(page, page.locator("[data-pj=illegale]").first(), "deny"); await page.waitForTimeout(500);
ok(pfile().targets[0].illegals === "deny", "Illegale Opcodes: Fehler");
await auswahlSetzen(page, page.locator("[data-pj=illegale]").first(), ""); await page.waitForTimeout(500);
await page.locator("[data-pj=reiter] [role=switch]").click(); await page.waitForTimeout(500);
ok(pfile().restore_tabs === true, "Sitzung wiederherstellen gespeichert");
await page.locator("[data-pj=reiter] [role=switch]").click(); await page.waitForTimeout(500);
await page.locator("[data-pj=projektbild] [role=switch]").click(); await page.waitForTimeout(500);
ok(pfile().no_preview === true, "Projektbild abgeschaltet gespeichert");
await page.locator("[data-pj=projektbild] [role=switch]").click(); await page.waitForTimeout(500);
ok(!pfile().no_preview, "Projektbild wieder an");
ok((await page.locator("[data-pj-gruppe]").count()) === 0 && !/Quellgruppe/.test(await page.locator("[data-pj-karte=erweitert]").innerText()), "Keine Quellgruppen mehr unter „Erweitert“");
await snap("projekt-erweitert");
// Altes Projekt mit zwei Zielen: beide unter „Erweitert“, entfernbar
await page.evaluate(() => window.__vc.call("projekt_set", { addTarget: "atari8" })); await seite("export"); await seite("einstellungen");
await page.locator("[data-pj=erweitert]").click(); await page.waitForTimeout(400);
ok((await page.locator("[data-pj-ziel]").count()) === 2 && (await page.locator("[data-pj=ziel-weg]").count()) === 2, "Zwei Ziele: beide mit „Ziel entfernen“");
await page.locator("[data-pj-ziel=atari8] [data-pj=ziel-weg]").click(); await page.waitForTimeout(500);
ok((await info()).targets.length === 1, "Ziel entfernt");

// 5) Ausgabe
await seite("ausgabe");
const arten = await page.locator("[data-pj-karte=dateien] tbody tr td:first-child").allInnerTexts();
ok(["Programm", "Listing", "Symbole"].every((a) => arten.includes(a)), "Erzeugte Dateien: " + arten.join(" | "));
ok((await page.locator("[data-pj-zeigen]").count()) >= 1, "„Im Ordner zeigen“ steht bei der Programmdatei");
if (await page.locator("[data-pj=abbild-weg]").count()) { await page.locator("[data-pj=abbild-weg]").click(); await page.waitForTimeout(400); }
await page.locator("[data-pj=abbild-neu][data-f=d81]").click(); await page.waitForTimeout(500);
ok(pfile().disk?.format === "d81" && /build\/.*\.d81/.test(await page.locator("[data-pj=abbild-datei]").inputValue()), "Diskettenabbild D81 einrichten, Abbilddatei genannt");
await page.locator("[data-pj=abbild-name]").fill("MEINE"); await page.locator("[data-pj=abbild-name]").blur(); await page.waitForTimeout(500);
ok(pfile().disk?.name === "MEINE", "Diskettenname gespeichert");
// Diskettenliste
writeFileSync(join(proj, "level1.bin"), "daten"); await page.evaluate(async () => { await window.__vc.call("tree_reload").catch(() => {}); });
ok((await page.locator("[data-pj-eintrag]").count()) === 1 && !pfile().disk.entries, "Ohne Liste stehen die Programme da, die Datei bleibt unverändert");
await page.locator("[data-pj=eintrag-datei-hinzu]").click(); await page.locator("[data-pj=eintrag-datei-feld]").fill("level1.bin"); await page.locator("[data-pj=eintrag-datei-ok]").click(); await page.waitForTimeout(600);
ok(pfile().disk.entries?.length === 2 && pfile().disk.files.length === 1, "Projektdatei hinzugefügt; `files` nennt weiter nur das Programm");
const datei = page.locator("[data-pj-eintrag='level1.bin']");
ok((await datei.locator("[data-pj=diskname]").inputValue()) === "LEVEL1" && (await datei.locator("[data-pj=disktyp]").getAttribute("data-wert")) === "seq", "Vorgaben: Name LEVEL1, Typ SEQ");
await auswahlSetzen(page, datei.locator("[data-pj=disktyp]"), "usr"); await page.waitForTimeout(500);
await datei.locator("[data-pj=diskname]").fill("karte"); await datei.locator("[data-pj=diskname]").blur(); await page.waitForTimeout(500);
await datei.locator("[data-pj=eintrag-hoch]").click(); await page.waitForTimeout(500);
ok(pfile().disk.entries[0].name === "KARTE" && pfile().disk.entries[0].type === "usr", "Name, Typ und Reihenfolge gespeichert");
// GEOS-Datei (CVT, selbst erzeugt): Vorgabetyp GEOS mit dem Namen aus der Datei
const cvt = Buffer.alloc(3 * 254 + 3); cvt[0] = 0x83; cvt.fill(0xa0, 3, 19); cvt.write("geoTest", 3); cvt[21] = 1; cvt[22] = 6; cvt.write("PRG formatted GEOS file V1.0", 30); cvt[254] = 3; cvt[255] = 0x15; cvt[508] = 1; cvt[509] = 4; cvt.write("END", 762);
writeFileSync(join(proj, "notiz.cvt"), cvt); await page.evaluate(async () => { await window.__vc.call("tree_reload").catch(() => {}); });
await page.locator("[data-pj=eintrag-datei-hinzu]").click(); await page.locator("[data-pj=eintrag-datei-feld]").fill("notiz.cvt"); await page.locator("[data-pj=eintrag-datei-ok]").click(); await page.waitForTimeout(600);
const geos = page.locator("[data-pj-eintrag='notiz.cvt']");
ok((await geos.locator("[data-pj=disktyp]").getAttribute("data-wert")) === "geos" && (await geos.locator("[data-pj=diskname]").inputValue()) === "geoTest" && (await geos.locator("[data-pj=bloecke]").innerText()) === "3", "GEOS-Datei: Typ GEOS, Name aus der Datei, Blöcke ohne CVT-Kopf");
if (process.env.VC_E2E_BILDER) for (const [w, h, z, n] of [[900, 600, 1, "schmal"], [900, 600, 1.5, "zoom"], [1280, 800, 1, "breit"]]) { await page.setViewportSize({ width: w, height: h }); await page.evaluate((z) => window.__vc.setZoom(z), z); await page.waitForTimeout(400); await geos.scrollIntoViewIfNeeded(); await page.screenshot({ path: `${process.env.VC_E2E_BILDER}/geos-${n}.png` }); } await page.evaluate(() => window.__vc.setZoom(1));
await auswahlSetzen(page, geos.locator("[data-pj=disktyp]"), "seq"); await page.waitForTimeout(500);
ok(pfile().disk.entries.find((e) => e.file === "notiz.cvt")?.type === "seq", "GEOS abgewählt: SEQ gespeichert (Datei unverändert)");
await geos.locator("[data-pj=eintrag-weg]").click(); await page.waitForTimeout(500);
// Editor-Daten: kommen mit Vorgabeadresse als Binärdatei auf die Diskette; leere Adresse heißt unverändert
mkdirSync(join(proj, "graphics"), { recursive: true }); writeFileSync(join(proj, "graphics/daten.vcchar"), readFileSync(new URL("../../examples/c64/jumprun/graphics/chars.vcchar", import.meta.url))); await page.evaluate(async () => { await window.__vc.call("tree_reload").catch(() => {}); });
await page.locator("[data-pj=eintrag-datei-hinzu]").click(); await page.locator("[data-pj=eintrag-datei-feld]").fill("graphics/daten.vcchar"); await page.locator("[data-pj=eintrag-datei-ok]").click(); await page.waitForTimeout(600);
const daten = page.locator("[data-pj-eintrag='graphics/daten.vcchar']"), eintrag = () => pfile().disk.entries.find((e) => e.file === "graphics/daten.vcchar");
ok(eintrag()?.address === "$2000" && (await daten.locator("[data-pj=disktyp]").getAttribute("data-wert")) === "prg" && (await daten.locator("[data-pj=bloecke]").innerText()) === "9", "Editor-Datei: Vorgabeadresse, PRG, Blöcke der erzeugten Daten");
await daten.locator("[data-pj=diskadresse]").fill("$3000"); await daten.locator("[data-pj=diskadresse]").blur(); await page.waitForTimeout(500);
ok(eintrag()?.address === "$3000", "Ladeadresse geändert und gespeichert");
await daten.locator("[data-pj=eintrag-weg]").click(); await page.waitForTimeout(500);
ok(!eintrag(), "Editor-Datei wieder entfernt");
// Reihenfolge durch Ziehen am Griff (echte Mausfolge); Esc bricht ab
const folge = () => pfile().disk.entries.map((e) => e.file || e.source).join("|");
const ziehe = async (esc) => {
  const g = await page.locator("[data-pj-eintrag] [data-pj=griff]").nth(0).boundingBox(), z = await page.locator("[data-pj-eintrag]").nth(1).boundingBox();
  await page.mouse.move(g.x + g.width / 2, g.y + g.height / 2); await page.mouse.down(); await page.mouse.move(z.x + 60, z.y + z.height / 2, { steps: 8 });
  const marke = await page.locator("[data-pj-eintrag].ueber-unten").count();
  if (esc) await page.keyboard.press("Escape");
  await page.mouse.up(); await page.waitForTimeout(500); return marke;
};
const vorher = folge();
ok((await ziehe(true)) === 1 && folge() === vorher, "Ziehen zeigt die Einfügemarke; Esc bricht ab");
await ziehe(false);
ok(folge() === vorher.split("|").reverse().join("|"), "Ziehen ändert die Reihenfolge: " + folge());
await ziehe(false);
ok(folge() === vorher, "Zurückgezogen");
await snap("projekt-diskette");
await page.evaluate(() => window.__vc.runCommand("bauen")); await page.waitForTimeout(3000);
ok((await page.locator("[data-pj-karte=dateien] [data-pj-ausgabe$='.d81']").count()) === 1, "Build schreibt das Abbild");
const inhalt = await page.evaluate(async () => (await window.__vc.call("disk_open", { rel: "build/" + (await window.__vc.call("projekt_info")).dir + ".d81" }).catch((e) => String(e))));
ok(/KARTE/.test(JSON.stringify(inhalt)), "Das Abbild enthält die Datei unter ihrem Namen");
unlinkSync(join(proj, "level1.bin")); await seite("uebersicht");
ok(/Datei fehlt: level1\.bin \(Eintrag der Diskette\)/.test(await page.locator("[data-pj-karte=hinweise]").innerText()), "Fehlende Datei der Diskette steht in den Hinweisen");
await page.locator("[data-pj-zur=ausgabe]").click(); await page.waitForTimeout(500);
await page.locator("[data-pj-eintrag='level1.bin'] [data-pj=eintrag-weg]").click(); await page.waitForTimeout(500);
await page.locator("[data-pj=eintrag-weg]").click(); await page.waitForTimeout(500);
ok(pfile().disk.entries.length === 1 && /mindestens einen Eintrag/.test(await page.locator(".toasts").innerText()), "Der letzte Eintrag bleibt");
await auswahlSetzen(page, page.locator("[data-pj=abbild-format]"), "atr"); await page.waitForTimeout(500);
ok((await page.locator("[data-pj=disktyp]").count()) === 0, "Atari: keine Spalte „Typ“");
await snap("projekt-diskette-atari");
await snap("projekt-ausgabe");
// mehrere Disketten: Reiter je Diskette
await page.locator("[data-pj=diskette-hinzu]").click(); await page.waitForTimeout(600);
const datfeld = page.locator("[data-pj=abbild-datei]");
ok(pfile().disks?.length === 1 && (await page.locator("[data-pj-reiter]").count()) === 2 && (await page.locator("[data-pj-disk='2']").count()) === 1 && /-2\.atr$/.test(await datfeld.inputValue()), "Zweite Diskette: eigener Reiter, gewählt, eigene Vorgabe für die Datei");
await page.locator("[data-pj-reiter='1']").click(); await page.waitForTimeout(250);
const erste = await datfeld.inputValue();
await page.locator("[data-pj-reiter='2']").click(); await page.waitForTimeout(250);
await datfeld.fill(erste.toUpperCase().replace("BUILD/", "build/")); await datfeld.blur(); await page.waitForTimeout(600);
ok(!pfile().disks[0].file && /mehrfach/.test(await page.locator(".toasts").innerText()), "Dieselbe Ausgabedatei wird abgelehnt");
await datfeld.fill("build/daten"); await datfeld.blur(); await page.waitForTimeout(600);
ok(pfile().disks[0].file === "build/daten.atr", "Eigene Abbilddatei, Endung ergänzt");
await page.evaluate(() => window.__vc.runCommand("bauen")); await page.waitForTimeout(3000);
ok((await page.locator("[data-pj-karte=dateien] [data-pj-ausgabe='build/daten.atr']").count()) === 1, "Build schreibt auch die zweite Diskette");
ok(/\d+ von 707 Sektoren/.test(await page.locator("[data-pj=belegung]").innerText()) && /^\d+$/.test((await page.locator("[data-pj=bloecke]").first().innerText()).trim()), "Belegung nach dem Build und Sektoren je Eintrag");
await auswahlSetzen(page, page.locator("[data-pj=disk-laufwerk]"), "9"); await page.waitForTimeout(600);
ok(pfile().disks[0].drive === 9 && /D1:/.test(await page.locator("[data-pj=disk-laufwerk-hinweis]").innerText()), "„Beim Start einlegen“: D2: gespeichert, Hinweis zur Startdiskette");
await snap("projekt-zwei-disketten-laufwerk");
await page.locator("[data-pj=diskette-start]").click(); await page.waitForTimeout(600);
ok(pfile().disk.file === "build/daten.atr" && pfile().disks.length === 1 && (await page.locator("[data-pj-disk='1']").count()) === 1, "„Als Startdiskette“ tauscht mit der ersten");
await snap("projekt-zwei-disketten");
await page.locator("[data-pj=abbild-weg]").click(); await page.waitForTimeout(600);
ok(pfile().disk && !pfile().disks && (await page.locator("[data-pj-reiter]").count()) === 1, "Ohne die erste rückt die nächste nach");
await page.locator("[data-pj=abbild-weg]").click(); await page.waitForTimeout(500);
ok(!pfile().disk, "„Diskette entfernen“ entfernt den Abschnitt");

// 6) Export
await seite("export");
ok((await page.locator("[data-pj-karte]").count()) === 3 && (await page.locator("[data-pj-karte=kopieren]").count()) === 1 && /in den jeweiligen Editoren/.test(await page.locator("[data-pj=export]").innerText()), "Export: Karten „Als Paket sichern“, „Paket öffnen“, „Projekt kopieren“ und Hinweis");
await page.locator("[data-pj=kopieren-knopf]").click(); await page.waitForTimeout(600);
ok((await page.locator("dialog[open]").count()) === 1, "„Projekt kopieren …“ öffnet den Kopieren-Dialog");
await page.keyboard.press("Escape"); await page.waitForTimeout(300);

// 7) Befehl „Projekt-Einstellungen …“, Befehlspalette, Kürzel
await page.evaluate(() => window.__vc.runCommand("nav:code")); await page.waitForTimeout(250);
await page.evaluate(() => { void window.__vc.runCommand("projekt_einstellungen"); }); await page.waitForTimeout(300);
ok(await page.evaluate(() => window.__vc.ui.mode === "projekt" && window.__vc.ui.sub.projekt === "einstellungen"), "Befehl „Projekt-Einstellungen …“ öffnet die Seite Einstellungen");
await page.evaluate(() => window.__vc.runCommand("nav:code")); await page.waitForTimeout(250);
await page.keyboard.press("Control+Alt+0"); await page.keyboard.press("Meta+Alt+0"); await page.waitForTimeout(350);
ok(await page.evaluate(() => window.__vc.ui.mode === "projekt"), "Kürzel Cmd/Strg+Alt+0 öffnet den Bereich Projekt");
await page.keyboard.press("Control+k"); await page.keyboard.press("Meta+k"); await page.waitForTimeout(300);
await page.keyboard.type("Ausgabe"); await page.waitForTimeout(300);
ok(/Ausgabe/.test(await page.locator("#pal-list").innerText()), "Befehlspalette findet die Seiten des Bereichs Projekt");
await page.keyboard.press("Escape"); await page.waitForTimeout(200);

// 8) Tastatur und Englisch
await seite("uebersicht");
await page.locator("nav[aria-label] .seg button[aria-haspopup=menu]:visible").click(); await page.waitForSelector("[role=menu]"); await page.keyboard.press("ArrowDown"); await page.keyboard.press("Enter"); await page.waitForTimeout(300);
ok(await page.evaluate(() => window.__vc.ui.sub.projekt) === "einstellungen" && (await page.locator("[role=menu]").count()) === 0, "Menü: Pfeil nach unten und Eingabe wechseln zur nächsten Seite");
await page.evaluate(async () => { await window.__vc.setLanguage("en"); }); await page.waitForTimeout(400);
ok((await hauptNav())[1]?.trim() === "Project" && (await subNav()).map((x) => x.trim()).join("|") === "Overview|Settings|Output|Export|Project structure", "Englisch: " + (await subNav()).map((x) => x.trim()).join(" | "));
for (const s of ["uebersicht", "einstellungen", "ausgabe", "export"]) { await seite(s); ok(!/projekt-[a-z]/.test(await page.locator(".ps").innerText()), "Englisch ohne Schlüssel im Text: " + s); await snap("projekt-en-" + s); }
// Zoom größer auch mit „+“ und „=“ (deutsche Tastatur)
{ const z0 = await page.evaluate(() => window.__vc.ui.zoom); await page.evaluate(() => window.dispatchEvent(new KeyboardEvent("keydown", { key: "+", code: "BracketRight", metaKey: true, bubbles: true, cancelable: true }))); await page.waitForTimeout(250);
  const z1 = await page.evaluate(() => window.__vc.ui.zoom); ok(z1 > z0, "Cmd und „+“ vergrößern den Zoom (" + z0 + " → " + z1 + ")"); await page.evaluate(() => window.__vc.runCommand("zoom_null")); }
await page.evaluate(async () => { await window.__vc.setLanguage("de"); });
console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close();
process.exit(fails.length ? 1 : 0);
