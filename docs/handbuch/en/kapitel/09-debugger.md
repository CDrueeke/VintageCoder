---
id: debugger
titel: The debugger
reihenfolge: 9
stufe: Advanced
zeit: 30 minutes
siehe_auch: [bauen-starten, editor, tests, systeme]
referenz: [debugger, breakpoints, memmap, registers]
teil: Part III: Checking
i18n_status: maschinell
i18n_quelle: 7f6b1d1b5d4d
---

# The debugger

**Goal:** You learn to stop a program in the emulator, run it step by step and watch what happens in the registers and in memory. This helps you find errors that you cannot see in the source code.

This chapter is at the "Advanced" level: it assumes that you can already build and run a first assembler program (see [Assembler (VCASM) for beginners](kapitel:assembler) and [Build and run](kapitel:bauen-starten)). What a register or a flag is, you can find in the glossary at the end of the user manual.

The debugger shows programs in BASIC V2 on the C64 in their own language; this is described in the chapter [Debugging BASIC](kapitel:basic-debugger).

## What you need

- An open project that builds without errors.
- An emulator for your target system. For C64, C128, Plus/4 and VIC-20 this is VICE, for the Atari 8-bit it is atari800, for the MEGA65 it is Xemu (for setup, see [Welcome to VintageCoder](kapitel:willkommen) and [Target systems compared](kapitel:systeme)).
- The practice program below. You can also use the finished example `examples/c64/hello`; the steps are the same.

## The practice program

Create a new C64 project named `colorchange` (see [Your first project](kapitel:erstes-projekt)) and replace the content of the source file with this program. In an endless loop, it switches the border color to the next one:

```asm
; Switch the border color - small practice program for debugger and tests (C64)
.target c64
.cpu 6510 { illegals = deny }
.const BORDER  = $d020
.const COUNTER = $fb            ; zero page: how often it has switched already

.org $0801
.basicstub start

start:  lda #0
        sta COUNTER
loop:
        jsr next_color
        jmp loop

; increases the counter and shows its lower nibble as the border color
next_color:
        inc COUNTER
        lda COUNTER
        and #15
        sta BORDER
        rts
```

The program is written without raster synchronization on purpose, so it runs as fast as the CPU can. Build it with **F7** (Project > Build project); this creates 34 bytes. Line numbers in this chapter refer to exactly this source text: `inc COUNTER` is in line 18, `sta BORDER` in line 21, `jsr next_color` in line 13.

> **Shortcut:** **F6** starts the debug session, **F10** executes the next instruction. On the Mac, F10 and F11 are system keys; there the steps use (⌘ is Cmd, ⌥ is Alt) **⌘⌥O** (over), **⌘⌥I** (into) and **⌘⌥U** (out).

## Overview: The Debug area

The debugger has its **own main section** in VintageCoder: **Debug** in the main row at the top (next to Project, Code, Graphics, Music and Data). Without a running session, it shows the card **No debug session** with the button **Start debugging**. During a session, the status bar at the bottom has an entry (for example "Debug: halted at $0817"); a click on it takes you back to the Debug area.

This is how you start a session:

1. Press **F6** (or choose **Project > Debug start program**, or click **Start debugging** in the Debug area).
2. VintageCoder builds the project and starts the emulator. The program **runs at once** and stops when it reaches a breakpoint or when you press **Pause**. So set a breakpoint first if you want to stop at the beginning.
3. The user interface switches to the **Debug** area by itself. In the header, the **Stop** button (**Shift+F5**) now takes the place of **Run**: it ends the debug session.

With **Alt+Shift+F6** (menu **Project > Active file > Debug active file**), you debug the file that is active in the editor instead of the start program. If the last build failed, the Debug area shows the note "The last build failed. Fix the errors first." Then look in the **Problems** tab.

> **Info:** If the chosen run target cannot debug (for example Denise, Altirra or a MEGA65 over Ethernet only), the **Debug** button in the header, **F6** and **Start debugging** are grayed out; the run target menu shows such targets with "no debugging". The Debug area then gives the reason, for example "You cannot debug with the run target "...". Choose another run target in the header." VintageCoder never silently starts another target. Which device can do what is in the tables below.

![The Debug area with the program stopped. In the header the run group: Build and Run are dimmed, Stop is highlighted in red. Below it the title 'jumprun.asm - Stopped at $0AB1' with the buttons 'Snapshot ...' and 'Stop debugging', then the debug bar with Continue, Pause, Stop, Over, Into, Out, Look back, the views Code, Code + Disassembly, Picture and Cycles, and the switch Names on the right. On the left are the call chain, breakpoints and watch, in the middle the source hal_c64.asm with line 162 highlighted and below it the tray with the memory, on the right the boxes Screen, Cycles and CPU.](bild:debug-ueberblick "The Debug area with run group, debug bar, call chain, source, memory and the boxes Screen, Cycles and CPU.")

### How the view is laid out

The debug view uses the same frame as the other areas of VintageCoder. From top to bottom:

- **Header:** the name of the view and the state of the session ("Halted at $0817", "Running"); on the right **Snapshot ...**, **Stop debugging** and the button **Open in own window** (see below). In a narrow window, **Snapshot ...** moves into the "..." menu first; **Stop debugging** always stays visible.
- **Toolbar:** the groups **Run** (Continue, Pause, Stop), **Steps** (Over, Into, Out, Look back) and **View** (**Code**, **Code + Disassembly**, **Picture**, **Cycles**). On the right are the switch **Names** ("Names instead of numbers") and the name of the emulator the session runs with. The important buttons carry icon and name, with enough room also the shortcut; if space gets tight, the shortcuts disappear first, then the names (**Continue** stays longest). At most one button is filled: **Continue** while the program is paused, **Pause** while it runs. If you move the mouse over a button, the name and the key appear. If a button is gray, its tooltip gives the reason.
- **Left:** the **Call chain**, the **Breakpoints** and the **Watch**.
- **In the middle:** the **source** as the main view, with the **disassembly** next to it if you like. Below is the **tray** with the tabs **Memory** and **Stack** (and **History** while the look back is on). The arrow in its header collapses and expands it; in a window of low height it starts collapsed.
- **Right:** the side column with the boxes **Screen**, **Cycles**, **CPU** (registers, flags and stack) and **Chips**, and when needed also **Accesses** and **CPU back then**.
- **Footer:** the place and the state of the session.

In a medium-wide window, the left column sits behind a button in the header, in a narrow one the right column does as well; whatever you open lies over the area, and Esc closes it again. The machine panel (**Cmd/Ctrl+Alt+B**) also shows the registers and flags in a session, as well as a small image of the emulator; you have the full view in the Debug area.

> **Info:** While the emulator is running, registers, disassembly and memory show nothing: You can only read the state of the machine when it is paused. You then see the note "The program is running. Stopping shows registers, disassembly and memory." The Ultimate (below) is an exception: it provides memory while the program runs.

### What the emulator can do

Not every emulator can do everything. The overview:

| Emulator | Registers | Single step | Breakpoints | Data breakpoints |
|---|---|---|---|---|
| VICE (C64, C128, Plus/4, VIC-20) | yes | yes | several | yes |
| Fujisan (Atari 8-bit, `.xex` only) | yes | yes | several | no |
| atari800 (Atari 8-bit) | yes | yes | only one at a time | no |
| MEGA65 (Xemu or hardware over USB) | yes | yes | one | only as a slow write watch by single-stepping |
| Ultimate 64 / II+ (network) | no | no | no | no |

With the Ultimate, the Debug section shows **Memory**, **Watch** (without registers) and **Chips** and can pause and continue; everything else is shown as "Not available", and memory cannot be changed. Memory is read at the start, after input and with **Refresh**. Reading `$D01E`, `$D01F`, `$DC0D` and `$DD0D` clears the flags pending there; the chip windows leave these registers out. For the Atari, the debugger takes Fujisan if it is found (card **Fujisan** under Settings > Targets and hardware), otherwise atari800. atari800 cannot be paused with a button: There, you press **F8 in the emulator window** or set a breakpoint first. If the emulator cannot do a single step at the moment, the reason is shown as a note below the toolbar. At the top right of the toolbar is the name of the emulator that the session runs with.

### What works where
Which function each emulator and device offers. "-" means: not available there.

| Emulator / device | Start (F5) | More disks | Debug (F6) | Registers, step | Breakpoints | Data breakpoints | Picture in the Debug area |
|---|---|---|---|---|---|---|---|
| VICE (C64, C128, Plus/4, C16, VIC-20) | yes | yes | yes | yes | several | yes | yes |
| atari800 | yes | yes | yes | yes | one | - | - |
| Denise (C64, start only; F6 uses VICE) | yes | yes | - | - | - | - | - |
| Fujisan (debugger for `.xex`) | - | - | yes | yes | several | - | yes |
| Altirra (Windows only) | yes, program only | - | - | - | - | - | - |
| Xemu (MEGA65) | yes, program only | - | yes (not on macOS) | yes | one | write watch, slow | - |
| MEGA65 hardware over USB | yes, program only | - | yes | yes | one | write watch, slow | - |
| MEGA65 hardware over Ethernet | yes | yes (start disk D81, onto the SD card) | - (uses USB if entered) | - | - | - | - |
| Ultimate 64 / II+ (network) | yes (`.prg`) | - | memory, pause and resume only | - | - | - | - |

The rows rest on [Build and run](hilfe:build), [Disks](hilfe:disks), [Debugger](hilfe:debugger) and [MEGA65 on hardware](hilfe:mega65-hardware). Altirra, Xemu and the Ultimate are not tested on a device in every combination; what the message at start says is what counts. How you set up the devices is described in the chapter [Real hardware](kapitel:hardware); USB to the MEGA65 needs a JTAG adapter installed inside (for example Trenz TE0790-03).

## Breakpoints

A **breakpoint** tells the emulator: "Stop before you run this line."

### A breakpoint on a line

1. Switch to the area **Code** and **click in the margin to the left of the line number** of line 18 (`inc COUNTER`). A red dot appears there. Or put the cursor in the line and press **F9** (menu **Edit > Toggle breakpoint**).
2. A second click (or **F9**) removes the breakpoint again.
3. Press **F6**. The program starts and stops as soon as it reaches line 18. The header then shows, for example, "Halted at $0817", and the footer the source line.

![The editor with jumprun.asm in the Code area: a red breakpoint dot at line 69 (start: jsr hal_init), and the line is highlighted. The header shows Build, Run and Debug (F7, F5, F6).](bild:debug-haltepunkt-gutter "The red dot to the left of the line number is a breakpoint.")

> **Info:** You can set breakpoints in the editor even before the start. VintageCoder assigns them to an address through the line mapping of the last build. If you changed the source text after building, build again (F7, or simply F6, which builds as well).

In the debugger's **source view**, a click on the line number also sets a breakpoint, and in the **disassembly** the round button in front of a line does (see below). Breakpoints from the editor and from the debugger are the same ones: if you set or delete one in one place, it is set or gone in the other as well. This also holds if the editor is in the Code window (see "The debugger in its own window" below).

> **Info:** **This session only:** If the file is not part of the project (for example a file that you opened only to look at it), a breakpoint in it applies only to the running session. The list says "This session only" next to it, and in the source view the line number has a dashed underline. VintageCoder does not remember it: it is gone when the session ends.

The list **Breakpoints** on the left in the Debug area shows all points of the session: the kind (Execute, Read, Write, Access or Raster line), the address or the address range, a condition (`if ...`), below that, if set, **Ignore 3** (that many hits are passed over) and **Hits 2** (how often the point has been reached so far, passed-over times included; with **Access**, reading and writing count separately, so one `inc` counts twice). The hit count is shown only where it is proven to be right: with VICE and atari800. It is missing with Fujisan and on the MEGA65, and for a point that atari800 (only one execution breakpoint) has replaced with a newer one. If you change the condition or the ignore value of a point, it counts from zero again. The **x** at the end of the row deletes the point. Breakpoints from the editor are also in the list, faded and with the addition **Editor** and `file:line`. If there are none, it says "No breakpoints. A click left of a line sets one."

### Create breakpoints by hand: address, condition, data access

Below the list is a small form for breakpoints that you do not want to set through a source line:

1. Click the plus in the list header (**Add breakpoint**) and choose the **Kind of point**: **Execute**, **Read**, **Write**, **Access** or **Raster line** (see below). The three data kinds are **data breakpoints** (the emulator stops when a memory location is accessed) and can be chosen only if the emulator can do this: with VICE, on the MEGA65 only **Write** (very slow).
2. Enter the **Address**, for example `$D020` or `0x0400`, or the name of a symbol from your program such as `start`. Numbers are always read as hexadecimal, even without `$`. If a symbol is spelled like a hex number (`add`, for instance), the symbol wins; write `$add` to mean the address. For an invalid entry, a message gives examples.
3. For data breakpoints, the field **End (for a range)** is added. If you leave it empty, the point applies to the one address; otherwise to the range from address to end.
4. Under **Condition**, you can write an expression, for example `a == 5`. The point then stops only if the expression is true. The notation is in the section "Watch" below.
5. Under **Ignore**, you enter how many hits are skipped before the point stops.
6. Click **Add**.

> **Info:** You set up a **write watch** here, in the **Breakpoints** section with the kind **Write**, not in the **Watch** section (that one only shows expressions). On the MEGA65 this works over USB (hardware and Xemu): the debugger runs the program by single-stepping and stops at the instruction that **changes** the value at the address; if an instruction writes the same value again, it does not stop. This is slower than a data breakpoint in VICE. An example: address `$D020` (border color), kind **Write**, **Add**, then **F6**.

![The left column of the Debug area: under breakpoints one conditional breakpoint of the kind Execute (programmtest.asm:47, start) with the condition if ($fb) == 9 and 'Hits 0', below it the opened form with kind, address, condition, ignore count and the button Add; the call chain is above it and watch below.](bild:debug-bedingung "A conditional breakpoint in the left column, with the form below it.")

If something is wrong with a condition, a red message below the list shows the error. You also know the expressions themselves from the chapter [Automatic testing](kapitel:tests).

### A breakpoint on a raster line

With the kind **Raster line**, the program stops in a certain line of the picture, for example to check a raster interrupt. You choose it in the form or with the command **Debug: Breakpoint on raster line ...** (command palette, menu **Project > Debug**).

1. Choose the kind **Raster line**. Instead of the address, two number fields appear: **Raster line** and, if you like, **From cycle**. The form gives the upper limits; they depend on the video standard (with PAL, for example, line 0 to 311).
2. Click **Add**. The entry in the list reads "RASTER LINE · Line 100" (with a cycle: "... from cycle 30"). There is at most one; a new one replaces the old one.

The point stops **once per frame**. It does not stop exactly on the cycle, though, but at the first instruction that runs in this line (with a cycle: from this cycle on), because VICE checks the raster line only after each instruction. The form says so as well.

> **Important:** The raster line is measured only for the **C64 with VICE (x64sc) from version 3.10**. With an older VICE, with other computers (C128, Plus/4, VIC-20) and with all other devices, the kind is locked; instead of the fields the form shows a note with the reason (with a VICE that is too old: "Needs VICE 3.10 or newer (found: 3.8)."). VICE 3.9 crashes with conditional breakpoints, which is why the limit is 3.10. If the VICE version cannot be determined, the kind stays selectable, with a note. It was measured with VICE 3.10 on macOS; Linux and Windows are not tested.

## Single step

When the program is paused, you control it with the buttons of the toolbar or with the keys. The buttons carry icon and name (only the icon in narrow windows); if you move the mouse over them, the name and the key appear. All commands are also in the menu **Project > Debug** and in the command palette (**Cmd/Ctrl+K**). They work from every window, even if the debugger or the editor is in its own window:

| Name (button and menu) | Key | What happens |
|---|---|---|
| **Debug: Continue** | Alt+F5 | runs to the next breakpoint |
| **Debug: Step into** | F11 (Mac: ⌘⌥I) | runs exactly one instruction; a `JSR` jumps *into* the subroutine |
| **Debug: Step over** | F10 (Mac: ⌘⌥O) | runs one instruction; a `JSR` runs *completely* and stops after it |
| **Debug: Step out** | Shift+F11 (Mac: ⌘⌥U) | runs to the return (`RTS` or `RTI`) of the current subroutine |
| **Debug: Pause** | Alt+F6 | pauses the running emulator (with atari800: F8 in the emulator window) |
| **Stop debugging** | Shift+F5 | ends the debug session |
| **Debug: Run to here** | none | runs to the line where the cursor is in the editor |
| **Debug: Look back at the last instructions** | Cmd/Ctrl+Alt+R | shows the last instructions before the stop (see "Look back") |

> **Info:** Step over, step into and step out work only if the program is paused; otherwise the buttons are gray. **Pause** can be chosen only while the program is running. On the Mac, F10, F11 and Shift+F11 belong to the system; there menu, palette and tooltips show the shortcuts with Cmd+Alt.

**Try it.** Before that, remove all breakpoints and set one on line 13 (`jsr next_color`) before you start the session:

1. Press **F6**. The program stops in line 13.
2. Press **F11** (Step into; on the Mac **⌘⌥I**, and likewise for the following steps). You are now *in* `next_color`, on `inc COUNTER` (line 18).
3. Press **F11** four more times: `inc`, `lda`, `and` and `sta` are run, then the program counter is on the `rts`. After each step, watch the registers (see below).
4. Press **Shift+F11** (Step out). The `rts` is run, and the program stops after the call, in line 14 (`jmp loop`).
5. Press **F10** (Step over) twice. Now the debugger stops in line 13 again, then it stands after the `jsr`. **Step over** ran the whole subroutine in one go.

**Step out** counts along: Calls inside the subroutine are skipped, otherwise VintageCoder runs single steps. After ten seconds without a return, it stops with a message. Then set a breakpoint directly at the return.

> **Tip:** If you only want to run to a certain place without setting a permanent breakpoint: Put the cursor in the line in the editor and choose **Project > Debug > Debug: Run to here**. This is a one-time breakpoint that disappears after the next stop. If the cursor is in no source file, the note "Put the cursor in a source file, then "Run to here"." appears.

## The source and the disassembly

The main view in the middle is your **source**, not the machine code: you see the file in which the program currently stands, with line numbers and the coloring of the editor. With the group **View** in the toolbar you choose what you see:

- **Code:** the source only.
- **Code + Disassembly:** the source with the disassembly next to it.
- **Picture** and **Cycles** replace the area with the image of the emulator or the cycle counts (see below); **Esc** leads back.

If a place has no source (for example in ROM), the view shows the disassembly alone and says so.

Useful things about the source:

- The line where the program stands is highlighted and carries an arrow between the number and the code. The pointer is the line of the **next** instruction, which has not been run yet.
- A click on the **line number** sets a breakpoint (a red capsule behind the number), a second click deletes it. A click in the line selects it; the disassembly next to it shows the same place.
- **Open in editor** (above the source) jumps to the same line in the editor.
- **Values at the line:** small tags appear on the right of the line. After a step of your own, the line shows what the instruction did, for example `A = $1B`, `Z = 1` or, with a branch, `Z=1 → jumps`. On the line where the program stands, a dashed **preview** shows what the instruction will do: with a branch whether it jumps or not, with `sta`, `stx` and `sty` the value that is written. The preview calculates only with registers and flags; there is none for load instructions. A changed value is highlighted. These **step values** belong to the session and end with it.
- With the switch **Names** ("Names instead of numbers") on the right of the toolbar, the disassembly shows the names of your labels and constants instead of addresses, where there are any.

![The narrow disassembly as a list: each line has the address, the instruction and, on the right, the line in the source. The line at $081B (jmp back, source line 55) is highlighted; labels such as back:, irq_handler:, next_color: and clear_text: appear as headings between the lines.](bild:debug-disassembler "The disassembly next to the source: address, instruction and source line; labels as headings.")

The **disassembly** shows the **machine code from the program counter on**, as the CPU sees it: breakpoint button, address, bytes, instruction and, on the right, the number of cycles (a `+` after it means: possibly one cycle more). When the disassembly sits next to the source (**Code + Disassembly**), it is narrow: bytes and cycles are left out, and the source line is shown on the right instead (as in the picture below). In addition:

- On the right in the line of the PC is the link `file:line`; a click jumps to this line in the source.
- The **round button** at the left edge of each line is a breakpoint for the address of this line: A click sets it (it turns red), a second click removes it.
- If labels from your source text are at an address, you see them in front of the instruction (`next_color:`).
- Instructions that are not part of the official instruction set at all are shown in a different color.

### The call chain

At the top left of the list is the **Call chain**: the subroutines the program is currently in; the top level (0) is the place of the stop. A click on a level shows in the source view the line of the call there, marked "returns here"; **Back to PC** returns to the stop. VintageCoder guesses the chain from the return addresses on the stack: a `JSR` must precede the target. A value pushed by hand (`PHA`) or a jump table using `RTS` therefore does not show up as a call. If the device has no stack pointer, it says "Call chain – not available".

## The registers

The box **CPU** in the right side column shows the state of the CPU; whether the session is paused or running is shown in the header. While the program runs, it says "The program is running. Stopping shows registers, disassembly and memory."

![The CPU box in the side column: PC $081B, A $1B, X $00, Y $00 and SP $F6, below it the flag bar n, v, -, b, d, i, z, c with the flags b and i highlighted, a line of raw values and the stack from $01F7 to $01FD.](bild:debug-register "The CPU box with registers, flags and stack.")

- **PC**: address of the next instruction (the one that is *not yet* run).
- **A**, **X**, **Y**: the calculation registers.
- **SP**: the stack pointer (the stack is on page 1, so from `$0100`).
- The **flags** N V B D I Z C as a bar of boxes. A flag that is set is highlighted. The bar is display only; a click changes nothing in the emulator.
- Each register is shown as a hex value in a field. If a value changed in the last step, its field is highlighted; a changed flag has an outline.
- With some emulators, further values are added, for example the raster position (with VICE).

Below it, the **Stack** shows the bytes that are on the stack, each with its address (`$01FF` at the bottom, the value pushed last at the top). If it is empty, it says "Stack empty". The **Stack** tab in the tray is more detailed (see "The memory and the stack").

### The chips

In the right side column is the box **Chips**. For your target system, it lists the components (for example the video chip or the sound chip) as check boxes. If you tick one, a window with the **registers of this chip** appears below it: address, name and current value (`$..`). If you move the mouse over a register, you see its description. The values are updated at every stop; while the program is running, the values read last are shown. If your target system has no chip description, it says "There is no chip description for this target system."

## The memory and the stack

Below the source is the **tray** with the tabs **Memory** and **Stack**. The arrow in its header collapses and expands it. Below 700 pixels of window height (the interface zoom counts) it starts collapsed so that the source has room; if you collapse or expand it yourself, your choice holds until the program ends.

The **Memory** tab shows the main memory of the computer. The header names the start address. Each line has the address, 16 bytes in hex and, on the right, the same bytes as characters.

![The tray below the source with the tabs 'Memory' (selected) and 'Stack' and the address $0400; on the right the switch 'Follow', the field 'Address or symbol' and the button 'Show'. Below it a hex dump from 0400 to 0480 with 16 bytes per row, all 20 (spaces).](bild:debug-speicher "The tray with the Memory tab: address and 16 bytes in hex on each line.")

1. In the field **Address or symbol**, enter a hex number, for example `00FB`, or a name from your program (`COUNTER`), and press Enter (or click **Show**).
2. Run a step or press **Continue** to the next stop: Bytes that have changed *since the previous stop* are colored and bold. This way you see at a glance what your program has changed.

The switch **Follow** lets the memory **follow the accesses**: it jumps to the address that the next instruction reads or writes (above it, for example, "next access: writes $D020") and highlights the byte. If you enter an address yourself, **Follow** switches off. Accesses can be computed from the registers; on devices without registers, **Follow** is locked. Pointer accesses such as `lda ($fb),y` are resolved through the pointer.

In the box **Accesses** in the side column, VintageCoder remembers the memory accesses of your own steps (`R` for read, `W` for write, with the address). Like the values at the source lines, they belong to the session.

The **Stack** tab shows the bytes on the stack in sections: address, the bytes and their **meaning**. If a return address is there, its target is shown with its name next to it, marked "JSR checked" (a `JSR` precedes the target), "System start" or "unclear". The reading is a guess: values pushed by hand and `RTS` jump tables show up as "unclear", not as a call.

There is no button for scrolling and no right-click on the lines in the memory; just enter the next address. You see the content of *your program file* (not of the running computer) further below in the hex view, and the layout of your built program in the memory map.

## Watch

In the section **Watch**, you create **expressions** that VintageCoder calculates again at *every* stop. This way you do not have to look into memory all the time.

1. Click the plus (**Add watch**) and type an expression in the field **Expression, address or symbol**, for example `a`, `x + 1`, `[$d020]` or `[COUNTER]`.
2. Press Enter or click **Add**.
3. Step by step (F11), you see how the value changes. It is shown in hexadecimal and in decimal, for example `$05 · 5`.

![The left column of the Debug area with the call chain (one level: back, programmtest.asm:55), breakpoints (none yet) and watch. Under watch are the expressions a, x and $d020 with the values '$1B - 27', '$00 - 0' and '$F0 - 240', each with a button to remove it; next to the heading is a plus to add one.](bild:debug-beobachten "The left column with the watch section: three expressions with their values in hexadecimal and decimal.")

You can also create expressions before the start of the session; they then apply at the next start. As long as there is nothing to show, "…" is there. These are allowed in expressions:

| What | Notation |
|---|---|
| Registers | `a`, `x`, `y`, `sp`, `pc`, `p` |
| Flags | `fn`, `fv`, `fb`, `fd`, `fi`, `fz`, `fc` |
| Memory | `[$d020]` or `peek($d020)`; a word with `peekw($fffe)` |
| Raster position | `lin` (line), `cyc` (cycle) |
| Names from your program | for example `[COUNTER]` (labels and constants of the last build) |

Operators work as in C (`==`, `!=`, `<`, `>`, `&&`, `||`, `&`, `|`). Comparisons bind more strongly than `&` and `|`; if in doubt, use parentheses, for example `(x & 15) == 5 && fc`. If an expression is invalid, the error message appears in its place. With the **x** next to the expression, you remove it.

## Snapshot

You have a program that puts something nice on the screen, and you want to take a character set or sprites from it into your project? The **Snapshot** (button **Snapshot ...** in the header of the Debug area) reads the current screen, the character set and the active sprites from the paused machine and stores them as files in the project (under `graphics/snapshot/`). This works for the C64 and the Atari 8-bit.

1. Pause the program at the place you want to capture (breakpoint or **Pause**) and click **Snapshot ...** in the header. A dialog opens. If the program is running, it says "A snapshot works only while the program is stopped."
2. Click **Detect what is in memory**. VintageCoder detects from the hardware registers where the screen and the character set are, and shows the mode, the screen address, the character set (address, in ROM or unknown, "multicolor" if applicable) and the number of sprites. Notes on the detection are below it.
3. Switch on what should be saved: **Include sprites** and **Build tiles from the screen**. If the character set is in ROM, there is also **Fetch charset from ROM**.
4. Enter a **Name of the snapshot** (only letters, digits, `_` and `-`) and click **Save as files**.

![The 'Snapshot' dialog after detection: text - VIC bank 0 ($0000-$3FFF) - screen at $0400, charset in ROM, 0 sprites; the switches 'Include sprites' (on), 'Build tiles from the screen' and 'Fetch charset from ROM' (off), a name field with 'snapshot' and the button 'Save as files'.](bild:debug-momentaufnahme "A snapshot saves screen, character set and sprites from the stopped program.")

Depending on your choice, this creates a screen (`.vcscreen`), a character set (`.vcchar`), sprites (`.vcsprite`) and a tile set (`_tiles.vctiles`). Bitmap modes and ANTIC modes other than mode 2 are not possible.

> **Info:** A preview and changing the detected addresses do not exist.

> **Caution:** The standard fonts of the computers belong to the manufacturers. Do not check a character set saved this way into a public repository.

## The image of the emulator

The box **Screen** in the right side column shows the **image of the emulator directly in VintageCoder**, small next to the source. This works for VICE systems (C64, C128, Plus/4, VIC-20) and for the Atari with Fujisan, not with atari800, MEGA65 or Ultimate; there it says "No picture from this device" (the view **Picture** is then locked). The machine panel also shows a smaller single image.

![The Screen box of the side column with the picture of the stopped game, the beam note 'Beam: line 0 - cycle 2', the buttons 'Refresh picture', 'Enlarge' and 'More' and the switch 'Show beam'.](bild:live-bild "The Screen box shows the emulator picture next to the source.")

- **Refresh picture** gets the image immediately. As long as there is none yet, it says "No picture yet. "Refresh picture" fetches one." If the program is running, the picture is the one from the last stop.
- **Enlarge** (or the view **Picture** in the toolbar) shows the picture large in the middle; **Esc** or **Shrink** leads back.
- **Show beam** draws the raster beam, that is the line and cycle where the stop happened. This works only for the C64 with VICE 3.10 (PAL); otherwise it says why not.
- **More** opens further settings:
  - **Refresh at every stop**: VintageCoder gets the image by itself at every stop (breakpoint, single step, pause). So you see exactly the state in which the machine stands.
  - **Live (slow motion)**: VintageCoder stops the machine briefly every few milliseconds, gets the image and continues. The machine runs at about 40 to 80 percent of its speed and without sound. This is not meant for playing, but it is enough for watching changes.
  - **Follow the current line** (on by default, works only together with "Live (slow motion)"): in the same short stop in which VintageCoder gets the image, it reads the program counter. The views **Code** and **Code + Disassembly** mark the place with a **dashed frame**, without a bar and without a fill, so you do not mistake it for a stop. It is a **sample per image**, not tracking: the mark jumps, does not show every instruction, and the registers stay empty. If the place is in another file than the one shown, the source stays and the line above the source names file and line; without a source line, for example in the KERNAL, it names the program counter. Reading costs about 0.2 milliseconds in the stop and does not noticeably slow the machine further. This works with VICE. For devices that do not deliver the program counter with the image, and in the BASIC debugger, the switch is locked; the reason is shown below it.
  - **Picture source**: If there are several sources (with the C128 **VIC-II** with 40 columns and **VDC** with 80 columns), you choose them in a selection list.
  - **Send text to the emulator** writes text into the keyboard buffer of the emulator, for example `RUN`. Enter or **Send** sends it. Nothing but text is passed on: keyboard and joystick do not go to the emulator.

![The debugger in slow motion: above the source it says 'Slow motion: sample, not a stop', and line 125 `lda #0` is marked with a dashed frame. On the Screen card on the right the switches 'Show beam', 'Refresh at every stop', 'Live (slow motion)' and 'Follow the current line' are on.](bild:debug-zeitlupe "In slow motion a dashed frame shows the line the processor is executing at the moment of the sample.")

In the large view, the box **Under the pointer** (or **Chosen point**, if you hold a point with Enter) shows what is at that place in the picture: the cell (column and row), the character code, the color byte, the address in screen memory and in color RAM, the character shape, the mode of the video chip and the sprites there. **Stop when someone changes this** sets a breakpoint on the write accesses, **Show in memory** jumps to the Memory tab. You point with the mouse and choose with the arrow keys. This information exists only for the **C64 with VICE 3.10 (PAL)** and only while the program is stopped; it reads the state of now, and if your program changes the picture in mid-frame (raster splits, sprite multiplexer), the match can differ.

> **Info:** The user interface cannot save the image as PNG, copy it to the clipboard or set it as a project image.

## Time: Look back and cycles

Both read the **CPU history** of VICE: the last instructions with registers, cycle counter and instruction bytes. This exists only with **VICE from version 3.10**; with an older VICE and with all other devices, **Look back**, the view **Cycles** and the box **Cycles** are locked and give the reason (with a VICE that is too old, a button leads to the setup of the emulators). Everything else in the debugger then works as usual. If the VICE version cannot be determined, the functions stay open and point this out. The history is read only at a stop, never while the program runs. VICE remembers at most as many instructions as its setting `MonitorChisLines` says (default 8192); VintageCoder shows the size in the interface.

### Look back

The button **Look back** (group **Steps**, **Cmd/Ctrl+Alt+R**) opens the tab **History** in the tray with the last instructions, newest on top. You choose an instruction with a click, with the arrow keys (Page up and Page down jump by ten) or with the slider; **Home** goes back to the stop.

> **Important:** The look back is **only a look into the past**. Registers and instructions are those from back then, memory and picture are those from now. Nothing is rewound and nothing is changed; the program cannot run backwards.

The source marks the line of the chosen instruction ("Look back"), the box **CPU back then** in the side column shows the registers before the instruction and below them what the instruction changed (for example `A $80 → $00 · Z 0 → 1`). If the instruction is outside your program (ROM or KERNAL), there is no source line. The box **Screen** is called "Screen (now)" during the look back. **Esc** goes back to now first and then closes the look back; a step or a new stop starts at the stop again. There is no look back for BASIC programs.

### Cycles

The view **Cycles** (group **View**) shows how many cycles each routine used in the loaded history: instructions, cycles and raster lines (of 63 cycles) at the top, below them a bar with the largest routines and the table with calls, cycles, lines and share. A click on a routine jumps to the source. The cycles of an instruction count towards the routine it is in, so an interrupt appears as a line of its own. With **Cycles at the line**, the cycles are also shown at the source lines.

The box **Cycles** in the side column gives the cycles **since the previous stop** and the cycle counter. The last instruction before the stop counts with its table cycles; jumps and page crossings can take 1 or 2 cycles more. How much of a frame the history covers is shown in the view; VICE remembers only its buffer.

## The debugger in its own window

On a second screen you have more room: the debugger and the source can each get a window of their own.

- **Debugger window:** The button **Open in own window** at the far right in the header of the debug view, **Cmd/Ctrl+Alt+A** in the debug view, or dragging the title in the header out with the mouse detaches the **whole debug view** into a window of its own. There, the same place has **Back to the main window**. In the main window, a note "Debugger is in its own window" takes its place, with the state of the session and the buttons **Show window** and **Back to the main window**.
- **Code window:** With the same button at the right of the editor's tab bar, **Cmd/Ctrl+Alt+A** or the entry in the context menu of the tab, you move the active tab into a Code window of its own. Each text file lies in exactly one of the two windows; a file that is open in the other one opens there.

Together this looks like this: in the Code window you set breakpoints and write, and in the debugger window next to it you steer the session.

![The detached code window: a window of its own with the tab jumprun.asm, the assembler source with line numbers and fold arrows, a button at the top right that brings the code back into the main window, and a narrow footer with 'Line 1, column 1 - Assembler - LF - UTF-8 - No problems'.](bild:code-fenster "The code editor in a window of its own, for example on a second screen.")

![The detached debug window: at the top 'Stopped at $080D' with the buttons 'Snapshot ...' and 'Stop debugging', below it the debug bar with Continue, Pause, Stop, Over, Into, Out and Look back. On the left are the call chain, breakpoints and watch (a, x, $d020), in the middle the source with line 69 highlighted and the memory view, on the right the cards Screen, Cycles and CPU. A button at the top right brings the window back.](bild:debugger-fenster "The debugger in a window of its own; the main window stays free for the editor.")

- **The session belongs to VintageCoder, not to the window.** If you close the debugger window, the session goes on; the view returns to the main window with its state (view, watches, look back). After a restart, the window does not open by itself.
- **Breakpoints and step values belong to both windows together.** A breakpoint that you set in the debugger appears in the Code window or in the editor and the other way round. The values at the source lines and the accesses of your steps (the **step values**) also belong to the session: a step from the main window and one from the debugger window behave the same, and the values stay put when you open or close the window. There is no input field for them; they come from your steps.
- **Steps work from every window.** F6, F10 and the other debug keys always go to the session; no window brings itself to the front. Build and start run in the main window, even if you trigger them in the Code window; if the debugger window is open, the session shows itself there.
- **The machine panel** in the main window then shows only the **short state** ("Running", "Halted at $0AAE", with BASIC "Stopped at line 120", "Ended" or "No session") and the button **Show Debugger window**. Registers, flags and picture are in the debugger window.
- **F1** opens the help in the help window, which, like the windows above, can be placed on a second screen. From the Code window, F1 opens it with the word under the cursor.

> **Info:** The debugger window is at least 900 × 600; VintageCoder remembers size and position. If you change or close the project, the session ends, as without a window of its own.

## Examine a test in the debugger

If a test fails, you can examine it in the debugger: In the panel **Tests**, select the test and click **Debug this test** (see [Automatic testing](kapitel:tests)). VintageCoder prepares the test by itself (without building again) and opens a session that is paused at the start of the test. The toolbar then also shows **Test session**.

## The memory map

The **memory map** has nothing to do with the running program; it shows you the memory of *your built program*. You find it under **Data > Memory**. Important: It works with the result of the **last build**. Without a build, it says "Nothing built yet. The map comes from the last build. Build first (F7)."

![The 'Data' area with the 'Memory' page: the areas (Zero page, Stack, BASIC, ROM, I/O, free (RAM)) on the left, a matrix of 16 by 16 squares colored by type in the middle, and on the right the details of the selected page $08 with checks and the choice of processor port.](bild:memory-map "Example view: the memory map with 256 pages colored by type and the details of the selected page.")

- The **map** in the middle consists of 16 by 16 cells, each stands for a page of 256 bytes. To the left of each row is its start address (`$0000`, `$1000` to `$F000`). The colors show the purpose (for example zero page, stack, screen, sprites, character set, music, I/O, ROM, BASIC, free); a bar in the cell shows how much of it your program uses.
- **Filter** above the map: **All**, **Program**, **RAM**, **ROM**, **I/O**. Everything that does not match is faded.
- With the **arrow keys**, you choose a page; a click works too.
- On the left are the **Areas** (a click jumps to the first page of this kind) and the **Program**: how many bytes it uses and how much RAM is free.
- On the right, **Page $…** (the selected page) shows the address, the type of memory, how many bytes your program uses there, the symbols on the page and the source lines (a click jumps into the editor).
- Under **Checks**, there are notes with a sign for the severity (a check mark for OK, a dot for information, a warning sign for a warning, a cross for an error): overlaps, whether the stack is free, how much zero page your program uses.
- With the C64, C128 and Atari 800 XL/XE, the bank switching at the bottom right switches the view (for example on the C64 "$37 Default (BASIC, I/O, KERNAL)" or "$30 All RAM"). Above the list is the register with its address.

The reference describes everything else: [Memory map](hilfe:memmap).

## The hex view

The **hex view** (**Data > Hex**) shows you the content of a binary file of your project byte by byte, for example a built program. It is **read only**; it never changes a file.

![The area 'Data' with the page 'Hex'. On the left the list BINARY FILES with jumprun.prg selected, in the middle a hex dump of the file with addresses, byte values and a text column, above it '16 bytes' and '8 bytes', and 'Read only' at the bottom. On the right the cards SEARCH, FILE (name, size, load address $0801) and SELECTION.](bild:hex-ansicht "The hex view shows a binary file byte by byte, read only.")

1. On the left under **Binary files**, choose a file. If there is none, it says "No binary files in the project." In the file tree, you can also open a file with the entry **View as hex (read only)**.
2. In the middle are the address (ADR), the bytes and, on the right, the text. A click on a byte selects it; with the Shift key held down or by dragging, you select several. The arrow keys, Page Up, Page Down, Home and End also work.
3. On the right, **Selection** shows the chosen range and **Interpreted as** shows the first byte (decimal, hexadecimal, binary), the word of two bytes (low byte first, as on the 6502) and the text. For program files, the **Load address** is also shown, and for the selection the memory address where the byte is after loading.
4. In the field **Search**, you enter bytes (`$A9 00`) or text; **Search** jumps to the next hit, or reports "Nothing found."
5. With **16 bytes** or **8 bytes**, you set how many bytes are in one row. The view reads large files page by page (4 KB per page) and at most the first 4 MiB; the arrow buttons next to the page number on the right page through.
6. **Open in the default program** opens the file in the program that your operating system provides for it.

## The register designer

Hardware registers have bit layouts that few people know by heart: which bit of `$D011` switches on bitmap mode? The **register designer** (**Data > Registers**) takes that off your hands. You set the bits of a register with switches, choice lists, sliders and color fields, and next to it the matching **assembler or BASIC code** appears, which you can insert into the editor. It generates code, takes over constant register accesses from your source and does not write into a running program. What the registers of a running program contain is shown by the Debug section (see above, [The chips](kapitel:debugger)).

![The area 'Data' with the page 'Registers': on the left the register list of the VIC-II chip, in the middle the bit boxes and fields of the selected register, on the right the cards 'Output' with the generated code, 'Target' and 'Comparison'.](bild:register-designer "The register designer generates code for hardware registers.")

Which chips you see depends on the target system of your project:

| Target system | Chips |
|---|---|
| C64, C128 | VIC-II, SID, CIA 1, CIA 2 |
| Atari 800 XL / XE | ANTIC, GTIA, POKEY |
| Plus/4, C16 | TED |
| VIC-20 | VIC-I |
| MEGA65 | VIC-II, VIC-IV, SID, CIA 1, CIA 2 |

For other systems, for example the PET, the view shows "No register data for this target".

> **Important:** The register data has been compared with data sheets and manuals, but not every field is backed by a source. Single details of TED, VIC-I and VIC-IV have not been confirmed. The designer marks such places with the warning "Not checked against the source", a single field with the mark "not checked". Check them on the machine or in the emulator before you rely on them.

### Step by step: border color and bitmap mode on the C64

1. Open a C64 project and switch to **Data > Registers**. The **Chip** VIC-II is chosen in the toolbar.
2. On the left in the list, choose the register `border` (`$D020`). The list is grouped; the search field finds registers by name, address or text.
3. Choose a color in the register's color field. At the top you see the hex, decimal and binary value; on the right in the **Output** box the code appears, for example `lda #%00000110` and `sta vic2.border`, below it the size in bytes and cycles. A dot after the name in the list shows that you changed the register.
4. Choose the register `ctrl1` (`$D011`) and switch on only the bit for bitmap mode. The output now has `lda vic2.ctrl1`, `ora #%00100000` and `sta vic2.ctrl1`: the designer changes only this bit and leaves the others as they are (switch **Keep other bits**).
5. In the **Code** section, open an `.asm` file, put the cursor in the line you want and return to **Data > Registers**. The **Target** box shows the file. A click on **Insert into editor** puts the code before the line with the cursor. With Cmd/Ctrl+Z you take it back in the editor. **Copy** puts the code on the clipboard instead.

### What you can set

- **Only chosen bits:** A bit goes into the code only once you set it yourself; the other bits stay untouched. If you enter the value as a whole (`$3B`, `0x3B`, `%00111011` or decimal), the whole byte applies. **Reset** removes a register from the code, **Reset all registers** (menu "...") removes all of them.
- **Output type:** **Assembler** or **BASIC**. For assembler you choose the **Variant** (**Single**, **With constants**, **Table with loop**, **Routine with rts**), the notation of the **Numbers** and whether the code uses the **register name** (`vic2.ctrl1`) instead of the hex address. BASIC has **Single**, **With variable**, **Routine with rts** (a subroutine for `gosub`) and **Inline assembler (#asm)**; the dialect follows the target system.
- **Colors and wide values:** On the Atari and the TED you choose hue and luminance in a color table. Values across several registers, such as the X position of a sprite, are set as a **Combined value**.
- **Atari:** By default the code writes the operating system's shadow registers (switch **Write the shadow**).
- **MEGA65:** Before VIC-IV registers the code writes the key sequence (switch **Unlock VIC-IV**).
- **Care with side effects:** Registers whose reading clears something are never read back by the designer; it writes an absolute value instead (the bits you did not choose get the default value from the data, and a note below the code says so). Registers marked as locked are not generated until you switch on **Generate locked registers**.
- **Remembered:** Output type, variant, number notation, **Comments**, **Register names**, **Keep other bits**, **Write the shadow** and **Unlock VIC-IV** stay the way you last chose them, also after a restart and in every project. VintageCoder does not remember **Generate locked registers**. The register values you set stay as long as VintageCoder runs and the project is open; they are not saved in the project.

### Taking values over from the source

Put the cursor on a register access (or select several lines) and choose **Edit registers from the source in the designer** in the context menu. Only accesses with fixed values are recognized; computed values are reported, not guessed. If the value is one number in exactly one place, **Replace in source** in the **Comparison** box writes the new value there.

### Hover in the editor

The register data also helps you in the editor: when you point at a register or a register address in an assembler file, the card shows the bit fields, the default value and the source. If a matching `lda #...` stands directly before a `sta`, it breaks the value down into its fields. In BASIC this works for addresses after `poke`.

The reference describes everything else: [Register designer](hilfe:registers).

## The live image (Ultimate 64)

> **Info:** The user interface does not show a live picture of the Ultimate 64 in this version. On the command line, `vcc streams shot --host <address> --out bild.png` saves a single picture. Running, viewing memory and tests over the network are described in the chapter [Real hardware](kapitel:hardware).

## Common problems

| Problem | Cause and solution |
|---|---|
| Nothing happens after F6 | The build failed: Look in the **Problems** tab. Or the run target cannot debug (F6 is then gray and the Debug area gives the reason): choose another run target in the header. Or a debug session is already running: end it with **Stop debugging** (Shift+F5). Otherwise F6 takes you back to the Debug area. |
| Registers, disassembly and memory are empty | The emulator is running. Press **Debug: Pause** (Alt+F6) or set a breakpoint. |
| The breakpoint is never hit | The line is not reached, or you changed the source text after the build: build again. With atari800, only one breakpoint at a time works. |
| The single step does not work | The emulator does not support the step in this situation; the note below the toolbar gives the reason. |
| An expression shows "unknown" | Check the spelling and the names. The error message is below it. Use parentheses with `&` and `|`. |
| **Step out** stops after ten seconds | There was no return. Set a breakpoint on the `RTS` of the subroutine. |
| The view Picture is gray or shows no picture | Your system does not provide one (atari800, MEGA65, Ultimate), or none has been fetched yet: **Refresh picture**. |
| Look back, Cycles or the kind Raster line are gray | They need VICE from 3.10; with another device they do not exist. The tooltip on the button gives the reason. The raster line also exists only for the C64. |
| A breakpoint says "This session only" | Its file is not part of the project. It applies until the end of the session and is not remembered. |

## What next?

- Check your program automatically instead of by hand: [Automatic testing](kapitel:tests).
- Everything about the special features of your target system: [Target systems compared](kapitel:systeme).
- The layout of your program and the hex view are described earlier in this chapter; you find more about the areas in [The user interface](kapitel:oberflaeche).
- All keys at a glance: [Keyboard shortcuts, FAQ, troubleshooting](kapitel:kuerzel-faq).
- For looking things up: [Debugger](hilfe:debugger), [Breakpoints](hilfe:breakpoints), [Memory map](hilfe:memmap), [Register designer](hilfe:registers).
