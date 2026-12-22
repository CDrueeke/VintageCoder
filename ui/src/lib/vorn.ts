// SPDX-License-Identifier: GPL-3.0-or-later
// „Alle speichern“ aus einem Zusatzfenster läuft im Hauptfenster, ohne es nach vorn zu holen. Muss dort eine Frage beantwortet werden
// (Name für eine neue Datei, außerhalb geändert), kommt es vorher nach vorn, damit die Frage nicht verdeckt bleibt (dev#116).
import { call } from "./api";

export const nachVorn = async (): Promise<void> => { if (typeof document !== "undefined" && !document.hasFocus()) await call("fenster_an_haupt", { auftrag: { vorn: true } }).catch(() => {}); };
