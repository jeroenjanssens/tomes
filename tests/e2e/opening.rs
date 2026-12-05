//! Opening flows: first frame, ESC, error handling, library/book start-up.
//!
//! All the tests that were in `tests/startup.rs` live here, plus one new
//! test for the `:open` command issued from the reader (not the library,
//! where `:` is ignored in favour of the library's own filter input).

use std::path::Path;

use super::harness::*;

fn fixture(rel: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel).canonicalize().unwrap().display().to_string()
}

// ------------------------------------------------------------------ startup tests (from startup.rs)

/// The first frame must arrive before `FIRST_FRAME`, even when the book
/// is served by a web server that hasn't answered yet.
///
/// Timing is checked via `TOMES_TIMING` (the program's own measurement),
/// not wall-clock, to avoid flakiness under system load.
#[test]
fn first_frame_doesnt_wait_for_the_book() {
    let home = TestHome::new("first-frame");
    let srv = FixtureServer::start_slow("tests/fixtures");
    let url = format!("{}/mdbook/book/", srv.url);
    let mut r = Reader::start(&home.path, &[&url]);
    // The loading popup appears before the server answers
    r.first_frame("Loading");
    // Let the server answer, then the book should load
    srv.release();
    assert!(r.wait_for("This is a fixture with a footnote", OPEN).is_some(), "{}", r.screen());
    // Loading popup is gone once the book is in
    assert!(!r.screen().contains("Loading"), "loading popup stuck\n{}", r.screen());
    // quit_in_time checks the program's own TOMES_TIMING measurement
    r.quit_in_time();
}

/// Pressing ESC while loading cancels the load and shows the library.
#[test]
fn esc_stops_loading() {
    let home = TestHome::new("esc-load");
    let srv = FixtureServer::start_slow("tests/fixtures");
    let url = format!("{}/mdbook/book/", srv.url);
    let mut r = Reader::start(&home.path, &[&url]);
    r.first_frame("Loading");
    r.press(ESC);
    r.expect("Library", ACTION);
    // Don't release the server; the test is done
    r.quit();
}

/// A large book on disk opens at once (no "Loading" popup).
#[test]
fn a_big_book_on_disk_opens_at_once() {
    let home = TestHome::new("disk");
    let book = fixture("tests/fixtures/dsatcl");
    let mut r = Reader::start(&home.path, &[&book]);
    assert!(r.wait_for("Loading", FIRST_FRAME).is_none(), "got Loading popup for a local book\n{}", r.screen());
    r.expect("Data Science at the Command Line", OPEN);
    r.quit_in_time();
}

/// The library opens at once (no "Loading" popup).
#[test]
fn the_library_opens_at_once() {
    let home = TestHome::new("lib");
    let mut r = Reader::start(&home.path, &[]);
    assert!(r.wait_for("Loading", FIRST_FRAME).is_none(), "got Loading popup for the library\n{}", r.screen());
    r.first_frame("Library");
    r.quit_in_time();
}

/// A book that doesn't exist shows an error and exits with code 1.
#[test]
fn a_book_that_isnt_there_is_an_error() {
    let home = TestHome::new("no-book");
    let mut r = Reader::start(&home.path, &["/no/such/book"]);
    assert_eq!(r.exit_code(OPEN), Some(1), "expected exit code 1\n{}", r.screen());
    assert!(r.screen().contains("no such file or directory"), "expected 'no such file or directory'\n{}", r.screen());
}

/// A chapter that doesn't exist shows an error and exits with code 1.
#[test]
fn a_chapter_that_isnt_there_is_an_error() {
    let home = TestHome::new("no-ch");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &["-c", "99", &book]);
    assert_eq!(r.exit_code(OPEN), Some(1), "expected exit code 1\n{}", r.screen());
    assert!(r.screen().contains("no chapter \"99\""), "expected 'no chapter \"99\"'\n{}", r.screen());
}

/// When the last book has been deleted the library is shown instead.
#[test]
fn the_book_you_read_last_is_gone_shows_library() {
    let home = TestHome::new("gone");
    home.set_last_book("/tmp/this-book-does-not-exist-tomes-test");
    let mut r = Reader::start(&home.path, &[]);
    r.first_frame("Library");
    r.quit_in_time();
}

/// When started without a book argument, the last-read book is opened.
#[test]
fn without_a_book_reads_the_book_you_read_last() {
    let home = TestHome::new("last");
    let book = fixture("tests/fixtures/mdbook/book");
    home.set_last_book(&book);
    let mut r = Reader::start(&home.path, &[]);
    assert!(r.wait_for("This is a fixture with a footnote", OPEN).is_some(), "{}", r.screen());
    r.quit_in_time();
}

/// `start = "library"` in config shows the library at startup.
#[test]
fn start_library_shows_the_library() {
    let home = TestHome::new("start-lib");
    let book = fixture("tests/fixtures/mdbook/book");
    home.set_last_book(&book);
    home.append_config("start = \"library\"\n");
    let mut r = Reader::start(&home.path, &[]);
    r.first_frame("Library");
    r.quit_in_time();
}

/// `start = "library"` with a book argument still opens the requested book.
#[test]
fn start_library_still_opens_a_book_you_ask_for() {
    let home = TestHome::new("start-lib-book");
    let book = fixture("tests/fixtures/mdbook/book");
    home.set_last_book(&book);
    home.append_config("start = \"library\"\n");
    let mut r = Reader::start(&home.path, &[&book]);
    assert!(r.wait_for("This is a fixture with a footnote", OPEN).is_some(), "{}", r.screen());
    r.quit_in_time();
}

// ------------------------------------------------------------------ new: :open command

/// `:open <path>` from the reader switches to a different book.
///
/// In the library view the `:` key is ignored (the library has its own text
/// input). The `:open` command is for use from the reader.
#[test]
fn open_command_opens_book() {
    let home = TestHome::new("open-cmd");
    let book_a = fixture("tests/fixtures/mdbook/book");
    let book_b = fixture("tests/fixtures/dsatcl");

    // Start with book A open in the reader
    let mut r = Reader::start(&home.path, &[&book_a]);
    r.expect("This is a fixture with a footnote", OPEN);

    // :open <path> switches to book B while still in the reader
    r.press(&format!(":open {book_b}\r"));
    r.expect("Data Science at the Command Line", OPEN);

    r.quit();
}
