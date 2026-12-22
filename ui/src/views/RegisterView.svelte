<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Slider from "../lib/components/Slider.svelte";
  import { untrack } from "svelte";
  import Rahmen from "../lib/components/Rahmen.svelte";
  import Kasten from "../lib/components/Kasten.svelte";
  import Auswahl from "../lib/components/Auswahl.svelte";
  import Segment from "../lib/components/Segment.svelte";
  import Switch from "../lib/components/Switch.svelte";
  import Zahlenfeld from "../lib/components/Zahlenfeld.svelte";
  import ColorGrid from "../lib/components/ColorGrid.svelte";
  import Farbtafel from "../lib/components/Farbtafel.svelte";
  import type { Gruppe } from "../lib/components/leiste";
  import type { RegBit, RegDef } from "../lib/api";
  import { ed } from "../lib/editor.svelte";
  import { t, currentLang } from "../lib/i18n.svelte";
  import { runCommand } from "../lib/commands";
  import { call } from "../lib/api";
  import { HAUPT, meinFenster } from "../lib/fenster";
  import { fail, ui } from "../lib/state.svelte";
  import { ladeRegister, rg, chipDef, regDef, waehleChip, waehleReg, wertVon, wertAngezeigt, bitUmschalten, feldSetzenIn, byteSetzenIn, zuruecksetzen, alleZuruecksetzen, erzeuge, einfuegen, einfuegenGrund, kopieren, merkeAktive, zielDatei, zielDateien, geaendertIn, VARIANTEN, systeme, systemName, teileSetzen, ersetzeQuelle, merkeAusgabe, type Art } from "../lib/register.svelte";
  import { angezeigt, bin8, feldVonBit, feldWert, geaendert, hex2, hex4, leseZahl, muster, teileLesen } from "../lib/registerwerte";
  // Register-Designer im gemeinsamen Rahmen (DESIGN.md §4): Liste = Register des Chips, Arbeitsfläche = Bits und Felder des gewählten Registers,
  // Seitenspalte = Ausgabe und Ziel (Werkzeug) und Vergleich (Info). Die Kopfzeile trägt Zurücksetzen, Kopieren und das Einfügen als Hauptknopf; die Werkzeugleiste Chip und Ausgabeart.

  /** Projekt öffnen, anlegen und einstellen kann nur das Hauptfenster: im eigenen Fenster geht der Befehl dorthin */
  const imHaupt = (id: string): void => { if (meinFenster() === HAUPT) void runCommand(id); else void call("fenster_an_haupt", { auftrag: { befehl: id } }).catch(fail); };
  $effect(() => { void ui.project?.root; void systeme().join(","); void currentLang(); void rg.system; untrack(() => void ladeRegister()); });
  $effect(() => { void ed.active; void ed.tabs.length; untrack(() => merkeAktive()); });
  $effect(() => {
    void JSON.stringify([rg.vals, rg.order, rg.art, rg.variante, rg.zahlen, rg.kommentare, rg.fremdeBits, rg.namen, rg.gesperrtErlauben, rg.schatten, rg.freischalten, rg.ziel, rg.zuletzt, ed.active, rg.system, rg.geladenFuer, currentLang()]);
    untrack(() => void erzeuge());
  });

  const chip = $derived(chipDef());
  const d = $derived(regDef());
  const w = $derived(d ? wertVon(d.label) : { mask: 0, value: 0 });
  const wert = $derived(d ? wertAngezeigt(d) : 0);
  const art = $derived(rg.art);
  const zugriffText = (a: string): string => t(a === "r" ? "regview-zugriff-r" : a === "w" ? "regview-zugriff-w" : "regview-zugriff-rw");
  const nurLesen = $derived(d?.access === "r");

  // ---- Liste
  const treffer = $derived.by(() => {
    if (!chip) return [] as RegDef[];
    const q = rg.suche.trim().toLowerCase().replace(/^\$/, "");
    if (!q) return chip.regs;
    return chip.regs.filter((r) => r.name.toLowerCase().includes(q) || r.doc.toLowerCase().includes(q) || r.addr.toString(16).toLowerCase().includes(q) || r.label.toLowerCase().includes(q));
  });
  const gruppen = $derived.by(() => {
    if (!chip) return [] as { id: string; label: string; regs: RegDef[] }[];
    const ids = new Set(chip.groups.map((g) => g.id));
    const out = chip.groups.map((g) => ({ id: g.id, label: g.label, regs: treffer.filter((r) => r.group === g.id) }));
    out.push({ id: "-", label: t("regview-gruppe-weitere"), regs: treffer.filter((r) => !r.group || !ids.has(r.group)) });
    return out.filter((g) => g.regs.length > 0);
  });
  function listeTaste(e: KeyboardEvent) {
    const dy = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : 0; if (!dy) return;
    const alle = [...(e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>("[data-rg=reg]")]; const i = alle.indexOf(document.activeElement as HTMLElement);
    const n = alle[Math.max(0, Math.min(alle.length - 1, i + dy))]; if (n) { e.preventDefault(); n.focus(); }
  }
  const regWert = (r: RegDef): string => (geaendert(wertVon(r.label)) || r.default !== null ? hex2(wertAngezeigt(r)) : "–");

  // ---- Felder des gewählten Registers
  const felder = $derived(d ? [...d.bits].sort((a, b) => b.lo - a.lo) : []);
  const bitBelegung = $derived.by(() => Array.from({ length: 8 }, (_, i) => 7 - i).map((n) => ({ n, feld: d ? feldVonBit(d, n) : null, an: ((wert >> n) & 1) === 1, fest: ((w.mask >> n) & 1) === 1 })));
  const lage = (b: RegBit): string => (b.width === 1 ? t("regview-feld-bit", { n: b.lo }) : t("regview-feld-bits", { von: b.lo, bis: b.lo + b.width - 1 }));
  const palette = (b: RegBit): { i: number; color: string }[] => (rg.info?.palettes[b.palette ?? ""] ?? []).slice(0, 1 << b.width).map((c, i) => ({ i, color: c }));
  // Farbregister mit Farbton und Helligkeit (Atari, TED): beides zusammen wählt die Farbtafel
  const farbton = $derived.by(() => {
    const ton = d?.bits.find((b) => b.name === "HUE" && b.palette), hell = d?.bits.find((b) => b.name === "LUM" && b.palette);
    const farben = rg.info?.palettes[ton?.palette ?? ""] ?? [];
    return d && ton && hell && farben.length ? { ton, hell, farben, tonSpalten: ton.palette === "ted" } : null;
  });
  // Die Farbwahl bestimmt das ganze Byte: die übrigen Bits sind ohne Bedeutung, so entsteht ein einfaches lda/sta
  function farbeWaehlen(ton: number, hell: number) { if (d && farbton && !nurLesen) byteSetzenIn(d, (ton << farbton.ton.lo) | (hell << farbton.hell.lo)); }
  // Wert über mehrere Register (Sprite-X, SID-Frequenz): steht am niederwertigen Register
  const gesamt = $derived.by(() => {
    const s = d?.split; if (!s || s.parts.some((p) => !regDef(p.reg))) return null;
    return { ...s, wert: teileLesen(s.parts, (r) => angezeigt(regDef(r)!, wertVon(r))), max: (1 << s.width) - 1 };
  });
  // Atari: Ziel der Schreibzugriffe ist der Schatten des Betriebssystems
  const atariSchatten = $derived(!!rg.info?.chips.some((c) => c.id === "gtia" || c.id === "antic"));
  const schattenName = $derived(d?.shadow ?? "");
  const quelle = $derived(d ? rg.quelle[d.label] : undefined);
  const abweichend = $derived(!!d && !!quelle && geaendert(w) && (wert & quelle.fund.mask) !== quelle.fund.value);
  const grenze = (b: RegBit): [number, number] => [b.min ?? 0, b.max ?? (1 << b.width) - 1];
  const quelleText = (q: string | null): string => (q === "kernal" ? t("regview-quelle-kernal") : q === "reset" ? t("regview-quelle-reset") : (q ?? ""));
  const nebenwirkung = (s: string): string => (s === "read-clears" ? t("regview-nebenwirkung-read-clears") : s === "write1-clears" ? t("regview-nebenwirkung-write1-clears") : t("regview-nebenwirkung-sonst", { art: s }));
  let zahlFalsch = $state(false);
  function zahlEingabe(e: Event) {
    const f = e.currentTarget as HTMLInputElement; const n = leseZahl(f.value);
    if (n === null || !d) { zahlFalsch = true; return; }
    zahlFalsch = false; byteSetzenIn(d, n);
  }

  // ---- Seitenspalte
  const varianten = $derived(VARIANTEN[art].map((v) => ({ id: v, label: t(`regview-variante-${v}`) })));
  const zahlenWahl = $derived((art === "asm" ? ["dec", "hex", "bin"] : ["dec", "hex"]).map((z) => ({ id: z, label: t(`regview-zahlen-${z === "dec" ? "dez" : z}`) })));
  const ziele = $derived(zielDateien(art));
  const zielName = $derived((zielDatei(art) ?? "").split("/").pop() ?? "");
  const hatGesperrte = $derived(rg.order.some((l) => regDef(l)?.guard) || !!rg.code?.locked.length);
  const groesse = $derived(rg.code && !rg.code.empty ? (art === "asm" ? t("regview-groesse", { bytes: rg.code.bytes, takte: rg.code.cycles }) : t("regview-groesse-basic", { zeilen: rg.code.lines.length })) : "");
  const grund = $derived(einfuegenGrund());

  const kopf = $derived<Gruppe[]>([{ id: "aktionen", aktionen: [
    { id: "zuruecksetzen", label: t("regview-aktion-zuruecksetzen"), text: t("regview-aktion-zuruecksetzen"), tipp: t("regview-aktion-zuruecksetzen-tipp"), rang: 1, gesperrt: !d || !geaendert(w), grund: undefined, data: { "data-rg": "zuruecksetzen" }, run: () => d && zuruecksetzen(d.label) },
    { id: "reset-all", label: t("regview-aktion-alle-zuruecksetzen"), nurMenue: true, gesperrt: rg.order.length === 0, data: { "data-rg": "alle-zuruecksetzen" }, run: () => alleZuruecksetzen() },
    { id: "kopieren", label: t("regview-aktion-kopieren"), text: t("regview-aktion-kopieren"), tipp: t("regview-aktion-kopieren-tipp"), rang: 2, gesperrt: rg.order.length === 0, grund: t("regview-grund-nichts-geaendert"), data: { "data-rg": "kopieren" }, run: () => void kopieren() },
    { id: "einfuegen", label: t("regview-aktion-einfuegen"), text: t("regview-aktion-einfuegen"), tipp: t("regview-aktion-einfuegen-tipp", { datei: zielName || "…" }), haupt: true, gesperrt: grund !== null, grund: grund ?? undefined, data: { "data-rg": "einfuegen" }, run: () => void einfuegen() },
  ] }]);
  // Reicht die Breite nicht, weichen die nicht gewählten Chips von hinten ins Menü „⋯“; der gewählte Chip und die Ausgabeart bleiben sichtbar (dev#97)
  const werkzeuge = $derived<Gruppe[]>([
    { id: "chips", label: t("regview-chips"), aktionen: (rg.info?.chips ?? []).map((c, i, alle) => ({ id: `chip-${c.id}`, label: `${t("regview-chips")}: ${c.name}`, text: c.name, an: rg.chip === c.id, rang: rg.chip === c.id ? undefined : alle.length - i, data: { "data-rg": "chip", "data-id": c.id }, run: () => waehleChip(c.id) })) },
    { id: "art", label: t("regview-ausgabeart"), aktionen: (["asm", "basic"] as const).map((a) => ({ id: `art-${a}`, label: `${t("regview-ausgabeart")}: ${t(`regview-art-${a}`)}`, text: t(`regview-art-${a}`), an: rg.art === a, data: { "data-rg": "art", "data-id": a }, run: () => { rg.art = a; merkeAusgabe("art"); } })) },
  ]);
  const systemOptionen = $derived(systeme().map((s) => ({ id: s, label: systemName(s) })));
</script>

{#if !ui.project}
  <div class="blank" data-rg="leer-projekt" aria-label={t("view-title-register")}>
    <h2>{t("regview-leer-titel")}</h2><p>{t("regview-leer-text")}</p>
    <div class="reihe"><button type="button" class="btn pri" data-rg="leer-oeffnen" onclick={() => imHaupt("projekt_oeffnen")}>{t("regview-leer-oeffnen")}</button><button type="button" class="btn" data-rg="leer-neu" onclick={() => imHaupt("projekt_neu")}>{t("regview-leer-neu")}</button></div>
  </div>
{:else if !rg.info}
  <div class="blank" data-rg="laedt" aria-label={t("view-title-register")}><p role="status">{t("regview-laedt")}</p></div>
{:else if rg.info.chips.length === 0}
  <div class="blank" data-rg="leer-ziel" aria-label={t("view-title-register")}>
    <h2>{t("regview-ohnedaten-titel")}</h2><p>{t("regview-ohnedaten-text", { system: systemName(rg.system) })}</p>
    <div class="reihe">
      {#if systemOptionen.length > 1}<Auswahl value={rg.system} optionen={systemOptionen} label={t("regview-system")} onchange={(v) => (rg.system = String(v))} data={{ "data-rg": "system" }} />{/if}
      <button type="button" class="btn" data-rg="leer-einst" onclick={() => imHaupt("projekt_einstellungen")}>{t("regview-ohnedaten-einst")}</button>
    </div>
  </div>
{:else if chip && d}
  <Rahmen fenster="register" label={t("view-title-register")} art={t("regview-marke")} name={`${chip.name} ${hex4(d.addr)}`} masse={t("regview-masse", { reg: d.name, wert: hex2(wert) })} datei={kopf} {werkzeuge} listeTitel={t("regview-liste-titel")} flaecheLabel={`${chip.name} ${d.name}`}>
    {#snippet liste()}
      <div class="rk-kopf"><h3 class="kapitel">{t("regview-liste-titel")}</h3><span class="rk-anzahl">{treffer.length}</span></div>
      <input class="inp" type="search" data-rg="suche" aria-label={t("regview-suche-label")} placeholder={t("regview-suche-platzhalter")} bind:value={rg.suche} />
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <div class="regliste" data-rg="liste" role="group" aria-label={t("regview-liste-titel")} onkeydown={listeTaste}>
        {#each gruppen as g (g.id)}
          <h4 class="kapitel gruppe">{g.label}</h4>
          <ul class="rk-eintraege">
            {#each g.regs as r (r.label)}
              <li><button type="button" class="rk-eintrag" class:on={r.label === rg.reg} aria-current={r.label === rg.reg ? "true" : undefined} data-rg="reg" data-label={r.label} onclick={() => waehleReg(r.label)}>
                <span class="mono adr">{hex4(r.addr)}</span><span class="rk-nm mono">{r.name}</span>
                {#if geaendert(wertVon(r.label))}<span class="punkt" aria-hidden="true" data-rg="marke">●</span><span class="sr-only">{t("regview-geaendert")}</span>{/if}
                <span class="zug rk-dim" aria-hidden="true">{r.access}</span><span class="mono rk-dim wertspalte">{regWert(r)}</span>
              </button></li>
            {/each}
          </ul>
        {:else}<p class="rk-text rk-dim" data-rg="suche-leer">{t("regview-suche-leer")}</p>{/each}
      </div>
    {/snippet}

    {#snippet flaeche()}
      <div class="arbeit" data-rg="arbeit">
        <div class="kopfzeile"><span class="rk-dim">{t("regview-kopf", { chip: chip.name, doc: d.doc, zugriff: zugriffText(d.access) })}</span>{#if geaendert(w)}<span class="marke" data-rg="geaendert"><span aria-hidden="true">●</span> {t("regview-geaendert")}</span>{/if}</div>

        <div class="notes" data-rg="hinweise">
          {#if nurLesen}<p class="note warn" role="note"><span aria-hidden="true">⚠</span> {t("regview-nur-lesen")}</p>{/if}
          {#if d.guard}<p class="note warn" role="note"><span aria-hidden="true">⚠</span> {t("regview-gesperrt", { grund: d.guard })}</p>{/if}
          {#if d.sideEffect}<p class="note warn" role="note"><span aria-hidden="true">⚠</span> {nebenwirkung(d.sideEffect)}</p>{/if}
          {#if d.warn}<p class="note warn" role="note"><span aria-hidden="true">⚠</span> {d.warn}</p>{/if}
          {#if d.pair}<p class="note" role="note"><span aria-hidden="true">ⓘ</span> {t("regview-lesen-anders", { doc: d.pair.doc })}</p>{/if}
          {#if !d.verified || !chip.verified}<p class="note warn" role="note" data-rg="ungeprueft"><span aria-hidden="true">⚠</span> {t("regview-ungeprueft")}</p>{/if}
        </div>

        <div class="werte">
          <label class="wertkarte"><span class="rk-dim">{t("regview-wert-hex")}</span><input class="inp mono" data-rg="wert-hex" aria-label={t("regview-wert-label", { art: t("regview-wert-hex") })} aria-invalid={zahlFalsch} value={hex2(wert)} onchange={zahlEingabe} disabled={nurLesen} /></label>
          <label class="wertkarte"><span class="rk-dim">{t("regview-wert-dez")}</span><input class="inp mono" data-rg="wert-dez" aria-label={t("regview-wert-label", { art: t("regview-wert-dez") })} aria-invalid={zahlFalsch} value={String(wert)} onchange={zahlEingabe} disabled={nurLesen} /></label>
          <label class="wertkarte"><span class="rk-dim">{t("regview-wert-bin")}</span><input class="inp mono" data-rg="wert-bin" aria-label={t("regview-wert-label", { art: t("regview-wert-bin") })} aria-invalid={zahlFalsch} value={bin8(wert)} onchange={zahlEingabe} disabled={nurLesen} /></label>
        </div>
        {#if zahlFalsch}<p class="err-text" role="alert" data-rg="zahl-falsch">{t("zahlenfeld-erwartet", { min: 0, max: 255 })}</p>{/if}

        <div class="bits" role="group" aria-label={t("regview-wert-bin")} data-rg="bits">
          {#each bitBelegung as b (b.n)}
            <button type="button" class="bitk" class:fest={b.fest} class:an={b.an} aria-pressed={b.an} disabled={nurLesen} data-rg="bit" data-n={b.n} data-wert={b.an ? 1 : 0}
              aria-label={t(b.fest ? "regview-bit-ansage-geaendert" : "regview-bit-ansage", { n: b.n, name: b.feld?.name ?? t("regview-bit-ohne"), wert: b.an ? 1 : 0 })} onclick={() => bitUmschalten(d, b.n, !b.an)}>
              <span class="bk-n">{t("regview-bit", { n: b.n })}{#if b.fest}<span class="bk-punkt" aria-hidden="true"> ●</span>{/if}</span><span class="bk-z mono">{b.an ? 1 : 0}</span><span class="bk-nm mono">{b.feld?.name ?? "–"}</span>
            </button>
          {/each}
        </div>

        {#if farbton}
          <div class="tafel">
            <span class="rk-dim">{t("regview-farbe-gewaehlt", { ton: feldWert(d, w, farbton.ton), hell: feldWert(d, w, farbton.hell) })}</span>
            <Farbtafel farben={farbton.farben} ton={feldWert(d, w, farbton.ton)} hell={feldWert(d, w, farbton.hell)} hellstufen={1 << farbton.hell.width} tonSpalten={farbton.tonSpalten} gesperrt={nurLesen} label={t("regview-farbtafel", { name: d.name })} onselect={farbeWaehlen} />
          </div>
        {/if}

        {#if gesamt}
          <div class="gesamt" data-rg="gesamt">
            <span class="rk-dim">{t("regview-gesamtwert", { name: gesamt.name, bits: gesamt.width })}</span>
            <div class="regler">
              <Slider nur breite={220} min={0} max={gesamt.max} value={gesamt.wert} label={t("regview-gesamtwert-label", { name: gesamt.name })} data={{ "data-rg": "gesamt-regler" }} oninput={(n) => teileSetzen(gesamt.parts, n)} />
              <Zahlenfeld value={gesamt.wert} min={0} max={gesamt.max} label={t("regview-gesamtwert-label", { name: gesamt.name })} data={{ "data-rg": "gesamt-zahl" }} onchange={(n) => teileSetzen(gesamt.parts, n)} breite={72} />
              {#if gesamt.unit}<span class="rk-dim">{gesamt.unit}</span>{/if}
            </div>
            <span class="rk-dim fdoc">{gesamt.doc}</span>
          </div>
        {/if}

        {#if felder.length === 0}<p class="rk-text rk-dim" data-rg="ohne-bits">{t("regview-ohne-bits")}</p>{/if}
        <div class="felder" data-rg="felder">
          {#each felder as b (b.name + b.lo)}
            {@const wb = feldWert(d, w, b)}
            {@const [lo, hi] = grenze(b)}
            <div class="feld" data-rg="feld" data-feld={b.name}>
              <div class="fk"><span class="mono fname">{b.name}</span><span class="rk-dim">{lage(b)}</span>{#if !b.verified}<span class="marke warn" data-rg="feld-ungeprueft"><span aria-hidden="true">⚠</span> {t("regview-feld-ungeprueft")}</span>{/if}</div>
              <div class="fc">
                {#if b.enums.length > 0 && b.enums.length <= 6}
                  <Segment kind="radio" small label={t("regview-feld-label", { name: b.name })} value={String(wb)} items={b.enums.map((e) => ({ id: String(e.value), label: e.doc || e.name }))} onselect={(v) => !nurLesen && feldSetzenIn(d, b, Number(v))} />
                {:else if b.enums.length > 0}
                  <Auswahl value={String(wb)} optionen={b.enums.map((e) => ({ id: String(e.value), label: e.doc || e.name }))} label={t("regview-feld-label", { name: b.name })} onchange={(v) => !nurLesen && feldSetzenIn(d, b, Number(v))} data={{ "data-rg": "feld-wahl" }} />
                {:else if b.widget === "color" && palette(b).length}
                  <div class="farbe"><ColorGrid palette={palette(b)} value={wb} label={t("regview-feld-label", { name: b.name })} onselect={(i) => !nurLesen && feldSetzenIn(d, b, i)} size={20} /><span class="mono rk-dim">{wb}</span></div>
                {:else if b.width === 1}
                  <Switch checked={wb === 1} gesteuert label={b.doc || b.name} disabled={nurLesen} data={{ "data-rg": "feld-schalter", "data-feld": b.name }} onchange={(an) => feldSetzenIn(d, b, an ? 1 : 0)} />
                {:else}
                  <div class="regler">
                    <Slider nur breite={220} min={lo} max={hi} value={wb} disabled={nurLesen} label={t("regview-feld-label", { name: b.name })} data={{ "data-rg": "feld-regler", "data-feld": b.name }} oninput={(n) => feldSetzenIn(d, b, n)} />
                    <Zahlenfeld value={wb} min={lo} max={hi} label={t("regview-feld-label", { name: b.name })} data={{ "data-rg": "feld-zahl", "data-feld": b.name }} onchange={(n) => feldSetzenIn(d, b, n)} breite={56} />
                    {#if b.unit}<span class="rk-dim">{b.unit}</span>{/if}
                  </div>
                {/if}
                {#if b.width > 1 || b.enums.length > 0 || b.palette}<span class="rk-dim fdoc">{b.doc}</span>{/if}
                {#if b.warn}<p class="note warn" role="note"><span aria-hidden="true">⚠</span> {b.warn}</p>{/if}
              </div>
            </div>
          {/each}
        </div>

        {#if d.see.length}
          <div class="siehe" data-rg="siehe"><span class="rk-dim">{t("regview-siehe")}</span>
            {#each d.see as l (l)}<button type="button" class="btn small mono" data-rg="siehe-link" onclick={() => waehleReg(l)}>{l}</button>{/each}
          </div>
        {/if}
      </div>
    {/snippet}

    {#snippet seite()}
      <Kasten titel={t("regview-ausgabe")} art="werkzeug">
        <div class="rk-feld"><span class="rk-dim">{t("regview-variante")}</span><Auswahl value={rg.variante[art]} optionen={varianten} label={t("regview-variante")} onchange={(v) => { rg.variante[art] = String(v); merkeAusgabe("variante"); }} data={{ "data-rg": "variante" }} /></div>
        <div class="rk-feld"><span class="rk-dim">{t("regview-zahlen")}</span><Segment kind="radio" small label={t("regview-zahlen")} value={rg.zahlen[art]} items={zahlenWahl} onselect={(v) => { rg.zahlen[art] = v as "dec" | "hex" | "bin"; merkeAusgabe("zahlen"); }} /></div>
        <Switch bind:checked={rg.kommentare} onchange={() => merkeAusgabe("kommentare")} label={t("regview-opt-kommentare")} data={{ "data-rg": "opt-kommentare" }} />
        <Switch bind:checked={rg.fremdeBits} onchange={() => merkeAusgabe("fremdeBits")} label={t("regview-opt-fremde")} hinweis={t("regview-opt-fremde-hinweis")} data={{ "data-rg": "opt-fremde" }} />
        {#if atariSchatten}
          <Switch bind:checked={rg.schatten} onchange={() => merkeAusgabe("schatten")} label={t("regview-opt-schatten")} hinweis={schattenName ? t(rg.schatten ? "regview-opt-schatten-an" : "regview-opt-schatten-aus", { schatten: schattenName }) : ""} data={{ "data-rg": "opt-schatten" }} />
          {#if farbton}<p class="rk-text rk-dim" data-rg="attract">{t("regview-attract")}</p>{/if}
        {/if}
        {#if chip.id === "vic4" || rg.order.some((l) => l.startsWith("vic4."))}<Switch bind:checked={rg.freischalten} onchange={() => merkeAusgabe("freischalten")} label={t("regview-opt-freischalten")} hinweis={t("regview-opt-freischalten-hinweis")} data={{ "data-rg": "opt-freischalten" }} />{/if}
        {#if art === "asm"}<Switch bind:checked={rg.namen} onchange={() => merkeAusgabe("namen")} label={t("regview-opt-namen")} hinweis={t("regview-opt-namen-hinweis")} data={{ "data-rg": "opt-namen" }} />{/if}
        {#if hatGesperrte}<Switch bind:checked={rg.gesperrtErlauben} label={t("regview-opt-gesperrt")} data={{ "data-rg": "opt-gesperrt" }} />{/if}
        <hr />
        {#if rg.code && !rg.code.empty}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <pre class="code mono" tabindex="0" role="region" aria-label={t("regview-code-label")} data-rg="code">{rg.code.text}</pre>
          <p class="rk-text rk-dim" data-rg="groesse">{groesse}</p>
        {:else}
          <p class="rk-text rk-dim" data-rg="code-leer">{t("regview-code-leer")}</p>
        {/if}
        {#if rg.code?.warnings.length || rg.code?.locked.length}
          <div class="warnliste" data-rg="warnungen"><span class="kapitel">{t("regview-hinweise")}</span>
            <ul class="rk-eintraege">
              {#each rg.code?.warnings ?? [] as m (m)}<li class="rk-text rk-warn"><span aria-hidden="true">⚠</span> {m}</li>{/each}
              {#each rg.code?.locked ?? [] as [reg, why] (reg)}<li class="rk-text rk-warn"><span aria-hidden="true">⚠</span> {t("regview-nicht-erzeugt", { reg, grund: why })}</li>{/each}
            </ul>
          </div>
        {/if}
      </Kasten>

      <Kasten titel={t("regview-ziel")} art="dokument">
        {#if systemOptionen.length > 1}<div class="rk-feld"><span class="rk-dim">{t("regview-system")}</span><Auswahl value={rg.system} optionen={systemOptionen} label={t("regview-system")} onchange={(v) => (rg.system = String(v))} data={{ "data-rg": "system" }} /></div>{/if}
        <div class="rk-feld"><span class="rk-dim">{t("regview-ziel-datei")}</span>
          {#if ziele.length}
            <Auswahl value={zielDatei(art) ?? ""} optionen={ziele.map((z) => ({ id: z.rel, label: z.name }))} label={t("regview-ziel-datei")} onchange={(v) => (rg.ziel[art] = String(v))} data={{ "data-rg": "ziel" }} />
          {:else}<span class="rk-text rk-dim" data-rg="ziel-keine">{t("regview-ziel-keine")}</span>{/if}
        </div>
        <p class="rk-text rk-dim">{t("regview-ziel-hinweis")}</p>
      </Kasten>

      <Kasten titel={t("regview-vergleich")} art="info">
        <dl class="rk-werte">
          <dt>{t("regview-vergleich-standard")}</dt><dd data-rg="vgl-standard">{d.default === null ? t("regview-vergleich-unbekannt") : hex2(d.default)}</dd>
          <dt>{t("regview-vergleich-gewaehlt")}</dt><dd data-rg="vgl-gewaehlt">{geaendert(w) ? hex2(wert) : "–"}</dd>
          {#if quelle}<dt>{t("regview-vergleich-quelle")}</dt><dd data-rg="vgl-quelle">{quelle.fund.mask === 0xff ? hex2(quelle.fund.value) : muster(quelle.fund)}</dd>{/if}
        </dl>
        {#if quelle}
          <p class="rk-text rk-dim">{t("regview-quelle-stelle", { datei: quelle.rel.split("/").pop() ?? quelle.rel, zeile: quelle.fund.stelle?.line ?? quelle.fund.bis })}</p>
          {#if quelle.fund.stelle}<button type="button" class="btn small" data-rg="ersetzen" disabled={!abweichend} onclick={() => void ersetzeQuelle(d.label)}>{t("regview-ersetzen")}</button>
          {:else}<p class="rk-text rk-dim" data-rg="ersetzen-nicht">{t("regview-ersetzen-nicht")}</p>{/if}
        {/if}
        {#if d.default !== null}<p class="rk-text rk-dim">{t("regview-standard", { wert: hex2(d.default), quelle: quelleText(d.defaultSource) })}</p>{:else}<p class="rk-text rk-dim">{t("regview-standard-ohne")}</p>{/if}
        {#if !chip.verified}<p class="note warn" role="note"><span aria-hidden="true">⚠</span> {t("regview-chip-ungeprueft")}</p>{/if}
        {#if chip.source.length}
          <hr /><span class="kapitel">{t("regview-quellen")}</span>
          <ul class="rk-eintraege quellen">{#each chip.source as q (q)}<li class="rk-text rk-dim">{q}</li>{/each}</ul>
        {/if}
      </Kasten>
    {/snippet}

    {#snippet fuss()}
      <span data-rg="fuss">{chip.name} {hex4(d.addr)}</span>
      <span data-rg="anzahl">{t("regview-anzahl", { n: rg.order.length })}</span>
      <span>{t(`regview-art-${art}`) + (geaendertIn(chip.id) > 0 ? ` · ${chip.name} ${geaendertIn(chip.id)}` : "")}</span>
    {/snippet}
  </Rahmen>
{/if}

<style>
  .blank { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: var(--s-2); color: var(--dim); text-align: center; padding: var(--s-4); }
  .blank h2 { color: var(--text); font-size: var(--fs-5); } .blank p { max-width: 460px; }
  .reihe { display: flex; gap: var(--s-2); flex-wrap: wrap; justify-content: center; align-items: center; }
  /* position: relative: der absolut gesetzte sr-only-Text „geändert“ bleibt in der Liste, sonst verlängert er die Karte, und ein Fokus verschiebt den ganzen Rahmen */
  .regliste { position: relative; display: flex; flex-direction: column; gap: var(--s-1); min-height: 0; }
  .gruppe { margin: var(--s-2) 0 var(--s-1); }
  .adr { color: var(--dim); font-size: var(--fs-1); flex: none; } .rk-nm.mono { font-size: var(--fs-2); }
  .zug { font-size: var(--fs-1); flex: none; } .wertspalte { flex: none; min-width: 3ch; text-align: right; font-size: var(--fs-1); }
  .punkt { color: var(--warn); flex: none; font-size: var(--fs-1); }
  .arbeit { position: relative; flex: 1; min-height: 0; overflow: auto; padding: var(--s-3); display: flex; flex-direction: column; gap: var(--s-3); }
  .kopfzeile { display: flex; align-items: center; justify-content: space-between; gap: var(--s-2); font-size: var(--fs-2); flex-wrap: wrap; }
  .marke { border: 1px solid var(--warn); color: var(--warn); border-radius: var(--r-sm); padding: 1px var(--s-2); font-size: var(--fs-1); white-space: nowrap; }
  .notes { display: flex; flex-direction: column; gap: var(--s-1); }
  .note { margin: 0; font-size: var(--fs-2); color: var(--dim); } .note.warn { color: var(--warn); }
  .werte { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: var(--s-2); }
  .wertkarte { display: flex; flex-direction: column; gap: var(--s-1); font-size: var(--fs-1); background: var(--raise); border: 1px solid var(--line); border-radius: var(--r-ctl); padding: var(--s-2); min-width: 0; }
  .wertkarte .inp { width: 100%; min-width: 0; border: 0; background: transparent; padding: 0; height: var(--h-ctl); font-size: var(--fs-3); } /* design-ok: das Feld sitzt in der Wertkarte, die Karte trägt Rahmen und Grund */
  .wertkarte .inp:focus-visible { box-shadow: var(--focus); } /* design-ok: Fokusring wie 11.4 */
  .err-text { color: var(--err); font-size: var(--fs-1); margin: 0; }
  .bits { display: grid; grid-template-columns: repeat(8, minmax(0, 1fr)); gap: var(--s-1); }
  .bitk { display: flex; flex-direction: column; align-items: center; gap: var(--s-1); padding: var(--s-2) var(--s-1); background: var(--raise); border: 1px solid var(--line2); border-radius: var(--r-ctl); color: var(--text); cursor: pointer; min-width: 0; }
  .bitk:hover:not(:disabled) { background: var(--hover); }
  .bitk.fest { border: 2px solid var(--accent); padding: calc(var(--s-2) - 1px) calc(var(--s-1) - 1px); }
  .bitk.an { background: var(--accentbg); }
  .bitk:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; } .bitk:disabled { opacity: 0.45; cursor: default; }
  .bk-n { font-size: var(--fs-1); color: var(--dim); white-space: nowrap; } .bk-punkt { color: var(--accent2); } .bk-z { font-size: var(--fs-4); font-weight: 600; } .bk-nm { font-size: var(--fs-1); max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .felder { display: flex; flex-direction: column; }
  .feld { display: grid; grid-template-columns: minmax(96px, 150px) minmax(0, 1fr); gap: var(--s-3); padding: var(--s-3) 0; border-top: 1px solid var(--line); align-items: center; }
  .fk { display: flex; flex-direction: column; gap: var(--s-1); font-size: var(--fs-2); min-width: 0; } .fname { font-weight: 600; overflow: hidden; text-overflow: ellipsis; }
  .fc { display: flex; flex-direction: column; gap: var(--s-1); min-width: 0; }
  .fdoc { font-size: var(--fs-2); }
  .regler { display: flex; align-items: center; gap: var(--s-3); flex-wrap: wrap; }
  .tafel, .gesamt { display: flex; flex-direction: column; gap: var(--s-1); font-size: var(--fs-2); }
  .farbe { display: flex; align-items: center; gap: var(--s-2); flex-wrap: wrap; }
  .siehe { display: flex; align-items: center; gap: var(--s-2); flex-wrap: wrap; border-top: 1px solid var(--line); padding-top: var(--s-3); }
  .code { margin: 0; padding: var(--s-2); background: var(--codebg); border: 1px solid var(--line); border-radius: var(--r-ctl); font-size: var(--fs-2); overflow: auto; max-height: 280px; white-space: pre; }
  .code:focus-visible { outline: 2px solid var(--accent); }
  .warnliste { display: flex; flex-direction: column; gap: var(--s-1); }
  .quellen { gap: var(--s-1); }
</style>
