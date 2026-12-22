// SPDX-License-Identifier: GPL-3.0-or-later
//! Ereignisbus: der Kern meldet Zeitliches an die Oberfläche (`lang:changed`, `menu:cmd`, später `build:*`, `debug:*`, `fs:changed`).
//! Dieselben Ereignisse gehen bei eingeschalteter Prüfbrücke an deren Verbindungen.
use serde_json::Value;
use tauri::{AppHandle, Emitter};

/// Namen aller Ereignisse (Quelle der Wahrheit; `ui/src/lib/api.ts` führt dieselbe Liste, ein Test vergleicht)
pub const EREIGNISSE: &[&str] = &["app:oeffnen", "lang:changed", "menu:cmd", "project:changed", "lsp:diagnostics", "search:hits", "search:done", "build:started", "build:done", "run:started", "run:progress", "run:failed", "run:ersetzen", "run:stopped", "run:ended", "tests:update", "fenster:zustand", "fenster:kontext", "fenster:design", "fenster:hilfe", "fenster:einstellungen", "fenster:auftrag", "fenster:an-haupt", "fenster:dokument", "fenster:baum", "doc:umzug", "text:abfrage", "text:oeffnen", "text:paket", "text:ergebnis", "text:besitz", "text:marken", "text:zeile", "text:abgeben", "text:notfall", "text:umbenannt", "debug:stand", "debug:werte", "todo:erzeugt", "todo:error"];

pub fn emit(app: &AppHandle, name: &str, payload: Value) {
    debug_assert!(EREIGNISSE.contains(&name), "Ereignis {name} nicht in EREIGNISSE");
    #[cfg(feature = "testbridge")]
    crate::testbridge::broadcast(name, &payload);
    let _ = app.emit(name, payload);
}
