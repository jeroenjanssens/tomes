//! Sources-off flows: a tab gone, a command saying it's off.

use std::path::Path;

use super::harness::*;

fn fixture(rel: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel).canonicalize().unwrap().display().to_string()
}

/// When feeds (and all other Feeds-section sources) are disabled, the Feeds
/// section is not shown in the library sidebar.
#[test]
fn feeds_off_tab_gone() {
    let home = TestHome::new("src-off-feeds");
    // Disable every source that contributes to the Feeds section
    home.append_config(
        "start = \"library\"\n[sources]\nexclude = [\"feeds\", \"hacker-news\", \"lobsters\", \"slashdot\"]\n",
    );

    let mut r = Reader::start(&home.path, &[]);
    r.first_frame("/ filter or URL");

    // Press Tab many times; "Feeds" should never appear as a sidebar section.
    // In the two-column layout the sidebar shows section names without counts;
    // when feeds are off "Feeds" is hidden from the sidebar entirely.
    for _ in 0..8 {
        r.press(TAB);
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    // The sidebar should not contain "Feeds" when all feed sources are off.
    // We check for the sidebar entry label — if "Feeds" appears anywhere on
    // screen it means the section leaked through.
    // Note: in the new layout counts appear right-aligned on the sidebar row,
    // but Tab-navigating with no feeds means "Feeds" is never the active section.
    // The screen should not contain the sidebar row "Feeds" at all.
    assert!(!r.screen().contains("Feeds"), "Feeds section appeared but feeds are off\n{}", r.screen());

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
