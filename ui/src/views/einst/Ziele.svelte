<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
  import Segment from "../../lib/components/Segment.svelte";
  import Auswahl from "../../lib/components/Auswahl.svelte";
  import { cfg, emuSuchen, emuTesten, fujisan, fujisanEmu, fujisanSetzen, fujisanSuchen, kurz, maschineTesten, pruefen, zielOp, zl } from "../../lib/settings.svelte";
  import EmuInstall from "../../lib/components/EmuInstall.svelte";
  import ArgsEditor from "../../lib/components/ArgsEditor.svelte";
  import Switch from "../../lib/components/Switch.svelte";
  import M65ZusammenDialog from "../../lib/components/M65ZusammenDialog.svelte";
  import { t } from "../../lib/i18n.svelte";
  // Zielsysteme und Hardware (E12.2): links die Systeme des Entwurfs, rechts Startziel, Emulatoren und echte Maschinen des gewählten Systems. Alles ist ein Entwurf; „Speichern“ steht unten auf der Seite.
  type Emu = Record<string, any>; type Mach = Record<string, any>; type Ziel = { system: string; emulators: Emu[]; start_on?: string }; // eslint-disable-line @typescript-eslint/no-explicit-any
  const d = $derived(cfg.draft);
  const ziele = $derived((d?.targets ?? []) as Ziel[]);
  const maschinen = $derived((d?.machines ?? []) as Mach[]);
  const ziel = $derived(ziele.find((x) => x.system === zl.sel));
  const info = $derived(zl.info.find((x) => x.id === zl.sel));
  const nameVon = (id: string) => zl.info.find((x) => x.id === id)?.name ?? id;
  const frei = $derived(zl.info.filter((x) => !ziele.some((z) => z.system === x.id)));
  const eigene = $derived(maschinen.filter((m) => (m.target || (m.kind === "mega65" ? "mega65" : "c64")) === zl.sel));
  // alte getrennte MEGA65-Einträge (einer fest auf USB, einer fest auf Ethernet) lassen sich zusammenführen (dev#105); ob es dasselbe Gerät ist, entscheidet der Anwender
  const festUsb = $derived(eigene.filter((m) => m.kind === "mega65" && m.link !== "auto" && m.link !== "eth"));
  const festEth = $derived(eigene.filter((m) => m.kind === "mega65" && m.link === "eth"));
  let zusammen = $state(false);
  // abweichende Verbindungen je Aktion (ältere Einstellung): diese Oberfläche setzt nur eine Verbindung je Maschine, also nie still überstimmen lassen
  const EIGEN = ["link_start", "link_copy", "link_debug"];
  // Verbindung testen: bei „Automatisch“ jeden eingerichteten Weg nacheinander
  async function hwTesten(m: Mach) {
    if (m.kind !== "mega65") return maschineTesten(m);
    if (m.link !== "auto") return maschineTesten(m, m.link || "usb");
    const wege = [...(m.device || !m.eth_on ? ["usb"] : []), ...(m.eth_on ? ["eth"] : [])]; const k = "hw:" + String(m.id); const texte: string[] = []; let ok = true;
    for (const w of wege) { await maschineTesten(m, w); const p = zl.proben[k]; texte.push((w === "eth" ? t("ziele-ethernet") : t("ziele-usb")) + ": " + (p?.text ?? "")); ok = ok && !!p?.ok; }
    zl.proben[k] = { ok, text: texte.join(" · ") };
  }
  const hatEigene = (m: Mach) => EIGEN.some((k) => m[k]);
  const ohneEigene = (m: Mach) => { for (const k of EIGEN) delete m[k]; };
  let neueArt = $state(""); let neueHw = $state(""); let neuesSystem = $state("");
  const hat = (k: string) => /atari800|xemu|mega65/.test(k);
  const status = (e: Emu) => zl.anwesend[e.id];
</script>

<div class="zl" data-es="ziele">
  <aside class="liste" aria-label={t("ziele-systeme")}>
    <h3>{t("ziele-systeme")}</h3>
    <ul role="list">{#each ziele as z (z.system)}<li class="sys" class:on={z.system === zl.sel}><button type="button" class="nm" aria-current={z.system === zl.sel ? "true" : undefined} data-zl="system" data-s={z.system} onclick={() => (zl.sel = z.system)}>{nameVon(z.system)}</button></li>{/each}</ul>
    {#if frei.length}<div class="row"><span class="wahl"><Auswahl value={neuesSystem} label={t("ziele-system-hinzu")} data={{ "data-zl": "neues-system" }} onchange={(v) => (neuesSystem = String(v))} optionen={[{ id: "", label: t("ziele-system-hinzu") }, ...frei.map((x) => ({ id: x.id, label: x.name }))]} /></span><button type="button" class="btn sm" data-zl="system-hinzu" disabled={!neuesSystem} onclick={() => { void zielOp({ kind: "add_target", system: neuesSystem }); neuesSystem = ""; }}>{t("ziele-hinzu")}</button></div>{/if}
  </aside>

  <div class="inhalt">
    {#if !ziel}<p class="dim">{t("ziele-kein-system")}</p>
    {:else}
      <div class="kopf"><h2>{nameVon(ziel.system)}</h2><span class="dim small">{info?.group} · {info?.cpu}</span><button type="button" class="btn sm" data-zl="system-weg" onclick={() => void zielOp({ kind: "remove_target", system: ziel.system })}>{t("ziele-system-weg")}</button></div>
      <div class="card"><h3>{t("ziele-startziel")}</h3>
        <Segment spalte label={t("ziele-startziel")} value={ziel.start_on ?? ""} onselect={(id) => { ziel.start_on = id; }} items={[{ id: "", label: t("ziele-start-emulator"), data: { "data-zl": "start-emu" } }, ...eigene.map((m) => ({ id: m.id, label: m.name || m.id, data: { "data-zl": "start-maschine" } }))]} />
        <p class="small dim">{t("ziele-start-hinweis")}</p></div>

      <h3>{t("ziele-emulatoren")}</h3>
      {#each ziel.emulators as e (e.id)}
        <div class="card" data-zl="emu" data-id={e.id}>
          <div class="row"><input class="inp nm" aria-label={t("ziele-name")} bind:value={e.name} /><span class="wahl art"><Auswahl value={e.kind} label={t("ziele-art")} data={{ "data-zl": "art" }} onchange={(v) => { e.kind = String(v); void pruefen(e); }} optionen={(info?.kinds ?? []).map((k) => ({ id: k.id, label: k.label }))} /></span>
            <Segment small label={t("ziele-standard")} value={e.standard ? e.id : ""} onselect={() => void zielOp({ kind: "set_standard", system: ziel.system, id: e.id })} items={[{ id: e.id, label: t("ziele-standard"), data: { "data-zl": "standard" } }]} /></div>
          <label class="small dim">{t("ziele-pfad")}<span class="row"><input class="inp" data-zl="pfad" placeholder={t("ziele-pfad-auto")} bind:value={e.path} onchange={() => void pruefen(e)} /><button type="button" class="btn sm" data-zl="suchen" onclick={() => void emuSuchen(e)}>{t("ziele-suchen")}</button><button type="button" class="btn sm" data-zl="testen" disabled={zl.proben[e.id]?.busy} onclick={() => void emuTesten(e)}>{t("ziele-testen")}</button></span></label>
          {#if status(e)}{@const st = status(e)!}<p class="small" class:ok={st.found} class:warn={!st.found} data-zl="anwesend" role="status">{st.found ? "✓ " : "✗ "}{st.auto ? t("ziele-gefunden-auto", { p: kurz(st.text) }) : st.text}</p>{/if}
          <EmuInstall kind={e.kind} onfertig={() => void pruefen(e)} />
          {#if hat(e.kind)}<label class="small dim">{t("ziele-rom")}<input class="inp" data-zl="rom" bind:value={e.rom} /></label>{/if}
          <ArgsEditor kind={e.kind} owner={e} ziel={ziel.system} titel={t("ziele-args-titel")} />
          {#if zl.proben[e.id]}<p class="small" class:ok={zl.proben[e.id]!.ok} class:warn={!zl.proben[e.id]!.ok} data-zl="probe" role="status">{zl.proben[e.id]!.text}</p>{/if}
          <div class="row"><button type="button" class="btn sm" data-zl="emu-weg" onclick={() => void zielOp({ kind: "remove_emulator", system: ziel.system, id: e.id })}>{t("ziele-entfernen")}</button></div>
        </div>
      {:else}<p class="small dim">{t("ziele-keine-emulatoren")}</p>{/each}
      <div class="row"><span class="wahl art"><Auswahl value={neueArt} label={t("ziele-art")} data={{ "data-zl": "neue-art" }} onchange={(v) => (neueArt = String(v))} optionen={[{ id: "", label: t("ziele-emu-hinzu") }, ...(info?.kinds ?? []).map((k) => ({ id: k.id, label: k.label }))]} /></span><button type="button" class="btn sm" data-zl="emu-hinzu" disabled={!neueArt} onclick={() => { void zielOp({ kind: "add_emulator", system: ziel.system, ekind: neueArt }); neueArt = ""; }}>{t("ziele-hinzu")}</button></div>

      {#if info?.fujisan}
        <div class="card" data-zl="fujisan">
          <div class="row"><strong>Fujisan</strong><span class="dim small">{t("ziele-fujisan-zweck")}</span></div>
          <label class="small dim">{t("ziele-pfad")}<span class="row"><input class="inp" data-zl="fujisan-pfad" placeholder={t("ziele-pfad-auto")} value={fujisan().path} onchange={(e) => { fujisanSetzen("path", e.currentTarget.value); void pruefen(fujisanEmu()); }} /><button type="button" class="btn sm" data-zl="fujisan-suchen" onclick={() => void fujisanSuchen()}>{t("ziele-suchen")}</button><button type="button" class="btn sm" data-zl="fujisan-testen" disabled={zl.proben["fujisan"]?.busy} onclick={() => void emuTesten(fujisanEmu())}>{t("ziele-testen")}</button></span></label>
          {#if zl.anwesend["fujisan"]}{@const st = zl.anwesend["fujisan"]!}<p class="small" class:ok={st.found} class:warn={!st.found} data-zl="fujisan-anwesend" role="status">{st.found ? "✓ " : "✗ "}{st.auto && st.found ? t("ziele-gefunden-auto", { p: kurz(st.text) }) : st.text}</p>{/if}
          <EmuInstall kind="fujisan" onfertig={() => void pruefen(fujisanEmu())} />
          <label class="small dim">{t("ziele-fujisan-debugger")}<Auswahl value={fujisan().debug_for_atari} label={t("ziele-fujisan-debugger")} data={{ "data-zl": "fujisan-debugger" }} onchange={(v) => fujisanSetzen("debug_for_atari", String(v))} optionen={[{ id: "", label: t("ziele-fujisan-auto") }, { id: "fujisan", label: "Fujisan" }, { id: "atari800", label: "atari800" }]} /></label>
          {#if zl.proben["fujisan"]}<p class="small" class:ok={zl.proben["fujisan"]!.ok} class:warn={!zl.proben["fujisan"]!.ok} data-zl="fujisan-probe" role="status">{zl.proben["fujisan"]!.text}</p>{/if}
        </div>
      {/if}

      {#if info?.hardware.length}
        <h3>{t("ziele-hardware")}</h3>
        {#each eigene as m (m.id)}
          <div class="card" data-zl="maschine" data-id={m.id}>
            <div class="row"><input class="inp nm" aria-label={t("ziele-name")} bind:value={m.name} /><span class="dim small">{info.hardware.find((h) => h.id === m.kind)?.label ?? m.kind}</span>{#if m.kind === "mega65"}<span class="small warn exp" data-zl="experimentell">{t("ziele-experimentell")}</span>{/if}</div>
            {#if m.kind === "mega65"}<p class="small dim" data-zl="experimentell-hinweis">{t("ziele-experimentell-hinweis")}</p>{/if}
            {#if m.kind === "ultimate64"}
              <label class="small dim">{t("ziele-host")}<input class="inp" data-zl="host" placeholder="192.168.1.50" bind:value={m.host} /></label>
              <label class="small dim">{t("ziele-passwort")}<span class="row"><input class="inp" data-zl="passwort" type={zl.zeigen[m.id] ? "text" : "password"} bind:value={m.password} autocomplete="off" /><button type="button" class="btn sm" aria-pressed={!!zl.zeigen[m.id]} data-zl="pw-zeigen" onclick={() => (zl.zeigen[m.id] = !zl.zeigen[m.id])}>{zl.zeigen[m.id] ? t("ziele-pw-verbergen") : t("ziele-pw-zeigen")}</button></span></label>
              <Switch bind:checked={m.reset_before} label={t("ziele-reset-vor")} />
            {:else}
              <label class="small dim">{t("ziele-verbindung")}<Auswahl value={m.link ?? "auto"} label={t("ziele-verbindung")} data={{ "data-zl": "verbindung" }} onchange={(v) => { m.link = String(v); ohneEigene(m); }} optionen={[{ id: "auto", label: t("ziele-auto") }, { id: "", label: t("ziele-usb") }, { id: "eth", label: t("ziele-ethernet") }]} /></label>
              {#if m.link === "auto"}<p class="small dim" data-zl="auto-info">{t("ziele-auto-info")}</p><Switch checked={!!m.eth_on} onchange={(an) => { m.eth_on = an; }} label={t("ziele-eth-nutzen")} />{:else if m.link !== "eth"}<p class="small dim" data-zl="usb-kann">{t("ziele-usb-kann")}</p>{/if}
              {#if hatEigene(m)}<p class="small warn" data-zl="link-eigen">{t("ziele-link-eigen")} <button type="button" class="btn sm" data-zl="link-eigen-weg" onclick={() => ohneEigene(m)}>{t("ziele-link-eigen-weg")}</button></p>{/if}
              {#if m.kind === "mega65" && m.link !== "eth"}<p class="small warn" data-zl="jtag">{t("ziele-usb-jtag")}</p>{/if}
              <label class="small dim">{t("ziele-geraet")}<span class="row"><input class="inp" data-zl="geraet" list="ports" bind:value={m.device} /><datalist id="ports">{#each zl.ports as p (p)}<option value={p}></option>{/each}</datalist></span></label>
              <label class="small dim">{t("ziele-baud")}<input class="inp" bind:value={m.baud} placeholder="2000000" /></label>
              {#if m.link === "eth" || (m.link === "auto" && m.eth_on)}{#if m.link === "eth"}<p class="small dim" data-zl="eth-debug-usb">{t("ziele-eth-debug-usb")}</p>{/if}
                <p class="small warn" data-zl="eth-hinweis">{t("ziele-eth-ungeprueft")}</p>
                <label class="small dim">{t("ziele-schnittstelle")}<input class="inp" bind:value={m.eth_iface} placeholder="en0" /></label>{/if}
            {/if}
            <Switch bind:checked={m.run_after} label={t("ziele-run-nach")} />
            {#if m.kind === "mega65"}<label class="small dim">{t("ziele-sd-ordner")}<input class="inp" data-zl="sd-ordner" bind:value={m.sd_dir} /></label>
              <p class="small dim" data-zl="sd-ordner-hinweis">{t("ziele-sd-ordner-hinweis")}</p>
              <Switch checked={!!m.sd_overwrite} onchange={(an) => { m.sd_overwrite = an; }} label={t("ziele-sd-ohne-frage")} />
              <p class="small dim" class:warn={m.sd_overwrite} data-zl="sd-verlust">{t("ziele-sd-ohne-frage-hinweis")}</p>{/if}
            {#if zl.proben["hw:" + m.id]}<p class="small" class:ok={zl.proben["hw:" + m.id]!.ok} class:warn={!zl.proben["hw:" + m.id]!.ok} data-zl="hw-probe" role="status">{zl.proben["hw:" + m.id]!.text}</p>{/if}
            <div class="row"><button type="button" class="btn sm" data-zl="hw-testen" disabled={zl.proben["hw:" + m.id]?.busy} onclick={() => void hwTesten(m)}>{t("ziele-verbindung-testen")}</button><button type="button" class="btn sm" data-zl="maschine-weg" onclick={() => void zielOp({ kind: "remove_machine", id: m.id })}>{t("ziele-entfernen")}</button></div>
          </div>
        {/each}
        {#if festUsb.length && festEth.length}
          <div class="card" data-zl="zusammen"><p class="small dim">{t("ziele-zf-angebot")}</p><div class="row"><button type="button" class="btn sm" data-zl="zusammen-knopf" onclick={() => (zusammen = true)}>{t("ziele-zf-knopf")}</button></div></div>
          {#if zusammen}<M65ZusammenDialog usb={festUsb} eth={festEth} onzu={() => (zusammen = false)} />{/if}
        {/if}
        <div class="row">{#each info.hardware as h (h.id)}<button type="button" class="btn sm" data-zl="hw-hinzu" data-h={h.id} onclick={() => void zielOp({ kind: "add_machine", system: ziel.system, mkind: h.id })}>{t("ziele-hw-hinzu", { name: h.label })}</button>{/each}</div>
      {/if}
    {/if}
  </div>
</div>

<style>
  .zl { display: grid; grid-template-columns: 200px minmax(0, 1fr); gap: var(--s-3); } @media (max-width: 900px) { .zl { grid-template-columns: 1fr; } }
  h2 { margin: 0; font-size: var(--fs-4); } h3 { margin: 4px 0 4px; font-size: var(--fs-1); letter-spacing: 0.07em; text-transform: uppercase; color: var(--dim); }
  .liste ul { list-style: none; margin: 0 0 8px; padding: 0; display: flex; flex-direction: column; gap: var(--s-1); } .sys .nm { width: 100%; text-align: left; padding: var(--s-1) var(--s-2); border-radius: var(--r-ctl); color: var(--text); } .sys .nm:hover { background: var(--hover); } .sys.on .nm { background: var(--accentbg); color: var(--accent2); }
  .inhalt { display: flex; flex-direction: column; gap: var(--s-2); min-width: 0; } .kopf { display: flex; align-items: baseline; gap: var(--s-2); flex-wrap: wrap; } .kopf .btn { margin-left: auto; }
  .card { background: var(--raise); border-radius: var(--r-ctl); padding: 12px; display: flex; flex-direction: column; gap: 8px; max-width: 720px; } .card p { margin: 0; } label { display: flex; flex-direction: column; gap: 4px; }
  .row { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; } .row .inp { flex: 1; min-width: 160px; } .inp.nm { flex: 1; } .wahl { flex: 1; min-width: 160px; display: flex; } .wahl :global(.aw) { flex: 1; } .wahl.art { flex: 0 1 220px; }
  .exp { border: 1px solid currentColor; border-radius: var(--r-sm); padding: 0 var(--s-1); } .small { font-size: var(--fs-2); } .dim { color: var(--dim); } .warn { color: var(--warn); } .ok { color: var(--ok); } .inp { width: 100%; }
</style>
