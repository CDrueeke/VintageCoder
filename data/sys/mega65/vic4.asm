// MEGA65: VIC-III/IV, DMAgic (QDMA) und Hypervisor/System-Register (aus data/chips)
// Konstanten für den Assembler: #include <mega65/vic4.asm>

// ---- VIC-III/IV ($D02F ff.)
// Der VIC-IV ist der erweiterte Grafikchip des MEGA65 (zusätzlich zum VIC-II-Kern des C64). Damit sich der MEGA65 wie ein C64 verhält,
// sind seine erweiterten Register nach dem Einschalten gesperrt. Wer sie nutzt (VIC4_*), muss sie zuerst freischalten:
// $47, dann $53 in dieses Schlüsselregister $D02F schreiben, am einfachsten mit dem Makro mega65_enable_vic4 aus <mega65/gs4502.asm>.
// Ohne Freischaltung bleiben Schreibzugriffe auf die VIC4_*-Register wirkungslos; reine VIC-II-Register ($D000-$D02E) gehen immer.
.const VIC4_KEY                = $D02F   // Schlüsselregister (nur schreibbar): erst $47, dann $53 schreiben schaltet die erweiterten VIC-IV-Register frei (vorher wirkungslos); Makro mega65_enable_vic4
.const VIC4_CTRLA              = $D030   // VIC-III Steuerung A: Bit 7/5/4/3 C65-ROM bei $E000/$C000/$A000/$8000, Bit 2 Farben 0-15 aus Palette-RAM, Bit 0 zweites KB Farb-RAM bei $DC00 (verdeckt die CIAs)
.const VIC4_CTRLB              = $D031   // VIC-III Steuerung B: Bit 7 H640, 6 FAST, 5 ATTR, 4 Bitplanes, 3 V400, 1 MONO, 0 Interlace; Schreiben ist ein Hot Register
.const VIC4_BPENABLE           = $D032   // Bitplane enable bits
.const VIC4_BPCOMP             = $D03B   // Complement bitplane flags
.const VIC4_BPX                = $D03C   // Bitplane X
.const VIC4_BPY                = $D03D   // Bitplane Y
.const VIC4_HPOS               = $D03E   // Bitplane X Offset
.const VIC4_VPOS               = $D03F   // Bitplane Y Offset
.const VIC4_B0PIX              = $D040   // Display Address Translater (DAT) Bitplane N port
.const VIC4_TBDRPOS            = $D048   // top border position
.const VIC4_TBDRPOSMSB         = $D049   // Oberer Rahmen Bit 8-11 (Bit 0-3); Bit 4-7 Bitplane-Modify der Sprites 0-3
.const VIC4_BBDRPOS            = $D04A   // bottom border position
.const VIC4_BBDRPOSMSB         = $D04B   // Unterer Rahmen Bit 8-11 (Bit 0-3); Bit 4-7 Bitplane-Modify der Sprites 4-7
.const VIC4_TEXTXPOS           = $D04C   // character generator horizontal position
.const VIC4_TEXTXPOSMSB        = $D04D   // Textposition X Bit 8-11 (Bit 0-3); Bit 4-7 horizontale Kachelung der Sprites 0-3
.const VIC4_TEXTYPOS           = $D04E   // Character generator vertical position
.const VIC4_TEXTYPOSMSB        = $D04F   // Textposition Y Bit 8-11 (Bit 0-3); Bit 4-7 horizontale Kachelung der Sprites 4-7
.const VIC4_XPOSLSB            = $D050   // Read horizontal raster scan position LSB
.const VIC4_FNRASTERLSB        = $D052   // Read physical raster position
.const VIC4_CTRLC              = $D054   // VIC-IV Steuerung C: Bit 7 Alpha, 6 VFAST (40,5 MHz), 5 PAL-Emulation, 4 Sprites H640, 3 Glättung, 2 FCLRHI, 1 FCLRLO, 0 CHR16
.const VIC4_SPRHGTEN           = $D055   // sprite extended height enable (one bit per sprite)
.const VIC4_SPRHGHT            = $D056   // Sprite extended height size (sprite pixels high)
.const VIC4_SPRX64EN           = $D057   // Sprite extended width enables (8 bytes per sprite row = 64 pixels wide for normal sprites or 16 pixels wide for 16-colour sprite mode)
.const VIC4_LINESTEPLSB        = $D058   // number of bytes to advance between each text row (LSB)
.const VIC4_LINESTEPMSB        = $D059   // number of bytes to advance between each text row (MSB)
.const VIC4_CHRXSCL            = $D05A   // Horizontal hardware scale of text mode (pixel 120ths per pixel)
.const VIC4_CHRYSCL            = $D05B   // Vertical scaling of text mode (number of physical rasters per char text row)
.const VIC4_SDBDRWDLSB         = $D05C   // Breite des seitlichen Rahmens (Bit 0-7)
.const VIC4_SDBDRWDMSB         = $D05D   // Seitenrahmen Bit 8-13 (Bit 0-5); Bit 6 Rasterverzögerung, Bit 7 HOTREG (Hot Registers ein)
.const VIC4_CHRCOUNT           = $D05E   // Number of characters to display per row (LSB)
.const VIC4_SPRXSMSBS          = $D05F   // Sprite H640 X Super-MSBs
.const VIC4_SCRNPTRLSB         = $D060   // screen RAM precise base address (bits 7 - 0)
.const VIC4_SCRNPTRMSB         = $D061   // screen RAM precise base address (bits 15 - 8)
.const VIC4_SCRNPTRBNK         = $D062   // screen RAM precise base address (bits 23 - 16)
.const VIC4_SCRNPTRMB          = $D063   // Bit 0-3 Bildschirmadresse Bit 24-27, Bit 4-5 Zeichenzahl Bit 8-9, Bit 6 FCOLMCM, Bit 7 EXGLYPH
.const VIC4_COLPTRLSB          = $D064   // colour RAM base address (bits 0 - 7)
.const VIC4_COLPTRMSB          = $D065   // colour RAM base address (bits 15 - 8)
.const VIC4_CHARPTRLSB         = $D068   // Character set precise base address (bits 0 - 7)
.const VIC4_CHARPTRMSB         = $D069   // Character set precise base address (bits 15 - 8)
.const VIC4_CHARPTRBNK         = $D06A   // Character set precise base address (bits 23 - 16)
.const VIC4_SPR16EN            = $D06B   // sprite 16-colour mode enables
.const VIC4_SPRPTRADRLSB       = $D06C   // sprite pointer address (bits 7 - 0)
.const VIC4_SPRPTRADRMSB       = $D06D   // sprite pointer address (bits 15 - 8)
.const VIC4_SPRPTRADRBNK       = $D06E   // Spritezeiger-Adresse Bit 16-22 (Bit 0-6); Bit 7 schaltet 16-Bit-Spritezeiger ein
.const VIC4_PALNTSC            = $D06F   // Bit 7 NTSC-Emulation, Bit 6 VGA-verträglicher Modus, Bit 0-5 erste VIC-II-Rasterzeile
.const VIC4_PALSEL             = $D070   // Palettenbänke, je 2 Bit: 7-6 bei $D100 eingeblendet, 5-4 Text/Bitmap, 3-2 Sprites, 1-0 alternativ
.const VIC4_BP16ENS            = $D071   // VIC-IV 16-colour bitplane enable flags
.const VIC4_SPRYADJ            = $D072   // Sprite Y position adjustment
.const VIC4_RASTERHEIGHT       = $D073   // Bit 4-7 physische Rasterzeilen je VIC-II-Rasterzeile, Bit 0-3 Alpha-Verzögerung
.const VIC4_SPRENALPHA         = $D074   // Sprite alpha-blend enable
.const VIC4_SPRALPHAVAL        = $D075   // Sprite alpha-blend value
.const VIC4_SPRENV400          = $D076   // Sprite V400 enables
.const VIC4_SPRYMSBS           = $D077   // Sprite V400 Y position MSBs
.const VIC4_SPRYSMSBS          = $D078   // Sprite V400 Y position super MSBs
.const VIC4_RASCMP             = $D079   // Physical raster compare value to be used if FNRSTCMP is clear
.const VIC4_RASCMPMSB          = $D07A   // Rastervergleich Bit 8-10 (Bit 0-2); Bit 3 SPTRCONT, 4 CHARY16, 6 zusätzliche IRQ-Quellen, 7 Vergleich in VIC-II-Zeilen
.const VIC4_DISPROWS           = $D07B   // Anzahl der Textzeilen minus 1
.const VIC4_DEBUGC             = $D07C   // Bit 6-7 Debug-Farbkanal, 5 VSYNC-Polarität, 4 HSYNC-Polarität, 3 kein RRB-Adressumlauf, 0-2 Bitplane-Bank (128 KB)

// ---- DMAgic ($D700 ff.)
.const DMA_ADDRLSBTRIG         = $D700   // DMAgic DMA list address LSB (bits 0 - 7), trigger DMA when written.
.const DMA_ADDRMSB             = $D701   // DMA list address high byte (bits 8 - 15).
.const DMA_ADDRBANK            = $D702   // Bank der DMA-Liste (Bit 16-22); Schreiben löscht DMA_ADDRMB ($D704), deshalb vorher setzen
.const DMA_ADDRMB              = $D704   // DMA list address mega-byte (bits 20 - 27). Overlaps with ADDRBANK!
.const DMA_ETRIG               = $D705   // Set low-order byte of DMA list address (bits 0 - 7), and trigger Enhanced DMA job, with list address specified as 28-bit flat address (uses DMA option list)
.const DMA_ETRIGMAPD           = $D706   // Set low-order byte of DMA list address (bits 0 - 7), and trigger Enhanced DMA job, with list in current CPU memory map (uses DMA option list)
.const DMA_ETRIGINLINE         = $D707   // Trigger Enhanced DMAgic job inline (i.e., beginning at PC value, and setting PC to end of job when done)
.const DMA_ADDRLSB             = $D70E   // DMA list address low byte (bits 0 - 7) WITHOUT STARTING A DMA JOB (used by Hypervisor for unfreezing DMA-using tasks)

// ---- Hypervisor und System ($D640 ff.)
// Achtung: $D640-$D67F sind kein Speicher. Den gespeicherten Zustand sieht dort nur der Hypervisor; jedes Schreiben aus einem normalen
// Programm löst einen Hypervisor-Aufruf aus (zum Beispiel $D641: ROM-Schreibschutz). Nur für dokumentierte Aufrufe benutzen.
.const M65_HTRAP00             = $D640   // Writing triggers hypervisor trap $XX · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_REGA                = $D640   // Hypervisor A register storage · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_REGX                = $D641   // Hypervisor X register storage · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_REGZ                = $D643   // Hypervisor Z register storage · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_REGB                = $D644   // Hypervisor B register storage · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_SPL                 = $D645   // Hypervisor SPL register storage · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_SPH                 = $D646   // Hypervisor SPH register storage · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_PFLAGS              = $D647   // Hypervisor P register storage · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_PCL                 = $D648   // Hypervisor PC-low register storage · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_PCH                 = $D649   // Hypervisor PC-high register storage · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_MAPLO0              = $D64A   // Hypervisor MAPLO register storage (high bits) · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_MAPLO1              = $D64B   // Hypervisor MAPLO register storage (low bits) · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_MAPHI0              = $D64C   // Hypervisor MAPHI register storage (high bits) · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_MAPHI1              = $D64D   // Hypervisor MAPHI register storage (low bits) · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_MAPLOMB             = $D64E   // Hypervisor MAPLO mega-byte number register storage · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_MAPHIMB             = $D64F   // Hypervisor MAPHI mega-byte number register storage · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_PORT00              = $D650   // Hypervisor CPU port $00 value · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_PORT01              = $D651   // Hypervisor CPU port $01 value · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_DMASRCMB            = $D653   // Hypervisor DMAgic source MB · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_DMADSTMB            = $D654   // Hypervisor DMAgic destination MB · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_DMALADDR0           = $D655   // Hypervisor DMAGic list address bits 0-7 · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_DMALADDR1           = $D656   // Hypervisor DMAGic list address bits 15-8 · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_DMALADDR2           = $D657   // Hypervisor DMAGic list address bits 23-16 · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_DMALADDR3           = $D658   // Hypervisor DMAGic list address bits 27-24 · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_VIRTPAGE1           = $D65E   // Hypervisor current virtual page number (bits 2 - 9) · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_VIRTPAGE2           = $D65F   // Hypervisor current virtual page number (bits 10 - 17) · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_VPG0LOG0            = $D660   // Hypervisor virtual memory page X logical page (bits 0 - 7) · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_VPG0LOG1            = $D661   // Hypervisor virtual memory page X logical page (bits 8 - 15) · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_VPG0PHY0            = $D662   // Hypervisor virtual memory page X physical page (bits 0 - 7) · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_VPG0PHY1            = $D663   // Hypervisor virtual memory page X physical page (bits 8 - 15) · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_GEORAMBASE          = $D670   // Hypervisor GeoRAM base address (x MB) · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_GEORAMMASK          = $D671   // Hypervisor GeoRAM address mask (applied to GeoRAM block register) · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_WATCHDOG            = $D67D   // Hypervisor watchdog register: writing any value clears the watch dog · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_HICKED              = $D67E   // Hypervisor already-upgraded bit (writing sets permanently) · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_ENTEREXIT           = $D67F   // Writing trigger return from hypervisor · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus
.const M65_CMDANDSTAT          = $D680   // SD controller status/command
.const M65_SECTOR0             = $D681   // SD controller SD sector address (LSB)
.const M65_SECTOR1             = $D682   // SD controller SD sector address (2nd byte)
.const M65_SECTOR2             = $D683   // SD controller SD sector address (3rd byte)
.const M65_SECTOR3             = $D684   // SD controller SD sector address (MSB)
.const M65_FILLVAL             = $D686   // WRITE ONLY set fill byte for use in fill mode, instead of SD buffer data
.const M65_D0STARTSEC0         = $D68C   // F011 drive 0 disk image address on SD card (LSB)
.const M65_DISKADDR0           = $D68C   // Wie D0STARTSEC0: SD-Karten-Sektor, an dem das Abbild von Laufwerk 0 beginnt (Bits 0-7); keine Sektornummer im Abbild
.const M65_D0STARTSEC1         = $D68D   // F011 drive 0 disk image address on SD card (2nd byte)
.const M65_DISKADDR1           = $D68D   // Wie D0STARTSEC1: SD-Karten-Sektor, an dem das Abbild von Laufwerk 0 beginnt (Bits 8-15); keine Sektornummer im Abbild
.const M65_D0STARTSEC2         = $D68E   // F011 drive 0 disk image address on SD card (3rd byte)
.const M65_DISKADDR2           = $D68E   // Wie D0STARTSEC2: SD-Karten-Sektor, an dem das Abbild von Laufwerk 0 beginnt (Bits 16-23); keine Sektornummer im Abbild
.const M65_D0STARTSEC3         = $D68F   // F011 drive 0 disk image address on SD card (MSB)
.const M65_DISKADDR3           = $D68F   // Wie D0STARTSEC3: SD-Karten-Sektor, an dem das Abbild von Laufwerk 0 beginnt (Bits 24-31); keine Sektornummer im Abbild
.const M65_D1STARTSEC0         = $D690   // F011 drive 1 disk image address on SD card (LSB)
.const M65_DISK2ADDR0          = $D690   // Wie D1STARTSEC0: SD-Karten-Sektor, an dem das Abbild von Laufwerk 1 beginnt (Bits 0-7); keine Sektornummer im Abbild
.const M65_D1STARTSEC1         = $D691   // F011 drive 1 disk image address on SD card (2nd byte)
.const M65_DISK2ADDR1          = $D691   // Wie D1STARTSEC1: SD-Karten-Sektor, an dem das Abbild von Laufwerk 1 beginnt (Bits 8-15); keine Sektornummer im Abbild
.const M65_D1STARTSEC2         = $D692   // F011 drive 1 disk image address on SD card (3rd byte)
.const M65_DISK2ADDR2          = $D692   // Wie D1STARTSEC2: SD-Karten-Sektor, an dem das Abbild von Laufwerk 1 beginnt (Bits 16-23); keine Sektornummer im Abbild
.const M65_D1STARTSEC3         = $D693   // F011 drive 1 disk image address on SD card (MSB)
.const M65_DISK2ADDR3          = $D693   // Wie D1STARTSEC3: SD-Karten-Sektor, an dem das Abbild von Laufwerk 1 beginnt (Bits 24-31); keine Sektornummer im Abbild
.const M65_AUTOTUNE            = $D696   // Automatische Spursuche beim Lesen und Schreiben von Sektoren: Bit 7 = 0 schaltet sie ein (Voreinstellung); laut Dokumentation, nicht am Gerät geprüft
