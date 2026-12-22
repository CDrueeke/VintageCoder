<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Farbwahl from "../../lib/components/Farbwahl.svelte";
  import Segment from "../../lib/components/Segment.svelte";
  import { fragen } from "../../lib/rueckfrage.svelte";
  import { t } from "../../lib/i18n.svelte";
  import { hexLesen, kontrast, kontrastText, MINDEST } from "../../lib/kontrast";
  import { alleZuruecksetzen, farbeSetzen, geaendert, GRUND, ROLLEN, schemaZuruecksetzen, sf, vorschau, VORGABE, wert, type Rolle, type Schema } from "../../lib/syntaxfarben.svelte";
  import { ui } from "../../lib/state.svelte";
  // Einstellungsseite „Syntaxfarben“ (DESIGN.md 6.2, 11.5): je Schema eine Farbe je Bestandteil, Kontrast als Zahl, Zeichen und Text, Vorschau.
  // Hoher Kontrast ist fest und gesperrt. Alles wirkt sofort (Einstellungsdatei, alle Fenster).
  let bearb = $state<Schema | "contrast">(ui.theme === "light" ? "light" : "dark");
  let live = $state<Partial<Record<Rolle, string>>>({});
  const schemata = $derived([
    { id: "dark", label: t("syntaxfarben-schema-dark") },
    { id: "light", label: t("syntaxfarben-schema-light") },
    { id: "contrast", label: t("syntaxfarben-schema-contrast") },
  ]);
  const s = $derived(bearb === "contrast" ? null : bearb);
  const schemaName = $derived(t(`syntaxfarben-schema-${bearb}`));
  const farbe = (r: Rolle) => (s ? (live[r] ?? wert(s, r)) : "");
  const kon = (r: Rolle) => (s ? kontrast(hexLesen(farbe(r))!, hexLesen(GRUND[s])!) : 0);
  const anzahlGeaendert = $derived(s ? ROLLEN.filter((r) => geaendert(s, r)).length : 0);
  const anzahlAlle = $derived((["dark", "light"] as const).reduce((n, x) => n + ROLLEN.filter((r) => geaendert(x, r)).length, 0));
  // Zwei Bestandteile mit gleicher Farbe: Hinweis, aber nur wenn einer davon geändert wurde (Vorgaben dürfen gleich sein)
  const gleich = $derived.by(() => {
    if (!s) return null;
    for (let i = 0; i < ROLLEN.length; i++) for (let j = i + 1; j < ROLLEN.length; j++) {
      const a = ROLLEN[i]!, b = ROLLEN[j]!;
      if (farbe(a) === farbe(b) && (geaendert(s, a) || geaendert(s, b))) return [a, b] as const;
    }
    return null;
  });
  const vorschauStil = $derived(s ? `background:${GRUND[s]}; ${ROLLEN.map((r) => `--tok-${r}:${farbe(r)}`).join(";")}` : "");
  const forced = typeof matchMedia === "function" && matchMedia("(forced-colors: active)").matches;
  async function waehlen(r: Rolle, hex: string | null) { live = {}; if (s) await farbeSetzen(s, r, hex); }
  function vor(r: Rolle, hex: string | null) { if (!s) return; if (hex) live = { ...live, [r]: hex }; else { const n = { ...live }; delete n[r]; live = n; } vorschau(r, hex, s); }
  async function dieses() { if (s && await fragen(t("syntaxfarben-zurueck-titel"), t("syntaxfarben-schema-zurueck-text", { schema: schemaName }), t("syntaxfarben-zurueck-ok"))) await schemaZuruecksetzen(s); }
  async function alle() { if (await fragen(t("syntaxfarben-zurueck-titel"), t("syntaxfarben-alle-zurueck-text"), t("syntaxfarben-zurueck-ok"))) await alleZuruecksetzen(); }
</script>

<div class="card"><p class="small dim">{t("syntaxfarben-intro")}</p>{#if forced}<p class="small" role="status">⚠ {t("syntaxfarben-forced")}</p>{/if}</div>
<div class="card"><h3>{t("syntaxfarben-schema")}</h3><Segment small label={t("syntaxfarben-schema")} items={schemata} value={bearb} onselect={(id) => { live = {}; bearb = id as Schema | "contrast"; }} /></div>
{#if !s}
  <div class="card" data-es="sf-fest"><h3>🔒 {t("syntaxfarben-fest-titel")}</h3><p class="small">{t("syntaxfarben-fest")}</p></div>
{:else}
  <div class="card" data-es="sf-rollen">
    <h3>{t("syntaxfarben-rollen")}</h3>
    <div class="sfl" role="list">
      {#each ROLLEN as r (r)}
        {@const name = t(`syntaxfarben-rolle-${r}`)}
        {@const gut = kon(r) >= MINDEST}
        <div class="sfr" role="listitem" data-es="sf-rolle" data-r={r}>
          <Farbwahl {name} wert={wert(s, r)} vorgabe={VORGABE[s][r]} grund={GRUND[s]} wahl={(h) => void waehlen(r, h)} vorschau={(h) => vor(r, h)} data={{ "data-es": "sf-feld", "data-r": r }} />
          <span class="sfn">{name}{#if geaendert(s, r)} <span class="chip" data-es="sf-geaendert">{t("syntaxfarben-geaendert")}</span>{/if}</span>
          <span class="mono sfh">{farbe(r)}</span>
          <span class="mono sfk" class:schlecht={!gut} data-es="sf-kontrast">{t(gut ? "syntaxfarben-kontrast-ok" : "syntaxfarben-kontrast-schlecht", { z: kontrastText(kon(r)) })}</span>
          <button type="button" class="ibtn" data-es="sf-zurueck" aria-label={t("syntaxfarben-vorgabe-zurueck", { name })} disabled={!geaendert(s, r)} onclick={() => void waehlen(r, null)}>↺</button>
        </div>
      {/each}
    </div>
    <p class="small dim">{t("syntaxfarben-kontrast-hinweis", { n: kontrastText(MINDEST) })}</p>
    {#if gleich}<p class="small" role="status" data-es="sf-gleich">⚠ {t("syntaxfarben-gleich", { a: t(`syntaxfarben-rolle-${gleich[0]}`), b: t(`syntaxfarben-rolle-${gleich[1]}`) })}</p>{/if}
  </div>
  <div class="card" data-es="sf-vorschau"><h3>{t("syntaxfarben-vorschau")}</h3>
    <div class="vor mono" style={vorschauStil} role="img" aria-label={t("syntaxfarben-vorschau")}>
      <div><span class="tok-comment">; </span><span class="tok-todo">TODO:</span><span class="tok-comment"> add sound</span></div>
      <div><span class="tok-directive">.org</span> <span class="tok-hex">$0801</span></div>
      <div><span class="tok-label">start</span><span class="tok-symbol">:</span> <span class="tok-mnemonic">lda</span> <span class="tok-symbol">#</span><span class="tok-hex">$00</span></div>
      <div>       <span class="tok-mnemonic">sta</span> <span class="tok-hex">$d020</span><span class="tok-symbol">,</span><span class="tok-register">x</span> <span class="tok-comment">; </span><span class="tok-fixme">FIXME:</span><span class="tok-comment"> flicker</span></div>
      <div>       <span class="tok-mnemonic">jmp</span> <span class="tok-label">start</span> <span class="tok-string">"HI"</span> <span class="tok-number">42</span></div>
      <div><span class="tok-number">10</span> <span class="tok-keyword">PRINT</span> <span class="tok-string">"HI"</span><span class="tok-symbol">:</span> <span class="tok-keyword">GOTO</span> <span class="tok-number">10</span></div>
    </div>
    <p class="small dim">{t("syntaxfarben-vorschau-hinweis")}</p>
  </div>
  <div class="card"><div class="row wrap"><button type="button" class="btn sm" data-es="sf-schema-zurueck" disabled={anzahlGeaendert === 0} onclick={() => void dieses()}>{t("syntaxfarben-schema-zurueck")}</button><button type="button" class="btn sm" data-es="sf-alle-zurueck" disabled={anzahlAlle === 0} onclick={() => void alle()}>{t("syntaxfarben-alle-zurueck")}</button></div><p class="small dim">{t("syntaxfarben-darstellung-hinweis")}</p></div>
{/if}

<style>
  .card { flex: none; background: var(--raise); border-radius: var(--r-ctl); padding: 12px; display: flex; flex-direction: column; gap: 8px; max-width: 720px; } .card p { margin: 0; }
  h3 { margin: 0 0 6px; font-size: var(--fs-1); letter-spacing: 0.07em; text-transform: uppercase; color: var(--dim); }
  .row { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .small { font-size: var(--fs-2); } .dim { color: var(--dim); }
  .sfl { display: flex; flex-direction: column; }
  .sfr { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-1) var(--s-2); min-height: 34px; padding: var(--s-1) 0; border-bottom: 1px solid var(--line); }
  .sfn { flex: 1 1 160px; min-width: 0; overflow-wrap: anywhere; }
  .sfh { width: 70px; flex: none; color: var(--dim); }
  .sfk { flex: none; min-width: 84px; }
  .sfk.schlecht { color: var(--warn); }
  .vor { border: 1px solid var(--line); border-radius: var(--r-ctl); padding: var(--s-2) 12px; white-space: pre-wrap; overflow-wrap: anywhere; color: var(--text); line-height: 1.5; }
</style>
