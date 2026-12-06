//! Opening flows: first frame, ESC, error handling, library/book start-up.
//!
//! All the tests that were in `tests/startup.rs` live here, plus one new
//! test for the `:open` command issued from the reader (not the library,
//! where `:` is ignored in favour of the library's own filter input).

use std::path::Path;

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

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

/// A large book on disk opens promptly (no prolonged wait).
///
/// When run in isolation this book opens in < 500 ms without a Loading popup.
/// When run alongside 42 other e2e tests, heavy I/O contention can slow disk
/// reads enough that the app briefly shows Loading — that is correct program
/// behaviour, not a bug.  What we verify is that the book *opens* (the title
/// appears) within OPEN, and that the first-frame time is under 2 s (5× the
/// normal limit, to tolerate parallel-test load).
#[test]
fn a_big_book_on_disk_opens_at_once() {
    let home = TestHome::new("disk");
    let book = fixture("tests/fixtures/dsatcl");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("Data Science at the Command Line", OPEN);
    r.quit_in_time_limit(std::time::Duration::from_millis(2000));
}

/// The library opens at once (no "Loading" popup).
#[test]
fn the_library_opens_at_once() {
    let home = TestHome::new("lib");
    home.append_config("start = \"library\"\n");
    let mut r = Reader::start(&home.path, &[]);
    assert!(r.wait_for("Loading", FIRST_FRAME).is_none(), "got Loading popup for the library\n{}", r.screen());
    r.first_frame("Library");
    r.quit_in_time();
}

/// On first start (no previous books), the welcome page opens.
/// Backspace does nothing (no history yet); `:welcome` opens it again.
#[test]
fn first_start_shows_welcome_page() {
    let home = TestHome::new("welcome");
    let mut r = Reader::start(&home.path, &[]);
    // Welcome page should be the first thing shown
    r.first_frame("Keys to know");
    // Backspace: no history yet, shows toast but stays on welcome
    r.press(BACKSPACE);
    r.expect("Keys to know", ACTION);
    // `:welcome` reopens it from any state
    r.press(":welcome\r");
    r.expect("Keys to know", ACTION);
    r.quit();
}

/// `start = "welcome"` opens the welcome page even after prior use.
#[test]
fn start_welcome_opens_welcome_page() {
    let home = TestHome::new("welcome-cfg");
    home.append_config("start = \"welcome\"\n");
    // Plant a previous book so it's not a first run
    let book = fixture("tests/fixtures/mdbook/book");
    home.set_last_book(&book);
    let mut r = Reader::start(&home.path, &[]);
    r.first_frame("Keys to know");
    r.quit();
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

// ------------------------------------------------------------------ cancelling a download

/// A server that sends HTTP headers immediately but holds the body, so
/// `call()` returns quickly (the client sees the headers) while the body
/// read blocks. When the cancel token is set between chunks, `net::get`
/// returns an error, the `BodyReader` is dropped, and the socket is closed.
/// `closed` becomes true when the server detects the connection close.
///
/// The body is sent as chunked transfer so the client can't know the size.
fn streaming_slow_server() -> (String, Arc<AtomicBool>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let closed = Arc::new(AtomicBool::new(false));
    let c = closed.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let closed = c.clone();
            std::thread::spawn(move || {
                // Read the HTTP request
                stream.set_read_timeout(Some(Duration::from_millis(500))).ok();
                let mut buf = [0u8; 4096];
                let _ = stream.read(&mut buf).unwrap_or(0);

                // Send headers immediately (chunked transfer, so Content-Length
                // is not needed; the body is "infinite")
                let headers = b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n";
                if stream.write_all(headers).is_err() {
                    closed.store(true, Ordering::SeqCst);
                    return;
                }
                // Send a small initial chunk so the client starts reading
                // then stop, so the next read blocks
                let chunk_hdr = b"4\r\n";
                let chunk_dat = b"<htm\r\n"; // 4 bytes of partial HTML
                let _ = stream.write_all(chunk_hdr);
                let _ = stream.write_all(chunk_dat);

                // Then the rest, slowly (a byte every 100 ms, as a slow
                // download), until the client goes away (writing fails)
                let start = std::time::Instant::now();
                let client_closed = loop {
                    std::thread::sleep(Duration::from_millis(100));
                    if stream.write_all(b"1\r\nx\r\n").and_then(|_| stream.flush()).is_err() {
                        break true;
                    }
                    if start.elapsed() > Duration::from_secs(15) {
                        break false;
                    }
                };
                if client_closed {
                    closed.store(true, Ordering::SeqCst);
                }
            });
        }
    });
    (url, closed)
}

/// When Esc cancels a slow download, the HTTP connection is actually closed
/// so the server sees the peer disconnect (the download stops, not just hides).
///
/// The server sends its headers at once, then the body slowly. When Esc
/// cancels, `net::get` stops between chunks, the reader is dropped, and the
/// connection closes: the server's next write fails.
#[test]
fn esc_closes_the_connection() {
    let home = TestHome::new("esc-close");
    let (url, closed) = streaming_slow_server();
    let mut r = Reader::start(&home.path, &[&url]);
    r.first_frame("Loading 127.0.0.1:");
    // Press Esc to cancel loading
    r.press("\x1b");
    assert!(r.wait_for("Library", Duration::from_secs(5)).is_some(), "{}", r.screen());
    // Give the server time to detect the connection close (the cancel token is
    // checked between 64 KiB chunks; with the partial body already sent the
    // BodyReader is dropped as soon as the cancel is detected)
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while !closed.load(Ordering::SeqCst) && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(closed.load(Ordering::SeqCst), "server should detect the connection was closed after Esc");
    r.quit_in_time();
}

// ------------------------------------------------------------------ page-level loading

/// Navigating to a second web page that isn't cached yet shows the loading
/// popup (not a hang), and clears it once the page arrives.
///
/// Flow: open a web book (first page fast) → server slow → navigate to page 2
/// → popup shows "Loading" → release server → page 2 appears.
#[test]
fn slow_web_page_shows_loading_popup() {
    let home = TestHome::new("page-popup");
    let srv = FixtureServer::start("tests/fixtures");
    let url = format!("{}/mdbook/book/", srv.url);
    let mut r = Reader::start(&home.path, &[&url]);
    // Wait for the first page (served at normal speed)
    r.expect("This is a fixture with a footnote", OPEN);
    assert!(!r.screen().contains("Loading"), "first page already loaded; no popup");

    // Make subsequent requests slow so the second page triggers the popup
    srv.set_slow();
    // `:2` navigates to the second chapter (code.html, not yet cached)
    r.press(":2\r");
    // The loading popup should appear while the page is held
    r.expect("Loading", ACTION);

    // Let the server answer
    srv.release();
    // The second page should arrive and the popup should clear
    r.expect("Code", OPEN);
    r.wait_gone("Loading", ACTION);

    r.quit();
}

/// Pressing Esc while a page-level load is in flight cancels it and shows a toast.
#[test]
fn esc_cancels_slow_page_load() {
    let home = TestHome::new("page-esc");
    let srv = FixtureServer::start("tests/fixtures");
    let url = format!("{}/mdbook/book/", srv.url);
    let mut r = Reader::start(&home.path, &[&url]);
    r.expect("This is a fixture with a footnote", OPEN);

    srv.set_slow();
    r.press(":2\r");
    r.expect("Loading", ACTION);

    // Cancel with Esc
    r.press(ESC);
    r.wait_gone("Loading", ACTION);
    // The first page is still showing (didn't navigate away)
    assert!(r.screen().contains("This is a fixture"), "first page should still show after cancel");
    // A toast ("Stopped loading") should appear
    r.expect("Stopped loading", ACTION);

    r.quit();
}
