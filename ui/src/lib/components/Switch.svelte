<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  // Ein/Aus (DESIGN.md §11.3). `gesteuert`: der Schalter ändert sich nicht selbst, sondern erst, wenn der Aufrufer den neuen Wert liefert (Absicht an den Kern, die scheitern kann).
  // `hinweis` steht gedämpft unter der Beschriftung.
  let { checked = $bindable(false), label, onchange, gesteuert = false, hinweis = "", data = {}, disabled = false }: { disabled?: boolean; checked?: boolean; label: string; onchange?: (on: boolean) => void; gesteuert?: boolean; hinweis?: string; data?: Record<string, string> } = $props();
  function um() { const n = !checked; if (!gesteuert) checked = n; onchange?.(n); }
</script>

<label class="row" style="display:inline-flex;align-items:center;gap:var(--s-2)">
  <button type="button" role="switch" class="sw" aria-checked={checked} aria-label={label} {disabled} {...data} onclick={um}></button>
  <span style="display:flex;flex-direction:column;min-width:0"><span>{label}</span>{#if hinweis}<span style="color:var(--dim);font-size:var(--fs-1)">{hinweis}</span>{/if}</span>
</label>
