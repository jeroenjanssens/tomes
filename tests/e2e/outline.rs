//! The outline sidebar: toggle, navigate with j/k, Enter, `/` filter.

use std::path::Path;

use super::harness::*;

fn fixture(rel: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel).canonicalize().unwrap().display().to_string()
}

/// Send a SGR mouse left-click at (col, row) 1-based.
fn click(r: &mut Reader, col: u16, row: u16) {
    // SGR press: \x1b[<0;col;rowM — release: \x1b[<0;col;rowm
    let press = format!("\x1b[<0;{col};{row}M");
    let release = format!("\x1b[<0;{col};{row}m");
    r.press_raw(press.as_bytes());
    r.press_raw(release.as_bytes());
}

/// Open the outline with `Space E` (FocusSidebar), navigate with j/k/l, Enter
/// goes to the selected chapter, then test the `/` filter.
///
/// The mdBook fixture TOC (Draft has no link so is not parsed):
///   - root: Preface
///   - Part One (closed by default)
///     - 1. Code (closed)
///       - 1.1 Numbers
///     - 2. Notes
///
/// Tree navigation: `l` opens a closed group and `l` again enters its first
/// child.  Starting on the Preface page only Preface and Part One are visible
/// (Part One is closed).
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

    // Space+E (FocusSidebar) opens the sidebar and moves focus there.
    // On Preface page, only Preface and Part One (closed) are visible.
    r.press(" E");
    r.expect("Preface", ACTION);

    // j → Part One; l → open Part One (Code and Notes become visible);
    // l → move into Code (first child of Part One); j → Notes; Enter → navigate.
    r.press("jllj");
    r.press(ENTER);
    // Notes chapter content appears
    r.expect("A note", ACTION);

    // Space+E again opens the sidebar focused once more
    r.press(" E");
    r.expect("Notes", ACTION);

    // Press `/` to start filter, type "note"
    r.press("/note");
    // "Preface" is hidden (does not contain "note")
    r.wait_gone("Preface", ACTION);
    // "Notes" is still visible
    r.expect("Notes", ACTION);

    // First ESC: clears the filter, stops typing, but focus stays in sidebar
    r.press(ESC);
    // "Preface" reappears once the filter is cleared
    r.expect("Preface", ACTION);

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

/// Turn on figures with `t` (kind picker), navigate to a figure entry, Enter
/// lands at the figure in the text; then click the chips row to open the picker.
#[test]
fn outline_toggle_figure_enter_and_chip_click() {
    let home = TestHome::new("outline-figure-enter");
    home.append_config("sidebar = true\ntabs = \"never\"\n");
    let book = fixture("tests/fixtures/dsatcl");
    let mut r = Reader::start(&home.path, &["-c", "2", &book]);
    r.expect("Getting Started", OPEN);

    // Open the sidebar and focus it
    r.press(" E");
    r.expect("Getting Started", ACTION);

    // Press `t` to open the kinds picker; Figures is first
    r.press("t");
    r.expect("Figures", ACTION);

    // Enter: toggle Figures on; the picker shows ● for Figures
    r.press(ENTER);
    r.expect("●", ACTION);
    // Close the picker with ESC
    r.press(ESC);

    // The chips row now shows ▣ in the sidebar
    r.expect("▣", ACTION);

    // Navigate to Figure 2.1 (first figure in chapter 2, under section 2.3.3).
    // `l` on the open Getting Started group enters its first child (2.1).
    // Then j×6: 2.2, 2.3, 2.3.1, 2.3.2, 2.3.3 (open), Figure 2.1.
    r.press("l");
    for _ in 0..6 {
        r.press("j");
    }
    // Press Enter to navigate to Figure 2.1
    r.press(ENTER);
    // Figure 2.1 caption: "I use the term command-line tool as an umbrella term"
    r.expect("umbrella", ACTION);

    // Re-open the sidebar and click the chips row.
    // A click on the chips row opens the outline-kinds picker.
    r.press(" E");
    r.expect("▣", ACTION);
    click(&mut r, 2, 2);
    r.expect("Figures", ACTION); // kind picker is open

    // ESC closes the kind picker; ESC again exits the sidebar.
    // press_raw inserts a 150 ms gap after each ESC automatically, so no
    // extra sleep is needed before r.quit().
    r.press(ESC);
    r.press(ESC);
    r.quit();
}

/// `T` in the sidebar opens a kind picker; selecting Figures lists figures
/// from multiple chapters of DSatCL.
#[test]
fn book_kind_outline_lists_figures_across_chapters() {
    let home = TestHome::new("book-kind-outline");
    home.append_config("sidebar = true\ntabs = \"never\"\n");
    let book = fixture("tests/fixtures/dsatcl");
    let mut r = Reader::start(&home.path, &["-c", "2", &book]);
    r.expect("Getting Started", OPEN);

    // Open the sidebar
    r.press(" E");
    r.expect("Getting Started", ACTION);

    // Press T to open the book-kind picker (no block entry selected → picker opens)
    r.press("T");
    r.expect("Figures", ACTION);

    // Enter: pick Figures → book-kind outline of figures.
    // Chapter 2 is already parsed, so its figures appear immediately with
    // the chapter label "Getting Started".
    r.press(ENTER);
    r.expect("Getting Started", ACTION);

    // Allow background loading to add figures from more chapters.
    // Fixture files are local, so loading completes quickly even under
    // parallel test load.  After loading, pressing G twice (once to reach
    // the current last item, once more after any late arrivals) scrolls to
    // the bottom where ch10 "Polyglot Data Science" items appear.
    // The other chapters load in the background, so the list grows: G (to
    // its end) until chapter 10 is there, which is slow on CI's machines
    let deadline = std::time::Instant::now() + slow(std::time::Duration::from_secs(20));
    loop {
        r.press("G");
        if r.wait_for("Polyglot", std::time::Duration::from_millis(500)).is_some() {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "chapter 10's figures never came\n{}", r.screen());
    }

    // ESC exits book-kind mode (stays in sidebar, back to normal outline)
    r.press(ESC);
    r.expect("Getting Started", ACTION);

    // ESC exits the sidebar (focus → text); press_raw provides the 150 ms
    // gap so the following 'q' is not read as Alt-q.
    r.press(ESC);
    r.quit();
}
