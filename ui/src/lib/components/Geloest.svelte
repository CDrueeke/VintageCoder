<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  // „Gelöst-Kasten“ (DESIGN.md §11): an der Stelle eines Editors, der in seinem eigenen Fenster steht (dev#116). Beim Disk-Editor ist er Ablageziel:
  // Dateien aus dem Projektbaum kommen auf die Diskette im Disk-Fenster
  import Icon from "./Icon.svelte";
  import type { AnsichtArt, EditorArt } from "../api";
  import { kurzText } from "../debug.svelte";
  import { aufDiskFenster, fensterName, fensterZeigen, zurueckholen } from "../fenster-haupt.svelte";
  import { dropTarget } from "../dnd.svelte";
  import { findNode } from "../editor.svelte";
  import { ui } from "../state.svelte";
  import { t } from "../i18n.svelte";
  let { art }: { art: EditorArt | AnsichtArt | "debugger" } = $props();
  let ueber = $state(false);
  const ziel = () => ({
    accept: (p: { kind: string; id: string }) => art === "disk" && p.kind === "tree" && !!ui.project && findNode(ui.project.tree, p.id)?.kind === "file",
    enter: () => { ueber = true; }, leave: () => { ueber = false; },
    drop: (p: { id: string }) => { ueber = false; void aufDiskFenster(p.id); },
  });
</script>

<div class="geloest" class:zieh={ueber} data-testid="geloest" data-art={art} use:dropTarget={ziel}>
  <Icon name="popout" size={28} />
  <h2>{t("fenster-geloest-titel", { name: fensterName(art) })}</h2>
  <p>{t(art === "debugger" ? "fenster-geloest-text-debug" : art === "hex" || art === "speicher" || art === "register" ? `fenster-geloest-text-${art}` : "fenster-geloest-text")}</p>
  {#if art === "debugger"}<p class="status" data-geloest="status">{kurzText() ?? t("fenster-geloest-debug-keine")}</p>{/if}
  {#if art === "disk"}<p data-geloest="ablegen">{t("fenster-geloest-disk")}</p>{/if}
  <div class="reihe">
    <button type="button" class="btn pri" data-geloest="zeigen" onclick={() => void fensterZeigen(art)}>{t("fenster-geloest-zeigen")}</button>
    <button type="button" class="btn" data-geloest="zurueck" onclick={() => void zurueckholen(art)}>{t("cmd-fenster_einfuegen")}</button>
  </div>
</div>

<style>
  .geloest { flex: 1; min-height: 0; overflow: auto; display: flex; flex-direction: column; align-items: center; justify-content: safe center; gap: var(--s-2); color: var(--dim); text-align: center; padding: var(--s-4); }
  .zieh { outline: 2px dashed var(--accent); outline-offset: -4px; }
  h2 { color: var(--text); font-size: var(--fs-5); }
  p { max-width: 420px; }
  .status { color: var(--text); font-family: var(--mono); }
  .reihe { display: flex; gap: var(--s-2); flex-wrap: wrap; justify-content: center; }
</style>
