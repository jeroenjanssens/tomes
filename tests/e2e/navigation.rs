//! Back and forward navigation between books and the library.

use std::path::Path;

use super::harness::*;

fn fixture(rel: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel).canonicalize().unwrap().display().to_string()
}

/// Open book A, go to the library, open book B, then verify Back/Forward.
///
/// ## Key behaviour
///
/// From the READER (Mode::Normal), Backspace triggers `Action::Back` via
/// `normal_key`.  From the LIBRARY (Mode::Library), Backspace is consumed by
/// `lib.key()` and returns `Outcome::Stay` — `back()` is never called.
/// To close the Library and return to the current book, press `q` (or Esc
/// when no filter is active).
///
/// ## History trace
///
/// 1. Reader starts with BookA (last book).  mode=Normal, book=BookA.
/// 2. `Space o` → `open_library()` calls `push_history()` → pushes BookA.
///    History: [BookA], idx=1.  mode=Library, book=BookA.
/// 3. Enter BookB from the library filter → `record(Library)`, then
///    `switch_book(BookB)` (mode was Library so push_history is skipped).
///    History: [BookA, Library], idx=2.  mode=Normal, book=BookB.
/// 4. Backspace (Back) from BookB (Normal): pushes BookB, idx→1,
///    navigates Library entry.
///    History: [BookA, Library, BookB], idx=1.  mode=Library.
/// 5. `q` in Library (no_book=false): Outcome::Close → mode=Normal.
///    book=BookB still.  idx=1 unchanged.
/// 6. Backspace (Back) from BookB (Normal, idx=1): idx→0, navigates BookA.
///    mode=Normal, book=BookA.
/// 7. Alt-Right (Forward) from BookA (Normal, idx=0): idx→1,
///    navigates Library entry.  mode=Library, book=BookA.
/// 8. `q` closes Library (no_book=false).  `q` again quits.
#[test]
fn back_and_forward() {
    let home = TestHome::new("nav");
    let book_a = fixture("tests/fixtures/mdbook/book");
    let book_b = fixture("tests/fixtures/dsatcl");
    home.set_last_book(&book_a);

    let mut r = Reader::start(&home.path, &[]);
    r.expect("This is a fixture with a footnote", OPEN);

    // Open the library (Space+o = Action::OpenBook; pushes BookA to history)
    r.press(" o");
    r.expect("Library", ACTION);

    // Open BookB from the library's path filter.
    // '/' starts filter mode; book_b starts with '/', so looks_like_location
    // is true and Enter opens it directly (Outcome::Open) without searching.
    r.press(&format!("/{book_b}\r"));
    r.expect("Data Science at the Command Line", OPEN);

    // Back (Backspace, Mode=Normal) → Library entry in history
    r.press(BACKSPACE);
    r.expect("Library", ACTION);

    // 'q' in Library with no_book=false → Outcome::Close → mode=Normal.
    // The current book (BookB) is now shown; idx=1 unchanged.
    r.press("q");

    // Back (Backspace, Mode=Normal, idx=1→0) → BookA entry
    r.press(BACKSPACE);
    r.expect("This is a fixture with a footnote", ACTION);

    // Forward (Alt-Right, Mode=Normal, idx=0→1) → Library entry
    r.press_raw(b"\x1b[1;3C");
    r.expect("Library", ACTION);

    // 'q' closes Library → mode=Normal (BookA).  'q' again quits.
    r.press("q");
    r.press("q");
    assert_eq!(r.exit_code(ACTION * 2), Some(0), "quit failed\n{}", r.screen());
}

/// Pressing back from an in-book location returns to the previous chapter.
#[test]
fn back_within_book() {
    let home = TestHome::new("nav-inbook");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    // Navigate to chapter 2 via the :N command (from reader, : is a command prefix)
    r.press(":2\r");
    r.expect("Code", ACTION);

    // Back → first chapter
    r.press(BACKSPACE);
    r.expect("This is a fixture with a footnote", ACTION);

    r.quit();
}
