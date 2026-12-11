// SPDX-License-Identifier: MIT-0
// Zeitbibliothek c128: wie am C64 (gleicher VIC-II-Raster), siehe <c64/timing.asm> für wait_frame, wait_raster zeile und delay_frames n.
// Am echten Gerät nicht geprüft; im Emulator mit einem .vctest-Test geprüft (C128: VICE; MEGA65: nur gebaut und statisch geprüft).
// Einbinden: #include <c128/timing.asm>
#include <c128/hardware.asm>
#include <c64/timing.asm>
