# BASIC in Assembler umwandeln

Der Befehl **BASIC in Assembler umwandeln** soll das offene BASIC-Programm (`.bas`) in Assembler-Quelltext übersetzen. In dieser Version gibt es ihn in der Oberfläche **noch nicht**: Menü und Befehlspalette zeigen ihn nicht.

Die Umwandlung gibt es schon auf der Kommandozeile: `vcc basic2asm programm.bas --target c64 -o programm.asm`. Die Schalter, die Stufen und die Grenzen stehen auf der Seite [BASIC: Werkzeuge](help:basic-tools).

Die Umwandlung ist mechanisch: Sie ersetzt BASIC-Anweisungen durch Aufrufe von Unterprogrammen. Prüfe das Ergebnis von Hand; nicht jedes BASIC-Programm lässt sich vollständig übertragen. Siehe auch [BASIC](help:basic).
