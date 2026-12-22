// SPDX-License-Identifier: GPL-3.0-or-later
// Debuggen (E6): die Sitzung läuft im Kern (`dbgsitzung.rs`, Arbeits-Thread); hier stehen nur der Anzeigezustand, die Abfrage im Takt und die Befehle. Haltepunkte der Editoren werden mit der Sitzung abgeglichen,
// die Ausführungszeile erscheint im Editor.
import { call, type BasicStand, type BildGeo, type BildStrahl, type BildVic, type DebugKurz, type DebugSperre, type DebugState, type DebugVerlauf } from "./api";
import { alleHaltepunkte, dateiGeladen, haltepunktEntfernen, jumpTo, markersOf, setMarkers } from "./editor.svelte";
import { HAUPT, meinFenster } from "./fenster";
import { tf } from "./textfenster.svelte";
import { bau, buildRun, loadTargets } from "./bau.svelte";
import { t } from "./i18n.svelte";
import { fail, setMode, toast } from "./state.svelte";
import { isTurbo } from "./turbo.svelte";
import { nachSchritt, type Wert, wirkadresse, schreibtBefehl } from "./debugwerte";

export const dbg = $state({
  s: null as DebugState | null, starting: false, watches: [] as string[],
  /** Die Sitzung besteht aus festen Beispielwerten der geführten Tour: nichts geht an den Kern */ attrappe: false, /** Geführte Tour: Formular für den Rasterzeilen-Haltepunkt offen */ tourForm: false,
  frame: null as null | { seq: number; w: number; h: number; img: string; geo?: BildGeo | null; strahl?: BildStrahl | null; vic?: BildVic | null }, auto: true, slow: false, /** Zeitlupe: aktuelle Zeile mitlaufen lassen (dev#158) */ zeitPc: true, frameWanted: false,
  mem: "", fehler: "",
  /** CPU-Verlauf vom letzten Halt (nur VICE ab 3.10; Rückblick und Takte) */ verlauf: null as DebugVerlauf | null,
  chipInfo: [] as { id: string; name: string; start: number; len: number; regs: { name: string; addr: number; access: string; doc: string }[] }[], chipSel: [] as string[],
  /** Kurzzustand der Sitzung, solange ein anderes Fenster sie abfragt (Debugger-Fenster, E3c); sonst `null` */ fern: null as DebugKurz | null, /** Die Sitzung, die das andere Fenster abfragt, ist zu Ende gegangen (Maschine-Panel: „Beendet“) */ fernEnde: false,
});
/** Wer fragt die Sitzung ab? Immer genau ein Fenster: der Besitzer der Ansicht (Debugger-Fenster, sonst das Hauptfenster). Das Hauptfenster gibt die Abfrage ab, wenn das Debugger-Fenster übernimmt. */
export const dbgOwn = $state({ abfragt: true });

/** Chip-Fenster: Chips des Zielsystems laden und die gewählten Fenster dem Kern nennen (gelesen wird beim Anhalten) */
export async function chipsLaden(): Promise<void> {
  const ziel = bau.info?.target; if (!ziel) return;
  try { dbg.chipInfo = (await call("chips_info", { target: ziel })).chips; } catch { dbg.chipInfo = []; }
  dbg.chipSel = dbg.chipSel.filter((id) => dbg.chipInfo.some((c) => c.id === id));
}
export async function chipsWaehlen(ids: string[]): Promise<void> {
  dbg.chipSel = ids; if (!aktiv()) return;
  await cmd("chips", { wins: dbg.chipInfo.filter((c) => ids.includes(c.id)).map((c) => [c.start, c.len]) });
}
/** Quelltext-Ansicht (DESIGN.md §4, Konzept Debugger E1): angezeigte Datei mit Färbung, gewählte Zeile, Ansicht. Nichts davon wird gespeichert. */
export const dq = $state({
  rel: "", lines: [] as string[], farben: {} as Record<number, [number, number, string][]>, fehler: false,
  /** vom Anwender gewählte Zeile (sonst die Zeile des Halts) */ fokus: null as null | { file: string; line: number },
  ansicht: "code" as "code" | "codedis" | "bild" | "takte", /** Ansicht, zu der Esc aus „Bild“ und „Takte“ zurückführt */ vorher: "code" as "code" | "codedis", /** Strahl im Bild einzeichnen */ strahl: true, /** Bildpunkt unter dem Zeiger und der gewählte Bildpunkt (zugeschnittenes Bild) */ bildZeiger: null as null | { x: number; y: number }, bildWahl: null as null | { x: number; y: number }, namen: true, /** Speicher folgt dem nächsten Zugriff (Konzept Idee 8); eigene Adresse schaltet aus */ folgen: true, /** aufgelöster Zeiger-Zugriff am PC */ zeiger: null as { pc: number; addr: number } | null, /** Zugriffe der eigenen Schritte, neueste zuerst */ zugriffe: [] as { text: string; addr: number; schreibt: boolean }[], /** gewählte Ebene der Aufrufkette (0 = PC) */ ebene: 0, /** Wunsch an die Haltepunktliste, das Formular zu öffnen (Befehl „Haltepunkt auf Rasterzeile …“); die Ansicht nimmt ihn entgegen und setzt ihn zurück */ formWunsch: null as null | "raster", /** Wirkung selbst gegangener Schritte je Zeile (`Datei:Zeile`) */ werte: {} as Record<string, Wert>, unten: "speicher" as "speicher" | "stack" | "verlauf" | "variablen" | "bverlauf", /** BASIC: CPU und Chips trotz BASIC-Ebene zeigen */ basicMaschine: false, /** Variablen: Filtertext */ varFilter: "", /** Rückblick (nur lesen): an/aus und wie viele Befehle vor dem Halt gewählt sind (0 = der Halt selbst) */ rueck: { an: false, schritte: 0 }, /** Der Kern liest gerade einen größeren Verlauf (nach einem neuen Wunsch, bis die neuen Daten da sind) */ laedt: false, /** Takte: Taktzähler beim vorigen und beim letzten Halt (für „seit dem vorigen Halt“), „Takte an der Zeile“ im Quelltext, gewählte Routine der Tabelle */ takt: { vorher: null as number | null, jetzt: null as number | null }, takteZeilen: false, takteWahl: -1, /** vom Anwender gewählt; sonst klappt der Speicher in niedrigen Fenstern von selbst zu (Konzept Bild 10) */ speicherManuell: null as boolean | null,
});
let ladeNr = 0;
/** Quelltext einer Projektdatei und seine Färbung laden (für die Quelltext-Ansicht); die zuletzt gewünschte Datei gewinnt */
export async function quelleLaden(rel: string): Promise<void> {
  if (dq.rel === rel && (dq.lines.length || dq.fehler)) return;
  const nr = ++ladeNr;
  try {
    const f = await call("file_read", { rel }); const farben: Record<number, [number, number, string][]> = {};
    if (f.lang !== "plain") { try { for (const [i, tk] of await call("syntax_color", { text: f.text, lang: f.lang, rel })) farben[i] = tk; } catch { /* ohne Färbung */ } }
    if (nr !== ladeNr) return;
    dq.rel = rel; dq.lines = f.text.split(/\r\n|\n|\r/); dq.farben = farben; dq.fehler = false;
  } catch { if (nr === ladeNr) { dq.rel = rel; dq.lines = []; dq.farben = {}; dq.fehler = true; } }
}
export const aktiv = (): boolean => !!dbg.s?.active || !!dbg.fern?.active;
/** Kurztext der Sitzung für die Statuszeile und den Gelöst-Kasten; `null`: keine Sitzung */
export function kurzText(): string | null {
  const s = dbg.s;
  if (s?.active) return s.running ? t("dbgui-status-laeuft") : s.basic && "ebene" in s.basic && s.basic.pos && s.basic.ebene !== "maschine" && s.basic.ebene !== "direkt" ? t("status-debug-basic", { n: s.basic.pos.nr }) : s.regs ? t("status-debug-pc", { pc: s.regs.pc.toString(16).toUpperCase().padStart(4, "0") }) : t("dbgui-status-startet");
  const f = dbg.fern;
  if (!f?.active) return null;
  return f.running ? t("dbgui-status-laeuft") : f.basicNr != null ? t("status-debug-basic", { n: f.basicNr }) : f.pc != null ? t("status-debug-pc", { pc: f.pc.toString(16).toUpperCase().padStart(4, "0") }) : t("dbgui-status-startet");
}
/** Kurzer Zustand für das Maschine-Panel des Hauptfensters, solange das Debugger-Fenster die Sitzung abfragt: „Läuft“, „Angehalten bei $0AAE“, „Beendet“, sonst „Keine Sitzung“ */
export function fernText(): string {
  const f = dbg.fern;
  if (!f?.active) return t(dbg.fernEnde ? "machine-fern-beendet" : "machine-fern-keine");
  if (f.running) return t("dbgui-status-laeuft");
  if (f.basicNr != null) return t("machine-fern-basic", { n: f.basicNr });
  if (f.pc != null) return t("machine-fern-halt", { pc: f.pc.toString(16).toUpperCase().padStart(4, "0") });
  return f.starting ? t("dbgui-status-startet") : t("dbgui-status-angehalten");
}
/** Ein Punkt des Debuggers auf einer Quellzeile, den keine Marke eines Fensters stützt: die Datei ist dem Debugger unbekannt (nicht im Projekt, in keinem Fenster offen gewesen).
 *  Er gilt nur für diese Sitzung und kommt nicht wieder. Marken in bekannten Dateien (auch im anderen Fenster) bleiben, wie sie sind. */
export function nurSitzung(p: { kind: string; line?: { file: string; line: number } | null }): boolean {
  return p.kind === "exec" && !!p.line && !(alleHaltepunkte()[p.line.file] ?? []).includes(p.line.line);
}
/** BASIC-Sicht der Sitzung (`null`: keine, etwa Assembler-Projekt oder anderes Gerät) */
export const basic = (): BasicStand | null => { const b = dbg.s?.basic; return b && "ebene" in b && b.rom !== "unbekannt" ? b : null; };
/** Steht der Debugger im BASIC (Anweisungen statt Befehle)? Nur eigener Maschinencode (`SYS`, `#asm`) ist Maschinenebene. */
export const imBasic = (): boolean => { const b = basic(); return !!b && b.ebene !== "maschine"; };
/** Ebenen der BASIC-Aufrufkette: Haltestelle, dann die offenen `GOSUB` und `FOR` von innen nach außen */
export function basicKette(b: BasicStand): { art: "pc" | "gosub" | "for"; pos: BasicStand["pos"]; a: BasicStand["aufruf"][number] | null }[] {
  return [{ art: "pc", pos: b.pos, a: null }, ...b.aufruf.map((a) => ({ art: a.art, pos: a.pos, a }))];
}
export const basicZeilenschritt = (an: boolean) => dann("basic_schritt", { zeilen: an });
let ebeneVorher = ""; let ansichtVorMaschine: "code" | "codedis" | null = null;
/** Beim Wechsel zwischen BASIC und Maschinencode (`SYS`, `#asm`) die Disassembly zu- und wegschalten (nur, was die Oberfläche selbst zugeschaltet hat) */
function basicAnsicht(): void {
  const b = basic(); const e = b && !dbg.s?.running ? b.ebene : "";
  if (!e || e === ebeneVorher) return; ebeneVorher = e;
  if (e === "maschine" && dq.ansicht === "code") { ansichtVorMaschine = "code"; ansichtWaehlen("codedis"); }
  else if (e !== "maschine" && ansichtVorMaschine) { if (dq.ansicht === "codedis") ansichtWaehlen(ansichtVorMaschine); ansichtVorMaschine = null; }
}
/** Ergebnis der Versionssperre (Kern, `crates/vc-emu/src/versionen.rs`) für eine Funktion; ohne Sitzung `null` */
export const sperre = (funktion: string): DebugSperre | null => dbg.s?.sperren?.[funktion] ?? null;
/** Wie viele Einträge des CPU-Verlaufs braucht die Oberfläche beim Halt? `null` = keine. Die Takte-Ansicht braucht den ganzen Puffer (VICE hält bis zu 8192), der Rückblick 1024, sonst genügt der Taktzähler (1 Eintrag) für „seit dem vorigen Halt“. Bei unbekannter Version fragt nur eine geöffnete Ansicht, nie der Grundlauf. */
function verlaufWunsch(s: DebugState): number | null {
  const tk = s.sperren?.takte, rb = s.sperren?.rueckblick; if (!tk || !rb) return null;
  if (dq.ansicht === "takte" && !tk.gesperrt) return 8192;
  if (dq.rueck.an && !rb.gesperrt) return 1024;
  return !tk.gesperrt && !tk.hinweis ? 1 : null;
}
/** Neuer Verlauf: bei einem neuen Halt (anderer Taktzähler) rückt der Zähler vor, und der Rückblick beginnt wieder beim Halt */
function taktMerken(v: DebugVerlauf): void {
  if (!v.n || v.endTakt === undefined || v.endTakt === dq.takt.jetzt) return;
  dq.takt.vorher = dq.takt.jetzt; dq.takt.jetzt = v.endTakt; dq.rueck.schritte = 0;
}
let basicStart = false; let bildInit = false; let verlaufGesendet: number | null | undefined;
let timer: ReturnType<typeof setInterval> | null = null; let laeuft = false; let letzteZeile = "";
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** Befehle, die die Ansicht von selbst schickt: in den Beispielwerten der Tour bleiben sie ohne Meldung */
const STILL = new Set(["mem", "mem_addr", "chips", "framemode", "frame", "verlauf", "bps"]);
let speicherVorAttrappe: boolean | null = null;
/** Beispielwerte der geführten Tour anzeigen (kein Debugger, kein Emulator); [`attrappeAus`] räumt sie wieder ab */
export function attrappeAn(s: DebugState, frame: typeof dbg.frame, verlauf: DebugVerlauf | null): void {
  if (!dbg.attrappe) speicherVorAttrappe = dq.speicherManuell;
  if (dbg.attrappe && !!s.basic !== !!dbg.s?.basic) { dq.rel = ""; dq.lines = []; dq.fokus = null; }
  dbg.attrappe = true; dbg.s = s; dbg.frame = frame; dbg.verlauf = verlauf; dq.folgen = false; dq.ebene = 0;
}
export function attrappeAus(): void {
  if (!dbg.attrappe) return;
  dbg.attrappe = false; dbg.tourForm = false; aufraeumen(); dq.speicherManuell = speicherVorAttrappe; dq.folgen = true;
}
export async function cmd(kind: string, extra: Record<string, unknown> = {}, melden: (e: unknown) => void = fail): Promise<boolean> {
  if (dbg.attrappe) { if (!STILL.has(kind)) toast(t("tour-kein-debugger")); return false; }
  try { await call("debug_cmd", { kind, ...extra }); return true; } catch (e) { melden(e); return false; }
}

/** Build (falls nötig) und die Sitzung starten */
/** Grund, warum jetzt nicht debuggt werden kann (Turbo BASIC XL, Startziel ohne Debugger); `null`: es geht. Nie still ein anderes Ziel starten. */
export const debugGrund = (): string | null => isTurbo() ? t("turboui-debuggen-hinweis") : (bau.targets?.debugGrund ?? null);

/** Wartet, bis der eben gestartete Build sein Ergebnis hat (`bau.last` jünger als `vorher`): `true` bei Erfolg. Ein Build, der gar nicht startet, hat seine Meldung schon gezeigt; ein zu langer meldet sich, statt still nichts zu tun (Linux-Container, erster Start). */
async function buildAbwarten(vorher: number): Promise<boolean> {
  const t0 = Date.now();
  while (Date.now() - t0 < 300000) {
    const neu = !!bau.last && bau.last.at > vorher;
    if (!bau.running && neu) return !!bau.last?.ok;
    if (!bau.running && !neu && Date.now() - t0 > 3000) return false;   // es lief kein Build (abgebrochen oder abgelehnt): die Meldung steht schon da
    await wait(100);
  }
  toast(t("dbgui-build-zeit"), true); return false;
}

export async function debugStarten(): Promise<void> {
  await loadTargets();
  const grund = debugGrund(); if (grund) { toast(grund, true); return; }
  if (dbg.starting || aktiv()) { setMode("debug"); return; }
  if (bau.started) { toast(t("bar-grund-laeuft"), true); return; }   // Lauf-Gruppe (DESIGN.md 11.28): erst das laufende Programm beenden
  dbg.starting = true;
  try {
    const vorher = bau.last?.at ?? 0;
    await buildRun({ then: "none" });
    if (!(await buildAbwarten(vorher))) return;
    // Haltepunkte kommen aus dem Kern (die Marken beider Fenster), nicht aus diesem Fenster
    await call("debug_start", { watches: dbg.watches });
    letzteZeile = ""; dbg.frame = null;
    void chipsLaden().then(() => chipsWaehlen(dbg.chipSel));
    // Besitzt das Debugger-Fenster die Ansicht, zeigt sich die Sitzung dort und das Hauptfenster bleibt, wie es ist (N7)
    if (dbgOwn.abfragt) setMode("debug");
    toast(t("dbgui-startet")); beginnen();
  } catch (e) { fail(e); } finally { dbg.starting = false; }
}
/** „Diesen Test debuggen“: eine Sitzung mit der Falle des Tests, angehalten an ihrem Anfang (kein Build: der Kern bereitet den Test selbst vor) */
export async function debugTest(file: string, test: string): Promise<void> {
  if (dbg.starting) return; dbg.starting = true;
  try {
    await call("debug_start_test", { file, test });
    letzteZeile = ""; dbg.frame = null; void chipsLaden().then(() => chipsWaehlen(dbg.chipSel));
    if (dbgOwn.abfragt) setMode("debug");
    toast(t("dbgui-test-startet", { name: test })); beginnen();
  } catch (e) { fail(e); } finally { dbg.starting = false; }
}
export async function debugEnde(): Promise<void> {
  if (dbg.attrappe) { toast(t("tour-kein-debugger")); return; }
  try { await call("debug_stop"); } catch { /* schon weg */ }
  aufraeumen(); dbg.fern = null; toast(t("dbgui-beendet"));
}
// Zählt beim Aufräumen hoch: eine Abfrage, die noch zur beendeten Sitzung gehört, darf nichts mehr zurückschreiben (sonst stünde die Sitzung ohne Takt wieder als aktiv da)
let sitzungNr = 0;
function aufraeumen(): void { sitzungNr++; bildInit = false; verlaufGesendet = undefined; dbg.verlauf = null; dq.laedt = false; if (dq.rueck.an) { dq.speicherManuell = ablageVorher; ablageVorher = null; } dq.rueck.an = false; dq.rueck.schritte = 0; dq.takt.vorher = null; dq.takt.jetzt = null; dq.takteWahl = -1; if (dq.ansicht === "takte") dq.ansicht = dq.vorher; if (dq.unten === "verlauf") dq.unten = "speicher"; dq.bildZeiger = null; dq.bildWahl = null; if (dq.ansicht === "bild") dq.ansicht = dq.vorher; dq.werte = {}; dq.varFilter = ""; dq.basicMaschine = false; if (dq.unten === "variablen" || dq.unten === "bverlauf") dq.unten = "speicher"; ebeneVorher = ""; ansichtVorMaschine = null; basicStart = false; dq.zugriffe = []; dq.zeiger = null; dq.ebene = 0; dq.rel = ""; dq.lines = []; dq.farben = {}; dq.fokus = null; dq.fehler = false; if (timer) { clearInterval(timer); timer = null; } dbg.s = null; dbg.frame = null; letzteZeile = ""; }   // die Ausführungszeile im Editor löscht der Kern (`text:zeile`)
function beginnen(): void { if (!timer && dbgOwn.abfragt) timer = setInterval(() => void abfrage(), 150); }

export async function abfrage(): Promise<void> {
  if (laeuft || !dbgOwn.abfragt) return; laeuft = true;
  const nr = sitzungNr; const vorbei = () => nr !== sitzungNr;
  try {
    const s = await call("debug_state");
    if (vorbei()) return;
    if (!s.active) { aufraeumen(); return; }
    for (const m of s.meldungen ?? []) toast(m.text, !m.ok);
    dbg.s = s;
    if (s.ended) { aufraeumen(); toast(t("dbgui-beendet")); return; }
    // BASIC-Sitzung: die Ablage beginnt bei den Variablen
    if (!basicStart && basic()) { basicStart = true; dq.unten = "variablen"; }
    basicAnsicht();
    // Haltepunkte und Ausführungszeile im Editor führt der Kern (Marken, `text:zeile`); hier nur die gewählte Ebene der Aufrufkette zurücksetzen
    const z = !s.running && s.ort ? `${s.ort.file}:${s.ort.line}` : "";
    if (z !== letzteZeile) { letzteZeile = z; dq.ebene = 0; }
    // Bild: bei jedem Halt holen ist die Vorgabe (einmal je Sitzung dem Kern mitteilen), sonst nur auf Wunsch
    // CPU-Verlauf (Rückblick, Takte): dem Kern sagen, wie viel gebraucht wird, und neue Daten abholen (nur wenn sich etwas geändert hat)
    const wunsch = verlaufWunsch(s);
    if (wunsch !== verlaufGesendet) { verlaufGesendet = wunsch; dq.laedt = wunsch !== null && wunsch > 1; await cmd("verlauf", { n: wunsch }); if (vorbei()) return; }
    if (s.verlauf && s.verlauf.seq !== (dbg.verlauf?.seq ?? 0)) { const v = await call("debug_verlauf", { seq: dbg.verlauf?.seq ?? 0 }); if (vorbei()) return; if (v) { dbg.verlauf = v; dq.laedt = false; taktMerken(v); } }
    if (s.frame?.can && !bildInit) { bildInit = true; if (dbg.auto) await cmd("framemode", { auto: true, slow: dbg.slow, pc: dbg.zeitPc }); if (vorbei()) return; }
    if (s.frame?.can && s.frame.seq !== (dbg.frame?.seq ?? 0) && (dbg.frameWanted || dbg.auto || dbg.slow)) { dbg.frameWanted = false; const f = await call("debug_frame", { seq: dbg.frame?.seq ?? 0 }); if (f && !vorbei()) dbg.frame = f; }
  } catch { /* App schließt oder Sitzung weg */ } finally { laeuft = false; }
}

/** Befehle der Symbolleiste; danach sofort neu abfragen */
const dann = async (kind: string, extra: Record<string, unknown> = {}) => {
  const vor = kind === "over" || kind === "into" ? vorMerken() : null;
  if (await cmd(kind, extra)) { await wait(120); laeuft = false; await abfrage(); if (vor) werteErfassen(vor); }
};
interface Vor { regs: { pc: number; a: number; x: number; y: number; flags: number }; text: string; named: string; ziel: number | null; len: number; ort: { file: string; line: number } }
/** Zustand vor einem eigenen Schritt merken (Werte an der Zeile gibt es nur für Schritte, die die Oberfläche selbst gegangen ist) */
function vorMerken(): Vor | null {
  const s = dbg.s; if (!s?.regs || s.running || !s.ort) return null;
  const z = s.disasm?.find((d) => d.addr === s.regs!.pc); if (!z) return null;
  const { pc, a, x, y, flags } = s.regs; return { regs: { pc, a, x, y, flags }, text: z.text, named: z.named || z.text, ziel: dq.zeiger?.pc === pc ? dq.zeiger.addr : null, len: z.bytes.length, ort: s.ort };
}
function werteErfassen(vor: Vor): void {
  const s = dbg.s; if (!s?.regs || s.running || s.regs.pc === vor.regs.pc) return;
  const { pc, a, x, y, flags } = s.regs; const w = nachSchritt(vor.text, vor.regs, { pc, a, x, y, flags }, vor.len, { springt: t("dbgui-springt"), springtNicht: t("dbgui-springt-nicht") });
  const zw = wirkadresse(vor.text, vor.regs) ?? (vor.ziel !== null ? { addr: vor.ziel, schreibt: schreibtBefehl(vor.text) } : null);
  if (zw) dq.zugriffe = [{ text: vor.named, addr: zw.addr, schreibt: zw.schreibt }, ...dq.zugriffe].slice(0, 6);
  const k = `${vor.ort.file}:${vor.ort.line}`; if (w) dq.werte[k] = w; else delete dq.werte[k];
  werteSenden();
}
/** Schrittwerte gehören zur Sitzung, nicht zum Fenster: der Kern hält sie (`debug_werte`), jedes Fenster schreibt seine Schritte hinein und liest die der anderen (`debug:werte`) */
function werteSenden(): void { if (!dbg.attrappe) void call("debug_werte", { werte: { ...dq.werte }, zugriffe: dq.zugriffe.map((z) => ({ ...z })) }).catch(() => {}); }
/** Ereignis `debug:werte` und der erste Abruf eines Fensters: die gemeinsamen Werte übernehmen */
export function werteEreignis(p: { werte?: Record<string, Wert>; zugriffe?: { text: string; addr: number; schreibt: boolean }[] } | null | undefined): void {
  if (dbg.attrappe || !p) return;
  dq.werte = { ...(p.werte ?? {}) }; dq.zugriffe = [...(p.zugriffe ?? [])];
}
export async function werteLesen(): Promise<void> { try { werteEreignis(await call("debug_werte", {})); } catch { /* ohne Kern bleibt es leer */ } }
export const weiter = () => dann("cont");
export const pause = () => dann("pause");
export const ueber = () => dann("over");
export const hinein = () => dann("into");
export const raus = () => dann("out");
/** Bis zur Cursorzeile des Editors laufen */
export async function hierher(rel: string | null, line: number): Promise<void> { if (!aktiv()) { toast(t("err-debug-keine-sitzung"), true); return; } if (!rel) { toast(t("dbgui-hierher-hinweis"), true); return; } await dann("runto", { rel, line }); }
export async function speicherAnzeigen(text: string): Promise<void> { await dann("mem", { text }); }
/** Speicher, Beobachtungen und Chip-Fenster neu lesen (Ultimate bei laufendem Programm) */
export const neuLesen = (addr: number) => dann("mem_addr", { addr });
export async function punktHinzu(p: { pkind: string; start: string; end?: string; cond?: string; ignore?: number }, melden?: (e: unknown) => void): Promise<boolean> { const ok = await cmd("point", p, melden); if (ok) await wait(150); return ok; }
/** BASIC-Haltepunkt nach Zeilennummer (C64); hat die Zeile schon einen, bekommt er Bedingung und Zähler neu. Der Kern prüft Zeile und Bedingung. */
export async function basicHinzu(p: { line: string; cond?: string; ignore?: number }, melden?: (e: unknown) => void): Promise<boolean> { const ok = await cmd("basicpoint", p, melden); if (ok) await wait(150); return ok; }
/** Haltepunkt auf einer Rasterzeile (Zeile und Zyklus als Text; Zyklus darf leer sein). Der Kern prüft die Grenzen laut Rechner. */
export async function rasterHinzu(p: { line: string; cycle?: string; cond?: string; ignore?: number }, melden?: (e: unknown) => void): Promise<boolean> { const ok = await cmd("rasterpoint", p, melden); if (ok) await wait(150); return ok; }
/** Punkt der Liste löschen; steht er auf einer Quellzeile, geht auch die Marke im Editor weg (sonst käme er beim nächsten Start zurück) */
export async function punktWeg(id: number): Promise<void> {
  const p = dbg.s?.points?.find((q) => q.id === id);
  await dann("delpoint", { id });
  if ((p?.kind === "exec" || p?.kind === "basic") && p.line) {
    const { file, line } = p.line;
    haltepunktEntfernen(file, line);
    // die Datei kann dem anderen Fenster gehören: der Kern führt die Marke und sagt es dem Besitzer
    if (!dateiGeladen(file)) await call("text_marke", { rel: file, line, an: false }).catch(() => {});
  }
}
/** Beobachten: Liste ändern (auch ohne Sitzung, sie gilt beim nächsten Start) */
export async function beobachtenSetzen(liste: string[]): Promise<void> { dbg.watches = liste; if (aktiv()) await dann("watches", { list: liste }); }
export const bildHolen = () => { dbg.frameWanted = true; return cmd("frame"); };
export async function bildModus(auto: boolean, slow: boolean, pc: boolean = dbg.zeitPc): Promise<void> { dbg.auto = auto; dbg.slow = slow; dbg.zeitPc = pc; await cmd("framemode", { auto, slow, pc }); }
/** Stichprobe des Programmzählers der Zeitlupe, solange sie gilt (Maschine läuft, „Live (Zeitlupe)“ und „Aktuelle Zeile mitlaufen lassen“ an); sonst `null`. Kein Halt: nie als Ausführungszeile behandeln. */
export const zeitlupe = (): NonNullable<DebugState["zeitlupe"]> | null => { const s = dbg.s; return s?.running && dbg.slow && dbg.zeitPc ? s.zeitlupe ?? null : null; };
/** Grund, warum der Schalter „Aktuelle Zeile mitlaufen lassen“ gesperrt ist; `null`: er geht (auch bei ausgeschalteter Zeitlupe, dann wirkt er erst mit ihr) */
export const zeitPcGrund = (): string | null => { const s = dbg.s; if (!s) return t("dbgui-keine-sitzung"); if (basic()) return t("dbgui-zeit-pc-grund-basic"); return s.frame?.canPc ? null : t("dbgui-zeit-pc-grund-geraet"); };
export const bildQuelle = (index: number) => cmd("framesource", { index });
export const textSenden = (text: string) => cmd("text", { text });
export const momentErkennen = () => dann("snapdetect");
export const momentSichern = (o: { name: string; sprites: boolean; tiles: boolean; rom: boolean }) => dann("snapsave", o);
/** Haltepunkt an einer Zeile der Quelltext-Ansicht umschalten: erst ein Punkt des Debuggers, dann ein Haltepunkt des (geladenen) Editors, sonst ein neuer Punkt des Debuggers */
export async function zeileUmschalten(rel: string, line: number): Promise<void> {
  const s = dbg.s; const punkt = s?.points?.find((p) => (p.kind === "exec" || p.kind === "basic") && p.line?.file === rel && p.line.line === line);
  if (punkt) { await punktWeg(punkt.id); return; }
  if (dateiGeladen(rel)) { const m = markersOf(rel); setMarkers(rel, m.breakpoints.includes(line) ? m.breakpoints.filter((x) => x !== line) : [...m.breakpoints, line], m.bookmarks); return; }
  // die Datei gehört dem anderen Fenster (oder ist dort geöffnet gewesen): der Kern ändert die Marke und der Besitzer setzt sie im Editor; kennt der Kern die Datei nicht, bleibt ein Punkt der Sitzung
  const r = await call("text_marke", { rel, line }).catch(() => ({ ok: false }));
  if (r.ok) { await wait(120); laeuft = false; await abfrage(); return; }
  await dann("bpzeile", { rel, line });
}
/** Zur Quelltextzeile des Halts springen (wechselt in den Code-Bereich) */
export async function zumQuelltext(file: string, line: number): Promise<void> {
  // Debugger-Fenster: der Kern schickt den Sprung an den Besitzer der Datei und holt dessen Fenster nach vorn
  if (meinFenster() !== HAUPT) { await call("text_oeffnen", { von: "fenster-debugger", rel: file, line: line - 1 }).catch(fail); return; }
  // liegt die Datei im Code-Fenster, bleibt das Hauptfenster in seinem Bereich
  if (!tf.fremd.includes(file)) setMode("code");
  await jumpTo(file, line - 1);
}
export const hex = (v: number, n: number) => v.toString(16).toUpperCase().padStart(n, "0");


/** Ansicht „Bild“ (groß) öffnen und mit Esc oder demselben Befehl wieder verlassen */
export function bildAnsicht(an: boolean): void { ansichtWaehlen(an ? "bild" : dq.vorher); if (!an) dq.bildZeiger = null; }
/** Ansicht der Fläche wählen; „Code“ und „Code + Disassembly“ merken sich, wohin Esc aus „Bild“ und „Takte“ zurückführt */
export function ansichtWaehlen(a: "code" | "codedis" | "bild" | "takte"): void {
  if (a === "code" || a === "codedis") dq.vorher = a; else if (dq.ansicht === "code" || dq.ansicht === "codedis") dq.vorher = dq.ansicht;
  dq.ansicht = a;
}
/** Takte-Ansicht öffnen oder verlassen */
export const takteAnsicht = (an: boolean): void => { if (an && imBasic()) { toast(t("dbgui-basic-nur-maschine"), true); return; } ansichtWaehlen(an ? "takte" : dq.vorher); };
/** Rückblick ein- oder ausschalten (nur lesen: Register und Befehle von damals; Speicher und Bild bleiben die von jetzt). Der Verlauf liegt in der Ablage unter dem Quelltext. */
let ablageVorher: boolean | null = null;
export function rueckblick(an: boolean): void {
  if (an === dq.rueck.an) return;
  if (an && imBasic()) { toast(t("dbgui-basic-nur-maschine"), true); return; }
  dq.rueck.an = an; dq.rueck.schritte = 0;
  if (an) { ablageVorher = dq.speicherManuell; dq.unten = "verlauf"; dq.speicherManuell = true; }   // die Ablage geht auf; beim Schließen wird sie wieder so, wie sie war
  else { if (dq.unten === "verlauf") dq.unten = "speicher"; dq.speicherManuell = ablageVorher; ablageVorher = null; }
}
/** Im Rückblick um `d` Befehle weiter zurück (positiv) oder vor (negativ), begrenzt auf den geladenen Verlauf */
export function rueckSchritt(d: number): void { const n = dbg.verlauf?.eintraege?.length ?? 0; dq.rueck.schritte = Math.max(0, Math.min(n, dq.rueck.schritte + d)); }

// -- Debugger-Fenster (E3c): Übergabe der Ansicht und Wechsel des Abfragers ---------------------------------------------------------------------------------
/** Anzeigezustand der Debug-Ansicht, der beim Umzug ins Fenster und zurück mitreist (Bild, Verlauf und Quelltext holt das neue Fenster selbst) */
export interface DebugStand {
  ansicht: typeof dq.ansicht; vorher: typeof dq.vorher; strahl: boolean; namen: boolean; folgen: boolean; unten: typeof dq.unten; speicherManuell: boolean | null; takteZeilen: boolean; basicMaschine: boolean; varFilter: string;
  fokus: typeof dq.fokus; rueck: { an: boolean; schritte: number }; watches: string[]; chipSel: string[]; auto: boolean; slow: boolean; zeitPc?: boolean;
}
export function standGeben(): DebugStand {
  return { ansicht: dq.ansicht, vorher: dq.vorher, strahl: dq.strahl, namen: dq.namen, folgen: dq.folgen, unten: dq.unten, speicherManuell: dq.speicherManuell, takteZeilen: dq.takteZeilen, basicMaschine: dq.basicMaschine, varFilter: dq.varFilter,
    fokus: dq.fokus ? { ...dq.fokus } : null, rueck: { ...dq.rueck }, watches: [...dbg.watches], chipSel: [...dbg.chipSel], auto: dbg.auto, slow: dbg.slow, zeitPc: dbg.zeitPc };
}
export function standNehmen(x: Partial<DebugStand> | null | undefined): void {
  if (!x) return;
  if (x.ansicht) dq.ansicht = x.ansicht; if (x.vorher) dq.vorher = x.vorher; if (x.unten) dq.unten = x.unten;
  for (const k of ["strahl", "namen", "folgen", "takteZeilen", "basicMaschine"] as const) if (typeof x[k] === "boolean") dq[k] = x[k] as boolean;
  if (x.speicherManuell !== undefined) dq.speicherManuell = x.speicherManuell; if (typeof x.varFilter === "string") dq.varFilter = x.varFilter;
  if (x.fokus !== undefined) dq.fokus = x.fokus; if (x.rueck) dq.rueck = { an: !!x.rueck.an, schritte: x.rueck.schritte | 0 };
  if (Array.isArray(x.watches)) dbg.watches = [...x.watches]; if (Array.isArray(x.chipSel)) dbg.chipSel = [...x.chipSel];
  if (typeof x.auto === "boolean") dbg.auto = x.auto; if (typeof x.slow === "boolean") dbg.slow = x.slow; if (typeof x.zeitPc === "boolean") dbg.zeitPc = x.zeitPc;
}
/** Der Abfrager wechselt. `an`: dieses Fenster fragt ab (es holt Zustand, Bild und Verlauf neu, `seq: 0`); sonst hört es auf und zeigt nur noch den Kurzzustand */
export async function abfrageWechsel(an: boolean): Promise<void> {
  if (dbgOwn.abfragt === an) return;
  dbgOwn.abfragt = an; sitzungNr++;   // Antworten einer laufenden Abfrage gelten nicht mehr
  if (timer) { clearInterval(timer); timer = null; }
  bildInit = false; verlaufGesendet = undefined; dbg.verlauf = null; dbg.frame = null; dq.laedt = false; laeuft = false; letzteZeile = "";
  if (!an) {
    // Kurzzustand für Statuszeile und Gelöst-Kasten aus dem letzten Stand der eigenen Abfrage; danach hält ihn `debug:stand` nach
    dbg.fernEnde = false;
    const z = dbg.s; dbg.fern = z?.active ? { active: true, starting: !!z.starting, running: !!z.running, pc: z.regs?.pc ?? null, basicNr: z.basic && "ebene" in z.basic && z.basic.ebene !== "maschine" && z.basic.ebene !== "direkt" ? z.basic.pos?.nr ?? null : null, ort: z.ort ?? null } : null;
    dbg.s = null; return;
  }
  dbg.fern = null; dbg.fernEnde = false;
  await werteLesen();   // die Schrittwerte der Sitzung kommen aus dem Kern, nicht aus dem Fenster davor
  await abfrageStarten();
}
/** Erste Abfrage (Fenster geöffnet oder Abfrage übernommen): läuft eine Sitzung, beginnt der Takt, und die Chips der Sitzung werden geholt */
export async function abfrageStarten(): Promise<void> {
  await abfrage();
  if (dbg.s?.active) { beginnen(); void chipsLaden().then(() => chipsWaehlen(dbg.chipSel)); }
}
/** Kurzzustand vom Kern (`debug:stand`): ohne eigene Abfrage das, was Statuszeile und Gelöst-Kasten zeigen; mit eigener Abfrage der Anstoß, sie zu beginnen oder zu beenden */
export function standEreignis(k: DebugKurz): void {
  if (!dbgOwn.abfragt) { if (k.active) dbg.fernEnde = false; else if (dbg.fern?.active) dbg.fernEnde = true; dbg.fern = k.active ? k : null; return; }
  if (k.active && !dbg.s?.active) { beginnen(); void abfrage(); }
}
/** „Debuggen“ aus der Ansicht: im Hauptfenster startet es die Sitzung (Bauen, Start), im Debugger-Fenster bittet es das Hauptfenster darum, ohne es nach vorn zu holen */
export async function debugStartenAusAnsicht(): Promise<void> {
  if (meinFenster() === HAUPT) { await debugStarten(); return; }
  try { await call("fenster_an_haupt", { auftrag: { befehl: "debuggen", vorn: false } }); } catch (e) { fail(e); }
}
/** „Zum Quelltext“ aus dem Debugger-Fenster: die Stelle der Sitzung im Code zeigen, sonst nur den Code-Bereich des Hauptfensters */
export async function anQuelltext(): Promise<void> {
  const o = dbg.s?.ort;
  if (o) { await zumQuelltext(o.file, o.line); return; }
  try { await call("fenster_an_haupt", { auftrag: { befehl: "nav:code" } }); } catch (e) { fail(e); }
}
