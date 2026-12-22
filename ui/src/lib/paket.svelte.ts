// SPDX-License-Identifier: GPL-3.0-or-later
// Export und Import als VintageCoder-Paket (.vcpack): Zustand der beiden Dialoge. Prüfen, Packen und Entpacken macht der Kern (`vc_ide::pack`).
import { call, CoreError, type PaketAngaben, type PaketOptionen, type PaketPlan } from "./api";
import { codeSpeichern } from "./textfenster.svelte";
import { confirmLeave, ed, jumpTo, saveAll } from "./editor.svelte";
import { errorText, t } from "./i18n.svelte";
import { flushSession } from "./sitzung.svelte";
import { fail, openProject, toast, ui } from "./state.svelte";

export type Vorgabe = "weitergabe" | "fehlerbericht" | "archiv";
/** Voreinstellungen: Build-Ergebnisse, Disketten, reproduzierbar; ROMs sind überall an */
export const VORGABEN: Record<Vorgabe, { build: boolean; disks: boolean; reproducible: boolean }> = {
  weitergabe: { build: false, disks: false, reproducible: false },
  fehlerbericht: { build: true, disks: false, reproducible: false },
  archiv: { build: true, disks: true, reproducible: true },
};
const leer = (): PaketOptionen => ({ build: false, disks: false, roms: true, description: "", license: "", report: "", reproducible: false });

export const exp = $state({ open: false, vorgabe: "weitergabe" as Vorgabe, o: leer(), plan: null as PaketPlan | null, accepted: false, busy: false, error: "" });
export const imp = $state({ open: false, path: "", info: null as PaketAngaben | null, dir: "", dirPretty: "", name: "", problem: null as string | null, busy: false, error: "" });

const meldung = (e: unknown): string => (e instanceof CoreError ? errorText(e.code, e.args) : String(e));
/** Nur die Antwort zur jüngsten Eingabe zählt */
let lauf = 0, zielLauf = 0;

/** Was ins Paket kommt; der Bericht gehört nur zum Fehlerbericht */
const auftrag = (): PaketOptionen => ({ ...exp.o, report: exp.vorgabe === "fehlerbericht" ? exp.o.report : "" });

async function planen(): Promise<void> {
  const n = ++lauf;
  try { const p = await call("paket_plan", auftrag()); if (n === lauf) { exp.plan = p; exp.error = ""; } }
  catch (e) { if (n === lauf) { exp.plan = null; exp.error = meldung(e); } }
}
export async function openExportPaket(): Promise<void> {
  if (!ui.project) { toast(t("paketui-erst-projekt"), true); return; }
  try {
    await saveAll();
    if (!(await codeSpeichern()) || ed.tabs.some((x) => x.dirty && !x.scratch)) { toast(t("paketui-erst-speichern"), true); return; }   // Speichern abgebrochen oder fehlgeschlagen
    Object.assign(exp, { vorgabe: "weitergabe", o: leer(), plan: null, accepted: false, busy: false, error: "" });
    await planen();
    exp.o.description = exp.plan?.description ?? "";
    exp.open = true;
  } catch (e) { fail(e); }
}
export function setVorgabe(v: Vorgabe): void { exp.vorgabe = v; Object.assign(exp.o, VORGABEN[v]); exp.accepted = false; void planen(); }
export function setUmfang(k: "build" | "disks" | "roms", an: boolean): void { exp.o[k] = an; exp.accepted = false; void planen(); }
export const fehlerZahl = (): number => exp.plan?.findings.filter((f) => f.error).length ?? 0;
export const warnZahl = (): number => (exp.plan?.findings.length ?? 0) - fehlerZahl();
export const speicherbar = (): boolean => !!exp.plan && !exp.busy && fehlerZahl() === 0 && (warnZahl() === 0 || exp.accepted);
export async function zeigeBefund(file: string, line: number): Promise<void> { exp.open = false; ui.mode = "code"; ui.extra = null; await jumpTo(file, Math.max(1, line), 0); }
export async function speichern(): Promise<void> {
  if (!speicherbar()) return;
  exp.busy = true; exp.error = "";
  try {
    const r = await call("paket_speichern", { ...auftrag(), accepted: exp.accepted });
    if (r) {
      exp.open = false; toast(t("paketui-gespeichert", { path: r.path, n: r.files }));
      if (r.turboDisk) toast(t("rechtlich-turbo-export-nachher"), true);
    }
  } catch (e) { exp.error = meldung(e); }
  finally { exp.busy = false; }
}

/** Paket prüfen und den Inhalt zeigen; ohne Pfad zuerst die Dateiauswahl */
export async function openImportPaket(path?: string): Promise<void> {
  try {
    const p = path ?? (await call("paket_pick"));
    if (!p) return;
    const info = await call("paket_pruefen", { path: p });
    Object.assign(imp, { open: true, path: p, info, dir: info.dir, dirPretty: info.dirPretty, name: info.suggested, problem: null, busy: false, error: "" });
    await zielPruefen();
  } catch (e) { fail(e); }
}
async function zielPruefen(): Promise<void> {
  const n = ++zielLauf;
  try { const p = await call("paket_ziel", { dir: imp.dir, name: imp.name }); if (n === zielLauf) imp.problem = p; } catch (e) { if (n === zielLauf) imp.problem = meldung(e); }
}
export function setName(name: string): void { imp.name = name; imp.error = ""; void zielPruefen(); }
export async function ordnerWaehlen(): Promise<void> {
  try { const p = await call("dir_pick", { start: imp.dir }); if (p) { imp.dir = p; imp.dirPretty = p; imp.error = ""; await zielPruefen(); } } catch (e) { fail(e); }
}
export async function entpacken(): Promise<void> {
  if (imp.problem || imp.busy) return;
  imp.busy = true; imp.error = "";
  try {
    if (!(await confirmLeave())) return;
    await flushSession();
    const r = await call("paket_entpacken", { dir: imp.dir, name: imp.name });
    imp.open = false;
    await openProject(r.root);
    toast(t("paketui-entpackt", { path: r.root }));
  } catch (e) { imp.error = meldung(e); }
  finally { imp.busy = false; }
}
export function importGeschlossen(): void { imp.info = null; void call("paket_schliessen").catch(() => {}); }
