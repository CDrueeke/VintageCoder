<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script module lang="ts">
  /** Schnellwahl: 16 Farben (acht für dunklen, acht für hellen Grund) mit Namensschlüssel */
  export const SCHNELL: { hex: string; key: string }[] = [   // design-ok: Daten (Farbwerte der Schnellwahl)
    { hex: "#ff6b6b", key: "rot" }, { hex: "#ff9e7a", key: "lachs" }, { hex: "#ffb86c", key: "orange" }, { hex: "#fbbf24", key: "gelb" },   // design-ok: Daten
    { hex: "#a5d6a7", key: "hellgruen" }, { hex: "#5eead4", key: "tuerkis" }, { hex: "#7cc4ff", key: "hellblau" }, { hex: "#b3a8ff", key: "lavendel" },   // design-ok: Daten
    { hex: "#f78fb3", key: "rosa" }, { hex: "#e9ebef", key: "weissgrau" }, { hex: "#b4361b", key: "ziegel" }, { hex: "#b45309", key: "ocker" },   // design-ok: Daten
    { hex: "#1f7a3a", key: "waldgruen" }, { hex: "#0f766e", key: "petrol" }, { hex: "#0b6bb5", key: "blau" }, { hex: "#4636c4", key: "indigo" },   // design-ok: Daten
  ];
</script>

<script lang="ts">
  import { tick, untrack } from "svelte";
  import Slider from "./Slider.svelte";
  import { t } from "../i18n.svelte";
  import { ausHsl, hexLesen, hexNorm, hexSchreiben, kontrast, kontrastText, lesbareFarbe, MINDEST, zuHsl } from "../kontrast";
  import { fensterRect, menueFaktoren, platziere } from "../popuppos";
  // Farbwahl (DESIGN.md 11.5): Farbfeld, das ein Fenster mit Schnellwahl, Hex-Feld und Reglern (Farbton, Sättigung, Helligkeit) öffnet.
  // `vorschau` meldet jede Änderung sofort (ohne zu speichern), `wahl` nur „Übernehmen“ (und Klick daneben); Esc nimmt die Vorschau zurück.
  // Der Kontrast gegen `grund` steht als Zahl, Zeichen und Text; unter 4,5 : 1 bietet ein Knopf die nächste lesbare Farbe an (keine Sperre).
  let { name, wert, vorgabe, grund, wahl, vorschau, data = {} }: { name: string; wert: string; vorgabe: string; grund: string; wahl: (hex: string | null) => void; vorschau?: (hex: string | null) => void; data?: Record<string, string> } = $props();
  let offen = $state(false);
  let btn: HTMLButtonElement; let fenster = $state<HTMLElement | undefined>();
  let hex = $state(""); let fehler = $state(""); let h = $state(0); let s = $state(0); let l = $state(0);
  let letzteHsl = "";
  const grundRgb = $derived(hexLesen(grund)!);
  const aktuell = $derived(hexNorm(hex) ?? wert);
  const kon = $derived(kontrast(hexLesen(aktuell)!, grundRgb));
  const gut = $derived(kon >= MINDEST);
  const kontrastName = $derived(t("farbwahl-kontrast-name", { z: kontrastText(kon) }));

  function setzeHex(neu: string, ausHex = true) {
    const c = hexLesen(neu); if (!c) return; const n = hexSchreiben(c); hex = n; fehler = "";
    if (ausHex) { const q = zuHsl(c); h = Math.round(q.h); s = Math.round(q.s * 100); l = Math.round(q.l * 100); letzteHsl = `${h}|${s}|${l}`; }
    vorschau?.(n);
  }
  // Regler → Hex (nur, wenn die Regler selbst bewegt wurden)
  $effect(() => { const k = `${h}|${s}|${l}`; untrack(() => { if (k === letzteHsl || !offen) return; letzteHsl = k; setzeHex(hexSchreiben(ausHsl({ h, s: s / 100, l: l / 100 })), false); }); });

  async function oeffnen() {
    if (offen) { zu(true); return; }
    setzeHex(wert); offen = true; await tick();
    if (!fenster) return; const { rs } = menueFaktoren(); const r = fensterRect(btn, rs);
    platziere(fenster, r.left, r.bottom + 4);
    fenster.querySelector<HTMLElement>('[role="option"][aria-selected="true"], [role="option"]')?.focus();
  }
  /** schließen; `uebernehmen`: Wahl speichern, sonst Vorschau zurücknehmen */
  function zu(uebernehmen: boolean, fokus = true) {
    if (!offen) return; offen = false;
    if (uebernehmen) { const n = hexNorm(hex); if (n && n !== wert) wahl(n); else vorschau?.(null); } else vorschau?.(null);
    if (fokus) btn?.focus();
  }
  function taste(e: KeyboardEvent) {
    if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); zu(false); return; }
    if (e.key === "Tab" && fenster) {
      const f = [...fenster.querySelectorAll<HTMLElement>('button:not([disabled]), input')].filter((x) => x.tabIndex >= 0 && x.offsetParent !== null);
      if (!f.length) return; const i = f.indexOf(document.activeElement as HTMLElement);
      if (e.shiftKey && i <= 0) { e.preventDefault(); f[f.length - 1]!.focus(); } else if (!e.shiftKey && i === f.length - 1) { e.preventDefault(); f[0]!.focus(); }
    }
  }
  function schnellTaste(e: KeyboardEvent, i: number) {
    const d = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : e.key === "ArrowDown" ? 4 : e.key === "ArrowUp" ? -4 : 0; if (!d) return;
    e.preventDefault(); const n = Math.max(0, Math.min(SCHNELL.length - 1, i + d)); (e.currentTarget as HTMLElement).parentElement?.querySelectorAll<HTMLElement>('[role="option"]')[n]?.focus();
  }
  function hexEingabe() { const n = hexNorm(hex); if (n) setzeHex(n); else fehler = t("farbwahl-hex-fehler"); }
  function ausserhalb(e: PointerEvent) { if (offen && !fenster?.contains(e.target as Node) && !btn.contains(e.target as Node)) zu(true, false); }
</script>

<svelte:window onpointerdown={ausserhalb} onresize={() => zu(false, false)} />
<button bind:this={btn} type="button" class="fw-feld" style="background:{wert}" aria-haspopup="dialog" aria-expanded={offen} aria-label={t("farbwahl-feld", { name, hex: wert })} onclick={() => void oeffnen()} {...data}></button>
{#if offen}
  <div bind:this={fenster} class="fw" role="dialog" aria-label={t("farbwahl-titel", { name })} tabindex="-1" onkeydown={taste} data-testid="farbwahl">
    <div class="q" role="listbox" aria-label={t("farbwahl-schnell")}>
      {#each SCHNELL as c, i (c.hex)}
        <button type="button" role="option" class="qf" style="background:{c.hex}" aria-selected={aktuell === c.hex} aria-label="{t(`farbname-${c.key}`)} {c.hex}" tabindex={aktuell === c.hex || (i === 0 && !SCHNELL.some((x) => x.hex === aktuell)) ? 0 : -1} onclick={() => setzeHex(c.hex)} onkeydown={(e) => schnellTaste(e, i)}></button>
      {/each}
    </div>
    <label class="hx"><span>{t("farbwahl-hex")}</span><input class="inp" data-testid="farbwahl-hex" bind:value={hex} spellcheck="false" autocomplete="off" aria-invalid={fehler ? "true" : undefined} aria-describedby={fehler ? "fw-err" : undefined} onchange={hexEingabe} oninput={() => { const n = hexNorm(hex); if (n) setzeHex(n); }} /></label>
    {#if fehler}<p class="err" id="fw-err" role="alert">{fehler}</p>{/if}
    <div class="reg"><Slider breite={120} label={t("farbwahl-farbton")} min={0} max={360} bind:value={h} /><Slider breite={120} label={t("farbwahl-saettigung")} min={0} max={100} bind:value={s} /><Slider breite={120} label={t("farbwahl-helligkeit")} min={0} max={100} bind:value={l} /></div>
    <p class="kon" class:schlecht={!gut} role="status" data-testid="farbwahl-kontrast"><span aria-hidden="true">{gut ? "✓" : "⚠"}</span> {gut ? kontrastName : t("farbwahl-zu-niedrig", { z: kontrastText(kon), n: kontrastText(MINDEST) })}</p>
    {#if !gut}<button type="button" class="btn wrap" data-testid="farbwahl-vorschlag" onclick={() => setzeHex(hexSchreiben(lesbareFarbe(hexLesen(aktuell)!, grundRgb)))}>{t("farbwahl-vorschlag")}</button>{/if}
    <div class="fuss"><button type="button" class="btn" data-testid="farbwahl-vorgabe" onclick={() => setzeHex(vorgabe)}>{t("farbwahl-vorgabe")}</button><button type="button" class="btn pri" data-testid="farbwahl-ok" onclick={() => zu(true)}>{t("farbwahl-uebernehmen")}</button></div>
  </div>
{/if}

<style>
  .fw-feld { flex: none; width: 28px; height: 28px; padding: 0; border-radius: var(--r-sm); border: 1px solid var(--swborder); cursor: pointer; }
  .fw-feld:focus-visible { outline: none; box-shadow: var(--focus); }
  .fw { /* design-ok: Popup der Farbwahl, DESIGN 11.30 */ position: fixed; z-index: 400; width: 264px; max-width: calc(100% - 8px); box-sizing: border-box; background: var(--card); border: 1px solid var(--line2); border-radius: var(--r-card); box-shadow: var(--shadow); padding: var(--s-3, 12px); display: flex; flex-direction: column; gap: 8px; }
  .q { display: grid; grid-template-columns: repeat(8, 1fr); gap: 4px; }
  .qf { height: 24px; padding: 0; border-radius: var(--r-sm); border: 1px solid var(--swborder); cursor: pointer; }
  .qf[aria-selected="true"] { outline: 2px solid var(--accent); outline-offset: 1px; }
  .qf:focus-visible { outline: none; box-shadow: var(--focus); }
  .hx { display: flex; flex-direction: column; gap: 4px; font-size: var(--fs-1); color: var(--dim); }
  .hx .inp { font-family: var(--mono, monospace); font-size: var(--fs-2); color: var(--text); }
  .err { margin: 0; color: var(--err); font-size: var(--fs-1); }
  .reg { display: flex; flex-direction: column; gap: 4px; font-size: var(--fs-2); }
  .reg :global(label) { justify-content: space-between; }
  .kon { margin: 0; font-size: var(--fs-2); color: var(--text); }
  .kon.schlecht { color: var(--warn); font-weight: 600; }
  .fuss { display: flex; justify-content: space-between; gap: 8px; }
</style>
