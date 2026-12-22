// SPDX-License-Identifier: GPL-3.0-or-later
// einhaengenordner.asm - wie einhaengen.asm, aber aus einem Ordner der SD-Karte, in Laufwerk 0 (im BASIC Einheit 8).
// UNGEPRÜFT: noch nicht an einem MEGA65 gelaufen.
.target mega65
.cpu 45gs02
.const DIENST = $40             // d81attach
#include "einhaengenordner.inc"
