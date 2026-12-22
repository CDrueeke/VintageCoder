// SPDX-License-Identifier: GPL-3.0-or-later
// Kleines Menü an einer Stelle. Eigenes Modul, damit das schlanke Zusatzfenster (dev#116) es ohne CodeMirror laden kann.
import type { EditorView } from "@codemirror/view";
import { platziere } from "./popuppos";

export interface MenuItem { label: string; run: () => void; disabled?: boolean }
/** Kleines Menü an einer Stelle (Pfeiltasten, Enter, Esc, Klick daneben schließt; der Fokus kehrt in den Editor zurück) */
export function popupMenu(view: EditorView | null, x: number, y: number, label: string, entries: MenuItem[]): void {
  const menu = document.createElement("div"); menu.className = "vc-fixmenu"; menu.setAttribute("role", "menu"); menu.setAttribute("aria-label", label);
  const close = () => { menu.remove(); document.removeEventListener("pointerdown", away, true); view?.focus(); };
  const away = (e: Event) => { if (!menu.contains(e.target as Node)) close(); };
  const items: HTMLButtonElement[] = [];
  for (const en of entries) {
    const b = document.createElement("button"); b.type = "button"; b.setAttribute("role", "menuitem"); b.textContent = en.label; b.disabled = !!en.disabled;
    b.onclick = () => { close(); en.run(); };
    b.onkeydown = (e) => {
      const live = items.filter((i) => !i.disabled); const i = live.indexOf(b);
      if (e.key === "ArrowDown") { e.preventDefault(); live[(i + 1) % live.length]?.focus(); } else if (e.key === "ArrowUp") { e.preventDefault(); live[(i - 1 + live.length) % live.length]?.focus(); }
      else if (e.key === "Escape") { e.preventDefault(); close(); }
    };
    items.push(b); menu.appendChild(b);
  }
  document.body.appendChild(menu); platziere(menu, x, y);   // erst im Dokument messbar: echte Größe, Zoomfaktor (#48)
  document.addEventListener("pointerdown", away, true); items.find((i) => !i.disabled)?.focus();
}
