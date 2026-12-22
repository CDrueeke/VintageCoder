<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { t } from "../lib/i18n.svelte";
  import { loadTurbo } from "../lib/turbo.svelte";
  import { ui } from "../lib/state.svelte";
  import { section } from "../lib/nav";
  import { loadProjekt } from "../lib/projekt.svelte";
  import { bau } from "../lib/bau.svelte";
  import Uebersicht from "./projekt/Uebersicht.svelte";
  import Einstellungen from "./projekt/Einstellungen.svelte";
  import Ausgabe from "./projekt/Ausgabe.svelte";
  import Export from "./projekt/Export.svelte";
  import Struktur from "./projekt/Struktur.svelte";
  import { sg } from "../lib/struktur.svelte";
  // Bereich „Projekt“: vier Seiten in der zweiten Reihe (Übersicht, Einstellungen, Ausgabe, Export). Nach einem Build wird der Stand neu gelesen (erzeugte Dateien).
  const sub = $derived(ui.sub.projekt ?? "uebersicht");
  const sec = $derived(section("projekt", sub));
  $effect(() => { void ui.project?.root; void sub; void bau.last?.at; if (ui.project) void loadProjekt(); });
  $effect(() => { void ui.project?.root; if (ui.project && sub === "ausgabe") void loadTurbo(); });
</script>

<div class="ps" class:fest={sub === "struktur" && !!ui.project} data-testid="projekt-einstellungen" data-projekt={sub} data-tour="projekt.seite">
  {#if !(sub === "struktur" && ui.project)}<div class="top"><h2 data-projekt-titel>{t(sec.title)}</h2></div>{/if}
  {#if !ui.project}
    <p class="dim" data-projekt="leer">{t("projekt-ohne-projekt")}</p>
  {:else if sub === "einstellungen"}<Einstellungen />
  {:else if sub === "ausgabe"}<Ausgabe />
  {:else if sub === "export"}<Export />
  {:else if sub === "struktur"}<Struktur />
  {:else}<Uebersicht />{/if}
</div>

<style>
  .ps { display: flex; flex-direction: column; min-height: 0; flex: 1; overflow: auto; padding: var(--s-3) var(--s-4); gap: 12px; }
  .ps.fest { overflow: hidden; }
  /* Projektstruktur: Überschrift steht in der Leiste der Ansicht, Ränder schmal (der Platz gehört der Struktur) */
  .ps.fest { padding: var(--s-2) var(--s-3); gap: var(--s-2); }
  .top { display: flex; align-items: center; gap: var(--s-2); } .top h2 { margin: 0; font-size: var(--fs-4); } .dim { color: var(--dim); }
</style>
