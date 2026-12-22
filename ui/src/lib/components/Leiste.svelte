<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import Icon from "./Icon.svelte";
  import Menu from "./Menu.svelte";
  import Tooltip from "./Tooltip.svelte";
  import { weichenStufen, type Aktion, type Gruppe, type Weichung } from "./leiste";
  import Kbd from "./Kbd.svelte";
  import { kuerzelTeile } from "../lauf";
  import { currentLang, t } from "../i18n.svelte";
  // Eine Zeile aus Aktionsgruppen; was nicht passt, steht im Menü „⋯“. Es gibt keine zweite Zeile.
  // `rechtsbuendig`: die ganze Leiste steht rechts (Kopfzeile), sonst links mit den `rechts`-Gruppen am Ende.
  let { gruppen, label, rechtsbuendig = false }: { gruppen: Gruppe[]; label: string; rechtsbuendig?: boolean } = $props();
  let wurzel: HTMLDivElement; let zeile: HTMLDivElement;
  let weg = $state<ReadonlySet<string>>(new Set());
  const alle = $derived(gruppen.flatMap((g) => g.aktionen).filter((a) => !a.nurMenue));
  const imMenue = $derived(gruppen.flatMap((g) => g.aktionen).filter((a) => !a.anzeige && (a.nurMenue || weg.has(a.id))));
  const name = (a: Aktion): string => (a.taste ? `${a.label} (${a.taste})` : a.label);
  const tippText = (a: Aktion): string => (a.gesperrt && a.grund ? `${name(a)}: ${a.grund}` : a.tipp ?? name(a));

  /** Sichtbarkeit direkt am DOM setzen und messen; danach den Zustand für das Menü übernehmen */
  function anwenden(w: Weichung, mitMenue: boolean): void {
    const versteckt = w.weg;
    zeile.classList.toggle("ohne-kuerzel", w.ohneKuerzel);
    for (const el of zeile.querySelectorAll<HTMLElement>("[data-aktion]")) { el.style.display = versteckt.has(el.dataset.aktion!) ? "none" : ""; el.classList.toggle("ohne-text", w.ohneText.has(el.dataset.aktion!)); }
    let davor = false;
    for (const g of zeile.querySelectorAll<HTMLElement>("[data-gruppe]")) {
      const sichtbar = [...g.querySelectorAll<HTMLElement>("[data-aktion]")].some((x) => x.style.display !== "none");
      g.style.display = sichtbar ? "" : "none"; g.classList.toggle("trenn", sichtbar && davor); davor ||= sichtbar;
    }
    const m = wurzel.querySelector<HTMLElement>(".mehr"); if (m) m.style.display = mitMenue ? "" : "none";
  }
  function messen(): void {
    if (!zeile) return;
    const fest = gruppen.some((g) => g.aktionen.some((a) => a.nurMenue));
    const leer: Weichung = { ohneKuerzel: false, ohneText: new Set(), weg: new Set() };
    const passt = (w: Weichung, menue: boolean) => { anwenden(w, menue); return zeile.scrollWidth <= zeile.clientWidth; };
    let neu: Weichung = leer;
    if (!passt(neu, fest)) neu = weichenStufen(alle, (w) => passt(w, w.weg.size > 0 || fest));
    anwenden(neu, fest || neu.weg.size > 0);
    if (neu.weg.size !== weg.size || [...neu.weg].some((x) => !weg.has(x))) weg = neu.weg;
  }
  $effect(() => { const ro = new ResizeObserver(() => messen()); ro.observe(wurzel); return () => ro.disconnect(); });
  // Neu messen, wenn sich etwas ändert, das die Breite bestimmt
  $effect(() => { void [currentLang(), JSON.stringify(gruppen.map((g) => g.aktionen.map((a) => [a.id, a.text, a.label, a.haupt, a.taste])))]; void tick().then(messen); });
</script>

<div bind:this={wurzel} class="leiste" class:rb={rechtsbuendig}>
  <div bind:this={zeile} class="row-akt" role="toolbar" aria-label={label}>
    {#each gruppen as g (g.id)}
      <div class="gruppe" class:rechts={g.rechts} data-gruppe={g.id} role="group" aria-label={g.label}>
        {#each g.aktionen.filter((a) => !a.nurMenue) as a (a.id)}
          <span class="aktion" data-aktion={a.id}>
            {#if a.anzeige}<span class="wert mono" aria-label={a.label} {...a.data}>{a.text}</span>
            {:else if a.icon && a.text}
              <Tooltip text={tippText(a)}><button type="button" class="btn lbtn" class:pri={a.haupt} class:tgl={a.an !== undefined} class:on={a.an} aria-pressed={a.an} aria-label={a.kuerzel && a.taste ? `${a.label} (${a.taste})` : a.label} disabled={a.gesperrt} {...a.data} onclick={() => a.run?.()}><Icon name={a.icon} size={16} /><span class="atext">{a.text}</span>{#if a.kuerzel && a.taste}<span class="akz"><Kbd parts={kuerzelTeile(a.taste)} /></span>{/if}</button></Tooltip>
            {:else if a.haupt}<button type="button" class="btn pri" disabled={a.gesperrt} {...a.data} onclick={() => a.run?.()}>{a.text}</button>
            {:else if a.text}
              <Tooltip text={tippText(a)}><button type="button" class="btn" class:tgl={a.an !== undefined} class:on={a.an} aria-pressed={a.an} disabled={a.gesperrt} {...a.data} onclick={() => a.run?.()}>{a.text}</button></Tooltip>
            {:else}
              <Tooltip text={tippText(a)}><button type="button" class="ibtn" class:on={a.an} aria-pressed={a.an} aria-label={a.label} disabled={a.gesperrt} {...a.data} onclick={() => a.run?.()}><Icon name={a.icon ?? "more"} size={16} /></button></Tooltip>
            {/if}
          </span>
        {/each}
      </div>
    {/each}
  </div>
  <span class="mehr" data-ueberlauf style="display:none">
    <Menu label={t("rahmen-mehr")} align="right" items={imMenue.map((a) => ({ id: a.id, label: name(a), disabled: a.gesperrt, checked: a.an, grund: a.gesperrt ? a.grund : undefined }))} onselect={(id) => imMenue.find((a) => a.id === id)?.run?.()}>
      {#snippet button()}<Icon name="more" size={16} />{/snippet}
    </Menu>
  </span>
</div>

<style>
  .leiste { display: flex; align-items: center; gap: var(--s-1); flex: 1 1 0; min-width: 0; }
  .row-akt { display: flex; align-items: center; flex: 1; min-width: 0; overflow: hidden; padding: 4px; margin: -4px 0; }   /* Platz für den Fokusrahmen */
  .gruppe { display: flex; align-items: center; gap: var(--s-1); flex: none; }
  .gruppe:global(.trenn) { margin-left: var(--s-3); padding-left: var(--s-3); border-left: 1px solid var(--line2); }
  .gruppe.rechts { margin-left: auto; }
  .gruppe.rechts:global(.trenn) { border-left: 0; padding-left: var(--s-3); }
  .rb .gruppe:first-child { margin-left: auto; }
  .rb .gruppe:global(.trenn) { margin-left: var(--s-1); padding-left: 0; border-left: 0; }
  .aktion { display: inline-flex; flex: none; }
  /* gesperrte Knöpfe: Zeiger und Fokus gehen an die Hülle des Tooltips (ein gesperrter Knopf löst selbst keine Zeigerereignisse aus), damit der Grund erscheint */
  .aktion :global(button:disabled) { pointer-events: none; }
  /* Knopf mit Symbol und Text: der Text weicht vor dem Menü „⋯“ (nur Symbol, quadratisch); auf dem gefüllten Knopf steht das Kürzel in der Farbe der Schrift */
  .aktion:global(.ohne-text) .atext { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
  .aktion:global(.ohne-text) .lbtn { width: var(--h-ctl); padding: 0; justify-content: center; position: relative; }
  .row-akt:global(.ohne-kuerzel) .akz { display: none; }
  .akz { display: inline-flex; }
  .lbtn.pri :global(.kbd) { background: transparent; border-color: var(--on-accent); color: var(--on-accent); }
  .wert { min-width: 56px; text-align: center; font-size: var(--fs-2); color: var(--dim); align-self: center; font-variant-numeric: tabular-nums; }
</style>
