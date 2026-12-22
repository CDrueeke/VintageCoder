# SPDX-License-Identifier: GPL-3.0-or-later
# English catalog; comments for translators are in the German file of the same name.

emu-atari800-nicht-gefunden-p1 = atari800 not found ({ $p1 })
emu-atari800-monitor-meldet-sich-nicht = atari800 monitor does not respond
emu-emulator-laeuft-zuerst-anhalten-haltepunkt-oder = Emulator is running - pause it first (breakpoint or F8 in the emulator window)
emu-atari800-antwortet-nicht-auf-cmd = atari800 does not answer '{ $cmd }'
emu-atari800-meldet-zeile-und-zyklus-nicht = atari800 does not report line and cycle
emu-speicher-nicht-lesbar = Memory cannot be read
emu-atari800-laesst-sich-nicht-per-befehl = atari800 cannot be paused by command - press F8 in the emulator window
emu-fujisan-nicht-gefunden-p1 = Fujisan not found ({ $p1 })
emu-fujisan-wurde-beendet-st-bevor-der = Fujisan exited ({ $st }) before the TCP server answered
emu-fujisan-antwortet-auf-port-port-nicht = Fujisan does not answer on port { $port }: { $e }
emu-keine-adresse = no address
emu-auf-dem-port-antwortet-kein-fujisan = No Fujisan answers on this port: { $hello }
emu-fujisan-hat-die-verbindung-geschlossen = Fujisan closed the connection
emu-antwort-von-fujisan-nicht-lesbar-e = Fujisan reply cannot be read: { $e }
emu-fujisan-antwortet-nicht-e = Fujisan does not answer: { $e }
emu-name-p2 = { $name }: { $p2 }
emu-der-fujisan-debugger-laedt-nur-xex = The Fujisan debugger loads .xex files only (debug disk images and modules with atari800)
emu-pcx-datei-nicht-lesbar-erwartet-8 = PCX file cannot be read (expected: 8 bit, one plane, RLE)
emu-pcx-datei-palette-fehlt = PCX file: palette missing
emu-pcx-datei-abgeschnitten = PCX file is truncated
emu-fujisan-von-https-github-com-pedgarcia = Install Fujisan from https://github.com/pedgarcia/fujisan/releases or download it with "vcc emulator install fujisan"
emu-emulator-laeuft-zuerst-anhalten = Emulator is running - pause it first
emu-pc-liegt-zu-nah-am-speicherende = PC is too close to the end of memory for the prologue
emu-register-setzen-fehlgeschlagen-pc-ist-p1 = Setting registers failed: PC is ${ $p1 } instead of ${ $p2 } (prologue in ROM?)
emu-screen-capture-nennt-keine-datei = screen.capture names no file
emu-register-k-nicht-lesbar = Register { $k } cannot be read
emu-schreiben-ueber-ffff-hinaus = Write beyond $FFFF
emu-konfigurationsordner-nicht-ermittelbar = Configuration folder cannot be determined
emu-pruefsumme-stimmt-nicht-erwartet-p1-erhalten = Checksum does not match (expected { $p1 }, got { $got }); the file was deleted
emu-tar-nicht-ausfuehrbar-e = tar cannot be run: { $e }
emu-fuer-dieses-paket-ist-keine-pruefsumme = No checksum is stored for this package; it is not downloaded
emu-p1-p2-ist-bereits-installiert-p3 = { $p1 } { $p2 } is already installed: { $p3 }
emu-curl-nicht-ausfuehrbar-e = curl cannot be run: { $e }
emu-pruefe-sha-256 = Checking SHA-256 ...
emu-packe-aus = Unpacking ...
emu-fertig-p1 = Done: { $p1 }
emu-mega65-rom-nicht-gefunden = MEGA65 ROM not found
emu-diese-anbindung-hat-keinen-debugger-und = This connection has no debugger and test adapter
emu-adapter-other-ist-unbekannt = Adapter "{ $other }" is unknown
emu-datenhaltepunkte-werden-von-diesem-adapter-nicht = This adapter does not support data breakpoints
emu-register-setzen-wird-von-diesem-adapter = This adapter does not support setting registers
emu-zyklenmessung-wird-von-diesem-adapter-nicht = This adapter does not support cycle measurement
emu-das-bild-des-emulators-ist-mit = The emulator screen cannot be fetched with this adapter
emu-texteingabe-wird-von-diesem-adapter-nicht = This adapter does not support text input
emu-paket-pkg-der-distribution-installieren-z = Install package "{ $pkg }" from your distribution, for example sudo apt install { $pkg } / sudo dnf install { $pkg } / sudo zypper install { $pkg }
emu-p-unix-sockets-gibt-es-unter = { $p }: Windows has no Unix sockets - use tcp:127.0.0.1:port
emu-dev-schnittstelle-laesst-sich-nicht-einstellen = { $dev }: the serial port cannot be configured
emu-keine-antwort-des-monitors-e = no answer from the monitor: { $e }
emu-sd-dir-keine-mega65-rom-gefunden = { $sd_dir }: no MEGA65.ROM found
emu-xmega65-xemu-nicht-gefunden-vc-xemu = xmega65 (Xemu) not found - set VC_XEMU
emu-keine-antwort-auf-cmd = no answer to '{ $cmd }'
emu-prg-zu-kurz = PRG is too short
emu-mega65-monitor-nur-schreib-haltepunkte-wertaenderung = MEGA65 monitor: only write breakpoints (value change) by single-step watching
emu-bereich-hoechstens-256-bytes = Range of at most 256 bytes
emu-hoechstens-4-beobachtete-bereiche = at most 4 watched ranges
emu-debug-register-antwort-nicht-lesbar-p1 = Debug register: reply cannot be read: { $p1 }
emu-ultimate-64-unter-host-e = Ultimate 64 at { $host }: { $e }
emu-keine-geraeteinformation-in-der-antwort = no device information in the reply
emu-addr-e = { $addr }: { $e }
emu-adresse-nicht-aufloesbar = address cannot be resolved
emu-keine-verbindung-e = no connection: { $e }
emu-netzwerkpasswort-der-ultimate-fehlt-oder-ist = The Ultimate network password is missing or wrong (403)
emu-datenstroeme-gibt-es-nur-am-ultimate = Data streams exist only on the Ultimate 64 (501)
emu-http-status = HTTP { $status }
emu-kein-lan-link-die-ultimate-hat = No LAN link: the Ultimate has no LAN cable. The streams run over the LAN port only, not over Wi-Fi (message from the Ultimate: "No Operational Network Interface").
emu-strom-p1-laesst-sich-nicht-what = Stream "{ $p1 }" cannot be { $what }: { $raw }
emu-403-netzwerkpasswort-fehlt-oder-falsch = 403: network password missing or wrong
emu-501-funktion-nur-am-ultimate-64 = 501: function only on the Ultimate 64
emu-http-c = HTTP { $c }
emu-ungueltige-http-antwort = invalid HTTP reply
emu-ungueltige-statuszeile = invalid status line
emu-chunked-abgeschnitten = chunked: truncated
emu-chunked-laenge-fehlt = chunked: length missing
emu-chunked-ungueltige-laenge = chunked: invalid length
emu-die-ultimate-hardware-liefert-keine-cpu = The Ultimate hardware does not provide CPU registers
emu-schreibzugriff-ueber-ffff-hinaus = Write access beyond $FFFF
emu-einzelschritt-gibt-es-auf-der-ultimate = The Ultimate hardware has no single step
emu-haltepunkte-gibt-es-auf-der-ultimate = The Ultimate hardware has no breakpoints
emu-name-vice-nicht-gefunden = { $name } (VICE) not found
emu-vice-monitor-nicht-erreichbar = VICE monitor cannot be reached
emu-zeitueberschreitung-bei-vice-befehl-0x-code = VICE command 0x{ $code } timed out
emu-ressource-name-ist-keine-zahl = Resource { $name } is not a number
emu-ressource-name-antwort-zu-kurz = Resource { $name }: reply too short
emu-vice-kennt-das-register-n-nicht = VICE does not know register { $n }
emu-zyklenmessung-ist-nur-fuer-x64sc-geprueft = Cycle measurement is verified for x64sc only, not for { $p1 }
emu-zyklenmessung-nur-fuer-pal-gemessen-videonorm = Cycle measurement is verified for PAL only (video standard { $x })
emu-vice-meldet-lin-cyc-nicht = VICE does not report LIN/CYC
emu-vice-palette-antwort-zu-kurz = VICE palette: reply too short
emu-vice-palette-eintrag-unvollstaendig = VICE palette: entry incomplete
emu-vice-bild-antwort-zu-kurz = VICE screen: reply too short
emu-vice-bild-kopflaenge-info-unbekannt = VICE screen: header length { $info } unknown
emu-vice-bild-bpp-bit-je-punkt = VICE screen: { $bpp } bits per pixel are not supported
emu-vice-bild-groesse-w-h-unplausibel = VICE screen: size { $w }x{ $h } is implausible
emu-vice-palette-ist-leer = VICE palette is empty
emu-vice-bild-puffer-fehlt = VICE screen: buffer missing
emu-vice-bild-puffer-zu-kurz-p1 = VICE screen: buffer too short ({ $p1 } of { $p2 } bytes)
emu-vice-a-b-stuerzt-unter-windows = VICE { $a }.{ $b } crashes on Windows when single-stepping - use VICE 3.10 or newer
emu-host-e = { $host }: { $e }
emu-host-keine-ipv4-adresse = { $host }: no IPv4 address
emu-der-rechner-erreicht-die-ultimate-nicht = This computer cannot reach the Ultimate (no route).
emu-port-p1-ist-belegt = Port { $p1 } is in use.
emu-keine-berechtigung-udp-port-p1-zu = No permission to open UDP port { $p1 } (rights or firewall).
emu-udp-empfaenger-addr-e = UDP receiver { $addr }: { $e }
emu-multicast-gruppe-g-auf-iface-e = Multicast group { $g } on { $iface }: { $e }
emu-keine-ipv4-adresse = no IPv4 address
emu-hardware-messung-v-zyklen-von-p2 = Hardware measurement: { $v } cycles from ${ $p2 } to ${ $p3 } (hint, not a verdict)
emu-hardware-messung-v-zyklen-von-p2-2 = Hardware measurement: { $v } cycles from ${ $p2 } to ${ $p3 } (hint, not a verdict; { $n } measurement(s) invalid because of packet loss)
emu-hardware-messung-p1-bis-p2-noch = Hardware measurement: ${ $p1 } to ${ $p2 } not run through yet
emu-hardware-messung-ungueltig-paketverlust-n-messung = Hardware measurement: invalid (packet loss), { $n } measurement(s) discarded
emu-der-debug-strom-enthaelt-zyklen-mit = The debug stream contains cycles with PHI2 = 0: it is not in mode "6510 Only". Modes with VIC or 1541 cycles are not evaluated; on the Ultimate, choose "6510 Only" under Data Streams > Debug Stream Mode.
emu-header-pixel-je-zeile = pixels per line
emu-header-zeilen-je-paket = lines per packet
emu-header-zeile-ausserhalb-des-bilds = line outside the picture
emu-wav-datei-voll-4-gib = WAV file full (4 GiB)
emu-keine-wav-datei = not a WAV file
emu-fmt-block-fehlt = fmt chunk missing
emu-data-block-fehlt = data chunk missing
emu-nur-pcm-mit-16-bit-und = only PCM with 16 bits and 1 or 2 channels (here format { $tag }, { $bits } bits, { $ch } channels)
emu-register-nicht-lesbar-roh = Registers cannot be read: { $raw }
emu-fehler = error
emu-stream-starten = started
emu-stream-stoppen = stopped
emu-paketlaenge-got-statt-want = Packet length { $got } instead of { $want }
emu-paketkopf-unplausibel-w = Packet header implausible: { $w }
emu-header-bits-je-pixel = bits per pixel
emu-header-kodierung = encoding

diag-emu-vice-resume-lost = VICE did not confirm resuming the machine (emulator not responding?)
diag-emu-stream-no-frames = This emulator does not provide a picture for a frame stream
diag-emu-stream-bad-rate = Frame rate { $rate } is outside the allowed range ({ $min } to { $max } frames per second)
diag-emu-stream-grab-failed = Frame stream ended, fetching the picture failed: { $detail }
diag-emu-stream-thread = Frame stream could not be started: { $detail }

# I3b
emu-fujisan-short-read = Fujisan returned { $got } instead of { $n } bytes at ${ $addr }
emu-ultimate-short-read = readmem returned { $got } instead of { $n } bytes
emu-m65-port-fehlt = { $dev }: serial port not found. Is the MEGA65 on, the USB cable plugged in and the port name correct?
emu-m65-port-belegt = { $dev }: the serial port is busy. Another program has it open (for example M65Connect, m65 or a terminal).
emu-m65-port-rechte = { $dev }: no permission for the serial port (Linux: add your user to the "dialout" or "uucp" group).
emu-m65-baud-ungueltig = Baud rate "{ $baud }" is not a number
emu-m65-keine-antwort = { $dev }: the MEGA65 monitor does not answer. Correct port, MEGA65 switched on? Otherwise switch it off and on again.
emu-m65-antwort-unlesbar = { $dev }: unreadable reply ({ $n } bytes). Check the baud rate (the MEGA65 needs 2000000) and that a MEGA65 is on this port.
emu-m65-laden-abweichung = Binary load: the data read back differs (turn off VC_M65_FASTLOAD)
emu-m65-prg-zu-lang = The program extends beyond $FFFF and cannot be loaded
emu-m65-start-verdeckt = Program loaded but not started: the CPU currently sees ROM at ${ $addr }. Build it from $2001 with a BASIC stub, or start it on the MEGA65 itself.

# Kontext: mega65.rs, Err
emu-m65-nicht-am-prompt = Program loaded but not started: a program is still running on the MEGA65 (BASIC is not at the prompt, maybe it is waiting for a key). End it or reset the MEGA65 (back to READY.) and start again.

# Kontext: mega65.rs, Err
emu-m65-run-nicht-gelesen = Program loaded but not started: the MEGA65 did not read RUN. Is a program still running there? Reset the MEGA65 (back to READY.) and start again.

# Kontext: m65eth.rs, Err
emu-m65eth-port-belegt = UDP port { $port } is not available ({ $e }); is another program already looking for the MEGA65?

# Kontext: m65eth.rs, Err
emu-m65eth-nicht-gefunden = No MEGA65 found on the network: turn on remote control with Shift + £ (power light blinks; needs DIP switch 2)

# Kontext: m65eth.rs, Sitzung, Err
emu-m65eth-keine-antwort = The MEGA65 is not answering (after { $n } tries, operation { $op }): is remote control still on (Shift + £ after every power off/on) and the network cable connected?

# Kontext: m65eth.rs, Sitzung, Err
emu-m65eth-sendefehler = Sending to the MEGA65 failed: { $e }

# Kontext: m65eth.rs, Lader, Err
emu-m65eth-echo-abweichend = The MEGA65's acknowledgement does not match what was sent (transmission error or a different program on the device).

# Kontext: m65eth.rs, Lader, Err
emu-m65eth-prg-zu-kurz = The program is too short (the load address or the contents are missing).

emu-m65sd-keine-partitionstabelle = MEGA65 SD card: sector 0 holds no valid partition table. Aborted.
emu-m65sd-partition-anzahl = MEGA65 SD card: expected exactly one FAT32 partition, found: { $n }. Aborted.
emu-m65sd-dateisystem = MEGA65 SD card: this file system is not supported ({ $grund }). Aborted.
emu-m65sd-fat-kaputt = MEGA65 SD card: the file system is not in order ({ $grund }). Check the card on the PC. Aborted.
emu-m65sd-verschieden = “{ $name }” is already on the SD card and has different content. It is not replaced without confirmation; nothing was written.
emu-m65sd-fat-ungleich = MEGA65 SD card: FAT 1 and FAT 2 differ, for example after an interrupted copy. Nothing was written. Put the card into your computer and have it repaired (Windows: chkdsk /f; macOS: Disk Utility, First Aid; Linux: fsck.vfat).
emu-m65sd-name-ungueltig = “{ $name }” is not a valid name for the SD card.
emu-m65sd-ordner-angabe = “Folder on the SD card” cannot be used like this: “{ $angabe }”. Each level needs an 8.3 name (at most 8 characters, plus a dot and at most 3 for an extension; letters, digits, _ and -), at most 6 levels, separated by /.
emu-m65sd-ordner-fehlt = There is no folder “{ $ordner }” on the SD card. VintageCoder does not create folders: please create it on the PC or in the file manager of the MEGA65. Nothing was written.
emu-m65sd-ordner-keine-datei = “{ $ordner }” is a file on the SD card, not a folder. Nothing was written.
emu-m65sd-ordner-versteckt = The folder “{ $ordner }” is hidden or a system folder; the MEGA65 does not find it. Nothing was written.
emu-m65sd-ordner-name = The folder “{ $ordner }” has a long name that differs from its short name; the MEGA65 and VintageCoder use only folders whose name fits 8.3. Nothing was written.
emu-m65sd-einhaengen-ordner = The MEGA65 could not change into the folder “{ $ordner }” (hypervisor error { $code }); nothing was mounted.
emu-m65sd-name-belegt = The SD card already has “{ $name }” as something else (folder, read-only or hidden file, different long name). Nothing was written.
emu-m65sd-datei-anders = “{ $name }” is already on the SD card but has a different size or is not contiguous. Please delete or rename it there. Nothing was written.
emu-m65sd-geschuetzt = “{ $name }” belongs to the MEGA65 system and is not replaced. Give the disk a different name.
emu-m65sd-keine-d81 = “{ $name }” is not a D81 image of 819200 bytes.
emu-m65sd-keine-d64 = “{ $name }” is not a D64 image of 174848 bytes (35 tracks without error bytes). Nothing was written.
emu-m65sd-d64-cluster = “{ $name }”: the SD card is formatted with { $kb } KB clusters. The MEGA65 mounts a D64 only with 2 or 4 KB. Use a D81 or a card formatted on the MEGA65. Nothing was written.
emu-m65usbsd-nicht-am-prompt = MEGA65: BASIC 65 is not at the READY prompt or the keyboard buffer is not empty. Stop the running program (or press reset) and try again. Nothing was written.
emu-m65usbsd-laden = MEGA65: the helper program did not arrive unchanged over USB. It was not started; nothing was written to the SD card.
emu-m65usbsd-startet-nicht = MEGA65: the helper program for the SD card does not report. Is the MEGA65 in MEGA65 mode (BASIC 65) at the READY prompt? Nothing was written to the SD card.
emu-m65usbsd-keine-antwort = MEGA65: the helper program stopped answering. Aborted. Press reset and check the SD card on the PC if writing had already started.
emu-m65usbsd-uebertragung = MEGA65: sector { $sektor } arrived damaged over USB. Aborted.
emu-m65sd-kein-platz = The SD card has no contiguous free space for “{ $name }”. Nothing was written.
emu-m65sd-verzeichnis-voll = The target directory on the SD card has no free entry. Please remove a file from it on the PC. Nothing was written.
emu-m65sd-bereich = Access to sector { $sektor } of the SD card refused (outside the FAT32 data areas).
emu-m65sd-rueckgelesen-anders = Sector { $sektor } of the SD card reads back differently from what was written. Aborted; check the card on the PC.
emu-m65sd-geraet = MEGA65 SD card: { $grund } (sector { $sektor }). Aborted.
emu-m65sd-grund-beschaeftigt = The card stays busy
emu-m65sd-grund-kartenfehler = The card reports an error
emu-m65sd-grund-paket = The packet arrived damaged
emu-m65sd-grund-bereich = The sector is outside the permitted range
emu-m65sd-grund-sdhc = The card is not in SDHC mode
emu-m65sd-grund-unbekannt = Unexpected reply { $code }
emu-m65sd-einhaengen = The MEGA65 could not mount “{ $name }” (hypervisor error { $code }: { $grund }).
emu-m65sd-laufwerk9 = Drive 9, the program was not started: { $grund }
emu-m65sd-hyppo-nicht-gefunden = file not found
emu-m65sd-hyppo-laenge = wrong image length
emu-m65sd-hyppo-zerstueckelt = the image is not contiguous
emu-m65sd-hyppo-doppelt = already mounted in the other drive
emu-m65sd-hyppo-sonst = unknown reason

# Version lock (dev#83) and CPU history
sperre-zu-alt = Needs { $komponente } { $ab } or newer (found: { $gefunden }).
sperre-anderes-geraet = Not available with this device ({ $geraet }): this works only with { $komponente }.
sperre-version-unbekannt = The version of { $komponente } could not be determined. This feature needs { $komponente } { $ab } or newer and may fail with an older version.
emu-cpuverlauf-zu-kurz = VICE CPU history: reply too short
emu-cpuverlauf-eintrag-unvollstaendig = VICE CPU history: entry { $i } is incomplete
emu-cpuverlauf-nicht-verfuegbar = This VICE does not know the CPU history. It needs VICE 3.10 or newer, built with CPU history.
emu-cpuverlauf-adapter = This device does not provide a CPU history.
emu-rasterhalt-adapter = This device has no breakpoint on a raster line.
emu-rasterhalt-zeile-ausser-bereich = Raster line { $line } does not exist: valid lines are 0 to { $max }.
emu-rasterhalt-zyklus-ausser-bereich = Cycle { $cycle } does not exist: valid cycles are 0 to { $max }.
emu-m65-haltepunkt-im-unterprogramm = The MEGA65 breakpoint after the call stops inside the subroutine (at ${ $addr }); return not reached

emu-bedingungshaltepunkte-werden-von-diesem-adapter-nicht = This device does not support conditional breakpoints.
emu-bedingung-zu-lang = The breakpoint condition is too long for the monitor.
