// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest der geführten Tour (DESIGN.md §11.19): alle Schritte der Schnellübersicht bei 1440 × 900 und 900 × 600, Zoom 1,0 und 1,5, Deutsch und Englisch.
// Geprüft: die Karte verdeckt ihre Stelle nicht und liegt samt Knöpfen frei im Fenster; Tastatur; Erststart-Hinweis; Übungsprojekt gesperrt;
// nach Ende und Abbruch bleibt nichts zurück (Projekt, Reiter, unbenannter Reiter, Bereich, Layout, „Zuletzt geöffnet“, Dateien, Übungsordner).
// Danach alle Bereichstouren, „Alles“, „Tour zu dieser Ansicht“, Fortsetzen und „Neu in …“ (Versionsfall Update).
// Aufruf: node tools/e2e-tour.mjs <Ordner mit den Kopien jumprun und anderes> <Konfigurationsordner der App> [Bilderordner]
import * as pw from "playwright";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";

if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const [ordner, cfg, shots] = process.argv.slice(2);
if (!ordner || !cfg) { console.error("Aufruf: node tools/e2e-tour.mjs <Projektordner> <Konfigurationsordner> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const ENGINE = process.env.VC_E2E_BROWSER ?? "webkit";
const browser = await pw[ENGINE].launch();
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
page.on("pageerror", (e) => { fails.push("Seitenfehler " + e.message); console.log("Seitenfehler", e.message); });
const warte = (ms = 500) => page.waitForTimeout(ms);
const proj = join(ordner, "jumprun"), anderes = join(ordner, "anderes");
const bild = async (name) => { if (shots) await page.screenshot({ path: join(shots, `${name}.png`) }); };
const vc = (fn, arg) => page.evaluate(fn, arg);
const kern = (cmd, args) => vc(([c, a]) => window.__vc.call(c, a), [cmd, args]);
const summe = (dir) => { const h = createHash("sha256"); const lauf = (d) => { for (const f of readdirSync(d).sort()) { if (f === "build" || f.startsWith(".")) continue; const p = join(d, f); if (statSync(p).isDirectory()) lauf(p); else h.update(f).update(readFileSync(p)); } }; lauf(dir); return h.digest("hex"); };
const uebungsordner = () => (existsSync(join(cfg, "uebung")) ? readdirSync(join(cfg, "uebung")) : []);
/** Auf eine Bedingung warten statt auf eine feste Zeit (Öffnen und Zurückkehren dauern je nach Rechner) */
const bis = async (fn, ms = 15000) => { const ab = Date.now(); while (Date.now() - ab < ms) { if (await fn()) return true; await warte(100); } return false; };
const da = (sel) => page.locator(sel).count().then((c) => c > 0);
const klick = async (sel) => { await page.locator(sel).first().click(); await warte(); };
const schrittText = () => page.locator('[data-testid="tour-schritt"]').textContent();
const zustand = () => vc(() => { const v = window.__vc; return JSON.stringify({ root: v.ui.project?.root ?? null, tabs: v.ed.tabs.map((x) => x.rel.startsWith("\u0001") ? "(unbenannt)" : x.rel), active: v.ed.active?.startsWith("\u0001") ? "(unbenannt)" : v.ed.active, mode: v.ui.mode, sub: v.ui.sub.daten, sidebar: v.ui.sidebar, panel: v.ui.panel, extra: v.ui.extra }); });

const laden = async () => { await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready); await vc(async () => { await window.__vc.setLanguage("de"); window.__vc.setTheme("dark"); window.__vc.setZoom(1); }); await warte(1200); };
await laden();

/** Karte, Rahmen und Stelle messen */
const messen = () => vc(() => {
  const karte = document.querySelector("[data-tour-karte]"), rahmen = document.querySelector("[data-tour-rahmen]");
  if (!karte) return null;
  const r = karte.getBoundingClientRect(), W = window.innerWidth, H = window.innerHeight;
  const nr = window.__vcSchritt;
  const q = rahmen?.getBoundingClientRect();
  const schnitt = q ? Math.max(0, Math.min(r.right, q.right) - Math.max(r.left, q.left)) * Math.max(0, Math.min(r.bottom, q.bottom) - Math.max(r.top, q.top)) : 0;
  const verdeckt = [...karte.querySelectorAll("button")].filter((b) => { b.scrollIntoView({ block: "nearest" }); const x = b.getBoundingClientRect(); const h = document.elementFromPoint(x.left + x.width / 2, x.top + x.height / 2); return !(h && (h === b || b.contains(h) || h.closest(".toasts"))); }).map((b) => b.textContent.trim() || b.getAttribute("aria-label"));
  return { nr, klasse: karte.className, r: [r.left, r.top, r.right, r.bottom].map(Math.round), q: q ? [q.left, q.top, q.right, q.bottom].map(Math.round) : null, schnitt: Math.round(schnitt), imFenster: r.left >= -1 && r.top >= -1 && r.right <= W + 1 && r.bottom <= H + 1, breit: karte.scrollWidth - karte.clientWidth, hoch: karte.scrollHeight - karte.clientHeight, verdeckt };
});
const NUR_BEREICHE = !!process.env.VC_TOUR_NUR_BEREICHE;   // beim Entwickeln: nur die Bereichstouren
if (!NUR_BEREICHE) {
// ---------------------------------------------------------------- Erststart-Hinweis
if (await da('[data-start="welcome-later"]')) {
  ok(!(await da("[data-tour-hinweis]")), "Hinweis: nie neben dem Willkommensfenster");
  await klick('[data-start="welcome-later"]');
}
ok(await da("[data-tour-hinweis]"), "Hinweis: Zeile auf der Startseite");
ok(await da('[data-status="tour"]'), "Hinweis: Eintrag in der Statuszeile");
ok(await vc(() => !document.querySelector("[data-tour-hinweis]").contains(document.activeElement)), "Hinweis: holt keinen Fokus");
await bild("01-start-hinweis");
await klick('[data-tour-hinweis-knopf="spaeter"]');
ok(!(await da("[data-tour-hinweis]")) && !(await da('[data-status="tour"]')), "Hinweis: „Später“ blendet aus");
ok((await kern("tour_stand")).hinweis_gezeigt === 1, "Hinweis: „Später“ wird gezählt");
await laden(); if (await da('[data-start="welcome-later"]')) await klick('[data-start="welcome-later"]');
ok(await da("[data-tour-hinweis]"), "Hinweis: beim nächsten Start wieder da");

// ---------------------------------------------------------------- alle Schritte in allen Größen
const ANKER = ["nav.haupt", "baum.projekt", "code.editor", "kopf.ziel", "kopf.bauen", "rahmen.kopfzeile", "kopf.befehle"];
const durchlauf = async (W, H, z, sprache) => {
  const wo = `${W}×${H} Zoom ${z} ${sprache}`;
  await page.setViewportSize({ width: W, height: H });
  await vc(async ([z, s]) => { await window.__vc.setLanguage(s); window.__vc.setZoom(z); }, [z, sprache]); await warte(700);
  await vc(() => window.__vc.runCommand("tour_start")); await page.waitForSelector("[data-tour-karte]", { timeout: 15000 }); await warte(1200);
  ok(await vc(() => window.__vc.ui.project?.uebung === true), `${wo}: läuft im Übungsprojekt`);
  ok(await vc(() => !!document.activeElement?.closest("[data-tour-karte]")), `${wo}: Fokus beim Start in der Karte`);
  ok(await da('[data-testid="status-uebung"]'), `${wo}: Statuszeile nennt das Übungsprojekt`);
  ok(await vc(() => window.__vc.wz.hinweis === true) && !(await da('[data-status="einrichtung"]')), `${wo}: im Übungsprojekt kein Hinweis „Einrichtung noch nicht gemacht“`);
  for (let i = 0; i < 7; i++) {
    await bis(() => vc(([nr, datei]) => !!document.querySelector("[data-tour-rahmen]") && document.querySelector('[data-testid="tour-schritt"]')?.textContent.includes(`${nr} `) && (datei ? window.__vc.ed.active === "jumprun.asm" : true), [i + 1, i !== 5]));
    await warte(500);
    const m = await messen();
    ok((await schrittText()).includes(`${i + 1} `), `${wo} Schritt ${i + 1}: Zähler`);
    ok(m && m.q, `${wo} Schritt ${i + 1}: Stelle markiert`);
    const stelle = await vc(([a, ersatz]) => [...document.querySelectorAll(`[data-tour="${a}"], [data-tour="${ersatz}"]`)].some((e) => e.getClientRects().length && e.getBoundingClientRect().width > 0), [ANKER[i], ANKER[i] === "kopf.befehle" ? "kopf.mehr" : ANKER[i]]);
    ok(stelle, `${wo} Schritt ${i + 1}: Anker ${ANKER[i]} sichtbar`);
    ok(m.schnitt === 0, `${wo} Schritt ${i + 1}: Karte verdeckt die Stelle nicht (${m.klasse.split(" ")[1]}, Karte ${m.r}, Stelle ${m.q})`);
    ok(m.imFenster && m.breit <= 1 && m.verdeckt.length === 0, `${wo} Schritt ${i + 1}: Karte und Knöpfe frei im Fenster (${m.r} quer +${m.breit}${m.verdeckt.length ? ` verdeckt: ${m.verdeckt}` : ""})`);
    ok(await vc(() => document.documentElement.scrollWidth <= window.innerWidth + 1), `${wo} Schritt ${i + 1}: Fenster läuft nicht quer über`);
    if (i !== 5) ok(await vc(() => window.__vc.ed.active === "jumprun.asm" && !!document.querySelector(".cm-content")), `${wo} Schritt ${i + 1}: jumprun.asm ist offen (${await vc(() => JSON.stringify([window.__vc.ed.active, window.__vc.ed.tabs.map((x) => x.rel), window.__vc.ui.mode]))})`);
    await bild(`t-${W}x${H}-z${z}-${sprache}-${i + 1}`);
    if (await da('[data-tour-knopf="mehr"]')) { await klick('[data-tour-knopf="mehr"]'); const o = await messen(); ok(o.imFenster && o.verdeckt.length === 0 && o.schnitt === 0, `${wo} Schritt ${i + 1}: „Mehr“ aufgeklappt, Karte frei (${o.r}, Stelle ${o.q})`); if (i === 2) await bild(`t-${W}x${H}-z${z}-${sprache}-${i + 1}-mehr`); await klick('[data-tour-knopf="mehr"]'); }
    if (i === 4) {
      await vc(() => window.__vc.buildRun());
      ok(await bis(() => vc(() => !!window.__vc.bau.last && !window.__vc.bau.running), 60000), `${wo}: Build läuft zu Ende (${await vc(() => JSON.stringify({ running: window.__vc.bau.running, last: window.__vc.bau.last?.ok ?? null, log: window.__vc.bau.log.slice(-4).map((l) => l.text), toasts: window.__vc.ui.toasts.map((x) => x.text) }))})`);
      ok(await vc(() => !!window.__vc.bau.last?.ok), `${wo}: Build im Übungsprojekt gelingt`);
      await warte(600);
    }
    if (i < 6) await klick('[data-tour-knopf="weiter"]');
  }
  await klick('[data-tour-knopf="weiter"]'); await bis(() => uebungsordner().length === 0); await warte(400);
  ok(!(await da("[data-tour-karte]")) && !(await da("[data-tour-rahmen]")), `${wo}: „Fertig“ beendet die Tour`);
  ok(uebungsordner().length === 0, `${wo}: Übungsordner gelöscht (${uebungsordner()})`);
};
const zuletztListe = async () => JSON.stringify((await kern("recent_list")).map(({ ago, ...r }) => r)); // ohne „ago“ (relative Zeit wird bei langen Läufen „vor N Min.“)
const vorherZuletzt = await zuletztListe();
for (const [W, H, z, s] of [[1440, 900, 1, "de"], [900, 600, 1, "de"], [900, 600, 1.5, "de"], [1440, 900, 1.5, "de"], [1440, 900, 1, "en"], [900, 600, 1.5, "en"]]) await durchlauf(W, H, z, s);
ok(await vc(() => window.__vc.ui.project === null), "ohne Projekt gestartet: danach wieder ohne Projekt");
ok((await zuletztListe()) === vorherZuletzt, "„Zuletzt geöffnet“ unverändert");
const st = await kern("tour_stand");
ok(st.fertig.includes("schnell") && st.fortsetzen === "", "tour.json: beendet gemerkt");
ok(!(await da("[data-tour-hinweis]")), "Hinweis nach beendeter Tour weg");

// ---------------------------------------------------------------- eigener Stand bleibt
await page.setViewportSize({ width: 1440, height: 900 });
await vc(async () => { await window.__vc.setLanguage("de"); window.__vc.setZoom(1); });
await vc(async (p) => { await window.__vc.openProject(p); }, proj); await warte(900);
ok(await da('[data-status="einrichtung"]'), "nach der Tour, im eigenen Projekt: Hinweis zur Einrichtung wie bisher");
await vc(async () => { await window.__vc.openFile("jumprun.asm"); await window.__vc.openFile("hal_c64.asm"); await window.__vc.runCommand("neue_notiz"); }); await warte(500);
await vc(() => document.querySelector(".cm-content")?.focus()); await page.keyboard.type("meine Notiz bleibt"); await warte(400);
await vc(() => { window.__vc.runCommand("nav:daten:hex"); window.__vc.ui.sidebar = false; }); await warte(700);
const vorher = await zustand(), sumVorher = summe(proj), zuletzt = await zuletztListe();
const notiz = () => vc(() => window.__vc.ed.tabs.some((x) => x.rel.startsWith("\u0001")));
ok(await notiz(), "Ausgangslage: unbenannter Reiter offen");
await vc(() => window.__vc.runCommand("tour_start")); await page.waitForSelector("[data-tour-karte]", { timeout: 15000 }); await warte(900);
ok(!(await da("dialog[open]")), "nur unbenannter Reiter ungespeichert: keine Nachfrage nötig");
// Tastatur
await page.keyboard.press("ArrowRight"); await warte(700); ok((await schrittText()).includes("2 "), "Tastatur: Pfeil rechts");
await page.keyboard.press("ArrowRight"); await warte(900); ok((await schrittText()).includes("3 "), "Tastatur: zweimal weiter");
await page.keyboard.press("ArrowLeft"); await warte(700); ok((await schrittText()).includes("2 "), "Tastatur: Pfeil links");
await page.keyboard.press("ArrowRight"); await warte(900);
// WebKit (wie Safari) erreicht Knöpfe erst mit Wahltaste + Tab
const reihe = []; for (let i = 0; i < 6; i++) { await page.keyboard.press(ENGINE === "webkit" ? "Alt+Tab" : "Tab"); reihe.push(await vc(() => document.activeElement?.dataset?.tourKnopf ?? (document.activeElement?.closest("[data-tour-karte]") ? "karte" : "draussen"))); }
ok(["schliessen", "springen", "spaeter", "zurueck", "weiter"].every((k) => reihe.includes(k)), `Tastatur: Tab erreicht alle Knöpfe (${reihe.join(" ")})`);
await klick('[data-tour-knopf="springen"]');
ok(await vc(() => !!document.activeElement?.closest('[data-tour="code.editor"]')), "„Zur Stelle springen“ setzt den Fokus in die Stelle");
await page.keyboard.type("; x"); await warte(300);
ok((await schrittText()).includes("3 "), "im Editor gehören die Tasten dem Editor");
await vc(() => window.__vc.runCommand("speichern")); await warte(600);
ok((await page.locator(".toasts").textContent()).includes("Speichern gesperrt"), "Speichern im Übungsprojekt: Klartext");
await bild("u-speichern-gesperrt");
await vc(() => window.__vc.runCommand("starten")); await warte(900);
ok((await page.locator(".toasts").textContent()).includes("kein Emulator"), "Starten im Übungsprojekt: Klartext, kein Emulator");
await vc(() => window.__vc.runCommand("tour_zur_karte")); await warte(500);
ok(await vc(() => !!document.activeElement?.closest("[data-tour-karte]")), "„Tour: zur Karte“ holt den Fokus zurück");
await vc(() => { window.__vc.ui.palette = true; }); await warte(600); ok(!(await da("[data-tour-karte]")), "Dialog offen: Karte ausgeblendet");
await vc(() => { window.__vc.ui.palette = false; }); await warte(600); ok(await da("[data-tour-karte]"), "Dialog zu: Karte wieder da");
await vc(() => window.__vc.runCommand("nav:musik")); await warte(700);
ok((await page.locator('[data-tour-knopf="springen"]').textContent()).includes("Zur Stelle zurück"), "woanders geklickt: „Zur Stelle zurück“");
await klick('[data-tour-knopf="springen"]'); ok(await vc(() => window.__vc.ui.mode === "code"), "„Zur Stelle zurück“ stellt die Ansicht her");
await vc(() => window.__vc.runCommand("tour_zur_karte")); await warte(400);
await page.keyboard.press("Escape");
await bis(async () => (await zustand()) === vorher && uebungsordner().length === 0);
await warte(400);
ok(!(await da("[data-tour-karte]")), "Esc in der Karte = Später");
ok((await zustand()) === vorher, `Später: Projekt, Reiter, Bereich und Layout wie vorher (${await zustand()} statt ${vorher})`);
ok(await vc(() => window.__vc.ed.tabs.some((x) => x.rel.startsWith("\u0001"))), "unbenannter Reiter ist wieder da");
await vc(() => { const t = window.__vc.ed.tabs.find((x) => x.rel.startsWith("\u0001")); window.__vc.ui.mode = "code"; return t.rel; }); await warte(300);
await klick('.tab:has-text("Notiz")').catch(() => {});
ok((await page.locator(".cm-content").first().textContent()).includes("meine Notiz bleibt"), "sein Text ist erhalten");
ok(summe(proj) === sumVorher, "Projektdateien unverändert");
ok((await zuletztListe()) === zuletzt, "„Zuletzt geöffnet“ unverändert (auch beim Zurückkehren)");
ok(uebungsordner().length === 0, "Übungsordner gelöscht");
ok((await kern("tour_stand")).fortsetzen === "schnell.editor", "tour.json merkt die Stelle");

// Fortsetzen aus der Hilfe
await vc(() => window.__vc.runCommand("hilfe_reiter")); await warte(1200);
ok(await da('[data-tour-kasten] [data-tour-start="fortsetzen"]'), "Hilfe: Kasten „Touren“ mit „Fortsetzen“");
await bild("h-hilfe-touren");
await klick('[data-tour-start="fortsetzen"]'); await page.waitForSelector("[data-tour-karte]", { timeout: 15000 }); await warte(1200);
ok((await schrittText()).includes("3 "), "Fortsetzen beginnt beim gemerkten Schritt");
// Schließen
await klick('[data-tour-knopf="schliessen"]'); await warte(1500);
ok(await vc(() => window.__vc.ui.extra === "help"), "Schließen: zurück in der Hilfe, aus der gestartet wurde");
ok((await kern("tour_stand")).fortsetzen === "", "Schließen: nichts zum Fortsetzen");

// Ungespeicherte Änderung: übliche Nachfrage, Abbrechen startet nicht
await vc(async () => { window.__vc.ui.extra = null; window.__vc.ui.mode = "code"; await window.__vc.openFile("jumprun.asm"); }); await warte(700);
await page.locator(".cm-content").first().click(); await page.keyboard.type(";"); await warte(400);
await vc(() => { void window.__vc.runCommand("tour_start"); }); await warte(900);
ok(await da("dialog[open]"), "ungespeicherte Änderung: Nachfrage vor der Tour");
await page.keyboard.press("Escape"); await warte(700);
ok(!(await da("[data-tour-karte]")) && (await vc(() => window.__vc.ui.project?.uebung !== true)), "Abbrechen: keine Tour, Projekt bleibt");
await page.keyboard.press("Meta+z"); await warte(400);

// Anderes Projekt öffnen: die Tour pausiert still
await vc(async (p) => { await window.__vc.openProject(p); }, anderes); await warte(1200);
await vc(() => window.__vc.runCommand("tour_start")); await page.waitForSelector("[data-tour-karte]", { timeout: 15000 }); await warte(900);
await vc(async (p) => { await window.__vc.openProject(p); }, proj); await warte(1500);
ok(!(await da("[data-tour-karte]")) && (await vc((p) => window.__vc.ui.project.root.endsWith("jumprun") && !window.__vc.ui.project.uebung, proj)), "anderes Projekt: Tour pausiert, das Projekt bleibt offen");
ok(uebungsordner().length === 0, "Übungsordner auch dann gelöscht");
ok((await kern("tour_stand")).fortsetzen === "schnell.nav", "pausiert: Stelle gemerkt");
ok(!JSON.stringify(await kern("recent_list")).includes("uebung"), "das Übungsprojekt steht nie in „Zuletzt geöffnet“");

// „Nein danke“ bleibt
await kern("tour_merken", { hinweis: "nein" }); await laden(); if (await da('[data-start="welcome-later"]')) await klick('[data-start="welcome-later"]');
ok(!(await da("[data-tour-hinweis]")) && !(await da('[data-status="tour"]')), "„Nein danke“: kein Hinweis mehr");

}
// ---------------------------------------------------------------- Bereichstouren
const tourStand = () => vc(() => ({ name: window.__vc.tour.name, nr: window.__vc.tour.nr, n: window.__vc.tour.schritte.length, s: JSON.parse(JSON.stringify(window.__vc.tour.schritte[window.__vc.tour.nr] ?? null)), aktiv: window.__vc.tour.aktiv, wechselt: window.__vc.tour.wechselt }));
/** Ein Schritt: Stelle sichtbar und markiert, Karte frei und ganz im Fenster, nichts läuft quer über */
const pruefeSchritt = async (wo) => {
  const sel = await vc(() => { const s = window.__vc.tour.schritte[window.__vc.tour.nr]; return `[data-tour="${s.anker}"]`; });
  const da1 = await bis(async () => (await da("[data-tour-rahmen]")) && (await vc((q) => [...document.querySelectorAll(q)].some((e) => e.getBoundingClientRect().width > 0), sel)), 20000);
  await warte(600);
  const x = await tourStand(), id = `${x.s.tour}.${x.s.id}`, m = await messen();
  ok(da1 && m?.q, `${wo} ${id}: Anker ${x.s.anker} sichtbar und markiert`);
  if (!m?.q) { await bild(`fehlt-${wo}-${id}`.replace(/[^\w.-]+/g, "_")); return; }
  // Nicht nur im Dokument: auch innerhalb aller Spalten, die die Stelle abschneiden
  const sichtHoehe = await vc((q) => Math.max(0, ...[...document.querySelectorAll(q)].map((e) => {
    const r = e.getBoundingClientRect(); let o = r.top, u = Math.min(r.bottom, window.innerHeight);
    for (let p = e.parentElement; p; p = p.parentElement) if (getComputedStyle(p).overflowY !== "visible") { const c = p.getBoundingClientRect(); o = Math.max(o, c.top); u = Math.min(u, c.bottom); }
    return Math.min(u - o, r.height) - Math.min(32, r.height);
  })), sel);
  ok(sichtHoehe >= -1, `${wo} ${id}: Stelle liegt im sichtbaren Ausschnitt (${Math.round(sichtHoehe)})`);
  ok(m.schnitt === 0, `${wo} ${id}: Karte verdeckt die Stelle nicht (${m.klasse.split(" ")[1]}, Karte ${m.r}, Stelle ${m.q})`);
  ok(m.imFenster && m.breit <= 1 && m.verdeckt.length === 0, `${wo} ${id}: Karte und Knöpfe frei im Fenster (${m.r} quer +${m.breit}${m.verdeckt.length ? ` verdeckt: ${m.verdeckt}` : ""})`);
  ok(await vc(() => document.documentElement.scrollWidth <= window.innerWidth + 1), `${wo} ${id}: Fenster läuft nicht quer über`);
  ok(await vc(() => !/tour-[a-z]+-[a-z]+/.test(document.querySelector("[data-tour-karte]").textContent)), `${wo} ${id}: Texte vorhanden`);
  if (x.s.ansicht.debug) {
    ok(await da('[data-dbg="attrappe"]') && !(await kern("debug_state")).active, `${wo} ${id}: Beispielwerte gekennzeichnet, kein Debugger`);
  }
  await bild(`${wo}-${String(x.nr + 1).padStart(2, "0")}-${id}`.replace(/[^\w.-]+/g, "_"));
  if (await da('[data-tour-knopf="mehr"]')) { await klick('[data-tour-knopf="mehr"]'); const o = await messen(); ok(o.imFenster && o.verdeckt.length === 0 && o.schnitt === 0, `${wo} ${id}: „Mehr“ aufgeklappt, Karte frei (${o.r}, Stelle ${o.q})`); await klick('[data-tour-knopf="mehr"]'); }
};
const weiterBis = async (nr) => { await klick('[data-tour-knopf="weiter"]'); await bis(async () => { const x = await tourStand(); return x.nr === nr && !x.wechselt; }, 30000); };
const beendet = () => bis(() => vc(() => !window.__vc.tour.aktiv && !window.__vc.tour.wechselt), 30000);
const einstellen = async (W, H, z, s) => { await page.setViewportSize({ width: W, height: H }); await vc(async ([z, s]) => { await window.__vc.setLanguage(s); window.__vc.setZoom(z); }, [z, s]); await warte(600); };
/** Eine Tour über ihren Knopf im Kasten starten und bis „Fertig“ durchgehen */
const bereich = async (name, wo) => {
  console.log(`-- ${wo} ${name}`);
  await vc(() => { void window.__vc.runCommand("hilfe_reiter"); }); await bis(() => da(`[data-tour-start="${name}"]`));
  await verwerfeSicherung();
  if (await da("dialog[open]")) { ok(false, `${wo} ${name}: unerwarteter Dialog: ${await page.locator("dialog[open]").first().textContent()}`); await bild(`dialog-${name}`); }
  await klick(`[data-tour-start="${name}"]`);
  ok(await bis(() => da("[data-tour-karte]"), 30000), `${wo} ${name}: Tour läuft`);
  const { n: anzahl } = await tourStand();
  for (let i = 0; i < anzahl; i++) {
    await pruefeSchritt(wo);
    if (i < anzahl - 1) await weiterBis(i + 1);
  }
  await klick('[data-tour-knopf="weiter"]'); await beendet(); await bis(() => uebungsordner().length === 0);
  ok(!(await da("[data-tour-karte]")) && uebungsordner().length === 0, `${wo} ${name}: beendet, Übungsordner gelöscht`);
  ok(await vc(() => window.__vc.ui.project?.uebung !== true && window.__vc.dbg.s === null && !window.__vc.dbg.attrappe), `${wo} ${name}: nichts bleibt zurück`);
  return anzahl;
};
await kern("tour_merken", { fortsetzen: "" }); await laden(); if (await da('[data-start="welcome-later"]')) await klick('[data-start="welcome-later"]');
/** Der erste Teil lässt einen unbenannten Reiter zurück; nach dem Neuladen bietet die App ihn zur Wiederherstellung an */
const verwerfeSicherung = async () => { for (let i = 0; i < 3; i++) { const k = page.locator('dialog[open] button:has-text("Verwerfen")'); if (!(await k.count())) break; await k.last().click(); await warte(600); } };
console.log("-- Projekt öffnen");
await vc(async (p) => { await window.__vc.openProject(p); }, proj); await warte(900);
const BEREICHE = ["rahmen", "projekt", "code", "grafik", "musik", "daten", "debug"];
const zahl = {};
for (const [W, H, z, s] of [[1440, 900, 1, "de"], [900, 600, 1.5, "de"], [900, 600, 1, "en"]]) {
  await einstellen(W, H, z, s);
  for (const b of BEREICHE) zahl[b] = await bereich(b, `${W}x${H}-z${z}-${s}`);
}
console.log("Schritte je Bereich:", JSON.stringify(zahl));
await einstellen(1440, 900, 1, "de");
await vc(() => { window.__vc.ui.extra = null; window.__vc.ui.mode = "code"; }); await warte(500);
ok(!(await da("[data-tour-neu]")) , "Neuinstallation: nichts ist „neu“");

// „Alles“ mit Kapitel überspringen, „Später“ und Fortsetzen
await vc(() => window.__vc.runCommand("hilfe_reiter")); await bis(() => da('[data-tour-start="alles"]'));
await klick('[data-tour-start="alles"]'); await bis(() => da("[data-tour-karte]"), 30000); await warte(900);
const summeAlle = BEREICHE.reduce((a, b) => a + zahl[b], 0);
ok((await tourStand()).n === summeAlle, `Alles: alle Bereiche nacheinander (${(await tourStand()).n} statt ${summeAlle})`);
for (let k = 1; k < BEREICHE.length; k++) {
  await klick('[data-tour-knopf="kapitel"]'); await bis(async () => { const x = await tourStand(); return x.s.tour === BEREICHE[k] && !x.wechselt; }, 30000);
  ok((await tourStand()).s.tour === BEREICHE[k], `Alles: Kapitel überspringen führt zu ${BEREICHE[k]}`);
}
ok(!(await da('[data-tour-knopf="kapitel"]')), "Alles: im letzten Bereich kein „Kapitel überspringen“");
const merkId = (await tourStand()).s;
await klick('[data-tour-knopf="spaeter"]'); await beendet(); await warte(500);
ok((await kern("tour_stand")).fortsetzen === `alles.${merkId.tour}.${merkId.id}`, "Alles: Stelle mit Bereich gemerkt");
ok(await da("[data-tour-unterbrochen]"), "Kasten: unterbrochene Tour steht zum Fortsetzen da");
await bild("k-kasten-unterbrochen");
await klick('[data-tour-start="weiterfahren"]'); await bis(() => da("[data-tour-karte]"), 30000); await warte(900);
ok((await tourStand()).s.id === merkId.id, "Alles: Fortsetzen beim gemerkten Schritt");
await klick('[data-tour-knopf="schliessen"]'); await beendet();

// „Tour zu dieser Ansicht“ beginnt bei der offenen Unterseite
await vc(() => { window.__vc.ui.extra = null; window.__vc.runCommand("nav:grafik:kacheln"); }); await warte(900);
await vc(() => window.__vc.runCommand("tour_ansicht")); await bis(() => da("[data-tour-karte]"), 30000); await warte(900);
{ const x = await tourStand(); ok(x.name === "grafik" && x.s.id === "tiles", `Tour zu dieser Ansicht: ${x.name}.${x.s?.id}`); }
await klick('[data-tour-knopf="schliessen"]'); await beendet(); await warte(500);
await vc((p) => window.__vc.openProject(p), proj); await warte(600);

// „Neu in …“: Update von einer Version ohne Tour
const tj = [join(cfg, "tour.json")].find((p) => existsSync(p)) ?? "";
ok(!!tj, `tour.json liegt im Konfigurationsordner`);
if (tj) {
  writeFileSync(tj, JSON.stringify({ ...JSON.parse(readFileSync(tj, "utf8")), zuletzt_gesehene_version: "0.4.0", fortsetzen: "" }));
  for (const [W, H, z, s] of [[900, 600, 1.5, "en"], [1440, 900, 1, "de"]]) {
    await laden(); if (await da('[data-start="welcome-later"]')) await klick('[data-start="welcome-later"]');
    await einstellen(W, H, z, s);
    await vc(() => window.__vc.runCommand("hilfe_reiter")); await bis(() => da("[data-tour-neu]"));
    ok((await page.locator("[data-tour-neu]").textContent()).includes("0.5.0"), `${W}x${H} ${s}: Kasten nennt „Neu in 0.5.0“`);
    await bild(`k-neu-${W}x${H}-${s}`);
    await klick('[data-tour-start="neu"]'); await bis(() => da("[data-tour-karte]"), 30000); await warte(900);
    const x = await tourStand(); ok(x.name === "neu" && x.n === 9, `${s}: Neu zeigt 9 Schritte (${x.n})`);
    if (s === "de") {
      for (let i = 0; i < x.n; i++) { await pruefeSchritt("neu"); if (i < x.n - 1) await weiterBis(i + 1); }
      await klick('[data-tour-knopf="weiter"]'); await beendet(); await warte(600);
      ok((await kern("tour_stand")).zuletzt_gesehene_version === "0.5.0" && !(await da("[data-tour-neu]")), "Neu: nach „Fertig“ gesehen, Zeile weg");
    } else { await klick('[data-tour-knopf="spaeter"]'); await beendet(); await warte(600); ok((await kern("tour_stand")).zuletzt_gesehene_version === "0.4.0" && (await da("[data-tour-neu]")), "Neu: „Später“ gilt nicht als gesehen"); await kern("tour_merken", { fortsetzen: "" }); }
  }
}

// Startseite mit allen Zeilen des Kastens in engen Größen
writeFileSync(tj, JSON.stringify({ ...JSON.parse(readFileSync(tj, "utf8")), zuletzt_gesehene_version: "0.4.0", fortsetzen: "alles.grafik.tiles", fertig: ["schnell", "projekt"] }));
for (const [W, H, z, s] of [[1440, 900, 1, "de"], [900, 600, 1, "de"], [900, 600, 1.5, "de"], [900, 600, 1.5, "en"]]) {
  await laden(); if (await da('[data-start="welcome-later"]')) await klick('[data-start="welcome-later"]');
  await einstellen(W, H, z, s);
  ok(await vc(() => { const k = document.querySelector("[data-tour-kasten]"); if (!k) return false; return k.scrollWidth <= k.clientWidth + 1 && [...k.querySelectorAll("button, p")].every((e) => e.scrollWidth <= e.clientWidth + 1); }), `${W}x${H} Zoom ${z} ${s}: Kasten ohne abgeschnittene Texte`);
  await bild(`k-start-${W}x${H}-z${z}-${s}`);
}

console.log(`\n${n} Prüfungen, ${fails.length} Fehler`);
await browser.close();
process.exit(fails.length ? 1 : 0);
