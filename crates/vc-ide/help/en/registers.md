# Register Designer

The **Register Designer** (main section **Data > Registers**) generates code for the hardware registers of the target system. You set bits, fields and colors, and the code appears on the right; you do not have to remember the bit positions. The data comes from the chip descriptions shipped with VintageCoder; the designer follows the target system of your project.

## Which chips are available
| Target system | Chips |
|---|---|
| C64, C128 | VIC-II, SID, CIA 1, CIA 2 |
| Atari 800 XL / XE | ANTIC, GTIA, POKEY |
| Plus/4, C16 | TED |
| VIC-20 | VIC-I |
| MEGA65 | VIC-II, VIC-IV, SID, CIA 1, CIA 2 |

For other targets (for example the PET) the view shows the note "No register data for this target". If your project has several target systems, choose the **Target system** in the **Target** box.

> **Not everything is backed by a source:** The register data has been compared with data sheets and manuals; the sources are listed in the side column under **Sources of the data**. Single details of TED, VIC-I and VIC-IV are not covered by any source. The designer marks such places with the warning "Not checked against the source", a single field with the mark "not checked". Check them on the machine or in the emulator before you rely on them.

## Use
- **Pick chip and register:** In the toolbar choose the **Chip**, on the left the register. The list is grouped (for example screen, sprites, colors) and shows address, name, access and the selected value. The search field finds by name, address or text. A dot after the name shows that you changed the register.
- **Bits and fields:** At the top you see the hex, decimal and binary value of the register; the fields also accept `$3B`, `0x3B` and `%00111011`. Below are eight bit boxes: a click toggles the bit; bits without a description stay unnamed but can be set. Depending on their kind, the register's fields have switches, choices, sliders with a number field, or a color picker with the palette of the system.
- **Color table (Atari and Plus/4/C16):** For registers with hue and luminance, a table of all colors appears above the fields. A click (or the arrow keys) chooses both at once and sets the whole byte. The sliders **HUE** and **LUM** below change only their part.
- **Values across registers:** Some values are wider than a byte, for example the X position of a sprite (9 bits) or the frequency of a SID voice (16 bits). The lower register then shows the **Combined value** with a slider and a number field; it splits itself over the registers.
- **Only chosen bits:** A bit goes into the code only once you set it yourself. The other bits show the default value and stay untouched. If you enter the value as a whole in hex, decimal or binary, the whole byte applies.
- **Notes on the register:** The card lists special cases when the data knows them: registers you can only read (no code is generated for them); **Side effect** when reading already clears bits or writing a 1 clears the flag; **Locked** with a reason; reading that means something else than writing at the same address; **See also** with jump buttons to related registers.
- **Reset** removes the selected register from the code, **Reset all registers** (menu "...") removes all of them. The register values you set stay as long as VintageCoder runs and the same project is open; they are not saved in the project.

## Output
- **Assembler** or **BASIC** (toolbar). BASIC also has the variant **Table with loop**: the values are `DATA`, a subroutine `@load_<name>` writes them with a loop (like the DATA loader); registers with consecutive addresses form one block. Whole bytes only; a register whose other bits are to be kept stays locked. The **Output** box offers a **Variant** for each type, the **Numbers** notation and switches.
- **Assembler:** variants **Single**, **With constants** (field values as named constants), **Table with loop** and **Routine with rts**; numbers in decimal, hex or binary. With **Register names** the code uses `vic2.ctrl1` instead of the hex address; VCASM knows the names without `#include`. The comments carry the tag `designer:`. Below the code you see bytes and cycles. If the whole byte is determined, you get for example `lda #%00000110` and `sta vic2.border`; if only one bit is determined, `lda vic2.ctrl1`, `ora #%00100000` and `sta vic2.ctrl1`.
- **BASIC:** variants **Single**, **With variable**, **Routine with rts** (here a subroutine with the label `@regs:` or with line numbers and `return`, which you call with `gosub`) and **Inline assembler (#asm)**; numbers in decimal or hex. The inline assembler variant creates a block `#asm regs … #endasm` together with the call (`gosub @asm_regs`, then `sys`; on the Atari `usr`). Your target has to support inline assembler in BASIC ([BASIC directives](help:basic-directives)). The dialect follows the target system. A single bit becomes for example `poke 53265, peek(53265) or 32`. Below the code you see the line count. If a label or block named `regs` already exists in the target file, the new one is `regs2` and so on.
- **Atari, write the shadow:** The operating system copies shadow registers such as `os.color4` (712) to the hardware every frame. That is why the code writes the shadow by default, in assembler and BASIC. With **Write the shadow** switched off it writes the hardware register; while the operating system is running the value then lasts only until the next frame. After a long time without a key press the operating system changes the colors (attract mode).
- **MEGA65, unlock VIC-IV:** The VIC-IV registers are only accessible after the key sequence. The code therefore writes `$47` and `$53` to `$D02F` first; switch off **Unlock VIC-IV** if your program has already done that.
- **Keep other bits** reads the register back (`lda`, `and`, `ora`, `sta` or `peek`) where that is safe. For registers that cannot be read back safely (write-only registers, reading clears something, read and write value differ), the designer writes an absolute value: the bits you did not choose get the default value from the data, or 0 without a default, and a note below the code says so.
- **Locked registers:** The designer does not generate registers that the data marks as locked and lists them under **Notes**. The switch **Generate locked registers** (it appears only when there are such registers) puts them into the code anyway.
- **Comments** switches the comments in the code on and off.
- **Remembered:** Output type, variant, number notation, **Comments**, **Register names**, **Keep other bits**, **Write the shadow** and **Unlock VIC-IV** stay the way you last chose them, also after a restart and in every project. VintageCoder does not remember **Generate locked registers** or the register values.
- The **Comparison** box shows the default value of the register (with its origin, for example "after the KERNAL start"), the selected value and, after taking values over from the source, the value there.

## Insert and copy
**Insert into editor** puts the code before the line with the cursor in the most recently active source file of the chosen output type (assembler or BASIC); the **Target** box shows the file and lets you choose another one. If no suitable file is open, inserting is disabled and the button tells you why; **Copy** still works. The file is not saved by this. Undo it with Cmd/Ctrl+Z in the editor. **Copy** puts the code on the clipboard.

The command **Open register designer** is in the command palette (Cmd/Ctrl+K), which also has **Registers: Insert code**, **Registers: Copy code** and **Registers: Reset all**. There is no fixed keyboard shortcut; you can assign one ([Keyboard shortcuts](help:shortcuts)).

## From the source into the designer
Put the cursor on a line with a register access in the editor (or select several lines) and choose **Edit registers from the source in the designer** in the context menu (also in the command palette). The designer takes over the recognized registers; values set before are discarded.

- **Only constants are recognized.** In assembler: `lda`, `ldx` or `ldy` with a number or constants, at most `and`, `ora` or `eor` with a fixed value in between, then `sta`, `stx` or `sty`. In BASIC: `poke` with numbers, `peek(…) or`/`and` in the dialects that calculate bit by bit, and variables that got a fixed number shortly before. Everything else is reported as "computed, not recognized"; the designer does not guess. It does not recognize the arithmetic form of Atari BASIC.
- **Replace in source:** If the whole value is one number in exactly one place (for example `lda #$06`), you can write the new value to that place in the **Comparison** box. Notation (`$`, `%`, decimal) and the rest of the line stay, Cmd/Ctrl+Z undoes it. Otherwise insert the new code.

## Hover in the editor
The registers are also available in the editor: when you point at a register or a register address in an assembler file, the card shows bit fields, default value, notes and the source. If a matching `lda #n`, `ldx #n` or `ldy #n` stands directly before a `sta`, `stx` or `sty`, the card breaks the value down into its fields. In BASIC the hover shows the register for the address with its bit fields and breaks down the value after `poke`.

## What the designer cannot do
The designer does not write into a running program and does not understand computed code. The register contents of a running program are in the **Debug** section ([Debugger](help:debugger)).

## In its own window
You can move the register designer into a window of its own, for example onto a second screen: with the **Open in own window** button in the header, with Cmd/Ctrl+Alt+A, or by dragging the title out of the window. Set bits, selection and options come along. **Read from source**, **Insert** and **Replace** keep working on the source texts of the main window; the target file is its active tab. **Back to main window** or closing the window returns the designer with its state. It asks nothing, because the designer never changes a file by itself.
