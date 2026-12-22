# Debugging BASIC

> **Experimental.** The BASIC debugger has been built and measured only for the C64, BASIC V2 and VICE 3.10 on macOS. Its use has not been checked by hand yet, and other systems or versions have not been examined. Errors are possible; the debugger's assembler view is not affected.

A BASIC V2 program for the **C64** can be followed statement by statement with **VICE**: **F6** builds and starts it like an assembler program (see [Debugger](help:debugger)). The BASIC view exists only for the C64 with VICE; for other target systems and devices the debugger works at machine level and tells you why.

## Stopping and stepping
- Set **breakpoints** on a source line as usual (editor or debugger, also while the program runs). The program stops at the first statement of the line.
- **Step into** runs one statement, **Step over** treats a `GOSUB` as a whole, **Step out** runs until the `RETURN` of the innermost subroutine.
- The switch **Statement | Line** decides whether a step covers one statement or the whole line.
- The debugger skips empty statements (`::`) and the lines of a DATA loader (`#include … loader`).
- **Pause** can land in the middle of a statement, for example while waiting at `INPUT`; the header says so.
- While your own machine code runs (`SYS`, `#asm`), the disassembly is added and steps apply to instructions.

## Conditions and ignore counts
In the **Breakpoints** list **+** can also add a point by **BASIC line**; the pen on an existing point changes it. Condition and ignore count apply to the running session.

- **Condition:** write it as after `IF`, for example `i>=50 and s>1000` or `n$="x" and f(2)=i`. The program stops only if it is true; empty means always.
- **Ignore:** skips the first N passes of the line. Only then is the condition checked.
- **Hits:** the list shows **Hits N** for each point: how often the line has been reached so far, passed-over times included. A new condition or ignore count starts from zero.
- **You can use:** numbers, strings in `"…"`, variables and array elements (also the long names of `#longnames`), `+ - * / ^`, comparisons, `and`, `or`, `not` and the functions `len`, `left$`, `right$`, `mid$`, `asc`, `abs`, `int`, `sgn`, `peek`. `FN`, `TI`, `ST` and the other functions do not work.
- Checked when you add it: the variable must occur in the program, numbers and strings must not be mixed. If it does not exist yet at the stop, it counts as 0 or empty, as in BASIC.
- Upper and lower case in strings only matters if your program itself uses capital letters in strings.
- If the condition cannot be evaluated at a stop (for example division by 0), the program stops and the message appears below the list.
- **Speed:** the emulator stops on every pass of the line, even if it then continues. A little over 20 ms per pass has been measured (VICE 3.10, macOS): a loop with 1000 passes takes more than 20 seconds. Do not put such points into the innermost loop. The C64 clock `TI` does not advance during the stops.

## What you see (read only)
- **Call chain:** the open `GOSUB` and `FOR` with line and statement; a click shows the place in the source.
- **Variables:** name, type and value; arrays as a grid, strings with length and location. Values changed since the previous stop carry a dot. Values cannot be edited.
- **History:** the statements of the stops so far, newest first.
- **Memory** and **Stack** as with assembler.

## Limits
- The BASIC view has been tested with VICE 3.10 on macOS; other versions and systems have not been measured.
- The C64 BASIC ROM is recognised. If it is unknown, the debugger stays at machine level. If only the breakpoint location matches, variables and call chain are marked as an interpretation.
- If the program changes itself (`NEW`, `LOAD`, lines you type), the source lines no longer match; the debugger reports the difference.
- Programs that switch off the BASIC ROM do not stop during that time.
- Watching BASIC expressions and editing variables are not available yet.
