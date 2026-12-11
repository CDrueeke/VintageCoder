---
id: emulatoren-roms
titel: ROM files and emulators on Linux
reihenfolge: 22
stufe: Beginner
zeit: 30 minutes
siehe_auch: [installation, systeme, hardware, kuerzel-faq]
referenz: [roms, emulators, linux, settings]
teil: Part VI: Reference
i18n_status: maschinell
i18n_quelle: 40eb93cf95a5
---

# ROM files and emulators on Linux

**Goal:** You know where VintageCoder looks for the ROM files of your systems, and on Linux you install the emulators that F5 and F6 need.

## What you need

- a working installation of VintageCoder (see [Installation and first-time setup](kapitel:installation)),
- for the Linux part the rights to install packages.

## Overview

This chapter is an appendix for looking things up. Which emulator belongs to which system and how you enter it in the settings is in [Installation and first-time setup](kapitel:installation); so is the question whether you need ROM files at all.

## ROM files

A **ROM** (*Read-Only Memory*) is a read-only memory that contains an operating system, BASIC or a character set. Emulators need the **images** of these ROMs to reproduce the real computer.

> **Caution:** VintageCoder does **not ship original ROMs** and does not download any from the network. You put your **own** images in place.

VintageCoder recognizes ROM files by their **content** (size and checksum); the file name does not matter.

### Set up ROMs

The easiest way is the assistant: **Help > Setup assistant: ROMs only ...** guides you through the setup. You can also put the files yourself into one of the folders named in the next section. The page **Settings > ROMs** does the same work (see below).

### Where does VintageCoder look?

The first place found for each role applies:

1. setting for a single file (for example atari800 "OS ROM"),
2. `roms/<system>/` in the **project** (it is in `.gitignore`),
3. `roms/<system>/` **next to the program** (portable mode),
4. the **user folder**: Windows `%APPDATA%\vintagecoder\roms`, macOS `~/.config/vintagecoder/roms`, Linux `$XDG_CONFIG_HOME/vintagecoder/roms` (otherwise `~/.config/vintagecoder/roms`),
5. the old location `~/.config/vintagecoder/mega65/MEGA65.ROM`,
6. only on request (switch **Use ROMs of other programs (VICE, Xemu, atari800)**, default off): ROM folders of VICE, Xemu and atari800, read only.

The subfolders are called `c64`, `c128`, `vic20`, `plus4`, `atari8` and `mega65`. On the page **Settings > ROMs** you see for each system and role whether a matching file was found; **Choose ROM file or zip …** copies files into the ROM folder after your confirmation, **Open ROM folder** shows it, and at the bottom are the **Places searched**. Usual files are:

| System | Files (size in bytes) |
|---|---|
| C64 | `kernal` (8192), `basic` (8192), `chargen` (4096) |
| Atari 8 bit | one operating system is enough: `os-xl` (16384), `os-b` or `os-a` (10240 each); plus `basic` (8192) |
| MEGA65 | `rom` (131072) |

> **Info:** **Xemu** (the MEGA65 emulator) needs a ROM file of **exactly 131072 bytes**. VICE and atari800 use their own replacement ROMs if none is there.

If you have several images of the same role, the default revision wins. A file with a matching name and size but an unknown checksum counts as **Unknown revision** and is used with a warning.

From the command line there are `vcc roms list`, `check`, `path`, `where` and `import`.

## Emulators on Linux

VintageCoder **never** ships an emulator. You install it yourself: from the package sources of your distribution, from the maker or, where there is a fixed package, with the button **Install portable …** (see below). VintageCoder then looks for the emulator in the `PATH` and in some usual folders (`/usr/games`, `/usr/local/games`, `/usr/local/bin`, `/snap/bin`, `/opt/vice/bin`, `/opt/xemu`, `~/.local/bin`, `~/bin`). If it is somewhere else, you enter the path by hand.

> **Check the status:** The information about the package sources comes from a query of the default sources in fresh containers (Debian 13, Ubuntu 24.04, Fedora 45, openSUSE Tumbleweed). How to switch the sources on was not tried on a real installation in every case. Everything that is marked **unchecked** below is not confirmed. Distribution states change with every version: if in doubt, look it up with the package manager.

Which emulator you need:

| Target system | Emulator | Program name VintageCoder looks for |
|---|---|---|
| C64 | VICE | `x64sc` (cycle exact) or `x64` (fast) |
| C128 | VICE | `x128` |
| Plus/4, C16 | VICE | `xplus4` |
| VIC-20 | VICE | `xvic` |
| Atari 800 XL/XE | atari800 (Altirra exists only for Windows) | `atari800` |
| MEGA65 | Xemu | `xmega65` (also `xemu-xmega65`, `xmega65.native`, `xemu-mega65`) |

> **Info:** For the **debugger**, VICE needs **version 3.9 or newer**. Whether simply starting with **F5** also works with older versions has not been checked. After the installation, check the version (`x64sc --version`).

### What the default sources offer

| Distribution | VICE | atari800 | Xemu (MEGA65) | Fujisan |
|---|---|---|---|---|
| **Debian 13** | 3.9, only in `contrib` | 5.2.0, only in `contrib` | no package | no package |
| **Ubuntu 24.04** | 3.7.1, in `multiverse` | 5.0.0, in `multiverse` | no package | no package |
| **Fedora 45** | not in the Fedora sources | 7.1.2, repository `fedora` | no package | no package |
| **openSUSE Tumbleweed** | not in oss, non-oss, update | not in oss, non-oss, update | no package | no package |

- **Debian 13:** VICE and atari800 are only there once you switch on the package source section `contrib`.
- **Ubuntu 24.04:** VICE and atari800 are only there once you switch on the section `multiverse`. VICE there is **3.7.1**, so **older than 3.9**: according to this manual, that is too old for the debugger of VintageCoder. For debugging you need a newer VICE (build it yourself or get it from the VICE site).
- **Fedora 45:** atari800 is there without extra sources, VICE is not.
- **openSUSE Tumbleweed:** Neither VICE nor atari800 is in the default sources.
- **Xemu** and **Fujisan** (a second Atari emulator that the debugger prefers for `.xex` programs) are not available as a package in any of the four distributions. The entry `xemu` in the openSUSE sources is an **Xbox emulator**, **not** the one for the MEGA65: do not install it for that.

### Debian 13

**Change to the package sources.** `contrib` is a section of the official Debian package sources with free software that depends on software outside the main archive. Switching it on changes the configuration of your system: afterwards **all** packages from `contrib` can be installed, not only VICE and atari800. Do this only if you want that. Make a backup copy of the file first.

1. Find the file with your package sources. On a new Debian 13 installation it is usually `/etc/apt/sources.list.d/debian.sources`; older or converted systems have `/etc/apt/sources.list` instead.

   ```bash
   ls /etc/apt/sources.list.d/
   grep -n -i -E "^(Components|deb )" /etc/apt/sources.list.d/*.sources /etc/apt/sources.list
   ```

2. Back up the file and open it with an editor (here `debian.sources` as an example):

   ```bash
   sudo cp /etc/apt/sources.list.d/debian.sources /etc/apt/sources.list.d/debian.sources.bak
   sudo nano /etc/apt/sources.list.d/debian.sources
   ```

3. Find the line `Components: main` and add `contrib`, so that it says `Components: main contrib`. In a classic `sources.list`, you append `contrib` after `main`, for example `deb http://deb.debian.org/debian trixie main contrib`.

4. Read the package list again and install:

   ```bash
   sudo apt update
   sudo apt install vice atari800
   ```

   You can also install only one of the two.

5. Check what arrived:

   ```bash
   apt policy vice atari800
   x64sc --version
   command -v atari800
   ```

   For `atari800`, the program is usually under `/usr/games`; VintageCoder looks there too.

To undo it, remove `contrib` from the file again (or restore the `.bak` file) and run `sudo apt update`. Installed packages stay; you can remove them with `sudo apt remove vice atari800`.

### Ubuntu 24.04

**Change to the package sources.** `multiverse` is a section of the official Ubuntu package sources for free software for which Canonical does not promise security updates (maintenance is up to the community). Switching it on changes the package sources for **all** packages from `multiverse`. Do this only if you want that.

1. Check whether `multiverse` is already on: `apt policy | grep -i multiverse`. If there is output, it is active, and you can go to step 3.
2. Switch on `multiverse`:

   ```bash
   sudo add-apt-repository multiverse
   sudo apt update
   ```

   If the command is missing, install it with `sudo apt install software-properties-common`. You can also switch the section on in "Software & Updates".
3. Install and check:

   ```bash
   sudo apt install vice atari800
   apt policy vice atari800
   x64sc --version
   ```

   You see VICE **3.7.1** and atari800 **5.0.0**.

> **Caution:** VICE 3.7.1 is older than the version 3.9 that the debugger needs. You can try starting with F5 (**Test** in the emulator card). For the debugger you need a newer VICE. Whether atari800 5.0.0 works with the debugger is **unchecked**.

To undo it: `sudo add-apt-repository --remove multiverse`, then `sudo apt update`. You remove installed packages with `sudo apt remove vice atari800`. **Unchecked:** the exact steps on fresh and on updated systems.

### Fedora 45

atari800 is in the default sources (repository `fedora`, version 7.1.2). For this you change nothing in the package sources:

```bash
sudo dnf install atari800
dnf info atari800
command -v atari800
```

**VICE** is not in the Fedora sources. One possible source is the third-party repository **RPM Fusion**. **Unchecked:** whether VICE is there, in which version and under which name. RPM Fusion is **not** part of Fedora; adding it is a change to the package sources. Follow the current instructions of the project (rpmfusion.org).

### openSUSE Tumbleweed

In the default sources (oss, non-oss, update) there is **neither VICE nor atari800**. Check whether anything has changed for you:

```bash
zypper search vice atari800
```

If the package is missing, the section "If the package is missing or too old" applies. **Unchecked:** whether an additional repository (for example a community repository) has packages. Adding an additional source is a change to the package sources; first check who owns it and how current it is. If the package is reachable, you install it with `sudo zypper install vice atari800`.

### If the package is missing or too old

Then you get the emulator from the maker.

| Emulator | Where | Note |
|---|---|---|
| **VICE** | vice-emu.sourceforge.io, section "Download" | For Linux, the source code is there to build yourself. Whether the site offers ready Linux packages, you check there. VintageCoder does not download VICE by itself on Linux. |
| **atari800** | github.com/atari800/atari800/releases | In the VintageCoder catalog, for Linux (x86_64) there is an **AppImage** file (7.2.1 and 7.1.2). This is a single executable file. Whether the site still offers it in this form, you check there. |
| **Xemu (MEGA65)** | github.com/lgblgblgb/xemu/releases and github.com/lgblgblgb/xemu/wiki | The project only publishes pre-releases. For Linux, the catalog names a `.deb` package (`xemu_<date>_amd64.deb`) or building yourself. On Debian and Ubuntu you install it with `sudo apt install ./xemu_<date>_amd64.deb`; on Fedora and openSUSE the `.deb` does not help. The program is called `xmega65`. You also need a MEGA65 ROM file. |
| **Fujisan** | github.com/pedgarcia/fujisan/releases | Optional, only for the Atari debugger. For Linux, the catalog names archives (`.tar.gz`) for x86_64 and aarch64. |
| **Altirra** | Windows only | on Linux use atari800 or Fujisan |

**Install portable.** On the page **Settings > Targets and hardware**, the emulator card shows a button **Install portable (version) …** where there is a fixed package. After a question ("Download now"), VintageCoder downloads the package from the project site, checks the SHA-256 sum and stores it in a folder of its own below the configuration folder. It changes nothing outside this folder, and it downloads nothing without your click. On Linux, according to the catalog, this offer exists for **atari800** (AppImage, it is only saved and made executable) and for **Fujisan** (archive, is unpacked). For VICE and Xemu, the card shows a note with the download page or the way through the package manager instead.

**Flatpak and Snap.** **Unchecked:** whether VICE, atari800, Xemu or Fujisan exist as Flatpak or Snap and whether VintageCoder copes with them. Flatpak programs are named by their identifier and are not found automatically: you would have to enter the path of a script that runs, for example, `flatpak run <identifier> "$@"`. Snap programs are under `/snap/bin`; VintageCoder looks there.

### Then set up in VintageCoder

There are two ways, both change the same thing in the end.

**Way 1: Setup assistant.** You start it in the window **Welcome to VintageCoder** (**Start setup**), on the page **Settings > General** in the section **Setup** (**Quick setup (7 steps)** or **Set everything myself (12 steps)**, also just **Emulators …**) or with **Help > Setup assistant: emulators only ...**. In the step **Toolchain**, the list shows "ready" or "not found" for each emulator. The assistant installs nothing: you install missing emulators yourself (see above) or enter them under **Settings > Targets and hardware**; there is also the portable installation there.

**Way 2: By hand in the settings.**

1. Open the settings: **View > Settings** or **Ctrl+Comma**.
2. Switch to the page **Targets and hardware** and choose your system on the left in the list **Target systems**.
3. For the emulator, a line shows whether it was found ("Found: ..." or "Not found. Enter the path by hand."). You can leave the field **Program (empty = search automatically)** empty: then VintageCoder searches by itself. **Search** enters the path that was found. A path of your own also works.
4. If the emulator is missing from the list, choose under **Add emulator …** the kind that exists for the system.
5. The selection field **Default** makes it the emulator for **F5** and **F6** (unless you chose another run target).
6. For the MEGA65, put the ROM file in the ROM folder (**Settings > ROMs**; on Linux `~/.config/vintagecoder/roms` if `XDG_CONFIG_HOME` is not set). Without a MEGA65 ROM, Xemu does not start.
7. Click **Save**.

### Check the setup

1. **Where it was found:** The emulator card says "Found: ...".
2. **Test:** **Test** in the emulator card tries out the emulator; the message below it shows whether it worked.
3. **Hello World:** Open an example project, press **F7** (Build) and **F5** (Run).
4. **In the terminal (optional):** `command -v x64sc`, `command -v atari800`, `command -v xmega65`. Empty output means: not in the `PATH`. On Debian and Ubuntu, `atari800` is usually in `/usr/games`; VintageCoder also looks there, in the terminal the folder is not always in the `PATH`.

> **Check the status (open points):** program names after the installation (`x64sc`, `x128`, `xplus4`, `xvic` in the `PATH`); whether starting and the debugger work with VICE 3.7.1 and atari800 5.0.0 (Ubuntu), VICE 3.9 and atari800 5.2.0 (Debian) and atari800 7.1.2 (Fedora); whether the maker files named in the catalog are still offered like this; Flatpak and Snap; additional sources for Fedora and openSUSE.

## Common problems

| Problem | Cause and remedy |
|---|---|
| `E: Unable to locate package vice` (Debian, Ubuntu) | `contrib` or `multiverse` is not switched on, or `sudo apt update` is missing after the change. |
| "Unable to find a match" (`dnf`) or "No match" (`zypper`) | The package is not in your sources (see table above). Continue with "If the package is missing or too old". |
| "Not found" although installed | Check the program in the `PATH` (`command -v ...`), otherwise enter the path in the emulator card. |
| Debugger does not start or reports a version that is too old | VICE is older than 3.9 (for example Ubuntu 24.04 with 3.7.1). Get a newer VICE from the maker. |
| Xemu does not start | MEGA65 ROM (exactly 131072 bytes) is missing: **Settings > ROMs**. |
| You installed the package `xemu` from openSUSE | That is an Xbox emulator. Remove it (`sudo zypper remove xemu`) and get Xemu for the MEGA65 from the maker. |
| "ROM ... not found" at start | Put the file in place (**Settings > ROMs** or **Help > Setup assistant: ROMs only ...**). The message names the target folder, the expected size and all places searched. |
| A character set looks "wrong" | Usually VintageCoder shows its own default set because the ROM is missing. Put the ROM in place and open the view again. |

## What next?

- Running and target systems: [Target systems compared](kapitel:systeme)
- Real devices: [Real hardware](kapitel:hardware)
- Look things up: [ROM files](hilfe:roms), [Settings](hilfe:settings)
