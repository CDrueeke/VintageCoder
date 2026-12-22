# SPDX-License-Identifier: GPL-3.0-or-later
# User interface texts: mega65net (first draft per docs/glossar-i18n.md; keys are never renamed)

mega65net-ethernet = Ethernet

mega65net-ethernet-uebertragung-gibt-es-nur-fuer = Ethernet transfer is only available for the MEGA65

mega65net-kopieren-auf-die-sd-karte-geht = Copying to the SD card only works over Ethernet. Under Settings > Targets and hardware > MEGA65 set the connection to “Ethernet”.

mega65net-p1-datei-nicht-gefunden-erst-bauen = { $p1 }: file not found (build first)

mega65net-p1-kein-dateiname = { $p1 }: no file name

mega65net-p1-sd-image-eingebunden-unchecked = { $p1 }: { $sd_image } mounted ({ $UNCHECKED })

mega65net-ungeprueft-noch-nicht-an-einem-mega65-getestet = unchecked: not tested on a MEGA65 yet

mega65net-gestartet = started

mega65net-geladen = loaded

# Kontext: mega65net.rs, Text
mega65net-eigen-programm-uebertragen = { $name }: program { $aktion } over Ethernet (load address { $adresse }, { $bytes } bytes)
mega65net-eigen-geraet-gefunden = { $name }: MEGA65 found on the network ({ $adresse }).

# Kontext: mega65net.rs, Err
mega65net-eigen-keine-schnittstelle-gefunden = Network interface "{ $name }" not found; enter the PC's interface in the MEGA65 settings (e.g. en0) or leave it empty.

# Kontext: mega65net.rs, Err
mega65net-eigen-kein-lebenszeichen = ETHLOAD.M65 on the MEGA65 is not answering: is the file in the root directory of the SD card? Turn remote control on again with Shift + £ after every power off/on. ({ $e })

mega65net-eigen-sd-neu = newly created, { $n } sectors written and read back
mega65net-eigen-sd-ersetzt = replaced, { $n } sectors written and read back
mega65net-eigen-sd-gleich = was already identical, nothing written
mega65net-nur-d81-d64 = Only D81 and D64 images can be put on the MEGA65.
mega65net-d64-ungeprueft = D64 images have not been checked on a MEGA65 yet.
mega65net-usb-disk-ungeprueft = Transferring disks over USB has not been checked on a MEGA65 yet.
mega65net-eigen-sd-eingehaengt = { $name }: { $sd } on the SD card ({ $kopie }) and mounted in drive 8. { $ungeprueft }
mega65net-eigen-sd-gestartet = { $name }: { $sd } on the SD card ({ $kopie }), mounted, program { $aktion }. { $ungeprueft }
mega65net-lw9-eingelegt = Drive 9: { $sd } on the SD card ({ $kopie }) and mounted (not checked on the device).
mega65net-lw9-gleicher-name = Both disks would be called “{ $name }” on the SD card. Give one of them a different image file.
