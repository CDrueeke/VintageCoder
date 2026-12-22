// SPDX-License-Identifier: GPL-3.0-or-later
// Befehle „Als Programm aufnehmen“ und „Als Start-Programm“ (Kontextmenü des Projektbaums, Befehlspalette)
import { loadProjekt, pj, setzeProjekt } from "./projekt.svelte";
import { programmStand } from "./programme";
import { t } from "./i18n.svelte";
import { toast, ui } from "./state.svelte";

/** Nimmt die Datei als Programm in die Projektdatei auf (`start`: und setzt sie als Start-Programm). Meldet das Ergebnis oder den Grund. */
export async function alsProgramm(rel: string | null | undefined, start: boolean): Promise<void> {
  if (!rel || !ui.project) { toast(t("projekt-programm-keine-datei"), true); return; }
  if (!pj.info || pj.root !== ui.project.root) await loadProjekt();
  const stand = programmStand(rel, pj.info);
  if (stand === "keins") { toast(t("projekt-kein-programmtyp", { f: rel }), true); return; }
  if (stand === "start") { toast(t("projekt-programm-ist-start", { f: rel })); return; }
  if (stand === "weitere" && !start) { toast(t("projekt-programm-schon-da", { f: rel })); return; }
  // Aufnehmen und Start setzen in einem Schritt: ein Fehler lässt die Projektdatei unverändert
  const ok = await setzeProjekt(stand === "new" ? (start ? { programAdd: rel, main: rel } : { programAdd: rel }) : { main: rel });
  if (ok) toast(t(!start ? "projekt-programm-aufgenommen" : stand === "new" ? "projekt-programm-aufgenommen-start" : "projekt-start-gesetzt", { f: rel }));
}
