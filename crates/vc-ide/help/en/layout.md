# Customize the layout

The window has a **fixed frame**: header bar with the main areas, below it the work area and the status bar. In the area **Code**, the sidebar, the tray below the editor and the machine panel are added. You drag the sizes, collapse areas, make one area large or hide everything except the work area.

![The main window in the area 'Code'. At the top is the header with the project name and the main areas from 'Home' to 'Debug'. On the left is the sidebar 'PROJECT' with the file tree, in the middle the editor with jumprun.asm, below it the tray with the tab 'Output', on the right the panel 'Machine', and at the bottom the status bar.](bild:ui-gesamt "The main window at a glance: header, sidebar, editor, tray, machine panel and status bar.")

| Zone | Content | Show/hide |
|---|---|---|
| Header bar | Button for the sidebar, project name, the main areas (Home, Project, Code, Graphics, Data, and Music and Debug where available; Project, Graphics and Data have a menu of their subareas), Build, Run, Stop, run target, language, color scheme, command palette | always visible |
| Sidebar "Project" | Files (project tree) | Cmd/Ctrl+B |
| Document area | the file or the editor of the chosen area; in the area Code all files as tabs | always visible |
| Tray below the editor | Problems, Output, Tests, Search, Outline | Cmd/Ctrl+J |
| Panel "Machine" | run target, state and result of the last build | Cmd/Ctrl+Alt+B |
| Status bar | project, language of the file, line ending, problems, line and column, result of the build; on the right the note "All commands" | always visible |

The sidebar exists in **Code**, **Graphics**, **Music** and **Data**, the tray and the machine panel only in the area **Code**. A click in the file tree opens the file in the matching editor. You can also drag it onto the editor area; dropped on an open disk it is put on the disk, and in the hex view it is shown as bytes. If the sidebar is closed, a narrow strip stays with the buttons for files and search.

With **View ▸ Areas ▸ Project area** (Cmd/Ctrl+Alt+0) you jump to the main area Project.

## Zen mode
**Cmd/Ctrl+Alt+Z** hides the sidebar, the tray, the machine panel and the status bar. The header bar and the work area stay. The same command brings everything back.

## Make areas large
Every area has a button **Maximize area** at the top. Maximizing collapses the other areas; **Restore area** or a double click on the header of the tray brings the layout back. **Cmd/Ctrl+Shift+Enter** toggles the area that has the focus. Every area also has its own command in **View ▸ Areas** and in the command palette.

## Change sizes
You can drag the dividers between the areas or move them with the arrow keys (Shift for large steps, Home and End for the smallest and largest size). A double click restores the default.

## Narrow windows
If the work area becomes very narrow, the sidebar and the panel float over the document. The editors then show fewer things side by side and arrange their cards one below the other.

The header adapts too: if space runs out (small window, large zoom), language, colour scheme and search move into the **More** menu (⋯). At very large zoom the main areas become **one** button; its menu shows all areas and below them the subpages of the current one.

**View ▸ Areas ▸ Reset layout** (Mac menu; otherwise the command palette) restores the default sizes. VintageCoder remembers sizes and visibility by itself; a maximized area is not remembered.

## Guided tour
The tour shows you the interface step by step. Start it from the **Tours** box on the Start page or in Help, from the **Help** menu or from the command palette.

| Tour | Content |
|---|---|
| **Quick tour** | 7 steps through the window |
| Areas (**Layout**, **Project**, **Code**, **Graphics**, **Music**, **Data**, **Debug**) | a few steps about one area each |
| **Everything** | all areas one after another; **Skip chapter** goes to the next one |
| **New in …** | only what has been added since the version you saw last; shown in the box only if there is something |

**Guided tour: tour of this view** starts the tour for the area you are in. The tour runs in its own practice project: saving, export, emulator and debugger are locked there, Build works. That is why the **Debug** area shows fixed example values. The card blocks nothing; **Later** (or Esc in the card) remembers the step, **Close** ends the tour. Afterwards everything is as before.
