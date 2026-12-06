//! Tab bar navigation: switching between Start, Library, Reading, Explore, Help.

use super::*;

/// Which tab is currently active, based on the app's state.
///
/// 0 = Start (welcome page)
/// 1 = Library
/// 2 = Reading (a real book)
/// 3 = Explore (library at Discover, for now)
/// 4 = Help
pub(crate) fn active_tab(app: &App) -> usize {
    if app.book.source.key() == crate::welcome::KEY && !matches!(app.mode, Mode::Library(_) | Mode::Help { .. }) {
        return 0;
    }
    match &app.mode {
        Mode::Library(_) => 1,
        Mode::Help { .. } => 4,
        _ => 2,
    }
}

impl App {
    /// Switch to a tab (0-based: 0=Start, 1=Library, 2=Reading, 3=Explore, 4=Help).
    pub(crate) fn goto_tab(&mut self, n: usize) {
        let current = active_tab(self);
        if current == n {
            return;
        }
        // Save the state of the tab we're leaving
        match current {
            0 => {
                // Leaving Start: save the welcome-page location
                self.tab_welcome_loc = Some(self.here());
            }
            1 | 3 => {
                // Leaving Library: save the Library struct
                if let Mode::Library(lib) = std::mem::replace(&mut self.mode, Mode::Normal) {
                    self.saved_library = Some(lib);
                }
            }
            2 => {
                // Leaving Reading to go to Start: save the book and position
                let key = self.book.source.key();
                if key != crate::source::NO_BOOK && key != crate::welcome::KEY {
                    self.tab_reading_key = Some(key);
                    self.tab_reading_loc = Some(self.here());
                }
            }
            _ => {}
        }
        match n {
            0 => self.goto_tab_start(),
            1 => self.goto_tab_library(),
            2 => self.goto_tab_reading(),
            3 => self.goto_tab_explore(),
            4 => self.goto_tab_help(),
            _ => {}
        }
    }

    fn goto_tab_start(&mut self) {
        // If we're already on the welcome page, just restore position
        if self.book.source.key() == crate::welcome::KEY {
            if let Some(loc) = self.tab_welcome_loc.take() {
                self.goto_location(&loc, false);
            }
            return;
        }
        // Save current reading position (may not have been saved yet)
        let key = self.book.source.key();
        if key != crate::source::NO_BOOK && key != crate::welcome::KEY && self.tab_reading_key.is_none() {
            self.tab_reading_key = Some(key);
            self.tab_reading_loc = Some(self.here());
        }
        // Build AfterOpen to restore welcome scroll
        let then = match self.tab_welcome_loc.take() {
            Some(loc) => AfterOpen::GoTo(PickAction::Location(loc)),
            None => AfterOpen::Nothing,
        };
        let source = std::sync::Arc::new(crate::welcome::WelcomeSource::new(&self.state, &self.keymap));
        let location = crate::welcome::KEY.to_string();
        self.load_book(OpenRequest { location, from: OpenedFrom::Link, then }, move || {
            Ok(source as std::sync::Arc<dyn crate::source::Source>)
        });
    }

    fn goto_tab_library(&mut self) {
        // Already in library mode: nothing to do
        if matches!(self.mode, Mode::Library(_)) {
            return;
        }
        if let Some(lib) = self.saved_library.take() {
            // Restore saved library state
            self.push_history();
            self.mode = Mode::Library(lib);
            self.needs_clear = true;
        } else {
            // Open fresh
            self.open_library();
        }
    }

    fn goto_tab_reading(&mut self) {
        // If we came from the library, save it and return to Normal
        if let Mode::Library(lib) = std::mem::replace(&mut self.mode, Mode::Normal) {
            self.saved_library = Some(lib);
            self.needs_clear = true;
        }
        // If we came from Help, return to Normal (already done by the replace)
        // If we're on the welcome page, re-open the saved book
        if self.book.source.key() == crate::welcome::KEY {
            if let Some(key) = self.tab_reading_key.take() {
                let loc = self.tab_reading_loc.take();
                let then = match loc {
                    Some(l) => AfterOpen::GoTo(PickAction::Location(l)),
                    None => AfterOpen::Nothing,
                };
                let l = key.clone();
                self.load_book(OpenRequest { location: key, from: OpenedFrom::History, then }, move || {
                    crate::source::open_location(&l)
                });
                return;
            }
            // No saved book: open the library
            self.open_library();
        }
    }

    fn goto_tab_explore(&mut self) {
        // For T.1: Explore opens the library at the Discover/Free Books section.
        // If a saved library exists, restore it at Discover.
        if let Some(mut lib) = self.saved_library.take() {
            use crate::libpage::ModelSection;
            if !matches!(lib.section, ModelSection::FreeBooks | ModelSection::EbookCatalogs | ModelSection::ApiDocs) {
                lib.section = ModelSection::FreeBooks;
                lib.set_selected(0);
            }
            self.push_history();
            self.mode = Mode::Library(lib);
            self.needs_clear = true;
        } else {
            // Open library at Discover
            let key = self.book.source.key();
            self.push_history();
            if key != crate::source::NO_BOOK {
                self.save_state();
            }
            let mut lib = crate::libpage::Library::new(&self.state, &key, key == crate::source::NO_BOOK);
            lib.section = crate::libpage::ModelSection::FreeBooks;
            lib.set_selected(0);
            self.mode = Mode::Library(Box::new(lib));
            self.needs_clear = true;
        }
    }

    fn goto_tab_help(&mut self) {
        self.mode = Mode::Help { scroll: 0 };
    }
}
