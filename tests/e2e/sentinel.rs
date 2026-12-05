//! A.2: sentinel tests that verify the harness catches failures.
//!
//! Each `#[should_panic]` test uses the real binary in a scenario where
//! something is wrong, then makes an assertion that MUST fail.  The test
//! passes only because `should_panic` catches the panic.
//!
//! Together these confirm that if the binary were broken in the corresponding
//! way — wrong exit code, missing output — the production tests would catch it.

use super::harness::*;

/// The harness panics when expected text never appears.
///
/// This corresponds to any test that uses `r.expect(text, timeout)`: if the
/// binary omits the expected text (e.g. because a render path was broken), the
/// test fails with "not on screen".
#[test]
#[should_panic(expected = "not on screen")]
fn harness_detects_missing_text() {
    let home = TestHome::new("sentinel-text");
    let book = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/mdbook/book")
        .canonicalize()
        .unwrap()
        .display()
        .to_string();
    let mut r = Reader::start(&home.path, &[&book]);
    // The book opens fine, but we look for text that cannot be there.
    // The harness should panic with "not on screen within …".
    r.expect("SENTINEL_TEXT_THAT_CANNOT_APPEAR", ACTION);
}

/// The harness panics when exit code is wrong.
///
/// A missing book exits with code 1; asserting 0 must fail.  This
/// corresponds to `a_book_that_isnt_there_is_an_error` and similar tests
/// that check the exit code.
#[test]
#[should_panic(expected = "exit code")]
fn harness_detects_wrong_exit_code() {
    let home = TestHome::new("sentinel-exit");
    let mut r = Reader::start(&home.path, &["/no/such/book"]);
    // should_panic catches this assertion failure
    assert_eq!(r.exit_code(OPEN), Some(0), "wrong exit code — harness caught it\n{}", r.screen());
}
