// SPDX-License-Identifier: GPL-3.0-or-later
// Build und Starten (E1.3): Zustand des letzten Builds, Protokoll („Ausgabe“), Meldungen des Builds („Probleme“), Startziel. Der Kern führt den Build im Hintergrund aus und meldet Ereignisse.
import { call, on, type BuildDiag, type BuildDone, type BuildInfo, type RunTargets } from "./api";
import { dockAuto } from "./layout.svelte";
import { codeSpeichern } from "./textfenster.svelte";
import { baseOf, ed, projektReiter, erzeugteNeu, lspNeuAbgleichen, openFile, refreshCycles, saveAll } from "./editor.svelte";
import { fensterWirt } from "./fensterwirt";
import { dk, saveDisk } from "./disk.svelte";
import { tk, saveSong } from "./tracker.svelte";
import { bs, saveBildschirm } from "./bildschirm.svelte";
import { kc, saveKacheln } from "./kachel.svelte";
import { kt, saveKarten } from "./karten.svelte";
import { pal, savePalette } from "./palette.svelte";
import { sp, saveSprite } from "./sprite.svelte";
import { msgText, t } from "./i18n.svelte";
import { problemZeile } from "./problemtext";
import { fragen, waehlen } from "./rueckfrage.svelte";
import { fail, schreibschutzMelden, toast, ui } from "./state.svelte";
import { loadTurbo, showBanner } from "./turbo.svelte";

export interface LogLine { text: string; kind: "info" | "ok" | "warn" | "error"; file?: string; line?: number }
export const bau = $state({
  running: false, starting: false, started: false,
  kopie: null as null | { done: number; total: number },   // Kopieren der Startdiskette auf die SD-Karte (MEGA65, Ethernet)
  last: null as null | { ok: boolean; rel: string; at: number; info: BuildInfo | null; errors: number; warnings: number },
  info: null as BuildInfo | null,
  log: [] as LogLine[],
  problems: [] as BuildDiag[],
  targets: null as RunTargets | null,
  sel: null as null | { file: string; line: number; text: string; zeile?: string },   // gewähltes Problem (für „Springen“ und „Kopieren“); `zeile` ist die Textzeile für die Zwischenablage
});

const line = (text: string, kind: LogLine["kind"] = "info", at?: { file: string; line: number }): void => { bau.log.push({ text, kind, ...(at && at.line > 0 ? at : {}) }); if (bau.log.length > 2000) bau.log.splice(0, bau.log.length - 2000); };

/** Medien-Editoren mit ungespeicherten Änderungen: im Hauptfenster (Sprite, Zeichensatz, Tileset, Map, Bildschirm, Palette, Song, Disk) und in eigenen Fenstern (dev#116). Der Build liest sie von der Platte (dev#124). */
export async function medienUngespeichert(): Promise<string[]> {
  const name = (v: { rel?: string | null; title: string } | null | undefined, rest = ""): string[] => (v ? [(v.rel ? baseOf(v.rel) : v.title) + rest] : []);
  const haupt = [...name(sp.view?.dirty ? sp.view : null), ...name(kc.view?.dirty ? kc.view : null), ...name(kt.view?.dirty ? kt.view : null), ...name(bs.view?.dirty ? bs.view : null),
    ...name(pal.view?.dirty ? pal.view : null), ...name(tk.view?.dirty ? tk.view : null), ...(dk.view?.dirty ? [dk.view.path ? baseOf(dk.view.path) : dk.view.title] : [])];
  return [...haupt, ...(await fensterWirt.fremd()).map((f) => fensterWirt.name(f))];
}
/** Speichert alle Medien-Editoren wie „Alle speichern“; `false`, wenn eines ungespeichert bleibt (Fehler sind dann schon gezeigt) */
async function medienSpeichern(): Promise<boolean> {
  if (sp.view?.dirty) await saveSprite(); if (pal.view?.dirty) await savePalette(); if (kc.view?.dirty) await saveKacheln(); if (kt.view?.dirty) await saveKarten();
  if (bs.view?.dirty) await saveBildschirm(); if (tk.view?.dirty) await saveSong(); if (dk.view?.dirty) await saveDisk();
  for (const f of await fensterWirt.fremd()) if (!(await fensterWirt.speichern(f))) return false;
  return !(sp.view?.dirty || pal.view?.dirty || kc.view?.dirty || kt.view?.dirty || bs.view?.dirty || tk.view?.dirty || dk.view?.dirty);
}

/** Build; `aktiv`: die Quelle im aktiven Reiter, sonst die Hauptquelle; `then: "run"`: danach starten */
/** `file`: statt der aktiven Datei genau diese bauen (z. B. das Testprogramm eines Loaders) */
/** Pfad des aktiven Reiters, wenn er eine Datei des Projekts zeigt (nicht unbenannt, nicht Systembibliothek) */
const aktiveProjektdatei = (): string | null => { const tb = ed.tabs.find((x) => x.rel === ed.active); return tb && projektReiter(tb) ? tb.rel : null; };
export async function buildRun(opts: { aktiv?: boolean; then?: "none" | "run"; file?: string } = {}): Promise<void> {
  if (bau.running) { toast(t("err-bau-laeuft"), true); return; }
  const akt = aktiveProjektdatei();
  // Nach „Kopie anlegen …“: dieselbe Datei in der Kopie öffnen und den Build dort starten
  if (!(await schreibschutzMelden(async () => { if (akt) await openFile(akt); await buildRun(opts); }))) return;   // schreibgeschütztes Projekt (#59): Kopie anbieten, bevor der Build scheitert
  if (ui.project?.uebung) { if (ed.tabs.some((x) => x.dirty && !x.scratch)) toast(t("tour-uebung-unveraendert")); }   // Speichern ist gesperrt: gebaut wird, was auf der Platte liegt
  else {
    const medien = await medienUngespeichert();
    if (medien.length) {
      const w = await waehlen(t("bau-medien-titel"), `${t("bau-medien-text", { n: medien.length })}\n${medien.map((m) => `• ${m}`).join("\n")}`, t("bau-medien-speichern"), t("bau-medien-ohne"));
      if (w === "cancel") return;
      if (w === "ok" && !(await medienSpeichern())) return;   // Speichern gescheitert: nicht bauen, der Fehler steht schon da
    }
    await saveAll();
    if (!(await codeSpeichern()) || ed.tabs.some((x) => x.dirty && !x.scratch)) { toast(t("bau-erst-speichern"), true); return; }   // auch die Reiter im Code-Fenster (dev#116)
  }
  const active = opts.file ?? aktiveProjektdatei();
  try { await call("build_start", { active, onlyActive: !!opts.aktiv || !!opts.file, then: opts.then ?? "none" }); }
  catch (e) { fail(e); }
}

/** Das letzte Ergebnis starten (ohne neuen Build); gibt es keines: erst den Build */
export async function runLast(replace?: string): Promise<void> {
  if (!bau.info) { toast(t("err-nichts-zu-starten"), true); return; }
  bau.starting = true;
  try { await call("run_start", { replace }); } catch (e) { bau.starting = false; fail(e); }
}
export async function runStop(): Promise<void> {
  try { const was = await call("run_stop"); toast(t(was ? "run-beendet" : "run-nichts-laeuft")); bau.started = false; } catch (e) { fail(e); }
}
export async function loadTargets(rel?: string): Promise<void> { try { bau.targets = await call("run_targets", { rel }); } catch { /* ohne Projekt keine Ziele */ } }
export async function setTarget(id: string): Promise<void> { try { await call("run_target_set", { id }); await loadTargets(); } catch (e) { fail(e); } }
export function clearLog(): void { bau.log = []; }
export const logText = (): string => bau.log.map((l) => l.text).join("\n");

let listening = false;
export async function startBau(): Promise<void> {
  if (listening) return; listening = true;
  await on("build:started", (p) => {
    const ev = p as { rel: string };
    bau.running = true; bau.problems = []; line(t("bau-log-bauen", { rel: ev.rel })); dockAuto("output", true);
  });
  await on("build:done", (p) => {
    const ev = p as BuildDone; const r = ev.result; bau.running = false;
    // Turbo BASIC XL: fehlt nur die Diskette, ist das ein Hinweis (Banner „Bereitstellen“), kein Fehler des Programms
    if (ev.turbo) void loadTurbo();
    if (ev.turbo === "missing") { line(r.error ?? t("turboui-log-fehlt"), "warn"); line(t("turboui-log-fehlt"), "warn"); bau.starting = false; showBanner(); dockAuto("output"); return; }
    for (const st of r.log?.stages ?? []) { line(`▸ ${st.title}${st.status === "error" ? " ✗" : ""}`); for (const l of st.lines ?? []) line("   " + l, st.status === "error" ? "error" : "info"); }
    bau.problems = (r.diagnostics ?? []).filter((d) => d.code !== "W203");
    const lang = (r.diagnostics ?? []).filter((d) => d.code === "W203").length; if (lang > 0) line(t("bau-log-spruenge", { n: lang }));
    for (const d of bau.problems) line(`${d.file}:${d.line}: ${d.message}`, d.severity === "error" ? "error" : d.severity === "warning" ? "warn" : "info", { file: d.file, line: d.line });
    if (r.error) line(t("bau-log-fehler", { e: r.error }), "error");
    for (const d of [...(r.disk ? [r.disk] : []), ...(r.disks ?? [])]) line(t("bau-log-disk", { file: d.file, size: d.size, programs: d.programs.join(", ") }));
    if (r.disk_error) line(t("bau-log-disk-fehler", { e: r.disk_error }), "error");
    const errors = bau.problems.filter((d) => d.severity === "error").length + (r.error ? 1 : 0) + (r.ok ? 0 : r.diagnostics.length === 0 && !r.error ? 1 : 0);
    const warnings = bau.problems.filter((d) => d.severity === "warning").length;
    lspNeuAbgleichen();
    void erzeugteNeu();
    if (ev.ok) {
      line(t("bau-log-fertig", { size: r.size ?? 0, artifact: r.artifact ?? "" }), "ok");
      void call("build_info").then((i) => { void refreshCycles(); bau.info = i; bau.last = { ok: true, rel: ev.rel, at: Date.now(), info: i, errors, warnings }; void loadTargets(); }, fail);
    } else {
      bau.last = { ok: false, rel: ev.rel, at: Date.now(), info: bau.info, errors, warnings };
      toast(t("bau-fehlgeschlagen", { n: errors }), true);
      dockAuto("problems");
    }
  });
  if (typeof document !== "undefined") document.addEventListener("vc:turbo-bereitgestellt", (e) => { const d = (e as CustomEvent<{ disk: string; free: number }>).detail; line(t("turboui-log-bereitgestellt", { disk: d.disk, free: d.free }), "ok"); });
  await on("run:progress", (p) => { const ev = p as { done: number; total: number }; bau.kopie = ev.done >= ev.total ? null : ev; });
  await on("run:started", (p) => {
    const ev = p as { line: string; warnings?: string[] }; bau.kopie = null; bau.starting = false; bau.started = true; line(t("run-log-gestartet", { line: ev.line }), "ok"); dockAuto("output", true);
    // z. B. „die Diskette geht nicht mit“: auch sichtbar, wenn die Ausgabe zu ist
    for (const w of ev.warnings ?? []) line(w, "warn");
    if (ev.warnings?.[0]) toast(ev.warnings[0], true);
  });
  await on("run:failed", (p) => { bau.kopie = null; bau.starting = false; bau.started = false; const errs = (p as { errors: string[] }).errors; for (const e of errs) line(t("run-log-fehler", { e }), "error"); toast(t("run-fehlgeschlagen", { e: errs[0] ?? "" }), true); dockAuto("output"); });
  // MEGA65: auf der SD-Karte liegt eine abweichende Diskette gleichen Namens; ersetzt wird nur nach ausdrücklichem Ja
  await on("run:ersetzen", (p) => {
    const { name } = p as { name: string }; bau.kopie = null; bau.starting = false; line(t("run-ersetzen-log", { name }), "warn");
    void fragen(t("run-ersetzen-titel"), t("run-ersetzen-text", { name }), t("run-ersetzen-ok")).then((ja) => {
      if (ja) void runLast(name); else line(t("run-ersetzen-abgebrochen", { name }));
    });
  });
  await on("run:ended", (p) => {
    const code = (p as { code: number | null }).code; bau.starting = false; bau.started = false;
    line(code === 0 || code === null ? t("run-log-ende") : t("run-log-ende-code", { code }), code === 0 || code === null ? "info" : "warn");
    if (code !== 0 && code !== null) { toast(t("run-ende-code", { code }), true); dockAuto("output", true); }
  });
  await on("run:stopped", () => { bau.started = false; line(t("run-log-beendet")); });
}
export function resetBau(): void { bau.kopie = null; bau.running = false; bau.starting = false; bau.started = false; bau.last = null; bau.info = null; bau.log = []; bau.problems = []; bau.targets = null; }

/** Meldung des Baus als Zeile für die Zwischenablage (Schweregrad, Code, Text, Datei, Zeile wie in der Liste) */
export function bauDiagZeile(d: BuildDiag): string {
  return problemZeile({ sev: t(`diag-sev-${d.severity === "error" ? 1 : d.severity === "warning" ? 2 : 3}`), code: d.code, text: d.message, file: d.file, zeile: d.line > 0 ? t("problems-line", { line: d.line }) : "" });
}
/** Meldung des Sprachdienstes als Zeile für die Zwischenablage; `line` ist 0-basiert wie im Sprachdienst */
export function lspDiagZeile(rel: string, d: { line: number; severity: number; code: string; key: string; args?: Record<string, unknown>; message: string }): string {
  return problemZeile({ sev: t(`diag-sev-${d.severity}`), code: d.code, text: msgText(d.key, d.args, d.message), file: rel, zeile: t("problems-line", { line: d.line + 1 }) });
}
/** Alle Meldungen (Bauergebnis zuerst, dann die Dateien nach Name und Zeile) als Textzeilen, wie sie die Liste zeigt */
export function problemLines(lsp: Record<string, { line: number; severity: number; code: string; key: string; args?: Record<string, unknown>; message: string }[]>): string[] {
  const out: string[] = bau.problems.map(bauDiagZeile);
  for (const rel of Object.keys(lsp).sort((x, y) => x.localeCompare(y))) for (const d of [...(lsp[rel] ?? [])].sort((x, y) => x.line - y.line)) if (d.severity <= 3) out.push(lspDiagZeile(rel, d));
  return out;
}
