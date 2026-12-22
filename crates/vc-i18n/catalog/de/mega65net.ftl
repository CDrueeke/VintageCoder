# SPDX-License-Identifier: GPL-3.0-or-later
# Texte der Oberfläche: mega65net (aus crates/vc-ide/src/mega65net.rs extrahiert, Wortlaut unverändert)

# Kontext: mega65net.rs, Text
mega65net-ethernet = Ethernet

# Kontext: mega65net.rs, Err
mega65net-ethernet-uebertragung-gibt-es-nur-fuer = Ethernet-Übertragung gibt es nur für den MEGA65

# Kontext: mega65net.rs, ok_or_else
mega65net-p1-kein-dateiname = { $p1 }: kein Dateiname

# Kontext: mega65net.rs, Err
mega65net-kopieren-auf-die-sd-karte-geht = Kopieren auf die SD-Karte geht nur über Ethernet. Unter Einstellungen ▸ Ziele und Hardware ▸ MEGA65 die Verbindung auf „Ethernet“ stellen.

# Kontext: mega65net.rs, Err
mega65net-p1-datei-nicht-gefunden-erst-bauen = { $p1 }: Datei nicht gefunden (erst den Build starten)

# Kontext: mega65net.rs, Text
mega65net-p1-sd-image-eingebunden-unchecked = { $p1 }: { $sd_image } eingebunden ({ $UNCHECKED })

# Kontext: manuell
mega65net-ungeprueft-noch-nicht-an-einem-mega65-getestet = ungeprüft: noch nicht an einem MEGA65 getestet

# Kontext: manuell
mega65net-gestartet = gestartet

# Kontext: manuell
mega65net-geladen = geladen

# Kontext: mega65net.rs, Text
mega65net-eigen-programm-uebertragen = { $name }: Programm über Ethernet { $aktion } (Ladeadresse { $adresse }, { $bytes } Byte)
mega65net-eigen-geraet-gefunden = { $name }: MEGA65 im Netz gefunden ({ $adresse }).

# Kontext: mega65net.rs, Err
mega65net-eigen-keine-schnittstelle-gefunden = Netzwerkschnittstelle „{ $name }“ nicht gefunden; in den Einstellungen des MEGA65 die Schnittstelle des PCs eintragen (z. B. en0) oder leer lassen.

# Kontext: mega65net.rs, Err
mega65net-eigen-kein-lebenszeichen = ETHLOAD.M65 auf dem MEGA65 meldet sich nicht: Liegt die Datei im Stammverzeichnis der SD-Karte? Fernsteuerung nach jedem Aus- und Einschalten neu mit Shift + £ einschalten. ({ $e })

mega65net-eigen-sd-neu = neu angelegt, { $n } Sektoren geschrieben und zurückgelesen
mega65net-eigen-sd-ersetzt = ersetzt, { $n } Sektoren geschrieben und zurückgelesen
mega65net-eigen-sd-gleich = war schon gleich, nichts geschrieben
mega65net-nur-d81-d64 = Auf den MEGA65 lassen sich nur D81- und D64-Abbilder legen.
mega65net-d64-ungeprueft = D64-Abbilder sind an einem MEGA65 noch nicht geprüft.
mega65net-usb-disk-ungeprueft = Die Übertragung von Disketten über USB ist an einem MEGA65 noch nicht geprüft.
mega65net-eigen-sd-eingehaengt = { $name }: { $sd } auf der SD-Karte ({ $kopie }) und in Laufwerk 8 eingehängt. { $ungeprueft }
mega65net-eigen-sd-gestartet = { $name }: { $sd } auf der SD-Karte ({ $kopie }), eingehängt, Programm { $aktion }. { $ungeprueft }
mega65net-lw9-eingelegt = Laufwerk 9: { $sd } auf der SD-Karte ({ $kopie }) und eingehängt (am Gerät ungeprüft).
mega65net-lw9-gleicher-name = Beide Disketten hießen auf der SD-Karte „{ $name }“. Gib einer eine andere Abbilddatei.
