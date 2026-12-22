<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../i18n.svelte";
  import Icon from "./Icon.svelte";
  // Kasten in einer Karte (DESIGN.md §11.6): Überschrift in Versalien. `art` kennzeichnet die Kästen der Seitenspalte (Werkzeug, Dokument, Info, §4 ⑥).
  // `seite`: Kasten auf einer Seite des Bereichs Projekt oder in einem Dialog (Fließtext --fs-3, Hinweise `.dim`/`.small`). Ohne `titel` (der Inhalt trägt seine Überschrift selbst) nennt `label` den Namen für Hilfstechniken. `data`: Prüfanker (`data-…`).
  let { titel, label, art, tour, seite = false, data, children }: { titel?: string; label?: string; art?: "werkzeug" | "dokument" | "info"; /** eigener Anker der geführten Tour statt dem der Art; `null`: keiner (zweiter Kasten derselben Art) */ tour?: string | null; seite?: boolean; data?: Record<string, string>; children: Snippet } = $props();
  const id = `kasten-${Math.random().toString(36).slice(2, 8)}`;
  const ANKER = { werkzeug: "rahmen.werkzeug", dokument: "rahmen.dokument", info: "rahmen.info" } as const;
  const anker = $derived(art ? ANKER[art] : undefined);
  // Kästen der Seitenspalte lassen sich einzeln zuklappen (DESIGN.md §4 ⑥); der Zustand wird je Art und Überschrift gemerkt
  const schluessel = $derived(`kasten:${art}:${titel}`);
  let zu = $state(false);
  $effect(() => { if (!art) return; try { zu = localStorage.getItem(schluessel) === "0"; } catch { zu = false; } });
  function umschalten() { zu = !zu; try { localStorage.setItem(schluessel, zu ? "0" : "1"); } catch { /* ohne Speicher weiter */ } }
</script>

<section class="kasten" class:seite aria-labelledby={titel ? id : undefined} aria-label={titel ? undefined : label} data-art={art} data-tour={tour === null ? undefined : (tour ?? anker)} {...data}>
  {#if titel}
  <header>
    {#if art}
      <h3 {id}><button type="button" class="kk-kopf" aria-expanded={!zu} data-kasten="kopf" onclick={umschalten}><Icon name="chevd" size={12} /><span>{titel}</span></button></h3>
      <span class="art">{t(`rahmen-art-${art}`)}</span>
    {:else}
      <h3 {id}>{titel}</h3>
    {/if}
  </header>
  {/if}
  <div class="kk" hidden={zu}>{@render children()}</div>
</section>
