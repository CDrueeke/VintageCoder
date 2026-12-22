<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { hinweis } from "../../lib/tip";
  import { pj, setzeProjekt } from "../../lib/projekt.svelte";
  import { ui } from "../../lib/state.svelte";
  import { t } from "../../lib/i18n.svelte";
  import { dnd, dragSource, dropTarget } from "../../lib/dnd.svelte";
  import type { DiskEintrag, DiskInfo, TreeNode } from "../../lib/api";
  import Tooltip from "../../lib/components/Tooltip.svelte";
  import Auswahl from "../../lib/components/Auswahl.svelte";
  import Dateiwahl from "./Dateiwahl.svelte";
  // Diskettenliste: Programme aus dem Build und Projektdateien in der Reihenfolge, in der sie geschrieben werden. Atari-Disketten kennen keine Dateitypen.
  let { d, nr, namen }: { d: DiskInfo; nr: number; /** Namen aller Disketten (Reiter) */ namen: string[] } = $props();
  const i = $derived(pj.info);
  const liste = $derived(d.entries);
  const atari = $derived(d.format === "atr");
  const quelle = (e: DiskEintrag) => e.source || e.file;
  type Roh = { source?: string; file?: string; name?: string; type?: string; address?: string; part?: string };
  const roh = (): Roh[] => liste.map((e) => ({ source: e.source, file: e.file, name: e.name, type: e.type, address: e.address, part: e.part }));
  // Editor-Dateien kommen als Binärdatei mit Ladeadresse auf die Diskette; die Vorgabeadresse und die Teile setzt der Kern
  const editordatei = (f: string) => /\.(vcsprite|vcpmg|vcchar|vcscreen|vctiles|vcpal|vcsong)$/i.test(f);
  const mitAdresse = $derived(liste.some((e) => e.editor));
  const speichern = (l: Roh[]) => setzeProjekt({ diskNr: nr, disk: { entries: l } });
  const aendere = (n: number, w: Roh) => void speichern(roh().map((e, k) => (k === n ? { ...e, ...w } : e)));
  const tausche = (a: number, b: number) => { const l = roh(); [l[a], l[b]] = [l[b]!, l[a]!]; void speichern(l); };
  // Ziehen am Griff (Zeigerereignisse, siehe dnd.svelte.ts): gespeichert wird einmal beim Loslassen, Esc bricht ab; die Marke zeigt, wo der Eintrag landet
  let ueber = $state<number | null>(null);
  const markeUnten = $derived(dnd.payload?.kind === "diskeintrag" && ueber !== null && Number(dnd.payload.id) < ueber);
  function verschiebe(von: number, nach: number) { const l = roh(); const [x] = l.splice(von, 1); if (!x) return; l.splice(nach, 0, x); void speichern(l); }
  const programme = $derived((i?.sources ?? []).map((q) => q.file).filter((f) => !liste.some((e) => e.source === f)));
  // im Auswahlfeld: steht die Datei schon auf einer anderen Diskette? (erlaubt, nur ein Hinweis)
  const schon = (f: string) => {
    const alle = i?.disk ? [i.disk, ...i.disks] : [];
    const auf = alle.flatMap((x, n) => (n !== nr && x.entries.some((e) => e.source === f || e.file === f) ? [namen[n]] : []));
    return auf.length ? t("projekt-schon-auf", { name: auf.join(", ") }) : "";
  };
  // die Spalten Eintrag und Blöcke weichen bei schmalem Behälter (Container Query unten): ihr Inhalt steht dann im Tooltip der Quelle
  const eintragInfo = (e: DiskEintrag) => `${t(e.source ? "projekt-eintrag-programm" : e.address ? "projekt-eintrag-daten" : "projekt-eintrag-datei")} · ${t(atari ? "projekt-spalte-sektoren" : "projekt-spalte-bloecke")}: ${e.blocks ?? "–"}`;
  const dateien = $derived.by(() => {
    const o: string[] = [];
    const lauf = (ns: TreeNode[]) => { for (const n of ns) { if (n.kind === "dir") lauf(n.children ?? []); else if (!n.rel.endsWith(".vcprj") && !n.rel.startsWith("build/") && !liste.some((e) => e.file === n.rel)) o.push(n.rel); } };
    lauf(ui.project?.tree ?? []); return o;
  });
</script>

{#if i}
  <div class="tblscroll disk">
    <table class="tbl" data-pj="diskliste">
      <thead><tr><th>{t("projekt-spalte-nr")}</th><th class="spz">{t("projekt-spalte-eintrag")}</th><th>{t("projekt-spalte-quelle")}</th><th>{t("projekt-spalte-diskname")}</th>{#if mitAdresse}<th>{t("projekt-spalte-adresse")}</th>{/if}{#if !atari}<th>{t("projekt-spalte-typ")}</th>{/if}<th class="num spz">{t(atari ? "projekt-spalte-sektoren" : "projekt-spalte-bloecke")}</th><th class="act">{t("projekt-spalte-reihenfolge")}</th></tr></thead>
      <tbody>
        {#each liste as e, n (`${e.source}|${e.file}|${n}`)}
          <tr data-pj-eintrag={quelle(e)} class:ueber-oben={ueber === n && !markeUnten} class:ueber-unten={ueber === n && markeUnten}
            use:dropTarget={() => ({ accept: (p) => p.kind === "diskeintrag" && Number(p.id) !== n, enter: () => { ueber = n; }, leave: () => { if (ueber === n) ueber = null; }, drop: (p) => { ueber = null; verschiebe(Number(p.id), n); } })}>
            <td class="dim nr"><span class="griff" data-pj="griff" aria-hidden="true" use:hinweis={t("projekt-disk-ziehen")} use:dragSource={() => ({ kind: "diskeintrag", id: String(n), label: quelle(e) })}>⠿</span> {n + 1}</td>
            <td class="wort spz">{t(e.source ? "projekt-eintrag-programm" : e.address ? "projekt-eintrag-daten" : "projekt-eintrag-datei")}</td>
            <td class="mono wort" use:hinweis={eintragInfo(e)}>{quelle(e)}{#if e.part} <span class="dim">· {e.part}</span>{/if}{#if e.missing} <span class="warn">▲ {t("projekt-fehlt")}</span>{/if}</td>
            <td><input class="inp mono name" data-pj="diskname" aria-label={t("projekt-disk-name-von", { f: quelle(e) })} maxlength={atari ? 12 : 16} value={e.name || e.defaultName}
              onchange={(ev) => { const roh = ev.currentTarget.value.trim(); const w = e.geos ? roh : roh.toUpperCase(); aendere(n, { name: w === e.defaultName ? "" : w }); }} /></td>
            {#if mitAdresse}<td>{#if e.editor}<input class="inp mono adr" data-pj="diskadresse" aria-label={t("projekt-disk-adresse-von", { f: quelle(e) })} placeholder={t("projekt-disk-unveraendert")} maxlength="6" value={e.address}
              onchange={(ev) => aendere(n, { address: ev.currentTarget.value.trim().toUpperCase() })} />{/if}</td>{/if}
            {#if !atari}<td><Auswahl value={e.type || e.defaultType} label={t("projekt-disk-typ-von", { f: quelle(e) })} data={{ "data-pj": "disktyp" }} onchange={(v) => aendere(n, { type: String(v) === e.defaultType ? "" : String(v) })} optionen={(e.geos ? ["geos", "prg", "seq", "usr"] : ["prg", "seq", "usr"]).map((a) => ({ id: a, label: a.toUpperCase() }))} /></td>{/if}
            <td class="num dim spz" data-pj="bloecke">{e.blocks ?? "–"}</td>
            <td class="act">
              <Tooltip text={t("projekt-nach-oben", { f: quelle(e) })}><button type="button" class="btn sm" data-pj="eintrag-hoch" aria-label={t("projekt-nach-oben", { f: quelle(e) })} disabled={n === 0} onclick={() => tausche(n, n - 1)}>↑</button></Tooltip>
              <Tooltip text={t("projekt-nach-unten", { f: quelle(e) })}><button type="button" class="btn sm" data-pj="eintrag-runter" aria-label={t("projekt-nach-unten", { f: quelle(e) })} disabled={n === liste.length - 1} onclick={() => tausche(n, n + 1)}>↓</button></Tooltip>
              <Tooltip text={t("projekt-disk-eintrag-entfernen", { f: quelle(e) })}><button type="button" class="btn sm" data-pj="eintrag-weg" aria-label={t("projekt-disk-eintrag-entfernen", { f: quelle(e) })} onclick={() => void speichern(roh().filter((_, k) => k !== n))}>✕</button></Tooltip>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
  <div class="pjrow">
    <Dateiwahl id="eintrag-programm" {nr} hinweis={schon} label={t("projekt-plus-programm")} files={programme} disabled={!programme.length} onpick={(f) => speichern([...roh(), { source: f }])} />
    <Dateiwahl id="eintrag-datei" {nr} hinweis={schon} label={t("projekt-plus-datei")} files={dateien} onpick={(f) => speichern([...roh(), editordatei(f) ? { file: f, address: "auto" } : { file: f }])} />
    <span class="sp"></span>
    <span class="small dim">{t("projekt-disk-reihenfolge-hinweis")}</span>
  </div>
{/if}

<style>
  .tbl .wort { overflow-wrap: break-word; /* design-ok: Wörter und Dateinamen nie mitten im Wort brechen; ist die Spalte zu schmal, scrollt die Tabelle waagrecht (tblscroll, DESIGN 11.7) */ }
  .disk { container-type: inline-size; }
  /* schmaler Behälter (Fenster 900 px, Zoom): Eintrag und Blöcke weichen, damit die Zeilenknöpfe ohne waagrechtes Scrollen sichtbar bleiben (DESIGN 11.7) */
  @container (max-width: 680px) { .spz { display: none; } }
  .adr { width: 86px; }
  .name { width: 100%; min-width: 130px; max-width: 220px; }
  .nr { white-space: nowrap; } .griff { cursor: grab; padding: 4px var(--s-1) 4px 0; user-select: none; -webkit-user-select: none; touch-action: none; }
  tbody tr.ueber-oben { box-shadow: inset 0 2px 0 var(--accent); } tbody tr.ueber-unten { box-shadow: inset 0 -2px 0 var(--accent); }
</style>
