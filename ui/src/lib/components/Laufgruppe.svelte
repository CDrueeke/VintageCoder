<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  // Lauf-Gruppe der Kopfzeile (DESIGN.md 11.28): Build · Starten (Beenden) · Debuggen (Beenden). Symbol, Text und Kürzel; was weicht, bestimmt `data-lauf` am Kopf (App.svelte, Stufen L0–L4).
  // Gesperrte Knöpfe sind `aria-disabled` (fokussierbar): der Grund steht im Tooltip und kommt bei Klick als Meldung.
  import Icon from "./Icon.svelte";
  import Kbd from "./Kbd.svelte";
  import Menu from "./Menu.svelte";
  import Tooltip from "./Tooltip.svelte";
  import { t } from "../i18n.svelte";
  import { ui, toast } from "../state.svelte";
  import { bau, buildRun, runStop } from "../bau.svelte";
  import { aktiv, dbg, debugEnde, debugGrund, debugStarten } from "../debug.svelte";
  import { kuerzelTeile, laufZustand, type LaufGrund } from "../lauf";

  const taste = (id: string): string => ui.commands.find((c) => c.id === id)?.keysDisplay ?? "";
  const z = $derived(laufZustand({ baut: bau.running, startet: bau.starting || dbg.starting, laeuft: bau.started, sitzung: aktiv(), debugGrund: debugGrund() }));
  const grundText = (g: LaufGrund | null): string | null => g === null ? null : g === "building" ? t("err-bau-laeuft") : g === "starting" ? t("bar-grund-startet") : g === "running" ? t("bar-grund-laeuft") : g === "session" ? t("bar-grund-sitzung") : debugGrund();

  /** Beschreibung eines Knopfes: Name, Kürzel, Sperre und Grund */
  interface Knopf { name: string; text: string; icon: string; kuerzel: string; gesperrt: LaufGrund | null; art: "" | "pri" | "stopp" | "on"; lauf: () => void }
  const bauen = $derived<Knopf>({ name: t("bar-bauen"), text: z.bauen.baut ? t("bar-baut-kurz") : t("bar-bauen"), icon: z.bauen.baut ? "spin" : "build", kuerzel: z.bauen.baut ? "" : taste("bauen"), gesperrt: z.bauen.gesperrt, art: z.bauen.baut ? "on" : "", lauf: () => void buildRun() });
  const starten = $derived<Knopf>(z.starten.beenden
    ? { name: t("bar-stopp"), text: t("bar-stopp"), icon: "stop", kuerzel: taste("starten_ende"), gesperrt: null, art: "stopp", lauf: () => void runStop() }
    : { name: t("bar-starten"), text: t("bar-starten"), icon: "play", kuerzel: taste("starten"), gesperrt: z.starten.gesperrt, art: "pri", lauf: () => void buildRun({ then: "run" }) });
  const debuggen = $derived<Knopf>(z.debuggen.beenden
    ? { name: t("bar-stopp"), text: t("bar-stopp"), icon: "stop", kuerzel: taste("starten_ende"), gesperrt: null, art: "stopp", lauf: () => void debugEnde() }
    : { name: t("bar-debuggen"), text: t("bar-debuggen"), icon: "bug", kuerzel: taste("debuggen"), gesperrt: z.debuggen.gesperrt, art: "", lauf: () => void debugStarten() });
  /** Der Knopf der letzten Stufe (L4): zeigt, was jetzt zu tun ist: Debug-Sitzung beenden, Build läuft, sonst Starten oder Beenden des Programms */
  const haupt = $derived<Knopf>(z.debuggen.beenden ? debuggen : z.bauen.baut ? bauen : starten);
  const knoepfe = $derived({ build: bauen, run: starten, debug: debuggen });

  const tip = (k: Knopf): string => { const g = grundText(k.gesperrt); const n = k.kuerzel ? `${k.name} (${k.kuerzel})` : k.name; return g ? `${k.name}: ${g}` : n; };
  function klick(k: Knopf): void { const g = grundText(k.gesperrt); if (g) toast(g, true); else k.lauf(); }
  const menueItems = $derived((["build", "run", "debug"] as const).map((id) => { const k = knoepfe[id]; return { id, label: k.kuerzel ? `${k.name} (${k.kuerzel})` : k.name, disabled: k.gesperrt !== null, grund: grundText(k.gesperrt) ?? undefined }; }));
</script>

{#snippet knopf(id: "build" | "run" | "debug" | "main", k: Knopf)}
  <span class="lz lz-{id}">
    <Tooltip text={tip(k)}>
      <button type="button" class="lb {k.art}" class:aus={k.gesperrt !== null && k.art !== "on"} aria-disabled={k.gesperrt !== null ? "true" : undefined} aria-label={k.kuerzel ? `${k.text} (${k.kuerzel})` : k.text} data-lauf-knopf={id} onclick={() => klick(k)}>
        <span class="ls" class:dreht={k.icon === "spin"}><Icon name={k.icon} size={id === "run" ? 18 : 17} /></span><span class="lt">{k.text}</span>{#if k.kuerzel}<span class="lk"><Kbd parts={kuerzelTeile(k.kuerzel)} /></span>{/if}
      </button>
    </Tooltip>
  </span>
{/snippet}

<span class="lauf" class:sitzung={aktiv()} role="group" aria-label={t("bar-lauf-label")} data-lauf-gruppe>
  {@render knopf("build", bauen)}
  {@render knopf("run", starten)}
  {@render knopf("debug", debuggen)}
  {@render knopf("main", haupt)}
  <span class="lz lz-menue"><Menu plain klasse="lb menue" align="right" label={t("bar-lauf-menue")} items={menueItems} onselect={(id) => klick(knoepfe[id as "build" | "run" | "debug"])}>{#snippet button()}<Icon name="chevd" size={12} />{/snippet}</Menu></span>
</span>
