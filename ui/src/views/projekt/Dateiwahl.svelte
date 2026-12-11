<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { t } from "../../lib/i18n.svelte";
  // Knopf „+ … hinzufügen …“: öffnet ein Feld mit den passenden Dateien des Projekts (eintippen oder wählen)
  let { id, label, files, onpick, disabled = false, nr = 0, hinweis }: { disabled?: boolean; hinweis?: (f: string) => string; /** unterscheidet gleiche Felder auf einer Seite */ nr?: number; id: string; label: string; files: string[]; onpick: (f: string) => Promise<boolean> } = $props();
  let offen = $state(false); let wert = $state("");
  async function los() { if (wert.trim() && (await onpick(wert.trim()))) { wert = ""; offen = false; } }
  const fokus = (el: HTMLInputElement) => el.focus();
</script>

{#if offen}
  <input class="pjin" data-pj={`${id}-feld`} list={`dw-${id}-${nr}`} aria-label={label} placeholder={t("projekt-datei-aus-projekt")} bind:value={wert} use:fokus
    onkeydown={(e) => { if (e.key === "Enter") { e.preventDefault(); void los(); } else if (e.key === "Escape") { e.stopPropagation(); offen = false; } }} />
  <datalist id={`dw-${id}-${nr}`}>{#each files as f (f)}<option value={f}>{hinweis?.(f) ?? ""}</option>{/each}</datalist>
  <button type="button" class="btn sm" data-pj={`${id}-ok`} disabled={!wert.trim()} onclick={() => void los()}>{t("projekt-hinzufuegen")}</button>
  <button type="button" class="btn sm" onclick={() => (offen = false)}>{t("projekt-abbrechen")}</button>
{:else}
  <button type="button" class="btn sm" data-pj={`${id}-hinzu`} {disabled} onclick={() => (offen = true)}>{label}</button>
{/if}

<style>.pjin { flex: 1; min-width: 160px; }</style>
