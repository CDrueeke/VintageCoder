// SPDX-License-Identifier: GPL-3.0-or-later
// Welches Fenster bin ich? (dev#116) Im Programm die Kennung des Tauri-Fensters, an der Prüfbrücke `?fenster=<Kennung>` (nur Entwicklung).

export const HAUPT = "main";

interface TauriFenster { __TAURI_INTERNALS__?: { metadata?: { currentWindow?: { label?: string } } } }

export function meinFenster(): string {
  if (typeof window === "undefined") return HAUPT;
  const l = (window as unknown as TauriFenster).__TAURI_INTERNALS__?.metadata?.currentWindow?.label;
  if (l) return l;
  if (import.meta.env.DEV && typeof location !== "undefined") return new URLSearchParams(location.search).get("fenster") ?? HAUPT;
  return HAUPT;
}
