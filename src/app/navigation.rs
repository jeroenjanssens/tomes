use super::*;

impl App {
    // ---------------------------------------------------------------- navigation

    pub fn here(&self) -> Location {
        self.location_of(self.cursor)
    }

    /// Where we are, as a place in the history: the book, or the library
    /// when there's no book behind it
    fn here_entry(&self) -> Option<HistoryEntry> {
        // The library (also over a book: that's where you are)
        if let Mode::Library(lib) = &self.mode {
            return Some(HistoryEntry::Library {
                section: lib.section,
                selected: lib.selected,
                query: lib.query.clone(),
            });
        }
        let key = self.book.source.key();
        (key != crate::source::NO_BOOK).then(|| HistoryEntry::Book { key, loc: self.here() })
    }

    /// Add where we are (in a book) to the history
    pub(crate) fn push_history(&mut self) {
        self.push_jump_from(self.cursor);
    }

    /// Before a jump within the book: where we are
    pub(crate) fn push_jump(&mut self) {
        self.push_history();
    }

    /// Before a jump: this line of the book
    pub(crate) fn push_jump_from(&mut self, line: usize) {
        let key = self.book.source.key();
        if key != crate::source::NO_BOOK {
            let loc = self.location_of(line);
            self.history.record(HistoryEntry::Book { key, loc });
        }
    }

    pub fn open_page(&mut self, href: &str) -> bool {
        if self.page.href == href {
            return true;
        }
        let Some(page) = self.book.page(href) else {
            self.toast(format!("Can't open {href}"));
            return false;
        };
        let chapter = self.book.label(href);
        self.index.add(&page, &chapter);
        if !page.palettes.is_empty() && self.theme_needs_palettes() {
            self.theme.set_palettes(&self.book.info.palettes);
        }
        self.page = page;
        self.layout = Layout::default();
        self.layout_dirty = true;
        self.top = 0;
        self.cursor = 0;
        self.hscroll.clear();
        self.selected_link = None;
        self.images.clear();
        self.needs_clear = true;
        self.mark_visited();
        true
    }

    pub(crate) fn mark_visited(&mut self) {
        let key = self.book.source.key();
        let title = self.book.info.title.clone();
        if key == crate::source::NO_BOOK || key == crate::welcome::KEY {
            return;
        }
        // Precompute before any borrows (river_item_origin needs self.book.source)
        let river_origin = self.book.source.river_item_origin(&self.page.href);
        let page_href = self.page.href.clone();
        let opened =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let chapters = self.book.order.len();
        let chapter_idx = self.book.order.iter().position(|h| *h == self.page.href);
        // Update this book's state
        {
            let st = self.state.books.entry(key.clone()).or_default();
            st.title = Some(title);
            st.location = Some(key);
            st.opened = opened;
            st.visited.insert(page_href.clone());
            // A feed item's full article: the item is read
            if let Some(id) = page_href.strip_prefix("full/") {
                st.visited.insert(format!("items/{id}"));
            }
            if let Some(i) = chapter_idx {
                st.chapter = i + 1;
                st.chapters = chapters;
                st.finished |= chapters > 1 && i + 1 == chapters;
            }
        }
        // Unread river: also mark the item in its original feed
        if let Some((feed_key, orig_href)) = river_origin {
            let orig_st = self.state.books.entry(feed_key).or_default();
            // Remove from unread_marked if present (opening counts as reading)
            orig_st.unread_marked.remove(&orig_href);
            orig_st.visited.insert(orig_href);
        }
    }

    pub fn goto(&mut self, href: &str, anchor: Option<&str>, jump: bool) {
        let href = if href.is_empty() { self.page.href.clone() } else { href.to_string() };
        // If the page isn't parsed and reading it may be slow (web source, not
        // cached), fetch it on a background thread and show the loading popup.
        if !self.book.parsed.contains_key(&href) && !self.book.source.is_fast(&href) {
            if jump {
                self.push_jump();
            }
            self.start_page_load(&href, anchor, false);
            return;
        }
        if jump {
            self.push_jump();
        }
        if !self.open_page(&href) {
            return;
        }
        self.ensure_layout();
        let line = match anchor {
            Some(a) => match self.layout.anchors.get(a) {
                Some(l) => Some(*l),
                None => {
                    // Maybe it's in a folded section
                    self.folded.remove(&self.page.href);
                    self.layout_dirty = true;
                    self.ensure_layout();
                    self.layout.anchors.get(a).copied()
                }
            },
            None => Some(0),
        };
        if let Some(l) = line {
            self.cursor = l;
            self.top = l.saturating_sub(self.config.scrolloff.min(2));
            if anchor.is_none() {
                self.top = 0;
            }
            self.clamp();
        }
    }

    /// Start a background task to fetch a slow (web) page.
    /// Replaces (and cancels) any previous page fetch.
    fn start_page_load(&mut self, href: &str, anchor: Option<&str>, jump: bool) {
        let href = href.to_string();
        let anchor = anchor.map(str::to_string);
        // A human-readable name for the popup: chapter title, or the href
        let label = self.book.label(&href);
        let name = if label.is_empty() || label == href {
            href.rsplit('/').next().unwrap_or(&href).trim_end_matches(".html").to_string()
        } else {
            label
        };
        let source = self.book.source.clone();
        let format = self.book.format;
        let href2 = href.clone();
        let tx = self.tx.clone();
        let handle = crate::tasks::spawn(move |cancel| {
            let page = source.page(&href2).map(std::sync::Arc::new).or_else(|| {
                source.read(&href2).map(|html| {
                    std::sync::Arc::new(crate::formats::parse_page(&href2, &String::from_utf8_lossy(&html), format))
                })
            });
            if cancel.is_cancelled() {
                return;
            }
            let result = page.ok_or_else(|| format!("can't read {href2}"));
            let _ = tx.send(Msg::PageOpened(cancel.id, result));
        });
        self.loader.start_page(name, handle, href, anchor, jump);
    }

    /// A page fetched in the background arrived: navigate to it.
    pub(crate) fn page_opened(&mut self, id: u64, result: Result<std::sync::Arc<crate::model::Page>, String>) {
        let Some((href, anchor, jump)) = self.loader.take_page_if_matches(id) else {
            return; // cancelled or superseded
        };
        match result {
            Err(e) => {
                self.toast(format!("Can't load page: {e}"));
            }
            Ok(page) => {
                // Add to the book's parsed cache (don't overwrite if already present)
                if self.book.add_palettes(&page) {
                    self.theme.set_palettes(&self.book.info.palettes);
                }
                let label = self.book.label(&page.href);
                self.index.add(&page, &label);
                self.page_words.insert(page.href.clone(), words_of(&page));
                self.book.parsed.entry(href.clone()).or_insert_with(|| page);
                // Now navigate synchronously (the page is in parsed)
                self.goto(&href, anchor.as_deref(), jump);
            }
        }
    }

    pub fn goto_location(&mut self, loc: &Location, jump: bool) {
        if jump {
            self.push_jump();
        }
        if !self.open_page(&loc.page.clone()) {
            return;
        }
        self.ensure_layout();
        let l = self.line_of(loc);
        self.cursor = l;
        self.top = l.saturating_sub(self.view_h() / 3);
        self.clamp();
    }

    /// Navigate to a history entry without recording new history.
    /// `OpenedFrom::History` travels with the request so opening a different
    /// book and restoring the position both know not to add to the history.
    pub(crate) fn navigate_to_entry(&mut self, entry: HistoryEntry) {
        match entry {
            HistoryEntry::Book { key, loc } => {
                // A place in a book: the library (if it's open) goes
                if matches!(self.mode, Mode::Library(_)) {
                    self.mode = Mode::Normal;
                    self.needs_clear = true;
                }
                if key == self.book.source.key() {
                    // Same book: jump to the location without adding history
                    self.goto_location(&loc, false);
                } else {
                    // Different book: `loc` travels as AfterOpen::GoTo so
                    // book_opened can restore the position with jump=false
                    self.open_book_from_history(&key, loc);
                }
            }
            HistoryEntry::Library { section, selected, query } => {
                self.open_library_at(section, selected, query);
            }
        }
    }

    pub(crate) fn back(&mut self) {
        // Close help or a popup first (like Esc does); the library is a
        // place in the history
        match &self.mode {
            Mode::Help { .. } | Mode::Popup(_) => {
                self.mode = Mode::Normal;
                return;
            }
            _ => {}
        }
        // At the tip: anchor where we are so forward comes back here
        if self.history.at_tip() {
            if let Some(entry) = self.here_entry() {
                self.history.anchor_tip(entry);
            }
        }
        match self.history.step_back() {
            None => self.toast("Nothing to go back to"),
            Some(entry) => self.navigate_to_entry(entry),
        }
    }

    pub(crate) fn forward(&mut self) {
        match self.history.step_forward() {
            None => self.toast("Nothing to go forward to"),
            Some(entry) => self.navigate_to_entry(entry),
        }
    }

    /// Open a book by its key (falls back to location stored in state),
    /// restoring `loc` once it's open. `OpenedFrom::History` suppresses a new
    /// history entry; `AfterOpen::GoTo` with jump=false restores the position.
    pub(crate) fn open_book_from_history(&mut self, key: &str, loc: crate::config::Location) {
        // The book you left for another tab is still in memory
        if self.parked_key().as_deref() == Some(key) && self.unpark_book() {
            self.goto_location(&loc, false);
            return;
        }
        // Start, Explore, Help: made again (they aren't places on disk)
        if let Some(source) = self.builtin_page(key) {
            self.load_book(
                OpenRequest {
                    location: key.to_string(),
                    from: OpenedFrom::History,
                    then: AfterOpen::GoTo(PickAction::Location(loc)),
                },
                move || Ok(source),
            );
            return;
        }
        let location = self.state.books.get(key).and_then(|b| b.location.clone()).unwrap_or_else(|| key.to_string());
        let location = location.trim().to_string();
        let read = self.read_state(&location);
        let l = location.clone();
        self.load_book(
            OpenRequest { location, from: OpenedFrom::History, then: AfterOpen::GoTo(PickAction::Location(loc)) },
            move || {
                let source = crate::source::open_location(&l)?;
                source.set_read_state(read);
                Ok(source)
            },
        );
    }

    /// The outline entry the cursor is in: the last one on this page that
    /// starts at or above it
    pub(crate) fn current_entry(&self) -> Option<usize> {
        let entries = self.book.entries();
        let mut best = None;
        for (i, e) in entries.iter().enumerate() {
            if e.href != self.page.href {
                continue;
            }
            let line = match &e.anchor {
                None => 0,
                Some(a) => match self.layout.anchors.get(a) {
                    Some(l) => *l,
                    None => continue,
                },
            };
            if best.is_none() || line <= self.cursor {
                best = Some(i);
            }
        }
        best
    }

    /// `>` and `<`: the next or previous outline entry, which can be on the
    /// same page
    pub(crate) fn chapter_step(&mut self, delta: isize) {
        let next = match self.current_entry() {
            Some(i) => i as isize + delta,
            None => 0,
        };
        let entries = self.book.entries();
        if next < 0 || next as usize >= entries.len() {
            self.toast(if delta > 0 { "This is the last chapter" } else { "This is the first chapter" });
            return;
        }
        let e = entries[next as usize];
        let (href, anchor) = (e.href.clone(), e.anchor.clone());
        self.goto(&href, anchor.as_deref(), true);
    }

    pub fn follow(&mut self, link: &Link) {
        match &link.target {
            // (Opening it puts where you are in the history)
            Target::External(url) if self.opens_here(url) => self.open_book(url),
            // A web page: tomes reads it when it's a book (another Quarto or
            // bookdown book, docs), the browser gets any other
            Target::External(url) if url.starts_with("http://") || url.starts_with("https://") => {
                self.open_book_or_browser(url)
            }
            Target::External(url) => self.open_in_browser(url),
            Target::File(path) => match self.book.source.local_path(path) {
                Some(p) => {
                    let _ = open::that_detached(&p);
                    self.toast(format!("Opened {path}"));
                }
                None => match self.book.source.web_url(path) {
                    Some(u) => {
                        let _ = open::that_detached(&u);
                        self.toast(format!("Opened {u}"));
                    }
                    None => self.toast(format!("Can't open {path}")),
                },
            },
            Target::Internal { page, anchor } => {
                let known = page == &self.page.href || self.book.page(page).is_some();
                if known {
                    self.goto(page, anchor.as_deref(), true);
                } else if let Some(u) = self.book.source.web_url(page) {
                    let _ = open::that_detached(&u);
                    self.toast(format!("Opened {u}"));
                }
            }
            Target::Footnote(id) => self.show_footnote(id),
        }
    }

    /// Where you are, as an address to show, copy, or open again: the
    /// page's web address with the section you're in (`#…`), or the book's
    /// own (`man:ls.1`, a path)
    pub(crate) fn address_here(&self) -> String {
        let href = self.page.href.clone();
        let mut addr = self.book.source.address(&href);
        if addr.starts_with("http") {
            // The section the cursor is in: the last heading above it with an id
            let at = self.cursor.max(self.top);
            let anchor = self.layout.headings.iter().rev().filter(|h| h.line <= at).find_map(|h| h.id.clone());
            if let Some(a) = anchor.filter(|a| !a.is_empty()) {
                addr = format!("{}#{a}", addr.split('#').next().unwrap_or(&addr));
            }
        }
        addr
    }

    /// The command line with `open ` and where you are, to change it (as
    /// `Ctrl-l` in a browser)
    pub(crate) fn edit_address(&mut self) {
        let input = format!("open {}", self.address_here());
        self.mode = Mode::Command { input };
    }

    /// tomes' own pages by their key (`tomes:welcome`, `tomes:explore`,
    /// `tomes:help`), made as they are now
    pub(crate) fn builtin_page(&self, key: &str) -> Option<std::sync::Arc<dyn crate::source::Source>> {
        Some(match key {
            crate::welcome::KEY => std::sync::Arc::new(crate::welcome::WelcomeSource::new(&self.state, &self.keymap)),
            crate::explore::KEY => {
                std::sync::Arc::new(crate::explore::ExploreSource::new(&self.state, self.explore_stories.clone()))
            }
            crate::helppage::KEY => std::sync::Arc::new(crate::helppage::HelpSource::new(&self.keymap)),
            _ => return None,
        })
    }

    /// Whether a link to `url` opens in tomes, not the browser: everything
    /// on tomes' own pages (Start, Explore, Help: they link to books, news,
    /// docs, and articles to read here), and elsewhere what tomes reads
    /// itself (Wikipedia, arXiv, a news site, `devdocs:`, `man:`, …); a plain
    /// web page from a book goes to the browser, as before
    pub(crate) fn opens_here(&self, url: &str) -> bool {
        let key = self.book.source.key();
        if [crate::welcome::KEY, crate::explore::KEY, crate::helppage::KEY].contains(&key.as_str()) {
            return true;
        }
        matches!(crate::address::Address::parse(url), Ok(a) if !matches!(a, crate::address::Address::Web(_)))
    }

    // ---------------------------------------------------------------- toasts

    pub fn toast(&mut self, s: impl Into<String>) {
        self.toast = Some((s.into(), Instant::now()));
    }
}
