// SPDX-License-Identifier: GPL-3.0-or-later
// Projekt umbenennen (Name = Ordner = Projektdatei): prüfen, nachfragen, speichern, umbenennen und das Projekt am neuen Ort wieder öffnen.
import { call } from "./api";
import { bau } from "./bau.svelte";
import { runCommand } from "./commands";
import { aktiv as debugAktiv } from "./debug.svelte";
import { confirmLeave } from "./editor.svelte";
import { t } from "./i18n.svelte";
import { flushSession } from "./sitzung.svelte";
import { fail, openProject, setSub, toast } from "./state.svelte";

type Plan = { name: string; oldDir: string; newDir: string; oldFile: string; newFile: string };
export const umb = $state({ open: false, plan: null as Plan | null, pending: null as null | ((ja: boolean) => void) });
export function umbenennenAntwort(ja: boolean): void { const p = umb.pending; umb.pending = null; umb.open = false; p?.(ja); }

/** true, wenn umbenannt wurde; sonst bleibt alles, wie es war */
export async function projektUmbenennen(name: string): Promise<boolean> {
  if (bau.running || debugAktiv()) { toast(t("projekt-umbenennen-beschaeftigt"), true); return false; }
  try {
    const plan = await call("projekt_umbenennen_plan", { name });
    const ja = await new Promise<boolean>((resolve) => { Object.assign(umb, { open: true, plan, pending: resolve }); });
    if (!ja) return false;
    await runCommand("alle_speichern");
    if (!(await confirmLeave())) return false;
    await flushSession();
    const r = await call("projekt_umbenennen", { name });
    await openProject(r.path);
    setSub("projekt", "einstellungen");
    toast(t("projekt-umbenannt", { name: plan.name }));
    return true;
  } catch (e) { fail(e); return false; }
}
