// SPDX-License-Identifier: GPL-3.0-or-later
// einhaengenordner9.asm - wie einhaengen9.asm, aber aus einem Ordner der SD-Karte, in Laufwerk 1 (im BASIC Einheit 9).
// UNGEPRÜFT: noch nicht an einem MEGA65 gelaufen.
.target mega65
.cpu 45gs02
.const DIENST = $46             // d81attach
#include "einhaengenordner.inc"
