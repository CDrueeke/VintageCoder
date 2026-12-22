# Start page, setup assistant and new project

## Start page
If no project is open, VintageCoder shows the **start page** (main area **Home**). With the command **Start page** (menu **File**, also in the command palette) you bring it back at any time; this closes the project (if there are unsaved changes, VintageCoder asks first).

![The start page with no project open: the title VintageCoder, the cards 'New project', 'Open project', 'Open example' and 'Open package', the link 'Choose project file (.vcprj)', the section 'Recently opened projects' (still empty), next to it the card TOURS with the quick tour and the filters Everything, Layout, Project, Code, Graphics, Music, Data and Debug, and below it the example projects with filters per system and cards with 'Open' and 'Copy'.](bild:willkommen-seite "The start page appears as long as no project is open.")

At the top are the logo, the name and the version number. Below them follow:
- the cards **New project**, **Open project** (Cmd/Ctrl+Shift+O), **Open example** and **Open package**, and the link **Choose project file (.vcprj) ...**,
- the list **Recently opened projects** (pinned ones first; the start page shows at most five, **More ...** opens the rest). A click opens the project, the star pins it to the top, the menu **...** offers **Open**, **Copy ...**, **Show in folder** and **Remove from list**. If the folder is missing, it says "Folder missing",
- the **Example projects**: a selection of recommended examples from the folder `examples/`, with a filter for each system and, for each example, **Open** and **Copy ...**. **All examples ...** opens a dialog with a search field.

At the bottom are two boxes. The box **Toolchain and hardware** shows the **emulators that were found** ("ready" or "not found"); the quick reference next to it names the most important keyboard shortcuts. As long as you have not set up VintageCoder yet, or the setup is incomplete, the window **Welcome to VintageCoder** (a popup above the interface) appears at start-up, with the buttons **Start setup**, **Later** (also Esc; closes the window only until the next start) and **Do not ask again** (turns the window off for good). The window appears at every start until the setup has been completed once up to applying the settings (quick setup, "Set everything yourself" or one part); cancelling or closing it earlier does not count. If VintageCoder has found new emulators since the last setup, the card **New finds** appears with **Set up emulators**, **Remember as known** and **Do not show again**.

## Setup assistant
The setup assistant sets up target systems, emulators, ROMs, hardware and appearance. It never opens uninvited: the welcome window appears at start-up until the setup has been completed once up to applying the settings, or until you have chosen **Do not ask again** (turn it back on under **Settings > General > Setup > Ask about the setup at startup**, also in the first step of the assistant). The environment variable `VC_NO_WIZARD=1` suppresses the welcome window and the hint in the status bar (for tests). The assistant can be repeated at any time: with **Start setup** in the welcome window, in the menu **Help > Setup assistant ...**, in **Settings > General > Setup** or through the command palette (Cmd/Ctrl+K, the words "Setup assistant").

![First step, 1. Welcome, of the setup wizard: on the left the step list, on the right the language choice Automatic, Deutsch, English and the choice between 'Quick setup (7 steps)' (selected) and 'Set everything myself (12 steps)'.](bild:assistent-weg-waehlen "The welcome step: pick the language and choose between 'Quick setup' and 'Set everything myself'.")

It follows three rules:
- **It installs nothing and downloads nothing.** It only shows what was found on your computer. In the step **Emulators** it shows the same page as the settings; an emulator is downloaded portably only after you click **Download now**.
- **It works on a draft.** Nothing is written until **Apply** in the **Summary**, and a backup of the settings is made first. Only the **Design** (color scheme, zoom, font) takes effect at once; **Cancel** restores the old state.
- **You can stop at any time.** **Cancel** ends the assistant without any change. **Continue later** does the same and remembers the step; the start page then reminds you of the open setup.

On the left is the list of **steps**, at the bottom **Cancel**, **Continue later**, **Back** and **Next**. The first step, **Welcome**, has the **Language** (*Automatic*, *Deutsch*, *English*) and two ways:
- **Quick setup (7 steps):** Welcome, Design, Target systems, Toolchain, Projects, Summary, Done. Emulators, ROMs and hardware are found automatically and refined later in the settings.
- **Set everything myself (12 steps):** in addition **Emulators**, **ROMs**, **Real hardware**, **Start target F5** and **Editor**.

The partial assistants set up only one part: **Setup assistant: ROMs only ...**, **emulators only ...**, **real hardware only ...** and **design and editor only ...** (menu **Help**, command palette, **Settings > General > Setup**). **Setup assistant: Look for new items ...** opens the ROM part.

The steps:
- **Design:** color scheme (*System*, *Dark*, *Light*), zoom and editor font.
- **Target systems:** Which systems do you want to program for? Systems you untick disappear from the interface; their entries are kept.
- **Toolchain:** names the built-in assembler and shows the page of the emulators.
- **Emulators, Real hardware, Start target F5:** the same cards as under **Settings > Targets and hardware** (see [Settings](help:settings)). Machines are optional, connections are tested only on a click.
- **ROMs:** the same page as **Settings > ROMs**, see [ROM files](help:roms).
- **Editor:** font, word wrap, format line when leaving it.
- **Projects:** the **Project folder** and, if examples are available, the switch **Copy example projects of the chosen systems** with the list of examples (each can be unticked). Existing files stay untouched.
- **Summary:** every change with a check mark, area, kind (+ new, ~ changed, - removed) and the old and new value; an unticked check mark means "do not apply". **Apply** writes. After that, the step shows the place of the backup, the number of copied examples and the button **Undo**. If there is nothing to change, it says so there.
- **Done:** says that the setup is complete. Under **First project**, **Create a new project ...** opens the dialog **Create new project** right away, and **Open example: ...** opens a copied example. **Close** ends the assistant.

The assistant builds and starts nothing by itself. Not part of the configuration are: keyboard shortcuts (they are fixed) and storing passwords in the keychain (still missing). Backing up and resetting the settings is under **Settings > Backup**, see [Back up and reset the configuration](help:config).

## New project
**File > New project ...** (Cmd/Ctrl+Alt+N), the button on the start page or `vcc new` creates a project: the project file `.vcprj`, source files from a template (with one target system the main file lies flat in the project folder, as in the examples; with several target systems on the command line under `src/<system>/`). The dialog **Create new project** asks for four entries and always creates a flat project:

1. **Target system:** C64, C128, Plus/4 / C16, VIC-20, Atari 800 XL/XE or MEGA65.
2. **Language and template:** **Assembler** or **BASIC**, then the template and, where there are several, the **BASIC dialect**. If there is no template for the combination, it says so. BASIC is written in the dialect of the target system, without line numbers and with labels (`@name`); building produces the native program.
3. **Name:** letters (including German umlauts and the sharp s), digits, `_` and `-`, no spaces, at most 48 characters.
4. **Location:** with **Choose ...**. Below you see which files will be created.

**More settings** is collapsed: **Video standard** PAL or NTSC (not on the MEGA65), on the VIC-20 and the Plus/4 / C16 the **memory expansion** (Plus/4 / C16: 16, 32 or 64 KB, 64 KB preselected), **Emulator** (without an entry the one from the settings applies), **Disk** (none or a format that fits the system: C64 D64, C128 D64, D71 or D81, Atari ATR, MEGA65 D81), **README.md** and **Git repository** (with `.gitignore` for `build/`). The dialog creates the character set of the project without asking: your ROM has priority, otherwise the own set VC Standard as a copy (another choice only on the command line with `vcc new ... --charset auto|own|none`).

![The dialog Create new project with the four sections target system, language and template, name and location, the collapsed line More settings and the file tree. At the bottom the target and the buttons Cancel and Create and open project.](bild:neues-projekt-dialog "The dialog Create new project.")

**Create and open project** creates everything and opens the project in the area **Code**. If the button is gray, the column gives the reason (for example a forbidden character in the name). See also the manual chapter [Your first project](kapitel:erstes-projekt).

## Project structure
The dialog creates no additional folders. On the command line you choose a structure with `vcc new ... --structure <id>` (`vcc new --list` names the structures: *Simple*, *Standard*, *Large, modular*, *Library*, *Game with levels*, *Multiple systems*). The structure creates the folders and records in the section `layout` of the project file where dropped files go per category. Existing projects with several targets still open. With a Git repository, new empty folders get a `.gitkeep`. The supplied templates are in `data/templates/structures.json`, your own in `structures.json` in the configuration folder.

## Command line and templates
- Systems: `c64`, `c128`, `plus4`, `vic20`, `atari8`, `mega65` (also several, comma-separated).
- Templates: `asm-hello`, `basic-hello`, `empty`. `asm-hello` is also available as a **cartridge** variant (`--variant cartridge`; C64, Atari, VIC-20): the same project file, the start source contains `.cartridge`, the address of the cartridge area and the identifier of the system. `--template cartridge` is kept as a short form.
- Folder: relative to the open folder; `.` only if there is no project there yet.
- Graphics and sound: the editors offer only profiles of the target systems of the project; sprites, character sets and songs of other systems cannot be opened or created.

        vcc new mygame --target c64,mega65 --template asm-hello
        vcc new mymodule --target c64 --template asm-hello --variant cartridge
        vcc new --list

Your own templates: a folder and an entry in `data/templates/index.json` (`{system}` in the path, `{{name}}` in the text). A template can have variants under `variants` with their own systems, files and sources; they replace the files of the template.

Constants for the assembler are in the target of the project file (like `vcc asm -D NAME=number`), for example `"defines": { "DEBUG": 1 }` for `.if DEBUG`; `true` and `false` count as 1 and 0. They apply when building and in the live errors of the editor.

Assembler warnings can be turned off per target: `"assembler": { "no_warn": ["W218", "W219"] }` (like `vcc asm --no-warn W218,W219`; also `vcc build --no-warn …`). The codes are listed in the help "Messages"; errors can never be turned off, an unknown code gives the warning W220. The entry applies when building and in the live messages of the editor (problems panel).

In the same way, warning **W222** for deprecated directive names can be turned on per target: `"assembler": { "warn_deprecated": true }` (like `vcc asm --warn-deprecated` and `vcc build --warn-deprecated`). Without the entry, building reports nothing about them.

With `--structure <id>` (`vcc new --list` lists the structures), `vcc new` creates the same folders and the `layout`, for example `vcc new game --target c64 --structure large`.
