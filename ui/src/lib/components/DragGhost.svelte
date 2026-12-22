<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { dnd } from "../dnd.svelte";
  import { platz } from "../popuppos";
  // Kleine Marke am Zeiger, solange etwas im Fenster gezogen wird (Reiter, Datei, Schritt)
</script>

{#if dnd.active && dnd.label}<div class="ghost" aria-hidden="true" use:platz={{ x: dnd.x + 14, y: dnd.y + 14 }}>{dnd.label}</div>{/if}

<style>
  .ghost { position: fixed; z-index: 9999; pointer-events: none; padding: var(--s-1) var(--s-2); border-radius: var(--r-ctl); background: var(--card); color: var(--text); border: 1px solid var(--accent); font-size: var(--fs-2); box-shadow: var(--schatten-pop); max-width: 240px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  :global(body.vc-dragging) { user-select: none; -webkit-user-select: none; cursor: grabbing; }
  :global(body.vc-dragging *) { cursor: grabbing !important; }
</style>
