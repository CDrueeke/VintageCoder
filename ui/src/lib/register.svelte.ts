// SPDX-License-Identifier: GPL-3.0-or-later
// Register-Designer (Daten ▸ Register, Stufe 3): Anzeigezustand. Die Chipdaten und den Code liefert der Kern (`regs_info`, `regs_code`, `register.rs`);
// hier stehen Auswahl, die von dir bestimmten Bits je Register (`registerwerte.ts`), die Optionen der Ausgabe und der Weg in den Editor und zurück (`regs_read`).
// Der Zustand gilt für die laufende Sitzung; er wird nie als Datei im Projekt gespeichert. Nur die Wahl der Ausgabeeinstellungen bleibt über
// Programmstarts hinweg (Webview-Speicher wie die anderen Oberflächen-Einstellungen), ohne „Gesperrte Register erzeugen“ und ohne Registerwerte.
import { call, type RegChip, type RegCode, type RegDef, type RegFund, type RegInfo } from "./api";
import { ed, einfuegenInDatei, ersetzeInDatei, stateOf, textOf } from "./editor.svelte";
import { HAUPT, meinFenster } from "./fenster";
import { currentLang, t } from "./i18n.svelte";
import { fail, setSub, toast, ui } from "./state.svelte";
import { angezeigt, bitSetzen, byteSetzen, feldSetzen, inSchreibweise, LEER, type RegWert } from "./registerwerte";
import type { RegBit } from "./api";
import { sperrText } from "./system";
import { fensterWirt } from "./fensterwirt";

export type Art = "asm" | "basic";
export const VARIANTEN: Record<Art, string[]> = { asm: ["single", "constants", "table", "routine"], basic: ["single", "vars", "table", "routine", "asm"] };
/** Gelesener Zugriff eines Registers im Quelltext (letzter in der Auswahl) */
export interface Quelle { rel: string; fund: RegFund }

export const rg = $state({
  info: null as RegInfo | null, geladenFuer: "", geladenSprache: "", projekt: "", laden: false,
  /** Zielsystem des Designers (aus dem Projekt; bei mehreren Systemen wählbar) */ system: "",
  chip: "", reg: "", suche: "",
  /** bestimmte Bits je Register (`chip.reg` → Maske und Wert) und die Reihenfolge der ersten Änderung */ vals: {} as Record<string, RegWert>, order: [] as string[],
  art: "asm" as Art, variante: { asm: "single", basic: "single" } as Record<Art, string>, zahlen: { asm: "bin", basic: "dec" } as Record<Art, "dec" | "hex" | "bin">,
  kommentare: true, fremdeBits: true, namen: true, gesperrtErlauben: false, /** Atari: Schatten des Betriebssystems beschreiben */ schatten: true, /** MEGA65: VIC-IV vorher freischalten */ freischalten: true,
  /** aus dem Quelltext übernommene Zugriffe je Register */ quelle: {} as Record<string, Quelle>,
  code: null as RegCode | null, codeFehler: "", seq: 0,
  /** zuletzt aktive Quelldatei je Ausgabeart und die gewählte Zieldatei (null: die zuletzt aktive) */ zuletzt: { asm: null, basic: null } as Record<Art, string | null>, ziel: { asm: null, basic: null } as Record<Art, string | null>,
});

// ---- gemerkte Ausgabeeinstellungen --------------------------------------------------------------------------------------------------------
const SCHLUESSEL = "register-ausgabe";
type Gemerkt = "art" | "variante" | "zahlen" | "kommentare" | "namen" | "fremdeBits" | "schatten" | "freischalten";
function gespeichert(): Record<string, unknown> {
  try { const v: unknown = JSON.parse(localStorage.getItem(SCHLUESSEL) ?? "{}"); return v && typeof v === "object" ? (v as Record<string, unknown>) : {}; } catch { return {}; }
}
/** Eine vom Anwender gewählte Einstellung merken. Nur die gewählte: was die Übernahme aus dem Quelltext selbst umstellt, ändert die Vorliebe nicht. */
export function merkeAusgabe(k: Gemerkt): void {
  try { localStorage.setItem(SCHLUESSEL, JSON.stringify({ ...gespeichert(), [k]: rg[k] })); } catch { /* ohne Speicher weiter */ }
}
/** Gemerktes beim Start übernehmen; Unbekanntes (ältere oder fremde Werte) bleibt bei der Vorgabe */
function uebernehmeGemerktes(): void {
  const g = gespeichert();
  if (g.art === "asm" || g.art === "basic") rg.art = g.art;
  for (const a of ["asm", "basic"] as const) {
    const v = (g.variante as Record<string, unknown> | undefined)?.[a], z = (g.zahlen as Record<string, unknown> | undefined)?.[a];
    if (typeof v === "string" && VARIANTEN[a].includes(v)) rg.variante[a] = v;
    if (z === "dec" || z === "hex" || (z === "bin" && a === "asm")) rg.zahlen[a] = z;
  }
  for (const k of ["kommentare", "namen", "fremdeBits", "schatten", "freischalten"] as const) { const v = g[k]; if (typeof v === "boolean") rg[k] = v; }
}
uebernehmeGemerktes();

export const chipDef = (id = rg.chip): RegChip | undefined => rg.info?.chips.find((c) => c.id === id);
export const regDef = (label = rg.reg): RegDef | undefined => { const [c] = label.split("."); return chipDef(c)?.regs.find((r) => r.label === label); };
export const wertVon = (label: string): RegWert => rg.vals[label] ?? LEER;
export const anzahlGeaendert = (): number => rg.order.length;
export const geaendertIn = (chip: string): number => rg.order.filter((l) => l.startsWith(chip + ".")).length;

/** Zielsysteme des Projekts als Kennungen wie im Kern (`c64`, `atari8`, …); `systemName` liefert den Anzeigenamen */
export const systeme = (): string[] => ui.project?.systemIds ?? [];
export const systemName = (id: string): string => ui.project?.systems[systeme().indexOf(id)] ?? id;

/** Chipdaten für das Ziel laden (einmal je Ziel und Sprache); ohne Projekt oder Daten bleibt `info` leer */
export async function ladeRegister(): Promise<void> {
  const sys = systeme(); if (!sys.length) { rg.info = null; rg.geladenFuer = ""; return; }
  // anderes Projekt: der Designer beginnt von vorn
  if (rg.projekt !== (ui.project?.root ?? "")) { rg.projekt = ui.project?.root ?? ""; rg.vals = {}; rg.order = []; rg.reg = ""; rg.chip = ""; rg.code = null; rg.quelle = {}; rg.info = null; rg.geladenFuer = ""; rg.system = sys[0]!; }
  if (!sys.includes(rg.system)) rg.system = sys[0]!;
  if (rg.geladenFuer === rg.system && rg.geladenSprache === currentLang() && rg.info) return;
  rg.laden = true;
  try {
    const neu = await call("regs_info", { target: rg.system });
    // beim Wechsel des Ziels beginnt der Designer von vorn; sonst bleiben Auswahl und Werte
    if (rg.geladenFuer !== rg.system) { rg.vals = {}; rg.order = []; rg.reg = ""; rg.chip = ""; rg.code = null; rg.quelle = {}; }
    rg.info = neu; rg.geladenFuer = rg.system; rg.geladenSprache = currentLang();
    if (!chipDef() && neu.chips[0]) waehleChip(neu.chips[0].id);
    else if (rg.chip && !rg.reg) waehleReg(chipDef()!.regs[0]?.label ?? "");
  } catch (e) { fail(e); rg.info = null; } finally { rg.laden = false; }
}

/** Nach einem Sprachwechsel neu laden (Gruppen- und Registertexte kommen übersetzt vom Kern) */
export async function neuLaden(): Promise<void> { rg.geladenFuer = ""; rg.info = null; await ladeRegister(); }

export function waehleChip(id: string): void { rg.chip = id; rg.suche = ""; const c = chipDef(id); if (c && !c.regs.some((r) => r.label === rg.reg)) rg.reg = c.regs[0]?.label ?? ""; }
export function waehleReg(label: string): void { const c = label.split(".")[0]!; if (chipDef(c)) { rg.chip = c; rg.reg = label; } }

function setze(label: string, w: RegWert): void {
  if (w.mask === 0) { delete rg.vals[label]; rg.order = rg.order.filter((l) => l !== label); return; }
  rg.vals[label] = w; if (!rg.order.includes(label)) rg.order.push(label);
}
export function bitUmschalten(d: RegDef, bit: number, an: boolean): void { setze(d.label, bitSetzen(d, wertVon(d.label), bit, an)); }
export function feldSetzenIn(d: RegDef, b: Pick<RegBit, "lo" | "width">, v: number): void { setze(d.label, feldSetzen(d, wertVon(d.label), b, v)); }
export function byteSetzenIn(d: RegDef, v: number): void { setze(d.label, byteSetzen(v)); }
export function zuruecksetzen(label: string): void { setze(label, LEER); }
export function alleZuruecksetzen(): void { rg.vals = {}; rg.order = []; }
export const wertAngezeigt = (d: RegDef): number => angezeigt(d, wertVon(d.label));

/** Name eines Unterprogramms oder `#asm`-Blocks, der in der Zieldatei noch frei ist: `regs`, `regs2`, … */
async function freierName(rel: string | null): Promise<string> {
  const text = (rel ? textOf(rel) ?? (await fensterWirt.codeDatei.text(rel)) : "") ?? "";
  const belegt = (n: string) => new RegExp(`(^|\\n)\\s*(#asm\\s+${n}|\\d*\\s*@${n}\\s*:)(?![A-Za-z0-9_])`, "i").test(text);
  let n = 1; while (belegt(n === 1 ? "regs" : `regs${n}`)) n++;
  return n === 1 ? "regs" : `regs${n}`;
}

/** Werte eines Schreibvorgangs über ein ganzes Byte in mehreren Registern setzen (Wert über mehrere Register) */
export function teileSetzen(parts: { reg: string; bit: number; width: number; at: number }[], v: number): void {
  for (const p of parts) { const d = regDef(p.reg); if (d) feldSetzenIn(d, { lo: p.bit, width: p.width }, (v >> p.at) & ((1 << p.width) - 1)); }
}

/** Quelldatei und Auswahl, aus der Zugriffe gelesen werden (Zeilen ab 1); `text` ist der Text des Reiters, auch ungespeichert */
export interface Auswahl { rel: string; lang: Art; text: string; von: number; bis: number }

/** Zugriffe der Auswahl (sonst der Cursorzeile) der aktiven Quelldatei in den Designer holen (Befehl `register_uebernehmen`). Im Hauptfenster zählt dessen aktiver Quelltext-Reiter,
 *  gibt es keinen, der aktive Reiter des Code-Fensters (auch ungespeicherter Text). Im Code-Fenster selbst geht die Auswahl an das Hauptfenster, wo der Designer steht. */
export async function uebernehmen(): Promise<void> {
  const me = meinFenster();
  // Register-Fenster: Es hat keinen Editor, das Hauptfenster liefert die Auswahl (aktiver Reiter dort, sonst der des Code-Fensters)
  if (me === "fenster-register") {
    const { auswahl: a, system } = await fensterWirt.quellAuswahl();
    if (!a) { toast(system ? sperrText(system, "schreibgeschuetzt") : t("regview-lesen-keine-quelle"), true); return; }
    await uebernehmenAus(a); return;
  }
  const { auswahl: a, system } = await auswahlHier();
  if (me !== HAUPT) {
    // Code-Fenster: der Designer läuft im Hauptfenster (oder in seinem eigenen Fenster); die Auswahl geht dorthin
    if (!a) { toast(system ? sperrText(system, "schreibgeschuetzt") : t("regview-lesen-keine-quelle"), true); return; }
    try { await call("fenster_an_haupt", { auftrag: { registerLesen: a, vorn: true } }); } catch (e) { fail(e); }
    return;
  }
  const b = a ?? ((await fensterWirt.codeDatei.auswahl()) as Auswahl | null);
  if (!b) { toast(system ? sperrText(system, "schreibgeschuetzt") : t("regview-lesen-keine-quelle"), true); return; }
  await uebernehmenAus(b);
}
/** Auswahl im aktiven Reiter dieses Fensters (Zeilen ab 1); `system`: der aktive Reiter ist schreibgeschützt (Systembibliothek) */
function auswahlHier(): Promise<{ auswahl: Auswahl | null; system: string | null }> {
  const tb = ed.tabs.find((x) => x.rel === ed.active);
  const st = tb ? stateOf(tb.rel) : undefined;
  let a: Auswahl | null = null;
  if (tb && st && !tb.system && !tb.scratch && (tb.lang === "asm" || tb.lang === "basic")) {
    const sel = st.selection.main;
    a = { rel: tb.rel, lang: tb.lang, text: st.doc.toString(), von: st.doc.lineAt(sel.from).number, bis: st.doc.lineAt(sel.to).number };
  }
  return Promise.resolve({ auswahl: a, system: tb?.system ? tb.rel : null });
}
/** Für das Register-Fenster: die Auswahl, die „Aus Quelltext lesen“ nimmt. Aktiver Quelltext-Reiter dieses Fensters, sonst der aktive des Code-Fensters */
export async function quellAuswahl(): Promise<{ auswahl: Auswahl | null; system: string | null }> {
  const h = await auswahlHier();
  if (h.auswahl) return h;
  return { auswahl: (await fensterWirt.codeDatei.auswahl()) as Auswahl | null, system: h.system };
}
/** Zugriffe aus einer Quelldatei lesen, die im Hauptfenster oder im Code-Fenster liegt */
export async function uebernehmenAus(a: Auswahl): Promise<void> {
  if (await fensterWirt.umleiten("register", { registerLesen: a })) return;   // der Designer steht in seinem eigenen Fenster (E4)
  if (!systeme().length) { toast(t("regview-leer-titel"), true); return; }
  const { rel, lang, text, von, bis } = a;
  await ladeRegister();
  let gelesen;
  try { gelesen = await call("regs_read", { target: rg.system, lang, text }); } catch (e) { fail(e); return; }
  const funde = gelesen.found.filter((f) => f.bis >= von && f.von <= bis);
  if (!funde.length) {
    const u = gelesen.unklar.find((x) => x.line >= von && x.line <= bis);
    toast(u ? t("regview-lesen-berechnet", { reg: u.label, zeile: u.line }) : t("regview-lesen-nichts"), true); return;
  }
  rg.vals = {}; rg.order = []; rg.quelle = {};
  for (const f of funde) {
    const alt = rg.vals[f.label] ?? LEER;
    setze(f.label, { mask: alt.mask | f.mask, value: (alt.value & ~f.mask) | f.value });
    // ersetzen lässt sich nur, was als einziger Zugriff des Registers in der Auswahl steht
    rg.quelle[f.label] = { rel, fund: funde.filter((x) => x.label === f.label).length > 1 ? { ...f, stelle: null } : f };
  }
  rg.art = lang; rg.ziel[lang] = rel;
  if (funde.some((f) => f.schatten)) rg.schatten = true;
  waehleReg(funde[0]!.label);
  setSub("daten", "register");
  toast(t("regview-lesen-uebernommen", { n: rg.order.length }));
}

/** Text in einer Quelldatei ersetzen (Zeile ab 1): im Reiter dieses Fensters, sonst über das andere Fenster; im Register-Fenster über das Hauptfenster */
export async function ersetzenIn(rel: string, line: number, from: number, alt: string, neu: string): Promise<boolean> {
  return ed.tabs.some((x) => x.rel === rel) ? ersetzeInDatei(rel, line, from, alt, neu) : await fensterWirt.codeDatei.ersetzen(rel, line, from, alt, neu);
}
/** Text vor die Schreibmarke einer Quelldatei setzen; liefert die Zeile ab 1 (`null`: Datei nicht geladen) */
export async function einfuegenZeile(rel: string, text: string): Promise<number | null> {
  let zeile = einfuegenInDatei(rel, text);
  if (zeile === null && !ed.tabs.some((x) => x.rel === rel)) { const r = await fensterWirt.codeDatei.einfuegen(rel, text, "cursor"); zeile = typeof r === "number" ? r : null; }
  return zeile;
}

/** Den gewählten Wert an die Stelle im Quelltext schreiben, aus der er gelesen wurde */
export async function ersetzeQuelle(label: string): Promise<void> {
  const q = rg.quelle[label]; const s = q?.fund.stelle; const d = regDef(label);
  if (!q || !s || !d || wertVon(label).mask === 0) return;
  const neu = inSchreibweise(s.text, angezeigt(d, wertVon(label)));
  // liegt die Datei im Code-Fenster, ersetzt dieses die Stelle in seinem (auch ungespeicherten) Text
  const ok = await ersetzenIn(q.rel, s.line, s.from, s.text, neu);
  if (!ok) { toast(t("regview-ersetzen-geaendert"), true); return; }
  rg.quelle[label] = { rel: q.rel, fund: { ...q.fund, value: angezeigt(d, wertVon(label)), stelle: { ...s, to: s.from + neu.length, text: neu } } };
  toast(t("regview-ersetzt", { datei: q.rel.split("/").pop() ?? q.rel, zeile: s.line }));
}

/** Dateiendungen und Sprache der Quelldateien, in die sich die Ausgabeart einfügen lässt */
export const passt = (lang: string, art: Art): boolean => (art === "asm" ? lang === "asm" : lang === "basic");
export function zielDateien(art: Art = rg.art): { rel: string; name: string }[] {
  // auch die Dateien im Code-Fenster (E3a-Lücke): sie lassen sich als Ziel wählen, „Einfügen“ schreibt über das andere Fenster
  const rels = [...ed.tabs.filter((x) => !x.scratch && !x.system && passt(x.lang, art)).map((x) => x.rel), ...fensterWirt.codeDatei.liste(art)];
  return rels.map((rel) => ({ rel, name: rel.split("/").pop() ?? rel }));
}
/** Merkt die zuletzt aktive Quelldatei (die Ansicht ruft das bei jedem Wechsel des aktiven Reiters) */
export function merkeAktive(): void {
  const tb = ed.tabs.find((x) => x.rel === ed.active); if (!tb || tb.scratch || tb.system) return;
  for (const a of ["asm", "basic"] as const) if (passt(tb.lang, a)) rg.zuletzt[a] = tb.rel;
}
/** Register-Fenster: der aktive Quelltext-Reiter des Hauptfensters kommt mit dem Kontext (das Fenster hat keine Reiter) */
export function merkeAktiveVon(a: { rel: string; lang: string } | null | undefined): void { if (a) for (const k of ["asm", "basic"] as const) if (passt(a.lang, k)) rg.zuletzt[k] = a.rel; }
/** Zieldatei der Ausgabeart: gewählte, sonst zuletzt aktive, sonst die einzige passende offene */
export function zielDatei(art: Art = rg.art): string | null {
  const offen = zielDateien(art).map((x) => x.rel);
  for (const k of [rg.ziel[art], rg.zuletzt[art]]) if (k && offen.includes(k)) return k;
  return offen.length === 1 ? offen[0]! : offen[0] ?? null;
}

/** BASIC mit Zeilennummern? Dann beginnt der Block hinter der höchsten Nummer der Datei (auch bei einer Datei im Code-Fenster, mit deren ungespeichertem Text) */
async function zeilenNummern(rel: string | null): Promise<[number, number] | null> {
  if (!rel) return null;
  const text = textOf(rel) ?? (await fensterWirt.codeDatei.text(rel)); if (text === null) return null;
  const nummern = [...text.matchAll(/^\s*(\d+)\s/gm)].map((m) => Number(m[1]));
  if (!nummern.length) return null;
  return [Math.min(63990, Math.ceil((Math.max(...nummern) + 1) / 10) * 10), 10];
}

/** Code für alle geänderten Register neu erzeugen (der letzte Aufruf gewinnt) */
export async function erzeuge(): Promise<void> {
  const my = ++rg.seq;
  if (!rg.order.length || !rg.info) { rg.code = null; rg.codeFehler = ""; return; }
  const art = rg.art;
  try {
    const r = await call("regs_code", {
      target: rg.system, art, variant: rg.variante[art], numbers: rg.zahlen[art], names: rg.namen, comments: rg.kommentare, keepOthers: rg.fremdeBits, allowLocked: rg.gesperrtErlauben, shadow: rg.schatten, unlock: rg.freischalten, label: await freierName(zielDatei(art)),
      lineNumbers: art === "basic" ? await zeilenNummern(zielDatei("basic")) : null, writes: rg.order.map((l) => ({ label: l, mask: rg.vals[l]!.mask, value: rg.vals[l]!.value })),
    });
    if (my === rg.seq) { rg.code = r; rg.codeFehler = ""; }
  } catch (e) { if (my === rg.seq) { rg.code = null; rg.codeFehler = e instanceof Error ? e.message : String(e); fail(e); } }
}

export async function kopieren(): Promise<void> {
  await erzeuge();
  if (!rg.code || rg.code.empty) { toast(t("regview-nichts-zu-kopieren"), true); return; }
  try { await navigator.clipboard.writeText(rg.code.text); toast(t("regview-kopiert")); } catch { toast(t("regview-kopieren-fehlt"), true); }
}

/** Grund, warum „Einfügen“ gerade nicht geht (null: geht) */
export function einfuegenGrund(): string | null {
  if (!rg.order.length) return t("regview-grund-nichts-geaendert");
  if (!rg.code || rg.code.empty) return rg.code?.locked.length ? t("regview-grund-gesperrt") : t("regview-grund-kein-code");
  if (!zielDatei()) return t(rg.art === "asm" ? "regview-grund-keine-asm" : "regview-grund-keine-bas");
  return null;
}

/** An der Schreibmarke der Zieldatei einfügen (ein Rückgängig-Schritt im Editor); die Datei wird nicht gespeichert */
export async function einfuegen(): Promise<void> {
  await erzeuge();
  const grund = einfuegenGrund(); if (grund) { toast(grund, true); return; }
  const rel = zielDatei()!; const text = rg.code!.text;
  const zeile = await einfuegenZeile(rel, text);
  if (zeile === null) { toast(t("regview-einfuegen-fehlt", { datei: rel }), true); return; }
  toast(t("regview-eingefuegt", { datei: rel.split("/").pop() ?? rel, zeile }));
}
