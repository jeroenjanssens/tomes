//! The outline sidebar: toggle, navigate with j/k, Enter, `/` filter.

use std::path::Path;

use super::harness::*;

fn fixture(rel: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel).canonicalize().unwrap().display().to_string()
}

/// Open the outline with `Space E` (FocusSidebar), navigate with j/k, Enter
/// goes to the selected chapter, then test the `/` filter.
///
/// The mdBook fixture TOC (visible sidebar items):
///   0: Preface, 1: Part One (part title), 2: 1. Code, 3: 1.1 Numbers,
///   4: 2. Notes, 5: 3. Draft
///
/// Sidebar ESC behaviour (when sidebar is focused):
///   - 1st ESC while `sidebar_typing = true` → clears filter, stops typing
///     but focus **stays** in the sidebar.
///   - 2nd ESC while `sidebar_typing = false` → clears filter, moves focus
///     back to the text pane.
///
/// Therefore the test presses ESC twice before quitting.
#[test]
fn outline_toggle_navigate_filter() {
    let home = TestHome::new("outline");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    // Space+E (FocusSidebar) opens the sidebar and moves focus there
    r.press(" E");
    r.expect("Preface", ACTION);

    // j moves down through: Preface → Part One → Code → Numbers → Notes
    r.press("jjjj");
    // Enter navigates to "Notes" and moves focus back to the text
    r.press(ENTER);
    // Notes chapter heading appears
    r.expect("A note", ACTION);

    // Space+E again opens the sidebar focused once more
    r.press(" E");
    r.expect("Notes", ACTION);

    // Press `/` to start filter, type "no"
    r.press("/no");
    // "Numbers" is not in the filter results (numbers doesn't contain "no")
    r.wait_gone("Numbers", ACTION);
    // "Notes" is still visible
    r.expect("Notes", ACTION);

    // First ESC: clears the filter, stops typing, but focus stays in sidebar
    r.press(ESC);
    // "Numbers" reappears once the filter is cleared
    r.expect("Numbers", ACTION);

    // Second ESC: exits the sidebar (moves focus back to the text pane).
    // Wait 200ms after sending ESC so that crossterm treats it as a
    // standalone key (not the start of an escape sequence) before we
    // send the next key.  Without the gap, \x1b immediately followed by
    // `q` from r.quit() would be read as Alt-q (xterm-256color).
    r.press(ESC);
    std::thread::sleep(std::time::Duration::from_millis(200));

    // Now q should quit the program (focus is in text, not sidebar)
    r.quit();
}
