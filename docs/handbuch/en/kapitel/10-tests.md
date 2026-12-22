---
id: tests
titel: Automatic testing
reihenfolge: 10
stufe: Advanced
zeit: 30 minutes
siehe_auch: [debugger, bauen-starten, systeme]
referenz: [tests, debugger]
teil: Part III: Checking
i18n_status: maschinell
i18n_quelle: 90ee04bbe102
---

# Automatic testing

**Goal:** You write a small test file that checks your program automatically: Is it small enough? Does it access forbidden memory locations? Does a subroutine give the right result, and does it need too many cycles? You do not have to start and check by hand every time.

## What you need

- A project that builds without errors. We use the practice program `colorchange` from the chapter [The debugger](kapitel:debugger). You can also open the finished example `examples/c64/programmtest`.
- For the **static checks**, you do not need an emulator.
- For **tests in the emulator**, you need VICE (in the user interface they run with VICE only; `vcc test` also takes `atari800` and others, see [Tests with vcc test](hilfe:tests)).

## Overview

### Two kinds of checks

A test file has the extension **`.vctest`** and can contain both kinds:

- **Static checks** (`static`) look at the built program without running it: size, memory overlaps, zero-page use, cycles.
- **Tests in the emulator** (`tests`) call single subroutines with given start values and check the result. For this, VintageCoder starts VICE, writes your program into memory and calls the subroutine through a "trap" (a piece of code in free RAM).

Important: The tests check the **built** program. So build first (F7). The IDE reads `build/colorchange.prg` and the `.vcdbg` file next to it (it contains the names of your labels).

## Create a test file

1. In the sidebar (heading **Project**), click the icon **New file**. In the dialog **New file**, enter `colorchange.vctest` as the name and set the entry **No extension** under **Type**. Because the name already has an extension, VintageCoder should not add a second one. Click **Create**. There is no template for test files in the user interface yet.
2. The new file opens in the editor. Enter this text. It checks the practice program from the Debugger chapter:

```json
{
  "kind": "test", "target": "c64", "program": "build/colorchange.prg",
  "static": [
    { "check": "size", "max": 200 },
    { "check": "overlap" },
    { "check": "cycles", "label": "next_color", "max": 20 }
  ],
  "tests": [
    { "name": "next_color: 3 becomes 4",
      "setup": { "mem": { "$fb": 3 } },
      "call": "next_color",
      "expect": [ "[$fb] == 4", "a == 4", "([$d020] & 15) == 4" ] },
    { "name": "next_color: after 15 comes color 0 again",
      "setup": { "mem": { "$fb": 15 } },
      "call": "next_color",
      "expect": [ "[$fb] == 16", "a == 0", "fz" ],
      "cycles": { "max": 20 } }
  ]
}
```

What it says:

| Field | Meaning |
|---|---|
| `kind`, `target` | always `"test"`; the target system of the program |
| `program` | the built program file, relative to the test file |
| `static` | the static checks, each with `check` |
| `tests` | the tests in the emulator |
| `setup` | start values: `mem` (address to byte), the registers `a`, `x`, `y`, `sp`, `p` and the flags |
| `call` | the subroutine, as a label or address (with `"return": "rti"` for interrupt routines) |
| `expect` | expressions that must be **true** after the call |
| `cycles` | cycle budget: how long the call may take at most |

In the expressions are the registers (`a x y`), the flags (`fz fc` ...), the memory (`[address]`) and the names from your program. The flag name alone means "set"; with an exclamation mark in front, it means "not set" (`!fc`).

> **Tip:** Each test must prepare everything it needs by itself. Between the tests, the IDE rewrites only the program and data, but not the zero page, the screen or the chip registers. The main program does not run: what it sets at startup belongs in the `setup`. The defaults are `sp=$FF` and cleared flags (only I set).

> **Caution:** A test without `expect` and without `cycles` is an error ("checks nothing").

## Run tests

The tests run in the **tray** below the editor in the **Tests** tab.

![The code editor with the file programmtest.asm. Below the editor the tray is open on the tab 'Tests': buttons 'Run all' and 'Failed', the choice 'Target' set to 'VICE x64sc', a filter field, the checkbox 'errors only' and the text '8 of 20 passed'. Below that are the static checks with green dots and the word 'passed'.](bild:tests-panel "The 'Tests' tab in the tray with the list of checks and their results.")

1. Open the tray with **Cmd/Ctrl+J** and click the **Tests** tab. Or press **Alt+F8** (menu **Project > Run tests**): This opens the tab and runs all tests.
2. The bar at the top of the tab has these controls: the button **Run all** (during the run also **Cancel**), the button **Failed** (repeats only the failed tests), the selection **Target**, the field **Filter tests ...** and the check box **errors only**. Next to them on the right is the summary, for example "3 of 5 passed".
3. On the left is the list of tests, sorted by test file. On the right are the details of the selected test.

With **Target** you decide where the tests run. The selection offers:

- **Static checks only**: only the static checks, fast and without an emulator.
- **VICE ...**: the tests in the emulator as well.

> **Info:** Tests on real hardware (Ultimate 64) and the cycle measurement through the Ultimate do not exist in the user interface yet. They run on the command line (see below).

You can do the first check right away: build with **F7**, set **Target** to *Static checks only* and click **Run all**. The three static checks run, and all of them pass:

```
OK  Size all segments <= 200  $20 (32 bytes)
OK  No segment overlap  1 segments
OK  Cycles next_color <= 20  20  [colorchange.asm:18]
```

The tests in the emulator are reported as "skipped", with the reason "needs the emulator". Set **Target** to VICE to run them.

### Read the results

Each test has a state:

| State | Meaning |
|---|---|
| **passed** | all expectations are met; the measured value (for example the cycles) is shown with it |
| **failed** | an expectation is wrong; the message names the left and right side of the comparison |
| **note** | a cycle budget is exceeded, but this does not count as an error (`level: hint`) |
| **timed out** | the trap was not reached in time (`timeoutMs`) |
| **skipped** | the test cannot run here; the reason is shown with it |

Click a test: on the right in the tab, you see the **State**, the message with **expectation and actual value**, the **measured value** ("Measured", for example the cycles) and the state of the registers on return. Three buttons belong to the test: **Go to source** jumps into the source code, **Open test file** opens the test file, and **Debug this test** starts the test in the debugger (see below).

![The Code area with the file programmtest.asm and the 'Tests' page at the bottom. The list shows checks with green dots (passed), one yellow entry (failed) and two skipped ones; at the top it says that 8 of 20 passed. On the right are the state, message and measured value of the chosen test and the buttons 'Go to source' and 'Open test file'.](bild:tests-ergebnis "The 'Tests' page with the list of checks and the result of the chosen test.")

A typical error message looks like this: *Expectation "peekw($0200) == 90000" is not met: left side = 24464 ($5F90), right side = 90000 ($15F90).* This shows you at once that, for example, a carry is missing.

### Examine a test in the debugger

If a test fails and you do not see why, select it and click **Debug this test**. The button exists only for emulator tests that use the trap, not for static checks, mailbox or measurement tests. VintageCoder starts a debug session with the "trap" of the test and opens the **Debug** area. There, next to the status, you see the note **Test session**. The program stops right at the start of the call, with the start values from the `setup`. From there you go on step by step and see registers, flags and memory (see [The debugger](kapitel:debugger)). This button does not build again: Build with **F7** first, so that the program matches the test. Debugging in trap mode does not exist for every target system; then VintageCoder reports this.

![The Debug area with 'Stopped at $C000 - Test session' in the title line (programmtest.asm); the program is stopped at the start of the selected test. The middle shows the view Code + Disassembly from $C000, and on the left is an Execute breakpoint at $C003.](bild:debug-test-sitzung "A debug session for a single test.")

## Step by step: read a failure

A test is only worth something once you understand its failure message. For that you build in a mistake on purpose.

1. In `colorchange.vctest`, change `"a == 4"` of the first test to `"a == 5"` and save.
2. Press **Alt+F8**. *Expected:* The test "naechste_farbe: 3 becomes 4" has **failed**, the other checks passed.
3. Click the test. *Expected:* The message says which expectation does not hold, with the left side (4, the real value in A), the right side (5, the value you wished for) and the state of the registers at the return.
4. Click **Go to source**. *Expected:* The editor shows `next_color`.
5. Restore `"a == 4"` and run only the failed test again with **Failed**. *Expected:* It passes.

This is how you read every message: first the expectation, then the two values, then the registers. If the left value is what your program should do, the test is wrong, otherwise the program.

## Step by step: tighten the static checks

1. In `colorchange.vctest`, replace the section `static` with:

```json
  "static": [
    { "check": "size", "max": 200 },
    { "check": "overlap" },
    { "check": "zeropage", "forbid": ["$02-$1f"] },
    { "check": "expr", "name": "Program stays below $0900", "expr": "size(\"\") < $0900 - $0801" },
    { "check": "cycles", "label": "next_color", "max": 18 }
  ],
```

2. Run the tests. *Expected:* Size, overlap, zero page and expression pass. The cycle check is a **hint**: the subroutine needs 20 cycles, 18 are allowed, so 2 too many.
3. Add `"level": "error"` to the cycle check and run again. *Expected:* The hint becomes a failure. Remove the entry afterwards or set `max` to 20.
4. Change `"$02-$1f"` to `"$f0-$ff"`. *Expected:* The zero page check fails and names every line that accesses `$FB` (`sta`, `inc`, `lda`). This is how you notice when your program uses memory you want to keep free.
5. Set the range back to `"$02-$1f"`.

## Exercise: the example `programmtest`

The shipped example shows every kind of check on a small program.

1. On the start page choose **Copy ...** for the C64 example `programmtest`, open the copy and build with **F7**.
2. Run the tests with **Target** set to *Static checks only*. *Expected:* One hint on the cycle budget of `next_color`; two cycle checks are skipped because their code contains a loop or a `jsr`; the emulator tests are skipped.
3. Set **Target** to VICE and run again. *Expected:* The four tests from `programmtest.vctest` pass (`next_color` with two start values, `irq_handler`, `clear_text`) and name their measured cycles.
4. Open `programmtest.vctest` and read the four entries under `tests`. Change the start value in one of them and think before running which expectation must fail now.

The file `programmtest_zyklen.vctest` measures cycles on an Ultimate 64 and is skipped without the device.

## Count cycles

How many CPU cycles does a subroutine need? In raster programs, this is the key question. VintageCoder answers it in three ways.

> **Example:** `programmtest` (C64) shows cycle budgets with and without a loop.

**1. Static** (without an emulator): `{ "check": "cycles", "label": "next_color", "max": 20 }` calculates the cycles of all paths from the label to `rts` or `rti`. For a subroutine without a branch, an exact value is shown (`20`); with branches, a range (`18 to 19`). For loops, `jsr`, `jmp (...)` and unknown instructions, the check reports "cannot be determined" and does not guess. Only pure CPU cycles are counted; delays from bad lines, sprites, interrupts and wait states are not included.

In the source code, you can also mark a block that the check should measure (example from `examples/c64/programmtest/programmtest.asm`):

```asm
irq_handler:
.cycles irq max=24
        pha
        lda COLOR
        sta BORDER
        pla
        rti
.endcycles
```

In the test file, `{ "check": "cycles", "block": "irq" }` checks exactly this block. The result from the real run: `OK  Cycles irq <= 24  20`.

**2. In the emulator**: `"cycles": { "max": 20 }` in a test measures the duration of the call (without the call instruction, but including `rts` or `rti`) and compares it with the budget. The budget `max` is a *note*, unless you give `"level": "error"`.

**3. On real hardware** (only on the command line): With an Ultimate 64, the mode `"mode": "measure"` measures the cycles from address A to address B on the real device, including interrupts and bad lines (see `examples/c64/programmtest`). For this, the device must have the value "6510 Only" under *Data Streams > Debug Stream Mode*. The measurement is never estimated: if packets are lost, the IDE reports "skipped".

> **Info:** In the example `programmtest`, you can see the difference nicely: for `next_color`, the static check reports "18 to 19" cycles, because the code has a branch. The budget `max: 18` therefore gives a **note** ("in the worst case 19 cycles, allowed: at most 18"), and `max: 20` passes.

## More static checks

All checks are in the section `static`:

| `check` | Checks |
|---|---|
| `size` | Size in bytes (`min`, `max`; with `maxEnd` the address after the last byte; with `segment` only one segment) |
| `zeropage` | `forbid`: address ranges such as `"$02-$1f"` that no segment may occupy and no instruction may access |
| `overlap` | Segments that overlap |
| `cycles` | Cycles from a label (`label`) or from a cycle block (`block`) against `max` |
| `expr` | Any expression, for example `size("") < $2000 - $0801`, with an optional `name` |

With `"level": "error"`, a note becomes an error; on the command line, `--strict` turns every note into an error.

## The program checks itself: mailbox mode

> **Info:** Mailbox mode is not fully built in the user interface yet: the hardware query and the runs on an Ultimate exist only on the command line (see below). It is also not yet checked whether and how the user interface runs mailbox tests in the emulator. Rely on the command line for this mode. In mailbox mode there is no trap: You can debug the program like any other with **F6**.

Sometimes it is easier to write the checks *in* the program. For this, there is **mailbox mode**: your test program includes the test library of the target system, runs check commands and writes the result into a small mailbox in RAM. The IDE starts the program, waits for the end and reads only the mailbox. The example `examples/c64/programmtest/programmtest_postfach.asm`:

```asm
.target c64
.cpu 6510 { illegals = deny }
.include "c64/test.inc"

.org $0801
.basicstub start

start:  sei
        test_begin
        lda #21
        jsr double
        assert_a_eq 42              ; 21 * 2
        ldx #5
        jsr plus3
        assert_x_eq 8               ; 5 + 3
        assert_a_eq 42              ; A was preserved
        lda #$7f
        sta $fb
        assert_mem_eq $fb, $7f
        test_end                    ; result into the mailbox, then an endless loop

double: asl
        rts

plus3:  inx
        inx
        inx
        rts
```

The matching test file has only the name of the program and `"mode": "mailbox"`:

```json
{
  "kind": "test", "target": "c64", "program": "build/programmtest_postfach.prg", "mode": "mailbox",
  "static": [
    { "check": "size", "max": "$0100" },
    { "check": "overlap" }
  ],
  "tests": [
    { "name": "double, plus3 and memory (self-test)", "timeoutMs": 20000 }
  ]
}
```

The check commands: `test_begin` at the start, then `assert_a_eq`, `assert_x_eq`, `assert_y_eq` and `assert_mem_eq address, value`, and `test_end` at the end. The registers are preserved by the check commands.

The mailbox is at `$033C` on the C64, at `$0B00` on the C128 and at `$0600` on the Atari 8-bit (the libraries are called `c64/test.inc`, `c128/test.inc`, `atari8bit/test.inc`). The program must not overwrite this location. Plus/4, VIC-20 and MEGA65 have no mailbox; there, the test is skipped. The mode is checked with VICE (C64) and atari800 (Atari 8-bit).

Mailbox tests also run on a real **Ultimate 64**, but only on the command line (see below). Because the device is reset and its memory is overwritten, `vcc test` asks **every** time you run on hardware. You can skip this question only with `--yes`.

## On the command line

The same tests run without the user interface, for example in an automatic check (pipeline):

```bash
vcc build examples/c64/programmtest
vcc test examples/c64/programmtest
vcc test examples/c64/programmtest --backend vice
```

The first call builds, the second runs only the static checks (tests in the emulator are "skipped"), the third adds VICE. The exit code is 1 for errors or timeouts; notes and skipped tests do not change it. With `--junit file.xml`, `vcc test` also writes JUnit XML. More options: `--filter TEXT`, `--strict`, `--poll`.

In the example `programmtest`, the output without an emulator looks like this (shortened):

```
programmtest/programmtest.vctest  (c64, build/programmtest.prg)
  OK       Size (without name) <= $0100  $3E (62 bytes)
  OK       Zero page free $02-$1f  no access
  OK       No segment overlap  1 segments
  HINT     Cycles next_color <= 18  18 to 19  [programmtest.asm:73]
  SKIPPED  Cycles clear_text <= 100  [programmtest.asm:86]
           cannot be determined: loop at $0836 (programmtest.asm:87)
  SKIPPED  next_color: 15 becomes 0
           needs the emulator (trap mode): `vcc test --backend vice`
11 passed, 0 failed, 0 timed out, 1 hint, 9 skipped
```

The numbers at the end count all three test files of the folder. You take only one file if you name it instead of the folder: `vcc test examples/c64/programmtest/programmtest.vctest`. `--filter 15` runs only those emulator tests whose name matches; the static checks always run.

## Common problems

| Problem | Cause and solution |
|---|---|
| All tests "skipped" | In **Target**, "Static checks only" is chosen, or VICE was not found. Choose VICE in the field **Target**; if VICE is not there, VintageCoder did not find it (the start page shows the detected emulators). |
| The checks do not find the program | You did not build, or `program` points to the wrong file. Build with F7 and check the path (relative to the test file or to a parent folder). |
| Names from the program are not recognized | The `.vcdbg` file next to the program is out of date: build again. |
| A test fails although the program seems right | The test forgot something in the `setup`. The main program does not run, and the zero page and chips keep their values from the previous test. |
| "Cycles ... cannot be determined" | A loop, `jsr` or `jmp (...)` is in the way. Split the subroutine into pieces without a loop, or measure in the emulator. |
| Timeout | The trap was not reached, for example because the subroutine ends in an endless loop. Check `call` and `timeoutMs`. |
| A test with `cycles` is skipped on Plus/4, VIC-20 or C128 | The cycle measurement in the emulator and the default address of the trap exist only for the C64 so far (PAL, x64sc). For the other VICE systems, `trap` must be in the test file, and tests with `cycles` are skipped. |
| Measurement on the Ultimate "invalid" | Packets of the debug stream were lost (for example a firewall for incoming UDP). Repeat. |

## What next?

- The practice program `colorchange` comes from the chapter [The debugger](kapitel:debugger).
- The special features of the target systems (mailbox, emulators): [Target systems compared](kapitel:systeme).
- To look up all fields: [Tests with vcc test](hilfe:tests).
