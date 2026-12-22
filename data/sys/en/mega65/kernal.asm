// MEGA65: KERNAL jump table (at the same addresses in all ROM versions)
// Constants for the assembler: #include <mega65/kernal.asm>

// The jump table is the same in all MEGA65 ROMs (closed 9xxxxx and OpenROMs); ROM-dependent addresses: rom_920418.asm, rom_open.asm.

// ---- MEGA65 extensions ($FF2F-$FF4A; $FF38 and $FF3E are reserved)
.const VERSIONQ                = $FF2F   // ROM version number into the Q register (A, X, Y, Z as 32 bits, least significant first)
.const RESET_RUN               = $FF32   // Restart with option: A = 0 warm start, 1 hypervisor reset, 2 warm start and RUN the BASIC program at $2001; does not return
.const CURSOR                  = $FF35   // Blinking cursor on/off: C = 0 on, C = 1 off
.const SAVEFL                  = $FF3B   // SAVE with flags: A = zero-page pointer to start address, X/Y = end + 1, Z bit 6 = omit the 2-byte address header; C = 1 on error
.const GETIO                   = $FF41   // Current input/output devices: X = input, Y = output (0 keyboard, 3 screen)
.const GETLFS                  = $FF44   // Read file parameters: A = logical file, X = device, Y = secondary address ($FF = none)
.const SYSFLAGS                = $FF47   // Read (C = 1) or set (C = 0, A = value) the keyboard locks; bits 0-3 reserved, read first
.const ADDKEY                  = $FF4A   // Add the PETSCII code in A to the keyboard buffer; C = 1 if the buffer is full

// ---- Extensions (C65/C128 style)
.const SPIN_SPOUT              = $FF4D   // Fast serial ports
.const CLOSE_ALL               = $FF50   // Close all files of a device
.const C64MODE                 = $FF53   // Switch to C64 mode
.const MONITOR_CALL            = $FF56   // Call the monitor
.const BOOTSYS                 = $FF59   // Load and start boot sector
.const PHOENIX                 = $FF5C   // Start function modules
.const LKUPLA                  = $FF5F   // Look up logical file number
.const LKUPSA                  = $FF62   // Look up secondary address
.const SWAPPER                 = $FF65   // Switch screen width
.const PFKEY                   = $FF68   // Define function key
.const SETBNK                  = $FF6B   // Set bank for LOAD/SAVE
.const JSR_FAR                 = $FF6E   // Call subroutine in another bank
.const JMP_FAR                 = $FF71   // Jump to another bank
.const LDA_FAR                 = $FF74   // Fetch byte from another bank
.const STA_FAR                 = $FF77   // Write byte to another bank
.const CMP_FAR                 = $FF7A   // Compare byte from another bank
.const PRIMM                   = $FF7D   // Print text following the JSR

// ---- C64-compatible part
.const CINT                    = $FF81   // Initialize screen editor
.const IOINIT                  = $FF84   // Initialize I/O chips
.const RAMTAS                  = $FF87   // RAM test and set pointers
.const RESTOR                  = $FF8A   // Reset vectors to default
.const VECTOR                  = $FF8D   // Read/set vectors
.const SETMSG                  = $FF90   // Control system messages
.const SECOND                  = $FF93   // Secondary address after LISTEN
.const TKSA                    = $FF96   // Secondary address after TALK
.const MEMTOP                  = $FF99   // Top of memory - reserved according to the book, do not call on the MEGA65 (the C65 source has the routine, conflict unverified)
.const MEMBOT                  = $FF9C   // Bottom of memory - reserved according to the book, do not call on the MEGA65 (the C65 source has the routine, conflict unverified)
.const SCNKEY                  = $FF9F   // Special keys only (Mega+Shift, No Scroll, Ctrl-S), returns no keys: read keys with GETIN
.const SETTMO                  = $FFA2   // Do not call: there is no SETTMO on the MEGA65, this is the exit of the monitor
.const ACPTR                   = $FFA5   // Read byte from IEC bus
.const CIOUT                   = $FFA8   // Send byte to IEC bus
.const UNTLK                   = $FFAB   // Send UNTALK
.const UNLSN                   = $FFAE   // Send UNLISTEN
.const LISTEN                  = $FFB1   // Command device to listen
.const TALK                    = $FFB4   // Command device to talk
.const READST                  = $FFB7   // Read status word
.const SETLFS                  = $FFBA   // Set logical file, device, secondary address
.const SETNAM                  = $FFBD   // Set file name
.const OPEN                    = $FFC0   // Open file
.const CLOSE                   = $FFC3   // Close file
.const CHKIN                   = $FFC6   // Set input channel
.const CHKOUT                  = $FFC9   // Set output channel
.const CLRCHN                  = $FFCC   // Reset channels
.const CHRIN                   = $FFCF   // Get character
.const CHROUT                  = $FFD2   // Output character
.const LOAD                    = $FFD5   // Load file
.const SAVE                    = $FFD8   // Save memory
.const SETTIM                  = $FFDB   // Set the CIA 1 time-of-day clock: Y hours, X minutes, A seconds (BCD), Z tenths
.const RDTIM                   = $FFDE   // Read the CIA 1 time-of-day clock: Y hours, X minutes, A seconds (BCD), Z tenths
.const STOP                    = $FFE1   // Check STOP key
.const GETIN                   = $FFE4   // Get key from buffer
.const CLALL                   = $FFE7   // Close all files
.const UDTIM                   = $FFEA   // Scan the STOP key (A = $7F pressed, $FF not); does not advance a clock
.const SCREEN                  = $FFED   // Get screen size
.const PLOT                    = $FFF0   // Read/set cursor position
.const IOBASE                  = $FFF3   // Reserved according to the book; returns X/Y = $D000 (I/O area), not CIA 1

// ---- Hardware vectors
.const VEC_NMI                 = $FFFA   // NMI vector
.const VEC_RESET               = $FFFC   // RESET vector
.const VEC_IRQ                 = $FFFE   // IRQ/BRK vector
