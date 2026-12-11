// SPDX-License-Identifier: GPL-3.0-or-later
// Beispielbilder für die Karten der Startseite: je Beispielprojekt ein 640×360-PNG aus der Oberfläche (Playwright/WebKit über die Prüfbrücke), dunkel, Deutsch.
// Was zu sehen ist, bestimmt der Inhalt des Projekts: Bildschirm (title) > Sprite/PMG > Musik > Palette > Zeichensatz > Quelltext.
// Aufruf: node tools/beispielbilder.mjs <Ausgabeordner> <Arbeitsordner> [system/name …]   (siehe tools/beispielbilder.sh: Kern mit eigenem HOME, Vite VC_CSP=release auf :1420)
import { webkit } from "playwright";
import { cpSync, existsSync, mkdirSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join, resolve, basename } from "node:path";
const [out, arbeit, ...nur] = process.argv.slice(2);
if (!out || !arbeit) { console.error("Aufruf: node tools/beispielbilder.mjs <Ausgabeordner> <Arbeitsordner> [system/name …]"); process.exit(2); }
const EX = resolve(import.meta.dirname, "../../examples");
mkdirSync(out, { recursive: true }); if (existsSync(arbeit)) rmSync(arbeit, { recursive: true, force: true }); mkdirSync(arbeit, { recursive: true });
const alle = []; for (const s of readdirSync(EX)) { const sd = join(EX, s); if (!statSync(sd).isDirectory() || s === "en") continue; for (const n of readdirSync(sd)) if (statSync(join(sd, n)).isDirectory() && readdirSync(join(sd, n)).some((x) => x.endsWith(".vcprj"))) alle.push(`${s}/${n}`); }
const liste = nur.length ? alle.filter((x) => nur.includes(x)) : alle;
const dateien = (d, rel = "") => readdirSync(join(d, rel), { withFileTypes: true }).flatMap((e) => e.name === "build" || e.name.startsWith(".") ? [] : e.isDirectory() ? dateien(d, join(rel, e.name)) : [join(rel, e.name)]);
// Szene je Projekt: [Art, Datei]
const szene = (proj, name) => {
  const f = dateien(proj); const erste = (re, bevor) => { const t = f.filter((x) => re.test(x)); return (bevor && t.find((x) => bevor.test(x))) || t[0]; };
  let d;
  if ((d = erste(/\.vcscreen$/, /title/))) return ["bildschirm", d];
  if ((d = erste(/\.vcsprite$/, /hero/) ?? (name === "figur" ? undefined : erste(/\.vcpmg$/)))) return ["sprite", d];   // ein einzelner Player ergäbe kein Bild der Figur
  if ((d = erste(/\.vcsong$/) ?? erste(/\.vcplay$/))) return ["musik", d];
  if ((d = erste(/\.vcpal$/))) return ["palette", d];
  if ((d = erste(/\.vcchar$/))) return ["zeichensatz", d];
  d = f.find((x) => x === name + ".asm") ?? f.find((x) => x === basename(f.find((p) => p.endsWith(".vcprj")) ?? "", ".vcprj") + ".asm") ?? f.find((x) => /\.(bas|tur)$/.test(x)) ?? f.find((x) => /\.asm$/.test(x));
  return d ? ["code", d] : null;
};
const browser = await webkit.launch(); const page = await (await browser.newContext({ viewport: { width: 1280, height: 720 } })).newPage();
const w = (ms) => page.waitForTimeout(ms); const fehler = [];
page.on("pageerror", (e) => fehler.push("Seitenfehler " + e.message));
await page.goto(`http://127.0.0.1:${process.env.HB_PORT ?? 1420}/?bridge=${process.env.HB_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async () => { await window.__vc.setLanguage("de"); window.__vc.setTheme("dark"); });
// Ausschnitt je Art (Bildschirmkoordinaten bei 1280×720): der Inhalt, nicht die Bedienelemente
const bereich = async (art) => {
  const box = async (sel, mind) => { const l = page.locator(sel); const n = await l.count(); let best = null; for (let i = 0; i < n; i++) { const b = await l.nth(i).boundingBox(); if (b && b.width >= mind && (!best || b.width * b.height > best.width * best.height)) best = b; } return best; };
  if (art === "code") {   // Kopfkommentar überspringen: ab der ersten Zeile mit Code, mit Zeilennummern, schmal (große Schrift im Kartenbild)
    for (let k = 0; k < 3; k++) { await page.evaluate(() => { const v = document.querySelector(".cm-content")?.cmTile?.view; if (!v) return; const z = v.state.doc.toString().split("\n"); const i = Math.max(0, z.findIndex((l) => l.trim() && !/^\s*(;|\/\/|\/\*|\*|'|\d*\s*REM\b)/i.test(l))); v.scrollDOM.scrollTop = v.lineBlockAt(v.state.doc.line(i + 1).from).top; }); await w(350); }   // mehrmals: die Höhen der noch nicht gezeichneten Zeilen werden erst beim Hinscrollen gemessen
    const b = await box(".cm-scroller", 300); return b ? { x: b.x, y: b.y + 4, width: 520, height: 292 } : null; }
  if (art === "sprite") return await box("canvas", 300);
  if (art === "zeichensatz") return { x: 34, y: 140, width: 304, height: 152 };
  if (art === "palette") return { x: 290, y: 150, width: 380, height: 365 };
  if (art === "bildschirm") return await box("[data-bildschirm], .screen-grid, .scr", 300) ?? { x: 344, y: 220, width: 612, height: 403 };
  if (art === "musik") return { x: 324, y: 316, width: 622, height: 320 };
  return { x: 331, y: 101, width: 638, height: 574 };
};
const ergebnis = [];
for (const id of liste) {
  const [sys, name] = id.split("/"); const proj = join(arbeit, `${sys}-${name}`); cpSync(join(EX, id), proj, { recursive: true });
  const s = szene(proj, name); if (!s) { ergebnis.push([id, "keine Szene"]); continue; }
  try {
    await page.evaluate(async ([p, f]) => { await window.__vc.openProject(p); await window.__vc.openFile(f); }, [proj, s[1]]); await w(1400);
    if (s[0] === "code") await page.waitForSelector(".cm-line", { timeout: 30000 });   // kalter Vite-Start: der Editor braucht beim ersten Mal länger
    await page.evaluate(() => { window.__vc.ui.toasts.splice(0); }); await page.keyboard.press("Escape").catch(() => {}); await w(150);
    const clip = await bereich(s[0]); if (!clip) throw new Error("kein Bereich für " + s[0]);
    const roh = (await page.screenshot({ clip })).toString("base64");
    const png = await page.evaluate(async ([b64, art]) => {
      const img = await new Promise((r) => { const i = new Image(); i.onload = () => r(i); i.src = "data:image/png;base64," + b64; });
      const c = document.createElement("canvas"); c.width = 640; c.height = 360; const g = c.getContext("2d"); g.fillStyle = "#0b0c10"; g.fillRect(0, 0, 640, 360);
      const f = art === "code" ? Math.max(640 / img.width, 360 / img.height) : Math.min(640 / img.width, 360 / img.height);   // Quelltext füllt die Fläche (oben links), alles andere ganz
      const bw = img.width * f, bh = img.height * f; g.imageSmoothingQuality = "high"; g.drawImage(img, art === "code" ? 0 : (640 - bw) / 2, art === "code" ? 0 : (360 - bh) / 2, bw, bh);
      return c.toDataURL("image/png").split(",")[1];
    }, [roh, s[0]]);
    const buf = Buffer.from(png, "base64"); if (buf.length < 3000) throw new Error("Bild leer: " + buf.length); if (buf.length > 600_000) throw new Error("Bild zu groß: " + buf.length);
    writeFileSync(join(out, `${sys}-${name}.png`), buf); ergebnis.push([id, s[0] + " " + s[1] + " " + Math.round(buf.length / 1024) + " KB"]);
  } catch (e) { ergebnis.push([id, "FEHLER " + String(e.message).split("\n")[0]]); }
}
for (const [i, t] of ergebnis) console.log(i.padEnd(30), t);
for (const f of fehler) console.log(f);
await browser.close(); process.exit(ergebnis.some(([, t]) => t.startsWith("FEHLER")) ? 1 : 0);
