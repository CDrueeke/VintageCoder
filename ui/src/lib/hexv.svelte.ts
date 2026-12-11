// SPDX-License-Identifier: GPL-3.0-or-later
// Hex-Vorschläge im BASIC-Editor: Dezimaladressen bekannter Register als `$D020`. Die Erkennung und das Ersetzen macht der Kern (`basic_hex`);
// geändert wird nur, was angekreuzt ist, und das als EINE Änderung (ein Rückgängig-Schritt).
import { isolateHistory } from "@codemirror/commands";
import { call, type HexVorschlag } from "./api";
import { basicActive, minimalChange } from "./basicconv.svelte";
import { ed, getView, textOf } from "./editor.svelte";
import { t } from "./i18n.svelte";
import { fail, toast } from "./state.svelte";

export const hx = $state({ offen: false, rel: "", text: "", liste: [] as HexVorschlag[], wahl: [] as boolean[], fehler: "" });

export async function hexOeffnen(): Promise<void> {
  const rel = ed.active; const text = rel ? textOf(rel) : null;
  if (!rel || text === null || !basicActive()) { toast(t("hexdlg-hex-vorschlaege-oeffne-zuerst-eine-basic"), true); return; }
  try {
    const r = await call("basic_hex", { rel, text });
    if (!r.suggestions.length) { toast(t("hexdlg-hex-vorschlaege-keine-dezimaladresse-eines-bekannten")); return; }
    Object.assign(hx, { offen: true, rel, text, liste: r.suggestions, wahl: r.suggestions.map(() => false), fehler: "" });
  } catch (e) { fail(e); }
}

export async function hexUebernehmen(): Promise<void> {
  const n = hx.wahl.filter(Boolean).length; if (!n) return;
  const view = getView(); const cur = textOf(hx.rel);
  if (!view || ed.active !== hx.rel || cur === null) { hx.fehler = t("basicconv-reiter-gewechselt"); return; }
  if (cur !== hx.text) { hx.fehler = t("basicconv-text-geaendert"); return; }
  try {
    const r = await call("basic_hex", { rel: hx.rel, text: hx.text, chosen: [...hx.wahl] });
    const ch = r.text === undefined ? null : minimalChange(cur, r.text);
    if (ch) view.dispatch({ changes: ch, userEvent: "input.convert", annotations: isolateHistory.of("full") });
    hx.offen = false; view.focus(); toast(t("hexdlg-p1-adresse-n-als-hex-geschrieben", { p1: n, rel: hx.rel }));
  } catch (e) { fail(e); }
}
