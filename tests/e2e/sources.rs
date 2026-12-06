//! Sources-off flows: a tab gone, a command saying it's off.

use std::path::Path;

use super::harness::*;

fn fixture(rel: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel).canonicalize().unwrap().display().to_string()
}

/// When feeds (and all other Feeds-tab sources) are disabled, the Feeds
/// section is not shown in the library.
#[test]
fn feeds_off_tab_gone() {
    let home = TestHome::new("src-off-feeds");
    // Disable every source that contributes to the Feeds tab
    home.append_config(
        "start = \"library\"\n[sources]\nexclude = [\"feeds\", \"hacker-news\", \"lobsters\", \"slashdot\"]\n",
    );

    let mut r = Reader::start(&home.path, &[]);
    r.first_frame("Library");

    // Press Tab many times; "Feeds" should never appear as the SECTION HEADER
    // (it may still appear in other contexts, but not as "Feeds (N)" tab)
    for _ in 0..8 {
        r.press(TAB);
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    // After cycling through all sections, "Feeds" section should not be active
    // Check the status bar: "Feeds" section shows "Feeds (N)" in the header
    assert!(!r.screen().contains("Feeds ("), "Feeds section appeared but feeds are off\n{}", r.screen());

    r.quit();
}

/// Running `:hn` with hacker-news disabled shows the off message.
///
/// The `:` key is a command prefix only in the READER (text pane), not in
/// the library. We open a local book first so we start in reader mode.
#[test]
fn hn_off_command_shows_message() {
    let home = TestHome::new("src-off-hn");
    home.append_config("[sources]\nexclude = [\"hacker-news\"]\n");

    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    // :hn with hacker-news disabled shows "Hacker News is off ..."
    r.press(":hn\r");
    r.expect("Hacker News is off", ACTION);

    r.quit();
}
