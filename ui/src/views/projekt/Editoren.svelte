<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Kasten from "../../lib/components/Kasten.svelte";
  import Switch from "../../lib/components/Switch.svelte";
  import { pj, setzeProjekt } from "../../lib/projekt.svelte";
  import { t } from "../../lib/i18n.svelte";
  import { imRelease, toast } from "../../lib/state.svelte";
  import { sp } from "../../lib/sprite.svelte";
  import { kc } from "../../lib/kachel.svelte";
  import { kt } from "../../lib/karten.svelte";
  import { bs } from "../../lib/bildschirm.svelte";
  import { pal } from "../../lib/palette.svelte";
  import { tk } from "../../lib/tracker.svelte";
  import { dk } from "../../lib/disk.svelte";
  // Karte „Editoren“: je Editor ein Schalter. Abgewählte Editoren sind in diesem Projekt ausgeblendet (Navigation, Befehle, Kürzel, Hilfe);
  // Code, Projekt, Debug, Einstellungen und Hilfe bleiben immer. Die Wahl steht in der Projektdatei (`editors_off`). Editoren, die das Release nicht enthält, stehen nicht zur Wahl.
  const i = $derived(pj.info);
  const EDITOREN = ["sprite", "char", "tiles", "screen", "palette", "tracker", "disk", "hex", "memmap"] as const;
  const liste = $derived(EDITOREN.filter((e) => imRelease(e)));
  const aus = $derived(new Set(i?.editorsOff ?? []));
  /** Hat der Editor ein Dokument mit ungespeicherten Änderungen offen? Dann bleibt er an, bis gespeichert ist. */
  const ungespeichert = (e: string): boolean => !!({ sprite: sp.view, char: sp.view, tiles: kc.view?.dirty ? kc.view : kt.view, screen: bs.view, palette: pal.view, tracker: tk.view, disk: dk.view } as Record<string, { dirty?: boolean } | null | undefined>)[e]?.dirty;
  const schalten = (e: string, an: boolean) => {
    if (!an && ungespeichert(e)) { toast(t("projekt-editor-ungespeichert", { editor: t(`release-editor-${e}`) }), true); return; }
    void setzeProjekt({ editorsOff: EDITOREN.filter((x) => (x === e ? !an : aus.has(x))) });
  };
</script>

{#if i && liste.length}
  <Kasten seite titel={t("projekt-karte-editoren")} data={{ "data-pj-karte": "editoren" }}>
    <p class="small dim">{t("projekt-editoren-hinweis")}</p>
    <div class="liste">
      {#each liste as e (e)}
        <Switch checked={!aus.has(e)} gesteuert disabled={pj.busy} label={t(`release-editor-${e}`)} data={{ "data-pj-editor": e }} onchange={(an) => schalten(e, an)} />
      {/each}
    </div>
    <p class="small dim" data-pj="editoren-immer">{t("projekt-editoren-immer")}</p>
  </Kasten>
{/if}

<style>
  .liste { display: grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: 8px var(--s-3); }
</style>
