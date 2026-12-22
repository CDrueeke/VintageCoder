---
id: basic-debugger
titel: Debugging BASIC
reihenfolge: 9
stufe: Advanced
zeit: 20 minutes
siehe_auch: [basic, debugger]
referenz: [basic-debug, debugger]
teil: Part III: Checking
i18n_status: maschinell
i18n_quelle: ca17e5c1fe9b
---

# Debugging BASIC

**Goal:** You learn to follow a BASIC program for the C64 statement by statement, to read its variables and to stop exactly where a condition is true.

> **Info:** The BASIC debugger is **experimental**: it has been built and measured only for the C64, BASIC V2 and VICE 3.10 on macOS. Its use has not been checked by hand yet, and other systems or versions have not been examined. The debugger's assembler view is not affected.

The BASIC view exists for programs in **BASIC V2** on the **C64** with **VICE**. For other target systems and devices the debugger works at machine level and tells you why. How the **Debug** section is laid out in general is described in the chapter [The debugger](kapitel:debugger).

## What you need

- VICE (x64sc), set up as in the chapter [The debugger](kapitel:debugger). The BASIC view has been tested with VICE 3.10 on macOS; with older versions a note appears in the side column.
- The example **basic_debug**: open it from the start page under **All examples …**.

## The practice program

The program evaluates eight rounds of a game. The subroutine from line 1000 runs once per round:

```basic
10 dim p(7)
20 summe=0:best=0:runde=0
30 print "{clr}points per round"
40 for r=0 to 7
50 gosub 1000
60 next r
70 print "total:";summe
80 print "best:";best;"in round";runde
90 end
1000 rem ---
1010 p(r)=(r*37+11) and 63
1020 summe=summe+p(r)
1030 if p(r)>best then best=p(r):runde=r
1040 balken$=left$("************",p(r)/5)
1050 print r;p(r);balken$
1060 return
```

## Stopping and stepping

1. Click left of line **1020** in the source to set a breakpoint.
2. Press **F6**. The program is built, started and stops at the first statement of line 1020.
3. Press **F10** (step over): the statement has run and `summe` has a new value.
4. Press **Shift+F11** (step out): the subroutine runs up to the `RETURN` and the debugger stops behind the `GOSUB`.

The switch **Statement | Line** in the toolbar decides whether a step covers a single statement or the whole line. **Step into** (F11) follows a `GOSUB`, **Step over** (F10) runs it as a whole.

## What you see

- The **call chain** on the left shows the open `GOSUB` and `FOR`: here the subroutine and the loop over `r` with its current state.
- Under **Variables** you find name, type and value. The array `p` appears as a grid; what changed since the previous stop carries a dot.
- The **history** below the source lists the statements of the stops so far, newest first.

You can look at the values but not change them.

## Conditions and ignore counts

A breakpoint inside a loop often stops far more often than you need. That is what the condition and the ignore count are for.

1. In the **Breakpoints** list click the **pen** on the point of line 1020.
2. Enter `r=3 or p(r)>50` as **Condition** and click **Apply**.
3. Press **Alt+F5** (continue). The program stops again only in the round with `r=3`; `p(r)` is then 58 and `summe` is 80.

With **Ignore** you skip passes: with 4 and an empty condition the point stops only on the fifth pass after you apply it. A new point can also be added with **+** in the list: choose **BASIC line**, enter the line number and, if you like, a condition and ignore count. Condition and ignore count apply to the running session; after the next start only the breakpoints from the editor are there again.

Finally try a condition with a string: end the session, remove the breakpoint from line 1020, set one on line **1040** and press **F6**. Give the point the condition `best=58 and len(balken$)>5` with the pen and press **Alt+F5**: the debugger stops in the round with `r=4`.

This is how you write a condition:

- as after `IF`: numbers, strings in `"…"`, variables, array elements, `+ - * / ^`, comparisons, `and`, `or`, `not`
- the functions `len`, `left$`, `right$`, `mid$`, `asc`, `abs`, `int`, `sgn` and `peek`
- long names of `#longnames` exactly as in the source

`FN`, `TI`, `ST` and the other functions do not work. VintageCoder checks already when you add the point that the variables occur in the program and that the types fit. Upper and lower case in strings only matters if your program itself uses capital letters in strings. If a condition cannot be evaluated at a stop, for example because of a division by 0, the program stops and the message appears below the list.

> **Warning:** With a condition or ignore count the emulator stops briefly on **every** pass of the line. A little over 20 ms per pass has been measured (VICE 3.10, macOS), so 1000 passes take more than 20 seconds. Do not put such points into the innermost loop. The C64 clock `TI` does not advance during the stops.

## Limits

- Breakpoints apply to the first statement of a line.
- If the program changes itself (`NEW`, `LOAD`, lines you type), the source lines no longer match; the debugger reports the difference.
- Programs that switch off the BASIC ROM do not stop during that time.
- While your own machine code runs (`SYS`, `#asm`), the disassembly is added and steps apply to instructions.
- Watching BASIC expressions and editing variables are not available yet.

The short version for looking things up is in the help page [Debugging BASIC](hilfe:basic-debug).
