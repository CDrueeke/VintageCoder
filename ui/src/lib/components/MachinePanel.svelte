<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import AreaButton from "./AreaButton.svelte";
  import { bau, buildRun, loadTargets, runStop } from "../bau.svelte";
  import { t } from "../i18n.svelte";
  import { ui } from "../state.svelte";
  import { aktiv, bildHolen, dbg, dbgOwn, fernText, hex as hx } from "../debug.svelte";
  import { fensterName, fensterZeigen } from "../fenster-haupt.svelte";
  // Maschine: Ziel, Zustand und Build-Ergebnis (Ladeadresse, Start, Segmente). Register, Flags und Bild kommen mit der Debug-Sitzung (E6).
  $effect(() => { if (ui.project) void loadTargets(); });
  const hex = (n: number) => "$" + n.toString(16).toUpperCase().padStart(4, "0");
  const info = $derived(bau.info);
  const state = $derived(bau.started ? t("machine-laeuft") : bau.running ? t("bar-baut") : t("machine-bereit"));
</script>

<div class="m">
  <div class="mh"><h2>{t("machine-title")}</h2><AreaButton area="panel" /></div>
  <dl>
    <dt>{t("machine-system")}</dt><dd>{bau.targets?.system ?? "–"}</dd>
    <dt>{t("machine-ziel")}</dt><dd>{bau.targets?.name ?? "–"}</dd>
    <dt>{t("machine-zustand")}</dt><dd role="status">{state}</dd>
  </dl>
  <div class="act">
    <button type="button" class="btn" disabled={bau.running} onclick={() => void buildRun()}>{t("bar-bauen")}</button>
    <button type="button" class="btn" disabled={bau.running || bau.starting} onclick={() => void buildRun({ then: "run" })}>{t("bar-starten")}</button>
    <button type="button" class="btn" disabled={!bau.started} onclick={() => void runStop()}>{t("bar-stopp")}</button>
  </div>
  {#if aktiv() && dbg.s}
    {@const d = dbg.s}
    <h3>{t("machine-debug")}</h3>
    <div data-mp="debug">
      {#if d.regs}<dl class="mono" data-mp="regs"><dt>PC</dt><dd>${hx(d.regs.pc, 4)}</dd><dt>A X Y</dt><dd>{hx(d.regs.a, 2)} {hx(d.regs.x, 2)} {hx(d.regs.y, 2)}</dd><dt>SP</dt><dd>{hx(d.regs.sp, 2)}</dd><dt>{t("machine-flags")}</dt><dd>{"NV-BDIZC".split("").map((f, i) => (d.regs!.flags & (0x80 >> i) ? f : "·")).join("")}</dd></dl>
      {:else}<p class="none">{d.running ? t("dbgui-status-laeuft") : t("dbgui-status-startet")}</p>{/if}
      {#if d.frame?.can}
        <div class="bild" data-mp="bild">{#if dbg.frame}<img src={dbg.frame.img} alt={t("dbgui-bild-alt")} width={Math.min(dbg.frame.w, 320)} />{:else}<span class="none">{t("dbgui-bild-leer")}</span>{/if}</div>
        <button type="button" class="btn" data-mp="bild-holen" onclick={() => void bildHolen()}>{t("dbgui-bild-aktualisieren")}</button>
      {/if}
    </div>
  {:else if !dbgOwn.abfragt}
    <!-- Das Debugger-Fenster fragt die Sitzung ab: hier steht nur der Kurzzustand, das volle Panel (Register, Flags, Bild) steht dort -->
    <h3>{t("machine-debug")}</h3>
    <div data-mp="debug-fenster">
      <p class="fern" role="status" data-mp="fern">{fernText()}</p>
      <p class="none" data-mp="fern-hinweis">{t("machine-fern-hinweis")}</p>
      <button type="button" class="btn" data-mp="fern-zeigen" onclick={() => void fensterZeigen("debugger")}>{t("fenster-zeigen", { name: fensterName("debugger") })}</button>
    </div>
  {/if}
  <h3>{t("machine-bau")}</h3>
  {#if info}
    <dl>
      <dt>{t("machine-quelle")}</dt><dd class="mono">{info.rel}</dd>
      <dt>{t("machine-datei")}</dt><dd class="mono">{info.artifact.split("/").slice(-2).join("/")}</dd>
      <dt>{t("machine-groesse")}</dt><dd>{t("machine-bytes", { n: info.size })}</dd>
      <dt>{t("machine-start")}</dt><dd class="mono">{info.run !== null ? hex(info.run) : "–"}</dd>
    </dl>
    <table class="tbl mt">
      <thead><tr><th>{t("machine-segment")}</th><th class="r">{t("machine-von")}</th><th class="r">{t("machine-bis")}</th><th class="r">{t("machine-laenge")}</th></tr></thead>
      <tbody>{#each info.segments as [s, l], i (i)}<tr class="mono"><td>{i + 1}</td><td class="r">{hex(s)}</td><td class="r">{hex(s + l - 1)}</td><td class="r">{l}</td></tr>{/each}</tbody>
    </table>
  {:else}<p class="none leer" data-mp="kein-bau">{t("machine-kein-bau")}</p>{/if}
  {#if !aktiv() && dbgOwn.abfragt}<p class="note">{t("machine-spaeter")}</p>{/if}
</div>

<style>
  .mh { display: flex; align-items: center; justify-content: space-between; }
  .m { padding: var(--s-2) var(--s-3); font-size: var(--fs-2); overflow: auto; height: 100%; box-sizing: border-box; }
  h2 { font-size: var(--fs-3); margin: 0 0 8px; } h3 { font-size: var(--fs-2); margin: var(--s-3) 0 var(--s-1); color: var(--dim); }
  dl { display: grid; grid-template-columns: auto 1fr; gap: var(--s-1) var(--s-3); margin: 0; } dt { color: var(--dim); } dd { margin: 0; word-break: break-all; }
  .act { display: flex; gap: var(--s-1); margin-top: var(--s-2); flex-wrap: wrap; }
  .mt { margin-top: var(--s-2); }
  .leer { border: 1px dashed var(--line); border-radius: var(--r-sm); padding: var(--s-3) var(--s-3); text-align: center; margin: 0; }
  [data-mp=debug-fenster] .fern { margin: 8px 0 4px; } [data-mp=debug-fenster] .none { margin: 0 0 var(--s-1); } [data-mp=debug-fenster] .btn { margin-top: 2px; }
  [data-mp=debug] .none { margin: 8px 0 var(--s-1); } [data-mp=debug] .bild { margin-top: 8px; } [data-mp=debug] .btn { margin-top: var(--s-1); }
  .none, .note { color: var(--dim); } .note { margin-top: 16px; font-size: var(--fs-1); }
</style>
