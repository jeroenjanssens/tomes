//! End-to-end tests for right-to-left (RTL) text support.

use std::path::Path;

use super::harness::*;

fn fixture(rel: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel).canonicalize().unwrap().display().to_string()
}

/// Open the RTL fixture and verify that the first paragraph is right-aligned
/// (shaped Arabic text, bidi-reordered, with leading spaces before it).
#[test]
fn rtl_fixture_opens_and_shows_arabic() {
    let home = TestHome::new("rtl-fixture");
    let book = fixture("tests/fixtures/rtl");
    let mut r = Reader::start(&home.path, &[&book]);
    // The book title contains shaped Arabic for the first heading.
    // "مرحباً بالعالم" should appear as shaped presentation forms.
    r.expect("ﻢﻟﺎﻌﻟﺎﺑ", OPEN);
    let screen = r.screen();
    // Find the line that has the heading in the text area.
    // The screen may also show the heading in the outline (left column);
    // we look for the line where the heading in the text area has a space
    // right before it (right-alignment) or the first shaped Arabic char is
    // preceded by a space or the border character.
    let heading_line = screen.lines().find(|l| l.contains("ﻢﻟﺎﻌﻟﺎﺑ"));
    assert!(heading_line.is_some(), "RTL heading not found on screen\n{screen}");
    let heading_line = heading_line.unwrap();
    // Right-aligned: the character immediately before the heading should be
    // a space (the padding from right-alignment in the text area).
    let idx = heading_line.find("ﻢﻟﺎﻌﻟﺎﺑ").unwrap();
    let before = &heading_line[..idx];
    assert!(before.ends_with(' '), "RTL heading must be right-aligned (space before it): {heading_line:?}");
    r.quit();
}

/// List bullets must appear on the right side (after the Arabic text).
/// Scroll down to the list section first.
#[test]
fn rtl_list_bullets_on_right() {
    let home = TestHome::new("rtl-bullets");
    let book = fixture("tests/fixtures/rtl");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("ﻢﻟﺎﻌﻟﺎﺑ", OPEN);
    // Scroll down until the list appears (press j several times)
    for _ in 0..8 {
        r.press("j");
    }
    // Wait for the full first list item "العنصر الأول" (shaped: ﻝﻮﻷﺍ ﺮﺼﻨﻌﻟﺍ) so the
    // complete frame — including the bullet — has been flushed to the terminal.
    r.expect("ﻝﻮﻷﺍ ﺮﺼﻨﻌﻟﺍ", ACTION);
    let screen = r.screen();
    // The first list item "العنصر الأول" shaped is "ﻝﻮﻷﺍ ﺮﺼﻨﻌﻟﺍ".
    // The bullet "•" must appear AFTER (to the right of) the Arabic text.
    let list_line = screen.lines().find(|l| l.contains("ﻝﻮﻷﺍ") && l.contains('•'));
    assert!(list_line.is_some(), "RTL list item with bullet not found\n{screen}");
    let list_line = list_line.unwrap();
    let arabic_pos = list_line.find("ﻝﻮﻷﺍ").unwrap();
    let bullet_pos = list_line.rfind('•').unwrap();
    assert!(bullet_pos > arabic_pos, "bullet must be to the right of the Arabic text: {list_line:?}");
    r.quit();
}

/// Search for an Arabic word with `/` and verify it is found (hit count > 0).
#[test]
fn rtl_slash_search_finds_arabic() {
    let home = TestHome::new("rtl-search");
    let book = fixture("tests/fixtures/rtl");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("ﻢﻟﺎﻌﻟﺎﺑ", OPEN);
    // Type / to open search, type the Arabic word "رابط" (link), press Enter.
    r.press("/");
    r.press("رابط");
    r.press(ENTER);
    // The status bar shows "(N)" or "(N/M)" when N hits are found.
    // A "(0)" means no hits; we expect at least one.
    r.expect("(1", ACTION);
    r.quit();
}
