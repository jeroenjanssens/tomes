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

// ------------------------------------------------------------------ Loader

/// Loading state: at most one book is opening at a time.
///
/// Fields are private; callers use the methods below.
#[derive(Default)]
pub struct Loader {
    opening: Option<Opening>,
    /// Why the reader stopped (set when a fatal error prevents starting).
    fatal: Option<String>,
}

impl Loader {
    pub fn new() -> Self {
        Self::default()
    }

    // -------------------------------------------------- public (crate-wide)

    /// True when a book is opening in the background.
    pub fn is_loading(&self) -> bool {
        self.opening.is_some()
    }

    /// For the loading popup in `ui.rs`: `(name, elapsed)` while loading.
    pub fn opening_display(&self) -> Option<(&str, Duration)> {
        self.opening.as_ref().map(|o| (o.name.as_str(), o.since.elapsed()))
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
}
