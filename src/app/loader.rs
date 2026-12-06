//! Loading state: the in-flight book open and what to do once it's open.
//!
//! An `OpenRequest` is passed to `App::load_book`; it travels inside
//! `Opening` to `book_opened`, which acts on `then`. Flags like
//! `pending_goto` and `from_history` are gone — they were replaced by
//! `OpenedFrom` and `AfterOpen` values that live with the request itself.

use std::time::{Duration, Instant};

use super::{PickAction, Picker, Startup};
use crate::tasks::TaskHandle;

// ------------------------------------------------------------------ types

/// Why a book was opened — determines whether a new history entry is added.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenedFrom {
    /// Back or forward: the history already reflects where we're going.
    History,
    /// The library's Open action: library position is already in the history.
    Library,
    /// Following a link in the reader.
    Link,
    /// A `:open` command, `gK`, DevDocs switch, etc.
    Command,
    /// The command line (`tomes URL`): once the book opens, act on `Startup`.
    Startup,
}

/// What to do once the opening book is ready.
pub enum AfterOpen {
    Nothing,
    /// Navigate to a location or search result.
    GoTo(PickAction),
    /// Show a picker (e.g. the DevDocs entry list when multiple matched).
    Picker(Picker),
    /// Act on command-line instructions (chapter, tool, library, toast).
    Startup(Startup),
    /// Extract the page order and start a background download; don't switch to
    /// the book. Used by `O` in the library.
    Download,
    /// A link to a web page: if it's a book tomes reads (Quarto, bookdown,
    /// …), read it here; if it's any other page (or can't be read), open
    /// this URL in the browser instead.
    BookOrBrowser(String),
}

/// A request to open a book, passed to `App::load_book`.
pub struct OpenRequest {
    /// The location string (URL, path, `man:ls`, …)
    pub location: String,
    /// Why the book is being opened (determines history behaviour).
    pub from: OpenedFrom,
    /// What to do once the book is open.
    pub then: AfterOpen,
}

// ----------------------------------------------------------------- private

struct Opening {
    /// Dropping the handle cancels the background task.
    handle: TaskHandle,
    /// Human-readable name for the loading popup.
    name: String,
    since: Instant,
    from: OpenedFrom,
    then: AfterOpen,
}

/// An in-flight page fetch (for a slow page in the current book).
struct PageOpening {
    handle: TaskHandle,
    /// What the popup shows: the chapter title or the href.
    name: String,
    since: Instant,
    /// The page being fetched.
    pub href: String,
    /// Where on the page to scroll once it arrives.
    pub anchor: Option<String>,
    /// Whether this navigation should push the jump list.
    pub jump: bool,
}

// ------------------------------------------------------------------ Loader

/// Loading state: at most one book or page is opening at a time.
///
/// Fields are private; callers use the methods below.
#[derive(Default)]
pub struct Loader {
    opening: Option<Opening>,
    /// An in-flight page fetch for the current book.
    page: Option<PageOpening>,
    /// Why the reader stopped (set when a fatal error prevents starting).
    fatal: Option<String>,
}

impl Loader {
    pub fn new() -> Self {
        Self::default()
    }

    // -------------------------------------------------- public (crate-wide)

    /// True when a book or page is loading in the background.
    pub fn is_loading(&self) -> bool {
        self.opening.is_some() || self.page.is_some()
    }

    /// For the loading popup in `ui.rs`: `(name, elapsed)` while loading.
    /// Book loading takes precedence over page loading.
    pub fn opening_display(&self) -> Option<(&str, Duration)> {
        if let Some(o) = &self.opening {
            return Some((o.name.as_str(), o.since.elapsed()));
        }
        self.page.as_ref().map(|p| (p.name.as_str(), p.since.elapsed()))
    }

    /// Take the fatal error message (called once on exit in `cli.rs`).
    pub fn take_fatal(&mut self) -> Option<String> {
        self.fatal.take()
    }

    // ---------------------------------------------- pub(crate): app/ only

    /// Start a new opening; replaces (and cancels) any in-flight one.
    pub(crate) fn start(&mut self, name: String, handle: TaskHandle, from: OpenedFrom, then: AfterOpen) {
        self.opening = Some(Opening { handle, name, since: Instant::now(), from, then });
    }

    /// Take the in-flight opening if its id still matches — returns `None`
    /// when the opening was cancelled or superseded by a newer one.
    pub(crate) fn take_if_matches(&mut self, id: u64) -> Option<(String, OpenedFrom, AfterOpen)> {
        if self.opening.as_ref().is_some_and(|o| o.handle.id == id) {
            self.opening.take().map(|o| (o.name, o.from, o.then))
        } else {
            None
        }
    }

    /// Cancel the in-flight opening; returns `(name, then)` for cleanup.
    pub(crate) fn cancel(&mut self) -> Option<(String, AfterOpen)> {
        self.opening.take().map(|o| (o.name, o.then))
    }

    /// Start a background page fetch; replaces (and cancels) any in-flight one.
    pub(crate) fn start_page(
        &mut self,
        name: String,
        handle: TaskHandle,
        href: String,
        anchor: Option<String>,
        jump: bool,
    ) {
        self.page = Some(PageOpening { handle, name, since: Instant::now(), href, anchor, jump });
    }

    /// Take the in-flight page fetch if its task id still matches.
    /// Returns `(href, anchor, jump)`, or `None` when cancelled or superseded.
    pub(crate) fn take_page_if_matches(&mut self, id: u64) -> Option<(String, Option<String>, bool)> {
        if self.page.as_ref().is_some_and(|p| p.handle.id == id) {
            self.page.take().map(|p| (p.href, p.anchor, p.jump))
        } else {
            None
        }
    }

    /// Cancel the in-flight page fetch; returns its display name.
    pub(crate) fn cancel_page(&mut self) -> Option<String> {
        self.page.take().map(|p| p.name)
    }

    /// Set a fatal error (prevents the reader from starting).
    pub(crate) fn set_fatal(&mut self, msg: String) {
        self.fatal = Some(msg);
    }
}

// ------------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_loader_is_idle() {
        let l = Loader::new();
        assert!(!l.is_loading());
        assert!(l.fatal.is_none());
    }

    #[test]
    fn opening_display_none_when_idle() {
        assert!(Loader::new().opening_display().is_none());
    }

    #[test]
    fn start_makes_loader_busy() {
        let mut l = Loader::new();
        let handle = crate::tasks::spawn(|_| {});
        l.start("book".into(), handle, OpenedFrom::Link, AfterOpen::Nothing);
        assert!(l.is_loading());
    }

    #[test]
    fn take_if_matches_wrong_id_returns_none() {
        let mut l = Loader::new();
        let handle = crate::tasks::spawn(|_| {});
        let _id = handle.id;
        l.start("book".into(), handle, OpenedFrom::Link, AfterOpen::Nothing);
        // 999 is not the real id
        assert!(l.take_if_matches(999).is_none());
        assert!(l.is_loading(), "opening still present after a non-matching take");
    }

    #[test]
    fn take_if_matches_correct_id_takes() {
        let mut l = Loader::new();
        let handle = crate::tasks::spawn(|_| {});
        let id = handle.id;
        l.start("book".into(), handle, OpenedFrom::Link, AfterOpen::Nothing);
        let result = l.take_if_matches(id);
        assert!(result.is_some());
        assert!(!l.is_loading(), "opening taken");
    }

    #[test]
    fn cancel_returns_then_and_clears() {
        let mut l = Loader::new();
        let handle = crate::tasks::spawn(|_| {});
        l.start("book".into(), handle, OpenedFrom::Command, AfterOpen::Nothing);
        let result = l.cancel();
        assert!(result.is_some());
        assert!(!l.is_loading());
    }

    #[test]
    fn start_replaces_in_flight() {
        let mut l = Loader::new();
        let h1 = crate::tasks::spawn(|_| {});
        let h2 = crate::tasks::spawn(|_| {});
        let id2 = h2.id;
        l.start("first".into(), h1, OpenedFrom::Link, AfterOpen::Nothing);
        l.start("second".into(), h2, OpenedFrom::Command, AfterOpen::Nothing);
        // id2 matches; id of h1 no longer does
        assert!(l.take_if_matches(id2).is_some());
    }

    // ------------------------------------------------- page-loading tests

    #[test]
    fn page_start_makes_loader_busy() {
        let mut l = Loader::new();
        let handle = crate::tasks::spawn(|_| {});
        l.start_page("Chapter 2".into(), handle, "ch2.html".into(), None, true);
        assert!(l.is_loading());
    }

    #[test]
    fn page_opening_display_shown_when_no_book() {
        let mut l = Loader::new();
        let handle = crate::tasks::spawn(|_| {});
        l.start_page("Chapter 2".into(), handle, "ch2.html".into(), None, false);
        let (name, _elapsed) = l.opening_display().expect("display while page loading");
        assert_eq!(name, "Chapter 2");
    }

    #[test]
    fn book_takes_precedence_over_page_in_display() {
        let mut l = Loader::new();
        let hb = crate::tasks::spawn(|_| {});
        let hp = crate::tasks::spawn(|_| {});
        l.start("Book".into(), hb, OpenedFrom::Command, AfterOpen::Nothing);
        l.start_page("Page".into(), hp, "p.html".into(), None, false);
        let (name, _) = l.opening_display().unwrap();
        assert_eq!(name, "Book");
    }

    #[test]
    fn take_page_if_matches_correct_id() {
        let mut l = Loader::new();
        let handle = crate::tasks::spawn(|_| {});
        let id = handle.id;
        l.start_page("Ch".into(), handle, "ch.html".into(), Some("sec1".into()), true);
        let result = l.take_page_if_matches(id);
        assert!(result.is_some());
        let (href, anchor, jump) = result.unwrap();
        assert_eq!(href, "ch.html");
        assert_eq!(anchor.as_deref(), Some("sec1"));
        assert!(jump);
        assert!(!l.is_loading());
    }

    #[test]
    fn take_page_if_matches_wrong_id() {
        let mut l = Loader::new();
        let handle = crate::tasks::spawn(|_| {});
        l.start_page("Ch".into(), handle, "ch.html".into(), None, false);
        assert!(l.take_page_if_matches(9999).is_none());
        assert!(l.is_loading(), "still loading after wrong id");
    }

    #[test]
    fn cancel_page_clears_and_returns_name() {
        let mut l = Loader::new();
        let handle = crate::tasks::spawn(|_| {});
        l.start_page("Chapter 3".into(), handle, "ch3.html".into(), None, false);
        let name = l.cancel_page();
        assert_eq!(name.as_deref(), Some("Chapter 3"));
        assert!(!l.is_loading());
    }

    #[test]
    fn start_page_replaces_in_flight() {
        let mut l = Loader::new();
        let h1 = crate::tasks::spawn(|_| {});
        let h2 = crate::tasks::spawn(|_| {});
        let id2 = h2.id;
        l.start_page("first".into(), h1, "a.html".into(), None, false);
        l.start_page("second".into(), h2, "b.html".into(), None, true);
        // id2 matches; h1's id no longer does
        assert!(l.take_page_if_matches(id2).is_some());
    }
}
