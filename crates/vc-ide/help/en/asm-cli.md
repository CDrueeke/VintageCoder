# Assembler: command line

The assembler is part of the program `vcc`. Two commands matter: `vcc asm` translates **one** source file, `vcc build` builds a **whole project**.

## Translating one file: vcc asm

```text
vcc asm <file.asm> [options]
```

| Option | Effect |
|---|---|
| `-o file` | output file (otherwise the source name with the extension of the format) |
| `--target system` | target system; otherwise the first `.target` line, otherwise `c64` |
| `--cpu cpu` | instruction set if it differs from the target: `6510`, `7501`, `8502`, `45gs02`, `nmos6502`, `sally` |
| `--format f` | `prg`, `bin`, `xex`, `crt`, `car`, `rom`, `d64`, `d71`, `d81`, `vic20cart`, `a0`, `20`, `40`, `60` |
| `--memory value`, `--cart value` | memory expansion and cartridge type (see [modules](help:cartridges)) |
| `--illegals deny` / `warn` / `allow` | default for undocumented instructions (default `warn`) |
| `-I folder` | additional include folder (`data/sys` is always searched last) |
| `-D NAME[=number]` | predefine a constant, for `.ifdef` and `.if`; without `=number` it is 1 |
| `--labels file` | write labels for VICE |
| `--export-symbols file` | write the symbols as `.const` lines (without local labels) |
| `--listing file` | write a listing: address, bytes, line number, source |
| `--debug file` | write debug information |
| `--no-warn W218,W219` | switch warnings off; errors cannot be switched off |
| `--warn-deprecated` | report deprecated directive names (**W222**) |
| `--data-dir folder` | data folder (also through `VC_DATA`) |
| `--lang de` / `en` | language of the messages (also through `VC_LANG`) |

If the source contains `.cartridge` and `--format` is missing, a cartridge is produced. `vcc help asm` shows the complete list.

```sh
vcc asm main.asm -o main.prg --listing main.lst -D PAL=1
```

When the build succeeds, `vcc` reports the size and the number of symbols and warnings.

## Building a project: vcc build

```text
vcc build [project] [options]
```

Without an argument `vcc` builds the project in the current folder. You can give the folder (the first `.vcprj` file counts) or the project file itself. The results are in the folder `build/`: program, expanded source (`.expanded.asm`), listing (`.lst`), memory map (`.map.txt`), symbols (`.sym.txt`), debug information (`.vcdbg`) and VICE labels (`.vs`).

Important options: `--strict`, `--json`, `--no-warn`, `--warn-deprecated`, `--license-report`, `--deny-license`, `--main`, `--data-dir`. See `vcc help build` and [Build and run](help:build).

## Exit codes

| Value | `vcc asm` | `vcc build` |
|---|---|---|
| 0 | translated, warnings are possible | all programs and disks built |
| 1 | error in the source, error when writing, invalid option value, source file missing | a source or a disk failed, or there is no project file |
| 2 | wrong call: no file, unknown option or unknown target system | wrong call |

In a script it is therefore enough to check for a value other than 0:

```sh
vcc asm main.asm -o main.prg || exit 1
```

## Environment variables

| Variable | Meaning |
|---|---|
| `VC_DATA` | folder with the data of the assembler (CPU tables, targets, system library) |
| `VC_LANG` | language of the messages |

See also: [Errors and warnings](help:asm-errors), [conventions](help:asm-conventions).
