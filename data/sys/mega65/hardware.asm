// MEGA65: Hardware (VIC-II/SID/CIA wie C64, dazu VIC-IV, DMAgic, Hypervisor)
// Konstanten für den Assembler: #include <mega65/hardware.asm>

#include <c64/hardware.asm>
#include <mega65/vic4.asm>

// Achtung: SCREEN_RAM ($0400) und SPRITE_PTRS ($07F8) aus <c64/hardware.asm> sind die C64-Werte. Im MEGA65-Modus liegt der Bildschirm
// ab SCREEN_RAM_C65 ($0800); ein Programm, das nach SCREEN_RAM schreibt, zeigt dort nichts an. Die Sprite-Zeiger liegen dann bei $0BF8
// (40 Spalten) bzw. $0FF8 (80 Spalten), solange $D06C-$D06E nichts anderes einstellen. Das Farb-RAM hat 8 Bit je Zelle.

// ---- Speicherbereiche
.const SCREEN_RAM_C65          = $0800   // Bildschirm im C65/MEGA65-Modus
.const BASIC_START             = $2001   // BASIC-65-Programmanfang

// ---- Farben 16-31 der MEGA65-Systempalette (Kommentar: R,G,B je 0-15; Vorgabe, per PALETTE änderbar; laut MEGA65-Dokumentation, am Gerät nicht geprüft)
.const COL_GURU_MEDITATION     = $0010   // 14,0,0
.const COL_RAMBUTAN            = $0011   // 15,5,0
.const COL_CARROT              = $0012   // 15,11,0
.const COL_LEMON_TART          = $0013   // 14,14,0
.const COL_PANDAN              = $0014   // 7,15,0
.const COL_SEASICK_GREEN       = $0015   // 6,14,6
.const COL_SOYLENT_GREEN       = $0016   // 0,14,3
.const COL_SLIMER_GREEN        = $0017   // 0,15,9
.const COL_THE_OTHER_CYAN      = $0018   // 0,13,13
.const COL_SEA_SKY             = $0019   // 0,9,15
.const COL_SMURF_BLUE          = $001A   // 0,3,15
.const COL_SCREEN_OF_DEATH     = $001B   // 0,0,14
.const COL_PLUM_SAUCE          = $001C   // 7,0,15
.const COL_SOUR_GRAPE          = $001D   // 12,0,15
.const COL_BUBBLEGUM           = $001E   // 15,0,11
.const COL_HOT_TAMALES         = $001F   // 15,3,6
