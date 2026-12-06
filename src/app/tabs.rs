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
                // Leaving Start: save the welcome-page scroll position
                self.tab_welcome_loc = Some(self.here());
            }
            1 | 3 => {
                // Leaving Library: save the Library struct
                if let Mode::Library(lib) = std::mem::replace(&mut self.mode, Mode::Normal) {
                    self.saved_library = Some(lib);
                }
            }
            2 => {
                // Leaving Reading: push history so Backspace still navigates back
                // from the Start tab, then park the whole book state.
                let key = self.book.source.key();
                if key != crate::source::NO_BOOK && key != crate::welcome::KEY {
                    self.push_history();
                    self.park_book();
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

    /// Park the current book state so it can be restored instantly later.
    fn park_book(&mut self) {
        // Replace self.book with a cheap placeholder (the "no book" source).
        // The parked book is restored by unpark_book without any I/O.
        let placeholder = Book::open(std::sync::Arc::new(crate::source::NoBook)).expect("NoBook source always opens");
        let book = std::mem::replace(&mut self.book, placeholder);
        let outline_placeholder =
            Outline::new(self.outline.is_visible(), self.outline.width, self.outline.wrap, self.outline.marks);
        let parked = Box::new(Parked {
            book,
            page: self.page.clone(),
            layout: std::mem::take(&mut self.layout),
            layout_dirty: self.layout_dirty,
            folded: self.folded.clone(),
            folded_comments: self.folded_comments.clone(),
            toggled: self.toggled.clone(),
            hscroll: self.hscroll.clone(),
            top: self.top,
            cursor: self.cursor,
            width: self.width,
            index: std::mem::take(&mut self.index),
            outline: std::mem::replace(&mut self.outline, outline_placeholder),
            search: self.search.take(),
            page_words: self.page_words.clone(),
            total_pages_loaded: self.total_pages_loaded,
            image_spots: std::mem::take(&mut self.image_spots),
            book_gen: self.book_gen,
        });
        self.parked = Some(parked);
    }

    /// Restore a parked book. Returns true if a book was unparked.
    pub(crate) fn unpark_book(&mut self) -> bool {
        let Some(parked) = self.parked.take() else { return false };
        // A page still on its way (the welcome page) mustn't land on the book
        self.loader.cancel();
        self.loader.cancel_page();
        let gen = parked.book_gen;
        self.images.reset(parked.book.source.clone(), gen);
        self.theme.set_palettes(&parked.book.info.palettes);
        self.book = parked.book;
        self.page = parked.page;
        self.layout = parked.layout;
        self.layout_dirty = parked.layout_dirty;
        self.folded = parked.folded;
        self.folded_comments = parked.folded_comments;
        self.toggled = parked.toggled;
        self.hscroll = parked.hscroll;
        self.top = parked.top;
        self.cursor = parked.cursor;
        self.width = parked.width;
        self.index = parked.index;
        self.outline = parked.outline;
        self.search = parked.search;
        self.page_words = parked.page_words;
        self.total_pages_loaded = parked.total_pages_loaded;
        self.image_spots = parked.image_spots;
        self.book_gen = gen;
        self.needs_clear = true;
        // Not the other tab's message
        self.toast = None;
        true
    }

    /// The parked book's key, if a book is parked
    pub(crate) fn parked_key(&self) -> Option<String> {
        self.parked.as_ref().map(|p| p.book.source.key())
    }

    fn goto_tab_start(&mut self) {
        // If we're already on the welcome page, just restore position
        if self.book.source.key() == crate::welcome::KEY {
            if let Some(loc) = self.tab_welcome_loc.take() {
                self.goto_location(&loc, false);
            }
            return;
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
        // If we came from the library, save it
        if let Mode::Library(lib) = std::mem::replace(&mut self.mode, Mode::Normal) {
            self.saved_library = Some(lib);
            self.needs_clear = true;
        }
        // If there's a parked book, restore it instantly — no I/O
        if self.unpark_book() {
            return;
        }
        // If we're on the welcome page and no parked book, there's no reading tab yet
        if self.book.source.key() == crate::welcome::KEY {
            // No prior book: open the library so the user can pick one
            self.open_library();
        }
        // Otherwise we're already in Normal mode on a real book (came from Help), done.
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
            // Open library at Discover.
            // `no_book` controls whether ESC/q quits the app (true) or just closes
            // the library (false). We have a parked book if self.parked is Some, so
            // `no_book` is true only when there is genuinely no book to return to.
            let key = self.book.source.key();
            let has_book = self.parked.is_some() || (key != crate::source::NO_BOOK && key != crate::welcome::KEY);
            self.push_history();
            if key != crate::source::NO_BOOK {
                self.save_state();
            }
            let mut lib = crate::libpage::Library::new(&self.state, &key, !has_book);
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
