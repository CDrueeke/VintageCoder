// SPDX-License-Identifier: GPL-3.0-or-later
// Popup-Menüs an Mausposition setzen (#48). `position: fixed` mit `clientX/clientY` stimmt nicht, wenn `zoom` auf <html> steht: je nach Engine
// sind die Mauskoordinaten Fensterpixel, `left/top` aber gezoomte CSS-Pixel (oder umgekehrt). Darum wird der Faktor gemessen statt angenommen,
// die Begrenzung am Fensterrand nutzt die echte Menügröße, und eine Kontrollmessung korrigiert den Rest.

const RAND = 4;

/** Reine Rechnung: Position (in Fensterpixeln) so, dass das Menü ganz sichtbar bleibt */
export function begrenzt(x: number, y: number, w: number, h: number, vw: number, vh: number): { x: number; y: number } {
  return { x: Math.max(RAND, Math.min(x, vw - w - RAND)), y: Math.max(RAND, Math.min(y, vh - h - RAND)) };
}

/** Fensterpixel je CSS-Pixel (1 ohne Zoom), gemessen an einer Sonde */
export function cssFaktor(): number {
  const p = document.createElement("div");
  p.style.cssText = "position:fixed;left:100px;top:100px;width:1px;height:1px;visibility:hidden;pointer-events:none";
  document.body.appendChild(p); const k = p.getBoundingClientRect().left / 100; p.remove();
  return Number.isFinite(k) && k > 0.2 ? k : 1;
}

/** Reine Rechnung (dev#137): Umrechnung für `left/top` (k: Fensterpixel je CSS-Pixel) und für gemessene Rechtecke (rs: Fensterpixel je Rechteckeinheit).
 *  Engines, die Rechtecke und `clientX` in Fensterpixeln liefern (macOS-WebKit), zeigen den Zoom an der Sonde (probe = Zoom): k = probe, rs = 1.
 *  WebKitGTK liefert `clientX`/`innerWidth` in Fensterpixeln, aber Rechtecke und `left/top` in CSS-Pixeln (sichtbar = Wert × Zoom): die Sonde zeigt 1,
 *  obwohl `zoom` auf <html> steht; dann gilt k = rs = Zoom. */
export function faktoren(probe: number, zoom: number): { k: number; rs: number } {
  return zoom > 0.2 && Math.abs(zoom - 1) > 0.01 && Math.abs(probe - 1) < 0.01 ? { k: zoom, rs: zoom } : { k: probe, rs: 1 };
}
export function menueFaktoren(): { k: number; rs: number } {
  const z = parseFloat(getComputedStyle(document.documentElement).zoom);
  return faktoren(cssFaktor(), Number.isFinite(z) ? z : 1);
}

/** Rechteck eines Elements in Fensterpixeln (rs aus [menueFaktoren]) */
export function fensterRect(el: Element, rs: number): { left: number; right: number; top: number; bottom: number; width: number; height: number } {
  const r = el.getBoundingClientRect(); return { left: r.left * rs, right: r.right * rs, top: r.top * rs, bottom: r.bottom * rs, width: r.width * rs, height: r.height * rs };
}

/** `left/top` so setzen, dass das Element mit seiner linken oberen Ecke bei (x, y) in Fensterpixeln liegt (mit Kontrollmessung) */
function setzeFenster(el: HTMLElement, x: number, y: number, k: number, rs = 1): void {
  el.style.left = `${Math.round(x / k)}px`; el.style.top = `${Math.round(y / k)}px`;
  const r2 = el.getBoundingClientRect(), dx = x - r2.left * rs, dy = y - r2.top * rs;   // Kontrollmessung
  if (Math.abs(dx) > 1) el.style.left = `${Math.round(x / k + dx / k)}px`;
  if (Math.abs(dy) > 1) el.style.top = `${Math.round(y / k + dy / k)}px`;
}

/** Ein bereits eingehängtes, `position: fixed` gesetztes Element an (x, y) in Fensterkoordinaten setzen und im Fenster halten */
export function platziere(el: HTMLElement, x: number, y: number): void {
  el.style.left = "0px"; el.style.top = "0px";
  const { k, rs } = menueFaktoren();
  el.style.maxHeight = `${Math.floor((window.innerHeight - 2 * RAND) / k)}px`; el.style.overflowY = "auto";   // längeres Menü als das Fenster: scrollen statt abschneiden
  const messen = () => { const r = el.getBoundingClientRect(); return { w: r.width * rs, h: r.height * rs, l: r.left * rs, t: r.top * rs, rr: r.right * rs, b: r.bottom * rs }; };
  let r = messen();
  const p = begrenzt(x, y, r.w, r.h, window.innerWidth, window.innerHeight);
  setzeFenster(el, p.x, p.y, k, rs);
  // Endkontrolle (dev#137): Misst die Webview die Größe nach dem Setzen anders als davor, rechnet sie mit der echten Größe nach
  r = messen();
  if (r.b > window.innerHeight - RAND + 0.5 || r.rr > window.innerWidth - RAND + 0.5 || r.t < RAND - 0.5 || r.l < RAND - 0.5) {
    const q = begrenzt(x, y, r.w, r.h, window.innerWidth, window.innerHeight); setzeFenster(el, q.x, q.y, k, rs);
  }
}

/** Tooltip (dev#89): `getBoundingClientRect`, `clientX/Y` und `innerWidth` liefern Fensterpixel, `left/top` von `position: fixed` aber CSS-Pixel,
 *  die `zoom` auf <html> nochmals vergrößert; wer Rechteckwerte unverändert als `left/top` setzt, landet bei Zoom 1,5 um die Hälfte zu weit rechts/unten.
 *  Hier: Wunschposition (x, y) in Fensterpixeln; passt der Tooltip unten nicht mehr hinein, klappt er über `oben` (Fensterpixel, Oberkante des Auslösers) auf;
 *  rechts und links bleibt er im Fenster. */
export function platziereTip(el: HTMLElement, x: number, y: number, oben: number): void {
  el.style.left = "0px"; el.style.top = "0px";
  const { k, rs } = menueFaktoren(), r = el.getBoundingClientRect(), w = r.width * rs, h = r.height * rs;
  if (y + h > window.innerHeight - RAND - 2) y = oben - h - 8;
  const p = begrenzt(x, y, w, h, window.innerWidth, window.innerHeight);
  setzeFenster(el, p.x, p.y, k, rs);
}

/** Svelte-Aktion: `use:platz={{ x, y }}` */
export function platz(node: HTMLElement, pos: { x: number; y: number }): { update: (p: { x: number; y: number }) => void } {
  platziere(node, pos.x, pos.y);
  return { update: (p) => platziere(node, p.x, p.y) };
}
