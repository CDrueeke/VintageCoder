# SPDX-License-Identifier: GPL-3.0-or-later
# User interface texts: launch (first draft per docs/glossar-i18n.md; keys are never renamed)

launch-atari800-nicht-gefunden-p1-oder-pfad = atari800 not found ({ $p1 } or enter the path under Settings)

launch-auf-der-ultimate-lassen-sich-nur = On the Ultimate you can only start .prg programs and .crt modules (no disk)

launch-ausgabe-des-emulators = Output of the emulator:

launch-cmd-e = { $cmd }: { $e }

launch-cmd-p2 = { $cmd } { $p2 }

launch-der-emulator-hat-sich-sofort-beendet = The emulator quit right away{ $code }. Missing ROM files? See Settings ▸ ROMs.

launch-die-mega65-hardware-spielt-nur-mega65 = The MEGA65 hardware only plays MEGA65 programs

launch-die-ultimate-hardware-spielt-nur-c64 = The Ultimate hardware only plays C64 programs

launch-diskette-auf-hardware-starten-gibt-es = Starting a disk on hardware is only available for the MEGA65

launch-eine-diskette-laesst-sich-nur-ueber = A disk can only be brought to the MEGA65 over Ethernet (Settings > Targets and hardware > MEGA65, connection “Ethernet”)

launch-mega65-einlegen-im-emulator-ist-noch = MEGA65: inserting in the emulator is not implemented yet

launch-mega65-rom-nicht-gefunden = MEGA65 ROM not found

launch-mega65-start-fehlgeschlagen-e = MEGA65 start failed: { $e }

launch-p1-programm-gestartet-start-bei-entry = { $p1 }: program started, start at ${ $entry }
launch-p1-programm-geladen-start-bei-entry = { $p1 }: program loaded (not started), start at ${ $entry }

launch-p1-vice-nicht-gefunden = { $p1 } (VICE) not found

launch-prog-vice-nicht-gefunden = { $prog } (VICE) not found

launch-rel-e = { $rel }: { $e }

launch-rueckgabewert-c = , return value { $c }

launch-unbekannter-maschinentyp-k = unknown machine type '{ $k }'

launch-who-modul-gestartet-p2-bytes = { $who }: module started ({ $p2 } bytes)

launch-who-programm-gestartet-p2-bytes = { $who }: program started ({ $p2 } bytes)
launch-who-programm-geladen-p2-bytes = { $who }: program loaded, not started ({ $p2 } bytes)

launch-xemu-programm-wird-mit-prg-im = Xemu (the program is loaded and started with -prg in C65 mode)

launch-xemu-programm-mit-run = Xemu (the program is loaded through the monitor and started with RUN; takes about 15 s)
launch-xemu-programm-wird-ueber-den-monitor = Xemu (the program is loaded through the monitor, start at ${ $entry }; takes about 15 s)
launch-laufwerke-nicht-moeglich = Further disks are not inserted: starting with { $e } cannot do that.
launch-startdiskette-nicht-geschrieben = The disk { $f } was not written by this build; only the program is started.
launch-startdiskette-nicht-hier = The disk { $f } is not inserted (starting with { $e } cannot do that); only the program is started.
launch-startdiskette-format = The disk { $f } does not fit the target system; only the program is started.
launch-startdiskette-ohne-programm = The disk { $f } holds no loadable program for { $p }: it is loaded straight into memory, with the disk in drive 8.
launch-startdiskette-atari = The disk { $f } is in D1:. It is not bootable (no DOS), so the program is started directly.
launch-startdiskette-nur-programm = The disk { $f } is NOT transferred: over this connection only the program is sent. For the disk the machine has to be set to Ethernet.

# Kontext: dbgsitzung.rs, Meldung beim Debugstart
launch-debug-ohne-diskette = The disk { $f } does NOT go along when debugging: F6 transfers the program only.
launch-startdiskette-geht-nicht-mit = The disk { $f } is NOT transferred, only the program is sent: { $grund }
launch-laufwerk-abbild-fehlt = Drive { $n }: { $f } has not been built yet and is not inserted.
launch-laufwerk-xemu-nur-neun = Drive { $n }: { $f } is not inserted; besides the start disk Xemu only has drive 9.
launch-laufwerk-mega65-nur-neun = Drive { $n }: { $f } is not inserted; on the MEGA65 only drive 9 works besides the start disk.
launch-laufwerk-mega65-geht-nicht-mit = Drive 9: { $f } is not inserted, running with the start disk only: { $grund }
launch-laufwerke-ohne-startdiskette = Further disks are not inserted because no start disk goes with the program.
launch-laufwerk-format = Drive { $n }: the format of { $f } does not match the target system; not inserted.
launch-laufwerk-luecke = { $f } is not inserted into { $n }: atari800 fills the drives without gaps, { $frei } is missing first.
launch-m65-open-roms-basic = Note: the Open ROMs do not run BASIC 65 programs (loaded at $2001); you only get “READY.”. Use the original ROM for BASIC programs on the MEGA65 (Settings ▸ ROMs).
launch-denise-vic-passt-nicht = The VIC-II model { $m } does not match the project's video standard { $n } and is not set: the project's video standard applies.
launch-denise-nicht-gefunden = Denise was not found. Install it or enter the program path under Settings ▸ Targets. { $hinweis }
launch-denise-portabel-installieren = Under Settings ▸ Targets you can install Denise as a portable copy with one click.
launch-denise-diskette-kein-prg = Denise starts only a PRG from the disk: “{ $f }” is not one. Run a PRG or remove the disk in the project settings.
launch-denise-dauert = Denise needs a few seconds up to about half a minute until the program runs, longer from a disk (measured with Denise 3.0); until then the window shows only the BASIC start screen.
