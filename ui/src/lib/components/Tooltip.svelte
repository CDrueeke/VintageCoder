<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import { onDestroy } from "svelte";
  import type { Snippet } from "svelte";
  import { platziereTip, cssFaktor } from "../popuppos";
  // Tooltip bei Maus und bei Tastaturfokus; Text hängt per aria-describedby am Inhalt (Sprachausgabe liest ihn nach dem Namen)
  let { text, children, aus = false }: { text: string; children: Snippet; aus?: boolean } = $props();   // aus: Tooltip unterdrücken (z. B. solange ein Menü am Knopf offen ist)
  let show = $state(false);
  let x = $state(0), y = $state(0);
  let wrap: HTMLElement;
  let tip = $state<HTMLElement | undefined>();
  let anchor = { top: 0, bottom: 0 };
  let timer: ReturnType<typeof setTimeout> | undefined;
  const id = `tip-${Math.random().toString(36).slice(2, 8)}`;
  let pointer: { x: number; y: number } | null = null;
  // Hohe Auslöser (z. B. der Streifen der eingeklappten Seitenleiste): der Tooltip erscheint am Mauszeiger, sonst unter dem Auslöser
  function enter(e?: Event) {
    if (aus) return;
    pointer = e instanceof PointerEvent ? { x: e.clientX, y: e.clientY } : null;
    timer = setTimeout(() => { if (!wrap) return; const r = wrap.getBoundingClientRect(); const hoch = !!pointer && r.height / cssFaktor() > 48; anchor = { top: hoch ? pointer!.y : r.top, bottom: hoch ? pointer!.y : r.bottom }; if (hoch) { x = pointer!.x + 14; y = pointer!.y + 18; } else { x = r.left; y = r.bottom + 6; } show = true; }, 350);
  }
  onDestroy(() => clearTimeout(timer));
  $effect(() => { if (aus) { clearTimeout(timer); show = false; } });
  // Position setzen: x, y und anchor sind Fensterpixel; `left/top` sind unter Zoom CSS-Pixel (platziereTip rechnet um, klappt am Rand um und hält den Tooltip im Fenster; dev#89)
  // Verborgen verliert der Text seine Lage wieder: sonst steht er außerhalb des Fensters und verbreitert die Seite (nach dem Verkleinern oder in einem Menü)
  $effect(() => { if (show && tip) platziereTip(tip, x, y, anchor.top); else tip?.removeAttribute("style"); });
  function leave() { clearTimeout(timer); show = false; }
</script>

<span bind:this={wrap} role="presentation" aria-describedby={id} style="display:inline-flex;max-width:100%" onpointerenter={enter} onpointerleave={leave} onfocusin={enter} onfocusout={leave} onkeydown={(e) => e.key === "Escape" && leave()}>
  {@render children()}
</span>
<span {id} bind:this={tip} role="tooltip" class={show ? "tip" : "sr-only"}>{text}</span>
