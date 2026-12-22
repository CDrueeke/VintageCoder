# SPDX-License-Identifier: GPL-3.0-or-later
# Texte des Register-Designers: Hinweise des Assembler-Generators (crates/vc-ide/src/regcode/asm.rs)

# Kontext: Hinweis zu einem Register, das sich nicht gefahrlos zurücklesen lässt; { $value } ist der Standardwert in Hex
regcode-asm-rest-default = { $reg }: Das Register lässt sich nicht gefahrlos zurücklesen; die nicht gewählten Bits bekommen den Standardwert { $value }.

# Kontext: wie regcode-asm-rest-default, aber ohne bekannten Standardwert
regcode-asm-rest-null = { $reg }: Das Register lässt sich nicht gefahrlos zurücklesen; die nicht gewählten Bits werden 0.

# Kontext: Hinweis, wenn ein gesperrtes Register nach Bestätigung doch erzeugt wird; { $why } ist der Grund
regcode-asm-locked = { $reg }: gesperrtes Register ({ $why }), nur nach Bestätigung erzeugt.

# Kontext: Hinweis, wenn ein Register nur gelesen werden kann
regcode-asm-read-only = { $reg }: Das Register lässt sich nur lesen, dafür wird kein Code erzeugt.

# Kontext: Kommentarzeile am Ende des erzeugten Assemblercodes
regcode-asm-size = { $bytes } Bytes, { $cycles } Takte
