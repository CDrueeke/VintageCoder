# VintageCoder unter Linux

Linux ist ein Entwicklungsziel (Debian, Ubuntu, Fedora, openSUSE; X11 und Wayland). Fertige Pakete (`.deb` für Debian 13 und Ubuntu 24.04, `.rpm` für Fedora 45 und openSUSE Tumbleweed, dazu ein `tar.gz`, jeweils nur x86_64) beschreibt das Handbuch im Kapitel „Installation“; ein AppImage gibt es nicht. Dieser Text betrifft vor allem den Build aus dem Quellbaum.

## Voraussetzungen zum Build
- Rust (stabil, über [rustup](https://rustup.rs)), ein C-Compiler und `pkg-config`.
- Node.js 22 mit `npm` (für die Oberfläche im Ordner `ui/`).
- Entwicklungspakete: WebKitGTK 4.1, GTK 3, libsoup 3, D-Bus und ALSA (Klang).

| Distribution | Pakete |
| --- | --- |
| Debian, Ubuntu | `build-essential pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libdbus-1-dev libasound2-dev` |
| Fedora | `gcc pkgconf-pkg-config webkit2gtk4.1-devel gtk3-devel libsoup3-devel dbus-devel alsa-lib-devel` |
| openSUSE | `gcc pkg-config webkitgtk3-devel gtk3-devel libsoup-devel dbus-1-devel alsa-devel` |

```bash
(cd ui && npm ci --ignore-scripts && npm run build)
cargo build --release -p vc-cli -p vc-lsp
cargo build --release -p vc-shell --features tauri/custom-protocol   # Programm: target/release/vintagecoder
```

Ohne `tauri/custom-protocol` sucht die Oberfläche den Entwicklungsserver, statt die eingebetteten Seiten zu laden.

## Voraussetzungen zum Laufen
- Eine grafische Sitzung (X11 oder Wayland).
- WebKitGTK 4.1, GTK 3 und libsoup 3; die `.deb`- und `.rpm`-Pakete ziehen sie als Abhängigkeiten nach.
- **Datei-Dialoge:** auf üblichen Desktops vorhanden; in schlanken Fenstermanagern hilft `xdg-desktop-portal` mit `-gtk`.
- **Klang** über ALSA; mit PipeWire oder PulseAudio genügt `pipewire-alsa` bzw. `pulseaudio-alsa`.
- **Papierkorb**: Dateien werden mit `gio trash` (Paket `glib2`/`libglib2.0-bin`) oder `trash-put` (trash-cli) in den Papierkorb gelegt; fehlt beides, fragt der Dialog vor dem endgültigen Löschen.
- **Ordner zeigen** („Im Dateimanager zeigen“, ROM-Ordner öffnen) nutzt `xdg-open` (Paket `xdg-utils`).

## Emulatoren
VintageCoder sucht im `PATH` und zusätzlich in `/usr/games`, `/usr/local/games`, `/usr/local/bin`, `/snap/bin`, `/opt/vice/bin`, `/opt/xemu`, `~/.local/bin`, `~/bin`. Andere Orte: Pfad in den Einstellungen unter **Ziele und Hardware** (Karte „Emulatoren“) eintragen. Leer lassen heißt automatisch suchen. Wo es ein festes Paket gibt (unter Linux atari800 als AppImage und Fujisan als Archiv), lädt **Portabel installieren …** es nach einer Rückfrage und prüft die SHA-256-Summe. Schritte je Distribution stehen im Handbuch im Kapitel [ROM-Dateien und Emulatoren unter Linux](kapitel:emulatoren-roms).

Stand der Paketquellen (Abfrage der Standardquellen in frischen Containern, Debian 13, Ubuntu 24.04, Fedora 45, openSUSE Tumbleweed): Debian 13 hat VICE 3.9 und atari800 5.2.0 nur in der Sektion `contrib`; Ubuntu 24.04 hat VICE **3.7.1** und atari800 5.0.0 nur in `multiverse`; Fedora 45 hat atari800 7.1.2, aber kein VICE; openSUSE Tumbleweed hat in oss, non-oss und update weder VICE noch atari800. Xemu gibt es in keiner dieser Quellen (das openSUSE-Paket `xemu` ist ein Xbox-Emulator). Für `contrib` und `multiverse` änderst du die Paketquellen deines Systems.
- **VICE** (`x64sc`, `x128`, `xplus4`, `xvic`): Debian `sudo apt install vice` (Sektion `contrib`), Ubuntu `sudo apt install vice` (Sektion `multiverse`; dort ist VICE 3.7.1, für den Debugger zu alt). Fedora und openSUSE haben VICE nicht in den Standardquellen. Ob es bei Fedora über RPM Fusion (`sudo dnf install vice`) und bei openSUSE in einem Zusatzrepository ein Paket gibt, ist **ungeprüft**. Für den Debugger VICE 3.9 oder neuer; sonst selbst kompilieren oder von der VICE-Seite besorgen. Die ROMs liegen unter `/usr/lib/vice` bzw. `/usr/share/vice`.
- **atari800**: `sudo apt install atari800` (Debian: `contrib`, Ubuntu: `multiverse`; Programm unter `/usr/games`), `sudo dnf install atari800` (Fedora). Bei openSUSE Tumbleweed steht es nicht in den Standardquellen; `sudo zypper install atari800` gilt erst, wenn ein Zusatzrepository es liefert (**ungeprüft**). Alternativ die AppImage vom Projekt (Katalog: 7.2.1 und 7.1.2, x86_64).
- **Xemu** (MEGA65): `xmega65` beim Hersteller besorgen (laut Katalog ein `.deb` für Debian/Ubuntu oder Selbstkompilieren, [github.com/lgblgblgb/xemu](https://github.com/lgblgblgb/xemu/releases)), Pfad eintragen oder `VC_XEMU` setzen. Ob es die Emulatoren als Flatpak oder Snap gibt, ist **ungeprüft**. Flatpak-Programme heißen nach ihrer Kennung und werden nicht automatisch gefunden: Pfad eintragen (z. B. `flatpak run …` über ein Skript).
- **Altirra** gibt es nur unter Windows.

## Orte
- Einstellungen und Layout: `$XDG_CONFIG_HOME/vintagecoder` (nur absolute Pfade), sonst `~/.config/vintagecoder`. Gibt es nur den alten Ordner unter `~/.config`, bleibt er im Gebrauch.
- ROMs: `<Konfigurationsordner>/roms`; Xemus eigene ROM unter `~/.local/share/xemu-lgb/mega65` wird mitgesucht, wenn „ROMs anderer Programme mitbenutzen“ an ist.
- Fenstersymbol und Anwendungskennung `vintagecoder` (`installer/linux/vintagecoder-tauri.desktop`) für Taskleiste und Starter unter X11/Wayland.

## MEGA65-Hardware (USB-seriell)
Das Gerät erscheint als `/dev/ttyUSB0` (oder `ttyACM0`). Der Benutzer braucht Zugriff: Gruppe `dialout` (Debian/Ubuntu/Fedora) bzw. `uucp` (openSUSE, Arch), danach neu anmelden. Die Schnittstelle wird mit `stty -F` auf 2 Mbit/s, roh, eingestellt.
