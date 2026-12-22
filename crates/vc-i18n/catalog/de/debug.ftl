# SPDX-License-Identifier: GPL-3.0-or-later
# Texte der Oberfläche: debug (aus crates/vc-gui/src/debug.rs extrahiert, Wortlaut unverändert)

# Kontext: debug.rs, Text
debug-meinst-du-t = Meinst du ${ $t }?

# Kontext: debug.rs, Text
debug-t-ist-weder-register-noch-symbol = „{ $t }“ ist weder Register noch Symbol.{ $rat } Beispiele: $d020 (Byte an dieser Adresse), a, x, y, sp, pc, start (Symbol), [$d020] + 1.

# Kontext: debug.rs, Text
debug-t-ist-kein-gueltiger-ausdruck-roh = „{ $t }“ ist kein gültiger Ausdruck ({ $roh }). Beispiele: $d020, a, sp, start, [$d020] + 1.

# Kontext: debug.rs, Err
debug-t-ist-keine-adresse-beispiele-d020 = „{ $t }“ ist keine Adresse. Beispiele: D020, $d020, 0x0400 oder ein Symbol wie start.













# Kontext: debug.rs, Text
debug-die-verbindung-zum-emulator-ist-verloren = Die Verbindung zum Emulator ist verloren (er wurde beendet oder ist abgestürzt). Die Debug-Sitzung wird beendet.

# Kontext: debug.rs, Text
debug-der-emulator-antwortet-nicht-zeitueberschreitung-versuche = Der Emulator antwortet nicht (Zeitüberschreitung). Versuche es noch einmal oder beende die Sitzung.

# Kontext: debug.rs, Text
debug-der-emulator-meldet-einen-systemfehler-p1 = Der Emulator meldet einen Systemfehler ({ $p1 }).

# Kontext: debug.rs, Text
debug-momentaufnahme-gespeichert-x = Snapshot gespeichert: { $x }

# Kontext: debug.rs, Text
debug-momentaufnahme-e = Snapshot: { $e }

# Kontext: Vorgabe für den Dateinamen eines Snapshots
debug-snapshot-name = momentaufnahme
debug-rasterhalt-zeile-fehlt = Gib eine Rasterzeile an (eine Zahl).
debug-rasterhalt-keine-zahl = „{ $text }“ ist keine gültige Rasterzeile oder kein gültiger Zyklus. Erlaubt sind ganze Zahlen ohne Vorzeichen.

# Kontext: basicdbg, BASIC-Debugger
basicdbg-keine-datendatei = Zu diesem System gibt es keine Daten für den BASIC-Debugger.
basicdbg-zeile-nicht-haltbar = In Zeile { $nr } lässt sich nicht anhalten.
basicdbg-rom-unbekannt = Unbekannte BASIC-Version: nur Maschinenebene.
basicdbg-kein-unterprogramm = „Raus“ geht nicht: Du bist in keinem Unterprogramm.
basicdbg-bed-ende = Die Bedingung ist unvollständig.
basicdbg-bed-anfuehrungszeichen = Nach dem String fehlt das schließende Anführungszeichen.
basicdbg-bed-unverstanden = „{ $t }“ wird in der Bedingung nicht verstanden. Schreib sie wie nach IF, zum Beispiel a>5 and n$="x".
basicdbg-bed-fehlt = Es fehlt „{ $ch }“.
basicdbg-bed-zu-tief = Die Bedingung ist zu tief verschachtelt.
basicdbg-bed-typ = Zahl und String passen hier nicht zusammen.
basicdbg-bed-unbekannt = Die Variable { $name } kommt im Programm nicht vor.
basicdbg-bed-nicht-unterstuetzt = { $name } wird in Bedingungen nicht unterstützt. Möglich sind len, left$, right$, mid$, asc, abs, int, sgn und peek.
basicdbg-bed-zeichen = Der String „{ $text }“ enthält Zeichen, die sich nicht übernehmen lassen.
basicdbg-bed-index = Der Index passt nicht zum Feld { $name }.
basicdbg-bed-bereich = Ein Wert liegt außerhalb des erlaubten Bereichs.
basicdbg-bed-ueberlauf = Die Zahl wird für BASIC zu groß.
basicdbg-bed-string-lang = Der String wird länger als 255 Zeichen.
basicdbg-bed-fehler = Bedingung in Zeile { $nr }: { $detail }
basicdbg-punkt-keine-zeile = Gib eine BASIC-Zeilennummer an, die es im Programm gibt.
debug-basic-nur-c64-vice = Die BASIC-Ansicht gibt es nur für den C64 mit VICE. Hier arbeitet der Debugger auf Maschinenebene.
