// SPDX-License-Identifier: GPL-3.0-or-later
// Gemeinsame Prüfungen des Rahmens der Arbeitsansichten (DESIGN.md §4, §14): Tour-Anker, Datei-Aktionen nur in der Kopfzeile, Auswahl im Projektbaum, 900 × 600.
export async function rahmenPruefen(page, ok, { datei, liste = true, speichern = true, exportieren = true }) {
  const fehlend = await page.evaluate((mitListe) => ["baum.projekt", "rahmen.kopfzeile", "rahmen.werkzeugleiste", ...(mitListe ? ["rahmen.liste"] : []), "rahmen.flaeche", "rahmen.seitenspalte", "rahmen.fusszeile", "rahmen.werkzeug", "rahmen.dokument", "rahmen.info"].filter((a) => document.querySelectorAll(`[data-tour="${a}"]`).length !== 1), liste);
  ok(fehlend.length === 0, "Jeder Tour-Anker des Rahmens ist genau einmal da " + fehlend.join(", "));
  ok((await page.locator("[data-rahmen=kopf] [data-act=save]").count()) === (speichern ? 1 : 0) && (await page.locator("[data-rahmen=kopf] [data-act=export]").count()) === (exportieren ? 1 : 0) && (await page.locator("[data-rahmen=leiste] [data-act=save], [data-rahmen=leiste] [data-act=export], [data-rahmen=seite] [data-act=save], [data-rahmen=seite] [data-act=export], [data-rahmen=liste] [data-act=save], [data-rahmen=liste] [data-act=export]").count()) === 0, "Datei-Aktionen stehen nur in der Kopfzeile");
  if (datei) ok((await page.locator("[data-area=seitenleiste] [role=treeitem][aria-selected=true]", { hasText: datei }).count()) === 1, "Der Projektbaum zeigt die geöffnete Datei als gewählt: " + datei);
  await page.setViewportSize({ width: 900, height: 600 }); await page.evaluate(() => { window.__vc.ui.sidebar = false; }); await page.waitForTimeout(500);
  const leisten = await page.evaluate(() => ["kopf", "leiste"].map((n) => { const e = document.querySelector(`[data-rahmen=${n}]`); return [e.getBoundingClientRect().height, e.scrollWidth <= e.clientWidth + 1]; }));
  ok(leisten.every(([h, passt]) => h === 40 && passt), "900 × 600: Kopfzeile und Werkzeugleiste bleiben einzeilig und laufen nicht über: " + JSON.stringify(leisten));
  if (liste) {
    ok((await page.locator("[data-rahmen=liste]").count()) === 0 && (await page.locator("[data-rahmen=liste-auf]").count()) === 1, "900 × 600: die Liste ist zum Aufklappen");
    await page.locator("[data-rahmen=liste-auf]").click(); await page.waitForTimeout(300);
    ok((await page.locator("[data-rahmen=liste]").count()) === 1, "Aufgeklappt liegt die Liste über der Fläche");
    await page.locator("[data-rahmen=liste-auf]").click(); await page.waitForTimeout(200);
  }
  await page.setViewportSize({ width: 1440, height: 900 }); await page.evaluate(() => { window.__vc.ui.sidebar = true; }); await page.waitForTimeout(400);
}

/** Eigene Auswahlliste (Auswahl.svelte) bedienen: Knopf öffnen, Eintrag mit der Kennung `wert` wählen */
export async function auswahlSetzen(page, sel, wert) {
  await (typeof sel === "string" ? page.locator(sel) : sel).click();
  await page.locator(`[role=listbox] [role=option][data-wert="${wert}"]`).click();
}
/** Auswahlliste: den `index`-ten Eintrag wählen (0 = erster; bei Listen mit Platzhalter-Eintrag zählt dieser mit) */
export async function auswahlNr(page, sel, index) {
  await (typeof sel === "string" ? page.locator(sel) : sel).click();
  await page.locator("[role=listbox] [role=option]").nth(index).click();
}
/** Auswahlliste: den Eintrag wählen, dessen Beschriftung `text` enthält */
export async function auswahlText(page, sel, text) {
  await (typeof sel === "string" ? page.locator(sel) : sel).click();
  await page.locator("[role=listbox] [role=option]", { hasText: text }).first().click();
}
/** Beschriftungen aller Einträge der Auswahlliste (öffnet und schließt sie wieder) */
export async function auswahlEintraege(page, sel) {
  await (typeof sel === "string" ? page.locator(sel) : sel).click();
  const l = await page.locator("[role=listbox] [role=option]").allInnerTexts();
  await page.waitForTimeout(200); await page.keyboard.press("Escape"); await page.waitForTimeout(150);
  return l.map((x) => x.replace(/^✓\s*/, "").trim());
}

/** Zahlenfeld (Zahlenfeld.svelte): Wert eintippen und übernehmen (das Feld übernimmt beim Verlassen oder mit Enter, nicht bei jedem Tastendruck). `ziel` ist ein Selektor oder ein Locator. */
export async function zahlSetzen(page, ziel, wert) {
  const l = typeof ziel === "string" ? page.locator(ziel) : ziel;
  await l.fill(String(wert)); await l.dispatchEvent("change");
}

/** Mehrzeilenliste (Mehrzeilenliste.svelte): Beschriftungen aller Einträge ohne Haken */
export async function listeEintraege(page, sel) {
  return (await page.locator(`${sel} [role=option]`).allInnerTexts()).map((x) => x.replace(/^✓\s*/, "").trim());
}
/** Mehrzeilenliste: Eintrag mit dem Index `index` anklicken */
export async function listeSetzen(page, sel, index) {
  await page.locator(`${sel} [role=option]`).nth(index).click();
}
