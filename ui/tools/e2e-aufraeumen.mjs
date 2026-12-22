// SPDX-License-Identifier: GPL-3.0-or-later
// Vor einem Ablauftest am gemeinsamen Kern: ungespeicherte Dokumente verwerfen, die ein früherer Test offen hinterlassen hat. Die neue Seite kennt sie
// nicht; „Projekt schließen“ und „Startseite“ würden sonst nach ihnen fragen (dev#116: auch verwaiste Dokumente zählen) und der Test bliebe hängen.
const ws = new WebSocket(`ws://127.0.0.1:${process.env.VC_E2E_BRIDGE ?? 17420}`);
const fertig = () => process.exit(0);
let offen = 0, nr = 1;
const sende = (cmd, args) => ws.send(JSON.stringify({ id: ++nr, cmd, args }));
ws.onopen = () => ws.send(JSON.stringify({ id: 1, cmd: "fenster_dokumente", args: { eigene: [] } }));
ws.onmessage = (e) => {
  const m = JSON.parse(e.data);
  if (m.id === 1) { offen = m.ok?.length ?? 0; if (!offen) fertig(); for (const d of m.ok ?? []) sende("fenster_verwerfen", { docId: d.docId }); }
  else if (m.id && --offen === 0) fertig();
};
ws.onerror = fertig;
setTimeout(fertig, 5000);
