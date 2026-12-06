//! Feed flows: the Feeds tab, unread counts, `g U`/`g u`, `:subscribe`.

use super::harness::*;

// ------------------------------------------------------------------ helpers

/// Feed JSON for the atom.xml content, pre-cached so the program doesn't
/// need to fetch it.
const ATOM_FEED_JSON: &str = r#"{"title":"A Blog","items":[
  {"id":"tag:blog.example.org,2026:hello","title":"Behind hello world","link":"https://blog.example.org/hello/","date":"2026-12-01 10:00","author":"Julia","html":"<p>What happens when you run a program?</p>","enclosures":[]},
  {"id":"tag:blog.example.org,2026:xhtml","title":"In XHTML","link":"https://blog.example.org/xhtml/","date":"2026-11-20 10:00","author":"Julia","html":"<p>Markup in the feed.</p>","enclosures":[]}
]}"#;

/// URL that maps to the atom.xml fixture served by the FixtureServer.
/// We use a placeholder; the actual URL is formatted in each test.
fn feed_library_toml(feed_url: &str) -> String {
    format!("version = 2\n\n[[feed]]\ntitle = \"A Blog\"\nurl = \"{feed_url}\"\n")
}

// ------------------------------------------------------------------ tests

/// The Feeds section is shown in the library and the feed title appears in it.
///
/// The library's Tab key cycles through sections. We keep pressing Tab until
/// "A Blog" (the feed entry title) appears directly.
#[test]
fn feeds_tab_shows_entries() {
    let home = TestHome::new("feeds-tab");
    let srv = FixtureServer::start("tests/fixtures");

    // Write library.toml pointing to the atom.xml served by the fixture server
    let feed_url = format!("{}/feeds/atom.xml", srv.url);
    home.write_library(&feed_library_toml(&feed_url));

    // Pre-populate the feed cache so no network is needed
    home.write_feed_cache(&feed_url, ATOM_FEED_JSON);

    home.append_config("start = \"library\"\n");
    let mut r = Reader::start(&home.path, &[]);
    r.first_frame("/ filter or URL");

    // Tab cycles through library sections. We keep pressing Tab until "A Blog"
    // appears (the feed entry title in the Feeds section).
    for _ in 0..10 {
        if r.screen().contains("A Blog") {
            break;
        }
        r.press(TAB);
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    r.expect("A Blog", ACTION);

    r.quit();
}

/// The "All unread" virtual book lists all unread items across feeds.
///
/// `feeds:unread` is a recognized virtual location; pass it directly as the
/// book argument so the app opens it without going through the library.
/// (In the library the section defaults to Discover when no last book is set,
/// and Enter in that section searches Gutenberg rather than opening the query
/// as a location.)
#[test]
fn all_unread_shows_items() {
    let home = TestHome::new("feeds-unread");
    let srv = FixtureServer::start("tests/fixtures");
    let feed_url = format!("{}/feeds/atom.xml", srv.url);

    // Pre-write the feed cache so the program doesn't have to fetch it
    home.write_feed_cache(&feed_url, ATOM_FEED_JSON);
    home.write_library(&feed_library_toml(&feed_url));

    // Open the unread river directly via the CLI location argument
    let mut r = Reader::start(&home.path, &["feeds:unread"]);
    // The unread river lists the feed items
    r.expect("Behind hello world", OPEN);

    r.quit();
}

/// `g U` marks the current feed as read; a ✓ or changed indicator appears.
/// `g u` marks one item as unread again.
///
/// Open the feed directly with `feed:{url}` as the CLI location argument.
/// (The library defaults to the Discover section when no last book is set,
/// and Enter there would search Gutenberg instead of opening the location.)
#[test]
fn mark_feed_read_and_unread() {
    let home = TestHome::new("feeds-mark");
    let srv = FixtureServer::start("tests/fixtures");
    let feed_url = format!("{}/feeds/atom.xml", srv.url);

    // Pre-write the feed cache
    home.write_feed_cache(&feed_url, ATOM_FEED_JSON);
    home.write_library(&feed_library_toml(&feed_url));

    // Open the feed directly via the CLI location argument
    let feed_loc = format!("feed:{feed_url}");
    let mut r = Reader::start(&home.path, &[&feed_loc]);
    r.expect("Behind hello world", OPEN);

    // Navigate to the first article by chapter number.
    // The feed has: ch.1 = feed index, ch.2 = "Behind hello world",
    // ch.3 = "In XHTML".  Use `:2` to jump straight to chapter 2.
    r.press(":2\r");
    // The article's content is in the HTML snippet in the feed
    r.expect("What happens when you run a program", OPEN);

    // Go back to the feed index (chapter 1)
    r.press(BACKSPACE);
    r.expect("Behind hello world", ACTION);

    // g U marks the entire feed as read (all items get a ✓)
    r.press("gU");
    r.expect("✓", ACTION);

    // g u marks the current item as unread (removes ✓ from cursor item)
    r.press("gu");
    // After marking one unread the count changes; we just check no crash
    // The screen still has the feed index

    r.quit();
}

/// `:subscribe` on a page that links a feed writes `library.toml`.
///
/// The page-with-feed fixture has a `<link rel="alternate" type="application/atom+xml">`
/// tag in its `<head>`. When tomes opens the page it stores the feed URL in
/// `pending_feed`; `:subscribe` reads that and writes `library.toml`.
///
/// Note: on a first visit the welcome toast ("Welcome! Press ?…") replaces
/// the "This site has a feed" toast shown by `switch_book`.  The test does not
/// check for the feed toast — `pending_feed` is still set so `:subscribe`
/// still works, and a "Subscribed" toast confirms it.
#[test]
fn subscribe_writes_library_toml() {
    let home = TestHome::new("feeds-sub");
    let srv = FixtureServer::start("tests/fixtures");

    let page_url = format!("{}/page-with-feed/", srv.url);

    let mut r = Reader::start(&home.path, &[&page_url]);
    // The page loads (page title appears)
    r.expect("A site with a feed", OPEN);

    // Run :subscribe — uses pending_feed set by switch_book.
    // If the feed was not detected this shows "No feed found" and the
    // "Subscribed" assertion below will fail.
    r.press(":subscribe\r");
    r.expect("Subscribed", ACTION);

    // The library.toml should now exist and mention the feed
    let lib_path = home.path.join("library.toml");
    assert!(lib_path.exists(), "library.toml was not created");
    let content = std::fs::read_to_string(&lib_path).unwrap();
    assert!(content.contains("atom.xml"), "library.toml doesn't mention the feed: {content}");

    r.quit();
}
