// einhaengen.asm - Ethlet "Einhängen": hängt ein D81- oder D64-Abbild aus dem Stammverzeichnis der SD-Karte über den Hypervisor in
// Laufwerk 0 ein. Der Name (8.3, Großbuchstaben, mit $00 abgeschlossen) steht im Datenbereich. Schreibt nichts auf die Karte.
// Ergebnis $2C0: $00 eingehängt, $06 Hypervisor meldet einen Fehler (Code in $2C2), $03 kein Name.
// UNGEPRÜFT: noch nicht an einem MEGA65 gelaufen.
.target mega65
.cpu 45gs02
.const DIENST = $40             // d81attach0
#include "einhaengen.inc"
