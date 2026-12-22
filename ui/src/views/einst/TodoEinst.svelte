<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Switch from "../../lib/components/Switch.svelte";
  import { refreshAlle } from "../../lib/editor.svelte";
  import { einzeln, cfg } from "../../lib/settings.svelte";
  import { t } from "../../lib/i18n.svelte";
  import { td, todoErzeugen, todoLaden } from "../../lib/todo.svelte";
  import { ui } from "../../lib/state.svelte";
  // ToDo-Anmerkungen in den Einstellungen (Seite „Editor“): wirken sofort; Marken ändern färbt alle offenen Reiter neu und lädt die Liste.
  type P = { enabled: boolean; marks: string[]; file: string; per_mark: boolean; on_save: boolean; on_build: boolean };
  const p = $derived<P>({ enabled: true, marks: [], file: "", per_mark: false, on_save: false, on_build: false, ...((cfg.draft?.todo as Partial<P> | undefined) ?? {}) });
  let marken = $state(""); let datei = $state(""); let geladen = false;
  $effect(() => { if (!cfg.draft) return; if (!geladen) { geladen = true; marken = p.marks.join(" "); datei = p.file; } });
  async function setze(f: (x: P) => void, neuFaerben = false) {
    await einzeln((c) => { const x: P = { enabled: true, marks: [], file: "", per_mark: false, on_save: false, on_build: false, ...(c.todo ?? {}) }; f(x); c.todo = x; });
    if (neuFaerben) refreshAlle();
    await todoLaden();
  }
  const norm = (s: string) => s.split(/[\s,;]+/).filter(Boolean);
  const markenUebernehmen = () => void setze((x) => { x.marks = norm(marken); }, true).then(() => { marken = (cfg.saved?.todo?.marks ?? []).join(" "); });
  const dateiUebernehmen = () => void setze((x) => { x.file = datei.trim(); });
</script>

<div class="card" data-es="todo-karte">
  <h3>{t("todo-set-titel")}</h3>
  <Switch checked={p.enabled} label={t("todo-set-an")} onchange={(on) => void setze((x) => { x.enabled = on; }, true)} data={{ "data-es": "todo-an" }} />
  <p class="small dim">{t("todo-set-an-hinweis")}</p>
  <label class="fld"><span>{t("todo-set-marken")}</span>
    <span class="row wrap"><input class="inp" data-es="todo-marken" bind:value={marken} spellcheck="false" autocomplete="off" disabled={!p.enabled} onchange={markenUebernehmen} /><button type="button" class="btn sm" data-es="todo-marken-zurueck" disabled={!p.enabled || p.marks.length === 0} onclick={() => { marken = ""; markenUebernehmen(); }}>{t("todo-set-marken-zurueck")}</button></span>
  </label>
  <p class="small dim">{t("todo-set-marken-hinweis")}</p>
</div>
<div class="card" data-es="todo-datei">
  <h3>{t("todo-set-datei-titel")}</h3>
  <p class="small dim">{t("todo-set-datei-hinweis")}</p>
  <label class="fld"><span>{t("todo-set-dateiname")}</span><input class="inp" data-es="todo-dateiname" bind:value={datei} placeholder="TODO.md" spellcheck="false" autocomplete="off" onchange={dateiUebernehmen} /></label>
  <p class="small dim">{t("todo-set-dateiname-hinweis")}</p>
  <Switch checked={p.per_mark} label={t("todo-set-je-marke")} onchange={(on) => void setze((x) => { x.per_mark = on; })} data={{ "data-es": "todo-je-marke" }} />
  <p class="small dim">{t("todo-set-je-marke-hinweis")}</p>
  <Switch checked={p.on_save} label={t("todo-set-speichern")} onchange={(on) => void setze((x) => { x.on_save = on; })} data={{ "data-es": "todo-speichern" }} />
  <Switch checked={p.on_build} label={t("todo-set-bauen")} onchange={(on) => void setze((x) => { x.on_build = on; })} data={{ "data-es": "todo-bauen" }} />
  <div class="row"><button type="button" class="btn sm" data-es="todo-erzeugen" disabled={!ui.project || !p.enabled} onclick={() => void todoErzeugen()}>{t("cmd-todo_datei_erzeugen")}</button></div>
</div>

<style>
  .card { flex: none; background: var(--raise); border-radius: var(--r-ctl); padding: 12px; display: flex; flex-direction: column; gap: 8px; max-width: 720px; } .card p { margin: 0; }
  h3 { margin: 0 0 6px; font-size: var(--fs-1); letter-spacing: 0.07em; text-transform: uppercase; color: var(--dim); }
  .row { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; } label { display: flex; flex-direction: column; gap: 4px; } .inp { width: 100%; }
  .small { font-size: var(--fs-2); } .dim { color: var(--dim); }
  .fld { display: flex; flex-direction: column; gap: 4px; }
  .row.wrap { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  .row.wrap .inp { flex: 1 1 200px; min-width: 0; }
</style>
