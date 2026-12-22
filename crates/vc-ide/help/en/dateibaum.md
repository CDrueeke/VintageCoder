# File Tree: Tags and Colors

Every file in the tree has a **tag** of three to four letters after the name. It shows the group of the file and is always there as text, never only as a color.

| Tag | Group |
|---|---|
| ASM | Assembler source |
| BAS | BASIC source |
| TRK, PLAY | Music (tracker, PLAY song) |
| SPR, CHR | Sprites, character sets |
| SCR, MAP, PAL | Screens, tile sets, palettes |
| NOT | Notes (Markdown) |
| (no tag), TXT, BIN | Other files, text, binary data |

**Source files** (assembler and BASIC, include files too) show their state in the project instead of this tag, with a symbol before the name and a tag on the right:

| Tag | Meaning |
|---|---|
| ★ START | start program: is built and started with F5 |
| ▶ PRG | program of the project: is built along |
| ↳ INC | included: not a program, a program pulls the file in with `#include` |
| ○ OFF | not active: not a program and not included anywhere (name dimmed). Right-click ▸ **Add as program** |

VintageCoder works out "included" from the `#include` lines of the programs (nested ones too); system libraries in `<…>`, `.incbin` and paths from macros do not count. The switch **Active only** below the filter field hides the files marked OFF.

More signs in the tree:

- **Disk (user):** The Turbo BASIC XL disk that belongs to you has this tag. The note for it: do not commit it, not everyone may pass it on.
- **Folders** have an arrow to open and close them; VintageCoder remembers the open folders for each project.
- The **chosen file** is highlighted. A dot on the tab in the document area shows unsaved changes.

## Controls
- **Click** opens a file; a disk image (`.d64`, `.d71`, `.d81`, `.atr`) opens in the disk editor.
- **Arrow keys** change the row, Right and Left open and close folders, Enter opens. **F2** renames, **Delete** deletes (to the trash).
- **Right click** (or the menu key) opens the context menu: Open, New file, New note, New folder, Rename, Delete, Insert as include, Add as program (makes a source file a program of the project), Set as start program, Copy path, Show in folder; on a free area also Collapse all, Reload and Undo move.
- **Dragging** moves a file or a folder into another folder; the paths in the source files are adjusted.
- The buttons above the tree: Filter files, New file, New folder, Close project.

## Project structure
In the Project area, on the page **Project structure** (Cmd/Ctrl+Alt+G) you see which programs include which files: as an expandable list or as a graph with arrows. A click selects a file, double-click or Enter opens it. **Enlarge** gives the structure the whole area; Esc goes back. In the graph, zoom with Plus and Minus or the mouse wheel, move with the arrow keys or by dragging, 0 fits it. In the tree's context menu, **Show in project structure** shows the file there.

Besides the tree's tags there are **◆ MED** (a medium such as a sprite or screen), **✕ MISSING** (the file does not exist) and **↻ CYCLE** (the files include each other).

Limits: only include statements in the source with a path in quotation marks are found. Not found: `.incbin`, system libraries in angle brackets, and paths from macros and conditions.
