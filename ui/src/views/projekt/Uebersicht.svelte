<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Kasten from "../../lib/components/Kasten.svelte";
  import { pj } from "../../lib/projekt.svelte";
  import { bau, buildRun } from "../../lib/bau.svelte";
  import { setSub, ui } from "../../lib/state.svelte";
  import { t } from "../../lib/i18n.svelte";
  import { groesse, heute, uhr, zeitpunkt } from "../../lib/projektfmt";
  // Übersicht: wo das Projekt liegt, was „Starten“ tut, was zuletzt als Build entstand und was zu beachten ist (mit Sprung zur passenden Seite)
  const i = $derived(pj.info);
  const z = $derived(i?.targets[0]);
  const emulator = $derived.by(() => {
    if (!z) return "";
    const eigen = z.emulators.find((e) => e.id === z.defaultEmulator)?.name;
    return eigen ? t("projekt-emulator-aus-projekt", { e: eigen }) : t("projekt-aus-einstellungen-wert", { e: z.globalEmulator || "–" });
  });
  const gebaut = $derived(i?.outputs.filter((o) => o.kind === "program" || o.kind === "disk") ?? []);
  const zeit = (ms: number) => (heute(ms) ? t("projekt-heute", { z: uhr(ms) }) : zeitpunkt(ms));
  const stand = $derived.by(() => {
    if (bau.last) return { art: bau.last.ok ? "ok" : "bad", text: `${t(bau.last.ok ? "projekt-bau-erfolgreich" : "projekt-bau-fehlgeschlagen", { n: bau.last.errors })} · ${zeit(bau.last.at)}` };
    const neu = Math.max(0, ...gebaut.map((o) => o.time));
    return neu ? { art: "dim", text: `${t("projekt-zuletzt-gebaut")} · ${zeit(neu)}` } : { art: "dim", text: t("projekt-noch-nicht-gebaut") };
  });
  const hinweise = $derived.by(() => {
    if (!i) return [];
    const h: { art: "warn" | "bad"; text: string; ziel: "einstellungen" | "ausgabe" }[] = [];
    for (const f of i.missing) h.push({ art: "warn", text: t("projekt-hinweis-fehlt", { f }), ziel: "einstellungen" });
    const dfehlt = [...new Set([...(i.disk ? [i.disk] : []), ...i.disks].flatMap((d) => d.entries).filter((e) => e.file && e.missing).map((e) => e.file))];
    for (const f of dfehlt) h.push({ art: "warn", text: t("projekt-hinweis-fehlt-diskette", { f }), ziel: "ausgabe" });
    // Meldungen der Prüfung, soweit sie nicht schon als fehlende Datei dastehen
    for (const e of i.errors) if (!i.missing.some((f) => e.includes(f))) h.push({ art: "bad", text: e, ziel: "einstellungen" });
    for (const w of i.warnings) if (![...i.missing, ...dfehlt].some((f) => w.includes(f))) h.push({ art: "warn", text: w, ziel: "einstellungen" });
    return h;
  });
</script>

{#if i}
  <div class="u" data-pj="uebersicht">
    <Kasten seite label={i.name} data={{ "data-pj-karte": "projekt" }}>
      <div class="pjrow">
        <h3 data-pj="name">{i.name}</h3>
        {#if z}<span class="chip">{z.system.toUpperCase()}{z.system === "plus4" ? " · " + (z.memories.find((m) => m.id === z.memory)?.label ?? "") : ""}{z.variants.length ? " · " + (z.variant || z.variants[0]!).toUpperCase() : ""}</span>{/if}
        <span class="sp"></span>
        <button type="button" class="btn" data-pj="bauen-knopf" disabled={bau.running} onclick={() => void buildRun()}>{t("bar-bauen")}</button>
        <button type="button" class="btn pri" data-pj="starten-knopf" disabled={bau.running} onclick={() => void buildRun({ then: "run" })}>{t("bar-starten")}</button>
      </div>
      {#if i.description}<p class="dim">{i.description}</p>{/if}
      <dl>
        <dt>{t("projekt-ort")}</dt><dd class="mono" data-pj="ort">{ui.project?.pretty}</dd>
        <dt>{t("projekt-startdatei")}</dt><dd class="mono" data-pj="start">{i.mainEffective ? `★ ${i.mainEffective}` : t("projekt-kein-programm")}</dd>
        <dt>{t("projekt-emulator")}</dt><dd data-pj="emulator">{emulator}</dd>
      </dl>
    </Kasten>
    <Kasten seite label={t("projekt-letzter-bau")} data={{ "data-pj-karte": "bau" }}>
      <h3 data-pj="bau-ergebnis"><span class={`dot ${stand.art}`} aria-hidden="true"></span>{stand.text}</h3>
      {#if gebaut.length}
        <div class="tblscroll"><table class="tbl">
          <thead><tr><th>{t("projekt-spalte-datei")}</th><th class="num">{t("projekt-spalte-groesse")}</th><th class="num">{t("projekt-spalte-zeit")}</th></tr></thead>
          <tbody>{#each gebaut as o (o.file)}<tr data-pj-ausgabe={o.file}><td class="mono">{o.file}</td><td class="num">{groesse(o.size)}</td><td class="num">{zeitpunkt(o.time)}</td></tr>{/each}</tbody>
        </table></div>
      {/if}
    </Kasten>
    {#if hinweise.length}
      <Kasten seite label={t("projekt-hinweise")} data={{ "data-pj-karte": "hinweise" }}>
        <h3><span class="dot warn" aria-hidden="true"></span>{t("projekt-hinweise")}</h3>
        {#each hinweise as h, n (n)}
          <div class="pjrow" data-pj="hinweis"><p class={h.art}>{h.art === "bad" ? "●" : "▲"} {h.text}</p><span class="sp"></span>
            <button type="button" class="btn sm" data-pj-zur={h.ziel} onclick={() => setSub("projekt", h.ziel)}>{t(h.ziel === "ausgabe" ? "projekt-zur-ausgabe" : "projekt-zu-einstellungen")}</button></div>
        {/each}
      </Kasten>
    {/if}
  </div>
{/if}

<style>
  .u { display: flex; flex-direction: column; gap: 12px; max-width: 980px; }
  .chip { font-size: var(--fs-1); padding: var(--s-1) var(--s-2); border-radius: var(--r-pill); border: 1px solid var(--line2); color: var(--dim); }
  .sp { flex: 1; }
  dl { display: grid; grid-template-columns: max-content 1fr; gap: 4px var(--s-4); margin: 0; font-size: var(--fs-2); } dt { color: var(--dim); } dd { margin: 0; overflow-wrap: anywhere; }
  .dot { width: 9px; height: 9px; border-radius: 50%; flex: none; background: var(--dim); } .dot.ok { background: var(--ok); } .dot.warn { background: var(--warn); } .dot.bad { background: var(--err); }
</style>
