use super::*;

impl App {
    // ---------------------------------------------------------------- navigation

    pub fn here(&self) -> Location {
        self.location_of(self.cursor)
    }

    /// Push where we are now onto the history (unless going back/forward or
    /// the top of the list already has the same position). Caps at 100.
    pub(crate) fn push_history(&mut self) {
        if self.going_back {
            return;
        }
        let entry = HistoryEntry::Book { key: self.book.source.key(), loc: self.here() };
        self.history.truncate(self.history_idx);
        if self.history.last() != Some(&entry) {
            self.history.push(entry);
            if self.history.len() > 100 {
                self.history.remove(0);
                // history_idx was already == len before push, so adjust
                self.history_idx = self.history_idx.saturating_sub(1);
            }
        }
        self.history_idx = self.history.len();
    }

    /// Push where we are now as a library position (called by open_library
    /// when it was opened over a book)
    pub(crate) fn push_library_history(&mut self, section: crate::libpage::Section, selected: usize, query: String) {
        if self.going_back {
            return;
        }
        let entry = HistoryEntry::Library { section, selected, query };
        self.history.truncate(self.history_idx);
        if self.history.last() != Some(&entry) {
            self.history.push(entry);
            if self.history.len() > 100 {
                self.history.remove(0);
                self.history_idx = self.history_idx.saturating_sub(1);
            }
        }
        self.history_idx = self.history.len();
    }

    /// Jump-list push: record the current position before a within-book jump
    pub(crate) fn push_jump(&mut self) {
        if self.book.source.key() != crate::source::NO_BOOK {
            self.push_history();
        }
    }

    pub(crate) fn push_jump_from(&mut self, line: usize) {
        if self.going_back || self.book.source.key() == crate::source::NO_BOOK {
            return;
        }
        let loc = self.location_of(line);
        let entry = HistoryEntry::Book { key: self.book.source.key(), loc };
        self.history.truncate(self.history_idx);
        if self.history.last() != Some(&entry) {
            self.history.push(entry);
            if self.history.len() > 100 {
                self.history.remove(0);
                self.history_idx = self.history_idx.saturating_sub(1);
            }
        }
        self.history_idx = self.history.len();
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
        if key == crate::source::NO_BOOK {
            return;
        }
        let st = self.state.books.entry(key.clone()).or_default();
        st.title = Some(title);
        st.location = Some(key);
        st.opened =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        if !st.visited.contains(&self.page.href) {
            st.visited.push(self.page.href.clone());
        }
        // A feed item's full article: the item is read
        if let Some(id) = self.page.href.strip_prefix("full/") {
            let item = format!("items/{id}");
            if !st.visited.contains(&item) {
                st.visited.push(item);
            }
        }
        let chapters = self.book.order.len();
        if let Some(i) = self.book.order.iter().position(|h| *h == self.page.href) {
            st.chapter = i + 1;
            st.chapters = chapters;
            st.finished |= chapters > 1 && i + 1 == chapters;
        }
    }

    pub fn goto(&mut self, href: &str, anchor: Option<&str>, jump: bool) {
        if jump {
            self.push_jump();
        }
        let href = if href.is_empty() { self.page.href.clone() } else { href.to_string() };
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

    /// Navigate to a history entry (without pushing new history)
    pub(crate) fn navigate_to_entry(&mut self, entry: HistoryEntry) {
        self.going_back = true;
        match entry {
            HistoryEntry::Book { key, loc } => {
                if key == self.book.source.key() {
                    // Same book: just jump to the location
                    self.goto_location(&loc, false);
                } else {
                    // Different book: open it and restore position
                    self.pending_goto = Some(PickAction::Location(loc));
                    self.open_book_by_key(&key);
                }
            }
            HistoryEntry::Library { section, selected, query } => {
                self.open_library_at(section, selected, query);
            }
        }
        self.going_back = false;
    }

    pub(crate) fn back(&mut self) {
        // Close any overlay first (like Esc does)
        match &self.mode {
            Mode::Help { .. } | Mode::Popup(_) => {
                self.mode = Mode::Normal;
                return;
            }
            Mode::Library(_) if self.book.source.key() != crate::source::NO_BOOK => {
                // Library opened over a book: close it
                self.mode = Mode::Normal;
                self.needs_clear = true;
                return;
            }
            _ => {}
        }
        // Push current position to tip of history if at the tip
        if self.history_idx == self.history.len() {
            let key = self.book.source.key();
            if key != crate::source::NO_BOOK {
                let entry = HistoryEntry::Book { key, loc: self.here() };
                if self.history.last() != Some(&entry) {
                    self.history.push(entry);
                }
            } else if let Mode::Library(lib) = &self.mode {
                let entry =
                    HistoryEntry::Library { section: lib.section, selected: lib.selected, query: lib.query.clone() };
                if self.history.last() != Some(&entry) {
                    self.history.push(entry);
                }
            }
        }
        if self.history_idx == 0 {
            self.toast("Nothing to go back to");
            return;
        }
        self.history_idx -= 1;
        let entry = self.history[self.history_idx].clone();
        self.navigate_to_entry(entry);
    }

    pub(crate) fn forward(&mut self) {
        if self.history_idx + 1 >= self.history.len() {
            self.toast("Nothing to go forward to");
            return;
        }
        self.history_idx += 1;
        let entry = self.history[self.history_idx].clone();
        self.navigate_to_entry(entry);
    }

    /// Open a book by its key (falls back to location stored in state)
    fn open_book_by_key(&mut self, key: &str) {
        let location = self.state.books.get(key).and_then(|b| b.location.clone()).unwrap_or_else(|| key.to_string());
        self.open_book(&location);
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
            Target::External(url) => match open::that_detached(url) {
                Ok(_) => self.toast(format!("Opened {url}")),
                Err(e) => self.toast(format!("Can't open {url}: {e}")),
            },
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

    // ---------------------------------------------------------------- toasts

    pub fn toast(&mut self, s: impl Into<String>) {
        self.toast = Some((s.into(), Instant::now()));
    }
}
