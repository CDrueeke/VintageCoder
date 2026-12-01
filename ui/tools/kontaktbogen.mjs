// SPDX-License-Identifier: GPL-3.0-or-later
// Kontaktbogen der Beispielbilder (Vorschau für die Abnahme): node tools/kontaktbogen.mjs <Bilderordner> <Ausgabe.png> [Spalten]
import { webkit } from "playwright";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const [dir, ziel, sp = "5"] = process.argv.slice(2); const spalten = +sp;
const dat = readdirSync(dir).filter((f) => f.endsWith(".png")).sort();
const b = await webkit.launch(); const page = await b.newPage({ viewport: { width: 400 * spalten, height: 300 } });
const zellen = dat.map((f) => `<figure><img src="data:image/png;base64,${readFileSync(join(dir, f)).toString("base64")}"><figcaption>${f.replace(/\.png$/, "")}</figcaption></figure>`).join("");
await page.setContent(`<style>body{margin:0;background:#1b1c22;font:12px -apple-system,sans-serif;color:#ddd;display:grid;grid-template-columns:repeat(${spalten},380px);gap:10px;padding:10px}figure{margin:0}img{width:380px;height:auto;display:block;border-radius:6px}figcaption{padding:3px 2px}</style>${zellen}`);
await page.waitForTimeout(800); writeFileSync(ziel, await page.screenshot({ fullPage: true })); await b.close();
