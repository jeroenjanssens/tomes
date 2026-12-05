//! Which-key panel: press a prefix key, wait, the hints appear.

use std::path::Path;

use super::harness::*;

fn fixture(rel: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel).canonicalize().unwrap().display().to_string()
}

/// Press Space (the leader), wait longer than `which_key_delay` (default 300 ms),
/// and the panel should appear, listing the bindings under Space.
/// One well-known label is "show or hide the outline" (Space e).
#[test]
fn which_key_panel() {
    let home = TestHome::new("wk-panel");
    // Set a short which_key_delay to make the test fast and deterministic
    home.append_config("which_key_delay = 50\n");

    let book = fixture("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home.path, &[&book]);
    r.expect("This is a fixture with a footnote", OPEN);

    // Press Space (the leader key) — this starts the pending-key sequence
    r.press(SPACE);

    // Wait at least 50 ms (our configured delay) + a generous buffer
    std::thread::sleep(std::time::Duration::from_millis(300));

    // Now the which-key panel should be visible showing Space's bindings
    r.expect("show or hide the outline", ACTION);

    // Press Escape to cancel the pending key and dismiss the panel
    r.press(ESC);
    r.wait_gone("show or hide the outline", ACTION);

    r.quit();
}
