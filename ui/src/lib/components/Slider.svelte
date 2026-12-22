<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  // Schieber (DESIGN.md §11.5): ein Regler mit Wert in Mono daneben. `nur`: nur der Regler (die Beschriftung ist sein Name, Wert und Bezeichnung stehen beim Aufrufer).
  // Werte, Grenzen, Schritte und Tastatur (Pfeile, Pos1/Ende, Bild auf/ab) kommen vom Systemregler; `oninput` feuert beim Ziehen, `onchange` beim Loslassen.
  // `farbe` (r,g,b): Spur läuft von Schwarz zur Kanalfarbe (Datenfarbe der Palette). `senkrecht`: stehender Regler. `breite`: Pixel (fest), "voll" (ganze Spalte) oder "flex" (füllt den Rest der Zeile).
  let { value = $bindable(0), min = 0, max = 100, step = 1, label, nur = false, disabled = false, farbe = "", senkrecht = false, breite = 160, valuetext, data = {}, oninput, onchange, onkeydown }: {
    value?: number; min?: number; max?: number; step?: number; label: string; nur?: boolean; disabled?: boolean; farbe?: string; senkrecht?: boolean; breite?: number | "voll" | "flex"; valuetext?: string; data?: Record<string, string>;
    oninput?: (wert: number) => void; onchange?: (wert: number) => void; onkeydown?: (e: KeyboardEvent) => void;
  } = $props();
  const stil = $derived([farbe ? `--c:${farbe}` : "", typeof breite === "number" && !senkrecht ? `width:${breite}px;min-width:min(${breite}px,100px)` : ""].filter(Boolean).join(";") || undefined);
</script>

{#snippet regler()}
  <input class="sl" class:voll={breite === "voll"} class:flex={breite === "flex"} class:senkrecht class:farbig={!!farbe} type="range" {min} {max} {step} {value} {disabled} aria-label={label} aria-valuetext={valuetext ?? String(value)} style={stil} {...data}
    oninput={(e) => { value = Number(e.currentTarget.value); oninput?.(value); }} onchange={(e) => onchange?.(Number(e.currentTarget.value))} {onkeydown} />
{/snippet}

{#if nur}
  {@render regler()}
{:else}
  <label style="display:inline-flex;align-items:center;gap:var(--s-3)">
    <span>{label}</span>
    {@render regler()}
    <span class="mono" aria-hidden="true" style="min-width:3ch;color:var(--dim)">{value}</span>
  </label>
{/if}

<style>
  .sl { -webkit-appearance: none; appearance: none; flex: none; height: 4px; border-radius: 2px; background: var(--hover); }
  .sl::-webkit-slider-thumb { -webkit-appearance: none; width: 16px; height: 16px; border-radius: 50%; background: var(--accent); border: 2px solid var(--card); }
  .sl:focus-visible { box-shadow: var(--focus); }
  .sl:disabled { opacity: 0.45; }
  .sl.voll { width: 100%; min-width: 0; }
  .sl.flex { flex: 1 1 80px; min-width: 80px; }
  /* Spur von Schwarz zur Kanalfarbe: Datenfarbe des Reglers, Daumen weiß wie in der Palette */
  .sl.farbig { height: 8px; border-radius: var(--s-1); outline-offset: 3px; background: linear-gradient(90deg, rgb(0, 0, 0), rgb(var(--c))); } /* design-ok: Verlauf von Schwarz zur Kanalfarbe ist die Datenfarbe des Reglers */
  .sl.farbig::-webkit-slider-thumb { background: var(--weiss); border: 1px solid var(--line2); box-shadow: var(--schatten-knopf); }
  .sl.senkrecht { writing-mode: vertical-lr; direction: rtl; height: 80px; width: 14px; }
  @media (forced-colors: active) { .sl { background: ButtonText; } .sl::-webkit-slider-thumb { background: Highlight; border-color: Canvas; } }
</style>
