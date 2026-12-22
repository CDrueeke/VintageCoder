# SPDX-License-Identifier: GPL-3.0-or-later
# Debugger messages (English)

debug-der-emulator-antwortet-nicht-zeitueberschreitung-versuche = The emulator does not answer (timeout). Try again or end the session.
debug-der-emulator-meldet-einen-systemfehler-p1 = The emulator reports a system error ({ $p1 }).
debug-die-verbindung-zum-emulator-ist-verloren = The connection to the emulator is lost (it was closed or crashed). The debug session ends.
debug-meinst-du-t = Do you mean ${ $t }?
debug-momentaufnahme-e = Snapshot: { $e }
debug-momentaufnahme-gespeichert-x = Snapshot saved: { $x }
debug-t-ist-kein-gueltiger-ausdruck-roh = "{ $t }" is not a valid expression ({ $roh }). Examples: $d020, a, sp, start, [$d020] + 1.
debug-t-ist-keine-adresse-beispiele-d020 = "{ $t }" is not an address. Examples: D020, $d020, 0x0400 or a symbol such as start.
debug-t-ist-weder-register-noch-symbol = "{ $t }" is neither a register nor a symbol.{ $rat } Examples: $d020 (byte at this address), a, x, y, sp, pc, start (symbol), [$d020] + 1.

# Kontext: Vorgabe für den Dateinamen eines Snapshots
debug-snapshot-name = snapshot
debug-rasterhalt-zeile-fehlt = Enter a raster line (a number).
debug-rasterhalt-keine-zahl = "{ $text }" is not a valid raster line or cycle. Whole numbers without a sign are allowed.

# Kontext: basicdbg, BASIC-Debugger
basicdbg-keine-datendatei = There is no BASIC debugger data for this system.
basicdbg-zeile-nicht-haltbar = Cannot stop in line { $nr }.
basicdbg-rom-unbekannt = Unknown BASIC version: machine level only.
basicdbg-kein-unterprogramm = "Out" is not possible: you are not inside a subroutine.
basicdbg-bed-ende = The condition is incomplete.
basicdbg-bed-anfuehrungszeichen = The closing quotation mark of the string is missing.
basicdbg-bed-unverstanden = “{ $t }” is not understood in a condition. Write it as after IF, for example a>5 and n$="x".
basicdbg-bed-fehlt = “{ $ch }” is missing.
basicdbg-bed-zu-tief = The condition is nested too deeply.
basicdbg-bed-typ = A number and a string do not fit together here.
basicdbg-bed-unbekannt = The variable { $name } does not occur in the program.
basicdbg-bed-nicht-unterstuetzt = { $name } is not supported in conditions. You can use len, left$, right$, mid$, asc, abs, int, sgn and peek.
basicdbg-bed-zeichen = The string “{ $text }” contains characters that cannot be taken over.
basicdbg-bed-index = The index does not fit the array { $name }.
basicdbg-bed-bereich = A value is outside the allowed range.
basicdbg-bed-ueberlauf = The number gets too large for BASIC.
basicdbg-bed-string-lang = The string gets longer than 255 characters.
basicdbg-bed-fehler = Condition in line { $nr }: { $detail }
basicdbg-punkt-keine-zeile = Enter a BASIC line number that exists in the program.
debug-basic-nur-c64-vice = The BASIC view is only available for the C64 with VICE. Here the debugger works at machine level.
