<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { cards, closeNewProject, createProject, nameOk, np, pickDir, setBasic, setCard, setField, setSystem } from "../neuprojekt.svelte";
  import { t } from "../i18n.svelte";
  import Dialog from "./Dialog.svelte";
  import Switch from "./Switch.svelte";
  import Auswahl from "./Auswahl.svelte";
  import Segment from "./Segment.svelte";
  // Neues Projekt: vier Pflichtangaben (Zielsystem, Sprache und Vorlage, Name, Ort), der Rest unter „Weitere Einstellungen“ mit Vorgaben; Projekte sind immer flach.
  const f = $derived(np.form);
  const o = $derived(np.opt);
  const card = $derived(f.card === null || !np.info ? null : np.info.cards[f.card] ?? null);
  const ok = $derived(nameOk(f.name) && f.card !== null && !np.busy);
  const norm = $derived(o?.norm ? ` ${f.norm.toUpperCase()}` : "");
  const sys = $derived(np.info?.systems.find((s) => s.id === f.system)?.name ?? f.system);
  let mehr = $state(false);
  $effect(() => { if (!np.open) mehr = false; });
  const globalerEmu = $derived(o?.emulators.find((e) => e.global)?.name ?? o?.globalEmulatorKind ?? "");
  // Kurzfassung der Einstellungen hinter „Weitere Einstellungen“ (solange zu): nennt, was angelegt wird
  const vorgaben = $derived([
    o?.norm ? f.norm.toUpperCase() : "",
    f.emulator ? (o?.emulators.find((e) => e.id === f.emulator)?.name ?? f.emulator) : t("neuprojekt-vorgabe-emulator"),
    f.disk ? f.disk.toUpperCase() : t("neuprojekt-vorgabe-keine-diskette"),
    f.readme && f.git ? t("neuprojekt-vorgabe-mit-readme-git") : f.readme ? t("neuprojekt-vorgabe-mit-readme") : f.git ? t("neuprojekt-vorgabe-mit-git") : t("neuprojekt-vorgabe-ohne"),
  ].filter(Boolean).join(" · "));
  function key(e: KeyboardEvent) { if (e.key === "Enter" && (e.target as HTMLElement).tagName === "INPUT" && ok) { e.preventDefault(); void createProject(); } }
  // Vorschau: fehlende Ordnerzeilen ergänzen, sonst hängt „graphics/x.vcchar“ scheinbar unter der Zeile davor
  const baum = $derived.by(() => { const out: string[] = []; for (const p of np.files) { const teile = p.replace(/\/$/, "").split("/"); for (let i = 1; i < teile.length; i++) { const d = teile.slice(0, i).join("/") + "/"; if (!out.includes(d)) out.push(d); } if (!out.includes(p)) out.push(p); } return out; });
</script>

<Dialog wide bind:open={np.open} title={t("neuprojekt-neues-projekt-erstellen")}>
  {#snippet children()}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="np" onkeydown={key}>
      <div class="cols">
        <section aria-label={t("np-zielsystem")}>
          <h3>1 · {t("np-zielsystem")}</h3>
          <div role="radiogroup" aria-label={t("np-zielsystem")} class="list">
            {#each np.info?.systems ?? [] as s (s.id)}
              <button type="button" role="radio" aria-checked={f.system === s.id} class="opt" class:on={f.system === s.id} onclick={() => void setSystem(s.id)}><b>{s.name}</b><small>{s.cpu}</small></button>
            {/each}
          </div>
          {#if o && !o.valid}<p class="err small" role="alert">{t("neuprojekt-hardware-profil")}: {t("neuprojekt-fehlt")}</p>{/if}
        </section>

        <section aria-label={t("np-vorlage")}>
          <div class="hd"><h3>2 · {t("np-sprache-vorlage")}</h3>
            <Segment small label={t("np-sprache")} items={[{ id: "asm", label: t("neuprojekt-assembler") }, { id: "basic", label: "BASIC" }]} value={f.basic ? "basic" : "asm"} onselect={(id) => setBasic(id === "basic")} /></div>
          {#if cards().length === 0}<p class="dim">{t("neuprojekt-fuer-diese-kombination-aus-zielsystem-und")}</p>{/if}
          <div role="radiogroup" aria-label={t("np-vorlage")} class="list">
            {#each cards() as c (c.i)}
              <button type="button" role="radio" aria-checked={f.card === c.i} class="opt card" class:on={f.card === c.i} onclick={() => setCard(c.i)}>
                <b>{c.name}</b>
                <small>{c.description}</small>
                <small class="mono">{c.files.map((d) => d.replace("{system}", f.system)).join("  ")}</small>
              </button>
            {/each}
          </div>
          {#if f.basic && o && o.dialects.length > 1}<div class="fld dialekt"><span>{t("neuprojekt-basic-dialekt")}</span><Segment small label={t("neuprojekt-basic-dialekt")} items={o.dialects.map((d) => ({ id: d.id, label: d.label }))} value={f.dialect} onselect={(v) => setField("dialect", v)} /></div>
          {:else if f.basic}<p class="dim small">{t("neuprojekt-basic-wird-im-dialekt-des-zielsystems")}</p>{/if}
        </section>

        <section aria-label={t("neuprojekt-projekt-details")}>
          <label class="fld"><span class="kopf">3 · {t("neuprojekt-name")}</span><input class="inp mono" aria-label={t("neuprojekt-projektname")} value={f.name} aria-invalid={!nameOk(f.name)} oninput={(e) => setField("name", e.currentTarget.value)} /></label>
          {#if !nameOk(f.name)}<p class="err small" role="alert">{t("neuprojekt-nur-buchstaben-ziffern-und")}</p>{/if}
          <div class="fld"><span class="kopf">4 · {t("neuprojekt-ort")}</span><div class="row"><!-- design-ok: Ortspfad, abgeschnitten --><span class="mono small grow" title={f.dir}>{np.dirPretty}</span><button type="button" class="btn" onclick={() => void pickDir()}>{t("neuprojekt-waehlen")}</button></div></div>
          <div class="trenn"></div>
          <button type="button" class="mehr" aria-expanded={mehr} data-np="mehr" onclick={() => (mehr = !mehr)}><span aria-hidden="true">{mehr ? "⌄" : "›"}</span> {t("neuprojekt-weitere-einstellungen")}</button>
          {#if !mehr}<p class="dim small" data-np="vorgaben">{t("neuprojekt-vorgaben", { v: vorgaben })}</p>
          {:else if o}
            <div class="paar">
              {#if o.norm}<div class="fld"><span>{t("neuprojekt-videonorm")}</span><Segment small label={t("neuprojekt-videonorm")} items={[{ id: "pal", label: "PAL" }, { id: "ntsc", label: "NTSC" }]} value={f.norm} onselect={(v) => setField("norm", v)} /></div>{/if}
              <div class="fld"><span>{t("neuprojekt-diskette")}</span><Segment small label={t("neuprojekt-diskette")} items={[{ id: "", label: t("neuprojekt-keine") }, ...o.disks.map((d) => ({ id: d, label: d.toUpperCase() }))]} value={f.disk} onselect={(v) => setField("disk", v)} /></div>
            </div>
            {#if o.memory.length}<div class="fld"><span>{t("neuprojekt-speicherausbau")}</span><Segment small label={t("neuprojekt-speicherausbau")} items={o.memory} value={f.memory} onselect={(v) => setField("memory", v)} />{#if f.system === "plus4" && f.memory === "16k"}<span class="small dim" data-np="speicher-hinweis">{t("projekt-speicher-hinweis-16k")}</span>{/if}</div>{/if}
            <div class="fld"><span>{t("neuprojekt-emulator-feld")}</span><Auswahl value={f.emulator} optionen={[{ id: "", label: t("neuprojekt-emulator-global", { e: globalerEmu }) }, ...o.emulators.map((e) => ({ id: e.id, label: e.name }))]} label={t("neuprojekt-emulator-feld")} onchange={(id) => setField("emulator", String(id))} data={{ "data-np": "emulator" }} /></div>
            <Switch checked={f.readme} gesteuert label={t("neuprojekt-readme-md-mit-bauhinweisen-anlegen")} onchange={(on) => setField("readme", on)} data={{ "data-np": "readme" }} />
            <Switch checked={f.git} gesteuert label={t("neuprojekt-git-repository-anlegen-gitignore-fuer-build")} onchange={(on) => setField("git", on)} data={{ "data-np": "git" }} />
          {/if}
          <div class="fld tree"><span class="kopf">{t("neuprojekt-dateien")}</span>
            <ul class="mono small" aria-label={t("neuprojekt-dateien")}><li><b>{f.name}/</b></li>{#each baum as p (p)}<li style={`padding-left:${(p.replace(/\/$/, "").split("/").length) * 12}px`}>{p.replace(/\/$/, "").split("/").pop()}{p.endsWith("/") ? "/" : ""}{#if p === "build/"} <small class="dim">{t("neuprojekt-entsteht-beim-bauen")}</small>{/if}</li>{/each}</ul></div>
        </section>
      </div>
    </div>
  {/snippet}
  {#snippet footer()}
    <span class="sum">{t("neuprojekt-ziel-p1-norm-p3-p4", { p1: sys, norm, p3: f.basic ? (o?.dialects.find((d) => d.id === f.dialect)?.label ?? "BASIC") : "Assembler (vcasm)", p4: card ? ` · ${card.name}` : "" })}</span>
    {#if np.error}<span class="err" role="alert">{np.error}</span>{/if}
    <button type="button" class="btn" onclick={closeNewProject}>{t("neuprojekt-abbrechen")}</button>
    <button type="button" class="btn pri" disabled={!ok} onclick={() => void createProject()}>{t("neuprojekt-projekt-erstellen-und-oeffnen")}</button>
  {/snippet}
</Dialog>

<style>
  .np { color: var(--text); }
  .cols { display: grid; grid-template-columns: minmax(180px, 2fr) minmax(220px, 3fr) minmax(280px, 4fr); gap: var(--s-4); align-items: start; }
  @media (max-width: 1000px) { .cols { grid-template-columns: 1fr; } }
  h3 { margin: 0 0 8px; font-size: var(--fs-1); letter-spacing: 0.06em; text-transform: uppercase; color: var(--dim); }
  .hd { display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-bottom: 8px; } .hd h3 { margin: 0; }
  .list { display: flex; flex-direction: column; gap: var(--s-1); }
  .opt { display: flex; flex-direction: column; gap: var(--s-1); text-align: left; padding: var(--s-2) var(--s-2); border-radius: var(--r-ctl); border: 1px solid var(--line); background: var(--raise); color: var(--text); font: inherit; cursor: pointer; }
  .opt:hover { background: var(--hover); } .opt.on { border-color: var(--accent); background: var(--accentbg); }
  .opt small { color: var(--dim); font-size: var(--fs-1); }
  .trenn { border-top: 1px solid var(--line); margin: 4px 0 8px; }
  .mehr { background: none; border: 0; padding: 0; color: var(--text); font: inherit; font-weight: 600; cursor: pointer; margin-bottom: 8px; display: block; }
  .paar { display: flex; gap: var(--s-4); flex-wrap: wrap; } .dialekt { margin-top: var(--s-2); }
  .kopf { text-transform: uppercase; letter-spacing: 0.06em; }
  .fld :global(.seg) { display: flex; flex-wrap: wrap; max-width: 100%; } .fld :global(.seg button) { white-space: normal; text-align: left; }
  .fld { display: flex; flex-direction: column; gap: 4px; margin: 0 0 var(--s-2); } .fld > span { font-size: var(--fs-1); color: var(--dim); }
  .row { display: flex; align-items: center; gap: 8px; } .grow { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .small { font-size: var(--fs-1); margin: 0; } .dim { color: var(--dim); } .err { color: var(--err); }
  .tree ul { list-style: none; margin: 0; padding: 8px; border: 1px solid var(--line); border-radius: var(--r-ctl); background: var(--bg); max-height: 200px; overflow: auto; }
  .sum { flex: 1; text-align: left; color: var(--dim); font-size: var(--fs-2); align-self: center; }
</style>
