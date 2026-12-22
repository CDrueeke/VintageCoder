<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Switch from "./Switch.svelte";
  import Auswahl from "./Auswahl.svelte";
  import { ed, jumpTo } from "../editor.svelte";
  import { t } from "../i18n.svelte";
  import { debugTest } from "../debug.svelte";
  import { loadTests, runTests, stopTests, tests } from "../tests.svelte";
  // Tests: Gruppen und Ergebnisse, Emulator wählbar (oder nur statische Prüfungen), Filter und „nur Fehler“, Detail mit Erwartung und Registern, Sprung zur Quelle
  $effect(() => { void ed.dock; if (!tests.loaded) void loadTests(); });
  const s = $derived(tests.suite);
  const hex = (n: number, w = 2) => "$" + n.toString(16).toUpperCase().padStart(w, "0");
  const mark = (st: string) => (st === "skipped" ? "○" : st === "timeout" ? "◷" : "●");
  const f = $derived(tests.filter.trim().toLowerCase());
  const visible = (g: NonNullable<typeof s>["groups"][number]) => g.items.filter((i) => (!tests.onlyFailed || (i.state === "failed" || i.state === "timeout") && i.level === "error") && (!f || i.name.toLowerCase().includes(f) || i.detail.toLowerCase().includes(f)));
  const selected = $derived(s?.groups.flatMap((g) => g.items).find((i) => tests.sel && i.file === tests.sel.file && i.name === tests.sel.name) ?? null);
  // debuggen lässt sich nur ein Emulatortest mit Falle: statische Prüfungen haben keine Datei an der Gruppe, Mailbox- und Messtests keine Falle
  const selGroup = $derived(s?.groups.find((g) => g.items.some((i) => i === selected)));
  const debugbar = $derived(!!selGroup?.file && !selGroup.mailbox);
  const total = $derived(s ? s.counts.passed + s.counts.failed + s.counts.timedOut + s.counts.skipped + s.counts.hints : 0);
</script>

<div class="tp">
  <div class="bar">
    <button type="button" class="btn" disabled={s?.running} onclick={() => void runTests("all")}>{t("tests-alle")}</button>
    <button type="button" class="btn" disabled={s?.running || !(s?.counts.failed || s?.counts.timedOut)} onclick={() => void runTests("failed")}>{t("tests-fehlgeschlagene")}</button>
    {#if s?.running}<button type="button" class="btn" onclick={() => void stopTests()}>{t("tests-abbrechen")}</button>{/if}
    <label class="sel">{t("tests-ziel")}
      <Auswahl value={tests.backend} label={t("tests-ziel")} onchange={(v) => (tests.backend = String(v))} optionen={[{ id: "", label: t("tests-nur-statisch") }, ...(s?.backends ?? []).map((b) => ({ id: b.id, label: b.name }))]} />
    </label>
    <input type="search" bind:value={tests.filter} placeholder={t("tests-filter")} aria-label={t("tests-filter")} />
    <span class="chk"><Switch bind:checked={tests.onlyFailed} label={t("tests-nur-fehler")} data={{ "data-tests": "nur-fehler" }} /></span>
    <span class="info" role="status" aria-live="polite">{#if s?.running}{t("tests-laeuft")}{:else if s && total > 0}{t("tests-stand", { p: s.counts.passed, n: total })}{:else if s}{t("tests-keine")}{/if}</span>
  </div>
  {#if s?.error}<p class="err" role="alert">{s.error}</p>{/if}
  <div class="body">
    <ul class="list">
      {#each s?.groups ?? [] as g (g.title + (g.file ?? ""))}
        <li class="grp"><span>{g.title}{g.backend ? ` · ${g.backend}` : ""}</span><span class="ms mono">{g.millis ? `${g.millis} ms` : ""}</span></li>
        {#each visible(g) as i (i.file + i.name)}
          <li><button type="button" class="row {i.state} {i.level}" aria-pressed={tests.sel?.name === i.name && tests.sel?.file === i.file} onclick={() => (tests.sel = { file: i.file, name: i.name })}>
            <span class="mk" aria-hidden="true">{mark(i.state)}</span><span class="nm">{i.name}</span><span class="state">{t(`tests-state-${i.state}`)}</span><span class="meas mono">{i.measured ?? ""}</span>
          </button></li>
        {/each}
      {/each}
    </ul>
    <div class="detail">
      {#if selected}
        <h3>{selected.name}</h3>
        <p>{t(`tests-state-${selected.state}`)}{selected.level === "hint" ? ` (${t("tests-hinweis")})` : ""}</p>
        {#if selected.detail}<p class="txt">{selected.detail}</p>{/if}
        {#if selected.measured}<p>{t("tests-gemessen")}: <span class="mono">{selected.measured}</span></p>{/if}
        {#if selected.regs}<p class="mono">PC {hex(selected.regs.pc, 4)} A {hex(selected.regs.a)} X {hex(selected.regs.x)} Y {hex(selected.regs.y)} SP {hex(selected.regs.sp)} P {hex(selected.regs.flags)}</p>{/if}
        {#if selected.location}<button type="button" class="btn" onclick={() => void jumpTo(selected.location![0], selected.location![1] - 1, 0)}>{t("tests-quelle")}</button>{/if}
        <button type="button" class="btn" onclick={() => void jumpTo(selected.file, 0, 0)}>{t("tests-testdatei")}</button>
        {#if debugbar}<button type="button" class="btn" data-tests="debuggen" disabled={s?.running} onclick={() => void debugTest(selected.file, selected.name)}>{t("tests-debuggen")}</button>{/if}
      {:else}<p class="none">{t("tests-waehlen")}</p>{/if}
    </div>
  </div>
</div>

<style>
  .tp { flex: 1; min-height: 0; display: flex; flex-direction: column; font-size: var(--fs-2); }
  .bar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: var(--s-1) var(--s-2); }
  .bar input[type="search"] { padding: var(--s-1) var(--s-1); border-radius: var(--r-sm); border: 1px solid var(--line2); background: var(--card); color: var(--text); font: inherit; font-size: var(--fs-2); }
  .sel, .chk { font-size: var(--fs-2); color: var(--dim); display: flex; gap: var(--s-1); align-items: center; } .info { color: var(--dim); font-size: var(--fs-2); }
  .err { margin: 0; padding: var(--s-1) var(--s-3); color: var(--err); }
  .body { flex: 1; min-height: 0; display: flex; }
  .list { list-style: none; margin: 0; padding: 0 0 var(--s-3); overflow: auto; flex: 1.2; border-right: 1px solid var(--line); }
  .grp { display: flex; justify-content: space-between; padding: var(--s-1) var(--s-3) var(--s-1); color: var(--dim); font-size: var(--fs-1); font-weight: 600; } .ms { font-weight: 400; }
  .row { display: flex; gap: 8px; width: 100%; text-align: left; padding: var(--s-1) var(--s-3); border: 0; background: none; color: var(--text); font: inherit; cursor: pointer; }
  .row:hover, .row[aria-pressed="true"] { background: var(--accentbg); } .row:focus-visible { outline: none; box-shadow: var(--focus); }
  .mk { width: 14px; } .passed .mk { color: var(--ok); } .failed.error .mk, .timeout .mk { color: var(--err); } .failed.hint .mk { color: var(--warn); } .skipped .mk { color: var(--faint); }
  .nm { flex: 1; min-width: 0; } .state { color: var(--dim); } .meas { color: var(--faint); min-width: 70px; text-align: right; }
  .detail { flex: 1; overflow: auto; padding: var(--s-2) var(--s-3); } .detail h3 { margin: 0 0 4px; font-size: var(--fs-3); } .detail p { margin: 0 0 var(--s-1); } .txt { white-space: pre-wrap; } .none { color: var(--dim); }
  .detail .btn { margin-right: var(--s-1); }
</style>
