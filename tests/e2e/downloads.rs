//! Download flows: `:download` starts a background download, progress shows
//! in the status line, and the downloaded book opens when the server is offline.

use std::path::Path;

use super::harness::*;

fn fixture(rel: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel).canonicalize().unwrap().display().to_string()
}

/// `:download` starts a background download and shows progress.
///
/// Open a web book, run `:download`, and check that the status line shows
/// a "Downloading" or "Downloaded" message.
#[test]
fn download_command_shows_progress() {
    let home = TestHome::new("dl-progress");
    let srv = FixtureServer::start("tests/fixtures");
    let url = format!("{}/mdbook/book/", srv.url);

    let mut r = Reader::start(&home.path, &[&url]);
    r.expect("This is a fixture with a footnote", OPEN);

    r.press(":download\r");
    // Either a progress toast or a "Downloaded" toast should appear
    let got = r.wait_for("Downloading", ACTION).or_else(|| r.wait_for("Downloaded", ACTION));
    assert!(got.is_some(), "no download toast appeared\n{}", r.screen());

    r.quit();
}

/// `:download` while already in progress shows the current status.
#[test]
fn download_command_while_running_shows_status() {
    let home = TestHome::new("dl-status");
    let srv = FixtureServer::start("tests/fixtures");
    let url = format!("{}/mdbook/book/", srv.url);

    let mut r = Reader::start(&home.path, &[&url]);
    r.expect("This is a fixture with a footnote", OPEN);

    // Start the download
    r.press(":download\r");
    r.expect("Downloading", ACTION);

    // Press :download again; it should report current status or say "Downloaded"
    r.press(":download\r");
    // Both "Downloading" and "Downloaded" are acceptable
    let visible = r.screen();
    assert!(
        visible.contains("Downloading") || visible.contains("Downloaded"),
        "second :download should show status\n{visible}"
    );

    r.quit();
}

/// A downloaded book is readable when the server is offline.
#[test]
fn downloaded_book_reads_offline() {
    let home = TestHome::new("dl-offline");
    let srv = FixtureServer::start("tests/fixtures");
    let url = format!("{}/mdbook/book/", srv.url);

    // Open and download the book
    let mut r = Reader::start(&home.path, &[&url]);
    r.expect("This is a fixture with a footnote", OPEN);
    r.press(":download\r");
    // Wait for the download to complete (or time out gracefully)
    r.wait_for("Downloaded", std::time::Duration::from_secs(30));
    r.quit();

    // Now go offline and re-open the same URL
    srv.go_offline();
    let mut r2 = Reader::start(&home.path, &[&url]);
    // The book should open from the download, not the web
    r2.expect("This is a fixture with a footnote", OPEN);
    assert!(!r2.screen().contains("Loading"), "should not be loading when reading from download");

    r2.quit();
}

/// `:download` on a non-web book shows an appropriate message.
#[test]
fn download_on_local_book_says_cant_download() {
    let home = TestHome::new("dl-local");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    r.press(":download\r");
    // Should show "Can't download" or similar
    r.expect("Can't download", ACTION);

    r.quit();
}

/// Library `O` key starts a download in the background and the row gets ● when done.
///
/// Open a web book first so it becomes the current book, then navigate to the
/// library. The library selects the current book in the Books section. Press O
/// and wait for the download to finish and the ● mark to appear.
#[test]
fn library_o_key_downloads_book_and_shows_offline_mark() {
    let home = TestHome::new("lib-o-dl");
    let srv = FixtureServer::start("tests/fixtures");
    let url = format!("{}/mdbook/book/", srv.url);

    // Open the web book in reader mode — this makes it the current book so the
    // library will open with it selected in the Books section.
    let mut r = Reader::start(&home.path, &[&url]);
    r.expect("This is a fixture with a footnote", OPEN);

    // Navigate to the library. Default vim keymap: <Space> o (sent as one write).
    r.press(" o");
    r.expect("/ filter or URL", ACTION);

    // The web book is the selected item in Books. Press O to start the download.
    r.press("O");

    // Wait for the download to progress or complete (up to 30 s for slow CI)
    let got = r
        .wait_for("Downloading", std::time::Duration::from_secs(30))
        .or_else(|| r.wait_for("Downloaded", std::time::Duration::from_secs(1)));
    assert!(got.is_some(), "no download progress after O\n{}", r.screen());

    // Wait for the ● offline mark to appear on the book row
    r.expect("●", std::time::Duration::from_secs(30));

    // 'q' in the library goes back to the reader; 'q' again quits.
    r.press("q");
    r.quit();
}
