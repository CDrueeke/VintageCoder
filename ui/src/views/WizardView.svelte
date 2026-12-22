<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Kasten from "../lib/components/Kasten.svelte";
  import Ankreuzfeld from "../lib/components/Ankreuzfeld.svelte";
  import Tooltip from "../lib/components/Tooltip.svelte";
  import Ziele from "./einst/Ziele.svelte";
  import Roms from "./einst/Roms.svelte";
  import Segment from "../lib/components/Segment.svelte";
  import Switch from "../lib/components/Switch.svelte";
  import { cfg, ordnerWaehlen, romsLaden, zieleLaden, zl } from "../lib/settings.svelte";
  import { ed, fontStep, setPrettyLine, toggleWrap } from "../lib/editor.svelte";
  import { setLanguage, setTheme, setZoom, ui, type Theme } from "../lib/state.svelte";
  import { schalten, thema, wizBeenden, wizRueckgaengig, wizSchritt, wizSetzen, wizSpaeter, wizSpeichern, wizSystem, wizUebernehmen, wizWeg, wizFragen, wz } from "../lib/wiz.svelte";
  import { t } from "../lib/i18n.svelte";
  import type { LangChoice } from "../lib/api";
  // Einrichtungsassistent (E12.3): ein Assistent, zwei Wege (Schnelleinrichtung, alles selbst) und Teil-Assistenten. Er arbeitet auf einem Entwurf; geschrieben wird erst bei „Übernehmen“ (mit Sicherung, danach Rückgängig).
  const d = $derived(wz.data); const th = $derived(thema()); const idx = $derived(wz.step);
  const gruppen = $derived.by(() => { const g: { name: string; items: { id: string; title: string; i: number }[] }[] = []; (d?.steps ?? []).forEach((s, i) => { let x = g.find((y) => y.name === s.group); if (!x) { x = { name: s.group, items: [] }; g.push(x); } x.items.push({ id: s.id, title: s.title, i }); }); return g; });
  $effect(() => { if (th === "emulators" || th === "hardware" || th === "start_target" || th === "toolchain") void zieleLaden(); });
  $effect(() => { if (th === "roms") void romsLaden(); });
  const sprachen = $derived([{ id: "auto", label: t("einst-sprache-auto") }, { id: "de", label: "Deutsch" }, { id: "en", label: "English" }]);
  const schemata = $derived([{ id: "system", label: t("einst-schema-system") }, { id: "dark", label: t("einst-schema-dunkel") }, { id: "light", label: t("einst-schema-hell") }]);
  const geaendert = $derived((d?.changes ?? []).filter((c) => c.kind !== "same"));
  const bereiche = $derived([...new Set(geaendert.map((c) => c.area))]);
  async function schema(id: string) { setTheme(id as Theme); await wizSetzen({ view: { scheme: id } }); }
  async function zoom(dz: number) { setZoom(ui.zoom + dz); await wizSetzen({ view: { zoom: ui.zoom } }); }
  async function schrift(ds: number) { fontStep(ds); await wizSetzen({ view: { font: ed.fontSize } }); }
  const hatSystem = (id: string) => !!(d?.settings.targets as { system: string }[] | undefined)?.some((x) => x.system === id);
  const letzter = $derived(!!d && idx >= d.steps.length - 1); const vorletzterSummary = $derived(th === "summary");
  function taste(e: KeyboardEvent) { if (e.key === "Escape") { e.preventDefault(); void wizBeenden(true); } }
  async function ordner(e: Event) { const v = (e.currentTarget as HTMLInputElement).value.replace(/^~/, cfg.home ?? "~"); if (cfg.draft) cfg.draft.projects_dir = v; await wizSpeichern(); }
  async function ordnerWahl() { await ordnerWaehlen(); await wizSpeichern(); }
  // „Erstes Projekt“: nach dem Übernehmen direkt ein neues Projekt anlegen oder das erste kopierte Beispiel öffnen
  const bsp = $derived(wz.report?.copied.find((c) => /\/(jumprun|hello)$/.test(c)) ?? wz.report?.copied[0] ?? "");
  async function erstesProjekt(was: string) {
    const dest = wz.data?.examples.destEffective;   // vor dem Beenden merken
    await wizBeenden(false);
    if (was === "::new") { const { runCommand } = await import("../lib/commands"); await runCommand("projekt_neu"); return; }
    if (dest) { const { openProject } = await import("../lib/state.svelte"); await openProject(`${dest}/${was.replace(/^atari8\//, "atari/")}`); }
  }
</script>

<svelte:window onkeydown={taste} />
{#if d}
<div class="wz" aria-label={t("wiz-titel")} data-wz="assistent">
  <nav class="card rail" aria-label={t("wiz-schritte")}>
    <h3>{t("wiz-titel")}</h3>
    {#each gruppen as g (g.name)}<div class="grp"><span class="gn">{g.name}</span>{#each g.items as s (s.id)}<button type="button" class="st" class:on={s.i === idx} class:done={s.i < idx} aria-current={s.i === idx ? "step" : undefined} data-wz="schritt" data-s={s.id} disabled={s.i > idx + 1 && s.i !== idx} onclick={() => { void wizSpeichern(); wz.step = s.i; }}>{s.i + 1}. {s.title}</button>{/each}</div>{/each}
  </nav>

  <section class="card main" aria-label={d.steps[idx]?.title} data-wz={`thema-${th}`}>
    <h2>{d.steps[idx]?.title}</h2>
    {#if th === "welcome"}
      <Kasten seite titel={t("einst-sprache")}><Segment small label={t("einst-sprache")} items={sprachen} value={ui.choice === "xx" ? "auto" : ui.choice} onselect={(id) => void setLanguage(id as LangChoice)} /></Kasten>
      <Kasten seite><p>{t("wiz-willkommen-text")}</p>
        <div class="row"><button type="button" class="btn" class:pri={d.mode === "quick"} data-wz="weg-schnell" onclick={() => void wizWeg("quick")}>{t("wiz-schnell")}</button><button type="button" class="btn" class:pri={d.mode === "full"} data-wz="weg-voll" onclick={() => void wizWeg("full")}>{t("wiz-voll")}</button></div>
        <p class="small dim">{t("wiz-keine-installation")}</p></Kasten>
      {#if d.later.length}<p class="small warn">{t("wiz-unvollstaendig")}</p>{/if}
      <Kasten seite><Switch checked={!d.disabled} label={t("wiz-beim-start-fragen")} onchange={(on) => void wizFragen(on ? "again" : "never")} /><p class="small dim">{t("wiz-beim-start-fragen-hinweis")}</p></Kasten>
    {:else if th === "design"}
      <Kasten seite titel={t("einst-schema")}><Segment small label={t("einst-schema")} items={schemata} value={d.view.scheme} onselect={(id) => void schema(id)} /></Kasten>
      <Kasten seite titel={t("einst-zoom")}><div class="row"><Tooltip text={t("einst-zoom-kleiner")}><button type="button" class="ibtn" aria-label={t("einst-zoom-kleiner")} data-wz="zoom-minus" onclick={() => void zoom(-0.1)}>−</button></Tooltip><span class="mono" data-wz="zoom">{Math.round(ui.zoom * 100)} %</span><Tooltip text={t("einst-zoom-groesser")}><button type="button" class="ibtn" aria-label={t("einst-zoom-groesser")} data-wz="zoom-plus" onclick={() => void zoom(0.1)}>+</button></Tooltip></div></Kasten>
      <Kasten seite titel={t("einst-schrift")}><div class="row"><Tooltip text={t("einst-schrift-kleiner")}><button type="button" class="ibtn" aria-label={t("einst-schrift-kleiner")} onclick={() => void schrift(-1)}>−</button></Tooltip><span class="mono">{ed.fontSize} pt</span><Tooltip text={t("einst-schrift-groesser")}><button type="button" class="ibtn" aria-label={t("einst-schrift-groesser")} onclick={() => void schrift(1)}>+</button></Tooltip></div></Kasten>
    {:else if th === "systems"}
      <Kasten seite><p>{t("wiz-systeme-text")}</p><ul class="liste" data-wz="systeme">{#each zl.info as s (s.id)}<li><Switch checked={hatSystem(s.id)} label={`${s.name} · ${s.group}`} onchange={(on) => void wizSystem(s.id, on)} /></li>{/each}</ul></Kasten>
    {:else if th === "toolchain"}
      <Kasten seite><p>{t("einst-assembler-eingebaut")}</p><p class="small dim">{t("wiz-emulatoren-text")}</p></Kasten><Ziele />
    {:else if th === "emulators" || th === "hardware" || th === "start_target"}
      <p class="small dim">{th === "emulators" ? t("wiz-emulatoren-text") : th === "hardware" ? t("wiz-hardware-text") : t("ziele-start-hinweis")}</p><Ziele />
    {:else if th === "roms"}<Roms />
    {:else if th === "editor"}
      <Kasten seite titel={t("einst-schrift")}><div class="row"><Tooltip text={t("einst-schrift-kleiner")}><button type="button" class="ibtn" aria-label={t("einst-schrift-kleiner")} onclick={() => void schrift(-1)}>−</button></Tooltip><span class="mono">{ed.fontSize} pt</span><Tooltip text={t("einst-schrift-groesser")}><button type="button" class="ibtn" aria-label={t("einst-schrift-groesser")} onclick={() => void schrift(1)}>+</button></Tooltip></div></Kasten>
      <Kasten seite><Switch checked={ed.wrap} label={t("einst-umbruch")} onchange={() => toggleWrap()} /><Switch checked={ed.prettyLine} label={t("einst-pretty")} onchange={(on) => setPrettyLine(on)} /></Kasten>
    {:else if th === "projects"}
      <Kasten seite titel={t("einst-projektordner")}><div class="row"><input class="inp" data-wz="projekte" aria-label={t("einst-projektordner")} value={cfg.draft?.projects_dir || d.projects} onchange={ordner} /><button type="button" class="btn sm" onclick={() => void ordnerWahl()}>{t("einst-waehlen")}</button></div><p class="small dim">{t("einst-projektordner-hinweis")}</p></Kasten>
      <Kasten seite titel={t("wiz-beispiele")}>
        {#if !d.examples.source}<p class="small dim">{t("wiz-beispiele-fehlen")}</p>{:else}
          <Switch checked={d.examples.copy} label={t("wiz-beispiele-kopieren")} onchange={(on) => void wizSetzen({ examples: { copy: on } })} />
          <p class="small dim" data-wz="beispiel-ziel">{t("wiz-beispiele-ziel", { p: d.examples.destEffective })}</p>
          {#if d.examples.copy}<ul class="liste" data-wz="beispiele">{#each d.examples.items as b (b.id)}<li><Ankreuzfeld checked={!d.examples.excluded.includes(b.id)} label={b.id} onchange={(an) => void wizSetzen({ examples: { excluded: an ? d.examples.excluded.filter((x) => x !== b.id) : [...d.examples.excluded, b.id] } })} /></li>{/each}</ul>{/if}
        {/if}</Kasten>
    {:else if th === "summary"}
      <Kasten seite data={{ "data-wz": "aenderungen" }}>
        {#if wz.report}<p class="ok" data-wz="angewandt" role="status">{t("wiz-uebernommen")}</p>{#if wz.report.copied.length}<p class="small dim">{t("wiz-beispiele-kopiert", { n: wz.report.copied.length })}</p>{/if}{#if wz.report.backup}<p class="small dim">{t("wiz-sicherung", { p: wz.report.backup })}</p>{/if}<button type="button" class="btn sm" data-wz="rueckgaengig" onclick={() => void wizRueckgaengig()}>{t("wiz-rueckgaengig")}</button>
        {:else if !geaendert.length}<p data-wz="nothing">{t("wiz-nichts-zu-aendern")}</p>
        {:else}<p>{t("wiz-aenderungen-text")}</p>
          {#each bereiche as b (b)}<h3>{b}</h3><ul class="liste">{#each geaendert.filter((c) => c.area === b) as c (c.key)}<li class="chg"><Ankreuzfeld checked={!wz.abgewaehlt.includes(c.key)} label={`${c.kind === "new" ? "+" : c.kind === "removed" ? "−" : "~"} ${c.label}`} data={{ "data-wz": "aenderung", "data-k": c.key }} onchange={() => schalten(c.key)} /><span class="small dim">{c.old ? `${c.old} → ` : ""}{c.new}</span>{#if c.note}<span class="small dim"> · {c.note}</span>{/if}</li>{/each}</ul>{/each}
        {/if}</Kasten>
      {#if d.problems.length}<Kasten seite titel={t("wiz-hinweise")}><ul class="liste">{#each d.problems as p (p.text)}<li class="small warn">{p.text}</li>{/each}</ul></Kasten>{/if}
    {:else if th === "done"}
      <Kasten seite><p data-wz="finished">{t("wiz-fertig-text")}</p><p class="small dim">{t("wiz-fertig-spaeter")}</p></Kasten>
      <Kasten seite titel={t("assistent-erstes-projekt")} data={{ "data-wz": "erstes" }}><p class="small dim">{t("wiz-erstes-text")}</p>
        <div class="row"><button type="button" class="btn pri sm" data-wz="erstes-neu" onclick={() => void erstesProjekt("::new")}>{t("wiz-erstes-neu")}</button>
          {#if bsp}<button type="button" class="btn sm" data-wz="erstes-beispiel" onclick={() => void erstesProjekt(bsp)}>{t("wiz-erstes-beispiel", { name: bsp })}</button>{/if}</div></Kasten>
    {/if}

    <div class="bar">
      <button type="button" class="btn" data-wz="abbruch" onclick={() => void wizBeenden(true)}>{t("wiz-abbrechen")}</button>
      <button type="button" class="btn" data-wz="spaeter" onclick={() => void wizSpaeter()}>{t("wiz-spaeter")}</button>
      <span class="grow"></span>
      <button type="button" class="btn" data-wz="zurueck" disabled={idx === 0 || (wz.report !== null && th === "summary")} onclick={() => void wizSchritt(-1)}>{t("wiz-zurueck")}</button>
      {#if vorletzterSummary && !wz.report && geaendert.length}<button type="button" class="btn pri" data-wz="uebernehmen" disabled={wz.busy} onclick={() => void wizUebernehmen()}>{t("wiz-uebernehmen")}</button>
      {:else if letzter}<button type="button" class="btn pri" data-wz="schliessen" onclick={() => void wizBeenden()}>{t("wiz-schliessen")}</button>
      {:else}<button type="button" class="btn pri" data-wz="weiter" onclick={() => void wizSchritt(1)}>{t("wiz-weiter")}</button>{/if}
    </div>
  </section>
</div>
{/if}

<style>
  .wz { flex: 1; min-height: 0; display: grid; grid-template-columns: 240px minmax(0, 1fr); gap: var(--s-2); padding: var(--s-2); overflow: auto; } @media (max-width: 800px) { .wz { grid-template-columns: 1fr; } }
  .rail, .main { padding: 12px; min-width: 0; display: flex; flex-direction: column; gap: 8px; overflow: auto; }
  h2 { margin: 0; font-size: var(--fs-5); } h3 { margin: 4px 0 4px; font-size: var(--fs-1); letter-spacing: 0.07em; text-transform: uppercase; color: var(--dim); }
  .grp { flex: none; display: flex; flex-direction: column; gap: var(--s-1); margin-bottom: 6px; } .gn { font-size: var(--fs-1); text-transform: uppercase; color: var(--faint); letter-spacing: 0.07em; padding: var(--s-1) 8px; }
  .st { text-align: left; padding: var(--s-1) var(--s-2); border-radius: var(--r-ctl); color: var(--dim); } .st.done { color: var(--text); } .st.on { background: var(--accentbg); color: var(--accent2); } .st:disabled { opacity: 0.45; }
  .main :global(.kasten) { max-width: 760px; }
  .row { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; } .row .inp { flex: 1; min-width: 200px; } .small { font-size: var(--fs-2); } .dim { color: var(--dim); } .warn { color: var(--warn); } .ok { color: var(--ok); }
  .liste { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 4px; } .chg { display: flex; flex-direction: column; }
  .bar { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; margin-top: auto; padding-top: var(--s-2); position: sticky; bottom: -12px; background: var(--card); } .grow { flex: 1; }
</style>
