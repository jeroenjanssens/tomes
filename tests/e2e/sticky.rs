//! Sticky heading tests: verify that the breadcrumb line appears at the top of
//! the text column when a section heading has scrolled off screen, and that
//! clicking it navigates back to that heading.

use std::path::Path;

use super::harness::*;

fn fixture(rel: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel).canonicalize().unwrap().display().to_string()
}

/// Open chapter 5 of dsatcl and scroll to the bottom with `G`.  Near the
/// bottom, both the chapter heading and the current section heading have
/// scrolled off the top of the text column; the sticky breadcrumb joins them
/// with ` › `.  That character is unique to the sticky line — it never appears
/// in the sidebar, the status bar, or the main content text.
#[test]
fn sticky_breadcrumb_separator_appears_at_bottom() {
    let home = TestHome::new("sticky-sep");
    let book = fixture("tests/fixtures/dsatcl");
    let mut r = Reader::start(&home.path, &["-c", "5", &book]);
    // Wait for the chapter body to be fully rendered in the main text area.
    // "Two chapters ago" is the first sentence; it only appears once the page
    // has been laid out.
    r.expect("Two chapters ago", OPEN);

    // `G` jumps to the bottom of the chapter.  At that point every heading
    // is above the fold and the breadcrumb has at least two parts.
    r.press("G");
    r.expect("›", ACTION);

    r.quit();
}

/// When `sticky = false` the breadcrumb is never drawn; the ` › ` separator
/// must therefore never appear, no matter how far we scroll.
#[test]
fn sticky_disabled_no_breadcrumb_separator() {
    let home = TestHome::new("sticky-off");
    home.append_config("sticky = false\n");
    let book = fixture("tests/fixtures/dsatcl");
    let mut r = Reader::start(&home.path, &["-c", "5", &book]);
    r.expect("Two chapters ago", OPEN);

    // Go to the bottom — same as the positive test, but sticky is off.
    r.press("G");

    // With no sticky there is no › on screen.
    std::thread::sleep(std::time::Duration::from_millis(500));
    assert!(!r.screen().contains('›'), "sticky breadcrumb appeared despite sticky = false:\n{}", r.screen());
    r.quit();
}

/// Clicking the sticky line navigates to the heading it represents.
///
/// We jump to the bottom of chapter 5 so the breadcrumb has two or more
/// parts.  The first part (the chapter heading, "5 Scrubbing Data") starts
/// at column 0 of the breadcrumb.  Clicking there navigates to the chapter
/// heading, which brings "Two chapters ago" (the first paragraph) back into
/// view.
///
/// Layout with 100×30 terminal, sidebar = 34 wide, default config (width = 82):
///   sidebar.width = 34  →  body.x = 34, body.width = 66
///   text_w = min(82, 66−4) = 62   text.x = 34 + (66−63)/2 = 35  (ratatui, 0-based)
///   tab bar at ratatui y = 0  →  text.y = 1
///   sticky at  ratatui y = 1  →  SGR row 2 (1-based)
///
///   click target: a column inside the chapter-heading part (the first part
///   of the breadcrumb, columns 0–15 relative to text.x).
///   ratatui column = text.x + 5 = 35 + 5 = 40  →  SGR column 41 (1-based)
#[test]
fn sticky_click_navigates_to_heading() {
    let home = TestHome::new("sticky-click");
    let book = fixture("tests/fixtures/dsatcl");
    let mut r = Reader::start(&home.path, &["-c", "5", &book]);
    r.expect("Two chapters ago", OPEN);

    // Jump to the bottom so the sticky breadcrumb is active.
    r.press("G");
    r.expect("›", ACTION);

    // Click the first row of the text column (the sticky breadcrumb).
    // The chapter heading part starts at breadcrumb offset 0 → ratatui column
    // 35 + 0 = 35.  We click five columns in (ratatui 40 = SGR 41) to land
    // well inside the first (chapter) part of the breadcrumb.
    // SGR left-click: press then release.
    r.press_raw(b"\x1b[<0;41;2M"); // press
    r.press_raw(b"\x1b[<0;41;2m"); // release

    // After navigating to the chapter heading the first paragraph should be
    // visible again (the view is back at the top).
    r.expect("Two chapters ago", ACTION);

    r.quit();
}
