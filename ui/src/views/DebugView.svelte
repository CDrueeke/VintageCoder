<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Slider from "../lib/components/Slider.svelte";
  import Ankreuzfeld from "../lib/components/Ankreuzfeld.svelte";
  import { aktiv, ansichtWaehlen, basic, basicHinzu, basicKette, basicZeilenschritt, imBasic, beobachtenSetzen, bildAnsicht, chipsWaehlen, bildHolen, bildModus, bildQuelle, dbg, debugEnde, debugGrund, debugStartenAusAnsicht, anQuelltext, dq, hex, hinein, momentErkennen, momentSichern, neuLesen, nurSitzung, pause, punktHinzu, punktWeg, rasterHinzu, quelleLaden, raus, rueckblick, rueckSchritt, speicherAnzeigen, sperre, takteAnsicht, textSenden, ueber, weiter, zeitlupe, zeitPcGrund, zumQuelltext } from "../lib/debug.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import Dialog from "../lib/components/Dialog.svelte";
  import Rahmen from "../lib/components/Rahmen.svelte";
  import Kasten from "../lib/components/Kasten.svelte";
  import Switch from "../lib/components/Switch.svelte";
  import Auswahl from "../lib/components/Auswahl.svelte";
  import Zahlenfeld from "../lib/components/Zahlenfeld.svelte";
  import Tooltip from "../lib/components/Tooltip.svelte";
  import DebugQuelle from "../lib/components/DebugQuelle.svelte";
  import DebugDisasm from "../lib/components/DebugDisasm.svelte";
  import DebugBild from "../lib/components/DebugBild.svelte";
  import DebugVariablen from "../lib/components/DebugVariablen.svelte";
  import { beobachtAdressen, bereichDerZeile, punktInfo } from "../lib/bildinfo";
  import { aenderungen, danach, eintragVor, prozent, rasterzeilen, schrittText, segmente, seitVorigemHalt, stand, verlaufLaenge, zeileVor } from "../lib/rueckblick";
  import type { Gruppe } from "../lib/components/leiste";
  import { wirkadresse, zeigerZugriff } from "../lib/debugwerte";
  import { runCommand } from "../lib/commands";
  import { hinweis } from "../lib/tip";
  import { alleHaltepunkte } from "../lib/editor.svelte";
  import { bau, loadTargets } from "../lib/bau.svelte";
  import { errorText, t } from "../lib/i18n.svelte";
  import { CoreError } from "../lib/api";
  import { setMode, ui } from "../lib/state.svelte";
  import { HAUPT, meinFenster } from "../lib/fenster";
  // Debugger im gemeinsamen Rahmen (DESIGN.md §4, Konzept Debugger E1): Kopfzeile mit Status und „Debuggen beenden“, eine Werkzeugleiste (Lauf, Schritte, Ansicht), links die Liste (Haltepunkte, Beobachten),
  // in der Fläche der Quelltext (Hauptansicht) oder Quelltext und Disassembly nebeneinander, darunter der Speicher, rechts die Seitenspalte (Bildschirm, CPU, Chips). Der Projektbaum ist ein Streifen.
  const s = $derived(dbg.s);
  /** Name und Taste des Befehls für den Tooltip (am Mac gelten andere Tasten als unter Windows und Linux) */
  const taste = (id: string): string | undefined => ui.commands.find((c) => c.id === id)?.keysDisplay;
  const halt = $derived(!!s && !s.running && !!s.haveRegs);
  // BASIC-Sicht (C64 mit VICE): `bas` für alles, was die Sitzung anbietet; `imB`, solange der Halt im BASIC liegt (nicht im eigenen Maschinencode)
  const bas = $derived(basic());
  const imB = $derived(imBasic() && !!bas);
  const basGrund = $derived(!s?.basic ? "" : "grund" in s.basic ? s.basic.grund : s.basic.rom === "unbekannt" ? t("dbgui-basic-rom-unbekannt") : "");
  const basOrt = $derived(bas?.pos ? `${t("dbgui-basic-zeile", { n: bas.pos.nr })}, ${t("dbgui-basic-anweisung", { n: bas.pos.anweisung })}` : "");
  const basStatus = $derived(!bas || !s ? "" : s.running ? (bas.beendet ? t("dbgui-basic-beendet") : t("dbgui-status-laeuft")) : bas.ebene === "maschine" ? t("dbgui-basic-maschine", { n: bas.pos?.nr ?? 0, pc: hex(s.regs?.pc ?? 0, 4) }) : bas.ebene === "direkt" ? t("dbgui-basic-direkt") : bas.ebene === "mitten" ? t("dbgui-basic-mitten", { ort: basOrt }) : t("dbgui-basic-halt", { ort: basOrt }));
  const imUnterprogramm = $derived(!!bas?.aufruf.some((a) => a.art === "gosub"));
  const bk = $derived(bas && imB ? basicKette(bas) : []);
  const kettenName = (k: ReturnType<typeof basicKette>[number]) => (k.art === "pc" ? t("dbgui-basic-hier") : k.art === "gosub" ? "GOSUB" : `FOR ${k.a?.variable ?? ""}`.trim());
  /** Gerät ohne Register (Ultimate): Was dessen Schnittstelle nicht kann, wird als nicht verfügbar gezeigt statt leer */
  const ohne = $derived(!!s && !s.starting && !!s.caps && !s.caps.registers);
  const memSichtbar = $derived(halt || (!!s && !s.starting && !!s.live));
  const status = $derived(!s ? t("dbgui-keine-sitzung") : s.starting ? t("dbgui-status-startet") : bas && s.haveRegs ? basStatus : s.running ? (ohne ? t("dbgui-status-live") : t("dbgui-status-laeuft")) : ohne ? t("dbgui-status-angehalten") : s.haveRegs ? t("dbgui-status-halt", { pc: hex(s.regs!.pc, 4), ort: s.ort ? `${s.ort.file}:${s.ort.line}` : (s.disasm?.[0]?.label ?? "") }) : t("dbgui-status-wartet"));
  let memText = $state(""); let beobText = $state(""); let sendText = $state("");
  let pkind = $state("exec"); let pZeile = $state<string | number | null>(""); let pZyklus = $state<string | number | null>(""); let pAdr = $state(""); let pEnde = $state(""); let pBed = $state(""); let pIgn = $state(0); let pFehler = $state("");
  let bildMehr = $state(false); let punktForm = $state(false), beobForm = $state(false), momentOffen = $state(false);
  let snapName = $state(t("debug-snapshot-name")); let snapSprites = $state(true); let snapTiles = $state(false); let snapRom = $state(false);
  let hoehe = $state(typeof window === "undefined" ? 900 : window.innerHeight);
  let flaechenHoehe = $state(900);   // Höhe der Fläche in CSS-Pixeln (Zoom eingerechnet): sehr niedrig heißt engere Abstände, damit eine Zeile Quelltext sichtbar bleibt (dev#92)
  // Ohne eigene Wahl ist die Ablage bei kleiner Höhe zu (DESIGN.md §14); der Oberflächen-Zoom (CSS-`zoom`) zählt mit, `innerHeight` kennt ihn nicht
  const speicherOffen = $derived(dq.speicherManuell ?? hoehe / ui.zoom >= 700);
  // Speicher folgt: der Zugriff des Befehls an der PC-Zeile (nur beim Halt und Schritt; Zeiger brauchen Speicher und bleiben außen vor)
  const naechster = $derived.by(() => {
    if (!halt || !s?.regs) return null;
    const z = s.disasm?.find((d) => d.addr === s.regs!.pc); if (!z) return null;
    let w = wirkadresse(z.text, s.regs);
    if (!w) { const zz = zeigerZugriff(z.text, s.regs); if (zz && dq.zeiger?.pc === s.regs.pc) w = { addr: dq.zeiger.addr, schreibt: zz.schreibt }; }
    if (!w) return null;
    const rest = z.named && z.named !== z.text ? z.named.slice(z.named.indexOf(" ") + 1).replace(/,[xy]$/i, "") : "";
    return { ...w, name: rest };
  });
  // Zeiger-Zugriff: die zwei Zeigerbytes einmal lesen (Speicher springt dorthin), dann folgt der Speicher dem Ziel
  let letzterZeiger = -1;
  $effect(() => { void loadTargets(); });   // das gewählte Startziel entscheidet, ob Debuggen geht
  $effect(() => {
    if (!dq.folgen || !halt || !s?.regs) return; const pc = s.regs.pc;
    const z = s.disasm?.find((d) => d.addr === pc); const zz = z ? zeigerZugriff(z.text, s.regs) : null;
    if (!zz || dq.zeiger?.pc === pc || letzterZeiger === pc) return; letzterZeiger = pc; const y = zz.add;
    void (async () => {
      await neuLesen(zz.zp & 0xfff0); const m = dbg.s?.mem; if (!m || dbg.s?.regs?.pc !== pc) return;
      const i = zz.zp - m.addr; if (i < 0 || i + 1 >= m.bytes.length) return;
      dq.zeiger = { pc, addr: (m.bytes[i]! | (m.bytes[i + 1]! << 8)) + y & 0xffff };
    })();
  });
  let letzteFolge = "";
  $effect(() => {
    const n = naechster; if (!dq.folgen || !n || !s?.regs) return;
    const key = `${n.addr}:${s.regs.pc}`; if (key === letzteFolge) return; letzteFolge = key;
    void neuLesen(Math.max(0, (n.addr & 0xfff0) - 0x10));
  });
  $effect(() => { if (naechster && dq.folgen) queueMicrotask(() => document.querySelector("[data-dbg=speicher] i.zug")?.scrollIntoView({ block: "nearest" })); });
  const folgeText = $derived(naechster ? t(naechster.schreibt ? "dbgui-folgen-schreibt" : "dbgui-folgen-liest", { a: hex(naechster.addr, 4), name: naechster.name }).trim() : "");
  const asc = (b: number) => (b >= 0x20 && b < 0x7f ? String.fromCharCode(b) : "·");
  const reg = $derived(s?.regs ? [["PC", s.regs.pc, 4], ["A", s.regs.a, 2], ["X", s.regs.x, 2], ["Y", s.regs.y, 2], ["SP", s.regs.sp, 2]] as [string, number, number][] : []);
  const geaendert = (i: number) => !!s?.regs?.prev && s.regs.prev[i] !== [s.regs.pc, s.regs.a, s.regs.x, s.regs.y, s.regs.sp, s.regs.flags][i];
  const flags = "NV-BDIZC".split("");
  const memZeilen = $derived.by(() => { const m = s?.mem; if (!m) return []; return Array.from({ length: Math.ceil(m.bytes.length / 16) }, (_, r) => ({ addr: m.addr + r * 16, b: m.bytes.slice(r * 16, r * 16 + 16), prev: m.prev.length === m.bytes.length ? m.prev.slice(r * 16, r * 16 + 16) : [] })); });
  const editorBps = $derived(Object.entries(alleHaltepunkte()).flatMap(([f, ls]) => ls.map((l) => ({ f, l }))).filter((b) => !(s?.points ?? []).some((p) => (p.kind === "exec" || p.kind === "basic") && p.line?.file === b.f && p.line.line === b.l)));
  // Rasterzeilen-Haltepunkt: nur wenn der Kern ihn kann (Versionssperre `rasterhalt` und Rechner); sonst steht der Grund im Formular
  const spRh = $derived(sperre("rasterhalt"));
  const rasterMax = $derived(s?.raster ?? 0); const zyklenMax = $derived((s?.rasterZyklen ?? 63) - 1); let rasterZeileEl = $state<{ fokus(): void } | undefined>(); let bildQ = $state(0);
  const zahlOderNull = (v: string | number | null): number | null => { const x = String(v ?? "").trim(); return x !== "" && Number.isFinite(Number(x)) ? Number(x) : null; };
  const rasterGeht = $derived(!!s && !spRh?.gesperrt && rasterMax > 0);
  const rasterGrund = $derived(!s ? "" : spRh?.gesperrt ? (spRh.text ?? "") : !rasterMax ? t("dbgui-raster-nicht-gemessen") : "");
  $effect(() => { if (dq.formWunsch === "raster" && s) { dq.formWunsch = null; punktForm = true; if (rasterGeht) pkind = "raster"; queueMicrotask(() => rasterZeileEl?.fokus()); } });
  // Haltepunkt nach BASIC-Zeilennummer: Zeile, Bedingung und Zähler; ein vorhandener Punkt der Zeile wird geändert
  // Geführte Tour mit Beispielwerten: Formular auf und zu, ohne den Fokus aus der Tour-Karte zu holen
  $effect(() => { if (dbg.attrappe) { punktForm = dbg.tourForm; if (dbg.tourForm) pkind = "raster"; } });
  let pBasZeile = $state<string | number | null>(""); let basBedEl = $state<HTMLInputElement | undefined>();
  const basVorhanden = $derived((s?.points ?? []).some((p) => p.kind === "basic" && String(p.start) === String(pBasZeile ?? "").trim()));
  $effect(() => { if (!bas && pkind === "basic") pkind = "exec"; });
  function formUmschalten() { punktForm = !punktForm; pFehler = ""; if (punktForm && imB) pkind = "basic"; }
  function basicBearbeiten(p: { start: number; cond: string | null; ignore: number }) { punktForm = true; pFehler = ""; pkind = "basic"; pBasZeile = p.start; pBed = p.cond ?? ""; pIgn = p.ignore; queueMicrotask(() => basBedEl?.focus()); }
  async function hinzu() {
    pFehler = "";
    if (pkind === "basic") {
      const imFormular = (e: unknown) => { pFehler = e instanceof CoreError ? errorText(e.code, e.args) : String(e); };
      if (await basicHinzu({ line: String(pBasZeile ?? "").trim(), cond: pBed, ignore: pIgn || 0 }, imFormular)) { pBasZeile = ""; pBed = ""; pIgn = 0; punktForm = false; }
      return;
    }
    if (pkind === "raster") {
      const imFormular = (e: unknown) => { pFehler = e instanceof CoreError ? errorText(e.code, e.args) : String(e); };
      const zeile = String(pZeile ?? "").trim(), zyklus = String(pZyklus ?? "").trim();
      if (!zeile) { pFehler = t("dbgui-raster-zeile-fehlt"); return; }
      // Grenzen gleich im Formular melden (der Kern prüft sie ebenfalls)
      if (!/^\d+$/.test(zeile) || Number(zeile) >= rasterMax) { pFehler = t("dbgui-raster-zeile-bereich", { max: rasterMax - 1 }); return; }
      if (zyklus && (!/^\d+$/.test(zyklus) || Number(zyklus) > zyklenMax)) { pFehler = t("dbgui-raster-zyklus-bereich", { max: zyklenMax }); return; }
      if (await rasterHinzu({ line: zeile, cycle: zyklus, cond: pBed, ignore: pIgn }, imFormular)) { pZeile = ""; pZyklus = ""; pBed = ""; pIgn = 0; punktForm = false; }
      return;
    }
    if (!pAdr.trim()) { pFehler = t("dbgui-punkt-adresse"); return; }   // alles Weitere (Hex oder Symbol) prüft der Kern und meldet sich selbst
    const imFormular = (e: unknown) => { pFehler = e instanceof CoreError ? errorText(e.code, e.args) : String(e); };
    if (await punktHinzu({ pkind, start: pAdr, end: pEnde, cond: pBed, ignore: pIgn }, imFormular)) { pAdr = ""; pEnde = ""; pBed = ""; pIgn = 0; punktForm = false; }
  }
  const kindText = (k: string) => ({ basic: t("dbgui-art-zeile"), raster: t("dbgui-art-raster"), exec: t("dbgui-art-exec"), read: t("dbgui-art-read"), write: t("dbgui-art-write"), access: t("dbgui-art-access") })[k] ?? k;
  async function beobHinzu() { const x = beobText.trim(); if (!x) return; await beobachtenSetzen([...dbg.watches, x]); beobText = ""; beobForm = false; }
  // Chip-Fenster: Register der gewählten Chips mit dem gelesenen Wert (nur im Halt; im Lauf stehen die letzten Werte da)
  const chipWert = (addr: number): number | null => { for (const w of s?.chips ?? []) if (addr >= w.addr && addr < w.addr + w.bytes.length) return w.bytes[addr - w.addr] ?? null; return null; };
  const chipWahl = (id: string, an: boolean) => void chipsWaehlen(an ? [...new Set([...dbg.chipSel, id])] : dbg.chipSel.filter((x) => x !== id));
  const zahl = (v: number) => `$${hex(v >>> 0 & 0xffff, v > 0xff ? 4 : 2)} · ${v}`;

  // Der Quelltext der Haltestelle wird geladen; ohne Zuordnung bleibt die zuletzt gezeigte Datei stehen
  $effect(() => { const f = rbZeile?.file ?? (dq.ebene > 0 ? s?.kette?.[dq.ebene]?.line?.file : s?.ort?.file) ?? (dq.rel ? undefined : zeitlupe()?.ort?.file); if (f) void quelleLaden(f); });
  // Ohne Register (Ultimate) gibt es keine Haltestelle: der Quelltext der Hauptdatei bleibt zum Nachschlagen
  // BASIC ohne Halt (noch kein Programm gelaufen): die Hauptdatei zum Setzen von Haltepunkten
  $effect(() => { if ((ohne || bas) && !dq.rel && bau.info?.rel) void quelleLaden(bau.info.rel); });
  // Versionssperre (dev#83): der Kern sagt je Funktion, ob die angebundene Komponente sie kann; die Oberfläche sperrt sichtbar und nennt den Grund, alles andere geht wie gewohnt
  const spT = $derived(sperre("takte")), spR = $derived(sperre("rueckblick")), spB = $derived(sperre("bild_strahl")), spW = $derived(sperre("was_liegt_dort"));
  const nurVice = $derived(s?.komponente?.id === "vice");
  const gesperrtText = $derived(spT?.gesperrt ? (nurVice ? t("dbgui-tk-gesperrt-text") : t("dbgui-tk-gesperrt-geraet-text")) : "");
  // Rückblick (E3, nur lesen) und Takte: Daten aus dem CPU-Verlauf des letzten Halts
  const vl = $derived(dbg.verlauf); const vn = $derived(verlaufLaenge(vl));
  const rbAn = $derived(dq.rueck.an && dq.rueck.schritte > 0);
  const rbEintrag = $derived(rbAn ? eintragVor(vl, dq.rueck.schritte) : null);
  const rbVor = $derived(rbEintrag ? stand(rbEintrag) : null);
  const rbNach = $derived(rbVor && s?.regs ? danach(vl, dq.rueck.schritte, { pc: s.regs.pc, a: s.regs.a, x: s.regs.x, y: s.regs.y, sp: s.regs.sp, flags: s.regs.flags }) : null);
  const rbAender = $derived(rbVor && rbNach ? aenderungen(rbVor, rbNach) : []);
  const RB_ZEILEN = 200;
  const rbListe = $derived((vl?.eintraege ?? []).slice(-RB_ZEILEN).reverse());
  const rbZeile = $derived(rbAn ? zeileVor(vl, dq.rueck.schritte) : null);
  const rbSegmente = $derived(segmente(vl?.takte));
  const tkSeit = $derived(seitVorigemHalt(dq.takt.vorher, dq.takt.jetzt));
  const tkAnteilPuffer = $derived(vl?.puffer && vl.takte ? Math.round(prozent(vl.takte.gezaehlt, 312 * 63)) : 0);
  function rbTaste(e: KeyboardEvent) {
    const k = e.key; const d = k === "ArrowUp" ? 1 : k === "ArrowDown" ? -1 : k === "PageUp" ? 10 : k === "PageDown" ? -10 : 0;
    if (d) { e.preventDefault(); rueckSchritt(d); } else if (k === "Home") { e.preventDefault(); dq.rueck.schritte = 0; }
  }
  const segKlasse = (nr: number) => `tks c${nr % 7}`;
  const hatQuelle = $derived(!!dq.rel && !dq.fehler);
  const ohneQuelle = $derived(halt && !s?.ort);
  const name = $derived((bau.info?.rel ?? ui.project?.name ?? "").split("/").pop() ?? "");
  // Bild (E2): Punkt unter dem Zeiger oder gewählter Punkt, Strahl, Hinweise
  const farben = $derived(t("dbgui-c64-farben").split("|"));
  const farbText = (n: number) => `$${hex(n, 2)} · ${farben[n] ?? n}`;
  const bildPunkt = $derived(dq.bildZeiger ?? dq.bildWahl);
  const bildInfo = $derived(bildPunkt && dbg.frame?.vic && dbg.frame.geo ? punktInfo(dbg.frame.vic, dbg.frame.geo, bildPunkt.x, bildPunkt.y) : null);
  const strahlInfo = $derived(dbg.frame?.strahl ?? null);
  const strahlBereich = $derived(strahlInfo ? bereichDerZeile(strahlInfo.line, dbg.frame?.vic) : null);
  const bildAus = $derived(!s?.frame?.can);
  let bildMeldung = $state("");
  async function beobachteBild() {
    if (!bildInfo) return; bildMeldung = "";
    const adr = beobachtAdressen(bildInfo); let ok = 0;
    for (const a of adr) if (await punktHinzu({ pkind: "write", start: `$${hex(a, 4)}` }, () => {})) ok++;
    bildMeldung = ok === adr.length && ok > 0 ? t("dbgui-bild-beobachtet", { a: adr.map((a) => `$${hex(a, 4)}`).join(` ${t("dbgui-und")} `) }) : t("dbgui-bild-beobachten-fehlt");
  }
  function bildImSpeicher() { if (!bildInfo?.bildschirmAdresse) return; dq.folgen = false; dq.unten = "speicher"; dq.speicherManuell = true; void speicherAnzeigen(`$${hex(bildInfo.bildschirmAdresse & 0xfff0, 4)}`); }
  const kurzOrt = $derived(imB && basOrt ? basOrt : s?.ort ? `${s.ort.file.split("/").pop()} ${t("dbgui-zeile")} ${s.ort.line}` : "");

  /** ③ Werkzeugleiste: Lauf, Schritte, Ansicht (Quelltext allein oder mit Disassembly); rechts das Ziel */
  const werkzeuge = $derived<Gruppe[]>([
    { id: "lauf", label: t("dbgui-lauf"), aktionen: [
      { id: "weiter", label: t("cmd-debug_weiter"), icon: "play", text: t("dbgui-kurz-weiter"), textRang: 9, kuerzel: true, haupt: !!s && !s.running && !s.starting, taste: taste("debug_weiter"), gesperrt: !s || s.running || s.starting, data: { "data-dbg": "weiter" }, run: () => void weiter() },
      { id: "pause", label: t("cmd-debug_pause"), icon: "pause", text: t("dbgui-kurz-pause"), textRang: 2, kuerzel: true, haupt: !!s && s.running && s.canPause, taste: taste("debug_pause"), gesperrt: !s || !s.running || !s.canPause, data: { "data-dbg": "pause" }, run: () => void pause() },
      { id: "stopp", label: t("dbgui-ende-knopf"), icon: "stop", text: t("dbgui-kurz-ende"), textRang: 1, kuerzel: true, taste: taste("starten_ende"), gesperrt: !s, data: { "data-dbg": "stopp" }, run: () => void debugEnde() },
    ] },
    { id: "schritt", label: t("dbgui-schritte"), aktionen: [
      ...(bas ? [
        { id: "anweisung", label: t("dbgui-schritt-anweisung-lang"), text: t("dbgui-schritt-anweisung"), an: !bas.zeilenschritt, gesperrt: !imB, rang: 5, data: { "data-dbg": "schritt-anweisung" }, run: () => void basicZeilenschritt(false) },
        { id: "line", label: t("dbgui-schritt-zeile-lang"), text: t("dbgui-schritt-zeile"), an: bas.zeilenschritt, gesperrt: !imB, rang: 5, data: { "data-dbg": "schritt-zeile" }, run: () => void basicZeilenschritt(true) },
      ] : []),
      { id: "ueber", label: t("cmd-debug_ueber"), icon: "arrr", text: t("dbgui-kurz-ueber"), textRang: 3, kuerzel: true, taste: taste("debug_ueber"), gesperrt: !halt, data: { "data-dbg": "ueber" }, run: () => void ueber() },
      { id: "hinein", label: t("cmd-debug_hinein"), icon: "arrd", text: t("dbgui-kurz-hinein"), textRang: 3, kuerzel: true, taste: taste("debug_hinein"), gesperrt: !halt, data: { "data-dbg": "hinein" }, run: () => void hinein() },
      { id: "raus", label: t("cmd-debug_raus"), icon: "arru", text: t("dbgui-kurz-raus"), textRang: 1, kuerzel: true, taste: taste("debug_raus"), gesperrt: !halt || (imB && !imUnterprogramm), grund: halt && imB && !imUnterprogramm ? t("dbgui-basic-kein-unterprogramm") : undefined, data: { "data-dbg": "raus" }, run: () => void raus() },
      { id: "rueck", label: t("cmd-debug_rueckblick"), icon: "undo", text: t("dbgui-kurz-rueck"), textRang: 1, kuerzel: true, taste: taste("debug_rueckblick"), an: dq.rueck.an, gesperrt: !s || !!spR?.gesperrt || ohne || imB, grund: imB ? t("dbgui-basic-nur-maschine") : spR?.gesperrt ? (spR.text ?? undefined) : undefined, data: { "data-dbg": "rueckblick" }, run: () => rueckblick(!dq.rueck.an) },
    ] },
    { id: "ansicht", label: t("dbgui-ansicht"), aktionen: [
      { id: "code", label: t("dbgui-ansicht-code"), text: t("dbgui-ansicht-code"), an: dq.ansicht === "code", rang: 2, data: { "data-dbg": "ansicht-code" }, run: () => ansichtWaehlen("code") },
      { id: "codedis", label: t("dbgui-ansicht-codedis"), text: t("dbgui-ansicht-codedis"), an: dq.ansicht === "codedis", rang: 3, data: { "data-dbg": "ansicht-codedis" }, run: () => ansichtWaehlen("codedis") },
      { id: "bild", label: t("dbgui-ansicht-bild"), text: t("dbgui-ansicht-bild"), an: dq.ansicht === "bild", rang: 3, gesperrt: !s || bildAus, grund: !s ? t("dbgui-keine-sitzung") : t("dbgui-bild-kein-geraet"), data: { "data-dbg": "ansicht-bild" }, run: () => bildAnsicht(dq.ansicht !== "bild") },
      { id: "takte", label: t("dbgui-ansicht-takte"), text: t("dbgui-ansicht-takte"), an: dq.ansicht === "takte", rang: 3, gesperrt: !s || !!spT?.gesperrt || ohne || imB, grund: imB ? t("dbgui-basic-nur-maschine") : !s ? t("dbgui-keine-sitzung") : spT?.gesperrt ? (spT.text ?? undefined) : ohne ? t("dbgui-grund-ohne-register") : undefined, data: { "data-dbg": "ansicht-takte" }, run: () => takteAnsicht(dq.ansicht !== "takte") },
    ] },
    { id: "ziel", label: t("dbgui-ziel"), rechts: true, aktionen: [
      { id: "namen", label: t("dbgui-namen-label"), text: t("dbgui-namen"), an: dq.namen, rang: 4, data: { "data-dbg": "namen" }, run: () => { dq.namen = !dq.namen; } },
      { id: "backend", label: t("dbgui-ziel"), text: s?.backend ?? "", anzeige: true, rang: 1, data: { "data-dbg": "backend" } },
    ] },
  ]);
  /** ② Aktionen der Kopfzeile: Snapshot und Debuggen beenden (die Sitzung ist keine Datei, darum gibt es kein Speichern) */
  const kopf = $derived<Gruppe[]>(!s ? [] : [{ id: "sitzung", aktionen: [
    { id: "snapshot", label: t("dbgui-moment"), text: `${t("dbgui-moment")} …`, rang: 1, data: { "data-dbg": "moment-auf" }, run: () => { momentOffen = true; } },
    { id: "ende", label: t("dbgui-ende-knopf"), text: t("dbgui-ende-knopf"), taste: taste("starten_ende"), data: { "data-dbg": "ende" }, run: () => void debugEnde() },
  ] }]);
</script>

<svelte:window onresize={() => (hoehe = window.innerHeight)} onkeydown={(e) => {
  if (e.key !== "Escape" || e.defaultPrevented || momentOffen) return;
  if (dq.rueck.an && dq.rueck.schritte > 0) dq.rueck.schritte = 0;   // Esc im Rückblick: erst zurück zum Jetzt, dann ganz zu
  else if (dq.ansicht === "bild") bildAnsicht(false); else if (dq.ansicht === "takte") takteAnsicht(false);
}} />

{#snippet dl(datei: string, zeile: number, klasse = "")}<span class="dl {klasse}" use:hinweis={`${datei}:${zeile}`}><span class="dn">{datei.split("/").pop()}</span><span class="dz">:{zeile}</span></span>{/snippet}

<Rahmen fenster="debugger" label={t("view-title-debug")} art={t("dbgui-marke")} {name} masse={s ? status + (s.test ? ` · ${t("dbgui-test-sitzung")}` : "") : t("dbgui-keine-sitzung")} datei={kopf} {werkzeuge} listeTitel={t("dbgui-links")} flaecheLabel={t("dbgui-mitte")} seiteTitel={t("dbgui-rechts")}>
  {#snippet liste()}
    {#if s && ohne}
      <div class="lk"><h3 class="kapitel">{t("dbgui-kette")}</h3></div>
      <div class="gesperrt" data-dbg="kette-nicht"><b>{t("dbgui-kette-nicht-titel")}</b><span class="dim">{t("dbgui-kette-nicht")}</span></div>
    {:else if s && halt && imB}
      <div class="lk"><h3 class="kapitel">{t("dbgui-kette")}</h3></div>
      <ul class="eintraege" data-dbg="kette">
        {#each bk as k, i (i)}
          <li><button type="button" class="ebene" class:on={dq.ebene === i} aria-current={dq.ebene === i ? "true" : undefined} data-dbg="ebene" data-i={i} onclick={() => (dq.ebene = i)}>
            <span class="dim idx">{i}</span><span class="was"><span class="mono">{kettenName(k)}{#if k.a?.art === "for"}<span class="dim small"> {k.a.wert !== null ? `= ${k.a.wert} ` : ""}{t("dbgui-basic-for", { bis: k.a.bis ?? "", schritt: k.a.schritt ?? "" })}</span>{/if}</span>{#if k.pos?.datei}{@render dl(k.pos.datei, k.pos.zeile, "dim small")}{/if}{#if k.pos}<span class="dim small mono">{t("dbgui-basic-zeile", { n: k.pos.nr })}, {t("dbgui-basic-anweisung", { n: k.pos.anweisung })}</span>{/if}</span></button></li>
        {/each}
      </ul>
    {:else if s && halt && (s.kette?.length ?? 0) > 0}
      <div class="lk"><h3 class="kapitel">{t("dbgui-kette")}</h3></div>
      <ul class="eintraege" data-dbg="kette">
        {#each s.kette ?? [] as e, i (i)}
          <li><button type="button" class="ebene" class:on={dq.ebene === i} aria-current={dq.ebene === i ? "true" : undefined} data-dbg="ebene" data-i={i} onclick={() => (dq.ebene = i)}>
            <span class="dim idx">{i}</span><span class="was"><span class="mono">{e.name ?? `$${hex(e.pc, 4)}`}</span>{#if e.line}{@render dl(e.line.file, e.line.line, "dim small")}{:else}<span class="dim small mono">{`$${hex(e.pc, 4)}`}</span>{/if}</span></button></li>
        {/each}
      </ul>
      <p class="dim small" data-dbg="kette-hinweis">{t("dbgui-kette-hinweis")}</p>
    {/if}
    <div class="lk"><h3 class="kapitel">{t("dbgui-haltepunkte")}</h3>
      <Tooltip text={t("dbgui-punkt-neu")}><button type="button" class="ibtn" aria-label={t("dbgui-punkt-neu")} aria-expanded={punktForm} data-dbg="punkt-plus" onclick={formUmschalten}><Icon name="plus" size={14} /></button></Tooltip></div>
    <ul class="eintraege" data-dbg="punkte">
      {#each s?.points ?? [] as p (p.id)}
        <li class="pt">{#if p.kind !== "basic"}<span class="art">{kindText(p.kind)}</span>{/if}
          <span class="was">{#if p.kind === "basic"}<span class="mono">{t("dbgui-basic-zeile", { n: p.start })}</span>{#if p.line}<span class="dim small">{@render dl(p.line.file, p.line.line)}</span>{/if}{:else if p.kind === "raster"}<span class="mono" data-dbg="raster-eintrag">{p.end === 65535 ? t("dbgui-raster-eintrag", { n: p.start }) : t("dbgui-raster-eintrag-zyklus", { n: p.start, c: p.end })}</span>{:else if p.line}{@render dl(p.line.file, p.line.line)}{:else}<span class="mono">{`$${hex(p.start, 4)}${p.end !== p.start ? `–$${hex(p.end, 4)}` : ""}`}</span>{/if}{#if p.kind !== "raster" && p.kind !== "basic" && (p.label || p.line)}<span class="dim small mono">{p.label ?? `$${hex(p.start, 4)}`}</span>{/if}{#if p.cond}<span class="dim small" data-dbg="bedingung">if {p.cond}</span>{/if}{#if p.ignore}<span class="dim small">{t("dbgui-ignorieren")} {p.ignore}</span>{/if}{#if p.hits != null}<span class="dim small" data-dbg="treffer">{t("dbgui-treffer", { n: p.hits })}</span>{/if}{#if nurSitzung(p)}<span class="dim small" data-dbg="nur-sitzung" tabindex="0" use:hinweis={t("dbgui-nur-sitzung-text")}>{t("dbgui-nur-sitzung")}</span>{/if}</span>
          {#if p.kind === "basic"}<Tooltip text={t("dbgui-punkt-bearbeiten")}><button type="button" class="ibtn" aria-label={t("dbgui-punkt-bearbeiten")} data-dbg="punkt-bearbeiten" onclick={() => basicBearbeiten(p)}><Icon name="pen" size={14} /></button></Tooltip>{/if}
          <Tooltip text={t("dbgui-punkt-loeschen")}><button type="button" class="ibtn" aria-label={t("dbgui-punkt-loeschen")} data-dbg="punkt-weg" onclick={() => void punktWeg(p.id)}><Icon name="x" size={14} /></button></Tooltip></li>
      {/each}
      {#each editorBps as b (b.f + ":" + b.l)}<li class="pt dim small" data-dbg="editor-bp"><span class="art">{t("dbgui-editor")}</span><span class="was">{@render dl(b.f, b.l)}</span></li>{/each}
      {#if !(s?.points?.length) && !editorBps.length}<li class="dim small">{t("dbgui-keine-punkte")}</li>{/if}
    </ul>
    {#if s?.condError}<p class="warn small" role="alert" data-dbg="bed-fehler">{s.condError}</p>{/if}
    {#if s && ohne && !s.caps?.breakpoints}<div class="gesperrt" data-dbg="punkte-nicht"><b>{t("dbgui-punkte-nicht-titel")}</b><span class="dim">{t("dbgui-punkte-nicht")}</span></div>{:else if s && punktForm}
      <div class="form" data-dbg="punkt-form" data-tour="debug.punktform">
        <Auswahl value={pkind} label={t("dbgui-art")} data={{ "data-dbg": "art" }} onchange={(v) => (pkind = String(v))} optionen={[...(bas ? [{ id: "basic", label: t("dbgui-art-basic-zeile") }] : []), { id: "exec", label: t("dbgui-art-exec") }, { id: "read", label: t("dbgui-art-read"), gesperrt: !s.caps?.watch }, { id: "write", label: t("dbgui-art-write"), gesperrt: !s.caps?.watch }, { id: "access", label: t("dbgui-art-access"), gesperrt: !s.caps?.watch }, { id: "raster", label: t("dbgui-art-raster"), gesperrt: !rasterGeht }]} />
        {#if pkind === "basic"}
          <label class="feld small dim">{t("dbgui-basic-feld-zeile")} <Zahlenfeld value={zahlOderNull(pBasZeile)} min={0} max={63999} label={t("dbgui-basic-feld-zeile")} breite={96} data={{ "data-dbg": "basic-zeile" }} onchange={(n) => (pBasZeile = n)} onleer={() => (pBasZeile = "")} onenter={() => void hinzu()} /></label>
          <label class="feld small dim">{t("dbgui-basic-feld-bedingung")} <input class="inp mono" data-dbg="bed" spellcheck="false" autocapitalize="off" placeholder={t("dbgui-basic-bedingung-beispiel")} bind:this={basBedEl} bind:value={pBed} onkeydown={(e) => { if (e.key === "Enter") void hinzu(); }} /></label>
          {#if pFehler}<p class="err small" role="alert">{pFehler}</p>{/if}
        {:else if pkind === "raster"}
          <label class="feld small dim">{t("dbgui-raster-zeile", { max: rasterMax - 1 })} <Zahlenfeld bind:this={rasterZeileEl} value={zahlOderNull(pZeile)} min={0} max={rasterMax - 1} breite="voll" label={t("dbgui-raster-zeile", { max: rasterMax - 1 })} data={{ "data-dbg": "raster-zeile" }} onchange={(n) => (pZeile = n)} onleer={() => (pZeile = "")} onenter={() => void hinzu()} /></label>
          <label class="feld small dim">{t("dbgui-raster-zyklus", { max: zyklenMax })} <Zahlenfeld value={zahlOderNull(pZyklus)} min={0} max={zyklenMax} breite="voll" label={t("dbgui-raster-zyklus", { max: zyklenMax })} data={{ "data-dbg": "raster-zyklus" }} onchange={(n) => (pZyklus = n)} onleer={() => (pZyklus = "")} onenter={() => void hinzu()} /></label>
          <p class="dim small" data-dbg="raster-hinweis">{t("dbgui-raster-hinweis")}</p>
        {:else}
        <label class="feld small dim">{t("dbgui-adresse")} <input class="inp" data-dbg="adr" bind:value={pAdr} /></label>
        {/if}
        {#if pkind !== "exec" && pkind !== "raster" && pkind !== "basic"}<label class="feld small dim">{t("dbgui-ende")} <input class="inp" data-dbg="ende-adr" bind:value={pEnde} /></label>{/if}
        {#if pkind !== "basic"}<label class="feld small dim">{t("dbgui-bedingung")} <input class="inp" data-dbg="bed" bind:value={pBed} /></label>{/if}
        <label class="feld small dim">{t("dbgui-ignorieren")} <Zahlenfeld value={pIgn} min={0} max={99999999} breite={96} label={t("dbgui-ignorieren")} data={{ "data-dbg": "ign" }} onchange={(n) => (pIgn = n)} onleer={() => (pIgn = 0)} /></label>
        <button type="button" class="btn" data-dbg="punkt-neu" onclick={() => void hinzu()}>{t(pkind === "basic" && basVorhanden ? "dbgui-punkt-uebernehmen" : "dbgui-hinzufuegen")}</button>
        {#if pkind === "basic"}<p class="dim small" data-dbg="basic-bed-hinweis">{t("dbgui-basic-bedingung-hinweis")}</p>{/if}
        {#if pkind === "basic"}{:else if rasterGrund}<p class="gesperrt small" data-dbg="raster-gesperrt"><b>{t("dbgui-raster-gesperrt-titel")}</b><span class="dim">{rasterGrund}</span></p>{:else if spRh?.hinweis}<p class="dim small" data-dbg="raster-version-unbekannt">{spRh.text}</p>{/if}
        {#if pFehler && pkind !== "basic"}<p class="warn small" role="alert">{pFehler}</p>{/if}
      </div>
    {/if}

    {#if !imB || dbg.watches.length}
    <div class="lk"><h3 class="kapitel">{t("dbgui-beobachten")}</h3>
      <Tooltip text={t("dbgui-beob-neu")}><button type="button" class="ibtn" aria-label={t("dbgui-beob-neu")} aria-expanded={beobForm} data-dbg="beob-plus" onclick={() => (beobForm = !beobForm)}><Icon name="plus" size={14} /></button></Tooltip></div>
    <ul class="eintraege" data-dbg="beobachten">
      {#each s?.watch ?? [] as w, i (w.expr + i)}
        <li class="pt"><span class="was"><span class="nm mono">{w.expr}</span></span>{#if w.error}<span class="warn small" data-dbg="beob-fehler">{w.error}</span>{:else if w.value !== undefined}<b class="mono" data-dbg="beob-wert">{zahl(w.value)}</b>{:else}<span class="dim small">…</span>{/if}
          <Tooltip text={t("dbgui-beob-weg")}><button type="button" class="ibtn" aria-label={t("dbgui-beob-weg")} data-dbg="beob-weg" onclick={() => void beobachtenSetzen(dbg.watches.filter((_, k) => k !== i))}><Icon name="x" size={14} /></button></Tooltip></li>
      {/each}
      {#if !dbg.watches.length}<li class="dim small">{t("dbgui-keine-beobachtungen")}</li>{/if}
    </ul>
    {#if beobForm}<div class="feld"><label class="small dim" for="dbg-beob">{t("dbgui-beob-eingabe")}</label><div class="row"><input class="inp" id="dbg-beob" data-dbg="beob" bind:value={beobText} onkeydown={(e) => { if (e.key === "Enter") void beobHinzu(); }} /><button type="button" class="btn" data-dbg="beob-neu" onclick={() => void beobHinzu()}>{t("dbgui-hinzufuegen")}</button></div></div>{/if}
    {/if}
  {/snippet}

  {#snippet flaeche()}
    {#if !aktiv()}
      <div class="blank" data-dbg="empty">
        <Icon name="bug" size={28} />
        <h2>{t("dbgui-leer-titel")}</h2>
        <p>{t("dbgui-leer-text")}</p>
        {#if bau.last && !bau.last.ok}<p class="warn small">{t("dbgui-bau-fehlt")}</p>{/if}
        {#if debugGrund()}<p class="warn small" role="note" data-dbg="kein-debug-grund">{debugGrund()}</p>{/if}
        <div class="row"><button type="button" class="btn pri" data-dbg="start" disabled={dbg.starting || bau.running || !!debugGrund()} onclick={() => void debugStartenAusAnsicht()}>{dbg.starting ? t("dbgui-startet") : t("dbgui-start")}</button>
          <button type="button" class="btn" data-dbg="zum-quelltext" onclick={() => (meinFenster() === HAUPT ? setMode("code") : void anQuelltext())}>{t("dbgui-zum-quelltext")}</button></div>
        <p class="small dim">{t("dbgui-leer-hinweis")}</p>
      </div>
    {:else if s}
      <div class="flaeche" class:niedrig={flaechenHoehe < 160} bind:clientHeight={flaechenHoehe} aria-label={t("view-title-debug")}>
        <!-- Hinweise und Hauptfläche rollen gemeinsam, wenn die Höhe nicht reicht; die Ablage darunter bleibt immer erreichbar (dev#92) -->
        <div class="oben" class:knapp={dq.unten === "verlauf" && speicherOffen}>
        {#if dbg.attrappe}<p class="dim small hin" role="note" data-dbg="attrappe">{t("tour-attrappe")}</p>{/if}
        {#if s.stepBlock}<p class="warn small hin" data-dbg="schritt-block">{s.stepBlock}</p>{/if}
        {#if ohne}<p class="warn small hin" data-dbg="nur-speicher">{t("dbgui-nur-speicher")}</p>{/if}
        {#if ohne}<div class="gesperrt hbox" data-dbg="ohne-register"><b>{t("dbgui-ohne-register-titel")}</b><span class="dim">{t("dbgui-ohne-register")}</span></div>{/if}
        {#if basGrund}<div class="gesperrt hbox" data-dbg="basic-gesperrt"><b>{t("dbgui-basic-gesperrt-titel")}</b><span class="dim">{basGrund}</span></div>{/if}
        {#if bas}<p class="dim small hin hin-exp" role="note" data-dbg="basic-experimentell">{t("dbgui-basic-experimentell")}</p>{/if}
        {#if bas?.rom === "unbestaetigt"}<p class="warn small hin" data-dbg="basic-unbestaetigt">{t("dbgui-basic-rom-unbestaetigt")}</p>{/if}
        {#if bas && s.version && s.komponente?.id === "vice" && Number(s.version.split(".")[0]) * 100 + Number(s.version.split(".")[1]) < 310}<p class="warn small hin" data-dbg="basic-version">{t("dbgui-basic-version", { v: s.version })}</p>{/if}
        {#if bas?.abweichung && !s.running}<p class="warn small hin" role="alert" data-dbg="basic-abweichung">{t("dbgui-basic-abweichung")}</p>{/if}
        {#if ohneQuelle && !imB}<p class="dim small hin" data-dbg="ohne-quelle">{t("dbgui-ohne-quelle")}</p>{/if}
        {#if dq.ansicht === "bild"}
          <div class="bildflaeche" data-dbg="bild-ansicht" aria-label={t("dbgui-ansicht-bild")}>
            {#if bildAus}<div class="gesperrt hbox" data-dbg="bild-kein"><b>{t("dbgui-bild-kein-geraet")}</b><span class="dim">{t("dbgui-bild-kein-geraet-text")}</span></div>
            {:else if !dbg.frame}<p class="dim small hin" data-dbg="bild-noch-keins">{t("dbgui-bild-leer")}</p>
            {:else}<DebugBild gross />{/if}
          </div>
          {#if s.running && dbg.frame}<p class="dim small hin" data-dbg="bild-alt-hinweis">{t("dbgui-bild-vom-halt")}</p>{/if}
        {:else if dq.ansicht === "takte"}
          <div class="takteflaeche" data-dbg="takte-ansicht" aria-label={t("dbgui-tk-titel")}>
            {#if spT?.gesperrt}
              <div class="gesperrt hbox" data-dbg="sperre" data-funktion="takte"><b>{nurVice ? t("dbgui-tk-gesperrt-titel") : t("dbgui-tk-gesperrt-geraet-titel")}</b><span>{spT.text}</span><span class="dim">{gesperrtText}</span>
                {#if nurVice}<div class="row"><button type="button" class="btn" data-dbg="vice-einrichten" onclick={() => void runCommand("assistent_emulatoren")}>{t("dbgui-vice-einrichten")}</button></div>{/if}</div>
            {:else if ohne}<p class="dim small hin" data-dbg="takte-leer">{t("dbgui-nicht-verfuegbar")}</p>
            {:else if s.running}<p class="dim small hin" data-dbg="takte-laeuft">{t("dbgui-tk-laeuft")}</p>
            {:else if s.verlauf?.fehler}<p class="warn small hin" role="alert" data-dbg="takte-fehler">{t("dbgui-rb-fehler", { text: s.verlauf.fehler })}</p>
            {:else if dq.laedt || !vl}<p class="dim small hin" data-dbg="takte-laedt">{t("dbgui-tk-laedt")}</p>
            {:else if !vl.takte}<p class="dim small hin" data-dbg="takte-leer">{t("dbgui-tk-leer")}</p>
            {:else}{@const a = vl.takte}
              <div class="tkkopf"><b data-dbg="takte-statistik">{t("dbgui-tk-statistik", { n: a.befehle, takte: a.gezaehlt.toLocaleString() })}</b>
                <span class="dim mono" data-dbg="takte-zeilen">{t("dbgui-tk-zeilen-nur", { zeilen: (rasterzeilen(a.gezaehlt, 63) ?? 0).toFixed(1) })}</span>
                <span class="grow"></span>
                <Switch checked={dq.takteZeilen} label={t("dbgui-tk-an-der-zeile")} data={{ "data-dbg": "takte-zeilen-an" }} onchange={(on) => { dq.takteZeilen = on; }} /></div>
              <div class="tkleiste" role="img" aria-label={t("dbgui-tk-leiste")} data-dbg="takte-leiste">
                {#each rbSegmente as g (g.nr + (g.name ?? ""))}<span class={segKlasse(g.nr)} class:rest={g.rest} style:flex-grow={g.takte} aria-label={`${g.rest ? t("dbgui-tk-leiste-rest") : (g.name ?? t("dbgui-tk-system"))}: ${g.takte.toLocaleString()} (${g.anteil.toFixed(1)} %)`}>{g.rest || g.anteil < 6 ? "" : g.nr}</span>{/each}
              </div>
              <div class="tkliste" role="group" aria-label={t("dbgui-tk-routinen")} data-dbg="takte-tabelle">
                <div class="tz tkh small dim"><span>{t("dbgui-tk-spalte-nr")}</span><span>{t("dbgui-tk-spalte-routine")}</span><span class="re">{t("dbgui-tk-spalte-aufrufe")}</span><span class="re">{t("dbgui-tk-spalte-takte")}</span><span class="re">{t("dbgui-tk-spalte-zeilen")}</span><span class="re">{t("dbgui-tk-spalte-anteil")}</span></div>
                {#each a.routinen as r, i (i)}
                  <button type="button" class="tz mono" class:on={dq.takteWahl === i} aria-pressed={dq.takteWahl === i} data-dbg="takte-zeile" onclick={() => { dq.takteWahl = i; if (r.zeile) void zumQuelltext(r.zeile.file, r.zeile.line); }}>
                    <span class="dim">{i < 6 ? i + 1 : ""}</span><span class="nm">{r.name ?? t("dbgui-tk-system")}</span><span class="re">{r.aufrufe}</span><span class="re">{r.takte.toLocaleString()}</span><span class="re">{(rasterzeilen(r.takte, 63) ?? 0).toFixed(1)}</span><span class="re">{prozent(r.takte, a.gezaehlt).toFixed(1)} %</span></button>
                {/each}
              </div>
              <p class="dim small hin">{t("dbgui-tk-hinweis")}</p>
              <p class="dim small hin" data-dbg="takte-puffer">{t("dbgui-tk-puffer", { puffer: vl.puffer ?? 8192, n: vn, anteil: tkAnteilPuffer })}</p>
              {#if a.luecken}<p class="warn small hin" data-dbg="takte-luecken">{t("dbgui-tk-luecken", { n: a.luecken })}</p>{/if}
            {/if}
          </div>
        {:else}
        <div class="code" class:zwei={dq.ansicht === "codedis" && hatQuelle}>
          {#if hatQuelle}<DebugQuelle />{/if}
          {#if dq.ansicht === "codedis" || !hatQuelle}<DebugDisasm {ohne} schmal={hatQuelle} />{/if}
        </div>
        {/if}
        </div>
        <section class="speicher" class:zu={!speicherOffen} class:gross={dq.unten === "verlauf" && speicherOffen} aria-label={t("dbgui-speicher")} data-tour="debug.ablage">
          <header class="sk"><Tooltip text={speicherOffen ? t("dbgui-unten-zu") : t("dbgui-unten-auf")}><button type="button" class="ibtn" aria-expanded={speicherOffen} aria-label={speicherOffen ? t("dbgui-unten-zu") : t("dbgui-unten-auf")} data-dbg="mem-auf" onclick={() => (dq.speicherManuell = !speicherOffen)}><Icon name={speicherOffen ? "chevd" : "chevr"} size={12} /></button></Tooltip>
            {#if bas}<button type="button" class="reiter" class:on={dq.unten === "variablen"} aria-pressed={dq.unten === "variablen"} data-dbg="tab-variablen" onclick={() => { dq.unten = "variablen"; dq.speicherManuell = true; }}>{t("dbgui-var-titel")}</button>
              <button type="button" class="reiter" class:on={dq.unten === "bverlauf"} aria-pressed={dq.unten === "bverlauf"} data-dbg="tab-bverlauf" onclick={() => { dq.unten = "bverlauf"; dq.speicherManuell = true; }}>{t("dbgui-rb-liste")}</button>{/if}
            <button type="button" class="reiter" class:on={dq.unten === "speicher"} aria-pressed={dq.unten === "speicher"} data-dbg="tab-speicher" onclick={() => { dq.unten = "speicher"; dq.speicherManuell = true; }}>{t("dbgui-speicher-titel")}</button>
            {#if dq.rueck.an}<button type="button" class="reiter" class:on={dq.unten === "verlauf"} aria-pressed={dq.unten === "verlauf"} data-dbg="tab-verlauf" onclick={() => { dq.unten = "verlauf"; dq.speicherManuell = true; }}>{t("dbgui-rb-liste")}</button>{/if}
            <button type="button" class="reiter" class:on={dq.unten === "stack"} aria-pressed={dq.unten === "stack"} data-dbg="tab-stack" onclick={() => { dq.unten = "stack"; dq.speicherManuell = true; }}>{t("dbgui-stack-tab")}</button>
            {#if speicherOffen && dq.unten === "variablen" && bas?.variablen.length}<span class="grow"></span><input class="inp adrf" type="search" data-dbg="var-filter" placeholder={t("dbgui-var-suchen")} aria-label={t("dbgui-var-suchen")} bind:value={dq.varFilter} />{/if}
            {#if speicherOffen && dq.unten === "speicher"}<span class="dim small mono">${hex(s.mem?.addr ?? 0, 4)}</span><span class="grow"></span>
              <Switch checked={dq.folgen} disabled={ohne} label={t("dbgui-folgen")} data={{ "data-dbg": "folgen" }} onchange={(on) => { dq.folgen = on; letzteFolge = ""; }} />
              {#if s.live}<button type="button" class="btn" data-dbg="mem-neu" onclick={() => void neuLesen(s.mem?.addr ?? 0x400)}>{t("dbgui-mem-neu")}</button>{/if}
              <input class="inp adrf" data-dbg="mem" placeholder={t("dbgui-mem-eingabe")} aria-label={t("dbgui-mem-eingabe")} bind:value={memText} onkeydown={(e) => { if (e.key === "Enter") { dq.folgen = false; void speicherAnzeigen(memText); } }} /><button type="button" class="btn" data-dbg="mem-los" onclick={() => { dq.folgen = false; void speicherAnzeigen(memText); }}>{t("dbgui-mem-los")}</button>{/if}
</header>
          {#if speicherOffen && dq.unten === "speicher" && folgeText}<p class="folge mono small" data-dbg="folge-text">{folgeText}</p>{/if}
          {#if speicherOffen && dq.unten === "variablen" && bas}
            <DebugVariablen b={bas} halt={halt} />
          {:else if speicherOffen && dq.unten === "bverlauf" && bas}
            <div class="stk" data-dbg="bverlauf" role="table" aria-label={t("dbgui-rb-liste")}>
              {#each [...bas.verlauf].reverse() as p, i (i)}
                <div class="bz mono" role="row" data-dbg="bverlauf-zeile"><span class="dim">{i === 0 ? t("dbgui-rb-jetzt") : `−${i}`}</span><span>{t("dbgui-basic-zeile", { n: p.nr })}, {t("dbgui-basic-anweisung", { n: p.anweisung })}</span><span class="dim">{#if p.datei}{@render dl(p.datei, p.zeile)}{/if}</span></div>
              {:else}<p class="dim small hin">{t("dbgui-basic-verlauf-leer")}</p>{/each}
              {#if bas.verlauf.length}<p class="dim small hin">{t("dbgui-basic-verlauf-hinweis")}</p>{/if}
            </div>
          {:else if speicherOffen && dq.unten === "verlauf"}
            <div class="rb" data-dbg="rueckblick-ablage">
              <p class="small rbhin dim" data-dbg="rb-nur-lesen">{t("dbgui-rb-nur-lesen")}</p>
              {#if s.running}<p class="dim small hin" data-dbg="rb-laeuft">{t("dbgui-rb-laeuft")}</p>
              {:else if s.verlauf?.fehler}<p class="warn small hin" role="alert" data-dbg="rb-fehler">{t("dbgui-rb-fehler", { text: s.verlauf.fehler })}</p>
              {:else if !vl || dq.laedt}<p class="dim small hin" data-dbg="rb-laedt">{t("dbgui-rb-laedt")}</p>
              {:else if !vn}<p class="dim small hin" data-dbg="rb-leer">{t("dbgui-rb-leer")}</p>
              {:else}
                <div class="rbregler"><Slider nur breite="flex" min={0} max={vn} value={dq.rueck.schritte} label={t("dbgui-rb-regler")} valuetext={t("dbgui-rb-kopf", { n: dq.rueck.schritte })} data={{ "data-dbg": "rb-regler" }} oninput={(n) => { dq.rueck.schritte = n; }} onkeydown={rbTaste} />
                  <span class="mono small" data-dbg="rb-stand">{schrittText(dq.rueck.schritte, t("dbgui-rb-jetzt"))}</span>
                  <button type="button" class="btn" data-dbg="rb-jetzt" disabled={dq.rueck.schritte === 0} onclick={() => { dq.rueck.schritte = 0; }}>{t("dbgui-rb-zurueck")}</button></div>
                <!-- svelte-ignore a11y_no_noninteractive_element_interactions --><div class="rbliste" role="group" aria-label={t("dbgui-rb-tabelle")} data-dbg="rb-liste" tabindex="-1" onkeydown={rbTaste}>
                  <div class="rz rkh small dim"><span>{t("dbgui-rb-spalte-schritt")}</span><span>{t("dbgui-rb-spalte-adresse")}</span><span>{t("dbgui-rb-spalte-befehl")}</span><span class="re">A</span><span class="re">{t("dbgui-rb-spalte-takt")}</span></div>
                  {#each rbListe as z, i (i)}
                    <button type="button" class="rz mono" class:on={dq.rueck.schritte === i + 1} aria-pressed={dq.rueck.schritte === i + 1} data-dbg="rb-zeile" data-schritt={i + 1} onclick={() => { dq.rueck.schritte = i + 1; }}>
                      <span class="dim">{schrittText(i + 1, "")}</span><span>${hex(z[0], 4)}</span><span class="nm">{z[7]}</span><span class="re">${hex(z[1], 2)}</span><span class="re dim">{z[6]}</span></button>
                  {/each}
                </div>
                <p class="dim small hin" data-dbg="rb-puffer">{vl.pufferBekannt ? t("dbgui-rb-puffer", { n: vn, puffer: vl.puffer ?? 8192 }) : t("dbgui-rb-puffer-vorgabe", { n: vn, puffer: vl.puffer ?? 8192 })}{vn > RB_ZEILEN ? ` ${t("dbgui-rb-nur-zeilen", { max: RB_ZEILEN })}` : ""}</p>
              {/if}
            </div>
          {:else if speicherOffen && dq.unten === "stack"}
            <div class="stk" data-dbg="rohstack" role="table" aria-label={t("dbgui-stack-tab")}>
              <div class="sz kopfz small dim" role="row"><span role="columnheader">{t("dbgui-stack-tab")}</span><span role="columnheader">{t("dbgui-stack-bytes")}</span><span role="columnheader">{t("dbgui-stack-bedeutung")}</span><span></span></div>
              {#each s.rohstack ?? [] as r (r.von)}
                <div class="sz mono" role="row" data-dbg="rohzeile"><span class="dim">${hex(r.von, 4)}{r.bis !== r.von ? `–$${hex(r.bis, 4)}` : ""}</span><span>{r.bytes.map((b) => hex(b, 2)).join(" ")}</span>
                  <span>{#if r.ziel !== undefined}→ ${hex(r.ziel, 4)} {r.name ?? ""}{/if}</span><span class={`st ${r.status}`}>{r.status === "jsr" ? t("dbgui-stack-jsr") : r.status === "system" ? t("dbgui-stack-system") : t("dbgui-stack-unklar")}</span></div>
              {:else}<p class="dim small hin">{t("dbgui-stapel-leer")}</p>{/each}
              <p class="dim small hin">{t("dbgui-stack-hinweis")}</p>
            </div>
          {:else if speicherOffen}
            <div class="mem mono" data-dbg="speicher" role="table" aria-label={t("dbgui-speicher")}>
              {#if !memSichtbar}<p class="dim small">{t("dbgui-laeuft-hinweis")}</p>{/if}
              {#each memSichtbar ? memZeilen : [] as z (z.addr)}
                <div class="mz" role="row"><span class="ad dim" role="rowheader">{hex(z.addr, 4)}</span>
                  <span class="hx">{#each z.b as b, i (i)}<i class:chg={z.prev.length && z.prev[i] !== b} class:zug={!!naechster && z.addr + i === naechster.addr} class:wr={!!naechster?.schreibt}>{hex(b, 2)}</i>{/each}</span>
                  <span class="as dim">{z.b.map(asc).join("")}</span></div>
              {/each}
            </div>
            {#if ohne}<p class="dim small hin" data-dbg="folgen-gesperrt">{t("dbgui-folgen-gesperrt")}</p>{/if}
            {#if s.live}<p class="dim small hin" data-dbg="mem-hinweis">{t("dbgui-mem-live")}</p>{/if}
          {/if}
        </section>
      </div>
    {/if}
  {/snippet}

  {#snippet seite()}
    {#if !s}
      <Kasten titel={t("dbgui-ziel")} art="info"><p class="small" data-dbg="ziel">{ui.project?.systems.join(" · ")}{#if bau.targets} <span class="dim">· {bau.targets.name}</span>{/if}</p></Kasten>
    {:else}
      <Kasten titel={dq.rueck.an ? t("dbgui-rb-bildschirm-jetzt") : t("dbgui-bildschirm")} art="info">
        {#if bildAus}<div class="gesperrt" data-dbg="bild-kein"><b>{t("dbgui-bild-kein-geraet")}</b><span class="dim">{t("dbgui-bild-kein-geraet-text")}</span></div>{:else}
          {#if dq.ansicht !== "bild"}<div class="bild" data-dbg="bild-klein">{#if dbg.frame}<DebugBild />{:else}<span class="dim small">{t("dbgui-bild-leer")}</span>{/if}</div>{/if}
          {#if s.frame!.error}<p class="warn small" role="alert">{s.frame!.error}</p>{/if}
          {#if dbg.frame && dq.ansicht !== "bild"}<p class="mono small" data-dbg="strahl-zeile">{#if strahlInfo}{t("dbgui-strahl-zeile", { zeile: strahlInfo.line, zyklus: strahlInfo.cycle })}{:else}<span class="dim">{s.running ? t("dbgui-strahl-laeuft") : spB?.gesperrt ? spB.text : !s.frame?.geo ? t("dbgui-strahl-nicht") : ""}</span>{/if}</p>{/if}
          <div class="row"><button type="button" class="btn" data-dbg="bild-neu" onclick={() => void bildHolen()}>{t("dbgui-bild-aktualisieren")}</button>
            <button type="button" class="btn" data-dbg="bild-vergroessern" aria-pressed={dq.ansicht === "bild"} onclick={() => bildAnsicht(dq.ansicht !== "bild")}>{dq.ansicht === "bild" ? t("dbgui-bild-verkleinern") : t("dbgui-bild-vergroessern")}</button>
            <button type="button" class="btn" aria-expanded={bildMehr} data-dbg="bild-mehr" onclick={() => (bildMehr = !bildMehr)}>{t("dbgui-bild-mehr")}</button></div>
          <Switch checked={dq.strahl} disabled={!s.frame?.geo} label={t("dbgui-strahl-anzeigen")} data={{ "data-dbg": "strahl-an" }} onchange={(on) => { dq.strahl = on; }} />
          {#if bildMehr}<Switch checked={dbg.auto} label={t("dbgui-bild-auto")} onchange={(on) => void bildModus(on, dbg.slow)} />
          <Switch checked={dbg.slow} label={t("dbgui-bild-live")} onchange={(on) => void bildModus(dbg.auto, on)} />
          <Switch checked={dbg.zeitPc} disabled={!!zeitPcGrund() || !dbg.slow} label={t("dbgui-zeit-pc")} hinweis={zeitPcGrund() ?? (dbg.slow ? "" : t("dbgui-zeit-pc-grund-aus"))} data={{ "data-dbg": "zeit-pc" }} onchange={(on) => void bildModus(dbg.auto, dbg.slow, on)} />
          {#if s.frame!.sources.length > 1}<Auswahl value={bildQ} label={t("dbgui-bild-quelle")} data={{ "data-dbg": "bild-quelle" }} onchange={(v) => { bildQ = Number(v); void bildQuelle(bildQ); }} optionen={s.frame!.sources.map((q, i) => ({ id: i, label: q }))} />{/if}
          {#if s.frame!.canText}<div class="feld"><label class="small dim" for="dbg-text">{t("dbgui-text-eingabe")}</label><div class="row"><input class="inp" id="dbg-text" data-dbg="text" bind:value={sendText} onkeydown={(e) => { if (e.key === "Enter") { void textSenden(sendText); sendText = ""; } }} /><button type="button" class="btn" data-dbg="text-senden" onclick={() => { void textSenden(sendText); sendText = ""; }}>{t("dbgui-text-senden")}</button></div></div>{/if}
          {/if}
        {/if}
      </Kasten>
      {#if bas && imB}
        <Kasten titel={t("dbgui-var-titel")} art="info">
          <DebugVariablen b={bas} kompakt halt={halt} oeffnen={() => { dq.unten = "variablen"; dq.speicherManuell = true; }} />
        </Kasten>
      {/if}
      {#if dq.ansicht === "bild" && !bildAus}
        <Kasten titel={t("dbgui-strahl-titel")} art="info">
          {#if strahlInfo && strahlBereich}
            <dl class="kv" data-dbg="strahl-kasten">
              <dt>{t("dbgui-strahl-zeile-lbl")}</dt><dd class="mono">{strahlInfo.line} {t("dbgui-von")} {strahlInfo.lines}</dd>
              <dt>{t("dbgui-strahl-zyklus-lbl")}</dt><dd class="mono">{strahlInfo.cycle} {t("dbgui-von")} {strahlInfo.perLine}</dd>
              <dt>{t("dbgui-strahl-seit")}</dt><dd class="mono">{(strahlInfo.line * strahlInfo.perLine + strahlInfo.cycle).toLocaleString()} {t("dbgui-takte")}</dd>
              <dt>{t("dbgui-strahl-bereich")}</dt><dd>{strahlBereich.bereich === "oben" ? t("dbgui-bereich-oben") : strahlBereich.bereich === "unten" ? t("dbgui-bereich-unten") : t("dbgui-bereich-text", { z: strahlBereich.textzeile ?? 0 })}</dd>
            </dl>
            <p class="dim small">{t("dbgui-strahl-alt")}</p>
          {:else}<p class="dim small" data-dbg="strahl-kasten-leer">{s.running ? t("dbgui-strahl-laeuft") : spB?.gesperrt ? spB.text : !s.frame?.geo ? t("dbgui-strahl-nicht") : t("dbgui-strahl-keiner")}</p>{/if}
        </Kasten>
        <Kasten titel={dq.bildZeiger || !dq.bildWahl ? t("dbgui-unter-zeiger") : t("dbgui-gewaehlt")} art="info">
          {#if !dbg.frame?.vic || !dbg.frame.geo}<p class="dim small" data-dbg="was-nicht">{spW?.gesperrt ? spW.text : t("dbgui-was-nicht")}</p>
          {:else if !bildInfo}<p class="dim small" data-dbg="was-hinweis">{t("dbgui-was-hinweis")}</p>
          {:else}
            <dl class="kv" data-dbg="was-liegt">
              <dt>{t("dbgui-pixel")}</dt><dd class="mono">x {bildPunkt!.x} · y {bildPunkt!.y}</dd>
              <dt>{t("dbgui-strahl-zeile-lbl")}</dt><dd class="mono">{bildInfo.rasterzeile} (${hex(bildInfo.rasterzeile, 2)})</dd>
              {#if bildInfo.bereich === "text"}
                <dt>{t("dbgui-zelle")}</dt><dd class="mono">{t("dbgui-zelle-wert", { spalte: bildInfo.spalte ?? 0, zeile: bildInfo.zeile ?? 0 })}</dd>
                <dt>{bildInfo.modus === "bitmap" || bildInfo.modus === "mehrfarbbitmap" ? t("dbgui-farbbyte") : t("dbgui-zeichen")}</dt><dd class="mono">${hex(bildInfo.code ?? 0, 2)}</dd>
                <dt>{t("dbgui-bildschirm")}</dt><dd class="mono">${hex(bildInfo.bildschirmAdresse ?? 0, 4)}</dd>
                <dt>{t("dbgui-farb-ram")}</dt><dd class="mono">${hex(bildInfo.farbAdresse ?? 0, 4)} = {farbText(bildInfo.farbe ?? 0)}</dd>
                <dt>{bildInfo.modus === "bitmap" || bildInfo.modus === "mehrfarbbitmap" ? t("dbgui-bitmap-bei") : t("dbgui-zeichenform")}</dt><dd class="mono">${hex(bildInfo.formAdresse ?? 0, 4)}{bildInfo.formRom ? ` · ${t("dbgui-zeichen-rom")}` : ""}</dd>
              {:else}
                <dt>{t("dbgui-bereich")}</dt><dd>{t("dbgui-rand")} · {farbText(bildInfo.rahmenFarbe)}</dd>
              {/if}
              <dt>{t("dbgui-modus")}</dt><dd>{t(`dbgui-modus-${bildInfo.modus}`)}</dd>
              <dt>{t("dbgui-sprites-hier")}</dt><dd class="mono">{bildInfo.sprites.length ? bildInfo.sprites.map((p) => `${p.n} (x ${p.x}, y ${p.y}, ${t("dbgui-zeiger")} $${hex(p.zeiger, 2)} → $${hex(p.daten, 4)})`).join("; ") : t("dbgui-keine")}</dd>
            </dl>
            {#if dq.bildWahl && !dq.bildZeiger && beobachtAdressen(bildInfo).length}
              <div class="row"><button type="button" class="btn pri" data-dbg="bild-beobachten" disabled={!s.caps?.watch} onclick={() => void beobachteBild()}>{t("dbgui-bild-halte-aenderung")}</button>
                <button type="button" class="btn" data-dbg="bild-im-speicher" onclick={bildImSpeicher}>{t("dbgui-bild-im-speicher")}</button></div>
              {#if bildMeldung}<p class="small" role="status" data-dbg="bild-beobachtet">{bildMeldung}</p>{/if}
            {/if}
          {/if}
          <p class="dim small" data-dbg="was-grenze">{t("dbgui-was-grenze")}</p>
        </Kasten>
      {/if}
      {#if spT && !imB}
        <Kasten titel={spT.gesperrt ? t("dbgui-tk-kasten-gesperrt") : t("dbgui-tk-kasten-titel")} art="info">
          {#if spT.gesperrt}
            <div class="gesperrt" data-dbg="sperre" data-funktion="takte"><b>{nurVice ? t("dbgui-tk-gesperrt-titel") : t("dbgui-tk-gesperrt-geraet-titel")}</b><span>{spT.text}</span><span class="dim">{gesperrtText}</span>
              {#if nurVice}<div class="row"><button type="button" class="btn" data-dbg="vice-einrichten" onclick={() => void runCommand("assistent_emulatoren")}>{t("dbgui-vice-einrichten")}</button></div>{/if}</div>
          {:else if ohne}<p class="dim small">{t("dbgui-nicht-verfuegbar")}</p>
          {:else if !halt}<p class="dim small" data-dbg="takte-kasten-laeuft">{t("dbgui-tk-kasten-laeuft")}</p>
          {:else}
            {#if spT.hinweis}<p class="warn small" data-dbg="sperre-hinweis">{spT.text}</p>{/if}
            <dl class="kv" data-dbg="takte-kasten">
              <dt>{t("dbgui-tk-seit-halt")}</dt><dd class="mono" data-dbg="takte-seit">{tkSeit === null ? "–" : t("dbgui-tk-seit-halt-wert", { takte: tkSeit.toLocaleString() })}</dd>
              {#if dq.takt.jetzt !== null}<dt>{t("dbgui-tk-zaehler")}</dt><dd class="mono">{dq.takt.jetzt.toLocaleString()}</dd>{/if}
            </dl>
            {#if tkSeit === null}<p class="dim small">{t("dbgui-tk-seit-halt-nochnicht")}</p>{:else if vl?.endeGenau === false}<p class="dim small" data-dbg="takte-genau">{t("dbgui-tk-genau")}</p>{/if}
            {#if dq.ansicht !== "takte"}<div class="row"><button type="button" class="btn" data-dbg="takte-ansehen" onclick={() => takteAnsicht(true)}>{t("dbgui-tk-ansehen")}</button></div>{/if}
          {/if}
        </Kasten>
      {/if}
      {#if rbEintrag && rbVor}
        <Kasten titel={t("dbgui-rb-cpu-damals")} art="info">
          <p class="small mono" data-dbg="rb-damals-befehl">{t("dbgui-rb-vor-befehl", { befehl: rbEintrag[7] })}</p>
          <div class="regs" data-dbg="rb-regs">{#each [["PC", rbVor.pc, 4], ["A", rbVor.a, 2], ["X", rbVor.x, 2], ["Y", rbVor.y, 2], ["SP", rbVor.sp, 2]] as r (r[0])}<div class="rg"><span class="dim">{r[0]}</span><b class="mono">${hex(r[1] as number, r[2] as number)}</b></div>{/each}</div>
          <div class="flags" role="group" aria-label={t("dbgui-flags")}>{#each flags as f, i (i)}<span class="fl" class:on={f !== "-" && !!((rbVor.flags >> (7 - i)) & 1)} aria-label={`${f} ${((rbVor.flags >> (7 - i)) & 1) ? 1 : 0}`}>{f === "-" ? "-" : f.toLowerCase()}</span>{/each}</div>
          <span class="kapitel">{t("dbgui-rb-danach")}</span>
          {#if rbAender.length}<p class="mono small" data-dbg="rb-aenderungen">{rbAender.map((x) => `${x.name} ${x.von} → ${x.nach}`).join(" · ")}</p>{:else}<p class="dim small">{t("dbgui-rb-danach-nichts")}</p>{/if}
          {#if !rbZeile}<p class="dim small" data-dbg="rb-ohne-zeile">{t("dbgui-rb-ohne-zeile")}</p>{/if}
        </Kasten>
      {/if}
      {#if halt && dq.zugriffe.length && !imB}
        <Kasten titel={t("dbgui-zugriffe")} art="info">
          <ul class="zugriffe" data-dbg="zugriffe">{#each dq.zugriffe as z, i (i)}<li class="mono small"><span>{z.text}</span><span class:warn={z.schreibt}>{z.schreibt ? "W" : "R"} ${hex(z.addr, 4)}</span></li>{/each}</ul>
        </Kasten>
      {/if}
      {#if imB}<button type="button" class="btn" aria-expanded={dq.basicMaschine} data-dbg="basic-maschine" onclick={() => (dq.basicMaschine = !dq.basicMaschine)}>{t(dq.basicMaschine ? "dbgui-basic-maschine-aus" : "dbgui-basic-maschine-an")}</button>{/if}
      {#if !imB || dq.basicMaschine}
      <Kasten titel={t("dbgui-cpu")} art="info" tour="debug.cpu">
        <h4 class="sr-only">{t("dbgui-register")}</h4>
        {#if ohne}<p class="dim small" data-dbg="register-nicht">{t("dbgui-nicht-verfuegbar")}</p><span class="kapitel">{t("dbgui-stapel")}</span><p class="dim small">{t("dbgui-nicht-verfuegbar")}</p>{:else if !halt}<p class="dim small">{t("dbgui-laeuft-hinweis")}</p>{:else}
          <div class="regs" data-dbg="register">{#each reg as r, i (r[0])}<div class="rg" class:chg={geaendert(i)}><span class="dim">{r[0]}</span><b class="mono" data-dbg={`reg-${r[0].toLowerCase()}`}>${hex(r[1], r[2])}</b></div>{/each}</div>
          {@const rg = s.regs!}
          <div class="flags" role="group" aria-label={t("dbgui-flags")} data-dbg="flags">{#each flags as f, i (i)}<span class="fl" class:on={f !== "-" && !!((rg.flags >> (7 - i)) & 1)} class:chg={!!rg.prev && !!(((rg.prev[5] ?? 0) ^ rg.flags) >> (7 - i) & 1)} aria-label={`${f} ${((rg.flags >> (7 - i)) & 1) ? 1 : 0}`}>{f === "-" ? "-" : f.toLowerCase()}</span>{/each}</div>
          {#if rg.extra.length}<p class="mono small dim">{rg.extra.map((e) => `${e.name} ${e.value.toString(16).toUpperCase()}`).join("  ")}</p>{/if}
          <span class="kapitel">{t("dbgui-stapel")}</span>
          <div class="stack mono" data-dbg="stapel">{#each s.stack ?? [] as b, i (i)}<div><span class="dim">${hex(0x100 + rg.sp + 1 + i, 4)}</span> <b>${hex(b, 2)}</b></div>{:else}<span class="dim small">{t("dbgui-stapel-leer")}</span>{/each}</div>
        {/if}
      </Kasten>
      <Kasten titel={t("dbgui-chips")} art="info">
        <div class="chipsw" data-dbg="chips-wahl">{#each dbg.chipInfo as c (c.id)}<span class="small"><Ankreuzfeld checked={dbg.chipSel.includes(c.id)} label={c.name} data={{ "data-dbg": "chip-an", "data-c": c.id }} onchange={(an) => chipWahl(c.id, an)} /></span>{:else}<span class="dim small">{t("dbgui-chips-keine")}</span>{/each}</div>
        {#each dbg.chipInfo.filter((c) => dbg.chipSel.includes(c.id)) as c (c.id)}
          <div class="chip-fenster" data-dbg="chip" data-c={c.id} role="table" aria-label={c.name}>
            <div class="small"><b>{c.name}</b></div>
            {#each c.regs as r (r.addr + r.name)}{@const v = chipWert(r.addr)}
              <div class="cr mono" role="row" use:hinweis={r.doc}><span class="dim">${hex(r.addr, 4)}</span><span class="grow">{r.name}</span><span data-dbg="chip-wert">{v === null ? "–" : `$${hex(v, 2)}`}</span></div>
            {/each}
          </div>
        {/each}
      </Kasten>
      {/if}
    {/if}
  {/snippet}

  {#snippet fuss()}
    {#if s}<span data-dbg="fuss-ort">{kurzOrt || (halt ? `$${hex(s.regs!.pc, 4)}` : "")}</span><span data-dbg="fuss-status" role="status">{status}</span>{#if dq.rueck.an && dq.rueck.schritte > 0}<span data-dbg="fuss-rueck" aria-live="polite">{t("dbgui-rb-fuss", { k: dq.rueck.schritte, n: vn })}</span>{/if}{#if dq.ansicht === "bild" && bildInfo}<span data-dbg="fuss-bild" aria-live="polite">{t("dbgui-fuss-bild", { zeile: bildInfo.rasterzeile, zyklus: bildInfo.zyklus })}</span>{/if}{:else}<span role="status">{t("dbgui-keine-sitzung")}</span>{/if}
  {/snippet}
</Rahmen>

<Dialog bind:open={momentOffen} title={t("dbgui-moment")}>
  {#if ohne}<p class="dim small" data-dbg="moment-nicht">{t("dbgui-nicht-verfuegbar")}</p>{:else if !halt}<p class="dim small">{t("dbgui-moment-halt")}</p>{:else}
    <div class="moment">
      <button type="button" class="btn" data-dbg="erkennen" onclick={() => void momentErkennen()}>{t("dbgui-erkennen")}</button>
      {#if s?.detected?.error}<p class="warn small" role="alert">{s.detected.error}</p>
      {:else if s?.detected}{@const d = s.detected}
        <div class="small" data-dbg="erkannt">
          <div class="mono">{d.mode || d.system} · {t("dbgui-bildschirm-bei")} ${hex(d.screen ?? 0, 4)}</div>
          <div class="mono dim">{d.charset != null ? t("dbgui-zeichensatz-bei", { a: hex(d.charset, 4) }) : d.romOff != null ? t("dbgui-zeichensatz-rom") : t("dbgui-zeichensatz-unbekannt")}{d.charsetMulticolor ? " · " + t("dbgui-mehrfarbig") : ""}</div>
          <div class="mono dim">{t("dbgui-sprites-n", { n: d.sprites ?? 0 })}</div>
          {#each d.notes ?? [] as n (n)}<div class="dim">{n}</div>{/each}
        </div>
        <Switch bind:checked={snapSprites} label={t("dbgui-moment-sprites")} />
        <Switch bind:checked={snapTiles} label={t("dbgui-moment-kacheln")} />
        {#if d.romOff != null && d.charset == null}<Switch bind:checked={snapRom} label={t("dbgui-moment-rom")} />{/if}
        <input class="inp" data-dbg="snap-name" aria-label={t("dbgui-moment-name")} bind:value={snapName} />
        <button type="button" class="btn pri" data-dbg="snap-sichern" onclick={() => void momentSichern({ name: snapName, sprites: snapSprites, tiles: snapTiles, rom: snapRom })}>{t("dbgui-moment-sichern")}</button>
      {/if}
    </div>
  {/if}
</Dialog>

<style>
  .kapitel { margin: 0; }
  .lk { display: flex; align-items: center; justify-content: space-between; gap: var(--s-2); }
  .eintraege { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--s-1); }
  .pt { display: flex; align-items: center; gap: var(--s-2); padding: var(--s-1) var(--s-2); border-radius: var(--r-ctl); min-width: 0; }
  .pt:not(.dim) { background: var(--raise); }
  .was { flex: 1; min-width: 0; display: flex; flex-direction: column; font-size: var(--fs-3); overflow: hidden; }
  .was .mono, .nm { overflow-wrap: anywhere; }   /* nichts abschneiden: lange Namen brechen um (dev#84) */
  .dl { display: flex; min-width: 0; white-space: nowrap; font-family: var(--font-mono); }   /* Datei:Zeile: der Dateiname weicht mit „…“, die Zeilennummer bleibt immer lesbar (dev#84) */
  .dl .dn { flex: 0 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; } .dl .dz { flex: none; }
  .ebene { display: flex; gap: var(--s-2); align-items: center; width: 100%; text-align: left; background: none; border: 1px solid transparent; border-radius: var(--r-ctl); padding: var(--s-1) var(--s-2); color: var(--text); }
  .ebene:hover { background: var(--hover); } .ebene.on { border-color: var(--accent); background: var(--accentbg); } .idx { width: 12px; font-size: var(--fs-2); }
  .art { font-size: var(--fs-1); text-transform: uppercase; color: var(--accent2); min-width: 48px; }
  .form { display: flex; flex-direction: column; gap: var(--s-2); } .inp { width: 100%; } .inp.adrf { width: 150px; }
  .feld { display: flex; flex-direction: column; gap: var(--s-1); }
  .row { display: flex; gap: var(--s-2); flex-wrap: wrap; align-items: center; }
  .small { font-size: var(--fs-2); margin: 0; } .dim { color: var(--dim); } .warn { color: var(--warn); } .err { color: var(--err); } .grow { flex: 1; }
  .blank { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: var(--s-2); color: var(--dim); text-align: center; padding: var(--s-4); }
  .blank h2 { color: var(--text); font-size: var(--fs-5); } .blank p { max-width: 460px; }
  .flaeche { flex: 1; min-height: 0; display: flex; flex-direction: column; gap: var(--s-2); padding: var(--s-2); min-width: 0; }
  .oben { flex: 1 1 0; min-height: min(96px, calc(100% - 44px)); overflow: auto; display: flex; flex-direction: column; gap: var(--s-2); }
  .oben.knapp { min-height: 0; }   /* Verlaufsliste: ihr gehört bei kleiner Höhe der Platz */
  .oben > .code, .oben > .takteflaeche, .oben > .bildflaeche { min-height: clamp(56px, 100%, 96px); }   /* mindestens Kopf und eine Zeile Quelltext */
  .oben > .hin, .oben > .gesperrt { flex: none; }
  .niedrig { padding: var(--s-1); gap: var(--s-1); }
  .niedrig :global(.qk) { padding-top: var(--s-1); padding-bottom: var(--s-1); } .niedrig :global(.qliste) { padding: 0; }
  .hin { padding: 0 var(--s-1); }
  .hin-exp { padding: 0 var(--s-3); }   /* Textblock mit Einzug wie der Kartenkopf darunter */
  .code { flex: 1; display: flex; gap: var(--s-2); min-width: 0; }
  .code.zwei > :global(*) { flex: 1 1 0; }
  @media (max-width: 1000px) { .code.zwei { flex-direction: column; } .oben > .code.zwei { min-height: 140px; } }
  .speicher { flex: 0 1 auto; background: var(--codebg); border: 1px solid var(--line); border-radius: var(--r-card); display: flex; flex-direction: column; max-height: 210px; min-height: 0; overflow: auto; }
  .speicher:not(.zu) { min-height: 36px; }   /* die Kopfzeile der Ablage bleibt, ihr Inhalt rollt; bricht die Kopfzeile um, rollt die Ablage als Ganzes */
  .speicher.zu { flex: none; max-height: none; }
  .speicher.gross { max-height: min(300px, 80%); }
  @media (max-height: 520px) { .speicher.gross { max-height: calc(100% - 28px); } }   /* bei kleiner Höhe gehört der Platz der Liste, vom Quelltext bleibt eine Zeile */
  .rb { display: flex; flex-direction: column; min-height: 0; flex: 1; overflow: auto; padding: var(--s-1) var(--s-3) var(--s-2); gap: var(--s-1); }
  .rbhin { margin: 0; } .rbregler { display: flex; align-items: center; gap: var(--s-3); flex: none; }
  .rbliste { flex: 1 1 84px; min-height: 84px; } .tkliste { flex: 1 1 140px; min-height: 96px; } .rbliste, .tkliste { overflow: auto; display: flex; flex-direction: column; border-top: 1px solid var(--line); }   /* in der Codefläche trennt eine Linie, kein zweiter Rahmen (DESIGN 11.29) */
  .rz, .tz { display: grid; align-items: center; gap: var(--s-3); min-height: var(--zeile-ablage); box-sizing: border-box; padding: 0 var(--s-2); font-size: var(--fs-3); text-align: left; background: none; border: 0; border-left: 3px solid transparent; color: var(--text); font-family: inherit; }
  .rz { grid-template-columns: 52px 56px minmax(0, 1fr) 36px 52px; } .tz { grid-template-columns: 32px minmax(0, 1fr) 64px 88px 64px 64px; }
  button.rz:hover, button.tz:hover { background: var(--hover); } .rz.on, .tz.on { background: var(--accentbg); border-left-color: var(--accent); font-weight: 600; }
  .rkh, .tkh { position: sticky; top: 0; background: var(--codebg); text-transform: uppercase; font-size: var(--fs-1); } .re { text-align: right; }
  .nm { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .takteflaeche { flex: 1; display: flex; flex-direction: column; gap: var(--s-2); overflow: auto; }
  .tkkopf { display: flex; align-items: center; gap: var(--s-3); flex-wrap: wrap; }
  .tkleiste { display: flex; height: 22px; flex: none; border: 1px solid var(--line2); border-radius: var(--r-ctl); overflow: hidden; gap: 1px; background: var(--line2); /* design-ok: 1-px-Trennlinie zwischen den Segmenten der Takteleiste (Datenfarben), keine Abstandsstufe */ }
  .tkleiste .tks { display: flex; align-items: center; justify-content: center; font-size: var(--fs-2); font-weight: 700; color: var(--bg); min-width: 2px; flex-basis: 0; overflow: hidden; }
  .tks.c0 { background: var(--accent); } .tks.c1 { background: var(--ok); } .tks.c2 { background: var(--warn); } .tks.c3 { background: var(--accent2); } .tks.c4 { background: var(--dim); } .tks.c5 { background: var(--faint); } .tks.c6 { background: var(--line2); }
  .tks.rest { background: repeating-linear-gradient(45deg, var(--line2), var(--line2) 4px, var(--codebg) 4px, var(--codebg) 8px); }
  .sk { display: flex; flex-wrap: wrap; flex: none; align-items: center; gap: var(--s-2); padding: var(--s-1) var(--s-3); border-bottom: 1px solid var(--line); min-height: 34px; }
  .speicher.zu .sk { border-bottom: 0; }
  .reiter { display: inline-flex; align-items: center; gap: var(--s-1); background: none; border: 0; border-bottom: 2px solid transparent; color: var(--dim); font-weight: 600; font-size: var(--fs-3); padding: var(--s-1); }
  .reiter.on { color: var(--text); border-bottom-color: var(--accent); }
  .stk { text-align: left; overflow: auto; padding: var(--s-1) var(--s-3); min-height: 0; }
  .sz { display: grid; grid-template-columns: 110px 90px minmax(0, 1fr) 110px; gap: var(--s-3); font-size: var(--fs-3); min-height: var(--zeile-ablage); box-sizing: border-box; align-items: center; }
  .sz.kopfz { text-transform: uppercase; letter-spacing: 0.06em; font-size: var(--fs-1); }
  .bz { display: grid; grid-template-columns: 56px minmax(0, 1fr) minmax(0, 1fr); gap: var(--s-3); font-size: var(--fs-3); min-height: var(--zeile-ablage); box-sizing: border-box; align-items: center; }
  .st { justify-self: end; font-size: var(--fs-1); padding: 0 var(--s-2); border: 1px solid var(--line2); border-radius: var(--r-pill); color: var(--dim); }
  .st.jsr { border-color: var(--ok); color: var(--ok); }
  .mem { overflow: auto; padding: var(--s-2) var(--s-3); font-size: var(--fs-3); min-height: 0; }
  .mz { display: grid; grid-template-columns: 44px minmax(0, 1fr) 16ch; gap: var(--s-3); align-items: center; min-height: var(--zeile-ablage); }
  @media (max-width: 1100px) { .mz { grid-template-columns: 44px minmax(0, 1fr); } .as { display: none; } }
  .hx { display: flex; gap: var(--s-2); white-space: nowrap; } .hx i { font-style: normal; } .hx i.zug { outline: 1px solid var(--accent); border-radius: 2px; background: var(--accentbg); } .hx i.zug.wr { outline-color: var(--warn); background: none; color: var(--warn); font-weight: 700; }
  .gesperrt { display: flex; flex-direction: column; gap: var(--s-1); padding: var(--s-2) var(--s-3); border: 1px dashed var(--line2); border-radius: var(--r-ctl); font-size: var(--fs-2); }
  .gesperrt.hbox { flex: none; background: var(--codebg); }
  .zugriffe { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--s-1); } .zugriffe li { display: flex; justify-content: space-between; gap: var(--s-2); }
  .folge { margin: 0; flex: none; padding: var(--s-1) var(--s-3); color: var(--warn); overflow-wrap: anywhere; }
 .hx i.chg { color: var(--warn); font-weight: 700; }
  .regs { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: var(--s-1); }
  .rg { display: flex; flex-direction: column; align-items: center; background: var(--card); border: 1px solid var(--line); border-radius: var(--r-ctl); padding: var(--s-1); font-size: var(--fs-2); }
  .rg b { font-size: var(--fs-3); } .rg.chg { border-color: var(--warn); } .rg.chg b { color: var(--warn); }
  .flags { display: flex; gap: var(--s-1); } .fl { flex: 1; text-align: center; font-size: var(--fs-2); padding: var(--s-1) 0; border-radius: var(--r-sm); border: 1px solid var(--line); color: var(--faint); }
  .fl.on { background: var(--accentbg); color: var(--accent2); border-color: var(--accent); font-weight: 700; } .fl.chg { border-color: var(--warn); }
  .stack { font-size: var(--fs-2); display: flex; flex-direction: column; gap: 0; max-height: 120px; overflow: auto; }
  .bild { background: var(--canvas); border-radius: var(--r-ctl); padding: var(--s-1); display: flex; justify-content: center; min-height: 48px; align-items: center; }
  .bildflaeche { flex: 1; display: flex; align-items: center; justify-content: center; background: var(--canvas); border-radius: var(--r-card); padding: var(--s-2); }
  .kv { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: var(--s-1) var(--s-3); margin: 0; font-size: var(--fs-3); } .kv dt { color: var(--dim); } .kv dd { margin: 0; text-align: right; overflow-wrap: anywhere; }
  .chipsw { display: flex; flex-wrap: wrap; gap: var(--s-1) var(--s-3); }
  .chip-fenster { max-height: 240px; overflow: auto; border-top: 1px solid var(--line); padding: var(--s-2) 0 0; }   /* im Kasten trennt eine Linie, kein zweiter Rahmen (DESIGN 11.6) */
  .cr { display: flex; align-items: center; gap: var(--s-2); min-height: var(--zeile-ablage); font-size: var(--fs-2); }
  .moment { display: flex; flex-direction: column; gap: var(--s-2); min-width: 300px; }
  .sr-only { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }
</style>
