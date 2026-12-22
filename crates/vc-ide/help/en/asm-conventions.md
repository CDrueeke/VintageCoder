# Assembler: conventions and structure

This page explains how the [Assembler manual](help:assembler) is organised and how to read its notation. It describes the language **VCASM 1.0**. The second line of `vcc --version` shows which version your assembler speaks.

**Note on accuracy and licence.** This documentation was compiled to the best of our knowledge. It may still contain errors; the disclaimer of the licence applies. The text is licensed under CC BY 4.0, the code examples under MIT-0 (details in `LICENSING.md`).

## Structure

| You want to ... | Read |
|---|---|
| write your first program | [Assembler](help:assembler) |
| know what may appear in a line | [Source code and lexical rules](help:asm-lexis) |
| calculate, build tables, write your own functions | [Expressions and functions](help:asm-expr) |
| look up a directive | [Directives](help:asm-directives) |
| output text | [Text and character sets](help:asm-text) |
| use labels, macros, scopes, structures | [Labels, macros, scopes](help:asm-macros) |
| use segments, banks, modules, file formats | [Segments, banks, modules](help:cartridges) |
| use ready-made routines | [System library](help:asm-library) |
| include sprites, character sets, screens, songs | [Media files](help:asm-media) |
| work on the command line | [Command line](help:asm-cli) |
| get to know the CPU and look up instructions | [Basics of the CPU](help:asm-cpu-basics), [Instructions](help:asm-op-6502) |
| understand a message | [Errors and warnings](help:asm-errors) |
| find something quickly | [Cheat sheet](help:asm-index) |

## Notation in the text

| Notation | Meaning |
|---|---|
| `lda`, `.byte` | source code, just as you type it |
| `file.asm`, `name` | placeholder in descriptions: your own name goes here |
| `[...]` in syntax lines | optional; you do not type the brackets (except for lists and `[zp],z`) |
| a choice with a vertical bar or slash, such as `deny` / `warn` / `allow` | one of them |
| `$d020` | hexadecimal; `%1010` binary; without a prefix decimal |
| `E203`, `W202` | number of a message: **E** is an error (no program is produced), **W** a warning |

Instructions and directives are written in lower case. In upper case they mean the same (`LDA`, `.BYTE`).

## Examples

A box shows source code. Where no address appears, imagine `*= $c000` in front of it: without an address the assembler does not translate any code.

Lines that start with `;=` are ordinary comments. They name the bytes the assembler produces from the example, in hexadecimal. `;=*` names only the beginning of the output.

```asm
        lda #2
        sta $d020
        rts
;= a9 02 8d 20 d0 60
```

An example that fails on purpose is followed by its message:

```asm error
 lda #256
```

```text
error[E203]: value 256 outside -128..255
```

All examples on the language pages are assembled when VintageCoder is checked.

## Target systems and CPUs

The language is the same for all targets. The CPU, the chip symbols, the system library, the encoding of text and the default output format differ.

| Target (`--target`) | Computer | CPU |
|---|---|---|
| `c64` | Commodore 64 | 6510 |
| `c128` | Commodore 128 (C128 mode) | 8502 |
| `plus4` (also `c16`, with 16 KB) | Plus/4 and C16 | 7501 |
| `vic20` | Commodore VIC-20 | NMOS 6502 |
| `pet` | Commodore PET / CBM | NMOS 6502 |
| `mega65` | MEGA65 | 45GS02 |
| `atari8` | Atari 8-bit (400/800/XL/XE) | Sally |

You set the target in the source with `.target`, on the command line with `--target`, or in the project. What a CPU can do beyond the 6502 is described with the [instructions](help:asm-op-6502); where a statement applies to one CPU only, it is named.

## Versions of the language

The version number of VCASM is independent of the program version of VintageCoder.

| VCASM | VintageCoder | State |
|---|---|---|
| 1.0 | from 0.3.1 | the basis of the numbering |
| 1.0 | from 0.4.0 | some older directive names such as `.pseudopc`, `.rta` or `.screen` count as deprecated. They stay valid and produce the same bytes; `--warn-deprecated` reports them with **W222** |

See also: [Source code and lexical rules](help:asm-lexis).
