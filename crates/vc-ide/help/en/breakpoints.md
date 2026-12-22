# Breakpoints

The **Breakpoints** list on the left in the **Debug** section shows all points of the session with type (Execute, Read, Write, Access), address or range, condition (`if ...`), hits to ignore (**Ignore N**) and hits so far (**Hits N**, passed-over ones included). With **Access**, reading and writing count separately (one `inc` counts twice). The hit count is shown only where it is proven to be right (VICE and atari800, there only for the point that is actually set); it is missing with Fujisan and on the MEGA65. A ✕ removes a point. Breakpoints from the editor appear pale with the mark **Editor** and `file:line` next to them.

## Execution
Click in the margin next to the line number in the source, or put the cursor in the line and press **F9** (menu **Edit > Toggle breakpoint**). In the disassembly, a click on the round button in front of a line sets a point. Breakpoints in the editor apply even before you run; VintageCoder maps them to an address using the line mapping of the last build. **Debug: Run to here** (menu **Project > Debug**) sets a one-time point on the line at the cursor and continues running.

## Condition, ignore and data breakpoints
Below the list, a form creates points:

- **Kind of point:** **Execute**, **Read**, **Write** or **Access**. The last three are data breakpoints (VICE; on the MEGA65 only **Write**, emulated by single-stepping and very slow) and cannot be chosen otherwise. You set up a write watch here (kind **Write**), not under **Watch**; on the MEGA65 it stops at the instruction that **changes** the value.
- **Address:** hexadecimal (`$D020`, `0x0400`, `D020`) or a symbol of your program such as `start`.
- **End (for a range):** only for data breakpoints; empty means a single address.
- **Condition:** an expression, for example `a == 5`; the point stops only if it is true.
- **Ignore:** skips the first N hits.
- **Add** creates the point. An error in the condition appears as a red message below the list.

## Raster line (VICE 3.10 or newer, C64)
The kind **Raster line** stops when the beam of the VIC-II is in the chosen line (0 to 311 on PAL and PAL-N, 0 to 262 on NTSC, 0 to 261 on old NTSC; the limit is shown in the field). With **From cycle** (0 to 62 on PAL, 0 to 64 on NTSC and PAL-N, 0 to 63 on old NTSC; the limit is shown in the field, too) the point waits until that cycle of the line. **Important:** the emulator checks the line only **per instruction**. The point therefore stops at the first instruction that runs in that line (with a cycle: the first one that starts from that cycle on), not cycle-exact, and at most once per frame. There is only one raster point; a new one replaces the old one. Condition and **Ignore** apply in addition. Which line the stopped instruction belongs to is what the emulator reports; the line is shown in the box **Beam** at the stop. Only **VICE x64sc 3.10 on macOS** is measured (PAL, NTSC, old NTSC and PAL-N: exactly one stop per frame); Linux and Windows are not measured, nor are x128, xplus4 and xvic, which stay locked; with older VICE versions (3.9 crashes on conditional points) and other devices the kind is locked and names the reason. The command **Debug: Breakpoint on raster line …** opens the form.

## Expressions
The same expression language applies to **Watch**, to conditions and in the tests:
```
a == $10
(x & 15) == 5 && fc
[$d020] != 3
peekw($fffe) == $ea31
lin > 100
```
Available: registers `a x y sp pc p`, flags `fn fv fb fd fi fz fc`, `lin`/`cyc` (raster position), memory `[adr]` / `peek()` / `peekw()`, symbols of the last build. Operators as in C - comparisons bind more strongly than `&` and `|`, so use parentheses if in doubt. A syntax error is reported immediately; a runtime error stops the program.

Note: the app evaluates conditions after every stop and continues running if they are not true - at places that are hit very often, this takes time. atari800 supports only one execution breakpoint.
