// SPDX-License-Identifier: GPL-3.0-or-later
// Zusatzfenster, Seite des Hauptfensters (dev#116): herauslösen, zurückholen, den Zustand mit dem Kern abgleichen. Herauslösen ist ein Umzug in
// zwei Schritten: das Hauptfenster gibt die Ansicht erst ab, wenn das neue Fenster „bereit“ meldet; scheitert etwas, bleibt alles, wo es war.
// Medien-Editoren: Das Dokument bleibt im Kern, nur sein Besitzer wechselt (`editoren.ts`).
import { call, on, type AnsichtArt, type DebugKurz, type EditorArt, type FensterArt, type HauptAuftrag, type HauptFrage } from "./api";
import { t } from "./i18n.svelte";
import { hilfeLaden, hilfeStand, hilfeStandSetzen, hilfeWirt } from "./hilfe.svelte";
import { fremdeSprache, reiterSprache } from "./hilfe-haupt";
import { fail, setMode, setSub, toast, ui } from "./state.svelte";
import { cfg } from "./settings.svelte";
import { anschluss } from "./editoren";
import { quelltext } from "./export.svelte";
import { fensterWirt, istAnsicht, loesbar, LOESBAR, type Fremd, type Ziel } from "./fensterwirt";
import { ansichtAnschluss } from "./ansichten";
import { sp } from "./sprite.svelte";
import { pal } from "./palette.svelte";
import { kc } from "./kachel.svelte";
import { kt } from "./karten.svelte";
import { bs } from "./bildschirm.svelte";
import { tk } from "./tracker.svelte";
import { dk } from "./disk.svelte";
import { aktivenUmziehen, codeUngespeichert, fragenAnderes, tf } from "./textfenster.svelte";
import { ed } from "./editor.svelte";
import { abfrageWechsel, standEreignis, standGeben, standNehmen, werteEreignis } from "./debug.svelte";

/** `offen`: Arten, deren Ansicht in einem eigenen Fenster steht (vom neuen Fenster bestätigt); `unterwegs`: der Umzug läuft */
export const zf = $state({ offen: [] as FensterArt[], unterwegs: [] as FensterArt[] });
export const geloest = (art: FensterArt): boolean => zf.offen.includes(art);
const woanders = (art: FensterArt): boolean => zf.offen.includes(art) || zf.unterwegs.includes(art);
/** nacheinander: Sprite und Zeichensatz teilen sich einen Speicher, zwei Rückkehrer zugleich würden sich überschreiben */
let aufnahme: Promise<unknown> = Promise.resolve();
/** Anzeigename je Art (Statuszeile, Menü) */
export const fensterName = (art: FensterArt): string => t(`fenster-titel-${art}`);

/** Art der Ansicht, die das Hauptfenster gerade zeigt (ob herausgelöst oder nicht); `null`: keine, die sich lösen lässt */
export function ansichtArt(): FensterArt | null {
  if (ui.extra === "help") return "hilfe";
  if (ui.extra !== null) return null;
  if (ui.mode === "debug") return "debugger";   // die Debug-Ansicht als Ganzes (E3c)
  if (ui.mode === "daten" && istAnsicht(ui.sub.daten)) return ui.sub.daten as AnsichtArt;   // Hex, Speicher, Register (E4)
  const a = ui.mode === "grafik" ? (ui.sub.grafik as EditorArt) : ui.mode === "musik" ? "tracker" : ui.mode === "daten" && ui.sub.daten === "disk" ? "disk" : undefined;
  return loesbar(a) ? a : null;
}
function zeigen(art: EditorArt): void { const a = anschluss(art); if (!a) return; if (a.sub) setSub(a.mode, a.sub); else setMode(a.mode); }

/** Lage, die die Zusatzfenster brauchen */
/** Der aktive Quelltext-Reiter des Hauptfensters (für die Zieldatei des Register-Designers im eigenen Fenster) */
const aktiverQuelltext = (): { rel: string; lang: "asm" | "basic" } | null => { const tb = ed.tabs.find((x) => x.rel === ed.active); return tb && !tb.scratch && !tb.system && (tb.lang === "asm" || tb.lang === "basic") ? { rel: tb.rel, lang: tb.lang } : null; };
/** Das Hauptfenster hatte schon einmal ein Projekt: nur dann ist „kein Projekt“ ein echtes Schließen (`projektEnde`), nicht die Meldung eines frisch geladenen zweiten Fensters */
let projektWar = false;
export const fensterKontext = () => ({ projektEnde: (projektWar ||= !!ui.project) && !ui.project, target: hilfeWirt.ziel(), lang: reiterSprache(), project: !!ui.project, editorsOff: [...ui.editorsOff], projekt: ui.project, quelltext: { asm: quelltext.reiter("asm"), basic: quelltext.reiter("basic") }, aktiv: aktiverQuelltext() });
export function kontextMelden(): void { void call("fenster_kontext", { kontext: fensterKontext() }).catch(() => {}); }

/** `zeiger`: herausgezogen, das neue Fenster erscheint unter dem Zeiger. `datei`: nur beim Wiederöffnen (die Ansicht ist im Hauptfenster leer) */
export async function herausloesen(art: FensterArt, zeiger = false, datei?: { rel?: string; path?: string }): Promise<void> {
  if (woanders(art)) { await fensterZeigen(art); return; }
  let stand: unknown = null;
  zf.unterwegs.push(art);
  try {
    if (art === "hilfe") stand = hilfeStand();
    else {
      if (art === "code") { zf.unterwegs = zf.unterwegs.filter((x) => x !== art); return; }   // das Code-Fenster öffnet über den Umzug eines Reiters
      if (art === "debugger") stand = { debug: standGeben() };   // die Sitzung bleibt im Kern; mit dem Anzeigezustand zieht die Ansicht um
      else if (istAnsicht(art)) {
        // Daten-Ansichten haben kein Dokument: der Anzeigezustand reist mit; eine Datei (Hex) aus dem Wiederöffnen oder dem Baum geht vor
        stand = ansichtAnschluss(art).geben() ?? {};
        if (datei?.rel && art === "hex") stand = { hex: { projekt: ui.project?.root ?? "", rel: datei.rel, page: 0, width: 16, sel: null, query: "" } };
      } else {
      const a = anschluss(art); if (!a) return;
      await aufnahme;   // eben zurückgeholt: erst die Übernahme abschließen, sonst bliebe das neue Fenster leer
      while (a.unterwegs()) await new Promise((r) => setTimeout(r, 20));   // laufende Absichten erst abschließen
      const o = a.offen();
      // im Editor „Sprites“ kann ein Zeichensatz stehen (gemeinsamer Speicher): der gehört nicht in dieses Fenster
      const passt = !!o && (art === "sprites" ? !/\.vcchar$/i.test(o.rel ?? "") : art === "zeichensatz" ? /\.vcchar$/i.test(o.rel ?? "") : true);
      stand = datei ?? (passt ? { docId: a.docId(), rel: o.rel, ansicht: a.ansicht() } : {});
      }
    }
    kontextMelden(); await call("fenster_oeffnen", { art, stand, zeiger });
    // ein schon bestätigtes Fenster steht in `offen`; bis dahin bleibt die Art „unterwegs“
    if (geloest(art)) zf.unterwegs = zf.unterwegs.filter((x) => x !== art);
  } catch (e) { zf.unterwegs = zf.unterwegs.filter((x) => x !== art); fail(e); }
}
export async function zurueckholen(art: FensterArt): Promise<void> { zf.unterwegs = zf.unterwegs.filter((x) => x !== art); try { await call("fenster_zurueck", { art, zeigen: true }); } catch (e) { fail(e); } }
export async function fensterZeigen(art: FensterArt): Promise<void> { try { await call("fenster_zeigen", { art }); } catch (e) { fail(e); } }
/** „Alle Fenster zurückholen“ (auch der Rettungsweg, wenn ein Fenster auf keinem Bildschirm mehr liegt) */
export async function fensterAlle(): Promise<void> {
  let offen: FensterArt[] = [];
  try { offen = (await call("fenster_liste")).map((x) => x.art); } catch (e) { fail(e); return; }
  if (!offen.length) { toast(t("fenster-nichts-offen")); return; }
  for (const art of offen) await zurueckholen(art);
}
/** Cmd/Strg+Alt+A: die sichtbare Ansicht herauslösen; steht sie in ihrem Fenster, zurückholen; sonst die offene Hilfe zurückholen */
export async function fensterUmschalten(): Promise<void> {
  // Code: der aktive Reiter zieht ins Code-Fenster um (und aus ihm zurück)
  if (ui.mode === "code" && ui.extra === null && ui.project && ed.active) { await aktivenUmziehen(); return; }
  const art = ansichtArt();
  if (art && !geloest(art)) await herausloesen(art);
  else if (art) await zurueckholen(art);
  else if (geloest("hilfe")) await zurueckholen("hilfe");
  else toast(t("fenster-nichts-loesbar"));
}
export async function fensterEinfuegen(): Promise<void> {
  if (ui.mode === "code" && ui.extra === null && geloest("code")) { if (!(await fragenAnderes("aktiv-abgeben"))) toast(t("fenster-nichts-hier")); return; }
  const art = ansichtArt(); const ziel = art && geloest(art) ? art : zf.offen.length === 1 ? zf.offen[0]! : null;
  if (ziel) await zurueckholen(ziel); else toast(t(zf.offen.length ? "fenster-nichts-hier" : "fenster-nichts-offen"));
}

/** Die geführte Tour zeigt auf Stellen im Hauptfenster: vorher alle Editoren zurückholen */
export async function editorenEinsammeln(): Promise<void> { for (const art of [...zf.offen]) if (art !== "hilfe" && art !== "code") await call("fenster_zurueck", { art, zeigen: false, behalten: true }).catch(fail); }

/** Projektwechsel: unveränderte Dateien der Fenster schließen; ein Fenster mit ungespeicherten Änderungen bleibt, wie es ist (es darf nichts
 *  verloren gehen). Liefert diese Arten */
export async function editorenAusraeumen(): Promise<EditorArt[]> {
  const bleiben: EditorArt[] = [];
  for (const art of [...zf.offen, ...zf.unterwegs]) {
    if (art === "hilfe") continue;
    if (art === "debugger") continue;   // die Sitzung endet mit dem Projekt, das Fenster schließt der Kern
    if (istAnsicht(art)) { await call("fenster_ausraeumen", { art }).catch(fail); continue; }   // Daten-Ansichten: nichts Ungespeichertes, das Fenster bleibt nur, wenn das neue Projekt es gemerkt hat
    try { if (!(await call("fenster_ausraeumen", { art }))) { if (art !== "code") bleiben.push(art); toast(t("fenster-bleibt-offen", { name: fensterName(art) }), true); } } catch (e) { fail(e); }
  }
  return bleiben;
}
/** Nach dem Öffnen eines Projekts (auch beim Start): seine Editorfenster wieder öffnen. Ein Fenster, das stehen geblieben ist, bekommt die Datei */
export async function editorenNachProjekt(root: string, ausser: readonly EditorArt[] = []): Promise<void> {
  let g; try { g = await call("fenster_gemerkt"); } catch { return; }
  for (const x of g) {
    if (x.art === "code") {
      // Code-Fenster: die Dateien, die beim letzten Mal dort lagen (nur wenn sie noch da sind)
      if (x.projekt !== root || tf.offen) continue;
      for (const rel of x.dateien) await call("text_oeffnen", { von: "main", rel, nach: "fenster-code" }).catch(() => {});
      continue;
    }
    if (x.projekt !== root || !(loesbar(x.art as EditorArt) || istAnsicht(x.art)) || ausser.includes(x.art as EditorArt)) continue;
    const absolut = !!x.datei && /^([a-z]:|\/|\\\\)/i.test(x.datei);
    const ziel = x.datei ? (absolut ? { path: x.datei } : { rel: x.datei }) : {};
    if (woanders(x.art)) { if (x.datei) await call("fenster_auftrag", { art: x.art, auftrag: ziel }).catch(fail); }
    else await herausloesen(x.art, false, ziel);
  }
}

/** Die Einstellung „Hilfe immer im eigenen Fenster öffnen“ (frisch aus dem Kern, damit auch ein Import oder die Einstellungsseite sofort wirkt) */
async function hilfeImmerImFenster(): Promise<boolean> {
  try { return !!((await call("settings_get")).settings?.help?.always_window); } catch { return false; }
}
/** F1 und „Hilfe“, solange die Hilfe in ihrem Fenster steht: dort öffnen und das Fenster nach vorn holen */
hilfeWirt.woanders = async (key, ohneFokus) => {
  if (!geloest("hilfe")) {
    // Einstellung „Hilfe immer im eigenen Fenster öffnen“: das Fenster entsteht jetzt (wie über „In eigenem Fenster öffnen“); sonst bleibt die Hilfe in der Seite
    if (!(await hilfeImmerImFenster())) return false;
    await hilfeImFenster(key, undefined, !!ohneFokus);
    return true;
  }
  try { kontextMelden(); await call("fenster_hilfe", { key, ohneFokus: !!ohneFokus }); } catch (e) { fail(e); }
  return true;
};

/** Dokumentnummern, die das Hauptfenster selbst hält */
const eigene = (): number[] => [sp, pal, kc, kt, bs, tk, dk].map((x) => x.docId).filter((x): x is number => x !== null);
Object.assign(fensterWirt, {
  umleiten: async (art: EditorArt | AnsichtArt, ziel: Ziel): Promise<boolean> => {
    if (!woanders(art)) return false;
    try { await call("fenster_auftrag", { art, auftrag: ziel }); } catch (e) { fail(e); }
    return true;
  },
  loesen: (art: EditorArt | AnsichtArt | "debugger", zeiger?: boolean) => void herausloesen(art, zeiger),
  fremd: async (): Promise<Fremd[]> => {
    let l: Fremd[] = []; try { l = await call("fenster_dokumente", { eigene: eigene() }); } catch { /* weiter */ }
    // Text-Reiter im Code-Fenster (dev#116, E3a): das Fenster nennt seine ungespeicherten Reiter
    for (const c of await codeUngespeichert()) l.push({ docId: -1, name: c.name, art: null, code: true, rel: c.rel });
    return l;
  },
  speichern: async (f: Fremd): Promise<boolean> => {
    if (f.code) return (await fragenAnderes("speichern-rel", { rel: f.rel })) === true;
    try { await call("fenster_speichern", { docId: f.docId }); return true; }
    catch (e) {
      // Rückfragen (außerhalb geändert, Name für eine neue Diskette) gehören in das Fenster, dem die Datei gehört
      fail(e); if (f.art) void call("fenster_auftrag", { art: f.art, auftrag: { befehl: "speichern" } }).catch(() => {});
      return false;
    }
  },
  verwerfen: async (f: Fremd): Promise<void> => { if (f.code) { await fragenAnderes("verwerfen", { rel: f.rel }); return; } try { await call("fenster_verwerfen", { docId: f.docId }); } catch (e) { fail(e); } },
  name: (f: Fremd): string => (f.code ? `${f.name} (${fensterName("code")})` : f.art ? `${f.name} (${fensterName(f.art)})` : f.name),
});

/** Ansicht zurück aus ihrem Fenster: das Dokument übernehmen, das dort offen war */
async function aufnehmen(art: EditorArt, doc: number | null, stand: unknown, sichtbar: boolean): Promise<void> {
  const a = anschluss(art); if (!a) return;
  const ansicht = (stand as { ansicht?: Record<string, unknown> } | null)?.ansicht ?? {};
  if (doc !== null && a.docId() !== doc) {
    const belegt = a.docId();
    if (belegt !== null) {
      // Hauptfenster hält im selben Editor eine andere Datei (Sprite und Zeichensatz teilen den Speicher)
      if (!a.offen()?.dirty) { a.abgeben(); await call("fenster_verwerfen", { docId: belegt }).catch(fail); }
      else {
        const offen = await fensterWirt.fremd();
        if (!offen.some((f) => f.docId === doc)) await call("fenster_verwerfen", { docId: doc }).catch(fail);   // unverändert: der Klick im Baum öffnet sie wieder
        else { toast(t("fenster-belegt", { name: fensterName(art) }), true); zf.unterwegs.push(art); try { await call("fenster_oeffnen", { art, stand: { docId: doc, ansicht } }); } catch (e) { fail(e); } }
        return;
      }
    }
    try { await a.uebernehmen(doc); a.ansichtSetzen(ansicht); } catch (e) { fail(e); }
  }
  if (sichtbar) zeigen(art); else await a.unsichtbar?.();
}

/** Der Export-Dialog eines Editorfensters braucht den Quelltext hier */
async function antworten(f: HauptFrage): Promise<void> {
  let wert: unknown = null;
  try {
    if (f.was === "text") wert = await quelltext.text(f.ziel!);
    else if (f.was === "einfuegen") wert = await quelltext.einfuegen(f.ziel!, f.text ?? "", !!f.amEnde);
    // Register-Fenster (E4): Zieldateien, Schreibmarke und Auswahl liegen hier (Hauptfenster oder Code-Fenster)
    else if (f.was === "cursor") { const { einfuegenZeile } = await import("./register.svelte"); wert = await einfuegenZeile(f.ziel!, f.text ?? ""); }
    else if (f.was === "ersetzen") { const { ersetzenIn } = await import("./register.svelte"); wert = await ersetzenIn(f.ziel!, f.line ?? 0, f.spalte ?? 0, f.alt ?? "", f.text ?? ""); }
    else if (f.was === "auswahl") { const { quellAuswahl } = await import("./register.svelte"); wert = await quellAuswahl(); }
    else await quelltext.starten(f.ziel);
  } catch (e) { fail(e); }
  await call("fenster_auftrag", { art: f.von, auftrag: { antwort: { id: f.id, wert } } }).catch(() => {});
}
/** Datei aus dem Projektbaum auf den Gelöst-Kasten des Disk-Editors: auf die Diskette im Disk-Fenster; die Rückmeldung steht hier */
export async function aufDiskFenster(rel: string): Promise<void> {
  const datei = rel.split("/").pop()!;
  try {
    const r = await call("fenster_disk_ablegen", { rel });
    if (r.geoeffnet) toast(t("fenster-disk-oeffnet", { name: datei }));
    else if (!r.disk) toast(t("disk-zuerst-diskette"), true);
    else if (r.note) toast(t(r.note.ok ? "fenster-disk-abgelegt" : "fenster-disk-nicht", { name: r.disk, text: r.note.text }), !r.note.ok);
  } catch (e) { fail(e); }
}
/** F1 im Code-Fenster: die Hilfe im Hilfefenster öffnen, ohne das Hauptfenster nach vorn zu holen. Steht das Fenster schon, bekommt es nur das Wort; sonst
 *  lädt das Hauptfenster das Thema zuerst und zieht die Hilfe mit ihrem Stand um (so erscheint das Fenster nicht leer) */
async function hilfeImFenster(key: string | undefined, sprache?: "asm" | "basic", ohneFokus = false): Promise<void> {
  fremdeSprache.wert = sprache ?? null;
  try {
    if (woanders("hilfe")) { kontextMelden(); await call("fenster_hilfe", { key, ohneFokus }); return; }
    await hilfeLaden(key);
    await herausloesen("hilfe");
  } catch (e) { fail(e); } finally { fremdeSprache.wert = null; }
}
async function auftragAusFenster(x: HauptAuftrag): Promise<void> {
  if (x.frage) await antworten(x.frage);
  else if (x.hilfe !== undefined && x.hilfeFenster) await hilfeImFenster(x.hilfe || undefined, x.hilfeSprache, !!x.hilfeOhneFokus);
  else if (x.registerLesen) { const { uebernehmenAus } = await import("./register.svelte"); await uebernehmenAus(x.registerLesen); }
  else if (x.hilfe !== undefined) { const { hilfeOeffnen } = await import("./hilfe.svelte"); await hilfeOeffnen(x.hilfe || undefined); }
  else if (x.dock) { const { dockSetzen } = await import("./layout.svelte"); ui.mode = "code"; ui.extra = null; dockSetzen(x.dock); }
  else if (x.befehl) { const { runCommand } = await import("./commands"); await runCommand(x.befehl); }
  // ein Editor bestimmter Art (nicht über die Dateiendung, sonst liefe eine Map-Bank zwischen Bildschirm und Maps im Kreis)
  else if (x.oeffnen && x.art) await anschluss(x.art)?.oeffnen({ rel: x.oeffnen });
  else if (x.oeffnen) { const { oeffneAusBaum } = await import("./editor.svelte"); await oeffneAusBaum(x.oeffnen); }
  else if (x.alsText) { const { openAlsText } = await import("./editor.svelte"); await openAlsText(x.alsText); }
}

export async function startFenster(): Promise<void> {
  await on("fenster:zustand", (roh) => {
    const p = roh as { art: FensterArt; offen: boolean; doc?: number | null; stand?: unknown; zeigen?: boolean };
    zf.unterwegs = zf.unterwegs.filter((x) => x !== p.art);
    if (p.offen) {
      if (!zf.offen.includes(p.art)) zf.offen.push(p.art);
      if (p.art === "hilfe") { if (ui.extra === "help") ui.extra = null; }   // die Arbeit darunter erscheint wieder, ohne Platzhalter
      else if (p.art === "debugger") void abfrageWechsel(false);   // ab jetzt fragt das Debugger-Fenster die Sitzung ab
      else if (istAnsicht(p.art)) { /* Daten-Ansichten haben nichts abzugeben: das Hauptfenster zeigt den Gelöst-Kasten, den Stand hat das neue Fenster */ }
      else if (p.art !== "code") { const a = anschluss(p.art); if (a && a.docId() === (p.doc ?? null)) a.abgeben(); }
      void import("./textfenster.svelte").then((m) => m.besitzLesen());
      return;
    }
    zf.offen = zf.offen.filter((a) => a !== p.art);
    if (p.art === "hilfe") void hilfeStandSetzen(p.stand).then(() => { if (p.zeigen && !woanders("hilfe")) ui.extra = "help"; });   // inzwischen wieder herausgelöst
    else if (p.art === "code") void import("./textfenster.svelte").then((m) => m.besitzLesen());
    else if (p.art === "debugger") {
      // Die Sitzung lief weiter: das Hauptfenster fragt wieder ab und übernimmt den Anzeigezustand des Fensters
      standNehmen((p.stand as { debug?: Parameters<typeof standNehmen>[0] } | null)?.debug);
      void abfrageWechsel(true).then(() => { if (p.zeigen && !woanders("debugger")) setMode("debug"); });
    }
    else if (istAnsicht(p.art)) {
      // Daten-Ansicht zurück: der Anzeigezustand des Fensters gilt wieder (nur im selben Projekt); die Ansicht erscheint nicht von selbst, außer du hast „Ins Hauptfenster“ gewählt
      const art = p.art; aufnahme = aufnahme.then(async () => { await ansichtAnschluss(art).nehmen(p.stand); if (p.zeigen && !woanders(art)) { setMode("daten"); setSub("daten", art); } }).catch(fail);
    }
    else { const art = p.art; aufnahme = aufnahme.then(() => aufnehmen(art, p.doc ?? null, p.stand, !!p.zeigen)).catch(fail); }
  });
  await on("fenster:einstellungen", (roh) => {
    const images = (roh as { images: string }).images;
    for (const c of [cfg.saved, cfg.draft]) if (c) c.help = { ...(c.help ?? {}), images };
  });
  await on("fenster:an-haupt", (p) => void auftragAusFenster(p as HauptAuftrag));
  await on("debug:stand", (p) => standEreignis(p as DebugKurz));   // Kurzzustand der Sitzung, solange das Debugger-Fenster sie abfragt
  await on("debug:werte", (p) => werteEreignis(p as Parameters<typeof werteEreignis>[0]));   // Schrittwerte gehören zur Sitzung: was das Debugger-Fenster erfasst, gilt auch hier
  // Dateien im Baum umbenannt oder verschoben: der Kern hat die offenen Dokumente nachgeführt (dev#123), hier die Ansicht (Pfad) neu holen, ohne Moduswechsel
  await on("doc:umzug", (p) => { const ids = p as number[]; const schon = new Set<number>(); for (const art of LOESBAR) { const a = anschluss(art); const id = a?.docId() ?? null; if (a && id !== null && ids.includes(id) && !schon.has(id)) { schon.add(id); void a.uebernehmen(id).catch(() => {}); } } });
  await on("fenster:baum", () => void import("./editor.svelte").then((m) => m.reloadTree()));
  try {
    // nach einem Neuladen des Hauptfensters stehen die Fenster noch; sonst die vom letzten Mal wieder öffnen
    const liste = await call("fenster_liste");
    for (const f of liste) if (f.bereit) { zf.offen.push(f.art); if (f.art === "debugger") void abfrageWechsel(false); }
    if (!liste.length) { kontextMelden(); await call("fenster_start"); }
  } catch { /* ohne Kern */ }
}
