//! Back and forward navigation between books and the library.

use std::path::Path;

use super::harness::*;

fn fixture(rel: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel).canonicalize().unwrap().display().to_string()
}

/// Book A, the library, book B; then back twice (the library, book A) and
/// forward twice (the library, book B): Backspace and Alt-→ the whole way,
/// in the library too.
#[test]
fn back_and_forward() {
    let home = TestHome::new("nav");
    let book_a = fixture("tests/fixtures/mdbook/book");
    let book_b = fixture("tests/fixtures/dsatcl");
    home.set_last_book(&book_a);

    let mut r = Reader::start(&home.path, &[]);
    r.expect("This is a fixture with a footnote", OPEN);

    // The library, and book B from it (a path after / opens it)
    r.press(" o");
    // "Yours" is a section header visible only when the library mode is open
    r.expect("Yours", ACTION);
    r.press(&format!("/{book_b}\r"));
    // (its first page; the library lists it as "… (2e)")
    r.expect("Command Line, 2e", OPEN);

    // Back: the library; back again: book A
    r.press(BACKSPACE);
    r.expect("Yours", ACTION);
    r.press(BACKSPACE);
    r.expect("This is a fixture with a footnote", ACTION);
    r.wait_gone("Yours", ACTION);

    // Forward: the library; forward again: book B
    r.press_raw(b"\x1b[1;3C");
    r.expect("Yours", ACTION);
    r.press_raw(b"\x1b[1;3C");
    r.expect("Command Line, 2e", OPEN);
    r.wait_gone("Yours", ACTION);

    r.press("q");
    assert_eq!(r.exit_code(ACTION * 2), Some(0), "quit failed\n{}", r.screen());
}

/// Backspace in the library opened over a book: back to the book
#[test]
fn backspace_closes_the_library_over_a_book() {
    let home = TestHome::new("nav-lib");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);
    r.press(" o");
    r.expect("Yours", ACTION);
    r.press(BACKSPACE);
    r.wait_gone("Yours", ACTION);
    r.expect("This is a fixture with a footnote", ACTION);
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
