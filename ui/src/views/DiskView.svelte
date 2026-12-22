<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Ankreuzfeld from "../lib/components/Ankreuzfeld.svelte";
  import { hinweis } from "../lib/tip";
  import { addFiles, answerAsk, askThen, back, closeDisk, diskOp, diskRedo, diskUndo, dk, fileDelete, fileMove, follow, importMarked, insertDisk, pickDisk, saveDisk, saveDiskAs, selectFile, selectSector, setChain, validate, aufsLaufwerk } from "../lib/disk.svelte";
  import { dnd, dragSource, dropTarget } from "../lib/dnd.svelte";
  import NewDiskDialog from "../lib/components/NewDiskDialog.svelte";
  import Dialog from "../lib/components/Dialog.svelte";
  import { ui } from "../lib/state.svelte";
  import { t } from "../lib/i18n.svelte";
  import { openDisk } from "../lib/disk.svelte";
  import { loadProjekt, pj } from "../lib/projekt.svelte";
  import { bau } from "../lib/bau.svelte";
  import type { TreeNode } from "../lib/api";
  import { findNode } from "../lib/editor.svelte";
  import { toast } from "../lib/state.svelte";
  import DiskMap from "../lib/components/DiskMap.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import Rahmen from "../lib/components/Rahmen.svelte";
  import Kasten from "../lib/components/Kasten.svelte";
  import Switch from "../lib/components/Switch.svelte";
  import { dateiaktionen } from "../lib/components/dateiaktionen";
  import type { Aktion, Gruppe } from "../lib/components/leiste";
  // Disk-Editor im gemeinsamen Rahmen (DESIGN.md §4): Datei-Aktionen in der Kopfzeile, eine Werkzeugleiste (Einlegen, Prüfen, Verzeichnis ordnen, Vormerken, Übernehmen, Rückgängig),
  // Liste (Disketten des Projekts), Verzeichnis und Belegungskarte als eine Fläche, Seitenspalte (Übernahme = Werkzeug, Diskette = Dokument, Sektor = Info), Fußzeile. Die Dateien wählt der Projektbaum.
  const v = $derived(dk.view);
  // Leere Ansicht: die Disketten des Projekts (aus den Projekteinstellungen) und weitere Abbilder im Projektordner direkt anbieten
  $effect(() => { void ui.project?.root; void bau.last; if (!dk.view && ui.project) void loadProjekt(); });
  const projektDisketten = $derived(ui.project && pj.info?.disk ? [pj.info.disk, ...pj.info.disks].map((d) => ({ rel: d.output, name: d.name, da: d.used !== null })) : []);
  const abbilder = $derived.by(() => {
    const gesucht: string[] = []; const lauf = (ns: TreeNode[]) => { for (const n of ns) { if (n.kind === "dir") lauf(n.children ?? []); else if (/\.(d64|d71|d81|atr)$/i.test(n.rel)) gesucht.push(n.rel); } };
    lauf(ui.project?.tree ?? []); return gesucht.filter((r) => !projektDisketten.some((d) => d.rel === r));
  });
  let neu = $state(false);
  // Dateien aus dem Projektbaum auf den Disk-Editor ziehen: ein Diskettenabbild wird geöffnet, jede andere Datei kommt auf die offene Diskette
  let zieheUeber = $state(false);
  const baumZiel = () => ({
    accept: (p: { kind: string; id: string }) => p.kind === "tree" && !!ui.project && findNode(ui.project.tree, p.id)?.kind === "file",
    enter: () => { zieheUeber = true; }, leave: () => { zieheUeber = false; },
    drop: (p: { id: string }) => { zieheUeber = false; aufsLaufwerk(p.id, `${ui.project!.root}/${p.id}`, { rel: p.id }); },
  });
  let askOpen = $state(false);
  $effect(() => { askOpen = dk.ask !== null; });
  $effect(() => { if (!askOpen && dk.ask) void answerAsk("cancel"); });

  // Die im Baum gewählte Datei ist die geöffnete (auch nach „Abbrechen“ der Rückfrage); Abbilder außerhalb des Projekts haben keinen Eintrag
  const rel = $derived.by(() => { const p = v?.path?.replaceAll("\\", "/"); const r = ui.project?.root?.replaceAll("\\", "/"); return p && r && p.startsWith(r + "/") ? p.slice(r.length + 1) : null; });
  $effect(() => { if (rel && dk.ask === null) ui.selected = rel; });
  const masse = $derived(v ? [v.format, v.size].filter(Boolean).join(" · ") : "");
  /** Disketten der Liste: die des Projekts (aus den Projekteinstellungen, mit oder ohne Build) und weitere Abbilder im Projektordner */
  const abbildListe = $derived([...projektDisketten.map((d) => ({ rel: d.rel, da: d.da, art: "project" })), ...abbilder.map((r) => ({ rel: r, da: true, art: "abbild" }))]);
  /** ② Datei-Aktionen: nur hier (DESIGN.md §4); Exportieren gibt es für Disketten nicht, „Ins Projekt übernehmen“ steht in der Werkzeugleiste */
  const datei = $derived<Gruppe[]>(!v ? [] : dateiaktionen({
    rel: rel ?? "", dirty: v.dirty,
    neu: { label: t("disk-neu"), run: () => (neu = true) },
    oeffnen: { label: t("disk-oeffnen"), run: () => void pickDisk() },
    importieren: { id: "ablegen", label: t("disk-ablegen"), text: t("disk-ablegen"), rang: 30, gesperrt: !v.fs, grund: t("disk-ohne-dateisystem"), data: { "data-act": "ablegen" }, run: () => void addFiles() },
    speichern: () => void saveDisk(),
    weitere: [
      { id: "speichern-unter", label: t("disk-speichern-unter"), data: { "data-act": "save-as" }, run: () => void saveDiskAs() },
      { id: "schliessen", label: t("disk-schliessen"), data: { "data-act": "close" }, run: () => askThen(closeDisk) },
    ],
  }));
  const uebernehmenText = $derived(v ? `${t("disk-uebernehmen")}${v.checkedCount ? ` (${v.checkedCount})` : ""}` : "");
  /** ③ Werkzeugleiste: Diskette · Verzeichnis ordnen · Übernehmen · Rückgängig, rechts die Ansicht; das Vormerken steht über dem Verzeichnis */
  const werkzeuge = $derived<Gruppe[]>(!v ? [] : [
    { id: "diskette", label: t("disk-karte-diskette"), aktionen: [
      { id: "einlegen", label: t("disk-einlegen"), text: t("disk-einlegen"), rang: 70, gesperrt: v.dirty || !v.path, grund: t("disk-einlegen-erst"), data: { "data-dk": "einlegen" }, run: () => void insertDisk() },
      { id: "pruefen", label: t("disk-pruefen"), text: t("disk-pruefen"), rang: 50, data: { "data-dk": "pruefen" }, run: () => void validate() },
    ] },
    { id: "verzeichnis", label: t("disk-verzeichnis"), aktionen: [
      { id: "hoch", label: t("disk-datei-hoch"), icon: "arru", taste: "Alt+↑", rang: 40, gesperrt: !v.canOrder || v.selFile === null || v.selFile < 1, data: { "data-dk": "hoch" }, run: () => void verschiebe(v.selFile ?? 0, (v.selFile ?? 0) - 1) },
      { id: "runter", label: t("disk-datei-runter"), icon: "arrd", taste: "Alt+↓", rang: 40, gesperrt: !v.canOrder || v.selFile === null || v.selFile >= v.files.length - 1, data: { "data-dk": "runter" }, run: () => void verschiebe(v.selFile ?? 0, (v.selFile ?? 0) + 1) },
      { id: "loeschen", label: t("disk-datei-loeschen"), icon: "trash", taste: "Entf", rang: 45, gesperrt: !v.fs || v.selFile === null, data: { "data-dk": "loeschen" }, run: () => void loesche(v.selFile ?? 0) },
    ] },
    { id: "uebernahme", label: t("disk-uebernahme"), aktionen: [
      { id: "uebernehmen", label: uebernehmenText, text: uebernehmenText, rang: 60, gesperrt: !ui.project || v.checkedCount === 0 || v.opts.dirBad, grund: !ui.project ? t("disk-projekt-noetig") : v.opts.dirBad ? t("disk-ziel-ungueltig") : undefined, data: { "data-dk": "uebernehmen" }, run: () => void importMarked() },
    ] },
    { id: "verlauf", aktionen: [
      { id: "undo", label: t("cmd-rueckgaengig"), icon: "undo", rang: 80, gesperrt: !v.canUndo, data: { "data-act": "undo" }, run: () => void diskUndo() },
      { id: "redo", label: t("cmd-wiederholen"), icon: "redo", rang: 80, gesperrt: !v.canRedo, data: { "data-act": "redo" }, run: () => void diskRedo() },
    ] },
    { id: "ansicht", label: t("sprite-gruppe-ansicht"), rechts: true, aktionen: [
      { id: "kette", label: t("disk-kette-zeigen"), text: t("disk-kette-zeigen"), rang: 65, an: v.chainOn, data: { "data-dk": "kette" }, run: () => void setChain(!v.chainOn) },
    ] },
  ]);
  const hx = (b: number): string => b.toString(16).toUpperCase().padStart(2, "0");
  const asc = (s: string): string => s;
  const formats = ["D64", "D71", "D81", "ATR"];
  const pct = $derived(v && v.total ? Math.round(((v.total - v.free) / v.total) * 100) : 0);
  /** Zeile über der die gezogene Zeile gerade schwebt (Einfügemarke); die Marke liegt unter der Zeile, wenn von oben gezogen wird, sonst darüber */
  let ueber = $state<number | null>(null);
  const markeUnten = $derived(dnd.payload?.kind === "diskfile" && ueber !== null ? Number(dnd.payload.id) < ueber : false);
  async function verschiebe(von: number, nach: number) {
    if (!v || nach < 0 || nach >= v.files.length || von === nach) return;
    if (await fileMove(von, nach)) queueMicrotask(() => document.querySelectorAll<HTMLElement>(".dir tbody tr")[nach]?.focus());
  }
  async function loesche(i: number) {
    if (!v || !v.fs) return;
    if (await fileDelete(i)) queueMicrotask(() => document.querySelector<HTMLElement>(".dir tbody tr.sel")?.focus());
  }
  function rowKey(e: KeyboardEvent, i: number) {
    if (!v) return;
    if (e.key === "Delete" || e.key === "Backspace") { e.preventDefault(); void loesche(i); return; }
    if (e.altKey && (e.key === "ArrowDown" || e.key === "ArrowUp")) { e.preventDefault(); if (v.canOrder) void verschiebe(i, i + (e.key === "ArrowDown" ? 1 : -1)); return; } const d = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : 0; if (!d) return; e.preventDefault();
    const j = Math.max(0, Math.min(v.files.length - 1, i + d)); void selectFile(j);
    queueMicrotask(() => document.querySelectorAll<HTMLElement>(".dir tbody tr")[j]?.focus());
  }
</script>

{#if !v}
  <div class="blank" class:zieh={zieheUeber || dk.dateiUeber} use:dropTarget={baumZiel}>
    <Icon name="memory" size={28} />
    <h2>{t("disk-leer-titel")}</h2>
    <p>{t("disk-leer-text")}</p>
    {#if projektDisketten.length || abbilder.length}
      <ul class="plain" aria-label={t("disk-leer-projekt")}>
        {#each projektDisketten as d (d.rel)}<li><button type="button" class="btn" data-disk="project" disabled={!d.da} onclick={() => void openDisk({ rel: d.rel })}>{d.rel}</button>{#if !d.da} <span class="dim small">{t("disk-leer-nicht-gebaut")}</span>{/if}</li>{/each}
        {#each abbilder as r (r)}<li><button type="button" class="btn" data-disk="abbild" onclick={() => void openDisk({ rel: r })}>{r}</button></li>{/each}
      </ul>
    {/if}
    <div class="row"><button type="button" class="btn pri" onclick={() => void pickDisk()}>{t("disk-oeffnen")}</button><button type="button" class="btn" data-act="new" onclick={() => (neu = true)}>{t("disk-neu")}</button></div>
  </div>
{:else}
  <div class="dwrap" class:zieh={zieheUeber || dk.dateiUeber} use:dropTarget={baumZiel}>
  <Rahmen fenster="disk" label={t("view-title-disk")} art={t("disk-marke")} name={v.title} ungespeichert={v.dirty} {masse} {datei} {werkzeuge} listeTitel={t("disk-liste-titel")} flaecheLabel={t("disk-flaeche-label")}>
    {#snippet liste()}
      <div class="rk-kopf"><h3 class="kapitel">{t("disk-liste-titel")}</h3><span class="rk-anzahl">{abbildListe.length}</span></div>
      {#if abbildListe.length}
        <ul class="rk-eintraege" data-dk="disketten">{#each abbildListe as d (d.rel)}<li><!-- design-ok: Dateiname, abgeschnitten --><button type="button" class="rk-eintrag" class:on={d.rel === rel} aria-current={d.rel === rel ? "true" : undefined} disabled={!d.da} data-disk={d.art} onclick={() => void openDisk({ rel: d.rel })} title={d.rel}><Icon name="disk" size={14} /><span class="rk-nm">{d.rel.split("/").pop()}</span>{#if d.rel === rel && v.dirty}<span class="rk-warn" aria-hidden="true">●</span>{:else if !d.da}<span class="rk-dim">{t("disk-leer-nicht-gebaut")}</span>{/if}</button></li>{/each}</ul>
      {:else}<p class="rk-text rk-dim">{t("disk-liste-keine")}</p>{/if}
      {#if !rel}<p class="rk-text rk-dim" data-dk="extern">{v.title}</p>{/if}
    {/snippet}

    {#snippet flaeche()}
      <div class="fl">
        <div class="rk-kopf"><h3 class="kapitel">{t("disk-verzeichnis")}</h3><span class="rk-anzahl">{t("disk-n-dateien", { n: v.files.length })}</span></div>
        <div class="rk-reihe" role="group" aria-label={t("disk-vormerken")}><span class="rk-text rk-dim">{t("disk-vormerken")}:</span>
          <button type="button" class="btn" data-dk="vm-alle" onclick={() => void diskOp({ kind: "check_all" })}>{t("disk-vm-alle")}</button>
          <button type="button" class="btn" data-dk="vm-keine" onclick={() => void diskOp({ kind: "check_none" })}>{t("disk-vm-keine")}</button>
          <button type="button" class="btn" data-dk="vm-prg" onclick={() => void diskOp({ kind: "check_prg" })}>{t("disk-vm-prg")}</button>
          <button type="button" class="btn" data-dk="vm-basic" onclick={() => void diskOp({ kind: "check_basic" })}>{t("disk-vm-basic")}</button></div>
        <p class="rk-text rk-dim ordnen">{t("disk-ordnen-hinweis")}</p>
        <table class="tbl kleb dir">
          <thead><tr><th class="ck"><span class="sr">{t("disk-vormerken")}</span></th><th>{t("disk-spalte-name")}</th><th>{t("disk-spalte-typ")}</th><th class="r">{t("disk-spalte-bloecke")}</th><th class="r">{t("disk-spalte-groesse")}</th><th class="r">{t("disk-spalte-start")}</th></tr></thead>
          <tbody>{#each v.files as f (f.i)}
            <tr tabindex="0" class:sel={v.selFile === f.i} class:ueber-oben={ueber === f.i && !markeUnten} class:ueber-unten={ueber === f.i && markeUnten} data-dk="row" data-i={f.i} aria-selected={v.selFile === f.i} aria-roledescription={v.canOrder ? t("disk-ordnen-zeile", { name: f.name }) : undefined}
              use:dragSource={() => ({ kind: v.canOrder ? "diskfile" : "none", id: String(f.i), label: f.name })} use:dropTarget={() => ({ accept: (p) => p.kind === "diskfile" && Number(p.id) !== f.i, enter: () => { ueber = f.i; }, leave: () => { if (ueber === f.i) ueber = null; }, drop: (p) => { ueber = null; void verschiebe(Number(p.id), f.i); } })} onclick={() => void selectFile(f.i)} onkeydown={(e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); void selectFile(f.i); } else rowKey(e, f.i); }}>
              <td class="ck"><Ankreuzfeld versteckt stopp checked={f.checked} label={t("disk-vormerken-datei", { name: f.name })} onchange={(an) => void diskOp({ kind: "check", i: f.i, on: an })} /></td>
              <td class="mono nm">{asc(f.name)}{#if f.locked}<span class="chip" use:hinweis={t("disk-geschuetzt")}>🔒</span>{/if}{#if f.auto}<span class="chip">{t("disk-autostart")}</span>{/if}</td>
              <td class="mono acc">{f.kind}</td><td class="r mono">{f.blocks}</td><td class="r mono dim">{f.size ?? ""}</td><td class="r mono dim">{f.start}</td>
            </tr>
          {/each}</tbody>
        </table>
        <div class="rk-kopf kartenkopf"><h3 class="kapitel">{t("disk-belegungskarte")}</h3>
          <span class="leg rk-text rk-dim"><i class="d s1"></i>{t("disk-legende-datei")} <i class="d s2"></i>{t("disk-legende-belegt")} <i class="d s3"></i>{t("disk-legende-verz")} <i class="d s4"></i>{t("disk-legende-kopf")}</span></div>
        <DiskMap view={v} onselect={(tr, s) => void selectSector(tr, s)} />
      </div>
    {/snippet}

    {#snippet seite()}
      <Kasten titel={t("disk-uebernahme")} art="werkzeug">
        <label class="rk-feld"><span class="rk-dim">{t("disk-ziel")}</span><input class="inp" value={v.opts.dir} aria-invalid={v.opts.dirBad} onchange={(e) => void diskOp({ kind: "opts", dir: e.currentTarget.value })} /></label>
        {#if v.opts.dirBad}<p class="rk-text bad" role="alert">{t("disk-ziel-ungueltig")}</p>{/if}
        <Switch checked={v.opts.basic} gesteuert label={t("disk-opt-basic")} data={{ "data-dk": "opt-basic" }} onchange={(on) => void diskOp({ kind: "opts", basic: on })} />
        <Switch checked={v.opts.raw} gesteuert label={t("disk-opt-raw")} data={{ "data-dk": "opt-raw" }} onchange={(on) => void diskOp({ kind: "opts", raw: on })} />
        <Switch checked={v.opts.asm} gesteuert label={t("disk-opt-asm")} data={{ "data-dk": "opt-asm" }} onchange={(on) => void diskOp({ kind: "opts", asm: on })} />
        {#if v.importResult}
          <hr />
          <h4 class="kapitel">{t("disk-uebernahme")}</h4>
          <ul class="rep rk-text" data-dk="ergebnis">{#each v.importResult as l, i (i)}<li class:bad={!l.ok}>{l.text}</li>{/each}</ul>
        {/if}
      </Kasten>

      <Kasten titel={t("disk-karte-diskette")} art="dokument">
        <dl class="rk-werte">
          <dt>{t("disk-format")}</dt><dd data-dk="format">{v.format}</dd>
          {#if v.size}<dt>{t("disk-groesse")}</dt><dd>{v.size}</dd>{/if}
        </dl>
        <p class="rk-text rk-dim">{v.geometry}</p>
        <hr />
        <span class="kapitel">{t("disk-belegung")}</span>
        <div class="bar" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow={pct} aria-label={t("disk-belegung")}><span style={`width:${pct}%`}></span></div>
        <p class="rk-text">{t("disk-belegt-frei", { used: v.used, free: v.free })}</p>
        {#if v.problems.length}<p class="rk-text bad" role="status">{v.problems.length} ⚠</p>{/if}
        {#if v.dirty}<p class="rk-text rk-warn" role="status">{t("disk-ungespeichert")}</p>{/if}
        {#if v.report}
          <hr />
          <h4 class="kapitel">{t("disk-bericht")}</h4>
          {#if v.report.length === 0}<p class="rk-text ok" role="status">{t("disk-bericht-ok")}</p>{:else}<ul class="rep rk-text">{#each v.report as l, i (i)}<li>{l}</li>{/each}</ul>{/if}
        {/if}
      </Kasten>

      <Kasten titel={v.title2} art="info">
        <div class="rk-reihe sektorwahl"><button type="button" class="btn" disabled={!v.canBack} onclick={() => void back()}>{t("disk-zurueck")}</button>
          <button type="button" class="btn folgen" disabled={!v.next} onclick={() => void follow()}>{v.next ? t("disk-folgen-zu", { a: v.next.text }) : t("disk-kettenende")}</button></div>
        {#if v.chainPos}<p class="rk-text">{t("disk-datei-block", { name: v.selFile !== null ? v.files[v.selFile]?.name ?? "" : "", n: v.chainPos[0], m: v.chainPos[1] })}</p>{:else if v.owner}<p class="rk-text">{v.owner}</p>{/if}
        {#if v.hex}
          <div class="hex mono" role="table" aria-label={v.title2}>{#each v.hex as r (r.off)}
            <div class="hr" role="row"><span class="of rk-dim" role="cell">{hx(r.off)}</span><span class="by" role="cell">{#each r.bytes as b, i (i)}<span class:ptr={b[1]}>{hx(b[0])}</span>{/each}</span><span class="tx rk-dim" role="cell">{r.text}</span></div>
          {/each}</div>
        {/if}
        <dl class="rk-werte">
          {#if v.pointer}<dt>{v.pointer}</dt><dd></dd>{/if}
          <dt>{t("disk-naechster-sektor")}</dt><dd>{v.next ? v.next.text : "–"}</dd>
          {#if v.bytesInSector !== null}<dt>{t("disk-bytes-im-sektor")}</dt><dd>{v.bytesInSector}</dd>{/if}
        </dl>
      </Kasten>
    {/snippet}

    {#snippet fuss()}
      <span data-dk="fuss">{t("disk-n-dateien", { n: v.files.length })}</span><span>{t("disk-belegt-frei", { used: v.used, free: v.free })}</span>{#if v.problems.length}<span class="bad">{v.problems.length} ⚠</span>{/if}{#if v.dirty}<span class="rk-warn">{t("disk-ungespeichert")}</span>{/if}
    {/snippet}
  </Rahmen>
  </div>
{/if}

<NewDiskDialog bind:open={neu} />
{#if dk.ask}
  <Dialog bind:open={askOpen} title={t("disk-frage-titel")}>
    {#snippet children()}<p>{t("disk-frage-text", { name: v?.title ?? "" })}</p>{/snippet}
    {#snippet footer()}
      <button type="button" class="btn" onclick={() => void answerAsk("cancel")}>{t("dialog-abbrechen")}</button>
      <button type="button" class="btn" onclick={() => void answerAsk("discard")}>{t("close-verwerfen")}</button>
      <button type="button" class="btn pri" onclick={() => void answerAsk("save")}>{t("close-speichern")}</button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .zieh { outline: 2px dashed var(--accent); outline-offset: -4px; }
  .dwrap { flex: 1; min-height: 0; min-width: 0; display: flex; }
  ul.plain { list-style: none; margin: var(--s-1) 0; padding: 0; display: flex; flex-direction: column; gap: var(--s-2); align-items: center; }
  .blank { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: var(--s-2); color: var(--dim); text-align: center; padding: var(--s-4); }
  .blank h2 { color: var(--text); font-size: var(--fs-5); } .blank p { max-width: 420px; }
  .row { display: flex; gap: var(--s-2); }
  .dim { color: var(--dim); } .small { font-size: var(--fs-2); } .bad { color: var(--err); } .ok { color: var(--ok); }
  .sektorwahl { flex-wrap: nowrap; } .sektorwahl .btn { white-space: nowrap; font-variant-numeric: tabular-nums; } .sektorwahl .folgen { min-width: 11ch; text-align: center; }
  .bar { height: 8px; background: var(--card); border-radius: var(--r-sm); overflow: hidden; } .bar span { display: block; height: 100%; background: var(--accent); }
  .fl { flex: 1; min-height: 0; overflow: auto; padding: var(--s-3); display: flex; flex-direction: column; gap: var(--s-2); }
  .ordnen { margin: 0; flex: none; } .kartenkopf { margin-top: var(--s-3); flex-wrap: wrap; }
  .ck { width: 28px; text-align: center; } .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .rep { margin: 0; padding-left: var(--s-4); display: flex; flex-direction: column; gap: var(--s-1); } .rep li.bad { color: var(--err); }
  .dir tbody tr.ueber-oben { box-shadow: inset 0 2px 0 var(--accent); } .dir tbody tr.ueber-unten { box-shadow: inset 0 -2px 0 var(--accent); }   /* Einfügemarke beim Ziehen */
  .dir { --kleb-oben: calc(-1 * var(--s-3)); flex: none; }
  .acc { color: var(--accent); } .nm { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 0; width: 40%; }
  .chip { margin-left: 6px; padding: 0 var(--s-1); font-size: var(--fs-1); border: 1px solid var(--line2); border-radius: var(--r-pill); color: var(--dim); }
  .leg { display: flex; gap: var(--s-3); align-items: center; flex-wrap: wrap; } .d { display: inline-block; width: 10px; height: 8px; border-radius: 2px; margin-right: 3px; } .s1 { background: var(--accent); } .s2 { background: var(--faint); } .s3 { background: var(--warn); } .s4 { background: var(--ok); }
  .hex { display: flex; flex-direction: column; gap: 0; font-size: var(--fs-2); } .hr { display: flex; gap: var(--s-2); } .of { width: 22px; } .by { display: flex; gap: var(--s-1); flex: 1; } .by .ptr { color: var(--warn); } .tx { white-space: pre; }
  h4.kapitel { margin: 0; }
</style>
