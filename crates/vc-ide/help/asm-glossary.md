# Assembler: Glossar

Die Begriffe des Handbuchs in Kürze. Fachbegriffe, die auch im Deutschen englisch heißen, stehen hier unter ihrem englischen Namen.

| Begriff | Bedeutung |
|---|---|
| Adressierungsart | die Weise, wie ein Befehl seinen Operanden findet, zum Beispiel unmittelbar (`#$01`) oder indiziert (`$0400,x`) |
| Akkumulator | das Register A, mit dem die meisten Rechnungen laufen |
| Assembler | das Programm, das Quelltext in Maschinencode übersetzt |
| Bank | ein Speicherbereich, der an dieselben Adressen eingeblendet werden kann wie ein anderer |
| BASIC-Stub | eine BASIC-Zeile mit `SYS`, damit `RUN` das Maschinenprogramm startet |
| Build | der Lauf, der aus Quelltext die fertigen Dateien macht |
| Byte, Word | 8 Bit und 16 Bit; ein Word liegt mit dem Low-Byte zuerst im Speicher |
| Carry | das Flag für den Übertrag bei Addition, Subtraktion, Vergleich und Schieben |
| Direktive | eine Anweisung an den Assembler selbst, beginnt mit einem Punkt |
| Durchlauf | ein vollständiger Gang durch den Quelltext; der Assembler macht mehrere, bis alle Adressen feststehen |
| Flag | ein einzelnes Bit im Statusregister, etwa Carry, Zero oder Negative |
| Include | das Einfügen einer anderen Datei an einer Stelle |
| Indexregister | X und Y (beim 45GS02 auch Z), die zu einer Adresse addiert werden |
| Konstante | ein Name für einen Wert, der sich nicht ändert |
| Label | ein Name für die Adresse an einer Stelle |
| Listing | die Ausgabe mit Adresse, Bytes und Quelltext nebeneinander |
| Makro | ein benanntes Stück Quelltext, das beim Aufruf eingesetzt wird, mit Parametern |
| Maschinencode | die Bytes, die der Prozessor ausführt |
| Mnemonic | die Kurzform eines Befehls, etwa `lda` |
| Opcode | das erste Byte eines Befehls (beim 45GS02 auch mit Vorsilben), das Befehl und Adressierungsart festlegt |
| Operand | der Wert oder die Adresse, mit der ein Befehl arbeitet |
| Program Counter | die Adresse des nächsten Befehls; im Quelltext `*` |
| Register | ein Speicherplatz im Prozessor |
| Scope | ein Geltungsbereich für Namen, geschrieben mit `{ }` |
| Segment | ein zusammenhängender Speicherbereich mit eigener Startadresse |
| Stack | der Speicher in Seite 1 (`$0100`–`$01FF`), auf den Rücksprungadressen und gesicherte Register wandern |
| Stackpointer | das Register, das die aktuelle Stelle im Stack angibt |
| Symbol | ein Name mit Wert: Label, Konstante oder Variable |
| Taktzyklus | ein Takt des Prozessors; die Dauer eines Befehls wird in Taktzyklen gezählt |
| Variable | ein Name, dessen Wert sich beim Übersetzen ändern darf (`.var`) |
| Vorwärtsreferenz | ein Name, der benutzt wird, bevor er definiert ist |
| Zeropage | die ersten 256 Bytes (`$00`–`$FF`), mit kürzeren und schnelleren Befehlen |
| Zweierkomplement | die Darstellung negativer Zahlen; `-1` ist als Byte `$FF` |

Siehe auch: [Grundlagen der CPU](help:asm-cpu-basics), [Konventionen](help:asm-conventions).
