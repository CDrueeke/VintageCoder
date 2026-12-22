// SPDX-License-Identifier: GPL-3.0-or-later
// Ablauftest Code-Fenster (dev#116, E3a): Playwright (WebKit) gegen die Prüfbrücke. Das Hauptfenster ist eine Seite, das Code-Fenster eine weitere
// (`fenster.html?fenster=fenster-code`); der Kern prüft Rechte und führt Besitztabelle und Zwischenkopie wie im Programm.
// Aufruf über tools/e2e-codefenster.sh.
import { webkit } from "playwright";
import { mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";

if (process.platform === "win32" && !process.env.VC_E2E_WIN) { console.log("übersprungen unter Windows\n0 Prüfungen, 0 Fehler"); process.exit(0); }
const [proj, shots] = process.argv.slice(2);
if (!proj) { console.error("Aufruf: node tools/e2e-codefenster.mjs <jumprun> [Bilder]"); process.exit(2); }
if (shots) mkdirSync(shots, { recursive: true });
const BASIS = `http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}`, BR = process.env.VC_E2E_BRIDGE ?? 17420;
const browser = await webkit.launch();
const kontext = await browser.newContext({ viewport: { width: 1440, height: 900 } });
const fails = []; let n = 0;
const ok = (c, m) => { n++; if (!c) { fails.push(m); console.log("FEHLER:", m); } else console.log("ok:", m); };
const beobachten = (p, wo) => p.on("pageerror", (e) => { fails.push("Seitenfehler " + wo + " " + e.message); console.log("Seitenfehler", wo, e.message); });
const warte = (p, ms = 500) => p.waitForTimeout(ms);
const snap = async (p, name) => { if (shots) await p.screenshot({ path: join(shots, name + ".png") }); };
const MAC = process.platform === "darwin", MOD = MAC ? "Meta" : "Control";
const DOKANFANG = MAC ? "Meta+ArrowUp" : "Control+Home", WIEDER = MAC ? "Meta+Shift+KeyZ" : "Control+KeyY";

const haupt = await kontext.newPage(); beobachten(haupt, "Hauptfenster");
await haupt.goto(`${BASIS}/?bridge=${BR}`); await haupt.waitForFunction(() => window.__vc && window.__vc.ui.ready);
const NEUSTART = !!process.env.VC_E2E_NEUSTART;
await haupt.evaluate(async ([p, neu]) => { await window.__vc.setLanguage("de"); window.__vc.setTheme("dark"); window.__vc.setZoom(1); if (neu) void window.__vc.openProject(p); else await window.__vc.openProject(p); }, [proj, NEUSTART]); await warte(haupt, NEUSTART ? 2500 : 1200);
const befehl = (id) => haupt.evaluate((i) => window.__vc.runCommand(i), id);
const kern = (cmd, args) => haupt.evaluate(([c, a]) => window.__vc.call(c, a), [cmd, args]);
const oeffne = (rel) => haupt.evaluate((r) => window.__vc.openFile(r), rel);
const liste = async () => (await kern("fenster_liste")).map((x) => x.art);
const tabs = (p) => p.evaluate(() => [...document.querySelectorAll("[role=tab][data-rel]")].map((e) => e.dataset.rel));
const tabsHaupt = () => haupt.evaluate(() => window.__vc.ed.tabs.map((x) => x.rel));
const toasts = (p) => p.locator(".toast, [data-testid=toast]").allInnerTexts();
// Eine Meldung verschwindet nach 4,5 s echter Zeit (VC_E2E_SLOW streckt nur waitForTimeout): in echter Zeit auf sie warten, nicht fest.
const bisToast = async (p, re, ms = 4000) => { const t0 = Date.now(); let s = []; while (Date.now() - t0 < ms) { s = await toasts(p); if (s.some((x) => re.test(x))) return s; await new Promise((r) => setTimeout(r, 50)); } return s; };
const besitz = () => kern("text_dateien");

async function codeFenster() {
  const p = await kontext.newPage(); beobachten(p, "Code-Fenster");
  await p.setViewportSize({ width: 900, height: 700 });
  await p.goto(`${BASIS}/fenster.html?bridge=${BR}&fenster=fenster-code`);
  await p.locator("[data-testid=code-fenster][data-bereit=true]").waitFor({ timeout: 15000 }); await warte(p, 700);
  return p;
}
const ueberlauf = (p) => p.evaluate(() => {
  const W = document.documentElement.getBoundingClientRect().width, H = document.documentElement.getBoundingClientRect().height, out = [];
  for (const el of document.querySelectorAll("[data-rahmen=fuss], [data-rahmen=fuss] button, [data-rahmen=ins-haupt], [role=tab]")) {
    const r = el.getBoundingClientRect(); if (!r.width || !r.height || !el.checkVisibility({ visibilityProperty: true })) continue;
    if (r.left < -0.5 || r.right > W + 0.5 || r.top < -0.5 || r.bottom > H + 0.5) out.push("außerhalb " + el.outerHTML.slice(0, 100) + " " + JSON.stringify([r.left, r.top, r.right, r.bottom, W, H].map(Math.round)));
  }
  for (const el of document.querySelectorAll("[data-rahmen=fuss] > *")) { if (el.scrollWidth > el.clientWidth + 1) out.push("abgeschnitten " + el.textContent.trim()); }
  const fuss = document.querySelector("[data-rahmen=fuss]"); if (fuss && fuss.scrollWidth > fuss.clientWidth + 1) out.push("Fußzeile rollt quer");
  if (document.documentElement.scrollWidth > document.documentElement.clientWidth + 1) out.push("Seite rollt quer");
  return out;
});
const tippe = async (p, text) => { await p.locator(".cm-content").first().click(); await p.keyboard.press(DOKANFANG); await p.keyboard.type(text); await warte(p, 400); };

if (NEUSTART) {
  // N8: der Kern wurde hart beendet; die Zwischenkopie liegt auf der Platte. Der Start fragt, „Wiederherstellen“ bringt Text, Punkt und Fenster zurück.
  const dlg = haupt.locator("dialog[open]");
  await dlg.waitFor({ timeout: 15000 }).catch(async () => { console.log("kein Dialog; Seite:", (await haupt.locator("body").innerText()).replace(/\s+/g, " ").slice(0, 400)); console.log("Projekt:", await haupt.evaluate(() => JSON.stringify(window.__vc.ui.project?.root ?? null))); await snap(haupt, "n8-kein-dialog"); });
  const frage = (await dlg.innerText()).replace(/\s+/g, " ");
  ok(/Zwischenkopie|wiederherstellen/i.test(frage) && /jumprun\.asm/.test(frage) && /hal_c64\.asm/.test(frage), "Neustart fragt nach der Wiederherstellung und nennt beide Dateien: " + frage.slice(0, 160));
  await snap(haupt, "n8-frage");
  await dlg.getByRole("button", { name: /Wiederherstellen/ }).click(); await new Promise((r) => setTimeout(r, 800)); // echte Zeit: umziehen() gibt nach 6 s auf, VC_E2E_SLOW darf die Fensterseite nicht verspäten
  ok((await liste()).includes("code"), "Das Code-Fenster ist wieder da");
  const cn = await codeFenster(); await warte(haupt, 1200);
  ok((await tabs(cn)).includes("hal_c64.asm") && !(await tabsHaupt()).includes("hal_c64.asm"), "hal_c64.asm liegt im Code-Fenster, nicht im Hauptfenster");
  ok((await cn.locator(".cm-content").first().innerText()).startsWith("; code-sicherung"), "… mit dem gesicherten Text");
  ok((await cn.locator(".tab .dot").count()) === 1, "… und dem Punkt „ungespeichert“");
  ok((await tabsHaupt()).includes("jumprun.asm"), "jumprun.asm steht im Hauptfenster");
  await haupt.evaluate((r) => window.__vc.openFile(r), "jumprun.asm"); await warte(haupt, 600);
  ok((await haupt.locator(".cm-content").first().innerText()).startsWith("; haupt-sicherung"), "… mit dem gesicherten Text");
  ok((await haupt.locator(".tab .dot").count()) >= 1, "… und dem Punkt „ungespeichert“");
  ok(readFileSync(join(proj, "hal_c64.asm"), "utf8").startsWith("; code-sicherung") === false, "Auf der Platte steht noch der alte Stand");
  await snap(cn, "n8-code"); await snap(haupt, "n8-haupt");
  console.log(`\n${n} Prüfungen, ${fails.length} Fehler`); await browser.close(); process.exit(fails.length ? 1 : 0);
}

// 1) Reiter ins Code-Fenster: erst der Kern, dann die zweite Seite
await oeffne("jumprun.asm"); await oeffne("hal_c64.asm"); await warte(haupt, 900);
ok((await tabsHaupt()).length === 2, "Hauptfenster: zwei Reiter " + (await tabsHaupt()).join(", "));
ok((await haupt.locator("[data-rahmen=herausloesen]").count()) === 1, "Reiterleiste hat den Knopf „In eigenem Fenster öffnen“");
await haupt.locator(".cm-content").first().click(); await haupt.keyboard.press(DOKANFANG); await haupt.keyboard.type("; vom Hauptfenster\n"); await warte(haupt, 300);
const aktiv = await haupt.evaluate(() => window.__vc.ed.active);
await haupt.locator("[data-rahmen=herausloesen]").click(); await warte(haupt, 500);
ok((await liste()).includes("code"), "Der Kern kennt das Code-Fenster");
ok((await tabsHaupt()).includes(aktiv), "Solange das Code-Fenster nicht bereit ist, bleibt der Reiter im Hauptfenster");
let c = await codeFenster(); await warte(haupt, 900);
ok(!(await tabsHaupt()).includes(aktiv) && (await tabs(c)).includes(aktiv), `Nach „bereit“ ist ${aktiv} im Code-Fenster und nicht mehr im Hauptfenster`);
let b = await besitz(); ok(b.code.includes(aktiv) && !b.main.includes(aktiv) && b.offen, "Der Kern führt die Besitztabelle: " + JSON.stringify(b));
ok((await c.locator(".cm-content").first().innerText()).startsWith("; vom Hauptfenster"), "Text kam mit");
ok((await c.locator(".tab .dot").count()) === 1, "Der Reiter ist weiter ungespeichert");
await c.locator(".cm-content").first().click(); await c.keyboard.press(`${MOD}+KeyZ`); await warte(c, 400);
const nachEins = await c.locator(".cm-content").first().innerText();
ok(/^; vom Hauptfenster; =/.test(nachEins), "Rückgängig-Verlauf kam mit (erster Schritt nimmt den Zeilenumbruch zurück): " + nachEins.slice(0, 40).replace(/\n/g, "⏎"));
await c.keyboard.press(`${MOD}+KeyZ`); await warte(c, 400);
ok(!(await c.locator(".cm-content").first().innerText()).startsWith("; vom Hauptfenster"), "… der zweite Schritt den Text");
await c.keyboard.press(WIEDER); await c.keyboard.press(WIEDER); await warte(c, 400);
ok((await c.locator(".cm-content").first().innerText()).startsWith("; vom Hauptfenster\n"), "Wiederholen stellt den Stand wieder her");
await snap(c, "1-code-fenster"); await snap(haupt, "2-haupt");
ok((await haupt.locator("[data-testid=geloest][data-art=code]").count()) === 0, "Das Hauptfenster hat noch einen Reiter, also keinen Leerkasten");

// 2) Besitz: Öffnen folgt dem Besitzer, N1 mit Hinweis
await oeffne(aktiv); await warte(haupt, 700);
ok(!(await tabsHaupt()).includes(aktiv), "Eine Datei im Code-Fenster öffnet nicht noch einmal im Hauptfenster");
await kern("text_aktiv", { von: "fenster-code" });
await haupt.evaluate(() => { window.__vc.ui.toasts = []; });
await oeffne("lib/levels.inc"); const hinweis = await bisToast(haupt, /Code-Fenster geöffnet/); await warte(haupt, 900);
await warte(haupt, 800);
ok((await tabs(c)).includes("lib/levels.inc") && !(await tabsHaupt()).includes("lib/levels.inc"), "N1: eine Datei ohne Besitzer öffnet dort, wo zuletzt ein Reiter aktiv war: Code " + (await tabs(c)).join(",") + " Haupt " + (await tabsHaupt()).join(","));
ok(hinweis.some((x) => /Code-Fenster geöffnet/.test(x)), "… mit Hinweis im Hauptfenster: " + hinweis.join(" | "));
await kern("text_aktiv", { von: "main" });

// 3) Marken und Ausführungszeile reisen über den Kern
const bm = await kern("commands_table"); const taste = bm.find((x) => x.id === "haltepunkt_umschalten")?.keys ?? "";
const pw = taste.replace(/Cmd/g, "Meta").replace(/Strg|Ctrl/g, "Control").replace(/Umschalt/g, "Shift").split("+").join("+");
if (taste) { await c.locator(".cm-content").first().click(); await c.keyboard.press(pw); await warte(c, 700); }
const marken = await kern("text_marken_alle");
ok(Object.values(marken).some((m) => m.breakpoints.length === 1) || !taste, `Ein Haltepunkt im Code-Fenster (Taste ${taste} → ${pw}) steht im Kern: ` + JSON.stringify(marken));
await haupt.evaluate((r) => window.__vc.setDebugZeile(r, 3), "hal_c64.asm"); await warte(haupt, 500);
ok(JSON.stringify(await kern("text_zeile_lesen")) === '["hal_c64.asm",3]', "Ausführungszeile im Kern");

// 4) „Alle speichern“ und Bauen speichern auch die Reiter des Code-Fensters
const vorher = statSync(join(proj, aktiv)).mtimeMs;
await befehl("alle_speichern"); await warte(haupt, 1200); await warte(c, 500);
const antw = await kern("text_befragen", { an: "fenster-code", was: "speichern" }).then((x) => JSON.stringify(x), (e) => "Fehler " + JSON.stringify(e)); console.log("Frage an das Code-Fenster:", antw);
ok(statSync(join(proj, aktiv)).mtimeMs > vorher && (await c.locator(".tab .dot").count()) === 0, "„Alle speichern“ im Hauptfenster speichert die Datei des Code-Fensters");
ok(readFileSync(join(proj, aktiv), "utf8").startsWith("; vom Hauptfenster"), "… mit dem Text aus dem Fenster");

// 5) Zwischenkopie (N8): ungespeicherter Text steht nach wenigen Sekunden im Kern und verschwindet beim Speichern
const dirtyRel = "lib/levels.inc";
await tippe(c, "; unterwegs\n"); await warte(c, 2500);
let sp = await kern("text_spiegel_lesen");
ok(sp && sp.eintraege.some((e) => e.rel === dirtyRel && e.text.startsWith("; unterwegs")), "Ungespeicherter Text steht in der Zwischenkopie: " + JSON.stringify(sp).slice(0, 120));
const rueckfrage = befehl("beenden"); await warte(haupt, 900);
const frage = await haupt.locator("dialog[open]").innerText().catch(() => "");
ok(/levels\.inc/.test(frage) && /Code/.test(frage), "Beenden fragt und nennt Datei und Fenster: " + frage.replace(/\s+/g, " ").slice(0, 140));
await snap(haupt, "3-beenden"); await haupt.keyboard.press("Escape"); await warte(haupt, 500); void rueckfrage;
await befehl("alle_speichern"); await warte(haupt, 1200); await warte(c, 2500);
sp = await kern("text_spiegel_lesen"); ok(sp === null, "Nach dem Speichern ist die Zwischenkopie leer");

// 6) Größen: Fußzeile 26 px, kürzere Fassung bei kleinster Größe, nichts abgeschnitten
for (const [w, h, z] of [[900, 600, 1], [900, 600, 1.5], [480, 360, 1], [480, 360, 1.5]]) {
  await haupt.evaluate((x) => window.__vc.setZoom(x), z); await c.setViewportSize({ width: w, height: h }); await warte(c, 700);
  const u = await ueberlauf(c); ok(u.length === 0, `Code-Fenster ${w} × ${h}, Zoom ${z}: nichts abgeschnitten ${u.join(", ")}`);
  const m = await c.evaluate(() => { const e = document.querySelector("[data-rahmen=fuss]"); const cs = getComputedStyle(e); return { rect: e.getBoundingClientRect().height, css: parseFloat(cs.height), min: parseFloat(cs.minHeight), box: cs.boxSizing }; });
  console.log(`Fußzeile bei ${w} × ${h}, Zoom ${z}:`, JSON.stringify(m));
  ok(m.css === 26 && m.min === 26 && m.box === "border-box", `Fußzeile: berechnete Höhe fest 26 px, Mindesthöhe 26, border-box (${JSON.stringify(m)})`);
  ok(Math.abs(m.rect - 26 * z) < 0.6 || Math.abs(m.rect - 26) < 0.6, `Fußzeile misst ${m.rect} px (erwartet 26 bzw. ${26 * z} bei Zoom ${z})`);
  if (w === 480) { const t = await c.locator("[data-rahmen=fuss]").innerText(); ok(/^\d+:\d+/.test(t) && !/Zeile/.test(t), "Kleinste Größe: kurze Fußzeile „" + t.replace(/\s+/g, " ") + "“"); }
  await snap(c, `4-code-${w}-${z}`);
}
await haupt.evaluate(() => window.__vc.setZoom(1)); await c.setViewportSize({ width: 900, height: 700 }); await warte(c, 500);

// 7) Rückweg: Reiter ins Hauptfenster; der letzte Reiter schließt das Fenster
await c.locator("[role=tab][data-rel]").first().click();
await c.locator("[data-rahmen=ins-haupt]").click(); await warte(haupt, 1200);
ok((await tabsHaupt()).length >= 2, "Ein Reiter kam zurück ins Hauptfenster: " + (await tabsHaupt()).join(", "));
while ((await tabs(c)).length > 0) { await c.locator("[data-rahmen=ins-haupt]").click(); await warte(haupt, 1000); if ((await liste()).includes("code") === false) break; }
await warte(haupt, 800);
ok(!(await liste()).includes("code"), "Der letzte Reiter weg: das Code-Fenster schließt sich (N3)");
b = await besitz(); ok(!b.offen && b.code.length === 0, "Besitztabelle: nichts mehr im Code-Fenster");
await c.close();

// 7b) E3-Nachbesserung: F1 im Code-Fenster öffnet das Hilfefenster; Register-Designer liest, ersetzt und nummeriert in Dateien des Code-Fensters (auch ungespeichert)
writeFileSync(join(proj, "regcode.asm"), ".target c64\n.org $c000\nstart:\n        lda #$06      ; Rahmen\n        sta $d020\n        rts\n");
writeFileSync(join(proj, "regcode.bas"), "10 POKE 53280,6\n20 END\n");
await kern("tree_reload"); await oeffne("regcode.asm"); await warte(haupt, 600);
await haupt.locator("[data-rahmen=herausloesen]").click(); await warte(haupt, 500);
const c3 = await codeFenster(); await warte(haupt, 900);
ok((await tabs(c3)).includes("regcode.asm") && !(await tabsHaupt()).includes("regcode.asm"), "regcode.asm liegt im Code-Fenster");
await oeffne("regcode.bas"); await warte(haupt, 600);
await haupt.locator("[data-rahmen=herausloesen]").click(); await warte(haupt, 1200);
ok((await tabs(c3)).includes("regcode.bas"), "regcode.bas liegt im Code-Fenster");
// F1: Hilfefenster statt Hilfe im Hauptfenster
await c3.locator("[role=tab][data-rel='regcode.asm']").click(); await warte(c3, 400);
await c3.locator(".cm-content").first().click(); await c3.keyboard.press(DOKANFANG); await warte(c3, 200);
ok(!(await liste()).includes("hilfe"), "Vor F1: kein Hilfefenster");
await haupt.evaluate(() => { window.__vc.ui.extra = null; });
await c3.keyboard.press("F1"); await warte(haupt, 1500);
ok((await liste()).includes("hilfe"), "F1 im Code-Fenster legt das Hilfefenster an: " + (await liste()).join(","));
ok(await haupt.evaluate(() => window.__vc.ui.extra !== "help"), "… und öffnet die Hilfe nicht im Hauptfenster");
ok(await haupt.evaluate(() => window.__vc.hp.doc !== null || window.__vc.hp.themen.length > 0), "… das Hauptfenster hat das Thema für das Fenster geladen");
const hf = await kontext.newPage(); beobachten(hf, "Hilfefenster"); await hf.setViewportSize({ width: 900, height: 700 });
await hf.goto(`${BASIS}/fenster.html?bridge=${BR}&fenster=fenster-hilfe`); await hf.locator("[data-testid=hilfe-fenster][data-bereit=true]").waitFor({ timeout: 15000 }); await warte(hf, 800);
ok((await hf.locator("[data-testid=hilfe-fenster]").innerText()).length > 20, "Das Hilfefenster zeigt Inhalt");
await snap(hf, "7b-hilfefenster");
// ein zweites F1 bei offenem Fenster geht an dieses Fenster, das Hauptfenster bleibt in seinem Zustand
await c3.locator(".cm-content").first().click(); await c3.keyboard.press("F1"); await warte(haupt, 800);
ok(await haupt.evaluate(() => window.__vc.ui.extra !== "help"), "Zweites F1 bei offenem Hilfefenster: Hauptfenster zeigt weiter keine Hilfe");
await hf.close(); await kern("fenster_schliessen", { art: "hilfe" }); await warte(haupt, 500);

// Register-Designer
const RGM = "/src/lib/register.svelte.ts";
const regAn = (f, a) => haupt.evaluate(async ([m, fn, arg]) => { const mod = await import(m); return await mod[fn](arg); }, [RGM, f, a]);
await tippe(c3, "; ungespeichert\n");   // Zeilen verschieben sich um eins; gespeichert wird nichts
ok((await c3.locator(".tab .dot").count()) >= 1, "regcode.asm im Code-Fenster ist ungespeichert");
await c3.locator("[role=tab][data-rel='regcode.asm']").click(); await warte(c3, 300);
await c3.locator(".cm-line", { hasText: "lda #$06" }).click(); await warte(c3, 200);
await haupt.evaluate(() => { window.__vc.rg.vals = {}; window.__vc.rg.order = []; window.__vc.rg.quelle = {}; });
await c3.evaluate(async () => { const m = await import("/src/lib/commands.ts"); await m.runCommand("register_uebernehmen"); }); await warte(haupt, 1500);
let q = await haupt.evaluate(() => JSON.parse(JSON.stringify({ quelle: window.__vc.rg.quelle, order: window.__vc.rg.order, sub: window.__vc.ui.sub?.daten })));
ok(q.order.length >= 1 && Object.values(q.quelle).every((x) => x.rel === "regcode.asm"), "„Aus Quelltext lesen“ im Code-Fenster füllt den Designer aus der Datei dort: " + JSON.stringify(q.order));
const label = Object.keys(q.quelle).find((l) => /d020/i.test(l) || q.quelle[l].fund.value === 6) ?? q.order[0];
const stelle = q.quelle[label]?.fund?.stelle;
ok(!!stelle && stelle.line === 5, "Fundstelle zeigt die Zeile im ungespeicherten Text (Zeile 5): " + JSON.stringify(stelle));
// Ersetzen: Wert ändern und in die Datei im Code-Fenster zurückschreiben
await haupt.evaluate(async ([m, l]) => { const mod = await import(m); mod.byteSetzenIn(mod.regDef(l), 11); await mod.ersetzeQuelle(l); }, [RGM, label]); await warte(haupt, 1200);
const imCode = await c3.locator(".cm-content").first().innerText();
ok(/lda #\$0B/.test(imCode) && /; ungespeichert/.test(imCode), "„Ersetzen“ schreibt in den Text des Code-Fensters: " + imCode.replace(/\n/g, "⏎").slice(0, 90));
ok(readFileSync(join(proj, "regcode.asm"), "utf8").includes("lda #$06"), "… die Datei auf der Platte bleibt unberührt (nichts wird gespeichert)");
// Zeilennummern bei BASIC-Zielen
await haupt.evaluate(() => { const r = window.__vc.rg; r.art = "basic"; r.ziel.basic = "regcode.bas"; r.vals = {}; r.order = []; });
await haupt.evaluate(async ([m]) => { const mod = await import(m); const d = mod.regDef("vic.d020") ?? mod.chipDef()?.regs[0]; mod.byteSetzenIn(d, 5); await mod.erzeuge(); }, [RGM]); await warte(haupt, 800);
const bas = await haupt.evaluate(() => window.__vc.rg.code?.text ?? "");
ok(/^\s*30\s/m.test(bas) || /^\s*[3-9]\d\s/m.test(bas), "BASIC-Ausgabe beginnt hinter der höchsten Zeilennummer der Datei im Code-Fenster (30): " + bas.split("\n").slice(0, 3).join(" ⏎ "));
await haupt.evaluate(() => { window.__vc.rg.art = "asm"; window.__vc.rg.vals = {}; window.__vc.rg.order = []; window.__vc.rg.quelle = {}; });
await kern("text_befragen", { an: "fenster-code", was: "speichern" }); await warte(c3, 500);   // die Testdateien speichern, damit nichts Ungespeichertes in den nächsten Teil wandert
while ((await tabs(c3)).length > 0) { await c3.locator("[data-rahmen=ins-haupt]").click(); await warte(haupt, 1000); if ((await liste()).includes("code") === false) break; }
await warte(haupt, 800); await c3.close();
ok(!(await liste()).includes("code"), "Aufgeräumt: das Code-Fenster ist zu");
await haupt.evaluate(() => window.__vc.runCommand("nav:code")); await warte(haupt, 500);   // der Designer hat das Hauptfenster in die Register-Ansicht gestellt


// 7c) E3b: Reiter mit der Maus ziehen (Zeiger über die Fensterkante hinaus, Esc, Hinweisstreifen, letzter Reiter, Medien und Systemreiter nicht ziehbar)
{
  for (const r of ["jumprun.asm", "hal_c64.asm", "lib/core.asm"]) await oeffne(r);
  await warte(haupt, 700);
  const T = "lib/core.asm", ANDERER = "jumprun.asm";
  const reiter = (p, rel) => p.locator(`[role=tab][data-rel="${rel}"]`);
  const streifen = async (p) => (await p.locator("[data-zug-streifen].an [aria-hidden=true]:not(svg)").first().innerText().catch(() => "")).replace(/\s+/g, " ").trim();
  const mitte = async (p, rel) => { const b = await reiter(p, rel).boundingBox(); return { x: b.x + b.width / 2 - 6, y: b.y + b.height / 2 }; };
  const fasse = async (p, rel) => { const a = await mitte(p, rel); await p.mouse.move(a.x, a.y); await p.mouse.down(); await p.mouse.move(a.x + 20, a.y, { steps: 3 }); return a; };
  const raus = async (p, a) => { const vw = p.viewportSize().width; await p.mouse.move(vw + 80, a.y, { steps: 8 }); await warte(p, 250); };
  const masse = (p, quer = true) => p.evaluate((quer) => {
    const W = document.documentElement.getBoundingClientRect().width, H = document.documentElement.getBoundingClientRect().height, out = [];
    const s = document.querySelector("[data-zug-streifen].an"); if (!s) return ["kein Streifen"];
    const r = s.getBoundingClientRect(); if (r.left < -0.5 || r.right > W + 0.5 || r.top < -0.5 || r.bottom > H + 0.5) out.push("Streifen außerhalb " + JSON.stringify([r.left, r.top, r.right, r.bottom, W, H].map(Math.round)));
    if (s.scrollHeight > s.clientHeight + 1 || s.scrollWidth > s.clientWidth + 1) out.push("Streifen abgeschnitten");
    const bar = s.closest(".tbar"); if (bar) { if (bar.getBoundingClientRect().right > W + 0.5) out.push("Leiste breiter als das Fenster"); const tabs = bar.querySelector(".tabs"); if (tabs && tabs.getBoundingClientRect().width < 40) out.push("Reiter ohne Platz"); }
    for (const el of document.querySelectorAll("[role=tab][data-rel]")) { const q = el.getBoundingClientRect(); if (q.width && (q.top < -0.5 || q.bottom > H + 0.5)) out.push("Reiter außerhalb"); }
    if (quer && document.documentElement.scrollWidth > document.documentElement.clientWidth + 1) { const w = document.documentElement.clientWidth; out.push("Seite rollt quer: " + [...document.querySelectorAll("body *")].filter((e) => e.getBoundingClientRect().right > w + 1 && e.getBoundingClientRect().width).slice(0, 5).map((e) => e.tagName + "." + String(e.className?.baseVal ?? e.className).slice(0, 30) + "@" + Math.round(e.getBoundingClientRect().right) + "/" + getComputedStyle(e).position).join(" ")); }
    return out;
  }, quer);

  // Tooltip am Reiter
  await haupt.mouse.move(5, 5); await reiter(haupt, T).hover(); await haupt.waitForSelector(".tip", { timeout: 4000 }).catch(() => {});
  const tip = await haupt.locator(".tip").first().innerText().catch(() => "");
  ok(/Aus dem Fenster ziehen öffnet die Datei in einem eigenen Fenster\./.test(tip) && /core\.asm/.test(tip), "Tooltip am Reiter: " + tip.replace(/\n/g, " | "));
  await haupt.mouse.move(5, 5);

  // innen ordnen: kein Fenster
  const vorher = await tabsHaupt(); let a = await fasse(haupt, T);
  ok((await streifen(haupt)) === "", "Innen gezogen: kein Hinweisstreifen"); const z = await mitte(haupt, ANDERER); await haupt.mouse.move(z.x - 10, z.y, { steps: 5 }); await haupt.mouse.up(); await warte(haupt, 400);
  ok(!(await liste()).includes("code") && (await tabsHaupt()).length === vorher.length && (await tabsHaupt()).join() !== vorher.join(), "Im Fenster losgelassen ordnet nur um: " + (await tabsHaupt()).join(", "));
  ok(!(await haupt.locator("body").innerText()).includes("ist jetzt im"), "… ohne Meldung");

  // 900 × 600, Zoom 1,5: Zug nach außen, nichts abgeschnitten (Hauptfenster, Code-Fenster noch zu)
  await haupt.setViewportSize({ width: 900, height: 600 }); await haupt.evaluate(() => { window.__vc.setZoom(1.5); window.__vc.ui.sidebar = false; window.__vc.ui.panel = false; }); await warte(haupt, 700);   // bei 900 × 600 liegen Seitenleiste und Panel über dem Dokumentenfeld: zu
  a = await fasse(haupt, T); await raus(haupt, a);
    ok(/Loslassen: eigenes Fenster · Esc bricht ab/.test(await streifen(haupt)), "Zoom 1,5 bei 900 × 600: Streifen sagt „eigenes Fenster“: " + (await streifen(haupt)));
  const m1 = await masse(haupt, false); ok(m1.length === 0, "Zoom 1,5 bei 900 × 600: nichts abgeschnitten (ohne Quermaß der Seite: schon vor dem Zug ist sie dort mit vielen Reitern 10 px breiter) " + m1.join(", ")); await snap(haupt, "7c-haupt-900-zoom15");
  await haupt.keyboard.press("Escape"); await haupt.mouse.up(); await warte(haupt, 300);
  await haupt.evaluate(() => { window.__vc.setZoom(1); window.__vc.ui.sidebar = true; window.__vc.ui.panel = true; }); await haupt.setViewportSize({ width: 1440, height: 900 }); await warte(haupt, 700);

  // außen: Streifen, gestrichelter Rahmen, Symbol, Ansage; Esc bricht ohne Meldung ab
  a = await fasse(haupt, T); await raus(haupt, a);
  ok(/^Loslassen: eigenes Fenster · Esc bricht ab$/.test(await streifen(haupt)), "Außen: Hinweisstreifen „" + (await streifen(haupt)) + "“");
  ok((await haupt.locator("[data-zug-streifen]").first().getAttribute("role")) === "status", "Der Streifen ist ein Statusbereich (role=status)");
  const sr = await haupt.locator("[data-zug-streifen].an .sr-only").first().textContent();
  ok(/wird gezogen\. Loslassen: eigenes Fenster\. Esc bricht ab\./.test(sr), "Ansage für Hilfstechnik: " + sr);
  const stil = await reiter(haupt, T).evaluate((e) => ({ rahmen: getComputedStyle(e).borderTopStyle, symbol: !!e.querySelector(".zsym svg"), ziel: e.dataset.zug, aussehen: getComputedStyle(e).backgroundColor }));
  ok(stil.rahmen === "dashed" && stil.symbol && stil.ziel === "eigenes", "Reiter außen: gestrichelter Rahmen und Symbol popout, nicht nur Farbe " + JSON.stringify(stil));
  const m2 = await masse(haupt); ok(m2.length === 0, "1440 × 900: nichts abgeschnitten " + m2.join(", ")); await snap(haupt, "7c-aussen");
  ok((await haupt.evaluate(() => document.body.classList.contains("vc-dragging"))) === true, "Beim Ziehen steht die Zugmarke am Körper (-webkit-user-drag/-select aus)");
  const ud = await reiter(haupt, T).evaluate((e) => { const c = getComputedStyle(e); return [c.webkitUserDrag ?? c.getPropertyValue("-webkit-user-drag"), c.userSelect || c.webkitUserSelect]; });
  ok(ud[1] === "none", "Reiter: user-select none (WebKitGTK) " + JSON.stringify(ud));
  await haupt.keyboard.press("Escape"); await warte(haupt, 200);
  ok((await streifen(haupt)) === "" && (await haupt.locator(".tab.zieh").count()) === 0, "Esc: Streifen und Rahmen weg");
  await haupt.mouse.up(); await warte(haupt, 600);
  ok(!(await liste()).includes("code") && (await tabsHaupt()).includes(T), "Esc und Loslassen: nichts geschah, kein Code-Fenster");
  ok(!(await toasts(haupt)).some((x) => /ist jetzt im/.test(x)), "… und keine Meldung");
  // zurück ins Fenster ziehen und dort loslassen: ebenfalls Abbruch
  a = await fasse(haupt, T); await raus(haupt, a); await haupt.mouse.move(700, 450, { steps: 8 }); await warte(haupt, 200);
  ok((await streifen(haupt)) === "", "Zurück im Fenster: der Streifen verschwindet"); await haupt.mouse.up(); await warte(haupt, 600);
  ok(!(await liste()).includes("code"), "Zurück ins Fenster gezogen und losgelassen: kein Umzug");

  // Medien sind keine Reiter; Systemreiter ziehen nicht aus dem Fenster
  await oeffne("graphics/hero_base.vcsprite"); await warte(haupt, 800);
  ok((await haupt.locator("[role=tab][data-rel$='.vcsprite']").count()) === 0 && !(await besitz()).main.some((x) => /vcsprite/.test(x)), "Mediendatei: kein Reiter, nicht ziehbar, nicht in der Besitztabelle");
  await haupt.evaluate(() => window.__vc.runCommand("nav:code")); await warte(haupt, 500);
  await haupt.evaluate(() => window.__vc.openFile("\u0001system/mega65/kernal.asm")); await warte(haupt, 900);
  const sys = haupt.locator("[role=tab]:has(.schloss)").first();
  if (await sys.count()) {
    const sb = await sys.boundingBox(); await haupt.mouse.move(sb.x + sb.width / 2 - 6, sb.y + sb.height / 2); await haupt.mouse.down(); await haupt.mouse.move(sb.x + 40, sb.y + 5, { steps: 3 }); await raus(haupt, { y: sb.y + 5 });
    ok((await streifen(haupt)) === "", "Systemreiter (schreibgeschützt): kein Zug nach außen, kein Streifen"); await haupt.mouse.up(); await warte(haupt, 500);
    ok(!(await liste()).includes("code"), "… und kein Code-Fenster");
    await sys.locator("button.x").click().catch(() => {}); await warte(haupt, 300);
  } else ok(false, "Systemreiter konnte nicht geöffnet werden");

  // außen losgelassen: das Code-Fenster öffnet, der Reiter zieht dorthin (ungespeichert samt Punkt)
  await oeffne(T); await warte(haupt, 400); await haupt.locator(".cm-content").first().click(); await haupt.keyboard.press(DOKANFANG); await haupt.keyboard.type("; gezogen\n"); await warte(haupt, 400);
  a = await fasse(haupt, T); await raus(haupt, a);
  const msW = bisToast(haupt, /ist jetzt im Code-Fenster/, 30000);   // die Meldung steht nur 4,5 s echter Zeit: ab dem Loslassen in echter Zeit beobachten
  await haupt.mouse.up(); await warte(haupt, 700);
  ok((await liste()).includes("code"), "Außen losgelassen: das Code-Fenster öffnet sich");
  const cz = await codeFenster(); await warte(haupt, 1200);
  ok((await tabs(cz)).includes(T) && !(await tabsHaupt()).includes(T), `${T} liegt im Code-Fenster, nicht mehr im Hauptfenster`);
  ok((await cz.locator(".cm-content").first().innerText()).startsWith("; gezogen") && (await cz.locator(".tab .dot").count()) >= 1, "Text und Punkt „ungespeichert“ zogen mit");
  const ms = await msW; ok(ms.some((x) => /core\.asm ist jetzt im Code-Fenster/.test(x)), "Statusmeldung nennt den neuen Ort: " + ms.join(" | "));
  ok((await streifen(haupt)) === "", "Der Streifen ist danach leer");
  // zweiter Zug, während der Reiter unterwegs ist
  await oeffne(ANDERER); await warte(haupt, 600);
  const zweiter = await haupt.evaluate(async (r) => { const m = await import("/src/lib/textfenster.svelte.ts"); const a = m.umziehen(r); const b = await m.umziehen(r); await a; return b; }, ANDERER);
  const uw = await bisToast(haupt, /Der Reiter ist unterwegs/); ok(zweiter === false && uw.some((x) => /Der Reiter ist unterwegs/.test(x)), "Zweiter Zug während des Umzugs wird abgewiesen: " + uw.join(" | ")); await warte(haupt, 1200);
  ok((await tabs(cz)).includes(ANDERER), "… der erste Umzug kommt trotzdem an");
  // Hauptfenster zeigt jetzt „ins Code-Fenster“ als Ziel
  await oeffne("hal_c64.asm"); await warte(haupt, 500); a = await fasse(haupt, "hal_c64.asm"); await raus(haupt, a);
  ok(/Loslassen: ins Code-Fenster · Esc bricht ab/.test(await streifen(haupt)), "Bei offenem Code-Fenster nennt der Streifen es: " + (await streifen(haupt))); await haupt.keyboard.press("Escape"); await haupt.mouse.up(); await warte(haupt, 300);

  // Code-Fenster: zurück ins Hauptfenster; Größen; letzter Reiter
  await cz.setViewportSize({ width: 900, height: 700 }); await warte(cz, 400);
  a = await fasse(cz, T); await raus(cz, a);
  ok(/^Loslassen: ins Hauptfenster · Esc bricht ab$/.test(await streifen(cz)), "Code-Fenster: Streifen „" + (await streifen(cz)) + "“");
  await cz.keyboard.press("Escape"); await cz.mouse.up(); await warte(cz, 300);
  ok((await liste()).includes("code") && (await tabs(cz)).includes(T), "Esc im Code-Fenster bricht ab und schließt das Fenster nicht");
  a = await fasse(cz, T); await raus(cz, a);
  const nbW = bisToast(haupt, /core\.asm ist jetzt im Hauptfenster/, 30000);
  await cz.mouse.up(); await warte(haupt, 1400);
  ok((await tabsHaupt()).includes(T) && !(await tabs(cz)).includes(T), `${T} ist wieder im Hauptfenster`);
  const nb = await nbW; ok(nb.some((x) => /core\.asm ist jetzt im Hauptfenster/.test(x)), "… mit Statusmeldung im Hauptfenster: " + nb.join(" | "));
  ok((await tabs(cz)).length >= 1 && (await liste()).includes("code"), "Das Code-Fenster hat noch Reiter und bleibt");
  // Reiter einzeln zurückholen, bis einer bleibt; Größen mit dem Streifen „das Code-Fenster schließt sich“
  while ((await tabs(cz)).length > 1) { const r0 = (await tabs(cz))[0]; a = await fasse(cz, r0); await raus(cz, a); await cz.mouse.up(); await warte(haupt, 1200); }
  for (const [w, h, zm] of [[900, 600, 1], [900, 600, 1.5], [480, 360, 1], [480, 360, 1.5]]) {
    await haupt.evaluate((x) => window.__vc.setZoom(x), zm); await cz.setViewportSize({ width: w, height: h }); await warte(cz, 700);
    const rl = (await tabs(cz))[0]; a = await fasse(cz, rl); await raus(cz, a);
    const st = await streifen(cz); ok(/das Code-Fenster schließt sich/.test(st), `Code-Fenster ${w} × ${h}, Zoom ${zm}: letzter Reiter, Streifen „${st}“`);
    const mm = await masse(cz); ok(mm.length === 0, `Code-Fenster ${w} × ${h}, Zoom ${zm}: Streifen und Reiter nicht abgeschnitten ${mm.join(", ")}`);
    const uu = await ueberlauf(cz); ok(uu.length === 0, `Code-Fenster ${w} × ${h}, Zoom ${zm}: Fußzeile und Knopf unverdeckt ${uu.join(", ")}`);
    await snap(cz, `7c-code-${w}-${zm}`);
    await cz.keyboard.press("Escape"); await cz.mouse.up(); await warte(cz, 300);
  }
  await haupt.evaluate(() => window.__vc.setZoom(1)); await cz.setViewportSize({ width: 900, height: 700 }); await warte(cz, 400);
  const letzter = (await tabs(cz))[0]; a = await fasse(cz, letzter); await raus(cz, a); await cz.mouse.up(); await warte(haupt, 1600);
  ok(!(await liste()).includes("code") && (await tabsHaupt()).includes(letzter), "Letzter Reiter hinausgezogen: er ist im Hauptfenster und das Code-Fenster hat sich geschlossen");
  b = await besitz(); ok(!b.offen && b.code.length === 0, "Besitztabelle: nichts mehr im Code-Fenster");
  await cz.close().catch(() => {});
  await haupt.evaluate(() => window.__vc.runCommand("nav:code")); await warte(haupt, 400);
}

// 8) Vorbereitung für den harten Abbruch (zweiter Lauf nach Neustart des Kerns): ungespeicherter Text in beiden Fenstern, dann ohne Aufräumen enden
await haupt.evaluate((r) => window.__vc.openFile(r), "jumprun.asm"); await warte(haupt, 500);
await haupt.locator(".cm-content").first().click(); await haupt.keyboard.press(DOKANFANG); await haupt.keyboard.type("; haupt-sicherung\n"); await warte(haupt, 300);
await haupt.evaluate((r) => window.__vc.openFile(r), "hal_c64.asm"); await warte(haupt, 500);
await haupt.locator(".cm-content").first().click(); await haupt.keyboard.press(DOKANFANG); await haupt.keyboard.type("; code-sicherung\n"); await warte(haupt, 300);
await haupt.locator("[data-rahmen=herausloesen]").click(); await warte(haupt, 500);
const c2 = await codeFenster(); await warte(haupt, 3500);
sp = await kern("text_spiegel_lesen");
ok(sp && sp.eintraege.length >= 2, "Vor dem Abbruch stehen beide Texte in der Zwischenkopie: " + (sp ? sp.eintraege.map((e) => e.rel + "/" + e.von).join(",") : "leer"));

console.log(`\n${n} Prüfungen, ${fails.length} Fehler`); await browser.close(); process.exit(fails.length ? 1 : 0);
