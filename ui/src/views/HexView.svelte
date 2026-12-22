<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { hex, hexBreite, hexSeite, hexSuchen, hx, loadHexFiles, openHex, pickHexDatei } from "../lib/daten.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import Rahmen from "../lib/components/Rahmen.svelte";
  import Kasten from "../lib/components/Kasten.svelte";
  import { dateiaktionen } from "../lib/components/dateiaktionen";
  import type { Gruppe } from "../lib/components/leiste";
  import { ui } from "../lib/state.svelte";
  import { oeffneExtern } from "../lib/editor.svelte";
  import { currentLang, t } from "../lib/i18n.svelte";
  import { dezimal } from "../lib/i18n";
  // Hex-Ansicht im gemeinsamen Rahmen (DESIGN.md §4): Datei-Aktionen in der Kopfzeile (nur Öffnen und das Menü: die Ansicht verändert nie eine Datei), eine Werkzeugleiste (Seiten, Bytes je Zeile),
  // Liste (Binärdateien des Projekts), die Bytes mit Adresse und Text (nur lesen), Seitenspalte (Suche = Werkzeug, Datei = Dokument, Auswahl und Deutung = Info), Fußzeile (Meldung der Suche).
  // Die Bytes sind eine Auswahlliste (Pfeiltasten, Umschalt erweitert); gelesen werden höchstens die ersten 4 MiB.
  $effect(() => { if (ui.project) void loadHexFiles(); });
  const p = $derived(hx.page);
  const sel = $derived(hx.sel ? { lo: Math.min(hx.sel.a, hx.sel.b), hi: Math.max(hx.sel.a, hx.sel.b) } : null);
  const bytesFlach = $derived(p ? p.rows.flatMap((r) => r.bytes) : []);
  const basis = $derived(p ? p.page * p.pageSize : 0);
  const wert = (off: number): number | null => { const v = off >= basis ? bytesFlach[off - basis] : undefined; return v === undefined ? null : v; };
  const kb = (n: number) => (n >= 1024 ? `${dezimal((n / 1024).toFixed(1), currentLang())} KB` : `${n} B`);
  const byteW = $derived(sel ? wert(sel.lo) : null);
  const wortW = $derived(sel && wert(sel.lo) !== null && wert(sel.lo + 1) !== null ? wert(sel.lo)! + wert(sel.lo + 1)! * 256 : null);
  const textW = $derived(sel ? Array.from({ length: Math.min(24, sel.hi - sel.lo + 1) }, (_, i) => wert(sel.lo + i)).map((b) => (b !== null && b >= 0x20 && b < 0x7f ? String.fromCharCode(b) : "·")).join("") : "");
  let anker = $state<number | null>(null); let fokus = $state(0);
  const inSel = (o: number) => !!sel && o >= sel.lo && o <= sel.hi;
  function waehle(o: number, shift: boolean) { if (shift && anker !== null) hx.sel = { a: anker, b: o }; else { anker = o; hx.sel = { a: o, b: o }; } fokus = o; }
  function taste(e: KeyboardEvent) {
    if (!p) return; const cur = fokus; const w = p.width; const max = basis + bytesFlach.length - 1;
    const d = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : e.key === "ArrowDown" ? w : e.key === "ArrowUp" ? -w : e.key === "PageDown" ? w * 16 : e.key === "PageUp" ? -w * 16 : e.key === "Home" ? -(cur - basis) : e.key === "End" ? max - cur : 0;
    if (!d) return; e.preventDefault(); const n = Math.max(basis, Math.min(max, cur + d)); waehle(n, e.shiftKey);
    queueMicrotask(() => document.querySelector<HTMLElement>(`[data-hx=byte][data-o='${n}']`)?.focus());
  }
  let zug = false;
  // Schmale Fläche: passen 16 Bytes mit Text nicht hinein, schaltet die Ansicht von selbst auf 8 und zurück, sobald es wieder passt.
  // Wer 16 ausdrücklich wählt, bekommt 16 und scrollt (nach Wahl von 8 bleibt es bei 8).
  let auto8 = false, manuell16 = false, brauche16 = 0;
  function breiteWaehlen(w: number) { auto8 = false; manuell16 = w === 16; void hexBreite(w); }
  function beobachte(el: HTMLElement) {
    const pruefe = () => {
      if (!p) return;
      if (hx.width === 16) { brauche16 = el.scrollWidth; if (!manuell16 && el.scrollWidth > el.clientWidth + 1) { auto8 = true; void hexBreite(8); } }
      else if (auto8 && brauche16 && el.clientWidth >= brauche16) { auto8 = false; void hexBreite(16); }
    };
    const ro = new ResizeObserver(pruefe); ro.observe(el); queueMicrotask(pruefe);
    return { destroy() { ro.disconnect(); } };
  }
  const download = async () => { if (!hx.rel) return; await oeffneExtern(hx.rel); };

  // Die im Baum gewählte Datei ist die geöffnete
  $effect(() => { if (hx.rel && p) ui.selected = hx.rel; });
  const name = $derived(hx.rel?.split("/").pop() ?? "");
  const masse = $derived(p ? [`${p.total} ${t("hexui-bytes")}`, p.load !== null ? t("hexui-ladeadresse", { a: hex(p.load, 4) }) : ""].filter(Boolean).join(" · ") : "");
  /** ② Datei-Aktionen: nur Öffnen und das Menü; Speichern und Exportieren gibt es nicht, die Datei bleibt unverändert */
  const datei = $derived<Gruppe[]>(!p ? [] : dateiaktionen({
    rel: hx.rel ?? "", dirty: false,
    oeffnen: { label: t("hexui-datei-oeffnen"), run: () => void pickHexDatei() },
    weitere: [{ id: "extern", label: t("hexui-extern"), data: { "data-hx": "extern" }, run: () => void download() }],
  }));
  /** ③ Werkzeugleiste: Seite · rechts Bytes je Zeile */
  const werkzeuge = $derived<Gruppe[]>(!p ? [] : [
    { id: "seiten", label: t("hexui-seite-label"), aktionen: [
      { id: "anfang", label: t("hexui-anfang"), icon: "first", gesperrt: p.page === 0, data: { "data-hx": "anfang" }, run: () => void hexSeite(0) },
      { id: "zurueck", label: t("hexui-vorige"), icon: "arrl", gesperrt: p.page === 0, data: { "data-hx": "zurueck" }, run: () => void hexSeite(p.page - 1) },
      { id: "seitenzahl", label: t("hexui-seite-label"), text: `${p.page + 1} / ${p.pages}`, anzeige: true, data: { "data-hx": "seite" } },
      { id: "weiter", label: t("hexui-naechste"), icon: "arrr", gesperrt: p.page >= p.pages - 1, data: { "data-hx": "weiter" }, run: () => void hexSeite(p.page + 1) },
      { id: "ende", label: t("hexui-ende"), icon: "last", gesperrt: p.page >= p.pages - 1, data: { "data-hx": "ende" }, run: () => void hexSeite(p.pages - 1) },
    ] },
    { id: "ansicht", label: t("hexui-breite"), rechts: true, aktionen: [
      { id: "breite16", label: `${t("hexui-breite")}: ${t("hexui-16")}`, text: t("hexui-16"), rang: 60, an: hx.width === 16, data: { "data-hx": "breite-16" }, run: () => breiteWaehlen(16) },
      { id: "breite8", label: `${t("hexui-breite")}: ${t("hexui-8")}`, text: t("hexui-8"), rang: 60, an: hx.width === 8, data: { "data-hx": "breite-8" }, run: () => breiteWaehlen(8) },
    ] },
  ]);
</script>

{#if !p}
  <div class="blank" aria-label={t("view-title-hex")}>
    <Icon name="memory" size={28} />
    <h2>{t("hexui-leer-titel")}</h2>
    {#if !ui.project}<p>{t("hexui-kein-projekt")}</p>
    {:else}
      <p>{t("hexui-leer-text")}</p>
      {#if !hx.files.length}<p class="dim small" data-hx="empty">{t("hexui-keine-dateien")}</p>
      {:else}<ul class="files" data-hx="files" aria-label={t("hexui-dateien")}>{#each hx.files as f (f.rel)}<li><button type="button" class="btn" data-hx="file" onclick={() => void openHex(f.rel)} title={f.rel}>{f.rel.split("/").pop()} <span class="dim">{kb(f.size)}</span></button></li>{/each}</ul>{/if}
      <div class="row"><button type="button" class="btn pri" data-hx="pick" onclick={() => void pickHexDatei()}>{t("hexui-datei-oeffnen")}</button></div>
      <p class="dim small">{t("hexui-listen-hinweis")}</p>
    {/if}
  </div>
{:else}
  <Rahmen fenster="hex" label={t("view-title-hex")} art={t("hexui-marke")} {name} {masse} {datei} {werkzeuge} listeTitel={t("hexui-dateien")} flaecheLabel={t("hexui-ansicht")}>
    {#snippet liste()}
      <div class="rk-kopf"><h3 class="kapitel">{t("hexui-dateien")}</h3><span class="rk-anzahl">{hx.files.length}</span></div>
      {#if !hx.files.length}<p class="rk-text rk-dim" data-hx="empty">{t("hexui-keine-dateien")}</p>
      {:else}<ul class="rk-eintraege" data-hx="files">{#each hx.files as f (f.rel)}<li><button type="button" class="rk-eintrag" class:on={f.rel === hx.rel} aria-current={f.rel === hx.rel ? "true" : undefined} data-hx="file" onclick={() => void openHex(f.rel)} title={f.rel}><Icon name="file" size={14} /><span class="rk-nm">{f.rel.split("/").pop()}</span><span class="rk-dim">{kb(f.size)}</span></button></li>{/each}</ul>{/if}
      <p class="rk-text rk-dim">{t("hexui-listen-hinweis")}</p>
    {/snippet}

    {#snippet flaeche()}
      <div class="grid mono" data-hx="raster" use:beobachte>
        <div class="kopf"><span class="a"><span class="kl">{t("hexui-adr")}</span></span><span class="bs">{#each Array.from({ length: p.width }, (_, i) => i) as i (i)}<i><span class="kl">{hex(i, 2)}</span></i>{/each}</span><span class="tx"><span class="kl">{t("hexui-text")}</span></span></div>
        <div class="rows" role="listbox" aria-label={t("hexui-liste", { n: p.loaded })} tabindex="-1" onkeydown={taste} onpointerup={() => (zug = false)}>
          {#each p.rows as r (r.off)}
            <div class="z" role="presentation"><span class="a dim">{hex(r.off, 6)}</span>
              <span class="bs" role="presentation">{#each r.bytes as b, i (i)}<!-- svelte-ignore a11y_click_events_have_key_events -->
                <span role="option" class="b" class:sel={inSel(r.off + i)} class:nul={b === 0} tabindex={r.off + i === fokus || (!fokus && r.off === basis && i === 0) ? 0 : -1} aria-selected={inSel(r.off + i)} aria-setsize={bytesFlach.length} aria-posinset={r.off + i - basis + 1} aria-label={t("hexui-byte-ansage", { off: hex(r.off + i, 6), v: hex(b, 2) })} data-hx="byte" data-o={r.off + i}
                  onpointerdown={(e) => { zug = true; waehle(r.off + i, e.shiftKey); }} onpointerenter={() => { if (zug && anker !== null) hx.sel = { a: anker, b: r.off + i }; }}>{hex(b, 2)}</span>{/each}</span>
              <span class="tx dim">{r.text}</span></div>
          {/each}
        </div>
      </div>
    {/snippet}

    {#snippet seite()}
      <Kasten titel={t("hexui-suche-titel")} art="werkzeug">
        <div class="suche"><Icon name="search" size={15} /><input class="inp" data-hx="suche" placeholder={t("hexui-suche")} aria-label={t("hexui-suche")} bind:value={hx.query} onkeydown={(e) => { if (e.key === "Enter") void hexSuchen(); }} /></div>
        <button type="button" class="btn" data-hx="suchen" onclick={() => void hexSuchen()}>{t("hexui-weiter-suchen")}</button>
      </Kasten>

      <Kasten titel={t("hexui-datei")} art="dokument">
        <dl class="rk-werte"><dt>{t("hexui-name")}</dt><dd class="nm">{name}</dd><dt>{t("hexui-groesse")}</dt><dd>{p.total} {t("hexui-bytes")}</dd></dl>
        {#if p.load !== null}<p class="rk-text rk-dim" data-hx="lade">{t("hexui-ladeadresse", { a: hex(p.load, 4) })}</p>{/if}
        <p class="rk-text rk-dim" data-hx="umfang">{p.truncated ? t("hexui-nur-erste", { mib: 4, n: p.total }) : t("hexui-ganze-datei")}</p>
        <p class="rk-text rk-dim">{t("hexui-4kb")}</p>
      </Kasten>

      <Kasten titel={t("hexui-auswahl")} art="info">
        {#if sel}
          <dl class="rk-werte">
            <dt>{t("hexui-bereich")}</dt><dd data-hx="auswahl">${hex(sel.lo, 4)}{sel.hi !== sel.lo ? `–$${hex(sel.hi, 4)}` : ""}</dd>
          </dl>
          <p class="rk-text rk-dim">{t("hexui-bytes-ab", { n: sel.hi - sel.lo + 1, off: hex(sel.lo, 4) })}{p.load !== null ? " · " + t("hexui-speicheradresse", { a: hex((p.load + sel.lo - 2) & 0xffff, 4) }) : ""}</p>
          <hr />
          <span class="kapitel">{t("hexui-gedeutet")}</span>
          <dl class="rk-werte">
            {#if byteW !== null}<dt>{t("hexui-byte")}</dt><dd data-hx="deut-byte">{byteW} · ${hex(byteW, 2)} · %{byteW.toString(2).padStart(8, "0")}</dd>{/if}
            {#if wortW !== null}<dt>{t("hexui-wort")}</dt><dd data-hx="deut-wort">{wortW} · ${hex(wortW, 4)}</dd>{/if}
            <dt>{t("hexui-text-deutung")}</dt><dd data-hx="deut-text">{textW}</dd>
          </dl>
        {:else}<p class="rk-text rk-dim">{t("hexui-nichts-gewaehlt")}</p>{/if}
      </Kasten>
    {/snippet}

    {#snippet fuss()}
      <span class="chip" data-hx="nur-lesen">{t("hexui-nur-lesen")}</span>{#if hx.status}<span role="status" data-hx="status">{hx.status}</span>{/if}
    {/snippet}
  </Rahmen>
{/if}

<style>
  .blank { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: var(--s-2); color: var(--dim); text-align: center; padding: var(--s-4); } .blank h2 { color: var(--text); font-size: var(--fs-5); } .blank p { max-width: 420px; }
  .files { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--s-1); align-items: center; } .row { display: flex; gap: var(--s-2); }
  .small { font-size: var(--fs-2); margin: 0; } .dim { color: var(--dim); }
  .chip { font-size: var(--fs-1); padding: 1px var(--s-2); border-radius: var(--r-pill); border: 1px solid var(--line2); color: var(--dim); }
  .suche { display: flex; align-items: center; gap: var(--s-2); color: var(--dim); } .suche .inp { flex: 1; width: 100%; }
  .nm { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0; }
  .grid { flex: 1; min-height: 0; overflow: auto; padding: var(--s-2) var(--s-3); font-size: var(--fs-3); }
  .kopf, .z { display: grid; grid-template-columns: 7ch max-content 17ch; gap: var(--s-3); align-items: center; } .kopf { color: var(--dim); position: sticky; top: calc(-1 * var(--s-2)); background: var(--canvas); padding-bottom: var(--s-1); z-index: 1; }
  .kl { font-size: var(--fs-1); }   /* Schrift nur innen: die Spaltenbreiten in ch müssen denen der Zeilen gleichen */
  .bs { display: flex; gap: var(--s-1); flex-wrap: nowrap; } .bs i { font-style: normal; width: 2.4ch; text-align: center; } .b { width: 2.4ch; text-align: center; border-radius: 3px; cursor: default; } .b.nul { color: var(--faint); } .b.sel { background: var(--accentbg); color: var(--accent2); font-weight: 700; } .b:focus-visible { outline: 2px solid var(--accent2); }
</style>
