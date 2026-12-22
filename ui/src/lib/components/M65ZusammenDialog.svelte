<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Segment from "./Segment.svelte";
  import { call, type M65Plan } from "../api";
  import { cfg, zielOp, zl } from "../settings.svelte";
  import { fail } from "../state.svelte";
  import { t } from "../i18n.svelte";
  import Dialog from "./Dialog.svelte";
  // Rückfrage vor dem Zusammenführen zweier alter MEGA65-Einträge (dev#105): wählen, was zusammengehört und welcher von zwei abweichenden Werten gilt. „Abbrechen“ hat den Fokus.
  type Mach = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any
  let { usb, eth, onzu }: { usb: Mach[]; eth: Mach[]; onzu: () => void } = $props();
  let open = $state(true);
  // Bei mehreren Kandidaten wird nichts vorgewählt
  let u = $state(""); let e = $state(""); let plan = $state<M65Plan | null>(null); let wahl = $state<Record<string, "usb" | "eth">>({});
  $effect(() => { if (usb.length === 1) u = String(usb[0]!.id); if (eth.length === 1) e = String(eth[0]!.id); });
  $effect(() => {
    const paar = [u, e] as const; plan = null; wahl = {};
    if (paar[0] && paar[1]) void call("settings_merge_plan", { settings: $state.snapshot(cfg.draft!), usb: paar[0], eth: paar[1] }).then((p) => { if (paar[0] === u && paar[1] === e) plan = p; }).catch(fail);
  });
  $effect(() => { if (!open) onzu(); });
  let abbrechen = $state<HTMLButtonElement | null>(null);
  $effect(() => { const b = abbrechen; if (b) setTimeout(() => b.focus(), 0); });
  const FELDER = ["name", "device", "baud", "eth_iface", "host", "sd_dir", "sd_overwrite", "run_after"] as const;
  const FELDNAME: Record<string, string> = { name: "ziele-name", device: "ziele-geraet", baud: "ziele-zf-baud", eth_iface: "ziele-schnittstelle", host: "ziele-host", sd_dir: "ziele-sd-ordner", sd_overwrite: "ziele-sd-ohne-frage", run_after: "ziele-run-nach" };
  const zeigen = (feld: string, v: string): string => {
    if (feld === "sd_overwrite" || feld === "run_after") return t(v === "true" ? "ziele-zf-ja" : "ziele-zf-nein");
    if (v) return v;
    if (feld === "baud") return "2000000";
    if (feld === "eth_iface") return t("ziele-zf-iface-auto");
    if (feld === "sd_dir") return t("ziele-zf-oberste");
    return t("ziele-zf-leer");
  };
  const konflikt = (feld: string) => plan?.conflicts.find((k) => k.field === feld);
  // gezeigt werden die abweichenden Werte, dazu immer Name, beide Schnittstellen und was nicht auf der Vorgabe steht
  const zeilen = $derived(!plan ? [] : FELDER.filter((f) => konflikt(f) || f === "name" || f === "device" || f === "eth_iface" || (f === "baud" && plan!.result.baud) || (f === "host" && plan!.result.host) || (f === "sd_dir" && plan!.result.sd_dir) || (f === "sd_overwrite" && plan!.result.sd_overwrite === "true") || (f === "run_after" && plan!.result.run_after === "false")));
  const bereit = $derived(!!plan && plan.conflicts.every((k) => wahl[k.field]));
  const ohneUsb = $derived(!!plan && !plan.result.device && !konflikt("device"));
  const kennung = (m: Mach, weg: "usb" | "eth"): string => `${m.name || m.id} · ${weg === "usb" ? (m.device || t("ziele-zf-ohne-schnittstelle")) : (m.eth_iface || t("ziele-zf-iface-auto"))}${m.sd_dir ? " · " + m.sd_dir : ""}`;
  async function ja(): Promise<void> {
    if (!bereit) return; const geht = [u, e];
    const op = { kind: "merge_m65", usb: u, eth: e, choices: $state.snapshot(wahl) };
    open = false; await zielOp(op); for (const id of geht) delete zl.proben["hw:" + id];
  }
</script>

<Dialog bind:open title={t("ziele-zf-titel")}>
  {#snippet children()}
    <div class="zf" data-zf="inhalt">
      <p>{t("ziele-zf-was")}</p>
      <p class="warn">{t("ziele-zf-gleich")}</p>
      {#each [{ weg: "usb" as const, liste: usb, titel: "ziele-zf-eintrag-usb" }, { weg: "eth" as const, liste: eth, titel: "ziele-zf-eintrag-eth" }] as g (g.weg)}
        <fieldset data-zf={"eintrag-" + g.weg}><legend>{t(g.titel)}</legend>
          {#each g.liste as m (m.id)}
            {#if g.liste.length === 1}<p>{kennung(m, g.weg)}</p>{/if}
          {/each}
          {#if g.liste.length > 1}<Segment spalte label={t(g.titel)} value={g.weg === "usb" ? u : e} onselect={(id) => { if (g.weg === "usb") u = id; else e = id; }} items={g.liste.map((m) => ({ id: m.id, label: kennung(m, g.weg), data: { "data-zf-wahl": m.id } }))} />{/if}
        </fieldset>
      {/each}
      {#if plan}
        <h4>{t("ziele-zf-ergebnis")}</h4>
        {#each zeilen as f (f)}
          {@const k = konflikt(f)}
          {#if k}
            <fieldset data-zf={"konflikt-" + f}><legend>{t("ziele-zf-abweichend", { feld: t(FELDNAME[f]!) })}</legend>
              <Segment spalte label={t(FELDNAME[f]!)} value={wahl[f] ?? ""} onselect={(id) => { wahl[f] = id as "usb" | "eth"; }} items={(["usb", "eth"] as const).map((s) => ({ id: s, label: t(s === "usb" ? "ziele-zf-vom-usb" : "ziele-zf-vom-eth", { wert: zeigen(f, k[s]) }), data: { "data-zf-wahl": s } }))} />
            </fieldset>
          {:else}<p data-zf={"wert-" + f}><span class="dim">{t(FELDNAME[f]!)}:</span> {zeigen(f, plan.result[f])}</p>{/if}
        {/each}
        <h4>{t("ziele-zf-entfaellt")}</h4>
        <ul data-zf="entfaellt">
          <li>{t("ziele-zf-weg-eintrag")}</li>
          {#if plan.conflicts.length}<li>{t("ziele-zf-weg-werte")}</li>{/if}
          {#if plan.perAction}<li>{t("ziele-zf-weg-je-aktion")}</li>{/if}
          {#if plan.password}<li>{t("ziele-zf-weg-passwort")}</li>{/if}
        </ul>
        {#if ohneUsb}<p class="warn" data-zf="ohne-usb">{t("ziele-zf-ohne-usb")}</p>{/if}
        <p>{t("ziele-zf-startziel")}</p>
        <p class="dim">{t("ziele-zf-speichern")}</p>
      {/if}
      {#if !bereit}<p class="dim" role="status" data-zf="offen">{t("ziele-zf-offen")}</p>{/if}
    </div>
  {/snippet}
  {#snippet footer()}<button bind:this={abbrechen} type="button" class="btn" data-zf="abbrechen" onclick={() => (open = false)}>{t("dialog-abbrechen")}</button><button type="button" class="btn pri" data-zf="ja" disabled={!bereit} onclick={() => void ja()}>{t("ziele-zf-ja-knopf")}</button>{/snippet}
</Dialog>

<style>
  .zf { display: flex; flex-direction: column; gap: 8px; overflow-wrap: anywhere; } p, ul { margin: 0; } ul { padding-left: var(--s-4); }
  h4 { margin: 4px 0 0; font-size: var(--fs-1); letter-spacing: 0.07em; text-transform: uppercase; color: var(--dim); }
  fieldset { border: 0; margin: 0; padding: 0; min-width: 0; display: flex; flex-direction: column; gap: 4px; } legend { padding: 0; margin-bottom: 4px; font-weight: 600; }
  .dim { color: var(--dim); } .warn { color: var(--warn); }
</style>
