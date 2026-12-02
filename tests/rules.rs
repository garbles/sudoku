//! Tests for the rules of INVARIANTS.md that the other tests do not name. `traceability` makes sure that
//! each rule of INVARIANTS.md has a test or a check.

mod common;

use std::path::Path;

use common::*;
use sudoku::app::{Highlight, Input, Menu, Panel, Screen, Tool, HAND_TOUCH_MS};
use sudoku::font::{Fonts, Weight};
use sudoku::game::{cells, mark_bit, peers, Cell};
use sudoku::layout::{self, Button};
use sudoku::reference;
use sudoku::render::rgb_at;
use sudoku::settings::{Color, Section, Switch};

/// A tap on the row "Save checkpoint" with the panel open.
fn tap_save(d: &mut Driver) {
    let (x, y) = exact_center(layout::ckp_save_row());
    d.finger_tap(x, y);
}

/// The clocks of the list, in its order.
fn checkpoint_clocks(d: &Driver) -> Vec<u64> {
    d.app.game.checkpoints.iter().map(|k| k.elapsed_ms).collect()
}

#[test]
fn the_list_of_checkpoints_obeys_ckp_4_in_all_layouts() {
    // CKP-4, CKP-1, CKP-3, UND-2: the player makes a list with taps. A fifth save and a save of a board that
    // is in the list (also a board that is not the newest) add nothing. The clocks go down from the
    // newest, and each is at most the clock of the game. A delete in the middle keeps the order.
    for (landscape, right_handed) in [(false, false), (false, true), (true, false), (true, true)] {
        layout::set_orientation(if landscape { layout::Orientation::Landscape } else { layout::Orientation::Portrait });
        layout::set_right_handed(right_handed);
        let what = format!("landscape {landscape}, right-handed {right_handed}");
        let mut d = Driver::new(83);
        d.button(Button::Menu);
        // With this switch off, a tap adds each mark (MRK-7). Thus the fixture has 5 different boards.
        d.app.settings.auto_hide_on = false;
        let cell = empty_cell(&d.app.game);
        for digit in 1..=4u8 {
            d.tap_micro(cell, digit);
            d.wait(1000);
            d.button(Button::Checkpoints);
            tap_save(&mut d);
            assert_eq!(d.app.game.checkpoints.len(), digit as usize, "{what}");
            d.button(Button::Menu);
        }
        let saved_marks = |d: &Driver, i: usize| d.app.game.checkpoints[i].board.marks[cell.0 as usize][cell.1 as usize];
        for i in 0..4 {
            assert_eq!(saved_marks(&d, i).count_ones() as usize, 4 - i, "{what}: the newest is first");
        }
        let clocks = checkpoint_clocks(&d);
        assert!(clocks.windows(2).all(|w| w[0] > w[1]), "{what}: {clocks:?}");
        assert!(clocks[0] <= d.app.game.elapsed_ms, "{what}");

        // The list is full.
        d.tap_micro(cell, 5);
        let undo_items = d.app.game.undo.len();
        d.button(Button::Checkpoints);
        tap_save(&mut d);
        assert_eq!(checkpoint_clocks(&d), clocks, "{what}: a fifth save adds nothing");
        d.button(Button::Menu);

        // A delete in the middle: the order stays, and a save is available again.
        d.button(Button::Checkpoints);
        let (x, y) = exact_center(layout::ckp_bin_area(2));
        d.finger_tap(x, y);
        let after_delete: Vec<u64> = clocks.iter().enumerate().filter(|&(i, _)| i != 2).map(|(_, &c)| c).collect();
        assert_eq!(checkpoint_clocks(&d), after_delete, "{what}: the delete of row 2");
        d.wait(600);

        // Back to the board of an old checkpoint: it is not the newest, and a save adds nothing.
        d.button(Button::Menu);
        d.tap_micro(cell, 5);
        d.tap_micro(cell, 4);
        d.tap_micro(cell, 3);
        d.tap_micro(cell, 2);
        assert_eq!(d.app.game.marks_at(cell), saved_marks(&d, 2), "{what}: the board of an older checkpoint");
        d.button(Button::Checkpoints);
        tap_save(&mut d);
        assert_eq!(checkpoint_clocks(&d), after_delete, "{what}: a save with the board of an older checkpoint");

        // A different board: the save adds one, at the start, with the clock of the game.
        d.button(Button::Menu);
        d.tap_micro(cell, 5);
        d.button(Button::Checkpoints);
        let clock_before = d.app.game.elapsed_ms;
        tap_save(&mut d);
        let list = checkpoint_clocks(&d);
        assert_eq!(list.len(), 4, "{what}");
        assert_eq!(list[1..], after_delete[..], "{what}");
        assert!(list[0] >= clock_before && list[0] <= d.app.game.elapsed_ms && list[0] > list[1], "{what}");

        // A Restore does not change the list, and the clock of a checkpoint stays at most the clock of
        // the game. A save and a delete add no undo item.
        let items = d.app.game.undo.len();
        assert_eq!(items, undo_items + 5, "{what}: UND-2: only the 5 taps on the board");
        let (x, y) = exact_center(layout::ckp_button(3));
        d.finger_tap(x, y);
        assert_eq!(checkpoint_clocks(&d), list, "{what}: CKP-2");
        assert_eq!(d.app.game.undo.len(), items + 1, "{what}: UND-1");
        assert!(list[0] <= d.app.game.elapsed_ms, "{what}");
        sudoku::invariants::check_app(&d.app).unwrap_or_else(|e| panic!("{what}: {e}"));
    }
    layout::set_orientation(layout::Orientation::Portrait);
    layout::set_right_handed(false);
}

#[test]
fn traceability() {
    // Each rule of INVARIANTS.md is named in a test or in src/invariants.rs.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let rules = std::fs::read_to_string(root.join("INVARIANTS.md")).unwrap();
    let mut text = std::fs::read_to_string(root.join("src/invariants.rs")).unwrap();
    for dir in ["tests", "src"] {
        for e in std::fs::read_dir(root.join(dir)).unwrap().flatten() {
            if e.path().extension().is_some_and(|x| x == "rs") {
                text += &std::fs::read_to_string(e.path()).unwrap();
            }
        }
    }
    let ids: Vec<&str> = rules
        .lines()
        .filter_map(|l| l.strip_prefix("| "))
        .filter_map(|l| l.split(' ').next())
        .filter(|id| id.len() >= 5 && id.as_bytes()[3] == b'-' && id[..3].bytes().all(|b| b.is_ascii_uppercase()))
        .collect();
    assert!(ids.len() > 100, "{} rules", ids.len());
    let missing: Vec<&&str> = ids
        .iter()
        .filter(|id| {
            !text.match_indices(**id).any(|(i, _)| !text[i + id.len()..].starts_with(|c: char| c.is_ascii_digit()))
        })
        .collect();
    assert!(missing.is_empty(), "rules without a test or a check: {missing:?}");
}

#[test]
fn starting_numbers_do_not_change() {
    // PUZ-4: `given` changes only when a new puzzle replaces the game.
    let mut d = Driver::new(31);
    let given = d.app.game.given;
    let cell = empty_cell(&d.app.game);
    d.tap_micro(cell, 2);
    d.write(cell, 3);
    d.erase(cell);
    d.button(Button::Menu);
    d.button(Button::Undo);
    d.button(Button::Redo);
    assert_eq!(d.app.game.given, given);
}

#[test]
fn a_tap_on_a_digit_of_a_peer_has_no_effect() {
    // MRK-7, MRK-10: the mark would be hidden, thus the tap does not change the marks, and the x
    // shows. With the switch off, the tap adds the mark, and no x shows.
    let mut d = Driver::new(32);
    let given = cells().find(|&c| d.app.game.is_given(c)).unwrap();
    let v = d.app.game.value_at(given);
    let cell = peers(given).find(|&p| !d.app.game.is_filled(p)).unwrap();
    d.tap_micro(cell, v);
    assert_eq!(d.app.game.marks_at(cell) & mark_bit(v), 0);
    assert!(d.app.game.undo.is_empty());
    assert_eq!(d.app.ui.refused, Some((cell, v, d.now)), "MRK-10");
    d.wait(sudoku::app::OVERLAY_MS);
    d.app.settings.auto_hide_on = false;
    d.tap_micro(cell, v);
    assert_ne!(d.app.game.visible_marks(cell, false) & mark_bit(v), 0);
    assert_eq!(d.app.ui.refused, None, "MRK-7");
}

#[test]
fn an_incorrect_number_without_a_clash_looks_like_a_correct_number() {
    // CLS-4, BRD-5: with no hint request, the app does not compare the board with the solution for
    // the player (HNT-2: the row of the Hint panel is black, refer to tests/behavior.rs).
    let fonts = fonts();
    let mut g = reference::sample_game();
    // Find an empty cell and a wrong digit that no peer has.
    let (cell, wrong) = cells()
        .filter(|&c| !g.is_filled(c))
        .find_map(|c| (1..=9u8).find(|&v| v != g.solution[c.0 as usize][c.1 as usize] && !peers(c).any(|p| g.value_at(p) == v)).map(|v| (c, v)))
        .unwrap();
    g.add_number(cell, wrong);
    assert!(!g.is_clashing(cell));
    let mut app = reference::app(&fonts);
    app.game = g;
    let mut pm = tiny_skia::Pixmap::new(1620, 2160).unwrap();
    sudoku::render::draw(&mut sudoku::render::Canvas::new(&mut pm, &fonts), &app);
    let (x, y) = layout::cell_origin(cell);
    assert_eq!(rgb_at(&pm, x + 8, y + 140), Color::White.rgb(), "no color for an incorrect number");
    // BRD-8: the digit has the color of your numbers (#1E1E1E).
    let darkest = (x + 20..x + 127).flat_map(|px| (y + 20..y + 127).map(move |py| (px, py))).map(|(px, py)| rgb_at(&pm, px, py)).min().unwrap();
    assert_eq!(darkest, [0x1E, 0x1E, 0x1E]);
}

#[test]
fn a_tap_on_a_number_changes_only_the_highlight() {
    // INP-4
    let mut d = Driver::new(33);
    let given = cells().find(|&c| d.app.game.is_given(c)).unwrap();
    let before = (d.app.game.value, d.app.game.marks, d.app.game.undo.len());
    d.tap_micro(given, 1);
    d.tap_micro(given, 9);
    assert_eq!((d.app.game.value, d.app.game.marks, d.app.game.undo.len()), before);
}

#[test]
fn undo_and_redo_do_not_change_the_puzzle_or_the_clock() {
    // UND-9
    let mut d = Driver::new(34);
    let cell = empty_cell(&d.app.game);
    d.write(cell, 2);
    d.button(Button::Menu);
    let key = |d: &Driver| (d.app.game.given, d.app.game.solution, d.app.game.seed, d.app.game.mode);
    let k = key(&d);
    let t = d.app.game.elapsed_ms;
    d.app.game.undo();
    d.app.game.redo();
    assert_eq!(key(&d), k);
    assert_eq!(d.app.game.elapsed_ms, t, "only time changes the clock");
}

#[test]
fn the_clock_does_not_show_during_the_game() {
    // CLK-4
    let fonts = fonts();
    let a = reference::render(&fonts, |a| a.game = reference::sample_game());
    let b = reference::render(&fonts, |a| {
        a.game = reference::sample_game();
        a.game.elapsed_ms = 3_725_000;
    });
    assert!(a.data() == b.data(), "a different clock gives the same screen");
}

#[test]
fn the_selected_color_of_each_section_has_the_black_box() {
    // COL-2
    let fonts = fonts();
    let pm = reference::render(&fonts, |a| {
        a.game = reference::sample_game();
        a.settings.color_starting = Color::Blue;
        a.settings.color_clash = Color::White;
        a.settings.color_highlight = Color::Magenta;
        a.settings.color_completed = Color::Orange;
        a.ui.menu = Menu::Open(Some(Panel::Colors));
    });
    let selected = [Color::Blue, Color::White, Color::Magenta, Color::Orange];
    assert_eq!(Section::ALL.len(), selected.len(), "COL-5: four color sections");
    for s in Section::ALL {
        for c in Color::ALL {
            let cell = layout::color_cell(s, c);
            let corner = rgb_at(&pm, cell.x0 + 4, cell.y0 + 4);
            assert_eq!(corner == [0, 0, 0], c == selected[s.panel_index()], "section {s:?}, color {c:?}");
        }
    }
}

#[test]
fn back_is_on_each_manual_page() {
    // MAN-3
    for page in 1..=9u8 {
        let mut d = Driver::new(35);
        d.button(Button::Menu);
        d.button(Button::Help);
        for _ in 1..page {
            d.swipe(true);
        }
        assert_eq!(d.app.manual_page, page);
        d.finger_tap(40.0, 50.0);
        assert_eq!(d.app.screen, Screen::Game, "page {page}");
    }
}

#[test]
fn analytics_does_not_change_the_game_and_the_clock_continues() {
    // ANA-10
    let mut d = Driver::new(36);
    let cell = empty_cell(&d.app.game);
    d.tap_micro(cell, 4);
    let before = (d.app.game.value, d.app.game.marks, d.app.game.undo.len(), d.app.game.redo.len());
    let t = d.app.game.elapsed_ms;
    d.button(Button::Menu);
    d.button(Button::Statistics);
    let all = layout::all_games_button();
    d.finger_tap((all.x0 + 50) as f32, (all.y0 + 20) as f32);
    d.wait(3000);
    d.finger_tap(40.0, 50.0);
    d.finger_tap(40.0, 50.0);
    assert_eq!(d.app.screen, Screen::Game);
    assert_eq!((d.app.game.value, d.app.game.marks, d.app.game.undo.len(), d.app.game.redo.len()), before);
    assert!(d.app.game.elapsed_ms >= t + 2900);
}

#[test]
fn dates_are_shown_in_local_time() {
    // ANA-11: finished_at is Unix time (UTC). With TZ=UTC, the local time is UTC.
    reference::use_utc();
    assert_eq!(sudoku::render::format_date(1_792_693_500), "22 Oct 2026, 18:25");
    assert_eq!(sudoku::render::format_date(0), "1 Jan 1970, 00:00");
}

#[test]
fn each_change_marks_the_data_for_saving() {
    // PER-7: the platform saves the game after each change and the settings after each change.
    let mut d = Driver::new(37);
    d.app.game_dirty = false;
    d.tap_micro(free_cell(&d.app, &[5]), 5);
    assert!(d.app.game_dirty);
    d.app.game_dirty = false;
    d.button(Button::Menu);
    d.button(Button::Colors);
    assert!(!d.app.game_dirty, "a panel is not a change of the game");
    let (x, y) = color_point(Section::Starting, Color::Yellow);
    d.finger_tap(x, y);
    assert!(d.app.settings_dirty);
    // A pen stroke that is not complete is not saved (PER-6); suspend() removes it.
    d.button(Button::Colors);
    let cell = empty_cell(&d.app.game);
    let (x, y) = micro_center(cell, 1);
    d.send(Input::PenDown { x, y, tool: Tool::Pen });
    d.send(Input::PenMove { x: x + 60.0, y: y + 60.0 });
    d.app.suspend();
    assert!(d.app.ui.pending_ink.is_none() && d.app.game_dirty);
}

#[test]
fn the_landscape_layout_operates() {
    // The same behavior in landscape: each control reacts where it shows (layout.rs).
    layout::set_orientation(layout::Orientation::Landscape);
    let mut d = Driver::new(38);
    d.app.ng_stops = sudoku::render::ng_stops(&fonts());
    let cell = free_cell(&d.app, &[9]);
    d.tap_micro(cell, 9);
    assert_eq!(d.app.game.marks_at(cell), mark_bit(9));
    d.write(cell, 6);
    assert_eq!(d.app.game.value_at(cell), 6);
    d.button(Button::Menu);
    d.button(Button::Undo);
    assert_eq!(d.app.game.value_at(cell), 0);
    d.button(Button::Colors);
    assert_eq!(d.app.ui.menu.panel(), Some(Panel::Colors));
    let (x, y) = color_point(Section::Clash, Color::Orange);
    d.finger_tap(x, y);
    assert_eq!(d.app.settings.color_clash, Color::Orange);
    let (x, y) = color_point(Section::Completed, Color::Yellow);
    d.finger_tap(x, y);
    assert_eq!(d.app.settings.color_completed, Color::Yellow);
    d.button(Button::NewGame);
    d.finger_tap(d.app.ng_stops[0], layout::ng_slider_y() as f32);
    d.finger_tap(layout::ng_pl() as f32 + 50.0, layout::ng_start_y() as f32);
    assert_eq!((d.app.game.mode, d.app.ui.menu), (0, Menu::Open(None)), "NAV-9");
    // Manual: the arrows at the bottom center.
    d.button(Button::Help);
    let n = layout::next_arrow();
    d.finger_tap(((n.x0 + n.x1) / 2) as f32, ((n.y0 + n.y1) / 2) as f32);
    assert_eq!(d.app.manual_page, 2);
    d.finger_tap(40.0, 50.0);
    assert_eq!(d.app.ui.menu, Menu::Open(None), "NAV-3");
    // Statistics and the list in one table across the full width. The open menu does not cover
    // the board (NAV-10).
    solve(&mut d);
    d.button(Button::Statistics);
    let all = layout::all_games_button();
    d.finger_tap((all.x1 - 30) as f32, (all.y0 + 20) as f32);
    assert_eq!(d.app.screen, Screen::GamesList);
    let seg = layout::filter_segment(Some(0));
    d.finger_tap((seg.x0 + seg.x1) as f32 / 2.0, (seg.y0 + seg.y1) as f32 / 2.0);
    assert_eq!(d.app.list.filter, Some(0));
    let bin = layout::bin_button(0);
    d.finger_tap((bin.x0 + bin.x1) as f32 / 2.0, (bin.y0 + bin.y1) as f32 / 2.0);
    assert!(d.app.list.confirm.is_some());
    let del = layout::dialog_delete();
    d.finger_tap((del.x0 + del.x1) as f32 / 2.0, (del.y0 + del.y1) as f32 / 2.0);
    assert!(d.app.results.is_empty());
    layout::set_orientation(layout::Orientation::Portrait);
}

#[test]
fn turning_the_tablet_keeps_the_game() {
    // NAV-13: a rotation keeps the game and removes the ink that waits and the touches in progress.
    let mut d = Driver::new(39);
    let cell = empty_cell(&d.app.game);
    d.tap_micro(cell, 3);
    d.write_strokes(&digit_ink(cell, 7));
    let before = (d.app.game.value, d.app.game.marks, d.app.game.undo.len(), d.app.game.seed);
    layout::set_orientation(layout::Orientation::Landscape);
    let stops = sudoku::render::ng_stops(&fonts());
    d.app.rotate(stops);
    assert!(d.app.ui.pending_ink.is_none() && d.app.redraw);
    assert_eq!(d.app.ng_stops, stops, "the slider stops of the landscape layout");
    assert_eq!((d.app.game.value, d.app.game.marks, d.app.game.undo.len(), d.app.game.seed), before);
    sudoku::invariants::check_app(&d.app).unwrap();
    layout::set_orientation(layout::Orientation::Portrait);
}

// ---- Tests from the audit of INVARIANTS.md (one test for each rule that had no real test).

#[test]
fn undo_and_redo_do_not_put_a_number_under_the_question_mark() {
    // QST-1, QST-4: the press on Undo or Redo reads the waiting ink and can show the "?". If the undo or
    // the redo then puts a number in that cell, the "?" must go.
    let mut d = Driver::new(40);
    let cell = empty_cell(&d.app.game);
    d.button(Button::Menu);
    d.write(cell, 7);
    assert_eq!(d.app.game.value_at(cell), 7);
    d.erase(cell);
    // Undo of the erasure.
    d.write_strokes(&scribble_ink(cell));
    d.button(Button::Undo);
    assert_eq!(d.app.game.value_at(cell), 7);
    assert_eq!(d.app.ui.question, None, "QST-1 after undo");
    sudoku::invariants::check_app(&d.app).unwrap();
    // Redo of the number.
    d.button(Button::Undo);
    d.button(Button::Undo);
    assert_eq!(d.app.game.value_at(cell), 0);
    d.write_strokes(&scribble_ink(cell));
    d.button(Button::Redo);
    assert_eq!(d.app.game.value_at(cell), 7);
    assert_eq!(d.app.ui.question, None, "QST-1 after redo");
    sudoku::invariants::check_app(&d.app).unwrap();
}

#[test]
fn a_second_finger_keeps_the_highlight_and_removes_the_question_mark() {
    // HLT-7, INP-15, QST-4, HLT-2: a different finger (for example a palm) is already on the screen. A
    // second finger does not remove the highlight, but it removes the "?". It operates no item. The "?"
    // shows with the highlight (HLT-2).
    let mut d = Driver::new(41);
    let palm = empty_cell(&d.app.game);
    let (px, py) = micro_center(palm, 5);
    d.send(Input::TouchDown { id: 5, x: px, y: py });
    let given = cells().find(|&c| d.app.game.is_given(c)).unwrap();
    d.tap_cell(given);
    let v = d.app.game.value_at(given);
    assert_eq!(d.app.ui.highlight, Highlight::Number(v));
    let (bx, by) = button_center(Button::Menu);
    // The second finger is not a hand touch (INP-20), and the first touch is active (INP-15).
    d.wait(HAND_TOUCH_MS);
    d.send(Input::TouchMove { id: 5, x: px, y: py });
    d.finger_tap(bx, by);
    assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-7");
    assert_eq!(d.app.ui.menu, Menu::Closed, "INP-15: the second finger operates no item");
    let cell = cells().find(|&c| !d.app.game.is_filled(c) && c != palm).unwrap();
    d.write_strokes(&scribble_ink(cell));
    d.wait(d.app.pause_ms + 10);
    assert!(d.app.ui.question.is_some());
    assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-2: the read of the ink keeps the highlight");
    d.send(Input::TouchMove { id: 5, x: px, y: py });
    d.finger_tap(5.0, 1000.0);
    assert_eq!(d.app.ui.question, None, "QST-4");
    assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-7: the second finger");
    d.send(Input::TouchUp { id: 5, x: px, y: py });
}

#[test]
fn the_menu_button_and_the_close_button_only_close_a_panel() {
    // NAV-12
    let mut d = Driver::new(42);
    d.button(Button::Menu);
    for panel in [Button::Colors, Button::Checkpoints, Button::NewGame] {
        d.button(panel);
        assert!(d.app.ui.menu.panel().is_some());
        d.button(Button::Menu);
        assert_eq!(d.app.ui.menu.panel(), None);
        assert!(d.app.ui.menu.is_open(), "the menu stays open");
        d.button(panel);
        d.button(Button::Close);
        assert_eq!(d.app.ui.menu.panel(), None);
        assert!(d.app.ui.menu.is_open() && !d.app.quit, "the app does not close");
    }
}

#[test]
fn a_number_hides_the_digit_in_the_marks_of_peers() {
    // MRK-4, MRK-5, MRK-8: a number hides its digit in the marks of the peers, also in the hidden
    // marks of a filled peer. When the number goes, the marks show again.
    let mut d = Driver::new(43);
    let g = &d.app.game;
    let free = |c: Cell, ds: &[u8]| ds.iter().all(|&x| g.peer_digits(c) & mark_bit(x) == 0);
    let (a, p) = cells()
        .filter(|&c| !g.is_filled(c) && free(c, &[7]))
        .find_map(|a| peers(a).find(|&p| !g.is_filled(p) && free(p, &[2, 7])).map(|p| (a, p)))
        .unwrap();
    d.tap_micro(p, 7);
    d.tap_micro(p, 2);
    d.write(p, 3);
    assert_eq!(d.app.game.value_at(p), 3);
    d.write(a, 7);
    assert_eq!(d.app.game.value_at(a), 7);
    assert!(peers(a).all(|c| d.app.game.visible_marks(c, true) & mark_bit(7) == 0), "no peer shows the mark 7");
    assert_eq!(d.app.game.marks_at(p), mark_bit(2) | mark_bit(7), "the marks are kept");
    // The erasure of p shows its marks, but 7 stays hidden while a has the number 7.
    d.erase(p);
    assert_eq!(d.app.game.visible_marks(p, true), mark_bit(2));
    d.erase(a);
    assert_eq!(d.app.game.visible_marks(p, true), mark_bit(2) | mark_bit(7));
}

#[test]
fn a_press_on_a_button_reads_the_waiting_ink_only_with_the_pen() {
    // INP-12, INP-21: a pen press on a control reads the waiting ink immediately. A finger press does
    // not read it: the control reads it at its release.
    let mut d = Driver::new(44);
    let cell = empty_cell(&d.app.game);
    d.write_strokes(&digit_ink(cell, 6));
    assert!(d.app.ui.pending_ink.is_some());
    let (x, y) = button_center(Button::Menu);
    d.send(Input::PenDown { x, y, tool: Tool::Pen });
    assert!(d.app.ui.pending_ink.is_none(), "INP-12");
    assert_eq!(d.app.game.value_at(cell), 6, "INP-12: read at the press, before the pause");
    assert_eq!(d.app.ui.menu, Menu::Closed, "the action is at the release");
    d.send(Input::PenUp { x, y });
    assert!(d.app.ui.menu.is_open());

    let mut d = Driver::new(44);
    let cell = empty_cell(&d.app.game);
    d.write_strokes(&digit_ink(cell, 6));
    d.send(Input::TouchDown { id: 1, x, y });
    assert!(d.app.ui.pending_ink.is_some(), "INP-21: no read at a finger press");
    assert_eq!(d.app.game.value_at(cell), 0, "INP-21");
    d.send(Input::TouchUp { id: 1, x, y });
    assert!(d.app.ui.pending_ink.is_none(), "INP-21: the read at the release");
    assert_eq!(d.app.game.value_at(cell), 6, "INP-21");
    assert!(d.app.ui.menu.is_open());
}

#[test]
fn the_meter_shows_the_mode_of_the_game() {
    // DIF-6: the large knob of the meter is at the stop of `game.mode`.
    let fonts = fonts();
    let (we, wh) = (fonts.get(Weight::Medium).width(25.0, "Easy"), fonts.get(Weight::Medium).width(25.0, "Hard"));
    let stops = layout::slider_stops(layout::meter_xl(), layout::meter_xr(), we, wh);
    let y = layout::meter_y() - 8;
    for mode in 0..5u8 {
        let mut app = reference::app(&fonts);
        app.game = sudoku::app::new_game(9, mode);
        app.ui.slider = (mode + 2) % 5; // The slider of the panel does not change the meter.
        let mut pm = tiny_skia::Pixmap::new(1620, 2160).unwrap();
        sudoku::render::draw(&mut sudoku::render::Canvas::new(&mut pm, &fonts), &app);
        for (i, &x) in stops.iter().enumerate() {
            let dark = rgb_at(&pm, x.round() as i32, y)[0] < 100;
            assert_eq!(dark, i == mode as usize, "mode {mode}, stop {i}");
        }
    }
}

#[test]
fn colors_and_analytics_operate_on_a_complete_game() {
    // CMP-6: only Start new game and the level buttons of the card (CMP-10) end the complete state. The other menu items continue to operate.
    let mut d = Driver::new(45);
    solve(&mut d);
    assert!(d.app.game.completed);
    let g = d.app.game.clone();
    d.button(Button::Menu);
    d.button(Button::Colors);
    assert_eq!(d.app.ui.menu.panel(), Some(Panel::Colors));
    let (x, y) = color_point(Section::Starting, Color::Blue);
    d.finger_tap(x, y);
    assert_eq!(d.app.settings.color_starting, Color::Blue);
    d.button(Button::Colors);
    d.button(Button::Statistics);
    assert_eq!(d.app.screen, Screen::Statistics);
    d.finger_tap(40.0, 50.0);
    assert_eq!(d.app.screen, Screen::Game);
    assert_eq!(d.app.game, g, "the game stays complete and does not change");
}

#[test]
fn the_manual_does_not_change_the_game() {
    // MAN-4: pen, eraser and finger input on the manual do not change the game. The clock operates.
    let mut d = Driver::new(46);
    let cell = empty_cell(&d.app.game);
    d.tap_micro(cell, 4);
    d.write(cells().filter(|&c| !d.app.game.is_filled(c)).nth(1).unwrap(), 2);
    let key = |d: &Driver| (d.app.game.value, d.app.game.marks, d.app.game.undo.clone(), d.app.game.redo.clone());
    let before = key(&d);
    let t = d.app.game.elapsed_ms;
    d.button(Button::Menu);
    d.button(Button::Help);
    for c in [cell, (4, 4), (8, 8)] {
        d.tap_micro(c, 4);
        d.write_strokes(&digit_ink(c, 5));
        d.wait(d.app.pause_ms + 10);
        d.erase(c);
        let (x, y) = micro_center(c, 5);
        d.finger_tap(x, y);
    }
    d.swipe(true);
    d.swipe(false);
    d.finger_tap(40.0, 50.0);
    assert_eq!(d.app.screen, Screen::Game);
    assert_eq!(key(&d), before);
    assert!(d.app.game.elapsed_ms > t);
}

#[test]
fn black_is_not_in_the_palette() {
    // COL-6, COL-1: nine different colors, none of them black.
    let rgbs: Vec<[u8; 3]> = Color::ALL.iter().map(|c| c.rgb()).collect();
    assert!(rgbs.iter().all(|&c| c != [0, 0, 0]));
    assert!(rgbs.iter().enumerate().all(|(i, a)| rgbs[i + 1..].iter().all(|b| a != b)));
    let names: Vec<&str> = Color::ALL.iter().map(|c| c.name()).collect();
    assert_eq!(names, ["Gray", "White", "Yellow", "Blue", "Red", "Green", "Cyan", "Magenta", "Orange"]);
}

#[test]
fn the_palette_and_the_default_colors_have_the_approved_values() {
    // COL-1, REQUIREMENTS.md §15: the values and the defaults of the documents.
    let want = [
        (Color::Gray, [0xAE, 0xAE, 0xAE]),
        (Color::White, [0xFF, 0xFF, 0xFF]),
        (Color::Yellow, [0xFF, 0xD7, 0x40]),
        (Color::Blue, [0x40, 0x8C, 0xFF]),
        (Color::Red, [0xFF, 0x8E, 0x8E]),
        (Color::Green, [0x48, 0xD6, 0x30]),
        (Color::Cyan, [0x6F, 0xCF, 0xE6]),
        (Color::Magenta, [0xE6, 0x50, 0xE0]),
        (Color::Orange, [0xFF, 0x9A, 0x1F]),
    ];
    assert_eq!(Color::ALL.len(), want.len());
    for (c, rgb) in want {
        assert_eq!(c.rgb(), rgb, "{c:?}");
    }
    let s = sudoku::settings::Settings::default();
    assert_eq!(
        (s.color_starting, s.color_clash, s.color_highlight, s.color_completed),
        (Color::Gray, Color::Red, Color::Cyan, Color::Green)
    );
    assert!(s.highlight_on && s.auto_hide_on && s.completed_color_on, "NAV-14: the three switches are on");
}

#[test]
fn the_digits_have_their_color_on_each_background() {
    // BRD-8: starting digits are black and entry digits are #1E1E1E, also in a completed group
    // (BRD-7) and with the highlight.
    let fonts = fonts();
    let darkest = |pm: &tiny_skia::Pixmap, (r, c): Cell| {
        let (x, y) = layout::cell_origin((r, c));
        (x + 20..x + 127).flat_map(|px| (y + 20..y + 127).map(move |py| (px, py))).map(|(px, py)| rgb_at(pm, px, py)).min().unwrap()
    };
    let mut d = Driver::new(61);
    d.app.game = board_of(&["53467891.", ".........", ".........", ".........", ".........", ".........", ".........", ".........", "........."]);
    d.app.game.add_number((0, 8), 2);
    d.app.game.add_number((4, 4), 5);
    for highlight in [Highlight::None, Highlight::Number(2), Highlight::Number(5)] {
        d.app.ui.highlight = highlight;
        let pm = draw_screen(&d.app, &fonts);
        assert_eq!(cell_background(&pm, (0, 8)), if highlight == Highlight::Number(2) { Color::Cyan.rgb() } else { Color::Green.rgb() });
        assert_eq!(darkest(&pm, (0, 0)), [0, 0, 0], "a starting digit in a completed group");
        assert_eq!(darkest(&pm, (0, 8)), [0x1E, 0x1E, 0x1E], "an entry digit in a completed group");
        assert_eq!(darkest(&pm, (4, 4)), [0x1E, 0x1E, 0x1E], "an entry digit out of a group");
    }
}

#[test]
fn averages_of_the_summary() {
    // ANA-3, ANA-4: the average of `seconds`, or none ("–") if there are no results. The quantities
    // of all modes add up to the total.
    use sudoku::app::average_seconds;
    use sudoku::store::ResultRow;
    let row = |id, mode, seconds| ResultRow { id, finished_at: id, mode, givens: 30, seconds, seed: 0, symmetric: id % 2 == 0, hints: 0 };
    let rows = [row(1, 0, 100), row(2, 0, 200), row(3, 3, 61)];
    assert_eq!(average_seconds([].iter()), None);
    assert_eq!(average_seconds(rows.iter()), Some(120));
    assert_eq!(average_seconds(rows.iter().filter(|r| r.mode == 0)), Some(150));
    assert_eq!(average_seconds(rows.iter().filter(|r| r.mode == 1)), None);
    let d = Driver::from(reference::app(&fonts()));
    let per_mode: usize = (0..5u8).map(|m| d.app.results.iter().filter(|r| r.mode == m).count()).sum();
    assert_eq!(per_mode, d.app.results.len());
}

#[test]
fn the_clash_color_comes_before_the_highlight_color() {
    // BRD-7: a clashing number that is also highlighted has the clash color.
    let fonts = fonts();
    let g = reference::sample_game();
    let mut app = reference::app(&fonts);
    app.game = g.clone();
    app.ui.highlight = Highlight::Number(9);
    let mut pm = tiny_skia::Pixmap::new(1620, 2160).unwrap();
    sudoku::render::draw(&mut sudoku::render::Canvas::new(&mut pm, &fonts), &app);
    let nines: Vec<Cell> = cells().filter(|&c| g.value_at(c) == 9).collect();
    assert!(nines.iter().any(|&c| g.is_clashing(c)) && nines.iter().any(|&c| !g.is_clashing(c)));
    for c in nines {
        let (x, y) = layout::cell_origin(c);
        let want = if g.is_clashing(c) { Color::Red } else { Color::Cyan };
        assert_eq!(rgb_at(&pm, x + 8, y + 140), want.rgb(), "cell {c:?}");
    }
}

#[test]
fn a_touch_without_a_release_does_not_stop_the_next_touches() {
    // INP-15: on the device, AppLoad did not send the release of touch 1384; then all finger presses
    // had no effect. The log of the device: a press and four moves of 1384, no release, then new
    // touches.
    let mut d = Driver::new(40);
    d.send(Input::TouchDown { id: 1384, x: 800.0, y: 1900.0 });
    for k in 0..4 {
        d.send(Input::TouchMove { id: 1384, x: 800.0 + k as f32, y: 1900.0 });
    }
    // No release of 1384. After a short time, a finger taps the menu button.
    d.wait(300);
    let (x, y) = button_center(Button::Menu);
    d.send(Input::TouchDown { id: 1387, x, y });
    d.send(Input::TouchUp { id: 1387, x, y });
    assert!(d.app.ui.menu.is_open(), "the tap operates");
    // AppLoad also sends the press of the same touch again: the touch starts again.
    d.send(Input::TouchDown { id: 1390, x, y });
    d.send(Input::TouchDown { id: 1390, x, y });
    d.send(Input::TouchUp { id: 1390, x, y });
    assert!(!d.app.ui.menu.is_open(), "one tap, not two");
}

fn open_settings(d: &mut Driver) {
    if !d.app.ui.menu.is_open() {
        d.button(Button::Menu);
    }
    d.button(Button::Settings);
    assert_eq!(d.app.ui.menu.panel(), Some(Panel::Settings));
}

#[test]
fn switches_change_only_the_settings() {
    // NAV-14, UND-2, PER-3: a switch changes its setting immediately; the panel stays open; the game
    // and the undo history do not change; the setting is kept for the next start.
    let mut d = Driver::new(41);
    d.tap_micro(empty_cell(&d.app.game), 2);
    let before = (d.app.game.value, d.app.game.marks, d.app.game.undo.len(), d.app.game.redo.len());
    open_settings(&mut d);
    let (x, y) = switch_point(Switch::HighlightNumbers);
    d.finger_tap(x, y);
    assert!(!d.app.settings.highlight_on && d.app.settings.auto_hide_on);
    let (x, y) = switch_point(Switch::HideMarksAutomatically);
    d.pen_tap(x, y);
    assert!(!d.app.settings.highlight_on && !d.app.settings.auto_hide_on && d.app.settings.completed_color_on);
    let (x, y) = switch_point(Switch::ColorCompletedGroups);
    d.finger_tap(x, y);
    assert!(!d.app.settings.highlight_on && !d.app.settings.auto_hide_on && !d.app.settings.completed_color_on);
    assert_eq!(d.app.ui.menu.panel(), Some(Panel::Settings), "the panel stays open");
    assert!(d.app.settings_dirty);
    assert_eq!((d.app.game.value, d.app.game.marks, d.app.game.undo.len(), d.app.game.redo.len()), before);
    let saved: sudoku::settings::Settings = serde_json::from_str(&serde_json::to_string(&d.app.settings).unwrap()).unwrap();
    assert_eq!(saved, d.app.settings);
    // The gear and the other panel buttons change the panel (NAV-12).
    d.button(Button::Colors);
    assert_eq!(d.app.ui.menu.panel(), Some(Panel::Colors));
    d.button(Button::Settings);
    assert_eq!(d.app.ui.menu.panel(), Some(Panel::Settings));
    d.button(Button::Settings);
    assert_eq!(d.app.ui.menu.panel(), None);
}

#[test]
fn the_version_row_has_no_effect() {
    // NAV-14: a tap on the version row changes no setting, and the panel stays open.
    let mut d = Driver::new(43);
    open_settings(&mut d);
    let before = d.app.settings.clone();
    let r = layout::settings_row(layout::VERSION_ROW, d.app.update.has_row());
    let (x, y) = ((r.x0 + r.x1) as f32 / 2.0, (r.y0 + r.y1) as f32 / 2.0);
    d.finger_tap(x, y);
    d.pen_tap(x, y);
    assert_eq!(d.app.settings, before);
    assert_eq!(d.app.ui.menu.panel(), Some(Panel::Settings), "the panel stays open");
    assert!(!d.app.settings_dirty);
}

#[test]
fn no_highlight_when_highlights_are_off() {
    // HLT-6
    let mut d = Driver::new(42);
    open_settings(&mut d);
    let (x, y) = switch_point(Switch::HighlightNumbers);
    d.finger_tap(x, y);
    d.button(Button::Settings);
    let given = cells().find(|&c| d.app.game.is_given(c)).unwrap();
    d.tap_cell(given);
    assert_eq!(d.app.ui.highlight, Highlight::None);
    // The tap still is an action: it removes a "?" (QST-4).
    let cell = empty_cell(&d.app.game);
    d.write_strokes(&scribble_ink(cell));
    d.wait(d.app.pause_ms + 10);
    assert!(d.app.ui.question.is_some());
    d.tap_cell(given);
    assert!(d.app.ui.question.is_none() && d.app.ui.highlight == Highlight::None);
}

#[test]
fn the_check_permits_only_the_legal_values_of_the_highlight() {
    // HNT-14, HNT-7, HLT-4, HLT-6, CMP-3, §0 `Highlight`: the debug check refuses Reveal with no cell,
    // a Reveal cell that is not a correct entry, Reveal or Number on a completed game, Number with the
    // switch off and Number on a screen that is not Game. It permits Reveal with the switch off and
    // on the other screens.
    let check = |d: &Driver| sudoku::invariants::check_app(&d.app);
    let mut d = Driver::new(43);
    let reveal = match d.app.game.request_hint() {
        sudoku::game::Hint::Revealed(cell, _) => cell,
        h => panic!("HNT-4: a reveal on a new puzzle, not {h:?}"),
    };
    let set = |cells: &[Cell]| {
        let mut s = sudoku::game::CellSet::default();
        for &c in cells {
            s.insert(c);
        }
        s
    };
    d.app.ui.highlight = Highlight::Reveal(set(&[reveal]));
    check(&d).expect("HNT-4: Reveal of a revealed cell");
    for (what, h) in [
        ("Reveal with no cell", Highlight::Reveal(set(&[]))),
        ("Reveal of a starting number", Highlight::Reveal(set(&[given_cell(&d.app.game)]))),
        ("Reveal of an empty cell", Highlight::Reveal(set(&[empty_cell(&d.app.game)]))),
        ("Number(0)", Highlight::Number(0)),
        ("Number(10)", Highlight::Number(10)),
    ] {
        d.app.ui.highlight = h;
        assert!(check(&d).is_err(), "HNT-14, HNT-7, HLT-2: {what}");
    }
    // The switch off: Reveal is legal, Number is not (HLT-6).
    d.app.settings.highlight_on = false;
    d.app.ui.highlight = Highlight::Reveal(set(&[reveal]));
    check(&d).expect("HLT-6, HNT-7: Reveal with the switch off");
    d.app.ui.highlight = Highlight::Number(5);
    assert!(check(&d).is_err(), "HLT-6: Number with the switch off");
    d.app.settings.highlight_on = true;
    // A different screen: Reveal is legal, Number is not (HLT-4).
    for screen in [Screen::Manual, Screen::Statistics, Screen::Licenses] {
        d.app.screen = screen;
        d.app.ui.highlight = Highlight::Reveal(set(&[reveal]));
        check(&d).unwrap_or_else(|e| panic!("HNT-7: Reveal on {screen:?}: {e}"));
        d.app.ui.highlight = Highlight::Number(5);
        assert!(check(&d).is_err(), "HLT-4: Number on {screen:?}");
    }
    d.app.screen = Screen::Game;
    // A completed game: only None (CMP-3).
    for c in cells().collect::<Vec<_>>() {
        if !d.app.game.is_filled(c) {
            d.app.game.add_number(c, d.app.game.solution[c.0 as usize][c.1 as usize]);
        }
    }
    assert!(d.app.game.completed);
    d.app.ui.menu = Menu::Open(None);
    d.app.ui.highlight = Highlight::None;
    check(&d).expect("CMP-3: None on a completed game");
    for h in [Highlight::Reveal(set(&[reveal])), Highlight::Number(5)] {
        d.app.ui.highlight = h;
        assert!(check(&d).is_err(), "CMP-3, HLT-1, HNT-7: {h:?} on a completed game");
    }
}

#[test]
fn no_automatic_removal_when_it_is_off() {
    // MRK-9, UND-4: with the switch off, a new number changes no other cell; undo and redo change only
    // that cell. With the switch on again, the next number removes marks (MRK-4).
    let mut d = Driver::new(43);
    let cell = empty_cell(&d.app.game);
    let v = d.app.game.solution[cell.0 as usize][cell.1 as usize];
    // A peer where the tap adds the mark (MRK-7: no peer of it has the number v).
    let peer = peers(cell).find(|&p| !d.app.game.is_filled(p) && !peer_has(&d.app.game, p, v)).unwrap();
    d.tap_micro(peer, v);
    assert_eq!(d.app.game.marks_at(peer), mark_bit(v), "the tap adds the mark");
    open_settings(&mut d);
    let (x, y) = switch_point(Switch::HideMarksAutomatically);
    d.finger_tap(x, y);
    d.button(Button::Settings);
    let marks = d.app.game.marks;
    d.write(cell, v);
    assert_eq!(d.app.game.value_at(cell), v);
    let mut want = marks;
    want[cell.0 as usize][cell.1 as usize] = d.app.game.marks_at(cell);
    assert_eq!(d.app.game.marks, want, "no other cell changes");
    d.button(Button::Undo);
    d.button(Button::Redo);
    assert_eq!(d.app.game.marks, want);
    sudoku::invariants::check_app(&d.app).unwrap();
    // On again: the next number removes the mark of a peer.
    d.button(Button::Undo);
    d.button(Button::Settings);
    let (x, y) = switch_point(Switch::HideMarksAutomatically);
    d.finger_tap(x, y);
    d.button(Button::Settings);
    d.write(cell, v);
    assert_eq!(d.app.game.visible_marks(peer, true) & mark_bit(v), 0, "MRK-4 when the switch is on");
    assert_eq!(d.app.game.marks_at(peer) & mark_bit(v), mark_bit(v), "MRK-5: the number hides the mark, it does not remove it");
}

#[test]
fn delete_all_games() {
    // ANA-12, ANA-2, ANA-8
    let mut d = Driver::new(44);
    solve(&mut d);
    d.button(Button::Menu);
    d.button(Button::NewGame);
    d.finger_tap(layout::ng_pl() as f32 + 50.0, layout::ng_start_y() as f32);
    solve(&mut d);
    assert_eq!(d.app.results.len(), 2);
    // The menu stays open after Start new game (NAV-9).
    d.button(Button::Statistics);
    let b = layout::delete_all_button();
    let (x, y) = exact_center(b);
    d.finger_tap(x, y);
    assert!(d.app.confirm_all);
    // The dialog accepts only its buttons.
    d.finger_tap(40.0, 50.0);
    assert_eq!(d.app.screen, Screen::Statistics);
    let (cx, cy) = exact_center(layout::dialog_cancel());
    d.finger_tap(cx, cy);
    assert!(!d.app.confirm_all);
    assert_eq!(d.app.results.len(), 2, "Cancel makes no change");
    d.finger_tap(x, y);
    let (dx, dy) = exact_center(layout::dialog_delete());
    d.finger_tap(dx, dy);
    assert!(!d.app.confirm_all && d.app.results.is_empty());
    // With no results, the button has no effect.
    d.finger_tap(x, y);
    assert!(!d.app.confirm_all);
    // The list opens empty on page 1.
    let (ax, ay) = exact_center(layout::all_games_button());
    d.finger_tap(ax, ay);
    assert_eq!((d.app.screen, d.app.list.page, d.app.page_rows().len()), (Screen::GamesList, 1, 0));
}

#[test]
fn delete_all_dialog_text() {
    // REQUIREMENTS.md §13.1: "1 completed game is deleted." for one result.
    let fonts = fonts();
    let mut one = reference::app(&fonts);
    while one.results.len() > 1 {
        let id = one.results[0].id;
        one.results.retain(|r| r.id != id);
    }
    one.screen = Screen::Statistics;
    one.confirm_all = true;
    let mut pm = tiny_skia::Pixmap::new(1620, 2160).unwrap();
    sudoku::render::draw(&mut sudoku::render::Canvas::new(&mut pm, &fonts), &one);
    let mut two = reference::app(&fonts);
    two.screen = Screen::Statistics;
    two.confirm_all = true;
    let mut pm2 = tiny_skia::Pixmap::new(1620, 2160).unwrap();
    sudoku::render::draw(&mut sudoku::render::Canvas::new(&mut pm2, &fonts), &two);
    assert!(pm.data() != pm2.data(), "the text depends on the quantity");
}

// ---- Tests from the final audit (Settings panel, Statistics, INP-15).

/// The screen of an app.
fn draw_app(app: &sudoku::app::App, fonts: &Fonts) -> tiny_skia::Pixmap {
    let mut pm = tiny_skia::Pixmap::new(1620, 2160).unwrap();
    sudoku::render::draw(&mut sudoku::render::Canvas::new(&mut pm, fonts), app);
    pm
}

#[test]
fn a_control_released_after_a_pen_tap_keeps_the_highlight() {
    // HLT-4, HLT-7, MRK-15: a finger holds the menu button and the pen taps a number. When the finger
    // lifts, the menu opens, and the highlight stays with the open menu.
    let mut d = Driver::new(50);
    let (x, y) = button_center(Button::Menu);
    d.send(Input::TouchDown { id: 1, x, y });
    let given = cells().find(|&c| d.app.game.is_given(c)).unwrap();
    d.tap_cell(given);
    let v = d.app.game.value_at(given);
    assert_eq!(d.app.ui.highlight, Highlight::Number(v));
    d.send(Input::TouchUp { id: 1, x, y });
    assert!(d.app.ui.menu.is_open());
    assert_eq!(d.app.ui.highlight, Highlight::Number(v), "HLT-4: the menu opened with a highlight");
}

#[test]
fn undo_with_a_finger_while_the_pen_writes_keeps_no_ink_on_a_number() {
    // INP-5: a finger holds Undo and the pen writes in a cell. The undo puts a number back in that cell.
    // Then no ink can wait in the cell.
    let mut d = Driver::new(51);
    let cell = empty_cell(&d.app.game);
    d.button(Button::Menu);
    d.write(cell, 7);
    assert_eq!(d.app.game.value_at(cell), 7);
    d.erase(cell);
    let (x, y) = button_center(Button::Undo);
    d.send(Input::TouchDown { id: 1, x, y });
    d.write_strokes(&digit_ink(cell, 3));
    assert!(d.app.ui.pending_ink.is_some());
    d.send(Input::TouchUp { id: 1, x, y });
    sudoku::invariants::check_app(&d.app).unwrap();
    assert!(d.app.ui.pending_ink.is_none());
}

#[test]
fn a_panel_does_not_open_over_waiting_ink() {
    // NAV-11, INP-12: a finger holds the paint bucket and the pen writes. The release of the finger
    // reads the ink, as a press does. Then a tap outside the panel only closes the panel.
    let mut d = Driver::new(52);
    d.button(Button::Menu);
    let left = |d: &Driver| cells().filter(|&c| !d.app.game.is_filled(c) && c.1 < 4).collect::<Vec<_>>();
    let (cell, other) = (left(&d)[0], left(&d)[1]);
    let (x, y) = button_center(Button::Colors);
    d.send(Input::TouchDown { id: 1, x, y });
    d.write_strokes(&digit_ink(cell, 6));
    d.send(Input::TouchUp { id: 1, x, y });
    assert_eq!(d.app.ui.menu.panel(), Some(Panel::Colors));
    assert!(d.app.ui.pending_ink.is_none(), "the release reads the ink");
    let g = d.app.game.clone();
    d.tap_micro(other, 1);
    assert_eq!(d.app.ui.menu, Menu::Open(None));
    assert_eq!((d.app.game.value, d.app.game.marks, d.app.game.undo.len()), (g.value, g.marks, g.undo.len()));
}

#[test]
fn a_pen_touch_is_a_tap_only_if_it_stays_in_one_micro_cell() {
    // INP-2: a movement in the micro-cell is a tap. A movement out of it and back is writing.
    let mut d = Driver::new(53);
    // A cell where a tap adds the mark 5 (MRK-7).
    let cell = free_cell(&d.app, &[5]);
    let (x, y) = micro_center(cell, 5);
    d.send(Input::PenDown { x, y, tool: Tool::Pen });
    d.send(Input::PenMove { x: x + 10.0, y: y - 10.0 });
    d.send(Input::PenUp { x: x - 10.0, y: y + 10.0 });
    assert_eq!(d.app.game.marks_at(cell), mark_bit(5), "a tap");
    d.send(Input::PenDown { x, y, tool: Tool::Pen });
    d.send(Input::PenMove { x: x + 40.0, y });
    d.send(Input::PenUp { x, y });
    assert_eq!(d.app.game.marks_at(cell), mark_bit(5), "writing, not a tap");
    assert!(d.app.ui.pending_ink.is_some());
}

#[test]
fn the_settings_panel_closes_as_the_other_panels() {
    // NAV-11, NAV-12 for the Settings panel: the menu button, the close button and the other toolbar
    // buttons only close it. A tap on the board only closes it.
    let mut d = Driver::new(54);
    d.button(Button::Menu);
    for b in [Button::Menu, Button::Close, Button::Undo, Button::Help, Button::Statistics] {
        d.button(Button::Settings);
        assert_eq!(d.app.ui.menu.panel(), Some(Panel::Settings));
        d.button(b);
        assert_eq!(d.app.ui.menu.panel(), None, "{b:?}");
        assert!(d.app.ui.menu.is_open() && !d.app.quit && d.app.screen == Screen::Game, "{b:?}");
    }
    d.button(Button::Settings);
    let cell = cells().find(|&c| !d.app.game.is_filled(c) && c.1 < 4).unwrap();
    let before = (d.app.game.marks, d.app.game.undo.len(), d.app.settings.clone());
    d.tap_micro(cell, 1);
    assert_eq!(d.app.ui.menu, Menu::Open(None));
    assert_eq!((d.app.game.marks, d.app.game.undo.len(), d.app.settings.clone()), before);
}

#[test]
fn a_switch_does_not_change_the_changes_in_the_history() {
    // NAV-14, MRK-9: the switch does not change the history or the marks. When it is off, the
    // hidden marks show again. Undo and redo of the number do not change the marks of the peer.
    let mut d = Driver::new(55);
    let g = &d.app.game;
    let (cell, peer, v) = cells()
        .filter(|&c| !g.is_filled(c))
        .find_map(|c| {
            let v = g.solution[c.0 as usize][c.1 as usize];
            peers(c).find(|&p| !g.is_filled(p) && g.peer_digits(p) & mark_bit(v) == 0).map(|p| (c, p, v))
        })
        .unwrap();
    d.tap_micro(peer, v);
    d.write(cell, v);
    assert_eq!(d.app.game.visible_marks(peer, true) & mark_bit(v), 0);
    let marks = d.app.game.marks;
    let history = (d.app.game.undo.clone(), d.app.game.redo.clone());
    open_settings(&mut d);
    for s in Switch::ALL {
        let (x, y) = switch_point(s);
        d.finger_tap(x, y);
    }
    assert!(!d.app.settings.highlight_on && !d.app.settings.auto_hide_on && !d.app.settings.completed_color_on);
    assert_eq!((d.app.game.undo.clone(), d.app.game.redo.clone(), d.app.game.marks), (history.0, history.1, marks));
    assert_ne!(d.app.game.visible_marks(peer, false) & mark_bit(v), 0, "MRK-9: the mark shows");
    d.button(Button::Settings);
    d.button(Button::Undo);
    assert_eq!(d.app.game.value_at(cell), 0);
    d.button(Button::Redo);
    assert_eq!((d.app.game.value_at(cell), d.app.game.marks), (v, marks), "the marks do not change");
}

#[test]
fn the_switches_are_kept_when_the_app_opens_again() {
    // PER-3: the three switches go through the settings file.
    let mut d = Driver::new(56);
    open_settings(&mut d);
    for s in Switch::ALL {
        let (x, y) = switch_point(s);
        d.finger_tap(x, y);
    }
    let dir = std::env::temp_dir().join(format!("sudoku-switches-{}", std::process::id()));
    let path = dir.join("settings.json");
    sudoku::store::save_json(&path, &d.app.settings).unwrap();
    let app = sudoku::app::App::new(
        None,
        sudoku::store::load_json(&path),
        sudoku::store::ResultsDb::in_memory(),
        Box::new(TestEnv { time: 0, seed: 1 }),
        sudoku::app::App::placeholder_ng_stops(),
    );
    std::fs::remove_dir_all(&dir).ok();
    assert!(!app.settings.highlight_on && !app.settings.auto_hide_on && !app.settings.completed_color_on);
    assert_eq!(app.settings, d.app.settings);
}

#[test]
fn the_marks_of_a_cell_do_not_show_under_the_question_mark() {
    // QST-1, BRD-6: while the "?" shows, the marks and the micro-cell grid of the cell are hidden.
    // After the "?", the marks show again.
    let fonts = fonts();
    let mut app = reference::app(&fonts);
    app.game = reference::sample_game();
    let cell = cells().find(|&c| !app.game.is_filled(c)).unwrap();
    app.ui.question = Some((cell, 0));
    let without = draw_app(&app, &fonts);
    app.game.marks[cell.0 as usize][cell.1 as usize] = mark_bit(1) | mark_bit(5) | mark_bit(9);
    assert!(draw_app(&app, &fonts).data() == without.data(), "the marks are hidden");
    app.ui.question = None;
    assert!(draw_app(&app, &fonts).data() != without.data(), "the marks show again");
}

#[test]
fn delete_all_games_is_gray_without_results() {
    // ANA-12: "Delete all games" is black if there are results, and gray if there are none.
    let fonts = fonts();
    let darkest = |app: &sudoku::app::App| {
        let pm = draw_app(app, &fonts);
        let b = layout::delete_all_button();
        (b.x0..b.x1).flat_map(|x| (b.y0..b.y1).map(move |y| (x, y))).map(|(x, y)| rgb_at(&pm, x, y)[0]).min().unwrap()
    };
    let mut app = reference::app(&fonts);
    app.screen = Screen::Statistics;
    assert!(!app.results.is_empty());
    assert!(darkest(&app) < 30, "black with results");
    app.results.clear();
    assert!(darkest(&app) > 150, "gray without results");
}

#[test]
fn the_update_button_starts_only_the_installation() {
    // UPD-5: a tap on the button starts one installation. The panel stays open, and the game and the
    // settings do not change. The other parts of the update row do nothing.
    use sudoku::update::{UpdateRequest, UpdateState};
    let mut d = Driver::new(56);
    d.app.update = reference::update_state(true);
    open_settings(&mut d);
    let board = |d: &Driver| (d.app.game.value, d.app.game.marks, d.app.game.undo.len(), d.app.game.redo.len(), d.app.settings.clone());
    let before = board(&d);
    let row = layout::settings_row(layout::UPDATE_ROW, true);
    d.finger_tap((row.x0 + 10) as f32, (row.y0 + 56) as f32);
    assert!(matches!(d.app.update.state, UpdateState::Available(_)), "a tap next to the button");
    let b = layout::update_button_area();
    let (x, y) = ((b.x0 + b.x1) as f32 / 2.0, (b.y0 + b.y1) as f32 / 2.0);
    d.finger_tap(x, y);
    assert!(matches!(d.app.update.state, UpdateState::Installing(_)));
    assert!(matches!(d.app.update.request.take(), Some(UpdateRequest::Install(m)) if m.version == "v0.2.0"));
    d.finger_tap(x, y);
    assert_eq!(d.app.update.request, None, "one installation at a time");
    assert_eq!((d.app.ui.menu.panel(), d.app.screen), (Some(Panel::Settings), Screen::Game));
    assert_eq!(board(&d), before);
    let now = d.now;
    d.app.install_finished(Err("no network".into()), now);
    assert!(matches!(d.app.update.state, UpdateState::Failed(..)));
    assert_eq!(d.app.next_deadline(), Some(now + 3000), "UPD-6: the main loop wakes at the end of the 3 seconds");
    d.wait(3000);
    assert!(matches!(d.app.update.state, UpdateState::Available(_)), "UPD-6: the button shows again");
    assert_eq!(d.app.next_deadline(), None, "UPD-6: no timer after the text");
}

#[test]
fn the_check_button_sends_a_request() {
    // UPD-8: the app does not look for updates again by itself. UPD-9: a tap on "Check for
    // updates" sends one request, and it does not change the game, the settings or the panel.
    use sudoku::update::{Update, UpdateRequest, UpdateState};
    let mut d = Driver::new(57);
    d.app.update = Update::new("v0.1.0");
    assert_eq!(d.app.update.request.take(), Some(UpdateRequest::Check));
    d.app.update_checked(Err("no network".into()));
    assert_eq!(d.app.update.state, UpdateState::CheckFailed { checking: false });
    open_settings(&mut d);
    d.wait(3000);
    assert_eq!(d.app.update.request, None, "no automatic request");
    let board = |d: &Driver| (d.app.game.value, d.app.game.marks, d.app.game.undo.len(), d.app.game.redo.len(), d.app.settings.clone());
    let before = board(&d);
    let b = layout::update_button_area();
    let (x, y) = ((b.x0 + b.x1) as f32 / 2.0, (b.y0 + b.y1) as f32 / 2.0);
    d.finger_tap(x, y);
    assert_eq!(d.app.update.request.take(), Some(UpdateRequest::Check));
    d.finger_tap(x, y);
    assert_eq!(d.app.update.request, None, "a request is in progress");
    d.app.update_checked(Err("no network".into()));
    d.finger_tap(x, y);
    assert_eq!(d.app.update.request.take(), Some(UpdateRequest::Check));
    assert_eq!((d.app.ui.menu.panel(), d.app.screen), (Some(Panel::Settings), Screen::Game));
    assert_eq!(board(&d), before);
    // No update: "Sudoku is up to date" until the panel closes, then the button again.
    let m = sudoku::update::Manifest { version: "v0.1.0".into(), url: String::new(), sha256: String::new(), ..Default::default() };
    d.app.update_checked(Ok(m));
    assert_eq!(d.app.update.row_text(), Some("Sudoku is up to date"));
    d.finger_tap(x, y);
    assert_eq!(d.app.update.request, None, "the text is not a button");
    d.wait(60_000);
    assert_eq!(d.app.update.row_text(), Some("Sudoku is up to date"), "the panel is still open");
    d.button(Button::Settings);
    assert_eq!(d.app.ui.menu.panel(), None);
    open_settings(&mut d);
    assert_eq!((d.app.update.row_text(), d.app.update.button().is_some()), (None, true));
}


/// An app that starts in the mode `launch`, with the saved settings `settings` (None: no settings
/// file).
fn started(launch: sudoku::launch::Launch, settings: Option<sudoku::settings::Settings>, seed: u64) -> sudoku::app::App {
    sudoku::app::App::with_launch(launch, None, settings, sudoku::store::ResultsDb::in_memory(), Box::new(TestEnv { time: START_TIME, seed }), sudoku::app::App::placeholder_ng_stops())
}

/// The default settings with the saved value `restart_dialog_shown`.
fn saved_settings(shown: bool) -> sudoku::settings::Settings {
    sudoku::settings::Settings { restart_dialog_shown: shown, ..Default::default() }
}

/// Gives `app` the update state of the stable build v0.1.0 (the Settings panel has the update row,
/// UPD-1), with the launch of the start.
fn with_update_row(app: &mut sudoku::app::App) {
    let launch = app.update.launch;
    app.update = sudoku::update::Update { launch, ..reference::update_state(false) };
}

#[test]
fn the_restart_dialog_shows_only_at_the_first_start_while_the_update_is_not_complete() {
    // UPD-10: the dialog becomes true only at the start, exactly when restart_needed (the external
    // mode, and the app folder has the frontend files) and restart_dialog_shown is false. Then the app
    // sets the saved value to true and saves it. UPD-13: a start in the frontend mode sets it to false;
    // in the external mode it changes only from false to true. R§14.2: a settings file with no value
    // means that the dialog did not show.
    use sudoku::launch::Launch;
    let needed = Launch::external(true);
    for (launch, saved, dialog, after) in [
        (needed, None, true, true),
        (needed, Some(false), true, true),
        (needed, Some(true), false, true),
        (Launch::external(false), None, false, false),
        (Launch::external(false), Some(false), false, false),
        (Launch::external(false), Some(true), false, true),
        (Launch::Frontend, None, false, false),
        (Launch::Frontend, Some(false), false, false),
        (Launch::Frontend, Some(true), false, false),
    ] {
        let case = format!("{launch:?}, saved {saved:?}");
        let app = started(launch, saved.map(saved_settings), 60);
        assert_eq!(app.update.dialog_shown(), dialog, "UPD-10: {case}");
        assert_eq!(app.update.restart_needed(), launch == needed, "restart_needed: {case}");
        assert!(!app.update.dialog_shown() || app.update.restart_needed(), "UPD-10: dialog ⇒ restart_needed: {case}");
        assert_eq!(app.settings.restart_dialog_shown, after, "UPD-10, UPD-13: {case}");
        if saved.unwrap_or(false) != after {
            assert!(app.settings_dirty, "the app saves the new value: {case}");
        }
        if dialog {
            // R§9.2: the dialog shows over the game screen, with no ink, no highlight, no "?" and no x.
            assert_eq!(app.screen, Screen::Game, "{case}");
            assert_eq!((app.ui.highlight, app.ui.question, app.ui.refused), (Highlight::None, None, None), "{case}");
        }
    }

    // The settings file has the key restart_dialog_shown. A file of an earlier version has no key: the
    // dialog did not show.
    let first = started(needed, None, 61);
    let json = serde_json::to_value(&first.settings).unwrap();
    assert_eq!(json["restart_dialog_shown"], serde_json::json!(true), "R§14.2: {json}");
    let mut old = json.clone();
    old.as_object_mut().unwrap().remove("restart_dialog_shown");
    let old: sudoku::settings::Settings = serde_json::from_value(old).unwrap();
    assert!(!old.restart_dialog_shown);
    assert!(started(needed, Some(old), 62).update.dialog_shown(), "R§14.2: a file with no value");

    // A series of starts: the first start in the state shows the dialog, the next does not. A start in
    // the frontend mode resets the value, thus the dialog can show again when the state comes back.
    let saved = first.settings.clone();
    let second = started(needed, Some(saved), 63);
    assert!(!second.update.dialog_shown() && second.update.restart_needed(), "UPD-10: only the first start");
    let frontend = started(Launch::Frontend, Some(second.settings.clone()), 64);
    assert!(!frontend.settings.restart_dialog_shown && frontend.settings_dirty, "UPD-13");
    let again = started(needed, Some(frontend.settings.clone()), 65);
    assert!(again.update.dialog_shown(), "UPD-13: the dialog shows again");
}

#[test]
fn the_restart_dialog_accepts_only_its_buttons() {
    // UPD-10: while the dialog "Restart the interface?" shows, only "Later" and "Restart" have an
    // effect. "Later" closes it, and the row shows the button "Restart interface" (also after "Later").
    // "Restart" and the button ask the platform to run xovi/start after the game is saved, and they
    // change nothing else.
    use sudoku::launch::Launch;
    let board = |d: &Driver| (d.app.game.value, d.app.game.marks, d.app.game.undo.len(), d.app.game.redo.len(), d.app.settings.clone());
    let mut app = started(Launch::external(true), Some(saved_settings(false)), 58);
    with_update_row(&mut app);
    // The app opens with the menu open (PER-2), and the dialog shows over it.
    let mut d = Driver::opened(app);
    assert!(d.app.update.dialog_shown());
    let before = board(&d);
    let menu = d.app.ui.menu;
    // Taps under the dialog: a pen tap on a micro-cell, a finger on a cell, the toolbar buttons.
    let cell = empty_cell(&d.app.game);
    d.tap_micro(cell, 5);
    d.finger_tap(micro_center(cell, 5).0, micro_center(cell, 5).1);
    d.button(Button::Settings);
    d.button(Button::Colors);
    d.button(Button::Menu);
    assert_eq!(board(&d), before, "no effect under the dialog");
    assert_eq!(d.app.ui.menu, menu);
    assert!(d.app.update.dialog_shown() && !d.app.restart_ui);

    // "Later": the dialog closes. The saved value stays true, and the update is still not complete.
    let (lx, ly) = exact_center(layout::dialog_cancel());
    d.finger_tap(lx, ly);
    assert!(!d.app.update.dialog_shown() && !d.app.restart_ui);
    assert!(d.app.settings.restart_dialog_shown && d.app.update.restart_needed());
    assert_eq!(d.app.update.request, None);
    // The row shows the button "Restart interface".
    open_settings(&mut d);
    assert_eq!(d.app.update.row_text(), None);
    assert_eq!(d.app.update.button().map(|b| b.text().to_string()).as_deref(), Some("Restart interface"));
    // A tap on the button asks for the restart. The game, the settings and the panel do not change.
    let before = board(&d);
    d.app.game_dirty = false;
    let (bx, by) = exact_center(layout::update_button_area());
    d.finger_tap(bx, by);
    assert!(d.app.restart_ui && d.app.game_dirty, "the game is saved before the restart");
    assert_eq!(board(&d), before);
    assert_eq!(d.app.ui.menu, Menu::Open(Some(Panel::Settings)));
    assert_eq!(d.app.update.request, None, "no installation and no request");
    d.app.restart_failed();
    assert!(!d.app.restart_ui);
    assert!(d.app.update.button().is_some(), "after a failed start, the button stays");

    // The next start with the saved settings: no dialog, the row shows the button at once.
    let mut app = started(Launch::external(true), Some(d.app.settings.clone()), 59);
    with_update_row(&mut app);
    assert!(!app.update.dialog_shown());
    assert_eq!(app.update.button().map(|b| b.text().to_string()).as_deref(), Some("Restart interface"));

    // "Restart" in the dialog, with the pen.
    let mut app = started(Launch::external(true), None, 60);
    with_update_row(&mut app);
    let mut d = Driver::from(app);
    let before = board(&d);
    d.app.game_dirty = false;
    let (rx, ry) = exact_center(layout::dialog_delete());
    d.pen_tap(rx, ry);
    assert!(d.app.restart_ui, "the pen also operates the buttons");
    assert!(d.app.game_dirty, "the game is saved before the restart");
    assert_eq!(board(&d), before);
    // R§9.2: if the app cannot start the script, the dialog closes, and the row shows the button.
    d.app.restart_failed();
    assert!(!d.app.update.dialog_shown() && !d.app.restart_ui);
    assert_eq!(d.app.update.button().map(|b| b.text().to_string()).as_deref(), Some("Restart interface"));
}

#[test]
fn the_update_row_shows_only_the_restart_button_while_the_update_is_not_complete() {
    // UPD-14: while restart_needed and state ≠ Off, the row shows only "Restart interface" for each
    // value of state, it offers no update, and no installation starts. UPD-3: the gear has the caution
    // icon. UPD-10: the button shows only when restart_needed. With state = Off, there is no row, no
    // button and no icon.
    use sudoku::launch::Launch;
    use sudoku::update::{Manifest, UpToDateRow, Update, UpdateButton, UpdateRequest, UpdateState};
    let m = |v: &str| Manifest { version: v.to_string(), url: "https://example.com/a.tar.gz".to_string(), sha256: "0".repeat(64) };
    let states = [
        UpdateState::Unknown,
        UpdateState::CheckFailed { checking: false },
        UpdateState::CheckFailed { checking: true },
        UpdateState::UpToDate(UpToDateRow::CheckButton),
        UpdateState::UpToDate(UpToDateRow::Checking),
        UpdateState::UpToDate(UpToDateRow::UpToDateText),
        UpdateState::Available(m("v0.2.0")),
        UpdateState::Installing(m("v0.2.0")),
        UpdateState::Failed(m("v0.2.0"), 0),
        UpdateState::Installed,
    ];
    for state in states {
        for (launch, needed) in [(Launch::external(true), true), (Launch::external(true).at_start(false).0, true), (Launch::external(false), false), (Launch::Frontend, false)] {
            let mut u = Update { state: state.clone(), launch, request: None, ..Update::new("v0.1.0") };
            let case = format!("{state:?}, {launch:?}");
            assert_eq!(u.restart_needed(), needed, "{case}");
            if needed {
                assert_eq!((u.row_text(), u.button()), (None, Some(UpdateButton::Restart)), "UPD-14: {case}");
                assert!(u.caution(), "UPD-3: {case}");
                assert!(!u.tap(), "UPD-14: {case}");
                assert_eq!((&u.state, &u.request), (&state, &None), "UPD-14: no installation, no request: {case}");
            } else {
                assert_ne!(u.button(), Some(UpdateButton::Restart), "UPD-10: {case}");
            }
        }
    }
    // A dev build: no row, no button, no icon. The dialog shows at the first start (UPD-10).
    let u = Update { launch: Launch::external(true).at_start(false).0, ..Update::new("dev") };
    assert_eq!(u.state, UpdateState::Off);
    assert!(u.dialog_shown() && !u.has_row() && u.button().is_none() && !u.caution(), "UPD-14");

    // With the panel open: a result with a newer version offers no update, and a tap on the row asks
    // only for the restart.
    let mut app = started(Launch::external(true), Some(saved_settings(true)), 66);
    with_update_row(&mut app);
    let mut d = Driver::from(app);
    open_settings(&mut d);
    for (version, what) in [("v0.2.0", "a newer version"), ("v0.1.0", "no newer version")] {
        d.app.update_checked(Ok(m(version)));
        assert_eq!((d.app.update.row_text(), d.app.update.button()), (None, Some(UpdateButton::Restart)), "UPD-14: {what}");
        d.app.update.request = None;
        let (bx, by) = exact_center(layout::update_button_area());
        d.finger_tap(bx, by);
        assert!(d.app.restart_ui, "UPD-10: {what}");
        assert!(!matches!(d.app.update.request, Some(UpdateRequest::Install(_))), "UPD-14: no installation: {what}");
        assert!(!matches!(d.app.update.state, UpdateState::Installing(_)), "UPD-14: {what}");
        d.app.restart_failed();
    }
}

#[test]
fn an_installation_never_shows_the_restart_dialog() {
    // UPD-10: an installation never makes dialog true, and the app asks for xovi/start only when
    // restart_needed. UPD-12: after an installation, state = Installed, and the row shows "Restart
    // Sudoku to update" when restart_needed is false. UPD-3: the caution icon stays.
    use sudoku::launch::Launch;
    use sudoku::update::{Update, UpdateRequest, UpdateState};
    for launch in [Launch::Frontend, Launch::external(false)] {
        let mut app = started(launch, Some(saved_settings(false)), 67);
        app.update = Update { launch: app.update.launch, ..reference::update_state(true) };
        let mut d = Driver::from(app);
        open_settings(&mut d);
        let (bx, by) = exact_center(layout::update_button_area());
        d.finger_tap(bx, by);
        assert!(matches!(d.app.update.request.take(), Some(UpdateRequest::Install(_))), "{launch:?}");
        let now = d.now;
        d.app.install_finished(Ok(()), now);
        assert_eq!(d.app.update.state, UpdateState::Installed, "{launch:?}");
        assert!(!d.app.update.dialog_shown(), "UPD-10: {launch:?}");
        assert_eq!(d.app.update.row_text(), Some("Restart Sudoku to update"), "UPD-12: {launch:?}");
        assert_eq!(d.app.update.button(), None, "{launch:?}");
        assert!(d.app.update.caution(), "UPD-3: {launch:?}");
        assert!(!d.app.settings.restart_dialog_shown, "{launch:?}");
        d.finger_tap(bx, by);
        assert!(!d.app.restart_ui && d.app.update.request.is_none(), "UPD-10: no xovi/start: {launch:?}");
    }
}

#[test]
fn the_caution_icon_follows_the_update_state() {
    // UPD-3: the red icon on the gear shows exactly when an update is available, installs, failed or is
    // installed, or when restart_needed and state ≠ Off.
    use sudoku::launch::{Launch, Restart};
    use sudoku::update::{Update, UpdateState};
    let fonts = fonts();
    let (x, y) = ((layout::tb_cx() + 16.0 - 5.0) as i32, (layout::tb_cy(3) - 16.0) as i32);
    let available = reference::update_state(true);
    let mut installed = available.clone();
    installed.state = UpdateState::Installed;
    let needed = |u: Update| Update { launch: Launch::External(Restart::Needed { dialog: false }), ..u };
    let cases = [
        ("available", available.clone(), true),
        ("installed", installed, true),
        ("up to date", reference::update_state(false), false),
        ("dev", Update::new("dev"), false),
        ("up to date, the update is not complete", needed(reference::update_state(false)), true),
        ("available, the update is not complete", needed(available), true),
        ("dev, the update is not complete", needed(Update::new("dev")), false),
        ("up to date, the external mode with no frontend files", Update { launch: Launch::external(false), ..reference::update_state(false) }, false),
    ];
    for (what, update, want) in cases {
        sudoku::layout::set_right_handed(false);
        let mut a = reference::app(&fonts);
        a.update = update;
        a.ui.menu = Menu::Open(None);
        assert_eq!(a.update.caution(), want, "{what}");
        let mut pm = tiny_skia::Pixmap::new(layout::screen_w(), layout::screen_h()).unwrap();
        sudoku::render::draw(&mut sudoku::render::Canvas::new(&mut pm, &fonts), &a);
        assert_eq!(rgb_at(&pm, x, y) == sudoku::render::CAUTION_RED, want, "{what}");
    }
}

#[test]
fn version_json_needs_no_patch_fields_and_the_app_does_not_use_them() {
    // UPD-4: the app uses a version.json only with a correct signature. The version.json of a new
    // release has only version, url and sha256. The patch fields of an earlier release have no effect:
    // the app examines no patch checksum.
    use ed25519_dalek::{Signer, SigningKey};
    use sudoku::update::{read_manifest, Manifest};
    let key = SigningKey::from_bytes(&[7; 32]);
    let public = key.verifying_key().to_bytes();
    let sum = "ab".repeat(32);
    let url = "https://github.com/garbles/sudoku/releases/download/v0.7.0/sudoku-v0.7.0.tar.gz";
    let new = format!(r#"{{"version": "v0.7.0", "url": "{url}", "sha256": "{sum}"}}"#);
    let patch = "https://github.com/garbles/sudoku/releases/download/v0.7.0/sudoku-penregion.qmd";
    let old = format!(r#"{{"version": "v0.7.0", "url": "{url}", "sha256": "{sum}", "patch_url": "{patch}", "patch_sha256": "{}"}}"#, "cd".repeat(32));
    let bad_patch = format!(r#"{{"version": "v0.7.0", "url": "{url}", "sha256": "{sum}", "patch_url": "not a URL", "patch_sha256": "not a checksum"}}"#);
    let want = Manifest { version: "v0.7.0".to_string(), url: url.to_string(), sha256: sum.clone() };
    for (json, what) in [(&new, "no patch fields"), (&old, "the patch fields of an earlier release"), (&bad_patch, "patch fields that are not correct")] {
        let signature = key.sign(json.as_bytes()).to_bytes();
        assert_eq!(read_manifest(json.as_bytes(), &signature, &public), Ok(want.clone()), "{what}");
    }
    // A signature of other bytes or of a different key: no manifest.
    let signature = key.sign(new.as_bytes()).to_bytes();
    assert!(read_manifest(old.as_bytes(), &signature, &public).is_err());
    let other = SigningKey::from_bytes(&[8; 32]).verifying_key().to_bytes();
    assert!(read_manifest(new.as_bytes(), &signature, &other).is_err());
    assert!(read_manifest(new.as_bytes(), &signature[..63], &public).is_err());
}

/// A gzip tar archive with the folder `sudoku/` and the files `files` (the path in `sudoku/` and the
/// mode), as `tar -C dist -czf ARCHIVE sudoku` makes it: with the entries of the folders.
fn release_archive(files: &[(&str, u32)]) -> Vec<u8> {
    let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default()));
    let mut folders = vec!["sudoku/".to_string()];
    for (path, _) in files {
        if let Some((dir, _)) = path.rsplit_once('/') {
            let dir = format!("sudoku/{dir}/");
            if !folders.contains(&dir) {
                folders.push(dir);
            }
        }
    }
    for dir in &folders {
        let mut h = tar::Header::new_gnu();
        h.set_entry_type(tar::EntryType::Directory);
        h.set_mode(0o755);
        h.set_size(0);
        h.set_cksum();
        tar.append_data(&mut h, dir, std::io::empty()).unwrap();
    }
    for (path, mode) in files {
        let body = file_body(path);
        let mut h = tar::Header::new_gnu();
        h.set_size(body.len() as u64);
        h.set_mode(*mode);
        h.set_cksum();
        tar.append_data(&mut h, format!("sudoku/{path}"), body.as_bytes()).unwrap();
    }
    tar.into_inner().unwrap().finish().unwrap()
}

/// The contents of the file `path` of a test archive.
fn file_body(path: &str) -> String {
    format!("the new {path}\n")
}

/// The manifest of the archive `archive`: its checksum is correct.
fn archive_manifest(archive: &[u8]) -> sudoku::update::Manifest {
    use sha2::Digest;
    let sum = sha2::Sha256::digest(archive).iter().map(|b| format!("{b:02x}")).collect();
    sudoku::update::Manifest { version: "v0.7.0".to_string(), url: "https://example.com/sudoku-v0.7.0.tar.gz".to_string(), sha256: sum }
}

/// The files of the folder `dir` and of its subfolders: the path, the contents and the mode.
fn folder_files(dir: &Path) -> Vec<(String, Vec<u8>, u32)> {
    use std::os::unix::fs::PermissionsExt;
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>, u32)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
                out.push((path.strip_prefix(root).unwrap().to_string_lossy().into_owned(), std::fs::read(&path).unwrap(), mode));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

/// A new empty folder for one test case.
fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("sudoku-rules-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// An app folder `root/apps/sudoku` of the frontend release that operates now. Returns its path.
fn installed_app(root: &Path) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let app = root.join("apps/sudoku");
    std::fs::create_dir_all(app.join("backend")).unwrap();
    for f in sudoku::launch::APP_FOLDER_FILES {
        std::fs::write(app.join(f), format!("the old {f}\n")).unwrap();
    }
    for f in ["sudoku", "backend/entry"] {
        std::fs::set_permissions(app.join(f), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    app
}

#[test]
fn an_installation_examines_the_files_of_the_archive() {
    // UPD-12: the archive must have sudoku/ with sudoku and external.manifest.json. With manifest.json,
    // it must also have resources.rcc and backend/entry. An archive with no manifest.json (a release
    // before the frontend) is correct with the two files only. UPD-6: when a step fails, the app folder
    // does not change. UPD-4: the checksum of the archive must be correct. After the installation,
    // sudoku and backend/entry are executable, also when the archive did not give them the mode.
    const FILE: u32 = 0o644;
    const EXE: u32 = 0o755;
    let frontend = [("sudoku", EXE), ("manifest.json", FILE), ("resources.rcc", FILE), ("backend/entry", EXE), ("external.manifest.json", FILE), ("icon.png", FILE)];
    let without = |names: &[&str]| frontend.iter().copied().filter(|(f, _)| !names.contains(f)).collect::<Vec<_>>();
    let cases: Vec<(&str, Vec<(&str, u32)>, bool)> = vec![
        ("a release with the frontend", frontend.to_vec(), true),
        ("a release with the frontend, no executable modes in the archive", frontend.iter().map(|&(f, _)| (f, FILE)).collect(), true),
        ("a release before the frontend", vec![("sudoku", EXE), ("external.manifest.json", FILE), ("icon.png", FILE)], true),
        ("only the two necessary files", vec![("sudoku", EXE), ("external.manifest.json", FILE)], true),
        ("no manifest.json, a part of the other frontend files", without(&["manifest.json", "backend/entry"]), true),
        ("manifest.json with no resources.rcc", without(&["resources.rcc"]), false),
        ("manifest.json with no backend/entry", without(&["backend/entry"]), false),
        ("manifest.json with no other frontend file", without(&["resources.rcc", "backend/entry"]), false),
        ("no external.manifest.json", without(&["external.manifest.json"]), false),
        ("no program", without(&["sudoku"]), false),
        ("an empty folder", vec![], false),
    ];
    for (i, (what, files, accepted)) in cases.into_iter().enumerate() {
        let root = scratch(&format!("archive-{i}"));
        let app = installed_app(&root);
        let staging = root.join("data/update");
        let before = folder_files(&app);
        let archive = release_archive(&files);
        let result = sudoku::update::install(&archive, &archive_manifest(&archive), &staging, &app);
        if !accepted {
            assert!(result.is_err(), "UPD-12: {what}: {result:?}");
            assert_eq!(folder_files(&app), before, "UPD-6: {what}: the app folder does not change");
            let _ = std::fs::remove_dir_all(&root);
            continue;
        }
        assert_eq!(result, Ok(()), "UPD-12: {what}");
        let after = folder_files(&app);
        let names: Vec<&str> = after.iter().map(|(f, _, _)| f.as_str()).collect();
        let mut want: Vec<&str> = files.iter().map(|(f, _)| *f).collect();
        want.sort();
        assert_eq!(names, want, "{what}: the app folder is the folder of the archive");
        for (f, body, mode) in &after {
            assert_eq!(String::from_utf8_lossy(body), file_body(f), "{what}: {f}");
            if *f == "sudoku" || *f == "backend/entry" {
                assert_eq!(mode & 0o111, 0o111, "UPD-12: {what}: {f} is executable ({mode:o})");
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    // UPD-4: an archive whose checksum is not the checksum of version.json changes no file.
    let root = scratch("archive-checksum");
    let app = installed_app(&root);
    let before = folder_files(&app);
    let archive = release_archive(&frontend);
    let mut m = archive_manifest(&archive);
    m.sha256 = "0".repeat(64);
    assert!(sudoku::update::install(&archive, &m, &root.join("data/update"), &app).is_err());
    assert_eq!(folder_files(&app), before, "UPD-4, UPD-6");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_installation_across_file_systems_copies_the_backend_folder() {
    // UPD-12: the app folder has the subfolder backend/ of the archive, also when the app copied the
    // new folder across file systems (R§9.2, step 4). The test needs two writable folders on
    // different file systems: on Linux /dev/shm (tmpfs) is one of them.
    use std::os::unix::fs::MetadataExt;
    let mut candidates = vec![std::path::PathBuf::from("/dev/shm"), std::env::temp_dir(), std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))];
    candidates.retain(|d| d.is_dir() && std::fs::metadata(d).map(|m| !m.permissions().readonly()).unwrap_or(false));
    let pair = candidates.iter().enumerate().find_map(|(i, a)| {
        candidates[i + 1..].iter().find(|b| std::fs::metadata(a).unwrap().dev() != std::fs::metadata(b).unwrap().dev()).map(|b| (a.clone(), b.clone()))
    });
    let Some((data_fs, app_fs)) = pair else {
        eprintln!("SKIPPED: no two file systems among {candidates:?}; the Linux tests examine the copy");
        return;
    };
    let tag = format!("sudoku-rules-copy-{}", std::process::id());
    let (data_root, app_root) = (data_fs.join(&tag), app_fs.join(&tag));
    for d in [&data_root, &app_root] {
        let _ = std::fs::remove_dir_all(d);
        std::fs::create_dir_all(d).unwrap();
    }
    let app = installed_app(&app_root);
    let files = [("sudoku", 0o644), ("manifest.json", 0o644), ("resources.rcc", 0o644), ("backend/entry", 0o644), ("external.manifest.json", 0o644), ("icon.png", 0o644)];
    let archive = release_archive(&files);
    let result = sudoku::update::install(&archive, &archive_manifest(&archive), &data_root.join("update"), &app);
    assert_eq!(result, Ok(()), "UPD-12: {data_fs:?} and {app_fs:?}");
    let after = folder_files(&app);
    let names: Vec<&str> = after.iter().map(|(f, _, _)| f.as_str()).collect();
    assert_eq!(names, ["backend/entry", "external.manifest.json", "icon.png", "manifest.json", "resources.rcc", "sudoku"]);
    for (f, body, mode) in &after {
        assert_eq!(String::from_utf8_lossy(body), file_body(f), "{f}");
        if *f == "sudoku" || *f == "backend/entry" {
            assert_eq!(mode & 0o111, 0o111, "UPD-12: {f} is executable after the copy ({mode:o})");
        }
    }
    assert!(sudoku::launch::has_frontend_files(&app));
    let _ = std::fs::remove_dir_all(&data_root);
    let _ = std::fs::remove_dir_all(&app_root);
}

#[test]
fn the_frontend_mode_deletes_the_old_ink_patch() {
    // UPD-11: the app deletes the ink patch sudoku-penregion.qmd, its stamp file sudoku-penregion.json
    // and the pen area file, if they are there. It deletes no other file. R§14.4 gives the folder.
    use sudoku::update::{remove_ink_patch, PATCH_DIR, PATCH_NAME, PATCH_STAMP};
    assert_eq!(PATCH_DIR, "/home/root/xovi/exthome/qt-resource-rebuilder");
    assert_eq!((PATCH_NAME, PATCH_STAMP), ("sudoku-penregion.qmd", "sudoku-penregion.json"));
    let root = scratch("patch");
    let patches = root.join("qt-resource-rebuilder");
    std::fs::create_dir_all(&patches).unwrap();
    let area = root.join("sudoku-pen-region");
    for f in [patches.join(PATCH_NAME), patches.join(PATCH_STAMP), patches.join("other-app.qmd"), area.clone()] {
        std::fs::write(f, "x").unwrap();
    }
    remove_ink_patch(&patches, &area);
    assert!(!patches.join(PATCH_NAME).exists() && !patches.join(PATCH_STAMP).exists() && !area.exists());
    assert!(patches.join("other-app.qmd").exists(), "the patch of a different app stays");
    // No file: no change and no failure. Only one of the files: it goes.
    remove_ink_patch(&patches, &area);
    std::fs::write(patches.join(PATCH_STAMP), "x").unwrap();
    remove_ink_patch(&patches, &area);
    assert!(!patches.join(PATCH_STAMP).exists());
    let _ = std::fs::remove_dir_all(&root);
}
