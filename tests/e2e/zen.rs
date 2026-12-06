//! Zen mode tests:
//!   - `Space z` enters Zen mode; pressing it again leaves
//!   - `[zen] enabled = true` starts in Zen mode
//!   - `j` in Zen mode (cursor = "none") scrolls the view

use std::path::Path;

use super::harness::*;

fn fixture(rel: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel).canonicalize().unwrap().display().to_string()
}

/// `Space z` enters Zen mode (shows toast "Zen mode · Space z exits") and
/// pressing `Space z` again leaves it (shows "Zen mode off").
#[test]
fn space_z_toggles_zen() {
    let home = TestHome::new("zen-toggle");
    let book = fixture("tests/fixtures/quarto-book/_book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("fixture with a footnote", OPEN);

    // Enter Zen mode
    r.press(" z");
    r.expect("Zen mode", ACTION);

    // Leave Zen mode
    r.press(" z");
    r.expect("Zen mode off", ACTION);

    r.quit();
}

/// `[zen] enabled = true` in the config starts the reader in Zen mode.
/// We check that the initial screen still shows book content (not broken).
#[test]
fn zen_enabled_starts_in_zen() {
    let home = TestHome::new("zen-enabled");
    home.append_config("[zen]\nenabled = true\n");
    let book = fixture("tests/fixtures/quarto-book/_book");
    let mut r = Reader::start(&home.path, &[&book]);
    // Book still opens fine
    r.expect("fixture with a footnote", OPEN);

    // `Space z` exits Zen mode
    r.press(" z");
    r.expect("Zen mode off", ACTION);

    r.quit();
}

/// In Zen mode with the default `cursor = "none"`, pressing `j` scrolls the
/// view without moving a visible cursor.  The reader stays alive.
#[test]
fn zen_j_scrolls_with_none_cursor() {
    let home = TestHome::new("zen-scroll");
    // Start in Zen with cursor = none (the defaults)
    home.append_config("[zen]\nenabled = true\n");
    let book = fixture("tests/fixtures/dsatcl");
    let mut r = Reader::start(&home.path, &["-c", "1", &book]);
    r.expect("Having both", OPEN);

    // `j` scrolls the page a line each time: the chapter's title goes off
    // the top
    r.expect("1  Introduction", ACTION);
    for _ in 0..8 {
        r.press("j");
    }
    r.wait_gone("1  Introduction", ACTION);

    r.quit();
}

/// `Space u f` cycles focus: none → paragraph → sentence → line → none.
#[test]
fn cycle_focus_shows_toast() {
    let home = TestHome::new("zen-focus-cycle");
    let book = fixture("tests/fixtures/quarto-book/_book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("fixture with a footnote", OPEN);

    // First press: none → paragraph
    r.press(" uf");
    r.expect("Focus: paragraph", ACTION);

    // Second: paragraph → sentence
    r.press(" uf");
    r.expect("Focus: sentence", ACTION);

    // Third: sentence → line
    r.press(" uf");
    r.expect("Focus: line", ACTION);

    // Fourth: line → none
    r.press(" uf");
    r.expect("Focus: none", ACTION);

    r.quit();
}
