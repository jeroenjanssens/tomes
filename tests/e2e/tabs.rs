//! Tab bar end-to-end tests.

use std::path::Path;

use super::harness::*;

fn fixture(rel: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel).canonicalize().unwrap().display().to_string()
}

/// The tab bar is visible and shows the five tabs.
#[test]
fn tab_bar_shows_tabs() {
    let home = TestHome::new("tabs-visible");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);
    // All five tab labels are on screen (the bar has 30 rows, >= 24, so auto shows it)
    let s = r.screen();
    assert!(s.contains("Start"), "Start tab not visible\n{s}");
    assert!(s.contains("Library"), "Library tab not visible\n{s}");
    assert!(s.contains("Explore"), "Explore tab not visible\n{s}");
    assert!(s.contains("Help"), "Help tab not visible\n{s}");
    r.quit();
}

/// `tabs = "never"` hides the tab bar.
#[test]
fn tabs_never_hides_bar() {
    let home = TestHome::new("tabs-never");
    home.append_config("tabs = \"never\"\n");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);
    let s = r.screen();
    // With tabs = "never", the first line should NOT contain "⌂" (Start tab icon)
    assert!(!s.starts_with(" ⌂"), "tab bar shown with tabs = \"never\"\n{s}");
    r.quit();
}

/// `g 2` goes to the Library tab; `g 3` returns to the book at the same position.
#[test]
fn g2_library_g3_reading() {
    let home = TestHome::new("tabs-g2-g3");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    // Navigate to chapter 2
    r.press(":2\r");
    r.expect("Code", ACTION);

    // g 2 → Library tab
    r.press("g2");
    r.expect("Yours", ACTION);

    // g 3 → back to the book, at the same chapter (not reloaded from scratch)
    r.press("g3");
    r.expect("Code", ACTION);

    r.quit();
}

/// `g 1` goes to the Start/welcome tab.
#[test]
fn g1_goes_to_start() {
    let home = TestHome::new("tabs-g1");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    r.press("g1");
    r.expect("Keys to know", OPEN);

    r.quit();
}

/// The third tab always shows the last real book title, never the welcome page title.
#[test]
fn tab_bar_reading_title_on_start_tab() {
    let home = TestHome::new("tabs-title");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    // The Reading tab should show the book's real title
    let s = r.screen();
    assert!(s.contains("Fixture Book"), "book title not in tab bar on reading tab\n{s}");

    // Switch to Start; the third tab should still show the book title, not "tomes"
    r.press("g1");
    r.expect("Keys to know", OPEN);
    let s = r.screen();
    assert!(s.contains("Fixture Book"), "book title disappeared from tab bar on start tab\n{s}");
    assert!(!s.starts_with(" ⌂ Start   ▤ Library   ● tomes"), "tab bar shows welcome title\n{s}");

    r.quit();
}

/// `g 1` then `g 3`: the book is restored from memory — no reload, same position.
#[test]
fn g1_g3_parks_and_restores_book() {
    let home = TestHome::new("tabs-park");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    // Navigate to chapter 2
    r.press(":2\r");
    r.expect("Code", ACTION);

    // g 1 → Start tab
    r.press("g1");
    r.expect("Keys to know", OPEN);

    // g 3 → back to the reading tab: book should be right there, no Loading popup
    r.press("g3");
    r.expect("Code", ACTION);
    // No Loading popup should appear (book is in memory)
    let s = r.screen();
    assert!(!s.contains("Loading"), "unexpected Loading popup after g3\n{s}");

    r.quit();
}

/// Backspace on the Start tab goes back to the book (history navigation still works).
#[test]
fn backspace_from_start_tab() {
    let home = TestHome::new("tabs-back");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    // g 1 → Start tab
    r.press("g1");
    r.expect("Keys to know", OPEN);

    // Backspace → back to the book
    r.press(BACKSPACE);
    r.expect("This is a fixture with a footnote", ACTION);

    r.quit();
}

/// `g 4` opens the Explore page (books to try, Wikipedia, feeds).
#[test]
fn g4_opens_explore() {
    let home = TestHome::new("tabs-g4");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    r.press("g4");
    // Wait for the Wikipedia section which is unique to the Explore page
    r.expect("Wikipedia", ACTION);
    let s = r.screen();
    assert!(
        s.contains("Wikipedia") || s.contains("Books to try") || s.contains("Explore"),
        "Explore page not shown\n{s}"
    );

    // Backspace returns to the reading tab
    r.press(BACKSPACE);
    r.expect("This is a fixture with a footnote", ACTION);
    r.quit();
}

/// `g 5` opens the Help page (keys by group, with an outline).
#[test]
fn g5_opens_help() {
    let home = TestHome::new("tabs-g5");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    r.press("g5");
    // The Help page shows "Moving" (first key group), unique to the Help page
    r.expect("Moving", ACTION);
    let s = r.screen();
    assert!(s.contains("Moving"), "Moving group missing on Help page\n{s}");

    // Backspace returns to the reading tab
    r.press(BACKSPACE);
    r.expect("This is a fixture with a footnote", ACTION);
    r.quit();
}

/// The Explore page has sections; Backspace returns to the reading tab.
#[test]
fn explore_has_sections_and_backspace_returns() {
    let home = TestHome::new("tabs-explore-link");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    r.press("g4");
    // Wait for a section heading that is unique to the Explore page
    // (Wikipedia source is on by default, so "Wikipedia" appears)
    r.expect("Wikipedia", ACTION);
    let s = r.screen();
    assert!(s.contains("Wikipedia") || s.contains("Books to try"), "No sections on Explore page\n{s}");

    // Backspace should return to the reading tab
    r.press(BACKSPACE);
    r.expect("This is a fixture with a footnote", ACTION);
    r.quit();
}

/// Backspace right after `g 1` goes back to the book, even before the
/// welcome page is drawn, and the welcome page's hint doesn't stay
#[test]
fn backspace_on_start_goes_back_to_the_book() {
    let home = TestHome::new("tabs-back");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);
    r.press(":2\r");
    r.expect("Code", ACTION);
    r.press("g1\x7f");
    r.expect("Code", ACTION);
    // Nothing comes after it to cover the book
    std::thread::sleep(std::time::Duration::from_millis(500));
    let s = r.screen();
    assert!(s.contains("Code") && !s.contains("read books in your terminal"), "{s}");
    assert!(!s.contains("Space o opens the library"), "the welcome page's hint stayed\n{s}");
    r.quit();
}
