//! The unified search picker with scopes.
//!
//! `Ctrl-p` opens the search at the book scope (or the scope from
//! `search_scope` in the configuration). `Space /` opens it at the library
//! scope. `Space w` opens it at Wikipedia. The scope row at the top shows all
//! enabled scopes; `Ctrl-r` goes to the next one, `Ctrl-e` to the previous. A
//! prefix (`s:`, `p:`, `b:`, `l:`, `w:`, `a:`, `d:`, `h:`, `e:`) picks a
//! scope directly.
//!
//! Far scopes (Wikipedia, arXiv, DevDocs, HackerNews, Ebooks) fire after 300 ms
//! without typing, on a background thread, and send results as
//! `Msg::Found(scope, query, hits)`. A result for a stale query is dropped.

use crate::app::{App, Mode, Msg, PickAction, PickItem, Picker, PickerKind};

// ------------------------------------------------------------------ scope

/// Where the search looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Section,
    Page,
    Book,
    Library,
    /// Function/class/method definitions in the current book's parsed pages
    Function,
    /// Wikipedia full-text search
    Wikipedia,
    /// arXiv paper search
    Arxiv,
    /// DevDocs entry search
    Devdocs,
    /// Hacker News stories and comments via Algolia
    HackerNews,
    /// Project Gutenberg + Standard Ebooks
    Ebooks,
}

impl Scope {
    /// All scopes that are on (services enabled in `[sources]`).
    pub fn enabled_scopes() -> Vec<Scope> {
        use crate::config::{enabled, Service};
        let mut scopes = vec![Scope::Section, Scope::Page, Scope::Book, Scope::Library];
        if enabled(Service::Wikipedia) {
            scopes.push(Scope::Wikipedia);
        }
        if enabled(Service::Arxiv) {
            scopes.push(Scope::Arxiv);
        }
        if enabled(Service::Devdocs) {
            scopes.push(Scope::Devdocs);
        }
        if enabled(Service::HackerNews) {
            scopes.push(Scope::HackerNews);
        }
        if enabled(Service::Gutenberg) || enabled(Service::StandardEbooks) {
            scopes.push(Scope::Ebooks);
        }
        // Function scope: near, but specialized — cycled through last before wrapping
        scopes.push(Scope::Function);
        scopes
    }

    /// True when this scope is a far (asynchronous, network) scope.
    pub fn is_far(self) -> bool {
        matches!(self, Scope::Wikipedia | Scope::Arxiv | Scope::Devdocs | Scope::HackerNews | Scope::Ebooks)
    }

    pub fn label(self) -> &'static str {
        match self {
            Scope::Section => "Section",
            Scope::Page => "Page",
            Scope::Book => "Book",
            Scope::Library => "Library",
            Scope::Function => "Functions",
            Scope::Wikipedia => "Wikipedia",
            Scope::Arxiv => "arXiv",
            Scope::Devdocs => "DevDocs",
            Scope::HackerNews => "HN",
            Scope::Ebooks => "Ebooks",
        }
    }

    /// The one-letter prefix (`s:`, `p:`, …) that selects this scope.
    pub fn prefix(self) -> &'static str {
        match self {
            Scope::Section => "s:",
            Scope::Page => "p:",
            Scope::Book => "b:",
            Scope::Library => "l:",
            Scope::Function => "ƒ:",
            Scope::Wikipedia => "w:",
            Scope::Arxiv => "a:",
            Scope::Devdocs => "d:",
            Scope::HackerNews => "h:",
            Scope::Ebooks => "e:",
        }
    }

    /// Parse a scope from its prefix (`"s:"` → `Section`).
    pub fn from_prefix(s: &str) -> Option<Scope> {
        match s {
            "s:" => Some(Scope::Section),
            "p:" => Some(Scope::Page),
            "b:" => Some(Scope::Book),
            "l:" => Some(Scope::Library),
            "ƒ:" => Some(Scope::Function),
            "w:" => Some(Scope::Wikipedia),
            "a:" => Some(Scope::Arxiv),
            "d:" => Some(Scope::Devdocs),
            "h:" => Some(Scope::HackerNews),
            "e:" => Some(Scope::Ebooks),
            _ => None,
        }
    }

    /// Parse a scope from its full name or one-letter prefix (for config and
    /// the CLI `--in` option).
    pub fn from_name(s: &str) -> Option<Scope> {
        match s.to_lowercase().as_str() {
            "section" | "s" => Some(Scope::Section),
            "page" | "p" => Some(Scope::Page),
            "book" | "b" => Some(Scope::Book),
            "library" | "lib" | "l" => Some(Scope::Library),
            "functions" | "function" | "fn" => Some(Scope::Function),
            "wikipedia" | "wiki" | "w" => Some(Scope::Wikipedia),
            "arxiv" | "a" => Some(Scope::Arxiv),
            "devdocs" | "docs" | "d" => Some(Scope::Devdocs),
            "hackernews" | "hn" | "h" => Some(Scope::HackerNews),
            "ebooks" | "e" => Some(Scope::Ebooks),
            _ => None,
        }
    }

    /// The next scope in the row (wraps around), skipping disabled ones.
    pub fn next(self) -> Scope {
        let all = Self::enabled_scopes();
        let i = all.iter().position(|s| *s == self).unwrap_or(0);
        all[(i + 1) % all.len()]
    }

    /// The previous scope in the row (wraps around), skipping disabled ones.
    pub fn prev(self) -> Scope {
        let all = Self::enabled_scopes();
        let i = all.iter().position(|s| *s == self).unwrap_or(0);
        let len = all.len();
        all[(i + len - 1) % len]
    }
}

// ------------------------------------------------------------------ App methods

impl App {
    /// The scope `Ctrl-p` should start at: from `config.search_scope`, or the
    /// last one used if `"last"`.
    pub fn start_scope(&self) -> Scope {
        match self.config.search_scope.as_str() {
            "last" => self.last_search_scope,
            other => Scope::from_name(other).unwrap_or(Scope::Book),
        }
    }

    /// The scope to start with for `Ctrl-p` in the current book: in a Wikipedia
    /// book, Wikipedia comes after Book; in a DevDocs book, DevDocs; in a HN book, HN.
    /// Overridden by `config.search_scope != "last"`.
    pub fn book_aware_scope(&self) -> Scope {
        // Only adjust when search_scope is "last" or "book"
        if self.config.search_scope != "last" && self.config.search_scope != "book" {
            return self.start_scope();
        }
        let key = self.book.source.key();
        match crate::address::Address::parse(&key).ok() {
            Some(crate::address::Address::Wikipedia { .. }) => {
                use crate::config::{enabled, Service};
                if enabled(Service::Wikipedia) {
                    return Scope::Wikipedia;
                }
            }
            Some(crate::address::Address::Docs(_)) => {
                use crate::config::{enabled, Service};
                if enabled(Service::Devdocs) {
                    return Scope::Devdocs;
                }
            }
            Some(crate::address::Address::Feed(url)) => {
                use crate::config::{enabled, Service};
                if enabled(Service::HackerNews) && matches!(crate::news::site_of(&url), Some(crate::news::Site::Hn(_)))
                {
                    return Scope::HackerNews;
                }
            }
            _ => {}
        }
        self.start_scope()
    }

    /// Index any pages of the current book that haven't been indexed yet.
    fn ensure_book_indexed(&mut self) {
        let hrefs = self.book.order.clone();
        for h in hrefs {
            if !self.index.has(&h) {
                if let Some(p) = self.book.parsed.get(&h).cloned() {
                    let label = self.book.label(&h);
                    self.index.add(&p, &label);
                }
            }
        }
    }

    /// Open the unified search picker at `scope`. Called by `open_find` (Book)
    /// and `open_find_all` (Library), `open_find_wikipedia`, etc.
    pub fn open_search(&mut self, scope: Scope) {
        if scope == Scope::Library || scope == Scope::Book {
            self.start_lib_index();
        }
        if scope == Scope::Book {
            self.ensure_book_indexed();
        }
        self.last_search_scope = scope;
        if self.config.search_scope == "last" {
            self.state.last_scope = Some(scope.label().to_lowercase());
            self.state.mark_dirty();
        }
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Search { scope },
            title: search_title(scope, self.hn_sort),
            input: String::new(),
            items: Vec::new(),
            selected: 0,
            scroll: 0,
        });
    }

    /// Switch the active search scope and re-run the current query.
    pub fn switch_scope(&mut self, scope: Scope) {
        let query = if let Mode::Picker(p) = &self.mode {
            if let PickerKind::Search { .. } = p.kind {
                strip_scope_prefix(&p.input).to_string()
            } else {
                return;
            }
        } else {
            return;
        };
        self.last_search_scope = scope;
        if self.config.search_scope == "last" {
            self.state.last_scope = Some(scope.label().to_lowercase());
            self.state.mark_dirty();
        }
        if let Mode::Picker(p) = &mut self.mode {
            p.kind = PickerKind::Search { scope };
            p.title = search_title(scope, self.hn_sort);
            p.input = query;
            p.selected = 0;
            p.scroll = 0;
        }
        if scope == Scope::Library {
            self.start_lib_index();
        }
        if scope == Scope::Book {
            self.ensure_book_indexed();
        }
        self.update_search();
    }

    /// Toggle HN sort between best and newest; re-runs the search.
    pub fn toggle_hn_sort(&mut self) {
        self.hn_sort = self.hn_sort.toggle();
        // Update the picker title to reflect the new sort
        if let Mode::Picker(p) = &mut self.mode {
            if let PickerKind::Search { scope: Scope::HackerNews } = p.kind {
                p.title = search_title(Scope::HackerNews, self.hn_sort);
                p.items.clear();
            }
        }
        self.update_search();
    }

    /// Run the search for the current picker input and scope.
    pub fn update_search(&mut self) {
        let (scope, raw_input) = if let Mode::Picker(p) = &self.mode {
            if let PickerKind::Search { scope } = p.kind {
                (scope, p.input.clone())
            } else {
                return;
            }
        } else {
            return;
        };

        // Scope prefix in the query overrides the picker's scope
        let (effective_scope, query) = if let Some((new_scope, rest)) = detect_scope_prefix(&raw_input) {
            (new_scope, rest.to_string())
        } else {
            (scope, raw_input.clone())
        };

        // A prefix goes: it picks the scope (also the one you're in; left
        // in the input, it would make the results of the words without it
        // look like those of an older query)
        if effective_scope != scope || raw_input != query {
            self.switch_scope(effective_scope);
            return;
        }

        // `>` command palette (any scope)
        if query.starts_with('>') {
            let q = query.trim_start_matches('>').to_string();
            let items = self.palette_items(&q);
            if let Mode::Picker(p) = &mut self.mode {
                p.items = items;
                p.selected = 0;
                p.scroll = 0;
            }
            return;
        }

        // Near scopes: synchronous
        if !scope.is_far() {
            let items = match scope {
                Scope::Section => self.search_section(&query),
                Scope::Page => self.search_page(&query),
                Scope::Book => self.search_book(&query),
                Scope::Library => self.search_library(&query),
                Scope::Function => self.search_functions(&query),
                _ => Vec::new(),
            };
            if let Mode::Picker(p) = &mut self.mode {
                p.items = items;
                p.selected = 0;
                p.scroll = 0;
            }
            return;
        }

        // Far scopes: fire a background thread after 300 ms
        if query.trim().is_empty() {
            if let Mode::Picker(p) = &mut self.mode {
                p.items = Vec::new();
                p.selected = 0;
                p.scroll = 0;
            }
            return;
        }

        let tx = self.tx.clone();
        let hn_sort = self.hn_sort;

        // Determine Wikipedia language from the current book, or config
        let wiki_lang = self.wiki_search_lang();

        // Setting a new handle cancels the old search before it sends.
        self.far_search_handle = Some(crate::tasks::spawn(move |cancel| {
            // Debounce: wait 300 ms, then check if still wanted
            std::thread::sleep(std::time::Duration::from_millis(300));
            if cancel.is_cancelled() {
                return; // a newer query arrived; drop this one
            }
            let hits = match scope {
                Scope::Wikipedia => crate::scopes::wikipedia::search(&wiki_lang, &query),
                Scope::Arxiv => crate::scopes::arxiv::search(&query),
                Scope::Devdocs => crate::scopes::devdocs::search(&query),
                Scope::HackerNews => crate::scopes::hn::search(&query, hn_sort),
                Scope::Ebooks => crate::scopes::ebooks::search(&query),
                _ => return,
            };
            // Check again in case another query arrived while we fetched
            if cancel.is_cancelled() {
                return;
            }
            let _ = tx.send(Msg::Found(scope, query, hits));
        }));
    }

    /// The Wikipedia language to search in: the book's language if it's a
    /// Wikipedia book, otherwise `config.language` (defaults to "en").
    fn wiki_search_lang(&self) -> String {
        let key = self.book.source.key();
        if let Ok(crate::address::Address::Wikipedia { lang, .. }) = crate::address::Address::parse(&key) {
            if !lang.is_empty() && lang.len() <= 3 {
                return lang;
            }
        }
        // Fall back to "en" (a `language` config key could override this in the future)
        "en".to_string()
    }

    // ---------------------------------------------------------------- scope implementations

    /// Section scope: the section the cursor is in (from its heading to the
    /// next one at the same level, or end of page).
    fn search_section(&self, query: &str) -> Vec<PickItem> {
        let (start_line, end_line) = self.section_line_range();
        self.search_index_filtered(query, |e| {
            e.page == self.page.href && self.layout.units.get(&e.unit).is_some_and(|&l| l >= start_line && l < end_line)
        })
    }

    /// Page scope: the current chapter only.
    fn search_page(&self, query: &str) -> Vec<PickItem> {
        let href = self.page.href.clone();
        self.search_index_filtered(query, |e| e.page == href)
    }

    /// Book scope: every page in the book (the existing `Ctrl-p` behaviour).
    fn search_book(&self, query: &str) -> Vec<PickItem> {
        let hits = self.index.search(query, 200);
        hits.iter()
            .map(|h| {
                let e = self.index.entry(h);
                PickItem {
                    icon: e.kind.icon().to_string(),
                    text: e.text.clone(),
                    detail: e.section.clone(),
                    action: PickAction::Goto { page: e.page.clone(), unit: e.unit, query: Some(query.to_string()) },
                }
            })
            .collect()
    }

    /// Function scope: autodoc function/class/method names across all parsed pages.
    /// Finds Block::Anchor(id) immediately followed by Block::Code { lang: Some("python") }.
    fn search_functions(&self, query: &str) -> Vec<PickItem> {
        use crate::model::Block;
        let query_lc = query.to_lowercase();
        let mut items = Vec::new();
        for href in &self.book.order {
            let Some(page) = self.book.parsed.get(href) else { continue };
            let detail = self.book.label(href);
            let mut prev_anchor: Option<String> = None;
            for block in &page.blocks {
                match block {
                    Block::Anchor(id) => prev_anchor = Some(id.clone()),
                    Block::Code { lang: Some(l), lines, .. } if l == "python" => {
                        if let Some(id) = prev_anchor.take() {
                            let name = crate::layout::short_autodoc_name(&id);
                            if query.is_empty() || name.to_lowercase().contains(&query_lc) {
                                let sig = crate::model::runs_text(lines.first().unwrap_or(&vec![]));
                                items.push(PickItem {
                                    icon: "ƒ".into(),
                                    text: sig,
                                    detail: detail.clone(),
                                    action: PickAction::Entry(href.clone(), Some(id)),
                                });
                            }
                        }
                    }
                    _ => {
                        prev_anchor = None;
                    }
                }
            }
        }
        items
    }

    /// Library scope: every book in `lib_index` (the existing `Space /`
    /// behaviour).
    fn search_library(&self, query: &str) -> Vec<PickItem> {
        let hits = crate::libsearch::search(&self.lib_index, query, 200);
        hits.iter()
            .map(|h| {
                let b = &self.lib_index[h.book];
                let e = b.index.entry(&h.hit);
                PickItem {
                    icon: e.kind.icon().to_string(),
                    text: e.text.clone(),
                    detail: format!("{} › {}", crate::libsearch::short_title(&b.title), e.section),
                    action: PickAction::BookGoto {
                        location: b.location.clone(),
                        key: b.key.clone(),
                        page: e.page.clone(),
                        unit: e.unit,
                        query: query.to_string(),
                    },
                }
            })
            .collect()
    }

    // ---------------------------------------------------------------- helpers

    /// The line range [start, end) for the section the cursor is in.
    /// Returns (0, all_lines) if there are no headings.
    pub fn section_line_range(&self) -> (usize, usize) {
        let total = self.layout.lines.len();
        let Some(hi) = self.layout.heading_at(self.cursor) else {
            return (0, total);
        };
        let h = &self.layout.headings[hi];
        let start = h.line;
        let end = self.layout.headings[hi + 1..]
            .iter()
            .find(|next| next.level <= h.level)
            .map(|next| next.line)
            .unwrap_or(total);
        (start, end)
    }

    /// Search the book index with a filter on entries.
    fn search_index_filtered<F>(&self, query: &str, keep: F) -> Vec<PickItem>
    where
        F: Fn(&crate::search::Entry) -> bool,
    {
        let hits = self.index.search_with_filter(query, 200, keep);
        hits.iter()
            .map(|h| {
                let e = self.index.entry(h);
                PickItem {
                    icon: e.kind.icon().to_string(),
                    text: e.text.clone(),
                    detail: e.section.clone(),
                    action: PickAction::Goto { page: e.page.clone(), unit: e.unit, query: Some(query.to_string()) },
                }
            })
            .collect()
    }
}

// ------------------------------------------------------------------ helpers

/// The title shown in the picker border for a scope.
pub fn search_title(scope: Scope, hn_sort: crate::scopes::hn::HnSort) -> String {
    match scope {
        Scope::Section => " Search the section (#headings $code @tools !figures ^footnotes) · > commands ".into(),
        Scope::Page => " Search the page (#headings $code @tools !figures ^footnotes) · > commands ".into(),
        Scope::Book => " Search the book (#headings $code @tools !figures ^footnotes) · > commands ".into(),
        Scope::Library => " Search your books (#headings $code @tools !figures ^footnotes) · > commands ".into(),
        Scope::Wikipedia => " Wikipedia full-text search · Enter opens the article ".into(),
        Scope::Arxiv => " arXiv papers · Enter opens the paper ".into(),
        Scope::Devdocs => " DevDocs entries · Enter opens the doc ".into(),
        Scope::HackerNews => format!(" Hacker News · {} · Ctrl-s switches · Enter opens the story ", hn_sort.label()),
        Scope::Ebooks => " Project Gutenberg & Standard Ebooks · Enter opens the book ".into(),
        Scope::Function => " Functions and classes (ƒ:name) · Enter jumps to definition ".into(),
    }
}

/// Strip the scope prefix from the query, returning the rest.
pub fn strip_scope_prefix(input: &str) -> &str {
    for scope in &[
        Scope::Section,
        Scope::Page,
        Scope::Book,
        Scope::Library,
        Scope::Wikipedia,
        Scope::Arxiv,
        Scope::Devdocs,
        Scope::HackerNews,
        Scope::Ebooks,
    ] {
        if let Some(rest) = input.strip_prefix(scope.prefix()) {
            return rest;
        }
    }
    input
}

/// If the query starts with a known scope prefix (`s:`, `w:`, …), return
/// the scope and the rest of the string.
fn detect_scope_prefix(input: &str) -> Option<(Scope, &str)> {
    // All two-character prefixes are `{letter}:`. Check the first two characters
    // and delegate to `from_prefix` for the canonical mapping.
    if input.len() >= 2 {
        let candidate = &input[..2];
        if let Some(scope) = Scope::from_prefix(candidate) {
            return Some((scope, &input[2..]));
        }
    }
    None
}
