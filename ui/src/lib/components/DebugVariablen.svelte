<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { dq } from "../debug.svelte";
  import type { BasicStand, BasicVariable } from "../api";
  import { t } from "../i18n.svelte";
  // Variablen des BASIC-Programms (nur lesen): in der Seitenspalte knapp (Name, Typ, Wert), in der Ablage ganz, mit Feldern als Raster und Länge/Speicherort der Strings.
  // „Geändert seit dem vorigen Halt“ trägt Zeichen **und** Farbe.
  let { b, kompakt = false, halt = true, oeffnen }: { b: BasicStand; kompakt?: boolean; halt?: boolean; oeffnen?: () => void } = $props();
  const hex = (v: number) => v.toString(16).toUpperCase().padStart(4, "0");
  const passt = (v: BasicVariable) => { const f = dq.varFilter.trim().toUpperCase(); return !f || v.name.toUpperCase().includes(f) || v.kurz.toUpperCase().includes(f); };
  const liste = $derived(b.variablen.filter(passt));
  const typ = (v: BasicVariable) => ({ num: t("dbgui-var-typ-num"), int: t("dbgui-var-typ-int"), str: t("dbgui-var-typ-str"), fn: t("dbgui-var-typ-fn") })[v.art];
  /** Name eines Felds mit den höchsten Indizes wie im `DIM` */
  const anzeigename = (v: BasicVariable) => (v.dims.length ? `${v.name}(${v.dims.map((d) => d - 1).join(",")})` : v.name);
  const anzahl = (v: BasicVariable) => v.dims.reduce((a, d) => a * d, 1);
  /** zweidimensionale Felder als Raster: der erste Index zählt nach unten */
  const raster = (v: BasicVariable): (string | null)[][] => Array.from({ length: v.dims[0]! }, (_, z) => Array.from({ length: v.dims[1]! }, (_, s) => v.elemente.find((e) => e.index[0] === z && e.index[1] === s)?.wert ?? null));
</script>

<div class="vars" class:kompakt data-dbg={kompakt ? "variablen-kasten" : "variablen"}>
  {#if kompakt && b.variablen.length}<input class="inp such" type="search" data-dbg="var-filter" placeholder={t("dbgui-var-suchen")} aria-label={t("dbgui-var-suchen")} bind:value={dq.varFilter} />{/if}
  {#if !halt}<p class="dim small">{t("dbgui-laeuft-hinweis")}</p>
  {:else if !b.variablen.length}<p class="dim small" data-dbg="var-leer">{t("dbgui-var-leer")}</p>
  {:else if !liste.length}<p class="dim small">{t("dbgui-var-nichts")}</p>
  {:else}
    <div class="tab" role="table" aria-label={t("dbgui-var-titel")}>
      <div class="vz kopfz small dim" role="row"><span role="columnheader">{t("dbgui-var-name")}</span><span role="columnheader">{t("dbgui-var-typ")}</span><span role="columnheader">{t("dbgui-var-wert")}</span></div>
      {#each liste as v (v.kurz + v.dims.length)}
        <div class="vz" class:neu={v.geaendert} role="row" data-dbg="var" data-name={v.name}>
          <span class="mono nm" role="cell">{#if v.geaendert}<span class="pkt" aria-label={t("dbgui-var-geaendert")} data-dbg="var-geaendert">●</span>{/if}{anzeigename(v)}{#if !kompakt && v.name.toUpperCase() !== v.kurz}<span class="dim small"> {v.kurz}</span>{/if}</span>
          <span class="dim small" role="cell">{typ(v)}</span>
          <span class="mono wt" role="cell">
            {#if v.dims.length}{#if kompakt}<button type="button" class="lnk" data-dbg="var-feld" onclick={oeffnen}>{t("dbgui-var-elemente", { n: anzahl(v) })}</button>{:else}{t("dbgui-var-elemente", { n: anzahl(v) })}{/if}
            {:else}{v.art === "fn" ? "–" : v.wert}{#if !kompakt && v.art === "str" && v.adresse !== null}<span class="dim small ort">{t("dbgui-var-string", { n: v.laenge ?? 0, a: `$${hex(v.adresse)}` })}</span>{/if}{/if}
          </span>
        </div>
        {#if !kompakt && v.dims.length}
          {#if v.dims.length === 2}
            <div class="feld" data-dbg="feld"><!-- design-ok: Feldraster, Zellen mit Rand wie ein Gitter (DESIGN 11.7) --><table class="mono"><thead><tr><th></th>{#each { length: v.dims[1]! } as _, s (s)}<th scope="col">{s}</th>{/each}</tr></thead>
              <tbody>{#each raster(v) as zeile, z (z)}<tr><th scope="row">{z}</th>{#each zeile as w, s (s)}<td>{w ?? "…"}</td>{/each}</tr>{/each}</tbody></table></div>
          {:else}
            <div class="feld liste mono small" data-dbg="feld">{#each v.elemente as e (e.index.join(","))}<span><span class="dim">({e.index.join(",")})</span> {e.wert}</span>{/each}</div>
          {/if}
          {#if anzahl(v) > v.elemente.length}<p class="dim small">{t("dbgui-var-gekuerzt", { n: v.elemente.length, m: anzahl(v) })}</p>{/if}
        {/if}
      {/each}
    </div>
  {/if}
</div>

<style>
  .vars { display: flex; flex-direction: column; gap: var(--s-1); min-width: 0; min-height: 0; text-align: left; color: var(--text); }
  .vars:not(.kompakt) { overflow: auto; padding: var(--s-1) var(--s-3) var(--s-2); }
  .such { width: 100%; flex: none; }
  .tab { display: flex; flex-direction: column; min-width: 0; }
  .vz { display: grid; grid-template-columns: minmax(0, 1fr) 56px minmax(0, 1.4fr); gap: var(--s-2); align-items: center; min-height: var(--zeile-ablage); box-sizing: border-box; padding: 0; border-bottom: 1px solid var(--line); font-size: var(--fs-3); }
  .vars:not(.kompakt) .vz { grid-template-columns: minmax(0, 1fr) 72px minmax(0, 3fr); }
  .vz.kopfz { text-transform: uppercase; font-size: var(--fs-1); letter-spacing: 0.06em; }
  .nm, .wt { overflow-wrap: anywhere; min-width: 0; }
  .wt, .vz.kopfz span:last-child { text-align: right; }
  .vz.neu .wt, .vz.neu .nm { font-weight: 700; color: var(--warn); }
  .pkt { margin-right: var(--s-1); } .wt .ort { margin-left: var(--s-2); }
  .feld { overflow: auto; flex: none; max-height: 160px; padding: var(--s-1) 0; }
  .feld.liste { display: flex; flex-wrap: wrap; gap: var(--s-1) var(--s-3); }
  table { border-collapse: collapse; font-size: var(--fs-2); /* design-ok: Feldraster, Gitter der Elemente eines Feldes (DESIGN 11.7) */ }
  th { color: var(--dim); font-weight: 400; /* design-ok: Feldraster */ }
  th, td { border: 1px solid var(--line); padding: 0 var(--s-2); text-align: right; white-space: nowrap; /* design-ok: Feldraster */ }
  .lnk { font-size: var(--fs-2); color: var(--accent2); text-decoration: underline; background: none; border: 0; padding: 0; }
  .lnk:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  .dim { color: var(--dim); } .small { font-size: var(--fs-2); margin: 0; }
</style>
