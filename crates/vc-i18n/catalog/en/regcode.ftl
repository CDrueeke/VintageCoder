# SPDX-License-Identifier: GPL-3.0-or-later
# Register designer texts: notes of the assembler generator (crates/vc-ide/src/regcode/asm.rs)

# Context: note for a register that cannot be read back safely; { $value } is the default value in hex
regcode-asm-rest-default = { $reg }: This register cannot be read back safely; the bits you did not choose get the default value { $value }.

# Context: like regcode-asm-rest-default, but without a known default value
regcode-asm-rest-null = { $reg }: This register cannot be read back safely; the bits you did not choose become 0.

# Context: note when a locked register is generated after confirmation; { $why } is the reason
regcode-asm-locked = { $reg }: locked register ({ $why }), generated only after confirmation.

# Context: note when a register can only be read
regcode-asm-read-only = { $reg }: This register is read-only, so no code is generated for it.

# Context: comment line at the end of the generated assembler code
regcode-asm-size = { $bytes } bytes, { $cycles } cycles
