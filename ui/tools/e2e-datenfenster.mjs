// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Daten-Ansichten im eigenen Fenster (dev#116, E4): Hex, Speicher-Karte, Register-Designer. Playwright (WebKit) gegen die Prüfbrücke. Das Hauptfenster ist eine
// Seite, jedes Fenster eine weitere (`fenster.html?fenster=fenster-<art>`); der Kern prüft Rechte und führt sein Fensterbuch wie im Programm.
// Aufruf über tools/e2e-datenfenster.sh: node tools/e2e-datenfenster.mjs <jumprun-Kopie> <zweites Projekt> [Bilder]
import { webkit } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const [proj, anderes, shots] = process.argv.slice(2);
if (!anderes) { console.error("Aufruf: node tools/e2e-datenfenster.mjs <jumprun> <zweites Projekt> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
// Testdateien wie in e2e-daten: 5000 Byte (zwei Seiten), ein PRG; dazu ein Quelltext für den Register-Designer
const roh = Buffer.alloc(5000); for (let i = 0; i < roh.length; i++) roh[i] = (i * 7) % 251; roh[6] = 0xA9; roh[7] = 0x00; roh.write("HELLO", 4500, "latin1");
writeFileSync(join(proj, "test.bin"), roh); writeFileSync(join(proj, "x.prg"), Buffer.from([0x01, 0x08, 0x0b, 0x08, 0x0a, 0x00, 0x9e, 0x32, 0x30, 0x36, 0x31, 0x00, 0x00, 0x00, 0x60]));
writeFileSync(join(proj, "lesen.asm"), ".target c64\n.org $c000\nstart:\n        lda #$02\n        sta $d020\n        rts\n");
const BASIS = `http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}`, BR = process.env.VC_E2E_BRIDGE ?? 17420;
const browser = await webkit.launch();
const kontext = await browser.newContext({ viewport: { width: 1440, height: 900 } });
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
const beobachten = (p, wo) => p.on("pageerror", (e) => { fails.push("Seitenfehler " + wo + " " + e.message); console.log("Seitenfehler", wo, e.message); });
const warte = (p, ms = 500) => p.waitForTimeout(ms);
const snap = async (p, name) => { if (shots) await p.screenshot({ path: join(shots, name + ".png") }); };

const haupt = await kontext.newPage(); beobachten(haupt, "Hauptfenster");
await haupt.goto(`${BASIS}/?bridge=${BR}`); await haupt.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await haupt.evaluate(async (p) => { await window.__vc.setLanguage("de"); window.__vc.setTheme("dark"); window.__vc.setZoom(1); await window.__vc.openProject(p); }, proj); await warte(haupt, 1200);
const befehl = (id) => haupt.evaluate((i) => window.__vc.runCommand(i), id);
const kern = (cmd, args) => haupt.evaluate(([c, a]) => window.__vc.call(c, a), [cmd, args]);
const liste = async () => (await kern("fenster_liste")).map((x) => x.art);
const geloest = (art) => haupt.locator(`[data-testid=geloest][data-art=${art}]`);
async function fenster(art) {
  const p = await kontext.newPage(); beobachten(p, art);
  await p.setViewportSize({ width: 1040, height: 720 });
  await p.goto(`${BASIS}/fenster.html?bridge=${BR}&fenster=fenster-${art}`);
  await p.locator(`[data-testid=ansicht-fenster][data-art=${art}][data-bereit=true]`).waitFor({ timeout: 15000 }); await warte(p, 700);
  return p;
}
/** nichts abgeschnitten: Knöpfe der Kopfzeile, Leisten und Fußzeile im Fenster; die Seite rollt nicht quer */
const ueberlauf = (p) => p.evaluate(() => {
  const W = document.documentElement.getBoundingClientRect().width, H = document.documentElement.getBoundingClientRect().height, out = [];
  for (const el of document.querySelectorAll("[data-rahmen=kopf] button, [data-rahmen=leiste] button, [data-rahmen=fuss], [data-rahmen=ins-haupt]")) {
    const r = el.getBoundingClientRect(); if (!r.width || !r.height || !el.checkVisibility({ visibilityProperty: true })) continue;
    let weg = false; for (let q = el.parentElement; q; q = q.parentElement) { if (getComputedStyle(q).overflowX === "visible") continue; const c = q.getBoundingClientRect(); if (r.left >= c.right - 1 || r.right <= c.left + 1) { weg = true; break; } }
    if (weg) continue;
    if (r.left < -0.5 || r.right > W + 0.5 || r.top < -0.5 || r.bottom > H + 0.5) out.push("außerhalb " + el.outerHTML.slice(0, 120));
    if (el.matches("button") && el.scrollWidth > el.clientWidth + 1) out.push("abgeschnitten " + el.textContent.trim());
  }
  if (document.documentElement.scrollWidth > document.documentElement.clientWidth + 1) out.push("Seite rollt quer");
  return out;
});
async function groessen(p, name) {
  for (const [w, h, z] of [[1040, 720, 1], [640, 480, 1], [640, 480, 1.5]]) {
    await haupt.evaluate((x) => window.__vc.setZoom(x), z); await p.setViewportSize({ width: w, height: h }); await warte(p, 600);
    const u = await ueberlauf(p); ok(u.length === 0, `${name} ${w} × ${h}, Zoom ${z}: nichts abgeschnitten ${u.join(", ")}`);
    await snap(p, `${name}-${w}-${z}`);
  }
  await haupt.evaluate(() => window.__vc.setZoom(1)); await p.setViewportSize({ width: 1040, height: 720 }); await warte(p, 500);
}
async function zurueck(p, art) {
  await p.locator("[data-rahmen=ins-haupt]").click();
  const t0 = Date.now(); let da = false;
  while (!da && Date.now() - t0 < 10000) { await warte(haupt, 200); da = (await geloest(art).count()) === 0 && !(await liste()).includes(art); }
  await warte(haupt, 500); await p.close(); return da;
}

// 1) Hex: herauslösen, Anzeigezustand zieht mit
await befehl("nav:daten:hex"); await warte(haupt, 700);
await haupt.locator("[data-hx=file]", { hasText: "test.bin" }).click(); await warte(haupt, 500);
await haupt.locator("[data-hx=weiter]").click(); await warte(haupt, 400);
await haupt.locator("[data-hx=byte][data-o='4500']").click(); await warte(haupt, 200);
ok((await haupt.locator("[data-rahmen=herausloesen]").count()) === 1, "Hex: Knopf „In eigenem Fenster öffnen“ in der Kopfzeile");
await haupt.locator("[data-rahmen=herausloesen]").click(); await warte(haupt, 600);
ok((await geloest("hex").count()) === 0, "Hex: solange das Fenster nicht bereit ist, bleibt die Ansicht im Hauptfenster");
let hw = await fenster("hex"); await warte(haupt, 600);
ok((await geloest("hex").count()) === 1, "Hex: nach „bereit“ steht im Hauptfenster der Gelöst-Kasten");
ok(/eigenen Fenster/.test(await geloest("hex").innerText()) && /Binärdatei/.test(await geloest("hex").innerText()), "Hex: der Kasten nennt Fenster und Klick im Baum: " + (await geloest("hex").innerText()).replace(/\s+/g, " ").slice(0, 160));
ok(/test\.bin/.test(await hw.locator("[data-rahmen=kopf]").innerText()) && (await hw.locator("[data-hx=seite]").innerText()).trim() === "2 / 2", "Hex: das Fenster zeigt dieselbe Datei auf derselben Seite");
ok((await hw.locator("[data-hx=byte].sel").count()) === 1 && /4500/.test(await hw.locator("[data-hx=auswahl]").innerText().catch(() => "")) || (await hw.locator("[data-hx=auswahl]").count()) === 1, "Hex: die Auswahl zieht mit");
ok((await hw.locator("[data-rahmen=herausloesen]").count()) === 0 && (await hw.locator("[data-rahmen=ins-haupt]").count()) === 1 && (await hw.locator("[data-area=seitenleiste]").count()) === 0, "Hex: im Fenster nur „Ins Hauptfenster“, kein Projektbaum");
ok((await kern("fenster_dokumente", { eigene: [] })).length === 0, "Hex: nichts Ungespeichertes (die Ansicht verändert nie eine Datei)");
await snap(haupt, "1-hex-geloest"); await snap(hw, "1-hex-fenster");
await groessen(hw, "hex");
// eine Binärdatei im Hauptfenster öffnen: sie erscheint im Fenster, das Hauptfenster bleibt beim Kasten
await haupt.evaluate(() => window.__vc.openFile("x.prg")); await warte(hw, 900);
ok(/x\.prg/.test(await hw.locator("[data-rahmen=kopf]").innerText()) && (await geloest("hex").count()) === 1, "Hex: eine Binärdatei aus dem Hauptfenster öffnet im Hex-Fenster");
await hw.locator("[data-hx=file]", { hasText: "test.bin" }).first().click(); await warte(hw, 600);
await hw.locator("[data-hx=suche]").fill("HELLO"); await hw.locator("[data-hx=suchen]").click(); await warte(hw, 600);
ok(/Gefunden/.test(await hw.locator("[data-hx=status]").innerText()), "Hex: Suche im Fenster arbeitet");
ok(await zurueck(hw, "hex"), "Hex: „Ins Hauptfenster“ bringt die Ansicht zurück");
ok(await haupt.evaluate(() => window.__vc.hx.rel === "test.bin" && window.__vc.hx.query === "HELLO" && window.__vc.hx.sel?.a === 4500 && window.__vc.hx.page?.page === 1), "Hex: Datei, Suche und Auswahl des Fensters gelten wieder im Hauptfenster");

// 2) Speicher-Karte: braucht einen Build; Filter und gewählte Seite ziehen mit, jeder neue Build erreicht das Fenster
await befehl("nav:daten:speicher"); await warte(haupt, 600);
if (!(await haupt.evaluate(() => window.__vc.spk.info?.built))) { await haupt.evaluate(() => { void window.__vc.runCommand("bauen"); }); await haupt.waitForFunction(() => /Build fertig/.test(document.querySelector("footer.status")?.innerText ?? ""), null, { timeout: 120000 }); await warte(haupt, 800); }
await haupt.locator("[data-spk=filter][data-id=ram]").click(); await haupt.locator("[data-spk=seite][data-p='1']").click(); await warte(haupt, 700);
ok(/\$0100–\$01FF/.test(await haupt.locator("[data-spk=adresse]").innerText()), "Speicher: im Hauptfenster ist Seite $01 gewählt");
await haupt.locator("[data-rahmen=herausloesen]").click(); const sw = await fenster("speicher"); await warte(haupt, 700);
ok((await geloest("speicher").count()) === 1 && /Build/.test(await geloest("speicher").innerText()), "Speicher: Gelöst-Kasten im Hauptfenster, nennt den Build");
ok((await sw.locator("[data-spk=seite]").count()) === 256 && /\$0100–\$01FF/.test(await sw.locator("[data-spk=adresse]").innerText()), "Speicher: 256 Seiten, die gewählte Seite $0100 zieht mit: " + (await sw.locator("[data-spk=adresse]").innerText().catch(() => "keine Seite")) + " " + await sw.evaluate(() => JSON.stringify([window.__vc?.spk?.info?.sel, window.__vc?.spk?.filter])));
ok((await sw.locator("[data-spk=filter][data-id=ram]").getAttribute("aria-pressed")) === "true", "Speicher: der Filter RAM zieht mit");
await sw.locator("[data-spk=seite][data-p='2']").click(); await warte(sw, 700);
await groessen(sw, "speicher");
await snap(sw, "2-speicher-fenster");
await haupt.evaluate(() => { void window.__vc.runCommand("bauen"); }); await haupt.waitForFunction(() => /Build fertig/.test(document.querySelector("footer.status")?.innerText ?? ""), null, { timeout: 120000 }); await warte(sw, 1500);
ok((await sw.locator("[data-spk=seite]").count()) === 256 && (await sw.locator("[data-spk=karte]").count()) === 1, "Speicher: das Fenster folgt einem neuen Build");
ok(await zurueck(sw, "speicher"), "Speicher: „Ins Hauptfenster“");
ok(await haupt.evaluate(() => window.__vc.spk.filter === "ram" && window.__vc.spk.info?.sel === 2), "Speicher: Filter und gewählte Seite gelten wieder im Hauptfenster");

// 3) Register-Designer: bestimmte Bits ziehen mit; Zieldatei und Einfügen laufen über das Hauptfenster
await haupt.evaluate(async () => { await window.__vc.openFile("lesen.asm"); }); await befehl("nav:code"); await warte(haupt, 800);
await haupt.locator(".cm-line", { hasText: "rts" }).first().click(); await haupt.keyboard.press("Home"); await warte(haupt, 200);
await befehl("nav:daten:register"); await warte(haupt, 900);
await haupt.locator("[data-rg=reg]").first().waitFor({ timeout: 10000 });
await haupt.locator(`[data-rg=reg][data-label="vic2.ctrl1"]`).click(); await haupt.locator("[data-rg=bit][data-n='5']").click(); await warte(haupt, 700);
ok((await haupt.locator("[data-rahmen=herausloesen]").count()) === 1, "Register: Knopf in der Kopfzeile");
await haupt.locator("[data-rahmen=herausloesen]").click(); const rw = await fenster("register"); await warte(haupt, 900);
ok((await geloest("register").count()) === 1, "Register: Gelöst-Kasten im Hauptfenster");
ok(/\$D011/.test(await rw.locator("[data-rahmen=name]").innerText()) && (await rw.locator("[data-rg=bit][data-n='5']").getAttribute("aria-pressed")) === "true", "Register: gewähltes Register und gesetztes Bit ziehen mit: " + (await rw.locator("[data-rahmen=name]").innerText()));
await rw.locator("[data-rg=code]").waitFor({ timeout: 8000 });
ok(/ora #%00100000/.test(await rw.locator("[data-rg=code]").innerText()), "Register: der Code ist da");
ok(/lesen\.asm/.test(await rw.locator("[data-rg=ziel]").innerText()), "Register: die Zieldatei kommt vom aktiven Reiter des Hauptfensters: " + (await rw.locator("[data-rg=ziel]").innerText()).replace(/\s+/g, " "));
await snap(rw, "3-register-fenster");
await groessen(rw, "register");
await rw.locator("[data-rg=einfuegen]").click(); await warte(rw, 900);
ok(/eingefügt/.test(await rw.locator(".toasts").innerText().catch(() => "")), "Register: „Einfügen“ meldet Datei und Zeile im Fenster: " + (await rw.locator(".toasts").innerText().catch(() => "")).replace(/\s+/g, " "));
await befehl("nav:code"); await warte(haupt, 700);
ok(/ora #%00100000/.test(await haupt.evaluate(() => document.querySelector(".cm-content")?.innerText ?? "")), "Register: der Code steht im Quelltext-Reiter des Hauptfensters (ungespeichert)");
// „Aus Quelltext lesen“ im Fenster: die Auswahl liefert das Hauptfenster
await haupt.locator(".cm-line", { hasText: "sta $d020" }).first().click(); await warte(haupt, 300);
await kern("fenster_befehl", { id: "register_uebernehmen", von: "fenster-register" }); await warte(rw, 1500);
ok(/Rahmenfarbe|\$D020/.test(await rw.locator("[data-rahmen=name]").innerText()), "Register: „Aus Quelltext lesen“ im Fenster wählt $D020 (Auswahl aus dem Hauptfenster): " + (await rw.locator("[data-rahmen=name]").innerText()));
ok(await zurueck(rw, "register"), "Register: „Ins Hauptfenster“");
ok(await haupt.evaluate(() => window.__vc.rg.order.length >= 1 && !!window.__vc.rg.vals["vic2.border"]), "Register: die bestimmten Bits gelten wieder im Hauptfenster");
await befehl("speichern"); await warte(haupt, 500);

// 4) Tastatur und Menü: Cmd/Strg+Alt+A löst und holt zurück; je Art ein Fenster
await befehl("nav:daten:hex"); await warte(haupt, 500);
await befehl("fenster_herausloesen"); hw = await fenster("hex"); await warte(haupt, 600);
ok((await geloest("hex").count()) === 1, "Befehl „In eigenem Fenster öffnen“ löst die Hex-Ansicht");
await befehl("fenster_herausloesen"); await warte(haupt, 1200);
ok((await geloest("hex").count()) === 0 && !(await liste()).includes("hex"), "derselbe Befehl holt sie zurück"); await hw.close();
await befehl("fenster_herausloesen"); hw = await fenster("hex"); await warte(haupt, 600);
await befehl("fenster_herausloesen"); await warte(haupt, 300);
ok((await liste()).filter((a) => a === "hex").length <= 1, "je Art höchstens ein Fenster");
await kern("fenster_schliessen", { art: "hex" }); await warte(haupt, 800); await hw.close();
ok((await geloest("hex").count()) === 0 && (await haupt.locator("[data-hx=raster], [data-hx=files], .blank").count()) >= 1, "Schließen des Fensters gibt die Ansicht an das Hauptfenster zurück (es zeigt sie nicht von selbst anders)");

// 5) Projektwechsel: jedes Projekt merkt sich seine Fenster mit Datei
await befehl("nav:daten:hex"); await haupt.locator("[data-hx=file]", { hasText: "test.bin" }).first().click(); await warte(haupt, 500);
await haupt.locator("[data-rahmen=herausloesen]").click(); let h2 = await fenster("hex"); await warte(haupt, 700);
await befehl("nav:daten:register"); await warte(haupt, 700);
await haupt.locator("[data-rahmen=herausloesen]").click(); let r2 = await fenster("register"); await warte(haupt, 700);
await haupt.evaluate((p) => window.__vc.openProject(p), anderes); await warte(haupt, 1800);
ok(!(await liste()).some((a) => ["hex", "register", "speicher"].includes(a)), "Projektwechsel schließt die Daten-Fenster: " + (await liste()).join()); await h2.close(); await r2.close();
await haupt.evaluate((p) => window.__vc.openProject(p), proj); await warte(haupt, 1800);
ok((await liste()).includes("hex") && (await liste()).includes("register"), "Zurück im ersten Projekt sind beide Fenster wieder da: " + (await liste()).join());
h2 = await fenster("hex"); r2 = await fenster("register"); await warte(haupt, 700);
ok(/test\.bin/.test(await h2.locator("[data-rahmen=kopf]").innerText()), "… das Hex-Fenster mit seiner Datei");
ok((await kern("fenster_gemerkt")).some((x) => x.art === "hex" && x.datei === "test.bin") && (await kern("fenster_gemerkt")).some((x) => x.art === "register"), "Gemerkt: Hex mit Datei, Register");
// 6) Fremder Kontext: ein zweites, nie mit einem Projekt belegtes Hauptfenster meldet „kein Projekt“ und leert die Fenster nicht; das echte Schließen (projektEnde) tut es weiter
const projektRoot = () => h2.evaluate(async () => (await import("/src/lib/state.svelte.ts")).ui.project?.root ?? null);   // Vite liefert dasselbe Modul wie die Seite
const kopfVorher = await projektRoot(); ok(!!kopfVorher, "Das Hex-Fenster hat sein Projekt: " + kopfVorher);
await kern("fenster_kontext", { kontext: { project: false, projekt: null, target: "", editorsOff: [], quelltext: { asm: [], basic: [] }, aktiv: null, projektEnde: false } }); await warte(haupt, 700);
ok((await projektRoot()) === kopfVorher, "Ein fremder Kontext ohne Projekt lässt das Fenster unverändert");
await kern("fenster_kontext", { kontext: { project: false, projekt: null, target: "", editorsOff: [], quelltext: { asm: [], basic: [] }, aktiv: null, projektEnde: true } }); await warte(haupt, 700);
ok((await projektRoot()) === null, "Ein Kontext mit projektEnde (Projekt geschlossen) leert das Fenster weiter");
await kern("fenster_kontext", { kontext: { project: true, projekt: await haupt.evaluate(() => window.__vc.ui.project), target: "", editorsOff: [], quelltext: { asm: [], basic: [] }, aktiv: null } }); await warte(haupt, 700);
await r2.locator("[data-rahmen=ins-haupt]").click(); await warte(haupt, 900); await r2.close();
ok(!(await kern("fenster_gemerkt")).some((x) => x.art === "register"), "Ein selbst zurückgeholtes Fenster ist für das Projekt vergessen");

console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close();
process.exit(fails.length ? 1 : 0);
