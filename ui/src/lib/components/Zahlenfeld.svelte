<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { currentLang, t } from "../i18n.svelte";
  import { dezimal } from "../i18n";
  // Zahlenfeld (DESIGN.md §11.4): ▲▼, Pfeiltasten und Mausrad (nur im Feld mit Fokus). Textfeld statt Zahlenfeld des Webviews: das schriebe das Dezimaltrennzeichen nach dem System, nicht nach der Sprache der Oberfläche.
  // `value` null = kein einheitlicher Wert (leeres Feld); `start` ist dann der Ausgang für ▲▼.
  // Optional: `platzhalter` (Hinweis im leeren Feld, ersetzt nie die Beschriftung), `onleer` (ein leeres Feld ist erlaubt und meldet sich hier, statt als Fehler zu gelten), `onenter` (Eingabetaste: übernimmt zuerst den Wert, ruft dann dies auf), `fokus()` für den Aufrufer.
  let { value, min, max, step = 1, start = min, label, onchange, data = {}, id, breite = 64, platzhalter, onleer, onenter }: { value: number | null; min: number; max: number; step?: number; start?: number; label: string; onchange: (n: number) => void; data?: Record<string, string | number>; id?: string; breite?: number | "voll"; platzhalter?: string; onleer?: () => void; onenter?: () => void } = $props();
  let feld: HTMLInputElement;
  let falsch = $state(false);
  const text = $derived(value === null ? "" : dezimal(String(value), currentLang()));
  const lies = (s: string): number => (s.trim() === "" ? NaN : Number(s.trim().replace(",", ".")));
  const grenzen = (n: number): number => Math.max(min, Math.min(max, n));
  function setzen(n: number) { falsch = false; const g = grenzen(n); feld.value = dezimal(String(g), currentLang()); onchange(g); }
  function eingabe() { const n = lies(feld.value); if (Number.isFinite(n)) setzen(n); else if (onleer && feld.value.trim() === "") { falsch = false; onleer(); } else falsch = true; }
  export function fokus() { feld.focus(); }
  function schritt(d: 1 | -1) { const a = lies(feld.value); const n = Number.isFinite(a) ? a : start; setzen(d > 0 ? Math.floor(n / step) * step + step : Math.ceil(n / step) * step - step); }
  function rad(node: HTMLInputElement) {
    const f = (e: WheelEvent) => { if (document.activeElement !== node || e.ctrlKey || e.metaKey || e.deltaY === 0) return; e.preventDefault(); schritt(e.deltaY < 0 ? 1 : -1); };
    node.addEventListener("wheel", f, { passive: false }); return { destroy: () => node.removeEventListener("wheel", f) };
  }
</script>

<span class="zf" class:falsch class:voll={breite === "voll"}>
  <input bind:this={feld} use:rad {id} class="inp" type="text" inputmode="decimal" role="spinbutton" aria-label={label} aria-valuemin={min} aria-valuemax={max} aria-valuenow={value ?? undefined} aria-invalid={falsch} placeholder={platzhalter} style={breite === "voll" ? undefined : `width:${breite}px`} value={text} {...data}
    onchange={eingabe} onkeydown={(e) => { if (e.key === "ArrowUp" || e.key === "ArrowDown") { e.preventDefault(); schritt(e.key === "ArrowUp" ? 1 : -1); } else if (e.key === "Enter" && onenter) { eingabe(); onenter(); } }} />
  <span class="pfeile">
    <button type="button" tabindex="-1" aria-label={t("zahlenfeld-mehr")} onclick={() => schritt(1)}>▲</button>
    <button type="button" tabindex="-1" aria-label={t("zahlenfeld-weniger")} onclick={() => schritt(-1)}>▼</button>
  </span>
</span>
{#if falsch}<span class="err-text" role="alert">{t("zahlenfeld-erwartet", { min, max })}</span>{/if}

<style>
  .zf { display: inline-flex; align-items: stretch; height: var(--h-ctl); border-radius: var(--r-ctl); }
  .zf input { height: var(--h-ctl); padding: 0 var(--s-2); border-radius: var(--r-ctl) 0 0 var(--r-ctl); font-size: var(--fs-3); font-variant-numeric: tabular-nums; }
  .zf.voll { display: flex; width: 100%; } .zf.voll input { flex: 1; min-width: 0; }
  .zf.falsch input { border-color: var(--err); }
  .pfeile { display: flex; flex-direction: column; border: 1px solid var(--line2); border-left: 0; border-radius: 0 var(--r-ctl) var(--r-ctl) 0; overflow: hidden; }
  .pfeile button { flex: 1; width: 16px; font-size: var(--fs-1); line-height: 1; color: var(--dim); padding: 0; } .pfeile button:hover { background: var(--hover); color: var(--text); }
  .err-text { color: var(--err); font-size: var(--fs-1); }
</style>
