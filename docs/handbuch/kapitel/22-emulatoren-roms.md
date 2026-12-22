---
id: emulatoren-roms
titel: ROM-Dateien und Emulatoren unter Linux
reihenfolge: 22
stufe: Einsteiger
zeit: 30 Minuten
siehe_auch: [installation, systeme, hardware, kuerzel-faq]
referenz: [roms, emulators, linux, settings]
teil: Teil VI: Nachschlagen
---

# ROM-Dateien und Emulatoren unter Linux

**Ziel:** Du weißt, wo VintageCoder die ROM-Dateien deiner Systeme sucht, und installierst unter Linux die Emulatoren, die F5 und F6 brauchen.

## Das brauchst du

- eine fertige Installation von VintageCoder (siehe [Installation und Ersteinrichtung](kapitel:installation)),
- für den Linux-Teil die Rechte, Pakete zu installieren.

## Überblick

Dieses Kapitel ist ein Anhang zum Nachschlagen. Welcher Emulator zu welchem System gehört und wie du ihn in den Einstellungen einträgst, steht in [Installation und Ersteinrichtung](kapitel:installation); ob du überhaupt ROM-Dateien brauchst, ebenfalls.

## ROM-Dateien

Ein **ROM** (*Read-Only Memory*) ist ein Festspeicher, der ein Betriebssystem, BASIC oder einen Zeichensatz enthält. Emulatoren brauchen die **Abbilder** dieser ROMs, um den echten Rechner nachzubilden.

> **Achtung:** VintageCoder liefert **keine Original-ROMs** mit und lädt auch keine aus dem Netz. Du legst deine **eigenen** Abbilder ab.

VintageCoder erkennt ROM-Dateien am **Inhalt** (Größe und Prüfsumme), der Dateiname ist egal.

### ROMs einrichten

Der einfachste Weg ist der Assistent: **Hilfe ▸ Konfigurationsassistent: nur ROMs …** führt dich durch die Einrichtung. Du kannst die Dateien auch selbst in einen der Ordner legen, die der nächste Abschnitt nennt. Dieselbe Arbeit erledigt die Seite **Einstellungen ▸ ROMs** (siehe unten).

### Wo sucht VintageCoder?

Die erste Fundstelle je Rolle gilt:

1. Einstellung für eine einzelne Datei (zum Beispiel atari800 „OS-ROM“),
2. `roms/<system>/` im **Projekt** (steht in `.gitignore`),
3. `roms/<system>/` **neben dem Programm** (portabler Modus),
4. der **Benutzerordner**: Windows `%APPDATA%\vintagecoder\roms`, macOS `~/.config/vintagecoder/roms`, Linux `$XDG_CONFIG_HOME/vintagecoder/roms` (sonst `~/.config/vintagecoder/roms`),
5. die alte Ablage `~/.config/vintagecoder/mega65/MEGA65.ROM`,
6. nur auf Wunsch (Schalter **ROMs anderer Programme mitbenutzen**, Standard aus): ROM-Ordner von VICE, Xemu und atari800, nur lesend.

Die Unterordner heißen `c64`, `c128`, `vic20`, `plus4`, `atari8` und `mega65`. Auf der Seite **Einstellungen ▸ ROMs** siehst du je System und Rolle, ob eine passende Datei gefunden wurde; **ROM-Datei oder Zip wählen …** übernimmt Dateien nach deiner Bestätigung in den ROM-Ordner, **ROM-Ordner öffnen** zeigt ihn und unten stehen die **Durchsuchten Orte**. Üblich sind:

| System | Dateien (Größe in Byte) |
|---|---|
| C64 | `kernal` (8192), `basic` (8192), `chargen` (4096) |
| Atari 8 Bit | ein Betriebssystem genügt: `os-xl` (16384), `os-b` oder `os-a` (je 10240); dazu `basic` (8192) |
| MEGA65 | `rom` (131072) |

> **Info:** **Xemu** (der MEGA65-Emulator) braucht eine ROM-Datei von **genau 131072 Byte**. VICE und atari800 benutzen eigene Ersatz-ROMs, wenn keine da sind.

Hast du mehrere Abbilder derselben Rolle, gewinnt die Standardrevision. Eine Datei mit passendem Namen und Größe, aber unbekannter Prüfsumme gilt als **Unbekannte Revision** und wird mit Warnung benutzt.

Von der Kommandozeile gibt es `vcc roms list`, `check`, `path`, `where` und `import`.

## Emulatoren unter Linux

VintageCoder liefert **nie** einen Emulator mit. Du installierst ihn selbst: aus den Paketquellen deiner Distribution, beim Hersteller oder, wo es ein festes Paket gibt, mit dem Knopf **Portabel installieren …** (siehe unten). VintageCoder sucht den Emulator danach im `PATH` und in einigen üblichen Ordnern (`/usr/games`, `/usr/local/games`, `/usr/local/bin`, `/snap/bin`, `/opt/vice/bin`, `/opt/xemu`, `~/.local/bin`, `~/bin`). Liegt er woanders, trägst du den Pfad von Hand ein.

> **Stand prüfen:** Die Angaben zu den Paketquellen stammen aus einer Abfrage der Standardquellen in frischen Containern (Debian 13, Ubuntu 24.04, Fedora 45, openSUSE Tumbleweed). Wie man die Quellen einschaltet, wurde nicht in jedem Fall auf einer echten Installation durchgespielt. Alles, was unten als **ungeprüft** steht, ist nicht bestätigt. Distributionsstände ändern sich mit jeder Version: Sieh im Zweifel mit dem Paketmanager nach.

Welchen Emulator du brauchst:

| Zielsystem | Emulator | Programmname, nach dem VintageCoder sucht |
|---|---|---|
| C64 | VICE | `x64sc` (taktgenau) oder `x64` (schnell) |
| C128 | VICE | `x128` |
| Plus/4, C16 | VICE | `xplus4` |
| VC-20 | VICE | `xvic` |
| Atari 800 XL/XE | atari800 (Altirra gibt es nur für Windows) | `atari800` |
| MEGA65 | Xemu | `xmega65` (auch `xemu-xmega65`, `xmega65.native`, `xemu-mega65`) |

> **Info:** Für den **Debugger** braucht VICE die **Version 3.9 oder neuer**. Ob das bloße Starten mit **F5** auch mit älteren Versionen klappt, ist nicht geprüft. Prüfe nach der Installation die Version (`x64sc --version`).

### Was die Standardquellen anbieten

| Distribution | VICE | atari800 | Xemu (MEGA65) | Fujisan |
|---|---|---|---|---|
| **Debian 13** | 3.9, nur in `contrib` | 5.2.0, nur in `contrib` | kein Paket | kein Paket |
| **Ubuntu 24.04** | 3.7.1, in `multiverse` | 5.0.0, in `multiverse` | kein Paket | kein Paket |
| **Fedora 45** | nicht in den Fedora-Quellen | 7.1.2, Repository `fedora` | kein Paket | kein Paket |
| **openSUSE Tumbleweed** | nicht in oss, non-oss, update | nicht in oss, non-oss, update | kein Paket | kein Paket |

- **Debian 13:** VICE und atari800 gibt es erst, wenn du die Paketquellen-Sektion `contrib` einschaltest.
- **Ubuntu 24.04:** VICE und atari800 gibt es erst, wenn du die Sektion `multiverse` einschaltest. VICE ist dort **3.7.1**, also **älter als 3.9**: Für den Debugger von VintageCoder ist das laut diesem Handbuch zu alt. Zum Debuggen brauchst du ein neueres VICE (selbst kompilieren oder von der VICE-Seite).
- **Fedora 45:** atari800 ist ohne Zusatzquellen da, VICE nicht.
- **openSUSE Tumbleweed:** Weder VICE noch atari800 stehen in den Standardquellen.
- **Xemu** und **Fujisan** (ein zweiter Atari-Emulator, den der Debugger für `.xex`-Programme bevorzugt) gibt es in keiner der vier Distributionen als Paket. Der Eintrag `xemu` in den openSUSE-Quellen ist ein **Xbox-Emulator**, **nicht** der für den MEGA65: Installiere ihn nicht dafür.

### Debian 13

**Eingriff in die Paketquellen.** `contrib` ist eine Sektion der offiziellen Debian-Paketquellen mit freier Software, die von Software außerhalb des Hauptarchivs abhängt. Das Einschalten ändert die Konfiguration deines Systems: Danach sind **alle** Pakete aus `contrib` installierbar, nicht nur VICE und atari800. Mach das nur, wenn du das willst. Lege vorher eine Sicherungskopie der Datei an.

1. Finde die Datei mit deinen Paketquellen. Bei einer neuen Debian-13-Installation ist es meist `/etc/apt/sources.list.d/debian.sources`; ältere oder umgestellte Systeme haben stattdessen `/etc/apt/sources.list`.

   ```bash
   ls /etc/apt/sources.list.d/
   grep -n -i -E "^(Components|deb )" /etc/apt/sources.list.d/*.sources /etc/apt/sources.list
   ```

2. Sichere die Datei und öffne sie mit einem Editor (hier `debian.sources` als Beispiel):

   ```bash
   sudo cp /etc/apt/sources.list.d/debian.sources /etc/apt/sources.list.d/debian.sources.bak
   sudo nano /etc/apt/sources.list.d/debian.sources
   ```

3. Suche die Zeile `Components: main` und ergänze `contrib`, sodass dort `Components: main contrib` steht. In einer klassischen `sources.list` hängst du `contrib` hinter `main` an, zum Beispiel `deb http://deb.debian.org/debian trixie main contrib`.

4. Lies die Paketliste neu ein und installiere:

   ```bash
   sudo apt update
   sudo apt install vice atari800
   ```

   Du kannst auch nur eines der beiden installieren.

5. Prüfe, was angekommen ist:

   ```bash
   apt policy vice atari800
   x64sc --version
   command -v atari800
   ```

   Bei `atari800` liegt das Programm üblicherweise unter `/usr/games`; auch dort sucht VintageCoder.

Zum Rückgängigmachen nimmst du `contrib` wieder aus der Datei (oder spielst die `.bak`-Datei zurück) und führst `sudo apt update` aus. Installierte Pakete bleiben bestehen; entfernen kannst du sie mit `sudo apt remove vice atari800`.

### Ubuntu 24.04

**Eingriff in die Paketquellen.** `multiverse` ist eine Sektion der offiziellen Ubuntu-Paketquellen für freie Software, bei der Canonical keine Sicherheitsaktualisierungen zusagt (die Pflege liegt bei der Gemeinschaft). Das Einschalten ändert die Paketquellen für **alle** Pakete aus `multiverse`. Mach das nur, wenn du das willst.

1. Prüfe, ob `multiverse` schon an ist: `apt policy | grep -i multiverse`. Kommt eine Ausgabe, ist sie aktiv, und du kannst zu Schritt 3.
2. Schalte `multiverse` ein:

   ```bash
   sudo add-apt-repository multiverse
   sudo apt update
   ```

   Fehlt der Befehl, installiere ihn mit `sudo apt install software-properties-common`. Du kannst die Sektion auch in „Software & Updates“ einschalten.
3. Installiere und prüfe:

   ```bash
   sudo apt install vice atari800
   apt policy vice atari800
   x64sc --version
   ```

   Du siehst VICE **3.7.1** und atari800 **5.0.0**.

> **Achtung:** VICE 3.7.1 ist älter als die für den Debugger nötige Version 3.9. Das Starten mit F5 kannst du ausprobieren (**▶ Test-Start** in der Emulator-Karte). Für den Debugger brauchst du ein neueres VICE. Ob atari800 5.0.0 mit dem Debugger zusammenarbeitet, ist **ungeprüft**.

Zum Rückgängigmachen: `sudo add-apt-repository --remove multiverse`, danach `sudo apt update`. Installierte Pakete entfernst du mit `sudo apt remove vice atari800`. **Ungeprüft:** der genaue Handgriff auf frischen und auf aktualisierten Systemen.

### Fedora 45

atari800 steht in den Standardquellen (Repository `fedora`, Version 7.1.2). Dafür änderst du nichts an den Paketquellen:

```bash
sudo dnf install atari800
dnf info atari800
command -v atari800
```

**VICE** steht nicht in den Fedora-Quellen. Eine mögliche Quelle ist das Drittrepository **RPM Fusion**. **Ungeprüft:** ob es VICE dort gibt, in welcher Version und unter welchem Namen. RPM Fusion ist **nicht** Teil von Fedora; es einzubinden ist ein Eingriff in die Paketquellen. Halte dich an die aktuelle Anleitung des Projekts (rpmfusion.org).

### openSUSE Tumbleweed

In den Standardquellen (oss, non-oss, update) gibt es **weder VICE noch atari800**. Sieh nach, ob sich bei dir etwas geändert hat:

```bash
zypper search vice atari800
```

Fehlt das Paket, gilt der Abschnitt „Wenn das Paket fehlt oder zu alt ist“. **Ungeprüft:** ob es in einem Zusatzrepository (zum Beispiel einem Gemeinschaftsrepository) Pakete gibt. Eine Zusatzquelle einzubinden ist ein Eingriff in die Paketquellen; prüfe vorher, wem sie gehört und wie aktuell sie ist. Wenn das Paket erreichbar ist, installierst du es mit `sudo zypper install vice atari800`.

### Wenn das Paket fehlt oder zu alt ist

Dann holst du den Emulator beim Hersteller.

| Emulator | Wo | Hinweis |
|---|---|---|
| **VICE** | vice-emu.sourceforge.io, Abschnitt „Download“ | Für Linux gibt es dort den Quelltext zum Selbstkompilieren. Ob die Seite fertige Linux-Pakete anbietet, prüfst du dort. VintageCoder lädt VICE unter Linux nicht selbst. |
| **atari800** | github.com/atari800/atari800/releases | Im Katalog von VintageCoder steht für Linux (x86_64) eine **AppImage**-Datei (7.2.1 und 7.1.2). Das ist eine einzelne ausführbare Datei. Ob die Seite sie in dieser Form noch anbietet, prüfst du dort. |
| **Xemu (MEGA65)** | github.com/lgblgblgb/xemu/releases und github.com/lgblgblgb/xemu/wiki | Das Projekt gibt nur Vorabversionen heraus. Für Linux nennt der Katalog ein `.deb`-Paket (`xemu_<Datum>_amd64.deb`) oder Selbstkompilieren. Auf Debian und Ubuntu installierst du es mit `sudo apt install ./xemu_<Datum>_amd64.deb`; auf Fedora und openSUSE hilft das `.deb` nicht. Das Programm heißt `xmega65`. Du brauchst außerdem eine MEGA65-ROM-Datei. |
| **Fujisan** | github.com/pedgarcia/fujisan/releases | Optional, nur für den Atari-Debugger. Für Linux nennt der Katalog Archive (`.tar.gz`) für x86_64 und aarch64. |
| **Altirra** | nur Windows | unter Linux atari800 oder Fujisan nehmen |

**Portabel installieren.** Auf der Seite **Einstellungen ▸ Ziele und Hardware** zeigt die Emulator-Karte, wo es ein festes Paket gibt, einen Knopf **Portabel installieren (Version) …**. Nach einer Rückfrage („Jetzt laden“) lädt VintageCoder das Paket von der Seite des Projekts, prüft die SHA-256-Summe und legt es in einem eigenen Ordner unterhalb des Konfigurationsordners ab. Außerhalb dieses Ordners ändert es nichts, und ohne deinen Klick lädt es nichts. Unter Linux gibt es dieses Angebot nach dem Katalog für **atari800** (AppImage, es wird nur gespeichert und ausführbar gemacht) und für **Fujisan** (Archiv, wird ausgepackt). Für VICE und Xemu steht in der Karte stattdessen ein Hinweis mit der Download-Seite oder dem Weg über die Paketverwaltung.

**Flatpak und Snap.** **Ungeprüft:** ob es VICE, atari800, Xemu oder Fujisan als Flatpak oder Snap gibt und ob VintageCoder damit zurechtkommt. Flatpak-Programme heißen nach ihrer Kennung und werden nicht automatisch gefunden: Du müsstest den Pfad eines Skripts eintragen, das zum Beispiel `flatpak run <Kennung> "$@"` ausführt. Snap-Programme liegen unter `/snap/bin`; dort sucht VintageCoder.

### Danach in VintageCoder einrichten

Es gibt zwei Wege, beide ändern am Ende dasselbe.

**Weg 1: Konfigurationsassistent.** Du startest ihn im Fenster **Willkommen bei VintageCoder** (**Einrichtung starten**), auf der Seite **Einstellungen ▸ Allgemein** im Abschnitt **Einrichtung** (**Schnelleinrichtung** oder **Alles selbst einstellen**, auch nur **Emulatoren …**) oder mit **Hilfe ▸ Konfigurationsassistent: nur Emulatoren …**. Im Schritt **Toolchain** zeigt die Liste je Emulator „bereit“ oder „nicht gefunden“. Der Assistent installiert nichts: Fehlende Emulatoren installierst du selbst (siehe oben) oder trägst sie unter **Einstellungen ▸ Ziele und Hardware** ein; dort gibt es auch die portable Installation.

**Weg 2: Von Hand in den Einstellungen.**

1. Öffne die Einstellungen: **Ansicht ▸ Einstellungen** oder **Strg+Komma**.
2. Wechsle zur Seite **Ziele und Hardware** und wähle links dein System in der Liste **Zielsysteme**.
3. Beim Emulator zeigt eine Zeile, ob er gefunden wurde („Gefunden: …“ oder „Nicht gefunden. Pfad von Hand eintragen.“). Das Feld **Programm (leer = automatisch suchen)** kannst du leer lassen: Dann sucht VintageCoder selbst. **Suchen** trägt den gefundenen Pfad ein. Ein eigener Pfad geht auch.
4. Fehlt der Emulator in der Liste, wählst du unter **Emulator hinzufügen …** die Sorte aus, die es für das System gibt.
5. Das Auswahlfeld **Standard** macht ihn zum Emulator für **F5** und **F6** (es sei denn, du hast ein anderes Startziel gewählt).
6. Beim MEGA65 legst du die ROM-Datei im ROM-Ordner ab (**Einstellungen ▸ ROMs**; unter Linux `~/.config/vintagecoder/roms`, falls `XDG_CONFIG_HOME` nicht gesetzt ist). Ohne MEGA65-ROM startet Xemu nicht.
7. Klicke auf **Speichern**.

### Die Einrichtung prüfen

1. **Fundstelle:** Bei der Emulator-Karte steht „Gefunden: …“.
2. **Testen:** **Testen** in der Emulator-Karte probiert den Emulator aus; die Meldung darunter zeigt, ob es geklappt hat.
3. **Hello World:** Öffne ein Beispielprojekt, drücke **F7** (Build) und **F5** (Starten).
4. **Im Terminal (optional):** `command -v x64sc`, `command -v atari800`, `command -v xmega65`. Eine leere Ausgabe heißt: nicht im `PATH`. Unter Debian und Ubuntu liegt `atari800` meist in `/usr/games`; VintageCoder sucht dort mit, im Terminal ist der Ordner nicht immer im `PATH`.

> **Stand prüfen (offene Punkte):** Programmnamen nach der Installation (`x64sc`, `x128`, `xplus4`, `xvic` im `PATH`); ob Starten und Debugger mit VICE 3.7.1 und atari800 5.0.0 (Ubuntu), VICE 3.9 und atari800 5.2.0 (Debian) sowie atari800 7.1.2 (Fedora) funktionieren; ob die im Katalog genannten Herstellerdateien noch so angeboten werden; Flatpak und Snap; Zusatzquellen für Fedora und openSUSE.

## Fehlerfälle

| Problem | Ursache und Abhilfe |
|---|---|
| `E: Unable to locate package vice` (Debian, Ubuntu) | `contrib` beziehungsweise `multiverse` ist nicht eingeschaltet, oder `sudo apt update` fehlt nach dem Ändern. |
| „Unable to find a match“ (`dnf`) oder „Kein Treffer“ (`zypper`) | Das Paket steht in deinen Quellen nicht (siehe Tabelle oben). Weiter mit „Wenn das Paket fehlt oder zu alt ist“. |
| „Nicht gefunden“, obwohl installiert | Programm im `PATH` prüfen (`command -v …`), sonst den Pfad in der Emulator-Karte eintragen. |
| Debugger startet nicht oder meldet eine zu alte Version | VICE ist älter als 3.9 (zum Beispiel Ubuntu 24.04 mit 3.7.1). Neueres VICE beim Hersteller besorgen. |
| Xemu startet nicht | MEGA65-ROM (genau 131072 Byte) fehlt: **Einstellungen ▸ ROMs**. |
| Du hast das Paket `xemu` aus openSUSE installiert | Das ist ein Xbox-Emulator. Entfernen (`sudo zypper remove xemu`) und Xemu für den MEGA65 beim Hersteller laden. |
| „ROM … nicht gefunden“ beim Start | Datei ablegen (**Einstellungen ▸ ROMs** oder **Hilfe ▸ Konfigurationsassistent: nur ROMs …**). Die Meldung nennt Zielordner, erwartete Größe und alle gesuchten Orte. |
| Ein Zeichensatz sieht „falsch“ aus | Meist zeigt VintageCoder den eigenen Standardsatz, weil das ROM fehlt. ROM ablegen und die Ansicht neu öffnen. |

## Wie geht es weiter?

- Starten und Zielsysteme: [Zielsysteme im Vergleich](kapitel:systeme)
- Echte Geräte: [Echte Hardware](kapitel:hardware)
- Nachschlagen: [ROM-Dateien](hilfe:roms), [Einstellungen](hilfe:settings)
