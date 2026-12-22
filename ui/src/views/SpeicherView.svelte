<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { untrack } from "svelte";
  import { hex, loadSpeicher, speicherPreset, spk } from "../lib/daten.svelte";
  import Rahmen from "../lib/components/Rahmen.svelte";
  import Kasten from "../lib/components/Kasten.svelte";
  import type { Gruppe } from "../lib/components/leiste";
  import { bau } from "../lib/bau.svelte";
  import { zumQuelltext } from "../lib/debug.svelte";
  import { t } from "../lib/i18n.svelte";
  import { ui } from "../lib/state.svelte";
  // Speicherkarte im gemeinsamen Rahmen (DESIGN.md §4): 256 Seiten zu 256 Byte (16 × 16) aus dem letzten Build. Kopfzeile ohne Datei-Aktionen (die Karte gehört zu keiner Datei), Werkzeugleiste mit dem Filter,
  // Liste der Bereiche nach Art, in der Mitte die Karte, Seitenspalte (Bedienung und Bankumschaltung = Werkzeug, Programm = Dokument, gewählte Seite und Prüfungen = Info), Fußzeile (gewählte Seite).
  // nach einem Build bleibt die gewählte Seite (auch beim Lösen in ein Fenster: dort kommt sie mit dem Stand an)
  $effect(() => { void bau.info; void loadSpeicher(untrack(() => spk.info?.sel)); });
  const info = $derived(spk.info);
  const farbe: Record<string, string> = { zeropage: "#9aa3b2", stack: "#6b7686", screen: "#7dd3fc", sprites: "#fbbf24", charset: "#4ade80", music: "#fb923c", io: "#3f4858", rom: "#3a4352", basic: "#e879f9", free: "#232830" };
  const filterOk = (art: string, used: number) => spk.filter === "all" || (spk.filter === "prog" && used > 0) || (spk.filter === "ram" && art === "ram") || (spk.filter === "rom" && /rom|module/.test(art)) || (spk.filter === "io" && art === "io");
  const bereiche = $derived.by(() => { if (!info?.pages || !info.legend) return []; return info.legend.map((l) => { const ps = info.pages!.map((p, i) => ({ k: p[1], i })).filter((x) => x.k === l.key); return { ...l, first: ps[0]?.i ?? 0, n: ps.length }; }); });
  const filter = $derived([{ id: "all", label: t("spk-alle") }, { id: "prog", label: t("spk-programm") }, { id: "ram", label: "RAM" }, { id: "rom", label: "ROM" }, { id: "io", label: t("spk-ea") }] as const);
  const seiteWaehlen = (i: number) => void loadSpeicher(i);
  let fokus = $state(0); $effect(() => { if (info?.sel !== undefined) fokus = info.sel; });
  function taste(e: KeyboardEvent) {
    const d = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : e.key === "ArrowDown" ? 16 : e.key === "ArrowUp" ? -16 : e.key === "Home" ? -fokus : e.key === "End" ? 255 - fokus : 0; if (!d) return;
    e.preventDefault(); const n = Math.max(0, Math.min(255, fokus + d)); fokus = n; seiteWaehlen(n); queueMicrotask(() => document.querySelector<HTMLElement>(`[data-spk=seite][data-p='${n}']`)?.focus());
  }
  const stufe = (l: string) => (l === "ok" ? "✓" : l === "info" ? "·" : l === "warn" ? "⚠" : "✗");
  const name = $derived(ui.project?.name ?? "");
  const masse = $derived(t("spk-kaestchen"));
  /** ③ Werkzeugleiste: der Filter der Karte (nur Anzeige, nichts davon wird gespeichert) */
  const werkzeuge = $derived<Gruppe[]>([{ id: "filter", label: t("spk-filter"), aktionen: filter.map((f) => ({ id: `filter-${f.id}`, label: `${t("spk-filter")}: ${f.label}`, text: f.label, an: spk.filter === f.id, data: { "data-spk": "filter", "data-id": f.id }, run: () => (spk.filter = f.id) })) }]);
</script>

{#if !info?.built}
  <div class="blank" data-spk="empty" aria-label={t("view-title-speicher")}><h2>{t("spk-leer-titel")}</h2><p>{t("spk-leer-text", { taste: ui.commands.find((c) => c.id === "bauen")?.keysDisplay ?? "F7" })}</p></div>
{:else}
  <Rahmen fenster="speicher" label={t("view-title-speicher")} art={t("spk-marke")} {name} {masse} datei={[]} {werkzeuge} listeTitel={t("spk-bereiche")} flaecheLabel={t("spk-karte")}>
    {#snippet liste()}
      <div class="rk-kopf"><h3 class="kapitel">{t("spk-bereiche")}</h3><span class="rk-anzahl">{bereiche.length}</span></div>
      <ul class="rk-eintraege" data-spk="bereiche">{#each bereiche as b (b.key)}<li><button type="button" class="rk-eintrag" onclick={() => seiteWaehlen(b.first)}><i class="dot" style={`background:${farbe[b.key] ?? "#888"}`}></i><span class="rk-nm">{b.label}</span><span class="mono rk-dim">${hex(b.first << 8, 4)}</span></button></li>{/each}</ul>
    {/snippet}

    {#snippet flaeche()}
      <div class="karte" role="listbox" aria-label={t("spk-karte-label")} tabindex="-1" data-spk="karte" onkeydown={taste}>
        {#each Array.from({ length: 16 }, (_, r) => r) as r (r)}
          <div class="kz" role="presentation"><span class="ra mono">${hex(r << 12, 4)}</span>
            {#each Array.from({ length: 16 }, (_, c) => r * 16 + c) as i (i)}{@const pg = info.pages![i]!}
              <button type="button" role="option" class="pz" class:sel={i === info.sel} class:used={pg[2] > 0} class:dim={!filterOk(pg[0], pg[2])} style={`background:${farbe[pg[1]] ?? "#333"}`} tabindex={i === fokus ? 0 : -1} aria-selected={i === info.sel} aria-setsize={256} aria-posinset={i + 1}
                aria-label={t("spk-seite-ansage", { p: hex(i, 2), kat: pg[1], used: pg[2] })} data-spk="seite" data-p={i} onclick={() => seiteWaehlen(i)}>{#if pg[2] > 0}<b style={`height:${Math.max(2, Math.round((pg[2] / 256) * 100))}%`}></b>{/if}</button>
            {/each}</div>
        {/each}
      </div>
    {/snippet}

    {#snippet seite()}
      <Kasten titel={t("spk-bedienung")} art="werkzeug">
        <p class="rk-text rk-dim">{t("spk-hinweis")}</p>
        {#if info.banking}{@const b = info.banking}
          <hr />
          <span class="kapitel">{b.register.name} (${hex(b.register.addr, 4)})</span>
          <div class="presets" role="radiogroup" aria-label={t("spk-umschaltung")} data-spk="presets">{#each b.presets as p (p.id)}<button type="button" role="radio" class="pre" class:on={p.id === b.selected} aria-checked={p.id === b.selected} data-spk="preset" onclick={() => void speicherPreset(p.id)}>{p.label}</button>{/each}</div>
          {#if b.presets.find((p) => p.id === b.selected)?.note}<p class="rk-text rk-dim">{b.presets.find((p) => p.id === b.selected)?.note}</p>{/if}
        {/if}
      </Kasten>

      <Kasten titel={t("spk-programm-titel")} art="dokument">
        <dl class="rk-werte"><dt>{t("spk-belegt")}</dt><dd data-spk="used">{info.program} {t("spk-byte")}</dd><dt>{t("spk-frei")}</dt><dd data-spk="free">{info.free} {t("spk-byte")}</dd></dl>
      </Kasten>

      <Kasten titel={info.detail ? t("spk-seite", { p: hex(info.detail.page, 2) }) : t("spk-seite-titel")} art="info">
        {#if info.detail}{@const d = info.detail}
          <dl class="rk-werte">
            <dt>{t("spk-adresse")}</dt><dd data-spk="adresse">${hex(d.from, 4)}–${hex(d.to, 4)}</dd>
            <dt>{t("spk-art")}</dt><dd data-spk="art">{d.kind} · {d.category}</dd>
            {#if d.used > 0}<dt>{t("spk-programm-belegt")}</dt><dd>{d.used} / 256</dd>{/if}
            {#each d.symbols as s (s[0] + s[1])}<dt class="nm">{s[0]}</dt><dd>${hex(s[1], 4)}</dd>{/each}
          </dl>
          {#each d.sources as q (q[0] + q[1])}<button type="button" class="lnk" onclick={() => void zumQuelltext(q[0], q[1])}>{q[0]}:{q[1]}{q[2] !== q[1] ? `–${q[2]}` : ""}</button>{/each}
        {/if}
        <hr />
        <span class="kapitel">{t("spk-pruefungen")}</span>
        <ul class="rk-eintraege" data-spk="pruefungen">{#each info.checks ?? [] as c (c.text)}<li class={`ck ${c.level}`}><span aria-hidden="true">{stufe(c.level)}</span><span>{c.text}</span></li>{/each}</ul>
      </Kasten>
    {/snippet}

    {#snippet fuss()}
      {#if info.detail}<span data-spk="fuss">{t("spk-seite", { p: hex(info.detail.page, 2) })}</span><span>${hex(info.detail.from, 4)}–${hex(info.detail.to, 4)}</span><span>{info.detail.kind} · {info.detail.category}</span>{/if}
    {/snippet}
  </Rahmen>
{/if}

<style>
  .blank { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: var(--s-2); color: var(--dim); text-align: center; padding: var(--s-4); } .blank h2 { color: var(--text); font-size: var(--fs-5); } .blank p { max-width: 440px; }
  .dot { width: 10px; height: 10px; border-radius: 3px; flex: none; } .nm { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0; }
  .karte { flex: 1; min-height: 0; overflow: auto; padding: var(--s-3); display: flex; flex-direction: column; gap: var(--s-1); }
  .kz { display: grid; grid-template-columns: 6ch repeat(16, minmax(0, 1fr)); gap: var(--s-1); align-items: center; } .ra { font-size: var(--fs-1); text-align: right; padding-right: var(--s-1); color: var(--dim); }
  .pz { aspect-ratio: 1.15; border-radius: var(--r-sm); border: 1px solid var(--line2); position: relative; padding: 0; min-width: 0; cursor: pointer; } .pz.dim { opacity: 0.28; } .pz.sel { outline: 2px solid var(--accent); outline-offset: 1px; } .pz:focus-visible { outline: 3px solid var(--accent2); outline-offset: 1px; }
  .pz b { position: absolute; left: 3px; right: 3px; bottom: 2px; background: var(--accent2); border-radius: 2px; opacity: 0.9; }
  .lnk { color: var(--accent2); text-decoration: underline; font-size: var(--fs-2); text-align: left; }
  .presets { display: flex; flex-direction: column; gap: var(--s-1); } .pre { text-align: left; padding: var(--s-1) var(--s-2); border-radius: var(--r-sm); font-size: var(--fs-2); border: 1px solid var(--line2); } .pre.on { background: var(--accentbg); border-color: var(--accent); color: var(--accent2); }
  .ck { display: flex; gap: var(--s-2); font-size: var(--fs-2); } .ck.warn { color: var(--warn); } .ck.err { color: var(--err); } .ck.ok { color: var(--ok); }
</style>
