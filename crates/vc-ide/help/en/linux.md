# VintageCoder on Linux

Linux is a development target (Debian, Ubuntu, Fedora, openSUSE; X11 and Wayland). Ready-made packages (`.deb` for Debian 13 and Ubuntu 24.04, `.rpm` for Fedora 45 and openSUSE Tumbleweed, plus a `tar.gz`, each x86_64 only) are described in the manual in the chapter "Installation"; there is no AppImage. This text is mainly about building from the source tree.

## Requirements for building
- Rust (stable, through [rustup](https://rustup.rs)), a C compiler and `pkg-config`.
- Node.js 22 with `npm` (for the user interface in the folder `ui/`).
- Development packages: WebKitGTK 4.1, GTK 3, libsoup 3, D-Bus and ALSA (sound).

| Distribution | Packages |
| --- | --- |
| Debian, Ubuntu | `build-essential pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libdbus-1-dev libasound2-dev` |
| Fedora | `gcc pkgconf-pkg-config webkit2gtk4.1-devel gtk3-devel libsoup3-devel dbus-devel alsa-lib-devel` |
| openSUSE | `gcc pkg-config webkitgtk3-devel gtk3-devel libsoup-devel dbus-1-devel alsa-devel` |

```bash
(cd ui && npm ci --ignore-scripts && npm run build)
cargo build --release -p vc-cli -p vc-lsp
cargo build --release -p vc-shell --features tauri/custom-protocol   # program: target/release/vintagecoder
```

Without `tauri/custom-protocol`, the user interface looks for the development server instead of loading the embedded pages.

## Requirements for running
- A graphical session (X11 or Wayland).
- WebKitGTK 4.1, GTK 3 and libsoup 3; the `.deb` and `.rpm` packages pull them in as dependencies.
- **File dialogs:** present on common desktops; in lean window managers `xdg-desktop-portal` with `-gtk` helps.
- **Sound** through ALSA; with PipeWire or PulseAudio, `pipewire-alsa` or `pulseaudio-alsa` is enough.
- **Trash**: files are moved to the trash with `gio trash` (package `glib2`/`libglib2.0-bin`) or `trash-put` (trash-cli); if both are missing, the dialog asks before deleting permanently.
- **Show folder** ("Show in file manager", open ROM folder) uses `xdg-open` (package `xdg-utils`).

## Emulators
VintageCoder searches the `PATH` and also `/usr/games`, `/usr/local/games`, `/usr/local/bin`, `/snap/bin`, `/opt/vice/bin`, `/opt/xemu`, `~/.local/bin`, `~/bin`. Other places: enter the path in the settings under **Targets and hardware** (card "Emulators"). Leaving it empty means search automatically. Where a fixed package exists (on Linux atari800 as an AppImage and Fujisan as an archive), **Install portable ...** downloads it after a confirmation and checks the SHA-256 sum. Steps per distribution are in the manual, chapter [ROM files and emulators on Linux](kapitel:emulatoren-roms).

State of the package sources (query of the default sources in fresh containers, Debian 13, Ubuntu 24.04, Fedora 45, openSUSE Tumbleweed): Debian 13 has VICE 3.9 and atari800 5.2.0 only in the section `contrib`; Ubuntu 24.04 has VICE **3.7.1** and atari800 5.0.0 only in `multiverse`; Fedora 45 has atari800 7.1.2 but no VICE; openSUSE Tumbleweed has neither VICE nor atari800 in oss, non-oss and update. Xemu is in none of these sources (the openSUSE package `xemu` is an Xbox emulator). For `contrib` and `multiverse` you change the package sources of your system.
- **VICE** (`x64sc`, `x128`, `xplus4`, `xvic`): Debian `sudo apt install vice` (section `contrib`), Ubuntu `sudo apt install vice` (section `multiverse`; VICE there is 3.7.1, too old for the debugger). Fedora and openSUSE do not have VICE in the default sources. Whether a package exists for Fedora through RPM Fusion (`sudo dnf install vice`) and for openSUSE in an additional repository is **unchecked**. For the debugger you need VICE 3.9 or newer; otherwise build it yourself or get it from the VICE website. The ROMs are in `/usr/lib/vice` or `/usr/share/vice`.
- **atari800**: `sudo apt install atari800` (Debian: `contrib`, Ubuntu: `multiverse`; program in `/usr/games`), `sudo dnf install atari800` (Fedora). On openSUSE Tumbleweed it is not in the default sources; `sudo zypper install atari800` works only when an additional repository provides it (**unchecked**). Alternatively the AppImage from the project (catalog: 7.2.1 and 7.1.2, x86_64).
- **Xemu** (MEGA65): get `xmega65` from the maker (according to the catalog a `.deb` for Debian/Ubuntu or build it yourself, [github.com/lgblgblgb/xemu](https://github.com/lgblgblgb/xemu/releases)), enter the path or set `VC_XEMU`. Whether the emulators exist as Flatpak or Snap is **unchecked**. Flatpak programs are named after their ID and are not found automatically: enter the path (for example `flatpak run ...` through a script).
- **Altirra** exists only on Windows.

## Locations
- Settings and layout: `$XDG_CONFIG_HOME/vintagecoder` (absolute paths only), otherwise `~/.config/vintagecoder`. If only the old folder under `~/.config` exists, it stays in use.
- ROMs: `<configuration folder>/roms`; the own ROM of Xemu under `~/.local/share/xemu-lgb/mega65` is searched too if "Use ROMs of other programs" is on.
- Window icon and application ID `vintagecoder` (`installer/linux/vintagecoder-tauri.desktop`) for the task bar and launcher under X11/Wayland.

## MEGA65 hardware (USB serial)
The device appears as `/dev/ttyUSB0` (or `ttyACM0`). The user needs access: group `dialout` (Debian/Ubuntu/Fedora) or `uucp` (openSUSE, Arch), then log in again. The interface is set with `stty -F` to 2 Mbit/s, raw.
