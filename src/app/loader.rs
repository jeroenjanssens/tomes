//! Loading state: the in-flight book open, startup instructions, pending
//! navigation, and fatal errors — all the state that connects "a book was
//! asked for" to "the book is open and shown".
//!
//! `App` holds one `Loader`; `books.rs` drives it.

use super::{Opening, PickAction, Picker, Startup};

/// Everything related to opening a book and what to do once it is open.
/// Fields are `pub` because `App` and several of its submodules set and
/// clear them directly; methods are added when common patterns emerge.
#[derive(Default)]
pub struct Loader {
    /// The book currently opening on a background thread. Dropping it
    /// cancels the download (the task checks the cancel token).
    pub opening: Option<Opening>,
    /// What the command line asked for, acted on once the book is open.
    pub startup: Option<Startup>,
    /// Where to navigate once the opening book is ready.
    pub pending_goto: Option<PickAction>,
    /// A picker to show once the opening book is ready.
    pub pending_picker: Option<Picker>,
    /// Why the reader stopped (set when a fatal error prevents starting).
    pub fatal: Option<String>,
}

impl Loader {
    pub fn new() -> Self {
        Self::default()
    }

    /// True when a book is opening in the background.
    pub fn is_loading(&self) -> bool {
        self.opening.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_loader_is_idle() {
        let l = Loader::new();
        assert!(!l.is_loading());
        assert!(l.startup.is_none());
        assert!(l.pending_goto.is_none());
        assert!(l.pending_picker.is_none());
        assert!(l.fatal.is_none());
    }
}
