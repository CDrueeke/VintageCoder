// SPDX-License-Identifier: GPL-3.0-or-later
// Zeilen (ab 1) mit Fehler oder Warnung für das Zeichen links der Zeilennummer (DESIGN 6.2). Eigene Datei, damit `lsp.svelte.ts` sie ohne Importkreis über `cm.ts` setzen kann.
import { StateEffect } from "@codemirror/state";

export const setDiagLines = StateEffect.define<[number, "error" | "warning"][]>();
