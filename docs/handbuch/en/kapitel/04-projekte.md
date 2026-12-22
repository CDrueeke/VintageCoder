---
id: projekte
titel: Projects and files
reihenfolge: 4
stufe: Beginner
zeit: 20 minutes
siehe_auch: [oberflaeche, editor, bauen-starten]
referenz: [overview, editor, wizard, layout]
teil: Part I: Getting started
i18n_status: maschinell
i18n_quelle: 734529a49ee8
---

# Projects and files

**Goal:** You understand what a VintageCoder project is and how the file tree is built. You create a new project, open examples, create files and folders, rename them, drag files from outside into the project, set the start program and other programs in the main area **Project**, rename a project and copy a whole project.

## What you need

- An open project, for example the one from [Your first project](kapitel:erstes-projekt). For exercises with several files, an example also works: on the start page, **Open example** opens a list of all bundled examples; **Open** creates a working copy of your own (see the section "Examples open as a copy").

## Overview

### What is a project?

A **project** is a folder on your hard disk. The most important content is the **project file** with the extension `.vcprj`. It says which target system you program for, which source files belong to the project, which of them is the **start program** and whether a disk should be created. Next to it are your source files, graphics and songs. When you build, a subfolder `build/` is created with the finished programs.

A project is **self-contained**. You can move the whole folder, copy it or put it into a Git repository, and everything keeps working. All paths in the project file are **relative** to the project folder. The project file does not appear in the project tree (sidebar); you change its settings in the area **Project** on the page **Settings** (Cmd/Ctrl+Alt+0).

A fresh project from the wizard typically looks like this (here for the C64 with the assembler template):

```
hallo/
  hallo.vcprj          the project file
  main.asm             your source code
  build/               created when building (program, listing, ...)
```

> **Info:** The dialog **New project** always creates flat projects. Additional folders are available on the command line with `vcc new ... --structure <id>` (`vcc new --list` names the structures).

## The start page

If no project is open, VintageCoder shows the **start page** (main area **Home**). You can also reach it at any time through **File > Start page** (this closes the current project; if there are unsaved changes, VintageCoder asks first).

![The start page with no project open: the title VintageCoder, the cards 'New project', 'Open project', 'Open example' and 'Open package', the link 'Choose project file (.vcprj)', the section 'Recently opened projects' (still empty), next to it the card TOURS with the quick tour and the filters Everything, Layout, Project, Code, Graphics, Music, Data and Debug, and below it the example projects with filters per system and cards with 'Open' and 'Copy'.](bild:willkommen-seite "The start page appears as long as no project is open.")

The page has:

- the buttons **New project**, **Open project**, **Choose project file (.vcprj) ...**, **Open example** and **Open package**,
- the list **Recently opened projects**. Each row shows the system, the name, the shortened path and when you last opened the project. The star pins a project (pinned ones are at the top), the menu **...** offers **Open**, **Copy ...**, **Show in folder** and **Remove from list**. If the folder of a project is missing, "Folder missing" is shown next to it,
- the **Example projects**: a selection of recommended examples, each with **Open** (creates a copy in your folder and opens it) and **Copy ...** (creates the copy in a place of your choice). **All examples ...** opens a dialog with a search field in which the examples are sorted by target system.

On the right are the detected emulators ("ready" or "not found") and a **Quick reference** with the most important keyboard shortcuts.

> **Tip:** You can safely try out any example, change it and start the build: **Open** always works in a copy of its own, even if the examples in the program folder are write-protected.

## Step by step: Create a new project

1. Choose **File > New project ...** (**Cmd/Ctrl+Alt+N**) or click **New project** on the start page. The dialog **Create new project** opens. You only need four entries.
2. **Target system:** choose the computer you program for.
3. **Language and template:** choose **Assembler** or **BASIC** and a template. If the system has several BASIC dialects, you also choose the **BASIC dialect** here.
4. **Name** (letters, including German umlauts and the sharp s, digits, `_` and `-`) and **Location** (with **Choose ...**). Below you see which files will be created.
5. If you like, open **More settings**: **Video standard**, **Disk**, on the VIC-20 the **memory expansion**, **Emulator**, **README.md** and **Git repository**. Without these entries the defaults named in that line apply. VintageCoder creates the character set of the project by itself (your ROM as a reference, otherwise the own set, see [Character sets](kapitel:zeichensatz)).
6. At the bottom, click **Create and open project**. *Expected:* VintageCoder creates a flat project (all files of the template in the project folder) and opens it in the main section **Code**.

![The dialog Create new project with the four sections target system, language and template, name and location, the collapsed line More settings and the file tree. At the bottom the target and the buttons Cancel and Create and open project.](bild:neues-projekt-dialog "The dialog Create new project.")

## The file tree

The **file tree** is in the sidebar (heading "Project") of the main areas **Code**, **Graphics**, **Music** and **Data**. It shows the folders and files of the project as they are on the disk. For some files, a tag after the name says their type. You show and hide the sidebar with **Cmd/Ctrl+B**. You can also drag a file from the tree onto the editor area: it opens in the matching editor. Dropped on an open disk it is put on the disk, and in the hex view it is shown as bytes.

![The sidebar in the Code area with the project tree: the folders graphics, lib (expanded) and music, below them the files, with jumprun.asm highlighted; the buttons of the sidebar are at the top.](bild:projektbaum "The project tree in the sidebar.")

A click on a file opens it as a tab in the editor, a click on a folder expands or collapses it. With the arrow keys, the **Right arrow** and **Left arrow** keys, **Enter**, **F2** (rename) and **Del** (delete) you can also use the tree without a mouse. If you drag a file or a folder onto another folder in the tree, it is moved there; if you drag it onto the empty area, it goes into the project folder.

At the top of the sidebar are five buttons: **Filter files** (shows a search field that filters the tree by name), **New file**, **New folder**, **Close project** and **Maximize area**.

Which file belongs to the project and which is the start program is not shown in the tree, but in the main area **Project** (see below).

When you open a project, VintageCoder shows the area **Code** with a source file in it: the start program first, otherwise the source file you last opened in the project, otherwise the project's first source file. If the project's session is set to bring back the last open tabs on opening, those apply instead. A project without a source file stays empty.

## Step by step: Create a new file

1. In the sidebar, click **New file**. The folder in which the file is created is the folder you clicked or the folder of the file you clicked last; otherwise the project folder. (You reach the same thing with a right-click on a folder or on the empty area > **New file**, with **File > New file ...** or through the command palette.)
2. The dialog **New file** opens. Under **Type**, choose the type: **Assembler (.asm)**, **BASIC (.bas)**, **Text (.txt)**, **Note (.md)** or **No extension**.
3. Under **Name (path relative to the chosen folder)**, type the name, for example `hilfsroutinen`. Without an extension, VintageCoder adds the extension of the type. With `/` in the name you create subfolders as well.
4. Click **Create**. If the file already exists, the dialog says so.

> **Tip:** **Cmd/Ctrl+N** opens an **untitled tab** instead, in which you can write right away; you give the name when you save (Cmd/Ctrl+S). **Cmd/Ctrl+Shift+T** opens a note. You create graphics files (sprites, character sets, palettes) in their own main areas (**Graphics**).

### Create a folder and a note

Right-click a folder in the tree: **New folder** creates a subfolder, **New file** a file in this folder, **New note** a note (Markdown). A right-click on the empty area offers the same entries in the project folder. In the dialog **New folder** you type the name; with `/` in the name, several folders are created at once, for example `res/bin/fonts`.

## Step by step: Rename and delete

Right-click a file in the file tree. The context menu offers:

- **Open**
- **New file**, **New note**, **New folder**
- **Rename**, **Delete**
- **Add as program** and **Set as start program** (only for source files `.asm`, `.s`, `.bas`, `.tur`, `.sbas` and `.lst`, see "Step by step: Change the start program" below)
- **Copy path** and **Show in folder** (opens the folder in the file manager of your system)

On the empty area, the context menu also offers **Collapse all**, **Reload** (if you created files outside VintageCoder) and **Undo move**.

Source files show in the tree whether they are active: a symbol before the name and a tag on the right, both readable without colour. **★ START** is the start program, **▶ PRG** another program of the project, **↳ INC** a file that a program pulls in with `#include`, and **○ OFF** (dimmed) a file that is neither a program nor included. The tooltip explains the state. VintageCoder works out which files are included from the `#include` lines of the programs (nested ones too); `.incbin`, system libraries and paths from macros do not count. The switch **Active only** below the filter field (magnifier above the tree) hides the files marked **OFF**.

**Rename:**

1. Choose **Rename** (or press **F2**). The dialog shows the old name.
2. Type the new name. If it already exists, the dialog says so.
3. Click **Rename**. VintageCoder updates the project file and adjusts `.include` and `.incbin` paths in the source files. It briefly reports how many paths were changed.

> **Caution:** Renaming and moving work only when all changed files are saved; VintageCoder tells you. Check the `.include` and `.incbin` lines after renaming anyway. **Undo move** takes back the last move in the tree.

**Delete:** **Delete** (or **Del**) asks first and moves the file to the **trash**. On systems without a trash, the dialog warns that the file will be deleted permanently.

## Step by step: Bring files into the project from outside

Do you have a graphic, a character set or a finished source file in another folder? Simply drag the file onto the VintageCoder window.

1. Drag the file(s) from the Finder or Explorer onto the window. If you drop a project file (`.vcprj`) or a project folder, VintageCoder opens that project instead. Files that are already in the project are simply opened. A disk image opens in the Disk editor.
2. If a file is outside the project, VintageCoder asks: **Copy into the project and open?** The files are listed below.
3. Click **Copy and open**. VintageCoder **copies** the files into the project (nothing is overwritten) and opens them; your originals stay where they are. This keeps the project self-contained.

Without an open project, a single file cannot be dropped; open a project first.

How to use a dropped binary file in the assembler is shown by the example in the help page [Editor](hilfe:editor), section "Dragging files into the project": you drop a character set file `font.bin` into the folder `data` and include it in the source code with `.incbin "../data/font.bin"`.

> **Caution:** Paths in `.include` and `.incbin` are always **relative to the source file**. If you move an included file in the tree or rename it, VintageCoder adjusts the paths. If you change files outside VintageCoder, you have to correct the lines yourself, otherwise the paths point to nothing.

## Examples open as a copy

The bundled examples are in the program folder (Linux `/usr/share/vintagecoder/examples`, macOS inside the application bundle, Windows under "Program Files") and are usually write-protected there. That is why **Open** on an example quietly creates a **working copy** in your project folder and opens that: `<project folder>/Beispiele/<system>/<name>`, with the default project folder for example `~/VintageCoder/Beispiele/c64/jumprun` (Windows: `Documents\VintageCoder\Beispiele\c64\jumprun`). This applies to the start page, the dialog **Open example**, **Open project**, dropping onto the window and the command line, and also to examples from extensions. The first time, VintageCoder reports once: "Example copied to your folder: ...".

- If the copy already exists, VintageCoder opens exactly that one. Your changes stay; nothing is overwritten (not even by a new program version).
- **Project > Reset example ...** (also in the command palette) applies only inside such a copy. After a confirmation, VintageCoder saves your copy as `<name>.sicherung-<date>` in the same folder and creates the original again.
- If the folder cannot be created (not writable, full), VintageCoder opens the original and points out the write protection when you build; then **Copy ...** to a place of your choice helps.

## Step by step: Copy a whole project

You need a copy when you want to try a variant without touching the original, or when you want to use a project or an example as the starting point for a new one.

1. Open the project that you want to copy, or choose **Copy ...** for a project or example on the start page. When copying an open project, VintageCoder saves all open files, so that the copy has the current state.
2. Choose **File > Copy project ...** (or, in the main area **Project**, the subarea **Export** > **Copy project ...**).
3. Enter the **Name of the copy**. The suggestion is "`<name>` copy". The name becomes both the folder name and the name of the project file, so characters such as `/ \ : * ? " < > |` are not allowed.
4. Use **Choose ...** to pick the **Location**. The suggestion is the folder where the original is.
5. Decide what is copied too. By default, the build folder `build/` (the build results can be created again) and the folder `.git/` (the version history; the copy starts as a new project) are left behind. With **Also copy build folder (build/)** and **Also copy version history (.git/)** you take them along. The dialog says how many files and how much space it is.
6. Click **Copy**. With the check mark **Open the copy afterwards**, VintageCoder switches to the copy right away.

The copy is an independent project with a name of its own; all other settings stay the same. The original stays unchanged. If the destination is already taken, or would be inside the source folder, VintageCoder copies nothing and tells you why. Symbolic links in the project folder are not copied.

## Text files: character encoding and line endings

VintageCoder saves text files in the project (source files, notes) as **UTF-8 without BOM**; new files get **LF** as the line ending. If you open a file that is built differently, VintageCoder detects this by itself and shows a short note:

- **UTF-8 byte order mark (BOM)**: the mark at the start of the file is no longer written when you save.
- **Read as Windows-1252**: files that are not valid UTF-8 (for example older texts with umlauts, ISO-8859-1 as well) are read as Windows-1252 and saved as UTF-8 when you save.

The file on the disk changes only when you save. Windows line endings (CRLF) are kept; you can switch them yourself (see [The code editor](kapitel:editor)). Binary files and UTF-16 are not opened as text. The assembler and the BASIC translator also build source files with BOM or CRLF without errors.

## The main area Project

Everything that applies to **this** project is in the main area **Project**. You reach it with the button **Project** in the header bar, with **Cmd/Ctrl+Alt+0** or through **View > Areas > Project area**. The button shows the chosen subarea; a click on it opens a menu with the four subareas: **Overview**, **Settings**, **Output** and **Export**. Without an open project, the page asks you to open one first.

![The project overview: a card with project name, system, the buttons 'Build' and 'Run', location, start program and emulator, below it the card 'Last build succeeded' with the table of generated files.](bild:projekt-uebersicht "The project overview with the last build.")

Changes are **checked and saved at once**; there is no Save button for this. If a value is rejected, the page says so.

### Overview

The overview shows the project at a glance and has up to three cards:

| Card | Content |
|---|---|
| Project card | name, system and variant, the buttons **Build** and **Run**, description, location, start program (with ★) and emulator |
| **Last build** | the result of the last build and a table of the generated files with size and time |
| **Notes** | appears only if something is wrong, for example a missing file or a problem of the project file; the buttons in each row lead to **Output** or to **Settings** |

### Settings

The card **Project** has **Name**, **Description** and **Start program** (the program that **F5** runs; "Automatic" means: the first program). The card **System and start** shows the **Target system**; it is set when the project is created and is only displayed here. It also has **Video standard**, **Emulator**, **Run target (F5)** and, for BASIC projects, the **Dialect**. BASIC projects also have the card **BASIC** with **Start** and **Step** of the line numbers, **Build compact**, **Omit REM when building** and **Syntax check when building**.

**Other programs** lists the remaining programs of the project in **build order**. They are built along if the project has a disk (or with `vcc build`). With **+ Add program …** you pick a file from the project, the arrows change the order, and you can take a file out again (the file itself stays). You can also add a file in the file tree: right-click > **Add as program**.

**Each file in the list is a program of its own.** They are not joined into one program. Include the parts of a program with `#include "file"` (path relative to the including file); such parts do not belong in the list.

The card **ROMs in the project** shows ROM files under `roms/<system>/` with role, revision and checksum. **Copy ROM files into the project ...** takes only files recognized as a ROM of the target system and adds `roms/` to `.gitignore`; **Remove** deletes the copy in the project after asking. These ROMs take precedence over the ROM directory at start (see [ROM files](hilfe:roms)).

The **Editors** card has a checkbox for each editor: sprite editor, character set, tile and map editor, screen, palette, tracker, disk, hex and memory. If you only write code, untick them all and you see just the code editor plus Project, Debug, Settings and Help, which always stay visible. An editor you untick is missing from the navigation, the command palette, the keyboard shortcuts and the help topics. If you open a file of its type (for example a `.vcsprite`), it appears as text in the code editor and a message gives the reason. If you turn off the area you are working in, VintageCoder switches to Code. The choice applies per project and is stored in the project file (field `editors_off`); the files themselves stay unchanged, and projects without this field show all editors as before.

**Advanced** is collapsed. It contains the handling of illegal opcodes, **Restore session** (the tabs that were open last) and **Use project picture (projektbild.png)** for the start page. If an older project has several target systems, you also manage them here; new projects have one target system, and no further ones can be added.

### Rename the project

Change the name in the field **Name** and confirm. VintageCoder asks and then renames the **folder and the project file** as well. Allowed are letters (including German umlauts and the sharp s), digits, `-` and `_`, at most 48 characters. An existing folder or file is never overwritten. VintageCoder saves the open files first; during a build or a debug session it is not possible. Old build results keep their names.

### Output

The page **Output** shows what building produces and defines what goes onto the disks. More about building itself is in the chapter [Build and run](kapitel:bauen-starten).

The card **Generated files** lists programs, disk images and the text files that the build writes for you to look up, with **Type**, **File**, **Size** and **Time**: listing, symbols (also the address file for VICE), memory map, labels, variables and source text. **Open** shows a text file **read-only** in the code editor, where you can search and copy. The next build rewrites the file, and an open tab then shows the new content. The folder icon (**Show in folder**) opens the folder in the file manager; it is there for every text file, for the first program and for every disk image.

The card **Disks** defines which disk images are created when building and what is on them. Setting up, the content list, several disks and the disk editor are described in the chapter [Disks](kapitel:disketten).

If the project has a Turbo BASIC XL disk (Atari), the page also has the card **Turbo BASIC XL** with the buttons **Provide ...**, **Check**, **Shrink ...** and **Open in the Disk editor**. How to open and edit images is described in the chapter [Disks](kapitel:disketten).

### Export

Here you save the project as a package (**Save as package ...**), open a package (**Open package ...**) or copy the project (**Copy project ...**, procedure see above). What goes along and how you check a package is described in the chapter [Passing on a project](kapitel:weitergeben). The export of graphics, character sets and music is in the respective editor (button **Export ...**).

### Step by step: Change the start program

1. Open the main area **Project** and choose **Settings**.
2. Choose the file from the list in the field **Start program**. *Expected:* F5 now runs this file.

If the file is missing from the list, it is not yet a program of the project (a newly created file is not). Right-click it in the file tree and choose **Add as program**; it then appears in the list and under **Other programs**. **Set as start program** adds it and makes it the start program in one step. For a file that already is a program, the menu offers only **Set as start program**; for the start program itself it shows **Is the start program**, greyed out. Both commands are also in the command palette (**Cmd/Ctrl+K**). Include files (`.inc`) and notes do not offer the entry.

## Common problems

- **The file does not appear in the file tree.** If you created it outside VintageCoder, right-click the empty area > **Reload**.
- **My new file is missing in the field "Start program".** It is not yet a program of the project. Add it in the file tree: right-click > **Add as program**. A note below the field says so as long as the project has source files that are not yet programs.
- **F5 runs the wrong file.** The start program is in the main area **Project**, subarea **Settings** (field **Start program**).
- **After renaming, the assembler does not find a file any more.** Check the `.include` and `.incbin` lines; if files changed outside VintageCoder, you have to correct them by hand.
- **The overview reports "Missing file".** The project file points to a file that is no longer on the disk. Create it again, or take it out in the settings or from the disk.
- **Renaming or moving does not work.** Save all changed files first (**Cmd/Ctrl+Alt+S**).

## What next?

Now you know where everything is. The next chapter is about how you edit text comfortably in the [code editor](kapitel:editor). After that you learn about [assembler](kapitel:assembler) and [BASIC](kapitel:basic).
