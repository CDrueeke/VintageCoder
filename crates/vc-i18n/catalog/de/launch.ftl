# SPDX-License-Identifier: GPL-3.0-or-later
# Texte der Oberfläche: launch (aus crates/vc-ide/src/launch.rs extrahiert, Wortlaut unverändert)

# Kontext: launch.rs, Text
launch-cmd-e = { $cmd }: { $e }

# Kontext: launch.rs, Text
launch-rueckgabewert-c = , Rückgabewert { $c }

# Kontext: launch.rs, Text
launch-der-emulator-hat-sich-sofort-beendet = Der Emulator hat sich sofort beendet{ $code }. Fehlende ROM-Dateien? Siehe Einstellungen ▸ ROMs.

# Kontext: launch.rs, Text
launch-ausgabe-des-emulators = Ausgabe des Emulators:

# Kontext: launch.rs, ok_or_else
launch-atari800-nicht-gefunden-p1-oder-pfad = atari800 nicht gefunden ({ $p1 } oder Pfad unter Einstellungen eintragen)

# Kontext: launch.rs, Text
launch-rel-e = { $rel }: { $e }

# Kontext: launch.rs, ok_or
launch-mega65-rom-nicht-gefunden = MEGA65-ROM nicht gefunden

# Kontext: launch.rs, Text
launch-mega65-start-fehlgeschlagen-e = MEGA65-Start fehlgeschlagen: { $e }

# Kontext: launch.rs, Text
launch-xemu-programm-wird-mit-prg-im = Xemu (Programm wird mit -prg im C65-Modus geladen und gestartet)

# Kontext: launch.rs, Text
launch-xemu-programm-mit-run = Xemu (Programm wird über den Monitor geladen und mit RUN gestartet; dauert ca. 15 s)
launch-xemu-programm-wird-ueber-den-monitor = Xemu (Programm wird über den Monitor geladen, Start bei ${ $entry }; dauert ca. 15 s)

# Kontext: launch.rs, ok_or
launch-prog-vice-nicht-gefunden = { $prog } (VICE) nicht gefunden

# Kontext: launch.rs, Text
launch-cmd-p2 = { $cmd } { $p2 }

# Kontext: launch.rs, Err
launch-mega65-einlegen-im-emulator-ist-noch = MEGA65: Einlegen im Emulator ist noch nicht umgesetzt

# Kontext: launch.rs, ok_or
launch-p1-vice-nicht-gefunden = { $p1 } (VICE) nicht gefunden

# Kontext: launch.rs, Err
launch-die-ultimate-hardware-spielt-nur-c64 = Die Ultimate-Hardware spielt nur C64-Programme

# Kontext: launch.rs, Err
launch-auf-der-ultimate-lassen-sich-nur = Auf der Ultimate lassen sich nur .prg-Programme und .crt-Module starten (keine Diskette)

# Kontext: launch.rs, Text
launch-who-modul-gestartet-p2-bytes = { $who }: Modul gestartet ({ $p2 } Bytes)

# Kontext: launch.rs, Text
launch-who-programm-gestartet-p2-bytes = { $who }: Programm gestartet ({ $p2 } Bytes)
launch-who-programm-geladen-p2-bytes = { $who }: Programm geladen, nicht gestartet ({ $p2 } Bytes)

# Kontext: launch.rs, Err
launch-die-mega65-hardware-spielt-nur-mega65 = Die MEGA65-Hardware spielt nur MEGA65-Programme

# Kontext: launch.rs, Text
launch-p1-programm-gestartet-start-bei-entry = { $p1 }: Programm gestartet, Start bei ${ $entry }
launch-p1-programm-geladen-start-bei-entry = { $p1 }: Programm geladen (nicht gestartet), Start bei ${ $entry }

# Kontext: launch.rs, Err
launch-unbekannter-maschinentyp-k = unbekannter Maschinentyp '{ $k }'

# Kontext: launch.rs, Err
launch-diskette-auf-hardware-starten-gibt-es = Diskette auf Hardware starten gibt es nur für den MEGA65

# Kontext: launch.rs, Err
launch-eine-diskette-laesst-sich-nur-ueber = Eine Diskette lässt sich nur über Ethernet auf den MEGA65 bringen (Einstellungen ▸ Ziele und Hardware ▸ MEGA65, Verbindung „Ethernet“)
launch-laufwerke-nicht-moeglich = Weitere Disketten werden nicht eingelegt: Beim Start mit { $e } geht das nicht.
launch-startdiskette-nicht-geschrieben = Die Diskette { $f } wurde bei diesem Build nicht geschrieben; gestartet wird nur das Programm.
launch-startdiskette-nicht-hier = Die Diskette { $f } wird nicht eingelegt (bei { $e } geht das nicht); gestartet wird nur das Programm.
launch-startdiskette-format = Die Diskette { $f } passt nicht zum Zielsystem; gestartet wird nur das Programm.
launch-startdiskette-ohne-programm = Auf der Diskette { $f } steht kein ladbares Programm zu { $p }: Es wird direkt in den Speicher geladen, die Diskette liegt in Laufwerk 8.
launch-startdiskette-atari = Die Diskette { $f } liegt in D1:. Sie ist nicht bootfähig (ohne DOS), deshalb wird das Programm direkt gestartet.
launch-startdiskette-nur-programm = Die Diskette { $f } geht NICHT mit: Über diese Verbindung wird nur das Programm übertragen. Für die Diskette muss die Maschine auf Ethernet stehen.

# Kontext: dbgsitzung.rs, Meldung beim Debugstart
launch-debug-ohne-diskette = Die Diskette { $f } geht beim Debuggen NICHT mit: F6 überträgt nur das Programm.
launch-startdiskette-geht-nicht-mit = Die Diskette { $f } geht NICHT mit, nur das Programm wird übertragen: { $grund }
launch-laufwerk-abbild-fehlt = Laufwerk { $n }: { $f } liegt noch nicht vor (kein Build) und wird nicht eingelegt.
launch-laufwerk-xemu-nur-neun = Laufwerk { $n }: { $f } wird nicht eingelegt, Xemu hat neben der Startdiskette nur Laufwerk 9.
launch-laufwerk-mega65-nur-neun = Laufwerk { $n }: { $f } wird nicht eingelegt, am MEGA65 geht neben der Startdiskette nur Laufwerk 9.
launch-laufwerk-mega65-geht-nicht-mit = Laufwerk 9: { $f } wird nicht eingelegt, gestartet wird nur mit der Startdiskette: { $grund }
launch-laufwerke-ohne-startdiskette = Weitere Disketten werden nicht eingelegt, weil keine Startdiskette mitgeht.
launch-laufwerk-format = Laufwerk { $n }: Das Format von { $f } passt nicht zum Zielsystem; nicht eingelegt.
launch-laufwerk-luecke = { $f } wird nicht in { $n } eingelegt: atari800 füllt die Laufwerke ohne Lücke, zuerst fehlt { $frei }.
launch-m65-open-roms-basic = Hinweis: Die Open ROMs führen BASIC-65-Programme (ab $2001) nicht aus, es erscheint nur „READY.“. Nimm für BASIC-Programme am MEGA65 das Original-ROM (Einstellungen ▸ ROMs).
launch-denise-vic-passt-nicht = Das VIC-II-Modell { $m } passt nicht zur Videonorm { $n } des Projekts und wird nicht gesetzt: die Videonorm des Projekts gilt.
launch-denise-nicht-gefunden = Denise wurde nicht gefunden. Installiere es oder trage den Pfad des Programms unter Einstellungen ▸ Ziele ein. { $hinweis }
launch-denise-portabel-installieren = Unter Einstellungen ▸ Ziele kannst du Denise auf Klick portabel installieren.
launch-denise-diskette-kein-prg = Denise startet von der Diskette nur ein PRG: „{ $f }“ ist keins. Starte ein PRG oder nimm die Diskette aus den Projekteinstellungen.
launch-denise-dauert = Denise braucht, bis das Programm läuft, einige Sekunden bis rund eine halbe Minute, von einer Diskette länger (gemessen mit Denise 3.0); bis dahin zeigt das Fenster nur den BASIC-Anfangsbildschirm.
