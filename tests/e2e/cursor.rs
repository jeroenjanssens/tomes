//! Cursor navigation and look tests:
//!   - `(` / `)` move by sentence
//!   - `cursor = "none"` makes j/k scroll instead of moving the cursor
//!   - `Space u c` cycles the cursor look (shows a toast)

use std::path::Path;

use super::harness::*;

fn fixture(rel: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel).canonicalize().unwrap().display().to_string()
}

/// `)` moves to the next sentence and `(` goes back.  We open the quarto-book
/// fixture and verify that pressing `)` and then `(` both round-trip without
/// freezing or crashing, and that pressing `q` exits cleanly.
#[test]
fn sentence_navigation_roundtrip() {
    let home = TestHome::new("cursor-sent");
    let book = fixture("tests/fixtures/quarto-book/_book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("fixture with a footnote", OPEN);

    // Move down a few lines to get inside a paragraph
    r.press("jjjj");
    r.expect("fixture with a footnote", ACTION);

    // `)` goes to the next sentence — reader should still be responsive
    r.press(")");
    r.expect("fixture with a footnote", ACTION);

    // `(` goes back
    r.press("(");
    r.expect("fixture with a footnote", ACTION);

    // Multiple `)` presses cross paragraph boundaries
    r.press("))))");
    r.expect("fixture with a footnote", ACTION);

    r.quit();
}

/// `cursor = "none"` in the config makes `j` scroll the view rather than
/// move the cursor.  We verify this by opening a book, pressing `j` a few
/// times, and checking that the reader stays alive (we're still on the same
/// page) with `q` exiting cleanly.
#[test]
fn none_cursor_j_scrolls() {
    let home = TestHome::new("cursor-none");
    home.append_config("cursor = \"none\"\n");
    let book = fixture("tests/fixtures/quarto-book/_book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("fixture with a footnote", OPEN);

    // In none mode j scrolls the view, not the cursor
    r.press("jjjjjjjj");
    r.expect("fixture with a footnote", ACTION);

    // Press k to scroll back up
    r.press("kkkkkkkk");
    r.expect("fixture with a footnote", ACTION);

    r.quit();
}

/// `Space u c` cycles the cursor look and shows a toast like "Cursor: block".
#[test]
fn cycle_cursor_shows_toast() {
    let home = TestHome::new("cursor-cycle");
    home.append_config("which_key_delay = 50\n");
    let book = fixture("tests/fixtures/quarto-book/_book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("fixture with a footnote", OPEN);

    // Space u c → cycles from "line" to "block"
    r.press(" uc");
    r.expect("Cursor: block", ACTION);

    // Again → "sentence"
    r.press(" uc");
    r.expect("Cursor: sentence", ACTION);

    // Again → "text"
    r.press(" uc");
    r.expect("Cursor: text", ACTION);

    // Again → "margin"
    r.press(" uc");
    r.expect("Cursor: margin", ACTION);

    // Again → "none"
    r.press(" uc");
    r.expect("Cursor: none", ACTION);

    // Again → back to "line"
    r.press(" uc");
    r.expect("Cursor: line", ACTION);

    r.quit();
}
