# SPDX-License-Identifier: GPL-3.0-or-later
# Texte der Oberfläche: emu (aus crates/vc-emu/src/atari800.rs extrahiert, Wortlaut unverändert)

# Kontext: atari800.rs, ok_or_else
emu-atari800-nicht-gefunden-p1 = atari800 nicht gefunden ({ $p1 })

# Kontext: atari800.rs, Err
emu-atari800-monitor-meldet-sich-nicht = atari800-Monitor meldet sich nicht

# Kontext: atari800.rs, Err
emu-emulator-laeuft-zuerst-anhalten-haltepunkt-oder = Emulator läuft – zuerst anhalten (Haltepunkt oder F8 im Emulatorfenster)

# Kontext: atari800.rs, Err
emu-atari800-antwortet-nicht-auf-cmd = atari800 antwortet nicht auf '{ $cmd }'

# Kontext: atari800.rs, Err
emu-atari800-meldet-zeile-und-zyklus-nicht = atari800 meldet Zeile und Zyklus nicht

# Kontext: atari800.rs, Err
emu-speicher-nicht-lesbar = Speicher nicht lesbar

# Kontext: atari800.rs, Err
emu-atari800-laesst-sich-nicht-per-befehl = atari800 lässt sich nicht per Befehl anhalten – im Emulatorfenster F8 drücken

# Kontext: fujisan.rs, ok_or_else
emu-fujisan-nicht-gefunden-p1 = Fujisan nicht gefunden ({ $p1 })

# Kontext: fujisan.rs, Err
emu-fujisan-wurde-beendet-st-bevor-der = Fujisan wurde beendet ({ $st }), bevor der TCP-Server antwortete

# Kontext: fujisan.rs, Err
emu-fujisan-antwortet-auf-port-port-nicht = Fujisan antwortet auf Port { $port } nicht: { $e }

# Kontext: fujisan.rs, ok_or
emu-keine-adresse = keine Adresse

# Kontext: fujisan.rs, Err
emu-auf-dem-port-antwortet-kein-fujisan = auf dem Port antwortet kein Fujisan: { $hello }

# Kontext: fujisan.rs, Err
emu-fujisan-hat-die-verbindung-geschlossen = Fujisan hat die Verbindung geschlossen

# Kontext: fujisan.rs, Text
emu-antwort-von-fujisan-nicht-lesbar-e = Antwort von Fujisan nicht lesbar: { $e }

# Kontext: fujisan.rs, Err
emu-fujisan-antwortet-nicht-e = Fujisan antwortet nicht: { $e }

# Kontext: fujisan.rs, Err
emu-name-p2 = { $name }: { $p2 }

# Kontext: fujisan.rs, Err
emu-der-fujisan-debugger-laedt-nur-xex = Der Fujisan-Debugger lädt nur .xex-Dateien (Diskettenabbilder und Module bitte mit atari800 debuggen)

# Kontext: fujisan.rs, Err
emu-pcx-datei-nicht-lesbar-erwartet-8 = PCX-Datei nicht lesbar (erwartet: 8 Bit, eine Ebene, RLE)

# Kontext: fujisan.rs, Err
emu-pcx-datei-palette-fehlt = PCX-Datei: Palette fehlt

# Kontext: fujisan.rs, ok_or
emu-pcx-datei-abgeschnitten = PCX-Datei abgeschnitten

# Kontext: fujisan.rs, Text
emu-fujisan-von-https-github-com-pedgarcia = Fujisan von https://github.com/pedgarcia/fujisan/releases installieren oder mit „vcc emulator install fujisan“ laden

# Kontext: fujisan.rs, Err
emu-emulator-laeuft-zuerst-anhalten = Emulator läuft – zuerst anhalten

# Kontext: fujisan.rs, Err
emu-pc-liegt-zu-nah-am-speicherende = PC liegt zu nah am Speicherende für den Vorspann

# Kontext: fujisan.rs, Err
emu-register-setzen-fehlgeschlagen-pc-ist-p1 = Register setzen fehlgeschlagen: PC ist ${ $p1 } statt ${ $p2 } (Vorspann im ROM?)

# Kontext: fujisan.rs, ok_or
emu-screen-capture-nennt-keine-datei = screen.capture nennt keine Datei

# Kontext: fujisan.rs, ok_or_else
emu-register-k-nicht-lesbar = Register { $k } nicht lesbar

# Kontext: fujisan.rs, Err
emu-schreiben-ueber-ffff-hinaus = Schreiben über $FFFF hinaus

# Kontext: install.rs, ok_or
emu-konfigurationsordner-nicht-ermittelbar = Konfigurationsordner nicht ermittelbar

# Kontext: install.rs, Err
emu-pruefsumme-stimmt-nicht-erwartet-p1-erhalten = Prüfsumme stimmt nicht (erwartet { $p1 }, erhalten { $got }); die Datei wurde gelöscht

# Kontext: install.rs, Text
emu-tar-nicht-ausfuehrbar-e = tar nicht ausführbar: { $e }

# Kontext: install.rs, Err
emu-fuer-dieses-paket-ist-keine-pruefsumme = Für dieses Paket ist keine Prüfsumme hinterlegt; es wird nicht geladen

# Kontext: install.rs, Text
emu-p1-p2-ist-bereits-installiert-p3 = { $p1 } { $p2 } ist bereits installiert: { $p3 }

# Kontext: install.rs, Text
emu-curl-nicht-ausfuehrbar-e = curl nicht ausführbar: { $e }

# Kontext: install.rs, Text
emu-pruefe-sha-256 = Prüfe SHA-256 …

# Kontext: install.rs, Text
emu-packe-aus = Packe aus …

# Kontext: install.rs, Text
emu-fertig-p1 = Fertig: { $p1 }

# Kontext: lib.rs, ok_or
emu-mega65-rom-nicht-gefunden = MEGA65-ROM nicht gefunden

# Kontext: lib.rs, Err
emu-diese-anbindung-hat-keinen-debugger-und = Diese Anbindung hat keinen Debugger- und Test-Adapter

# Kontext: lib.rs, Err
emu-adapter-other-ist-unbekannt = Adapter „{ $other }“ ist unbekannt

# Kontext: lib.rs, Err
emu-datenhaltepunkte-werden-von-diesem-adapter-nicht = Datenhaltepunkte werden von diesem Adapter nicht unterstützt

# Kontext: lib.rs, Err
emu-register-setzen-wird-von-diesem-adapter = Register setzen wird von diesem Adapter nicht unterstützt

# Kontext: lib.rs, Err
emu-zyklenmessung-wird-von-diesem-adapter-nicht = Zyklenmessung wird von diesem Adapter nicht unterstützt

# Kontext: lib.rs, Err
emu-das-bild-des-emulators-ist-mit = Das Bild des Emulators ist mit diesem Adapter nicht abrufbar

# Kontext: lib.rs, Err
emu-texteingabe-wird-von-diesem-adapter-nicht = Texteingabe wird von diesem Adapter nicht unterstützt

# Kontext: lib.rs, Text
emu-paket-pkg-der-distribution-installieren-z = Paket „{ $pkg }“ der Distribution installieren, z. B. sudo apt install { $pkg } / sudo dnf install { $pkg } / sudo zypper install { $pkg }

# Kontext: mega65.rs, Err
emu-p-unix-sockets-gibt-es-unter = { $p }: Unix-Sockets gibt es unter Windows nicht – tcp:127.0.0.1:Port verwenden

# Kontext: mega65.rs, Err
emu-dev-schnittstelle-laesst-sich-nicht-einstellen = { $dev }: Schnittstelle lässt sich nicht einstellen

# Kontext: mega65.rs, Text
emu-keine-antwort-des-monitors-e = keine Antwort des Monitors: { $e }

# Kontext: mega65.rs, ok_or_else
emu-sd-dir-keine-mega65-rom-gefunden = { $sd_dir }: keine MEGA65.ROM gefunden

# Kontext: mega65.rs, ok_or
emu-xmega65-xemu-nicht-gefunden-vc-xemu = xmega65 (Xemu) nicht gefunden – VC_XEMU setzen

# Kontext: mega65.rs, Err
emu-keine-antwort-auf-cmd = keine Antwort auf '{ $cmd }'

# Kontext: mega65.rs, Err
emu-prg-zu-kurz = PRG zu kurz

# Kontext: mega65.rs, Err
emu-mega65-monitor-nur-schreib-haltepunkte-wertaenderung = MEGA65-Monitor: nur Schreib-Haltepunkte (Wertänderung) per Einzelschritt-Beobachtung

# Kontext: mega65.rs, Err
emu-bereich-hoechstens-256-bytes = Bereich höchstens 256 Bytes

# Kontext: mega65.rs, Err
emu-hoechstens-4-beobachtete-bereiche = höchstens 4 beobachtete Bereiche

# Kontext: ultimate.rs, Text
emu-debug-register-antwort-nicht-lesbar-p1 = Debug-Register: Antwort nicht lesbar: { $p1 }

# Kontext: ultimate.rs, Text
emu-ultimate-64-unter-host-e = Ultimate 64 unter { $host }: { $e }

# Kontext: ultimate.rs, Err
emu-keine-geraeteinformation-in-der-antwort = keine Geräteinformation in der Antwort

# Kontext: ultimate.rs, Text
emu-addr-e = { $addr }: { $e }

# Kontext: ultimate.rs, ok_or
emu-adresse-nicht-aufloesbar = Adresse nicht auflösbar

# Kontext: ultimate.rs, Text
emu-keine-verbindung-e = keine Verbindung: { $e }

# Kontext: ultimate.rs, Err
emu-netzwerkpasswort-der-ultimate-fehlt-oder-ist = Netzwerkpasswort der Ultimate fehlt oder ist falsch (403)

# Kontext: ultimate.rs, Err
emu-datenstroeme-gibt-es-nur-am-ultimate = Datenströme gibt es nur am Ultimate 64 (501)

# Kontext: ultimate.rs, Text
emu-http-status = HTTP { $status }

# Kontext: ultimate.rs, Text
emu-kein-lan-link-die-ultimate-hat = Kein LAN-Link: Die Ultimate hat kein LAN-Kabel. Die Ströme laufen nur über den LAN-Anschluss, nicht über WLAN (Meldung der Ultimate: „No Operational Network Interface“).

# Kontext: ultimate.rs, Text
emu-strom-p1-laesst-sich-nicht-what = Strom „{ $p1 }“ lässt sich nicht { $what }: { $raw }

# Kontext: ultimate.rs, Err
emu-403-netzwerkpasswort-fehlt-oder-falsch = 403: Netzwerkpasswort fehlt oder falsch

# Kontext: ultimate.rs, Err
emu-501-funktion-nur-am-ultimate-64 = 501: Funktion nur am Ultimate 64

# Kontext: ultimate.rs, Err
emu-http-c = HTTP { $c }

# Kontext: ultimate.rs, ok_or
emu-ungueltige-http-antwort = ungültige HTTP-Antwort

# Kontext: ultimate.rs, ok_or
emu-ungueltige-statuszeile = ungültige Statuszeile

# Kontext: ultimate.rs, ok_or
emu-chunked-abgeschnitten = chunked: abgeschnitten

# Kontext: ultimate.rs, ok_or
emu-chunked-laenge-fehlt = chunked: Länge fehlt

# Kontext: ultimate.rs, Text
emu-chunked-ungueltige-laenge = chunked: ungültige Länge

# Kontext: ultimate.rs, Err
emu-die-ultimate-hardware-liefert-keine-cpu = Die Ultimate-Hardware liefert keine CPU-Register

# Kontext: ultimate.rs, Err
emu-schreibzugriff-ueber-ffff-hinaus = Schreibzugriff über $FFFF hinaus

# Kontext: ultimate.rs, Err
emu-einzelschritt-gibt-es-auf-der-ultimate = Einzelschritt gibt es auf der Ultimate-Hardware nicht

# Kontext: ultimate.rs, Err
emu-haltepunkte-gibt-es-auf-der-ultimate = Haltepunkte gibt es auf der Ultimate-Hardware nicht

# Kontext: vice.rs, ok_or
emu-name-vice-nicht-gefunden = { $name } (VICE) nicht gefunden

# Kontext: vice.rs, Err
emu-vice-monitor-nicht-erreichbar = VICE-Monitor nicht erreichbar

# Kontext: vice.rs, Text
emu-zeitueberschreitung-bei-vice-befehl-0x-code = Zeitüberschreitung bei VICE-Befehl 0x{ $code }

# Kontext: vice.rs, Err
emu-ressource-name-ist-keine-zahl = Ressource { $name } ist keine Zahl

# Kontext: vice.rs, Err
emu-ressource-name-antwort-zu-kurz = Ressource { $name }: Antwort zu kurz

# Kontext: vice.rs, ok_or_else
emu-vice-kennt-das-register-n-nicht = VICE kennt das Register { $n } nicht

# Kontext: vice.rs, Err
emu-zyklenmessung-ist-nur-fuer-x64sc-geprueft = Zyklenmessung ist nur für x64sc geprüft, nicht für { $p1 }

# Kontext: vice.rs, Err
emu-zyklenmessung-nur-fuer-pal-gemessen-videonorm = Zyklenmessung nur für PAL gemessen (Videonorm { $x })

# Kontext: vice.rs, Err
emu-vice-meldet-lin-cyc-nicht = VICE meldet LIN/CYC nicht

# Kontext: vice.rs, Err
emu-vice-palette-antwort-zu-kurz = VICE-Palette: Antwort zu kurz

# Kontext: vice.rs, Err
emu-vice-palette-eintrag-unvollstaendig = VICE-Palette: Eintrag unvollständig

# Kontext: vice.rs, Err
emu-vice-bild-antwort-zu-kurz = VICE-Bild: Antwort zu kurz

# Kontext: vice.rs, Err
emu-vice-bild-kopflaenge-info-unbekannt = VICE-Bild: Kopflänge { $info } unbekannt

# Kontext: vice.rs, Err
emu-vice-bild-bpp-bit-je-punkt = VICE-Bild: { $bpp } Bit je Punkt werden nicht unterstützt

# Kontext: vice.rs, Err
emu-vice-bild-groesse-w-h-unplausibel = VICE-Bild: Größe { $w }×{ $h } unplausibel

# Kontext: vice.rs, Err
emu-vice-palette-ist-leer = VICE-Palette ist leer

# Kontext: vice.rs, ok_or
emu-vice-bild-puffer-fehlt = VICE-Bild: Puffer fehlt

# Kontext: vice.rs, Err
emu-vice-bild-puffer-zu-kurz-p1 = VICE-Bild: Puffer zu kurz ({ $p1 } von { $p2 } Bytes)

# Kontext: vice.rs, Text
emu-vice-a-b-stuerzt-unter-windows = VICE { $a }.{ $b } stürzt unter Windows beim Einzelschritt ab – bitte VICE 3.10 oder neuer verwenden

# Kontext: receiver.rs, Text
emu-host-e = { $host }: { $e }

# Kontext: receiver.rs, ok_or_else
emu-host-keine-ipv4-adresse = { $host }: keine IPv4-Adresse

# Kontext: receiver.rs, Text
emu-der-rechner-erreicht-die-ultimate-nicht = Der Rechner erreicht die Ultimate nicht (keine Route).

# Kontext: receiver.rs, Text
emu-port-p1-ist-belegt = Port { $p1 } ist belegt.

# Kontext: receiver.rs, Text
emu-keine-berechtigung-udp-port-p1-zu = Keine Berechtigung, UDP-Port { $p1 } zu öffnen (Rechte oder Firewall).

# Kontext: receiver.rs, Text
emu-udp-empfaenger-addr-e = UDP-Empfänger { $addr }: { $e }

# Kontext: receiver.rs, Text
emu-multicast-gruppe-g-auf-iface-e = Multicast-Gruppe { $g } auf { $iface }: { $e }

# Kontext: receiver.rs, Err
emu-keine-ipv4-adresse = keine IPv4-Adresse

# Kontext: trace.rs, Text
emu-hardware-messung-v-zyklen-von-p2 = Hardware-Messung: { $v } Zyklen von ${ $p2 } bis ${ $p3 } (Hinweis, kein Urteil)

# Kontext: trace.rs, Text
emu-hardware-messung-v-zyklen-von-p2-2 = Hardware-Messung: { $v } Zyklen von ${ $p2 } bis ${ $p3 } (Hinweis, kein Urteil; { $n } Messung(en) ungültig wegen Paketverlust)

# Kontext: trace.rs, Text
emu-hardware-messung-p1-bis-p2-noch = Hardware-Messung: ${ $p1 } bis ${ $p2 } noch nicht durchlaufen

# Kontext: trace.rs, Text
emu-hardware-messung-ungueltig-paketverlust-n-messung = Hardware-Messung: ungültig (Paketverlust), { $n } Messung(en) verworfen

# Kontext: trace.rs, Text
emu-der-debug-strom-enthaelt-zyklen-mit = Der Debug-Strom enthält Zyklen mit PHI2 = 0: Er läuft nicht im Modus „6510 Only“. Modi mit VIC- oder 1541-Zyklen werden nicht ausgewertet; bitte in der Ultimate unter Data Streams → Debug Stream Mode „6510 Only“ wählen.

# Kontext: video.rs, Err
emu-header-pixel-je-zeile = Pixel je Zeile

# Kontext: video.rs, Err
emu-header-zeilen-je-paket = Zeilen je Paket

# Kontext: video.rs, Err
emu-header-zeile-ausserhalb-des-bilds = Zeile außerhalb des Bilds

# Kontext: wav.rs, Err
emu-wav-datei-voll-4-gib = WAV-Datei voll (4 GiB)

# Kontext: wav.rs, Err
emu-keine-wav-datei = keine WAV-Datei

# Kontext: wav.rs, ok_or
emu-fmt-block-fehlt = fmt-Block fehlt

# Kontext: wav.rs, ok_or
emu-data-block-fehlt = data-Block fehlt

# Kontext: wav.rs, Err
emu-nur-pcm-mit-16-bit-und = nur PCM mit 16 Bit und 1 oder 2 Kanälen (hier Format { $tag }, { $bits } Bit, { $ch } Kanäle)

# Kontext: atari800.rs, mega65.rs
emu-register-nicht-lesbar-roh = Register nicht lesbar: { $raw }

# Kontext: fujisan.rs
emu-fehler = Fehler

# Kontext: ultimate.rs (Verb in „Strom … lässt sich nicht …“)
emu-stream-starten = starten

# Kontext: ultimate.rs
emu-stream-stoppen = stoppen

# Kontext: streams/mod.rs
emu-paketlaenge-got-statt-want = Paketlänge { $got } statt { $want }

# Kontext: streams/mod.rs
emu-paketkopf-unplausibel-w = Paketkopf unplausibel: { $w }

# Kontext: streams/video.rs (Paketkopf-Felder)
emu-header-bits-je-pixel = Bits je Pixel

# Kontext: streams/video.rs
emu-header-kodierung = Kodierung

# Bildstrom (K1): VICE hat das Fortsetzen der Maschine (Monitorbefehl „exit“) auch nach Wiederholung nicht bestätigt
diag-emu-vice-resume-lost = VICE hat das Fortsetzen nicht bestätigt (Emulator reagiert nicht mehr?)

# Bildstrom (K1): dieser Adapter kann kein Bild liefern
diag-emu-stream-no-frames = Dieser Emulator liefert kein Bild für einen Bildstrom

# Bildstrom (K1): Bildrate außerhalb des erlaubten Bereichs
# Kontext: rate = angeforderte Bilder pro Sekunde, min/max = Grenzen
diag-emu-stream-bad-rate = Bildrate { $rate } außerhalb des erlaubten Bereichs ({ $min } bis { $max } Bilder pro Sekunde)

# Bildstrom (K1): der Strom endet, weil der Bildabruf mehrfach hintereinander fehlschlug
# Kontext: detail = Fehlertext des Emulators
diag-emu-stream-grab-failed = Bildstrom beendet, der Bildabruf schlug fehl: { $detail }

# Bildstrom (K1): der Arbeitsfaden des Stroms ließ sich nicht starten
# Kontext: detail = Fehlertext des Systems
diag-emu-stream-thread = Bildstrom konnte nicht gestartet werden: { $detail }

# I3b
# $got: gelieferte Byte | Beispiel: 10
# $n: erwartete Byte | Beispiel: 16
# $addr: Adresse (hex) | Beispiel: 0400
emu-fujisan-short-read = Fujisan lieferte { $got } statt { $n } Byte ab ${ $addr }
# $got: gelieferte Byte | Beispiel: 10
# $n: erwartete Byte | Beispiel: 16
emu-ultimate-short-read = readmem lieferte { $got } statt { $n } Bytes

# Kontext: mega65.rs, Err
emu-m65-port-fehlt = { $dev }: Schnittstelle nicht gefunden. MEGA65 eingeschaltet, USB-Kabel gesteckt, Portname richtig?

# Kontext: mega65.rs, Err
emu-m65-port-belegt = { $dev }: Schnittstelle ist belegt. Ein anderes Programm hält sie offen (z. B. M65Connect, m65 oder ein Terminal).

# Kontext: mega65.rs, Err
emu-m65-port-rechte = { $dev }: keine Berechtigung für die Schnittstelle (Linux: Benutzer in die Gruppe „dialout“ bzw. „uucp“ aufnehmen).

# Kontext: mega65.rs, Err
emu-m65-baud-ungueltig = Baudrate „{ $baud }“ ist keine Zahl

# Kontext: mega65.rs, Err
emu-m65-keine-antwort = { $dev }: der MEGA65-Monitor antwortet nicht. Richtige Schnittstelle, MEGA65 eingeschaltet? Sonst aus- und wieder einschalten.

# Kontext: mega65.rs, Err
emu-m65-antwort-unlesbar = { $dev }: unlesbare Antwort ({ $n } Bytes). Baudrate prüfen (der MEGA65 braucht 2000000) und ob an der Schnittstelle ein MEGA65 hängt.

# Kontext: mega65.rs, Err
emu-m65-laden-abweichung = Binäres Laden: zurückgelesene Daten weichen ab (VC_M65_FASTLOAD abschalten)

# Kontext: mega65.rs, Err
emu-m65-prg-zu-lang = Programm reicht über $FFFF hinaus und lässt sich nicht laden

# Kontext: mega65.rs, Err
emu-m65-start-verdeckt = Programm geladen, aber nicht gestartet: Bei ${ $addr } liegt für die CPU gerade ROM. Programm ab $2001 mit BASIC-Starter im Build erzeugen oder auf dem MEGA65 selbst starten.

# Kontext: mega65.rs, Err
emu-m65-nicht-am-prompt = Programm geladen, aber nicht gestartet: Auf dem MEGA65 läuft noch ein Programm (BASIC steht nicht am Prompt, vielleicht wartet es auf eine Taste). Es beenden oder den MEGA65 zurücksetzen (bis READY.) und erneut starten.

# Kontext: mega65.rs, Err
emu-m65-run-nicht-gelesen = Programm geladen, aber nicht gestartet: Der MEGA65 hat RUN nicht gelesen. Läuft dort noch ein Programm? Den MEGA65 zurücksetzen (bis READY.) und erneut starten.

# Kontext: m65eth.rs, Err
emu-m65eth-port-belegt = UDP-Port { $port } nicht verfügbar ({ $e }); läuft schon ein anderes Programm, das den MEGA65 sucht?

# Kontext: m65eth.rs, Err
emu-m65eth-nicht-gefunden = Kein MEGA65 im Netz gefunden: Fernsteuerung mit Shift + £ einschalten (Betriebsleuchte blinkt; braucht DIP-Schalter 2)

# Kontext: m65eth.rs, Sitzung, Err
emu-m65eth-keine-antwort = Der MEGA65 antwortet nicht (nach { $n } Versuchen, Vorgang { $op }): Ist die Fernsteuerung noch an (Shift + £ nach jedem Aus- und Einschalten) und das Netzwerkkabel verbunden?

# Kontext: m65eth.rs, Sitzung, Err
emu-m65eth-sendefehler = Senden an den MEGA65 fehlgeschlagen: { $e }

# Kontext: m65eth.rs, Lader, Err
emu-m65eth-echo-abweichend = Die Bestätigung des MEGA65 stimmt nicht mit dem Gesendeten überein (Übertragungsfehler oder anderes Programm auf dem Gerät).

# Kontext: m65eth.rs, Lader, Err
emu-m65eth-prg-zu-kurz = Das Programm ist zu kurz (es fehlt die Ladeadresse oder der Inhalt).

emu-m65sd-keine-partitionstabelle = SD-Karte des MEGA65: In Sektor 0 steht keine gültige Partitionstabelle. Abgebrochen.
emu-m65sd-partition-anzahl = SD-Karte des MEGA65: Erwartet wird genau eine FAT32-Partition, gefunden: { $n }. Abgebrochen.
emu-m65sd-dateisystem = SD-Karte des MEGA65: Dieses Dateisystem wird nicht unterstützt ({ $grund }). Abgebrochen.
emu-m65sd-fat-kaputt = SD-Karte des MEGA65: Das Dateisystem ist nicht in Ordnung ({ $grund }). Karte am PC prüfen. Abgebrochen.
emu-m65sd-verschieden = „{ $name }“ liegt schon auf der SD-Karte und hat einen anderen Inhalt. Ohne Bestätigung wird nicht ersetzt; es wurde nichts geschrieben.
emu-m65sd-fat-ungleich = SD-Karte des MEGA65: FAT 1 und FAT 2 sind verschieden, zum Beispiel nach einem abgebrochenen Kopieren. Es wurde nichts geschrieben. Karte in den PC stecken und reparieren lassen (Windows: chkdsk /f; macOS: Festplattendienstprogramm, Erste Hilfe; Linux: fsck.vfat).
emu-m65sd-name-ungueltig = „{ $name }“ ist kein gültiger Name für die SD-Karte.
emu-m65sd-ordner-angabe = „Ordner auf der SD-Karte“ geht so nicht: „{ $angabe }“. Jede Ebene braucht einen Namen in der Form 8.3 (höchstens 8 Zeichen, mit Endung zusätzlich Punkt und höchstens 3; Buchstaben, Ziffern, _ und -), höchstens 6 Ebenen, getrennt mit /.
emu-m65sd-ordner-fehlt = Den Ordner „{ $ordner }“ gibt es nicht auf der SD-Karte. VintageCoder legt keine Ordner an: Bitte lege ihn am PC oder im Dateimanager des MEGA65 an. Es wurde nichts geschrieben.
emu-m65sd-ordner-keine-datei = „{ $ordner }“ ist auf der SD-Karte eine Datei und kein Ordner. Es wurde nichts geschrieben.
emu-m65sd-ordner-versteckt = Der Ordner „{ $ordner }“ ist versteckt oder ein Systemordner; der MEGA65 findet ihn nicht. Es wurde nichts geschrieben.
emu-m65sd-ordner-name = Der Ordner „{ $ordner }“ hat neben seinem Kurznamen einen abweichenden langen Namen; der MEGA65 und VintageCoder verwenden nur Ordner, deren Name in die Form 8.3 passt. Es wurde nichts geschrieben.
emu-m65sd-einhaengen-ordner = Der MEGA65 konnte nicht in den Ordner „{ $ordner }“ wechseln (Hypervisor-Fehler { $code }); es wurde nichts eingehängt.
emu-m65sd-name-belegt = Auf der SD-Karte gibt es „{ $name }“ schon als etwas anderes (Ordner, schreibgeschützte oder versteckte Datei, anderer langer Name). Es wurde nichts geschrieben.
emu-m65sd-datei-anders = „{ $name }“ liegt schon auf der SD-Karte, ist aber anders groß oder nicht zusammenhängend. Bitte dort löschen oder umbenennen. Es wurde nichts geschrieben.
emu-m65sd-geschuetzt = „{ $name }“ gehört zum System des MEGA65 und wird nicht ersetzt. Gib der Diskette einen anderen Namen.
emu-m65sd-keine-d81 = „{ $name }“ ist kein D81-Abbild mit 819200 Byte.
emu-m65sd-keine-d64 = „{ $name }“ ist kein D64-Abbild mit 174848 Byte (35 Spuren ohne Fehlerbytes). Es wurde nichts geschrieben.
emu-m65sd-d64-cluster = „{ $name }“: Die SD-Karte ist mit { $kb } KB großen Clustern formatiert. Eine D64 hängt der MEGA65 nur bei 2 oder 4 KB ein. Nimm eine D81 oder eine mit dem MEGA65 formatierte Karte. Es wurde nichts geschrieben.
emu-m65usbsd-nicht-am-prompt = MEGA65: BASIC 65 steht nicht am READY-Prompt oder der Tastaturpuffer ist nicht leer. Beende das laufende Programm (oder drück Reset) und versuch es erneut. Es wurde nichts geschrieben.
emu-m65usbsd-laden = MEGA65: Das Hilfsprogramm kam über USB nicht unverändert an. Nicht gestartet; auf die SD-Karte wurde nichts geschrieben.
emu-m65usbsd-startet-nicht = MEGA65: Das Hilfsprogramm für die SD-Karte meldet sich nicht. Ist der MEGA65 im MEGA65-Modus (BASIC 65) am READY-Prompt? Auf die SD-Karte wurde nichts geschrieben.
emu-m65usbsd-keine-antwort = MEGA65: Das Hilfsprogramm antwortet nicht mehr. Abgebrochen. Drück Reset und prüf die SD-Karte am PC, falls schon geschrieben wurde.
emu-m65usbsd-uebertragung = MEGA65: Sektor { $sektor } kam über USB beschädigt an. Abgebrochen.
emu-m65sd-kein-platz = Auf der SD-Karte ist kein zusammenhängender freier Platz für „{ $name }“. Es wurde nichts geschrieben.
emu-m65sd-verzeichnis-voll = Im Zielverzeichnis der SD-Karte ist kein Eintrag mehr frei. Bitte am PC eine Datei daraus entfernen. Es wurde nichts geschrieben.
emu-m65sd-bereich = Zugriff auf Sektor { $sektor } der SD-Karte verweigert (außerhalb der FAT32-Datenbereiche).
emu-m65sd-rueckgelesen-anders = Sektor { $sektor } der SD-Karte liest sich anders als geschrieben. Abgebrochen; Karte am PC prüfen.
emu-m65sd-geraet = SD-Karte des MEGA65: { $grund } (Sektor { $sektor }). Abgebrochen.
emu-m65sd-grund-beschaeftigt = Die Karte bleibt beschäftigt
emu-m65sd-grund-kartenfehler = Die Karte meldet einen Fehler
emu-m65sd-grund-paket = Das Paket kam beschädigt an
emu-m65sd-grund-bereich = Der Sektor liegt außerhalb des freigegebenen Bereichs
emu-m65sd-grund-sdhc = Die Karte ist nicht im SDHC-Modus
emu-m65sd-grund-unbekannt = Unerwartete Antwort { $code }
emu-m65sd-einhaengen = Der MEGA65 konnte „{ $name }“ nicht einhängen (Hypervisor-Fehler { $code }: { $grund }).
emu-m65sd-laufwerk9 = Laufwerk 9, das Programm wurde nicht gestartet: { $grund }
emu-m65sd-hyppo-nicht-gefunden = Datei nicht gefunden
emu-m65sd-hyppo-laenge = falsche Länge des Abbilds
emu-m65sd-hyppo-zerstueckelt = das Abbild liegt nicht zusammenhängend
emu-m65sd-hyppo-doppelt = schon im anderen Laufwerk eingehängt
emu-m65sd-hyppo-sonst = unbekannter Grund

# Versionssperre (dev#83) und CPU-Verlauf
sperre-zu-alt = Braucht { $komponente } { $ab } oder neuer (gefunden: { $gefunden }).
sperre-anderes-geraet = Nicht verfügbar mit diesem Gerät ({ $geraet }): Das gibt es nur mit { $komponente }.
sperre-version-unbekannt = Die Version von { $komponente } ließ sich nicht ermitteln. Die Funktion braucht { $komponente } { $ab } oder neuer und kann mit einer älteren Version fehlschlagen.
emu-cpuverlauf-zu-kurz = VICE-CPU-Verlauf: Antwort zu kurz
emu-cpuverlauf-eintrag-unvollstaendig = VICE-CPU-Verlauf: Eintrag { $i } ist unvollständig
emu-cpuverlauf-nicht-verfuegbar = Dieses VICE kennt den CPU-Verlauf nicht. Er braucht VICE 3.10 oder neuer, gebaut mit CPU-Verlauf.
emu-cpuverlauf-adapter = Dieses Gerät liefert keinen CPU-Verlauf.
emu-rasterhalt-adapter = Mit diesem Gerät gibt es keinen Haltepunkt auf einer Rasterzeile.
emu-rasterhalt-zeile-ausser-bereich = Rasterzeile { $line } gibt es nicht: gültig sind 0 bis { $max }.
emu-rasterhalt-zyklus-ausser-bereich = Zyklus { $cycle } gibt es nicht: gültig sind 0 bis { $max }.
emu-m65-haltepunkt-im-unterprogramm = Der MEGA65-Haltepunkt hinter dem Aufruf hält im Unterprogramm an (bei ${ $addr }); Rücksprung nicht erreicht

emu-bedingungshaltepunkte-werden-von-diesem-adapter-nicht = Haltepunkte mit Bedingung kann dieses Gerät nicht.
emu-bedingung-zu-lang = Die Bedingung des Haltepunkts ist zu lang für den Monitor.
