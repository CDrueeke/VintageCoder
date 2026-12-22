// SPDX-License-Identifier: GPL-3.0-or-later
// Messwerkzeug Issue #23: Dialoghöhen im echten WebKitGTK (Container), siehe tools/linux-webkit
import { webkit } from "playwright"; import { writeFileSync } from "node:fs";
const b = await webkit.launch(); const page = await (await b.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
await page.goto(`http://127.0.0.1:${process.env.VC_E2E_VITE ?? 1420}/?bridge=${process.env.VC_E2E_BRIDGE ?? 17420}`); await page.waitForFunction(() => window.__vc && window.__vc.ui.ready);
await page.evaluate(async () => { await window.__vc.setLanguage("de"); window.__vc.setTheme("dark"); await window.__vc.runCommand("startseite"); }); await page.waitForTimeout(1500);
await page.evaluate(() => { window.__vc.runCommand("projekt_neu"); }); await page.waitForSelector("dialog[open]"); await page.waitForTimeout(2000);
const m = await page.evaluate(() => { const d = document.querySelector("dialog[open]"); const b = d.getBoundingClientRect(); return [Math.round(b.x), Math.round(b.y), Math.round(b.width), Math.round(b.height)]; });
console.log("macOS-WebKit Dialog:", JSON.stringify(m));
const html = await page.evaluate(() => { const h = document.documentElement.cloneNode(true); h.querySelectorAll("script").forEach((s) => s.remove()); h.querySelectorAll("link[rel=stylesheet]").forEach((l) => l.remove()); const css = [...document.styleSheets].map((s) => { try { return [...s.cssRules].map((r) => r.cssText).join("\n"); } catch { return ""; } }).join("\n"); const st = document.createElement("style"); st.textContent = css; h.querySelector("head").appendChild(st); return "<!doctype html>" + h.outerHTML; });
writeFileSync("/tmp/i23/snapshot.html", html); console.log("Snapshot", html.length);
await b.close();
