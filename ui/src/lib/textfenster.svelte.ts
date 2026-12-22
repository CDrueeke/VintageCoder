// SPDX-License-Identifier: GPL-3.0-or-later
// Text-Reiter in zwei Gefäßen (dev#116, E3a): das Dokumentenfeld des Hauptfensters und das Code-Fenster. Jede Textdatei gehört genau einem Gefäß; der Kern führt die
// Tabelle (`textbesitz.rs`). Dieses Modul läuft in beiden Fenstern und
//  - meldet dem Kern, welche Dateien das Fenster besitzt,
//  - zieht Reiter um (Paket mit Text, Verlauf und Marken; zwei Schritte: das Ziel meldet „übernommen“, erst dann gibt die Quelle ab),
//  - leitet das Öffnen von Dateien an den Besitzer weiter (Regel N1: eine Datei ohne Besitzer öffnet in dem Fenster, das zuletzt den Fokus hatte),
//  - gleicht Haltepunkte, Lesezeichen und die Ausführungszeile des Debuggers ab,
//  - beantwortet Fragen des anderen Fensters („alles speichern“, „was ist ungespeichert“),
//  - spiegelt ungespeicherten Text in den Kern (Absturzsicherung, N8) und bietet ihn beim nächsten Start wieder an.
import { call, on, type Gefaess, type SpiegelEintrag } from "./api";
import { fensterWirt } from "./fensterwirt";
import { t } from "./i18n.svelte";
import { fail, toast, ui } from "./state.svelte";
import { waehlen } from "./rueckfrage.svelte";
import {
  appendAtEnd, baseOf, besitzListe, ed, einfuegenInDatei, ersetzeInDatei, getView, stateOf, textOf, eigeneMarken, fremdeMarkenSetzen, markenVonAussen, jumpTo, marksRev, oeffneAusBaum, openFile, reiterAufnehmen, reiterDa, reiterPaket, reiterVergessen, reiterVerwerfen,
  saveTab, setDebugZeile, spiegelEintraege, speichernBenannte, textErsetzen, textHooks, ungespeicherteReiter,
} from "./editor.svelte";

export const HAUPT: Gefaess = "main";
export const CODE: Gefaess = "fenster-code";
const anderes = (g: Gefaess): Gefaess => (g === CODE ? HAUPT : CODE);

/** `ich`: dieses Fenster; `fremd`: Dateien des anderen Gefäßes; `offen`: gibt es das Code-Fenster */
export const tf = $state({ ich: HAUPT as Gefaess, fremd: [] as string[], offen: false, unterwegs: [] as string[] });
let gestartet = false;

/** Dateien, die dieses Fenster auf Wunsch des anderen öffnet: sie werden nicht noch einmal weitergereicht */
const erzwungen = new Set<string>();
/** Umzüge, die auf das Ergebnis des Ziels warten: Schlüssel → Aufräumen */
const wartend = new Map<string, { rel: string; nach: Gefaess; still: boolean; timer: ReturnType<typeof setTimeout> }>();
const ZEIT = 6000;
const schluessel = (rel: string, scratch: boolean): string => (scratch ? `\u0001move:${tf.ich}:${rel}` : rel);
const name = (rel: string): string => (rel.startsWith("\u0001") ? t("editor-unbenannt", { n: "" }).trim() : baseOf(rel));

/** Besitzverhältnisse neu lesen */
export async function besitzLesen(): Promise<void> {
  try { const r = await call("text_dateien"); tf.offen = r.offen; tf.fremd = tf.ich === HAUPT ? r.code : r.main; } catch { /* ohne Kern nichts */ }
}

/** Reiter in das andere Gefäß (Code-Fenster öffnet sich dabei, wenn es noch fehlt). `true`: der Umzug läuft */
export async function umziehen(rel: string, nach: Gefaess = anderes(tf.ich), zeiger = false, still = false): Promise<boolean> {
  const p = reiterPaket(rel);
  if (!p) { toast(t("code-umzug-system"), true); return false; }
  const key = schluessel(rel, !!p.scratch);
  if (wartend.has(key)) { toast(t("tab-unterwegs")); return false; }   // zweiter Zug, während der Reiter noch unterwegs ist
  const timer = setTimeout(() => { void call("text_uebernommen", { rel: key, ok: false }).catch(() => {}); wartend.delete(key); toast(t("code-umzug-nicht", { name: name(rel) }), true); }, ZEIT);
  wartend.set(key, { rel, nach, still, timer });
  try { await call("text_uebergabe", { von: tf.ich, nach, rel: key, paket: p, zeiger }); }
  catch (e) { clearTimeout(timer); wartend.delete(key); fail(e); return false; }
  return true;
}
/** Aktiven Reiter umziehen (Knopf und Cmd/Strg+Alt+A) */
export async function aktivenUmziehen(): Promise<boolean> {
  const rel = ed.active; if (!rel) return false;
  return umziehen(rel);
}
/** Alle Reiter in das andere Gefäß geben, die ziehen dürfen; die übrigen (Systembibliothek) bleiben. Wartet, bis alles angekommen ist */
export async function alleAbgeben(): Promise<void> {
  for (const tb of [...ed.tabs]) { if (reiterPaket(tb.rel)) await umziehen(tb.rel, undefined, false, true); }
  const t0 = Date.now(); while (wartend.size && Date.now() - t0 < ZEIT + 500) await new Promise((r) => setTimeout(r, 30));
}

/** Das Ziel hat den Reiter (nicht) übernommen */
function ergebnis(key: string, ok: boolean): void {
  const w = wartend.get(key); if (!w) return;
  clearTimeout(w.timer); wartend.delete(key);
  if (ok) {
    const nm = name(w.rel);
    reiterVergessen(w.rel);
    if (!w.still) toast(t(w.nach === CODE ? "tab-jetzt-code" : "tab-jetzt-haupt", { name: nm }));   // Statusmeldung (role=status): der neue Ort
    setTimeout(() => getView()?.focus(), 80);   // der Fokus springt auf den Nachbarreiter, nicht ins Leere
  } else toast(t("code-umzug-nicht", { name: name(w.rel) }), true);
}
/** Im Hauptfenster angekommene Reiter: eine gemeinsame Ansage (bei „Alle zurückholen“ nicht eine je Reiter) */
let neue: string[] = []; let neueTimer: ReturnType<typeof setTimeout> | undefined;
function angekommen(nm: string): void {
  neue.push(nm); clearTimeout(neueTimer);
  neueTimer = setTimeout(() => { const l = neue; neue = []; toast(l.length === 1 ? t("tab-jetzt-haupt", { name: l[0] ?? "" }) : t("tab-jetzt-haupt-mehrere", { n: l.length })); }, 250);
}
/** Ein Paket ist angekommen: Reiter anlegen und dem Kern „übernommen“ melden */
async function aufnehmen(key: string, paket: Parameters<typeof reiterAufnehmen>[0]): Promise<void> {
  const rel = reiterAufnehmen(paket);
  await call("text_uebernommen", { rel: key, ok: rel !== null }).catch(() => {});
  if (rel) {
    void besitzMelden(); marken();
    if (tf.ich === HAUPT) angekommen(name(rel));   // im Hauptfenster ansagen: das Code-Fenster schließt sich ggf. mit dem letzten Reiter
    setTimeout(() => getView()?.focus(), 80);   // der Fokus bleibt im Editor des Zielfensters
  }
}

/** Dem Kern sagen, welche Dateien dieses Fenster besitzt (entprellt) */
let meldeTimer: ReturnType<typeof setTimeout> | undefined; let letzteListe = "";
async function besitzMelden(): Promise<void> {
  clearTimeout(meldeTimer);
  const rels = besitzListe(); const k = rels.join("\n");
  if (k === letzteListe) return;
  letzteListe = k;
  try { await call("text_melden", { von: tf.ich, rels }); } catch { /* ohne Kern nichts */ }
}

/** Marken (Haltepunkte, Lesezeichen) melden, wenn sie sich geändert haben */
const markenStand = new Map<string, string>();
function marken(): void {
  const jetzt = eigeneMarken();
  for (const [rel, m] of Object.entries(jetzt)) {
    const k = JSON.stringify(m); if (markenStand.get(rel) === k) continue; markenStand.set(rel, k);
    void call("text_marken", { von: tf.ich, rel, breakpoints: m.breakpoints, bookmarks: m.bookmarks }).catch(() => {});
  }
  for (const rel of [...markenStand.keys()]) if (!(rel in jetzt)) { markenStand.delete(rel); void call("text_marken", { von: tf.ich, rel, breakpoints: [], bookmarks: [] }).catch(() => {}); }
}

// Absturzsicherung: ungespeicherten Text alle 1,5 s in den Kern spiegeln (nur bei Änderung)
let spiegelTimer: ReturnType<typeof setInterval> | undefined; let spiegelLetzter = "";
export function spiegelTakt(): void {
  if (ui.project?.uebung) return;
  const e = spiegelEintraege(tf.ich === CODE) as SpiegelEintrag[];
  const k = JSON.stringify(e); if (k === spiegelLetzter) return; spiegelLetzter = k;
  void call("text_spiegel", { von: tf.ich, eintraege: e }).catch(() => {});
}
export function spiegelStarten(): void { if (!spiegelTimer) spiegelTimer = setInterval(spiegelTakt, 1500); }
export function spiegelStoppen(): void { clearInterval(spiegelTimer); spiegelTimer = undefined; }
async function spiegelLeeren(): Promise<void> { spiegelStoppen(); spiegelLetzter = ""; try { await call("text_spiegel_leeren"); } catch { /* weiter */ } }

/** Beim Start (Hauptfenster): gibt es ungespeicherten Text vom letzten Mal? Dann wiederherstellen oder verwerfen. Danach läuft die Zwischenkopie wieder */
export async function sicherungPruefen(): Promise<void> {
  let r: Awaited<ReturnType<typeof liesSicherung>> = null;
  try { r = await liesSicherung(); } catch { r = null; }
  if (!r) { spiegelStarten(); return; }
  const namen = r.eintraege.map((e) => (e.scratch ? (e.title ?? name(e.rel)) : baseOf(e.rel))).join(", ");
  const w = await waehlen(t("sicherung-titel"), t("sicherung-text", { namen }), t("sicherung-wiederherstellen"), t("sicherung-verwerfen"));
  if (w === "cancel") { spiegelStarten(); return; }   // die Zwischenkopie bleibt, bis du dich entscheidest (die nächste wird gleich überschrieben, darum nicht überschreiben)
  if (w === "alt") { await spiegelLeeren(); spiegelStarten(); return; }
  let n = 0;
  for (const e of r.eintraege) {
    if (e.scratch) continue;   // unbenannte Reiter bringt die eigene Sicherung zurück
    // erst hier mit dem gesicherten Text öffnen (die Sitzung kann die Datei schon geöffnet haben), dann ins Code-Fenster, wenn sie dort war
    await openFile(e.rel); if (textErsetzen(e.rel, e.text)) n++;
    if (e.von === CODE) await umziehen(e.rel, CODE);
  }
  if (n) toast(t("sicherung-fertig", { n }));
  spiegelStarten();
}
async function liesSicherung(): Promise<{ zeit: number; eintraege: SpiegelEintrag[] } | null> {
  const r = await call("text_spiegel_lesen"); if (!r) return null;
  // Einträge, deren Text schon in der Datei steht, sind nichts mehr wert
  const rest: SpiegelEintrag[] = [];
  for (const e of r.eintraege) {
    if (e.scratch) { if (e.von === CODE) rest.push(e); continue; }
    try { const f = await call("file_read", { rel: e.rel }); if (f.text === e.text) continue; } catch { /* Datei weg: der Text zählt */ }
    rest.push(e);
  }
  if (!rest.length) { await call("text_spiegel_leeren").catch(() => {}); return null; }
  return { zeit: r.zeit, eintraege: rest };
}

/** Eine Frage des anderen Fensters beantworten */
async function beantworten(was: string, daten: unknown): Promise<unknown> {
  const d = (daten ?? {}) as { rel?: string };
  switch (was) {
    case "speichern": return speichernBenannte();
    case "ungespeichert": return ungespeicherteReiter();
    case "speichern-rel": return d.rel && reiterDa(d.rel) ? saveTab(d.rel) : true;
    case "aktiv-abgeben": return aktivenUmziehen();
    case "alle-abgeben": await alleAbgeben(); return true;
    case "verwerfen": if (d.rel && reiterDa(d.rel)) reiterVerwerfen(d.rel); return true;
    // Export-Dialog und Register-Designer des anderen Fensters lesen und beschreiben Dateien dieses Fensters
    case "datei-text": return d.rel && reiterDa(d.rel) ? textOf(d.rel) : null;
    case "datei-einfuegen": { const x = daten as { rel: string; text: string; wo: "cursor" | "ende" }; if (!reiterDa(x.rel)) return null; return x.wo === "ende" ? appendAtEnd(x.rel, x.text) : einfuegenInDatei(x.rel, x.text); }
    case "datei-ersetzen": { const x = daten as { rel: string; line: number; from: number; alt: string; neu: string }; return reiterDa(x.rel) ? ersetzeInDatei(x.rel, x.line, x.from, x.alt, x.neu) : false; }
    // „Aus Quelltext lesen“ des Register-Designers: der aktive Quelltext-Reiter dieses Fensters mit seiner Auswahl
    case "datei-auswahl": {
      const tb = ed.tabs.find((x) => x.rel === ed.active); const st = tb ? stateOf(tb.rel) : undefined;
      if (!tb || !st || tb.scratch || tb.system || (tb.lang !== "asm" && tb.lang !== "basic")) return null;
      const sel = st.selection.main;
      return { rel: tb.rel, lang: tb.lang, text: st.doc.toString(), von: st.doc.lineAt(sel.from).number, bis: st.doc.lineAt(sel.to).number };
    }
    default: return null;
  }
}

/** Das andere Fenster fragen (nur wenn es da ist) */
export async function fragenAnderes(was: string, daten?: unknown): Promise<unknown> {
  if (tf.ich === HAUPT && !tf.offen) return null;
  try { return await call("text_befragen", { an: anderes(tf.ich), was, daten }); } catch { return null; }
}
/** Das Code-Fenster speichert seine benannten Reiter (vor Bauen, Starten, Debuggen und „Alle speichern“); `false`: dort ist etwas offen geblieben */
export async function codeSpeichern(): Promise<boolean> { if (!tf.offen) return true; const r = await fragenAnderes("speichern"); return r !== false; }

/** Ungespeicherte Reiter des Code-Fensters (für die Rückfrage beim Beenden) */
export async function codeUngespeichert(): Promise<{ rel: string; name: string; scratch: boolean }[]> {
  if (!tf.offen) return [];
  const r = await fragenAnderes("ungespeichert"); return Array.isArray(r) ? (r as { rel: string; name: string; scratch: boolean }[]) : [];
}

/** Gehört die Datei dem anderen Fenster oder soll sie dorthin? Dann dorthin und `true`; sonst `false` (hier öffnen) */
async function textWeiterreichen(rel: string, ort?: { line?: number; col?: number }): Promise<boolean> {
  if (erzwungen.delete(rel)) return false;
  if (tf.ich === HAUPT && !tf.offen) return false;   // ohne Code-Fenster gibt es nur ein Gefäß
  try {
    const r = await call("text_oeffnen", { von: tf.ich, rel, line: ort?.line, col: ort?.col });
    if (r.hier) return false;
    if (!r.bekannt) toast(t(r.an === CODE ? "code-fenster-geoeffnet" : "code-haupt-geoeffnet", { name: baseOf(rel) }));
    return true;
  } catch { return false; }
}

/** Beide Fenster: Ereignisse, Haken, Meldungen */
export async function textfensterStarten(ich: Gefaess): Promise<void> {
  if (gestartet) return; gestartet = true; tf.ich = ich;
  Object.assign(fensterWirt, { text: textWeiterreichen });
  Object.assign(fensterWirt.codeDatei, {
    liste: (lang: "asm" | "basic"): string[] => (tf.offen || tf.ich !== HAUPT ? tf.fremd.filter((r) => r.toLowerCase().endsWith(lang === "asm" ? ".asm" : ".bas")) : []),
    text: async (rel: string): Promise<string | null> => { const r = await fragenAnderes("datei-text", { rel }); return typeof r === "string" ? r : null; },
    einfuegen: async (rel: string, text: string, wo: "cursor" | "ende"): Promise<number | boolean | null> => {
      const r = await fragenAnderes("datei-einfuegen", { rel, text, wo });
      if (r !== null && r !== false && tf.ich === HAUPT) await call("fenster_zeigen", { art: "code" }).catch(() => {});   // die Stelle zeigen: das Fenster der Datei nach vorn
      return r as number | boolean | null;
    },
  });
  Object.assign(fensterWirt.codeDatei, {
    ersetzen: async (rel: string, line: number, from: number, alt: string, neu: string): Promise<boolean> => (await fragenAnderes("datei-ersetzen", { rel, line, from, alt, neu })) === true,
    auswahl: async (): Promise<{ rel: string; lang: "asm" | "basic"; text: string; von: number; bis: number } | null> => {
      const r = await fragenAnderes("datei-auswahl");
      return r && typeof r === "object" ? (r as { rel: string; lang: "asm" | "basic"; text: string; von: number; bis: number }) : null;
    },
  });
  textHooks.zeile = (rel, line) => { void call("text_zeile", { von: tf.ich, rel, line }).catch(() => {}); };
  textHooks.umbenannt = (alt, neu) => { if (tf.fremd.includes(alt)) void call("text_umbenannt", { alt, neu }).catch(() => {}); };
  textHooks.geaendert = () => { setTimeout(spiegelTakt, 0); };
  textHooks.leeren = () => { void spiegelLeeren(); };
  await on("text:besitz", () => void besitzLesen());
  await on("text:oeffnen", (p) => {
    const x = p as { an: Gefaess; rel: string; line?: number | null; col?: number | null };
    if (x.an !== tf.ich) return;
    void (async () => {
      erzwungen.add(x.rel);
      if (tf.ich === HAUPT) await oeffneAusBaum(x.rel); else await openFile(x.rel);
      erzwungen.delete(x.rel);
      if (x.line !== undefined && x.line !== null) await jumpTo(x.rel, x.line, x.col ?? 0);
    })();
  });
  await on("text:paket", (p) => { const x = p as { an: Gefaess; rel: string; paket: Parameters<typeof reiterAufnehmen>[0] }; if (x.an === tf.ich) void aufnehmen(x.rel, x.paket); });
  await on("text:ergebnis", (p) => { const x = p as { an: Gefaess; rel: string; ok: boolean }; if (x.an === tf.ich) ergebnis(x.rel, x.ok); });
  await on("text:marken", (p) => { const x = p as { von: Gefaess; rel: string; breakpoints: number[]; bookmarks: number[] }; const m = { breakpoints: x.breakpoints ?? [], bookmarks: x.bookmarks ?? [] }; if ((x.von as string) === "kern") markenVonAussen(x.rel, m); else if (x.von !== tf.ich) fremdeMarkenSetzen(x.rel, m); });
  await on("text:zeile", (p) => { const x = p as { von: Gefaess; rel: string | null; line: number | null }; if (x.von !== tf.ich) setDebugZeile(x.rel, x.line, true); });
  await on("text:umbenannt", (p) => { const x = p as { alt: string; neu: string }; void import("./editor.svelte").then((m) => m.reiterUmbenennen(x.alt, x.neu)); });
  await on("text:abfrage", (p) => {
    const x = p as { an: Gefaess; id: number; was: string; daten?: unknown };
    if (x.an !== tf.ich) return;
    void beantworten(x.was, x.daten).then((daten) => call("text_antwort", { id: x.id, daten }), () => call("text_antwort", { id: x.id, daten: null })).catch(() => {});
  });
  await on("text:notfall", (p) => {
    const x = p as { an: Gefaess; eintraege: SpiegelEintrag[] };
    if (x.an !== tf.ich) return;
    void (async () => {
      const namen: string[] = [];
      for (const e of x.eintraege) { if (e.scratch) continue; await openFile(e.rel); if (textErsetzen(e.rel, e.text)) namen.push(baseOf(e.rel)); }
      if (namen.length) toast(t("code-notfall", { namen: namen.join(", ") }), true);
    })();
  });
  // Besitz melden, wenn sich die Reiter ändern; Marken folgen den Änderungen der Marken
  $effect.root(() => {
    $effect(() => { void ed.tabs.map((x) => x.rel).join("\n"); clearTimeout(meldeTimer); meldeTimer = setTimeout(() => void besitzMelden(), 120); });
    $effect(() => { void marksRev.n; setTimeout(marken, 60); });
  });
  try { const z = await call("text_zeile_lesen"); if (z && ich === CODE) setDebugZeile(z[0], z[1], true); } catch { /* weiter */ }
  try { const m = await call("text_marken_alle"); for (const [rel, v] of Object.entries(m)) if (!reiterDa(rel)) fremdeMarkenSetzen(rel, v); } catch { /* weiter */ }
  await besitzLesen();
  if (ich === CODE) spiegelStarten();
}

