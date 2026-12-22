// SPDX-License-Identifier: GPL-3.0-or-later
// Frei wählbare Syntaxfarben (dev#115). Gespeichert in der Einstellungsdatei (`syntax_colors`: Schema → Rolle → #rrggbb, nur Geänderte), angewendet als Überschreiben der CSS-Variablen
// `--tok-<Rolle>` am Wurzelelement. Hoher Kontrast bleibt fest (es wird nichts überschrieben). Alles, was die Variablen liest (Editor, Markdown, Debugger, Gliederung), folgt von selbst.
import { call } from "./api";
import { designMelden, resolvedTheme, themeHaken, ui } from "./state.svelte";
import { einzeln } from "./settings.svelte";
import { hexNorm } from "./kontrast";

export type Schema = "dark" | "light";
export const ROLLEN = ["comment", "string", "number", "directive", "keyword", "mnemonic", "label", "register", "symbol", "todo", "fixme"] as const;
export type Rolle = (typeof ROLLEN)[number];
/** Vorgabewerte: gleich denen in `app.css` und DESIGN.md 6.2 (ein Test vergleicht) */
export const VORGABE: Record<Schema, Record<Rolle, string>> = {
  dark: { comment: "#7d8590", string: "#a5d6a7", number: "#ffb86c", directive: "#f78fb3", keyword: "#f78fb3", mnemonic: "#b3a8ff", label: "#7cc4ff", register: "#7cc4ff", symbol: "#e9ebef", todo: "#5eead4", fixme: "#ff9e7a" },
  light: { comment: "#6b7280", string: "#1f7a3a", number: "#b45309", directive: "#b0286a", keyword: "#b0286a", mnemonic: "#4636c4", label: "#0b6bb5", register: "#0b6bb5", symbol: "#16181d", todo: "#0f766e", fixme: "#b4361b" },
};
/** Grund des Editors je Schema (`--codebg`): gegen ihn wird der Kontrast gerechnet */
export const GRUND: Record<Schema, string> = { dark: "#12141a", light: "#ffffff" };

export type Farben = Record<Schema, Partial<Record<Rolle, string>>>;
export const sf = $state({ farben: { dark: {}, light: {} } as Farben, schema: "dark" as Schema | "contrast" });

/** Gültige Farben aus einer Antwort des Kerns (Unbrauchbares entfällt) */
export function farbenLesen(v: unknown): Farben {
  const out: Farben = { dark: {}, light: {} };
  if (!v || typeof v !== "object") return out;
  for (const s of ["dark", "light"] as const) {
    const m = (v as Record<string, unknown>)[s]; if (!m || typeof m !== "object") continue;
    for (const r of ROLLEN) { const h = hexNorm(String((m as Record<string, unknown>)[r] ?? "")); if (h) out[s][r] = h; }
  }
  return out;
}
export const wert = (s: Schema, r: Rolle): string => sf.farben[s][r] ?? VORGABE[s][r];
export const geaendert = (s: Schema, r: Rolle): boolean => !!sf.farben[s][r] && sf.farben[s][r] !== VORGABE[s][r];

/** Welches Schema gilt gerade für die Anzeige? `null` bei Hohem Kontrast (fest) */
const aktiv = (): Schema | null => (ui.theme === "contrast" ? null : resolvedTheme());
/** Variablen am Wurzelelement setzen oder entfernen */
export function anwenden(): void {
  if (typeof document === "undefined") return;
  const r = document.documentElement.style; const s = aktiv();
  for (const k of ROLLEN) { if (s && geaendert(s, k)) r.setProperty(`--tok-${k}`, sf.farben[s][k]!); else r.removeProperty(`--tok-${k}`); }
  // „Zahl“ färbt auch Hex- und Binärzahlen (sie lesen --tok-number)
}
/** Vorschau einer Farbe ohne zu speichern (Farbwahl); `null` nimmt sie zurück */
export function vorschau(r: Rolle, hex: string | null, s: Schema): void {
  if (aktiv() !== s) return; const st = document.documentElement.style;
  if (hex && hexNorm(hex)) st.setProperty(`--tok-${r}`, hexNorm(hex)!); else anwenden();
}

let hakt = false;
/** Einmal beim Start: auf Schemawechsel (auch „System“ per Betriebssystem) hören */
export function startFarben(): void {
  if (hakt) return; hakt = true;
  themeHaken.push(anwenden);
  if (typeof matchMedia !== "undefined") matchMedia("(prefers-color-scheme: light)").addEventListener?.("change", () => anwenden());
}
/** Aus der Einstellungsdatei laden (Hauptfenster) */
export async function farbenLaden(): Promise<void> {
  startFarben();
  try { const r = await call("settings_get"); sf.farben = farbenLesen((r.settings as { syntax_colors?: unknown }).syntax_colors); } catch { /* ohne Kern bleiben die Vorgaben */ }
  anwenden();
}
/** Von außen gesetzt (Zusatzfenster: `design.farben`) */
export function farbenSetzen(v: unknown): void { startFarben(); sf.farben = farbenLesen(v); anwenden(); }

/** Speichern (nur Geänderte) und allen Fenstern melden */
async function sichern(): Promise<void> {
  const o: Record<string, Record<string, string>> = {};
  for (const s of ["dark", "light"] as const) { const m: Record<string, string> = {}; for (const r of ROLLEN) if (geaendert(s, r)) m[r] = sf.farben[s][r]!; if (Object.keys(m).length) o[s] = m; }
  await einzeln((c) => { if (Object.keys(o).length) c.syntax_colors = o; else delete c.syntax_colors; });
  anwenden(); designMelden();
}
/** Eine Rolle setzen (`null` = Vorgabe) */
export async function farbeSetzen(s: Schema, r: Rolle, hex: string | null): Promise<void> {
  const h = hex ? hexNorm(hex) : null; const neu = { ...sf.farben[s] };
  if (h && h !== VORGABE[s][r]) neu[r] = h; else delete neu[r];
  sf.farben = { ...sf.farben, [s]: neu }; await sichern();
}
/** Ein Schema ganz zurücksetzen */
export async function schemaZuruecksetzen(s: Schema): Promise<void> { sf.farben = { ...sf.farben, [s]: {} }; await sichern(); }
/** Alles zurücksetzen */
export async function alleZuruecksetzen(): Promise<void> { sf.farben = { dark: {}, light: {} }; await sichern(); }
