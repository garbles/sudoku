//! Tests of the rules of INVARIANTS.md about input on the board: BRD-3, BRD-4, MRK-3, MRK-5, INP-4,
//! INP-10 (the state), INP-14, QST-3, NAV-2 and CLK-6 (the 5000 ms limit), the highlight (HLT-2 to HLT-9),
//! the hand touches and the ink (INP-2, INP-5, INP-7, INP-12, INP-15, INP-16, INP-20 to INP-24, QST-4,
//! MRK-15, NAV-11, CMP-3), the restart dialog at the start (UPD-10, UPD-13) and the modes of the program
//! for these rules (LCH-9). Each test puts the app in the state where the rule can break and then examines
//! the rule itself. The release build does not run `invariants::check_app` after each input, thus the
//! tests examine the rules directly.

mod common;

use common::*;
use sudoku::app::{new_game, App, Highlight, Input, Menu, Panel, Screen, Tool, HAND_TOUCH_MS, MAX_CLOCK_GAP_MS, OVERLAY_MS, RECOGNITION_PAUSE_MS, WRITING_IDLE_MS};
use sudoku::game::{cells, mark_bit, Cell, CellSet, Change, Game, Marks};
use sudoku::launch::Launch;
use sudoku::layout::{self, Button};
use sudoku::settings::{Color, Section, Settings, Switch};
use sudoku::store::ResultsDb;

/// The board state that input can change: values, marks and the lengths of the two histories.
type BoardState = ([[u8; 9]; 9], [[Marks; 9]; 9], usize, usize);

fn state(d: &Driver) -> BoardState {
    let g = &d.app.game;
    (g.value, g.marks, g.undo.len(), g.redo.len())
}

fn empty_cells(d: &Driver) -> Vec<Cell> {
    cells().filter(|&c| !d.app.game.is_filled(c)).collect()
}

/// The digits that no peer of the cell has. A pen tap on another digit does not add a mark, and it
/// shows the x (MRK-7, MRK-10). Thus the fixtures that need a mark use these digits.
fn free_digits(d: &Driver, cell: Cell) -> Vec<u8> {
    (1..=9).filter(|&v| d.app.game.peer_digits(cell) & mark_bit(v) == 0).collect()
}

fn solution_at(g: &Game, (r, c): Cell) -> u8 {
    g.solution[r as usize][c as usize]
}

fn check(d: &Driver) {
    sudoku::invariants::check_app(&d.app).unwrap();
}

/// A pen stroke from one point to a different point, in small steps.
fn pen_stroke(d: &mut Driver, tool: Tool, from: (f32, f32), to: (f32, f32)) {
    d.send(Input::PenDown { x: from.0, y: from.1, tool });
    for k in 1..=10 {
        let t = k as f32 / 10.0;
        d.send(Input::PenMove { x: from.0 + (to.0 - from.0) * t, y: from.1 + (to.1 - from.1) * t });
    }
    d.send(Input::PenUp { x: to.0, y: to.1 });
}

/// A finger movement from one point to a different point.
fn finger_move(d: &mut Driver, from: (f32, f32), to: (f32, f32)) {
    d.send(Input::TouchDown { id: 1, x: from.0, y: from.1 });
    d.send(Input::TouchMove { id: 1, x: (from.0 + to.0) / 2.0, y: (from.1 + to.1) / 2.0 });
    d.send(Input::TouchUp { id: 1, x: to.0, y: to.1 });
}

/// Input on a cell that must not change the value of the cell (BRD-3, BRD-4) or any marks (MRK-5):
/// finger taps, a finger swipe, a pen stroke from the cell into a different cell, and writing.
fn input_without_effect_on(d: &mut Driver, cell: Cell, other: Cell) {
    for digit in 1..=9 {
        let (x, y) = micro_center(cell, digit);
        d.finger_tap(x, y);
    }
    finger_move(d, micro_center(cell, 4), micro_center(other, 6));
    // A palm on the cell while the pen taps a different place.
    let (x, y) = micro_center(cell, 5);
    d.send(Input::TouchDown { id: 7, x, y });
    d.finger_tap(5.0, 1000.0);
    d.send(Input::TouchUp { id: 7, x, y });
}

// ---- BRD-3

#[test]
fn only_the_eraser_or_undo_removes_an_entry() {
    // BRD-3: the pen, a finger, writing, a scribble and a "?" in a different cell do not remove or
    // replace an entry. Only the eraser and undo remove it.
    let mut d = Driver::new(101);
    let e = empty_cells(&d);
    let (cell, other) = (e[0], e[1]);
    let v = solution_at(&d.app.game, cell);
    d.tap_micro(cell, 2); // A hidden mark under the entry.
    assert_eq!(d.app.game.marks_at(cell), mark_bit(2), "the fixture has the mark");
    d.write(cell, v);
    assert_eq!(d.app.game.value_at(cell), v);
    let entry_ok = |d: &Driver, why: &str| {
        assert_eq!(d.app.game.value_at(cell), v, "BRD-3: {why}");
        assert!(d.app.game.is_entry(cell));
        check(d);
    };

    for digit in 1..=9 {
        d.tap_micro(cell, digit);
        entry_ok(&d, &format!("pen tap on micro-cell {digit}"));
    }
    input_without_effect_on(&mut d, cell, other);
    entry_ok(&d, "finger");
    d.swipe(true);
    d.swipe(false);
    entry_ok(&d, "finger swipe");
    for w in [1u8, 7, 9] {
        d.write(cell, w);
        entry_ok(&d, &format!("writing {w} on the entry"));
    }
    d.write_strokes(&scribble_ink(cell));
    d.wait(d.app.pause_ms + 50);
    entry_ok(&d, "scribble on the entry");
    assert_eq!(d.app.ui.question, None, "no \"?\" on a filled cell");
    // Writing that starts in a different cell and goes across the entry belongs to the other cell.
    pen_stroke(&mut d, Tool::Pen, micro_center(other, 5), micro_center(cell, 5));
    d.wait(d.app.pause_ms + 50);
    entry_ok(&d, "a stroke from a different cell");
    // A "?" in a different cell, then the "?" goes away.
    let third = empty_cells(&d)[0];
    d.write_strokes(&scribble_ink(third));
    d.wait(d.app.pause_ms + 50);
    d.wait(1100);
    entry_ok(&d, "a \"?\" in a different cell");
    // The same input with the menu and each panel open.
    d.button(Button::Menu);
    for panel in [Button::Colors, Button::Settings, Button::Checkpoints, Button::NewGame] {
        d.button(panel);
        d.tap_micro(cell, 1);
        d.write(cell, 4);
        entry_ok(&d, &format!("pen on the entry with the panel of {panel:?}"));
    }
    // Undo and redo of a different change do not remove the entry.
    let mark = free_digits(&d, other)[0];
    d.tap_micro(other, mark);
    assert_eq!(d.app.game.marks_at(other), mark_bit(mark), "the fixture has the mark in the different cell");
    d.button(Button::Undo);
    assert_eq!(d.app.game.marks_at(other), 0, "the undo removes the mark, not the entry");
    d.button(Button::Redo);
    entry_ok(&d, "undo and redo of a mark in a different cell");

    // The eraser removes the entry, undo puts it back.
    d.erase(cell);
    assert_eq!(d.app.game.value_at(cell), 0, "the eraser removes the entry");
    d.button(Button::Undo);
    entry_ok(&d, "undo of the erasure");
    // Undo of the number removes it.
    while d.app.game.value_at(cell) != 0 {
        assert!(d.app.game.can_undo(), "undo must remove the entry");
        d.button(Button::Undo);
    }
    check(&d);
}

// ---- BRD-4

#[test]
fn an_empty_cell_gets_a_value_only_from_reading_redo_or_undo_of_an_erasure() {
    // BRD-4: taps, a finger, a swipe, the eraser and a scribble do not put a value in an empty cell.
    // Only a number that the app reads, redo, and undo of an erasure do.
    let mut d = Driver::new(102);
    let e = empty_cells(&d);
    let (cell, other) = (e[0], e[1]);
    let v = solution_at(&d.app.game, cell);
    let still_empty = |d: &Driver, why: &str| {
        assert_eq!(d.app.game.value_at(cell), 0, "BRD-4: {why}");
        check(d);
    };

    for digit in 1..=9 {
        d.tap_micro(cell, digit);
        still_empty(&d, &format!("pen tap on micro-cell {digit}"));
    }
    input_without_effect_on(&mut d, cell, other);
    still_empty(&d, "finger");
    d.swipe(true);
    still_empty(&d, "finger swipe");
    d.erase(cell);
    pen_stroke(&mut d, Tool::Eraser, micro_center(other, 1), micro_center(cell, 9));
    still_empty(&d, "eraser");
    d.write_strokes(&scribble_ink(cell));
    d.wait(d.app.pause_ms + 50);
    assert_eq!(d.app.ui.question.map(|q| q.0), Some(cell));
    still_empty(&d, "scribble (\"?\")");
    d.wait(1100);
    still_empty(&d, "after the \"?\"");
    // A stroke that starts in a filled cell and goes into the empty cell is not writing in it.
    let given = given_cell(&d.app.game);
    pen_stroke(&mut d, Tool::Pen, micro_center(given, 5), micro_center(cell, 5));
    d.wait(d.app.pause_ms + 50);
    still_empty(&d, "a stroke from a filled cell");
    // Ink that waits in the cell while a finger is on the board: the finger does not read it.
    d.write_strokes(&digit_ink(cell, v));
    let (x, y) = micro_center(other, 5);
    d.finger_tap(x, y);
    assert_eq!(d.app.game.value_at(cell), 0, "BRD-4: the ink waits for the pause");
    d.wait(d.app.pause_ms + 50);
    assert_eq!(d.app.game.value_at(cell), v, "the app reads the number");

    // Undo removes the number, redo puts it back.
    d.button(Button::Menu);
    d.button(Button::Undo);
    still_empty(&d, "undo of the number");
    d.button(Button::Redo);
    assert_eq!(d.app.game.value_at(cell), v, "redo");
    // The eraser removes it, undo of the erasure puts it back.
    d.erase(cell);
    still_empty(&d, "erasure");
    d.button(Button::Undo);
    assert_eq!(d.app.game.value_at(cell), v, "undo of the erasure");
    check(&d);
}

// ---- MRK-3

#[test]
fn starting_numbers_never_get_marks() {
    // MRK-3: pen taps on all micro-cells of a starting number, with the menu closed, with the menu
    // open, with each panel open, and with undo and redo, give no marks.
    let mut d = Driver::new(103);
    let given = given_cell(&d.app.game);
    let no_marks = |d: &Driver, why: &str| {
        for c in cells().filter(|&c| d.app.game.is_given(c)) {
            assert_eq!(d.app.game.marks_at(c), 0, "MRK-3: {why} at {c:?}");
        }
        check(d);
    };
    for digit in 1..=9 {
        d.tap_micro(given, digit);
    }
    no_marks(&d, "pen taps, menu closed");
    d.button(Button::Menu);
    for digit in 1..=9 {
        d.tap_micro(given, digit);
    }
    no_marks(&d, "pen taps, menu open");
    for panel in [Button::Colors, Button::Settings, Button::Checkpoints, Button::NewGame] {
        d.button(panel);
        d.tap_micro(given, 1);
        d.tap_micro(given, 9);
        no_marks(&d, &format!("pen taps with the panel of {panel:?}"));
    }
    let cell = empty_cells(&d)[0];
    let mark = free_digits(&d, cell)[0];
    d.tap_micro(cell, mark);
    assert_eq!(d.app.game.marks_at(cell), mark_bit(mark), "the fixture has the mark");
    d.tap_micro(given, mark);
    d.button(Button::Undo);
    d.button(Button::Redo);
    d.button(Button::Undo);
    for digit in 1..=9 {
        d.tap_micro(given, digit);
    }
    d.button(Button::Redo);
    no_marks(&d, "undo and redo");
    d.erase(given);
    d.write(given, 5);
    d.write_strokes(&scribble_ink(given));
    d.wait(d.app.pause_ms + 50);
    no_marks(&d, "eraser and writing");
    for c in cells().filter(|&c| d.app.game.is_given(c)) {
        assert!(d.app.game.is_filled(c), "MRK-3: a starting number is never empty");
    }

    // A saved game with a mark on a starting number is not used (PER-5).
    let mut g = new_game(77, 2);
    let gc = cells().find(|&c| g.is_given(c)).unwrap();
    g.marks[gc.0 as usize][gc.1 as usize] = mark_bit(3);
    let app = app_with_game(g.clone(), START_TIME, 5);
    assert_ne!(app.game, g, "MRK-3: the app does not use a saved game with marks on a starting number");
    assert!(cells().filter(|&c| app.game.is_given(c)).all(|c| app.game.marks_at(c) == 0));
}

// ---- MRK-5

#[test]
fn the_eraser_and_other_input_do_not_change_marks() {
    // MRK-5: the eraser over an empty cell with marks and over an entry with hidden marks does not
    // change the marks. A finger, a swipe, a scribble and writing on a filled cell do not change them.
    let mut d = Driver::new(104);
    let e = empty_cells(&d);
    let (a, b, other) = (e[0], e[1], e[2]);
    // Each digit that no peer has: the empty cell and the entry have marks (MRK-7).
    for cell in [a, b] {
        for v in free_digits(&d, cell) {
            d.tap_micro(cell, v);
        }
        assert_ne!(d.app.game.marks_at(cell), 0, "the fixture has the marks of {cell:?}");
    }
    let w = (1..=9).find(|&w| d.app.game.marks_at(a) & mark_bit(w) == 0 && d.app.game.marks_at(b) & mark_bit(w) == 0).unwrap();
    d.write(b, w);
    assert_eq!(d.app.game.value_at(b), w);
    let marks = d.app.game.marks;
    let same = |d: &Driver, why: &str| {
        assert_eq!(d.app.game.marks, marks, "MRK-5: {why}");
        check(d);
    };

    d.erase(a);
    pen_stroke(&mut d, Tool::Eraser, micro_center(a, 1), micro_center(a, 9));
    same(&d, "eraser on an empty cell with marks");
    d.erase(given_cell(&d.app.game));
    same(&d, "eraser on a starting number");
    input_without_effect_on(&mut d, a, other);
    input_without_effect_on(&mut d, b, other);
    d.swipe(true);
    same(&d, "finger and swipe");
    d.write(b, 3);
    d.write_strokes(&scribble_ink(b));
    d.wait(d.app.pause_ms + 50);
    same(&d, "writing on a filled cell");
    d.write_strokes(&scribble_ink(a));
    d.wait(d.app.pause_ms + 50);
    assert_eq!(d.app.ui.question.map(|q| q.0), Some(a));
    same(&d, "\"?\" on a cell with marks");
    d.wait(1100);
    same(&d, "after the \"?\"");
    // A pen tap on a cell with marks while a panel is open only closes the panel.
    d.button(Button::Menu);
    d.button(Button::Colors);
    d.tap_micro(a, 1);
    assert_eq!(d.app.ui.menu.panel(), None);
    same(&d, "pen tap that closes a panel");
    // The eraser over the entry with hidden marks: the marks show again and do not change.
    d.erase(b);
    assert_eq!(d.app.game.value_at(b), 0);
    same(&d, "eraser on an entry with hidden marks");
    // An eraser stroke across many cells.
    let (r0, r1) = (layout::board_x() as f32 + 5.0, (layout::board_x() + layout::board_size()) as f32 - 5.0);
    let y = micro_center(a, 5).1;
    pen_stroke(&mut d, Tool::Eraser, (r0, y), (r1, y));
    same(&d, "eraser stroke across a row");
    // Undo and redo of the erasure do not change the marks.
    d.button(Button::Undo);
    d.button(Button::Redo);
    same(&d, "undo and redo of the erasure");
}

// ---- INP-4

#[test]
fn a_tap_on_an_entry_changes_only_the_highlight() {
    // INP-4: a tap on each micro-cell of an entry (with hidden marks, and with a redo history) does
    // not change the values, the marks or the histories. Only the highlight changes.
    let mut d = Driver::new(105);
    let e = empty_cells(&d);
    let (cell, other) = (e[0], e[1]);
    let v = solution_at(&d.app.game, cell);
    let mark = free_digits(&d, cell)[0];
    d.tap_micro(cell, mark);
    assert_eq!(d.app.game.marks_at(cell), mark_bit(mark), "the fixture has the mark");
    d.write(cell, v);
    d.button(Button::Menu);
    let mark = free_digits(&d, other)[0];
    d.tap_micro(other, mark);
    assert_eq!(d.app.game.marks_at(other), mark_bit(mark), "the fixture has the mark");
    d.button(Button::Undo);
    assert_eq!(d.app.game.redo.len(), 1);
    let before = state(&d);
    for digit in 1..=9 {
        let h = d.app.ui.highlight;
        d.tap_micro(cell, digit);
        assert_eq!(state(&d), before, "INP-4: tap on micro-cell {digit}");
        // HLT-3: the same digit removes the highlight, else the highlight is the digit of the cell.
        let expected = if h.digit() == Some(v) { Highlight::None } else { Highlight::Number(v) };
        assert_eq!(d.app.ui.highlight, expected);
        check(&d);
    }
    // The redo history is still there.
    d.button(Button::Redo);
    assert_eq!(d.app.game.marks_at(other), mark_bit(mark));
}

// ---- INP-10 (the state; the drawing is in another test file)

#[test]
fn no_ink_stays_after_the_app_reads_or_removes_it() {
    // INP-10, INP-21: after a number, after a "?", after writing on a filled cell, after a press in a
    // different cell, and after the release of a control while the pen writes, no ink waits and no live
    // stroke stays.
    let mut d = Driver::new(106);
    let no_ink = |d: &Driver, why: &str| {
        assert!(d.app.ui.pending_ink.is_none(), "INP-10: pending ink after {why}");
        assert!(d.app.live_stroke.is_none(), "INP-10: live stroke after {why}");
        check(d);
    };
    let e = empty_cells(&d);
    d.write(e[0], solution_at(&d.app.game, e[0]));
    assert!(d.app.game.is_filled(e[0]));
    no_ink(&d, "a number");

    d.write_strokes(&scribble_ink(e[1]));
    d.wait(d.app.pause_ms + 50);
    assert!(d.app.ui.question.is_some());
    no_ink(&d, "a \"?\"");
    d.wait(1100);
    no_ink(&d, "the end of the \"?\"");

    d.write(e[0], 4);
    no_ink(&d, "writing on a filled cell");
    d.write(given_cell(&d.app.game), 4);
    no_ink(&d, "writing on a starting number");

    // A press in a different cell reads the ink immediately.
    d.write_strokes(&digit_ink(e[2], 3));
    d.tap_micro(e[3], 1);
    no_ink(&d, "a press in a different cell");

    // The pen writes, and a finger presses the menu button before the pen lifts. The press does not read
    // the ink (INP-21). The release on the control reads it, and the rest of the stroke is not ink.
    let (x, y) = micro_center(e[4], 1);
    d.send(Input::PenDown { x, y, tool: Tool::Pen });
    d.send(Input::PenMove { x: x + 40.0, y: y + 40.0 });
    d.send(Input::PenMove { x: x + 70.0, y: y + 70.0 });
    assert!(d.app.ui.pending_ink.is_some() && d.app.live_stroke.is_some());
    let (bx, by) = button_center(Button::Menu);
    d.send(Input::TouchDown { id: 1, x: bx, y: by });
    assert!(d.app.ui.pending_ink.is_some() && d.app.live_stroke.is_some(), "INP-21: a finger press does not read the ink");
    d.send(Input::TouchUp { id: 1, x: bx, y: by });
    no_ink(&d, "the release of a control while the pen writes");
    d.send(Input::PenMove { x: x + 90.0, y: y + 20.0 });
    no_ink(&d, "the rest of the stroke");
    d.send(Input::PenUp { x: x + 90.0, y: y + 20.0 });
    d.wait(d.app.pause_ms + 50);
    no_ink(&d, "the lift of the pen");
    d.wait(OVERLAY_MS + 50);

    // The same, but the pen lifts before the finger: the ink waits until the release of the control.
    let cell = empty_cells(&d)[0];
    let ink = digit_ink(cell, solution_at(&d.app.game, cell));
    d.send(Input::TouchDown { id: 1, x: bx, y: by });
    d.write_strokes(&ink);
    assert!(d.app.ui.pending_ink.is_some(), "INP-21: the finger on the control does not stop the writing");
    d.send(Input::TouchUp { id: 1, x: bx, y: by });
    no_ink(&d, "the release of a control after the pen lifts");
    d.wait(d.app.pause_ms + 50);

    // The pen writes and the eraser tool presses a different cell.
    d.write_strokes(&digit_ink(e[5], 6));
    d.erase(e[0]);
    no_ink(&d, "an eraser press in a different cell");
}

// ---- INP-14

/// The point is not on a control of the manual or the games list, thus the touch is only a swipe.
fn not_on_a_control(x: f32, y: f32) -> bool {
    let mut rects = vec![layout::back_button(), layout::prev_arrow(), layout::next_arrow()];
    rects.extend(layout::list_filters().take(6).map(layout::filter_segment));
    rects.extend((0..12).map(layout::bin_button));
    !rects.iter().any(|r| r.contains(x, y))
}

/// A finger movement with this dx and dy, from a point that is not on a control.
fn finger_dxdy(d: &mut Driver, dx: f32, dy: f32) {
    let (x0, y0) = (800.0, 1000.0);
    assert!(not_on_a_control(x0, y0) && not_on_a_control(x0 + dx, y0 + dy));
    finger_move(d, (x0, y0), (x0 + dx, y0 + dy));
}

/// Examines the limits of a swipe on the current screen. `page` gives the page number.
fn swipe_limits(d: &mut Driver, page: fn(&App) -> usize) {
    let p = page(&d.app);
    assert!(p >= 2, "the test needs a page before and a page after");
    let swipe_min = layout::device().page.swipe;
    for (dx, dy, why) in [
        (swipe_min - 1.0, 0.0, "dx 119"),
        (-(swipe_min - 1.0), 0.0, "dx -119"),
        (150.0, 150.0, "|dx| = |dy|"),
        (-150.0, -150.0, "|dx| = |dy|, up"),
        (-150.0, 150.0, "|dx| = |dy|, down"),
        (-130.0, 200.0, "more vertical than horizontal"),
        (0.0, 0.0, "no movement"),
    ] {
        finger_dxdy(d, dx, dy);
        assert_eq!(page(&d.app), p, "INP-14: {why} is not a swipe");
    }
    finger_dxdy(d, -swipe_min, 0.0);
    assert_eq!(page(&d.app), p + 1, "INP-14: dx -120 is a swipe to the next page");
    finger_dxdy(d, swipe_min, 0.0);
    assert_eq!(page(&d.app), p, "INP-14: dx 120 is a swipe to the page before");
    finger_dxdy(d, -swipe_min, swipe_min - 1.0);
    assert_eq!(page(&d.app), p + 1, "INP-14: more horizontal than vertical");
    finger_dxdy(d, swipe_min, -(swipe_min - 1.0));
    assert_eq!(page(&d.app), p);
    // The pen does not swipe.
    pen_stroke(d, Tool::Pen, (800.0, 1000.0), (500.0, 1000.0));
    assert_eq!(page(&d.app), p, "the pen does not swipe");
}

#[test]
fn a_swipe_is_120_px_or_more_and_more_horizontal_than_vertical() {
    // INP-14 on the manual and on the games list, in the two directions.
    let mut d = Driver::new(107);
    d.button(Button::Menu);
    d.button(Button::Help);
    d.swipe(true);
    assert_eq!((d.app.screen, d.app.manual_page), (Screen::Manual, 2));
    swipe_limits(&mut d, |a| a.manual_page as usize);

    let mut d = Driver::from(app_with_results(30));
    d.button(Button::Menu);
    d.button(Button::Statistics);
    let (x, y) = pixel_center(layout::all_games_button());
    d.finger_tap(x, y);
    assert_eq!(d.app.screen, Screen::GamesList);
    assert_eq!(d.app.page_count(), 3);
    d.swipe(true);
    assert_eq!(d.app.list.page, 2);
    swipe_limits(&mut d, |a| a.list.page);
}

// ---- QST-3

/// A saved game: all cells have the solution except `x`, which is empty. The last change of the undo
/// history is the erasure of the correct number in `x` (`undo_erasure`), or the redo history has the
/// correct number in `x`. Such a history is possible only in a saved game, because the correct number
/// in the last cell completes the puzzle at once. The app accepts it (PER-5).
fn last_cell_game(seed: u64, undo_erasure: bool) -> (Game, Cell) {
    let mut g = new_game(seed, 2);
    let empties: Vec<Cell> = cells().filter(|&c| !g.is_filled(c)).collect();
    let x = empties[0];
    let sx = solution_at(&g, x);
    for &c in &empties {
        let digit = solution_at(&g, c);
        if c != x {
            g.value[c.0 as usize][c.1 as usize] = digit;
            g.undo.push(Change::AddNumber { cell: c, digit, removed: Vec::new() });
        }
    }
    if undo_erasure {
        g.undo.insert(0, Change::AddNumber { cell: x, digit: sx, removed: Vec::new() });
        g.undo.push(Change::Erase { cell: x, digit: sx });
    } else {
        g.redo.push(Change::AddNumber { cell: x, digit: sx, removed: Vec::new() });
    }
    sudoku::invariants::check_game(&g).unwrap();
    (g, x)
}

#[test]
fn no_question_mark_on_a_complete_game() {
    // QST-3: the last number completes the puzzle while the "?" can show in its cell.
    // 1. A "?" in the last cell, then the correct number.
    let mut d = Driver::new(108);
    let empties = empty_cells(&d);
    let x = empties[0];
    for &c in &empties[1..] {
        d.app.game.add_number(c, solution_at(&d.app.game, c));
    }
    d.write_strokes(&scribble_ink(x));
    d.wait(d.app.pause_ms + 50);
    assert_eq!(d.app.ui.question.map(|q| q.0), Some(x));
    assert!(!d.app.game.completed);
    d.write(x, solution_at(&d.app.game, x));
    assert!(d.app.game.completed);
    assert_eq!(d.app.ui.question, None, "QST-3");
    check(&d);
    // Writing on the complete game does not show a "?".
    d.write_strokes(&scribble_ink(x));
    d.wait(d.app.pause_ms + 50);
    assert_eq!(d.app.ui.question, None, "QST-3 after a scribble on a complete game");

    // 2. Undo of the erasure and redo of the number complete the puzzle. A pen press on the button reads
    // a scribble in the cell and shows the "?", and a finger reads it at the release (INP-21). The
    // release does the undo or the redo. With a finger and with the pen.
    for undo_erasure in [true, false] {
        for finger in [true, false] {
            let (g, x) = last_cell_game(109, undo_erasure);
            let app = app_with_game(g.clone(), START_TIME, 3);
            assert_eq!(app.game, g, "the app uses the saved game");
            let mut d = Driver::from(app);
            d.button(Button::Menu);
            d.write_strokes(&scribble_ink(x));
            let (bx, by) = button_center(if undo_erasure { Button::Undo } else { Button::Redo });
            if finger {
                // INP-21: a finger press does not read the ink. The release reads it, and then does the
                // action.
                d.send(Input::TouchDown { id: 1, x: bx, y: by });
                assert!(d.app.ui.pending_ink.is_some() && d.app.ui.question.is_none(), "INP-21: the press does not read the scribble");
            } else {
                d.send(Input::PenDown { x: bx, y: by, tool: Tool::Pen });
                assert_eq!(d.app.ui.question.map(|q| q.0), Some(x), "INP-12: the pen press reads the scribble");
            }
            assert!(!d.app.game.completed);
            if finger {
                d.send(Input::TouchUp { id: 1, x: bx, y: by });
            } else {
                d.send(Input::PenUp { x: bx, y: by });
            }
            assert!(d.app.game.completed, "undo_erasure {undo_erasure}, finger {finger}");
            assert_eq!(d.app.ui.question, None, "QST-3: undo_erasure {undo_erasure}, finger {finger}");
            check(&d);
            d.wait(2000);
            assert_eq!(d.app.ui.question, None);
        }
    }

    // 3. A finger holds Undo while the pen writes a scribble. The release reads the ink ("?") and then
    // does the undo.
    let (g, x) = last_cell_game(110, true);
    let mut d = Driver::from(app_with_game(g, START_TIME, 3));
    d.button(Button::Menu);
    let (bx, by) = button_center(Button::Undo);
    d.send(Input::TouchDown { id: 1, x: bx, y: by });
    d.write_strokes(&scribble_ink(x));
    assert!(d.app.ui.pending_ink.is_some());
    d.send(Input::TouchUp { id: 1, x: bx, y: by });
    assert!(d.app.game.completed);
    assert_eq!(d.app.ui.question, None, "QST-3");
    check(&d);
}

// ---- NAV-2

#[test]
fn only_the_open_menu_opens_the_manual_and_statistics() {
    // NAV-2: with the menu closed, taps at the positions of Help and Statistics do nothing. With a
    // panel open, the tap only closes the panel. Only Statistics opens the games list. "< Back" goes
    // to the correct screen.
    let mut d = Driver::new(111);
    for b in [Button::Help, Button::Statistics] {
        let (x, y) = button_center(b);
        d.finger_tap(x, y);
        d.pen_tap(x, y);
        pen_stroke(&mut d, Tool::Eraser, (x, y), (x + 5.0, y + 5.0));
        assert_eq!(d.app.screen, Screen::Game, "NAV-2: {b:?} with the menu closed");
        assert!(!d.app.ui.menu.is_open());
    }
    d.button(Button::Menu);
    for panel in [Button::Hint, Button::Colors, Button::Settings, Button::Checkpoints, Button::NewGame] {
        for b in [Button::Help, Button::Statistics] {
            d.button(panel);
            d.button(b);
            assert_eq!(d.app.screen, Screen::Game, "NAV-2: {b:?} with the panel of {panel:?} only closes the panel");
            assert_eq!(d.app.ui.menu, Menu::Open(None));
        }
    }
    // A press on Help and a release at a different place does not open the manual.
    let (x, y) = button_center(Button::Help);
    finger_move(&mut d, (x, y), (x - 600.0, y));
    assert_eq!(d.app.screen, Screen::Game);

    // Only Statistics opens the games list. The manual has no "All completed games" button.
    let (ax, ay) = pixel_center(layout::all_games_button());
    d.finger_tap(ax, ay);
    assert_ne!(d.app.screen, Screen::GamesList, "NAV-2: the game screen does not open the games list");
    d.button(Button::Help);
    assert_eq!(d.app.screen, Screen::Manual);
    d.finger_tap(ax, ay);
    d.pen_tap(ax, ay);
    assert_eq!(d.app.screen, Screen::Manual, "NAV-2: the manual does not open the games list");
    let (backx, backy) = pixel_center(layout::back_button());
    d.finger_tap(backx, backy);
    assert_eq!(d.app.screen, Screen::Game, "Back: Manual to Game");
    assert_eq!(d.app.ui.menu, Menu::Open(None), "NAV-3: the menu is open after Back");
    // NAV-16: the toolbar operates again after BACK_GUARD_MS.
    d.wait(sudoku::app::BACK_GUARD_MS);
    d.button(Button::Statistics);
    assert_eq!(d.app.screen, Screen::Statistics);
    d.pen_tap(ax, ay);
    assert_eq!(d.app.screen, Screen::GamesList, "Statistics opens the games list");
    d.finger_tap(backx, backy);
    assert_eq!(d.app.screen, Screen::Statistics, "Back: GamesList to Statistics");
    d.pen_tap(backx, backy);
    assert_eq!(d.app.screen, Screen::Game, "Back: Statistics to Game");
    assert_eq!(d.app.ui.menu, Menu::Open(None), "NAV-3: the menu is open after Back");
    check(&d);
}

// ---- CLK-6 (the limit of 5000 ms; the platform part is in tests/qtfb_e2e.rs)

#[test]
fn a_gap_of_5000_ms_counts_and_a_gap_of_5001_ms_does_not() {
    // CLK-6
    assert_eq!(MAX_CLOCK_GAP_MS, 5000);
    let mut d = Driver::new(112);
    d.app.tick(d.now);
    let t = d.app.game.elapsed_ms;
    d.now += 5000;
    d.app.tick(d.now);
    assert_eq!(d.app.game.elapsed_ms, t + 5000, "CLK-6: a gap of 5000 ms counts");
    d.now += 5001;
    d.app.tick(d.now);
    assert_eq!(d.app.game.elapsed_ms, t + 5000, "CLK-6: a gap of 5001 ms does not count");
    // The clock continues after the gap.
    d.now += 100;
    d.app.tick(d.now);
    assert_eq!(d.app.game.elapsed_ms, t + 5100);

    // The same limits with input events instead of ticks.
    let t = d.app.game.elapsed_ms;
    let cell = empty_cells(&d)[0];
    let (x, y) = micro_center(cell, 1);
    d.now += 5000 - 10; // Driver::send adds 10 ms.
    d.send(Input::TouchDown { id: 1, x, y });
    assert_eq!(d.app.game.elapsed_ms, t + 5000, "CLK-6: an event after 5000 ms");
    d.now += 5001 - 10;
    d.send(Input::TouchUp { id: 1, x, y });
    assert_eq!(d.app.game.elapsed_ms, t + 5000, "CLK-6: an event after 5001 ms");
}

#[test]
fn the_eraser_on_waiting_ink_removes_the_ink() {
    // INP-8, INP-12, UND-1 (confirmed 2026-10-25): the eraser on the cell of the waiting ink removes
    // the ink. The app does not read it, thus there is no change and no undo item.
    let mut d = Driver::new(61);
    let empty = empty_cells(&d);
    let (cell, other) = (empty[0], empty[1]);
    let (mark, other_mark) = (free_digits(&d, cell)[0], free_digits(&d, other)[0]);
    d.tap_micro(cell, mark);
    d.tap_micro(other, other_mark);
    assert_eq!((d.app.game.marks_at(cell), d.app.game.marks_at(other)), (mark_bit(mark), mark_bit(other_mark)), "the fixture has the marks");
    let v = solution_at(&d.app.game, cell);
    d.write_strokes(&digit_ink(cell, v));
    assert!(d.app.ui.pending_ink.is_some());
    let before = state(&d);
    let undo_before = d.app.game.undo.clone();
    d.erase(cell);
    assert!(d.app.ui.pending_ink.is_none() && d.app.live_stroke.is_none(), "the eraser removes the ink");
    assert_eq!(state(&d), before, "the eraser on waiting ink does not change the board or the history");
    assert_eq!(d.app.game.undo, undo_before);
    d.wait(d.app.pause_ms + 50);
    assert_eq!(state(&d), before, "the app never reads the removed ink");
    check(&d);

    // An undo after this undoes the change before the ink: the mark in the other cell.
    d.button(Button::Menu);
    d.button(Button::Undo);
    assert_eq!(d.app.game.marks_at(other), 0);
    assert_eq!(d.app.game.value_at(cell), 0);
    check(&d);

    // The eraser in a different cell reads the ink as a press on a different item does (INP-12). The
    // number stays, because the eraser on an empty cell makes no change (INP-8).
    let mut d = Driver::new(62);
    let empty = empty_cells(&d);
    let (cell, other) = (empty[0], empty[1]);
    let v = solution_at(&d.app.game, cell);
    d.write_strokes(&digit_ink(cell, v));
    let undo_len = d.app.game.undo.len();
    d.erase(other);
    assert!(d.app.ui.pending_ink.is_none());
    assert_eq!(d.app.game.value_at(cell), v, "the eraser in a different cell reads the ink");
    assert_eq!(d.app.game.undo.len(), undo_len + 1, "one undo item: the number");
    check(&d);
}

// ---- HLT-2 to HLT-9, INP-20 to INP-24: in all layouts. The tests of HLT-9 also run in each mode (LCH-9).

const LAYOUTS: [(layout::Orientation, bool); 4] = [
    (layout::Orientation::Portrait, false),
    (layout::Orientation::Portrait, true),
    (layout::Orientation::Landscape, false),
    (layout::Orientation::Landscape, true),
];

/// The layout of a test. When the value goes out of scope, it sets the default layout again.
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

/// Each layout in each mode of the program (LCH-9). The rules of HLT-9 about the pen area are the same
/// in the frontend mode and in the external mode, thus the tests of HLT-9 run in the three modes of
/// `MODES` (the saved value `restart_dialog_shown` is true: no dialog). The last sentence of HLT-9 (the
/// ink patch is not active: two screen updates) applies only to the external mode. It is a rule of the
/// screen updates, not of the app state, thus these tests do not examine it.
fn layouts_and_modes() -> Vec<(layout::Orientation, bool, &'static str, Launch)> {
    LAYOUTS.iter().flat_map(|&(o, right_handed)| MODES.iter().map(move |&(mode, launch)| (o, right_handed, mode, launch))).collect()
}

/// Two filled cells with different digits.
fn two_numbers(g: &Game) -> ((Cell, u8), (Cell, u8)) {
    let a = cells().find(|&c| g.is_given(c)).unwrap();
    let b = cells().find(|&c| g.is_given(c) && g.value_at(c) != g.value_at(a)).unwrap();
    ((a, g.value_at(a)), (b, g.value_at(b)))
}

/// A pen tap on a number: the highlight shows.
fn highlight_number(d: &mut Driver, cell: Cell) -> u8 {
    let v = d.app.game.value_at(cell);
    d.tap_micro(cell, 5);
    assert_eq!(d.app.ui.highlight, Highlight::Number(v), "the fixture has the highlight");
    v
}

/// A point on no control and not on the board of the game screen, in the current layout.
fn off_board_on_no_control() -> (f32, f32) {
    (0..layout::screen_h() as i32)
        .step_by(40)
        .flat_map(|y| (0..layout::screen_w() as i32).step_by(40).map(move |x| (x as f32 + 5.0, y as f32 + 5.0)))
        .find(|&(x, y)| layout::board_micro(x, y).is_none() && layout::game_button(x, y, true).is_none() && layout::game_button(x, y, false).is_none())
        .expect("a point off the board")
}

/// The three starts of the program (LCH-9): the frontend mode, the external mode of a release before
/// the frontend (no frontend files), and the external mode while the update is not complete (the
/// frontend files, `restart_needed`, UPD-10).
const MODES: [(&str, Launch); 3] =
    [("the frontend mode", Launch::Frontend), ("the external mode", Launch::External(sudoku::launch::Restart::NotNeeded)), ("the external mode, update not complete", Launch::External(sudoku::launch::Restart::Needed { dialog: false }))];

/// A driver for a new app that the program starts in the mode `launch`, with the saved value
/// `restart_dialog_shown = shown` (UPD-10, UPD-13). The menu is closed, as `Driver::new`.
fn driver_in(launch: Launch, shown: bool, seed: u64) -> Driver {
    let settings = Settings { restart_dialog_shown: shown, ..Settings::default() };
    Driver::from(App::with_launch(launch, None, Some(settings), ResultsDb::in_memory(), Box::new(TestEnv { time: START_TIME, seed }), App::placeholder_ng_stops()))
}

/// The program stops and starts again in the mode `launch`: the new app opens the saved game and the
/// saved settings of `d` (PER-2), with the menu open. The time of the driver continues.
fn restart_in(d: &mut Driver, launch: Launch) {
    let seed = d.app.game.seed;
    let app = App::with_launch(
        launch,
        Some(d.app.game.clone()),
        Some(d.app.settings.clone()),
        ResultsDb::in_memory(),
        Box::new(TestEnv { time: START_TIME + 3600, seed }),
        App::placeholder_ng_stops(),
    );
    let now = d.now;
    *d = Driver::opened(app);
    d.now = now;
}

/// The update dialog shows (UPD-10): the program starts again in the external mode with the frontend
/// files in the app folder, and the saved value `restart_dialog_shown` is false. An installation does
/// not show the dialog.
fn show_update_dialog(d: &mut Driver) {
    d.app.settings.restart_dialog_shown = false;
    restart_in(d, Launch::external(true));
    assert!(d.app.update.dialog_shown(), "UPD-10: the fixture has the dialog");
    assert!(d.app.settings.restart_dialog_shown && d.app.settings_dirty, "UPD-10: the app saves that the dialog showed");
    check(d);
}

/// An empty cell and a mark that a pen tap adds to it.
fn free_spot(d: &Driver) -> (Cell, u8) {
    let cell = cells().find(|&c| !d.app.game.is_filled(c) && !free_digits(d, c).is_empty()).unwrap();
    (cell, free_digits(d, cell)[0])
}

#[test]
fn a_tap_removes_or_moves_a_highlight_only_at_the_pen_lift() {
    // HLT-2 item 1, HLT-3, HLT-7, HLT-9, MRK-10, MRK-12: all layouts. The press changes nothing. The tap
    // on the same number removes it, on a different number moves it. A tap on an empty cell keeps it,
    // with the mark (added or removed) or with the x (owner decision 2026-11-17).
    for (o, right_handed, mode, launch) in layouts_and_modes() {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}, {mode}");
        let mut d = driver_in(launch, true, 601);
        let ((a, v), (b, w)) = two_numbers(&d.app.game);

        // No highlight: the lift makes it, the press does not.
        let (x, y) = micro_center(a, 3);
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        assert_eq!(d.app.ui.highlight, Highlight::None, "HLT-9: {what}");
        d.send(Input::PenUp { x, y });
        assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-3: {what}");

        // A different number.
        let (x, y) = micro_center(b, 7);
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-9: {what}: the press on a different number");
        d.send(Input::PenUp { x, y });
        assert_eq!(d.app.ui.highlight, Highlight::Number(w), "HLT-3: {what}: the highlight moves");

        // The same number, on a different cell with the same digit if the board has one.
        let same = cells().find(|&c| c != b && d.app.game.value_at(c) == w).unwrap_or(b);
        let (x, y) = micro_center(same, 1);
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        assert_eq!(d.app.ui.highlight, Highlight::Number(w), "HLT-9: {what}: the press on the same number");
        d.send(Input::PenUp { x, y });
        assert_eq!(d.app.ui.highlight, Highlight::None, "HLT-3: {what}: the same digit removes the highlight");

        // An empty cell: the mark at the lift, and the highlight stays.
        highlight_number(&mut d, a);
        let (cell, mark) = free_spot(&d);
        let (x, y) = micro_center(cell, mark);
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        assert_eq!((d.app.ui.highlight, d.app.game.marks_at(cell)), (Highlight::Number(v), 0), "HLT-9: {what}: the press on an empty cell");
        d.send(Input::PenUp { x, y });
        assert_eq!((d.app.ui.highlight, d.app.game.marks_at(cell)), (Highlight::Number(v), mark_bit(mark)), "HLT-2: {what}: the mark keeps the highlight");
        // The removal of the mark also keeps it.
        d.tap_micro(cell, mark);
        assert_eq!((d.app.ui.highlight, d.app.game.marks_at(cell)), (Highlight::Number(v), 0), "HLT-2: {what}: the removal of the mark keeps the highlight");

        // An empty cell: the x at the lift, and the highlight stays (MRK-12: any value of `highlight`).
        let (cell, digit) = refused_pair(&d.app.game);
        let (x, y) = micro_center(cell, digit);
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        assert_eq!((d.app.ui.highlight, d.app.ui.refused), (Highlight::Number(v), None), "HLT-9: {what}: the press of a refused tap");
        d.send(Input::PenUp { x, y });
        assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-2, MRK-12: {what}: the x keeps the highlight");
        assert_eq!(d.app.ui.refused, Some((cell, digit, d.now)), "MRK-10: {what}");
        check(&d);
        // The x goes after its time, and the highlight stays (MRK-15, HLT-7).
        d.wait(OVERLAY_MS);
        assert_eq!((d.app.ui.refused, d.app.ui.highlight), (None, Highlight::Number(v)), "MRK-15, HLT-7: {what}");
        // A press on the number v removes the x, and the lift removes the highlight (HLT-3).
        let (cell, digit) = refused_pair(&d.app.game);
        d.tap_micro(cell, digit);
        assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-2: {what}: a second x");
        let (x, y) = micro_center(a, 5);
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        assert_eq!((d.app.ui.refused, d.app.ui.highlight), (None, Highlight::Number(v)), "MRK-15, HLT-9: {what}: the press removes only the x");
        d.send(Input::PenUp { x, y });
        assert_eq!(d.app.ui.highlight, Highlight::None, "HLT-3: {what}");
        check(&d);
    }
}

#[test]
fn a_stroke_from_a_filled_cell_keeps_a_highlight() {
    // HLT-2, HLT-7, INP-7, INP-22, HLT-9 (owner decision 2026-11-17): the press, the movement and the lift
    // change nothing. The highlight stays. The board, the marks and the stacks do not change, and no ink
    // waits. Only the writing timer starts (INP-16).
    for (o, right_handed, mode, launch) in layouts_and_modes() {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}, {mode}");
        let mut d = driver_in(launch, true, 602);
        let e = empty_cells(&d);
        d.write(e[0], solution_at(&d.app.game, e[0]));
        assert!(d.app.game.is_entry(e[0]), "the fixture has an entry");
        d.wait(WRITING_IDLE_MS);
        for from in [e[0], given_cell(&d.app.game)] {
            if d.app.ui.highlight.digit().is_some() {
                // HLT-3: remove the highlight of the previous cell.
                let h = d.app.ui.highlight;
                d.tap_micro(cells().find(|&c| d.app.game.is_filled(c) && Some(d.app.game.value_at(c)) == h.digit()).unwrap(), 5);
            }
            let v = highlight_number(&mut d, from);
            let before = state(&d);
            let (x0, y0) = micro_center(from, 1);
            let (x1, y1) = micro_center(e[1], 9);
            d.send(Input::PenDown { x: x0, y: y0, tool: Tool::Pen });
            d.send(Input::PenMove { x: (x0 + x1) / 2.0, y: (y0 + y1) / 2.0 });
            assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-9: {what}: the highlight stays until the lift");
            d.app.redraw = false;
            d.send(Input::PenUp { x: x1, y: y1 });
            assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-2, INP-7: {what}: the lift of the stroke keeps the highlight");
            assert!(!d.app.redraw, "INP-7: {what}: the stroke changes nothing");
            assert_eq!(state(&d), before, "INP-7: {what}");
            assert!(d.app.ui.pending_ink.is_none() && d.app.live_stroke.is_none(), "INP-22: {what}");
            assert!(d.app.is_writing(), "INP-16: {what}: a stroke on the board starts the timer");
            d.wait(WRITING_IDLE_MS);
            assert!(!d.app.is_writing(), "INP-16: {what}: the timer ends after 1 s");
            assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-7: {what}: after the timer");
            check(&d);
        }
    }
}

#[test]
fn a_read_of_waiting_ink_keeps_a_highlight_by_any_cause() {
    // HLT-2, HLT-7, HLT-9, INP-5, INP-12, INP-21 (owner decision 2026-11-17): a highlight stays while ink
    // waits, and the read keeps it: at the end of the pause, at a pen press in a different cell, off the
    // board on no control, on a control, and at the release of a control that a finger operates. It is
    // a number and a "?". The lift of each pen press also keeps it.
    for (o, right_handed, mode, launch) in layouts_and_modes() {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}, {mode}");
        for number in [true, false] {
            let what = format!("{what}, number {number}");
            let ink_of = |d: &Driver, cell: Cell| if number { digit_ink(cell, solution_at(&d.app.game, cell)) } else { scribble_ink(cell) };
            let mut d = driver_in(launch, true, 603);
            let given = given_cell(&d.app.game);
            d.button(Button::Menu);
            let v = highlight_number(&mut d, given);
            let read_ok = |d: &Driver, cell: Cell, why: &str| {
                assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-2: {what}: {why}: the read keeps the highlight");
                assert!(d.app.ui.pending_ink.is_none(), "INP-5: {what}: {why}");
                assert_eq!(d.app.game.value_at(cell) != 0, number, "INP-5: {what}: {why}: the value");
                assert_eq!(d.app.ui.question.is_some_and(|q| q.0 == cell), !number, "QST-1: {what}: {why}: the \"?\"");
                check(d);
            };

            // The pause.
            let e = empty_cells(&d);
            let ink = ink_of(&d, e[0]);
            d.write_strokes(&ink);
            assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-9: {what}: the highlight stays with the ink");
            d.wait(RECOGNITION_PAUSE_MS - 1);
            assert_eq!(d.app.ui.highlight, Highlight::Number(v), "INP-5: {what}: 1 ms before the end of the pause");
            assert!(d.app.ui.pending_ink.is_some(), "INP-5: {what}");
            d.wait(1);
            read_ok(&d, e[0], "the pause");
            d.wait(OVERLAY_MS);

            // A pen press in a different cell: the lift adds a mark or shows an x.
            let e = empty_cells(&d);
            let ink = ink_of(&d, e[0]);
            d.write_strokes(&ink);
            let (x, y) = micro_center(e[1], 5);
            d.send(Input::PenDown { x, y, tool: Tool::Pen });
            read_ok(&d, e[0], "a pen press in a different cell");
            d.send(Input::PenUp { x, y });
            assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-2: {what}: the lift on an empty cell");
            d.wait(OVERLAY_MS);

            // A pen press off the board, on no control.
            let e = empty_cells(&d);
            let ink = ink_of(&d, e[0]);
            d.write_strokes(&ink);
            let (x, y) = off_board_on_no_control();
            d.send(Input::PenDown { x, y, tool: Tool::Pen });
            read_ok(&d, e[0], "a pen press off the board");
            d.send(Input::PenUp { x, y });
            assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-7: {what}: the lift off the board");
            d.wait(OVERLAY_MS);

            // A pen press on a control: the number at the press, the action at the release.
            let e = empty_cells(&d);
            let ink = ink_of(&d, e[0]);
            d.write_strokes(&ink);
            let (x, y) = button_center(Button::Colors);
            d.send(Input::PenDown { x, y, tool: Tool::Pen });
            read_ok(&d, e[0], "a pen press on a control");
            assert_eq!(d.app.ui.menu.panel(), None, "HLT-9: {what}: the action comes at the release");
            d.send(Input::PenUp { x, y });
            assert_eq!(d.app.ui.menu.panel(), Some(Panel::Colors), "{what}");
            assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-7: {what}: the panel keeps the highlight");
            d.button(Button::Colors);
            d.wait(OVERLAY_MS);

            // A finger on a control: the press keeps the ink and the highlight, the release reads it.
            let e = empty_cells(&d);
            let ink = ink_of(&d, e[0]);
            d.write_strokes(&ink);
            let (x, y) = button_center(Button::Colors);
            d.send(Input::TouchDown { id: 1, x, y });
            assert_eq!(d.app.ui.highlight, Highlight::Number(v), "INP-21: {what}: the finger press");
            assert!(d.app.ui.pending_ink.is_some(), "INP-21: {what}: the finger press");
            d.send(Input::TouchUp { id: 1, x, y });
            read_ok(&d, e[0], "the release of a control");
            assert_eq!(d.app.ui.menu.panel(), Some(Panel::Colors), "{what}");
        }
    }
}

#[test]
fn a_tap_on_a_number_with_ink_in_a_different_cell_uses_the_highlight_at_the_press() {
    // HLT-3, HLT-9, INP-12, HLT-2: the press reads the ink, and the read keeps the highlight v. At the
    // lift, a tap on v gives no highlight and a tap on w gives w. A "?" from that read shows with w.
    for (o, right_handed, mode, launch) in layouts_and_modes() {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}, {mode}");
        let mut d = driver_in(launch, true, 604);
        let ((a, v), (b, w)) = two_numbers(&d.app.game);
        let e = empty_cells(&d);

        highlight_number(&mut d, a);
        d.write_strokes(&scribble_ink(e[0]));
        let (x, y) = micro_center(a, 5);
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-2, HLT-9: {what}: the read at the press keeps v");
        assert_eq!(d.app.ui.question.map(|q| q.0), Some(e[0]), "INP-12: {what}");
        d.send(Input::PenUp { x, y });
        assert_eq!(d.app.ui.highlight, Highlight::None, "HLT-3, HLT-9: {what}: a tap on v gives no highlight");
        d.wait(OVERLAY_MS);

        highlight_number(&mut d, a);
        d.write_strokes(&scribble_ink(e[0]));
        let (x, y) = micro_center(b, 5);
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-2, HLT-9: {what}: the read at the press keeps v");
        d.send(Input::PenUp { x, y });
        assert_eq!(d.app.ui.highlight, Highlight::Number(w), "HLT-3, HLT-9: {what}: a tap on w gives w");
        assert_eq!(d.app.ui.question.map(|q| q.0), Some(e[0]), "HLT-9: {what}: the \"?\" shows with w");
        assert_ne!(v, w);
        check(&d);

        // A number from the ink with the digit w: the read keeps w, and a tap on w removes it (HLT-3).
        let cell = cells().find(|&c| !d.app.game.is_filled(c) && solution_at(&d.app.game, c) == w);
        if let Some(cell) = cell {
            d.wait(OVERLAY_MS);
            d.write_strokes(&digit_ink(cell, w));
            let (x, y) = micro_center(b, 5);
            d.send(Input::PenDown { x, y, tool: Tool::Pen });
            assert_eq!((d.app.game.value_at(cell), d.app.ui.highlight), (w, Highlight::Number(w)), "INP-12, HLT-2: {what}: the number w");
            d.send(Input::PenUp { x, y });
            assert_eq!(d.app.ui.highlight, Highlight::None, "HLT-3: {what}: a tap on w gives no highlight");
            check(&d);
        }
    }
}

#[test]
fn a_new_game_a_completed_puzzle_and_the_update_dialog_remove_a_highlight() {
    // HLT-1, HLT-2 items 2 and 4, CMP-3, UPD-10: a new game and a completed puzzle. The dialog shows only
    // at a start of the program (the external mode, update not complete): that restart removes the
    // highlight, and it does not come back after "Later". While the dialog shows, a tap on a number makes
    // no highlight.
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");

        let mut d = Driver::new(605);
        let given = given_cell(&d.app.game);
        d.button(Button::Menu);
        highlight_number(&mut d, given);
        d.button(Button::NewGame);
        assert!(d.app.ui.highlight.digit().is_some(), "HLT-4: {what}: the New game panel keeps the highlight");
        let seed = d.app.game.seed;
        d.finger_tap(layout::ng_panel().x0 as f32 + 100.0, (layout::tb_bottom_y() + 56) as f32);
        assert_ne!(d.app.game.seed, seed, "{what}: a new game");
        assert_eq!(d.app.ui.highlight, Highlight::None, "HLT-2: {what}: a new game");

        let mut d = Driver::new(606);
        let given = given_cell(&d.app.game);
        highlight_number(&mut d, given);
        let empties = empty_cells(&d);
        let (&last, rest) = empties.split_last().unwrap();
        for &c in rest {
            let v = solution_at(&d.app.game, c);
            d.app.game.add_number(c, v);
        }
        let ink = digit_ink(last, solution_at(&d.app.game, last));
        d.write_strokes(&ink);
        assert!(d.app.ui.highlight.digit().is_some(), "HLT-9: {what}: the highlight stays with the ink");
        d.wait(d.app.pause_ms);
        assert!(d.app.game.completed, "{what}: the read completes the puzzle");
        assert_eq!(d.app.ui.highlight, Highlight::None, "HLT-1, CMP-3: {what}");
        // CMP-3, INP-16: a tap and a stroke on a complete game change nothing, and no timer runs.
        let (x, y) = micro_center(given, 5);
        d.pen_tap(x, y);
        assert_eq!(d.app.ui.highlight, Highlight::None, "CMP-3: {what}: a tap on a complete game");
        pen_stroke(&mut d, Tool::Pen, (x, y), micro_center(last, 5));
        assert_eq!(d.app.ui.highlight, Highlight::None, "CMP-3: {what}: a stroke on a complete game");
        assert!(!d.app.is_writing() && d.app.live_stroke.is_none() && d.app.ui.pending_ink.is_none(), "CMP-3, INP-16: {what}");
        assert_eq!(d.app.next_deadline(), None, "INP-16: {what}: a timer runs on a complete game");
        check(&d);

        let mut d = Driver::new(607);
        let given = given_cell(&d.app.game);
        let v = highlight_number(&mut d, given);
        show_update_dialog(&mut d);
        assert_eq!(d.app.ui.highlight, Highlight::None, "HLT-2 items 2 and 4: {what}: the restart with the dialog");
        d.tap_micro(given, 5);
        assert_eq!(d.app.ui.highlight, Highlight::None, "UPD-10: {what}: a tap under the dialog");
        let (x, y) = pixel_center(layout::dialog_cancel());
        d.finger_tap(x, y);
        assert!(!d.app.update.dialog_shown(), "{what}: Later");
        assert_eq!(d.app.ui.highlight, Highlight::None, "HLT-2: {what}: no highlight after Later");
        // After the dialog, a tap makes a highlight again.
        d.tap_micro(given, 5);
        assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-3: {what}");
    }
}

#[test]
fn the_restart_dialog_shows_only_at_the_first_start_while_the_update_is_not_complete() {
    // UPD-10, UPD-13, HLT-2 item 2, MRK-12, MRK-15: all layouts, the three modes (LCH-9) and the two
    // saved values. The program starts again with a highlight or an x on the board. The dialog shows
    // exactly in the external mode with the frontend files and the saved value false. Under the dialog,
    // the pen writes no ink and makes no x. After "Later", the next start in the same state shows no
    // dialog. A start in the frontend mode sets the saved value to false, thus the dialog shows again.
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        for (mode, launch) in MODES {
            for shown in [false, true] {
                let what = format!("{o:?}, right-handed {right_handed}, {mode}, saved value {shown}");
                let mut d = Driver::new(609);
                // An x before the restart, also with a highlight (MRK-12, HLT-2: the two can show at the
                // same time).
                let (cell, digit) = refused_pair(&d.app.game);
                if shown {
                    let given = given_cell(&d.app.game);
                    highlight_number(&mut d, given);
                }
                d.tap_micro(cell, digit);
                assert!(d.app.ui.refused.is_some(), "{what}: the fixture has the x");
                assert_eq!(d.app.ui.highlight.digit().is_some(), shown, "HLT-2: {what}: the x keeps the highlight");
                d.app.settings.restart_dialog_shown = shown;
                restart_in(&mut d, launch);
                check(&d);
                let dialog = launch.restart_needed() && !shown;
                assert_eq!(d.app.update.dialog_shown(), dialog, "UPD-10: {what}: the dialog");
                let saved = match launch {
                    Launch::Frontend => false,
                    Launch::External(_) => shown || launch.restart_needed(),
                };
                assert_eq!(d.app.settings.restart_dialog_shown, saved, "UPD-10, UPD-13: {what}: the saved value");
                assert_eq!(d.app.settings_dirty, saved != shown, "UPD-10, UPD-13: {what}: the app saves only a change");
                assert_eq!(d.app.update.restart_needed(), launch.restart_needed(), "UPD-10: {what}: restart_needed");
                assert_eq!((d.app.ui.highlight, d.app.ui.refused, d.app.ui.question), (Highlight::None, None, None), "HLT-2 item 2, MRK-15: {what}");
                if !dialog {
                    continue;
                }
                // Under the dialog: no ink, no x, no change of the board.
                let before = state(&d);
                let empty = empty_cells(&d)[0];
                d.write_strokes(&digit_ink(empty, solution_at(&d.app.game, empty)));
                assert!(d.app.live_stroke.is_none() && d.app.ui.pending_ink.is_none(), "UPD-10: {what}: ink under the dialog");
                d.tap_micro(cell, digit);
                assert_eq!(d.app.ui.refused, None, "MRK-12: {what}: an x under the dialog");
                d.wait(d.app.pause_ms);
                assert_eq!(state(&d), before, "UPD-10: {what}: the board under the dialog");
                check(&d);
                let (x, y) = pixel_center(layout::dialog_cancel());
                d.finger_tap(x, y);
                assert!(!d.app.update.dialog_shown() && d.app.update.restart_needed() && !d.app.restart_ui, "UPD-10: {what}: Later");
                // The next start in this state: no dialog.
                restart_in(&mut d, launch);
                assert!(!d.app.update.dialog_shown() && !d.app.settings_dirty, "UPD-10: {what}: the second start");
                // UPD-13: the frontend mode sets the saved value to false. Then the dialog shows again.
                restart_in(&mut d, Launch::Frontend);
                assert!(!d.app.settings.restart_dialog_shown && !d.app.update.dialog_shown(), "UPD-13: {what}");
                restart_in(&mut d, launch);
                assert!(d.app.update.dialog_shown(), "UPD-10, UPD-13: {what}: the dialog shows again");
                check(&d);
            }
        }
    }
}

#[test]
fn leaving_the_board_removes_a_highlight_and_it_does_not_come_back() {
    // HLT-2 item 3, HLT-4: Help and Statistics, also with the "< Back" of each. All layouts.
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        for button in [Button::Help, Button::Statistics] {
            let what = format!("{o:?}, right-handed {right_handed}, {button:?}");
            let mut d = Driver::new(608);
            let given = given_cell(&d.app.game);
            d.button(Button::Menu);
            highlight_number(&mut d, given);
            d.button(button);
            assert_ne!(d.app.screen, Screen::Game, "{what}");
            assert_eq!(d.app.ui.highlight, Highlight::None, "HLT-4: {what}");
            let (x, y) = pixel_center(layout::back_button());
            d.finger_tap(x, y);
            assert_eq!(d.app.screen, Screen::Game, "{what}");
            assert_eq!(d.app.ui.highlight, Highlight::None, "HLT-4: {what}: the highlight does not come back");
            check(&d);
        }
    }
}

#[test]
fn turning_off_the_switch_removes_a_highlight_and_a_tap_then_makes_none() {
    // HLT-6, NAV-14: the panel stays open, the highlight goes at the release, and a redraw occurs. A tap
    // on a number makes no highlight, but it still removes the x and the "?". Turning the switch on does
    // not bring the highlight back. The other switches keep the highlight (HLT-7).
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let mut d = Driver::new(609);
        let given = given_cell(&d.app.game);
        d.button(Button::Menu);
        let v = highlight_number(&mut d, given);
        d.button(Button::Settings);
        for s in [Switch::HideMarksAutomatically, Switch::ColorCompletedGroups] {
            let (x, y) = switch_point(s);
            for _ in 0..2 {
                d.finger_tap(x, y);
                assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-7, NAV-14: {what}: the switch {s:?}");
            }
        }
        let (x, y) = switch_point(Switch::HighlightNumbers);
        d.app.redraw = false;
        d.send(Input::TouchDown { id: 1, x, y });
        assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-6: {what}: the press");
        d.send(Input::TouchUp { id: 1, x, y });
        assert_eq!(d.app.ui.highlight, Highlight::None, "HLT-6: {what}: the release");
        assert!(d.app.redraw, "HLT-6: {what}: the redraw");
        assert!(!d.app.settings.highlight_on, "{what}");
        assert_eq!(d.app.ui.menu.panel(), Some(Panel::Settings), "HLT-6, NAV-14: {what}: the panel stays open");
        // The switch on: no highlight comes back.
        d.finger_tap(x, y);
        assert_eq!(d.app.ui.highlight, Highlight::None, "HLT-6: {what}: the switch on again");
        d.finger_tap(x, y);
        d.button(Button::Settings);

        // The switch off: a tap on a number makes no highlight, but it removes the x and the "?".
        let (cell, digit) = refused_pair(&d.app.game);
        d.tap_micro(cell, digit);
        assert!(d.app.ui.refused.is_some(), "{what}: the fixture has the x");
        d.tap_micro(given, 5);
        assert_eq!(d.app.ui.highlight, Highlight::None, "HLT-6: {what}");
        assert_eq!(d.app.ui.refused, None, "MRK-15: {what}");
        let e = empty_cells(&d);
        d.write_strokes(&scribble_ink(e[0]));
        d.wait(d.app.pause_ms);
        assert!(d.app.ui.question.is_some(), "{what}: the fixture has the \"?\"");
        d.tap_micro(given, 5);
        assert_eq!(d.app.ui.highlight, Highlight::None, "HLT-6: {what}");
        assert_eq!(d.app.ui.question, None, "QST-4: {what}");
        check(&d);
    }
}

#[test]
fn no_other_input_changes_a_highlight() {
    // HLT-4, HLT-7, NAV-11, NAV-12, NAV-13, INP-1, INP-15: all layouts. A finger, a second finger, the menu,
    // the panels and their options, Undo, Redo and Restore, the eraser, a pen press off the board, a pen
    // press on the board with a panel, a turn, a suspension and the time keep the highlight.
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let mut d = Driver::new(610);
        let given = given_cell(&d.app.game);
        let e = empty_cells(&d);
        // The fixture has an entry and a mark, thus Undo, Redo and the eraser do an action.
        d.write(e[0], solution_at(&d.app.game, e[0]));
        let v = highlight_number(&mut d, given);
        let keep = |d: &Driver, why: &str| {
            assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-7: {what}: {why}");
            check(d);
        };

        // Fingers on the board.
        for cell in [given, e[0], e[1]] {
            let (x, y) = micro_center(cell, 5);
            d.finger_tap(x, y);
            keep(&d, "a finger on the board");
        }
        let (x, y) = micro_center(e[1], 5);
        d.send(Input::TouchDown { id: 1, x, y });
        d.send(Input::TouchDown { id: 2, x: x + 200.0, y });
        keep(&d, "a second finger");
        d.send(Input::TouchUp { id: 2, x: x + 200.0, y });
        d.send(Input::TouchUp { id: 1, x, y });
        keep(&d, "the release of two fingers");
        d.swipe(true);
        d.swipe(false);
        keep(&d, "a swipe");
        d.wait(OVERLAY_MS + WRITING_IDLE_MS + 500);
        keep(&d, "the time");

        // A finger off the board.
        let (x, y) = off_board_on_no_control();
        d.finger_tap(x, y);
        keep(&d, "a finger off the board");

        // The pen off the board, on no control.
        d.pen_tap(x, y);
        keep(&d, "a pen press off the board");
        d.send(Input::PenDown { x, y, tool: Tool::Eraser });
        d.send(Input::PenUp { x, y });
        keep(&d, "an eraser press off the board");

        // The menu, with a finger and with the pen.
        d.button(Button::Menu);
        keep(&d, "the menu opens");
        d.button(Button::Menu);
        keep(&d, "the menu closes");
        let (x, y) = button_center(Button::Menu);
        d.pen_tap(x, y);
        keep(&d, "the pen opens the menu");

        // The panels and their options.
        for panel in [Button::Hint, Button::Colors, Button::Settings, Button::Checkpoints, Button::NewGame] {
            d.button(panel);
            assert!(d.app.ui.menu.panel().is_some(), "{what}: {panel:?}");
            keep(&d, "a panel opens");
            d.button(panel);
            keep(&d, "a panel closes");
            let (x, y) = button_center(panel);
            d.pen_tap(x, y);
            keep(&d, "the pen opens a panel");

            // NAV-11, HLT-7: a finger and a pen on the board only close the panel, also if the pen moves.
            for stroke in [false, true] {
                let (x, y) = micro_center(e[2], 5);
                let before = state(&d);
                if stroke {
                    let mut last = (x, y);
                    d.send(Input::PenDown { x, y, tool: Tool::Pen });
                    assert!(d.app.live_stroke.is_none(), "NAV-11: {what}: no ink under a panel");
                    for k in 1..5 {
                        last = (x + 40.0 * k as f32, y);
                        d.send(Input::PenMove { x: last.0, y });
                        assert!(d.app.live_stroke.is_none() && d.app.ui.pending_ink.is_none(), "NAV-11: {what}: no ink under a panel");
                    }
                    d.send(Input::PenUp { x: last.0, y });
                } else {
                    d.finger_tap(x, y);
                }
                if d.app.ui.menu.panel().is_none() {
                    assert_eq!(state(&d), before, "NAV-11: {what}: {panel:?}");
                }
                keep(&d, "a press on the board with a panel");
                if d.app.ui.menu.panel().is_none() {
                    d.button(panel);
                }
            }
            if d.app.ui.menu.panel().is_some() {
                d.button(panel);
            }
        }

        // The options of the panels.
        d.button(Button::Colors);
        let (x, y) = color_point(Section::Clash, Color::Blue);
        d.finger_tap(x, y);
        keep(&d, "a color");
        d.pen_tap(x, y);
        keep(&d, "a color with the pen");
        d.button(Button::Colors);
        d.button(Button::NewGame);
        let x = d.app.ng_stops[1];
        d.finger_tap(x, layout::ng_slider_y() as f32);
        keep(&d, "the slider");
        d.button(Button::NewGame);

        // Undo, Redo and Restore.
        d.button(Button::Undo);
        assert_eq!(d.app.game.value_at(e[0]), 0, "{what}: the undo");
        keep(&d, "Undo");
        d.button(Button::Redo);
        assert_ne!(d.app.game.value_at(e[0]), 0, "{what}: the redo");
        keep(&d, "Redo");
        d.button(Button::Checkpoints);
        let (x, y) = exact_center(layout::ckp_save_row());
        d.finger_tap(x, y);
        assert_eq!(d.app.game.checkpoints.len(), 1, "{what}: the save");
        keep(&d, "Save checkpoint");
        d.button(Button::Checkpoints);
        d.button(Button::Undo);
        d.button(Button::Checkpoints);
        let (x, y) = exact_center(layout::ckp_button(0));
        d.finger_tap(x, y);
        keep(&d, "Restore");
        if d.app.ui.menu.panel().is_some() {
            d.button(Button::Checkpoints);
        }
        d.button(Button::Menu);

        // The eraser: on an entry, a mark, an empty cell, a starting number, and a stroke across cells.
        assert_ne!(d.app.game.value_at(e[0]), 0, "{what}: the entry is back");
        d.erase(e[0]);
        assert_eq!(d.app.game.value_at(e[0]), 0, "{what}: the eraser");
        keep(&d, "the eraser on an entry");
        d.erase(e[1]);
        keep(&d, "the eraser on an empty cell");
        d.erase(given);
        keep(&d, "the eraser on a starting number");
        pen_stroke(&mut d, Tool::Eraser, micro_center(e[1], 1), micro_center(e[3], 9));
        keep(&d, "an eraser stroke");

        // The eraser on waiting ink in its own cell: the ink goes, and the app does not read it.
        let ink = digit_ink(e[1], solution_at(&d.app.game, e[1]));
        d.write_strokes(&ink);
        keep(&d, "the ink waits");
        d.erase(e[1]);
        assert!(d.app.ui.pending_ink.is_none(), "INP-8: {what}");
        assert_eq!(d.app.game.value_at(e[1]), 0, "INP-8: {what}");
        keep(&d, "the eraser on waiting ink in its own cell");

        // A turn and a suspension, also on waiting ink: the ink goes, and the app does not read it.
        for waiting in [false, true] {
            if waiting {
                d.write_strokes(&digit_ink(e[1], solution_at(&d.app.game, e[1])));
            }
            let other = if o == layout::Orientation::Portrait { layout::Orientation::Landscape } else { layout::Orientation::Portrait };
            layout::set_orientation(other);
            d.app.rotate(App::placeholder_ng_stops());
            assert!(d.app.ui.pending_ink.is_none(), "NAV-13: {what}");
            keep(&d, "a turn");
            layout::set_orientation(o);
            d.app.rotate(App::placeholder_ng_stops());
            keep(&d, "a turn back");
            if waiting {
                d.write_strokes(&digit_ink(e[1], solution_at(&d.app.game, e[1])));
            }
            d.app.suspend();
            assert!(d.app.ui.pending_ink.is_none(), "PER-6: {what}");
            keep(&d, "a suspension");
            d.now += 60_000;
            d.app.tick(d.now);
            keep(&d, "the start after a suspension");
        }
    }
}

#[test]
fn a_highlight_stays_when_undo_removes_the_last_number_of_its_digit() {
    // HLT-8, HLT-3, HLT-5: a puzzle where only an entry has the digit. Undo and the Restore of a checkpoint
    // keep the highlight. It shows again when the digit comes back. A tap on that digit then removes it.
    // A generator puzzle can have no starting number of one digit: this seed has one.
    let game = new_game(9, 2); // Generator version 3: no starting number has the digit 7.
    let digit = (1..=9u8).find(|&v| cells().all(|c| game.value_at(c) != v)).expect("the seed has a digit with no starting number");
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let mut d = Driver::from(app_with_game(game.clone(), START_TIME, 3));
        assert_eq!(d.app.game, game, "the app uses the game");
        let cell = cells().find(|&c| d.app.game.solution[c.0 as usize][c.1 as usize] == digit).unwrap();
        d.write(cell, digit);
        assert_eq!(d.app.game.value_at(cell), digit, "the fixture has the entry");
        d.tap_micro(cell, 5);
        assert_eq!(d.app.ui.highlight, Highlight::Number(digit), "HLT-3: {what}");
        d.button(Button::Menu);

        d.button(Button::Undo);
        assert!(cells().all(|c| d.app.game.value_at(c) != digit), "{what}: no cell has the digit");
        assert_eq!(d.app.ui.highlight, Highlight::Number(digit), "HLT-8: {what}: Undo");
        check(&d);
        d.button(Button::Redo);
        assert_eq!(d.app.ui.highlight, Highlight::Number(digit), "HLT-8: {what}: Redo");
        d.button(Button::Undo);

        // The digit comes back by Redo: a tap on it removes the highlight.
        d.button(Button::Redo);
        assert_eq!(d.app.game.value_at(cell), digit, "{what}: the digit is back");
        assert_eq!(d.app.ui.highlight, Highlight::Number(digit), "HLT-8: {what}: the highlight shows again");
        d.tap_micro(cell, 2);
        assert_eq!(d.app.ui.highlight, Highlight::None, "HLT-8, HLT-3: {what}: the tap on the digit");
        check(&d);

        // Restore: a checkpoint with no entry of the digit. The highlight stays with no cell.
        d.tap_micro(cell, 2);
        assert_eq!(d.app.ui.highlight, Highlight::Number(digit), "{what}");
        d.button(Button::Undo);
        d.button(Button::Checkpoints);
        let (x, y) = exact_center(layout::ckp_save_row());
        d.finger_tap(x, y);
        assert_eq!(d.app.game.checkpoints.len(), 1, "{what}: the save");
        d.button(Button::Checkpoints);
        d.button(Button::Redo);
        assert_eq!(d.app.game.value_at(cell), digit, "{what}");
        d.button(Button::Checkpoints);
        let (x, y) = exact_center(layout::ckp_button(0));
        d.finger_tap(x, y);
        assert!(cells().all(|c| d.app.game.value_at(c) != digit), "{what}: the Restore removes the digit");
        assert_eq!(d.app.ui.highlight, Highlight::Number(digit), "HLT-8: {what}: Restore");
        check(&d);
    }
}

#[test]
fn a_touch_less_than_150_ms_after_a_pen_lift_has_no_effect() {
    // INP-20, QST-4, MRK-15, INP-15: all layouts, at each limit, after a lift of the pen and of the eraser.
    // The press, a movement and a release that comes later do nothing. At 150 ms, the touch operates.
    assert_eq!(HAND_TOUCH_MS, 150, "INP-20");
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        for tool in [Tool::Pen, Tool::Eraser] {
            for (ms, button) in [(0, Button::Colors), (10, Button::Undo), (97, Button::Menu), (149, Button::Colors), (149, Button::Undo), (149, Button::Menu), (149, Button::Help), (149, Button::Close)] {
                let what = format!("{o:?}, right-handed {right_handed}, {tool:?}, {ms} ms, {button:?}");
                let mut d = Driver::new(611);
                let (cell, mark) = free_spot(&d);
                d.tap_micro(cell, mark);
                d.button(Button::Menu);
                let scribble = empty_cells(&d).into_iter().find(|&c| c != cell).unwrap();
                d.write_strokes(&scribble_ink(scribble));
                if tool == Tool::Pen {
                    // The press of a refused tap reads the ink: the "?". The lift shows the x.
                    let (r, digit) = refused_pairs(&d.app.game).into_iter().find(|p| p.0 != scribble).unwrap();
                    d.tap_micro(r, digit);
                    assert!(d.app.ui.refused.is_some(), "{what}: the fixture has the x");
                } else {
                    let (x, y) = off_board_on_no_control();
                    d.send(Input::PenDown { x, y, tool });
                    d.send(Input::PenUp { x, y });
                }
                assert!(d.app.ui.question.is_some(), "{what}: the fixture has the \"?\"");
                let (question, refused, menu, board) = (d.app.ui.question, d.app.ui.refused, d.app.ui.menu, state(&d));
                let (x, y) = button_center(button);
                d.touch_down_after_lift(ms, x, y);
                let same = |d: &Driver, event: &str| {
                    assert_eq!(d.app.ui.question, question, "QST-4, INP-20: {what}: {event}");
                    assert_eq!(d.app.ui.refused, refused, "MRK-15, INP-20: {what}: {event}");
                    assert_eq!((d.app.ui.menu, d.app.screen, d.app.quit), (menu, Screen::Game, false), "INP-15, INP-20: {what}: {event}");
                    assert_eq!(state(d), board, "INP-20: {what}: {event}");
                    check(d);
                };
                same(&d, "the press");
                d.send_at_once(Input::TouchMove { id: 1, x: x + 1.0, y });
                same(&d, "the movement");
                d.send_at_once(Input::TouchUp { id: 1, x, y });
                same(&d, "the release");
            }
        }

        let what = format!("{o:?}, right-handed {right_handed}");

        // The release comes long after the press: it still has no effect.
        let mut d = Driver::new(612);
        d.button(Button::Menu);
        let (x, y) = off_board_on_no_control();
        d.pen_tap(x, y);
        let (bx, by) = button_center(Button::Colors);
        d.touch_down_after_lift(149, bx, by);
        d.wait(2000);
        d.send(Input::TouchMove { id: 1, x: bx, y: by });
        d.send(Input::TouchUp { id: 1, x: bx, y: by });
        assert_eq!(d.app.ui.menu.panel(), None, "INP-20: {what}: a late release");

        // 150 ms: the touch operates. A touch that comes after a hand touch operates also.
        let mut d = Driver::new(613);
        d.button(Button::Menu);
        let (cell, digit) = refused_pair(&d.app.game);
        let scribble = empty_cells(&d).into_iter().find(|&c| c != cell).unwrap();
        d.write_strokes(&scribble_ink(scribble));
        d.tap_micro(cell, digit);
        assert!(d.app.ui.refused.is_some() && d.app.ui.question.is_some(), "{what}: the fixture has the x and the \"?\"");
        d.touch_down_after_lift(150, bx, by);
        assert_eq!(d.app.ui.refused, None, "MRK-15, INP-20: {what}: the press at 150 ms removes the x");
        assert_eq!(d.app.ui.question, None, "QST-4, INP-20: {what}: the press at 150 ms removes the \"?\"");
        d.send(Input::TouchUp { id: 1, x: bx, y: by });
        assert_eq!(d.app.ui.menu.panel(), Some(Panel::Colors), "INP-20: {what}: the touch at 150 ms operates");
        d.button(Button::Colors);

        // A slider, Start new game and a switch do not operate for a hand touch.
        d.button(Button::NewGame);
        let slider = d.app.ui.slider;
        let (here, to) = (d.app.ng_stops[slider as usize], d.app.ng_stops[(slider as usize + 1) % 3]);
        d.pen_tap(here, layout::ng_slider_y() as f32);
        d.hand_tap(to, layout::ng_slider_y() as f32);
        assert_eq!(d.app.ui.slider, slider, "INP-20: {what}: the slider");
        let start = (layout::ng_panel().x0 as f32 + 100.0, (layout::tb_bottom_y() + 56) as f32);
        let seed = d.app.game.seed;
        d.pen_tap(here, layout::ng_slider_y() as f32);
        d.hand_tap(start.0, start.1);
        assert_eq!(d.app.game.seed, seed, "INP-20: {what}: Start new game");
        d.button(Button::NewGame);

        d.button(Button::Settings);
        let settings = d.app.settings.clone();
        let (x, y) = switch_point(Switch::HighlightNumbers);
        d.pen_tap(x, y);
        let after_pen = d.app.settings.clone();
        assert_ne!(after_pen, settings, "{what}: the pen operates the switch");
        d.hand_tap(x, y);
        assert_eq!(d.app.settings, after_pen, "INP-20: {what}: the switch");

        // A hand touch on the other screens.
        let mut d = Driver::new(614);
        d.button(Button::Menu);
        d.button(Button::Help);
        let page = d.app.manual_page;
        let (nx, ny) = pixel_center(layout::next_arrow());
        d.pen_tap(nx, ny);
        let page_after_pen = d.app.manual_page;
        assert_eq!(page_after_pen, page + 1, "{what}: the pen operates the arrow");
        d.hand_tap(nx, ny);
        assert_eq!(d.app.manual_page, page_after_pen, "INP-20: {what}: the arrow");
        assert!(not_on_a_control(800.0, 1000.0), "{what}");
        d.pen_tap(800.0, 1000.0);
        d.hand_down(1200.0, 1000.0);
        d.send_at_once(Input::TouchMove { id: 1, x: 500.0, y: 1000.0 });
        d.send_at_once(Input::TouchUp { id: 1, x: 300.0, y: 1000.0 });
        assert_eq!(d.app.manual_page, page_after_pen, "INP-20: {what}: the swipe");
        d.pen_tap(800.0, 1000.0);
        let (bx, by) = pixel_center(layout::back_button());
        d.hand_tap(bx, by);
        assert_eq!(d.app.screen, Screen::Manual, "INP-20: {what}: < Back");

        // The update dialog: its buttons do not operate for a hand touch.
        let mut d = Driver::new(615);
        show_update_dialog(&mut d);
        d.pen_tap(5.0, 5.0);
        let (x, y) = pixel_center(layout::dialog_cancel());
        d.hand_tap(x, y);
        assert!(d.app.update.dialog_shown(), "INP-20: {what}: Later");
        d.pen_tap(5.0, 5.0);
        let (x, y) = pixel_center(layout::dialog_delete());
        d.hand_tap(x, y);
        assert!(d.app.update.dialog_shown() && !d.app.restart_ui, "INP-20: {what}: Restart");

        // A hand touch while a finger stays: a second finger, but it does not remove the x (INP-15).
        let mut d = Driver::new(616);
        let on_board = micro_center((4, 4), 5);
        d.send(Input::TouchDown { id: 1, x: on_board.0, y: on_board.1 });
        let (cell, digit) = refused_pair(&d.app.game);
        d.tap_micro(cell, digit);
        let x = d.app.ui.refused;
        assert!(x.is_some(), "{what}");
        d.send_at_once(Input::TouchDown { id: 2, x: on_board.0 + 100.0, y: on_board.1 });
        assert_eq!(d.app.ui.refused, x, "INP-20, MRK-15: {what}: a hand touch as a second finger");
        d.send_at_once(Input::TouchUp { id: 2, x: on_board.0 + 100.0, y: on_board.1 });
        d.send_at_once(Input::TouchUp { id: 1, x: on_board.0, y: on_board.1 });
        assert_eq!(d.app.ui.refused, x, "INP-20, MRK-15: {what}");
    }
}

#[test]
fn a_finger_press_does_not_read_the_ink_or_stop_the_writing() {
    // INP-1, INP-12, INP-15, INP-16, INP-21: on the board, on a control and off the board. The release of a
    // control on the control reads the ink and stops the timer. A release off the control does nothing.
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let mut d = Driver::new(617);
        d.button(Button::Menu);
        let e = empty_cells(&d);
        let v = solution_at(&d.app.game, e[0]);
        let ink = digit_ink(e[0], v);
        d.write_strokes(&ink);
        let lift = d.now;
        let waits = |d: &Driver, why: &str| {
            assert!(d.app.ui.pending_ink.is_some(), "INP-21: {what}: {why}");
            assert!(d.app.is_writing(), "INP-21: {what}: {why}");
            assert_eq!(d.app.game.value_at(e[0]), 0, "INP-21: {what}: {why}");
        };

        // The press on the board, off the board and on a control, with no release on a control.
        let (ox, oy) = off_board_on_no_control();
        for (x, y) in [micro_center(e[1], 5), micro_center(given_cell(&d.app.game), 5), (ox, oy)] {
            d.send(Input::TouchDown { id: 1, x, y });
            waits(&d, "a finger press");
            d.send(Input::TouchUp { id: 1, x, y });
            waits(&d, "a finger release that is not on a control");
        }
        // The press on a control and a release off the control: no action, no read.
        let (bx, by) = button_center(Button::Colors);
        d.send(Input::TouchDown { id: 1, x: bx, y: by });
        waits(&d, "a finger press on a control");
        d.send(Input::TouchUp { id: 1, x: ox, y: oy });
        waits(&d, "a release off the control");
        assert_eq!(d.app.ui.menu.panel(), None, "INP-21: {what}: a release off the control");
        // INP-5: the time of the pause does not change.
        assert_eq!(d.app.next_deadline(), Some(lift + RECOGNITION_PAUSE_MS), "INP-5: {what}");

        // The release on the control reads the ink and does the action.
        d.send(Input::TouchDown { id: 1, x: bx, y: by });
        waits(&d, "a finger press on a control");
        d.send(Input::TouchUp { id: 1, x: bx, y: by });
        assert!(d.app.ui.pending_ink.is_none(), "INP-21: {what}: the release reads the ink");
        assert_eq!(d.app.game.value_at(e[0]), v, "INP-21: {what}: the release reads the ink");
        assert!(!d.app.is_writing(), "INP-21: {what}: the release stops the timer");
        assert_eq!(d.app.ui.menu.panel(), Some(Panel::Colors), "{what}: the action");
        d.button(Button::Colors);

        // The timer alone, with no ink: a finger press does not stop it, the release of a control does.
        let given = given_cell(&d.app.game);
        pen_stroke(&mut d, Tool::Pen, micro_center(given, 1), micro_center(given, 9));
        assert!(d.app.is_writing(), "INP-16: {what}: the timer");
        d.send(Input::TouchDown { id: 1, x: bx, y: by });
        assert!(d.app.is_writing(), "INP-16, INP-21: {what}: the finger press");
        d.send(Input::TouchUp { id: 1, x: bx, y: by });
        assert!(!d.app.is_writing(), "INP-21: {what}: the release");
        d.button(Button::Colors);
        check(&d);
    }
}

#[test]
fn a_pen_touch_from_a_filled_cell_shows_no_ink_and_starts_no_pen_area() {
    // INP-22, INP-2, INP-7, HLT-9: a tap and a stroke from a starting number and from an entry, also while
    // the player writes. A stroke from an empty cell across a filled cell shows ink. All layouts.
    for (o, right_handed, mode, launch) in layouts_and_modes() {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}, {mode}");
        let mut d = driver_in(launch, true, 618);
        let e = empty_cells(&d);
        d.write(e[0], solution_at(&d.app.game, e[0]));
        d.wait(WRITING_IDLE_MS);
        let given = given_cell(&d.app.game);
        for (from, writes) in [(given, false), (e[0], false), (given, true), (e[0], true)] {
            let what = format!("{what}, the cell {from:?}, the player writes {writes}");
            if writes {
                // A stroke on a filled cell starts the timer, with no ink.
                pen_stroke(&mut d, Tool::Pen, micro_center(given, 1), micro_center(given, 9));
                assert!(d.app.is_writing(), "{what}");
            }
            let before = state(&d);
            // The tap.
            let (x, y) = micro_center(from, 5);
            d.send(Input::PenDown { x, y, tool: Tool::Pen });
            assert!(d.app.live_stroke.is_none(), "INP-22: {what}: the ink of a tap");
            assert!(d.app.writing_stroke().is_none(), "INP-22: {what}: the pen area of a tap");
            assert!(d.app.is_writing(), "HLT-9: {what}: the redraw of a tap waits for its lift");
            d.send(Input::PenUp { x, y });
            assert!(d.app.ui.pending_ink.is_none() && d.app.live_stroke.is_none(), "INP-22: {what}");
            assert!(!d.app.is_writing(), "INP-16: {what}: a tap on a number does not write");

            // The stroke, in the micro-cell and then out of the cell.
            if writes {
                pen_stroke(&mut d, Tool::Pen, micro_center(given, 1), micro_center(given, 9));
            }
            d.send(Input::PenDown { x, y, tool: Tool::Pen });
            for k in 1..6 {
                d.send(Input::PenMove { x: x + 50.0 * k as f32, y: y + 30.0 * k as f32 });
                assert!(d.app.live_stroke.is_none(), "INP-22: {what}: the ink of a stroke");
                assert!(d.app.writing_stroke().is_none(), "INP-22: {what}: the pen area of a stroke");
                assert!(d.app.ui.pending_ink.is_none(), "INP-22: {what}: the ink of a stroke");
                check(&d);
            }
            d.send(Input::PenUp { x: x + 250.0, y: y + 150.0 });
            assert!(d.app.ui.pending_ink.is_none() && d.app.live_stroke.is_none(), "INP-22: {what}");
            assert_eq!(state(&d), before, "INP-7: {what}");
            d.wait(WRITING_IDLE_MS);
        }

        // A stroke from an empty cell across a filled cell shows ink, from the first cell.
        let (x0, y0) = micro_center(e[1], 5);
        let (x1, y1) = micro_center(given, 5);
        d.send(Input::PenDown { x: x0, y: y0, tool: Tool::Pen });
        assert!(d.app.live_stroke.is_some(), "INP-2: {what}: a press on an empty cell shows ink");
        let mut last = 0;
        for k in 1..=10 {
            d.send(Input::PenMove { x: x0 + (x1 - x0) * k as f32 / 10.0, y: y0 + (y1 - y0) * k as f32 / 10.0 });
            let n = d.app.live_stroke.as_ref().expect("the ink stays on a filled cell").len();
            assert!(n > last, "INP-22: {what}: the ink continues");
            last = n;
            assert!(d.app.writing_stroke().is_some() || layout::board_micro(x0, y0) == layout::board_micro(x0 + (x1 - x0) * k as f32 / 10.0, y0 + (y1 - y0) * k as f32 / 10.0), "INP-2: {what}");
        }
        d.send(Input::PenUp { x: x1, y: y1 });
        assert_eq!(d.app.ui.pending_ink.as_ref().map(|i| i.cell), Some(e[1]), "INP-22, INP-12: {what}: the ink belongs to the cell where the touch started");
        d.wait(d.app.pause_ms + OVERLAY_MS);
        check(&d);
    }
}

#[test]
fn a_finger_redo_that_fills_the_cell_of_the_touch_stops_the_pen_area_and_the_ink() {
    // INP-22, INP-24, HLT-3: the pen is down on an empty cell while the player writes, thus the area starts
    // at the press. A finger Redo fills that cell. The area stops at once. If the pen then stays in the
    // micro-cell, it is a tap on a number. If the pen leaves it, the app removes the ink.
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        for stroke in [false, true] {
            let what = format!("{o:?}, right-handed {right_handed}, stroke {stroke}");
            let mut d = Driver::new(619);
            let e = empty_cells(&d);
            let v = solution_at(&d.app.game, e[0]);
            d.write(e[0], v);
            d.button(Button::Menu);
            d.button(Button::Undo);
            assert_eq!(d.app.game.value_at(e[0]), 0, "{what}: the fixture has the redo");
            let given = given_cell(&d.app.game);
            pen_stroke(&mut d, Tool::Pen, micro_center(given, 1), micro_center(given, 9));
            assert!(d.app.is_writing(), "{what}: the player writes");

            let (x, y) = micro_center(e[0], 5);
            d.send(Input::PenDown { x, y, tool: Tool::Pen });
            assert!(d.app.writing_stroke().is_some(), "INP-24: {what}: the area starts at the press");
            let (bx, by) = button_center(Button::Redo);
            d.send(Input::TouchDown { id: 1, x: bx, y: by });
            assert!(d.app.writing_stroke().is_some(), "INP-21: {what}: the finger press changes nothing");
            d.send(Input::TouchUp { id: 1, x: bx, y: by });
            assert_eq!(d.app.game.value_at(e[0]), v, "{what}: the redo");
            assert!(d.app.writing_stroke().is_none(), "INP-22: {what}: the area on a filled cell");
            check(&d);
            if stroke {
                d.send(Input::PenMove { x: x + 120.0, y: y + 120.0 });
                assert!(d.app.writing_stroke().is_none(), "INP-22: {what}: the area on a filled cell");
                assert!(d.app.ui.pending_ink.is_none(), "INP-22: {what}");
                d.send(Input::PenUp { x: x + 120.0, y: y + 120.0 });
                assert_eq!(d.app.ui.highlight, Highlight::None, "{what}: the stroke is not a tap");
            } else {
                d.send(Input::PenUp { x, y });
                assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-3: {what}: the tap is on a number now");
            }
            assert!(d.app.live_stroke.is_none() && d.app.ui.pending_ink.is_none(), "INP-22: {what}");
            check(&d);
        }
    }
}

#[test]
fn a_finger_redo_that_completes_the_game_during_a_stroke_starts_no_timer() {
    // INP-16, CMP-3: the timer runs only on a game that is not complete. The pen is down on a filled cell or
    // on an empty cell, and a finger Redo completes the game. The lift starts no timer, and no ink stays.
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        for on_filled in [true, false] {
            let what = format!("{o:?}, right-handed {right_handed}, on a filled cell {on_filled}");
            let (g, x) = last_cell_game(109, false);
            let mut d = Driver::from(app_with_game(g, START_TIME, 3));
            d.button(Button::Menu);
            let from = if on_filled { given_cell(&d.app.game) } else { x };
            let (px, py) = micro_center(from, 5);
            d.send(Input::PenDown { x: px, y: py, tool: Tool::Pen });
            d.send(Input::PenMove { x: px + 60.0, y: py + 60.0 });
            let (bx, by) = button_center(Button::Redo);
            d.send(Input::TouchDown { id: 1, x: bx, y: by });
            d.send(Input::TouchUp { id: 1, x: bx, y: by });
            assert!(d.app.game.completed, "{what}: the redo completes the game");
            d.send(Input::PenMove { x: px + 90.0, y: py + 60.0 });
            d.send(Input::PenUp { x: px + 90.0, y: py + 60.0 });
            assert!(!d.app.is_writing(), "INP-16: {what}: a timer runs on a complete game");
            assert_eq!(d.app.next_deadline(), None, "INP-16: {what}");
            assert!(d.app.live_stroke.is_none() && d.app.ui.pending_ink.is_none(), "CMP-3: {what}");
            check(&d);
        }
    }
}

#[test]
fn the_pen_area_starts_at_each_pen_down_on_an_empty_cell() {
    // INP-2, INP-16, INP-24: each pen press on an empty cell starts the area at the pen down: the first
    // stroke of a session, a stroke while ink waits, a tap, and a press after the timer ended. A tap
    // starts no timer. A pen press that does not write stops the timer. A finger press does not.
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let mut d = Driver::new(620);
        let e = empty_cells(&d);
        let given = given_cell(&d.app.game);

        // The first stroke: the area from the pen down, also in the micro-cell.
        let (x, y) = micro_center(e[0], 5);
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        assert!(d.app.live_stroke.is_some() && d.app.pen_cell() == Some(e[0]), "INP-24: {what}: the pen down of the first stroke");
        d.send(Input::PenMove { x: x + 1.0, y: y + 1.0 });
        assert_eq!(d.app.pen_cell(), Some(e[0]), "INP-24: {what}: in the micro-cell");
        d.send(Input::PenMove { x: x + 60.0, y: y + 60.0 });
        assert!(d.app.writing_stroke().is_some(), "INP-2: {what}: the pen left the micro-cell");
        d.send(Input::PenUp { x: x + 60.0, y: y + 60.0 });
        assert!(d.app.is_writing() && d.app.pen_cell() == Some(e[0]), "INP-16: {what}: the area stays on the cell of the waiting ink");

        // Ink waits: a press in the same cell and in a different cell starts the area at the pen down.
        for cell in [e[0], e[1]] {
            let (x, y) = micro_center(cell, 5);
            assert!(d.app.is_writing(), "{what}");
            d.send(Input::PenDown { x, y, tool: Tool::Pen });
            assert_eq!(d.app.pen_cell(), Some(cell), "INP-24: {what}: the pen down on {cell:?}");
            d.send(Input::PenMove { x: x + 60.0, y: y + 60.0 });
            d.send(Input::PenUp { x: x + 60.0, y: y + 60.0 });
        }

        // A tap starts the area at the pen down. It stops the timer, and the next press starts the
        // area again at its pen down.
        let tap_cell = e[2];
        let (x, y) = micro_center(tap_cell, free_digits(&d, tap_cell)[0]);
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        assert_eq!(d.app.pen_cell(), Some(tap_cell), "INP-24: {what}: the tap");
        d.send(Input::PenUp { x, y });
        assert!(!d.app.is_writing() && d.app.pen_cell().is_none(), "INP-24: {what}: a tap starts no timer");
        // A digit that a peer of e[3] has: a tap on it shows an x and adds no mark. Thus the micro-cell
        // shows no mark at the next presses (INP-24: a press on a mark starts the area only when the pen
        // leaves the micro-cell).
        let refused = (1..=9u8).find(|v| !free_digits(&d, e[3]).contains(v)).expect("a peer of e[3] has a digit");
        let (x, y) = micro_center(e[3], refused);
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        assert_eq!(d.app.pen_cell(), Some(e[3]), "INP-24: {what}: the press after the tap");
        d.send(Input::PenUp { x, y });
        d.wait(d.app.pause_ms + OVERLAY_MS);

        // A press after the timer ended also starts the area at the pen down (INP-16: the timer is 1 s).
        for ms in [WRITING_IDLE_MS - 1, WRITING_IDLE_MS] {
            pen_stroke(&mut d, Tool::Pen, micro_center(given, 1), micro_center(given, 9));
            assert_eq!(d.app.game.marks_at(e[3]), 0, "{what}: the fixture has no mark in e[3]");
            let (x, y) = micro_center(e[3], refused);
            d.wait(ms);
            assert_eq!(d.app.is_writing(), ms < WRITING_IDLE_MS, "INP-16: {what}: the timer {ms} ms after the last stroke");
            d.send(Input::PenDown { x, y, tool: Tool::Pen });
            assert_eq!(d.app.pen_cell(), Some(e[3]), "INP-24: {what}: the press {ms} ms after the last stroke");
            d.send(Input::PenUp { x, y });
            d.wait(WRITING_IDLE_MS + OVERLAY_MS);
        }

        // A press on a filled cell starts no area (INP-22).
        let (x, y) = micro_center(given, 5);
        d.send(Input::PenDown { x, y, tool: Tool::Pen });
        assert!(d.app.pen_cell().is_none() && d.app.writing_stroke().is_none(), "INP-22: {what}");
        d.send(Input::PenUp { x, y });

        // These stop the timer: a pen press off the board and the eraser (INP-16).
        pen_stroke(&mut d, Tool::Pen, micro_center(given, 1), micro_center(given, 9));
        let (ox, oy) = off_board_on_no_control();
        d.pen_tap(ox, oy);
        assert!(!d.app.is_writing(), "INP-16: {what}: a pen press off the board");
        pen_stroke(&mut d, Tool::Pen, micro_center(given, 1), micro_center(given, 9));
        d.erase(e[4]);
        assert!(!d.app.is_writing(), "INP-16: {what}: the eraser");
        check(&d);
    }
}

#[test]
fn the_recognition_pause_is_1_s_and_it_starts_at_the_pen_lift() {
    // INP-5, INP-16, INP-23: the time that the pen stays down does not count. A new stroke in the same cell
    // stops the pause, and the lift starts it again. The timer has the same value as the pause.
    assert_eq!(RECOGNITION_PAUSE_MS, 1000, "INP-23");
    assert_eq!(WRITING_IDLE_MS, RECOGNITION_PAUSE_MS, "INP-16");
    let mut d = Driver::new(621);
    assert_eq!(d.app.pause_ms, 1000, "INP-23: the app uses the value of the source");
    // The first empty cell whose ink leaves the micro-cell of the pen down at the middle point of the
    // first stroke: then the touch is writing (INP-2) while the pen stays down. The new game is
    // symmetric (DIF-9), thus the cell depends on its board.
    let (cell, ink) = empty_cells(&d)
        .into_iter()
        .map(|c| (c, digit_ink(c, solution_at(&d.app.game, c))))
        .find(|(_, ink)| {
            let s = &ink[0];
            layout::board_micro(s[0].0, s[0].1) != layout::board_micro(s[s.len() / 2].0, s[s.len() / 2].1)
        })
        .expect("an empty cell whose first stroke leaves its first micro-cell");
    let s = &ink[0];
    d.send(Input::PenDown { x: s[0].0, y: s[0].1, tool: Tool::Pen });
    d.send(Input::PenMove { x: s[s.len() / 2].0, y: s[s.len() / 2].1 });
    assert_eq!(d.app.ui.pending_ink.as_ref().map(|p| p.cell), Some(cell), "INP-2: the touch is writing");
    // The pen stays down for 3 s: no read.
    d.wait(3000);
    assert!(d.app.ui.pending_ink.is_some() && d.app.game.value_at(cell) == 0, "INP-5: the pause starts at the pen lift");
    assert_eq!(d.app.next_deadline(), None, "INP-5: no timer while the pen is down");
    d.send(Input::PenUp { x: s[s.len() - 1].0, y: s[s.len() - 1].1 });
    let lift = d.now;
    assert_eq!(d.app.next_deadline(), Some(lift + 1000), "INP-5, INP-16");
    d.wait(989);
    assert_eq!(d.app.game.value_at(cell), 0, "INP-5: 989 ms");
    assert!(d.app.is_writing(), "INP-16: 989 ms");

    // A new stroke in the same cell at 999 ms stops the pause (`Driver::send` adds 10 ms): the pen stays
    // down for 2 s, no read.
    d.send(Input::PenDown { x: s[0].0, y: s[0].1, tool: Tool::Pen });
    d.wait(2000);
    assert!(d.app.ui.pending_ink.is_some() && d.app.game.value_at(cell) == 0, "INP-5: a new stroke stops the pause");
    d.send(Input::PenUp { x: s[0].0 + 1.0, y: s[0].1 });
    let lift = d.now;
    assert_eq!(d.app.next_deadline(), Some(lift + 1000), "INP-5: the lift starts the pause again");
    d.wait(999);
    assert!(d.app.ui.pending_ink.is_some(), "INP-5: 999 ms after the second lift");
    d.wait(1);
    assert!(d.app.ui.pending_ink.is_none(), "INP-5: 1000 ms after the second lift");
    check(&d);
}

#[test]
fn the_pause_has_one_source_and_the_manifest_does_not_set_it() {
    // INP-23: no AppLoad manifest of the app sets the pause, in the frontend mode (`manifest.json`) and in
    // the external mode (`external.manifest.json`): each manifest in `appload/` has no environment and
    // does not give the pause. No other file of the AppLoad folders (also `backend/entry`, which starts
    // the program in the frontend mode, and `make-folder.sh`, which copies the manifests) and no Dockerfile gives the
    // pause. No source file reads an environment variable for the pause.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![root.join("appload")];
    let mut manifests = Vec::new();
    while let Some(path) = files.pop() {
        if path.is_dir() {
            files.extend(std::fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
            continue;
        }
        let bytes = std::fs::read(&path).unwrap();
        assert!(!bytes.windows(5).any(|w| w == b"PAUSE"), "INP-23: {path:?} gives the pause");
        let name = path.file_name().unwrap().to_str().unwrap();
        if name.ends_with("manifest.json") {
            let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            assert!(json.get("environment").is_none(), "INP-23: {path:?} has an environment");
            manifests.push(path.strip_prefix(root).unwrap().to_path_buf());
        }
    }
    for name in ["appload/sudoku/manifest.json", "appload/sudoku/external.manifest.json"] {
        assert!(manifests.iter().any(|m| m == std::path::Path::new(name)), "INP-23: the test did not read {name}");
    }
    for entry in std::fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.file_name().unwrap().to_str().unwrap().starts_with("Dockerfile") {
            assert!(!std::fs::read_to_string(&path).unwrap().contains("PAUSE"), "INP-23: {path:?} gives the pause");
        }
    }
    let mut files = vec![root.join("src")];
    let mut sources = 0;
    while let Some(path) = files.pop() {
        if path.is_dir() {
            files.extend(std::fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
        } else if path.extension().is_some_and(|e| e == "rs") {
            sources += 1;
            let text = std::fs::read_to_string(&path).unwrap();
            assert!(!text.contains("RECOGNITION_PAUSE_MS\""), "INP-23: {path:?} reads the pause from the environment");
            assert!(!text.contains("PAUSE_MS\")"), "INP-23: {path:?} reads the pause from the environment");
        }
    }
    assert!(sources > 10, "the test did not read the source");
}

// ---- HNT-1, HNT-2, HNT-7, NAV-11, NAV-12, NAV-16: the lightbulb, the Hint panel and the highlight of
// the revealed numbers, in all layouts.

/// Opens the menu and the Hint panel if they are not open.
fn open_hint(d: &mut Driver) {
    if !d.app.ui.menu.is_open() {
        d.button(Button::Menu);
    }
    if d.app.ui.menu.panel() != Some(Panel::Hint) {
        d.button(Button::Hint);
    }
    assert_eq!(d.app.ui.menu.panel(), Some(Panel::Hint), "HNT-1: the panel opens");
}

/// Opens the Hint panel and taps the row "Reveal one number". Returns the revealed cell.
fn reveal(d: &mut Driver) -> Cell {
    open_hint(d);
    let before = d.app.game.value;
    let (x, y) = pixel_center(layout::hint_row());
    d.finger_tap(x, y);
    cells().find(|&(r, c)| before[r as usize][c as usize] != d.app.game.value[r as usize][c as usize]).expect("HNT-4: a reveal")
}

/// A tap with the pen tip (0), the eraser end (1) or a finger (2).
fn tool_tap(d: &mut Driver, tool: u8, (x, y): (f32, f32)) {
    match tool {
        0 => d.pen_tap(x, y),
        1 => {
            d.send(Input::PenDown { x, y, tool: Tool::Eraser });
            d.send(Input::PenUp { x, y });
        }
        _ => d.finger_tap(x, y),
    }
}

/// An empty cell whose micro-cell 5 is not below the Hint panel in the current layout.
fn cell_outside_hint_panel(d: &Driver) -> Cell {
    let panel = layout::hint_panel(d.app.game.hint_state());
    let r = layout::hint_panel(sudoku::game::HintState::Clash);
    empty_cells(d)
        .into_iter()
        .find(|&c| {
            let (x, y) = micro_center(c, 5);
            !panel.contains(x, y) && !r.contains(x, y)
        })
        .expect("an empty cell outside the panel")
}

/// A cell of the board that the open panel does not cover (the full cell).
fn cell_outside_open_panel(d: &Driver) -> Cell {
    let panel = match d.app.ui.menu.panel().expect("a panel") {
        Panel::Hint => layout::hint_panel(d.app.game.hint_state()),
        Panel::Colors => layout::colors_panel(),
        Panel::Settings => layout::settings_panel(d.app.update.has_row()),
        Panel::NewGame => layout::ng_panel(),
        Panel::Checkpoints => layout::ckp_panel(d.app.game.checkpoints.len()),
    };
    cells()
        .find(|&c| {
            let (x, y) = layout::cell_origin(c);
            let n = layout::cell_size();
            [(x, y), (x + n, y), (x, y + n), (x + n, y + n)].iter().all(|&(px, py)| !panel.contains(px as f32, py as f32))
        })
        .expect("a cell outside the panel")
}

#[test]
fn the_lightbulb_opens_and_closes_the_hint_panel_with_each_tool() {
    // HNT-1, NAV-12, NAV-11: the pen, the eraser end and a finger operate the lightbulb in the same way.
    // A different panel button changes the panel. The menu button, Undo and Redo only close the panel.
    // A press on the board only closes it, and no ink starts while it is open.
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let mut d = Driver::new(620);
        let e = empty_cells(&d);
        d.write(e[0], solution_at(&d.app.game, e[0]));
        d.button(Button::Menu);
        let bulb = button_center(Button::Hint);
        for tool in 0..3 {
            tool_tap(&mut d, tool, bulb);
            assert_eq!(d.app.ui.menu.panel(), Some(Panel::Hint), "HNT-1: {what}: tool {tool} opens the panel");
            check(&d);
            tool_tap(&mut d, tool, bulb);
            assert_eq!(d.app.ui.menu, Menu::Open(None), "HNT-1: {what}: tool {tool} closes the panel");
        }
        for other in [Button::Colors, Button::Settings, Button::Checkpoints, Button::NewGame] {
            d.button(Button::Hint);
            d.button(other);
            assert!(d.app.ui.menu.panel().is_some_and(|p| p != Panel::Hint), "NAV-12: {what}: {other:?} changes the panel");
            d.button(Button::Hint);
            assert_eq!(d.app.ui.menu.panel(), Some(Panel::Hint), "NAV-12: {what}: the lightbulb changes the panel from {other:?}");
            d.button(Button::Hint);
        }
        for b in [Button::Menu, Button::Undo, Button::Redo] {
            d.button(Button::Hint);
            let before = state(&d);
            d.button(b);
            assert_eq!((d.app.ui.menu, state(&d)), (Menu::Open(None), before), "NAV-12: {what}: {b:?} only closes the Hint panel");
        }
        // NAV-11, HNT-1: a pen stroke and a pen tap on the board only close the panel. No ink starts.
        let cell = cell_outside_hint_panel(&d);
        for stroke in [false, true] {
            d.button(Button::Hint);
            let before = state(&d);
            let (x, y) = micro_center(cell, 5);
            if stroke {
                d.send(Input::PenDown { x, y, tool: Tool::Pen });
                for k in 1..5 {
                    d.send(Input::PenMove { x: x + 10.0 * k as f32, y });
                    assert!(d.app.live_stroke.is_none() && d.app.ui.pending_ink.is_none(), "HNT-1, NAV-11: {what}: no ink");
                }
                d.send(Input::PenUp { x: x + 40.0, y });
            } else {
                d.pen_tap(x, y);
            }
            assert_eq!((d.app.ui.menu, state(&d)), (Menu::Open(None), before), "NAV-11: {what}: the press only closes the panel");
            assert!(d.app.ui.pending_ink.is_none() && d.app.ui.refused.is_none(), "NAV-11: {what}");
        }
        // HNT-2: a tap in the box and on the gray row changes nothing, and the panel stays open.
        d.button(Button::Hint);
        let (x, y) = ((layout::hint_text_x() + 40) as f32, (layout::hint_box_top() + 30) as f32);
        let before = (state(&d), d.app.game.hints);
        d.pen_tap(x, y);
        d.finger_tap(x, y);
        assert_eq!((d.app.ui.menu.panel(), (state(&d), d.app.game.hints)), (Some(Panel::Hint), before), "HNT-2: {what}: a tap in the box");
        check(&d);
    }
}

#[test]
fn the_gray_lightbulb_of_a_complete_game_changes_nothing() {
    // HNT-1, CMP-6, NAV-12: on a complete game the lightbulb is gray. A tap on it with each tool changes
    // nothing, and an open panel stays open.
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let (g, last) = last_cell_game(621, false);
        let mut d = Driver::from(App::new(Some(g), None, ResultsDb::in_memory(), Box::new(TestEnv { time: START_TIME, seed: 621 }), App::placeholder_ng_stops()));
        d.write(last, solution_at(&d.app.game, last));
        assert!(d.app.game.completed, "{what}: the fixture is complete");
        d.button(Button::Menu);
        for panel in [None, Some(Button::Colors), Some(Button::Settings), Some(Button::NewGame)] {
            if let Some(b) = panel {
                d.button(b);
            }
            let menu = d.app.ui.menu;
            for tool in 0..3 {
                tool_tap(&mut d, tool, button_center(Button::Hint));
                assert_eq!(d.app.ui.menu, menu, "HNT-1, CMP-6: {what}: {panel:?}, tool {tool}");
            }
            check(&d);
            if d.app.ui.menu.panel().is_some() {
                d.button(Button::Menu);
            }
        }
    }
}

#[test]
fn a_tap_on_the_lightbulb_reads_the_waiting_ink_first() {
    // HNT-1, HNT-4, INP-7: `panel = Hint ⇒ pending_ink = None`. A tap on the lightbulb reads the
    // waiting ink first. If the number completes the puzzle, the panel does not open.
    for tool in [0u8, 2] {
        let mut d = Driver::new(622);
        d.button(Button::Menu);
        let cell = empty_cells(&d)[0];
        let v = solution_at(&d.app.game, cell);
        d.write_strokes(&digit_ink(cell, v));
        assert!(d.app.ui.pending_ink.is_some(), "the fixture has waiting ink");
        tool_tap(&mut d, tool, button_center(Button::Hint));
        assert_eq!(d.app.ui.menu.panel(), Some(Panel::Hint), "HNT-1: tool {tool}: the panel opens");
        assert!(d.app.ui.pending_ink.is_none(), "HNT-1: tool {tool}: the Hint panel opened with waiting ink");
        assert_eq!(d.app.game.value_at(cell), v, "HNT-1: tool {tool}: the app read the ink first");
        check(&d);

        let (g, last) = last_cell_game(623, false);
        let mut d = Driver::from(App::new(Some(g), None, ResultsDb::in_memory(), Box::new(TestEnv { time: START_TIME, seed: 623 }), App::placeholder_ng_stops()));
        d.button(Button::Menu);
        d.write_strokes(&digit_ink(last, solution_at(&d.app.game, last)));
        tool_tap(&mut d, tool, button_center(Button::Hint));
        assert!(d.app.game.completed && d.app.ui.pending_ink.is_none(), "HNT-1: tool {tool}: the app read the ink first");
        assert_eq!(d.app.ui.menu, Menu::Open(None), "HNT-1, CMP-3: tool {tool}: the read completed the puzzle, the panel does not open");
        check(&d);
    }
}

#[test]
fn the_lightbulb_is_ignored_shortly_after_back() {
    // NAV-16: for 0.5 s after "< Back", a press on the lightbulb (top slot 1) changes nothing. Then it
    // opens the Hint panel.
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let mut d = Driver::new(624);
        d.button(Button::Menu);
        d.button(Button::Statistics);
        let (x, y) = pixel_center(layout::back_button());
        d.finger_tap(x, y);
        assert_eq!((d.app.screen, d.app.ui.menu), (Screen::Game, Menu::Open(None)));
        for tool in 0..3 {
            tool_tap(&mut d, tool, button_center(Button::Hint));
            assert_eq!(d.app.ui.menu, Menu::Open(None), "NAV-16: {o:?}, right-handed {right_handed}: tool {tool}");
        }
        d.wait(sudoku::app::BACK_GUARD_MS);
        d.button(Button::Hint);
        assert_eq!(d.app.ui.menu.panel(), Some(Panel::Hint), "NAV-16: the lightbulb operates again");
    }
}

#[test]
fn only_the_listed_input_removes_the_highlight_of_the_revealed_numbers() {
    // HNT-7, HNT-14, HLT-4, HLT-6, INP-7, NAV-11, NAV-12, PER-2: a request adds a cell. The menu, the
    // panels and their options, the switches (also "Highlight numbers" off), a finger, the screens and
    // the return, a turn, a suspension, a save and a delete of a checkpoint, and a press that only closes
    // a panel keep Reveal. A pen or eraser press on the board with no panel (also a stroke from a filled
    // cell), a number read from ink, an undo, a redo or a Restore that changes the board, a new game,
    // completion and a start of the app remove Reveal.
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let mut d = Driver::new(625);
        let given = given_cell(&d.app.game);
        // A checkpoint before the reveals, for the Restore below.
        d.button(Button::Menu);
        d.button(Button::Checkpoints);
        let (x, y) = exact_center(layout::ckp_save_row());
        d.finger_tap(x, y);
        let a = reveal(&mut d);
        let b = reveal(&mut d);
        assert_ne!(a, b, "HNT-4: two cells");
        let mut want: Vec<Cell> = vec![a, b];
        want.sort_unstable();
        let keep = |d: &Driver, why: &str| {
            assert_eq!(d.app.ui.highlight.digit(), None, "HNT-14: {what}: {why}: a digit highlight with the reveal");
            let mut got: Vec<Cell> = d.app.ui.highlight.revealed().iter().collect();
            got.sort_unstable();
            assert_eq!(got, want, "HNT-7: {what}: {why} changed revealed");
            check(d);
        };
        keep(&d, "the second request");

        // A finger on the board, a swipe and the time. (In landscape the open panel covers a part of
        // the board: first the menu button closes it, NAV-12.)
        d.button(Button::Menu);
        keep(&d, "the menu button that closes the panel");
        for cell in [given, a, empty_cells(&d)[0]] {
            let (x, y) = micro_center(cell, 5);
            d.finger_tap(x, y);
        }
        keep(&d, "a finger on the board");
        d.swipe(true);
        d.wait(OVERLAY_MS + WRITING_IDLE_MS + 500);
        keep(&d, "a swipe and the time");
        // The menu and the panels, and a press on the board that only closes a panel (NAV-11).
        d.button(Button::Menu);
        d.button(Button::Menu);
        keep(&d, "the menu");
        for panel in [Button::Hint, Button::Colors, Button::Settings, Button::Checkpoints, Button::NewGame] {
            d.button(panel);
            keep(&d, "a panel");
            let cell = cell_outside_open_panel(&d);
            d.tap_micro(cell, 5);
            assert_eq!(d.app.ui.menu, Menu::Open(None), "NAV-11: {what}: {panel:?}");
            keep(&d, "a pen press that only closes a panel");
            d.button(panel);
            d.erase(cell);
            assert_eq!(d.app.ui.menu, Menu::Open(None), "NAV-11: {what}: {panel:?}");
            keep(&d, "an eraser press that only closes a panel");
        }
        // The options: a color, the slider, the switches (also "Highlight numbers" off, HLT-6).
        d.button(Button::Colors);
        let (x, y) = color_point(Section::Highlight, Color::Green);
        d.finger_tap(x, y);
        keep(&d, "a color");
        d.button(Button::NewGame);
        d.finger_tap(d.app.ng_stops[1], layout::ng_slider_y() as f32);
        keep(&d, "the slider");
        d.button(Button::Settings);
        for s in Switch::ALL {
            let (x, y) = switch_point(s);
            d.finger_tap(x, y);
            keep(&d, "a switch");
        }
        assert!(!d.app.settings.highlight_on, "the fixture has the switch off");
        d.finger_tap(switch_point(Switch::HighlightNumbers).0, switch_point(Switch::HighlightNumbers).1);
        // The Licenses screen and the return.
        let (x, y) = pixel_center(layout::settings_row(layout::LICENSES_ROW, d.app.update.has_row()));
        d.finger_tap(x, y);
        assert_eq!(d.app.screen, Screen::Licenses, "{what}");
        let (bx, by) = pixel_center(layout::back_button());
        d.finger_tap(bx, by);
        d.wait(sudoku::app::BACK_GUARD_MS);
        keep(&d, "Licenses");
        // Help and Statistics, and the return.
        for screen in [Button::Help, Button::Statistics] {
            if d.app.ui.menu.panel().is_some() {
                d.button(Button::Menu);
            }
            if !d.app.ui.menu.is_open() {
                d.button(Button::Menu);
            }
            d.button(screen);
            assert_ne!(d.app.screen, Screen::Game, "{what}: {screen:?}");
            d.finger_tap(bx, by);
            d.wait(sudoku::app::BACK_GUARD_MS);
            keep(&d, "a screen and the return");
        }
        // A turn and a suspension.
        let other = if o == layout::Orientation::Portrait { layout::Orientation::Landscape } else { layout::Orientation::Portrait };
        layout::set_orientation(other);
        d.app.rotate(App::placeholder_ng_stops());
        keep(&d, "a turn");
        layout::set_orientation(o);
        d.app.rotate(App::placeholder_ng_stops());
        d.app.suspend();
        d.now += 60_000;
        d.app.tick(d.now);
        keep(&d, "a suspension");
        // A save and a delete of a checkpoint.
        if !d.app.ui.menu.is_open() {
            d.button(Button::Menu);
        }
        d.button(Button::Checkpoints);
        let (x, y) = exact_center(layout::ckp_save_row());
        d.finger_tap(x, y);
        assert_eq!(d.app.game.checkpoints.len(), 2, "{what}: the save");
        keep(&d, "a save of a checkpoint");
        let (x, y) = exact_center(layout::ckp_bin_area(0));
        d.finger_tap(x, y);
        d.wait(600);
        assert_eq!(d.app.game.checkpoints.len(), 1, "{what}: the delete");
        keep(&d, "a delete of a checkpoint");
        // Undo with an open panel only closes the panel (NAV-12).
        d.button(Button::Hint);
        d.button(Button::Undo);
        keep(&d, "a tap on Undo that only closes the panel");

        // Each item of the list removes all revealed cells together. Each remover gives the value of
        // `highlight` that HNT-7 gives after it: a tap on a number gives Number(v) (HLT-3), the others
        // give None (also when a digit highlight was there before the reveal, HNT-14).
        // A redo after a reveal is not possible: a reveal empties `redo` (UND-1), and an undo after it
        // removes the revealed cells.
        let removers: [(&str, fn(&mut Driver) -> Highlight); 8] = [
            ("a pen tap on a number", |d| {
                d.button(Button::Menu);
                let g = given_cell(&d.app.game);
                let (x, y) = micro_center(g, 5);
                d.send(Input::PenDown { x, y, tool: Tool::Pen });
                assert_eq!(d.app.ui.highlight, Highlight::None, "HNT-7, HLT-9: the press removes Reveal");
                d.send(Input::PenUp { x, y });
                Highlight::Number(d.app.game.value_at(g))
            }),
            ("a pen stroke from a filled cell", |d| {
                d.button(Button::Menu);
                let g = given_cell(&d.app.game);
                let e = empty_cells(d)[0];
                pen_stroke(d, Tool::Pen, micro_center(g, 5), micro_center(e, 5));
                Highlight::None
            }),
            ("an eraser press on an empty cell", |d| {
                d.button(Button::Menu);
                let e = empty_cells(d)[0];
                d.erase(e);
                Highlight::None
            }),
            ("a number read from ink", |d| {
                d.button(Button::Menu);
                let e = empty_cells(d)[0];
                d.write(e, solution_at(&d.app.game, e));
                Highlight::None
            }),
            ("an undo", |d| {
                d.button(Button::Menu);
                d.button(Button::Undo);
                Highlight::None
            }),
            ("a Restore", |d| {
                d.button(Button::Checkpoints);
                let (x, y) = exact_center(layout::ckp_button(0));
                d.finger_tap(x, y);
                Highlight::None
            }),
            ("a new game", |d| {
                d.button(Button::NewGame);
                let (x, y) = pixel_center(layout::ng_start_row());
                d.finger_tap(x, y);
                Highlight::None
            }),
            ("a start of the app", |d| {
                restart_in(d, Launch::Frontend);
                Highlight::None
            }),
        ];
        for (name, remove) in removers {
            if d.app.ui.highlight.revealed().is_empty() {
                reveal(&mut d);
            }
            reveal(&mut d);
            assert!(d.app.ui.highlight.revealed().iter().count() >= 1, "{what}: {name}: the fixture");
            let want = remove(&mut d);
            assert!(d.app.ui.highlight.revealed().is_empty(), "HNT-7: {what}: {name} did not remove revealed");
            assert_eq!(d.app.ui.highlight, want, "HNT-7, HNT-14: {what}: {name}");
            check(&d);
        }
    }
}

/// A set of revealed cells (HNT-7).
fn set_of(list: &[Cell]) -> CellSet {
    let mut s = CellSet::default();
    for &c in list {
        s.insert(c);
    }
    s
}

/// A pen tap on micro-cell 5 of a cell, with a check of `highlight` between the press and the lift.
/// Returns the value after the lift.
fn tap_with_press(d: &mut Driver, cell: Cell, at_press: Highlight, what: &str) -> Highlight {
    let (x, y) = micro_center(cell, 5);
    d.send(Input::PenDown { x, y, tool: Tool::Pen });
    assert_eq!(d.app.ui.highlight, at_press, "HLT-9, HNT-7: {what}: the press");
    d.send(Input::PenUp { x, y });
    d.app.ui.highlight
}

#[test]
fn a_reveal_replaces_a_digit_highlight_and_the_digit_does_not_come_back() {
    // HNT-4, HNT-14, HLT-2 item 6, HLT-7, UND-9: all layouts. With Number(v), a reveal gives
    // Reveal({a}): the digit highlight goes. A second reveal adds its cell. The digit highlight does not
    // come back when the Hint panel closes, at a redo that does not change the board, at the undo of
    // each reveal (None), or at the redo of a reveal (None: only a reveal adds a cell).
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let mut d = Driver::new(626);
        let given = given_cell(&d.app.game);
        d.button(Button::Menu);
        highlight_number(&mut d, given);
        let hints = d.app.game.hints;
        let a = reveal(&mut d);
        assert_eq!(d.app.ui.highlight, Highlight::Reveal(set_of(&[a])), "HNT-4, HNT-14: {what}: the reveal removes the digit highlight");
        assert_eq!(d.app.game.hints, hints + 1, "HNT-4: {what}");
        check(&d);
        let b = reveal(&mut d);
        assert_ne!(a, b, "HNT-4: {what}: two cells");
        assert_eq!(d.app.ui.highlight, Highlight::Reveal(set_of(&[a, b])), "HNT-4: {what}: the second reveal adds its cell");
        check(&d);

        // The Hint panel closes.
        d.button(Button::Hint);
        assert_eq!(d.app.ui.menu, Menu::Open(None), "{what}: the panel closes");
        assert_eq!(d.app.ui.highlight, Highlight::Reveal(set_of(&[a, b])), "HNT-14: {what}: the panel closes");

        // A redo that does not change the board: the reveal emptied `redo` (UND-1).
        assert!(d.app.game.redo.is_empty(), "UND-1: {what}");
        let value = d.app.game.value;
        d.button(Button::Redo);
        assert_eq!(d.app.game.value, value, "{what}: the redo changes nothing");
        assert_eq!(d.app.ui.highlight, Highlight::Reveal(set_of(&[a, b])), "HLT-7, HNT-7: {what}: a redo that does not change the board");

        // The undo of each reveal: no highlight, also not the digit of before the reveals.
        d.button(Button::Undo);
        assert_eq!(d.app.game.value_at(b), 0, "{what}: the undo of the second reveal");
        assert_eq!(d.app.ui.highlight, Highlight::None, "UND-9, HNT-14: {what}: the undo of a reveal");
        assert_eq!(d.app.game.hints, hints + 2, "UND-9, HNT-6: {what}");
        check(&d);
        d.button(Button::Undo);
        assert_eq!(d.app.game.value_at(a), 0, "{what}: the undo of the first reveal");
        assert_eq!(d.app.ui.highlight, Highlight::None, "UND-9, HNT-14: {what}: the undo of the first reveal");

        // The redo of a reveal is not a reveal: no cell gets the highlight.
        d.button(Button::Redo);
        assert_eq!(d.app.game.value_at(a), solution_at(&d.app.game, a), "{what}: the redo");
        assert_eq!(d.app.ui.highlight, Highlight::None, "HNT-7, HNT-14: {what}: the redo of a reveal");
        check(&d);
    }
}

#[test]
fn a_tap_on_a_number_replaces_a_reveal_with_no_toggle() {
    // HLT-3, HLT-6, HLT-9, HNT-7, HNT-14, BRD-7: all layouts. The press removes Reveal, and the lift sets
    // Number(v): the digit at the press is None, thus a tap on the digit of a revealed cell, or on the
    // digit of the digit highlight of before the reveal, does not toggle. With the switch "Highlight
    // numbers" off, the switch keeps Reveal, a reveal still gives Reveal, and a tap sets None.
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        let mut d = Driver::new(627);
        d.button(Button::Menu);

        // A tap on the revealed cell itself.
        let a = reveal(&mut d);
        d.button(Button::Hint);
        let x = d.app.game.value_at(a);
        let after = tap_with_press(&mut d, a, Highlight::None, &what);
        assert_eq!(after, Highlight::Number(x), "HLT-3, HNT-14: {what}: a tap on the revealed cell");
        check(&d);

        // Number(x), then a reveal, then a tap on a number with the digit x: Number(x), no toggle.
        let b = reveal(&mut d);
        assert_eq!(d.app.ui.highlight, Highlight::Reveal(set_of(&[b])), "HNT-4, HNT-14: {what}");
        d.button(Button::Hint);
        let after = tap_with_press(&mut d, a, Highlight::None, &what);
        assert_eq!(after, Highlight::Number(x), "HLT-3, HNT-14: {what}: no toggle after a reveal");
        // The next tap on the digit x toggles (HLT-3).
        let after = tap_with_press(&mut d, a, Highlight::Number(x), &what);
        assert_eq!(after, Highlight::None, "HLT-3: {what}: the second tap on x");
        check(&d);

        // A tap on the digit of a revealed cell that is not the cell of the tap.
        let c = reveal(&mut d);
        d.button(Button::Hint);
        let y = d.app.game.value_at(c);
        if let Some(same) = cells().find(|&e| e != c && d.app.game.value_at(e) == y) {
            let after = tap_with_press(&mut d, same, Highlight::None, &what);
            assert_eq!(after, Highlight::Number(y), "HLT-3, HNT-14: {what}: a tap on the digit of a revealed cell");
            check(&d);
        }

        // The switch off keeps Reveal (HLT-6, HNT-7).
        let e = reveal(&mut d);
        d.button(Button::Hint);
        d.button(Button::Settings);
        let (sx, sy) = switch_point(Switch::HighlightNumbers);
        d.finger_tap(sx, sy);
        assert!(!d.app.settings.highlight_on, "{what}: the switch is off");
        assert_eq!(d.app.ui.highlight, Highlight::Reveal(set_of(&[e])), "HLT-6, HNT-7: {what}: the switch keeps Reveal");
        check(&d);
        d.button(Button::Settings);
        // A reveal with the switch off.
        let f = reveal(&mut d);
        assert_eq!(d.app.ui.highlight, Highlight::Reveal(set_of(&[e, f])), "HNT-4, BRD-7: {what}: a reveal with the switch off");
        check(&d);
        d.button(Button::Hint);
        // A tap with the switch off: no highlight.
        let after = tap_with_press(&mut d, e, Highlight::None, &what);
        assert_eq!(after, Highlight::None, "HLT-3, HLT-6: {what}: a tap with the switch off");
        check(&d);
    }
}

#[test]
fn a_reveal_that_completes_the_puzzle_gives_no_highlight() {
    // HNT-4, HNT-14, CMP-3, HLT-1: all layouts. A game with two empty cells. The first reveal gives
    // Reveal({a}), and the second reveal completes the puzzle: `highlight = None` and `panel = None`.
    // Also a reveal that completes the puzzle with a digit highlight before it.
    let mut g = new_game(628, 2);
    let empties: Vec<Cell> = cells().filter(|&c| !g.is_filled(c)).collect();
    for &c in &empties[2..] {
        let digit = solution_at(&g, c);
        g.value[c.0 as usize][c.1 as usize] = digit;
        g.undo.push(Change::AddNumber { cell: c, digit, removed: Vec::new() });
    }
    sudoku::invariants::check_game(&g).unwrap();
    for (o, right_handed) in LAYOUTS {
        let _layout = InLayout::set(o, right_handed);
        let what = format!("{o:?}, right-handed {right_handed}");
        for digit_first in [false, true] {
            let what = format!("{what}, digit highlight first {digit_first}");
            let mut d = Driver::from(App::new(Some(g.clone()), None, ResultsDb::in_memory(), Box::new(TestEnv { time: START_TIME, seed: 628 }), App::placeholder_ng_stops()));
            d.button(Button::Menu);
            let a = reveal(&mut d);
            assert_eq!(d.app.ui.highlight, Highlight::Reveal(set_of(&[a])), "HNT-4: {what}");
            if digit_first {
                d.button(Button::Hint);
                let given = given_cell(&d.app.game);
                let v = highlight_number(&mut d, given);
                assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-3: {what}");
            }
            reveal(&mut d);
            assert!(d.app.game.completed, "{what}: the second reveal completes the puzzle");
            assert_eq!(d.app.ui.highlight, Highlight::None, "CMP-3, HNT-14: {what}");
            assert_eq!(d.app.ui.menu.panel(), None, "HNT-4, CMP-3: {what}");
            check(&d);
        }
    }
}

#[test]
fn a_read_of_waiting_ink_removes_a_reveal_only_for_a_number() {
    // HNT-7, HLT-2: a number that the app reads from ink removes Reveal (None). A "?" does not change
    // it. Input cannot give Reveal while ink waits: the pen press of the ink removes Reveal (HNT-7), and
    // the Hint panel reads waiting ink first (HNT-1). Thus the test sets Reveal after the strokes.
    for number in [true, false] {
        let mut d = Driver::new(629);
        d.button(Button::Menu);
        let a = reveal(&mut d);
        d.button(Button::Hint);
        let e = empty_cells(&d)[0];
        let ink = if number { digit_ink(e, solution_at(&d.app.game, e)) } else { scribble_ink(e) };
        d.write_strokes(&ink);
        assert_eq!(d.app.ui.highlight, Highlight::None, "HNT-7: number {number}: the pen press removes Reveal");
        assert!(d.app.ui.pending_ink.is_some(), "the fixture has waiting ink");
        d.app.ui.highlight = Highlight::Reveal(set_of(&[a]));
        check(&d);
        d.wait(d.app.pause_ms + 50);
        assert!(d.app.ui.pending_ink.is_none(), "INP-5: number {number}");
        assert_eq!(d.app.game.value_at(e) != 0, number, "INP-5: number {number}: the value");
        let want = if number { Highlight::None } else { Highlight::Reveal(set_of(&[a])) };
        assert_eq!(d.app.ui.highlight, want, "HNT-7: number {number}");
        check(&d);
    }
}

#[test]
fn the_check_of_the_app_forbids_the_illegal_highlight_values() {
    // HNT-14, HLT-2, HLT-4, HLT-6, CMP-3, HNT-7: Reveal with no cell; a digit out of 1..9; a digit
    // highlight on a different screen or with the switch off; any highlight on a complete game; a
    // revealed cell that is not an entry with the solution value. Reveal on a different screen and with
    // the switch off is legal.
    // The fixture: an app with Reveal({a}). Each case starts from a new copy of it.
    let fixture = || {
        let mut d = Driver::new(630);
        d.button(Button::Menu);
        let a = reveal(&mut d);
        check(&d);
        (d, a)
    };
    let (d, a) = fixture();
    let given = given_cell(&d.app.game);
    // The first rule that the check gives must be the rule of the case.
    let fails = |r: Result<(), String>, rule: &str, case: &str| {
        let e = r.expect_err(case);
        assert!(e.starts_with(rule), "{case}: the check gives {e:?}, not {rule}");
    };
    let with = |f: &dyn Fn(&mut App)| {
        let (mut d, cell) = fixture();
        assert_eq!(cell, a, "HNT-5: the same reveal");
        f(&mut d.app);
        sudoku::invariants::check_app(&d.app)
    };
    fails(with(&|app| app.ui.highlight = Highlight::Reveal(CellSet::default())), "HNT-14", "Reveal with no cell");
    fails(with(&|app| app.ui.highlight = Highlight::Number(0)), "HLT-2", "digit 0");
    fails(with(&|app| app.ui.highlight = Highlight::Number(10)), "HLT-2", "digit 10");
    assert_eq!(with(&|app| app.ui.highlight = Highlight::Number(5)), Ok(()), "HLT-2: digit 5");
    let on_statistics = |app: &mut App, h: Highlight| {
        app.ui.highlight = h;
        app.ui.menu = Menu::Closed;
        app.screen = Screen::Statistics;
    };
    fails(with(&|app| on_statistics(app, Highlight::Number(5))), "HLT-4", "a digit highlight on the Statistics screen");
    assert_eq!(with(&|app| on_statistics(app, Highlight::Reveal(set_of(&[a])))), Ok(()), "HLT-4, HNT-7: Reveal on the Statistics screen");
    fails(
        with(&|app| {
            app.ui.highlight = Highlight::Number(5);
            app.settings.highlight_on = false;
        }),
        "HLT-6",
        "a digit highlight with the switch off",
    );
    assert_eq!(with(&|app| app.settings.highlight_on = false), Ok(()), "HLT-6, HNT-7: Reveal with the switch off");
    fails(with(&|app| app.ui.highlight = Highlight::Reveal(set_of(&[a, given]))), "HNT-7", "a starting number in Reveal");
    // A complete game: fill the board with the solution.
    let complete = |app: &mut App| {
        for c in cells() {
            if !app.game.is_filled(c) {
                let v = app.game.solution[c.0 as usize][c.1 as usize];
                app.game.add_number(c, v);
            }
        }
        app.ui.menu = Menu::Open(None);
        assert!(app.game.completed, "the fixture is complete");
    };
    assert_eq!(
        with(&|app| {
            complete(app);
            app.ui.highlight = Highlight::None;
        }),
        Ok(()),
        "CMP-3: the fixture"
    );
    fails(with(&|app| complete(app)), "CMP-3", "Reveal on a complete game");
    fails(
        with(&|app| {
            complete(app);
            app.ui.highlight = Highlight::Number(5);
        }),
        "CMP-3",
        "HLT-1: a digit highlight on a complete game",
    );
}
