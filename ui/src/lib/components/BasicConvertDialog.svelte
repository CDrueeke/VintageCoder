<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Dialog from "./Dialog.svelte";
  import Switch from "./Switch.svelte";
  import { t } from "../i18n.svelte";
  import { applyConv, bc, refresh } from "../basicconv.svelte";
  // Dialog „BASIC umwandeln“: Titel und kurze Erklärung, Modus des Programms, Optionen, Vorschau der geänderten Zeilen, Warnungen; Hauptaktion „Anwenden“ (ein Rückgängig-Schritt)
  const r = $derived(bc.result);
  const LIMIT = 200;
  const rows = $derived((r?.changes ?? []).slice(0, LIMIT));
  const diags = $derived([...(r?.diagnostics ?? []), ...(r?.warnings ?? [])]);
  const canApply = $derived(!!r?.ok && (r.changes?.length ?? 0) > 0 && !bc.busy);
  const modeText = $derived(r?.mode ? t(`basicconv-modus-${r.mode}`) : "");
  const short = (s: string) => s.replace(/\s+$/, "").replace(/\n/g, " ⏎ ");
  const rangeBad = $derived(bc.kind === "renumber" && ((bc.from.trim() === "") !== (bc.to.trim() === "")));
  const whole = (s: string, min: number) => s.trim() === "" || (/^\d+$/.test(s.trim()) && Number(s) >= min);
  const numberBad = $derived(bc.kind === "renumber" && (!whole(bc.start, 0) || !whole(bc.step, 1)));
</script>

{#if bc.open}
  <Dialog bind:open={bc.open} title={t(`basicconv-titel-${bc.kind}`)} wide>
    {#snippet children()}
      <div class="bcd" data-testid="basicconv">
        <!-- „Neu nummerieren“ ohne Erklärtext (steht in der Hilfe): der Platz gehört der Vorschau -->
        {#if bc.kind !== "renumber"}<p class="dim">{t(`basicconv-erklaerung-${bc.kind}`)}</p>{/if}
        <p class="meta" role="status" data-testid="basicconv-modus">
          {#if r?.mode}<span>{t("basicconv-modus", { modus: modeText })}</span>{/if}
          {#if r?.numbering && bc.kind !== "renumber"}<span class="mono">{t("basicconv-nummerierung", { start: r.numbering.start, step: r.numbering.step })}</span>{/if}
        </p>
        {#if (r?.includes ?? 0) > 0}
          <Switch bind:checked={bc.includes} label={t("basicconv-includes", { n: r?.includes ?? 0 })} onchange={() => void refresh()} data={{ "data-testid": "basicconv-includes" }} />
        {/if}
        {#if (r?.media ?? 0) > 0}<p class="dim small" data-testid="basicconv-medien">{t("basicconv-medien", { n: r?.media ?? 0 })}</p>{/if}
        {#if bc.kind === "renumber"}
          <fieldset class="range"><legend>{t("basicconv-bereich")}</legend>
            <label>{t("basicconv-start")}<input class="inp mono" inputmode="numeric" bind:value={bc.start} oninput={() => void refresh()} data-testid="basicconv-start" aria-invalid={numberBad} /></label>
            <label>{t("basicconv-schritt")}<input class="inp mono" inputmode="numeric" bind:value={bc.step} oninput={() => void refresh()} data-testid="basicconv-schritt" aria-invalid={numberBad} /></label>
            <label>{t("basicconv-bereich-von")}<input class="inp mono" inputmode="numeric" bind:value={bc.from} oninput={() => void refresh()} data-testid="basicconv-von" aria-invalid={rangeBad} /></label>
            <label>{t("basicconv-bereich-bis")}<input class="inp mono" inputmode="numeric" bind:value={bc.to} oninput={() => void refresh()} data-testid="basicconv-bis" aria-invalid={rangeBad} /></label>
          </fieldset>
          {#if rangeBad}<p class="err small" role="alert">{t("basicconv-bereich-beide")}</p>{/if}
          {#if numberBad}<p class="err small" role="alert" data-testid="basicconv-zahl-fehler">{t("basicconv-zahl-fehler")}</p>{/if}
        {/if}

        {#if diags.length}
          <ul class="diags" aria-label={t("basicconv-meldungen")} data-testid="basicconv-meldungen">
            {#each diags as d, i (i)}<li class:err={d.severity === "error"}><span class="code mono">{d.code}</span><span>{d.message}</span>{#if d.line > 0}<span class="loc mono">{d.file} · {t("problems-line", { line: d.line })}</span>{/if}</li>{/each}
          </ul>
        {/if}
        {#if bc.error}<p class="err" role="alert" data-testid="basicconv-fehler">{bc.error}</p>{/if}

        <div class="vk"><h3>{t("basicconv-vorschau")}</h3>
          {#if bc.busy && !r}<span class="dim">{t("basicconv-rechnet")}</span>
          {:else if r?.ok}<span class="sum" role="status" data-testid="basicconv-summe">{(r.changes?.length ?? 0) === 0 ? t("basicconv-nichts") : t("basicconv-summe", { zeilen: r.changes?.length ?? 0, labels: r.newLabels?.length ?? 0 })}</span>{/if}
        </div>
        {#if r?.ok}
          {#if rows.length}
            <ol class="rows" data-testid="basicconv-zeilen">
              {#each rows as c, i (i)}<li>{#if c.file !== bc.rel}<span class="fl mono">{c.file}</span>{/if}<span class="ln mono">{c.line}</span><span class="old mono">{short(c.old)}</span><span class="arrow" aria-hidden="true">→</span><span class="new mono">{short(c.new)}</span></li>{/each}
            </ol>
            {#if (r.changes?.length ?? 0) > LIMIT}<p class="dim small">{t("basicconv-mehr", { n: (r.changes?.length ?? 0) - LIMIT })}</p>{/if}
          {/if}
        {/if}
      </div>
    {/snippet}
    {#snippet footer()}
      <button type="button" class="btn" onclick={() => (bc.open = false)} data-testid="basicconv-abbrechen">{t("dialog-abbrechen")}</button>
      <button type="button" class="btn pri" disabled={!canApply || rangeBad || numberBad} onclick={() => void applyConv()} data-testid="basicconv-anwenden">{t("basicconv-anwenden")}</button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .bcd { display: flex; flex-direction: column; gap: 8px; min-width: min(760px, 100%); flex: 1 1 auto; min-height: 0; }
  /* Die Vorschauliste nimmt den Rest der Höhe und rollt in sich; erst wenn auch zwei Zeilen nicht mehr passen, rollt der Dialog */
  :global(dialog .db:has(> .bcd)) { display: flex; flex-direction: column; }
  .bcd > :global(*) { flex: none; }
  .vk { display: flex; flex-wrap: wrap; gap: 4px 12px; align-items: baseline; }
  .dim { color: var(--dim); margin: 0; } .small { font-size: var(--fs-2); } .err { color: var(--err); }
  .meta { display: flex; gap: 16px; flex-wrap: wrap; margin: 0; } h3 { margin: 0; font-size: var(--fs-3); }
  .range { display: flex; gap: 12px; align-items: end; flex-wrap: wrap; border: 1px solid var(--line); border-radius: var(--r-ctl); padding: var(--s-2) var(--s-2); } .range label { display: flex; flex-direction: column; gap: var(--s-1); font-size: var(--fs-2); } .range .inp { width: 90px; }
  .diags { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--s-1); } .diags li { display: flex; gap: 8px; flex-wrap: wrap; } .code { color: var(--dim); font-size: var(--fs-1); } .loc { margin-left: auto; color: var(--dim); font-size: var(--fs-1); }
  .bcd > .rows { flex: 0 1 auto; min-height: 3.4em; list-style: none; margin: 0; padding: 0; max-height: calc(36 * var(--vh)); overflow: auto; border: 1px solid var(--line); border-radius: var(--r-ctl); }
  .rows li { display: grid; grid-template-columns: 56px 1fr 18px 1fr; gap: 8px; padding: var(--s-1) var(--s-2); font-size: var(--fs-2); align-items: start; } .rows li:nth-child(odd) { background: color-mix(in srgb, var(--dim) 7%, transparent); }
  .ln { color: var(--dim); } .rows li .fl { grid-column: 1 / -1; color: var(--dim); font-size: var(--fs-1); padding-top: var(--s-1); } .old { color: var(--dim); overflow-wrap: anywhere; } .new { overflow-wrap: anywhere; }
  .sum { font-weight: 600; }
  @media (max-width: 700px) { .rows li { grid-template-columns: 48px 1fr; } .rows .arrow { display: none; } .rows .new { grid-column: 2; } }
</style>
