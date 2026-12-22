// SPDX-License-Identifier: GPL-3.0-or-later
// Schlanker Einstieg der Zusatzfenster (dev#116): lädt nur, was die herausgelöste Ansicht braucht, nie `App.svelte` (sonst liefen Sitzung,
// Startaufgaben und Menübefehle doppelt). Welche Ansicht, sagt die Kennung des Fensters.
import { mount } from "svelte";
import "./app.css";
import { meinFenster } from "./lib/fenster";
import type { AnsichtArt, EditorArt } from "./lib/api";

const target = document.getElementById("app");
if (!target) throw new Error("#app is missing");
const art = meinFenster().replace(/^fenster-/, "");
// Jede Ansicht in einer eigenen Funktion: bei verschachtelten Bedingungen fasste der Bündler die Vorladeliste (CSS) zu einer einzigen zusammen,
// und Code- und Debugger-Fenster liefen im Auslieferungsbau ohne ihre Stile.
async function hilfe(): Promise<void> {
  const m = await import("./HilfeFenster.svelte");
  mount(m.default, { target: target! });
}
async function code(): Promise<void> {
  const m = await import("./CodeFenster.svelte");
  mount(m.default, { target: target! });
}
async function debugger_(): Promise<void> {
  const m = await import("./DebuggerFenster.svelte");
  mount(m.default, { target: target! });
}
async function ansicht(): Promise<void> {
  const m = await import("./AnsichtFenster.svelte");
  mount(m.default, { target: target!, props: { art: art as AnsichtArt } });
}
async function editor(): Promise<void> {
  const m = await import("./EditorFenster.svelte");
  mount(m.default, { target: target!, props: { art: art as EditorArt } });
}
const laden = art === "hilfe" || art === meinFenster() ? hilfe : art === "code" ? code : art === "debugger" ? debugger_ : art === "hex" || art === "speicher" || art === "register" ? ansicht : editor;
void laden();
