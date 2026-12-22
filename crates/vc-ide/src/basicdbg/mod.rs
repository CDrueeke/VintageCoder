// SPDX-License-Identifier: GPL-3.0-or-later
//! BASIC-Debugger (Schnitt A: C64, BASIC V2, nur lesen; Haltepunkte mit Bedingung und Ignorier-Zähler): hält im ROM-Interpreter zwischen zwei Anweisungen an und liest Zeile, Aufrufkette und
//! Variablen aus dem Speicher. Messwerte und Grenzen: `docs/basic-debugger-m0.md` (VICE 3.10 unter macOS).
//!
//! * [`daten`]: je ROM eine Datendatei (`data/sys/<system>/basicdbg/`), erkannt an der Prüfsumme.
//! * [`decoder`]: Programmzeilen, Anweisungen, Stack-Einträge und Variablen aus Rohbytes.
//! * [`karte`]: welche BASIC-Zeile aus welcher Quellzeile stammt (`build/<name>.bmap.json`).
//! * [`ausdruck`]: Bedingungen an Haltepunkten in der Schreibweise von BASIC.
//! * [`sitzung`]: Haltepunkte, Schritte und das Zustandsabbild über einen [`vc_emu::Backend`].
pub mod ausdruck;
pub mod daten;
pub mod decoder;
pub mod karte;
pub mod sitzung;

pub use ausdruck::{Ausdruck, Namen};
pub use daten::Daten;
pub use karte::Karte;
pub use sitzung::{BasicDebug, Ebene, Punkt, Stand};
