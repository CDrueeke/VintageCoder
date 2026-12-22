<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script module lang="ts">
  /** `group`: Abschnittsname (aufeinanderfolgende Einträge mit gleichem Namen bilden eine Gruppe mit Überschrift, `role="group"`); `kind`: Rolle des Eintrags, wenn sie von der des Menüs abweicht ("radio" = Auswahl mit ✓, "item" = einfacher Befehl) */
  export interface MenuItem { id: string; label: string; checked?: boolean; disabled?: boolean; /** Grund eines gesperrten Eintrags: steht als zweite Zeile im Eintrag selbst (DESIGN.md 11.10), nicht nur im Tooltip */ grund?: string; /** Zusatz eines wählbaren Eintrags: zweite Zeile in gedämpfter Schrift (Startziel: „kein Debuggen“) */ zusatz?: string; group?: string; kind?: "radio" | "item" }
</script>

<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import Tooltip from "./Tooltip.svelte";
  import { fensterRect, menueFaktoren } from "../popuppos";
  // Aufklappmenü: Knopf mit aria-haspopup, Einträge role=menuitem/menuitemradio, Pfeiltasten, Esc, Klick daneben schließt
  // `klasse`: Klasse eines `plain`-Knopfes (Startziel-Chip); `onopen`: lädt vor dem Öffnen die Einträge
  // `plain`: der Knopf ist kein Symbolknopf (`.ibtn`), sondern trägt die Gestalt des Umfelds (Hauptnavigation, Kopfzeile Variante A); `btnLabel`/`tip`: Name und Hover-Hinweis des Knopfes, wenn sie vom Namen des Menüs abweichen; `current`: aria-current am Knopf; `btnkey`: Tasten am Knopf (Pfeiltasten der Auswahlgruppe)
  let { label, items, onselect, radio = false, button, align = "left", plain = false, current = false, btnLabel, tip, btnkey, klasse, onopen }: { label: string; items: MenuItem[]; onselect: (id: string) => void; radio?: boolean; button: Snippet; align?: "left" | "right"; plain?: boolean; current?: boolean; btnLabel?: string; tip?: string; btnkey?: (e: KeyboardEvent) => void; klasse?: string; onopen?: () => unknown } = $props();
  let open = $state(false);
  const role_ = (it: MenuItem) => (it.kind ? (it.kind === "radio" ? "menuitemradio" : "menuitem") : radio ? "menuitemradio" : it.checked !== undefined ? "menuitemcheckbox" : "menuitem");
  /** Einträge zu Abschnitten bündeln: gleicher `group`-Name hintereinander = eine Gruppe; Einträge ohne Namen bilden einen eigenen Abschnitt (durch eine Linie getrennt) */
  const abschnitte = $derived.by(() => { const a: { name?: string; items: MenuItem[] }[] = []; for (const it of items) { const l = a[a.length - 1]; if (l && l.name === it.group) l.items.push(it); else a.push({ name: it.group, items: [it] }); } return a; });
  const mitAuswahl = $derived(items.some((i) => role_(i) === "menuitemradio"));
  let pos = $state({ top: 0, left: 0, right: 0, side: "left" as "left" | "right", ready: false, k: 1 });   // Menü liegt über allem (fixed) und klappt am Fensterrand um; Werte in CSS-Pixeln (`k` = Fensterpixel je CSS-Pixel unter Zoom, dev#89)
  let root: HTMLElement;
  let btn: HTMLButtonElement;
  function items_(): HTMLElement[] { return [...root.querySelectorAll<HTMLElement>('[role^="menuitem"]:not([aria-disabled="true"])')]; }
  async function toggle() {
    if (!open) await onopen?.();
    open = !open;
    if (open) {
      const { k, rs } = menueFaktoren(), r = fensterRect(btn, rs), W = window.innerWidth, H = window.innerHeight;   // r in Fensterpixeln (WebKitGTK liefert CSS-Pixel: dev#137)
      pos = { top: (r.bottom + 4) / k, left: r.left / k, right: Math.max(8, W - r.right) / k, side: align, ready: false, k };
      await tick();
      const pop = root.querySelector<HTMLElement>(".popup");   // nach dem Zeichnen messen: unten zu eng, dann über den Knopf; rechts zu eng, dann nach links
      if (pop) { const pr = fensterRect(pop, rs), h = pr.height, w = pr.width; let top = r.bottom + 4; if (top + h > H - 8) top = Math.max(8, r.top - h - 4); pos.top = top / k; if (pos.side === "left" && r.left + w > W - 8) pos.side = "right"; if (pos.side === "right" && r.right - w < 8) pos.side = "left"; }
      pos.ready = true;
      queueMicrotask(() => (items_().find((x) => x.getAttribute("aria-checked") === "true") ?? items_()[0])?.focus());
    }
  }
  function close(focusBtn = true) { open = false; if (focusBtn) btn?.focus(); }
  function key(e: KeyboardEvent) {
    const list = items_(); const i = list.indexOf(document.activeElement as HTMLElement);
    if (e.key === "ArrowDown") { e.preventDefault(); list[(i + 1) % list.length]?.focus(); }
    else if (e.key === "ArrowUp") { e.preventDefault(); list[(i - 1 + list.length) % list.length]?.focus(); }
    else if (e.key === "Escape") { e.preventDefault(); close(); }
    else if (e.key === "Tab") close(false);
  }
  function pick(it: MenuItem) { if (it.disabled) return; onselect(it.id); close(); }
  function outside(e: PointerEvent) { if (open && !root.contains(e.target as Node)) open = false; }
</script>

<svelte:window onpointerdown={outside} onresize={() => (open = false)} />
<span bind:this={root} style="position:relative;display:inline-flex">
  <Tooltip text={tip ?? label} aus={open}><button bind:this={btn} type="button" class={plain ? klasse : "ibtn"} aria-haspopup="menu" aria-expanded={open} aria-current={current ? "page" : undefined} aria-label={btnLabel ?? label} onclick={toggle} onkeydown={(e) => { if (!open) btnkey?.(e); }}>{@render button()}</button></Tooltip>
  {#if open}
    <div class="popup" role="menu" aria-label={label} tabindex="-1" style="position:fixed;top:{pos.top}px;{pos.side === 'right' ? `right:${pos.right}px` : `left:${pos.left}px`};visibility:{pos.ready ? 'visible' : 'hidden'};max-height:{(window.innerHeight - 16) / pos.k}px;overflow:auto" onkeydown={key}>
      {#each abschnitte as ab, n (n)}
        {#if n > 0}<div class="msep" role="separator"></div>{/if}
        {#snippet eintraege()}{#each ab.items as it (it.id)}
          <button type="button" role={role_(it)} class:ein={mitAuswahl && role_(it) === "menuitem"} aria-checked={role_(it) === "menuitemradio" ? !!it.checked : it.checked} aria-disabled={it.disabled ? "true" : undefined} onclick={() => pick(it)}>{#if (it.disabled && it.grund) || it.zusatz}<span class="mtext"><span>{it.label}</span><span class="mgrund">{it.disabled ? it.grund : it.zusatz}</span></span>{:else}{it.label}{/if}</button>
        {/each}{/snippet}
        {#if ab.name}<div role="group" aria-label={ab.name}><div class="mhead" aria-hidden="true">{ab.name}</div>{@render eintraege()}</div>{:else}{@render eintraege()}{/if}
      {/each}
    </div>
  {/if}
</span>
