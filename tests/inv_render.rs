//! Tests for the rules of INVARIANTS.md that the drawn screen must obey (package C, "Rendering"). Each
//! test makes the state where the rule can break and examines the pixels. `invariants::check_app` runs
//! only in debug builds, thus the tests assert each rule directly.

mod common;
mod inv_groups;

use common::*;
use inv_groups::{board_color_error, game_with_full_row, group_cells, outside_clash, palette_rgb, ROW};
use sudoku::app::{new_game, App, Highlight, Input, Menu, Panel, Screen, Tool, OVERLAY_MS, RECOGNITION_PAUSE_MS, WRITING_IDLE_MS};
use sudoku::font::{Anchor, Fonts, Weight};
use sudoku::game::{cells, mark_bit, Cell, CellSet, Game};
use sudoku::generator::MODES;
use sudoku::layout::{self, cell_size, Button, Rect};
use sudoku::reference;
use sudoku::render::{gray, rgb_at, Canvas, Units, BLACK};
use sudoku::settings::{Color, LineGray, Section, Settings, Switch};
use sudoku::store::ResultRow;
use tiny_skia::Pixmap;

// ---- Helpers of this file. The shared helpers are in tests/common.

/// The screen of an app.
fn draw_app(app: &App, fonts: &Fonts) -> Pixmap {
    let mut pm = Pixmap::new(layout::screen_w(), layout::screen_h()).unwrap();
    sudoku::render::draw(&mut Canvas::new(&mut pm, fonts), app);
    pm
}

/// A white screen with only the text `s` on it, at the same position as the app draws it.
#[allow(clippy::too_many_arguments)]
fn text_only(fonts: &Fonts, units: Units, weight: Weight, size: f32, x: f32, y: f32, anchor: Anchor, s: &str) -> Pixmap {
    let mut pm = Pixmap::new(layout::screen_w(), layout::screen_h()).unwrap();
    let mut c = Canvas::new(&mut pm, fonts);
    c.clear();
    c.set_units(units);
    c.text(weight, size, x, y, anchor, s, BLACK);
    pm
}

/// BRD-8, §15: the value of the digits of the player (#1E1E1E).
const ENTRY_DIGIT: u8 = 0x1E;

/// The first pixel in the area (x1 and y1 not included) that is different in the two screens.
fn first_difference(a: &Pixmap, b: &Pixmap, r: Rect) -> Option<(i32, i32)> {
    (r.y0..r.y1).flat_map(|y| (r.x0..r.x1).map(move |x| (x, y))).find(|&(x, y)| rgb_at(a, x, y) != rgb_at(b, x, y))
}

/// The darkest red value in an area (x1 and y1 not included).
fn darkest(pm: &Pixmap, r: Rect) -> u8 {
    (r.y0..r.y1).flat_map(|y| (r.x0..r.x1).map(move |x| (x, y))).map(|(x, y)| rgb_at(pm, x, y)[0]).min().unwrap()
}

/// The board and the history of a game (not the clock).
fn board(g: &Game) -> Game {
    let mut b = g.clone();
    b.elapsed_ms = 0;
    b
}

/// The area of the toolbar slot with its top at y.
fn slot(y: i32) -> Rect {
    Rect::new(layout::tb_x(), y, layout::screen_w() as i32, y + layout::tb_slot())
}

// ---- BRD-6, BRD-8, MRK-1, MRK-2: the board.

// The model of the micro-cell lines and of the board lines, from the values of the documents only
// (BRD-9, BRD-11, R§4.1, R§15). The tests compare the drawn pixels with it.

/// BRD-9: the matrix of the pattern. The row index is the position along the line, the column index
/// the position across the line.
const PATTERN: [[u32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
/// BRD-9: the offsets of the micro-cell lines from the cell origin, and their width.
const MICRO_LINES: [i32; 2] = [49, 98];
const MICRO_WIDTH: i32 = 2;
/// R§15: the cell size, the widths of the board lines and the size of the board. Each line has its own
/// pixels between the cells: the border and the box lines are 7 px, the cell lines 3 px (BRD-11).
const CELL_PX: i32 = 147;
const BOX_LINE_PX: i32 = 7;
const CELL_LINE_PX: i32 = 3;
const BOARD_PX: i32 = 9 * CELL_PX + 4 * BOX_LINE_PX + 6 * CELL_LINE_PX;

/// The width of board line k (0..=9) of the model.
fn model_line_w(k: i32) -> i32 {
    if k % 3 == 0 { BOX_LINE_PX } else { CELL_LINE_PX }
}

/// The first pixel of board line k (0..=9) from the top left of the board, in the model.
fn model_line_off(k: i32) -> i32 {
    k * CELL_PX + (0..k).map(model_line_w).sum::<i32>()
}

/// The first pixel of the cells of column (or row) i, in the model.
fn model_cell_off(i: i32) -> i32 {
    model_line_off(i) + model_line_w(i)
}

/// The top left of a cell of the board with its top left at `origin`, in the model.
fn model_cell_origin(origin: (i32, i32), (r, c): Cell) -> (i32, i32) {
    (origin.0 + model_cell_off(c as i32), origin.1 + model_cell_off(r as i32))
}
const WHITE_PX: [u8; 3] = [255, 255, 255];

/// R§10, R§15: the gray of a `micro_line` value (ImageMagick grayN, N percent of white, rounded), or
/// None.
fn line_level(g: LineGray) -> Option<u32> {
    let n = match g {
        LineGray::None => return None,
        LineGray::Gray90 => 90,
        LineGray::Gray80 => 80,
        LineGray::Gray70 => 70,
        LineGray::Gray60 => 60,
        LineGray::Gray55 => 55,
        LineGray::Gray50 => 50,
        LineGray::Gray45 => 45,
        LineGray::Gray40 => 40,
    };
    Some((n * 255 + 50) / 100)
}

/// BRD-9: true if the pattern of the gray `level` has a gray15 pixel `along` px from the first pixel of
/// the line and `across` px from its offset pixel.
fn dark(level: u32, along: i32, across: i32) -> bool {
    PATTERN[along.rem_euclid(4) as usize][across.rem_euclid(4) as usize] * 16 + 8 <= 255 - level
}

/// BRD-9, BRD-10: the pixel (dx, dy) from the origin of an empty cell with no mark, no x, no "?" and no
/// ink, without the board lines: gray15 on a pixel of the pattern of a vertical line
/// (`M[dy mod 4][dx - o]`) or of a horizontal line (`M[dx mod 4][dy - o]`), the union at a crossing,
/// else white.
fn grid_pixel(g: LineGray, dx: i32, dy: i32) -> [u8; 3] {
    let Some(level) = line_level(g) else { return WHITE_PX };
    let vertical = MICRO_LINES.iter().any(|&o| (o..o + MICRO_WIDTH).contains(&dx) && dark(level, dy, dx - o));
    let horizontal = MICRO_LINES.iter().any(|&o| (o..o + MICRO_WIDTH).contains(&dy) && dark(level, dx, dy - o));
    if vertical || horizontal { gray(15) } else { WHITE_PX }
}

/// BRD-11, R§15: true if the screen pixel (x, y) is on a board line of the board with its top left at
/// `origin`. Each line has its own pixels between the cells, over the full board.
fn on_board_line(origin: (i32, i32), x: i32, y: i32) -> bool {
    let on = |p: i32| (0..=9).any(|k| (model_line_off(k)..model_line_off(k) + model_line_w(k)).contains(&p));
    let (dx, dy) = (x - origin.0, y - origin.1);
    let inside = |p: i32| (0..BOARD_PX).contains(&p);
    inside(dx) && inside(dy) && (on(dx) || on(dy))
}

/// The cell of the board that contains the screen pixel (x, y), and the position in the cell.
fn cell_at(origin: (i32, i32), x: i32, y: i32) -> Option<(Cell, i32, i32)> {
    let index = |p: i32| (0..9).find(|&i| (model_cell_off(i)..model_cell_off(i) + CELL_PX).contains(&p));
    let (dx, dy) = (x - origin.0, y - origin.1);
    let (c, r) = (index(dx)?, index(dy)?);
    Some(((r as u8, c as u8), dx - model_cell_off(c), dy - model_cell_off(r)))
}

/// BRD-9, BRD-6: the micro-cell lines of an empty cell in runs of 2 x 4 px, at the positions `along`
/// (each run from that position, 4 px along the line) of each of the four lines. Each pixel of a run is
/// the pixel of the pattern of `g` (white with None), and a run has the quantity of gray15 pixels of the
/// documents. The runs are away from the crossings, thus a test can select positions away from marks.
fn assert_grid_at(pm: &Pixmap, cell: Cell, g: LineGray, starts: &[i32], what: &str) {
    let (x, y) = layout::cell_origin(cell);
    for &o in &MICRO_LINES {
        for &p in starts {
            let (mut vertical, mut horizontal) = (0, 0);
            for along in p..p + 4 {
                for across in 0..MICRO_WIDTH {
                    for (dx, dy, count) in [(o + across, along, &mut vertical), (along, o + across, &mut horizontal)] {
                        let (px, py) = (x + dx, y + dy);
                        let got = rgb_at(pm, px, py);
                        assert_eq!(got, grid_pixel(g, dx, dy), "BRD-9: {what}: cell {cell:?}, {g:?}, the pixel ({px}, {py})");
                        *count += (got == gray(15)) as usize;
                    }
                }
            }
            let want = dots_per_run(g);
            assert_eq!((vertical, horizontal), (want, want), "BRD-9: {what}: cell {cell:?}, {g:?}, the gray15 pixels of the 2x4 runs at {o}, {p}");
        }
    }
}

/// BRD-9: the quantity of gray15 pixels in each 2 x 4 px run of a line, with the literal values of the
/// documents.
fn dots_per_run(g: LineGray) -> usize {
    match g {
        LineGray::None => 0,
        LineGray::Gray90 | LineGray::Gray80 => 1,
        LineGray::Gray70 | LineGray::Gray60 | LineGray::Gray55 => 3,
        LineGray::Gray50 => 4,
        LineGray::Gray45 | LineGray::Gray40 => 5,
    }
}

/// The start positions of the runs of `assert_grid_at` that are away from the marks, the x and the
/// board lines.
const GRID_RUNS: [i32; 6] = [8, 40, 54, 90, 104, 135];

#[test]
fn only_empty_cells_show_the_micro_cell_grid() {
    // BRD-6, BRD-9: an empty cell shows the micro-cell grid as the pattern of the default gray (gray90).
    // A filled cell does not. An empty cell with the "?" does not show the grid.
    let fonts = fonts();
    let mut app = reference::app(&fonts);
    app.game = reference::sample_game();
    let question = cells().filter(|&c| !app.game.is_filled(c)).nth(3).unwrap();
    app.ui.question = Some((question, 0));
    let pm = draw_app(&app, &fonts);
    assert_eq!(app.settings.micro_line, LineGray::Gray90, "COL-7: the default");
    for cell in cells() {
        let (x, y) = layout::cell_origin(cell);
        let bg = rgb_at(&pm, x + 20, y + 20);
        if !app.game.is_filled(cell) && cell != question {
            assert_grid_at(&pm, cell, LineGray::Gray90, &GRID_RUNS, "empty cell");
        } else {
            // Points on the two vertical and the two horizontal micro-cell lines, away from digits.
            for k in 1..=2 {
                let o = layout::micro_offset(k);
                for p in [20, 21, 22, 23, 132, 133, 134, 135] {
                    for (px, py) in [(x + o, y + p), (x + o + 1, y + p), (x + p, y + o), (x + p, y + o + 1)] {
                        assert_eq!(rgb_at(&pm, px, py), bg, "BRD-6: filled cell or \"?\" {cell:?}: a grid line at ({px}, {py})");
                    }
                }
            }
        }
    }
}

#[test]
fn the_micro_cell_lines_show_the_pattern_of_the_gray_of_the_setting() {
    // BRD-6, BRD-9, BRD-10, COL-7: each pixel of an empty cell with no marks (not on a board line) is the
    // pattern of the selected gray: gray15 or white. With None, the cell has no lines (all white).
    let fonts = fonts();
    for g in LineGray::ALL {
        let mut app = reference::app(&fonts);
        app.game = reference::sample_game();
        app.settings.micro_line = g;
        let pm = draw_app(&app, &fonts);
        let origin = board_origin(layout::Orientation::Portrait);
        let mut seen = 0;
        for cell in cells().filter(|&c| !app.game.is_filled(c) && app.game.marks_at(c) == 0) {
            seen += 1;
            let (x, y) = layout::cell_origin(cell);
            for dy in 0..CELL_PX {
                for dx in 0..CELL_PX {
                    if !on_board_line(origin, x + dx, y + dy) {
                        assert_eq!(rgb_at(&pm, x + dx, y + dy), grid_pixel(g, dx, dy), "BRD-9, BRD-10: {g:?}, cell {cell:?}, ({dx}, {dy})");
                    }
                }
            }
        }
        assert!(seen > 0, "the fixture has an empty cell with no marks");
    }
}

#[test]
fn starting_digits_are_black_and_entries_are_dark_gray() {
    // BRD-8: the darkest pixel of a starting digit is black. The darkest pixel of an entry is #1E1E1E.
    // The cell colors (also clash and highlight, with a digit and with revealed numbers, HNT-14) do not
    // change the digit color.
    let fonts = fonts();
    let sample = reference::sample_game();
    let mut entries = CellSet::default();
    for c in cells().filter(|&c| sample.is_entry(c)) {
        entries.insert(c);
    }
    assert!(!entries.is_empty(), "the fixture has entries");
    for (starting, highlight) in [(Color::Gray, Highlight::None), (Color::Blue, Highlight::Number(9)), (Color::White, Highlight::Number(2)), (Color::Gray, Highlight::Reveal(entries))] {
        let mut app = reference::app(&fonts);
        app.game = sample.clone();
        app.settings.color_starting = starting;
        app.ui.highlight = highlight;
        let pm = draw_app(&app, &fonts);
        for cell in cells().filter(|&c| app.game.is_filled(c)) {
            let (x, y) = layout::cell_origin(cell);
            let d = darkest(&pm, Rect::new(x + 20, y + 20, x + cell_size() - 20, y + cell_size() - 20));
            let want = if app.game.is_given(cell) { 0 } else { ENTRY_DIGIT };
            assert_eq!(d, want, "cell {cell:?}, given {}", app.game.is_given(cell));
        }
    }
    // An entry that the pen writes.
    let mut d = Driver::new(70);
    let cell = empty_cell(&d.app.game);
    d.write(cell, 6);
    assert!(d.app.game.is_entry(cell));
    let pm = draw_app(&d.app, &fonts);
    let (x, y) = layout::cell_origin(cell);
    assert_eq!(darkest(&pm, Rect::new(x + 20, y + 20, x + cell_size() - 20, y + cell_size() - 20)), ENTRY_DIGIT);

    // The completed color does not change the digit color (BRD-7, BRD-8): the row has the two kinds.
    let (game, row) = game_with_full_row(71, 2);
    let mut app = reference::app(&fonts);
    app.game = game;
    let pm = draw_app(&app, &fonts);
    for cell in group_cells(ROW, row) {
        let (x, y) = layout::cell_origin(cell);
        assert_eq!(rgb_at(&pm, x + 8, y + 8), palette_rgb(Color::Green), "BRD-7: {cell:?}");
        let want = if app.game.is_given(cell) { 0 } else { ENTRY_DIGIT };
        assert_eq!(darkest(&pm, Rect::new(x + 20, y + 20, x + cell_size() - 20, y + cell_size() - 20)), want, "BRD-8: {cell:?}");
    }
}

#[test]
fn each_mark_is_at_its_keypad_position() {
    // MRK-1, MRK-19: a pen tap on micro-cell d adds only mark d. The mark shows only in micro-cell d
    // (1 at the top left, 9 at the bottom right), as the digit d with no anti-aliasing.
    const MARK_POS: [f32; 3] = [24.0, 74.0, 122.0];
    let fonts = fonts();
    let mut d = Driver::new(71);
    // All nine digits: with the switch on, a digit of a peer would have no mark (MRK-7).
    d.app.settings.auto_hide_on = false;
    let cell = empty_cell(&d.app.game);
    let (x, y) = layout::cell_origin(cell);
    let (xf, yf) = (x as f32, y as f32);
    for digit in 1..=9u8 {
        d.tap_micro(cell, digit);
        assert_eq!(d.app.game.marks_at(cell), mark_bit(digit), "the tap on micro-cell {digit}");
        let pm = draw_app(&d.app, &fonts);
        // The same digit, drawn alone at the keypad position.
        let i = (digit - 1) as usize;
        let mut want = Pixmap::new(layout::screen_w(), layout::screen_h()).unwrap();
        let mut c = Canvas::new(&mut want, &fonts);
        c.clear();
        // MRK-19: the mark is a crisp drawing (no anti-aliasing).
        c.text(Weight::Regular, 31.0, xf + MARK_POS[i % 3], yf + MARK_POS[i / 3] + 11.0, Anchor::Middle, &digit.to_string(), gray(15));
        // Each micro-cell without its edges (the board lines and the micro-cell lines).
        for m in 0..9 {
            let (mx, my) = (m % 3, m / 3);
            let r = Rect::new(
                x + layout::micro_offset(mx) + 8,
                y + layout::micro_offset(my) + 8,
                x + layout::micro_offset(mx + 1) - 8,
                y + layout::micro_offset(my + 1) - 8,
            );
            if m == i as i32 {
                assert!(darkest(&pm, r) < 100, "mark {digit} does not show in its micro-cell");
            }
            assert_eq!(first_difference(&pm, &want, r), None, "mark {digit}, micro-cell {}", m + 1);
        }
        d.tap_micro(cell, digit);
        assert_eq!(d.app.game.marks_at(cell), 0);
    }
}

#[test]
fn the_marks_of_a_filled_cell_are_hidden() {
    // MRK-2, BRD-6: a filled cell can have marks, but they do not show. The eraser makes them show.
    let fonts = fonts();
    // All entries of the sample game get marks: the screen does not change.
    let mut app = reference::app(&fonts);
    app.game = reference::sample_game();
    let without = draw_app(&app, &fonts);
    let entries: Vec<Cell> = cells().filter(|&c| app.game.is_entry(c)).collect();
    for cell in entries {
        app.game.marks[cell.0 as usize][cell.1 as usize] = (1..=9u8).fold(0, |m, v| m | mark_bit(v));
    }
    assert!(draw_app(&app, &fonts).data() == without.data(), "the marks of entries show");

    // MRK-6: the pen puts marks in a cell, then writes a number in it. The fixture taps only digits
    // that no peer has: a refused tap adds no mark and shows an x (MRK-7, MRK-10), and the reference
    // picture must contain no x.
    let mut d = Driver::new(72);
    let free = |g: &sudoku::game::Game, c: Cell| (1..=9u8).filter(|&v| g.peer_digits(c) & mark_bit(v) == 0).collect::<Vec<_>>();
    let cell = cells().find(|&c| !d.app.game.is_filled(c) && free(&d.app.game, c).len() >= 2).expect("an empty cell with two free digits");
    let digits = free(&d.app.game, cell);
    for &digit in &digits {
        d.tap_micro(cell, digit);
        assert_eq!(d.app.ui.refused, None, "MRK-10: the digit {digit} is free, thus the tap is not refused");
    }
    let marks = d.app.game.marks_at(cell);
    assert_eq!(marks, digits.iter().fold(0, |m, &v| m | mark_bit(v)), "the cell has all the marks of the fixture");
    let with_marks = draw_app(&d.app, &fonts);
    let value = (1..=9u8).find(|v| marks & mark_bit(*v) == 0).unwrap();
    d.write(cell, value);
    assert_eq!(d.app.game.value_at(cell), value);
    assert_eq!(d.app.game.marks_at(cell), marks, "the cell keeps its marks");
    let filled = draw_app(&d.app, &fonts);
    let (x, y) = layout::cell_origin(cell);
    let mut no_marks = Driver::from(new_app(72));
    no_marks.app.game = d.app.game.clone();
    no_marks.app.game.marks[cell.0 as usize][cell.1 as usize] = 0;
    let filled_no_marks = draw_app(&no_marks.app, &fonts);
    assert!(filled.data() == filled_no_marks.data(), "the marks of a filled cell show");
    // The eraser removes the number. The marks show again at the same pixels as before.
    d.erase(cell);
    assert_eq!(d.app.game.value_at(cell), 0);
    let erased = draw_app(&d.app, &fonts);
    assert_eq!(first_difference(&erased, &with_marks, Rect::new(x, y, x + cell_size(), y + cell_size())), None);
}

// ---- UND-7, UND-8: undo and redo buttons.

#[test]
fn undo_and_redo_are_black_only_when_they_operate() {
    // UND-7: each button is black only if it can operate. A gray button has no effect. NAV-12: undo is
    // in top slot 4 and redo in top slot 5.
    let fonts = fonts();
    let mut d = Driver::new(73);
    d.button(Button::Menu);
    // An empty cell with two free digits a and b (MRK-7: a tap on a digit of a peer adds no mark).
    let (cell, a, b) = cells()
        .filter(|&c| !d.app.game.is_filled(c))
        .find_map(|c| {
            let free: Vec<u8> = (1..=9u8).filter(|&v| peer_numbers(&d.app.game, c) & mark_bit(v) == 0).collect();
            (free.len() >= 2).then(|| (c, free[0], free[1]))
        })
        .expect("an empty cell with two free digits");
    let check = |d: &mut Driver, undo: bool, redo: bool| {
        assert_eq!((d.app.game.can_undo(), d.app.game.can_redo()), (undo, redo));
        let pm = draw_app(&d.app, &fonts);
        for (k, on) in [(4, undo), (5, redo)] {
            let want = if on { 0 } else { gray(70)[0] };
            assert_eq!(darkest(&pm, slot(k * layout::tb_slot())), want, "button {k}, undo {undo}, redo {redo}");
        }
        for (b, on) in [(Button::Undo, undo), (Button::Redo, redo)] {
            if !on {
                let g = board(&d.app.game);
                d.button(b);
                assert_eq!(board(&d.app.game), g, "the gray button {b:?} changed the game");
            }
        }
    };
    check(&mut d, false, false);
    d.tap_micro(cell, a);
    check(&mut d, true, false);
    d.tap_micro(cell, b);
    d.button(Button::Undo);
    check(&mut d, true, true);
    d.button(Button::Undo);
    check(&mut d, false, true);
    d.button(Button::Redo);
    d.button(Button::Redo);
    check(&mut d, true, false);
}

#[test]
fn undo_and_redo_are_gray_on_a_complete_game() {
    // UND-8, NAV-12: when the game is complete, the two buttons (top slots 4 and 5) are gray and have
    // no effect, also when the stacks are not empty.
    let fonts = fonts();
    let mut d = Driver::new(74);
    solve(&mut d);
    assert!(d.app.game.completed && !d.app.game.undo.is_empty());
    // The redo stack is not empty also: the eraser on the last entry. The app cannot make this state,
    // but the rule must hold.
    let entry = cells().filter(|&c| d.app.game.is_entry(c)).last().unwrap();
    let digit = d.app.game.value_at(entry);
    d.app.game.redo.push(sudoku::game::Change::Erase { cell: entry, digit });
    d.button(Button::Menu);
    assert!(d.app.ui.menu.is_open());
    let pm = draw_app(&d.app, &fonts);
    for k in [4, 5] {
        assert_eq!(darkest(&pm, slot(k * layout::tb_slot())), gray(70)[0], "button {k} is not gray");
    }
    let g = d.app.game.clone();
    d.button(Button::Undo);
    d.button(Button::Redo);
    assert_eq!(d.app.game, g, "a gray button changed the complete game");
}

// ---- CMP-4: the result card and the meter.

#[test]
fn the_result_card_replaces_the_meter() {
    // CMP-4, DIF-6, CLK-4: a complete game shows the result card (x 148–1471, y 1790–2110, CMP-7) in
    // place of the meter: the part of the meter above the card is white, and the old text "Completed
    // in m:ss" is not at the position of the meter. A game that is not complete shows the meter and
    // no card. The player cannot change the meter. tests/inv_card.rs examines the contents of the card.
    let fonts = fonts();
    let area = Rect::new(layout::board_x(), layout::meter_y() - 30, layout::board_x() + layout::board_size(), layout::meter_y() + 30);
    // Below the outer line of the board and above the frame of the card.
    let above_card = Rect::new(layout::board_x(), layout::board_y() + layout::board_size() + 12, layout::board_x() + layout::board_size(), 1789);
    let (cx, ty) = ((layout::board_x() + layout::board_size() / 2) as f32, (layout::meter_y() + 9) as f32);
    for (seconds, text) in [(7, "0:07"), (23 * 60 + 41, "23:41"), (3600, "1:00:00")] {
        let mut app = reference::app(&fonts);
        app.game = reference::completed_game();
        app.game.elapsed_ms = seconds * 1000 + 999;
        let pm = draw_app(&app, &fonts);
        let old = text_only(&fonts, Units::Screen, Weight::Medium, 25.0, cx, ty, Anchor::Middle, &format!("Completed in {text}"));
        assert!(first_difference(&pm, &old, area).is_some(), "CMP-4: {seconds} s: the old text \"Completed in {text}\" shows");
        assert_eq!(darkest(&pm, above_card), 255, "CMP-4: {seconds} s: the meter shows on a complete game");
        assert_eq!(rgb_at(&pm, 125, 1950), [0, 0, 0], "CMP-4, CMP-7: {seconds} s: no result card");
    }

    // Not complete: the meter shows, and no card.
    let mut d = Driver::new(75);
    let pm = draw_app(&d.app, &fonts);
    assert_eq!(rgb_at(&pm, 148, 1950), [255, 255, 255], "CMP-4: a card on a game that is not complete");
    let (we, wh) = (fonts.get(Weight::Medium).width(25.0, "Easy"), fonts.get(Weight::Medium).width(25.0, "Hard"));
    let stops = layout::slider_stops(layout::meter_xl(), layout::meter_xr(), we, wh);
    let knob = stops[d.app.game.mode as usize];
    assert!(rgb_at(&pm, knob.round() as i32, layout::meter_y() - 8)[0] < 100, "no knob at the mode");
    // Pen and finger taps on the meter do not change it.
    let mode = d.app.game.mode;
    for &x in &stops {
        d.finger_tap(x, layout::meter_y() as f32);
        d.pen_tap(x, layout::meter_y() as f32);
    }
    assert_eq!(d.app.game.mode, mode);
    let after = draw_app(&d.app, &fonts);
    assert_eq!(first_difference(&pm, &after, area), None, "the meter changed");
}

// ---- NAV-7, NAV-8: the toolbar.

/// The dark pixels in the inner part of the menu button: the dot. Returns its center relative to the
/// center of the ring.
fn menu_dot(pm: &Pixmap) -> (f32, f32) {
    let r = slot(0);
    let dark: Vec<(i32, i32)> =
        (r.y0..r.y1).flat_map(|y| (r.x0..r.x1).map(move |x| (x, y))).filter(|&(x, y)| rgb_at(pm, x, y)[0] < 128).collect();
    assert!(!dark.is_empty(), "no menu button");
    let (x0, x1) = (dark.iter().map(|p| p.0).min().unwrap(), dark.iter().map(|p| p.0).max().unwrap());
    let (y0, y1) = (dark.iter().map(|p| p.1).min().unwrap(), dark.iter().map(|p| p.1).max().unwrap());
    let (cx, cy, radius) = ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0, (x1 - x0) as f32 / 2.0);
    let dot: Vec<(f32, f32)> = dark
        .iter()
        .map(|&(x, y)| (x as f32 - cx, y as f32 - cy))
        .filter(|&(dx, dy)| (dx * dx + dy * dy).sqrt() < radius * 0.6)
        .collect();
    assert!(!dot.is_empty(), "no dot in the menu button");
    let n = dot.len() as f32;
    (dot.iter().map(|p| p.0).sum::<f32>() / n, dot.iter().map(|p| p.1).sum::<f32>() / n)
}

#[test]
fn the_dot_of_the_menu_button_shows_the_menu_state() {
    // NAV-7: the dot is at the bottom left when the menu is closed, and at the top left when it is open.
    let fonts = fonts();
    let mut d = Driver::new(76);
    for open in [false, true, false, true] {
        assert_eq!(d.app.ui.menu.is_open(), open);
        let (dx, dy) = menu_dot(&draw_app(&d.app, &fonts));
        assert!(dx < -2.0, "open {open}: the dot is not at the left ({dx})");
        if open {
            assert!(dy < -2.0, "the menu is open, but the dot is not at the top ({dy})");
        } else {
            assert!(dy > 2.0, "the menu is closed, but the dot is not at the bottom ({dy})");
        }
        d.button(Button::Menu);
    }
    // A panel does not change the dot.
    d.button(Button::Menu);
    d.button(Button::Colors);
    assert!(menu_dot(&draw_app(&d.app, &fonts)).1 < -2.0);
}

#[test]
fn only_the_button_of_the_open_panel_is_white_on_black() {
    // NAV-8: the button of the open panel is white on black. The other buttons are black on white.
    // NAV-12, HNT-1: the slots of the top group are Hint 1, Cell colors 2, Settings 3, Undo 4, Redo 5
    // and Checkpoints 6.
    let fonts = fonts();
    let slots = [
        (Some(Panel::Hint), layout::tb_slot()),
        (Some(Panel::Colors), 2 * layout::tb_slot()),
        (Some(Panel::Settings), 3 * layout::tb_slot()),
        (None, 4 * layout::tb_slot()),
        (None, 5 * layout::tb_slot()),
        (Some(Panel::Checkpoints), 6 * layout::tb_slot()),
        (None, layout::tb_bottom_y() - 2 * layout::tb_slot()),
        (None, layout::tb_bottom_y() - layout::tb_slot()),
        (Some(Panel::NewGame), layout::tb_bottom_y()),
    ];
    let mut d = Driver::new(77);
    d.button(Button::Menu);
    for (button, panel) in [(None, None), (Some(Button::Hint), Some(Panel::Hint)), (Some(Button::Colors), Some(Panel::Colors)), (Some(Button::Settings), Some(Panel::Settings)), (Some(Button::Checkpoints), Some(Panel::Checkpoints)), (Some(Button::NewGame), Some(Panel::NewGame)), (Some(Button::NewGame), None)] {
        if let Some(b) = button {
            d.button(b);
        }
        assert_eq!(d.app.ui.menu.panel(), panel);
        let pm = draw_app(&d.app, &fonts);
        for &(p, y) in &slots {
            let s = slot(y);
            let corner = rgb_at(&pm, s.x0 + 4, s.y0 + 4);
            let active = p.is_some() && p == panel;
            if active {
                assert_eq!(corner, [0, 0, 0], "panel {panel:?}: its button at y {y} is not black");
                let light = (s.y0..s.y1).flat_map(|y| (s.x0..s.x1).map(move |x| (x, y))).any(|(x, y)| rgb_at(&pm, x, y)[0] > 200);
                assert!(light, "panel {panel:?}: no white icon at y {y}");
            } else {
                assert_eq!(corner, [255, 255, 255], "panel {panel:?}: the button at y {y} is not white");
                // The icon is black, or gray70 for undo and redo when they cannot operate (UND-7).
                assert!(darkest(&pm, s) <= gray(70)[0], "panel {panel:?}: no icon at y {y}");
            }
        }
    }
}

// ---- NAV-15: the handedness.

/// The screen of an app for a player of one handedness.
fn draw_handed(app: &App, fonts: &Fonts, right_handed: bool) -> Pixmap {
    layout::set_right_handed(right_handed);
    let pm = draw_app(app, fonts);
    layout::set_right_handed(false);
    pm
}

#[test]
fn a_right_handed_player_has_the_toolbar_at_the_left() {
    // NAV-15: for a right-handed player the toolbar and its panels are at the left edge, with the same
    // icons, and the menu button and the close button are mirror images. NAV-18: the Checkpoints panel
    // has the same contents in all layouts, here with two rows. HNT-11: the Hint panel also.
    let fonts = fonts();
    let mut d = Driver::new(79);
    assert!(d.app.game.save_checkpoint());
    let marked = empty_cell(&d.app.game);
    assert!(d.app.game.toggle_mark_with(marked, 1, false).changed());
    assert!(d.app.game.save_checkpoint());
    for o in [layout::Orientation::Portrait, layout::Orientation::Landscape] {
        layout::set_orientation(o);
        let w = layout::screen_w() as i32;
        let shift = w - layout::tb_slot();
        for (button, panel) in [(Some(Button::Menu), None), (Some(Button::Hint), Some(Panel::Hint)), (Some(Button::Colors), Some(Panel::Colors)), (Some(Button::Settings), Some(Panel::Settings)), (Some(Button::Checkpoints), Some(Panel::Checkpoints)), (Some(Button::NewGame), Some(Panel::NewGame))] {
            if let Some(b) = button {
                d.button(b);
            }
            assert_eq!(d.app.ui.menu.panel(), panel);
            let (left, right) = (draw_handed(&d.app, &fonts, false), draw_handed(&d.app, &fonts, true));
            let mirror = |x0: i32, y0: i32, x1: i32, y1: i32| (y0..y1).flat_map(move |y| (x0..x1).map(move |x| (x, y)));
            // The menu button and the close button: mirror images. The icons are crisp drawings
            // (NAV-20): where the edge of a circle goes exactly through the centers of the pixels
            // (the 4 axis points of each ring), the rasterizer fills one side and not the other,
            // thus a few edge pixels differ. Such a pixel has a neighbor with the other value in the
            // same picture. At most 16 pixels differ, and all other pixels are equal.
            let mut edge_differences = 0;
            for (x, y) in mirror(0, 0, w, layout::tb_slot()).filter(|&(x, _)| x < layout::tb_slot() || x >= shift) {
                let (a, b) = (rgb_at(&right, x, y)[0], rgb_at(&left, w - 1 - x, y)[0]);
                if a == b {
                    continue;
                }
                let at_edge = [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|&(dx, dy)| {
                    let (nx, ny) = (x + dx, y + dy);
                    nx >= 0 && ny >= 0 && nx < w && ny < layout::tb_slot() && rgb_at(&right, nx, ny)[0] != a
                });
                assert!(at_edge, "{o:?} {panel:?}: top row at ({x}, {y}): {a} and {b}");
                edge_differences += 1;
            }
            assert!(edge_differences <= 16, "{o:?} {panel:?}: {edge_differences} edge pixels differ in the top row");
            // The other toolbar slots: the same icons at the other edge.
            for (x, y) in mirror(0, layout::tb_slot(), layout::tb_slot(), layout::screen_h() as i32) {
                assert_eq!(rgb_at(&right, x, y), rgb_at(&left, x + shift, y), "{o:?} {panel:?}: toolbar at ({x}, {y})");
            }
            // The panel touches the toolbar and has the same contents.
            let p = match panel {
                Some(Panel::Hint) => Some(layout::hint_panel(d.app.game.hint_state())),
                Some(Panel::Colors) => Some(layout::colors_panel()),
                Some(Panel::Settings) => Some(layout::settings_panel(false)),
                Some(Panel::NewGame) => Some(layout::ng_panel()),
                Some(Panel::Checkpoints) => Some(layout::ckp_panel(d.app.game.checkpoints.len())),
                None => None,
            };
            if let Some(p) = p {
                let pw = p.x1 - p.x0;
                // The text of the Checkpoints panel starts at a different x: the rounding of the glyph
                // positions (f32) can change the edge pixels of a glyph by a small amount. NAV-18.
                let limit = if panel == Some(Panel::Checkpoints) { 8 } else { 0 };
                for (x, y) in mirror(layout::tb_slot(), p.y0, layout::tb_slot() + pw, p.y1.min(layout::screen_h() as i32)) {
                    let (a, b) = (rgb_at(&right, x, y), rgb_at(&left, x - layout::tb_slot() + p.x0, y));
                    let close = a.iter().zip(b.iter()).all(|(p, q)| p.abs_diff(*q) <= limit);
                    assert!(close, "{o:?} {panel:?}: panel at ({x}, {y}): {a:?} and {b:?}");
                }
            }
        }
        // The first tap only closes the panel (NAV-12).
        d.button(Button::Menu);
        d.button(Button::Menu);
        assert!(!d.app.ui.menu.is_open());
    }
    layout::set_orientation(layout::Orientation::Portrait);
}

// ---- COL-5: the colors that another section uses.

#[test]
fn a_color_of_a_different_section_is_not_available() {
    // COL-5: a color that a different section uses shows as not available (a gray slash) and a tap on it
    // has no effect. White is always available. All four color sections can be White.
    let fonts = fonts();
    let mut d = Driver::new(78);
    d.button(Button::Menu);
    d.button(Button::Colors);
    let taken = |d: &Driver, s: Section, color: Color| {
        color != Color::White && Section::ALL.iter().any(|&o| o != s && d.app.settings.color(o) == color)
    };
    let slash = gray(50);
    // A tap on each color of each section, from the default settings.
    for section in Section::ALL {
        for color in Color::ALL {
            let pm = draw_app(&d.app, &fonts);
            for s2 in Section::ALL {
                for c2 in Color::ALL {
                    let cell = layout::color_cell(s2, c2);
                    let center = rgb_at(&pm, cell.x0 + 56, cell.y0 + 30);
                    assert_eq!(center == slash, taken(&d, s2, c2), "section {s2:?}, color {c2:?}: the slash");
                }
            }
            let before = d.app.settings.clone();
            let is_taken = taken(&d, section, color);
            let (x, y) = color_point(section, color);
            d.finger_tap(x, y);
            assert_eq!(d.app.ui.menu.panel(), Some(Panel::Colors));
            if is_taken {
                assert_eq!(d.app.settings, before, "a tap on {color:?} (not available) in section {section:?}");
            } else {
                assert_eq!(d.app.settings.color(section), color, "a tap on {color:?} in section {section:?}");
            }
            let c = [d.app.settings.color_starting, d.app.settings.color_clash, d.app.settings.color_highlight, d.app.settings.color_completed];
            assert!((0..4).all(|a| (a + 1..4).all(|b| c[a] != c[b] || c[a] == Color::White)), "{c:?}");
        }
    }
    // All four White: no color is unavailable.
    for s in Section::ALL {
        let (x, y) = color_point(s, Color::White);
        d.finger_tap(x, y);
    }
    let s = &d.app.settings;
    assert_eq!((s.color_starting, s.color_clash, s.color_highlight, s.color_completed), (Color::White, Color::White, Color::White, Color::White));
    let pm = draw_app(&d.app, &fonts);
    for s in Section::ALL {
        for c in Color::ALL {
            let cell = layout::color_cell(s, c);
            assert_ne!(rgb_at(&pm, cell.x0 + 56, cell.y0 + 30), slash, "section {s:?}, color {c:?}");
        }
    }
}

// ---- ANA-3, ANA-4, HNT-12: the summary.

/// The values of one mode in the summary: the quantity, the average of the hints and the average time.
type ModeRow = (String, String, String);

/// Examines the summary of `results` against the expected text: the total, the total average, and the
/// quantity, the average of the hints (right edge at `summary_hints_x`, ANA-4) and the average time of
/// each mode.
fn check_summary(fonts: &Fonts, pm: &Pixmap, total: &str, average: &str, modes: &[ModeRow; MODES as usize]) {
    let bw = layout::summary_box_w();
    for (x0, value) in [(72.0, total), (100.0 + bw, average)] {
        let want = text_only(fonts, Units::Page, Weight::Medium, 84.0, x0 + 30.0, 405.0, Anchor::Start, value);
        let area = layout::page_rect(x0 + 10.0, 320.0, x0 + bw - 10.0, 432.0);
        assert_eq!(first_difference(pm, &want, area), None, "the box at {x0} does not show only \"{value}\"");
    }
    let (count_x, hints_x, right) = (layout::summary_count_x(), layout::summary_hints_x(), layout::page_right());
    let mut y = layout::device().summary.table.top;
    for (mode, (count, hints, avg)) in modes.iter().enumerate() {
        let row = layout::summary_row();
        let base = y + (row / 2.0).floor() + 12.0;
        let want = text_only(fonts, Units::Page, Weight::Regular, 34.0, count_x, base, Anchor::End, count);
        let area = layout::page_rect(600.0, y + 5.0, count_x + 10.0, y + row - 5.0);
        assert_eq!(first_difference(pm, &want, area), None, "mode {mode}: the quantity is not \"{count}\"");
        let want = text_only(fonts, Units::Page, Weight::Regular, 34.0, hints_x, base, Anchor::End, hints);
        let area = layout::page_rect(count_x + 50.0, y + 5.0, hints_x + 10.0, y + row - 5.0);
        assert_eq!(first_difference(pm, &want, area), None, "mode {mode}: the average of the hints is not \"{hints}\"");
        let want = text_only(fonts, Units::Page, Weight::Regular, 34.0, right, base, Anchor::End, avg);
        let area = layout::page_rect(hints_x + 50.0, y + 5.0, right + 10.0, y + row - 5.0);
        assert_eq!(first_difference(pm, &want, area), None, "mode {mode}: the average is not \"{avg}\"");
        y += row;
    }
}

#[test]
fn the_summary_without_results_shows_zero_and_a_dash() {
    // ANA-3, ANA-4, HNT-12: with no results, "Puzzles completed" is 0, and each average (also the
    // average of the hints) is "–".
    let fonts = fonts();
    let mut d = Driver::new(79);
    d.button(Button::Menu);
    d.button(Button::Statistics);
    assert_eq!(d.app.screen, Screen::Statistics);
    assert!(d.app.results.is_empty());
    let pm = draw_app(&d.app, &fonts);
    let none = || ("0".to_string(), "–".to_string(), "–".to_string());
    check_summary(&fonts, &pm, "0", "–", &std::array::from_fn(|_| none()));
}

#[test]
fn the_summary_shows_the_quantity_and_the_average_of_each_mode() {
    // ANA-3, ANA-4, HNT-12: the total is |results|; each mode shows its quantity, the average of its
    // hints and the average of its seconds, or "–" if it has no results. The quantities of the modes
    // add up to the total. A game with hints counts in the average time as each other game.
    let fonts = fonts();
    let row = |id: i64, mode: u8, seconds: u64, hints: u64| ResultRow { id, finished_at: 1_790_000_000 + id, mode, givens: 30, seconds, seed: 0, symmetric: id % 2 == 0, hints };
    let mut app = reference::app(&fonts);
    app.screen = Screen::Statistics;
    // Mode 1: 100 s and 300 s (average 3:20), 1 and 0 hints (0.5). Mode 3: 4000 s (1:06:40), 3 hints.
    // Mode 6: 300 s, 0 hints.
    app.results = vec![row(1, 1, 100, 1), row(2, 3, 4000, 3), row(3, 1, 300, 0), row(4, 6, 300, 0)];
    let counts: usize = (0..MODES).map(|m| app.results.iter().filter(|r| r.mode == m).count()).sum();
    assert_eq!(counts, app.results.len());
    let pm = draw_app(&app, &fonts);
    let s = |a: &str, h: &str, b: &str| (a.to_string(), h.to_string(), b.to_string());
    // The total average is (100 + 300 + 4000 + 300) / 4 = 1175 s, thus 19:35.
    let none = || s("0", "–", "–");
    check_summary(&fonts, &pm, "4", "19:35", &[none(), s("2", "0.5", "3:20"), none(), s("1", "3", "1:06:40"), none(), none(), s("1", "0", "5:00")]);
}

#[test]
fn the_average_of_the_hints_has_at_most_two_decimals_with_no_end_zeros() {
    // HNT-12, ANA-4: the average of the hints of a mode, rounded to 2 decimal places with ties to
    // even, with no zeros at the end and no decimal point for a whole number. Mode 0: 1 hint in 8
    // games (0.125, thus "0.12"). Mode 1: 3 hints in 8 games (0.375, thus "0.38"). Mode 2: 2 hints in
    // 3 games ("0.67"). Mode 3: 2 hints in 2 games ("1"). Mode 4: 5 hints in 2 games ("2.5", not
    // "2.50"). Mode 5: 0 hints ("0"). Mode 6: one game with a very large count (no upper limit, HNT-6).
    let fonts = fonts();
    let mut rows = Vec::new();
    let mut add = |mode: u8, hints: &[u64]| {
        for &h in hints {
            let id = rows.len() as i64 + 1;
            rows.push(ResultRow { id, finished_at: 1_790_000_000 + id, mode, givens: 30, seconds: 600, seed: 0, symmetric: false, hints: h });
        }
    };
    add(0, &[1, 0, 0, 0, 0, 0, 0, 0]);
    add(1, &[1, 1, 1, 0, 0, 0, 0, 0]);
    add(2, &[0, 1, 1]);
    add(3, &[2, 0]);
    add(4, &[4, 1]);
    add(5, &[0]);
    add(6, &[1_000_000]);
    let mut app = reference::app(&fonts);
    app.screen = Screen::Statistics;
    app.results = rows;
    let pm = draw_app(&app, &fonts);
    let s = |a: &str, h: &str| (a.to_string(), h.to_string(), "10:00".to_string());
    let modes = [s("8", "0.12"), s("8", "0.38"), s("3", "0.67"), s("2", "1"), s("2", "2.5"), s("1", "0"), s("1", "1000000")];
    check_summary(&fonts, &pm, "25", "10:00", &modes);
}

#[test]
fn the_summary_puts_the_results_of_all_generator_versions_of_a_mode_in_one_group() {
    // ANA-4, ANA-3, ANA-1 (owner decision 2026-11-17): the results file has rows of the generator
    // versions 1, 2 and 3 at mode 2 and one row of version 2 at mode 6. Mode 2 shows 3 results and the
    // average of the three: (100 + 200 + 600) / 3 = 300 s, thus 5:00. The total is 4, and the total
    // average is (100 + 200 + 600 + 900) / 4 = 450 s, thus 7:30.
    let fonts = fonts();
    let mut db = sudoku::store::ResultsDb::in_memory();
    for (k, (mode, generator, seconds)) in [(2u8, 1u8, 100u64), (2, 2, 200), (2, 3, 600), (6, 2, 900)].into_iter().enumerate() {
        let new = sudoku::store::NewResult { finished_at: 1_790_000_000 + k as i64, mode, givens: 30, seconds, seed: k as u64, generator, symmetric: k == 2, hints: 0 };
        db.insert(&new).unwrap();
    }
    let mut app = App::new(None, None, db, Box::new(TestEnv { time: START_TIME, seed: 81 }), App::placeholder_ng_stops());
    app.ui.menu = Menu::Closed;
    app.screen = Screen::Statistics;
    assert_eq!(app.results.len(), 4, "ANA-1: the app uses the rows of all versions");
    let pm = draw_app(&app, &fonts);
    let s = |a: &str, b: &str| (a.to_string(), "0".to_string(), b.to_string());
    let none = || (String::from("0"), String::from("–"), String::from("–"));
    check_summary(&fonts, &pm, "4", "7:30", &[none(), none(), s("3", "5:00"), none(), none(), none(), s("1", "15:00")]);
}

// ---- INP-10: no ink stays on the board.

/// An app that never got ink, with the same game and the same screen state as `d`.
fn without_ink(d: &Driver) -> App {
    let mut a = new_app(1);
    a.game = d.app.game.clone();
    a.settings = d.app.settings.clone();
    a.ui.menu = d.app.ui.menu;
    a.ui.highlight = d.app.ui.highlight;
    a.ui.question = d.app.ui.question;
    a.ui.refused = d.app.ui.refused;
    a.ui.slider = d.app.ui.slider;
    a
}

fn assert_no_ink(d: &Driver, fonts: &Fonts, what: &str) {
    assert!(d.app.ui.pending_ink.is_none() && d.app.live_stroke.is_none(), "{what}: ink in the state");
    assert!(draw_app(&d.app, fonts).data() == draw_app(&without_ink(d), fonts).data(), "{what}: ink on the screen");
}

#[test]
fn no_ink_stays_on_the_board() {
    // INP-10 (the screen): after the app reads the ink, removes it or shows the "?", the screen is the
    // same as the screen of an app that never got ink.
    let fonts = fonts();
    let mut d = Driver::new(80);
    let cell = empty_cell(&d.app.game);

    // While the ink waits, it shows.
    d.write_strokes(&digit_ink(cell, 7));
    assert!(d.app.ui.pending_ink.is_some());
    assert!(draw_app(&d.app, &fonts).data() != draw_app(&without_ink(&d), &fonts).data(), "the waiting ink does not show");
    // The app reads a number.
    d.wait(d.app.pause_ms + 50);
    assert_eq!(d.app.game.value_at(cell), 7);
    assert_no_ink(&d, &fonts, "a number");

    // Writing on a number: the app removes the ink.
    d.write(cell, 3);
    assert_eq!(d.app.game.value_at(cell), 7);
    assert_no_ink(&d, &fonts, "writing on a number");

    // Writing that the app cannot read: the "?" shows, without the ink.
    let other = empty_cell(&d.app.game);
    d.write_strokes(&scribble_ink(other));
    d.wait(d.app.pause_ms + 50);
    assert_eq!(d.app.ui.question.map(|q| q.0), Some(other));
    assert_no_ink(&d, &fonts, "the \"?\"");
    // After the "?".
    d.wait(1100);
    assert!(d.app.ui.question.is_none());
    assert_no_ink(&d, &fonts, "after the \"?\"");

    // The menu is open: the same rules.
    d.button(Button::Menu);
    let third = empty_cell(&d.app.game);
    d.write(third, 2);
    assert_eq!(d.app.game.value_at(third), 2);
    assert_no_ink(&d, &fonts, "a number with the open menu");

    // INP-10, MRK-10: the x of a refused tap is not ink. The tap leaves no ink next to the x.
    let (cell, digit) = refused_spot(&d.app.game, |_, _| true);
    d.tap_micro(cell, digit);
    assert_eq!(d.app.ui.refused.map(|x| (x.0, x.1)), Some((cell, digit)));
    assert_no_ink(&d, &fonts, "the x");
}

// ---- PER-2, NAV-6: the first frame.

#[test]
fn the_first_frame_shows_the_open_toolbar_and_the_close_button() {
    // PER-2, NAV-1, NAV-6, NAV-15: the app opens with the menu open. The first frame of `App::new`
    // shows the close button and the open toolbar, for the left-handed and the right-handed layout.
    // With the menu closed, these pixels are white.
    let fonts = fonts();
    let app = App::new(None, None, sudoku::store::ResultsDb::in_memory(), Box::new(TestEnv { time: START_TIME, seed: 80 }), sudoku::render::ng_stops(&fonts));
    assert_eq!(app.ui.menu, sudoku::app::Menu::Open(None), "PER-2");
    let mut closed = App::new(None, None, sudoku::store::ResultsDb::in_memory(), Box::new(TestEnv { time: START_TIME, seed: 80 }), sudoku::render::ng_stops(&fonts));
    closed.ui.menu = sudoku::app::Menu::Closed;
    for right_handed in [false, true] {
        let (first, without_menu) = (draw_handed(&app, &fonts, right_handed), draw_handed(&closed, &fonts, right_handed));
        layout::set_right_handed(right_handed);
        // The center of the close button is the crossing of the two lines of the X.
        let (cx, cy) = (layout::close_cx() as i32, layout::close_cy() as i32);
        // The gear (top slot 2) is a toolbar button that shows only in the open menu.
        let gear = Rect::new(layout::tb_x(), 2 * layout::tb_slot(), layout::tb_x() + layout::tb_slot(), 3 * layout::tb_slot());
        layout::set_right_handed(false);
        assert!(rgb_at(&first, cx, cy)[0] < 100, "NAV-6: the close button is not drawn (right-handed: {right_handed})");
        assert_eq!(rgb_at(&without_menu, cx, cy), [255, 255, 255], "NAV-6: the close button shows with the menu closed (right-handed: {right_handed})");
        assert!(darkest(&first, gear) < 100, "PER-2: the open toolbar is not drawn (right-handed: {right_handed})");
        assert_eq!(darkest(&without_menu, gear), 255, "the toolbar shows with the menu closed (right-handed: {right_handed})");
    }
}

// ---- MRK-13, MRK-14, MRK-16, BRD-6: the pixels of the x of a refused tap.

/// The offset of the anchor points of the pencil marks from the cell origin, on each axis (§15).
const X_ANCHOR: [i32; 3] = [24, 74, 122];
/// The half length of each line of the x on the two axes, and its line width (§15).
const X_HALF: f32 = 10.0;
const X_WIDTH: f32 = 3.0;
/// The half of the diagonal of a pixel. A pixel center nearer than this to the edge of a line can be
/// only a part of the line.
const PIXEL_HALF_DIAGONAL: f32 = 0.7072;

/// The four layouts of the game screen (the orientation and the hand of the player).
const LAYOUTS: [(layout::Orientation, bool); 4] = [
    (layout::Orientation::Portrait, false),
    (layout::Orientation::Portrait, true),
    (layout::Orientation::Landscape, false),
    (layout::Orientation::Landscape, true),
];

/// Sets a layout of this thread. When the value goes out of scope, it sets the default layout again.
struct InLayout;

impl InLayout {
    fn set(o: layout::Orientation, right_handed: bool) -> InLayout {
        layout::set_orientation(o);
        layout::set_right_handed(right_handed);
        InLayout
    }
}

impl Drop for InLayout {
    fn drop(&mut self) {
        layout::set_orientation(layout::Orientation::Portrait);
        layout::set_right_handed(false);
    }
}

/// The top left of the board in a layout (§15): the hand of the player does not move the board.
fn board_origin(o: layout::Orientation) -> (i32, i32) {
    match o {
        layout::Orientation::Portrait => (125, 395),
        layout::Orientation::Landscape => (395, 125),
    }
}

/// The numbers in the peers of a cell, from the board only (the same row, column or box).
fn peer_numbers(g: &Game, (r, c): Cell) -> u16 {
    cells()
        .filter(|&(pr, pc)| (pr, pc) != (r, c) && (pr == r || pc == c || (pr / 3 == r / 3 && pc / 3 == c / 3)))
        .map(|p| g.value_at(p))
        .filter(|&v| v != 0)
        .fold(0, |m, v| m | mark_bit(v))
}

/// The first empty cell and digit that make a refused tap (MRK-7), of those that `filter` accepts. The
/// row and the column of the cell are different, thus a swap of row and column shows in the pixels.
fn refused_spot(g: &Game, filter: impl Fn(Cell, u8) -> bool) -> (Cell, u8) {
    cells()
        .filter(|&c| c.0 != c.1 && !g.is_filled(c))
        .flat_map(|c| (1..=9u8).map(move |d| (c, d)))
        .find(|&(c, d)| peer_numbers(g, c) & mark_bit(d) != 0 && filter(c, d))
        .expect("a cell and a digit for a refused tap")
}

/// The center of the x of `digit`, from the values of §15: the keypad position (1 at the top left, 9
/// at the bottom right) from the origin of the cell (column on x, row on y).
fn x_center(origin: (i32, i32), (r, c): Cell, digit: u8) -> (f32, f32) {
    let i = digit as usize - 1;
    let (cell_x, cell_y) = model_cell_origin(origin, (r, c));
    ((cell_x + X_ANCHOR[i % 3]) as f32, (cell_y + X_ANCHOR[i / 3]) as f32)
}

/// The distance from the point to the line from (x0, y0) to (x1, y1), the ends included.
fn to_segment(px: f32, py: f32, (x0, y0): (f32, f32), (x1, y1): (f32, f32)) -> f32 {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let t = (((px - x0) * dx + (py - y0) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (px - x0 - t * dx).hypot(py - y0 - t * dy)
}

/// The distance from the center of the pixel (x, y) to the nearest line of the x. The coordinates of a
/// drawing are at pixel centers, as in the design images (ImageMagick).
fn to_x(x: i32, y: i32, (cx, cy): (f32, f32)) -> f32 {
    let (px, py) = (x as f32, y as f32);
    let h = X_HALF;
    to_segment(px, py, (cx - h, cy - h), (cx + h, cy + h)).min(to_segment(px, py, (cx - h, cy + h), (cx + h, cy - h)))
}

/// All pixels that are different in the two screens. The rows that are the same go fast.
fn differences(a: &Pixmap, b: &Pixmap) -> Vec<(i32, i32)> {
    assert_eq!((a.width(), a.height()), (b.width(), b.height()));
    let row = a.width() as usize * 4;
    let mut out = Vec::new();
    for (y, (ra, rb)) in a.data().chunks_exact(row).zip(b.data().chunks_exact(row)).enumerate() {
        if ra != rb {
            for (x, (pa, pb)) in ra.chunks_exact(4).zip(rb.chunks_exact(4)).enumerate() {
                if pa[..3] != pb[..3] {
                    out.push((x as i32, y as i32));
                }
            }
        }
    }
    out
}

/// MRK-13, MRK-19, NAV-19, §15: `with` is the screen `before` with one x at `center` and no other
/// change. The pixels come from the values of the documents: a full pixel of gray15 on the lines, no
/// change away from the lines. The x has no anti-aliasing, thus a pixel at the edge is gray15 or the
/// pixel of `before`, never an intermediate gray. A round end covers the full pixel at the end of the
/// line, a butt end covers only a part of it.
fn assert_only_x(fonts: &Fonts, before: &Pixmap, with: &Pixmap, center: (f32, f32), what: &str) {
    let (cx, cy) = (center.0 as i32, center.1 as i32);
    let radius = X_WIDTH / 2.0;
    let changed = differences(before, with);
    assert!(!changed.is_empty(), "{what}: the x does not show");
    for &(x, y) in &changed {
        assert_eq!(rgb_at(with, x, y), gray(15), "MRK-13, MRK-19: {what}: the pixel ({x}, {y}) changed to a value that is not gray15");
        assert!(
            to_x(x, y, center) < radius + PIXEL_HALF_DIAGONAL,
            "{what}: the pixel ({x}, {y}) changed, away from the x at ({cx}, {cy})"
        );
    }
    for y in cy - 14..cy + 14 {
        for x in cx - 14..cx + 14 {
            let (p, b) = (rgb_at(with, x, y), rgb_at(before, x, y));
            let d = to_x(x, y, center);
            if d <= radius - PIXEL_HALF_DIAGONAL {
                assert_eq!(p, gray(15), "{what}: the pixel ({x}, {y}) is on a line of the x");
            } else {
                assert!(p == gray(15) || p == b, "MRK-19: {what}: the pixel ({x}, {y}) is {p:?} at the edge of the x, on {b:?}");
            }
        }
    }
    // The extent: 20 px between the line centers, and 1.5 px more at each end, thus 23 x 23 px (§15),
    // with its center at the center of the x.
    let (x0, x1) = (changed.iter().map(|p| p.0).min().unwrap(), changed.iter().map(|p| p.0).max().unwrap());
    let (y0, y1) = (changed.iter().map(|p| p.1).min().unwrap(), changed.iter().map(|p| p.1).max().unwrap());
    assert_eq!((x0 + x1, y0 + y1), (2 * cx, 2 * cy), "{what}: the center of the x");
    assert_eq!((x1 - x0 + 1, y1 - y0 + 1), (23, 23), "{what}: the extent of the x");
    // The same x from the crisp drawing of two lines with round ends.
    let mut want = before.clone();
    let mut c = Canvas::new(&mut want, fonts);
    let h = X_HALF;
    let (fx, fy) = center;
    c.line(fx - h, fy - h, fx + h, fy + h, X_WIDTH, gray(15));
    c.line(fx - h, fy + h, fx + h, fy - h, X_WIDTH, gray(15));
    assert_eq!(differences(&want, with), vec![], "{what}: not two lines with round ends");
}

/// A cell with all its free digits as visible marks, for the digit `digit` of a refused tap. If
/// `hidden`, the cell also has the hidden mark `digit` (MRK-7: owner decision 2026-11-04).
fn cell_with_marks(d: &mut Driver, digit: u8, hidden: bool) -> Cell {
    let (cell, _) = refused_spot(&d.app.game, |_, v| v == digit);
    for v in 1..=9u8 {
        if peer_numbers(&d.app.game, cell) & mark_bit(v) == 0 && d.app.game.marks_at(cell) & mark_bit(v) == 0 {
            d.tap_micro(cell, v);
        }
    }
    if hidden && d.app.game.marks_at(cell) & mark_bit(digit) == 0 {
        d.app.settings.auto_hide_on = false;
        d.tap_micro(cell, digit);
        d.app.settings.auto_hide_on = true;
    }
    d.wait(OVERLAY_MS);
    assert_eq!(d.app.ui.refused, None, "the fixture has no x");
    assert_ne!(d.app.game.visible_marks(cell, true), 0, "the fixture has other visible marks");
    cell
}

/// The grid lines of a cell (BRD-6, BRD-9), in runs away from the marks and from the x: the pattern of
/// the gray `line`, or no line if it is None.
fn assert_grid(pm: &Pixmap, cell: Cell, line: LineGray, what: &str) {
    assert_grid_at(pm, cell, line, &GRID_RUNS, what);
}

/// The seed of the symmetric new game of `the_x_changes_only_its_micro_cell_in_all_layouts`. Its board
/// has a refused tap for each digit (generator version 3).
const SYMMETRIC_X_SEED: u64 = 303;

#[test]
fn the_x_changes_only_its_micro_cell_in_all_layouts() {
    // MRK-13, BRD-6, §15, MRK-1, MRK-7, MRK-10, MRK-14: all 9 digits in all layouts, with the
    // micro-cell lines of the default gray and set to None. The tap makes the x at the lift. All other
    // pixels of the screen stay the same: the other marks and the grid. The x does not show a hidden
    // mark. After the time of the x, the screen is the same as before. The board is a new game that
    // is not symmetric (the board of this test before the symmetry), and a symmetric new game (PUZ-8).
    let fonts = fonts();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        for (seed, symmetric) in [(300u64, false), (SYMMETRIC_X_SEED, true)] {
        let settings = Settings { last_symmetric: symmetric, ..Settings::default() };
        let mut d = Driver::from(App::new(None, Some(settings), sudoku::store::ResultsDb::in_memory(), Box::new(TestEnv { time: START_TIME, seed }), App::placeholder_ng_stops()));
        assert_eq!(d.app.game.symmetric, symmetric, "DIF-5");
        for line in [LineGray::default(), LineGray::None] {
            d.app.settings.micro_line = line;
            let grid = line;
            for digit in 1..=9u8 {
                let what = format!("{o:?}, right-handed {right_handed}, symmetric {symmetric}, {line:?}, digit {digit}");
                let cell = cell_with_marks(&mut d, digit, digit % 2 == 0);
                assert_eq!(layout::cell_origin(cell), model_cell_origin(board_origin(o), cell), "{what}");
                let center = x_center(board_origin(o), cell, digit);
                let before = draw_app(&d.app, &fonts);
                assert_grid(&before, cell, grid, &what);
                let game = d.app.game.clone();

                let (x, y) = micro_center(cell, digit);
                d.send(Input::PenDown { x, y, tool: Tool::Pen });
                assert_eq!(d.app.ui.refused, None, "MRK-10: {what}: an x at the pen down");
                d.app.redraw = false;
                d.send(Input::PenUp { x, y });
                let lift = d.now;
                assert_eq!(d.app.ui.refused, Some((cell, digit, lift)), "MRK-10: {what}");
                assert!(d.app.redraw, "MRK-10: {what}: the x asks for no redraw");
                assert_eq!(board(&d.app.game), board(&game), "MRK-11: {what}");

                let with = draw_app(&d.app, &fonts);
                assert_only_x(&fonts, &before, &with, center, &what);
                assert_grid(&with, cell, grid, &what);

                // MRK-14: the x stays for its full time, then the screen is the same as before.
                assert_eq!(d.app.next_deadline(), Some(lift + OVERLAY_MS), "MRK-14: {what}");
                d.now = lift + OVERLAY_MS - 1;
                d.app.tick(d.now);
                assert!(d.app.ui.refused.is_some(), "MRK-14: {what}: the x went too early");
                assert_eq!(differences(&draw_app(&d.app, &fonts), &with), vec![], "MRK-14: {what}");
                d.app.redraw = false;
                d.now = lift + OVERLAY_MS;
                d.app.tick(d.now);
                assert_eq!(d.app.ui.refused, None, "MRK-14: {what}: the x stays after its time");
                assert!(d.app.redraw, "MRK-14: {what}: the end of the x asks for no redraw");
                assert_eq!(differences(&draw_app(&d.app, &fonts), &before), vec![], "MRK-13: {what}: the pixels after the x");
            }
        }
        }
    }
}

#[test]
fn the_x_is_at_the_keypad_position_of_its_digit() {
    // MRK-13, §15, MRK-1: the position of the x with literal values, for a cell with a different row
    // and column. The column of the cell and of the digit go on the x axis, the row on the y axis. A
    // swap of row and column, or a mirror image for a right-handed player, gives other pixels. The
    // drawing uses only the cell and the digit of the state, thus each digit can show in the cell.
    const OFFSETS: [(i32, i32); 9] = [(24, 24), (74, 24), (122, 24), (24, 74), (74, 74), (122, 74), (24, 122), (74, 122), (122, 122)];
    let fonts = fonts();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let mut app = reference::app(&fonts);
        app.game = reference::sample_game();
        let (r, c) = cells().find(|&c| c.0 != c.1 && !app.game.is_filled(c)).unwrap();
        let plain = draw_app(&app, &fonts);
        let (bx, by) = board_origin(o);
        for (digit, &(ox, oy)) in (1..=9u8).zip(&OFFSETS) {
            app.ui.refused = Some(((r, c), digit, 0));
            let (cx, cy) = model_cell_origin((bx, by), (r, c));
            let want = ((cx + ox) as f32, (cy + oy) as f32);
            assert_only_x(&fonts, &plain, &draw_app(&app, &fonts), want, &format!("{o:?}, right-handed {right_handed}, cell ({r}, {c}), digit {digit}"));
        }
    }
}

#[test]
fn the_x_stays_in_its_micro_cell_in_each_cell_of_the_board() {
    // MRK-13, §15, BRD-6: the limits. In each empty cell (also next to the thick lines and to the edge
    // of the board), the x in each corner micro-cell and at the center changes only its own pixels, and
    // it does not touch the micro-cell lines or the cell lines.
    let fonts = fonts();
    for (o, right_handed) in [LAYOUTS[0], LAYOUTS[3]] {
        let _layout = InLayout::set(o, right_handed);
        let mut app = reference::app(&fonts);
        app.game = reference::sample_game();
        let plain = draw_app(&app, &fonts);
        let empty: Vec<Cell> = cells().filter(|&c| !app.game.is_filled(c)).collect();
        assert!(empty.iter().any(|c| c.0 == 0) && empty.iter().any(|c| c.0 == 8) && empty.iter().any(|c| c.1 == 0) && empty.iter().any(|c| c.1 == 8), "the fixture has cells at the edges of the board");
        for &cell in &empty {
            let (x, y) = layout::cell_origin(cell);
            for digit in [1, 3, 5, 7, 9] {
                app.ui.refused = Some((cell, digit, 0));
                let with = draw_app(&app, &fonts);
                let what = format!("{o:?}, cell {cell:?}, digit {digit}");
                assert_only_x(&fonts, &plain, &with, x_center(board_origin(o), cell, digit), &what);
                let i = digit as i32 - 1;
                let (mx, my) = (i % 3, i / 3);
                let inside = Rect::new(x + layout::micro_offset(mx) + 2, y + layout::micro_offset(my) + 2, x + layout::micro_offset(mx + 1) - 1, y + layout::micro_offset(my + 1) - 1);
                for (px, py) in differences(&plain, &with) {
                    assert!(px >= inside.x0 && px < inside.x1 && py >= inside.y0 && py < inside.y1, "{what}: the pixel ({px}, {py}) is not in the micro-cell");
                }
            }
        }
    }
}

#[test]
fn the_x_and_the_question_mark_show_in_different_cells_with_their_own_times() {
    // MRK-14, MRK-13, QST-1, §3.2, INP-12: a scribble waits in cell A, and the player does a refused tap
    // in cell B. The press reads the ink, thus the "?" shows in A. The lift shows the x in B. The "?"
    // hides the marks of A, and the x does not hide the marks of B. Each has its own time.
    let fonts = fonts();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let mut d = Driver::new(302);
        let digit = 3;
        let b = cell_with_marks(&mut d, digit, false);
        let a = cells().find(|&c| !d.app.game.is_filled(c) && c != b).unwrap();
        let free = (1..=9u8).find(|&v| peer_numbers(&d.app.game, a) & mark_bit(v) == 0 && d.app.game.marks_at(a) & mark_bit(v) == 0);
        if let Some(v) = free {
            d.tap_micro(a, v);
        }
        assert_ne!(d.app.game.visible_marks(a, true), 0, "{what}: the cell of the \"?\" has marks");
        let before = draw_app(&d.app, &fonts);

        d.write_strokes(&scribble_ink(a));
        assert!(d.app.ui.pending_ink.is_some(), "{what}");
        let (x, y) = micro_center(b, digit);
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        let pressed = d.now;
        assert_eq!(d.app.ui.question, Some((a, pressed)), "INP-12: {what}: the press reads the ink");
        assert_eq!(d.app.ui.refused, None, "MRK-10: {what}");
        d.send(Input::PenUp { x, y });
        let lift = d.now;
        assert_eq!(d.app.ui.refused, Some((b, digit, lift)), "MRK-10: {what}");
        assert_eq!(d.app.ui.question, Some((a, pressed)), "MRK-14: {what}: the \"?\" stays");

        // The screen with the "?" only, and with the "?" and the x.
        let with = draw_app(&d.app, &fonts);
        d.app.ui.refused = None;
        let only_question = draw_app(&d.app, &fonts);
        d.app.ui.refused = Some((b, digit, lift));
        assert_only_x(&fonts, &only_question, &with, x_center(board_origin(o), b, digit), &what);
        let (ax, ay) = layout::cell_origin(a);
        for (px, py) in differences(&before, &only_question) {
            assert!(px >= ax && px < ax + cell_size() && py >= ay && py < ay + cell_size(), "QST-1: {what}: the \"?\" changed the pixel ({px}, {py})");
        }
        // BRD-6, BRD-9: the pattern of the grid before the "?", and no grid (white) with the "?", at the
        // ends of the lines, away from the marks and from the "?".
        assert_grid_at(&before, a, LineGray::default(), &[8, 135], &format!("{what}: the grid before the \"?\""));
        assert_grid_at(&only_question, a, LineGray::None, &[8, 135], &format!("QST-1: {what}: the grid of the cell of the \"?\" shows"));

        // The "?" goes first, at its own time. The x stays for its own time.
        assert_eq!(d.app.next_deadline(), Some(pressed + OVERLAY_MS), "MRK-14: {what}");
        d.now = pressed + OVERLAY_MS;
        d.app.tick(d.now);
        assert_eq!(d.app.ui.question, None, "QST-1: {what}");
        assert_eq!(d.app.ui.refused, Some((b, digit, lift)), "MRK-14: {what}: the x has its own time");
        assert_only_x(&fonts, &before, &draw_app(&d.app, &fonts), x_center(board_origin(o), b, digit), &what);
        assert_eq!(d.app.next_deadline(), Some(lift + OVERLAY_MS), "MRK-14: {what}");
        d.now = lift + OVERLAY_MS;
        d.app.tick(d.now);
        assert_eq!(d.app.ui.refused, None, "MRK-14: {what}");
        assert_eq!(differences(&draw_app(&d.app, &fonts), &before), vec![], "MRK-13: {what}: the pixels after the x");
    }
}

#[test]
fn the_x_stays_on_its_cell_and_digit_after_a_turn() {
    // MRK-16, §3.3, MRK-13, MRK-14: a turn does not change the x. It shows at the position of the new
    // layout for the rest of its time. A tap in progress at the turn makes no x (NAV-13).
    let fonts = fonts();
    let stops = sudoku::render::ng_stops(&fonts);
    for ((from, from_right), (to, _)) in [(LAYOUTS[0], LAYOUTS[2]), (LAYOUTS[2], LAYOUTS[0]), (LAYOUTS[1], LAYOUTS[3]), (LAYOUTS[3], LAYOUTS[1])] {
        let what = format!("{from:?} to {to:?}, right-handed {from_right}");
        let _layout = InLayout::set(from, from_right);
        let mut d = Driver::new(303);
        let (cell, digit) = refused_spot(&d.app.game, |_, v| v == 2 || v == 4 || v == 8);
        d.tap_micro(cell, digit);
        let lift = d.now;
        assert_eq!(d.app.ui.refused, Some((cell, digit, lift)), "{what}");
        let game = board(&d.app.game);

        d.now += 400;
        d.app.tick(d.now);
        layout::set_orientation(to);
        d.app.rotate(stops);
        d.app.tick(d.now);
        assert_eq!(d.app.ui.refused, Some((cell, digit, lift)), "MRK-16: {what}");
        assert_eq!(d.app.next_deadline(), Some(lift + OVERLAY_MS), "MRK-16: {what}: the rest of the time");
        let with = draw_app(&d.app, &fonts);
        d.app.ui.refused = None;
        let plain = draw_app(&d.app, &fonts);
        d.app.ui.refused = Some((cell, digit, lift));
        assert_only_x(&fonts, &plain, &with, x_center(board_origin(to), cell, digit), &what);
        d.now = lift + OVERLAY_MS;
        d.app.tick(d.now);
        assert_eq!(d.app.ui.refused, None, "MRK-14: {what}");
        assert_eq!(differences(&draw_app(&d.app, &fonts), &plain), vec![], "MRK-13: {what}");

        // The next turn stops a refused tap at the press: the lift makes no x.
        let (x, y) = micro_center(cell, digit);
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        layout::set_orientation(from);
        d.app.rotate(stops);
        let (x2, y2) = micro_center(cell, digit);
        for (px, py) in [(x2, y2), (x, y)] {
            d.send(Input::PenUp { x: px, y: py });
            assert_eq!(d.app.ui.refused, None, "MRK-16: {what}: a tap in progress at the turn");
        }
        assert_eq!(board(&d.app.game), game, "MRK-16: {what}: the turn changes the game");
    }
}

#[test]
fn the_framebuffer_shows_the_x_and_then_the_old_pixels() {
    // MRK-13, MRK-14, §15: the real output (`present.rs`) in all layouts. After the lift, only the pixels
    // of the x change in the framebuffer, with an update that covers them. After the time of the x,
    // the framebuffer is the same as before, with an update. The pen region is not in use here
    // (the ink patch is not active), thus the redraw does not wait for it.
    use sudoku::present::{Presenter, Update};
    let fonts = fonts();
    let (w, h) = (layout::physical_w() as usize, layout::physical_h() as usize);
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let mut d = Driver::new(304);
        let mut p = Presenter::new();
        let mut fb = vec![0u8; w * h * 3];
        let mut updates: Vec<Update> = Vec::new();
        let settle = |d: &mut Driver, p: &mut Presenter, fb: &mut Vec<u8>, updates: &mut Vec<Update>| {
            for _ in 0..12 {
                d.now += 30;
                d.app.tick(d.now);
                p.present(&mut d.app, &fonts, fb, d.now, |u| updates.push(u));
            }
        };
        for digit in [2, 4, 9] {
            let what = format!("{o:?}, right-handed {right_handed}, digit {digit}");
            let cell = cell_with_marks(&mut d, digit, false);
            settle(&mut d, &mut p, &mut fb, &mut updates);
            settle(&mut d, &mut p, &mut fb, &mut updates);
            let before = fb.clone();
            updates.clear();

            let (x, y) = micro_center(cell, digit);
            d.send(Input::PenDown { x, y, tool: Tool::Pen });
            p.present(&mut d.app, &fonts, &mut fb, d.now, |u| updates.push(u));
            d.send(Input::PenUp { x, y });
            let lift = d.now;
            assert_eq!(d.app.ui.refused, Some((cell, digit, lift)), "{what}");
            p.present(&mut d.app, &fonts, &mut fb, d.now, |u| updates.push(u));
            settle(&mut d, &mut p, &mut fb, &mut updates);
            assert!(d.app.ui.refused.is_some() && d.now < lift + OVERLAY_MS, "{what}: the x still shows");

            let center = x_center(board_origin(o), cell, digit);
            let changed: Vec<usize> = (0..w * h).filter(|&i| fb[i * 3..i * 3 + 3] != before[i * 3..i * 3 + 3]).collect();
            assert!(!changed.is_empty(), "{what}: the x is not in the framebuffer");
            for &i in &changed {
                let (sx, sy) = layout::to_screen((i % w) as f32, (i / w) as f32);
                let (sx, sy) = (sx as i32, sy as i32);
                assert!(to_x(sx, sy, center) < X_WIDTH / 2.0 + PIXEL_HALF_DIAGONAL, "{what}: the screen pixel ({sx}, {sy}) changed in the framebuffer");
                let covered = updates.iter().any(|&(ux, uy, uw, uh)| {
                    let (px, py) = ((i % w) as i32, (i / w) as i32);
                    px >= ux && px < ux + uw && py >= uy && py < uy + uh
                });
                assert!(covered, "{what}: no update covers the screen pixel ({sx}, {sy}): {updates:?}");
            }

            updates.clear();
            d.now = lift + OVERLAY_MS;
            d.app.tick(d.now);
            assert_eq!(d.app.ui.refused, None, "{what}");
            p.present(&mut d.app, &fonts, &mut fb, d.now, |u| updates.push(u));
            settle(&mut d, &mut p, &mut fb, &mut updates);
            assert!(fb == before, "MRK-13: {what}: the framebuffer after the x is not the same as before");
            assert!(!updates.is_empty(), "{what}: the end of the x sends no update");
        }
    }
}

// ---- BRD-7, COL-8 to COL-12: the completed color on the board.

/// The screen of an app with `game`, the menu closed and the default settings.
fn app_with(game: Game, fonts: &Fonts) -> App {
    let mut app = reference::app(fonts);
    app.game = game;
    app.ui.menu = Menu::Closed;
    app
}

/// The background of a cell on the screen.
fn background_at(pm: &Pixmap, cell: Cell) -> [u8; 3] {
    let (x, y) = layout::cell_origin(cell);
    rgb_at(pm, x + 8, y + 8)
}

#[test]
fn each_pair_of_cell_colors_has_the_order_of_brd_7() {
    // BRD-7, COL-3, §4.2: clash over highlight, highlight over completed, completed over starting number,
    // starting number over white. Each color is different, thus a wrong order shows. White in a section
    // is a color for the clash and the highlight, and "no completed color" for the completed groups.
    let fonts = fonts();
    let (game, row) = game_with_full_row(120, 2);
    let (inside, outside, v) = outside_clash(&game, row);
    let entry = group_cells(ROW, row).into_iter().find(|&c| game.is_entry(c)).unwrap();
    let digit = game.value_at(entry);
    let outside_row_given = cells().find(|&c| game.is_given(c) && c.0 != row && game.value_at(c) != digit).unwrap();
    let mut app = app_with(game.clone(), &fonts);
    let (starting, clash, highlight, completed) = (Color::Blue, Color::Magenta, Color::Orange, Color::Yellow);
    app.settings.color_starting = starting;
    app.settings.color_clash = clash;
    app.settings.color_highlight = highlight;
    app.settings.color_completed = completed;

    // Completed over starting number and over white. A starting number outside the group has its color.
    let pm = draw_app(&app, &fonts);
    assert_eq!(board_color_error(&pm, &app), None);
    assert_eq!(background_at(&pm, inside), palette_rgb(completed), "completed over starting number");
    assert_eq!(background_at(&pm, entry), palette_rgb(completed), "completed over white");
    assert_eq!(background_at(&pm, outside_row_given), palette_rgb(starting), "starting number");
    assert_eq!(background_at(&pm, outside), palette_rgb(Color::White), "an empty cell");

    // Highlight over completed.
    app.ui.highlight = Highlight::Number(digit);
    let pm = draw_app(&app, &fonts);
    assert_eq!(board_color_error(&pm, &app), None);
    assert_eq!(background_at(&pm, entry), palette_rgb(highlight), "highlight over completed");
    app.settings.color_highlight = Color::White;
    let pm = draw_app(&app, &fonts);
    assert_eq!(background_at(&pm, entry), palette_rgb(Color::White), "a White highlight is a color over completed");
    app.settings.color_highlight = highlight;

    // A revealed number over completed (BRD-7, HNT-7), also with the switch "Highlight numbers" off.
    // Reveal is not a digit highlight: the other cells with the same digit do not get the color (HNT-14).
    let mut revealed = CellSet::default();
    revealed.insert(entry);
    app.ui.highlight = Highlight::Reveal(revealed);
    let others: Vec<Cell> = cells().filter(|&c| c != entry && app.game.value_at(c) == digit).collect();
    assert!(!others.is_empty(), "the fixture has other cells with the digit");
    for on in [true, false] {
        app.settings.highlight_on = on;
        let pm = draw_app(&app, &fonts);
        assert_eq!(board_color_error(&pm, &app), None, "BRD-7: Reveal, switch {on}");
        assert_eq!(background_at(&pm, entry), palette_rgb(highlight), "BRD-7, HNT-7: a revealed number over completed, switch {on}");
        for &c in &others {
            assert_ne!(background_at(&pm, c), palette_rgb(highlight), "HNT-14: the cell {c:?} with the digit of the revealed number, switch {on}");
        }
    }
    app.settings.highlight_on = true;

    // Clash over highlight. The clash stops the row, thus no cell of the row has the completed color.
    app.game.add_number(outside, v);
    app.ui.highlight = Highlight::Number(v);
    let pm = draw_app(&app, &fonts);
    assert_eq!(board_color_error(&pm, &app), None);
    assert_eq!(background_at(&pm, inside), palette_rgb(clash), "clash over highlight");
    assert_eq!(background_at(&pm, outside), palette_rgb(clash), "CLS-2: the two cells");
    app.settings.color_clash = Color::White;
    let pm = draw_app(&app, &fonts);
    assert_eq!(background_at(&pm, inside), palette_rgb(Color::White), "a White clash color is a color over highlight");
    app.settings.color_clash = clash;
    app.ui.highlight = Highlight::None;
    let pm = draw_app(&app, &fonts);
    assert_eq!(background_at(&pm, inside), palette_rgb(clash), "clash over starting number");
    assert_eq!(background_at(&pm, entry), palette_rgb(Color::White), "COL-8: the outside clash stops the color");
}

#[test]
fn a_cell_with_a_question_mark_has_no_completed_color() {
    // BRD-7, QST-1: the "?" shows only on an empty cell, thus an empty cell of an almost full group is
    // white, and the rest of the group does not have the color from that group.
    let fonts = fonts();
    let (mut game, row) = game_with_full_row(121, 2);
    let hole = group_cells(ROW, row).into_iter().find(|&c| game.is_entry(c)).unwrap();
    game.erase(hole);
    let mut app = app_with(game, &fonts);
    app.ui.question = Some((hole, 0));
    let pm = draw_app(&app, &fonts);
    assert_eq!(background_at(&pm, hole), palette_rgb(Color::White));
    assert_eq!(board_color_error(&pm, &app), None);
}

#[test]
fn a_far_group_follows_each_change_in_all_layouts() {
    // COL-8, COL-10, CLS-1, UND-2: a clash with a cell outside the row stops the row. The erasure of that
    // cell makes the row complete. The cells of the row are not peers of the erased cell, but they get
    // the color. Undo and redo do the same. The stacks have one item for each change of the board. A
    // second app has the switch off: its game, its clock and its results stay the same as the first.
    let fonts = fonts();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let (game, row) = game_with_full_row(122, 2);
        let (inside, outside, v) = outside_clash(&game, row);
        let far: Vec<Cell> = group_cells(ROW, row).into_iter().filter(|&c| c != inside).collect();
        assert!(far.iter().all(|&c| !inv_groups::are_peers(c, outside)), "the fixture has far cells");
        let start = game.undo.len();
        let mut on = Driver::from(app_with_game(game.clone(), START_TIME, 1));
        let mut off = Driver::from(app_with_game(game, START_TIME, 1));
        off.app.settings.completed_color_on = false;
        let check = |on: &Driver, off: &Driver, step: &str, complete: bool, undo: usize, redo: usize| {
            let what = format!("{what}, {step}");
            let pm = draw_app(&on.app, &fonts);
            assert_eq!(board_color_error(&pm, &on.app), None, "COL-10: {what}");
            for &c in &far {
                assert_eq!(background_at(&pm, c) == palette_rgb(Color::Green), complete, "COL-10: {what}: the far cell {c:?}");
            }
            assert_eq!((on.app.game.undo.len(), on.app.game.redo.len()), (undo, redo), "UND-2: {what}");
            assert_eq!(on.app.game, off.app.game, "COL-10: {what}: the color changed the game or the clock");
            assert!(on.app.results.is_empty() && !on.app.game.completed, "COL-10: {what}");
        };
        check(&on, &off, "the start", true, start, 0);
        for d in [&mut on, &mut off] {
            d.write(outside, v);
        }
        assert_eq!(on.app.game.value_at(outside), v, "{what}");
        check(&on, &off, "the clash", false, start + 1, 0);
        for d in [&mut on, &mut off] {
            d.erase(outside);
        }
        check(&on, &off, "the erasure", true, start + 2, 0);
        for d in [&mut on, &mut off] {
            d.button(Button::Menu);
            d.button(Button::Undo);
        }
        check(&on, &off, "undo", false, start + 1, 1);
        for d in [&mut on, &mut off] {
            d.button(Button::Redo);
        }
        check(&on, &off, "redo", true, start + 2, 0);
        for d in [&mut on, &mut off] {
            d.button(Button::Undo);
            d.button(Button::Undo);
        }
        check(&on, &off, "the second undo", true, start, 2);
    }
}

#[test]
fn the_framebuffer_follows_a_far_group() {
    // COL-10, §6.4: the real output (`present.rs`). The erasure of one cell recolors far cells. Each pixel
    // that is different on the screen changes in the framebuffer, with an update that covers it. No other
    // pixel changes.
    use sudoku::present::{Presenter, Update};
    let fonts = fonts();
    let (w, h) = (layout::physical_w() as usize, layout::physical_h() as usize);
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let (game, row) = game_with_full_row(123, 2);
        let (_, outside, v) = outside_clash(&game, row);
        let mut d = Driver::from(app_with_game(game, START_TIME, 1));
        let mut p = Presenter::new();
        let mut fb = vec![0u8; w * h * 3];
        let mut updates: Vec<Update> = Vec::new();
        let settle = |d: &mut Driver, p: &mut Presenter, fb: &mut Vec<u8>, updates: &mut Vec<Update>| {
            for _ in 0..24 {
                d.now += 30;
                d.app.tick(d.now);
                p.present(&mut d.app, &fonts, fb, d.now, |u| updates.push(u));
            }
        };
        settle(&mut d, &mut p, &mut fb, &mut updates);
        d.write(outside, v);
        settle(&mut d, &mut p, &mut fb, &mut updates);
        let (screen_before, fb_before) = (draw_app(&d.app, &fonts), fb.clone());
        updates.clear();
        d.erase(outside);
        settle(&mut d, &mut p, &mut fb, &mut updates);
        let screen_after = draw_app(&d.app, &fonts);
        assert_eq!(board_color_error(&screen_after, &d.app), None, "{what}");
        let mut changed = 0;
        for i in 0..w * h {
            let (sx, sy) = layout::to_screen((i % w) as f32, (i / w) as f32);
            let (sx, sy) = (sx as i32, sy as i32);
            let want = rgb_at(&screen_before, sx, sy) != rgb_at(&screen_after, sx, sy);
            let got = fb[i * 3..i * 3 + 3] != fb_before[i * 3..i * 3 + 3];
            assert_eq!(got, want, "COL-10: {what}: the screen pixel ({sx}, {sy}) in the framebuffer");
            if got {
                changed += 1;
                let (px, py) = ((i % w) as i32, (i / w) as i32);
                let covered = updates.iter().any(|&(ux, uy, uw, uh)| px >= ux && px < ux + uw && py >= uy && py < uy + uh);
                assert!(covered, "COL-10: {what}: no update covers the screen pixel ({sx}, {sy}): {updates:?}");
            }
        }
        assert!(changed > 0, "{what}: the erasure changed no pixel");
    }
}

#[test]
fn a_group_with_incorrect_numbers_and_no_clash_has_the_completed_color() {
    // COL-9, BRD-5, CLS-4: two entries of a full row have changed places. They are incorrect, but no cell
    // clashes, thus the row is complete. The screen does not depend on `solution`: the same board with a
    // different solution has the same pixels, thus the color tells nothing about the solution.
    let fonts = fonts();
    let (game, row, a, b) = inv_groups::game_with_incorrect_full_row();
    assert_ne!(game.value_at((row, a)), game.solution[row as usize][a as usize], "the fixture has an incorrect number");
    assert_ne!(game.value_at((row, b)), game.solution[row as usize][b as usize], "the fixture has an incorrect number");
    let app = app_with(game.clone(), &fonts);
    let pm = draw_app(&app, &fonts);
    assert_eq!(board_color_error(&pm, &app), None);
    for cell in group_cells(ROW, row) {
        assert_eq!(background_at(&pm, cell), palette_rgb(Color::Green), "COL-9: {cell:?}");
    }
    let mut other = game.clone();
    other.solution = [[1; 9]; 9];
    let other_app = app_with(other, &fonts);
    assert!(draw_app(&other_app, &fonts).data() == pm.data(), "CLS-4, COL-9: the pixels depend on `solution`");
}

#[test]
fn a_full_group_of_starting_numbers_has_the_color_from_the_first_frame() {
    // COL-9, §6.4: there is no exception for a group that is full at the start of a game. Easy puzzles
    // have such a group (§6.4 gives 19 of 300), and it has only starting numbers.
    let fonts = fonts();
    let (game, group) = (1..=300u64)
        .map(|seed| new_game(seed, 0))
        .find_map(|g| inv_groups::all_groups().into_iter().find(|group| group.iter().all(|&c| g.is_given(c))).map(|group| (g, group)))
        .expect("§6.4: an Easy puzzle with a full group");
    let app = App::new(Some(game), None, sudoku::store::ResultsDb::in_memory(), Box::new(TestEnv { time: START_TIME, seed: 1 }), App::placeholder_ng_stops());
    assert!(app.game.undo.is_empty(), "the saved game is the first state of the game");
    let pm = draw_app(&app, &fonts);
    assert_eq!(board_color_error(&pm, &app), None);
    for cell in group {
        assert_eq!(background_at(&pm, cell), palette_rgb(Color::Green), "COL-9: {cell:?}");
    }
}

#[test]
fn the_switch_off_and_white_give_the_same_board() {
    // COL-11, BRD-7, §6.4: the switch off and White in the Completed groups section give the same pixels.
    // A starting number keeps its starting color. The set of completed groups does not change, and the
    // color comes back when the switch is on again. The switch changes nothing in the game (NAV-14).
    let fonts = fonts();
    let (game, row) = game_with_full_row(124, 2);
    let completed_cells = game.completed_cells();
    let mut app = app_with(game.clone(), &fonts);
    let green = draw_app(&app, &fonts);
    let given = group_cells(ROW, row).into_iter().find(|&c| game.is_given(c)).unwrap();
    let entry = group_cells(ROW, row).into_iter().find(|&c| game.is_entry(c)).unwrap();
    assert_eq!(background_at(&green, given), palette_rgb(Color::Green));

    app.settings.completed_color_on = false;
    let off = draw_app(&app, &fonts);
    assert_eq!(board_color_error(&off, &app), None, "the switch off");
    assert_eq!(background_at(&off, given), palette_rgb(Color::Gray), "COL-11: the starting color");
    assert_eq!(background_at(&off, entry), palette_rgb(Color::White), "COL-11: white");
    assert_eq!(app.game.completed_cells(), completed_cells, "COL-11: the set of completed groups");

    app.settings.completed_color_on = true;
    app.settings.color_completed = Color::White;
    let white = draw_app(&app, &fonts);
    assert_eq!(board_color_error(&white, &app), None, "White");
    assert!(white.data() == off.data(), "COL-11: the switch off and White are not the same");
    assert_eq!(app.game.completed_cells(), completed_cells, "COL-11: the set of completed groups");

    // The two together, and the way back.
    app.settings.completed_color_on = false;
    assert!(draw_app(&app, &fonts).data() == off.data(), "COL-11: the two conditions together");
    app.settings.completed_color_on = true;
    app.settings.color_completed = Color::Green;
    assert!(draw_app(&app, &fonts).data() == green.data(), "COL-3, COL-11: the color comes back immediately");
    assert_eq!(app.game, game, "NAV-14, COL-4");
}

#[test]
fn with_the_switch_off_the_section_stays_operative_and_its_color_stays_taken() {
    // COL-11, COL-5, §10: all layouts. With the switch off, a tap on a color of the Completed groups
    // section selects it. Its color has the slash in the other sections, and a tap there has no effect.
    let fonts = fonts();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let (game, _) = game_with_full_row(125, 2);
        let mut d = Driver::from(app_with_game(game, START_TIME, 1));
        d.button(Button::Menu);
        d.button(Button::Settings);
        let (x, y) = switch_point(Switch::ColorCompletedGroups);
        d.finger_tap(x, y);
        assert!(!d.app.settings.completed_color_on, "{what}");
        d.button(Button::Colors);
        let game = d.app.game.clone();
        let (x, y) = color_point(Section::Completed, Color::Blue);
        d.finger_tap(x, y);
        assert_eq!(d.app.settings.color_completed, Color::Blue, "COL-11: {what}: the section operates");
        let pm = draw_app(&d.app, &fonts);
        for section in [Section::Starting, Section::Clash, Section::Highlight] {
            let cell = layout::color_cell(section, Color::Blue);
            assert_eq!(rgb_at(&pm, cell.x0 + 56, cell.y0 + 30), gray(50), "COL-5: {what}: the slash in {section:?}");
            let before = d.app.settings.clone();
            let (x, y) = color_point(section, Color::Blue);
            d.finger_tap(x, y);
            assert_eq!(d.app.settings, before, "COL-11: {what}: the color stays taken in {section:?}");
        }
        assert_eq!(board(&d.app.game), board(&game), "COL-4: {what}");
    }
}

#[test]
fn a_completed_game_shows_no_completed_color() {
    // COL-12, BRD-7, §8.3: before the last number, the groups have the color. At the moment of completion,
    // the board shows the starting color and white. This is also true when the saved game opens, and
    // after a change of the switch and of the color in the panels of a completed game (CMP-6).
    let fonts = fonts();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let mut game = new_game(126, 2);
        let empty: Vec<Cell> = cells().filter(|&c| !game.is_filled(c)).collect();
        let (&last, rest) = empty.split_last().unwrap();
        for &(r, c) in rest {
            game.add_number((r, c), game.solution[r as usize][c as usize]);
        }
        let mut d = Driver::from(app_with_game(game, START_TIME, 1));
        let pm = draw_app(&d.app, &fonts);
        assert_eq!(board_color_error(&pm, &d.app), None, "{what}");
        let green_cells = cells().filter(|&c| background_at(&pm, c) == palette_rgb(Color::Green)).count();
        assert_eq!(green_cells, 80, "{what}: each cell except the last is in a completed group");

        d.write(last, d.app.game.solution[last.0 as usize][last.1 as usize]);
        assert!(d.app.game.completed, "{what}");
        let normal = |pm: &Pixmap, game: &Game, step: &str| {
            for c in cells() {
                let want = if game.is_given(c) { Color::Gray } else { Color::White };
                assert_eq!(background_at(pm, c), palette_rgb(want), "COL-12: {what}, {step}: the cell {c:?}");
            }
        };
        normal(&draw_app(&d.app, &fonts), &d.app.game, "the completion");
        assert_ne!(d.app.game.completed_cells(), sudoku::game::CellSet::default(), "COL-9: the groups stay complete, only the color goes");

        // The saved game opens with the same colors.
        let opened = App::new(Some(d.app.game.clone()), Some(d.app.settings.clone()), sudoku::store::ResultsDb::in_memory(), Box::new(TestEnv { time: START_TIME, seed: 1 }), App::placeholder_ng_stops());
        assert!(opened.game.completed, "{what}: the app uses the saved game");
        normal(&draw_app(&opened, &fonts), &opened.game, "the saved game");

        // The switch and the section operate on a completed game, but the board stays the same.
        d.button(Button::Menu);
        d.button(Button::Settings);
        let (x, y) = switch_point(Switch::ColorCompletedGroups);
        d.finger_tap(x, y);
        assert!(!d.app.settings.completed_color_on, "CMP-6: {what}");
        d.finger_tap(x, y);
        assert!(d.app.settings.completed_color_on, "CMP-6: {what}");
        d.button(Button::Colors);
        let (x, y) = color_point(Section::Completed, Color::Blue);
        d.finger_tap(x, y);
        assert_eq!(d.app.settings.color_completed, Color::Blue, "CMP-6: {what}");
        d.button(Button::Colors);
        assert_eq!(d.app.ui.menu.panel(), None, "{what}");
        normal(&draw_app(&d.app, &fonts), &d.app.game, "after the panels");
    }
}

// ---- NAV-17, R§10: the Cell colors panel.

/// The first and the last row of the Cell colors panel (NAV-17: top slot 2, y 224 to 1304).
const CM_TOP: i32 = 224;
const CM_BOTTOM: i32 = 1304;

/// The x range of the panel in a layout, with the two ends included (NAV-17).
fn colors_x_range(o: layout::Orientation, right_handed: bool) -> (i32, i32) {
    match (right_handed, o) {
        (true, _) => (112, 911),
        (false, layout::Orientation::Portrait) => (708, 1507),
        (false, layout::Orientation::Landscape) => (1248, 2047),
    }
}

/// The left x and the top y of a section (the index in the order of §10: the left column from the
/// top, then the right column from the top), from the values of NAV-17.
fn section_origin(x0: i32, index: i32) -> (i32, i32) {
    (x0 + index / 3 * 400, CM_TOP + index % 3 * 360)
}

/// The grid cell `i` of a section, from the values of §10. The first grid cell is 64 px below the top
/// of the section, as in the design image.
fn grid_cell(x0: i32, index: i32, i: i32) -> Rect {
    let (left, top) = section_origin(x0, index);
    let (x, y) = (left + 32 + i % 3 * 112, top + 64 + i / 3 * 90);
    Rect::new(x, y, x + 112, y + 90)
}

/// An app with the Cell colors panel open and all four color sections White: no color is taken.
fn colors_driver(seed: u64) -> Driver {
    let mut d = Driver::new(seed);
    d.app.settings.color_starting = Color::White;
    d.app.settings.color_clash = Color::White;
    d.app.settings.color_highlight = Color::White;
    d.app.settings.color_completed = Color::White;
    d.button(Button::Menu);
    d.button(Button::Colors);
    assert_eq!(d.app.ui.menu.panel(), Some(Panel::Colors));
    d
}

#[test]
fn the_cell_colors_panel_has_its_position_and_its_lines_in_all_layouts() {
    // NAV-17, R§10: the x ranges, y 224 to 1304, the line between the columns, a line at the top of each
    // section below the first of its column, and no line below the Micro-cell lines section. The space
    // below that section is plain white. The titles show the order of the sections, for the two hands.
    let fonts = fonts();
    const TITLES: [&str; 5] = ["Starting numbers", "Clashing numbers", "Highlighted numbers", "Completed groups", "Micro-cell lines"];
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let (x0, x1) = colors_x_range(o, right_handed);
        assert_eq!(x1 - x0 + 1, 800, "{what}");
        let p = layout::colors_panel();
        assert_eq!((p.x0, p.x1 - 1, p.y0, p.y1 - 1), (x0, x1, CM_TOP, CM_BOTTOM), "NAV-17: {what}");
        let d = colors_driver(130);
        let pm = draw_app(&d.app, &fonts);
        let black = |x: i32, y: i32| rgb_at(&pm, x, y) == [0, 0, 0];
        for y in CM_TOP..=CM_BOTTOM {
            assert!(black(x0 + 400, y) && black(x0 + 401, y), "NAV-17: {what}: the line between the columns at y {y}");
            assert!(black(x0, y) && black(x0 + 1, y) && black(x1, y) && black(x1 - 1, y), "R§10: {what}: the border at y {y}");
        }
        for x in x0..=x1 {
            assert!(black(x, CM_TOP) && black(x, CM_TOP + 1) && black(x, CM_BOTTOM - 1) && black(x, CM_BOTTOM), "R§10: {what}: the border at x {x}");
        }
        for (left, right) in [(x0 + 2, x0 + 399), (x0 + 402, x1 - 2)] {
            for x in left..=right {
                let y = CM_TOP + 360;
                assert!(black(x, y) && black(x, y + 1), "NAV-17: {what}: the line at y {y}, x {x}");
            }
        }
        for x in x0 + 2..=x0 + 399 {
            let y = CM_TOP + 720;
            assert!(black(x, y) && black(x, y + 1), "NAV-17: {what}: the line at y {y}, x {x}");
        }
        // The empty space, also at the place of the line that the right column does not have.
        for y in CM_TOP + 720..=CM_BOTTOM - 2 {
            for x in x0 + 402..=x1 - 2 {
                assert_eq!(rgb_at(&pm, x, y), [255, 255, 255], "NAV-17: {what}: the empty space at ({x}, {y})");
            }
        }
        for (index, title) in TITLES.iter().enumerate() {
            let (left, top) = section_origin(x0, index as i32);
            let want = text_only(&fonts, Units::Screen, Weight::Medium, 25.0, (left + 33) as f32, (top + layout::device().colors_panel.title_baseline) as f32, Anchor::Start, title);
            let area = Rect::new(left + 4, top + 4, left + 398, top + 62);
            assert_eq!(first_difference(&pm, &want, area), None, "NAV-17: {what}: the title {title}");
            assert!(darkest(&pm, area) < 100, "NAV-17: {what}: no title {title}");
        }
    }
}

#[test]
fn the_cell_colors_panel_covers_no_button_and_not_the_meter_or_the_result_card() {
    // NAV-17, NAV-8, NAV-12, CMP-4, CMP-7: in all layouts, on a game in progress and on a completed
    // game. The panel changes only its own pixels and the button of the paint bucket. Each button, the
    // close button, the meter and the result card are outside the panel.
    let fonts = fonts();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let (x0, x1) = colors_x_range(o, right_handed);
        let panel = Rect::new(x0, CM_TOP, x1 + 1, CM_BOTTOM + 1);
        // NAV-12: the paint bucket is in top slot 2.
        let bucket = Rect::new(layout::tb_x(), 2 * layout::tb_slot(), layout::tb_x() + layout::tb_slot(), 3 * layout::tb_slot());
        for completed in [false, true] {
            let what = format!("{o:?}, right-handed {right_handed}, completed {completed}");
            let mut app = reference::app(&fonts);
            app.game = if completed { reference::completed_game() } else { reference::sample_game() };
            app.ui.menu = Menu::Open(None);
            let without = draw_app(&app, &fonts);
            app.ui.menu = Menu::Open(Some(Panel::Colors));
            let with = draw_app(&app, &fonts);
            for (x, y) in differences(&without, &with) {
                let inside = |r: Rect| x >= r.x0 && x < r.x1 && y >= r.y0 && y < r.y1;
                assert!(inside(panel) || inside(bucket), "NAV-17: {what}: the pixel ({x}, {y}) is outside the panel");
            }
            // The meter is below the board. All of it is below the panel.
            let below = board_origin(o).1 + layout::board_size() + 1;
            let (w, h) = (layout::screen_w() as i32, layout::screen_h() as i32);
            let ink = (below..h).flat_map(|y| (layout::tb_slot()..w - layout::tb_slot()).map(move |x| (x, y))).filter(|&(x, y)| rgb_at(&without, x, y) != [255, 255, 255]).count();
            assert!(below > CM_BOTTOM, "NAV-17: {what}: the board ends at {below}");
            if completed {
                // CMP-7: the frame of the result card (x0 − 1 to x1 + 1) is outside the panel.
                let (cx0, cy0, cx1, cy1) = match (o, right_handed) {
                    (layout::Orientation::Portrait, _) => (125, 1813, 1494, 2133),
                    (layout::Orientation::Landscape, false) => (48, 125, 370, 1494),
                    (layout::Orientation::Landscape, true) => (1790, 125, 2112, 1494),
                };
                let apart = cx1 + 1 < x0 || cx0 - 1 > x1 || cy1 + 1 < CM_TOP || cy0 - 1 > CM_BOTTOM;
                assert!(apart, "NAV-17, CMP-7: {what}: the panel covers the result card");
                assert_eq!(rgb_at(&with, cx0, (cy0 + cy1) / 2), [0, 0, 0], "CMP-7: {what}: no result card");
            } else {
                assert!(ink > 0, "{what}: no meter");
            }
        }
        // The buttons are outside the panel, and the hit area of each button stays a button.
        let what = format!("{o:?}, right-handed {right_handed}");
        for b in [Button::Menu, Button::Hint, Button::Colors, Button::Settings, Button::Undo, Button::Redo, Button::Checkpoints, Button::Help, Button::Statistics, Button::NewGame, Button::Close] {
            let (cx, cy) = button_center(b);
            // The first and the last pixel of the slot of 112 px: the center is between two pixels.
            let (l, r, t, y1) = (cx - 55.5, cx + 55.5, cy - 55.5, cy + 55.5);
            let apart = r < x0 as f32 || l > x1 as f32 || y1 < CM_TOP as f32 || t > CM_BOTTOM as f32;
            assert!(apart, "NAV-17: {what}: the panel covers {b:?}");
            assert_eq!(layout::game_button(cx, cy, true), Some(b), "NAV-17: {what}");
        }
    }
}

#[test]
fn each_swatch_of_the_cell_colors_panel_is_at_its_hit_area() {
    // NAV-17, R§10, COL-2, COL-3, COL-7: all layouts, all sections and all items. The position comes from
    // the values of the documents. The drawing shows the dot and the name in that area. A tap with the
    // pen or the finger at the corners and at the center of that area selects that item, and only it.
    let fonts = fonts();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let (x0, _) = colors_x_range(o, right_handed);
        let mut d = colors_driver(131);
        let start = d.app.settings.clone();
        let game = d.app.game.clone();
        let pm = draw_app(&d.app, &fonts);
        for (s, section) in Section::ALL.into_iter().enumerate() {
            for (i, color) in Color::ALL.into_iter().enumerate() {
                let what = format!("{what}, {section:?}, {color:?}");
                let cell = grid_cell(x0, s as i32, i as i32);
                let drawn = layout::color_cell(section, color);
                assert_eq!((drawn.x0, drawn.y0, drawn.x1, drawn.y1), (cell.x0, cell.y0, cell.x1, cell.y1), "NAV-17: {what}");
                // The dot. All sections are White, thus only White is selected, with a black box.
                assert_eq!(rgb_at(&pm, cell.x0 + 56, cell.y0 + 30), palette_rgb(color), "R§10: {what}: the dot");
                if color == Color::White {
                    assert_eq!(rgb_at(&pm, cell.x0 + 2, cell.y0 + 2), [0, 0, 0], "COL-2: {what}: the black box");
                } else {
                    assert_eq!(rgb_at(&pm, cell.x0 + 2, cell.y0 + 2), [255, 255, 255], "COL-2: {what}: no black box");
                    let want = text_only(&fonts, Units::Screen, Weight::Medium, 25.0, (cell.x0 + 56) as f32, (cell.y0 + 76) as f32, Anchor::Middle, &format!("{color:?}"));
                    let area = Rect::new(cell.x0, cell.y0 + 54, cell.x1, cell.y1);
                    assert_eq!(first_difference(&pm, &want, area), None, "R§10: {what}: the name");
                }
                let points = [(cell.x0, cell.y0), (cell.x1 - 1, cell.y0), (cell.x0, cell.y1 - 1), (cell.x1 - 1, cell.y1 - 1), (cell.x0 + 56, cell.y0 + 30)];
                for (k, &(x, y)) in points.iter().enumerate() {
                    d.app.settings = start.clone();
                    if k % 2 == 0 {
                        d.pen_tap(x as f32, y as f32);
                    } else {
                        d.finger_tap(x as f32, y as f32);
                    }
                    let mut want = start.clone();
                    match section {
                        Section::Starting => want.color_starting = color,
                        Section::Clash => want.color_clash = color,
                        Section::Highlight => want.color_highlight = color,
                        Section::Completed => want.color_completed = color,
                    }
                    assert_eq!(d.app.settings, want, "COL-3: {what}: the tap at ({x}, {y})");
                    assert_eq!(d.app.ui.menu.panel(), Some(Panel::Colors), "R§10: {what}");
                }
            }
        }
        for (i, g) in LineGray::ALL.into_iter().enumerate() {
            let what = format!("{what}, {g:?}");
            let cell = grid_cell(x0, 4, i as i32);
            let drawn = layout::line_gray_cell(g);
            assert_eq!((drawn.x0, drawn.y0, drawn.x1, drawn.y1), (cell.x0, cell.y0, cell.x1, cell.y1), "NAV-17: {what}");
            // COL-13: the center of the dot is the pixel of the pattern of its gray (white for None). The
            // test of COL-13 examines all pixels of the dot.
            let (cx, cy) = (cell.x0 + 56, cell.y0 + 30);
            assert_eq!(rgb_at(&pm, cx, cy), swatch_pixel(g, (cx - 19, cy - 19), cx, cy), "COL-7, COL-13: {what}: the dot");
            for (x, y) in [(cell.x0, cell.y0), (cell.x1 - 1, cell.y1 - 1)] {
                d.app.settings = start.clone();
                d.finger_tap(x as f32, y as f32);
                assert_eq!(d.app.settings, Settings { micro_line: g, ..start.clone() }, "COL-7: {what}: the tap at ({x}, {y})");
            }
        }
        assert_eq!(board(&d.app.game), board(&game), "COL-4: {what}");
    }
}

#[test]
fn a_tap_on_the_empty_space_or_on_a_title_changes_nothing() {
    // NAV-17, R§10, NAV-11: in all layouts, with the pen and the finger. A tap in the panel that is not on
    // an item changes nothing, and the panel stays open: also on the board cells under the panel. A tap
    // one pixel outside the panel only closes it.
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let (x0, x1) = colors_x_range(o, right_handed);
        let mut d = Driver::new(132);
        d.button(Button::Menu);
        d.button(Button::Colors);
        d.app.settings_dirty = false;
        d.app.game_dirty = false;
        let (settings, game) = (d.app.settings.clone(), board(&d.app.game));
        let mut points: Vec<(i32, i32)> = Vec::new();
        // The empty space, with its limits.
        for y in [834, 900, 1000, 1100, 1190, 1192].map(|y| y - 112 + CM_TOP) {
            for x in [x0 + 402, x0 + 500, x0 + 600, x0 + 700, x1] {
                points.push((x, y));
            }
        }
        // The titles and the margins of each section: the top, the left of the grid, below the grid.
        for index in 0..5 {
            let (left, top) = section_origin(x0, index);
            for x in [left + 33, left + 150, left + 360, left + 399] {
                points.extend([(x, top + 2), (x, top + 46), (x, top + 63)]);
            }
            points.extend([(left + 2, top + 100), (left + 31, top + 200), (left + 368, top + 100), (left + 390, top + 300), (left + 100, top + 334), (left + 300, top + 355)]);
        }
        for (k, &(x, y)) in points.iter().enumerate() {
            if k % 2 == 0 {
                d.pen_tap(x as f32, y as f32);
            } else {
                d.finger_tap(x as f32, y as f32);
            }
            let at = format!("{what}: the tap at ({x}, {y})");
            assert_eq!(d.app.settings, settings, "NAV-17: {at}");
            assert_eq!(d.app.ui.menu.panel(), Some(Panel::Colors), "NAV-17: {at}");
            assert_eq!(board(&d.app.game), game, "NAV-17: {at}");
            assert_eq!(d.app.ui.highlight, Highlight::None, "NAV-11: {at}");
            assert!(!d.app.settings_dirty, "NAV-17: {at}: the settings file changes");
        }
        // One pixel outside the panel, at the sides that are not at the toolbar.
        let free_side = if right_handed { (x1 + 1, 600) } else { (x0 - 1, 600) };
        for (x, y) in [free_side, ((x0 + x1) / 2, CM_BOTTOM + 1), ((x0 + x1) / 2, CM_TOP - 1)] {
            d.finger_tap(x as f32, y as f32);
            assert_eq!(d.app.ui.menu.panel(), None, "NAV-11: {what}: the tap at ({x}, {y})");
            assert_eq!(board(&d.app.game), game, "NAV-11: {what}: the tap at ({x}, {y})");
            d.button(Button::Colors);
            assert_eq!(d.app.ui.menu.panel(), Some(Panel::Colors), "{what}");
        }
    }
}

// ---- NAV-14, NAV-15, UPD-1: the Settings panel.

#[test]
fn the_settings_panel_stays_400_px_wide_with_the_new_row() {
    // NAV-14, UPD-1, R§9.1: all layouts. Rows 1 to 3 have the switches, in this order. A tap changes only
    // the switch of the row, immediately, and the panel stays open. The third row has two lines of text.
    // A tap on the version row (row 4) changes nothing. Row 5 is "Third-party licenses" (LIC-1).
    let fonts = fonts();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let x0 = match (right_handed, o) {
            (true, _) => 112,
            (false, layout::Orientation::Portrait) => 1108,
            (false, layout::Orientation::Landscape) => 1648,
        };
        let p = layout::settings_panel(false);
        assert_eq!((p.x0, p.x1), (x0, x0 + 400), "NAV-14: {what}");
        // NAV-14: the gear is in top slot 3, and the panel starts at y 336.
        assert_eq!((p.y0, p.y1 - 1), (336, 336 + 5 * 114 + 1), "UPD-1, LIC-1: {what}: five rows");
        assert_eq!(layout::settings_panel(true).y1 - 1, 336 + 6 * 114 + 1, "UPD-1: {what}: six rows");
        let mut d = Driver::new(133);
        d.button(Button::Menu);
        d.button(Button::Settings);
        let game = board(&d.app.game);
        let rows = [Switch::HighlightNumbers, Switch::HideMarksAutomatically, Switch::ColorCompletedGroups];
        assert_eq!(Switch::ALL, rows, "NAV-14: {what}");
        for (i, s) in rows.into_iter().enumerate() {
            let y = 338 + i as i32 * 114 + 56;
            for _ in 0..2 {
                let before = d.app.settings.clone();
                d.finger_tap((x0 + 200) as f32, y as f32);
                let mut want = before.clone();
                want.toggle(s);
                assert_eq!(d.app.settings, want, "NAV-14: {what}: the row of {s:?}");
                assert_eq!(d.app.ui.menu.panel(), Some(Panel::Settings), "NAV-14: {what}");
                assert_eq!(board(&d.app.game), game, "NAV-14: {what}");
            }
        }
        let before = d.app.settings.clone();
        d.finger_tap((x0 + 200) as f32, (338 + 3 * 114 + 56) as f32);
        assert_eq!(d.app.settings, before, "NAV-14: {what}: the version row");
        assert_eq!(d.app.ui.menu.panel(), Some(Panel::Settings), "NAV-14: {what}: the version row");

        // The two lines of the name, as §9.1 gives them, and the two other names.
        let pm = draw_app(&d.app, &fonts);
        for (row, lines) in [(0, &["Highlight numbers"][..]), (1, &["Hide pencil marks", "automatically"][..]), (2, &["Color completed", "groups"][..])] {
            let top = 338 + row * 114;
            let cy = (top + 56) as f32;
            let first = if lines.len() == 1 { cy + 9.0 } else { cy - 7.0 };
            for (k, line) in lines.iter().enumerate() {
                let baseline = first + 32.0 * k as f32;
                let want = text_only(&fonts, Units::Screen, Weight::Medium, 25.0, (x0 + 33) as f32, baseline, Anchor::Start, line);
                let area = Rect::new(x0 + 4, baseline as i32 - 22, x0 + 280, baseline as i32 + 8);
                assert_eq!(first_difference(&pm, &want, area), None, "R§9.1: {what}: the name \"{line}\"");
            }
        }
    }
}

#[test]
fn a_switch_that_is_off_has_the_same_pixels_for_the_two_hands() {
    // NAV-15: the contents of the panels are the same for the two hands, also with the switches off.
    let fonts = fonts();
    let mut d = Driver::new(134);
    d.button(Button::Menu);
    d.button(Button::Settings);
    for s in Switch::ALL {
        d.app.settings.toggle(s);
    }
    for o in [layout::Orientation::Portrait, layout::Orientation::Landscape] {
        layout::set_orientation(o);
        let p = layout::settings_panel(false);
        let (left, right) = (draw_handed(&d.app, &fonts, false), draw_handed(&d.app, &fonts, true));
        let different: Vec<(i32, i32)> = (p.y0..p.y1)
            .flat_map(|y| (0..p.x1 - p.x0).map(move |x| (x, y)))
            .filter(|&(x, y)| rgb_at(&right, layout::tb_slot() + x, y) != rgb_at(&left, p.x0 + x, y))
            .collect();
        layout::set_orientation(layout::Orientation::Portrait);
        assert_eq!(different, vec![], "NAV-15: {o:?}: the pixels (from the left of the panel) that are different");
    }
}

// ---- HLT-4, HLT-9, INP-22: the highlight and the ink on the screen.

/// The first starting number of the board and its digit.
fn first_number(g: &Game) -> (Cell, u8) {
    let c = cells().find(|&c| g.is_given(c)).unwrap();
    (c, g.value_at(c))
}

#[test]
fn a_highlight_shows_with_the_menu_and_each_panel() {
    // HLT-4, BRD-7, R§6.2: all layouts. The cells that the panel does not cover have the color of the
    // highlight. A cell under the panel does not show it.
    let fonts = fonts();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let mut d = Driver::new(140);
        d.app.settings.color_highlight = Color::Orange;
        let (given, v) = first_number(&d.app.game);
        let (x, y) = micro_center(given, 5);
        d.pen_tap(x, y);
        assert_eq!(d.app.ui.highlight, Highlight::Number(v));
        d.button(Button::Menu);
        for button in [None, Some(Button::Hint), Some(Button::Colors), Some(Button::Settings), Some(Button::Checkpoints), Some(Button::NewGame)] {
            let what = format!("{o:?}, right-handed {right_handed}, {button:?}");
            if let Some(b) = button {
                d.button(b);
                assert!(d.app.ui.menu.panel().is_some(), "{what}");
            }
            assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-4: {what}");
            let panel = match d.app.ui.menu.panel() {
                Some(Panel::Hint) => Some(layout::hint_panel(d.app.game.hint_state())),
                Some(Panel::Colors) => Some(layout::colors_panel()),
                Some(Panel::Settings) => Some(layout::settings_panel(d.app.update.has_row())),
                Some(Panel::Checkpoints) => Some(layout::ckp_panel(0)),
                Some(Panel::NewGame) => Some(layout::ng_panel()),
                None => None,
            };
            let pm = draw_app(&d.app, &fonts);
            let mut shown = 0;
            for cell in cells().filter(|&c| d.app.game.value_at(c) == v) {
                let (cx, cy) = layout::cell_origin(cell);
                let covered = panel.is_some_and(|p| p.x0 < cx + cell_size() && cx < p.x1 && p.y0 < cy + cell_size() && cy < p.y1);
                if !covered {
                    assert_eq!(rgb_at(&pm, cx + 8, cy + 8), palette_rgb(Color::Orange), "HLT-4, BRD-7: {what}: the cell {cell:?}");
                    shown += 1;
                }
            }
            assert!(shown > 0, "HLT-4: {what}: the test needs a cell that the panel does not cover");
            if let Some(b) = button {
                d.button(b);
            }
        }
    }
}

/// The filled cells with the highlight color (a pixel near the top left corner of each cell).
fn highlighted_cells(app: &App, fonts: &Fonts) -> Vec<Cell> {
    let pm = draw_app(app, fonts);
    let color = palette_rgb(app.settings.color_highlight);
    cells()
        .filter(|&c| app.game.is_filled(c))
        .filter(|&c| {
            let (cx, cy) = layout::cell_origin(c);
            rgb_at(&pm, cx + 8, cy + 8) == color
        })
        .collect()
}

#[test]
fn a_digit_highlight_and_revealed_numbers_never_show_together() {
    // HNT-14, HNT-4, HLT-3, BRD-7: all layouts, the menu open with no panel. Number(v), then a reveal: only
    // the revealed cell has the highlight color, not the other numbers v. A second reveal: the two
    // revealed cells. A tap on a number w: only the numbers w, not the revealed cells. The pixels come
    // from the drawing of the app.
    let fonts = fonts();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let mut d = Driver::new(141);
        let (given, v) = first_number(&d.app.game);
        d.tap_micro(given, 5);
        assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-3: {what}");
        let with_v: Vec<Cell> = cells().filter(|&c| d.app.game.value_at(c) == v).collect();
        d.button(Button::Menu);
        assert_eq!(highlighted_cells(&d.app, &fonts), with_v, "BRD-7: {what}: the numbers v");

        let reveal = |d: &mut Driver| -> Cell {
            d.button(Button::Hint);
            let before = d.app.game.value;
            let (x, y) = pixel_center(layout::hint_row());
            d.finger_tap(x, y);
            d.button(Button::Hint);
            assert_eq!(d.app.ui.menu, Menu::Open(None), "the Hint panel closes");
            cells().find(|&(r, c)| before[r as usize][c as usize] != d.app.game.value[r as usize][c as usize]).expect("HNT-4: a reveal")
        };
        let a = reveal(&mut d);
        assert_eq!(highlighted_cells(&d.app, &fonts), vec![a], "HNT-14, BRD-7: {what}: only the revealed cell after a reveal");
        let b = reveal(&mut d);
        let mut both = vec![a, b];
        both.sort_unstable();
        assert_eq!(highlighted_cells(&d.app, &fonts), both, "HNT-4, BRD-7: {what}: the two revealed cells");

        // A tap on a number w that is not the digit of a revealed cell.
        let (w_cell, w) = cells()
            .filter(|&c| d.app.game.is_given(c))
            .map(|c| (c, d.app.game.value_at(c)))
            .find(|&(_, w)| w != d.app.game.value_at(a) && w != d.app.game.value_at(b))
            .expect("a starting number with a different digit");
        d.tap_micro(w_cell, 5);
        assert_eq!(d.app.ui.highlight, Highlight::Number(w), "HLT-3, HNT-14: {what}");
        let with_w: Vec<Cell> = cells().filter(|&c| d.app.game.value_at(c) == w).collect();
        assert_eq!(highlighted_cells(&d.app, &fonts), with_w, "HNT-14, BRD-7: {what}: only the numbers w after the tap");
    }
}

#[test]
fn a_touch_from_a_filled_cell_changes_no_pixel() {
    // INP-22, HLT-9, MRK-13: the state and the real output (`present.rs`) in all layouts. A pen press on a
    // number and a stroke from a number change no pixel, the pen area does not start and no update
    // occurs before the lift. A press on an empty cell shows ink.
    use sudoku::present::{Presenter, Update};
    let fonts = fonts();
    let (w, h) = (layout::physical_w() as usize, layout::physical_h() as usize);
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let mut d = Driver::new(141);
        let mut p = Presenter::new();
        p.use_pen_region = true;
        let mut fb = vec![0u8; w * h * 3];
        let mut updates: Vec<Update> = Vec::new();
        for _ in 0..30 {
            d.now += 30;
            d.app.tick(d.now);
            p.present(&mut d.app, &fonts, &mut fb, d.now, |u| updates.push(u));
        }
        p.take_region_change();
        let (given, _) = first_number(&d.app.game);
        let (x, y) = micro_center(given, 5);
        let before = fb.clone();
        let screen = draw_app(&d.app, &fonts);
        updates.clear();
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        assert!(d.app.live_stroke.is_none(), "INP-22: {what}");
        assert_eq!(differences(&draw_app(&d.app, &fonts), &screen), vec![], "INP-22: {what}: the pixels of the press");
        p.present(&mut d.app, &fonts, &mut fb, d.now, |u| updates.push(u));
        for k in 1..5 {
            d.send(Input::PenMove { x: x + 40.0 * k as f32, y: y + 40.0 * k as f32 });
            assert_eq!(differences(&draw_app(&d.app, &fonts), &screen), vec![], "INP-22: {what}: the pixels of the stroke");
            p.present(&mut d.app, &fonts, &mut fb, d.now, |u| updates.push(u));
            assert_eq!(p.take_region_change(), None, "INP-22: {what}: the pen area starts on a filled cell");
        }
        assert!(fb == before, "INP-22: {what}: the framebuffer changed");
        assert_eq!(updates, vec![], "INP-22: {what}: an update");
        d.send(Input::PenUp { x: x + 160.0, y: y + 160.0 });
        d.wait(WRITING_IDLE_MS);
        p.present(&mut d.app, &fonts, &mut fb, d.now, |u| updates.push(u));

        // The other side of the rule: a stroke from an empty cell shows ink and starts the pen area.
        let cell = empty_cell(&d.app.game);
        let (x, y) = micro_center(cell, 5);
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        d.send(Input::PenMove { x: x + 60.0, y: y + 60.0 });
        assert_ne!(differences(&draw_app(&d.app, &fonts), &screen), vec![], "INP-22: {what}: no ink on an empty cell");
        p.present(&mut d.app, &fonts, &mut fb, d.now, |u| updates.push(u));
        assert!(p.take_region_change().is_some_and(|r| r.is_some()), "INP-2: {what}: the pen area starts");
    }
}

/// True if each pixel of the cell in `fb` has the same value as in `want`.
fn cell_same(fb: &[u8], want: &[u8], cell: Cell) -> bool {
    let w = layout::physical_w() as usize;
    let (cx, cy) = layout::cell_origin(cell);
    let (x0, y0, pw, ph) = layout::physical_rect((cx, cy, cx + cell_size() - 1, cy + cell_size() - 1));
    let (x0, y0, pw, ph) = (x0 as usize, y0 as usize, pw as usize, ph as usize);
    (y0..y0 + ph).all(|y| fb[(y * w + x0) * 3..(y * w + x0 + pw) * 3] == want[(y * w + x0) * 3..(y * w + x0 + pw) * 3])
}

#[test]
fn the_move_of_a_highlight_and_a_read_under_a_highlight_go_in_one_redraw() {
    // HLT-9, HLT-2, HLT-3, INP-5, INP-16: the real output (`present.rs`) in all layouts. A pen press does
    // not change the pixels of the highlight. A tap on a different number moves the highlight in one
    // redraw. The highlight stays during the ink, the pause and the read, and the number of the read
    // comes in one redraw.
    use sudoku::present::Presenter;
    let fonts = fonts();
    let (w, h) = (layout::physical_w() as usize, layout::physical_h() as usize);
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let mut d = Driver::new(142);
        let mut p = Presenter::new();
        p.use_pen_region = true;
        p.set_wave_ms(0);
        let mut fb = vec![0u8; w * h * 3];
        let settle = |d: &mut Driver, p: &mut Presenter, fb: &mut Vec<u8>| {
            for _ in 0..60 {
                d.now += 30;
                d.app.tick(d.now);
                p.present(&mut d.app, &fonts, fb, d.now, |_| {});
            }
        };
        settle(&mut d, &mut p, &mut fb);
        let (given, v) = first_number(&d.app.game);
        let other = cells().find(|&c| d.app.game.is_given(c) && d.app.game.value_at(c) != v).unwrap();
        let w_digit = d.app.game.value_at(other);
        let tap = |d: &mut Driver, cell: Cell, digit: u8, p: &mut Presenter, fb: &mut Vec<u8>| {
            let (x, y) = micro_center(cell, digit);
            d.send(Input::PenDown { x, y, tool: Tool::Pen });
            p.present(&mut d.app, &fonts, fb, d.now, |_| {});
            let at_press = fb.clone();
            d.send(Input::PenUp { x, y });
            at_press
        };

        // A different number. The press has no effect on the framebuffer. The two cells change together.
        tap(&mut d, given, 5, &mut p, &mut fb);
        settle(&mut d, &mut p, &mut fb);
        let highlighted = fb.clone();
        let at_press = tap(&mut d, other, 5, &mut p, &mut fb);
        assert!(at_press == highlighted, "HLT-9: {what}: the press on a different number changed the framebuffer");
        p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
        assert_eq!(d.app.ui.highlight, Highlight::Number(w_digit), "{what}");
        let one_present = fb.clone();
        settle(&mut d, &mut p, &mut fb);
        assert!(one_present == fb, "HLT-9: {what}: a tap needs a second redraw");
        assert!(!cell_same(&fb, &highlighted, given), "HLT-3: {what}: the old cell does not change");
        assert!(!cell_same(&fb, &highlighted, other), "HLT-3: {what}: the new cell does not change");

        // Writing. The highlight stays on the screen during the ink, the pause and the read (HLT-2). The read
        // shows the number in one redraw.
        let cell = empty_cell(&d.app.game);
        let highlighted = fb.clone();
        let digit = d.app.game.solution[cell.0 as usize][cell.1 as usize];
        for s in digit_ink(cell, digit) {
            d.send(Input::PenDown { x: s[0].0, y: s[0].1, tool: Tool::Pen });
            p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
            for q in &s[1..] {
                d.send(Input::PenMove { x: q.0, y: q.1 });
                p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
            }
            let last = s[s.len() - 1];
            d.send(Input::PenUp { x: last.0, y: last.1 });
            p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
        }
        let lift = d.now;
        assert!(cell_same(&fb, &highlighted, other), "HLT-9: {what}: the highlight must stay during the ink");
        // The time goes until 1 ms before the read.
        d.now = lift + RECOGNITION_PAUSE_MS - 1;
        d.app.tick(d.now);
        p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
        assert!(d.app.ui.highlight.digit().is_some() && cell_same(&fb, &highlighted, other), "HLT-9: {what}: the highlight must stay until the read");
        // After the read, the first framebuffer with a change of the cell has the number.
        let inked = fb.clone();
        let mut with_number = None;
        for _ in 0..60 {
            d.now += 10;
            d.app.tick(d.now);
            p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
            if !cell_same(&fb, &inked, cell) {
                with_number = Some(fb.clone());
                break;
            }
        }
        let with_number = with_number.expect("INP-5: the number does not come to the framebuffer");
        assert_eq!(d.app.game.value_at(cell), digit, "{what}");
        assert_eq!(d.app.ui.highlight, Highlight::Number(w_digit), "HLT-2, HLT-7: {what}: the read changed the highlight");
        assert!(cell_same(&with_number, &highlighted, other), "HLT-2: {what}: the read changed the highlight on the screen");
        settle(&mut d, &mut p, &mut fb);
        assert!(cell_same(&with_number, &fb, cell), "HLT-9: {what}: the number comes in a second redraw");
        assert!(cell_same(&with_number, &fb, other), "HLT-2: {what}: the highlight changes in a second redraw");
    }
}

#[test]
fn a_highlight_stays_through_a_mark_an_x_a_question_mark_a_number_and_a_stroke_on_a_filled_cell() {
    // HLT-2, HLT-7, HLT-9, INP-7, MRK-12, BRD-7, owner decision 2026-11-17: the real output (`present.rs`) in
    // all layouts. With a highlight of the digit w: a stroke that starts on a cell of w changes no pixel,
    // also after the writing timer. A pen tap on an empty cell shows a mark or an x, and ink shows a "?" or
    // the number w. Each result comes in one redraw, and the cells of w keep the highlight on the screen.
    // The new number w also shows the highlight color (the highlight is by digit).
    use sudoku::present::Presenter;
    let fonts = fonts();
    let (w, h) = (layout::physical_w() as usize, layout::physical_h() as usize);
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let mut d = Driver::new(143);
        d.app.settings.color_highlight = Color::Orange;
        d.app.settings.auto_hide_on = true;
        let mut p = Presenter::new();
        p.use_pen_region = true;
        p.set_wave_ms(0);
        let mut fb = vec![0u8; w * h * 3];
        let settle = |d: &mut Driver, p: &mut Presenter, fb: &mut Vec<u8>| {
            for _ in 0..60 {
                d.now += 30;
                d.app.tick(d.now);
                p.present(&mut d.app, &fonts, fb, d.now, |_| {});
            }
        };
        settle(&mut d, &mut p, &mut fb);
        let (number, v) = first_number(&d.app.game);
        d.tap_micro(number, 5);
        settle(&mut d, &mut p, &mut fb);
        assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-3: {what}");
        let highlighted_cells: Vec<Cell> = cells().filter(|&c| d.app.game.value_at(c) == v).collect();
        // The cells of v keep their pixels, and the highlight stays in the state.
        let assert_kept = |d: &Driver, fb: &[u8], before: &[u8], why: &str| {
            assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-2, HLT-7: {what}: {why} changed the highlight");
            for &c in &highlighted_cells {
                assert!(cell_same(fb, before, c), "HLT-2: {what}: {why} changed the highlight of {c:?} on the screen");
            }
        };
        // The first framebuffer with a change of `cell` already has the full result: a second redraw does
        // not change the cell.
        let one_redraw = |d: &mut Driver, p: &mut Presenter, fb: &mut Vec<u8>, before: &[u8], cell: Cell, why: &str| {
            let mut first = None;
            for _ in 0..80 {
                d.now += 10;
                d.app.tick(d.now);
                p.present(&mut d.app, &fonts, fb, d.now, |_| {});
                if !cell_same(fb, before, cell) {
                    first = Some(fb.clone());
                    break;
                }
            }
            let first = first.unwrap_or_else(|| panic!("{what}: {why} does not come to the framebuffer"));
            for _ in 0..10 {
                d.now += 10;
                d.app.tick(d.now);
                p.present(&mut d.app, &fonts, fb, d.now, |_| {});
            }
            assert!(cell_same(&first, fb, cell), "HLT-9: {what}: {why} comes in a second redraw");
        };

        // INP-7: a stroke that starts on a cell of v. No pixel changes, also after the writing timer.
        let before = fb.clone();
        let (x, y) = micro_center(number, 5);
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
        for k in 1..5 {
            d.send(Input::PenMove { x: x + 40.0 * k as f32, y: y + 40.0 * k as f32 });
            p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
        }
        d.send(Input::PenUp { x: x + 160.0, y: y + 160.0 });
        p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
        assert!(fb == before, "INP-7, HLT-2: {what}: the stroke from a filled cell changed the framebuffer");
        d.wait(WRITING_IDLE_MS + 100);
        settle(&mut d, &mut p, &mut fb);
        assert!(fb == before, "INP-7, HLT-9: {what}: the framebuffer changed after the writing timer");
        assert_kept(&d, &fb, &before, "the stroke from a filled cell");

        // A pen tap on an empty cell adds a mark.
        let digit = (1..=9u8).find(|&m| m != v && cells().any(|c| !d.app.game.is_filled(c) && !peer_has(&d.app.game, c, m))).unwrap();
        let cell = free_cell(&d.app, &[digit]);
        let before = fb.clone();
        d.tap_micro(cell, digit);
        assert!(d.app.game.marks[cell.0 as usize][cell.1 as usize] & mark_bit(digit) != 0, "MRK-1: {what}: no mark");
        one_redraw(&mut d, &mut p, &mut fb, &before, cell, "the mark");
        assert_kept(&d, &fb, &before, "a tap on an empty cell");

        // MRK-12: a refused tap shows the x with the highlight.
        let (cell, digit) = refused_pair(&d.app.game);
        let before = fb.clone();
        d.tap_micro(cell, digit);
        assert!(d.app.ui.refused.is_some(), "MRK-7: {what}: no x");
        one_redraw(&mut d, &mut p, &mut fb, &before, cell, "the x");
        assert!(d.app.ui.refused.is_some(), "MRK-14: {what}: the x went before its time");
        assert_kept(&d, &fb, &before, "a refused tap");
        d.wait(OVERLAY_MS);
        settle(&mut d, &mut p, &mut fb);
        assert!(d.app.ui.refused.is_none(), "MRK-14: {what}");

        // Ink that the app does not read as a number shows a "?" with the highlight.
        let cell = empty_cell(&d.app.game);
        let before = fb.clone();
        d.write_strokes(&scribble_ink(cell));
        d.wait(d.app.pause_ms + 10);
        assert!(d.app.ui.question.is_some_and(|(q, _)| q == cell), "QST-1: {what}: no \"?\"");
        p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
        assert!(!cell_same(&fb, &before, cell), "QST-1: {what}: the \"?\" does not show");
        assert_kept(&d, &fb, &before, "a \"?\"");
        d.wait(OVERLAY_MS);
        settle(&mut d, &mut p, &mut fb);

        // Ink of v in an empty cell where v is correct: the number shows in one redraw with the highlight
        // color, and the other cells of v keep it.
        let cell = cells().find(|&c| !d.app.game.is_filled(c) && d.app.game.solution[c.0 as usize][c.1 as usize] == v).unwrap();
        let before = fb.clone();
        d.write_strokes(&digit_ink(cell, v));
        // The time goes until 1 ms before the read.
        d.wait(d.app.pause_ms - 1);
        p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
        assert!(d.app.ui.pending_ink.is_some(), "INP-5: {what}: the read came before the end of the pause");
        assert_kept(&d, &fb, &before, "the ink");
        let inked = fb.clone();
        one_redraw(&mut d, &mut p, &mut fb, &inked, cell, "the number");
        assert_eq!(d.app.game.value_at(cell), v, "INP-5: {what}: the app did not read {v}");
        assert_kept(&d, &fb, &before, "the read of the ink");
        let (cx, cy) = layout::cell_origin(cell);
        assert_eq!(rgb_at(&draw_app(&d.app, &fonts), cx + 8, cy + 8), palette_rgb(Color::Orange), "HLT-2, BRD-7: {what}: the new number {v} has no highlight");
    }
}

// ---- MRK-19, INP-25, NAV-20: all drawings are crisp (no anti-aliasing).

/// The offset of the anchor point of a pencil mark from the cell origin on each axis, and the offset
/// of its baseline from the anchor point (§15, MRK-1).
const MARK_POS: [f32; 3] = [24.0, 74.0, 122.0];
const MARK_BASELINE: f32 = 11.0;

/// The quantity of pixels in the area (x1 and y1 not included) with an intermediate value: a gray
/// that is lighter than the darkest pixel and darker than the lightest pixel of the area. A drawing
/// with anti-aliasing has these pixels at its edges.
fn intermediate(pm: &Pixmap, r: Rect) -> usize {
    let px: Vec<[u8; 3]> = (r.y0..r.y1).flat_map(|y| (r.x0..r.x1).map(move |x| (x, y))).map(|(x, y)| rgb_at(pm, x, y)).collect();
    let lo = px.iter().map(|p| p[0]).min().unwrap();
    let hi = px.iter().map(|p| p[0]).max().unwrap();
    px.iter().filter(|p| p[0] == p[1] && p[1] == p[2] && p[0] > lo && p[0] < hi).count()
}

/// The area of a cell without its lines (BRD-6) and without the micro-cell lines at its edges.
fn cell_inside(cell: Cell) -> Rect {
    let (x, y) = layout::cell_origin(cell);
    Rect::new(x + 4, y + 4, x + cell_size() - 4, y + cell_size() - 4)
}

/// The distance from the pixel center (x, y) to a polyline. One point, or two points that are the
/// same, is a dot.
fn to_polyline(x: i32, y: i32, pts: &[(f32, f32)]) -> f32 {
    let (px, py) = (x as f32, y as f32);
    if pts.len() == 1 {
        return (px - pts[0].0).hypot(py - pts[0].1);
    }
    pts.windows(2)
        .map(|w| if w[0] == w[1] { (px - w[0].0).hypot(py - w[0].1) } else { to_segment(px, py, w[0], w[1]) })
        .fold(f32::MAX, f32::min)
}

#[test]
fn the_marks_and_the_x_are_crisp_in_all_layouts_and_with_each_grid() {
    // MRK-19, MRK-13, NAV-19, MRK-1, §15: each empty cell of the board has all its free digits as
    // marks, and one cell has an x. In the four layouts, with the micro-cell lines of the default gray,
    // of the darkest gray (gray40) and with `micro_line = None`: each pixel of the board is gray15 or
    // the pixel of the same board with no marks and no x. The geometry does not change: the pixels are
    // those of the crisp digits (Regular 31 px gray15) at the anchor points of MRK-1 and of the crisp x.
    let fonts = fonts();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        for line in [LineGray::default(), LineGray::Gray40, LineGray::None] {
            let what = format!("{o:?}, right-handed {right_handed}, {line:?}");
            let mut app = reference::app(&fonts);
            app.game = reference::sample_game();
            app.settings.micro_line = line;
            for c in cells() {
                app.game.marks[c.0 as usize][c.1 as usize] = 0;
            }
            let plain = draw_app(&app, &fonts);
            let all: u16 = (1..=9u8).fold(0, |m, v| m | mark_bit(v));
            let empty: Vec<Cell> = cells().filter(|&c| !app.game.is_filled(c)).collect();
            for &c in &empty {
                app.game.marks[c.0 as usize][c.1 as usize] = all;
            }
            let (xcell, xdigit) = refused_spot(&app.game, |_, _| true);
            app.ui.refused = Some((xcell, xdigit, 0));
            let with = draw_app(&app, &fonts);

            let changed = differences(&plain, &with);
            assert!(changed.len() > 1000, "{what}: the marks do not show");
            for &(x, y) in &changed {
                assert_eq!(rgb_at(&with, x, y), gray(15), "MRK-19, NAV-19: {what}: the pixel ({x}, {y}) is not gray15");
                assert!(empty.iter().any(|&c| { let (cx, cy) = layout::cell_origin(c); x >= cx && x < cx + cell_size() && y >= cy && y < cy + cell_size() }), "MRK-19: {what}: the pixel ({x}, {y}) is not in an empty cell");
            }

            // The same pixels from the crisp drawings at the documented positions.
            let mut want = plain.clone();
            let mut c = Canvas::new(&mut want, &fonts);
            for &cell in &empty {
                let (x, y) = layout::cell_origin(cell);
                let visible = app.game.visible_marks(cell, app.settings.auto_hide_on);
                for digit in (1..=9u8).filter(|&v| visible & mark_bit(v) != 0) {
                    let i = digit as usize - 1;
                    let (mx, my) = (x as f32 + MARK_POS[i % 3], y as f32 + MARK_POS[i / 3] + MARK_BASELINE);
                    c.text(Weight::Regular, 31.0, mx, my, Anchor::Middle, &digit.to_string(), gray(15));
                }
            }
            let (fx, fy) = x_center(board_origin(o), xcell, xdigit);
            c.line(fx - X_HALF, fy - X_HALF, fx + X_HALF, fy + X_HALF, X_WIDTH, gray(15));
            c.line(fx - X_HALF, fy + X_HALF, fx + X_HALF, fy - X_HALF, X_WIDTH, gray(15));
            assert_eq!(differences(&want, &with), vec![], "MRK-19: {what}: not the crisp marks and x at their positions");
            // The x is in its micro-cell, the micro-cell lines stay.
            assert_grid(&with, xcell, line, &what);
        }
    }
}

/// INP-25: `with` is `before` with only the ink of `strokes`: each changed pixel is black, it is near
/// a stroke, and each pixel well inside a stroke is black.
fn assert_crisp_ink(before: &Pixmap, with: &Pixmap, strokes: &[Vec<(f32, f32)>], what: &str) {
    let changed = differences(before, with);
    assert!(!changed.is_empty(), "{what}: the ink does not show");
    // The radius of the ink: 2.5 px, with the extra stroke width of the drawing.
    let radius = 2.5 + 0.125;
    for &(x, y) in &changed {
        assert_eq!(rgb_at(with, x, y), BLACK, "INP-25: {what}: the pixel ({x}, {y}) of the ink is not black");
        let d = strokes.iter().map(|s| to_polyline(x, y, s)).fold(f32::MAX, f32::min);
        assert!(d < radius + PIXEL_HALF_DIAGONAL, "INP-25: {what}: the pixel ({x}, {y}) is away from the ink");
    }
    for s in strokes {
        let (x0, y0, x1, y1) = s.iter().fold((i32::MAX, i32::MAX, i32::MIN, i32::MIN), |(a, b, c, d), &(x, y)| (a.min(x as i32), b.min(y as i32), c.max(x as i32), d.max(y as i32)));
        for y in y0 - 6..=y1 + 6 {
            for x in x0 - 6..=x1 + 6 {
                let p = rgb_at(with, x, y);
                assert!(p == BLACK || p == rgb_at(before, x, y), "INP-25: {what}: the pixel ({x}, {y}) is {p:?}, not black and not the pixel under the ink");
                if to_polyline(x, y, s) <= 2.5 - PIXEL_HALF_DIAGONAL {
                    assert_eq!(p, BLACK, "INP-25: {what}: the pixel ({x}, {y}) is in the ink");
                }
            }
        }
    }
}

#[test]
fn the_ink_is_crisp_also_over_a_filled_cell_in_all_layouts() {
    // INP-25, INP-22, §15: a stroke that starts in an empty cell and crosses a filled cell, while the
    // pen writes and after the lift, and the dot of a tap at the press. Each pixel of the ink is black
    // or the pixel under it, in the four layouts.
    let fonts = fonts();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let mut d = Driver::new(90);
        let a = cells().find(|&(r, c)| c < 8 && !d.app.game.is_filled((r, c)) && d.app.game.is_filled((r, c + 1))).expect("an empty cell next to a filled cell");
        let (ax, ay) = exact_center(Rect::new(layout::cell_origin(a).0, layout::cell_origin(a).1, layout::cell_origin(a).0 + cell_size(), layout::cell_origin(a).1 + cell_size()));
        // From the empty cell into the filled cell at its right, down, and back: the points are not
        // on whole pixels.
        let mut stroke: Vec<(f32, f32)> = (0..16).map(|i| (ax + 0.3 + i as f32 * 10.0, ay + 0.6 + i as f32 * 1.7)).collect();
        let (lx, ly) = *stroke.last().unwrap();
        stroke.extend((1..6).map(|i| (lx - i as f32 * 7.0, ly + i as f32 * 9.0)));

        d.send(Input::PenDown { x: stroke[0].0, y: stroke[0].1, tool: Tool::Pen });
        assert_crisp_ink(&draw_app(&without_ink(&d), &fonts), &draw_app(&d.app, &fonts), &[stroke[..1].to_vec()], &format!("{what}: the dot at the press"));
        for p in &stroke[1..] {
            d.send(Input::PenMove { x: p.0, y: p.1 });
        }
        assert!(d.app.live_stroke.is_some(), "{what}: the stroke is live");
        assert_crisp_ink(&draw_app(&without_ink(&d), &fonts), &draw_app(&d.app, &fonts), &[stroke.clone()], &format!("{what}: the live stroke"));
        let last = *stroke.last().unwrap();
        d.send(Input::PenUp { x: last.0, y: last.1 });
        assert_eq!(d.app.ui.pending_ink.as_ref().map(|i| i.cell), Some(a), "INP-22: {what}: the ink waits in the cell where it starts");
        // A dot: one point in the same cell, a second stroke of the same ink.
        let dot = (ax - 30.4, ay - 40.7);
        d.send(Input::PenDown { x: dot.0, y: dot.1, tool: Tool::Pen });
        d.send(Input::PenUp { x: dot.0, y: dot.1 });
        let strokes: Vec<Vec<(f32, f32)>> = d.app.ui.pending_ink.as_ref().unwrap().strokes.iter().map(|s| s.to_vec()).collect();
        assert_eq!(strokes.len(), 2, "{what}: the stroke and the dot wait");
        assert_crisp_ink(&draw_app(&without_ink(&d), &fonts), &draw_app(&d.app, &fonts), &strokes, &format!("{what}: the waiting ink"));
    }
}

#[test]
fn each_drawing_of_the_canvas_is_crisp() {
    // NAV-20: a text in the two weights, a line, a circle with a fill and a border, and the ink. Each
    // pixel is the color of the drawing or white (the pixel under it): no intermediate value.
    let fonts = fonts();
    let mut pm = Pixmap::new(600, 200).unwrap();
    let mut c = Canvas::new(&mut pm, &fonts);
    c.clear();
    let area = |x: i32| Rect::new(x - 50, 0, x + 50, 200);
    c.text(Weight::Regular, 100.0, 50.0, 150.0, Anchor::Middle, "8", BLACK);
    c.text(Weight::Medium, 100.0, 150.0, 150.0, Anchor::Middle, "?", sudoku::render::SECONDARY);
    c.line(205.3, 10.7, 290.1, 180.4, 3.0, gray(15));
    c.circle(350.4, 100.6, 33.3, Some(BLACK), Some((gray(15), 3.0)));
    c.ink(&[(410.2, 20.3), (490.7, 170.9)]);
    c.circle(550.4, 100.6, 33.3, None, Some((BLACK, 5.0)));
    drop(c);
    for (x, what) in [(50, "the Regular text"), (150, "the Medium text"), (250, "the line"), (350, "the circle"), (450, "the ink"), (550, "the circle border")] {
        let r = area(x);
        let mut colors = std::collections::HashSet::new();
        for y in r.y0..r.y1 {
            for x in r.x0..r.x1 {
                colors.insert(rgb_at(&pm, x, y));
            }
        }
        let max = if x == 350 { 3 } else { 2 };
        assert!(colors.len() <= max && colors.len() >= 2, "NAV-20: {what} has the colors {colors:?}");
    }
}

#[test]
fn numbers_question_marks_and_panels_are_crisp_in_the_first_frame_and_in_a_redraw() {
    // NAV-20, INP-25, MRK-19: the real output (`present.rs`). The first frame (a full drawing in
    // stripes on the drawing threads) and each retained redraw after a mark, an x, ink and a "?" show
    // the numbers, the "?", the ink and the text of a panel with no anti-aliasing. At the end, the frame is the same as a full drawing on a new thread.
    use sudoku::present::Presenter;
    let fonts = fonts();
    let (w, h) = (layout::physical_w() as usize, layout::physical_h() as usize);
    let mut d = Driver::new(91);
    let mut p = Presenter::new();
    let mut fb = vec![0u8; w * h * 3];
    let settle = |d: &mut Driver, p: &mut Presenter, fb: &mut Vec<u8>| {
        for _ in 0..12 {
            d.now += 30;
            d.app.tick(d.now);
            p.present(&mut d.app, &fonts, fb, d.now, |_| {});
        }
    };
    let given = given_cell(&d.app.game);
    let check_number = |p: &Presenter, what: &str| {
        assert_eq!(intermediate(p.frame(), cell_inside(given)), 0, "NAV-20: {what}: the number of {given:?} has anti-aliasing");
    };
    p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
    check_number(&p, "the first frame");

    // A mark and an x.
    let m = empty_cell(&d.app.game);
    let free = (1..=9u8).find(|&v| peer_numbers(&d.app.game, m) & mark_bit(v) == 0).unwrap();
    d.tap_micro(m, free);
    assert_ne!(d.app.game.marks_at(m), 0);
    let (xc, xd) = refused_spot(&d.app.game, |_, _| true);
    d.tap_micro(xc, xd);
    assert!(d.app.ui.refused.is_some());
    p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
    check_number(&p, "the redraw with a mark and an x");
    // The end of the x (MRK-14), thus only the ink changes the frame below.
    d.wait(OVERLAY_MS);
    assert_eq!(d.app.ui.refused, None);
    settle(&mut d, &mut p, &mut fb);

    // Ink that the presenter draws alone (crisp), then the "?" in a redraw.
    let q = cells().find(|&c| !d.app.game.is_filled(c) && c != m && c != xc).unwrap();
    let before = p.frame().clone();
    let ink = scribble_ink(q);
    for s in &ink {
        d.send(Input::PenDown { x: s[0].0, y: s[0].1, tool: Tool::Pen });
        p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
        for pt in &s[1..] {
            d.send(Input::PenMove { x: pt.0, y: pt.1 });
            p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
        }
        let last = s[s.len() - 1];
        d.send(Input::PenUp { x: last.0, y: last.1 });
        p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
    }
    let board = Rect::new(layout::cell_origin((0, 0)).0, layout::cell_origin((0, 0)).1, layout::cell_origin((8, 8)).0 + cell_size(), layout::cell_origin((8, 8)).1 + cell_size());
    let mut ink_pixels = 0;
    for (x, y) in differences(&before, p.frame()) {
        if x >= board.x0 && x < board.x1 && y >= board.y0 && y < board.y1 {
            assert_eq!(rgb_at(p.frame(), x, y), BLACK, "INP-25: the pixel ({x}, {y}) of the ink in the frame");
            ink_pixels += 1;
        }
    }
    assert!(ink_pixels > 100, "INP-25: the ink is not in the frame");
    check_number(&p, "after the ink");
    d.wait(d.app.pause_ms + 50);
    assert_eq!(d.app.ui.question.map(|q| q.0), Some(q), "QST-1: the scribble gives a \"?\"");
    p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
    // The "?" (gray25) on the white cell with the pattern of the micro-cell lines (gray15): no other
    // color. 8 px from the borders: away from the thick lines (13 px) of the box borders.
    let r = Rect::new(cell_inside(q).x0 + 4, cell_inside(q).y0 + 4, cell_inside(q).x1 - 4, cell_inside(q).y1 - 4);
    let seen: std::collections::BTreeSet<[u8; 3]> = (r.y0..r.y1).flat_map(|y| (r.x0..r.x1).map(move |x| (x, y))).map(|(x, y)| rgb_at(p.frame(), x, y)).collect();
    let allowed = [[255, 255, 255], sudoku::render::SECONDARY, gray(15)];
    assert!(seen.contains(&sudoku::render::SECONDARY) && seen.iter().all(|c| allowed.contains(c)), "NAV-20: the \"?\" has the colors {seen:?}");
    check_number(&p, "the redraw with the \"?\"");
    settle(&mut d, &mut p, &mut fb);

    // The Settings panel: its text.
    d.button(Button::Menu);
    d.button(Button::Settings);
    assert_eq!(d.app.ui.menu.panel(), Some(Panel::Settings));
    settle(&mut d, &mut p, &mut fb);
    let (x0, x1) = documented_settings_x();
    let y0 = documented_settings_row_y(0);
    let r = Rect::new(x0 + 4, y0 + 4, x1 - 4, y0 + 108);
    let seen: std::collections::BTreeSet<[u8; 3]> = (r.y0..r.y1).flat_map(|y| (r.x0..r.x1).map(move |x| (x, y))).map(|(x, y)| rgb_at(p.frame(), x, y)).collect();
    assert!(seen.len() <= 4, "NAV-20: the first row of the Settings panel has the colors {seen:?}");
    check_number(&p, "the redraw with the panel");

    // The frame of the redraws is the same as a full drawing on a new thread (no tiles in its cache).
    let frame = p.frame().clone();
    let (game, settings, ui) = (d.app.game.clone(), d.app.settings.clone(), d.app.ui.clone());
    let fresh = std::thread::spawn(move || {
        let mut app = new_app(91);
        (app.game, app.settings, app.ui) = (game, settings, ui);
        draw_app(&app, &common::fonts())
    })
    .join()
    .unwrap();
    assert_eq!(differences(&fresh, &frame), vec![], "NAV-20: the redraws and the first frame give different pixels");
}

// ---- BRD-9, BRD-10, BRD-11, COL-13, NAV-20: the dotted micro-cell lines and the crisp board lines.

/// COL-13: the pixel (x, y) of the disc of a gray swatch with the top left of the box of the disc at
/// `origin`: the pattern of the gray (`M[dy mod 4][dx mod 4]` from the origin) on white. None: white.
fn swatch_pixel(g: LineGray, origin: (i32, i32), x: i32, y: i32) -> [u8; 3] {
    match line_level(g) {
        Some(level) if dark(level, y - origin.1, x - origin.0) => gray(15),
        _ => WHITE_PX,
    }
}

/// An app with a board of empty cells only (no marks), in the current layout.
fn blank_board_app(fonts: &Fonts, g: LineGray) -> App {
    let mut app = reference::app(fonts);
    app.game = board_with(&[]);
    app.settings.micro_line = g;
    app
}

/// BRD-9, BRD-10, BRD-11: each pixel of the board and of 8 px around it is the pixel of the model, with
/// `filled(cell)` the background of a filled cell (None for an empty cell). For a filled cell, only the
/// pixels near its border are examined (not the number). Gives the quantity of examined pixels.
fn assert_board_model(pm: &Pixmap, origin: (i32, i32), g: LineGray, filled: impl Fn(Cell) -> Option<[u8; 3]>, what: &str) -> usize {
    let mut n = 0;
    for y in origin.1 - 8..origin.1 + BOARD_PX + 8 {
        for x in origin.0 - 8..origin.0 + BOARD_PX + 8 {
            let got = rgb_at(pm, x, y);
            let want = if on_board_line(origin, x, y) {
                BLACK
            } else if let Some((cell, dx, dy)) = cell_at(origin, x, y) {
                match filled(cell) {
                    None => grid_pixel(g, dx, dy),
                    Some(bg) => {
                        let edge = dx.min(dy).min(CELL_PX - 1 - dx).min(CELL_PX - 1 - dy);
                        if edge > 10 {
                            continue;
                        }
                        bg
                    }
                }
            } else {
                WHITE_PX
            };
            assert_eq!(got, want, "{what}: the pixel ({x}, {y})");
            n += 1;
        }
    }
    n
}

#[test]
fn the_pattern_has_the_documented_quantity_of_dots_for_each_gray() {
    // BRD-9, R§4.1: the model of the documents. The two directions use the columns 0 and 1 of the
    // matrix (0, 12, 3, 15 and 8, 4, 11, 7), thus each 2 x 4 px run has the same quantity of gray15 pixels
    // in the two directions and from each start position: 1, 1, 3, 3, 3, 4, 5, 5 of 8 for gray90 to gray40.
    // The app has the same matrix and gray15 dots.
    let mut column: Vec<u32> = (0..4).flat_map(|r| [PATTERN[r][0], PATTERN[r][1]]).collect();
    column.sort_unstable();
    assert_eq!(column, [0, 3, 4, 7, 8, 11, 12, 15], "BRD-9: the entries of the columns 0 and 1");
    let levels: Vec<u32> = LineGray::ALL.iter().filter_map(|&g| line_level(g)).collect();
    assert_eq!(levels, [230, 204, 179, 153, 140, 128, 115, 102], "R§15: the grays");
    for g in LineGray::ALL {
        for start in 0..4 {
            let count = |vertical: bool| {
                (start..start + 4)
                    .flat_map(|along| (0..2).map(move |across| (along, across)))
                    .filter(|&(along, across)| {
                        let (dx, dy) = if vertical { (49 + across, along) } else { (along, 49 + across) };
                        grid_pixel(g, dx, dy) == gray(15)
                    })
                    .count()
            };
            assert_eq!((count(true), count(false)), (dots_per_run(g), dots_per_run(g)), "BRD-9: {g:?}, the run from {start}");
        }
        assert_eq!(sudoku::render::line_rgb(g).map(|c| c[0] as u32), line_level(g), "COL-7: the value of {g:?}");
    }
    assert_eq!(sudoku::render::BAYER.map(|r| r.map(u32::from)), PATTERN, "BRD-9: the matrix of the app");
    assert_eq!(sudoku::render::LINE_DOT, gray(15), "BRD-9: the dots are gray15");
    assert_eq!(gray(15), [0x26, 0x26, 0x26], "R§15: gray15");
}

#[test]
fn each_pixel_of_an_empty_board_is_the_pattern_or_a_black_board_line_in_all_layouts() {
    // BRD-9, BRD-10, BRD-11, BRD-6, COL-7, NAV-19: a board of empty cells with no marks, in the four
    // layouts, with each of the 9 values of `micro_line`. Each pixel of the board and of 8 px around it
    // is exactly the model: black on a board line (13 px and 3 px, centered on the cell borders, over
    // the full board), the pattern of BRD-9 in the cells (from the first pixel of each line, the
    // orientation of the matrix, the union at the crossings, the pixels 49-50 and 98-99), else white.
    // Thus no pixel is gray40 or another gray, no pixel next to a line has an intermediate value, and
    // with None each pixel of a cell is white.
    let fonts = fonts();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let origin = board_origin(o);
        assert_eq!(layout::cell_origin((0, 0)), (origin.0 + BOX_LINE_PX, origin.1 + BOX_LINE_PX), "R§15: {o:?}");
        for g in LineGray::ALL {
            let what = format!("{o:?}, right-handed {right_handed}, {g:?}");
            let pm = draw_app(&blank_board_app(&fonts, g), &fonts);
            assert_board_model(&pm, origin, g, |_| None, &what);
            // BRD-9: the density of each 2x4 run of the drawn lines, in each cell, away from the board
            // lines and the crossings.
            for cell in cells() {
                assert_grid_at(&pm, cell, g, &[8, 20, 60, 61, 62, 63, 110, 135], &what);
            }
            // BRD-10: only white and gray15 in the cells.
            let mut seen = std::collections::BTreeSet::new();
            for cell in cells() {
                let (x, y) = layout::cell_origin(cell);
                for dy in 7..CELL_PX - 7 {
                    for dx in 7..CELL_PX - 7 {
                        seen.insert(rgb_at(&pm, x + dx, y + dy));
                    }
                }
            }
            let want: std::collections::BTreeSet<[u8; 3]> = if g == LineGray::None { [WHITE_PX].into() } else { [WHITE_PX, gray(15)].into() };
            assert_eq!(seen, want, "BRD-10: {what}: the values in the cells");
        }
    }
}

#[test]
fn the_crossings_of_the_micro_cell_lines_are_the_union_of_the_two_patterns() {
    // BRD-9: the 2x2 px squares where a vertical and a horizontal line cross, in cells at the corners,
    // at the center and at a box border, for each gray. A pixel of a crossing is gray15 exactly when the
    // vertical line (`M[dy mod 4][dx - o]`) or the horizontal line (`M[dx mod 4][dy - o]`) has a dot there.
    let fonts = fonts();
    for (o, right_handed) in [LAYOUTS[0], LAYOUTS[3]] {
        let _layout = InLayout::set(o, right_handed);
        for g in LineGray::ALL {
            let what = format!("{o:?}, right-handed {right_handed}, {g:?}");
            let pm = draw_app(&blank_board_app(&fonts, g), &fonts);
            let level = line_level(g);
            for cell in [(0u8, 0u8), (4, 4), (8, 8), (2, 6)] {
                let (x, y) = layout::cell_origin(cell);
                for &ox in &MICRO_LINES {
                    for &oy in &MICRO_LINES {
                        for (dx, dy) in [(ox, oy), (ox + 1, oy), (ox, oy + 1), (ox + 1, oy + 1)] {
                            let v = level.is_some_and(|l| dark(l, dy, dx - ox));
                            let h = level.is_some_and(|l| dark(l, dx, dy - oy));
                            let want = if v || h { gray(15) } else { WHITE_PX };
                            assert_eq!(rgb_at(&pm, x + dx, y + dy), want, "BRD-9: {what}: cell {cell:?}, the crossing pixel ({dx}, {dy})");
                        }
                    }
                }
            }
        }
    }
    // The fixture shows the union, not one of the two patterns: at the crossing of the vertical line 49
    // and the horizontal line 98 with gray40, the pixels (49, 98) and (50, 99) are dots of the vertical
    // line only (M[2][0] = 3, M[3][1] = 7), and (50, 98) and (49, 99) are dots of the horizontal line
    // only (M[2][0] = 3, M[1][1] = 4 for the horizontal line).
    let l = line_level(LineGray::Gray40).unwrap();
    let square = [(0, 0), (1, 0), (0, 1), (1, 1)];
    let only_v = square.iter().filter(|&&(a, b)| dark(l, 98 + b, a) && !dark(l, 49 + a, b)).count();
    let only_h = square.iter().filter(|&&(a, b)| !dark(l, 98 + b, a) && dark(l, 49 + a, b)).count();
    assert_eq!((only_v, only_h), (2, 2), "BRD-9: the fixture shows the union");
}

#[test]
fn the_board_lines_are_black_with_no_intermediate_pixel_next_to_them() {
    // BRD-11, BRD-9, BRD-7, NAV-20: the sample game with colored cells (the starting color, a
    // highlight, a clash), no marks, in the four layouts. Each pixel of a board line is black, and the
    // pixels next to a line (10 px on each side) are the background of a filled cell or the pattern of an
    // empty cell: no faint edge pixel (191) and no pixel of 143 at the ends of the border. Around the
    // board, the pixels are white.
    let fonts = fonts();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let origin = board_origin(o);
        let mut app = reference::app(&fonts);
        app.game = reference::sample_game();
        for c in cells() {
            app.game.marks[c.0 as usize][c.1 as usize] = 0;
        }
        app.settings.color_starting = Color::Gray;
        app.settings.color_highlight = Color::Blue;
        let (_, digit) = first_number(&app.game);
        app.ui.highlight = Highlight::Number(digit);
        let what = format!("{o:?}, right-handed {right_handed}");
        let pm = draw_app(&app, &fonts);
        let filled = |c: Cell| app.game.is_filled(c).then(|| model_background(&app, c));
        let n = assert_board_model(&pm, origin, app.settings.micro_line, filled, &what);
        assert!(n > 500_000, "{what}: the test examines the lines");
        // The literal positions of R§15 in portrait: the left border from x 125 to 131, the first
        // cell line from x 279 to 281, the right border from x 1487 to 1493.
        if o == layout::Orientation::Portrait {
            let y = origin.1 + model_cell_off(4) + 120;
            let runs: Vec<i32> = (110..1510).filter(|&x| rgb_at(&pm, x, y) == BLACK).collect();
            assert!(runs.starts_with(&(125..=131).collect::<Vec<_>>()), "BRD-11: {what}: the left border");
            assert!(runs.ends_with(&(1487..=1493).collect::<Vec<_>>()), "BRD-11: {what}: the right border");
            assert!((279..=281).all(|x| runs.contains(&x)) && !runs.contains(&278) && !runs.contains(&282), "BRD-11: {what}: the first cell line");
            for x in [124, 132, 278, 282, 1486, 1494] {
                assert_ne!(rgb_at(&pm, x, y), [191, 191, 191], "BRD-11: {what}: a faint edge pixel at x {x}");
            }
        }
    }
}

/// COL-13, NAV-17: the pixels of the dots of the Cell colors panel, for each selection of the Micro-cell
/// lines section. The disc of a gray item is the pattern of its gray on white (from the top left of the
/// box of the disc, 19 px left of and above its center), each pixel gray15 or white, with no other
/// value. The None dot is white. The selected item has its black box and its white ring, the other
/// items a black ring. The dots of the four color sections are their colors.
fn assert_swatches(pm: &Pixmap, x0: i32, selected: LineGray, what: &str) {
    for (i, g) in LineGray::ALL.into_iter().enumerate() {
        let cell = grid_cell(x0, 4, i as i32);
        let (cx, cy) = (cell.x0 + 56, cell.y0 + 30);
        let origin = (cx - 19, cy - 19);
        let what = format!("{what}, the item {g:?}");
        let mut dots = 0;
        for y in cy - 19..=cy + 19 {
            for x in cx - 19..=cx + 19 {
                let r2 = (x - cx).pow(2) + (y - cy).pow(2);
                let p = rgb_at(pm, x, y);
                if r2 < 16 * 16 {
                    assert_eq!(p, swatch_pixel(g, origin, x, y), "COL-13: {what}: the pixel ({x}, {y}) of the disc");
                    dots += (p == gray(15)) as usize;
                } else if r2 * 4 < 35 * 35 {
                    // The edge of the disc (radius 16 to 17.5): the pattern, or the anti-aliased inner edge of
                    // the ring (lighter than the dots).
                    assert!(p == swatch_pixel(g, origin, x, y) || p[0] > gray(15)[0], "COL-13: {what}: the pixel ({x}, {y}) is {p:?}");
                }
            }
        }
        // The disc has the density of the pattern: the disc uses all 16 entries of the matrix (the 4
        // columns), thus approximately the quantity of entries m with `m * 16 + 8 <= 255 - gray` per 16 px.
        let area = std::f32::consts::PI * 16.0 * 16.0;
        let entries = line_level(g).map_or(0, |l| PATTERN.iter().flatten().filter(|&&m| m * 16 + 8 <= 255 - l).count());
        let want = area * entries as f32 / 16.0;
        assert!((dots as f32 - want).abs() <= want * 0.15 + 2.0, "COL-13: {what}: {dots} dots, approximately {want}");
        let ring = rgb_at(pm, cx + 19, cy);
        let corner = rgb_at(pm, cell.x0 + 2, cell.y0 + 2);
        if g == selected {
            assert_eq!((corner, ring), (BLACK, WHITE_PX), "COL-2, COL-13: {what}: the black box and the white ring");
        } else {
            assert_eq!((corner, ring), (WHITE_PX, BLACK), "COL-13: {what}: no box and a black ring");
        }
    }
    for (s, section) in Section::ALL.into_iter().enumerate() {
        for (i, color) in Color::ALL.into_iter().enumerate() {
            let cell = grid_cell(x0, s as i32, i as i32);
            let (cx, cy) = (cell.x0 + 56, cell.y0 + 30);
            for y in cy - 15..=cy + 15 {
                for x in cx - 15..=cx + 15 {
                    if (x - cx).pow(2) + (y - cy).pow(2) < 15 * 15 {
                        assert_eq!(rgb_at(pm, x, y), palette_rgb(color), "COL-13: {what}, {section:?}, {color:?}: the dot of a color at ({x}, {y})");
                    }
                }
            }
        }
    }
}

#[test]
fn the_swatches_of_the_micro_cell_lines_section_show_the_pattern_of_their_gray() {
    // COL-13, COL-7, COL-2, NAV-17, R§10: the four layouts, each of the 9 items selected in turn (with a
    // tap). Each gray swatch shows the pattern of its gray inside the ring; None is a white dot; the
    // selected item has the black box and the white ring; the four color sections do not change.
    let fonts = fonts();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let (x0, _) = colors_x_range(o, right_handed);
        let mut d = colors_driver(132);
        for g in LineGray::ALL {
            let (x, y) = line_gray_point(g);
            d.finger_tap(x, y);
            assert_eq!(d.app.settings.micro_line, g, "COL-7");
            let what = format!("{o:?}, right-handed {right_handed}, {g:?} selected");
            assert_swatches(&draw_app(&d.app, &fonts), x0, g, &what);
        }
    }
}

#[test]
fn the_dots_of_the_swatches_are_the_dots_of_the_design_images() {
    // COL-13, R§17: the design images are exact. In portrait for a left-handed player, the gray15 pixels
    // inside each disc of the Micro-cell lines section (radius 17.5 px) are the same in the app and in
    // `images/pro/color-menu.png`, `color-menu-lines-90.png` and `color-menu-lines-40.png`. The selection
    // does not change the pattern, thus the test compares only the dots.
    let fonts = fonts();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let (x0, _) = colors_x_range(layout::Orientation::Portrait, false);
    let mut d = colors_driver(133);
    let pm = draw_app(&d.app, &fonts);
    d.app.redraw = false;
    for name in ["color-menu.png", "color-menu-lines-90.png", "color-menu-lines-40.png"] {
        let image = sudoku::render::decode_png(&std::fs::read(sudoku::reference::image_path(&root, name)).unwrap());
        for (i, g) in LineGray::ALL.into_iter().enumerate() {
            let cell = grid_cell(x0, 4, i as i32);
            let (cx, cy) = (cell.x0 + 56, cell.y0 + 30);
            let mut dots = 0;
            for y in cy - 18..=cy + 18 {
                for x in cx - 18..=cx + 18 {
                    if ((x - cx).pow(2) + (y - cy).pow(2)) * 4 < 35 * 35 {
                        let (a, b) = (rgb_at(&pm, x, y) == gray(15), rgb_at(&image, x, y) == gray(15));
                        assert_eq!(a, b, "COL-13: {name}, {g:?}: the pixel ({x}, {y})");
                        dots += a as usize;
                    }
                }
            }
            assert_eq!(dots > 0, g != LineGray::None, "COL-13: {name}, {g:?}: the dots");
        }
    }
}

#[test]
fn the_grid_is_the_same_in_the_first_frame_the_tile_cache_and_a_retained_redraw() {
    // NAV-20, BRD-9, BRD-10, COL-7: the real output (`present.rs`) in the four layouts. The first frame
    // (a full drawing in stripes on the drawing threads) shows the pattern of the model in each empty
    // cell. A change of the gray in the Cell colors panel, a mark and its removal (the tiles of the
    // cache) and the close of the panel go in retained redraws. After each step, the frame is the same as
    // a full drawing on a new thread (no tiles in its cache), and the empty cells show the model.
    use sudoku::present::Presenter;
    let fonts = fonts();
    let (w, h) = (layout::physical_w() as usize, layout::physical_h() as usize);
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let origin = board_origin(o);
        let mut d = Driver::new(92);
        let mut p = Presenter::new();
        let mut fb = vec![0u8; w * h * 3];
        let settle = |d: &mut Driver, p: &mut Presenter, fb: &mut Vec<u8>| {
            for _ in 0..12 {
                d.now += 30;
                d.app.tick(d.now);
                p.present(&mut d.app, &fonts, fb, d.now, |_| {});
            }
        };
        let check = |d: &Driver, p: &Presenter, step: &str| {
            let what = format!("{o:?}, right-handed {right_handed}, {step}");
            let (game, settings, ui) = (d.app.game.clone(), d.app.settings.clone(), d.app.ui.clone());
            let fresh = std::thread::spawn(move || {
                let _layout = InLayout::set(o, right_handed);
                let mut app = new_app(92);
                (app.game, app.settings, app.ui) = (game, settings, ui);
                draw_app(&app, &common::fonts())
            })
            .join()
            .unwrap();
            assert_eq!(differences(&fresh, p.frame()), vec![], "NAV-20: {what}: the frame is not the same as a full drawing");
            if d.app.ui.menu.panel().is_none() {
                let mut n = 0;
                for cell in cells().filter(|&c| !d.app.game.is_filled(c) && d.app.game.marks_at(c) == 0) {
                    let (x, y) = layout::cell_origin(cell);
                    for dy in 0..CELL_PX {
                        for dx in 0..CELL_PX {
                            if !on_board_line(origin, x + dx, y + dy) {
                                assert_eq!(rgb_at(p.frame(), x + dx, y + dy), grid_pixel(d.app.settings.micro_line, dx, dy), "BRD-9, BRD-10: {what}: cell {cell:?}, ({dx}, {dy})");
                                n += 1;
                            }
                        }
                    }
                }
                assert!(n > 0, "{what}: the board has empty cells");
            }
        };
        p.present(&mut d.app, &fonts, &mut fb, d.now, |_| {});
        check(&d, &p, "the first frame");

        for g in [LineGray::Gray40, LineGray::Gray70, LineGray::None, LineGray::Gray55] {
            d.button(Button::Menu);
            d.button(Button::Colors);
            let (x, y) = line_gray_point(g);
            d.finger_tap(x, y);
            assert_eq!(d.app.settings.micro_line, g, "COL-7");
            settle(&mut d, &mut p, &mut fb);
            check(&d, &p, &format!("the panel with {g:?}"));
            d.button(Button::Colors);
            assert_eq!(d.app.ui.menu.panel(), None);
            d.button(Button::Menu);
            settle(&mut d, &mut p, &mut fb);
            check(&d, &p, &format!("the board with {g:?}"));
        }

        // A mark and its removal: the cell gets a new tile, then the tile without the mark again.
        let m = empty_cell(&d.app.game);
        let free = (1..=9u8).find(|&v| peer_numbers(&d.app.game, m) & mark_bit(v) == 0).unwrap();
        d.tap_micro(m, free);
        assert_ne!(d.app.game.marks_at(m), 0);
        settle(&mut d, &mut p, &mut fb);
        check(&d, &p, "a mark");
        d.tap_micro(m, free);
        assert_eq!(d.app.game.marks_at(m), 0);
        settle(&mut d, &mut p, &mut fb);
        check(&d, &p, "the removal of the mark");
    }
}

// ---- HNT-10, HNT-11: the Hint button and the Hint panel.

/// The x range of the Hint panel in a layout, with the two ends included (HNT-11).
fn hint_x_range(o: layout::Orientation, right_handed: bool) -> (i32, i32) {
    match (o, right_handed) {
        (layout::Orientation::Portrait, false) => (1008, 1507),
        (layout::Orientation::Portrait, true) => (112, 611),
        (layout::Orientation::Landscape, false) => (1656, 2047),
        (layout::Orientation::Landscape, true) => (112, 503),
    }
}

#[test]
fn the_hint_panel_has_its_position_and_covers_no_button_in_all_layouts() {
    // HNT-11, HNT-1, NAV-8, NAV-21: in all layouts and in the three states. The panel starts at the
    // top of slot 1 (y 112), it is 198 px high (Available) or 236 px high (Clash, Incorrect), it
    // touches the toolbar, and it is on the screen. Out of the panel only the slot of the lightbulb
    // changes when it opens. In portrait it covers no cell. In landscape it covers only a part of the
    // cells of rows 1 and 2 of one edge column. No button is under it, and each button stays a button.
    use sudoku::game::HintState;
    let fonts = fonts();
    let mut incorrect = reference::hint_game(true);
    assert!(matches!(incorrect.request_hint(), sudoku::game::Hint::Incorrect(_)));
    let games = [(reference::hint_game(false), HintState::Available, 198), (incorrect, HintState::Incorrect, 236), (reference::sample_game(), HintState::Clash, 236)];
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let (x0, x1) = hint_x_range(o, right_handed);
        assert_eq!(x1 - x0 + 1, if o == layout::Orientation::Portrait { 500 } else { 392 });
        for (game, state, h) in &games {
            let what = format!("{o:?}, right-handed {right_handed}, {state:?}");
            assert_eq!(game.hint_state(), *state, "{what}");
            let p = layout::hint_panel(*state);
            assert_eq!((p.x0, p.x1 - 1, p.y0, p.y1 - 1), (x0, x1, 112, 112 + h - 1), "HNT-11: {what}");
            let touches = if right_handed { x0 == layout::tb_x() + layout::tb_slot() } else { x1 + 1 == layout::tb_x() };
            assert!(touches, "HNT-11: {what}: the panel does not touch the toolbar");
            let mut app = reference::app(&fonts);
            app.game = game.clone();
            app.ui.menu = Menu::Open(None);
            let without = draw_app(&app, &fonts);
            app.ui.menu = Menu::Open(Some(Panel::Hint));
            let with = draw_app(&app, &fonts);
            // NAV-8: the lightbulb is in top slot 1.
            let bulb = bulb_slot();
            for (x, y) in differences(&without, &with) {
                let inside = |r: Rect| x >= r.x0 && x < r.x1 && y >= r.y0 && y < r.y1;
                assert!(inside(p) || inside(bulb), "HNT-11: {what}: the pixel ({x}, {y}) is outside the panel");
            }
            assert_eq!(rgb_at(&with, bulb.x0 + 4, bulb.y0 + 4), [0, 0, 0], "NAV-8: {what}: the slot of the lightbulb is not black");
            for cell @ (r, c) in cells() {
                let (cx, cy) = layout::cell_origin(cell);
                let cr = Rect::new(cx, cy, cx + cell_size(), cy + cell_size());
                if cr.overlaps(&p) {
                    let edge = if right_handed { 0 } else { 8 };
                    assert!(o == layout::Orientation::Landscape && c == edge && r <= 1, "HNT-11: {what}: the panel covers the cell {cell:?}");
                }
            }
        }
        let p = layout::hint_panel(HintState::Clash);
        for b in [Button::Menu, Button::Hint, Button::Colors, Button::Settings, Button::Undo, Button::Redo, Button::Checkpoints, Button::Help, Button::Statistics, Button::NewGame, Button::Close] {
            let (cx, cy) = button_center(b);
            let (l, r, t, y1) = (cx - 55.5, cx + 55.5, cy - 55.5, cy + 55.5);
            let apart = r < p.x0 as f32 || l > (p.x1 - 1) as f32 || y1 < p.y0 as f32 || t > (p.y1 - 1) as f32;
            assert!(apart, "HNT-11: {o:?}, right-handed {right_handed}: the panel covers {b:?}");
            assert_eq!(layout::game_button(cx, cy, true), Some(b), "HNT-11: {o:?}, right-handed {right_handed}");
        }
    }
}

/// Top slot 1, the slot of the lightbulb (HNT-1), in the column of the toolbar of the current layout.
fn bulb_slot() -> Rect {
    let (x, s) = (layout::tb_x(), layout::tb_slot());
    Rect::new(x, s, x + s, 2 * s)
}

/// The pixels of the slot of the lightbulb that a hint count changes: the drawing with `hints` and the
/// drawing with 0 hints.
fn count_pixels(fonts: &Fonts, game: &Game, menu: Menu, hints: u32) -> (Vec<(i32, i32)>, Pixmap) {
    let mut app = reference::app(fonts);
    app.game = game.clone();
    app.ui.menu = menu;
    let zero = draw_app(&app, fonts);
    app.game.hints = hints;
    let pm = draw_app(&app, fonts);
    assert_eq!(app.game.hints, hints, "HNT-10: the game keeps the true count");
    (differences(&zero, &pm), pm)
}

#[test]
fn the_count_on_the_lightbulb_has_its_text_its_place_and_its_color() {
    // HNT-10: the count shows exactly when the menu is open and hints ≥ 1. Its text is the count up
    // to 99 and "99+" above 99. Each count stays 4 px or more inside slot 1 in all layouts. Its left
    // is 74 px and its top is 64 px from the origin of the slot (x 1582, y 176 in portrait,
    // left-handed). It is black, white while the Hint panel is open, and gray 70 on a complete game.
    let fonts = fonts();
    let game = reference::hint_game(false);
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let s = bulb_slot();
        // The menu is closed: no count.
        let (closed, _) = count_pixels(&fonts, &game, Menu::Closed, 5);
        assert!(closed.is_empty(), "HNT-10: {what}: a count shows with the menu closed");
        let mut texts = std::collections::HashMap::new();
        for hints in [1u32, 2, 9, 10, 99, 100, 101, 12345, u32::MAX] {
            let (changed, pm) = count_pixels(&fonts, &game, Menu::Open(None), hints);
            assert!(!changed.is_empty(), "HNT-10: {what}: no count for {hints}");
            for &(x, y) in &changed {
                assert!(x >= s.x0 + 4 && x < s.x1 - 4 && y >= s.y0 + 4 && y < s.y1 - 4, "HNT-10: {what}: {hints}: the pixel ({x}, {y}) is not 4 px inside the slot {s:?}");
            }
            let darkest = changed.iter().map(|&(x, y)| rgb_at(&pm, x, y)[0]).min().unwrap();
            assert_eq!(darkest, 0, "HNT-10: {what}: {hints}: the count is not black");
            let shape: Vec<(i32, i32, [u8; 3])> = changed.iter().map(|&(x, y)| (x - s.x0, y - s.y0, rgb_at(&pm, x, y))).collect();
            texts.insert(hints, shape);
            if hints == 2 && o == layout::Orientation::Portrait && !right_handed {
                let left = changed.iter().map(|p| p.0).min().unwrap() - s.x0;
                let top = changed.iter().map(|p| p.1).min().unwrap() - s.y0;
                // The left edge of the glyph can be 1 px after the start of the text (its side bearing).
                assert!((74..=75).contains(&left) && top == 64, "HNT-10: {what}: the count starts at ({left}, {top}) in the slot");
            }
        }
        // "99+" for each count above 99: the same pixels.
        assert_eq!(texts[&100], texts[&101], "HNT-10: {what}: 100 and 101");
        assert_eq!(texts[&100], texts[&12345], "HNT-10: {what}: 100 and 12345");
        assert_eq!(texts[&100], texts[&u32::MAX], "HNT-10: {what}: 100 and the largest count");
        assert_ne!(texts[&99], texts[&100], "HNT-10: {what}: 99 and 99+");
        // While the Hint panel is open, the count is white on the black slot.
        let (changed, pm) = count_pixels(&fonts, &game, Menu::Open(Some(Panel::Hint)), 2);
        assert!(!changed.is_empty(), "HNT-10: {what}: no count with the panel open");
        assert_eq!(changed.iter().map(|&(x, y)| rgb_at(&pm, x, y)[0]).max(), Some(255), "HNT-10: {what}: the count is not white");
        // On a complete game the count is gray 70, also with a different panel open. The result card
        // also shows the count (HNT-13): only the pixels of the slot are the count.
        for menu in [Menu::Open(None), Menu::Open(Some(Panel::Colors))] {
            let (changed, pm) = count_pixels(&fonts, &reference::completed_game(), menu, 3);
            let changed: Vec<(i32, i32)> = changed.into_iter().filter(|&(x, y)| x >= s.x0 && x < s.x1 && y >= s.y0 && y < s.y1).collect();
            assert!(!changed.is_empty(), "HNT-10: {what}: no count on a complete game ({menu:?})");
            let darkest = changed.iter().map(|&(x, y)| rgb_at(&pm, x, y)[0]).min().unwrap();
            assert_eq!(darkest, gray(70)[0], "HNT-10: {what}: the count on a complete game is not gray 70 ({menu:?})");
        }
    }
}
