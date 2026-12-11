---
id: weitergeben
titel: Passing on a project
reihenfolge: 21
stufe: Advanced
zeit: 20 minutes
siehe_auch: [projekte, bauen-starten, disketten, lizenz]
referenz: [overview, cli, license]
teil: Part V: Disks, systems, hardware
i18n_status: maschinell
i18n_quelle: 2fda40d1cb0c
---

# Passing on a project

**Goal:** You pass on a project in a way that lets the recipient open and build it, and you check beforehand what is in the file.

## What you need

- a project that builds (see [Projects and files](kapitel:projekte)),
- for the command line exercise the tool `vcc` (see [Installation and first-time setup](kapitel:installation)).

## Overview

| What you want to pass on | Way |
|---|---|
| the whole project as one file | **VintageCoder package** (`.vcpack`), this chapter |
| a second version to try things out on your computer | **Copy project ...** (see [Projects and files](kapitel:projekte)) |
| only the finished program | the file in the folder `build/`, for example the `.prg` |
| a disk | the disk image in the folder `build/` (see [Disks](kapitel:disketten)) |

A **VintageCoder package** is a single file (ZIP) with source code, media, project file, details and checksums. Nothing is sent anywhere; you pass the file on yourself.

The three ways to a package: the menu item **File > Save as package ...**, the button **Save as package ...** in the main section **Project** on the page **Export**, and `vcc pack` on the command line.

## Step by step: save a package

1. Choose **File > Save as package ...**.
2. Choose the **Preset** (table below) and enter **Description** and **License** if you like.
3. Check **Scope** and **Files**. **Include ROMs** is on if the project contains ROMs.
4. Read the **Checklist** (for example absolute paths, network addresses, access data). You have to confirm warnings; errors prevent saving.
5. Click **Save package ...**. An existing file is not replaced, and the package cannot be placed inside the project folder itself.

| Preset | Build results | Disk images outside `build/` | Meant for |
|---|---|---|---|
| **Sharing** | no | no | others are to continue the work |
| **Bug report** | yes | no | you describe the problem in the field **What goes wrong?**; the text is added as `BERICHT.md` |
| **Archive** | yes | yes | keeping a state |

Copies of standard character sets, hidden files and your settings are never in the package. The start target is removed, so that no details about your devices go along.

> **Caution:** ROM files under `roms/` in the project are included unless you switch off **Include ROMs**. Whether you may pass them on is for you to clarify. The search of the **Checklist** is a net, not a proof: it does not replace your own review.

## Included files from outside

If the project includes files located outside the project folder (`.include`, `#include`, `.incbin`), they are stored under `extern/`. Each one is listed in **Files** and in the **Checklist**, with the place that includes it. ROMs, copies of standard character sets, hidden and executable files are never taken from outside. Absolute paths and links prevent saving. There is no limit on how far outside a file may be.

So that the includes still work for the recipient, the package contains the names of the folders between the common folder and the project. If a file is very far outside, these can include your user name; in that case the **Checklist** reports it separately. Unpacking keeps the folder structure: the project is then in a subfolder of the new folder and keeps its name.

## Step by step: open a package

1. Choose **File > Open package ...**, the card **Open package** on the start page, or drag the file onto the window. After installation, a double click on the `.vcpack` file is enough, too.
2. VintageCoder shows details and content before anything is unpacked. Read both, above all with packages from strangers.
3. Check the **Destination folder (new, will be created)**. If the name is taken, a free one is suggested; folder, project name and project file get it.
4. Click **Unpack and open**. No files are executed on opening.

> **Remember:** Look before you unpack; nothing is ever overwritten.

## Exercise: pack an example and unpack it again

1. Copy the C64 example `hello` on the start page and open a terminal in the folder that contains the copy. Here it is called `hello`.
2. See what would go in, without writing anything:

```
vcc pack hello --check-only
```

*Expected:* A file list with source code and project file and the line with 0 warnings and 0 errors.

3. Write the package and look at it:

```
vcc pack hello -o hello.vcpack
vcc pack --list hello.vcpack
```

*Expected:* A message that the package was saved, then name, target system, version, date, ID and the file list.

4. Unpack into a new folder and build there:

```
vcc unpack hello.vcpack hello-back
vcc build hello-back
```

*Expected:* After the question the folder is created, and the build succeeds.

5. Run the command from step 3 once more. *Expected:* It stops because `hello.vcpack` already exists. Nothing is ever overwritten.

`vcc help pack` and `vcc help unpack` explain all switches. With `--preset report` or `--preset archive` you choose the presets from the table, `--no-roms` leaves out the ROMs, `--yes` confirms warnings in scripts.

## Rights to the files

What you build with VintageCoder belongs to you, and you may freely use the files exported from the editors. The entry **License** in the package is your message to the recipient. Details: [License and acknowledgements](kapitel:lizenz).

## Common problems

| Message (beginning) | Remedy |
|---|---|
| "The checklist contains errors; no package was written." | fix the places named, for example absolute paths or links |
| "Confirm the warnings of the checklist first." | read the warnings and confirm them |
| "The package cannot be saved inside the project folder itself." | choose a place outside the project |
| "... already exists; nothing is overwritten." | choose another file name |
| "This is not a VintageCoder package." | check that you chose the right file |
| "The checksum of ... does not match." | the file was changed or damaged; ask for it again |
| "This package has format ... and comes from a newer version." | update VintageCoder |
| "The package contains an executable file ..." | the package is rejected; ask the sender |

## What next?

- Managing projects: [Projects and files](kapitel:projekte)
- Look things up: [The project at a glance](hilfe:overview), [Command line](hilfe:cli), [License](hilfe:license)
