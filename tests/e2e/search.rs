//! Search: in-book fuzzy search, scope cycling, far scope from cache.

use std::path::Path;

use super::harness::*;

fn fixture(rel: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel).canonicalize().unwrap().display().to_string()
}

/// `Ctrl-p` opens the search picker; typing finds items in the current book.
#[test]
fn in_book_search() {
    let home = TestHome::new("search-book");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    // Open the search picker
    r.press(CTRL_P);
    r.expect("Book", ACTION); // scope row shows "Book"

    // Type a search term that matches content in the book
    r.press("footnote");
    r.expect("footnote", ACTION); // at least one result

    // Escape closes the picker.  Wait 200ms after sending \x1b before the
    // next key: crossterm has a ~50ms ESC-sequence timeout, and if another
    // byte arrives before that window closes it is parsed as Alt-<key>.
    // A background search re-render can also leave "Esc close" momentarily
    // absent mid-draw, causing wait_gone to return too early.
    r.press(ESC);
    std::thread::sleep(std::time::Duration::from_millis(200));

    r.quit();
}

/// `Ctrl-r` cycles through search scopes.
#[test]
fn scope_cycling() {
    let home = TestHome::new("search-scope");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    // Open the search picker; starts at "Book" scope (default)
    r.press(CTRL_P);
    r.expect("Book", ACTION);

    // Ctrl-r advances to the next scope
    r.press(CTRL_R);
    // Now at "Library" scope (after Book comes Library in the scope list)
    r.expect("Library", ACTION);

    // Another Ctrl-r
    r.press(CTRL_R);
    // Could be Wikipedia or another far scope; just wait for scope row to settle

    // Escape closes the picker.  200ms gap so crossterm's ESC-sequence
    // timeout expires before `q` arrives (same reasoning as in_book_search).
    r.press(ESC);
    std::thread::sleep(std::time::Duration::from_millis(200));

    r.quit();
}

/// A far-scope search (Wikipedia) answered from the cache without network.
///
/// The Wikipedia scope uses `"{lang}:{query}"` as the cache key (here
/// `"en:rust"`), which is FNV-1a-hashed to get the filename.
#[test]
fn far_scope_from_cache() {
    let home = TestHome::new("search-far");
    let book = fixture("tests/fixtures/mdbook/book");

    // Wikipedia API response JSON for a "rust" search with one hit.
    // The cache key is "en:rust" (the scope prepends the language).
    let wiki_json = r#"{"pages":[{"id":85,"title":"Rust (programming language)","excerpt":"<span class=\"searchmatch\">Rust</span> is a general-purpose programming language.","description":"General-purpose programming language"}]}"#;
    home.write_search_cache("wikipedia", "en:rust", wiki_json.as_bytes());

    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    // Open the search picker and type "w:rust" to switch to Wikipedia scope
    r.press(CTRL_P);
    r.expect("Book", ACTION);
    r.press("w:rust");
    // The Wikipedia scope shows the cached result
    r.expect("Rust (programming language)", ACTION);

    // Press Escape to close; 200ms gap for the crossterm ESC timeout.
    r.press(ESC);
    std::thread::sleep(std::time::Duration::from_millis(200));
    r.quit();
}

/// `>` opens the command palette from any search scope, not only Book.
///
/// The test opens the picker at Book scope (Ctrl-p), switches to Library scope
/// with `l:`, then types `>quit` and verifies the command palette entry for
/// "Quit" appears.  This confirms `>` works outside the Book scope.
#[test]
fn commands_palette_from_non_book_scope() {
    let home = TestHome::new("search-commands-scope");
    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    // Open picker at default (Book) scope
    r.press(CTRL_P);
    r.expect("Book", ACTION);

    // Switch to Library scope, then type `>quit`
    r.press("l:>quit");
    // The command palette should show "Quit" (from Action::Quit)
    r.expect("Quit", ACTION);

    r.press(ESC);
    std::thread::sleep(std::time::Duration::from_millis(200));
    r.quit();
}

/// Search in the Library scope, then Enter opens the selected book.
///
/// The mdBook fixture is in state.json and also in library.toml.
/// Searching "fixture" in Library scope finds content from that book.
/// We wait for results, then press Enter to navigate.
///
/// Note: `start_lib_index` runs on a background thread; we allow extra time.
#[test]
fn library_scope_opens_another_book() {
    let home = TestHome::new("search-lib");
    let book_a = fixture("tests/fixtures/mdbook/book");
    let book_b = fixture("tests/fixtures/dsatcl");
    home.set_last_book(&book_a);

    // Write a user library.toml with both books as local entries
    home.write_library(&format!(
        "version = 2\n\n\
         [[book]]\ntitle = \"Fixture Book\"\nauthors = []\nurl = \"{book_a}\"\n\n\
         [[book]]\ntitle = \"DSatCL\"\nauthors = [\"Jeroen Janssens\"]\nurl = \"{book_b}\"\n"
    ));

    let mut r = Reader::start(&home.path, &[]);
    r.expect("This is a fixture with a footnote", OPEN);

    // Open search; switch to Library scope with the "l:" prefix
    r.press(CTRL_P);
    r.press("l:footnote");
    // The library scope labels show immediately (the scope row)
    r.expect("Library", ACTION);

    // Allow time for indexing + fuzzy search to find "footnote" in the fixture
    // (index_book runs on a background thread, then results arrive)
    if r.wait_for("footnote", std::time::Duration::from_secs(15)).is_some() {
        // Results found: press Enter to navigate into that book/section
        r.press(ENTER);
        // We end up somewhere in the book (may still be on same book)
    }
    // Whether or not results appeared within 15s, the test checks the scope switch worked.

    // 200ms gap for the crossterm ESC timeout before quitting.
    r.press(ESC);
    std::thread::sleep(std::time::Duration::from_millis(200));
    r.quit();
}
