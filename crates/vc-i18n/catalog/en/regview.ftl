# SPDX-License-Identifier: GPL-3.0-or-later
# Texte des Register-Designers (Daten ▸ Register, ui/src/views/RegisterView.svelte)

# Kontext: Art-Marke in der Kopfzeile der Ansicht Register
regview-marke = Register

# Kontext: Überschrift der Registerliste
regview-liste-titel = Registers

# Kontext: Name des Suchfelds über der Registerliste
regview-suche-label = Search registers (name, address, text)

# Kontext: Platzhalter im Suchfeld der Registerliste
regview-suche-platzhalter = Name, address, text

# Kontext: Hinweis, wenn die Suche kein Register findet
regview-suche-leer = No register found.

# Kontext: Gruppe der Registerliste für Register ohne Gruppe
regview-gruppe-weitere = Other

# Kontext: Marke und Ansage: das Register wurde im Designer geändert
regview-geaendert = changed

# Kontext: Zugriff eines Registers
regview-zugriff-r = read only

# Kontext: Zugriff eines Registers
regview-zugriff-w = write only

# Kontext: Zugriff eines Registers
regview-zugriff-rw = read and write

# Kontext: Name der Auswahlgruppe der Chips in der Werkzeugleiste
regview-chips = Chip

# Kontext: Name der Auswahlgruppe der Ausgabeart in der Werkzeugleiste
regview-ausgabeart = Output type

# Kontext: Ausgabeart des Codes
regview-art-asm = Assembler

# Kontext: Ausgabeart des Codes
regview-art-basic = BASIC

# Kontext: Knopf in der Kopfzeile
regview-aktion-zuruecksetzen = Reset

# Kontext: Tooltip des Knopfs Zurücksetzen
regview-aktion-zuruecksetzen-tipp = Resets this register to its default value. The code no longer contains it afterwards.

# Kontext: Eintrag im Menü ⋯ der Kopfzeile
regview-aktion-alle-zuruecksetzen = Reset all registers

# Kontext: Knopf in der Kopfzeile
regview-aktion-kopieren = Copy

# Kontext: Tooltip des Knopfs Kopieren
regview-aktion-kopieren-tipp = Copies the generated code to the clipboard.

# Kontext: Hauptknopf in der Kopfzeile
regview-aktion-einfuegen = Insert into editor

# Kontext: Tooltip des Hauptknopfs; { $datei } ist die Zieldatei
regview-aktion-einfuegen-tipp = Inserts the code before the line with the cursor in { $datei }.

# Kontext: Kopfzeile: Registername und Wert
regview-masse = { $reg } · value { $wert }

# Kontext: Zeile über der Arbeitsfläche: Chip, Registertext, Zugriff
regview-kopf = { $chip } · { $doc } · { $zugriff }

# Kontext: Beschriftung des Hexwerts über den Bitkästchen
regview-wert-hex = Hex

# Kontext: Beschriftung des Dezimalwerts über den Bitkästchen
regview-wert-dez = Decimal

# Kontext: Beschriftung des Binärwerts über den Bitkästchen
regview-wert-bin = Binary

# Kontext: Name eines Zahlenfelds für den Registerwert; { $art } ist Hex, Dezimal oder Binär
regview-wert-label = { $art } value of the register

# Kontext: Beschriftung eines Bitkästchens; { $n } ist die Bitnummer
regview-bit = Bit { $n }

# Kontext: Name eines Bitkästchens; { $n } Bitnummer, { $name } Feldname, { $wert } 0 oder 1
regview-bit-ansage = Bit { $n }, { $name }, { $wert }

# Kontext: Name eines geänderten Bitkästchens; { $n } Bitnummer, { $name } Feldname, { $wert } 0 oder 1
regview-bit-ansage-geaendert = Bit { $n }, { $name }, { $wert }, changed

# Kontext: Feldname eines Bits ohne Beschreibung im Bitkästchen
regview-bit-ohne = unnamed

# Kontext: Lage eines Felds; { $n } ist die Bitnummer
regview-feld-bit = Bit { $n }

# Kontext: Lage eines Mehrbit-Felds; { $von } bis { $bis }
regview-feld-bits = Bits { $von }–{ $bis }

# Kontext: Name der Bedienung eines Felds; { $name } ist der Feldname
regview-feld-label = Field { $name }

# Kontext: Hinweis bei einem Register ohne Bitbeschreibung
regview-ohne-bits = This register has no bit description. Set the bits with the boxes or the number field.

# Kontext: Hinweis bei einem Register, das sich nur lesen lässt
regview-nur-lesen = This register is read only. No code is generated for it.

# Kontext: Hinweis: Angaben nicht gegen die Quelle geprüft
regview-ungeprueft = Not checked against the source: bit positions or text may differ.

# Kontext: Marke an einem Feld mit ungeprüften Angaben
regview-feld-ungeprueft = unchecked

# Kontext: Hinweis zu einem Register, dessen Lesen Bits löscht
regview-nebenwirkung-read-clears = Side effect: reading this register already clears bits. The designer never reads it on its own.

# Kontext: Hinweis zu einem Register, in dem eine 1 das Flag löscht
regview-nebenwirkung-write1-clears = Side effect: writing a 1 clears the flag.

# Kontext: Hinweis zu einer Nebenwirkung; { $art } ist die Kennung aus den Daten
regview-nebenwirkung-sonst = Side effect: { $art }

# Kontext: Hinweis zu einem gesperrten Register; { $grund } ist der Grund
regview-gesperrt = Locked: { $grund }

# Kontext: Hinweis: Lesen bedeutet an dieser Adresse etwas anderes; { $doc } ist der Text
regview-lesen-anders = Reading means something else at this address: { $doc }

# Kontext: Überschrift der Verweise auf verwandte Register
regview-siehe = See also

# Kontext: Standardwert des Registers; { $wert } in Hex, { $quelle } woher er stammt
regview-standard = Default { $wert } ({ $quelle })

# Kontext: Hinweis: kein Standardwert bekannt
regview-standard-ohne = Default value unknown

# Kontext: Herkunft eines Standardwerts
regview-quelle-kernal = after KERNAL start

# Kontext: Herkunft eines Standardwerts
regview-quelle-reset = after reset

# Kontext: Überschrift des Kastens Ausgabe in der Seitenspalte
regview-ausgabe = Output

# Kontext: Name der Auswahl der Variante
regview-variante = Variant

# Kontext: Variante des Codes
regview-variante-single = Single

# Kontext: Variante des Assembler-Codes
regview-variante-constants = With constants

# Kontext: Variante des Assembler-Codes
regview-variante-table = Table with loop

# Kontext: Variante des Assembler-Codes
regview-variante-routine = Routine with rts

# Kontext: Variante des BASIC-Codes
regview-variante-vars = With variable

# Kontext: Name der Auswahlgruppe für die Schreibweise der Zahlen
regview-zahlen = Numbers

# Kontext: Schreibweise von Zahlen
regview-zahlen-dez = Decimal

# Kontext: Schreibweise von Zahlen
regview-zahlen-hex = Hex

# Kontext: Schreibweise von Zahlen
regview-zahlen-bin = Binary

# Kontext: Schalter: Kommentare im Code
regview-opt-kommentare = Comments

# Kontext: Schalter: andere Bits des Registers erhalten
regview-opt-fremde = Keep other bits

# Kontext: Hinweis zum Schalter Andere Bits erhalten
regview-opt-fremde-hinweis = Reads the register back where that is safe.

# Kontext: Schalter: Registernamen statt Hexadressen im Assembler-Code
regview-opt-namen = Register names

# Kontext: Hinweis zum Schalter Registernamen
regview-opt-namen-hinweis = chip.reg instead of hex address

# Kontext: Schalter: gesperrte Register trotzdem erzeugen
regview-opt-gesperrt = Generate locked registers

# Kontext: Name der Vorschau des erzeugten Codes
regview-code-label = Preview of the generated code

# Kontext: Hinweis in der Vorschau, solange kein Register geändert ist
regview-code-leer = Nothing changed yet. Set a register and the code appears here.

# Kontext: Größe des Assembler-Codes; { $bytes } Bytes, { $takte } Takte
regview-groesse = { $bytes } bytes · { $takte } cycles

# Kontext: Größe des BASIC-Codes; { $zeilen } Zeilen
regview-groesse-basic = { $zeilen } lines

# Kontext: Fußzeile: Zahl der geänderten Register
regview-anzahl = { $n ->
    [one] 1 register changed
   *[other] { $n } registers changed
 }

# Kontext: Überschrift der Hinweise des Generators
regview-hinweise = Notes

# Kontext: Hinweis: gesperrtes Register wurde nicht erzeugt; { $reg }, { $grund }
regview-nicht-erzeugt = Not generated (locked): { $reg } ({ $grund })

# Kontext: Überschrift des Kastens Ziel in der Seitenspalte
regview-ziel = Target

# Kontext: Name der Auswahl der Zieldatei
regview-ziel-datei = Source file

# Kontext: Eintrag der Zieldatei-Auswahl, wenn keine passende Datei offen ist
regview-ziel-keine = No suitable source file open

# Kontext: Hinweis im Kasten Ziel
regview-ziel-hinweis = The code goes before the line with the cursor. Open the file in the Code area and place the cursor.

# Kontext: Name der Auswahl des Zielsystems
regview-system = Target system

# Kontext: Überschrift des Kastens Vergleich in der Seitenspalte
regview-vergleich = Comparison

# Kontext: Zeile im Kasten Vergleich
regview-vergleich-standard = Default

# Kontext: Zeile im Kasten Vergleich
regview-vergleich-gewaehlt = Selected

# Kontext: Wert im Kasten Vergleich, wenn nichts bekannt ist
regview-vergleich-unbekannt = unknown

# Kontext: Überschrift der Quellen der Chipdaten
regview-quellen = Sources of the data

# Kontext: Hinweis: Chipdaten insgesamt nicht abgeglichen
regview-chip-ungeprueft = This chip has not been checked against its sources.

# Kontext: Grund, warum Einfügen und Kopieren gesperrt sind
regview-grund-nichts-geaendert = No register has been changed yet.

# Kontext: Grund, warum Einfügen gesperrt ist
regview-grund-gesperrt = All changed registers are locked. Allow them under Output if you need them.

# Kontext: Grund, warum Einfügen gesperrt ist
regview-grund-kein-code = There is no code to insert.

# Kontext: Grund, warum Einfügen gesperrt ist
regview-grund-keine-asm = No assembler file is open. Open an .asm file in the Code area or copy the code.

# Kontext: Grund, warum Einfügen gesperrt ist
regview-grund-keine-bas = No BASIC file is open. Open a .bas file in the Code area or copy the code.

# Kontext: Meldung beim Kopieren ohne Code
regview-nichts-zu-kopieren = There is no code to copy yet.

# Kontext: Meldung nach dem Kopieren
regview-kopiert = Code copied to the clipboard.

# Kontext: Meldung, wenn die Zwischenablage nicht erreichbar ist
regview-kopieren-fehlt = The clipboard is not available. Select the code in the preview and copy it with Cmd/Ctrl+C.

# Kontext: Meldung nach dem Einfügen; { $datei } Zieldatei, { $zeile } Zeile
regview-eingefuegt = Code inserted into { $datei } (before line { $zeile }). Undo in the editor with Cmd/Ctrl+Z.

# Kontext: Meldung, wenn die Zieldatei nicht geladen ist; { $datei }
regview-einfuegen-fehlt = { $datei } is not loaded. Open the file in the Code area.

# Kontext: Leerzustand der Ansicht Register ohne Projekt
regview-leer-titel = No project open

# Kontext: Leerzustand der Ansicht Register ohne Projekt
regview-leer-text = The register designer follows the target system of your project. Open a project to set registers.

# Kontext: Knopf im Leerzustand
regview-leer-oeffnen = Open project …

# Kontext: Knopf im Leerzustand
regview-leer-neu = New project …

# Kontext: Leerzustand der Ansicht Register für ein Ziel ohne Registerdaten
regview-ohnedaten-titel = No register data for this target

# Kontext: Leerzustand; { $system } ist das Zielsystem
regview-ohnedaten-text = There is no register data for { $system } yet. The register designer knows the C64, C128, Plus/4, C16, VIC-20, Atari 8-bit and MEGA65.

# Kontext: Knopf im Leerzustand
regview-ohnedaten-einst = Project settings …

# Kontext: Hinweis, solange die Registerdaten geladen werden
regview-laedt = Loading register data …

# Kontext: zweite Reihe Daten
nav-daten-register = Registers

# Kontext: Titel des Bereichs
view-title-register = Register designer

# Kontext: Fehlermeldung des Kerns; { $reg } ist das Register
err-regs-unbekannt = The register { $reg } is unknown.

# Kontext: Fehlermeldung des Kerns; { $detail } ist die Ursache
err-regs-ziel = Register data for the target system could not be loaded: { $detail }

# Kontext: Variante des BASIC-Codes
regview-variante-asm = Inline assembler (#asm)

# Kontext: Name der Farbtafel; { $name } ist das Register
regview-farbtafel = Color table { $name }

# Kontext: Name eines Felds der Farbtafel; { $ton } Farbton, { $hell } Helligkeit, { $farbe } Farbwert
regview-farbe-ansage = Hue { $ton }, luminance { $hell }, { $farbe }

# Kontext: Zeile über der Farbtafel; { $ton } Farbton, { $hell } Helligkeit
regview-farbe-gewaehlt = Hue { $ton } · luminance { $hell }

# Kontext: Schalter Atari: Schattenregister
regview-opt-schatten = Write the shadow

# Kontext: Hinweis unter dem Schalter Atari; { $schatten } Name des Schattens
regview-opt-schatten-an = Recommended: the code writes { $schatten }. The operating system copies the value to the hardware register every frame.

# Kontext: Hinweis unter dem Schalter Atari; { $schatten } Name des Schattens
regview-opt-schatten-aus = The operating system overwrites the hardware register with { $schatten } again every frame.

# Kontext: Hinweis zum Attract-Modus des Atari
regview-attract = After a long time without a key press the operating system changes the colors (attract mode).

# Kontext: Schalter MEGA65
regview-opt-freischalten = Unlock VIC-IV

# Kontext: Hinweis zum Schalter VIC-IV freischalten
regview-opt-freischalten-hinweis = Writes $47 and $53 to $D02F first. DOS access to the internal drive resets the key: unlock again after every disk access.

# Kontext: Überschrift des Kastens für einen Wert über mehrere Register; { $name } ist der Name
regview-gesamtwert = Combined value { $name } ({ $bits } bits)

# Kontext: Name der Bedienung eines Werts über mehrere Register
regview-gesamtwert-label = Combined value { $name }

# Kontext: Zeile im Kasten Vergleich: Wert aus dem Quelltext
regview-vergleich-quelle = Source

# Kontext: Fundstelle; { $datei } Datei, { $zeile } Zeile
regview-quelle-stelle = { $datei }, line { $zeile }

# Kontext: Knopf im Kasten Vergleich
regview-ersetzen = Replace in source

# Kontext: Hinweis: Der Wert lässt sich nicht an einer Stelle ersetzen
regview-ersetzen-nicht = The value is not in a single place. Insert the new code instead.

# Kontext: Meldung: Stelle im Quelltext geändert
regview-ersetzen-geaendert = The place in the source has changed. Take the line over again.

# Kontext: Meldung nach dem Ersetzen; { $datei }, { $zeile }
regview-ersetzt = Replaced the value in { $datei }, line { $zeile }. Undo in the editor with Cmd/Ctrl+Z.

# Kontext: Meldung beim Übernehmen ohne Quelldatei
regview-lesen-keine-quelle = Open an assembler or BASIC file in the code area and put the cursor on a register access.

# Kontext: Meldung: kein Zugriff gefunden
regview-lesen-nichts = No register access recognized here.

# Kontext: Meldung: Wert berechnet; { $reg }, { $zeile }
regview-lesen-berechnet = { $reg } in line { $zeile }: computed, not recognized.

# Kontext: Meldung nach dem Übernehmen; { $n } Anzahl
regview-lesen-uebernommen = { $n ->
    [one] Took over 1 register from the source.
   *[other] Took over { $n } registers from the source.
 }
