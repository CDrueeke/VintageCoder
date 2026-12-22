# Debugger

**F6** (or the **Debug** button in the run group of the header) builds and runs the start program in the emulator and opens the debug session in the main section **Debug**; the program runs at once and only stops at a breakpoint or with **Pause** (**Alt+Shift+F6** debugs the active file). Without a session, the section shows the card "No debug session" with the button **Start debugging**. Which emulator or machine starts is decided by the run target from the [Settings](help:settings). All debug commands are in the menu **Project > Debug** and in the command palette (**Cmd/Ctrl+K**). During a session, the status bar shows "Debug: halted at $PC"; a click takes you back to the Debug section. If the chosen run target cannot debug (for example Denise, Altirra, MEGA65 over Ethernet only), **F6** and **Start debugging** are off and give the reason; no other target is started silently.

## What the adapter can do
Not every adapter provides everything. The debug line shows the state ("running", "Stopped at $0810 · file:line"); if an adapter cannot do a step at the moment, the reason is shown next to it.

| Adapter | Registers | Step | Breakpoints | Data breakpoints |
|---|---|---|---|---|
| VICE (C64, C128, Plus/4, VIC-20) | yes | yes | several | yes (hardware checkpoints) |
| Fujisan (Atari 8-bit, TCP) | yes (also set, via a preamble) | yes (also "Over") | several | no |
| atari800 (text monitor) | yes | yes | only one at a time | no |
| MEGA65 (UART monitor, Xemu or hardware over USB, not over Ethernet) | yes | yes | one | as a write watch by single-stepping (slow) |
| Ultimate 64 / II+ (REST) | no | no | no | no |

**Atari:** For `.xex` programs, the debugger takes **Fujisan** if it is found (setting `emulators.fujisan.path`, otherwise automatic search, including the version loaded with `vcc emulator install fujisan`), otherwise atari800. You set the program and the choice under Settings > **Targets and hardware** > Atari on the **Fujisan** card (**Find**, **Test**, **Install portable** where a package exists; **Debugger for Atari**: automatic, Fujisan or atari800; in the settings file `emulators.fujisan.path` and `debug_for_atari`). Fujisan runs as a program of its own, is controlled through its TCP server (port 6502) and can be paused with a button; the adapter sets registers itself (preamble in RAM), data breakpoints and cycle counting do not exist, and Fujisan writes memory byte by byte (slow, about 50 bytes per second). Disk images and cartridges are still debugged by atari800 (**F8** in the emulator window to pause). More: [Command line](help:cli) (`vcc emulator`).

atari800 cannot be paused with a button (**F8** in the emulator window). **Ultimate 64 / II+:** The network interface only provides memory, pause and continue. The Debug section therefore shows **Memory**, **Watch** (addresses, symbols, `[address]`; no registers) and **Chips**; registers, stack, disassembly, breakpoints and snapshot are shown as "Not available". Memory is also read while the program runs, but not continuously: at the start, after input and with **Refresh**. Reading `$D01E`, `$D01F`, `$DC0D` and `$DD0D` clears the flags pending there; the chip windows leave these registers out, the memory view reads them. Memory cannot be changed in the user interface.

## What works where
Which function each emulator and device offers (state of 0.5.0). "-" means: not available there.

| Emulator / device | Start (F5) | More disks | Debug (F6) | Registers, step | Breakpoints | Data breakpoints | Picture in the Debug area |
|---|---|---|---|---|---|---|---|
| VICE (C64, C128, Plus/4, C16, VIC-20) | yes | yes | yes | yes | several | yes | yes |
| atari800 | yes | yes | yes | yes | one | - | - |
| Fujisan (debugger for `.xex`) | - | - | yes | yes | several | - | yes |
| Denise (C64, run only; F6 uses VICE) | yes | yes | - | - | - | - | - |
| Altirra (Windows only) | yes, program only | - | - | - | - | - | - |
| Xemu (MEGA65) | yes, program only | - | yes (not on macOS) | yes | one | write watch, slow | - |
| MEGA65 hardware over USB | yes, program only | - | yes | yes | one | write watch, slow | - |
| MEGA65 hardware over Ethernet | yes | yes (start disk D81, onto the SD card) | - (uses USB if entered) | - | - | - | - |
| Ultimate 64 / II+ (network) | yes (`.prg`) | - | memory, pause and resume only | - | - | - | - |

The rows rest on [Build and run](help:build), [Disks](help:disks), [Debugger](help:debugger) and [MEGA65 on hardware](help:mega65-hardware). Altirra, Xemu and the Ultimate are not tested on a device in every combination; what the message at start says is what counts.

## Operation
In the toolbar of the Debug section the buttons are in the groups **Run**, **Steps** and **View**. The important ones carry icon and name (**Continue**, **Pause**, **Stop**, **Over**, **Into**, **Out**, **Look back**), and with plenty of room also their shortcut. When space gets tight, the shortcuts go first, then the names, and **Continue** keeps its name longest; in narrow windows (for example the separate debugger window) only icons remain. At most one button is filled: **Continue** while the program is stopped, **Pause** while it runs. The mouse over one shows name and key, and for a gray button also the reason.

| Name (button, menu Project > Debug) | Key | Effect |
|---|---|---|
| Debug: Continue | Alt+F5 | runs to the next breakpoint (without a session, it starts one) |
| Debug: Pause | Alt+F6 | pauses (VICE, Ultimate; atari800: **F8** in the emulator window) |
| Debug: Step over | F10 (Mac: ⌘⌥O) | one instruction, `JSR` is skipped |
| Debug: Step into | F11 (Mac: ⌘⌥I) | one instruction, `JSR` jumps into the subroutine |
| Debug: Step out | Shift+F11 (Mac: ⌘⌥U) | runs to the return (`RTS`/`RTI`) of the current subroutine; calls inside it are skipped, otherwise single steps. After 10 s without a return, it stops with a message (then set a breakpoint at the return). On the MEGA65 over USB, a longer subroutine runs on to the return address taken from the stack; it then stops behind the instruction there and does not check other breakpoints on the way |
| Stop debugging (button **Stop**) | Shift+F5 | ends the session |
| Debug: Run to here | none | runs to the line at the cursor in the editor (one-time breakpoint) |
| Debug: Look back at the last instructions | Cmd/Ctrl+Alt+R | shows the last instructions before the stop (see "Time") |

On the Mac, F10, F11 and Shift+F11 are system keys; there the shortcuts with Cmd+Alt apply, and menu and command palette show them. The commands work from every window.

The state ("Starting …", "Running", "Stopped at $0810 file:line", "Waiting for the emulator") is in the header, and on the right of the toolbar is the name of the emulator. If an emulator cannot do a step at the moment, the reason is shown below. A session that was created from the Tests panel with **Debug this test** carries the mark "Test session".

## The debug area
The Debug section has the common frame of the interface. In medium-wide windows, the left column sits behind a button in the header, in narrow ones the right column does as well.

- **Header:** state of the session, on the right **Snapshot ...**, **Stop debugging** and **Open in own window**.
- **Toolbar:** **Run** (Continue, Pause, Stop), **Steps** (Over, Into, Out, Look back) and **View** (**Code**, **Code + Disassembly**, **Picture**, **Cycles**). On the right the switch **Names** ("Names instead of numbers": the disassembly shows names of your labels and constants instead of addresses) and the name of the emulator.
- **Left:** **Call chain**, **Breakpoints** (see [Breakpoints](help:breakpoints)) and **Watch**.
- **Middle:** the **source** as the main view, with the **disassembly** next to it if you like; below it the **tray** with the tabs **Memory** and **Stack** (with the look back also **History**). The arrow in its header expands and collapses it; below 700 pixels of height it starts collapsed.
- **Right:** the boxes **Screen**, **Cycles**, **CPU** (registers, flags, stack) and **Chips**, when needed **Accesses** and **CPU back then**.

Details:

- **Source:** the file of the stop with line numbers; the line of the PC carries an arrow. A click on the line number sets or deletes a breakpoint, **Open in editor** jumps to the editor. If a place has no source (ROM), the view shows the disassembly alone.
- **Values at the line:** after a step of your own, the line shows what the instruction did (`A = $1B`, `Z = 1`, `jumps`). On the PC line there is a dashed preview: whether a branch jumps, with `sta`, `stx`, `sty` the value written. These **step values** (and the **accesses** of your steps) belong to the session, not to a window; there is no input field.
- **Call chain:** the levels of the subroutines, guessed from the return addresses on the stack (a `JSR` must precede the target); a click shows the source there, **Back to PC** returns.
- **Registers** (box **CPU**): PC, A, X, Y, SP as hex values (changed ones are highlighted) and the flags N V B D I Z C as boxes (display only). Below are further values of the emulator, for VICE and atari800 for example the raster position, and the **Stack**.
- **Disassembly** from the PC with address, bytes, instruction and cycles. The round button in front of a line sets or deletes a breakpoint there; in the line of the PC, the link `file:line` leads to the source.
- **Memory** (16 bytes per line, hex and as characters, changed bytes highlighted): enter an address or symbol, Enter or **Show**. The switch **Follow** jumps to the address that the next instruction reads or writes; an address of your own switches it off, and on devices without registers it is locked.
- **Stack** (tab): the bytes on the stack with address and meaning; return addresses are "JSR checked", "System start" or "unclear". The reading is a guess.
- **Watch:** the plus opens the input field. Expressions (registers, symbols, `[address]`) are evaluated again at every stop and shown in hexadecimal and decimal; ✕ removes one. Expressions are also possible before the session starts.
- **Chips:** a checkbox for each chip of the target system; a checked chip shows its registers with address, name and current value (mouse over: description). Without a chip description, it says "There is no chip description for this target system."

While the program is running, the columns say "The program is running. Stopping shows registers, disassembly and memory" (with the Ultimate, memory stays visible). Right-click menus and scrolling with a button in memory do not exist. In a session, the **Machine** panel also shows registers, flags and a small picture.

**This session only:** A breakpoint in a file that is not part of the project carries this note (in the list and as a dashed underline at the line number). It is not remembered and is gone with the session.

## In its own window
The whole debug view can be detached into a window of its own (button **Open in own window** in the header, **Cmd/Ctrl+Alt+A**, or drag the title out of the window); **Back to the main window** brings it back. Editor tabs can likewise go into a **Code window** next to the debugger (**Cmd/Ctrl+Alt+A** on the active tab).
- The **session belongs to VintageCoder, not to the window:** if you close the debugger window, it goes on, and the view returns to the main window with its state. After a restart, it does not open by itself.
- **Breakpoints and step values** belong to the session and apply the same in both windows; a step from one window or the other behaves the same.
- Steps, **F6** and the other debug keys work from every window; no window brings itself to the front. Build and start run in the main window.
- The **Machine** panel then shows only the short state ("Running", "Halted at $PC") and **Show Debugger window**; registers, flags and picture are in the debugger window.
- **F1** opens the help in the help window; from the Code window with the word under the cursor.

## Snapshot (screen, character set, sprites)

The button **Snapshot ...** in the header opens a dialog; the function reads the current screen, the character set and the active sprites from the stopped machine (C64, Atari 8-bit) and creates them under `graphics/snapshot/`.

- **Detect what is in memory** evaluates the hardware: C64 - VIC bank (`$DD00`), `$D018`, color RAM, sprite pointers; Atari - display list (`$0230`), `CHBAS` (`$02F4`) and color shadow registers. The result appears below: mode and screen address, character set, number of sprites.
- With the switches **Include sprites** and **Build tiles from the screen**, you choose what else is created. If the standard font is in ROM, **Fetch charset from ROM** is added.
- Then you enter a name and click **Save as files**. A snapshot works only while the program is stopped. This creates `<name>_screen.vcscreen`, `<name>_charset.vcchar`, `<name>_sprite0.vcsprite` ... and `<name>_tiles.vctiles`.
- C64 memory is read as RAM, also under ROM and I/O (VICE). Note: the standard fonts belong to the manufacturers - do not check saved ROM character sets into public repositories.
- Not supported: bitmap modes (no text screen) and ANTIC modes other than 2.

A preview and changing the detected addresses do not exist.

## Emulator picture (VICE, Fujisan)
The **Screen** box (right side column) shows the picture of the VICE emulator in VintageCoder: C64, C128 (VIC-II and VDC), VIC-20 and Plus/4. For the Atari, Fujisan provides a picture and atari800 does not; MEGA65 and Ultimate provide none ("This emulator does not provide a picture."). The **Machine** panel shows the picture smaller.
- **Refresh picture** gets the picture immediately through the monitor of the emulator. **Enlarge** (or the view **Picture** in the toolbar) shows it large, **Esc** goes back. **Show beam** draws line and cycle of the stop (only C64 with VICE 3.10, PAL).
- Under **More** there is the switch **Refresh at every stop**: VintageCoder then gets the picture at every stop (breakpoint, single step, pause) itself; it is exactly the state at which the machine stands.
- **Live (slow motion)** (also under **More**): VintageCoder stops the machine every few milliseconds, gets the picture and continues it. The machine runs at about 40 to 80 percent of its speed and without sound; this is not meant for playing.
- **Follow the current line** (next to "Live (slow motion)", on by default): while the machine runs in slow motion, VintageCoder reads the program counter at every picture within the same short stop and marks the line in **Code** and **Code + Disassembly** with a **dashed frame**, without a bar and without a fill. It is a **sample, not a stop**: the mark jumps from picture to picture and does not show every instruction; the registers stay empty. If the place is in another file, the source does not switch, the line above names it; without a source line (for example in the KERNAL) it shows the program counter. Reading does not noticeably lengthen the stop (about 0.2 milliseconds). This works with VICE; devices that do not deliver the program counter and the BASIC debugger lock the switch and give the reason.
- **What is there?** (large view, only C64 with VICE 3.10, PAL, with the program stopped): pointing, clicking or the arrow keys name cell, character code, color, addresses, character shape, mode and sprites at that point; if you like, **Stop when someone changes this** sets a watch on write accesses. The reading is the state of now; raster splits and sprite multiplexers can differ.
- **Picture source:** On the C128, a selection list switches between VIC-II (40 columns) and VDC (80 columns).
- **Send text to the emulator:** The field writes text into the keyboard buffer of the emulator (Enter or **Send**), for example `RUN`. This is only text: keyboard and joystick are not passed on to the emulator.
- The picture has the full size of the VICE frame buffer (C64 504 x 312, C128 VIC-II 384 x 272, VDC 856 x 288, Plus/4 384 x 288, VIC-20 568 x 284); areas that are not drawn are black.

Saving the picture as PNG, copying it to the clipboard and setting it as a project picture do not exist.

## Time: look back and cycles (VICE 3.10 and newer)
Both read the **CPU history** of VICE: the last instructions with registers, cycle counter and instruction bytes. VICE remembers at most as many instructions as the setting `MonitorChisLines` says (default 8192); VintageCoder never asks for more and shows the size in the interface. The history is read only at a stop, never while the program runs.
- **Look back** (button in the Steps group, `Cmd/Ctrl+Alt+R`): the tab **History** appears below the source, newest instruction on top. A click, the arrow keys or the slider choose an instruction. **This is only a look back:** registers and instructions are those from back then, memory and picture are those from now. Nothing is rewound and nothing is changed. The source marks the line of the instruction, the box **CPU back then** shows the registers before the instruction and what it changed. **Esc** first goes back to now, then closes the look back; a step or a new stop starts at the stop again.
- **Cycles** (view **Cycles** in the toolbar): shows how many cycles each routine used in the history that was read (calls, cycles, raster lines of 63 cycles, share) and a bar with the biggest routines. The cycles of an instruction count towards the routine it is in. With **Cycles at the line** the cycles also appear in the source. The box **Cycles** on the right names the cycles since the previous stop. The last instruction before the stop counts with its table cycles; jumps and page crossings can take 1 or 2 cycles more.
- **Locked:** With VICE older than 3.10 and with other devices (Fujisan, Xemu, MEGA65 over USB, Ultimate) look back and cycles are locked and say why. Everything else in the debugger works as usual. If the version of VICE cannot be found out, they stay open and point this out.
- Rewinding the program does not exist. A breakpoint on a raster line exists only for the C64 with VICE 3.10 or newer (measured on macOS; with an older VICE, other computers and devices the kind is locked and gives the reason, see [Breakpoints](help:breakpoints)); it stops once per frame at the instruction that runs in the line, not cycle-exact.

## Hex view (Data > Hex)
The hex view shows binary files of the project read only. On the left, you choose a file under **Binary files** (in the file tree, **View as hex (read only)** also works). In the middle are address, bytes and text; you select with a click, Shift, dragging and the arrow keys. On the right, **Interpreted as** shows the byte (decimal, hex, binary), the word (low byte first) and the text, and for program files also the load address and the memory address of the selection. **Search** takes bytes (`$A9 00`) or text. **16 bytes** and **8 bytes** set the row width. At most the first 4 MiB are read, and 4 KB per page are shown; the buttons of the page selection turn the pages. **Open in the default program** hands the file to the operating system.
The hex view can be moved into a window of its own (**Open in own window** button in the header, or Cmd/Ctrl+Alt+A); file, page, selection and search come along, and a click on a binary file in the project tree opens it there.
