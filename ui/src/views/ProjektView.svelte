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
  // Bereich „Projekt“: vier Seiten in der zweiten Reihe (Übersicht, Einstellungen, Ausgabe, Export). Nach einem Bau wird der Stand neu gelesen (erzeugte Dateien).
  const sub = $derived(ui.sub.projekt ?? "uebersicht");
  const sec = $derived(section("projekt", sub));
  $effect(() => { void ui.project?.root; void sub; void bau.last?.at; if (ui.project) void loadProjekt(); });
  $effect(() => { void ui.project?.root; if (ui.project && sub === "ausgabe") void loadTurbo(); });
</script>

<div class="ps" data-testid="projekt-einstellungen" data-projekt={sub}>
  <div class="top"><h2 data-projekt-titel>{t(sec.title)}</h2></div>
  {#if !ui.project}
    <p class="dim" data-projekt="leer">{t("projekt-ohne-projekt")}</p>
  {:else if sub === "einstellungen"}<Einstellungen />
  {:else if sub === "ausgabe"}<Ausgabe />
  {:else if sub === "export"}<Export />
  {:else}<Uebersicht />{/if}
</div>

<style>
  .ps { display: flex; flex-direction: column; min-height: 0; flex: 1; overflow: auto; padding: 14px 18px; gap: 12px; }
  .top { display: flex; align-items: center; gap: 10px; } .top h2 { margin: 0; font-size: 15px; } .dim { color: var(--dim); }
</style>
