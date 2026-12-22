// SPDX-License-Identifier: GPL-3.0-or-later
// einhaengen9.asm - wie einhaengen.asm, aber in Laufwerk 1 (im BASIC Einheit 9).
// UNGEPRÜFT: noch nicht an einem MEGA65 gelaufen.
.target mega65
.cpu 45gs02
.const DIENST = $46             // d81attach1
#include "einhaengen.inc"
