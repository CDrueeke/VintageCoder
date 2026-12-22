# SPDX-License-Identifier: GPL-3.0-or-later
# Texte des Register-Designers (Daten ▸ Register, ui/src/views/RegisterView.svelte)

# Kontext: Art-Marke in der Kopfzeile der Ansicht Register
regview-marke = Register

# Kontext: Überschrift der Registerliste
regview-liste-titel = Register

# Kontext: Name des Suchfelds über der Registerliste
regview-suche-label = Register suchen (Name, Adresse, Text)

# Kontext: Platzhalter im Suchfeld der Registerliste
regview-suche-platzhalter = Name, Adresse, Text

# Kontext: Hinweis, wenn die Suche kein Register findet
regview-suche-leer = Kein Register gefunden.

# Kontext: Gruppe der Registerliste für Register ohne Gruppe
regview-gruppe-weitere = Weitere

# Kontext: Label und Ansage: das Register wurde im Designer geändert
regview-geaendert = geändert

# Kontext: Zugriff eines Registers
regview-zugriff-r = nur lesen

# Kontext: Zugriff eines Registers
regview-zugriff-w = nur schreiben

# Kontext: Zugriff eines Registers
regview-zugriff-rw = lesen und schreiben

# Kontext: Name der Auswahlgruppe der Chips in der Werkzeugleiste
regview-chips = Chip

# Kontext: Name der Auswahlgruppe der Ausgabeart in der Werkzeugleiste
regview-ausgabeart = Ausgabeart

# Kontext: Ausgabeart des Codes
regview-art-asm = Assembler

# Kontext: Ausgabeart des Codes
regview-art-basic = BASIC

# Kontext: Knopf in der Kopfzeile
regview-aktion-zuruecksetzen = Zurücksetzen

# Kontext: Tooltip des Knopfs Zurücksetzen
regview-aktion-zuruecksetzen-tipp = Setzt dieses Register auf den Standardwert zurück. Der Code enthält es danach nicht mehr.

# Kontext: Eintrag im Menü ⋯ der Kopfzeile
regview-aktion-alle-zuruecksetzen = Alle Register zurücksetzen

# Kontext: Knopf in der Kopfzeile
regview-aktion-kopieren = Kopieren

# Kontext: Tooltip des Knopfs Kopieren
regview-aktion-kopieren-tipp = Kopiert den erzeugten Code in die Zwischenablage.

# Kontext: Hauptknopf in der Kopfzeile
regview-aktion-einfuegen = In den Editor einfügen

# Kontext: Tooltip des Hauptknopfs; { $datei } ist die Zieldatei
regview-aktion-einfuegen-tipp = Fügt den Code vor die Zeile mit der Schreibmarke in { $datei } ein.

# Kontext: Kopfzeile: Registername und Wert
regview-masse = { $reg } · Wert { $wert }

# Kontext: Zeile über der Arbeitsfläche: Chip, Registertext, Zugriff
regview-kopf = { $chip } · { $doc } · { $zugriff }

# Kontext: Beschriftung des Hexwerts über den Bitkästchen
regview-wert-hex = Hex

# Kontext: Beschriftung des Dezimalwerts über den Bitkästchen
regview-wert-dez = Dezimal

# Kontext: Beschriftung des Binärwerts über den Bitkästchen
regview-wert-bin = Binär

# Kontext: Name eines Zahlenfelds für den Registerwert; { $art } ist Hex, Dezimal oder Binär
regview-wert-label = { $art }-Wert des Registers

# Kontext: Beschriftung eines Bitkästchens; { $n } ist die Bitnummer
regview-bit = Bit { $n }

# Kontext: Name eines Bitkästchens; { $n } Bitnummer, { $name } Feldname, { $wert } 0 oder 1
regview-bit-ansage = Bit { $n }, { $name }, { $wert }

# Kontext: Name eines geänderten Bitkästchens; { $n } Bitnummer, { $name } Feldname, { $wert } 0 oder 1
regview-bit-ansage-geaendert = Bit { $n }, { $name }, { $wert }, geändert

# Kontext: Feldname eines Bits ohne Beschreibung im Bitkästchen
regview-bit-ohne = ohne Namen

# Kontext: Lage eines Felds; { $n } ist die Bitnummer
regview-feld-bit = Bit { $n }

# Kontext: Lage eines Mehrbit-Felds; { $von } bis { $bis }
regview-feld-bits = Bit { $von }–{ $bis }

# Kontext: Name der Bedienung eines Felds; { $name } ist der Feldname
regview-feld-label = Feld { $name }

# Kontext: Hinweis bei einem Register ohne Bitbeschreibung
regview-ohne-bits = Für dieses Register gibt es keine Bitbeschreibung. Stelle die Bits mit den Kästchen oder dem Zahlenfeld ein.

# Kontext: Hinweis bei einem Register, das sich nur lesen lässt
regview-nur-lesen = Dieses Register lässt sich nur lesen. Dafür wird kein Code erzeugt.

# Kontext: Hinweis: Angaben nicht gegen die Quelle geprüft
regview-ungeprueft = Nicht gegen die Quelle geprüft: Bitlage oder Text können abweichen.

# Kontext: Label an einem Feld mit ungeprüften Angaben
regview-feld-ungeprueft = nicht geprüft

# Kontext: Hinweis zu einem Register, dessen Lesen Bits löscht
regview-nebenwirkung-read-clears = Nebenwirkung: Schon das Lesen löscht Bits dieses Registers. Der Designer liest es nie von selbst.

# Kontext: Hinweis zu einem Register, in dem eine 1 das Flag löscht
regview-nebenwirkung-write1-clears = Nebenwirkung: Eine 1 zu schreiben löscht das Flag.

# Kontext: Hinweis zu einer Nebenwirkung; { $art } ist die Kennung aus den Daten
regview-nebenwirkung-sonst = Nebenwirkung: { $art }

# Kontext: Hinweis zu einem gesperrten Register; { $grund } ist der Grund
regview-gesperrt = Gesperrt: { $grund }

# Kontext: Hinweis: Lesen bedeutet an dieser Adresse etwas anderes; { $doc } ist der Text
regview-lesen-anders = Lesen bedeutet an dieser Adresse etwas anderes: { $doc }

# Kontext: Überschrift der Verweise auf verwandte Register
regview-siehe = Siehe auch

# Kontext: Standardwert des Registers; { $wert } in Hex, { $quelle } woher er stammt
regview-standard = Standardwert { $wert } ({ $quelle })

# Kontext: Hinweis: kein Standardwert bekannt
regview-standard-ohne = Standardwert unbekannt

# Kontext: Herkunft eines Standardwerts
regview-quelle-kernal = nach dem Start des KERNAL

# Kontext: Herkunft eines Standardwerts
regview-quelle-reset = nach einem Reset

# Kontext: Überschrift des Kastens Ausgabe in der Seitenspalte
regview-ausgabe = Ausgabe

# Kontext: Name der Auswahl der Variante
regview-variante = Variante

# Kontext: Variante des Codes
regview-variante-single = Einzeln

# Kontext: Variante des Assembler-Codes
regview-variante-constants = Mit Konstanten

# Kontext: Variante des Assembler-Codes
regview-variante-table = Tabelle mit Schleife

# Kontext: Variante des Assembler-Codes
regview-variante-routine = Routine mit rts

# Kontext: Variante des BASIC-Codes
regview-variante-vars = Mit Variable

# Kontext: Name der Auswahlgruppe für die Schreibweise der Zahlen
regview-zahlen = Zahlen

# Kontext: Schreibweise von Zahlen
regview-zahlen-dez = Dezimal

# Kontext: Schreibweise von Zahlen
regview-zahlen-hex = Hex

# Kontext: Schreibweise von Zahlen
regview-zahlen-bin = Binär

# Kontext: Schalter: Kommentare im Code
regview-opt-kommentare = Kommentare

# Kontext: Schalter: andere Bits des Registers erhalten
regview-opt-fremde = Andere Bits erhalten

# Kontext: Hinweis zum Schalter Andere Bits erhalten
regview-opt-fremde-hinweis = Liest das Register zurück, wo das gefahrlos geht.

# Kontext: Schalter: Registernamen statt Hexadressen im Assembler-Code
regview-opt-namen = Registernamen

# Kontext: Hinweis zum Schalter Registernamen
regview-opt-namen-hinweis = chip.reg statt Hexadresse

# Kontext: Schalter: gesperrte Register trotzdem erzeugen
regview-opt-gesperrt = Gesperrte Register erzeugen

# Kontext: Name der Vorschau des erzeugten Codes
regview-code-label = Vorschau des erzeugten Codes

# Kontext: Hinweis in der Vorschau, solange kein Register geändert ist
regview-code-leer = Noch nichts geändert. Stelle ein Register ein, dann erscheint hier der Code.

# Kontext: Größe des Assembler-Codes; { $bytes } Bytes, { $takte } Takte
regview-groesse = { $bytes } Bytes · { $takte } Takte

# Kontext: Größe des BASIC-Codes; { $zeilen } Zeilen
regview-groesse-basic = { $zeilen } Zeilen

# Kontext: Fußzeile: Zahl der geänderten Register
regview-anzahl = { $n ->
    [one] 1 Register geändert
   *[other] { $n } Register geändert
 }

# Kontext: Überschrift der Hinweise des Generators
regview-hinweise = Hinweise

# Kontext: Hinweis: gesperrtes Register wurde nicht erzeugt; { $reg }, { $grund }
regview-nicht-erzeugt = Nicht erzeugt (gesperrt): { $reg } ({ $grund })

# Kontext: Überschrift des Kastens Ziel in der Seitenspalte
regview-ziel = Ziel

# Kontext: Name der Auswahl der Zieldatei
regview-ziel-datei = Quelldatei

# Kontext: Eintrag der Zieldatei-Auswahl, wenn keine passende Datei offen ist
regview-ziel-keine = Keine passende Quelldatei geöffnet

# Kontext: Hinweis im Kasten Ziel
regview-ziel-hinweis = Der Code kommt vor die Zeile mit der Schreibmarke. Öffne die Datei im Code-Bereich und setze die Schreibmarke.

# Kontext: Name der Auswahl des Zielsystems
regview-system = Zielsystem

# Kontext: Überschrift des Kastens Vergleich in der Seitenspalte
regview-vergleich = Vergleich

# Kontext: Zeile im Kasten Vergleich
regview-vergleich-standard = Standard

# Kontext: Zeile im Kasten Vergleich
regview-vergleich-gewaehlt = Gewählt

# Kontext: Wert im Kasten Vergleich, wenn nichts bekannt ist
regview-vergleich-unbekannt = unbekannt

# Kontext: Überschrift der Quellen der Chipdaten
regview-quellen = Quellen der Daten

# Kontext: Hinweis: Chipdaten insgesamt nicht abgeglichen
regview-chip-ungeprueft = Dieser Chip ist nicht gegen die Quellen abgeglichen.

# Kontext: Grund, warum Einfügen und Kopieren gesperrt sind
regview-grund-nichts-geaendert = Es wurde noch kein Register geändert.

# Kontext: Grund, warum Einfügen gesperrt ist
regview-grund-gesperrt = Alle geänderten Register sind gesperrt. Erlaube sie unter Ausgabe, wenn du sie brauchst.

# Kontext: Grund, warum Einfügen gesperrt ist
regview-grund-kein-code = Es gibt keinen Code zum Einfügen.

# Kontext: Grund, warum Einfügen gesperrt ist
regview-grund-keine-asm = Keine Assembler-Datei geöffnet. Öffne eine .asm-Datei im Code-Bereich oder kopiere den Code.

# Kontext: Grund, warum Einfügen gesperrt ist
regview-grund-keine-bas = Keine BASIC-Datei geöffnet. Öffne eine .bas-Datei im Code-Bereich oder kopiere den Code.

# Kontext: Meldung beim Kopieren ohne Code
regview-nichts-zu-kopieren = Es gibt noch keinen Code zum Kopieren.

# Kontext: Meldung nach dem Kopieren
regview-kopiert = Code in die Zwischenablage kopiert.

# Kontext: Meldung, wenn die Zwischenablage nicht erreichbar ist
regview-kopieren-fehlt = Die Zwischenablage ist nicht erreichbar. Markiere den Code in der Vorschau und kopiere ihn mit Cmd/Strg+C.

# Kontext: Meldung nach dem Einfügen; { $datei } Zieldatei, { $zeile } Zeile
regview-eingefuegt = Code in { $datei } eingefügt (vor Zeile { $zeile }). Rückgängig im Editor mit Cmd/Strg+Z.

# Kontext: Meldung, wenn die Zieldatei nicht geladen ist; { $datei }
regview-einfuegen-fehlt = { $datei } ist nicht geladen. Öffne die Datei im Code-Bereich.

# Kontext: Leerzustand der Ansicht Register ohne Projekt
regview-leer-titel = Kein Projekt geöffnet

# Kontext: Leerzustand der Ansicht Register ohne Projekt
regview-leer-text = Der Register-Designer richtet sich nach dem Zielsystem deines Projekts. Öffne ein Projekt, um Register einzustellen.

# Kontext: Knopf im Leerzustand
regview-leer-oeffnen = Projekt öffnen …

# Kontext: Knopf im Leerzustand
regview-leer-neu = Neues Projekt …

# Kontext: Leerzustand der Ansicht Register für ein Ziel ohne Registerdaten
regview-ohnedaten-titel = Keine Registerdaten für dieses Ziel

# Kontext: Leerzustand; { $system } ist das Zielsystem
regview-ohnedaten-text = Für { $system } gibt es noch keine Registerdaten. Der Register-Designer kennt C64, C128, Plus/4, C16, VC-20, Atari 8-Bit und MEGA65.

# Kontext: Knopf im Leerzustand
regview-ohnedaten-einst = Projekt-Einstellungen …

# Kontext: Hinweis, solange die Registerdaten geladen werden
regview-laedt = Registerdaten werden geladen …

# Kontext: zweite Reihe Daten
nav-daten-register = Register

# Kontext: Titel des Bereichs
view-title-register = Register-Designer

# Kontext: Fehlermeldung des Kerns; { $reg } ist das Register
err-regs-unbekannt = Das Register { $reg } ist unbekannt.

# Kontext: Fehlermeldung des Kerns; { $detail } ist die Ursache
err-regs-ziel = Für das Zielsystem lassen sich keine Registerdaten laden: { $detail }

# Kontext: Variante des BASIC-Codes
regview-variante-asm = Inline-Assembler (#asm)

# Kontext: Name der Farbtafel; { $name } ist das Register
regview-farbtafel = Farbtafel { $name }

# Kontext: Name eines Felds der Farbtafel; { $ton } Farbton, { $hell } Helligkeit, { $farbe } Farbwert
regview-farbe-ansage = Farbton { $ton }, Helligkeit { $hell }, { $farbe }

# Kontext: Zeile über der Farbtafel; { $ton } Farbton, { $hell } Helligkeit
regview-farbe-gewaehlt = Farbton { $ton } · Helligkeit { $hell }

# Kontext: Schalter Atari: Schattenregister
regview-opt-schatten = Schatten beschreiben

# Kontext: Hinweis unter dem Schalter Atari; { $schatten } Name des Schattens
regview-opt-schatten-an = Empfohlen: Der Code schreibt { $schatten }. Das Betriebssystem kopiert den Wert in jedem Bild ins Hardwareregister.

# Kontext: Hinweis unter dem Schalter Atari; { $schatten } Name des Schattens
regview-opt-schatten-aus = Das Betriebssystem überschreibt das Hardwareregister in jedem Bild wieder mit { $schatten }.

# Kontext: Hinweis zum Attract-Modus des Atari
regview-attract = Nach längerer Zeit ohne Tastendruck verändert das Betriebssystem die Farben (Attract-Modus).

# Kontext: Schalter MEGA65
regview-opt-freischalten = VIC-IV freischalten

# Kontext: Hinweis zum Schalter VIC-IV freischalten
regview-opt-freischalten-hinweis = Schreibt vorher $47 und $53 nach $D02F. Ein Zugriff des DOS auf das interne Laufwerk setzt den Schlüssel zurück: Schalte nach jedem Diskettenzugriff erneut frei.

# Kontext: Überschrift des Kastens für einen Wert über mehrere Register; { $name } ist der Name
regview-gesamtwert = Gesamtwert { $name } ({ $bits } Bit)

# Kontext: Name der Bedienung eines Werts über mehrere Register
regview-gesamtwert-label = Gesamtwert { $name }

# Kontext: Zeile im Kasten Vergleich: Wert aus dem Quelltext
regview-vergleich-quelle = Quelltext

# Kontext: Fundstelle; { $datei } Datei, { $zeile } Zeile
regview-quelle-stelle = { $datei }, Zeile { $zeile }

# Kontext: Knopf im Kasten Vergleich
regview-ersetzen = Im Quelltext ersetzen

# Kontext: Hinweis: Der Wert lässt sich nicht an einer Stelle ersetzen
regview-ersetzen-nicht = Der Wert steht nicht an einer eindeutigen Stelle. Füge den neuen Code ein.

# Kontext: Meldung: Stelle im Quelltext geändert
regview-ersetzen-geaendert = Die Stelle im Quelltext hat sich geändert. Übernimm die Zeile erneut.

# Kontext: Meldung nach dem Ersetzen; { $datei }, { $zeile }
regview-ersetzt = Wert in { $datei }, Zeile { $zeile }, ersetzt. Rückgängig im Editor mit Cmd/Strg+Z.

# Kontext: Meldung beim Übernehmen ohne Quelldatei
regview-lesen-keine-quelle = Öffne eine Assembler- oder BASIC-Datei im Code-Bereich und setze die Schreibmarke auf einen Registerzugriff.

# Kontext: Meldung: kein Zugriff gefunden
regview-lesen-nichts = Hier wurde kein Zugriff auf ein Register erkannt.

# Kontext: Meldung: Wert berechnet; { $reg }, { $zeile }
regview-lesen-berechnet = { $reg } in Zeile { $zeile }: berechnet, nicht erkannt.

# Kontext: Meldung nach dem Übernehmen; { $n } Anzahl
regview-lesen-uebernommen = { $n ->
    [one] 1 Register aus dem Quelltext übernommen.
   *[other] { $n } Register aus dem Quelltext übernommen.
 }
