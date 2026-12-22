# SPDX-License-Identifier: GPL-3.0-or-later
# Texte der Oberfläche: neuprojekt (aus crates/vc-gui/src/neuprojekt.rs extrahiert, Wortlaut unverändert)

# Kontext: neuprojekt.rs, ok_or
neuprojekt-keine-vorlage-gewaehlt = keine Vorlage gewählt

# Kontext: neuprojekt.rs, Text
neuprojekt-zeichensatz-nicht-angelegt-e = Zeichensatz nicht angelegt: { $e }

# Kontext: neuprojekt.rs, Text
neuprojekt-git-init-ist-fehlgeschlagen-ist-git = git init ist fehlgeschlagen (ist Git installiert?). .gitignore wurde trotzdem angelegt.

# Kontext: neuprojekt.rs, log.push
neuprojekt-neues-projekt-data-templates-index-json = Neues Projekt: data/templates/index.json fehlt.

# Kontext: neuprojekt.rs, Text
neuprojekt-projekt-angelegt-p1 = Projekt angelegt: { $p1 }

# Kontext: neuprojekt.rs, Text
neuprojekt-hardware-profil = Hardware-Profil

# Kontext: neuprojekt.rs, chip
neuprojekt-gueltig = gültig

# Kontext: neuprojekt.rs, text
neuprojekt-cpu-p1-p2 = CPU { $p1 } · { $p2 }

# Kontext: neuprojekt.rs, wahl
neuprojekt-assembler = Assembler

# Kontext: neuprojekt.rs, klein
neuprojekt-fuer-diese-kombination-aus-zielsystem-und = Für diese Kombination aus Zielsystem und Sprache gibt es keine Vorlage.

# Kontext: neuprojekt.rs, klein
neuprojekt-basic-wird-im-dialekt-des-zielsystems = BASIC wird im Dialekt des Zielsystems geschrieben, ohne Zeilennummern und mit Labels (@name). Beim Build entsteht daraus das native Programm.

# Kontext: neuprojekt.rs, Text
neuprojekt-projekt-details = PROJEKT-DETAILS

# Kontext: neuprojekt.rs, Text
neuprojekt-projektname = Projektname

# Kontext: neuprojekt.rs, text
neuprojekt-nur-buchstaben-ziffern-und = Nur Buchstaben (auch ä ö ü ß), Ziffern, _ und -, höchstens 48 Zeichen

# Kontext: neuprojekt.rs, Text
neuprojekt-speicherort = Speicherort

# Kontext: neuprojekt.rs, knopf
neuprojekt-waehlen = Wählen …

# Kontext: neuprojekt.rs, Text
neuprojekt-basic-dialekt = BASIC-Dialekt

# Kontext: neuprojekt.rs, Text
neuprojekt-videonorm = Videonorm

# Kontext: neuprojekt.rs, Text
neuprojekt-speicherausbau = Speicherausbau

# Kontext: neuprojekt.rs, Text
neuprojekt-standard-emulator = Standard-Emulator

# Kontext: neuprojekt.rs, wahl
neuprojekt-p1-einstellungen = { $p1 } (Einstellungen)

# Kontext: neuprojekt.rs, text
neuprojekt-weicht-von-den-einstellungen-ab-wird = weicht von den Einstellungen ab: wird in der Projektdatei gespeichert

# Kontext: neuprojekt.rs, klein
neuprojekt-aus-den-einstellungen = aus den Einstellungen

# Kontext: neuprojekt.rs, Text
neuprojekt-emulator = Emulator

# Kontext: neuprojekt.rs, Text
neuprojekt-p1-hardware = { $p1 } (Hardware)

# Kontext: neuprojekt.rs, Text
neuprojekt-startziel-f5 = Startziel (F5)

# Kontext: neuprojekt.rs, Text
neuprojekt-diskette = Diskette

# Kontext: neuprojekt.rs, Text
neuprojekt-dein-rom-hat-vorrang-nur-ein = Ein ROM-Satz hat Vorrang (nur als Verweis in der Datei); sonst der Satz VC-Standard als Kopie.

# Kontext: neuprojekt.rs, Text
neuprojekt-immer-der-eigene-satz-vc-standard = Immer der eigene Satz VC-Standard (CC0) als Kopie mit HERKUNFT.txt: das Projekt lässt sich weitergeben.

# Kontext: neuprojekt.rs, Text
neuprojekt-kein-zeichensatz-du-legst-spaeter-im = Kein Zeichensatz; du legst später im Zeichensatz-Editor einen an.

# Kontext: neuprojekt.rs, Text
neuprojekt-zeichensatz-des-projekts = Zeichensatz des Projekts

# Kontext: neuprojekt.rs, wahl
neuprojekt-automatisch = Automatisch

# Kontext: neuprojekt.rs, wahl
neuprojekt-nur-standard-eigen = Nur Standard (eigen)

# Kontext: neuprojekt.rs, wahl
neuprojekt-keinen = Keinen

# Kontext: neuprojekt.rs, label
neuprojekt-readme-md-mit-bauhinweisen-anlegen = README.md mit Build-Hinweisen anlegen

# Kontext: neuprojekt.rs, label
neuprojekt-git-repository-anlegen-gitignore-fuer-build = Git-Repository anlegen (.gitignore für build/ und .vcbackup/)

# Kontext: neuprojekt.rs, karte
neuprojekt-weitere-zielsysteme = Weitere Zielsysteme

# Kontext: neuprojekt.rs, Text
neuprojekt-dateistruktur = Dateistruktur

# Kontext: neuprojekt.rs, chip
neuprojekt-n-dateien = { $n ->
    [one] 1 Datei
   *[other] { $n } Dateien
 }

# Kontext: neuprojekt.rs, Text
neuprojekt-entsteht-beim-bauen = entsteht beim Build

# Kontext: neuprojekt.rs, text
neuprojekt-ziel-p1-norm-p3-p4 = Ziel: { $p1 }{ $norm } · { $p3 }{ $p4 }

# Kontext: neuprojekt.rs, knopf
neuprojekt-abbrechen = Abbrechen

# Kontext: neuprojekt.rs, knopf
neuprojekt-projekt-erstellen-und-oeffnen = Projekt erstellen und öffnen

# Kontext: neuprojekt.rs, abschnitt
neuprojekt-neues-projekt-erstellen = Neues Projekt erstellen

# Kontext: neuprojekt.rs, abschnitt
neuprojekt-zielsystem-vorlage-und-details-waehlen = Zielsystem, Vorlage und Details wählen

# Kontext: manuell
neuprojekt-fehlt = fehlt

# Kontext: manuell
neuprojekt-keine = keine

neuprojekt-readme-kopf = Projekt für { $sys } ({ $vorlage }), angelegt mit VintageCoder.
neuprojekt-readme-bauen = Build: F7 (oder `vcc build .`)
neuprojekt-readme-starten = Starten: F5
neuprojekt-readme-debuggen = Debuggen: F6
