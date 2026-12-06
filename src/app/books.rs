use super::*;

impl App {
    // ---------------------------------------------------------------- other books

    pub(crate) fn theme_needs_palettes(&self) -> bool {
        !self.book.info.palettes.is_empty()
    }

    /// Open another book (on a background thread; a website can be slow)
    pub fn open_book(&mut self, location: &str) {
        let location = location.trim().to_string();
        if location.is_empty() {
            self.open_library();
            return;
        }
        // The welcome page needs the keymap and state; intercept before the
        // generic open_location path.
        if location == crate::welcome::KEY {
            self.open_welcome_page();
            return;
        }
        // A feed shows what you've read (its key is its location)
        let read = self.read_state(&location);
        let l = location.clone();
        self.load_book(OpenRequest { location, from: OpenedFrom::Link, then: AfterOpen::Nothing }, move || {
            let source = crate::source::open_location(&l)?;
            source.set_read_state(read);
            Ok(source)
        });
    }

    /// A link to a web page: read it here when it's a book tomes reads,
    /// else open it in the browser (see `AfterOpen::BookOrBrowser`)
    pub fn open_book_or_browser(&mut self, url: &str) {
        let location = url.trim().to_string();
        let read = self.read_state(&location);
        let l = location.clone();
        let then = AfterOpen::BookOrBrowser(location.clone());
        self.load_book(OpenRequest { location, from: OpenedFrom::Link, then }, move || {
            let source = crate::source::open_location(&l)?;
            source.set_read_state(read);
            Ok(source)
        });
    }

    pub(crate) fn open_in_browser(&mut self, url: &str) {
        // (The tests don't open a browser; they see the message)
        if cfg!(test) {
            self.toast(format!("Opened {url}"));
            return;
        }
        match open::that_detached(url) {
            Ok(_) => self.toast(format!("Opened {url}")),
            Err(e) => self.toast(format!("Can't open {url}: {e}")),
        }
    }

    /// Open a book on a thread (finding it too: that can mean downloading
    /// it); `Msg::BookOpened` switches to it. A popup says what's loading.
    /// Dropping the returned handle (or Esc while loading) cancels the task.
    /// The request's `from` and `then` travel with the task to `book_opened`.
    pub fn load_book(
        &mut self,
        req: OpenRequest,
        source: impl FnOnce() -> anyhow::Result<Arc<dyn crate::source::Source>> + Send + 'static,
    ) {
        // A book can read the state from the file ("All unread", "Starred"):
        // what changed goes in first
        self.state.save_if_needed(true);
        let name = self.name_of(&req.location);
        let location = req.location;
        let tx = self.tx.clone();
        let handle = crate::tasks::spawn(move |cancel| {
            let result = source().and_then(Book::open).map(Box::new).map_err(|e| format!("{e:#}"));
            if cancel.is_cancelled() {
                return;
            }
            let _ = tx.send(Msg::BookOpened(cancel.id, location, result));
        });
        // Replacing opening drops the old handle, which cancels the old task.
        self.loader.start(name, handle, req.from, req.then);
    }

    /// What a book is called, before it's open: its title if it was read
    /// before or is in the list of books, otherwise from its address
    pub fn name_of(&self, location: &str) -> String {
        // A page in a book of many (an article, a man page, a tldr page):
        // its own name, not the book's ("Netherlands", not "Wikipedia")
        use crate::address::Address;
        if let Ok(
            a @ (Address::Wikipedia { .. }
            | Address::Man(Some(_))
            | Address::Tldr(Some(_))
            | Address::InfoManuals(Some(_))
            | Address::Help(_)
            | Address::Arxiv(_)),
        ) = Address::parse(location)
        {
            return a.describe();
        }
        let built_in = crate::source::built_in().filter(|b| location == b.key || location == b.url);
        let key = match &built_in {
            Some(b) => Some(b.key.to_string()),
            None => crate::source::key_of_address(location),
        };
        if let Some(t) = key.as_ref().and_then(|k| self.state.books.get(k)).and_then(|b| b.title.clone()) {
            if !t.trim().is_empty() {
                return t;
            }
        }
        let url = built_in.as_ref().map(|b| b.url).unwrap_or(location);
        if let Some(e) = crate::library::books().0.iter().find(|e| e.url == url || e.location() == location) {
            return e.title.clone();
        }
        crate::source::describe(location)
    }

    /// Stop opening a book or page (Esc while the popup is up)
    pub(crate) fn cancel_opening(&mut self) {
        if let Some((name, then)) = self.loader.cancel() {
            // Nothing to read yet: the library
            if matches!(then, AfterOpen::Startup(_)) && self.book.source.key() == crate::source::NO_BOOK {
                self.open_library();
            }
            self.toast(format!("Stopped loading {name}"));
        } else if let Some(name) = self.loader.cancel_page() {
            self.toast(format!("Stopped loading {name}"));
        }
    }

    /// Download the book from the web again (`:refresh`)
    pub(crate) fn refresh_book(&mut self) {
        let key = self.book.source.key();
        if !matches!(
            crate::address::Address::parse(&key).ok(),
            Some(crate::address::Address::Web(_) | crate::address::Address::Feed(_))
        ) {
            self.toast("This book isn't from the web, so it's always up to date");
            return;
        }
        self.save_state();
        let location = self.state.books.get(&key).and_then(|b| b.location.clone()).unwrap_or(key);
        let l = location.clone();
        self.load_book(OpenRequest { location, from: OpenedFrom::Command, then: AfterOpen::Nothing }, move || {
            crate::source::open_location_with(&l, &crate::source::OpenOptions { refresh: true })
        });
    }

    /// The book that opened on a thread
    pub(crate) fn book_opened(&mut self, id: u64, location: String, result: Result<Box<Book>, String>) {
        // Cancelled (handle dropped), or another book was asked for since
        let Some((name, from, then)) = self.loader.take_if_matches(id) else { return };
        let from_history = from == OpenedFrom::History;
        let mut book = match result {
            Ok(b) => b,
            Err(e) => {
                match then {
                    // The book you read last is gone: the library
                    AfterOpen::Startup(st) if st.last => {
                        self.open_library();
                        self.toast(format!("Can't open the book you read last: {e}"));
                    }
                    // The book on the command line: an error, as before the
                    // reader started
                    AfterOpen::Startup(_) => {
                        self.loader.set_fatal(e);
                        self.quit = true;
                    }
                    AfterOpen::Download => {
                        self.toast(format!("Can't load {name} to start download: {e}"));
                    }
                    AfterOpen::BookOrBrowser(url) => self.open_in_browser(&url),
                    _ => self.toast(format!("Can't open {name}: {e}")),
                }
                return;
            }
        };
        // A web page that isn't a book: the browser, as links to websites go
        if let AfterOpen::BookOrBrowser(url) = &then {
            if book.format.name() == "HTML" {
                self.open_in_browser(url);
                return;
            }
        }
        // Download: extract page order and start, don't switch to the book
        if let AfterOpen::Download = then {
            let key = book.source.key();
            if !self.download_handles.contains_key(&key) && !crate::downloads::is_complete(&key) {
                let pages = book.order.clone();
                let title = book.info.title.clone();
                self.start_download_with_pages(key, title.clone(), pages);
                self.toast(format!("Downloading {title}…"));
            }
            // Stay in current mode (the library, which was kept visible)
            return;
        }
        // The book you're reading: the page asked for (not relevant for startup)
        if !matches!(then, AfterOpen::Startup(_)) && book.source.key() == self.book.source.key() {
            match book.source.wanted() {
                // A page the book as it opened now has, and the one that's
                // open doesn't (a Hacker News story from search, not in
                // today's lists): the new one
                Some(w) if w != self.page.href && book.order.contains(&w) && !self.book.order.contains(&w) => {
                    self.push_history();
                    let location = location.clone();
                    self.switch_book(*book, &location, true);
                    self.goto(&w, None, false);
                }
                Some(w) if w != self.page.href => self.goto(&w, None, true),
                _ => self.toast("That's the book you're reading"),
            }
            return;
        }
        // For startup: check for a chapter or tool to jump to
        let mut start = None;
        if let AfterOpen::Startup(ref st) = then {
            if let Some(tool_name) = &st.tool {
                match book.tool(tool_name) {
                    Some((href, anchor)) => start = Some((href, Some(anchor))),
                    None => {
                        self.loader.set_fatal(format!("no tool {tool_name:?} in the book"));
                        self.quit = true;
                        return;
                    }
                }
            } else if let Some(c) = &st.chapter {
                match book.find(c) {
                    Some(href) => start = Some((href, None)),
                    None => {
                        self.loader.set_fatal(format!("no chapter {c:?} (try `{} toc`)", crate::config::app_name()));
                        self.quit = true;
                        return;
                    }
                }
            }
        }
        let first_time = self.state.books.get(&book.source.key()).is_none_or(|b| b.visited.len() <= 1);
        self.switch_book(*book, &location, from_history);
        // Act on AfterOpen (AfterOpen::Download returns early above)
        match then {
            AfterOpen::Nothing | AfterOpen::Download | AfterOpen::BookOrBrowser(_) => {}
            AfterOpen::GoTo(goto) => {
                self.ensure_layout();
                // Restoring a history position: use jump=false so the jump list
                // doesn't grow; for other gotos, record the jump normally
                match (from_history, goto) {
                    (true, PickAction::Location(loc)) => self.goto_location(&loc, false),
                    (_, goto) => self.pick(goto),
                }
            }
            AfterOpen::Picker(p) => {
                self.mode = Mode::Picker(p);
            }
            AfterOpen::Startup(st) => {
                if let Some((href, anchor)) = start {
                    self.goto(&href, anchor.as_deref(), false);
                    self.mark_visited();
                }
                if st.library {
                    self.open_library();
                }
                if let Some(t) = st.toast {
                    self.toast(t);
                } else if self.book.info.note.is_none() && first_time {
                    self.toast("Welcome! Press ? for every command, Space E for the outline, Ctrl-p to search");
                }
            }
        }
    }

    /// Switch to a book that opened; `from_history`: we went back or forward
    /// to it, so where we were isn't added to the history
    pub(crate) fn switch_book(&mut self, book: Book, location: &str, from_history: bool) {
        // Where we were goes in the history, unless we went back or forward
        // here, or came from the library (that's in it already)
        if !from_history && !matches!(self.mode, Mode::Library(_)) {
            self.push_history();
        }
        if matches!(self.mode, Mode::Library(_)) {
            self.mode = Mode::Normal;
        }
        // Remember where we were in this book
        if self.book.source.key() != crate::source::NO_BOOK {
            self.save_state();
        }
        self.book_gen += 1;
        let gen = self.book_gen;
        let key = book.source.key();
        // Track "your version" per DevDocs family
        if let Ok(crate::address::Address::Docs(slug)) = crate::address::Address::parse(&key) {
            // Find the family name from the catalog (or derive it from the slug)
            let catalog = crate::devdocs::catalog_cached();
            let family_name = catalog
                .iter()
                .find(|d| d.slug == slug)
                .map(|d| d.family().to_lowercase())
                .unwrap_or_else(|| slug.split('~').next().unwrap_or(&slug).to_lowercase());
            self.state.docs_versions.insert(family_name, slug);
        }
        // Don't record internal pages in the state
        let is_internal = key == crate::welcome::KEY || key == crate::explore::KEY || key == crate::helppage::KEY;
        if !is_internal {
            let st = self.state.books.entry(key.clone()).or_default();
            st.title = Some(book.info.title.clone());
            // A page of a collection (`tldr:tar`): the collection
            st.location = Some(if book.source.wanted().is_some() { key.clone() } else { location.to_string() });
            // Save the detected format so the library can classify the item later
            if st.format_name.is_none() {
                let name = book.format.name();
                if !name.is_empty() && name != "generic" {
                    st.format_name = Some(name.to_string());
                }
            }
            // Track the title for the tab bar's Reading tab
            self.tab_reading_title = book.info.title.clone();
            // A real book opening (e.g. via Backspace) replaces any parked book
            self.parked = None;
        }
        self.images.reset(book.source.clone(), gen);
        self.theme.set_palettes(&book.info.palettes);
        let resume = self.state.books.get(&key).and_then(|b| b.at.clone());
        let start = book.start();
        self.page = book.parsed.get(&start).cloned().unwrap_or_default();
        self.book = book;
        self.index = Index::default();
        let chapter = self.book.label(&self.page.href);
        let p = self.page.clone();
        self.index.add(&p, &chapter);
        self.layout = Layout::default();
        self.layout_dirty = true;
        self.folded.clear();
        self.toggled.clear();
        self.search = None;
        self.selected_link = None;
        self.top = 0;
        self.cursor = 0;
        self.hscroll.clear();
        self.outline.invalidate_kept();
        self.total_pages_loaded = 0;
        self.needs_clear = true;
        self.book.load_all(self.tx.clone(), move |p| Msg::Page(gen, p));
        if let Some(w) = self.book.source.wanted() {
            self.goto(&w, None, false);
        } else if let Some(loc) = resume {
            self.goto_location(&loc, false);
        }
        self.mark_visited();
        self.build_sidebar();
        self.state.mark_dirty();
        // Remember a feed found on this page so :subscribe can add it
        if let Some(feed_url) = self.book.info.site_feed.clone() {
            let feed_title = self.book.info.title.clone();
            self.pending_feed = Some((feed_url.clone(), feed_title));
            self.toast(format!("This site has a feed · :subscribe adds it · {} ", feed_url));
        } else {
            self.pending_feed = None;
            self.toast(match &self.book.info.note {
                Some(note) => note.clone(),
                None => format!("{} · Space o opens the library", self.book.info.title),
            });
        }
        // Once per family per session: when reading an older version, show a toast
        {
            let key_ref = self.book.source.key();
            if let Ok(crate::address::Address::Docs(slug)) = crate::address::Address::parse(&key_ref) {
                let catalog = crate::devdocs::catalog_cached();
                if let Some(doc) = catalog.iter().find(|d| d.slug == slug) {
                    let family = doc.family().to_string();
                    let is_newest = catalog.iter().find(|d| d.family() == family).is_some_and(|d| d.slug == slug);
                    if !is_newest && !self.docs_noted.contains(&family) {
                        if let Some(newest) = catalog.iter().find(|d| d.family() == family) {
                            let ver = doc.version_label().unwrap_or(slug.as_str()).to_string();
                            let newest_ver = newest.version_label().unwrap_or(newest.slug.as_str()).to_string();
                            self.docs_noted.insert(family);
                            self.toast(format!("{ver} · {newest_ver} is the newest (g v switches)"));
                        }
                    }
                }
            }
        }
        // A complete download that is older than cache_days: refresh it in the
        // background, page by page (the old pages remain until each new one arrives).
        let key_ref = self.book.source.key();
        if !self.download_handles.contains_key(&key_ref)
            && crate::downloads::is_complete(&key_ref)
            && crate::downloads::needs_refresh(&key_ref)
        {
            let pages = self.book.order.clone();
            let title = self.book.info.title.clone();
            let base_url = key_ref.clone();
            let handle = crate::downloads::refresh(key_ref.clone(), title, pages, base_url, self.tx.clone());
            self.download_handles.insert(key_ref, handle);
        }
    }

    // ---------------------------------------------------------------- download

    /// Start (or report on) a download of the current book.
    pub(crate) fn start_download(&mut self) {
        let key = self.book.source.key();
        let title = self.book.info.title.clone();

        // Already in flight: say how far it is
        if let Some(s) = crate::downloads::status(&key).filter(|s| !s.complete) {
            self.toast(format!("Downloading {title} · {} of {} pages", s.done, s.total));
            return;
        }
        if crate::downloads::is_complete(&key) {
            self.toast(format!("{title} is downloaded; it's kept up to date"));
            return;
        }

        // Web books: download all pages + images
        if key.starts_with("http://") || key.starts_with("https://") {
            let pages = self.book.order.clone();
            self.start_download_with_pages(key, title.clone(), pages);
            self.toast(format!("Downloading {title}…"));
            return;
        }

        // Other source kinds (share messages with the library path)
        if self.book.source.is_epub() {
            self.toast("EPUBs are already a complete local file");
            return;
        }
        self.toast_if_undownloadable(&key);
    }

    /// Open the welcome page, capturing state and keymap at this instant.
    pub fn open_welcome_page(&mut self) {
        let source = std::sync::Arc::new(crate::welcome::WelcomeSource::new(&self.state, &self.keymap));
        let location = crate::welcome::KEY.to_string();
        self.load_book(OpenRequest { location, from: OpenedFrom::Link, then: AfterOpen::Nothing }, move || {
            Ok(source as std::sync::Arc<dyn crate::source::Source>)
        });
    }

    /// Open the Explore page, capturing state and already-fetched stories.
    /// Also spawns a background task to fetch new stories (HN / Lobsters).
    pub fn open_explore_page(&mut self, then: AfterOpen) {
        let stories = self.explore_stories.clone();
        let state_ref = &self.state;
        let source = std::sync::Arc::new(crate::explore::ExploreSource::new(state_ref, stories));
        let location = crate::explore::KEY.to_string();
        self.load_book(OpenRequest { location, from: OpenedFrom::Link, then }, move || {
            Ok(source as std::sync::Arc<dyn crate::source::Source>)
        });

        // Spawn background fetch for HN/Lobsters stories (cancels previous)
        if crate::config::enabled(crate::config::Service::HackerNews)
            || crate::config::enabled(crate::config::Service::Lobsters)
        {
            let tx = self.tx.clone();
            let handle = crate::tasks::spawn(move |cancel| {
                let stories = crate::explore::fetch_stories(5);
                if cancel.is_cancelled() {
                    return;
                }
                let _ = tx.send(crate::app::Msg::ExploreStories(stories));
            });
            self.explore_task = Some(handle);
        }
    }

    /// Open the Help page, capturing the keymap at this instant.
    pub fn open_help_page(&mut self, then: AfterOpen) {
        let source = std::sync::Arc::new(crate::helppage::HelpSource::new(&self.keymap));
        let location = crate::helppage::KEY.to_string();
        self.load_book(OpenRequest { location, from: OpenedFrom::Link, then }, move || {
            Ok(source as std::sync::Arc<dyn crate::source::Source>)
        });
    }

    /// The library page: your books and the list of free books
    pub fn open_library(&mut self) {
        let key = self.book.source.key();
        self.push_history();
        // Where you are, so the page shows it
        if key != crate::source::NO_BOOK {
            self.save_state();
        }
        // `no_book` = there is genuinely nothing to return to (the placeholder
        // after parking doesn't count — the parked book is still there)
        let no_book = key == crate::source::NO_BOOK && self.parked.is_none();
        let lib = crate::libpage::Library::new(&self.state, &key, no_book);
        self.mode = Mode::Library(Box::new(lib));
        self.needs_clear = true;
        // The Docs tab shows the list of DevDocs in the cache; a newer one
        // comes in later (once a run)
        if crate::config::enabled(crate::config::Service::Devdocs)
            && !crate::devdocs::catalog_is_fresh()
            && !self.asked_docs
        {
            self.asked_docs = true;
            let tx = self.tx.clone();
            let _ = crate::tasks::spawn(move |cancel| {
                if cancel.is_cancelled() {
                    return;
                }
                if !crate::devdocs::catalog().is_empty() {
                    let _ = tx.send(Msg::DocsCatalog);
                }
            });
        }
        // Feeds tab: refresh stale feeds in the background (at most 4 at once)
        if crate::config::enabled(crate::config::Service::Feeds) && !self.asked_feeds {
            self.asked_feeds = true;
            let urls: Vec<String> = crate::library::books()
                .0
                .into_iter()
                .filter(|e| e.format == Some(crate::library::Kind::Feed))
                .filter(|e| crate::news::site_of(&e.url).is_none())
                .filter(|e| crate::feed::is_stale(&e.url))
                .map(|e| e.url)
                .collect();
            let _ = crate::app::feeds::spawn_feed_refreshes(urls, self.tx.clone());
        }
    }

    /// If `key` is a kind that can't be downloaded, show a toast and return
    /// `true`.  Returns `false` for a downloadable web book.
    fn toast_if_undownloadable(&mut self, key: &str) -> bool {
        if key.starts_with("devdocs:") {
            self.toast("API docs are already downloaded");
            return true;
        }
        if key.starts_with(crate::feed::PREFIX) || key.starts_with("feeds:") {
            self.toast("Feeds keep their items already");
            return true;
        }
        if matches!(crate::address::Address::parse(key).ok(), Some(crate::address::Address::WebEpub(_))) {
            self.toast("EPUBs are already a complete local file");
            return true;
        }
        if !key.starts_with("http://") && !key.starts_with("https://") {
            self.toast("Can't download this kind of book");
            return true;
        }
        false
    }

    /// Start the download of a web book whose pages are already known.
    fn start_download_with_pages(&mut self, key: String, title: String, pages: Vec<String>) {
        let base_url = key.clone();
        let handle = crate::downloads::start(key.clone(), title, pages, base_url, self.tx.clone());
        self.download_handles.insert(key, handle);
    }

    pub(crate) fn library_outcome(&mut self, mut lib: Box<crate::libpage::Library>, out: crate::libpage::Outcome) {
        use crate::libpage::Outcome;
        match out {
            Outcome::Stay => {
                let view = if lib.view == crate::libpage::View::Grid { "grid" } else { "list" };
                if self.state.library_view.as_deref().unwrap_or("list") != view {
                    self.state.library_view = Some(view.into());
                    self.state.mark_dirty();
                }
                self.mode = Mode::Library(lib);
            }
            Outcome::Close => self.needs_clear = true,
            // Back and forward as anywhere (the library is a place in the
            // history)
            Outcome::Back => {
                self.mode = Mode::Library(lib);
                self.back();
            }
            Outcome::Forward => {
                self.mode = Mode::Library(lib);
                self.forward();
            }
            Outcome::FindAll => {
                self.needs_clear = true;
                self.open_find_all();
            }
            Outcome::SearchCatalogs(query) => {
                let mut lib = lib;
                lib.searching = Some(query.clone());
                self.mode = Mode::Library(lib);
                let tx = self.tx.clone();
                let _ = crate::tasks::spawn(move |cancel| {
                    let found = crate::catalog::search(&query);
                    if !cancel.is_cancelled() {
                        let _ = tx.send(Msg::Catalog(query, found));
                    }
                });
            }
            Outcome::Quit => self.quit = true,
            Outcome::Open(location) => {
                if crate::source::key_of(&location).is_some_and(|k| k == self.book.source.key()) {
                    self.needs_clear = true;
                    return;
                }
                // Back from the book comes back here
                self.history.record(HistoryEntry::Library {
                    section: lib.section,
                    selected: lib.selected,
                    query: lib.query.clone(),
                });
                // The page stays until the book is open (or can't be)
                self.mode = Mode::Library(lib);
                // OpenedFrom::Library: the library position is already in the
                // history above, so switch_book won't record it again
                let read = self.read_state(&location);
                let l = location.clone();
                self.load_book(
                    OpenRequest { location, from: OpenedFrom::Library, then: AfterOpen::Nothing },
                    move || {
                        let source = crate::source::open_location(&l)?;
                        source.set_read_state(read);
                        Ok(source)
                    },
                );
            }
            Outcome::Browser(url) => {
                match open::that_detached(&url) {
                    Ok(()) => self.toast(format!("Opened {url} in the browser")),
                    Err(e) => self.toast(format!("Can't open the browser: {e}")),
                }
                self.mode = Mode::Library(lib);
            }
            Outcome::Remove { key, location, cache } => {
                if let Some(k) = &key {
                    self.state.books.remove(k);
                    self.state.mark_dirty();
                }
                let mut msg = "Removed from your books".to_string();
                if cache {
                    if let Some(dir) = crate::source::cache_dir_of(&location) {
                        let _ = std::fs::remove_dir_all(dir);
                        msg.push_str(", with its cache");
                    }
                }
                self.toast(msg);
                self.mode = Mode::Library(lib);
            }
            Outcome::MarkFeedRead(key) => {
                if let Some(msg) = crate::feed::toggle_feed_read(&mut self.state, &key) {
                    self.state.mark_dirty();
                    // Refresh the library to show updated counts
                    let book_key = self.book.source.key();
                    let feed_url = match crate::address::Address::parse(&key).ok() {
                        Some(crate::address::Address::Feed(url)) => url,
                        _ => key.clone(),
                    };
                    lib.update_feed_progress(&feed_url, &self.state, &book_key);
                    self.toast(msg);
                }
                self.mode = Mode::Library(lib);
            }
            Outcome::MarkAllFeedsRead => {
                let count = crate::feed::mark_all_feeds_read(&mut self.state);
                self.state.mark_dirty();
                // Reload the library to show updated counts
                let key = self.book.source.key();
                let mut new_lib = crate::libpage::Library::new(&self.state, &key, key == crate::source::NO_BOOK);
                new_lib.section = lib.section;
                new_lib.selected = lib.selected;
                self.mode = Mode::Library(Box::new(new_lib));
                self.toast(format!("All feeds marked read ({count} items)"));
            }
            Outcome::ToggleHideRead => {
                self.state.hide_read_feeds = !self.state.hide_read_feeds;
                self.state.mark_dirty();
                let msg = if self.state.hide_read_feeds { "Hiding read items" } else { "Showing all items" };
                self.toast(msg);
                self.mode = Mode::Library(lib);
            }
            Outcome::RefreshFeeds => {
                self.mode = Mode::Library(lib);
                self.refresh_all_feeds();
            }
            Outcome::DropFeed { url, title } => {
                let list = crate::library::user_path();
                match list.and_then(|p| crate::feed::remove_feed(&url, &p).ok().map(|_| p)) {
                    Some(path) => {
                        self.toast(format!("Removed {title} from {}", path.display()));
                        // Rebuild the library page with the feed removed
                        *lib = crate::libpage::Library::new(&self.state, self.book.source.key().as_str(), false);
                        self.mode = Mode::Library(lib);
                    }
                    None => {
                        self.toast(format!("Can't remove {title}: not in your library.toml"));
                        self.mode = Mode::Library(lib);
                    }
                }
            }
            Outcome::RemoveDocFamily { family, versions } => {
                // Show a confirm dialog with the sizes
                let total_mb: f64 = versions.iter().map(|(_, bytes)| *bytes as f64 / 1_000_000.0).sum();
                let size_str = if total_mb >= 1.0 { format!("{total_mb:.0} MB") } else { "< 1 MB".into() };
                let count = versions.len();
                let desc = if count == 1 {
                    format!("Remove 1 downloaded version of {family}? ({size_str})")
                } else {
                    format!("Remove {count} downloaded versions of {family}? ({size_str} total)")
                };
                self.mode = Mode::Library(lib);
                self.mode = Mode::Dialog(crate::app::Dialog {
                    title: desc,
                    lines: Vec::new(),
                    options: vec![
                        ("Remove all".into(), PickAction::DocRemoveFamily(family)),
                        ("Cancel".into(), PickAction::Exec(String::new())),
                    ],
                    selected: 1,
                });
            }
            Outcome::Download { key, title, location } => {
                // Already in flight?
                if let Some(s) = crate::downloads::status(&key).filter(|s| !s.complete) {
                    self.toast(format!("Downloading {title} · {} of {} pages", s.done, s.total));
                    self.mode = Mode::Library(lib);
                    return;
                }
                // Already complete?
                if crate::downloads::is_complete(&key) {
                    self.toast(format!("{title} is downloaded; it's kept up to date"));
                    self.mode = Mode::Library(lib);
                    return;
                }
                // Unsupported kinds?
                if self.toast_if_undownloadable(&key) {
                    self.mode = Mode::Library(lib);
                    return;
                }
                // Keep the library visible while loading the book
                self.mode = Mode::Library(lib);
                let l = location.clone();
                self.load_book(
                    OpenRequest { location, from: OpenedFrom::Command, then: AfterOpen::Download },
                    move || crate::source::open_location(&l),
                );
                self.toast(format!("Loading {title}…"));
            }
            Outcome::RemoveDownload { key, title } => {
                let bytes = crate::downloads::size(&key);
                let mb = bytes as f64 / 1_000_000.0;
                let size_str = if mb >= 1.0 { format!("{mb:.0} MB") } else { "< 1 MB".into() };
                let desc = format!("Remove the download of {title} ({size_str})?");
                self.mode = Mode::Library(lib);
                self.mode = Mode::Dialog(crate::app::Dialog {
                    title: desc,
                    lines: Vec::new(),
                    options: vec![
                        ("Remove".into(), PickAction::RemoveDownload(key, title)),
                        ("Cancel".into(), PickAction::Exec(String::new())),
                    ],
                    selected: 1,
                });
            }
            Outcome::GotoTab(n) => {
                // Put the library back so goto_tab can save it
                self.mode = Mode::Library(lib);
                self.goto_tab(n);
            }
        }
    }

    /// Open the library restored to a specific position (used by back/forward)
    pub(crate) fn open_library_at(&mut self, section: crate::libpage::ModelSection, selected: usize, query: String) {
        let key = self.book.source.key();
        if key != crate::source::NO_BOOK {
            self.save_state();
        }
        let no_book = key == crate::source::NO_BOOK && self.parked.is_none();
        let mut lib = crate::libpage::Library::new(&self.state, &key, no_book);
        lib.section = section;
        lib.query = query;
        lib.set_selected(selected);
        self.mode = Mode::Library(Box::new(lib));
        self.needs_clear = true;
    }
}
