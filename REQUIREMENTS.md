# Sudoku for reMarkable Paper Pro — Requirements

This document is written in ASD-STE100 Simplified Technical English (STE).

This document tells what the app does. It gives the screens, all the states, all the inputs and the
results of the inputs, and the data that the app keeps.

The images in [`images/pro/`](images/pro/) show each state exactly on the Paper Pro. The script
[`scripts/build.sh`](scripts/build.sh) makes the images, but not the icon sheet `icons.png`: the
snapshot tool makes it with the drawing code of the app. The file
[`images/INDEX.md`](images/INDEX.md) gives a list of the images.

If a behavior is not known yet, it is in [Open questions](#16-open-questions). The body of this
document does not include unknown behavior.

## Contents

1. [Device and display](#1-device-and-display)
2. [Screens](#2-screens)
3. [The game screen](#3-the-game-screen)
4. [Cells](#4-cells)
5. [Pen and touch input](#5-pen-and-touch-input)
6. [Helpers: pencil mark hiding, highlights, clashes, completed groups](#6-helpers-pencil-mark-hiding-highlights-clashes-completed-groups)
7. [Undo and redo](#7-undo-and-redo)
8. [Puzzle states and the clock](#8-puzzle-states-and-the-clock)
9. [The menu](#9-the-menu)
10. [Cell colors panel](#10-cell-colors-panel)
11. [New game panel and difficulty](#11-new-game-panel-and-difficulty)
12. [Manual (Help)](#12-manual-help)
13. [Statistics](#13-statistics)
14. [Data that the app keeps](#14-data-that-the-app-keeps)
15. [Visual specification](#15-visual-specification)
16. [Open questions](#16-open-questions)
17. [Image reference](#17-image-reference)

---

## 1. Device and display

- The target devices are the **reMarkable Paper Pro** and the **reMarkable Paper Pro Move**. The Paper
  Pro has a color e-ink display of 1620×2160 px (portrait) at 229 DPI and a 64-bit ARM processor. All
  pixel values in this document are the values of the Paper Pro, if the text does not tell about the
  Move. [§1.1](#11-paper-pro-move) gives the values of the Move.
- Build the executables in the Linux Dockerfile of the project. Refer to `AGENTS.md`.
- The app operates in portrait and in landscape (2160×1620). When the tablet turns, AppLoad tells the
  app the rotation, and the app shows its landscape layout. Refer to [§3.3](#33-landscape).
- [`images/pro/template.png`](images/pro/template.png) is the blank 1620×2160 frame for all screens.
- The display can show color. All states must be clear if the e-ink display dithers the colors.
- The UI font is **reMarkable Sans**, the font of the device. The app loads the font from the tablet
  when the app starts (`/usr/share/remarkable/webui/reMarkableSans.woff2`). The app does not include a
  copy of the font.

### 1.1 Paper Pro Move

The reMarkable Paper Pro Move has a color e-ink display of 954×1696 px (portrait) at 264 DPI (owner
decisions 2026-11-10). The owner has no Move: the design images of the Move
([`images/move/`](images/move/)) and the tests on the computer are the only reference.

- **Device.** The app reads the code name of the device tree (`/sys/devices/soc0/machine`) when it
  starts: `Chiappa` is the Move, all other names are the Paper Pro. On the Move the app asks qtfb for
  the framebuffer type 4 (RGB888, 954×1696); on the Paper Pro, type 1 (1620×2160).
- **Board.** Cells of 78 px in the two orientations, with the lines of the Paper Pro (7 px and 3 px,
  each on its own pixels): a board of 748 px at the center of the screen. Thus the board keeps its
  physical position when the tablet turns, and in portrait it is 7 px from the toolbar. The contents of a
  cell have the sizes of the Paper Pro multiplied by 78 / 147 and rounded to full pixels: numbers of
  55 px with the baseline at 59 px, pencil marks of 16 px at 13, 39 and 65 px, the x of a refused tap
  from −5 to +5 px. The difficulty meter is 50 px below the board, as on the Paper Pro.
- **Toolbar.** Slots of 96 px in portrait. In landscape (954 px high) each slot is 95 px high (the
  toolbar column stays 96 px wide; top slot K starts at y 95 × K, and the bottom slots start at
  y 669, 764 and 859), so that the
  two groups of the toolbar (7 top buttons and 3 bottom buttons) do not overlap (owner decision
  2026-11-24; before the Hint button: 96 px in the two orientations). The other layouts do not change.
  The icons have the size and the line width of the Paper Pro, at the center of the slot. The count of
  the Hint button has the same distance to the lightbulb as on the Paper Pro ([§9.5](#95-hint-panel)). The open
  toolbar has no background. It does not cover the board.
- **Panels.** The panels have the widths of the Paper Pro, and they touch the toolbar. Each panel starts
  at the top of the slot of its button. A panel that does not fit on the screen below its button starts
  at the top of slot 1 (owner decision 2026-11-24). A panel can cover the board and the difficulty meter. The rows of
  the Settings panel and the row "Save checkpoint" are 112 px high, as on the Paper Pro. The rows of the
  New game panel are 96 px high in all layouts. In portrait they line up with the toolbar slots. In
  landscape the toolbar slots are 95 px, thus the rows do not line up with the slots there; the panel
  still touches the toolbar, and its bottom is the bottom of the screen, as before (the owner did not
  decide this yet, refer to `DECISIONS.md`, 2026-11-24).
  - In landscape (954 px high), the Cell colors panel has three columns of two rows (1200×720 px, from
    the slot of its button, slot 2, y 190): Starting and Clashing numbers, Highlighted numbers and
    Completed groups, Micro-cell lines. In portrait it has the two columns of three rows of the Paper Pro,
    from slot 2 (y 192).
  - In landscape, the Checkpoints panel starts at the top of slot 1 (y 95), because the panel with
    4 rows does not fit below slot 6. In portrait it starts at slot 6 (y 576).
  - In landscape, the Settings panel with the update row ([§9.2](#92-updates)) does not fit below
    slot 3, thus it starts at the top of slot 1 (y 95). In portrait it starts at slot 3 (y 288; owner
    decision 2026-11-24).
  - The Hint panel ([§9.5](#95-hint-panel)) starts at the top of slot 1 (portrait y 96, landscape y 95). In
    landscape it is at x 1208–1599 for a left-handed player, and it covers approximately 7 px of the width of the cells of rows 1 to 3 of one edge column of the board:
    the board starts at y 103, the cells of row 3 start at y 272, and the panel ends at y 292 (198 px)
    or y 330 (236 px)
    (owner decision 2026-11-24).
- **Result card** (compact card, [§8.3](#83-complete)). Portrait: 714×370 px (x 120–834, 49 px
  below the board, 24 px from the toolbar). From the top: "Completed in" (Regular 30), the time (Medium
  72), the slider of the mode, the comparison line (Regular 25), a `gray70` line 250 px below the top,
  then the three level buttons in one row (206×80 px, 18 px below the line, 32 px from the sides, 16 px
  between them). Each button has its label (Medium 28) above a small meter (step 22 px). When the game
  has 1 or more hints, "N hints used" (Regular 30, `gray25`; [§8.3](#83-complete)) is on the line of
  "Completed in" (baseline y 1321), right-aligned, with its right edge at x 794 (owner decision
  2026-11-24). Landscape: a
  column of 300×748 px (the height of the board), 120 px from the screen edge at the side opposite the
  toolbar (x 120–420 for a left-handed player, x 1276–1576 for a right-handed player), with the contents
  of the landscape card of the Paper Pro in less space: "Completed in" (Regular 30) 50 px below the top,
  the time (Medium 64) at 128 px, the meter (step 36 px) at 176 px, the comparison labels (Regular 25)
  at 232 and 312 px with their values (Medium 36) 40 px below them, a `gray70` line 380 px below the
  top, then three buttons of 88 px with a pitch of 100 px, the first 20 px below the line (label
  Medium 30, meter step 30 px). There is no "New game" heading, as in portrait. When the game has 1 or
  more hints, "N hints used" (Regular 30, `gray25`) is below the level buttons, with its baseline at
  y 829, and it starts at x 148 for a left-handed player or x 1304 for a right-handed player (owner
  decision 2026-11-24).
- **Pages.** The manual, the statistics and the Licenses screens use a scale of 0.679487 (954 / 1404):
  a page is 1404 units wide, as on the Paper Pro, and taller (2496 units in portrait). The contents keep
  their positions in units, and the page number stays at the bottom edge. In portrait, the extra
  624 units contain more rows (owner decision 2026-11-10): the list of completed games shows 18 games,
  the Licenses list 20 rows and the license text 57 lines on each page. The rows of the "By difficulty"
  table are 186 units high (97 + 624 / 7, rounded down). In landscape the page is 1404 units high, as on
  the Paper Pro, thus nothing changes. The manual pages are images of the Move (`images/move/manual-*.png`). In them, a crop of a
  screen of the Move has the same size in units as the crop of the Paper Pro.

## 2. Screens

The app has six screens. The game screen also has a menu with five panels. Refer to
[§9](#9-the-menu).

```mermaid
stateDiagram-v2
    direction LR
    [*] --> Game: start the app (menu open)
    state "Game" as Game
    state "Manual (9 pages)" as Manual
    state "Statistics summary" as Statistics
    state "Completed games list" as Games

    Game --> Manual: Help (menu)
    Manual --> Game: < Back (menu open)
    Game --> Statistics: Statistics (menu)
    Statistics --> Game: < Back (menu open)
    Statistics --> Games: All completed games
    Games --> Statistics: < Back
    state "Licenses list" as Licenses
    state "License text" as LicenseText
    Game --> Licenses: Third-party licenses (Settings panel)
    Licenses --> Game: < Back (menu open)
    Licenses --> LicenseText: tap a row
    LicenseText --> Licenses: < Back (same page)
    Game --> [*]: close button (menu open)
```

| Screen | Images |
|---|---|
| Game | [`screen.png`](images/pro/screen.png), [`screen-in-progress.png`](images/pro/screen-in-progress.png), [`screen-completed-group.png`](images/pro/screen-completed-group.png), [`screen-completed.png`](images/pro/screen-completed.png) and the menu images in §9 |
| Manual | [`manual-how-to-play.png`](images/pro/manual-how-to-play.png) to [`manual-finished.png`](images/pro/manual-finished.png) (§12) |
| Statistics summary | [`analytics.png`](images/pro/analytics.png), [`analytics-delete-all.png`](images/pro/analytics-delete-all.png) |
| Completed games list | [`analytics-games.png`](images/pro/analytics-games.png), [`analytics-delete.png`](images/pro/analytics-delete.png) |
| Licenses list, License text | [`licenses.png`](images/pro/licenses.png), [`licenses-text.png`](images/pro/licenses-text.png) (§9.4) |

## 3. The game screen

Image: [`images/pro/screen.png`](images/pro/screen.png) (empty board, menu closed). The app opens with the menu
open ([§9](#9-the-menu)): refer to [`screen-toolbar.png`](images/pro/screen-toolbar.png).

### 3.1 Layout

| Item | Position and size | Notes |
|---|---|---|
| Board | 9×9 cells of **147 px** and the lines between them: 1369 px, x 125–1494, y 395–1764 (at the center of the screen) | Lines of 7 px are around the board and between the 3×3 boxes. Lines of 3 px are between the cells of a box. Each line has its own pixels between the cells: no line covers a pixel of a cell, thus the pencil marks are at the center of their micro-cells also next to the border (owner request 2026-11-11). Cell (0, 0) starts at (132, 402). |
| Micro-cells | Each cell has a very faint 3×3 grid of **49 px** micro-cells (2 px lines, default `gray90`; the player can select a different gray or no lines, §10). Each line is a dotted pattern of `gray15` and white pixels with the darkness of the selected gray ([§4.1](#41-types-of-cell); owner approval 2026-11-08) | Each micro-cell is for one digit. The positions are the same as a keypad: 1 2 3 / 4 5 6 / 7 8 9. |
| Difficulty meter | Below the board, at the center, 50 px from the board | The player cannot change it. It shows "Easy", seven stops and "Hard". The large knob shows the mode of the current puzzle. When the puzzle is complete, the **result card** replaces the meter ([§8.3](#83-complete); owner approval 2026-11-07). |
| Result card | Only on a complete puzzle: x 125–1494, y 1813–2133 (49 px below the board, 320 px high). The same for a left-handed and a right-handed player | The time, the comparison with the earlier results and the level buttons Easier, Same and Harder ([§8.3](#83-complete)). |
| Menu button | Top right, circle of 38 px, center at (1563.5, 55.5) | Closed icon: dot at the bottom left. Open icon: dot at the top left. Each icon is a ring (radius 18 px, line of 3 px) and a dot (radius 4.5 px), 5.5 px left of the center and 5.5 px below it (closed) or above it (open). |
| Close button | Top left, circle of 38 px with ×, center at (55.5, 55.5) | The close button shows **only when the menu is open**. The device does the same. |

The open menu starts at x 1508. The board ends at x 1494. Thus the open menu does not cover the board
(gap of 14 px).

The positions above are for a **left-handed** player. The app reads the handedness of the device
(`RightHanded` in `[General]` of `/home/root/.config/remarkable/xochitl.conf`) when it starts. For a
**right-handed** player (`RightHanded=true`, or no value), the menu is at the other side:

- The toolbar is at the left edge (x 0–112). The menu button is at the top left, center (55.5, 55.5).
  Its icon is a mirror image (the dot is at the right).
- The close button is at the top right, center (1563.5, 55.5).
- The panels touch the toolbar at its right side (for example, Cell colors at x 112–911 and
  Checkpoints at x 112–711).
- The other icons and the contents of the panels do not change.

The board, the meter, the result card, the manual and the statistics do not change.

Image: [`images/pro/color-menu-right-handed.png`](images/pro/color-menu-right-handed.png) (the Cell colors
panel of `color-menu.png` for a right-handed player).

[`images/pro/box.png`](images/pro/box.png) shows one 3×3 box. [`images/pro/cell.png`](images/pro/cell.png) shows one
cell with its micro-cells. Both images use the scale of the board and have 20 px of space around them.

### 3.2 Game screen states

The game screen has three independent parts:

- The **puzzle state** (§8).
- The **menu state** (§9).
- A **temporary overlay** on the board: a highlight, a "?" or an x in a micro-cell
  ([§6.1](#61-automatic-pencil-mark-hiding)).

Overlays occur only when the puzzle is in progress. A completed puzzle does not show overlays.
The board has **one highlight state** with three values: none, **Number** (all numbers of one digit)
and **Reveal** (the cells of the numbers that hints revealed, at least one cell). A digit highlight
and revealed numbers never show together (owner approval 2026-12-01). The rules of this section for
"a highlight" are about a digit highlight; [§6.2](#62-highlights) and [§9.5](#95-hint-panel) give the
rules of each value. The clash color of a revealed incorrect number ([§9.5](#95-hint-panel)) is a
separate state (owner approval 2026-11-24). It is not in the diagram below.
A highlight can show while the menu or a panel is open. Only the items in [§6.2](#62-highlights) remove
a highlight. A highlight stays through a pencil mark, an x, a "?", a number from ink and a stroke on a
filled cell (owner approval 2026-11-17). A finger or a hand on the screen does not remove it (owner approval 2026-11-07). A "?" or an x can
show with a highlight in any cell (owner approval 2026-11-17). Example: a pen tap on a number while ink waits in a different cell reads
the ink at the press and makes the highlight at the lift (approved prototype 2026-11-07).

The "?" and the x can show at the same time in different cells, each with its own time. Example: a
scribble waits in cell A, and the player does a refused tap in cell B. The app reads the ink first,
thus the "?" shows in A, and the x shows in B (owner decision 2026-11-04).

These rules for the x are true at all times (they follow from the owner approval 2026-11-04):

- At most one x shows.
- An x implies all of these: the game screen shows, no panel is open, the game is not complete, the
  update dialog (§9.2) does not show, its cell is empty, "Hide pencil marks automatically" is on, a
  peer has its digit and no ink waits. A highlight can show (owner approval 2026-11-17). The x is never on the same cell as a "?".
- These remove the x: the end of its time, a press of the pen or of a finger (§5.1; not a touch that
  starts less than 150 ms after a pen lift, owner approval 2026-11-07), the release of a control that does an action (§9), completion, a change of screen, a new game and the update
  dialog (§9.2). The release of a control removes only the x, not a "?" in a different cell.

```mermaid
stateDiagram-v2
    direction TB
    state BoardOverlay {
        [*] --> Plain
        state "No overlay" as Plain
        state "Number highlighted" as Highlighted
        state "? shown" as Question
        state "x shown" as Refused
        state "? and x shown (different cells)" as Both
        state "? and highlight shown" as QuestionHighlight
        state "x and highlight shown" as RefusedHighlight
        Plain --> Highlighted: pen tap on a number, at the pen lift
        Highlighted --> Highlighted: pen tap on a different number, at the pen lift
        Highlighted --> Highlighted: finger, hand, menu, panel, undo, redo, Restore, eraser, pen press off the board on no control with no waiting ink, pen tap on an empty cell that changes a mark, pen stroke that starts on a filled cell, read of waiting ink that gives a number
        Highlighted --> Plain: pen tap on the same number, at the pen lift
        Highlighted --> Plain: new game, restart or completion
        Highlighted --> Plain: Help, Statistics, Licenses or update dialog
        Highlighted --> Plain: the switch Highlight numbers goes off
        Highlighted --> QuestionHighlight: read of waiting ink that is not 1 to 9
        Highlighted --> RefusedHighlight: refused pen tap, at the pen lift
        RefusedHighlight --> Highlighted: after approximately one second, a press of the pen or of a finger, or release of a control that does an action
        RefusedHighlight --> Plain: new game, restart, completion, change of screen, update dialog or the switch Highlight numbers goes off
        Plain --> Question: writing that is not 1 to 9
        Question --> Plain: after approximately one second
        Question --> Plain: a press of the pen or of a finger (not a touch less than 150 ms after a pen lift)
        Plain --> Refused: refused pen tap, at the pen lift
        Refused --> Plain: after approximately one second
        Refused --> Plain: a press of the pen or of a finger (not a touch less than 150 ms after a pen lift)
        Refused --> Plain: release of a control that does an action
        Refused --> Plain: completion, change of screen, new game or update dialog
        Question --> Both: refused pen tap whose press read the waiting ink, at the pen lift
        Plain --> QuestionHighlight: pen tap on a number whose press read the waiting ink, at the pen lift
        Highlighted --> QuestionHighlight: pen tap on a different number whose press read the waiting ink, at the pen lift
        QuestionHighlight --> Highlighted: after approximately one second (the time of the ?)
        Both --> Refused: after approximately one second (the time of the ?)
        Both --> Question: release of a control that does an action (only the x goes)
        Both --> Plain: a press of the pen or of a finger (not a touch less than 150 ms after a pen lift)
        Both --> Plain: change of screen, new game or update dialog
    }
```

| Overlay | Image |
|---|---|
| No overlay | [`screen-in-progress.png`](images/pro/screen-in-progress.png) |
| Number highlighted | [`screen-highlight.png`](images/pro/screen-highlight.png) |
| "?" shown | [`screen-unrecognized.png`](images/pro/screen-unrecognized.png) |
| x shown | [`screen-invalid-mark.png`](images/pro/screen-invalid-mark.png) |

### 3.3 Landscape

The landscape layout has the same items as the portrait layout. The items have the same sizes,
unless this table or the section of the item gives a different size for landscape (the result card,
[§8.3](#83-complete); the rows of the By difficulty table, [§13.1](#131-summary)):

| Item | Landscape position |
|---|---|
| Board | At the center: x 395–1764, y 125–1494. The difficulty meter is 50 px below the board. |
| Result card | A column with the height of the board (y 125–1494), 322 px wide, at the side opposite the toolbar: x 48–370 for a left-handed player (toolbar at the right), x 1790–2112 for a right-handed player (toolbar at the left). Only the column moves: its contents are the same for the two hands (not a mirror image). [§8.3](#83-complete) gives the contents (owner approval 2026-11-07). |
| Menu | The toolbar is at the right edge (x 2048–2160). Bottom slot 0 starts at y 1508; the top slots start at y 0. The panels touch the toolbar, as in portrait. The Hint panel is at x 1656–2047, with its top at y 112 (right-handed: x 112–503; [§9.5](#95-hint-panel)). The Cell colors panel is at x 1248–2047, y 224–1304 (right-handed: x 112–911; [§10](#10-cell-colors-panel)). The Checkpoints panel is at x 1448–2047, with its top at y 672 (right-handed: x 112–711; [§9.3](#93-checkpoints-panel)). Before the Hint button, the Cell colors panel started at y 112 and the Checkpoints panel at y 560 (owner approval 2026-11-24). |
| Close button | Top left, as in portrait. For a right-handed player, the toolbar is at the left edge (x 0–112) and the close button is at the top right (§3.1). |
| Manual | Each page has a landscape version with two columns (`manual-*-landscape.png`, made by `scripts/manual-*-landscape.sh`). The content is the same as in portrait. |
| Statistics | The same scale as in portrait, across the full width. The games list is one table across the full width. Each page shows 6 games, because the height is too small for 12. When the tablet turns, the list shows the page with the first game of the page before the turn. The delete dialog is at the center (`analytics-landscape.png`, `analytics-games-landscape.png`, `analytics-delete-landscape.png`, `analytics-delete-all-landscape.png`, made by `scripts/analytics.py`). |

When the tablet turns, the game does not change. Ink that waits for the recognition pause and touches
in progress are removed, because their positions are not correct after the turn. The "?" and the x
stay on the same cell (and the x on the same digit) for the rest of their time. A pen tap in progress
at the turn makes no x, because the pen gesture stops (this follows from the owner approval
2026-11-04). A highlight (a digit or revealed numbers) stays (owner approval 2026-11-07). The revealed
incorrect number and an open Hint panel also stay ([§9.5](#95-hint-panel); owner approval 2026-11-24).

## 4. Cells

### 4.1 Types of cell

Each cell is always one of these four types:

| Type | Appearance | Changes |
|---|---|---|
| **Starting number** | Black digit. No micro-cells. Background: refer to [§4.2](#42-cell-background-color). | It does not change. Writing on it and the eraser have no effect. |
| **Your number** | Dark gray digit. No micro-cells. Background: refer to [§4.2](#42-cell-background-color). The app keeps its pencil marks but does not show them. | Only the eraser, undo, redo or a Restore ([§9.3](#93-checkpoints-panel)) can remove it. Writing on it has no effect. |
| **Empty, no pencil marks** | The very faint 3×3 grid of micro-cells. | Tap to add a pencil mark. Write to add a number. |
| **Empty, with pencil marks** | The grid of micro-cells with small digits in their keypad positions. | Tap to add or remove a pencil mark. Write to add a number. |

If automatic hiding is on, a tap on a micro-cell whose digit is a number in a peer has no effect
([§6.1](#61-automatic-pencil-mark-hiding)). Then the cell does not change, and a small x shows for
approximately one second in that micro-cell (owner approval 2026-11-04).

Digits use reMarkable Sans Regular: 104 px for numbers and 31 px for pencil marks. Starting numbers
are black. Your numbers are dark gray (`#1E1E1E`; owner approval 2026-11-04 and 2026-11-05). The
numbers have no anti-aliasing ([§15](#15-visual-specification); owner approval 2026-11-08). The
pencil marks have no anti-aliasing: each pixel of a mark is `gray15` or the pixel of the empty cell
under it ([§15](#15-visual-specification); owner approval 2026-11-07).

The **micro-cell lines** of an empty cell are a pattern of `gray15` and white pixels with the darkness
of the gray that the Micro-cell lines section selects ([§10](#10-cell-colors-panel); owner approval
2026-11-08, on the tablet). The pattern is an ordered 4×4 Bayer dither with the matrix
`[[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]`: a pixel is `gray15` when
`matrix × 16 + 8 <= 255 − gray` (the gray as a value from 0, black, to 255, white), else white. The
pattern starts at the origin of each line (the first pixel of the line), thus all lines of the board
have the same density, in all cells and in the two directions. Each line is exactly 2 px wide, on the
pixels of a crisp line: the offset pixel (49 px or 98 px from the cell origin) and the pixel after it,
over the full cell (147 px). No pixel of a line is a gray other than `gray15`, and no pixel has an
intermediate value: each pixel of an empty cell with no marks is white or `gray15`. Orientation of
the matrix (owner decision 2026-11-08): the row index of the matrix is the position along the line
(the pixel index from the origin of the line, modulo 4), and the column index is the position across
the line (0 for the offset pixel, 1 for the pixel after it). Thus a vertical line uses
`matrix[dy mod 4][dx]` and a horizontal line uses `matrix[dx mod 4][dy]`, and the two directions
sample the same 8 entries of the matrix (the columns 0 and 1: 0, 12, 3, 15 and 8, 4, 11, 7). In each
run of 2×4 px of a line, the quantity of `gray15` pixels is the darkness of the gray, the same in the
two directions: `gray90` 1 of 8, `gray80` 1 of 8, `gray70` 3 of 8, `gray60` 3 of 8, `gray55` 3 of 8,
`gray50` 4 of 8, `gray45` 5 of 8, `gray40` 5 of 8 (count the entries m of the 8 with
`m × 16 + 8 <= 255 − gray`). The pattern of a line writes only its `gray15` pixels; the other pixels
keep what is under them (white). Thus at a crossing of a vertical and a horizontal micro-cell line (a
2×2 px square), a pixel is `gray15` when one of the two lines has a `gray15` pixel there (the union of
the two patterns). The disc of a swatch is the same: white first, then the `gray15` pixels of the
pattern ([§10](#10-cell-colors-panel); owner decision 2026-11-08). The setting None gives no lines. The pattern is a function of the position in the
line and of the darkness only: the first frame, a redraw, the snapshot tool, the bench and the videos
give the same pixels. The dots are `gray15` and not black: with black dots, an empty cell was a pure
black and white area, and xochitl selected its mono waveform when a color appeared in the cell (a
written digit that clashes), thus the clash color was washed out. With `gray15` dots the clash color
is correct, and the dots look nearly black on the panel ([§14.4](#144-launcher); owner test
2026-11-08). The board lines (3 px and 7 px, black, each on its own pixels between the cells) have
no anti-aliasing (owner approval 2026-11-08, on the tablet). Before the crisp lines (with lines of
13 px at the center of the cell borders), each board line had one faint anti-aliased pixel (value 191 of
255) on its right or bottom side (at offset + 2 for a 3 px line, offset + 7 for a 13 px line), and
the ends of the border had pixels of 143. With the crisp lines these pixels are white: the black
pixels do not change, the faint edge pixels go away.

```mermaid
stateDiagram-v2
    direction LR
    state "Empty" as Empty
    state "Empty with pencil marks" as Marked
    state "Your number" as Entry
    state "Starting number" as Given

    [*] --> Given: the generator makes the puzzle
    [*] --> Empty: the generator makes the puzzle

    Empty --> Marked: tap a micro-cell (adds its digit, if the switch is off or no peer has it)
    Marked --> Marked: tap a micro-cell (adds or removes its digit, if the switch is off or no peer has it)
    Marked --> Empty: tap removes the last mark
    Empty --> Empty: tap a micro-cell whose digit a peer has, if the switch is on (the x shows)
    Marked --> Marked: tap a micro-cell whose digit a peer has, if the switch is on (the x shows)
    Marked --> Marked: a number in a peer cell hides a mark (if the switch is on)
    Marked --> Empty: a number in a peer cell hides the last mark (if the switch is on)

    Empty --> Entry: write a number from 1 to 9
    Marked --> Entry: write a number from 1 to 9 (marks hidden)
    Marked --> Marked: eraser: no effect
    Empty --> Empty: eraser: no effect
    Entry --> Empty: erase (no marks)
    Entry --> Marked: erase (hidden marks show again)
    Entry --> Entry: writing on it: no effect
    Given --> Given: writing or eraser: no effect

    Entry --> Empty: undo the number
    Entry --> Marked: undo the number

    Empty --> Entry: Restore (the checkpoint has a number in the cell)
    Marked --> Entry: Restore (the checkpoint has a number in the cell)
    Entry --> Entry: Restore (the checkpoint has a number in the cell)
    Entry --> Empty: Restore (the checkpoint has an empty cell, no visible marks)
    Entry --> Marked: Restore (the checkpoint has marks in the cell)
    Empty --> Marked: Restore (the checkpoint has marks in the cell)
    Marked --> Marked: Restore (the checkpoint has marks in the cell)
    Marked --> Empty: Restore (the checkpoint has an empty cell, no visible marks)
```

### 4.2 Cell background color

The background of a filled cell is the first rule that applies (owner approval 2026-11-04 and 2026-11-05):

1. **Clash.** The number clashes ([§6.3](#63-clashes)), or it is the revealed incorrect number
   ([§9.5](#95-hint-panel); owner approval 2026-11-24): clash color (default: Red).
2. **Highlight.** The number is the highlighted digit ([§6.2](#62-highlights)), or a hint revealed it
   and its highlight stays ([§9.5](#95-hint-panel); owner approval 2026-11-24): highlight color (default: Cyan).
3. **Completed group.** The cell is in a complete group, and the completed color shows
   ([§6.4](#64-completed-groups)): completed color (default: Green).
4. **Starting number:** starting-number color (default: Gray).
5. All other filled cells: white.

Empty cells are white. A cell that shows the "?" has no completed color.

The player selects the four colors in the Cell colors panel ([§10](#10-cell-colors-panel)). If the
clash color or the highlight color is White, the revealed incorrect number or a revealed number has no
visible mark. The owner accepted this (owner decision 2026-11-24).

## 5. Pen and touch input

### 5.1 Rules

- **Finger touches on the board change no number and no pencil mark.** Only the reMarkable pen
  operates the board. A finger touch removes the "?" and the x at the press, except for a hand touch
  (below). A finger touch does not remove a highlight ([§6.2](#62-highlights); owner approval 2026-11-07).
- A finger can operate all items that are not on the board: the menu buttons, the panels, the dialogs
  and the screen buttons (for example "< Back"). The pen can also operate these items. The close button
  is the exception: a finger does not close the app ([§9](#9-the-menu); owner approval 2026-11-06).
- In the manual and the games list, a finger swipe turns the page. Refer to [§12](#12-manual-help) and
  [§13](#13-statistics). A swipe is a horizontal finger movement of 120 px or more, with more
  horizontal than vertical movement.
- A **tap** is a pen touch that stays in one micro-cell from start to end. If the pen moves out of the
  micro-cell before it lifts, the touch is writing, not a tap. While ink waits in a cell, each pen
  touch that starts in that cell is writing, also if it stays in one micro-cell. Thus a short stroke
  of a number (for example the bar of a 7) does not become a pencil mark (confirmed 2026-10-25).
- A pen touch that starts on an **empty cell** shows ink from the pen down, also for a tap. The ink is
  a black line of 5 px with round ends and joins; the ink of a tap is a dot with a radius of 2.5 px.
  The ink has **no anti-aliasing**: each pixel of a stroke or of the dot is black or the pixel that
  was under it, also where a stroke crosses a filled cell. The pen waveform
  of the pen area gives crisp pixels a smoother stroke ([§14.4](#144-launcher),
  [§15](#15-visual-specification); owner approval 2026-11-07). A pen touch
  that starts on a **filled cell** shows no ink and starts no pen area ([§14.4](#144-launcher)). This
  includes a tap on a number and a stroke that starts on a number. A stroke that starts on an empty cell
  and crosses a filled cell still shows ink
  (owner approval 2026-11-07). The ink of a tap goes away when its mark or its x shows, at the pen
  lift (owner request 2026-11-07). If §6.1 refuses the tap, the x shows at the pen lift, not at the pen
  down (owner approval 2026-11-04).
- **Writing** is a pen stroke that is not a tap. The app collects the strokes in one cell until the
  pen is lifted for the **recognition pause of 1 s**. The pause starts at the pen lift, and a new stroke
  in the same cell stops it. Thus a number with more than one stroke (for example 4, 5 or 7) is correct
  (owner approval 2026-11-07).
- The pause is one fixed value in the source. No AppLoad manifest of the app (`manifest.json` and
  `external.manifest.json`) sets it, and no environment
  variable changes it. Thus an update gives the new pause at the next start of Sudoku, with no restart
  of xochitl, also when AppLoad keeps an old manifest in memory (owner approval 2026-11-07).
- Time line for one number, in normal use: the app reads the ink at 1 s after the pen lift, the digit
  goes to the screen approximately 45 ms after that, and the display completes it at approximately
  1.45 s. The last value is an estimate from the 400 ms that the app gives a screen update. It is not
  measured on the panel (owner approval 2026-11-07).
- After the pause, the app reads all of the strokes as one item. Neat handwriting is not necessary.
  The app removes the ink and shows the typed number.
- The writing belongs to the cell where the pen touch started. A pen touch that starts in a
  different cell, or a pen press on a control (for example a menu button), makes the app read the
  waiting ink immediately (confirmed 2026-10-25). A pen press off the board on no control also reads
  it, as each pen press does (approved prototype 2026-11-07).
- **A finger press never reads waiting ink and never stops the writing**, also outside the board. A
  control that a finger operates reads waiting ink and stops the writing at its release, on the
  control. A release outside the control does nothing (owner approval 2026-11-07).
- **Hand touches** (owner approval 2026-11-07). The tablet sends a touch from the hand approximately 97 ms after each pen
  lift, and that touch ends a few ms before the next pen down (measured on the tablet, input log,
  2026-11-07). A touch that starts less than 150 ms after a pen lift has no effect at all: it does not
  operate a control, and it does not remove an x or a "?". Its move and its release also have no
  effect. The owner knows this risk: a touch from the hand more than 150 ms after a pen lift, on a
  toolbar button, still operates it.
- **Accuracy target** (confirmed 2026-10-25): for writers that are not in the examples of the
  recognizer, the app reads 96 % or more of the digits correctly and reads 1.2 % or less as a
  different digit. The other digits show the "?". The test `writer_independent_accuracy` examines this
  target. Its limits are 97.5 % or more of the digits correct, 1.2 % or less a different digit, and
  90.0 % or more of the other characters rejected (owner approval 2026-11-06). The test also uses the
  examples of the owner, thus an added example can change its result. This is the reason for the
  margin between the limits and the measured values ([§16](#16-open-questions)).
- **Accuracy for reversed ink** (review of the change, 2026-11-06): the accuracy target also applies
  to fully reversed ink. A test examines this on the writers 41 to 60 of the database. For these
  writers, the ink and its full reversal gave the same result on all 3360 test inks. This is a
  measurement on this set. It is not a rule for all ink. Ink with only the stroke directions or only
  the stroke order reversed, or with only some strokes reversed, is not in the target
  ([§16](#16-open-questions)). The owner knows this and approved the change (2026-11-06).
- **Pen directions of the examples** (owner approval 2026-11-06): each example of the recognizer is
  stored in two pen directions: as written, and fully reversed. Fully reversed means that the last
  stroke is first, and each stroke goes from its end to its start.
  - This applies to all classes: the digits and "not 1-9" (0, letters, symbols).
  - This applies to all sources: the database of 60 writers, the typeface shapes and the handwriting
    of the owner.
  - This applies to each copy of a digit example (each slant, rotation and width copy). Thus one
    sample gives 2 stored examples for "not 1-9" and 18 stored examples for a digit.
  - An example in only one direction must not occur. A shape must not be stored in the same direction
    two times, because duplicates can give one shape more of the 3 votes. Thus the typeface shapes
    are not reversed separately.
- **The ink of the player is not reversed** (owner approval 2026-11-06). The app calculates its
  features one time, as written, and compares them with all stored examples. The reading continues to
  start at the pen lift.
- **Features of the examples** (owner approval 2026-11-06): the app calculates all the example features
  one time at each start, in the background, and keeps them in memory. It does not keep them on disk.
  A reading that comes before the end of this calculation waits for it (review of the change,
  2026-11-06). The acceptance factor of the recognizer stays 1.4 (owner approval 2026-11-06).
- If the writing is **not a number from 1 to 9**, the app shows a gray **?** in the cell for
  **approximately one second**. Examples are a scribble, a letter, 0 or a number more than 9, such as
  12. While the "?" shows, the cell shows no pencil marks and no micro-cell grid
  ([`screen-unrecognized.png`](images/pro/screen-unrecognized.png)). After the "?", the cell is the same
  as before.
- Each press of the pen or of a finger removes the "?" immediately. Thus a new number in that cell
  never shows under the "?" (owner decision 2026-10-25). The same press also removes the x, before
  the app does the action of that press. A second finger also removes them (owner approval
  2026-11-04). Exception: a first press that the app ignores in the 0.5 s after **< Back**
  ([§9](#9-the-menu), NAV-16) does not remove the "?" or the x (this follows from the owner approval
  2026-11-04). A touch that starts less than 150 ms after a pen lift also does not remove them
  (owner approval 2026-11-07).
- Only a pen tap that §6.1 refuses makes an x. A finger, the eraser and writing never make an x. A
  short touch in the cell of ink that waits is writing, thus it makes no x (owner approval
  2026-11-04).
- A press removes the state of the x or of the "?" immediately, but their pixels go only when the
  redraw occurs. While the player writes, a redraw waits ([§14.4](#144-launcher)). Thus the pixels of
  the x or of the "?" can stay on the screen, under the ink of the player, until the writing stops:
  approximately one second after the last stroke (owner decision 2026-11-04).
- Writing on a **starting number** or on **your number** changes no number and no mark, and it shows
  no ink. It changes no highlight ([§6.2](#62-highlights); owner approval 2026-11-17). To change your number, erase it
  first.
- The **eraser** is the other end of the pen. When you rub it on your number, the app removes the
  number. The micro-cells and the pencil marks of that cell show again.
- The eraser has no effect on other cells. It does not change starting numbers. It does not change
  empty cells. Only a tap (or a Restore, §9.3) removes a pencil mark. A number only hides the marks of its peers (§6.1).
- The eraser on the cell of ink that waits for the recognition pause removes that ink. The app does
  not read it, thus the board and the undo history do not change (owner decision 2026-11-02). A
  highlight stays (owner approval 2026-11-07).
- A **Restore** in the Checkpoints panel ([§9.3](#93-checkpoints-panel)) replaces all numbers and all
  marks, also your numbers, without the pen on the board (owner approval 2026-11-06).
- Pen input on the board of a completed puzzle has no effect
  ([§8](#8-puzzle-states-and-the-clock)).

Images: [`manual-candidates.png`](images/pro/manual-candidates.png),
[`manual-pen.png`](images/pro/manual-pen.png), [`manual-pen-rules.png`](images/pro/manual-pen-rules.png),
[`screen-unrecognized.png`](images/pro/screen-unrecognized.png),
[`screen-invalid-mark.png`](images/pro/screen-invalid-mark.png).

### 5.2 Input decisions

```mermaid
flowchart TD
    A[Touch on the board] --> B{Pen or finger?}
    B -- finger --> BH{Did the touch start less than 150 ms after a pen lift?}
    BH -- yes --> X0[No effect]
    BH -- no --> X[No change to the board and the highlight; remove the ? and the x at the press]
    B -- pen --> C{Puzzle complete?}
    C -- yes --> X2[No change to the board]
    C -- no --> D{Eraser end?}
    D -- yes --> EW{Does ink wait in that cell?}
    EW -- yes --> EI[Remove the ink; do not read it]
    EW -- no --> E{Does the cell have your number?}
    E -- yes --> E1[Remove the number, show the pencil marks of the cell, find clashes and complete groups]
    E -- no --> X3[No effect on starting numbers and empty cells]
    D -- no --> F{Did the touch stay in one micro-cell, and does no ink wait in that cell?}
    F -- yes, tap --> G{Does the cell have a number?}
    G -- yes --> GS{Is Highlight numbers on?}
    GS -- no --> X5[No highlight]
    GS -- yes --> G0{Was that digit highlighted at the press?}
    G0 -- yes --> G3[Remove the highlight]
    G0 -- no --> G1[Highlight all cells with that digit]
    G -- no --> GR{Is Hide pencil marks automatically on, and does a peer have that digit?}
    GR -- yes --> GX[No change to the game; at the pen lift, show the x in that micro-cell for approximately one second; the highlight stays]
    GR -- no --> G2[At the pen lift, add or remove the pencil mark of that micro-cell; the highlight stays]
    F -- no, writing --> H{Does the cell have a number?}
    H -- yes, the touch started on the filled cell --> X4[No ink; no change to the game and the highlight; only the writing timer starts]
    H -- no --> I[Collect the strokes until the pause of 1 s after the pen lifts, then read them; the highlight stays]
    I --> J{Is it a number from 1 to 9?}
    J -- yes --> K[Add the number, hide the marks of the cell, if Hide pencil marks automatically is on, hide the digit in the marks of the peer cells, find clashes and complete groups, find completion]
    J -- no --> L[Show ? for approximately one second, then show the cell as before]
```

A pen press never changes the highlight ([§6.2](#62-highlights); owner approval 2026-11-17). Its removal or move goes
to the screen in one redraw with the result of the action: a tap on a number at the pen lift. Two updates
remain in these known cases, which the owner accepts: a pen press on a control while ink waits (the
read at the press, the action at the release), and a press on a control that removes an x or a "?"
(the removal at the press, the action at the release) (owner approval 2026-11-07). A pen tap on a number
while ink waits in a different cell is not a third case: the pen touch keeps the writing state until the
lift, thus the redraw waits, and the read and the highlight go in one redraw (approved prototype 2026-11-07).
This applies when the pen area is in use: always in the frontend mode ([§14.4](#144-launcher)). In the external mode, when the ink patch is not active, redraws do not wait for the
writing, thus this tap gives two updates: the read at the press and the highlight at the lift (review of the change, 2026-11-07). A tap on a number
compares with the highlight as it was at the press, before the read of waiting ink: refer to
[§6.2](#62-highlights) (approved prototype 2026-11-07). Each press also removes the "?" and the x
before the app does the action of that press, with the exceptions in [§5.1](#51-rules).

## 6. Helpers: pencil mark hiding, highlights, clashes, completed groups

### 6.1 Automatic pencil mark hiding

A pencil mark does not show while a cell in the same row, column or 3×3 box has the same digit as a
number (a starting number or your number). The app does not remove the mark: it keeps it. When the
number goes (the eraser, undo, redo or a Restore, [§9.3](#93-checkpoints-panel)), the mark shows again (owner decision 2026-10-31). Image:
[`manual-helpers.png`](images/pro/manual-helpers.png) (top).

- A number does not change the pencil marks of other cells. It only hides them. Thus, the change of a
  number in the undo history has no pencil marks.
- A **tap on a micro-cell whose digit is a number in a peer** has no effect. The mark would be hidden,
  thus the app does not add it, and it does not remove a hidden mark (owner decision 2026-10-31).
  This is a **refused tap**: it changes nothing in the game, and a small x shows in that micro-cell
  (owner approval 2026-11-04; the rules are below).
- The player can turn automatic hiding off in the Settings panel ([§9.1](#91-settings-panel)). Then
  all pencil marks of the empty cells show, and a tap on each micro-cell adds or removes its mark. No
  x shows (owner decision 2026-11-04). When the player turns it on again, the marks of the digits of
  peers are hidden again.
- A Restore replaces the marks with the marks of the checkpoint, also the hidden marks (owner approval
  2026-11-06; [§9.3](#93-checkpoints-panel)).
- A game that was saved by an earlier version can have numbers in its undo history that removed
  marks. Undo and redo of these numbers still put back and remove those marks.

**The x of a refused tap** (owner approval 2026-11-04, on the tablet). This is true in all layouts:
portrait, landscape, left-handed and right-handed. Image:
[`screen-invalid-mark.png`](images/pro/screen-invalid-mark.png).

- **When it shows.** The x shows at the pen lift of a refused tap on an empty cell. A tap on a hidden
  mark that exists is also a refused tap: the cell has the mark d, a peer has the number d and the
  player taps d. The tap has no effect, and the x shows (owner decision 2026-11-04).
- **Time.** The x shows for the same time as the "?": approximately one second. The two use one
  value. The main loop wakes at the end of this time, thus the x goes without other input.
- **Position.** The x is only in its micro-cell. The other visible pencil marks and the micro-cell
  grid of the cell stay visible and do not change. This is different from the "?", which hides the
  marks of its cell. With the micro-cell lines set to None, the x shows with no grid. After the x, the
  pixels of the cell are the same as before the x. [§15](#15-visual-specification) gives the sizes.
- **Pixels.** The x has no anti-aliasing: each pixel that the x changes is `gray15`, the same as the
  pencil marks. Its geometry does not change (owner approval 2026-11-07).
- **Repeated taps.** A new refused tap removes the x at the press and shows it again at the lift. The
  time starts again. At most one x shows.
- **No effect on the game.** The x does not change the numbers, the marks, the undo or redo history,
  the clock or the completion. It does not cause a save.
- **Source of the x.** The x comes only from the numbers in the peers, not from the solution. A peer
  with an incorrect number of the player also causes an x.
- **No x.** A tap on a filled cell, on a completed game, or on the board while a panel is open makes
  no x. [§5.1](#51-rules) gives the inputs that do not make an x.
- **Removal.** [§3.2](#32-game-screen-states) gives the actions that remove the x.

### 6.2 Highlights

Tap a number with the pen (a starting number or your number). The app then gives the highlight color
(default: Cyan) to all cells with that digit. A cell that clashes keeps the clash color. A cell of a
complete group that has that digit shows the highlight color, not the completed color
([§4.2](#42-cell-background-color); owner approval 2026-11-04 and 2026-11-05).

This section is about the value Number of the highlight state ([§3.2](#32-game-screen-states)). The
value Reveal (the numbers that a hint reveals, [§9.5](#95-hint-panel)) has the same color. The lists
below do not apply to it: it has its own list of the inputs that remove it, and the switch "Highlight
numbers" does not remove it (owner approval 2026-11-24).

**One state (owner approval 2026-12-01, tested on the tablet):**

- A hint reveal removes a digit highlight. The state becomes Reveal: the earlier revealed cells and
  the new cell. The digit highlight does not come back (not after the Hint panel closes, not after an
  undo of the reveal).
- A pen tap on a number removes the revealed numbers (the press already removes them,
  [§9.5](#95-hint-panel)). The tap then sets Number for its digit, or none if the tap toggles the
  digit off or if the switch "Highlight numbers" is off. The tap toggles only against a digit
  highlight: when revealed numbers show at the press, a tap on a number of any digit sets Number
  (no toggle).
- Turning off "Highlight numbers" and leaving the board remove only a digit highlight. Revealed
  numbers stay.
- A read of ink that gives a number, and an Undo, a Redo or a Restore that changes the board, remove
  the revealed numbers. A digit highlight stays. A "?", an x, and an Undo or Redo that does not change
  the board change nothing.
- A pen press or an eraser press on the board removes the revealed numbers. The eraser does not
  remove a digit highlight.
- The state is none at a new game, at completion and at a start of the app. The app does not save it.
  The update dialog does not change it. A finger changes it never.

**Only these remove a highlight** (owner approval 2026-11-07 and 2026-11-17):

- A pen tap on the same number (it toggles), or a tap on a different number (it moves), at the pen lift.
- A new game, a restart of the app (the app does not save the highlight, approved prototype 2026-11-07) and a completed puzzle. A completed puzzle does not show highlights.
- Leaving the board for Help, Statistics or the Licenses list ([§9.4](#94-third-party-licenses)). The highlight does not come back on return.
- The update dialog ([§9.2](#92-updates)). The highlight does not come back after **Later**.
- Turning off the switch "Highlight numbers" ([§9.1](#91-settings-panel)). The highlight goes in that
  redraw. While the switch is off, a tap on a number does not make a highlight.

The highlight stays until the player taps the same number again or taps a different number (owner
decision 2026-11-17).

**These do not remove a highlight** (owner approval 2026-11-07 and 2026-11-17):

- A pen tap on an empty cell: a pencil mark that is added or removed, or the x of a refused tap.
- A pen stroke that starts on a filled cell. It changes no state; only the writing timer starts.
- A read of waiting ink, for any cause: a number, or the "?". A number that the ink writes with the
  highlighted digit shows highlighted (the highlight is by digit).
- A finger or a hand on the board or anywhere else, and a second finger.
- The menu, the panels and their options. The exceptions are the options in the list above: Start new
  game, Help, Statistics, Third-party licenses and turning off "Highlight numbers". A highlight can show
  while the menu or a panel is open.
- Undo, Redo and Restore. If they remove the last number with that digit, the highlight stays, and it
  shows again when that digit comes back. A tap on that digit then removes the highlight.
- The eraser.
- A pen press, on the board or off it, on a control or on no control.

Consequences (owner approval 2026-11-07 and 2026-11-17):

- A highlight can show with an x or a "?" in any cell. The pencil marks, the clash colors and the "?" look
  as before under a highlight.
- A pen press on a control, or off the board on no control, while ink waits reads the ink. The highlight stays.
- A pen tap on a number while ink waits in a different cell reads the ink at the press and makes the
  highlight at the lift, in one redraw when the pen area is in use. In the external mode ([§14.4](#144-launcher)), when the ink patch is not active, the
  tap gives two updates ([§5.2](#52-input-decisions); review of the change, 2026-11-07). A "?" of that read can show with that highlight (approved prototype 2026-11-07).
- A tap on a number compares with the highlight as it was at the press, not with the highlight after
  the read. With highlight v and ink waiting in a different cell, a tap on v reads the ink at the press
  and gives no highlight at the lift. A tap on a different digit w gives highlight w (approved prototype 2026-11-07).
- A control that a finger operates reads waiting ink at its release. The highlight stays.
- The eraser on waiting ink in its own cell, a turn of the tablet and a suspension remove the ink but keep
  the highlight.

A highlight occurs only on the game screen. The redraw rules are in [§5.2](#52-input-decisions).

Images: [`screen-highlight.png`](images/pro/screen-highlight.png),
[`manual-helpers.png`](images/pro/manual-helpers.png) (bottom).

### 6.3 Clashes

Two numbers **clash** when the same digit is two times in a row, column or 3×3 box. All numbers in a
clash get the clash color (default: red). This applies to the two numbers of a pair, starting
numbers and your numbers.

- The app finds the clashes again after each new number, erasure, undo, redo and Restore
  ([§9.3](#93-checkpoints-panel)).
- When there is no clash, the app removes the clash color.
- The app does not compare your numbers with the solution. The clash color and the completed color
  ([§6.4](#64-completed-groups)) come only from the current numbers. Thus a number can be incorrect
  and not in the clash color, and a group with an incorrect number can have the completed color
  (owner approval 2026-11-04 and 2026-11-05).
- **One exception** (owner approval 2026-11-24): the app compares your numbers with the solution only
  at a hint request ([§9.5](#95-hint-panel)). Only the one revealed incorrect number shows the result: it gets
  the clash color. Before a request, the app tells nothing about an incorrect number that does not
  clash. The completed color still comes only from the current numbers.

Images: [`screen-in-progress.png`](images/pro/screen-in-progress.png) (two 9s in column 1, from 0),
[`manual-mistakes.png`](images/pro/manual-mistakes.png).

```mermaid
stateDiagram-v2
    direction LR
    state "No clash" as Ok
    state "Clash (both cells in clash color)" as Clash
    [*] --> Ok
    Ok --> Clash: add a digit that is already in the row, column or box
    Clash --> Ok: erase or undo one of the numbers in the clash
    Clash --> Clash: a new clash, or one of many clashes removed
    Ok --> Clash: undo, redo or Restore gives a board with a clash
    Clash --> Ok: undo, redo or Restore gives a board with no clash
```

### 6.4 Completed groups

This section has the owner approval 2026-11-04 and 2026-11-05, on the tablet. Image:
[`screen-completed-group.png`](images/pro/screen-completed-group.png).

A **group** is a row, a column or a 3×3 box. A group is **complete** when all nine cells have a number
and none of its cells clashes. All nine cells of a complete group get the **completed color** (default:
Green). [§4.2](#42-cell-background-color) gives the order of the colors.

- **"No errors" means "no clash".** For this color, the app does not compare numbers with the solution
  (the only comparison is at a hint request, [§9.5](#95-hint-panel)). Thus a group
  with an incorrect number and no clash is complete. The color does not tell the player that a number
  is correct or incorrect.
- **A clash outside the group.** A cell of the group that clashes with a cell outside the group also
  stops the group: that group is not complete.
- **When the color shows.** The color shows only when all of these are true: the switch "Color
  completed groups" is on ([§9.1](#91-settings-panel)), the selected completed color is not White
  ([§10](#10-cell-colors-panel)), and the game is not complete.
- **White.** White in the Completed groups section means "no completed color". Then a starting number
  keeps its starting color. The result is the same as the switch off.
- **Completed game.** A completed game shows no completed color. At the moment of completion, the
  groups lose the color, and the board shows the normal colors: the starting color for starting
  numbers and white for your numbers. A saved completed game that opens also shows the normal colors.
- **A full group at the start.** A group with only starting numbers that is full at the start of a
  game gets the color from the first frame. There is no exception for it. (Measured: 19 of 300 Easy
  puzzles; no puzzle in the other modes.)
- **Source of the color.** The color comes only from the current numbers. It is not a separate state,
  and the app does not save it. It follows each change: a new number, an erasure, undo, redo, a Restore
  ([§9.3](#93-checkpoints-panel)) and a new game. One input can change cells far from the changed cell: an erasure can remove a clash, and then
  a different group of the other clashing cell becomes complete.
- **No effect on the game.** A group that gets or loses the color adds nothing to the undo and redo
  history. It does not change the clock, the results or the completion state.

```mermaid
stateDiagram-v2
    direction LR
    state "No completed color" as Plain
    state "Completed color shows" as Colored
    [*] --> Plain: the group is not complete at the start
    [*] --> Colored: a full group of starting numbers with no clash
    Plain --> Colored: a change makes all nine cells filled with no clash
    Colored --> Plain: a change empties a cell or makes a clash in the group
    Colored --> Plain: switch off, or White selected
    Plain --> Colored: switch on and not White, and the group is complete
    Colored --> Plain: the game is complete
```

## 7. Undo and redo

- **Undo** cancels the last change to the board. **Redo** makes the last canceled change again.
- These changes are a part of undo:
  - Add or remove a pencil mark.
  - Add a number. (A number does not change the pencil marks of other cells: it only hides them.
    Exception: a number in the undo history of a game that an earlier version saved can have a
    `removed` list; undo and redo of it put back and remove those marks
    ([§6.1](#61-automatic-pencil-mark-hiding)).) A number that a hint reveals ([§9.5](#95-hint-panel)) is
    such a number of the player: one change (owner approval 2026-11-24).
  - Erase a number.
  - Restore a checkpoint ([§9.3](#93-checkpoints-panel)). This is one change, also when it changes many
    cells. Undo returns the board as it was before the Restore, and redo applies the Restore again,
    also after the delete of the checkpoint. In the diagram below, it is a change to the board (owner
    approval 2026-11-06).
- These actions are not changes to the board and are not a part of undo: highlights, the "?",
  the x and the refused tap that makes it (§6.1), a group that gets or loses the completed color
  (§6.4), color changes, switch changes, the panels and screens that you open, and the save and the
  delete of a checkpoint (§9.3; owner approval 2026-11-06), the hint count, the highlight of the revealed
  numbers and a hint request that reveals an incorrect number (§9.5; owner approval 2026-11-24). Thus
  these do not remove the redo history. A
  tap on **Current** has no effect, and it also does not remove the redo history.
- Undo, redo and a Restore do not remove a highlight ([§6.2](#62-highlights); owner approval 2026-11-07).
- Undo, redo and a Restore never change the hint count: the undo of a revealed number does not
  subtract from it. An undo, a redo or a Restore that changes the board removes the highlight of the
  revealed numbers. If it removes the revealed incorrect number from its cell, that number is no longer
  revealed ([§9.5](#95-hint-panel); owner approval 2026-11-24).
- A new change after an undo removes the redo history. A refused tap is not a change, thus it does
  not remove the redo history (owner approval 2026-11-04).
- A new game removes the undo history, the redo history and all checkpoints (owner approval 2026-11-06).
  It also sets the hint count to 0 ([§9.5](#95-hint-panel); owner approval 2026-11-24).
- The buttons are **black** when an undo or redo is available. They are **gray** when it is not
  available. Gray buttons have no effect. On a completed puzzle, both buttons are gray and have no
  effect.

```mermaid
stateDiagram-v2
    direction LR
    state "No undo or redo available" as None
    state "Undo available" as U
    state "Redo available" as R
    state "Undo and redo available" as UR
    [*] --> None: new game
    None --> U: change to the board
    U --> U: change to the board
    U --> None: undo the last change
    U --> UR: undo (more changes remain)
    UR --> R: undo the first change
    UR --> UR: undo or redo
    R --> UR: redo
    R --> U: redo the last canceled change
    UR --> U: change to the board (redo history removed)
    R --> U: change to the board (redo history removed)
    U --> Locked: puzzle complete
    state "Locked: both buttons not available" as Locked
    Locked --> None: new game
```

## 8. Puzzle states and the clock

### 8.1 States

```mermaid
stateDiagram-v2
    direction LR
    state "In progress" as Playing
    state "Complete (locked)" as Done
    [*] --> Playing: first start (mode 2) or Start new game
    Playing --> Playing: changes to the board, undo, redo, Restore of a checkpoint
    Playing --> Done: all cells have a number and there is no clash
    Playing --> Playing: Start new game (replaces the puzzle)
    Done --> Playing: Start new game
    Done --> Playing: Easier, Same or Harder on the result card (menu closed)
```

### 8.2 In progress

Images: [`screen.png`](images/pro/screen.png) (a new puzzle, shown empty to show the layout),
[`screen-in-progress.png`](images/pro/screen-in-progress.png).

### 8.3 Complete

A puzzle is **complete** when all cells have a number and there is no clash. Then:

- The **result card** replaces the difficulty meter (owner approval 2026-11-07; it replaces the
  earlier text "Completed in m:ss"). Refer to [The result card](#the-result-card) below.
- The board **locks**. Writing, the eraser, pencil marks, highlights, undo and redo have no effect.
  The undo and redo buttons are gray.
- The board shows no completed color. The groups lose the color at this moment, and the board shows
  the normal colors: the starting color for starting numbers and white for your numbers
  ([§6.4](#64-completed-groups); owner approval 2026-11-04 and 2026-11-05).
- The app saves the result in the database ([§14](#14-data-that-the-app-keeps)), with the hint count
  of the game (owner approval 2026-11-24).
- **+** and **Start new game** continue to operate. The menu, Help, Statistics, Cell colors and the
  Settings panel continue to operate. The level buttons of the result card also start a new game.
- The Checkpoints panel is not available. The bookmark is `gray70`, a tap on it has no effect, and the
  panel cannot be open. The checkpoints stay in the saved game until a new game
  ([§9.3](#93-checkpoints-panel); owner decision 2026-11-06).
- The Hint panel is not available. The lightbulb is `gray70`, a tap on it has no effect, and the panel
  cannot be open. A reveal that completes the puzzle closes the panel. No revealed number has the
  highlight color, and no incorrect number is revealed ([§9.5](#95-hint-panel); owner approval 2026-11-24).

Images: [`screen-completed.png`](images/pro/screen-completed.png),
[`screen-completed-hints.png`](images/pro/screen-completed-hints.png) (the card with the hint count),
[`screen-completed-hints-landscape.png`](images/pro/screen-completed-hints-landscape.png) (left-handed),
[`screen-completed-hints-landscape-right-handed.png`](images/pro/screen-completed-hints-landscape-right-handed.png),
[`screen-completed-menu.png`](images/pro/screen-completed-menu.png),
[`screen-completed-landscape.png`](images/pro/screen-completed-landscape.png) (left-handed),
[`screen-completed-landscape-right-handed.png`](images/pro/screen-completed-landscape-right-handed.png),
[`manual-finished.png`](images/pro/manual-finished.png).

#### The result card

All rules of this part: owner approval of the prototype `dev/result-card` on the tablet, 2026-11-07,
unless a different source is given.

- The result card shows **only** when the puzzle is complete and the game screen shows. It never
  shows on a game that is not complete. The meter and the card never show at the same time.
- The time has the format of the clock: `m:ss`, and `h:mm:ss` after one hour.
- The card has a 2 px black frame and is white inside.

**Portrait** (1620×2160). The card is the same for a left-handed and a right-handed player.

| Item | Position and size | Content |
|---|---|---|
| Frame | x 125–1494 (the board width), y 1813–2133 (y0 = 1813, y1 = 2133) | 2 px black, white inside |
| "Completed in" | x 165 (x0 + 40), baseline y 1879 (y0 + 66) | reMarkable Sans Regular 30 px, `gray25` |
| Hint count | On the line of "Completed in" (baseline y 1879), right-aligned, right edge x 725 (40 px before the divider at x 765) | Only when the game has 1 or more hints: "N hints used" ("1 hint used"), Regular 30 px, `gray25` (owner approval 2026-11-24) |
| Time | x 165, baseline y 1993 (y0 + 180) | Medium 96 px, black |
| Difficulty slider | x 165–605 (440 px), center line y 2045 (y0 + 232) | The mode of the puzzle, with the labels "Easy" and "Hard". The same drawing as the meter below the board. |
| Comparison line | x 165, baseline y 2106 (y0 + 293) | Regular 25 px, `gray25`: "Average m:ss  ·  Previous best m:ss" (two spaces at each side of the middle dot), or "First game at this level" |
| Divider | x 765 (x0 + 640), 2 px wide, from y0 + 24 to y1 − 24 | `gray70` |
| "New game" | x 797 (the divider + 32), baseline y0 + 55 | Medium 28 px, black |
| Level buttons | x 797–1462 (x1 − 32). From the top: **Easier** y 1888–1958, **Same** y 1968–2038, **Harder** y 2048–2118 (70 px high, pitch 80 px, the first at y0 + 75) | 2 px black frame, white inside (no black fill). Label: Medium 30 px, black, at x + 28, baseline at the vertical center + 11. At the right: a small meter of the mode that the button starts (no labels, the meter of the statistics tables, stop step 30 px); its last stop is 40 px from the right frame. |

**Landscape** (2160×1620). The card is a column, x0 to x1, y0 = 125 to y1 = 1494 (the height of the
board), 322 px wide, at the side opposite the toolbar ([§3.3](#33-landscape)). The text starts at
x0 + 28.

| Item | Position and size | Content |
|---|---|---|
| "Completed in" | Baseline y0 + 70 | Regular 30 px, `gray25` |
| Time | Baseline y0 + 185 | **Medium 72 px**, black, at all times (owner decision 2026-11-07: a time of one hour or more must fit in the column) |
| Difficulty meter | At the center of the column, y0 + 255 | The mode of the puzzle, no labels, stop step 40 px |
| Hint count | Its own line between the meter and "Average at this level": baseline y 440 (y0 + 315), start x 76 (left-handed) or x 1818 (right-handed) (x0 + 28) | Only when the game has 1 or more hints: "N hints used" ("1 hint used"), Regular 30 px, `gray25` (owner approval 2026-11-24) |
| Comparison | Labels at baseline y0 + 370 and y0 + 480; values at baseline y0 + 418 and y0 + 528 | Label Regular 25 px `gray25`, value Medium 40 px black: "Average at this level" / m:ss, then "Previous best" / m:ss (110 px lower). With no earlier result: only "First game at this level" (Regular 25 px, `gray25`, baseline y0 + 370). |
| Divider | 2 px, `gray70`, from x0 + 28 to x1 − 28, at y1 − 560 (y 934) | |
| "New game" | Baseline at the divider + 60 | Medium 28 px, black |
| Level buttons | x0 + 20 to x1 − 20. **Easier**, **Same**, **Harder** from the top, each 120 px high, pitch 140 px, the first at the divider + 90 | 2 px black frame, white inside. Label: Medium 32 px, black, centered, baseline at the button top + 50. Below it: a small meter (no labels, stop step 36 px), centered, at the button top + 88. |

**The hint count** (owner approval 2026-11-24). When the completed game has 1 or more hints
([§9.5](#95-hint-panel)), the card shows "N hints used" ("1 hint used" for one hint) in the style of "Completed
in". With 0 hints, the card is the same as before. No other item of the card moves. The tables above
give the positions on the Paper Pro, and [§1.1](#11-paper-pro-move) gives them for the Move.

**The values of the comparison.**

- The comparison uses the saved results ([§14.1](#141-results-database-sqlite)) of the **same mode**
  as the completed puzzle. It does not use the result of the current game (the result with the same
  seed).
- **Average** is the average of these results, with the same rounding as Statistics
  ([§13.1](#131-summary)). **Previous best** is the shortest time of these results.
- A result with hints counts in **Average** and in **Previous best** as each other result (owner
  decision 2026-11-24).
- If there are no such results, the card shows "First game at this level".
- The values follow the database. After a delete in Statistics, the card shows the new values when
  the game shows again.

**The level buttons.**

- **Easier** starts a new game at the mode − 1, **Same** at the same mode, and **Harder** at the
  mode + 1 (modes 0 to 6, [§11](#11-new-game-panel-and-difficulty)). The three buttons are equal:
  Same has no highlight (owner request 2026-11-07).
- **One tap starts the game immediately**: a press and a release on the same button. There is no
  confirmation. The pen tip, the eraser and a finger operate the buttons, as the other controls of the
  app (owner decision 2026-11-07). A release on a different position does nothing.
- The new game is the same as after **Start new game** ([§11](#11-new-game-panel-and-difficulty)):
  the last mode and the slider get the new mode, the clock starts and the checkpoints are removed.
  The difference: after a level button, **the menu is closed** and no panel is open.
- The new game of a level button has the **symmetry of the completed game**
  ([§14.5](#145-puzzle-generation)). This symmetry also becomes the saved setting, the same as the
  mode. The card has no switch and shows no symmetry information (owner approval 2026-11-07).
- **Not available:** Easier after an Easy game (mode 0) and Harder after a Hard game (mode 6). Such a
  button has a `gray80` frame, a `gray70` label and no meter. A tap on it has no effect.
- While the card shows, the app makes the puzzle of **Same** in the background, with the next seed
  (only Same; owner decision 2026-11-07) and the symmetry of the completed game (owner approval
  2026-11-07). It starts **immediately at the completion**: also at a
  completion by the reading of the ink at the end of the pause, and when a completed game opens from
  the save. It does not wait for the next input. Easier and Harder use the same next seed with their
  own mode and the same symmetry, and the app makes their puzzle at the tap. The puzzle is the same as a puzzle that the app
  makes at the time of need ([§14.5](#145-puzzle-generation); review finding 2026-11-07).
  Exception (owner decision 2026-11-10): while the New game panel is open, the background puzzle has the
  key of the panel ([§11](#11-new-game-panel-and-difficulty)), also on a complete game. After the panel
  closes, the key is the key of Same again.

**Panels, the menu and the layouts.**

- The menu and the panels continue to operate on a completed game. An open panel can cover a part of
  the card. Example: in portrait, the New game panel (three rows, [§11](#11-new-game-panel-and-difficulty))
  covers the three level buttons (Easier, Same and Harder) for a left-handed player, and the left half
  of the card for a right-handed player. The owner accepted this (owner decision 2026-11-07; before
  the Symmetrical row, the panel covered only Same and Harder). When a panel is open, a tap outside
  the panel only closes the panel, also on the card ([§9](#9-the-menu)).
- With the menu closed, the card never touches the toolbar, the close button, the menu button or the
  board, in the four layouts (portrait and landscape, left and right hand). In landscape with the menu
  open, the toolbar and the column are at opposite sides (owner selection 2026-11-07).

### 8.4 The clock

The clock measures the time that the player uses for the current puzzle. The app does not show the
current clock during the game. Each row of the Checkpoints panel shows the clock at the time of its
save ([§9.3](#93-checkpoints-panel); owner approval 2026-11-06). A save, a Restore and a delete of a
checkpoint do not change the clock.

```mermaid
stateDiagram-v2
    direction LR
    state "On" as Run
    state "Paused" as Pause
    state "Stopped (final time recorded)" as Stop
    [*] --> Run: puzzle starts
    Run --> Pause: app closed or suspended
    Pause --> Run: app open again
    Run --> Stop: puzzle complete
    Run --> [*]: Start new game (time not kept)
    Pause --> [*]: Start new game
```

The clock operates only when the app is open. This includes the time when the manual or the statistics
screens are open.

## 9. The menu

The menu is a toolbar of the reMarkable type. It is a column of 112 px at the right edge (x 1508–1620).
For a right-handed player, it is at the left edge (x 0–112) and the close button is at the top right
([§3.1](#31-layout)).
Each button has a slot of 112 px. The icons are 40 px line icons with 3 px strokes.

| Slot | Button | Icon | Action |
|---|---|---|---|
| top 0 | Menu | Circle with a dot (bottom left: closed, top left: open) | Opens and closes the menu. |
| top 1 | Hint | Lightbulb | Opens the Hint panel ([§9.5](#95-hint-panel)). Not available on a complete puzzle (owner approval 2026-11-24). |
| top 2 | Cell colors | Paint bucket | Opens the Cell colors panel ([§10](#10-cell-colors-panel)). |
| top 3 | Settings | Gear | Opens the Settings panel ([§9.1](#91-settings-panel)). |
| top 4 | Undo | Arrow that turns to the left | [§7](#7-undo-and-redo) |
| top 5 | Redo | Arrow that turns to the right | [§7](#7-undo-and-redo) |
| top 6 | Checkpoints | Bookmark | Opens the Checkpoints panel ([§9.3](#93-checkpoints-panel)). Not available on a complete puzzle (owner approval 2026-11-06). |
| bottom 2 | Help | ? in a circle | Opens the manual ([§12](#12-manual-help)). |
| bottom 1 | Statistics | Line graph on axes | Opens the statistics ([§13](#13-statistics)). |
| bottom 0 | New game | + | Opens the New game panel ([§11](#11-new-game-panel-and-difficulty)). |

The Hint button is directly below the menu button. Before it, Cell colors, Settings, Undo, Redo and
Checkpoints were in the top slots 1 to 5: each of them moved down one slot (112 px), and each panel
starts at the new slot of its button. The bottom group did not change (owner approval 2026-11-24).

- The menu is **open by default**. When the game screen shows, the menu is open and no panel is
  open: when the app opens (a new game or a saved game), after **< Back** from the manual, from
  the statistics or from the Licenses list, and after **Start new game**. The app does not keep the menu state ([§14.3](#143-game-in-progress-kept-when-the-app-closes)).
  Exception: after a level button of the result card (**Easier**, **Same**, **Harder**), the new game
  shows with the menu closed and no panel open ([§8.3](#83-complete); owner approval 2026-11-07).
  On the other screens (manual, statistics, completed games list, Licenses list and license text), the menu is closed.
- After **< Back** from the manual, from the statistics or from the Licenses list shows the game screen, the app ignores a
  press on the toolbar (all toolbar buttons, also the menu button) and on the close button for
  **0.5 s**. A press on the board operates as usual. This is true for the left-handed and the
  right-handed layout. Reason: the e-paper screen is slow, and **< Back** is at the same position as
  the close button (left-handed) or the menu button (right-handed). Without this rule, the second tap
  of a fast double tap on **< Back** closes the app or closes the menu. A first press that the app
  ignores in this time does not remove the "?" or the x (this follows from the owner approval
  2026-11-04). A second finger on a toolbar button in this time does not operate the button, but it
  removes them, as at all other times (owner decision 2026-11-05).
- The menu and the panels do not remove the highlight. It can show while the menu or a panel is open
  ([§6.2](#62-highlights); owner approval 2026-11-07).
- The board continues to operate while the menu is open. For example, you can write a number or
  tap a number to make a highlight. With the menu open and no panel, a refused tap shows the x
  ([§6.1](#61-automatic-pencil-mark-hiding); owner approval 2026-11-04).
- When a panel is open, a tap outside the panel only closes the panel. The tap has no other effect,
  also when it is on the board. Thus it makes no x. Exception: on a complete puzzle, a tap on the gray
  bookmark or on the gray lightbulb changes nothing, and the open panel stays open
  ([§9.3](#93-checkpoints-panel), approved prototype 2026-11-06; [§9.5](#95-hint-panel), owner approval
  2026-11-24).
- A finger can stay on a control while the pen does a refused tap. When that finger lifts, the release
  of a control that does an action removes the x. Thus an open panel
  never shows an x, an undo that removes the peer number never leaves an x, and a mark never shows
  under an x. The release removes only the x, not a "?" in a different cell (this follows from the
  owner approval 2026-11-04).
- When the menu is open, the **close button** shows at the top left (at the top right for a
  right-handed player, [§3.1](#31-layout)). When no panel is open, a tap of the pen or of its eraser
  end on it closes the app. The app then shows the launcher ([§14.4](#144-launcher)). A finger press on
  it does not operate it: the press only removes the "?" and the x, as each press does, and the app
  stays open. Reason: a hand on the screen must not close the app (owner approval 2026-11-06). When a
  panel is open, a tap of the pen or of a finger on it only closes the panel (owner decision 2026-11-02).
- When a panel is open, its button is white on a black square. The panel touches the button. The
  pop-up menus of the device do the same.
- A finger operates the menu buttons, the panels, the dialogs and the screen buttons while the app
  is open. There are three exceptions. A finger does not close the app with the close button (above).
  When a dialog shows, only its two buttons operate ([§9.2](#92-updates)). A second finger, while the first finger moves or presses (an event less
  than 0.15 s before), operates no item, but it removes the "?" (owner decision 2026-11-02) and the x
  (owner approval 2026-11-04). It does not remove a highlight (owner approval 2026-11-07).
- A touch that starts less than 150 ms after a pen lift operates no item, and a finger press does not
  read waiting ink. A control that a finger operates reads waiting ink at its release, on the control
  ([§5.1](#51-rules); owner approval 2026-11-07).
- A touch for which the app does not get a release (for example a palm touch that the system
  cancels) does not stop the next touches. The app forgets that touch when a new press with the same
  touch id starts, or when a new touch starts and that touch has had no event for 0.15 s.

```mermaid
stateDiagram-v2
    direction LR
    state "Menu closed" as Closed
    state "Menu open" as Open
    state "Cell colors panel" as Colors
    state "Settings panel" as SettingsP
    state "New game panel" as NewGame
    state "Checkpoints panel" as Checkpoints
    state "Hint panel" as Hint
    [*] --> Open: start the app
    Closed --> Open: tap the menu button
    Open --> Closed: tap the menu button
    Open --> Closed: level button of the result card (new game)
    Closed --> Closed: level button of the result card (new game)
    Open --> Colors: tap the paint bucket
    Colors --> Open: tap the paint bucket again or tap outside the panel
    Open --> NewGame: tap +
    NewGame --> Open: tap + again or tap outside the panel
    NewGame --> Open: Start new game
    Colors --> NewGame: tap +
    NewGame --> Colors: tap the paint bucket
    Open --> SettingsP: tap the gear
    SettingsP --> Open: tap the gear again or tap outside the panel
    SettingsP --> Colors: tap the paint bucket
    SettingsP --> NewGame: tap +
    Colors --> SettingsP: tap the gear
    NewGame --> SettingsP: tap the gear
    Open --> Checkpoints: tap the bookmark (game in progress)
    Checkpoints --> Open: tap the bookmark again, tap outside the panel, or tap undo or redo
    Checkpoints --> Colors: tap the paint bucket
    Checkpoints --> SettingsP: tap the gear
    Checkpoints --> NewGame: tap +
    Colors --> Checkpoints: tap the bookmark (game in progress)
    SettingsP --> Checkpoints: tap the bookmark (game in progress)
    NewGame --> Checkpoints: tap the bookmark (game in progress)
    Open --> Hint: tap the lightbulb (game in progress)
    Hint --> Open: tap the lightbulb again or tap outside the panel
    Hint --> Hint: Reveal one number (the puzzle is not complete)
    Hint --> Open: Reveal one number completes the puzzle
    Hint --> Colors: tap the paint bucket
    Hint --> SettingsP: tap the gear
    Hint --> NewGame: tap +
    Hint --> Checkpoints: tap the bookmark
    Colors --> Hint: tap the lightbulb (game in progress)
    SettingsP --> Hint: tap the lightbulb (game in progress)
    NewGame --> Hint: tap the lightbulb (game in progress)
    Checkpoints --> Hint: tap the lightbulb
    Open --> Manual: Help
    Open --> Statistics: Statistics
    Open --> [*]: close button (close the app)
    state "Manual" as Manual
    state "Statistics" as Statistics
    Manual --> Open: < Back
    Statistics --> Open: < Back
    Open --> Licenses: Settings panel, Third-party licenses
    state "Licenses list" as Licenses
    Licenses --> Open: < Back
```

Images: [`screen-toolbar.png`](images/pro/screen-toolbar.png) (menu open, new game, undo and redo gray),
[`screen-completed-menu.png`](images/pro/screen-completed-menu.png) (menu open, complete puzzle, the
lightbulb, undo, redo and the bookmark gray), [`manual-menu.png`](images/pro/manual-menu.png).

### 9.1 Settings panel

The gear (top slot 3, y 336–447; before the Hint button: top slot 2, owner approval 2026-11-24) opens
the Settings panel. The panel is next to the gear, its top aligns with
the button (y 336), it is 400 px wide (x 1108–1507 for a left-handed player in portrait) and it has a 2 px
border. The Settings panel does not have the width of the Cell colors panel (owner approval 2026-11-04 and 2026-11-05).
It has five rows of 112 px with a 2 px line between them. The first three rows each have a name
(reMarkable Sans Medium, 25 px) and a switch at the right. The name in the third row has two lines of
text: **Color completed** and **groups** (owner approval 2026-11-04 and 2026-11-05). The fourth row
shows the version of the app. The fifth row is **Third-party licenses** ([§9.4](#94-third-party-licenses)).
A stable build (`v<version>`) and a preview build (`pre-<sha>`) have a sixth row for updates
([§9.2](#92-updates)).

| Row | Default | When the switch is off |
|---|---|---|
| **Highlight numbers** | On | A tap on a number does not make a highlight. A highlight that shows goes in the redraw of the change ([§6.2](#62-highlights); owner approval 2026-11-07). The highlight of the numbers that a hint reveals does not change: it shows also when the switch is off ([§9.5](#95-hint-panel); owner approval 2026-11-24). |
| **Hide pencil marks automatically** | On | All pencil marks of the empty cells show, also the digits that are numbers in the peers ([§6.1](#61-automatic-pencil-mark-hiding)). A tap on each micro-cell adds or removes its mark, and no x shows. |
| **Color completed groups** | On | No cell gets the completed color ([§6.4](#64-completed-groups)). A starting number keeps its starting color. The Completed groups section of the Cell colors panel stays operative, and its color stays not available for the other sections (owner approval 2026-11-04 and 2026-11-05). |

- A tap on a row changes its switch immediately. The panel stays open.
- The version row has the name **Version** (reMarkable Sans Medium, 25 px, black) at the left. The
  version is at the right, 33 px from the right edge of the panel (reMarkable Sans Regular, 25 px,
  black; owner decision 2026-10-31). A release build shows the version of its GitHub release (`pre-<sha>` or `v<version>`,
  with the version of Cargo.toml). A development install with a name for the change shows
  `dev/<name>`, for example `dev/update-icons` (owner decision 2026-11-05). All other builds show `dev`. A tap on the version row has no effect, and the panel stays open
  (owner decision 2026-10-26).
- A change of a switch does not change the numbers or the marks and is not a part of undo. When the
  highlight switch goes off, the highlight that shows goes in that redraw (owner approval 2026-11-07). The hiding switch changes immediately which
  pencil marks show. The completed-groups switch changes the colors of the board immediately. It also
  operates in the panel of a completed game, but a completed game shows no completed color
  ([§6.4](#64-completed-groups); owner approval 2026-11-04 and 2026-11-05). Changes that are already in the undo history do not change.
- The app keeps the switches when you close the app ([§14.2](#142-settings-kept-when-the-app-closes)).
- A switch that is on is a black track with a white knob at the right. A switch that is off is a white
  track with a black border and a black knob at the left. The track is 72×36 px with a 3 px border, and
  the knob has a diameter of 28 px. The switch ends 33 px from the right edge of the panel.
- While the panel is open, the gear is white on a black square (as the button of each panel).
- The switches are in a panel, and a highlight can show while the panel is open (owner approval 2026-11-07). When the
  highlight switch goes on, no highlight shows until the next tap on a number. A change of the hiding
  switch changes only which marks show ([§6.1](#61-automatic-pencil-mark-hiding)). It does not change the marks.
- The Highlighted numbers color stays available in the Cell colors panel when highlights are off.

Image: [`settings-menu.png`](images/pro/settings-menu.png).

### 9.2 Updates

A stable build (version `v<major>.<minor>.<patch>`) looks for a newer stable release on GitHub and
installs it when the user taps a button (owner decision 2026-10-27). A preview build (`pre-` and 7 to
40 lowercase hexadecimal digits; owner decision 2026-11-10) also looks for updates and has the update row. Only a `dev` or `dev/<name>` build (and each
other version name) does not look for updates and does not have the update row (owner decision
2026-11-01).

**Look for an update.** The app reads two files of the latest stable release:

- `https://github.com/garbles/sudoku/releases/latest/download/version.json`:
  `{"version": "v<version>", "url": "<archive URL>", "sha256": "<checksum of the archive>"}` (owner
  approval 2026-11-12). A release has no ink patch file. A release from 2026-11-01 to this decision
  also has `patch_url` and `patch_sha256`, for the separate ink patch file `sudoku-penregion.qmd`
  ([§14.4](#144-launcher)). The app does not use these two fields, and it installs no ink patch. The
  installer still uses them when the user selects such a release ([§14.6](#146-installer); owner
  decision 2026-11-12).
- `https://github.com/garbles/sudoku/releases/latest/download/version.json.sig`: the ed25519
  signature (64 bytes) of the bytes of `version.json`.

The app has the public key in its program. It uses `version.json` only when the signature is
correct. An update is available only when the version in `version.json` is newer than the version of
the app (compare major, then minor, then patch). A version that is the same or older is not an update.
A preview build cannot compare its name with a version. Thus for a preview build, each stable
release is an update, also a stable release that is older than the preview (owner decision
2026-11-01). The app does not look for preview releases.

- The app looks for an update automatically only when it opens. After that, it looks for an update
  only when the user taps the button **Check for updates** (owner decision 2026-10-31).
- If the app cannot get or examine the two files (for example, Wi-Fi is off), it does not try again
  automatically. The user can tap **Check for updates**.
- The request runs in the background. It never stops the game or the input.
- The app does not keep the result when it closes.

**Caution icon.** When an update is available, and at each start of a stable or preview build while
the update is not complete (below; owner decision 2026-11-12), the gear has a caution icon at its top right: a red
(`#D62D20`) circle with a radius of 10 px and a white border of 3 px, with a white "!" in it. The
center of the circle is 16 px to the right of and 16 px above the center of the gear. The icon
stays until the app closes (also while the update installs and after it is installed, and while the
row shows the button **Restart interface**). A `dev` build never has it. Image:
[`screen-toolbar-update.png`](images/pro/screen-toolbar-update.png).

**Update row.** The sixth row of the Settings panel has the same height, lines and border as the
other rows. It shows one of these:

| State | Row |
|---|---|
| An attempt is not complete (when the app opens, or after a tap on **Check for updates**) | "Looking for updates..." |
| The attempts failed, and no attempt was successful | The button **Check for updates** |
| No update is available, and the attempt was complete while the Settings panel was open | "Sudoku is up to date", until the panel closes |
| No update is available (all other cases) | The button **Check for updates** |
| An update is available | The button **Update to v\<version\>** |
| The update installs | "Installing update..." |
| The installation failed | "Update failed" for 3 seconds, then the button again |
| The update is installed | "Restart Sudoku to update" |
| The update is not complete (below): the app runs in the external mode, and its app folder has the frontend files | The button **Restart interface**, at each start in this state and for the full run. The row shows no other state: the app offers and installs no update in this state (owner decision 2026-11-12) |

- The text of a state is reMarkable Sans Regular, 25 px, `gray25` (owner request 2026-11-07), at the left (33 px from the left
  edge of the panel). The baseline is 65 px below the top of the row.
- The two buttons have a black border of 2 px. They are 33 px from the left and the right edges of
  the panel, and from 22 px to 90 px below the top of the row. Each has an icon at the left (3 px
  round strokes, approximately 28 px), with its center 40 px from the left edge of the button. The
  text (reMarkable Sans Medium, 25 px, black) starts 72 px from the left edge of the button.
  - **Update to v\<version\>** has an update icon: a down arrow into a tray. Image:
    [`settings-update.png`](images/pro/settings-update.png).
  - **Check for updates** has a circular arrow: an arc with a radius of 12 px, clockwise from the
    upper right (330 degrees, where 0 degrees is the right) through the bottom and the left to the
    top, with the gap at the upper right. A straight line continues the arc to the tip of an arrow
    head, 5 px to the right of the top. The head points to the right: two 7 px strokes, 45 degrees to
    each side of the line back from its tip. Image:
    [`settings-check-updates.png`](images/pro/settings-check-updates.png).
- A tap on **Update to v\<version\>** starts the installation. A tap on **Check for updates** starts
  one attempt, and the row shows "Looking for updates..." until the attempt is complete. If the
  attempt finds no update, the row shows "Sudoku is up to date" until the Settings panel closes
  (owner decision 2026-10-31). When the panel opens again, the row shows **Check for updates**.
  Image: [`settings-up-to-date.png`](images/pro/settings-up-to-date.png). A tap on
  the row in a different state, or next to the button, has no effect. The panel stays open, and the
  game does not change.
- A later successful attempt changes the row only from "Looking for updates...", **Check for
  updates** or **Update to v\<version\>**. A failed attempt does not remove an earlier result. After
  a failed attempt, the row shows the button that it showed before the attempt (**Check for
  updates** if no attempt was successful).
- "Restart Sudoku to update" is only a text. The user closes the app and opens it again from
  AppLoad. Then the new version operates (owner decision 2026-11-01). In the frontend mode, this is
  true only if AppLoad reads `resources.rcc` and starts `backend/entry` at each open of the app: the
  device test of this is pending (DECISIONS.md, 2026-11-12).
- **Restart interface** has the same design as the other two buttons. Its icon is a power symbol:
  an arc with a radius of 12 px, with a gap at the top (from 300 degrees clockwise to 240 degrees),
  and a line from 15 px to 3 px above the center. Image:
  [`settings-restart.png`](images/pro/settings-restart.png). The button shows at each start of the
  app while the update is not complete (below), from the start until the app closes. AppLoad reads
  the manifests of the apps only when the interface starts and when the user taps **Reload** in the
  AppLoad menu, thus the reMarkable interface must start again (`/home/root/xovi/start`). A restart
  of the tablet is not sufficient, because it stops xovi ([§14.6](#146-installer)). A tap on the
  button does the same as **Restart** in the restart dialog (below), with no dialog (owner decision
  2026-11-12; before: the button showed after an installation that replaced the ink patch).

**Restart dialog** (owner decision 2026-11-12; before: owner decision 2026-11-01, the dialog showed
when an installation replaced the ink patch). The dialog shows when the app starts and the update is
not complete (below: the app runs in the external mode, and its app folder has the frontend files).
It shows only at the first start in this state: when the dialog shows, the app saves that it showed
it ([§14.2](#142-settings-kept-when-the-app-closes)). At a later start in this state, no dialog
shows, and only the update row shows the button **Restart interface**. At a start in the
frontend mode, the app sets `restart_dialog_shown` to false and saves it. Thus the dialog can show again if this state comes back
(owner decision 2026-11-12). A `dev` build has no update row ([§9.1](#91-settings-panel)): it shows
the dialog at the first start in this state, and it has no button and no caution icon. The dialog shows over the game screen,
which the app shows at each start ([§14.3](#143-game-in-progress-kept-when-the-app-closes)). It has
the same design and position as the delete dialogs of the statistics ([§13](#13-statistics)):

- Title: "Restart the interface?". Text, two lines: "The update is not complete. To complete it," and
  "the reMarkable interface must start again." (owner decision 2026-11-12; before: "The update has a
  new ink patch. To use it," on the first line).
- Buttons: **Later** (black on white, left) and **Restart** (white on black, right).
- Before the dialog shows, the app reads the waiting ink. The highlight, the "?" and the x go away
  (the x: owner approval 2026-11-04). The highlight does not come back after **Later** (owner approval 2026-11-07). A pen or
  a finger that is on the screen has no more effect. At the start of the app, no ink waits and the
  board shows no highlight, no "?" and no x; these rules did not change (owner decision 2026-11-12:
  the same rules as before).
- While the dialog shows, only its two buttons operate (with the pen or a finger). All other taps
  and strokes have no effect.
- **Later** closes the dialog. The update row shows the button **Restart interface**.
- **Restart** saves the game. Then the app runs `/home/root/xovi/start` in a systemd unit of its own
  (`systemd-run`), because the stop of xochitl stops all processes of the xochitl service. The
  interface starts again with xovi. After that start, AppLoad reads the new manifest, and the next
  open of Sudoku from AppLoad uses the frontend ([§14.4](#144-launcher)). If the app cannot start the
  script, the dialog closes, and the row shows the button **Restart interface**.

Images: [`update-restart.png`](images/pro/update-restart.png) (the dialog),
[`settings-restart.png`](images/pro/settings-restart.png) (the button after **Later**).

**Installation.** The app runs as root. Thus it installs only an archive that agrees with the signed
`version.json`. The app installs no ink patch (owner decision 2026-11-12):

1. The app downloads the archive to `update/` in the data folder ([§14](#14-data-that-the-app-keeps)),
   not to `/tmp`.
2. The SHA-256 checksum of the archive must be equal to `sha256` in `version.json`. The app examines
   the checksum before it changes a file.
3. The app extracts the archive in `update/`. The archive must have the folder `sudoku/` with the
   program `sudoku` and `external.manifest.json`. An archive that has `manifest.json` must also have
   `resources.rcc` and `backend/entry` ([§14.4](#144-launcher)). Thus the app accepts the
   archive of a release before 2026-11-12, which has no frontend files. The archive must
   not have links, or paths that go out of the folder. The app sets the executable mode of `sudoku`
   and, if the archive has it, of `backend/entry`.
4. The app moves the new folder next to the AppLoad folder of the app as `sudoku.new`. When the two
   folders are on different file systems, the move is a copy, and the copy includes the subfolder
   `backend/`. Then it renames the app folder to `sudoku.old` and `sudoku.new` to the app folder. If
   the second rename fails, the app renames `sudoku.old` back. The app never writes over the files of
   the app that operates. The program that operates continues with its old files.
5. The app deletes `sudoku.old` and `update/`. When the app opens, it also deletes a `sudoku.old`,
   a `sudoku.new` and an `update/` that stay from an earlier installation.

If a step from 1 to 4 fails, the app folder does not change, and the row shows "Update failed". The
update does not examine the version of AppLoad: only the installer does
([§14.6](#146-installer); owner decision 2026-11-12).

**An update from a release before 2026-11-12** (owner decision 2026-11-12). The program of that
release installs the archive: the archive has `external.manifest.json`, and `backend/entry` has its
executable mode in the archive. Known limit: the program of an old release copies no subfolder when
the update folder and the app folder are on different file systems. Then that program shows "Update
failed", and the app folder does not change (not examined on a tablet; on the tablet the two folders
are on the same file system). AppLoad keeps the old manifest until the interface starts again or
the user taps **Reload** in the AppLoad menu. Thus the new program first runs in the external mode
([§14.4](#144-launcher)), with the old ink patch that is on the tablet. **The update is not
complete** in this state: the app runs in the external mode, and its app folder has the frontend
files. Then the restart dialog shows (above), the update row shows the button **Restart
interface**, and the gear has the caution icon. After the interface starts again, AppLoad reads the new manifest, and the next open of
Sudoku uses the frontend. In the frontend mode, the app deletes the old ink patch, its stamp file and
`/tmp/sudoku-pen-region`.

**An update to a release before 2026-11-12** (owner decision 2026-11-12: accepted, no rule). A
preview build with the frontend still offers an older stable release (above). The archive of that
release has no `manifest.json` and no other frontend files, and the app installs it. After that
update, the app does not open until the user taps **Reload** in the AppLoad menu, or the interface
starts again. The first release with the frontend must be a stable release soon.

### 9.3 Checkpoints panel

A **checkpoint** is a copy of all numbers, all pencil marks and the clock of the game at one time. The
player can save the board, continue, and later put the board back as one new action. The owner approved
this section on the tablet (prototype, 2026-11-06), with the exception of the items that give a
different source. Images: [`checkpoints-menu.png`](images/pro/checkpoints-menu.png) (rows),
[`checkpoints-menu-empty.png`](images/pro/checkpoints-menu-empty.png) (no checkpoint),
[`checkpoints-menu-current.png`](images/pro/checkpoints-menu-current.png) (a row with "Current"),
[`checkpoints-menu-landscape.png`](images/pro/checkpoints-menu-landscape.png),
[`checkpoints-menu-right-handed.png`](images/pro/checkpoints-menu-right-handed.png),
[`screen-completed-menu.png`](images/pro/screen-completed-menu.png) (the gray bookmark).

**The button.** The bookmark is in top slot 6 (y 672–783), below redo (before the Hint button: top
slot 5, y 560–671; owner approval 2026-11-24). All y values of this section moved down by 112 px with it. It goes on the icon sheet.
[§15](#15-visual-specification) gives its shape.

- In a game in progress, the icon is black. A tap opens the panel. A second tap closes it.
- While the panel is open, the slot is black and the icon is white, as the other panel buttons.
- On a complete puzzle, the icon is `gray70`, a tap has no effect and the panel cannot be open (owner
  decision 2026-11-06). The tap changes nothing also when a different panel is open: that panel stays
  open. This and the gray lightbulb ([§9.5](#95-hint-panel)) are the only exceptions to the rule that a tap on a toolbar button that is not a panel button
  closes the open panel ([§9](#9-the-menu); approved prototype 2026-11-06). If a tap on the button reads waiting ink and that ink completes the puzzle, the
  panel does not open.

**The panel.** The panel touches the toolbar and is 600 px wide. Its top is at y 672 in all layouts of the Paper Pro. It
is white and has a 2 px black border, as the Settings panel.

| Layout | x range |
|---|---|
| Left-handed, portrait | 908–1507 |
| Left-handed, landscape | 1448–2047 |
| Right-handed, portrait and landscape | 112–711 |

The values below are for a left-handed player in portrait. In the other layouts, the contents have the
same order and move with the panel.

- **Save row**, y 672–783. A plus icon with its center at (966, 728). The text "Save checkpoint",
  reMarkable Sans Medium 28 px, x 1008, baseline y 737. A line of 2 px at y 782–783. The tap area is the
  full row. The icon and the text are black when a save is available. Else they are `gray70` and the row
  has no effect.
- **No checkpoint.** The panel ends at y 976. Two lines of text have their center at x 1207: "No
  checkpoints" (Regular 28 px, `gray25`, baseline y 872) and "Save the board before a difficult guess."
  (Regular 25 px, `gray25`, baseline y 912; owner request 2026-11-07).
- **Checkpoint rows.** The newest is first. There are at most 4 rows (owner decision 2026-11-10: on all
  tablets, so that the panel also fits on a smaller screen), and each row is 180 px high. Row i
  has its top at y0 = 784 + 180 i. The panel ends at y 784 + 180 n (y 1504 with 4 rows). Each row below
  the first has a line of 2 px at y0-2 to y0-1. A row has no title and no name.

Each checkpoint row has these items:

| Item | Position and size | Content |
|---|---|---|
| Small board | Origin (926, y0+14). Cells of 17 px: 153 px, 155 px with the outer lines. | The board of the checkpoint (below). |
| Text | x 1098, Regular 25 px, `gray25`. Baselines y0+81 and y0+115. | "\<clock\> played" (the format of [§8.3](#83-complete), the clock at the save) and "\<n\> of 81 cells" (n counts all filled cells, also the starting numbers). |
| Button | x 1289–1429, y y0+55 to y0+125 (these pixels are included). Text center x 1359, baseline y0+99, Medium 25 px. | **Restore**: white, 2 px black border, black text. **Current**: black, white text, when the numbers and all marks of the board are the same as the checkpoint. |
| Bin | The icon of the games list, center (1468, y0+90). Tap area x 1441–1507, the full row height. | Deletes the checkpoint. The 11 px between the button and this area operate nothing. |

The small board:

- Each filled cell has a background of 17×17 px and a digit: Regular 14 px, center x at cell + 8.5,
  baseline at cell + 14. The color of the digit is the same as on the board.
- The background is the first rule that applies: clash color, completed color (with the same switch and
  color rules as the board, [§6.4](#64-completed-groups)), starting color, white. The small board shows
  no highlight. It never shows the color of a revealed number or of the revealed incorrect number
  ([§9.5](#95-hint-panel); owner approval 2026-11-24): an incorrect number that does not clash has no clash color
  there.
- Each visible pencil mark of an empty cell has a dot of 2×2 px, `gray25` (owner request 2026-11-07), at (cell x + 3 + 5 × ((d-1) mod 3),
  cell y + 3 + 5 × ((d-1) div 3)). The rule for a visible mark is the same as on the board, with the
  setting "Hide pencil marks automatically" ([§6.1](#61-automatic-pencil-mark-hiding)).
- The lines are 1 px `gray60` between the cells, and 2 px black at the box borders and the outside.

**Other taps.**

- A tap in the panel on no control has no effect.
- A tap outside the panel closes the panel ([§9](#9-the-menu)).
- A tap on undo or redo with this panel open only closes the panel. A second tap does the undo or the
  redo (owner decision 2026-11-06: keep two taps).
- The bookmark, the lightbulb, the paint bucket, the gear and the + change the panel, as for the other panels.
- The eraser and a finger operate the panel in the same way as the pen, as the other panels.
- A release of a control in this panel reads waiting ink with the same rules as the other controls.

**Save.** A save is available when all of these are true: the game is in progress, there are fewer than
4 checkpoints, and no checkpoint has the same numbers and marks as the board. A save keeps the numbers,
the marks and the clock as the newest checkpoint. It does not change the board, the undo and redo history
or the clock. The app saves the game file.

**Restore.** A tap on **Restore** replaces all numbers and all marks with those of the checkpoint, as one
new item of the undo history ([§7](#7-undo-and-redo)). It removes the redo history. Undo returns the board
as it was, and redo applies it again, also after the delete of the checkpoint. The clock, the list and the
panel do not change, thus the panel stays open. A tap on **Current** has no effect and does not remove the
redo history. A Restore does not change the hint count. A Restore that changes the board removes the
highlight of the revealed numbers, and it can remove the revealed incorrect number ([§9.5](#95-hint-panel); owner
approval 2026-11-24). A save and a delete of a checkpoint change none of these.

The comparison uses all marks, also the marks that do not show ([§6.1](#61-automatic-pencil-mark-hiding)).
Thus a difference only in hidden marks shows **Restore**, and that Restore adds an undo item with no
visible change (review finding 2026-11-06).

**Delete.** A tap on the bin removes that checkpoint at once, with no dialog and no undo. The board, the
undo and redo history and the clock do not change. The app saves the game file.

**Guard after a delete** (owner decision 2026-11-06). For 0.5 s after a delete, with this panel open, a
press in the area of the panel at its maximum size changes nothing, except that it removes the "?" and the x (QST-4, MRK-15) (portrait: x 908–1507, y 672–1504; in
the other layouts, the x range of the table above and the same y range). Thus the second tap of a fast
double tap does not delete the row that moved up, and it does not close the panel. A press out of that
area and on the toolbar operates as usual.

**The list.**

- The list has 0 to 4 checkpoints, all with different boards, the newest first. The clock of each
  checkpoint is at most the clock of the next newer checkpoint and at most the clock of the game (review
  finding 2026-11-06).
- A new game removes all checkpoints. The checkpoints stay when the app closes and opens, in the saved
  game ([§14.3](#143-game-in-progress-kept-when-the-app-closes)). A game that an earlier version saved has
  no checkpoints. An earlier version allowed 5 checkpoints: when the app opens a saved game with more
  than 4 checkpoints, it keeps the 4 newest and removes the others before it examines the game. The
  game stays, and the other saved values do not change (owner decision 2026-11-10).
- Each change of the list causes a redraw, also a save and a delete in one wake (review finding
  2026-11-06).
- Each change of the list stops the other pen or finger gesture. Thus a release never operates a different
  checkpoint, for example when a finger stays on a control while the pen operates a different control
  (review finding 2026-11-06).
- The panel does not cover a toolbar button, the close button or the meter in any layout. It is not
  available on a complete puzzle, thus it never covers the result card ([§8.3](#83-complete)).
  The panel never has waiting ink or a stroke in progress (review finding 2026-11-06).

**Validity at load** (review finding 2026-11-06). The app examines each checkpoint and each board of a
Restore item in the undo and redo history when it reads the saved game:

- Each value is 0 to 9. The starting cells equal the solution and have no marks. The other marks are in 1
  to 9. The board is not solved.
- For a Restore item, the board before equals the board at that point of the history, and the board before
  is different from the board after.
- A checkpoint on a complete game is permitted. It stays in the file until a new game.
- A file that breaks these rules is incorrect saved data, as for the other rules of the saved game (PER-5):
  the app makes a new game.

### 9.4 Third-party licenses

The app shows the third-party components that the tablet program contains, and their licenses (owner
request 2026-11-07).

- **Data.** `scripts/licenses.py` makes `assets/licenses.json` from `cargo metadata` for the tablet
  target (`aarch64-unknown-linux-musl`). It starts at the crate of the app and follows only the normal
  dependencies. It does not follow the build dependencies, the dev dependencies and the proc-macro
  crates, because their code is not in the program. For each crate, the file keeps the name, the
  version, the SPDX license expression and the text of each license file of the package (`LICENSE*`,
  `LICENCE*`, `COPYING*`, `NOTICE*`, `UNLICENSE*`). A crate with no license file gets one sentence with
  the license of its Cargo.toml and its authors. The file also has two entries with no crate: the SQLite
  source in `libsqlite3-sys` (public domain, the version from `sqlite3.h`) and the UJI Pen Characters data
  of the recognizer (CC BY 4.0, [assets/README.md](assets/README.md)). The entries are in alphabetical
  order (no difference between capital and small letters), then in the order of the versions. The app
  contains the file. When `Cargo.lock` changes, run `python3 scripts/licenses.py`. A test fails when the
  file does not agree with `cargo metadata` (`--check`).
- **Settings row.** The fifth row of the Settings panel has the name **Third-party licenses**
  (reMarkable Sans Medium, 25 px, black) and a › (the icon of **All completed games**) with its center
  45 px from the right edge of the panel. A tap with the pen or a finger opens the Licenses list at
  page 1. The menu closes.
- **Licenses list.** The page units of the analytics screens ([§13](#13-statistics)). **< Back** and
  the title **Licenses**, then the `gray25` text "The app contains these open source components." Each
  row (97 units) has the name of the entry (Medium, 32) and its version (Regular, 30, `gray25`, at the
  right), and a › at the right end. The row does not show the license (owner decision 2026-11-07).
  Each page shows 14 rows in portrait and 9 rows in landscape (20 in portrait on the Move,
  [§1.1](#11-paper-pro-move)). The ‹ › arrows and a finger swipe change
  the page. A tap on a row opens its license text at page 1. **< Back** shows the game with the menu open
  and no panel, and the toolbar ignores a press for 0.5 s ([§9](#9-the-menu)).
- **License text.** The title is the name of the entry. Below it is the line "Version <version> ·
  <license>" (Regular, 30, `gray25`; owner request 2026-11-07). In the license expression, each ` OR ` shows as ` / `, for example
  `MIT / Apache-2.0` (owner decision 2026-11-07). `AND` and `WITH` do not change. Then, for each license
  file: its name (Medium, 28), an empty line, and its text (Regular, 25), with lines of 36 units. A line
  of more than 80 characters breaks at the last space before the limit (or at the limit if there is no
  space). Each page shows 40 lines in portrait and 27 lines in landscape (57 in portrait on the Move,
  [§1.1](#11-paper-pro-move)). The ‹ › arrows and a finger
  swipe change the page. **< Back** shows the Licenses list at the same page.
- A turn of the tablet keeps the first entry (list) or the first line (text) of the page on the new
  page. The app does not keep the state of these screens: after a close, it starts on the game.

Images: [`licenses.png`](images/pro/licenses.png) (the first page of the list) and
[`licenses-text.png`](images/pro/licenses-text.png) (the first page of the UJI Pen Characters text), and
their landscape versions.

### 9.5 Hint panel

A **hint** reveals one number of the solution, or it shows one incorrect number of the player. The
owner approved this section on the tablet (dev build `dev/hint-panel`, 2026-11-24), with the exception
of the items that give a different source. Images: [`hint-menu.png`](images/pro/hint-menu.png) (a
hint is available), [`hint-menu-revealed.png`](images/pro/hint-menu-revealed.png) (two revealed
numbers, the count on the button), [`hint-menu-incorrect.png`](images/pro/hint-menu-incorrect.png)
(a revealed incorrect number), [`hint-menu-clash.png`](images/pro/hint-menu-clash.png) (numbers clash),
[`hint-menu-landscape.png`](images/pro/hint-menu-landscape.png),
[`hint-menu-right-handed.png`](images/pro/hint-menu-right-handed.png),
[`screen-completed-hints.png`](images/pro/screen-completed-hints.png) (the result card with the hint
count; in landscape [`screen-completed-hints-landscape.png`](images/pro/screen-completed-hints-landscape.png) and
[`screen-completed-hints-landscape-right-handed.png`](images/pro/screen-completed-hints-landscape-right-handed.png)),
[`screen-completed-menu.png`](images/pro/screen-completed-menu.png) (the gray lightbulb).

**The button.** The lightbulb is in top slot 1 (y 112–223), directly below the menu button. It goes on
the icon sheet. [§15](#15-visual-specification) gives the icon.

- In a game in progress, the icon is black. A tap opens the panel. A second tap closes it.
- While the panel is open, the slot is black and the icon is white, as the other panel buttons.
- On a complete puzzle, the icon is `gray70`, a tap on it changes nothing and the panel cannot be
  open. The tap changes nothing also when a different panel is open: that panel stays open. This is
  the same rule as the gray bookmark ([§9.3](#93-checkpoints-panel)).
- After an incorrect number is revealed and the panel closes, the button stays normal (black, not
  gray).
- **The count on the button.** When the menu is open and the game has 1 or more hints, the hint count
  shows at the bottom right of the lightbulb, in the slot: reMarkable Sans Medium 24 px. Its left is
  18.5 px right of the center of the icon (the center of the slot) and the top of its digits is 8.5 px
  below that center. On the Paper Pro this is 74 px and 64 px from the slot origin (x 1582, y 176 in
  portrait for a left-handed player). The digits are 17 px high, thus the baseline is 81 px below the
  top of the slot (y 193). The position comes from the icon, thus the count has the same distance to the lightbulb on
  the Move, which has a smaller slot ([§1.1](#11-paper-pro-move)). The count has the color of the
  icon: black, white on the black slot while the panel is open, and `gray70` on a complete puzzle.
  With 0 hints, no number shows. Above 99, the button shows "99+", and the text stays 4 px or more
  inside the slot. The game keeps the true count.

**The panel.** The panel touches the toolbar. Its top is at the top of slot 1 (y 112). It is white and
has a 2 px black border, as the Checkpoints panel. A black line of 2 px is below the first row, at the
panel top + 112 to + 113 (y 224–225): the row is y 112–223, and the box starts at y 226. Thus the panel
height is 112 + 2 + the box height. (In the Checkpoints panel, the line is the last 2 px of the Save row.)

| Layout | x range | Width | Text inset |
|---|---|---|---|
| Left-handed, portrait | 1008–1507 | 500 px | 34 px |
| Right-handed, portrait | 112–611 | 500 px | 34 px |
| Left-handed, landscape | 1656–2047 | 392 px | 20 px |
| Right-handed, landscape | 112–503 | 392 px | 20 px |

- In portrait the panel is above the board (the board starts at y 395) and covers no cell.
- In landscape the width is the widest line, "Incorrect number revealed" (350 px), plus the inset of
  20 px at each side, plus 2 px. The panel covers a part of the cells of rows 1 and 2 of one edge
  column of the board: approximately 101 px of the 147 px of a cell on the Paper Pro. On the
  Move it covers approximately 7 px of the cells of rows 1 to 3 ([§1.1](#11-paper-pro-move)). The owner accepted this (owner decision 2026-11-24).
- All text is on one line in the two orientations.
- **Row** (the first row, 112 px high). The lightbulb icon has its center 20 px after the inset. The
  text **"Reveal one number"** (Medium 28 px, the size of "Save checkpoint") starts 62 px after the
  inset, on the baseline of a panel row (the baseline of "Save checkpoint",
  [§9.3](#93-checkpoints-panel)). The tap area is the full row. For a left-handed player in portrait:
  the icon center is (1062, 168), and the text starts at x 1104 with its baseline at y 177. In
  landscape: the icon center is at x 1696, the text starts at x 1738 and the box text at x 1676.
- **Box** (below the line). It is not a control. Its first baseline is 50 px below the top of the box
  (y 276; the second line y 313), and its text starts at the inset. The box shows the state of the row:

| State | Row | Box | Box height | Panel height |
|---|---|---|---|---|
| **Available** | Black. A tap makes a request. | "N hints used" ("0 hints used", "1 hint used"), Regular 28 px, `gray25` | 84 px | 198 px |
| **Incorrect** | `gray70` (icon and text). A tap changes nothing. | "Incorrect number revealed" (Medium 28 px, black). Then "Erase it to continue." (Regular 25 px, `gray25`), with its baseline 37 px lower. | 122 px | 236 px |
| **Clash** | `gray70` (icon and text). A tap changes nothing. | "Numbers clash" (Medium 28 px, black). Then "Erase one to continue." (Regular 25 px, `gray25`), with its baseline 37 px lower. | 122 px | 236 px |

**The state of the row.** The state is the first rule that applies:

1. **Clash**: a cell of the board clashes ([§6.3](#63-clashes)).
2. **Incorrect**: an incorrect number is revealed (below).
3. **Available**: all other boards.

Before a request, the row is black also when the board has an incorrect number with no clash: the app
tells nothing about an incorrect number until the player asks. If the player adds a clash while an
incorrect number is revealed, the box shows "Numbers clash", and the revealed cell keeps the clash
color. When the clash goes, the box shows "Incorrect number revealed" again.

```mermaid
stateDiagram-v2
    direction LR
    state "Available (row black)" as Available
    state "Incorrect (row gray)" as Incorrect
    state "Clash (row gray)" as Clash
    [*] --> Available: new game
    Available --> Available: request, all numbers correct (one number revealed, count + 1)
    Available --> Incorrect: request, a number of the player is incorrect (that number revealed)
    Incorrect --> Available: the revealed incorrect number goes from its cell
    Available --> Clash: a change of the board gives a clash
    Incorrect --> Clash: a change of the board gives a clash
    Clash --> Available: the clash goes, no incorrect number is revealed
    Clash --> Incorrect: the clash goes, an incorrect number is revealed
    Available --> [*]: the puzzle is complete
```

**Taps.**

- A tap on the lightbulb opens and closes the panel. A tap outside the panel only closes it, also on
  the board ([§9](#9-the-menu)). The bookmark, the paint bucket, the gear and the + change the panel,
  and a tap on a toolbar button that is not a panel button closes the panel, as for the other panels.
- The pen, the eraser end and a finger operate the panel in the same way.
- A release of a control in this panel reads waiting ink with the same rules as the other controls.
  While the panel is open, no ink waits and no stroke is in progress, as for each panel (review
  finding 2026-11-24).
- The panel **stays open** after a request. Exception: a reveal that completes the puzzle closes it.
- The panel is not available on a complete puzzle, thus it never shows with the result card
  ([§8.3](#83-complete)).

**A request** is a tap on the black row. The request first reads waiting ink, as each control does:
a reveal never puts a number below waiting ink. If that read completes the puzzle, no reveal occurs.
If that read gives a clash, the row is not available and the request changes nothing more. Then:

1. **One or more numbers of the player are different from the solution** (and no cell clashes). The
   app puts no number. It reveals **one** incorrect number: the first in row order (row 1 from left
   to right, then row 2, and so on). That cell gets the clash color
   ([§4.2](#42-cell-background-color)). The request does not change the hint count, the board, the
   pencil marks or the undo and redo history. The app saves the revealed cell with the game
   ([§14.3](#143-game-in-progress-kept-when-the-app-closes)).
2. **All numbers of the player are correct.** The app reveals one number. The human-style solver (the
   current version, with all its technique groups, [§14.5](#145-puzzle-generation)) gives the first
   number that it can put from the current board. If it can put none, the app uses the empty cell with
   the fewest candidates. The revealed number is always the solution of its cell. The result is a
   function of the numbers on the board only: two requests on the same board give the same cell and
   the same digit.
   - The revealed number is a number of the player. It is one item of the undo history
     ([§7](#7-undo-and-redo)), the redo history becomes empty, the automatic pencil mark hiding
     operates ([§6.1](#61-automatic-pencil-mark-hiding)), and it can complete the puzzle
     ([§8.3](#83-complete)).
   - The hint count increases by exactly 1.
   - The cell gets the highlight color (below).

**The revealed incorrect number.**

- Only one incorrect number shows at a time. This is the only time that the app compares the numbers
  of the player with the solution ([§6.3](#63-clashes)).
- The cell keeps the clash color until that number is no longer in the cell. The eraser, an Undo, a
  Redo, a checkpoint Restore or a new game can remove it. Then a hint is available again, and the
  next request can reveal the next incorrect number.
- While it is revealed, the row is gray and the player cannot ask for a different hint.
- If the player writes the same incorrect digit in that cell again, it is not revealed again without a
  new request.
- The revealed incorrect number is valid only when all of these are true: its cell holds a number of
  the player, that number is the saved digit, that digit is not the solution of the cell, and the game
  is not complete. After each change of the board, and when a game file opens, the app removes a
  revealed incorrect number that breaks this rule (review finding 2026-11-24).
- The clash color of this cell stays through the menu, the panels, Help, Statistics, the Licenses
  screens, a turn of the tablet and a restart of the app (the app saves it).

**The hint count.**

- It is a value of the game: 0 at a new game, and + 1 at each reveal of a number.
- Undo, Redo, a checkpoint Restore, the eraser and a request that reveals an incorrect number never
  change it. The undo of a revealed number does not subtract from it, and a reveal after that undo
  adds 1 again.
- The app saves it with the game ([§14.3](#143-game-in-progress-kept-when-the-app-closes)). A game
  file of an earlier version has 0.
- It has no upper limit. The app must read each count that it can write to the database
  ([§14.1](#141-results-database-sqlite)).
- At completion, the result gets the hint count of the game. The result card ([§8.3](#83-complete))
  and Statistics ([§13](#13-statistics)) show it.

**The highlight of the revealed numbers.**

- Each revealed cell gets the highlight color (the color of the Highlighted numbers section,
  [§10](#10-cell-colors-panel)), with no time limit.
- More reveals with no action on the board between them keep all revealed cells in the highlight
  color.
- It is the value Reveal of the one highlight state, with the value Number of a digit highlight
  ([§6.2](#62-highlights); owner approval 2026-12-01). The two use the same color and never show
  together: a reveal removes a digit highlight, and a pen tap on a number removes the revealed numbers.
  Reveal shows also when the switch "Highlight numbers" is off: the switch does not change it.
- Each highlighted revealed cell holds a number of the player that is the solution of its cell and
  that does not clash (review finding 2026-11-24).
- **Only these remove it**, for all revealed cells together:
  - A pen press or an eraser press on the board that operates the board.
  - A pen tap on a number (at the pen lift; it sets a digit highlight, [§6.2](#62-highlights)).
  - A number that the app reads from ink (not a "?" or an x).
  - An Undo, a Redo or a Restore that changes the board.
  - A new game and completion.
  - A restart of the app (the app does not save it).
- **These do not remove it:** a request, the menu, a panel, a switch, a finger, Help, Statistics, the
  Licenses screens, the update dialog, a turn of the tablet, and a save or a delete of a checkpoint.
- A pen press on the board while a panel is open only closes the panel ([§9](#9-the-menu)). Thus the
  first press after a reveal closes the Hint panel and the highlight stays. The next press on the
  board removes it.
- [§4.2](#42-cell-background-color) gives the order of the cell colors: the clash color (a clashing
  number and the revealed incorrect number) comes before the highlight color (a cell of the
  highlighted digit and a revealed cell).
- If the clash color or the highlight color is White, the revealed incorrect number or the revealed
  number has no visible mark. The owner accepted this (owner decision 2026-11-24).
- The small boards of the Checkpoints panel never show the color of a revealed cell or of the
  revealed incorrect number ([§9.3](#93-checkpoints-panel)).

**A complete game.** On a complete game the Hint panel is not open, no revealed cell has the
highlight, and no incorrect number is revealed (review finding 2026-11-24).

## 10. Cell colors panel

Images: [`images/pro/color-menu.png`](images/pro/color-menu.png),
[`images/pro/color-menu-landscape.png`](images/pro/color-menu-landscape.png),
[`images/pro/color-menu-right-handed.png`](images/pro/color-menu-right-handed.png).

The positions, the sizes, the sections and the colors of this section have the owner approval 2026-11-04 and 2026-11-05, on the tablet.

- The panel opens next to the paint bucket. The top of the panel aligns with the button. The panel
  touches the toolbar and has a 2 px border.
- The panel is **800 px wide** (two columns of 400 px) and has three rows of 360 px: **y 224 to 1304**
  (the top of top slot 2; before the Hint button: y 112 to 1192, owner approval 2026-11-24).
  It fits in landscape. The x range is:

  | Layout | x range |
  |---|---|
  | Left-handed, portrait | 708–1507 |
  | Left-handed, landscape | 1248–2047 |
  | Right-handed, portrait and landscape | 112–911 |

- The panel has five sections in two columns. The order of the columns is the same for the two hands:

  | Row | Left column | Right column |
  |---|---|---|
  | y 224 | **Starting numbers** | **Completed groups** |
  | y 584 | **Clashing numbers** | **Micro-cell lines** |
  | y 944 | **Highlighted numbers** | Empty space |

- A vertical line of 2 px is between the columns, the full height of the panel, at 400 px from the left
  of the panel. Each section below the first of a column has a horizontal line of 2 px at its top,
  across its column. There is no line below the Micro-cell lines section. The space below that section
  is plain white.
- Each section has a title (reMarkable Sans Medium, 25 px), 33 px from the left of its column, and a
  3×3 grid of cells, 112 px wide and 90 px high. The grid starts 32 px from the left of its column.
  Each cell has a color dot of 38 px and the name below the dot. The pen-color menu of the device has
  the same design.
- A tap on the empty space or on a title changes nothing, and the panel stays open.
- The panel does not cover a toolbar button, the close button, the meter or the result card
  ([§8.3](#83-complete)) in any of the four layouts. The panel covers approximately 27 cells of the board in portrait and 24 in
  landscape. The owner accepted this size.
- A solid black box with white text shows the selected color.
- The available colors are Gray, White, Yellow, Blue, Red, Green, Cyan, Magenta and Orange.
  Black is not available. [§15](#15-visual-specification) gives their values.
- The default colors are: Starting numbers **Gray**, Clashing numbers **Red**, Highlighted numbers
  **Cyan**, Completed groups **Green**.
- **The four color sections (Starting numbers, Clashing numbers, Highlighted numbers and Completed
  groups) must use different colors. White is the only exception.** All four can use White.
- If a color section uses a color, the other color sections show that color as not available. The ring
  and the name are gray, and a line goes through the dot. You cannot select it. White is always
  available.
- When you tap an available color, the app selects it for that section immediately. The board
  shows the new color immediately. The app keeps the selection when you close the app.
- The **Completed groups** section selects the completed color ([§6.4](#64-completed-groups)). White
  means "no completed color". The section stays operative when the switch "Color completed groups"
  ([§9.1](#91-settings-panel)) is off, and its color stays not available for the other sections.
- The **Micro-cell lines** section selects the gray of the micro-cell lines (§4.1). Its nine items
  are, from the top left: **None** (no lines, a white dot), then the grays 90, 80, 70, 60, 55, 50,
  45 and 40 (ImageMagick `grayN`: N percent of white). The dot of each gray item shows the pattern of
  its gray inside its ring, the same pattern as the lines of the board ([§4.1](#41-types-of-cell)): a
  white disc with a radius of 17.5 px inside the 19 px circle with its 2 px ring, and the pattern of
  `gray15` dots over the white. The pattern starts at the pixel (cx − 19, cy − 19), the top left of
  the box of the 19 px circle with the center (cx, cy): `floor(cx − 17.5) − 1` for the integer
  centers. The disc uses the plain orientation `matrix[dy mod 4][dx mod 4]`, thus all 16 entries of
  the matrix: its density is the quantity of entries m with `m × 16 + 8 <= 255 − gray` out of 16
  (gray90 2, gray80 3, gray70 5, gray60 6, gray55 7, gray50 8, gray45 9, gray40 10 of 16), not the
  density of the lines (owner decision 2026-11-08). The None dot stays white. The selected item keeps its black box and its white ring. The other four sections (the
  colors) do not change (owner approval 2026-11-08). The default is **90**.
  All items are always available. A tap selects the gray immediately, and the board shows the new
  lines immediately. The app keeps the selection when you close the app. Images:
  [`color-menu-lines-90.png`](images/pro/color-menu-lines-90.png) and
  [`color-menu-lines-40.png`](images/pro/color-menu-lines-40.png).

```mermaid
stateDiagram-v2
    direction LR
    state StartingNumbers {
        [*] --> Gray
        Gray --> AnyColor: tap a color
    }
    state ClashingNumbers {
        [*] --> Red
        Red --> AnyColor2: tap a color
    }
    state HighlightedNumbers {
        [*] --> Cyan
        Cyan --> AnyColor3: tap a color
    }
    state CompletedGroups {
        [*] --> Green
        Green --> AnyColor4: tap a color
    }
    note right of ClashingNumbers: Each section has one color. Two sections cannot have the same color, but all can have White.
```

## 11. New game panel and difficulty

Images: [`images/pro/new-game-menu.png`](images/pro/new-game-menu.png),
[`manual-new-game.png`](images/pro/manual-new-game.png).

- The panel opens next to the + button (bottom slot). The + button becomes white on black.
- The panel is 506 px wide. This is wider than the menus of the device, so that the slider is easy to
  use.
- The panel has three rows (owner approval 2026-11-07; before: two rows). From the top:
  1. The **difficulty slider** ("Easy", seven stops, "Hard").
  2. **Symmetrical**, with an on/off switch (owner approval 2026-11-07).
  3. **Start new game**, next to the + button.

  A 2 px black divider is between each two rows.
- Each row is one toolbar slot high (112 px). The panel top is at the top of the bottom toolbar slot
  − 226 px (portrait: y 2048 − 226 = 1822; before: 1936). The slider row is from the panel top, 112 px
  high, with the slider at its center (panel top + 56). The Symmetrical row is the 112 px directly
  above the bottom toolbar slot: its center is 56 px above the top of the bottom slot. Start new game
  does not move. The width (506 px) and the x position do not change (owner approval 2026-11-07).
- The slider has the same size and design as the meter below the board.
- The label **Symmetrical** is reMarkable Sans Medium 25 px, black, at the same x as the "Easy" label
  and the "Start new game" text (panel left + 33), with its baseline at the row center + 9. The switch
  is the same as the switches of the Settings panel ([§9.1](#91-settings-panel)): the same drawing,
  the same size and the same on and off looks. Its right edge is 33 px from the right edge of the
  panel, and it is at the vertical center of the row (owner approval 2026-11-07).
- A tap anywhere on the Symmetrical row changes the switch: on to off, or off to on. The press and the
  release must be on the row, the same as the other controls of the panels (owner approval
  2026-11-07).
- **Symmetrical** means 2-way rotational symmetry (a half turn of the board, 180°): cell (r, c) has a
  starting number if and only if cell (8 − r, 8 − c) has a starting number
  ([§14.5](#145-puzzle-generation)).
- There are **seven modes**, from 0 (Easy) to 6 (Hard). Four values together set the
  difficulty of a mode: the most difficult group of solving techniques that the puzzle can need
  (from box singles to chains), the group that it must need, the minimum of starting numbers and the
  maximum of stops (the times when no single is possible). The puzzle generator sets these values
  for each mode ([§14.5](#145-puzzle-generation); owner approval 2026-11-17).
- When the panel opens, the slider shows the **last mode that you selected**. At the first start, the
  slider shows **mode 2**.
- When the panel opens, the switch shows the **symmetry of the last new game** (the saved setting,
  [§14.2](#142-settings-kept-when-the-app-closes)). At the first start, the switch is **on**. Example:
  after the player starts a game that is not symmetric, the switch is off the next time that the panel
  opens (owner approval 2026-11-07).
- When you move the slider or change the switch, only the selection changes. The game does not change
  until you tap **Start new game**. If the panel closes without Start new game (tap + again or tap
  outside), the app does not keep the selection of the slider or of the
  switch (owner approval 2026-11-07 for the switch).
- **Start new game** replaces the current puzzle immediately. The app does not ask for a
  confirmation. Then the app:
  - Makes a new puzzle of the selected mode, with the selected symmetry.
  - Closes the New game panel. The menu stays open.
  - Removes the undo and redo history and all checkpoints, and sets the clock to zero.
  - Keeps the selected mode and the selected symmetry for the next time.
- The meter below the board shows the mode of the current puzzle. When the puzzle is complete,
  the result card replaces the meter ([§8.3](#83-complete)). You cannot change the meter.
- On a complete puzzle, the level buttons of the result card (**Easier**, **Same**, **Harder**) also
  start a new game, at the mode − 1, the same mode or the mode + 1. They do the same steps as
  **Start new game**, but the menu closes ([§8.3](#83-complete); owner approval 2026-11-07). The new
  game has the symmetry of the completed game, and this symmetry becomes the saved setting. The card
  has no switch and shows no symmetry information (owner approval 2026-11-07).
- While the New game panel is open, the app makes the puzzle of the next game in the background, with
  the selected mode and the selected symmetry. A change of the slider or of the switch starts the
  background puzzle again for the new selection when no pen and no finger is down, thus at the lift if
  the slider moved (owner approval 2026-11-07 for the symmetry; owner decision 2026-11-10).
  While the result card shows, it makes the puzzle of **Same** in the background from the completion,
  with the symmetry of the completed game ([§8.3](#83-complete)). The puzzle is the same as a puzzle
  that the app makes at the time of need.

```mermaid
stateDiagram-v2
    direction LR
    state "Panel open, slider at the last mode, switch at the last symmetry" as Open
    state "Mode or symmetry selected" as Sel
    [*] --> Open: tap +
    Open --> Sel: tap or move to a stop, or tap the Symmetrical row
    Sel --> Sel: select a different stop, or tap the Symmetrical row
    Open --> Generating: Start new game
    Sel --> Generating: Start new game
    state "New puzzle made (with a seed)" as Generating
    Generating --> [*]: the game shows the new puzzle, menu open, no panel
    state "Result card shows (complete puzzle)" as Card
    Card --> Level: tap Easier, Same or Harder (if available)
    state "New puzzle made at mode − 1, mode or mode + 1, with the symmetry of the completed game" as Level
    Level --> [*]: the game shows the new puzzle, menu closed, no panel
    Open --> [*]: tap + again or tap outside (no change)
    Sel --> [*]: tap + again or tap outside (selection not kept)
```

## 12. Manual (Help)

**Help** in the menu opens the manual. The manual has nine pages.

- Each page has **< Back** at the top left. It shows the game again, with the menu open and no
  panel open. For 0.5 s, the app ignores a press on the toolbar and on the close button ([§9](#9-the-menu)).
- Each page has ‹ › arrows next to the page number at the bottom. The page number is `gray25`
  (§15, owner decision 2026-11-10). The arrow at the first page and the
  arrow at the last page are gray.
- A **finger swipe** to the left or to the right turns the page. reMarkable notebooks operate in the
  same way.
- The manual always opens at page 1.

| Page | Image | Content |
|---|---|---|
| 1 | [`manual-how-to-play.png`](images/pro/manual-how-to-play.png) | The rules (rows, columns, boxes), starting numbers and your numbers, the close and menu buttons, the note that only the pen closes the game, how to turn the pages. |
| 2 | [`manual-candidates.png`](images/pro/manual-candidates.png) | Micro-cells and pencil marks: how to add and remove them. |
| 3 | [`manual-pen.png`](images/pro/manual-pen.png) | How to write and erase a number. |
| 4 | [`manual-pen-rules.png`](images/pro/manual-pen-rules.png) | Taps, finger touches, one number for each cell, writing with no effect, the "?". |
| 5 | [`manual-helpers.png`](images/pro/manual-helpers.png) | Automatic pencil mark hiding, highlights and completed groups. A full group with no clash gets the completed color. The color is not a check against the solution. A clash with a cell outside the group stops the color (owner approval 2026-11-04 and 2026-11-05). You can turn each helper off in the Settings panel. One sentence, in portrait and in landscape, tells about the x of a refused tap ([§6.1](#61-automatic-pencil-mark-hiding); owner decision 2026-11-04). The text is exactly: "If you tap the micro-cell of a hidden digit, the tap has no effect and a small x shows there for a moment." |
| 6 | [`manual-mistakes.png`](images/pro/manual-mistakes.png) | Clashes and how to correct them. The section "The app does not find all mistakes" also tells about the hint (owner approval 2026-11-24): "If you ask for a hint and one of your numbers is incorrect, the app shows that number in the clash color. Erase it, then ask again." |
| 7 | [`manual-menu.png`](images/pro/manual-menu.png) | All the menu buttons, how to select colors, and the Settings panel: the helpers, the version and the third-party licenses ([§9.4](#94-third-party-licenses)). The list of menu buttons shows the lightbulb at its position below the menu button (owner approval 2026-11-24): "Hint: reveals one number. The number has the highlight color until your next action on the board. The button shows the quantity of hints that you used. No hint is available while numbers clash." |
| 8 | [`manual-new-game.png`](images/pro/manual-new-game.png) | How to start a new game, and the meter of the current difficulty. One short sentence, in portrait and in landscape, tells about the Symmetrical switch, for example: "Symmetrical makes a puzzle whose starting numbers are the same after a half turn of the board." If the page shows the New game panel, the picture shows the panel with three rows (owner decision 2026-11-07). |
| 9 | [`manual-finished.png`](images/pro/manual-finished.png) | Completion, the lock, the clock and the saved results. A completed game shows no completed color. The crop of the board shows the result card. The text tells that the level buttons of the card (Easier, Same, Harder) start a new game; it does not tell "To start a new game, tap + in the menu" (review finding 2026-11-07). |

```mermaid
stateDiagram-v2
    direction LR
    [*] --> P1: Help
    P1 --> P2: swipe left or ›
    P2 --> P3: swipe left or ›
    P3 --> P4: swipe left or ›
    P4 --> P5: swipe left or ›
    P5 --> P6: swipe left or ›
    P6 --> P7: swipe left or ›
    P7 --> P8: swipe left or ›
    P8 --> P9: swipe left or ›
    P9 --> P8: swipe right or ‹
    P8 --> P7: swipe right or ‹
    P7 --> P6: swipe right or ‹
    P6 --> P5: swipe right or ‹
    P5 --> P4: swipe right or ‹
    P4 --> P3: swipe right or ‹
    P3 --> P2: swipe right or ‹
    P2 --> P1: swipe right or ‹
    P1 --> [*]: < Back
    P9 --> [*]: < Back
    note right of P1: < Back is on each page. It shows the game again.
```

The portrait page and the landscape page of pages 6 and 7 change together, for the two models
([§9.5](#95-hint-panel); owner decision 2026-11-24).

## 13. Statistics

### 13.1 Summary

Image: [`images/pro/analytics.png`](images/pro/analytics.png).

- **< Back** shows the game again, with the menu open and no panel open. For 0.5 s, the app ignores a
  press on the toolbar and on the close button ([§9](#9-the-menu)).
- Two boxes show **Puzzles completed** (the quantity of saved results) and **Average time** (the
  average of their times).
- The **By difficulty** table has one row for each mode, from Easy to Hard. Each row shows the
  difficulty meter, the quantity of completed puzzles, the average of the hints and the average time.
  If a mode has no results, its average time and its average of the hints are "–".
- The column **Average hints** is between "Completed" and "Average time" (owner approval 2026-11-24).
  It is right-aligned, with its right edge at x 1290 in portrait: 214 page units before the right edge
  of the page content (the right end of the table, x 1537 on the Paper Pro in portrait, not the screen
  edge), thus the landscape page and the Move follow. The header has the style of the other
  headers. The value is the average of the hint counts ([§9.5](#95-hint-panel)) of the results of that mode.
  If the average is a whole number, it has no decimals ("0", "2"). Else it has at most 2 decimal places
  with no zeros at the end ("0.29", "2.5"). The app rounds to 2 decimals with ties to even, as for the
  average time: 1 hint in 8 games shows "0.12".
- A result with hints counts in the averages of the time as each other result (owner decision
  2026-11-24).
- The rows of the table are 97 units high in portrait and 76 units high in landscape, so that
  the seven rows and the buttons below them fit on the landscape page (186 units in portrait on the
  Move, [§1.1](#11-paper-pro-move)).
- **All completed games ›** opens the list.
- **Delete all games** is a button with a bin icon at the right of "All completed games ›", in the same
  row (in portrait and in landscape). A tap on it opens a **confirmation dialog** at the center of the
  summary. The summary becomes pale. The dialog has the same design as the delete dialog of the list
  and shows:
  - "Delete all games?"
  - "All N completed games are deleted." (N is the quantity of all saved results, with no filter.
    If N is 1: "1 completed game is deleted.")
  - "You cannot undo this action."
  - **Cancel** and **Delete**. Delete is black.
- **Delete** removes all results from the database and closes the dialog. The summary then shows 0 and
  "–". **Cancel** closes the dialog and makes no change. While the dialog shows, the summary accepts no
  other input. Image: [`analytics-delete-all.png`](images/pro/analytics-delete-all.png).
- If there are no results, "Delete all games" is gray and has no effect.
- If there are no results, the two boxes show 0 and "–", and all rows show 0, "–" (Average hints) and
  "–" (Average time).

### 13.2 Completed games list

Image: [`images/pro/analytics-games.png`](images/pro/analytics-games.png).

- **< Back** shows the summary again.
- The **filter** row has **All** and one segment for each mode. Each mode segment shows its meter. The
  meters in the segments are smaller (18 units between the stops, not 34), so that they fit in the
  segments. The selected segment is black. The list opens with All selected.
- The columns are **Date** (date and time of completion, for example "22 Oct 2026, 20:22"),
  **Difficulty** (meter), **Time** (`m:ss` or `h:mm:ss`), **Hints** and a **bin** button. The newest
  game is first.
- The column **Hints** is between "Time" and the bin (owner approval 2026-11-24). It is right-aligned,
  with its right edge at x 1400 in portrait: 119 page units before the right end of the list (x 1537 on the Paper Pro in portrait), thus the
  landscape page and the Move follow. The value is the hint count of the game ([§9.5](#95-hint-panel)), a whole
  number with no upper limit. The filter does not use it.
- Each page shows **12 games** (6 games in landscape, [§3.3](#33-landscape); 18 games in portrait on the
  Move, [§1.1](#11-paper-pro-move)). The ‹ › arrows and finger swipes change the page. A change of filter
  shows page 1.
- A tap on a bin opens a **confirmation dialog** on the list. The list becomes pale. The dialog shows:
  - "Delete this game?"
  - The date of the game and its time.
  - "You cannot undo this action."
  - **Cancel** and **Delete**. Delete is black.
- **Delete** removes the result from the database. The list and the summary then show the change.
  **Cancel** closes the dialog and makes no change. Image:
  [`analytics-delete.png`](images/pro/analytics-delete.png).
- If you delete the last game on a page, the list shows the page before it. The page number does not
  go below 1.
- If no results agree with the filter, or if there are no results, the list shows no rows.

```mermaid
stateDiagram-v2
    direction LR
    state "Summary" as Sum
    state List {
        direction LR
        [*] --> AllFilter
        state "Filter: All" as AllFilter
        state "Filter: one mode" as ModeFilter
        AllFilter --> ModeFilter: tap a mode segment
        ModeFilter --> ModeFilter: tap a different mode
        ModeFilter --> AllFilter: tap All
        state "Page n" as Page
        AllFilter --> Page
        ModeFilter --> Page
        Page --> Page: swipe or arrows
        state "Delete dialog" as Confirm
        Page --> Confirm: tap a bin
        Confirm --> Page: Cancel
        Confirm --> Page: Delete (result removed)
    }
    [*] --> Sum: Statistics (menu)
    state "Delete all dialog" as ConfirmAll
    Sum --> ConfirmAll: Delete all games (if there are results)
    ConfirmAll --> Sum: Cancel
    ConfirmAll --> Sum: Delete (all results removed)
    Sum --> List: All completed games
    List --> Sum: < Back
    Sum --> [*]: < Back (to the game)
```

## 14. Data that the app keeps

### 14.1 Results database (SQLite)

The database has one row for each completed puzzle:

| Column | Meaning |
|---|---|
| `id` | Primary key |
| `finished_at` | Date and time of completion |
| `mode` | Difficulty, from 0 (Easy) to 6 (Hard) |
| `givens` | Quantity of starting numbers |
| `seconds` | Time that the player used (clock time, [§8.4](#84-the-clock)) |
| `seed` | Random seed of the puzzle generator. With the seed (and the mode, the version and the symmetry), the generator can make the same puzzle again. |
| `generator` | The version of the generator that made the puzzle ([§14.5](#145-puzzle-generation)). The seed gives the same puzzle only with the same version. |
| `symmetric` | True if the puzzle is symmetric ([§14.5](#145-puzzle-generation)). With `seed`, `mode`, `generator` and `symmetric`, the generator makes the same puzzle again. The rows of a database of an earlier version get false (owner decision 2026-11-07). |
| `hints` | The hint count of the game at its completion ([§9.5](#95-hint-panel)): a whole number, not null, default 0. This column is database schema 4. The rows of a database of an earlier version get 0. The count has no upper limit: the app must read each count that it can write, thus it never hides or refuses a result because of a large count (owner approval 2026-11-24). |

Symmetric and non-symmetric games share the averages and the best times (Statistics
[§13.1](#131-summary) and the comparison of the result card, [§8.3](#83-complete)): only the mode sets
the group. The completed games list ([§13.2](#132-completed-games-list)) does not show the symmetry
and does not filter by it (owner decision 2026-11-07).

Games with hints and games with no hints also share the averages and the best times (owner decision
2026-11-24). Statistics shows the hint count of each game and the average of the hints for each mode
([§13](#13-statistics)).

The results of all generator versions (1, 2 and 3) of a mode also share one group: Statistics and the
comparison of the result card group the results by the mode only. Thus one group can contain results
of puzzles with different difficulty scales. The owner accepted this mix; the statistics, the result
card and the database do not change (owner decision 2026-11-17).

The app adds a row when a puzzle is complete. Only the bin in the games list and **Delete all games** on the summary remove rows.

### 14.2 Settings (kept when the app closes)

- The starting-number color, the clash color, the highlight color and the completed color.
- The gray of the micro-cell lines (default: 90). A settings file of an earlier version does not
  have it: the app uses the default.
- The last selected difficulty mode (default: mode 2).
- The last selected symmetry: the symmetry of the last new game (default: on). A settings file of an
  earlier version does not have it: the app uses on (owner approval 2026-11-07).
- The three switches of the Settings panel: highlight numbers (default: on), hide pencil marks
  automatically (default: on) and color completed groups (default: on). A settings file of an earlier
  version has the name `auto_remove_on` for the second switch. The app reads it.
- That the restart dialog showed: the key `restart_dialog_shown` of the settings file
  ([§9.2](#92-updates); owner decision 2026-11-12). The app saves it when the dialog shows. A settings
  file with no such value means that the dialog did not show. At a start in the frontend mode, the
  app sets `restart_dialog_shown` to false and saves it ([§14.4](#144-launcher); owner decision
  2026-11-12).

**A settings file of an earlier version** (owner approval 2026-11-04 and 2026-11-05, except the rule
for a file that breaks COL-5):

- A file that has no completed color, and whose three colors agree with COL-5: if the highlight is
  Green, it becomes Cyan, or the first free color in panel order that is not White if Cyan is in use.
  The completed color then becomes Green, or the first free color in the same way. A highlight of
  another color, also White, does not change. The switch "Color completed groups" is on.
- A file that already has a completed color does not change, also with a Green highlight.
- A file that breaks COL-5 before this step goes to the defaults. This rule applies PER-5 to an
  earlier settings file (source: PER-5 and a review finding; the owner did not examine it on the
  tablet).
- The result of each start is the same. The file changes only at the next change of the settings.

### 14.3 Game in progress (kept when the app closes)

The app saves the current game continuously. When the app opens again, the game is exactly the same.
The app keeps:

- The puzzle, its seed, its mode, its symmetry (on or off) and the version of the generator. A game
  file of an earlier version has no symmetry: the game is not symmetric. A symmetric game is always
  generator version 2 or 3: the app does not use a saved game that is symmetric with version 1
  (PER-5). The version is 1 (modes 0 to 4), 2 or 3 (modes 0 to 6): the app does not use a saved game
  with a different version, or with version 1 and mode 5 or 6 (PER-5; owner approval 2026-11-17).
  When the app opens a saved game, it makes the puzzle again from the seed, the mode, the symmetry and
  the version, and compares it with the saved puzzle (PUZ-5; owner approval 2026-11-07).
- All numbers and pencil marks.
- All of the undo and redo history, with each Restore ([§9.3](#93-checkpoints-panel)).
- The checkpoints, each with its numbers, its marks and its clock (owner approval 2026-11-06). A game
  that an earlier version saved has no checkpoints.
- The time on the clock.
- The completion state.
- The hint count ([§9.5](#95-hint-panel); owner approval 2026-11-24). A game file of an earlier version does not
  have it: the count is 0.
- The revealed incorrect number: its cell and its digit, or none ([§9.5](#95-hint-panel); owner approval
  2026-11-24). A game file of an earlier version has none. When a game file opens, the app removes a
  revealed incorrect number that is not valid (its cell does not hold a number of the player with the
  saved digit, or that digit is the solution, or the game is complete). The game opens with no
  revealed number, and its other values stay: this is not incorrect saved data (review finding
  2026-11-24).

When the app closes, no progress is lost. A power loss can lose a maximum of 5 seconds of the clock,
because the app saves the clock each 5 seconds (owner decision 2026-11-02). All other data is saved
after each change, also after each save and each delete of a checkpoint (owner approval 2026-11-06).

An earlier version cannot read a saved game with the new undo item of a Restore. Thus an update to an
older version loses that game. A preview build can update to an older stable version (review finding
2026-11-06; refer to `DECISIONS.md`).

An earlier version does not know the symmetry. For the seed of a symmetric game, it makes a different
puzzle, thus it discards that saved game after an update to an older version (owner approval
2026-11-07).

An earlier version of the app does not know generator version 3
([§14.5](#145-puzzle-generation)). It must not use a game file of version 3 (PER-5), thus an update
to an older version loses that game (review finding 2026-11-17; refer to `DECISIONS.md`).

An earlier version does not know the hint count. An update to an older version loses the count of
the game in progress (review finding 2026-11-24).

The app does **not** keep temporary UI states. The app always opens again at the game screen, with
the menu open, the panels closed, no highlight, no highlight of the revealed numbers ([§9.5](#95-hint-panel);
owner approval 2026-11-24), no "?" and no x. The app does not save the x (owner
approval 2026-11-04). The app does not save the completed color of a group: it comes from the numbers
([§6.4](#64-completed-groups); owner approval 2026-11-04 and 2026-11-05). If the app closes during the recognition pause, the app removes the ink and does
not read it.

### 14.4 Launcher

The Paper Pro cannot start third-party apps without a launcher. The app uses **AppLoad**
(asivery/rm-appload). AppLoad is the most frequently used launcher on the Paper Pro. AppLoad is a
xovi extension. It operates apps in the reMarkable interface. To install it, use the community
package manager **Vellum**:

1. `vellum add appload`. This installs xovi, xovi-extensions, qt-resource-rebuilder and AppLoad. On
   OS 3.29 the package `launcherctl-appload` does not install, because its dependency
   `lockscreen_hook` supports only OS versions before 3.28. The frontend of the app (below) needs
   AppLoad v0.6.0 or later (owner decision 2026-11-12). For an older AppLoad on the tablet, run
   `vellum update && vellum add -u appload`. A new AppLoad loads only when the interface starts
   (step 3).
2. `/home/root/xovi/rebuild_hashtable`.
3. `/home/root/xovi/start`. Then `/home/root/.vellum/bin/vellum update` and
   `/home/root/.vellum/bin/vellum add tripletap` (the power-button starter). After a restart of the
   tablet, xovi is off and AppLoad is not in the menu. Press the power button 3 times to start xovi.
   The screen starts again after some seconds. After an update of the tablet software, Vellum is
   stale: run `/home/root/.vellum/bin/vellum upgrade` and `/home/root/.vellum/bin/vellum reenable`,
   then `/home/root/xovi/rebuild_hashtable` and `/home/root/xovi/start` again (owner report
   2026-11-03).
4. If the tablet has the ink patch of a release before 2026-11-12, delete `sudoku-penregion.qmd` and
   its stamp file `sudoku-penregion.json` in `/home/root/xovi/exthome/qt-resource-rebuilder/`.
5. Copy the folder `dist/sudoku` (from the Dockerfile) to `/home/root/xovi/exthome/appload/`.
   AppLoad reads the manifests of the apps only when the interface (xochitl) starts and when the
   user taps **Reload** in the AppLoad menu. Thus, when the type of the manifest changed (a release
   before 2026-11-12 has only `external.manifest.json`), or the app folder was not on the tablet
   before, start the interface again (`/home/root/xovi/start`). For a changed manifest, a tap on
   **Reload** was sufficient on the tablet (DECISIONS.md, 2026-11-12). The deletion of the patch
   in step 4 needs no start of the interface: the old patch does nothing in a window of the
   frontend (its item and its timer operate only while the external framebuffer of the AppLoad
   window is active).

A new installation has no ink patch and no stamp file (owner decision 2026-11-12; before, a step
copied the ink patch to `/home/root/xovi/exthome/qt-resource-rebuilder/` and wrote its stamp file).

The installer (§14.6) does these steps automatically.

**App folder** (owner decision 2026-11-12). Sudoku is an AppLoad app with a QML frontend. Before,
it was an external app with a QML patch of the AppLoad window (the ink patch, owner decision
2026-11-01). The folder `sudoku/` of a release has all of these files:

| File | Use |
|---|---|
| `sudoku` | The program. It stays at this position, because the update of the app expects it there ([§9.2](#92-updates)). |
| `manifest.json` | The manifest of an app with a QML frontend. When a folder has this file and `external.manifest.json`, AppLoad uses this file. |
| `resources.rcc` | The Qt resource file with the QML of the frontend (the Qt tool `rcc`, binary format, no compression). |
| `backend/entry` | AppLoad starts this file with the path of a socket. It starts the program `sudoku` of the app folder with that path. Its mode is 755 in the archive itself, because the update of a release before 2026-11-12 sets the executable mode only for `sudoku`. |
| `external.manifest.json` | The manifest of an external app. It must stay: the update of a release before 2026-11-12 refuses an archive without it. |
| `icon.png` | The icon in AppLoad. |

The **frontend files** are `manifest.json`, `resources.rcc` and `backend/entry`. The manifest of an
app with a QML frontend has no `disablesWindowedMode` (refer to **Window mode** below).

**Frontend** (owner decision 2026-11-12, approved on the tablet with the build `dev/qml-frontend`).
With the UI waveform of the window, the ink had gaps while the pen wrote (DECISIONS.md). Thus the
cell of the ink gets the fast pen waveform: the **pen area**. `DisplayMethodArea`
(`import net.asivery.ApploadUtils`, AppLoad v0.5.1 and later) is the public QML item of AppLoad that
sets the refresh mode of a part of the screen. Only an AppLoad app with a QML frontend can use it; an
external app cannot. The minimum AppLoad version is **0.6.0** (owner decision 2026-11-12):
`DisplayMethodArea` came with 0.5.1, but the rotation of the framebuffer, the aspect fit and the size
of the framebuffer came with 0.6.0 (AppLoad source). On AppLoad 0.5.1 to 0.5.3 (possible only after
an update of the app, [§9.2](#92-updates)), the frontend still loads: the app stays in portrait, and
the pen area shows only on the full screen. The app runs in one of two modes:

- **Frontend mode**: AppLoad started `backend/entry`, and the program has the path of the AppLoad
  socket as argument 1. This is the usual mode.
- **External mode**: the program has no socket argument. Refer to **External mode** below.

In the frontend mode:

- The frontend shows the qtfb framebuffer of the program on the full window, with the AppLoad item
  `FBController` (`net.asivery.Framebuffer 1.0`) and a fixed framebuffer ID. The program connects to
  qtfb with the same ID, and it uses no other ID. It connects after the first "frontend connected"
  message, thus the framebuffer item has the rotation before the first frame. The program sends no
  qtfb refresh mode in this mode: the test setting `refresh-mode` has an effect only in the external
  mode.
- When the frontend loads, before it connects the program, it asks xochitl for a full refresh of the
  screen (`EPFramebuffer.clearGhosting()`), which removes the ghosts of the earlier screen. The
  frontend loads the module of xochitl at run time. If the call is not possible, the frontend
  writes one line to the log and continues: the app operates fully with no full refresh. The
  program does not refresh the screen on its own at the start (no black or white flash).
- The frontend puts the UI mode on the full window and the pen mode on the pen area. AppLoad gives
  the values of `DisplayMethodArea` to the tablet by their position: 0 is the pen mode (`UFast`), 1
  mono, 2 animation, 3 the UI mode, 4 the content mode. The names `Content` (3) and `UI` (4) of the
  item are in the opposite order, and the AppLoad author keeps this order. Thus the frontend uses the
  number 3 for the UI mode, not a name.
- The program is the backend of the app. AppLoad starts `backend/entry` with the path of a UNIX
  socket (SOCK_SEQPACKET) as argument 1. Each message on the socket is two packets: a header (the
  type and the length, two `int`) and the text. A text is never empty, because AppLoad reads an empty
  packet as the end of the connection. AppLoad sends the type -1 (stop), -2 (a frontend connected;
  the text is the count of frontends) and -3 (a frontend closed; the text is the count that stays).
- The program gives the pen area to the frontend as a message of type 1: the rectangle "x y width
  height", or the text `none` when there is no area. There is no file `/tmp/sudoku-pen-region`,
  no poll and no patch of the AppLoad window in this mode. The send of the pen area never blocks the
  input loop. If the send fails, the app continues.
- The framebuffer ID, the app ID and the message types have one value each for the frontend and the
  program. For Sudoku: the app ID `sudoku`, the framebuffer ID 0x5355444F and the message type 1 for
  the pen area.
- The frontend shows the pen area exactly at the rectangle that the program gave, in each rotation
  and on each model. It converts the rectangle with the scale and the offset of the framebuffer
  picture in the window. On the Paper Pro in full screen, the scale is 1 and the offset is 0. On the
  Paper Pro Move, the area is correct by calculation only: no device test is possible
  ([§1.1](#11-paper-pro-move); owner decision 2026-11-12).
- The frontend shows no pen area when the program gave no area, when the program stopped, when the
  window is minimized or not active, and in a window that is not the full screen.
- Nothing that the player sees changed with the frontend: all screens, the ink, the marks, the times
  and the rules of the pen area (below) are the same as with the ink patch (owner approval on the
  tablet, 2026-11-12).

**Pen area.** The values of the rectangle are in the coordinates of the window of AppLoad: the screen
as the player sees it, in each rotation of the tablet. AppLoad turns only the drawing of the
framebuffer, not the items of its window. In portrait they are the framebuffer coordinates; in
landscape a framebuffer rectangle puts the area on a different cell, and the ink gets the UI waveform
(owner report 2026-11-08: choppy ink with gaps, only in landscape). The **area wait** is 45 ms: the
time that the program waits after it gives a new area or a stop, so that the frontend (in the
external mode: the ink patch) can apply it. The value comes from the ink patch, and it did not
change: the owner approved the ink with it in the frontend mode (2026-11-12).

- While the player writes in a cell, the area is the inside of that cell, aligned inward to 4 px.
  It does not touch the cells around it, because xochitl refreshes the full area when it starts and
  when it stops.
- Each pen press on an empty cell starts the area at the pen down, also a tap and also the first
  stroke of a session (but not a press on a micro-cell that shows a mark, below): the ink is smooth from the moment the pen touches the cell. A press on a
  different empty cell moves the area to that cell at the pen down, with no stop between the cells
  (owner request 2026-11-07; before, the first stroke of a session started the area when the pen left
  the micro-cell, and a tap at that time did not start it). Measured with the update log of xochitl
  before this change: 52 to 56 ms from the pen down to the first ink of a stroke that starts the area
  at the pen down, with the pen waveform (DECISIONS.md).
- A tap on an empty cell: its mark or its x goes to the screen at the pen lift, inside the area, with
  the pen waveform, and the ink of the tap goes away with it. Only the changed pixels go, inside the
  micro-cell. The area does not stop and does not change at the lift: xochitl refreshes the full area
  when it stops or when it changes, and this would refresh the full cell and show the ink of the tap
  again (owner request 2026-11-07). A tap that is shorter than the area wait
  (45 ms): the mark waits for that time.
- The area stays on its cell when the pen lifts. It changes only in these cases: a pen press on a
  different empty cell moves it (above); a redraw that needs the UI waveform inside the cell stops it
  first (a number or a "?" in the cell, a change of the micro-cell lines, a panel, a dialog or a
  different screen over the cell): the redraw goes after the area wait (45 ms); the cell
  becomes filled (a Redo or a Restore): the area stops at once; a turn of the tablet stops it. The pen
  waveform shows the pencil marks, the x and the ink of the cell (exactly black or `gray15` on white:
  these three drawings have no anti-aliasing, [§15](#15-visual-specification)): a redraw
  with only these changes in the cell goes with the area on. Thus the end of the x also goes inside
  the area, in the micro-cell. The area never covers a filled cell (owner request 2026-11-07).
- The pen waveform removes only the marks and the x that it drew while the area stayed on the
  cell. A mark that the UI waveform showed (the mark was on the screen before the area came to the
  cell, for example after a number or a mark in a different cell) leaves a ghost when the pen
  waveform removes it (owner report 2026-11-08). Thus a pen press on a micro-cell that shows a mark
  does not start or move the area while the touch can be a tap: the area stays where it is, and the
  tap removes the mark at the pen lift with the UI waveform, only in the micro-cell. A start or a
  stop of the area would refresh the full cell (owner decision 2026-11-08: only the micro-cell
  changes). When the pen leaves the micro-cell, the touch is writing and the area comes to the
  cell. If the area is on the cell already and the mark is older than the area (the area came to
  the cell for a different mark), the area stops before the removal, and the removal goes after the
  area wait (45 ms).
- A pen touch that starts on a filled cell starts no area ([§5.1](#51-rules); owner approval 2026-11-07).
- The ink waits until the new area can be applied (the area wait, 45 ms). A redraw also waits for it, so that a mark
  gets the pen waveform and colored cells get the UI waveform.
- While the player writes, a redraw waits. The writing starts with the first stroke on the board.
  It stops when the app has read the last ink and the pen has written nothing on the board for
  **1 s** after the last stroke (one timer for all cells: each new stroke starts it again). This
  time is equal to the recognition pause (§5.1; owner approval 2026-11-07). A pen press that does not write (a tap, the
  eraser, a button) stops the writing timer immediately; a redraw still waits until the pen lifts,
  because a pen touch on the board keeps the redraw until its lift ([§5.2](#52-input-decisions)). A finger press does not stop it. A control that a
  finger operates stops it at its release, on the control (owner approval 2026-11-07). The app
  reads each number after the recognition pause (§5.1), but the typed numbers show only when the
  writing stops. Thus the player can write in many cells, one after the other, also with a slow
  movement to the next cell: only the ink changes on the screen, and an update with the UI waveform
  does not stop the ink in the next cell (owner decision 2026-11-02). Ink in the area does not wait
  for an older update there. The pixels of the x or of the "?" also wait for this redraw, thus they
  can stay under the ink until the writing stops (§5.1; owner decision 2026-11-04).

**Start and stop of the program** (review of the prototype, 2026-11-12). In the frontend mode, one
open of the app is one process:

- When the program closes the socket or stops, AppLoad closes the window. A backend stays in the
  background unless the frontend stops it. Thus the frontend stops the program when its window
  closes (AppLoad calls `unloading()` of the frontend).
- The program saves the game, removes the waiting ink ([§14.3](#143-game-in-progress-kept-when-the-app-closes))
  and stops when its window closes by any cause: the close button of the app ([§9](#9-the-menu)), the
  X of the AppLoad top bar, the stop message of AppLoad, a "frontend closed" message with the count
  0, or the end of the connection. A program never runs with no window.
- If no frontend connects in **10 s** after the start, the program saves the game and stops. Reason:
  a frontend that cannot load (for example with an AppLoad that is too old) must not leave a program
  in the background (LCH-2; owner decision 2026-11-12).

**Rotation and top bar.** A QML frontend has no public value for the rotation of the tablet and no
public function for the top bar of AppLoad. The frontend uses the value `globalRotation` and the
function `swipeFromTheTop()` of the AppLoad window. It also reads the values `fullscreen` and
`minimized` of that window (**Window mode** below). These four are internal names of AppLoad: examine
them after each update of AppLoad. The rotation gets to the program as before: the frontend gives the
rotation of the AppLoad window to the framebuffer item, and AppLoad sends it to the program on the
qtfb connection. With them, the app shows its layout for the rotation of the tablet
([§3.3](#33-landscape)), also when it starts with the tablet in landscape, and a drag from the top
edge shows the top bar of AppLoad (owner approval on the tablet, 2026-11-12). If the frontend cannot
find the rotation value or the top bar function, the app stays in portrait and operates fully, and
the log gets one line. The app never shows a turned or a cut screen.

**Window mode** (owner decision 2026-11-12). A long press on the icon of the app in AppLoad opens the
app in a small window: the manifest of an app with a QML frontend cannot turn this off. In a window
that is not the full screen, the app operates with a scaled picture, and the frontend shows no pen
area. The ink is slower there. The frontend knows the full screen, and a minimized window, from the
values `fullscreen` and `minimized` of the AppLoad window (internal names, above). If it cannot find
the window, it knows the full screen only from the picture: the scale is 1 and the offset is 0, and only when the frontend also knows the size of the framebuffer (AppLoad 0.6.0 or newer). Without that size, the pen area does not show.

The Paper Pro Move uses the frontend, as the Paper Pro.

**External mode.** Without the socket argument, the program runs as an external app, as the releases
before 2026-11-12: it connects to qtfb with `QTFB_KEY`, and it gives the pen area in the file
`/tmp/sudoku-pen-region` ("x y width height", or empty). This mode stays for an update of the app
from a release before 2026-11-12 ([§9.2](#92-updates)): AppLoad keeps the old manifest until the
interface starts again or the user taps **Reload**, thus the new program first runs as an external
app.

- The old ink patch (`sudoku-penregion.qmd` in `/home/root/xovi/exthome/qt-resource-rebuilder/`) is a
  QML patch of the AppLoad window for qt-resource-rebuilder. It reads the file each 15 ms and puts an
  area with the Pen screen mode of xochitl at the rectangle. No release from 2026-11-12 has this
  file, and the app does not install it. Only the patch that an earlier release put on the tablet can
  be there.
- xochitl reads the patch only when it starts. The app uses the area only if the patch was installed
  before xochitl started. Without the patch, the app sends the ink so that an update never touches
  changed pixels of an update in progress.
- An update of the tablet software or of AppLoad can stop the patch. Then the window opens, but the
  ink can have gaps.
- In the external mode, the app keeps the old patch, its stamp file `sudoku-penregion.json` and
  `/tmp/sudoku-pen-region`. The app deletes these three files only when it runs in the frontend mode
  (owner decision 2026-11-12). The app no longer reads or writes the stamp file (before: owner
  decision 2026-11-01, it gave the version and the checksum of the installed patch).
- The texts "when the ink patch is not active" of [§5.2](#52-input-decisions) and
  [§6.2](#62-highlights) apply only to this mode. In the frontend mode, the program always operates
  as with the pen area in use.

**Crisp pixels in the pen area** (owner approval 2026-11-07, on the tablet). The pixel conversion of
xochitl for the pen waveform sends gray pixels (the anti-aliased edges of a drawing) through the
color dither of the panel. Thus the ink of the pen, the pencil marks and the x have no anti-aliasing:
each pixel of these drawings is fully the color of the drawing (black for the ink, `gray15` for the
marks and the x) or the pixel that was under it. The gain comes from the crisp pixels, not from a
different waveform. The board lines and the micro-cell lines also have no anti-aliasing (owner
approval 2026-11-08): the board lines are black on full pixels, and the micro-cell lines show the
selected gray as a pattern of `gray15` and white pixels ([§4.1](#41-types-of-cell)). The panel has no
gray particle: a flat gray pixel is a colored dither on the panel, and a 16×16 tile with 16 or more
flat gray pixels loses the clean text path for the digits in it. Thus a lighter line must be a
pattern of dark and white pixels. Since 2026-11-08, all other drawings of the app also have no
anti-aliasing (owner approval on the tablet, build `dev/no-antialias`): the numbers, the "?", the
menu, the panels, the dialogs, the texts, the result card and the small boards of the Checkpoints
panel with their mark dots. Their colors and grays do not change: no gray becomes a pattern. The
manual pages are prepared images: the app copies their pixels, and they keep the anti-aliasing of
the images. Exception (owner decision 2026-11-10): the pale screen behind the delete dialogs and the restart dialog (a white blend, alpha 0.6, `Canvas::veil`) is the only drawing that blends: a black pixel becomes gray 153. It is not a pattern, and the dialog on it is a crisp drawing. The micro-cell lines and the swatches of
the Micro-cell lines section ([§10](#10-cell-colors-panel)) are the only drawings that show a gray
as a pattern. The dots of the pattern are `gray15`, not black: the display code of xochitl gives a
rectangle that was pure black and white a mono waveform, and a color that then appears in it is
washed out or has a wrong tint (DECISIONS.md, 2026-11-07 iteration 1 and 2026-11-08 iteration 1
rejected). This is the behavior for all players: no setting, no
environment variable and no file changes it, and it is the same in all four layouts, in the first
frame, in a redraw, in the snapshot tool, in the bench and in the videos.

The close button shows the reMarkable interface again. AppLoad draws a black line of 2 px around the
window of each app, also in full screen. The app cannot remove it. The app does not put content at
the outer 2 px of the screen that is necessary to play. The line was measured in the window of an
external app (DECISIONS.md, 2026-10-25); it is not examined yet in the window of the frontend.

### 14.5 Puzzle generation

A generator with a seed makes each puzzle. Each puzzle must have **only one solution**. The generator
makes the puzzle for the selected mode. The puzzle is a function of the seed, the mode, the symmetry
and the version of the generator. No mode needs a guess, and no mode needs a technique that assumes
that the puzzle has only one solution (owner decision, 2026-10-25).

The generator has three versions (refer to **Versions** below). A new game always has **version 3**
(owner approval 2026-11-17): Start new game, a level button of the result card, the first start and
the puzzle that the app makes in the background. Versions 1 and 2 stay only to examine saved games.

**The solver of version 3** (owner approval 2026-11-17). A human-style solver (`src/solver.rs`) puts
the techniques in eight groups, from the easiest to the most difficult. The order of the groups is
fixed:

| Group | Name | Techniques |
|---|---|---|
| 1 | Box singles | A full house (a row, a column or a box with one empty cell), and a hidden single in a box |
| 2 | Line singles | A hidden single in a row or in a column |
| 3 | Naked singles | Naked single |
| 4 | Locked candidates | Pointing and claiming |
| 5 | Subsets | Naked and hidden pairs, triples and quads |
| 6 | Fish | X-Wing, Swordfish, XY-Wing |
| 7 | Wings | Skyscraper, 2-String Kite, XYZ-Wing, W-Wing, simple colouring, Jellyfish |
| 8 | Chains | X-Chain, XY-Chain and other alternating inference chains (AIC) |

- At each step, the solver uses the easiest group that can make progress. Then it starts again from
  the easiest group.
- The groups 1 to 3 put a number in a cell. The groups 4 to 8 only remove candidates.
- A **stop** is one sequence of one or more steps of the groups 4 to 8 between two singles: a time
  when no single is possible. Two removal steps one after the other are one stop.
- The **grade** of a puzzle is the most difficult group that the solver used, and the quantity of
  stops. The grade is a function of the starting numbers only.

**The modes of version 3** (owner approval 2026-11-17). Four values together set the difficulty of a
mode, not only the technique group:

| Mode | Most difficult group that is permitted | The puzzle must need | Minimum of starting numbers | Maximum of stops |
|---|---|---|---|---|
| 0 (Easy) | Naked singles (groups 1 to 3) | Nothing more | 44 | 0 |
| 1 | Box singles (group 1) | Nothing more | 38 | 0 |
| 2 (the first game) | Line singles (groups 1 and 2) | A line single | 34 | 0 |
| 3 | Naked singles (groups 1 to 3) | A line single or a naked single | 31 | 0 |
| 4 | Locked candidates (groups 1 to 4) | A locked candidate | 28 | 2 |
| 5 | Fish (groups 1 to 6) | A subset or a fish | None | No limit |
| 6 (Hard) | Chains (all groups) | A wing or a chain | None | No limit |

Mode 0 permits naked singles, and the modes 1 and 2 do not (owner approval 2026-11-17). The minimum
is a floor, not an exact quantity: the limited solver can refuse removals, thus a puzzle can have
more starting numbers than the minimum. A puzzle of the modes 0 to 4 never has fewer starting numbers
than the minimum of its mode. This document gives no exact quantity and no upper limit of starting
numbers for version 3 (the measured ranges are in `DECISIONS.md`, 2026-11-17). The generator has no
limit on the quantity of possible moves (owner approval 2026-11-17).

**The procedure of version 3** (owner approval 2026-11-17). For each attempt, the generator:

1. Makes a full, correct grid (as version 2).
2. Removes starting numbers in a random order. A removal stays only if the solver, limited to the
   permitted group of the mode, completes the grid with a quantity of stops that is not more than the
   maximum of the mode. Thus the puzzle has only one solution. The removal stops at the minimum of
   the mode.
   A **symmetric** puzzle removes a cell and its partner together, in a random order of the pairs.
   The partner of cell (r, c) is cell (8 − r, 8 − c). The center cell (4, 4) has no partner: it is
   removed alone. If the removal of a pair does not stay, the two cells come back. A symmetric puzzle
   skips a pair that goes below the minimum of the mode, and continues with the other cells.
3. Grades the puzzle with the solver, limited to the permitted group of the mode. The generator
   accepts the puzzle if the most difficult group that the solver used is the needed group of the
   mode ("The puzzle must need"), or a more difficult group.
4. If the puzzle is not accepted, makes a new attempt (a maximum of 400 attempts). If no attempt of
   the 400 is accepted, the puzzle is the first attempt with the most difficult group. Then the
   puzzle can be easier than its mode needs (owner decision 2026-11-17: the rule of 2026-11-02 also
   applies to version 3).

The result does not depend on the quantity of threads. In tests on the computer (1000 seeds for each
mode and each symmetry), the generator accepted all puzzles of version 3 with no fallback, and the
slowest puzzle took 31 ms (mode 6, symmetric). The time on the tablet is not measured (refer to
`DECISIONS.md`, 2026-11-17).

**Version 2** (owner decision 2026-10-25; frozen 2026-11-17). Version 2 made the new games from
2026-10-25 until version 3. Each mode had a most difficult group of techniques (a level). The puzzle
of a mode needed a technique of its level, and no technique of a more difficult level:

| Mode | Level: the techniques that the mode adds | Starting numbers |
|---|---|---|
| 0 (Easy) | Singles: full house, naked single, hidden single | 44 (symmetric: 44 or 45) |
| 1 | Singles | As few as possible |
| 2 | Locked candidates: pointing, claiming | As few as possible |
| 3 | Naked and hidden pairs, triples and quads | As few as possible |
| 4 | X-Wing, Swordfish, XY-Wing | As few as possible |
| 5 | Skyscraper, 2-String Kite, XYZ-Wing, W-Wing, simple colouring, Jellyfish | As few as possible |
| 6 (Hard) | X-Chain, XY-Chain and other alternating inference chains (AIC) | As few as possible |

The solver of version 2 uses these techniques, from the easiest to the most difficult. For each
attempt, the generator of version 2:

1. Makes a full, correct grid.
2. Removes starting numbers in a random order. A removal stays only if the solver, with only the
   techniques of the level of the mode, can complete the grid. Thus the puzzle has only one solution.
   Easy stops at 44 starting numbers.
   A symmetric puzzle removes a cell and its partner together, as in version 3. A removal of a pair
   stays only if the solver (with only the techniques of the level of the mode) can complete the
   grid; else the two cells come back. A symmetric Easy puzzle never goes below 44 starting numbers:
   the generator skips a pair that goes below 44, and continues with the other cells. Thus it has 44
   or 45 starting numbers (owner decision 2026-11-07: accept 45). 81 − 44 = 37 is odd, thus the
   center must be removed to get 44; when the solver needs the center, the puzzle stops at 45 (16 of
   300 sample seeds gave 45). The other modes remove as many as possible, the same as a puzzle that
   is not symmetric.
3. Grades the puzzle with all techniques. If the puzzle does not need the level of the mode, the
   generator makes a new attempt (a maximum of 400 attempts). If no attempt of the 400 needs the
   level of the mode, the generator gives the attempt with the most difficult grade (the first of
   them). Then the level of the puzzle can be easier than the level of the mode (owner decision
   2026-11-02).

The quantities 44 and "44 or 45" for Easy are rules of version 2 only.

The generator uses its own random number generator (SplitMix64). Thus a change of a library does not
change the puzzle of a saved seed. The code is in `src/generator.rs`.

**Symmetry** (owner approval 2026-11-07). A symmetric puzzle has 2-way rotational symmetry (a half
turn, 180°): cell (r, c) is a starting number if and only if cell (8 − r, 8 − c) is a starting
number. The symmetry is an input of the generator: the puzzle is a function of the seed, the mode, the
symmetry and the version. A symmetric puzzle uses a different random sequence from the puzzle of the
same seed that is not symmetric. The versions 2 and 3 have the symmetry option, with the same meaning
(owner approval 2026-11-17). Version 1 has no symmetry. The symmetry option did not change the
puzzles of version 2 that are not symmetric: the same seed and mode gave the same puzzle as before
the option, and the generator version stayed 2. In tests of version 2 on the computer, the symmetric
puzzles of all modes got to the level of their mode, and the slowest Hard puzzle took 23 ms. The
puzzle of the next game that the app makes in the background (`early.rs`) has the seed, the mode and
the symmetry as its key, and it has the current version (3).

**Versions.** A change of the generator gives a different puzzle for the same seed. Thus each game and
each result has the version of the generator. The possible versions are (owner approval 2026-11-17):

| Version | Modes | Symmetry | Use |
|---|---|---|---|
| 1 (before 2026-10-25) | 0 to 4 | Never symmetric | Only to examine saved games |
| 2 (2026-10-25 to 2026-11-17) | 0 to 6 | Symmetric or not | Only to examine saved games |
| 3 (from 2026-11-17) | 0 to 6 | Symmetric or not | All new games |

- Version 1 had five modes (0 to 4) and set only the quantity of starting numbers (44, 37, 31, 27,
  24). A game file with no version is version 1.
- The versions 1 and 2 are frozen (owner approval 2026-11-17): each puzzle of version 1 and of
  version 2 (symmetric and not symmetric) is the same, bit for bit, as in the release before
  version 3. The random sequence of version 2 does not depend on the number of the current version.
- The app makes new games only with the current version (3).
- A saved game of version 1 or 2 that is in progress opens and continues. A completed game keeps the
  version of its puzzle in its result. The next game is version 3.
- A saved game is correct only if its puzzle is the puzzle of its own version
  ([§14.3](#143-game-in-progress-kept-when-the-app-closes)). The app does not use a game file with a
  version that is not 1, 2 or 3, and it does not stop (PER-5).
- When the app opens a results database of version 1, it moves the rows to the new table with
  generator version 1. A row that the app cannot use stays in the file, in the table `results_v1`.

### 14.6 Installer

`install.sh` installs the app on the tablet from a computer (macOS or Linux). Each release has this
file. It installs the archive of its release. release.yml writes the version and the checksum of
the archive into it. A release has no ink patch file (owner decision 2026-11-12). For an older
release that has an ink patch, refer to step 2. The command for the latest stable release is:

```bash
curl -fsSL https://github.com/garbles/sudoku/releases/latest/download/install.sh | bash
```

The installer has these requirements (owner decision, 2026-10-27):

- **One script.** All steps are in one file. A copy from git (with no version) installs the latest
  stable release.
- **Version.** In step 2, a menu asks for the version: "The latest version" (the default) or "A
  different version". "A different version" shows a second menu with all releases from the GitHub
  API, the newest first: the name, the type (`latest`, `stable` or `preview`) and the date (UTC).
  More than 10 rows scroll. In a terminal, the user moves with the arrow keys (or `j` and `k`),
  selects with Enter and stops with `q`. After the selection, the menu changes to one line with
  the version. With an input file (the tests), the rows have numbers and the user types a number.
  If GitHub does not give the list, the user types the name of the version. A name with characters
  other than letters, digits, `.`, `_` and `-` stops the installer.
  `SUDOKU_VERSION` selects a release with no question, for example `v0.1.2` or the preview version
  `pre-1a2b3c4` (`0.1.2` gets the prefix `v`). For a version that is not the latest, the installer
  reads the checksum of the archive from `version.json` of that release, and also the checksum of the ink patch (`patch_sha256`) if that release has it. If GitHub does not have the release, the
  installer stops. For a preview version, it shows a warning.
- **Idempotent.** Each installation step (4 to 11) examines the tablet or the computer first. If
  the step is done, the installer shows "(done already)" and does not change it. Steps 1 to 3 always
  operate: they examine the programs, download the release and connect. A second run with all steps
  done changes nothing on the tablet.
- **Instructions.** When the user must do something, a box tells the user what to do, step by step.
  Then the installer waits for Enter (or `q` to stop), and examines the step again.
- **Colors.** The output uses ANSI colors (256-color palette) and Unicode symbols. `NO_COLOR` turns
  the colors off.
- **Tests.** `tests/install/run.sh` runs the installer with fake `ssh`, `ssh-keygen` and `curl`
  programs. `tests/install.rs` examines the scenarios. `scripts/build.sh` makes the screenshots
  `images/install-*.png` from them. `tests/install/tty.py` runs a scenario in a terminal and
  pushes keys, for the images of the version menus.

The steps:

| Step | Examination | Action |
|---|---|---|
| 1. Programs | `ssh`, `ssh-keygen`, `curl`, `tar` and `sha256sum` or `shasum` | If a program is missing, the installer tells how to install it and stops. |
| 2. Download | – | Asks for the version (or uses `SUDOKU_VERSION`). For a version that is not the latest, downloads `version.json` of that release. Downloads `sudoku-<version>.tar.gz` of the release, and compares its SHA-256 checksum. A release with no patch fields in `version.json` has no ink patch, and the installer downloads none. For a release whose `version.json` has `patch_sha256` (a release before the frontend), the installer does as before for that release: it also downloads the ink patch `sudoku-penregion.qmd` of the release and compares its checksum (owner decision 2026-11-12). If a checksum is not correct, the installer stops. |
| 3. Connection | SSH to `REMARKABLE_HOST` if it is set, else to `10.11.99.1` (the USB cable). The installer tells which of the two it uses | No answer on USB: instructions for the USB cable. No answer on Wi-Fi (`REMARKABLE_HOST`): instructions for Wi-Fi, then a menu: "Try again" (Wi-Fi again) or "Use the USB cable" (the installer continues with `10.11.99.1`). Connection refused: instructions for developer mode (with the caution that it erases the tablet). Changed host key: the installer removes the old key after a confirmation. |
| 4. SSH key | `~/.ssh/id_ed25519_remarkable`, and the tablet accepts it | Makes the key (ed25519, no passphrase). Adds it to `/home/root/.ssh/authorized_keys`, with a different key of the computer or with the root password. The installer tells where the password is (Settings > General > Help > About > Copyrights and licenses). Shows the tablet model and software version. A tablet that is not a Paper Pro or a Paper Pro Move needs a confirmation. On a Paper Pro Move, a warning tells that the app has not been tested on a real Paper Pro Move, and where to report a problem. |
| 5. Vellum | `/home/root/.vellum/bin/vellum` | Examines the internet connection of the tablet (instructions for Wi-Fi). Downloads the latest Vellum bootstrap script on the computer (curl examines the TLS certificate) and runs it on the tablet. The installer keeps no checksum of this script, because each Vellum release changes it. |
| 6. AppLoad | `/home/root/xovi/extensions.d/appload.so`, and this AppLoad is v0.6.0 or newer ([§14.4](#144-launcher); owner decision 2026-11-12): `appload.so` has the text `fbRotation`, which came with 0.6.0 (the text `ApploadUtils` of `DisplayMethodArea` is in 0.5.1 and later, thus it is not sufficient) | Examines the internet connection of the tablet (instructions for Wi-Fi). Then `vellum update`, then `vellum add appload`. When AppLoad is on the tablet but is older than 0.6.0, the installer runs `vellum update && vellum add -u appload` (owner decision 2026-11-12): Vellum is a wrapper of apk, and `vellum add appload` does not update an installed AppLoad. This command was not run on the tablet (its AppLoad was the latest; DECISIONS.md), and the `fbRotation` check is not examined there yet. A new AppLoad loads only when the interface starts: refer to step 11. Only the installer examines the AppLoad version: the update of the app ([§9.2](#92-updates)) does not. |
| 7. Hashtable | The state of Vellum after an update of the tablet software (the warning "reenable has not been run" from `vellum info remarkable-os`), and `/home/root/xovi/exthome/qt-resource-rebuilder/hashtab` | When Vellum does not report a change, the step skips when the hashtab file exists; else it tells the user that the screen stops for 1 to 2 minutes, then runs `xovi/rebuild_hashtable`. When Vellum reports a change, first tells the user "The tablet software changed. The installer updates Vellum and the xovi files." and examines the internet connection of the tablet (instructions for Wi-Fi). Then it tells the user that the screen stops for 1 to 2 minutes, shows "Updating Vellum after the tablet software change...", runs `vellum upgrade` and `vellum reenable`, and rebuilds the hashtable also when the hashtab file exists. If the command fails or Vellum still reports a change, the installer stops with "Vellum could not update the packages after the tablet software change." |
| 8. Ink patch | A release with no patch fields: `xovi/exthome/qt-resource-rebuilder` on the tablet has no `sudoku-penregion.qmd` and no stamp file `sudoku-penregion.json`. A release with `patch_sha256`: the SHA-256 checksum of `sudoku-penregion.qmd` on the tablet and the checksum in its stamp file are equal to the checksum of the downloaded patch | A release with no patch fields: deletes the old ink patch and its stamp file from the tablet, if they are there. An installation before 2026-11-12 put them there ([§14.4](#144-launcher)). A release with `patch_sha256` (owner decision 2026-11-12: as before for that release): copies the ink patch to the tablet and does not delete it. The tablet examines the checksum before it replaces the patch. Then the installer writes the stamp file (`{"version": "<version>", "sha256": "<checksum>"}`) with the version of the installer and the checksum. If only the stamp file is missing or different, the installer writes it, and step 9 does not start xovi again. |
| 9. xovi | `xochitl` has `xovi.so`, step 8 did not replace the patch (only a release with `patch_sha256`), and step 7 made no update after a change of the tablet software | Runs `xovi/start` (the user interface starts again). A replaced patch operates only after this start. After a change of the tablet software, it shows "xovi must start again after the tablet software change." and starts xovi, also when xovi is on, after the message for the ink patch when that also applies. If step 7 showed the warning that the screen stops, this step does not show it again. A deleted patch (a release with no patch fields) is not a cause of a start of the interface, in this step or in step 11 (step 11 gives the three causes): the old patch does nothing in a window of the frontend, and each start of the interface has a risk (owner decision 2026-11-12). |
| 10. Power button starter | The systemd unit `xovi-tripletap` is enabled and active | When the step is not done, shows the two information lines: "After a restart, xovi is off, and AppLoad is not in the menu." and "A triple press of the power button starts xovi again." Then examines the internet connection of the tablet (instructions for Wi-Fi), shows "Installing the power-button starter...", runs `vellum update`, then `vellum add tripletap`, and examines the service. If the service is not on, shows "Repairing the power-button starter...", runs the starter's `/home/root/xovi-tripletap/enable.sh` if it is present (else `vellum reenable` and `systemctl start xovi-tripletap`), and examines the service again. On success, shows "The power button starts xovi." If Vellum fails or the service is still not on, the installer stops before Sudoku. |
| 11. Sudoku | The AppLoad folder `sudoku` on the tablet has all files of the folder `sudoku/` of the archive (a release with the frontend: `sudoku`, `manifest.json`, `resources.rcc`, `backend/entry`, `external.manifest.json` and `icon.png`, [§14.4](#144-launcher)), and the SHA-256 checksum of each of them is equal to the checksum of that file in the archive (before 2026-11-12: only `sudoku`) | Copies the archive to the tablet and replaces the AppLoad folder `sudoku` only after all checks. The saved data (§14.1–14.3) does not change. Then the installer runs `xovi/start` (the interface starts again after the app folder is on the tablet) in exactly these three cases: the type of the manifest of the app on the tablet changed (an older release has only `external.manifest.json`); the app folder was not on the tablet before; step 6 updated AppLoad. Reason: AppLoad reads the manifests only when the interface starts and at **Reload**, and a new AppLoad loads only when the interface starts (§14.4). Thus a tap on Sudoku in AppLoad opens the app with the frontend, with no other action of the user (owner decision 2026-11-12). |

At the end, a box tells how to open the app. After a restart of the tablet, xovi is off and AppLoad
is not in the menu. Press the power button 3 times to start xovi. The screen starts again after some
seconds. The user does not run the installer again to start xovi after a restart. After an update of
the tablet software, the user runs the installer again: it updates Vellum and the xovi files, and it
starts xovi again (owner report 2026-11-03). The header comment of `install.sh` gives a new version
of Sudoku, for example, as the reason to run the installer again. It does not give a restart of the
tablet as a reason, because the power button starts xovi (owner decision 2026-11-03).

**Installer rules**. The tests give these IDs:

| ID | Rule | Source |
|---|---|---|
| INS-1 | The installer installs the power-button starter after it starts xovi and before it installs Sudoku. The new step is step 10 of 11; the Sudoku step is step 11; the header lists 11 steps. | owner decision 2026-11-03 |
| INS-2 | Step 10 is done exactly when `systemctl is-enabled xovi-tripletap` and `systemctl is-active xovi-tripletap` both succeed. When it is done, the installer shows "The power button starts xovi." with "(done already)" and changes nothing. A second run with all steps done changes nothing. | owner decision 2026-11-03 |
| INS-3 | When step 10 is not done, it examines the internet connection of the tablet first (the Wi-Fi box and the pause, as steps 5 and 6). Then it runs `vellum update`, then `vellum add tripletap`, and then examines the service. If Vellum fails, the installer stops with "Vellum did not install the power-button starter." If the service is not on, the installer tries the repair: the starter's `/home/root/xovi-tripletap/enable.sh` if it is present, else `vellum reenable` and `systemctl start xovi-tripletap`. Then it examines the service again. If the service is still not enabled and active, the installer stops with "The power-button starter is not on." Sudoku is not installed. | owner decision 2026-11-03 |
| INS-4 | After step 10 succeeds, the installer shows "The power button starts xovi." The step changes no other step and no app data. The two info lines are: "After a restart, xovi is off, and AppLoad is not in the menu." and "A triple press of the power button starts xovi again." | owner decision 2026-11-03 |
| INS-5 | The final box gives the approved restart lines: "After a restart, xovi is off. AppLoad is not in the menu." / "Press the power button 3 times to start xovi. The screen" / "starts again after some seconds." The installer shows the box only after step 11 succeeds. A run that does not reach step 11 does not show it. | owner decision 2026-11-03 |
| INS-6 | The starter starts xovi only on a triple press of the power button. It does not start xovi at boot. A triple press while xovi is on starts the interface again. | owner decision 2026-11-03 |
| INS-7 | When Vellum says that the tablet software changed (the warning "reenable has not been run"), the installer runs `vellum upgrade` and `vellum reenable` before it rebuilds the xovi hashtable. Then it rebuilds the hashtable even when the hashtab file exists, and step 9 starts xovi again. The step numbers do not change (step 7 and step 9; 11 steps in total). | owner report 2026-11-03 (bead remarkable-sudoku-3ed) |
| INS-8 | If `vellum upgrade` or `vellum reenable` fails, or Vellum still reports the stale state, the installer stops at step 7 with "Vellum could not update the packages after the tablet software change." It does not rebuild the hashtable, does not start xovi and does not install Sudoku. | owner report 2026-11-03 (bead remarkable-sudoku-3ed) |

The installer output keeps its limits: the box text has at most 66 columns, and the output lines have
at most 90 columns. The new lines have 57, 56 and 32 columns (box) and 61 and 53 columns (info)
(owner decision 2026-11-03). The lines of the tablet software change have 81, 55, 74 and 59 columns
(owner report 2026-11-03).

## 15. Visual specification

| Item | Value |
|---|---|
| Screen | 1620×2160, 229 DPI |
| Board | Cells of 147 px, micro-cells of 49 px; the board from (125, 395), cell (0, 0) at (132, 402) |
| Board lines | Box and border 7 px black; cell 3 px black; each line on its own pixels between the cells (owner request 2026-11-11). No anti-aliasing: each pixel is black or white. Before, each board line had one faint anti-aliased pixel (value 191 of 255) on its right or bottom side (at offset + 2 for a 3 px line, offset + 7 for a 13 px line), and the ends of the border had pixels of 143. With the crisp lines these pixels are white: the black pixels do not change, the faint edge pixels go away (§4.1; owner approval 2026-11-08) |
| Micro-cell lines | 2 px, at 49 px and 98 px from the cell origin and the pixel after, over the full cell. A pattern of `gray15` and white pixels with the darkness of the selected gray (default `gray90`, §10): ordered 4×4 Bayer dither, matrix `[[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]`, a pixel is `gray15` when `matrix × 16 + 8 <= 255 − gray`. The pattern starts at the first pixel of each line; the row index of the matrix is the position along the line (modulo 4), the column index is the position across it (0 the offset pixel, 1 the next): `matrix[dy mod 4][dx]` for a vertical line, `matrix[dx mod 4][dy]` for a horizontal line. No other gray and no intermediate value (§4.1; owner approval 2026-11-08) |
| Numbers | reMarkable Sans Regular 104 px; starting numbers black, your numbers dark gray (`#1E1E1E`; owner approval 2026-11-04 and 2026-11-05) |
| Pencil marks | reMarkable Sans Regular 31 px, `gray15`, at the center of their micro-cell. No anti-aliasing: each pixel is `gray15` or the pixel of the empty cell under it (owner approval 2026-11-07) |
| Ink of the pen (§5.1) | Black line of 5 px with round ends and joins; the ink of a tap is a dot with a radius of 2.5 px. No anti-aliasing: each pixel is black or the pixel under it, also over a filled cell (§14.4; owner approval 2026-11-07) |
| "?" | reMarkable Sans Regular 104 px, `gray25` (owner request 2026-11-07) |
| x of a refused tap (§6.1) | Two straight lines with round ends, line width 3 px, `gray15` (the same as the pencil marks). Each line goes from -10 px to +10 px on the two axes around the center: 20×20 px between the line centers, visible extent of approximately 23×23 px. The center is the anchor point of the pencil mark of that digit: 24, 74 or 122 px from the cell origin on each axis, at the keypad position of the digit (1 at the top left, 9 at the bottom right). The x stays in its micro-cell and does not touch the cell lines. Time: the same value as the "?" (1000 ms) (owner approval 2026-11-04). No anti-aliasing: each changed pixel is `gray15` (owner approval 2026-11-07). |
| Anti-aliasing | No drawing of the app has anti-aliasing (owner approval 2026-11-08): the ink of the pen, the pencil marks, the x, the board lines, the micro-cell lines, the icons (also on the icon sheet `icons.png`), the numbers, the "?", the menu frame, the panels, the dialogs, the texts, the result card and the small boards of the Checkpoints panel with their mark dots. Each pixel of a drawing is fully the color of the drawing, or the pixel that was under it. Only the manual pages have anti-aliasing: they are prepared images, and the app copies their pixels. Exception (owner decision 2026-11-10): the pale screen is the only drawing that blends. It is a white blend (alpha 0.6, `Canvas::veil`) over the full screen, drawn before the delete dialogs and the restart dialog: a black pixel becomes gray 153. It is not a pattern. The dialog on it is a crisp drawing. The design images in `images/pro/` keep the anti-aliasing of ImageMagick for all items except the ink, the pencil marks, the x, the board lines and the micro-cell lines: they give the positions and the shapes, and the comparison accepts the edge pixels (§17). The micro-cell lines and the swatches of the Micro-cell lines section are the only drawings that show a gray as a pattern; no other gray becomes a black and white pattern (§14.4; owner approval 2026-11-07 and 2026-11-08) |
| Highlight | The same color rules as before (§4.2). It can also show while the menu or a panel is open, on the part of the board that the panel does not cover (§6.2; owner approval 2026-11-07). A number that a hint reveals has the same highlight color, with no time limit, until an action on the board (§9.5; owner approval 2026-11-24) |
| Times of writing | Recognition pause 1000 ms from the pen lift. Redraw wait 1000 ms after the last stroke. A touch that starts less than 150 ms after a pen lift has no effect (§5.1, §14.4; owner approval 2026-11-07) |
| Palette | Gray `#AEAEAE`, White `#FFFFFF`, Yellow `#FFD740`, Blue `#408CFF`, Red `#FF8E8E`, Green `#48D630`, Cyan `#6FCFE6`, Magenta `#E650E0`, Orange `#FF9A1F` (owner approval 2026-11-04 and 2026-11-05). The board, the panel dots, the manual and the images all use this palette. |
| Default colors | Starting Gray `#AEAEAE`, clash Red `#FF8E8E`, highlight Cyan `#6FCFE6`, completed groups Green `#48D630` |
| Background of a filled cell | First rule that applies: clash (also the revealed incorrect number), highlight (also a revealed number), completed, starting number, white (§4.2, §9.5; owner approval 2026-11-24) |
| UI text | reMarkable Sans Medium 25 px (menus, meter labels). The version value and the text of an update state are reMarkable Sans Regular 25 px (§9.1, §9.2). |
| Secondary text | `gray25` (`#404040`) for all secondary text and marks: the result card text (also "N hints used"), the box text of the Hint panel ("N hints used", "Erase it to continue.", "Erase one to continue."; §9.5), the "?", the box labels and the column headings of Statistics and of the completed games list, the help line and the row text of the Checkpoints panel and the mark dots of the small boards, the Licenses screens (intro text, versions, the version and license line), the page number "n / total" (Regular 28) of the completed games list, the Licenses screens and the manual pages (owner decision 2026-11-10), the text rows of the update states, the two text lines of each dialog, the pages of the manual and the labels of the icon sheet `images/pro/icons.png`. No text uses `gray40` (`#666666`): it was hard to read on the tablet (owner request 2026-11-07). The micro-cell line setting 40 of the Cell colors panel stays (§10), and the other grays do not change. Since 2026-11-08 no pixel of the app is `gray40`: the micro-cell lines show the selected gray as a pattern of `gray15` and white (§4.1). The only exception is the anti-aliasing of the manual pages: an edge of a darker text or line there can have single pixels of this value. |
| Result card | 2 px black frame, white. Portrait: x 125–1494, y 1813–2133. Landscape: a column of 322 px, y 125–1494, x 48–370 (left-handed) or x 1790–2112 (right-handed). "Completed in" Regular 30 `gray25`; time Medium 96 (portrait) or Medium 72 (landscape), black; comparison Regular 25 `gray25`; divider 2 px `gray70`; "New game" Medium 28; level buttons with a 2 px black frame (not available: `gray80` frame, `gray70` label, no meter). With 1 or more hints: "N hints used" Regular 30 `gray25`; portrait: baseline y 1879, right edge x 725; landscape: baseline y 440, start x 76 (left-handed) or x 1818 (right-handed) (owner approval 2026-11-24). §8.3 gives all positions (owner approval 2026-11-07). |
| Toolbar | x 1508–1620, slots of 112 px, icons of approximately 40 px, round strokes of 3 px. Top slots: Menu 0, Hint 1, Cell colors 2, Settings 3, Undo 4, Redo 5, Checkpoints 6. Bottom slots: New game 0, Statistics 1, Help 2 (§9; owner approval 2026-11-24) |
| Hint icon | A lightbulb: a 40 px line icon with 3 px strokes (round ends and joins, no fill), a bulb outline with a short base line below it, at the center of top slot 1 (y 112–223). From the center, y down: the bulb is a closed line through the points (12 cos a, −6 + 12 sin a) for a = 135° + 15° × k, k = 0 to 18 (through the top (0, −18)), then (6, 12) and (−6, 12); the base is a line from (−5, 18) to (5, 18). Size with the strokes: 27×39 px (the values of the design image scripts, `scripts/ui-lib.sh`). Black; white on black while its panel is open; `gray70` on a complete puzzle. The icon sheet `icons.png` shows it (§9.5; owner approval 2026-11-24) |
| Hint count on the button | Medium 24 px, the color of the icon. Its left is 18.5 px right of the center of the icon and the top of its digits is 8.5 px below it: 74 px and 64 px from the slot origin (x 1582, y 176 in portrait, left-handed); baseline 81 px below the slot top (y 193). Only with the menu open and 1 or more hints; above 99: "99+"; the text stays 4 px or more inside the slot (§9.5; owner approval 2026-11-24) |
| Bookmark icon | Closed line of 3 px through (-12,-18), (12,-18), (12,18), (0,8), (-12,18) from the center of top slot 6 (y 672–783). Black; white on black while its panel is open; `gray70` on a complete puzzle (owner approval 2026-11-06) |
| Panels | 2 px black border, rows of 112 px, 2 px dividers, inner margin of 33 px |
| Settings panel | 400 px wide (x 1108–1507 for a left-handed player in portrait), top at y 336 (top slot 3; before the Hint button: y 224). Three switch rows, the version row, the Third-party licenses row and, in a stable or preview build, the update row (§9.1, §9.2, §9.4) |
| Hint panel | Top at y 112 (top slot 1). Portrait: 500 px wide, x 1008–1507 (left-handed), text inset 34 px. Landscape: 392 px wide, x 1656–2047 (left-handed) or x 112–503 (right-handed), text inset 20 px. White, 2 px black border, 2 px black line below the first row (top + 112 to + 113, y 224–225; the box starts at y 226). Row of 112 px: the lightbulb (center 20 px after the inset) and "Reveal one number" Medium 28, 62 px after the inset; black, or `gray70` when no hint is available. Box: first baseline 50 px below its top. Hint available: "N hints used" Regular 28 `gray25`, box 84 px, panel 198 px. Else "Incorrect number revealed" or "Numbers clash" Medium 28 black, then "Erase it to continue." or "Erase one to continue." Regular 25 `gray25` 37 px lower, box 122 px, panel 236 px (§9.5; owner approval 2026-11-24) |
| Cell colors panel | 800 px wide (two columns of 400 px), three rows of 360 px, y 224–1304. x 708–1507 (left-handed, portrait), x 1248–2047 (left-handed, landscape), x 112–911 (right-handed). Vertical line of 2 px at 400 px from the left of the panel. Section title 33 px, grid 32 px from the left of the column; grid cells 112×90 px (owner approval 2026-11-04 and 2026-11-05). Swatches of the Micro-cell lines section: a 19 px circle with a 2 px ring; the gray items show their pattern (§4.1) on a white disc with a radius of 17.5 px inside the ring, the pattern `matrix[dy mod 4][dx mod 4]` from the pixel (cx − 19, cy − 19); None is a white dot (§10; owner approval 2026-11-08) |
| Checkpoints panel | 600 px wide, top at y 672. x 908–1507 (left-handed, portrait), x 1448–2047 (left-handed, landscape), x 112–711 (right-handed). White, 2 px black border. Save row of 112 px; no checkpoint: the panel ends at y 976; else rows of 180 px, the panel ends at y 784 + 180 n, at most y 1504 (§9.3; owner approval 2026-11-06; the y values moved down by 112 px with the Hint button, owner approval 2026-11-24) |
| Checkpoint row | Small board of 155 px with cells of 17 px, digits Regular 14, mark dots of 2×2 px `gray25`; text Regular 25 `gray25`; button 141×71 px, text Medium 25; bin icon of the games list (§9.3; owner approval 2026-11-06) |
| Close button | Circle of 38 px, 3 px stroke, center (55.5, 55.5) |
| Difficulty meter | "Easy" to "Hard" across 440 px; 7 stops; the current stop is a knob with a radius of 13 px |
| New game panel | 506 px wide, two rows of 112 px and a last row of 110 px, with 2 px black dividers: the slider, Symmetrical, Start new game. Top at the top of the bottom toolbar slot − 226 px (portrait: y 1822; before: y 1936). Label "Symmetrical" Medium 25 px, black, x at panel left + 33, baseline at the row center + 9; the switch of the Settings panel, 33 px from the right edge (§11; owner approval 2026-11-07) |
| Switch (Settings panel, New game panel) | Track 72×36 px, 3 px border; knob of 28 px; 33 px from the right edge of the panel |
| Caution icon (gear) | Circle `#D62D20`, radius 10 px, 3 px white border, white "!"; center 16 px right of and 16 px above the gear center |

The values are in [`scripts/ui-lib.sh`](scripts/ui-lib.sh), in the other scripts that make the images, and in the source code of the app (`src/`).

## 16. Open questions

1. **Handwriting recognition.** The recognizer (`src/recognizer.rs`) compares the ink with the
   handwriting of 60 writers (UJI Pen Characters; refer to `assets/README.md`). For writers that are
   not in its examples, it reads 98.6 % of the digits correctly, reads 0.6 % as a different digit and
   rejects 90.5 % of the letters and symbols (360 digits and 3000 other characters; macOS, one run,
   2026-11-06). Fully reversed ink gives the same values. Ink with only the stroke directions or only
   the stroke order reversed gives the same values for digits, but the app rejects only 72.6 % of
   the other characters. Ink with only some strokes reversed is not measured. On aarch64 Linux
   (musl), the accuracy tests pass with their limits (2026-11-06). The test did not print the
   accuracy values there. It also has examples of 4 and 9 with the shapes of the typeface, and of 1
   as a straight vertical line. All examples are in the two pen directions (§5.1). Characters with the shape of a 1 (for example `l` and
   `I`) are read as 1. On the device, the owner's 4s and 9s in the shape of the typeface (written
   from the bottom up) were not read; the typeface examples correct this (`tests/fixtures/owner-ink.jsonl`).
   If a digit is often read incorrectly for a player, add examples for it: the examples of the
   owner are in `assets/owner-handwriting.jsonl` (refer to `assets/README.md`).
2. **Very long clock in a checkpoint row.** The space from the text (x 1098) to the button (x 1289) is
   191 px. From the font metrics, with no kerning: "10:00:00 played" and "99:59:59 played" are 183 px,
   and "100:00:00 played" is 197 px. Thus at 100 hours the text touches the button. The owner has not
   given a rule for this. This is a calculation, not a test on the tablet.

These items are closed:

- **Recognition pause** (closed 2026-10-25). The owner examined 0.5 s on the device: numbers with two
  strokes stay together, and single digits show quickly. Later, the owner selected a pause of 1 s
  (owner approval 2026-11-07; §5.1).
- **E-ink check** (closed 2026-10-25). The owner examined the faint micro-cell lines, the first
  palette and the gray icons on the device. All are clear. Later, the owner found the first palette too
  faint on the tablet and approved the palette in §15 (owner approval 2026-11-04 and 2026-11-05).
  On 2026-11-08 the owner approved the micro-cell lines as a pattern of `gray15` dots (§4.1).
- **Puzzle generator** (closed 2026-10-25). Refer to §14.5. Generator version 3 gives a new
  difficulty scale to the seven modes (owner approval 2026-11-17). The time of the version 3
  generator on the tablet is not measured (`DECISIONS.md`, 2026-11-17).

## 17. Image reference

[`images/move/`](images/move/) has the same images for the Paper Pro Move ([§1.1](#11-paper-pro-move)),
with the positions of the Move, except the icon sheet `icons.png` (the icons have the same size on the two
devices). This table gives all the images in [`images/pro/`](images/pro/) and the sections that tell about them. The
images that show pencil marks or an x on the board (for example `screen-in-progress.png` and
`screen-invalid-mark.png`) show them with no anti-aliasing, as the app draws them
([§15](#15-visual-specification); owner decision 2026-11-07). The app draws all items with no
anti-aliasing ([§15](#15-visual-specification); owner approval 2026-11-08), but the other items of
the images (the numbers, the texts, the panels, the icons) keep the anti-aliasing of ImageMagick
(owner decision 2026-11-08): the crisp glyphs of ImageMagick and of the app are different by 1 px at
many edges, thus the anti-aliased images are the better reference for the positions and the shapes.
The images that show an empty cell
of the board, and `box.png` and `cell.png`, show the micro-cell lines as the pattern of `gray15` dots
of [§4.1](#41-types-of-cell), and all images with the board show the crisp board lines (the faint edge
pixels of the lines go away, [§4.1](#41-types-of-cell)), and the Cell colors panel images (`color-menu*.png`) show the swatches of the Micro-cell lines section
with the pattern of their gray ([§10](#10-cell-colors-panel); owner approval 2026-11-08). The manual
pages keep their gray lines (they are illustrations), except that the "helpers" pages
(`manual-helpers.png` and `manual-helpers-landscape.png`) show a scaled picture of
`screen-highlight.png` with pencil marks and the pattern, which changed with the screen. The manual
scripts and the manual text do not change. The small boards of the Checkpoints panel draw no
micro-cell lines.

The Hint button changed each image that shows the open toolbar (the lightbulb in top slot 1, and the
other top buttons and their panels one slot lower), the statistics images (the columns "Average hints"
and "Hints"), the manual pages 6 and 7 and the icon sheet (owner approval 2026-11-24).

| Image | Section |
|---|---|
| [`template.png`](images/pro/template.png) | [§1](#1-device-and-display) |
| [`screen.png`](images/pro/screen.png) | [§3](#3-the-game-screen) |
| [`box.png`](images/pro/box.png) | [§3.1](#31-layout) |
| [`cell.png`](images/pro/cell.png) | [§3.1](#31-layout) |
| [`screen-in-progress.png`](images/pro/screen-in-progress.png) | [§3.2](#32-game-screen-states), [§6](#6-helpers-pencil-mark-hiding-highlights-clashes-completed-groups) |
| [`screen-highlight.png`](images/pro/screen-highlight.png) | [§6.2](#62-highlights) |
| [`screen-unrecognized.png`](images/pro/screen-unrecognized.png) | [§5](#5-pen-and-touch-input) |
| [`screen-invalid-mark.png`](images/pro/screen-invalid-mark.png) | [§3.2](#32-game-screen-states), [§5](#5-pen-and-touch-input), [§6.1](#61-automatic-pencil-mark-hiding) |
| [`screen-completed-group.png`](images/pro/screen-completed-group.png) | [§2](#2-screens), [§6.4](#64-completed-groups) |
| [`screen-completed.png`](images/pro/screen-completed.png) | [§8.3](#83-complete) |
| [`screen-completed-menu.png`](images/pro/screen-completed-menu.png) | [§8.3](#83-complete), [§9](#9-the-menu), [§9.3](#93-checkpoints-panel) |
| [`screen-completed-landscape.png`](images/pro/screen-completed-landscape.png) (left-handed), [`screen-completed-landscape-right-handed.png`](images/pro/screen-completed-landscape-right-handed.png) | [§3.3](#33-landscape), [§8.3](#83-complete) |
| [`screen-completed-hints.png`](images/pro/screen-completed-hints.png) (the result card with the hint count) | [§8.3](#83-complete), [§9.5](#95-hint-panel) |
| [`screen-completed-hints-landscape.png`](images/pro/screen-completed-hints-landscape.png) (left-handed), [`screen-completed-hints-landscape-right-handed.png`](images/pro/screen-completed-hints-landscape-right-handed.png) (the result card with the hint count, in landscape) | [§3.3](#33-landscape), [§8.3](#83-complete), [§9.5](#95-hint-panel) |
| [`screen-toolbar.png`](images/pro/screen-toolbar.png) | [§9](#9-the-menu) |
| [`hint-menu.png`](images/pro/hint-menu.png) (the Hint panel open, a hint is available) | [§9.5](#95-hint-panel) |
| [`hint-menu-revealed.png`](images/pro/hint-menu-revealed.png) (two revealed numbers in the highlight color, the count on the button) | [§4.2](#42-cell-background-color), [§9.5](#95-hint-panel) |
| [`hint-menu-incorrect.png`](images/pro/hint-menu-incorrect.png) (a revealed incorrect number in the clash color) | [§4.2](#42-cell-background-color), [§6.3](#63-clashes), [§9.5](#95-hint-panel) |
| [`hint-menu-clash.png`](images/pro/hint-menu-clash.png) (numbers clash, no hint is available) | [§9.5](#95-hint-panel) |
| [`hint-menu-landscape.png`](images/pro/hint-menu-landscape.png) | [§3.3](#33-landscape), [§9.5](#95-hint-panel) |
| [`hint-menu-right-handed.png`](images/pro/hint-menu-right-handed.png) | [§3.1](#31-layout), [§9.5](#95-hint-panel) |
| [`color-menu.png`](images/pro/color-menu.png) | [§10](#10-cell-colors-panel) |
| [`color-menu-landscape.png`](images/pro/color-menu-landscape.png) | [§10](#10-cell-colors-panel) |
| [`color-menu-right-handed.png`](images/pro/color-menu-right-handed.png) | [§3.1](#31-layout), [§10](#10-cell-colors-panel) |
| [`color-menu-lines-90.png`](images/pro/color-menu-lines-90.png), [`color-menu-lines-40.png`](images/pro/color-menu-lines-40.png) | [§10](#10-cell-colors-panel) |
| [`new-game-menu.png`](images/pro/new-game-menu.png) (the three-row panel: slider, Symmetrical, Start new game) | [§11](#11-new-game-panel-and-difficulty) |
| [`analytics.png`](images/pro/analytics.png) | [§13.1](#131-summary) |
| [`analytics-games.png`](images/pro/analytics-games.png) | [§13.2](#132-completed-games-list) |
| [`analytics-delete.png`](images/pro/analytics-delete.png) | [§13.2](#132-completed-games-list) |
| [`licenses.png`](images/pro/licenses.png), [`licenses-text.png`](images/pro/licenses-text.png) (and `-landscape`) | [§9.4](#94-third-party-licenses) |
| [`manual-how-to-play.png`](images/pro/manual-how-to-play.png) | [§12](#12-manual-help) |
| [`manual-candidates.png`](images/pro/manual-candidates.png) | [§5](#5-pen-and-touch-input), [§12](#12-manual-help) |
| [`manual-pen.png`](images/pro/manual-pen.png) | [§5](#5-pen-and-touch-input), [§12](#12-manual-help) |
| [`manual-pen-rules.png`](images/pro/manual-pen-rules.png) | [§5](#5-pen-and-touch-input), [§12](#12-manual-help) |
| [`manual-helpers.png`](images/pro/manual-helpers.png) | [§6](#6-helpers-pencil-mark-hiding-highlights-clashes-completed-groups), [§12](#12-manual-help) |
| [`manual-mistakes.png`](images/pro/manual-mistakes.png) | [§6.3](#63-clashes), [§12](#12-manual-help) |
| [`manual-menu.png`](images/pro/manual-menu.png) | [§9](#9-the-menu), [§12](#12-manual-help) |
| [`manual-new-game.png`](images/pro/manual-new-game.png) | [§11](#11-new-game-panel-and-difficulty), [§12](#12-manual-help) |
| [`manual-finished.png`](images/pro/manual-finished.png) | [§8.3](#83-complete), [§12](#12-manual-help) |
| `manual-*-landscape.png` (9 images) | [§3.3](#33-landscape), [§12](#12-manual-help) |
| [`settings-menu.png`](images/pro/settings-menu.png) | [§9.1](#91-settings-panel) |
| [`checkpoints-menu.png`](images/pro/checkpoints-menu.png) | [§9.3](#93-checkpoints-panel) |
| [`checkpoints-menu-empty.png`](images/pro/checkpoints-menu-empty.png) | [§9.3](#93-checkpoints-panel) |
| [`checkpoints-menu-current.png`](images/pro/checkpoints-menu-current.png) | [§9.3](#93-checkpoints-panel) |
| [`checkpoints-menu-landscape.png`](images/pro/checkpoints-menu-landscape.png) | [§3.3](#33-landscape), [§9.3](#93-checkpoints-panel) |
| [`checkpoints-menu-right-handed.png`](images/pro/checkpoints-menu-right-handed.png) | [§3.1](#31-layout), [§9.3](#93-checkpoints-panel) |
| [`settings-update.png`](images/pro/settings-update.png) | [§9.2](#92-updates) |
| [`settings-up-to-date.png`](images/pro/settings-up-to-date.png) | [§9.2](#92-updates) |
| [`settings-check-updates.png`](images/pro/settings-check-updates.png) | [§9.2](#92-updates) |
| [`settings-restart.png`](images/pro/settings-restart.png) | [§9.2](#92-updates) |
| [`update-restart.png`](images/pro/update-restart.png) (the restart dialog, with the text of 2026-11-12: "The update is not complete. To complete it,") | [§9.2](#92-updates) |
| [`screen-toolbar-update.png`](images/pro/screen-toolbar-update.png) | [§9.2](#92-updates) |
| [`analytics-delete-all.png`](images/pro/analytics-delete-all.png) | [§13.1](#131-summary) |
| `analytics-landscape.png`, `analytics-games-landscape.png`, `analytics-delete-landscape.png`, `analytics-delete-all-landscape.png` | [§3.3](#33-landscape), [§13](#13-statistics) |
| `install-*.png` (6 images) | [§14.6](#146-installer) |
| [`icons.png`](images/pro/icons.png) (the icon sheet) | [§15](#15-visual-specification) |
