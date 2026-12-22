<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { basic, basicKette, dbg, dq, hex, imBasic, nurSitzung, zeileUmschalten, zeitlupe, zumQuelltext } from "../debug.svelte";
  import { hinweis } from "../tip";
  import { alleHaltepunkte, alleLesezeichen } from "../editor.svelte";
  import { randCss } from "../cm";
  import { vorschau, type Wert } from "../debugwerte";
  import { zeileVor, zeilenTakte } from "../rueckblick";
  import { t } from "../i18n.svelte";
  // Quelltext als Hauptansicht des Debuggers (Konzept E1, Idee 1): die Datei des Halts mit Zeilennummern, Pfeil an der Ausführungszeile und der Färbung des Kerns.
  // Der Rand ist der des Code-Editors (DESIGN 6.2, Variante V1): Zeilennummer rechtsbündig am Code, Haltepunkt als Kapsel, Lesezeichen als Unterstrich, Debug-Pfeil links der Nummer;
  // die Regeln kommen aus `cm.ts` (`randCss`), nicht aus einer eigenen Kopie. Nur lesen; ein Klick auf eine Zeile wählt sie (die Disassembly daneben zeigt dieselbe Stelle), ein Klick auf die Nummer setzt oder löscht einen Haltepunkt.
  const STIL = "vc-rand-quelle";
  if (typeof document !== "undefined" && !document.getElementById(STIL)) { const e = document.createElement("style"); e.id = STIL; e.textContent = randCss(".qz .nr"); document.head.appendChild(e); }
  const s = $derived(dbg.s);
  const rel = $derived(dq.rel);
  // Ebene der Aufrufkette: 0 = Haltestelle (PC), sonst die Zeile des Aufrufs in der gewählten Ebene
  // im BASIC kommt die Kette aus den offenen GOSUB und FOR, sonst aus den Rücksprungadressen
  const bas = $derived(imBasic() ? basic() : null);
  const kette = $derived(bas ? basicKette(bas).map((k) => ({ name: k.art === "gosub" ? "GOSUB" : k.art === "for" ? "FOR" : null, line: k.pos?.datei ? { file: k.pos.datei, line: k.pos.zeile } : null })) : (s?.kette ?? []));
  const eb = $derived(dq.ebene > 0 && kette[dq.ebene] ? kette[dq.ebene]! : null);
  /** Spalten der Anweisung an der markierten Zeile */
  // Rückblick (nur lesen): die Zeile des gewählten Befehls von damals, solange nicht „jetzt“ gewählt ist
  const rueck = $derived(dq.rueck.an && dq.rueck.schritte > 0);
  const spalte = $derived(!bas || rueck || s?.running ? null : (basicKette(bas)[dq.ebene]?.pos?.spalte ?? null));
  const ziel = $derived(rueck ? zeileVor(dbg.verlauf, dq.rueck.schritte) : eb ? eb.line : s && !s.running ? s.ort : null);
  const aktuell = $derived(ziel && ziel.file === rel ? ziel.line : 0);
  // Zeitlupe (dev#158): Stichprobe des PC, kein Halt. Eigene, hohle Darstellung (gestrichelter Rahmen, kein Balken, kein Pfeil); die Quelle wechselt dafür nicht die Datei
  const zl = $derived(zeitlupe());
  const zeitZeile = $derived(zl?.ort && zl.ort.file === rel ? zl.ort.line : 0);
  const zeitText = $derived(!zl ? "" : zeitZeile ? t("dbgui-zeit-marke") : zl.ort ? t("dbgui-zeit-marke-datei", { datei: zl.ort.file.slice(zl.ort.file.lastIndexOf("/") + 1), n: zl.ort.line }) : t("dbgui-zeit-marke-ohne", { pc: hex(zl.pc, 4) }));
  const marke = $derived(rueck || (bas && !eb) ? "" : eb ? eb.name ?? "" : !s || s.running || !s.ort || s.ort.file !== rel ? "" : (s.disasm?.find((d) => d.line?.file === rel && d.line.line === s.ort!.line && d.label)?.label ?? s.disasm?.find((d) => d.addr === s.regs?.pc)?.label ?? ""));
  /** Wert an der Zeile: Wirkung eines eigenen Schritts, an der PC-Zeile die Vorschau (Verzweigung, Schreibwert) */
  function wert(n: number): (Wert & { vorschau?: boolean; hier?: boolean }) | null {
    if (rueck) return null;
    if (eb) return n === aktuell ? { text: t("dbgui-ret-hier"), geaendert: false, hier: true } : null;
    if (n === aktuell && s?.regs && !s.running) {
      const z = s.disasm?.find((d) => d.addr === s.regs!.pc); const v = z ? vorschau(z.text, s.regs, { springt: t("dbgui-springt"), springtNicht: t("dbgui-springt-nicht") }) : null;
      if (v) return { ...v, vorschau: true };
    }
    return dq.werte[`${rel}:${n}`] ?? null;
  }
  const gewaehlt = $derived(dq.fokus && dq.fokus.file === rel ? dq.fokus.line : 0);
  const bpZeilen = $derived.by(() => {
    void s; const z = new Set<number>();
    for (const p of s?.points ?? []) if ((p.kind === "exec" || p.kind === "basic") && p.line?.file === rel) z.add(p.line.line);
    for (const l of alleHaltepunkte()[rel] ?? []) z.add(l);
    return z;
  });
  /** Zeilen mit einem Punkt, den nur diese Sitzung kennt (die Datei ist dem Debugger unbekannt): sie tragen den Hinweis „Nur in dieser Sitzung“ */
  const sitzZeilen = $derived.by(() => { void s; const z = new Set<number>(); for (const p of s?.points ?? []) if (nurSitzung(p) && p.line?.file === rel) z.add(p.line.line); return z; });
  const bmZeilen = $derived.by(() => { void s; return new Set(alleLesezeichen()[rel] ?? []); });
  const ziffern = $derived(Math.max(2, String(dq.lines.length).length));
  /** Teilstücke einer Zeile nach der Färbung des Kerns (Bereiche je Zeile ab 0, Zeichenpositionen) */
  function stuecke(i: number, text: string): { s: string; k: string }[] {
    const toks = [...(dq.farben[i] ?? [])].sort((a, b) => a[0] - b[0]); const out: { s: string; k: string }[] = []; let p = 0;
    for (const [a, b, k] of toks) { if (a < p) continue; if (a > p) out.push({ s: text.slice(p, a), k: "" }); out.push({ s: text.slice(a, Math.min(b, text.length)), k }); p = Math.min(b, text.length); }
    if (p < text.length) out.push({ s: text.slice(p), k: "" });
    return out.length ? out : [{ s: text, k: "" }];
  }
  /** Teilstücke an den Grenzen der Anweisung trennen und die darin liegenden kennzeichnen */
  function markiert(teile: { s: string; k: string }[], sp: [number, number] | null): { s: string; k: string; akt: boolean }[] {
    if (!sp) return teile.map((x) => ({ ...x, akt: false }));
    const out: { s: string; k: string; akt: boolean }[] = []; let p = 0;
    for (const x of teile) {
      const z = [...x.s]; const n = z.length; const grenzen = [0, ...sp.map((g) => g - p).filter((g) => g > 0 && g < n), n];
      for (let i = 0; i + 1 < grenzen.length; i++) { const a = grenzen[i]!, b = grenzen[i + 1]!; if (b > a) out.push({ s: z.slice(a, b).join(""), k: x.k, akt: p + a >= sp[0] && p + b <= sp[1] }); }
      p += n;
    }
    return out;
  }
  let liste: HTMLDivElement | undefined = $state();
  // Beim Halt die Ausführungszeile in die Mitte holen (nur wenn sie nicht ohnehin sichtbar ist), auch wenn sich die Höhe des Bereichs ändert
  function zeigen() {
    const n = aktuell || zeitZeile; if (!n || !liste) return;
    const el = liste.querySelector<HTMLElement>(`[data-zeile='${n}']`); if (!el) return;
    const r = el.getBoundingClientRect(), l = liste.getBoundingClientRect();
    const f = (liste.offsetHeight && l.height / liste.offsetHeight) || 1;   // unter Zoom sind die Rechtecke vergrößert, `scrollTop` zählt in CSS-Pixeln
    if (r.top < l.top + 24 * f || r.bottom > l.bottom - 24 * f) liste.scrollTop += (r.top - l.top - (l.height - r.height) / 2) / f;
  }
  $effect(() => { void aktuell; void zeitZeile; void dq.lines.length; queueMicrotask(zeigen); });
  $effect(() => { if (!liste) return; const ro = new ResizeObserver(() => zeigen()); ro.observe(liste); return () => ro.disconnect(); });
  const kurz = $derived(rel.slice(rel.lastIndexOf("/") + 1));
</script>

<div class="quelle" data-dbg="quelle-feld">
  <header class="qk"><!-- design-ok: Dateiname, abgeschnitten --><b class="mono" data-dbg="quelle-datei" use:hinweis={rel}>{rel}</b>{#if marke}<span class="dim mono" data-dbg="quelle-marke">{marke}</span>{/if}{#if zeitText}<span class="dim mono" data-dbg="zeit-marke" role="status">{zeitText}</span>{/if}{#if rueck}<span class="dim" data-dbg="quelle-rueck">{t("dbgui-rb-quelle")}</span>{/if}{#if eb}<span class="dim" data-dbg="ebene-info">{t("dbgui-ebene-von", { n: dq.ebene, m: kette.length - 1 })}</span>{/if}<span class="grow"></span>
    {#if eb}<button type="button" class="lnk" data-dbg="zurueck-pc" onclick={() => (dq.ebene = 0)}>{t("dbgui-zurueck-pc")}</button>{/if}
    <button type="button" class="lnk" data-dbg="quelle-editor" onclick={() => void zumQuelltext(rel, gewaehlt || aktuell || 1)}>{t("dbgui-im-editor")}</button></header>
  <div class="qliste mono" bind:this={liste} role="list" aria-label={t("dbgui-quelle", { datei: kurz })}>
    {#if dq.fehler}<p class="dim small pad">{t("dbgui-quelle-fehlt", { datei: rel })}</p>{/if}
    {#each dq.lines as text, i (i)}{@const n = i + 1}
        {@const w = wert(n)}{@const tk = dq.takteZeilen && dbg.verlauf?.takte ? zeilenTakte(dbg.verlauf.takte, rel, n) : null}
      <div class="qz" style:--ziffern={ziffern} class:cur={n === aktuell} class:zeit={n === zeitZeile && n !== aktuell} class:sel={n === gewaehlt && n !== aktuell && n !== zeitZeile} role="listitem" data-dbg="qzeile" data-zeile={n}>
        <button type="button" class="nr" class:vc-bp={bpZeilen.has(n)} class:vc-bm={bmZeilen.has(n)} class:vc-dbg={n === aktuell} aria-pressed={bpZeilen.has(n)} aria-label={sitzZeilen.has(n) ? `${t("dbgui-haltepunkt-zeile", { n })}, ${t("dbgui-nur-sitzung")}` : t("dbgui-haltepunkt-zeile", { n })} data-dbg="qbp" data-sitzung={sitzZeilen.has(n) ? "" : undefined} use:hinweis={sitzZeilen.has(n) ? t("dbgui-nur-sitzung-text") : ""} onclick={() => void zeileUmschalten(rel, n)}>{n}</button>
        <button type="button" class="tx" data-dbg="qtext" onclick={() => (dq.fokus = { file: rel, line: n })}>{#each markiert(stuecke(i, text), n === aktuell ? spalte : null) as g, j (j)}<span class={g.k ? `tok-${g.k}` : ""} class:anw={g.akt} data-dbg={g.akt ? "anweisung" : undefined}>{g.s}</span>{/each}</button>
        {#if w || tk !== null}<span class="rest">{#if w}<span class="wert" class:neu={w.geaendert} class:vor={w.vorschau || w.hier} class:geht={w.sprung === true} data-dbg="wert">{w.text}</span>{/if}{#if tk !== null}<span class="wert takt" data-dbg="zeilentakte">{tk} {t("dbgui-tk-einheit")}</span>{/if}</span>{/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .quelle { flex: 1; min-width: 0; min-height: 0; display: flex; flex-direction: column; background: var(--codebg); border: 1px solid var(--line); border-radius: var(--r-card); overflow: hidden; }
  .qk { display: flex; align-items: center; gap: var(--s-2); padding: var(--s-2) var(--s-3); border-bottom: 1px solid var(--line); font-size: var(--fs-2); min-width: 0; }
  .qk b { font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0; }
  .grow { flex: 1; } .dim { color: var(--dim); } .small { font-size: var(--fs-2); margin: 0; } .pad { padding: var(--s-3); }
  .qliste { flex: 1; min-height: 0; overflow: auto; padding: var(--s-1) 0; font-size: var(--fs-3); }
  .qz { display: grid; grid-template-columns: calc(var(--ziffern) * 1ch + 10px) minmax(0, 1fr) auto; align-items: center; height: 22px; }
  /* Zeitlupe: nur ein gestrichelter Rahmen, keine Fläche und kein Balken (Form, nicht Farbe allein): so verwechselt man die Stichprobe nicht mit einem Halt */
  .qz.zeit { outline: 1px dashed var(--debugzeile-rand); outline-offset: -1px; }
  .qz.cur { background: var(--debugzeile); box-shadow: inset 3px 0 0 var(--debugzeile-rand); } .qz.sel { background: var(--hover); box-shadow: inset 3px 0 0 var(--line2); }
  /* Zeilennummer: Aussehen von Zeichen, Kapsel und Unterstrich liefert `randCss`; hier nur das, was ein Knopf statt der Randzelle des Editors zusätzlich braucht */
  .nr { align-self: stretch; box-sizing: border-box; background-color: transparent; border: 0; color: var(--faint); font: inherit; }
  .tx { text-align: left; white-space: pre; background: none; border: 0; padding: 0 0 0 var(--s-1); color: var(--text); font: inherit; cursor: default; overflow: hidden; text-overflow: clip; min-width: 0; height: 100%; }
  /* die laufende Anweisung einer BASIC-Zeile: Rahmen und Unterstrich, nicht nur Farbe */
  .anw { background: var(--debugzeile); box-shadow: 0 0 0 1px var(--debugzeile-rand); text-decoration: underline; text-underline-offset: 3px; }
  .rest { display: flex; align-items: center; }
  .wert.takt { border-style: dotted; color: var(--text); }
  .wert { margin: 0 var(--s-2); padding: 0 var(--s-2); border: 1px solid var(--line2); border-radius: var(--r-sm); background: var(--raise); color: var(--dim); font-size: var(--fs-2); line-height: 18px; white-space: nowrap; }
  .wert.neu { border-color: var(--warn); color: var(--warn); } .wert.vor { border-style: dashed; color: var(--accent2); } .wert.geht { border-color: var(--ok); color: var(--ok); }
  .lnk { font-size: var(--fs-2); color: var(--accent2); text-decoration: underline; background: none; border: 0; padding: 0; }
  .nr[data-sitzung] { text-decoration: underline dashed; text-underline-offset: 3px; }   /* nur in dieser Sitzung: gestrichelt (Form, nicht nur Farbe) */
  .nr:focus-visible, .lnk:focus-visible, .tx:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
</style>
