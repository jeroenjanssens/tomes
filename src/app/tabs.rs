//! Tab bar navigation: switching between Start, Library, Reading, Explore, Help.

use super::*;

/// Which tab is currently active, based on the app's state.
///
/// 0 = Start (welcome page)
/// 1 = Library
/// 2 = Reading (a real book)
/// 3 = Explore (`tomes:explore` page)
/// 4 = Help (`tomes:help` page)
///
/// Note: `Mode::Help { .. }` is the quick `?` popup; it doesn't set the tab.
pub(crate) fn active_tab(app: &App) -> usize {
    // Library overlay always wins (shown over whatever is in the book slot)
    if matches!(app.mode, Mode::Library(_)) {
        return 1;
    }
    match app.book.source.key().as_str() {
        k if k == crate::welcome::KEY => 0,
        k if k == crate::explore::KEY => 3,
        k if k == crate::helppage::KEY => 4,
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
            1 => {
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
            3 => {
                // Leaving Explore: save scroll position for when we return
                self.tab_explore_loc = Some(self.here());
            }
            4 => {
                // Leaving Help: save scroll position
                self.tab_help_loc = Some(self.here());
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
        // On a built-in page with no parked reading book: open the library
        let key = self.book.source.key();
        let is_built_in = key == crate::welcome::KEY
            || key == crate::explore::KEY
            || key == crate::helppage::KEY
            || key == crate::source::NO_BOOK;
        if is_built_in {
            self.open_library();
        }
        // Otherwise we're already in Normal mode on a real book, done.
    }

    fn goto_tab_explore(&mut self) {
        // Open the Explore page (tomes:explore), restoring the saved position.
        let then = match self.tab_explore_loc.take() {
            Some(loc) => AfterOpen::GoTo(PickAction::Location(loc)),
            None => AfterOpen::Nothing,
        };
        self.open_explore_page(then);
    }

    fn goto_tab_help(&mut self) {
        // Open the Help page (tomes:help), restoring the saved position.
        let then = match self.tab_help_loc.take() {
            Some(loc) => AfterOpen::GoTo(PickAction::Location(loc)),
            None => AfterOpen::Nothing,
        };
        self.open_help_page(then);
    }
}
