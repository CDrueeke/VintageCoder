<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Kasten from "../../lib/components/Kasten.svelte";
  import { call, type ProjRoms } from "../../lib/api";
  import { t } from "../../lib/i18n.svelte";
  import { fragen } from "../../lib/rueckfrage.svelte";
  import { fail, toast, ui } from "../../lib/state.svelte";
  // Karte „ROMs im Projekt“: Dateien unter roms/<system>/ mit Rolle, Revision und Prüfsumme; hineinkopieren und entfernen
  let s = $state<ProjRoms | null>(null);
  $effect(() => { void ui.project?.root; s = null; void call("projroms_list").then((r) => (s = r)).catch(() => {}); });
  const kurz = (h: string): string => `${h.slice(0, 4)}…${h.slice(-4)}`;
  async function kopieren() {
    try {
      const r = await call("projroms_add");
      if (!r) return;
      s = r.stand;
      if (r.added) toast(t("projrom-kopiert", { n: r.added }));
      if (r.present.length) toast(t("projrom-vorhanden", { dateien: r.present.join(", ") }));
      if (r.rejected.length) toast(t("projrom-abgelehnt", { dateien: r.rejected.join(", ") }), true);
    } catch (e) { fail(e); }
  }
  async function entfernen(rel: string) {
    if (!(await fragen(t("projrom-entfernen-titel"), t("projrom-entfernen-text", { file: rel }), t("projrom-entfernen")))) return;
    try { s = await call("projroms_remove", { file: rel }); } catch (e) { fail(e); }
  }
</script>

{#if s && (s.system || s.roms.length)}
  <Kasten seite titel={t("projrom-titel")} data={{ "data-pj-karte": "roms" }}>
    {#if s.roms.length}
      <p class="small dim">{t("projrom-text", { ordner: s.dir ?? "roms/" })}</p>
      <div class="tblscroll"><table class="tbl">
        <thead><tr><th>{t("projrom-rolle")}</th><th>{t("projrom-datei")}</th><th>{t("projrom-revision")}</th><th>{t("projrom-sha")}</th><th></th></tr></thead>
        <tbody>
          {#each s.roms as r (r.rel)}
            <tr data-pj-rom={r.rel}>
              <td>{r.role ?? "–"}</td>
              <!-- design-ok: Dateiname, abgeschnitten --><td class="mono" title={r.rel}>{r.file}{#if !r.used} <span class="dim small">{t("projrom-unbenutzt")}</span>{/if}</td>
              <td>{r.revision ?? t("projrom-revision-unbekannt")}</td>
              <!-- design-ok: Prüfsumme, abgekürzt --><td class="mono dim" title={r.sha256}>{kurz(r.sha256)}</td>
              <td class="act"><button type="button" class="btn sm" aria-label={t("projrom-entfernen-aria", { file: r.file })} onclick={() => void entfernen(r.rel)}>{t("projrom-entfernen")}</button></td>
            </tr>
          {/each}
        </tbody>
      </table></div>
    {:else}<p class="small dim" data-pj="keine-roms">{t("projrom-leer")}</p>{/if}
    {#if s.system}<div class="pjrow"><button type="button" class="btn" data-pj="rom-hinzu" onclick={() => void kopieren()}>{t("projrom-hinzu")}</button></div>{/if}
  </Kasten>
{/if}
