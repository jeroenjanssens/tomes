//! The unified search picker with scopes.
//!
//! `Ctrl-p` opens the search at the book scope (or the scope from
//! `search_scope` in the configuration). `Space /` opens it at the library
//! scope. The scope row at the top shows all scopes; `Ctrl-r` goes to the
//! next one, `Ctrl-e` to the previous. A prefix (`s:`, `p:`, `b:`, `l:`)
//! picks a scope directly.
//!
//! D.4 adds Wikipedia, arXiv, DevDocs, HN, and Ebooks as far scopes. To add
//! one, add a variant to `Scope`, implement `enabled` for it, and add an
//! `update_search` branch that sends async results as `Msg::Found`.

use crate::app::{App, Mode, PickAction, PickItem, Picker, PickerKind};

// ------------------------------------------------------------------ scope

/// Where the search looks.
///
/// D.4 will add: Wikipedia, Arxiv, Devdocs, HackerNews, Ebooks.
/// Design note for D.4: add each variant here, implement `enabled()` to check
/// `crate::config::enabled(Service::…)`, and add a branch in `update_search`
/// that fires a background thread and sends `Msg::Found(scope, query, hits)`.
/// The `Msg::Found` handler drops results whose query doesn't match the
/// current query. Near scopes (Section, Page, Book, Library) stay synchronous.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Section,
    Page,
    Book,
    Library,
    // D.4 will add:
    // Wikipedia,
    // Arxiv,
    // Devdocs,
    // HackerNews,
    // Ebooks,
}

impl Scope {
    /// All scopes that are on (sources check included).
    /// D.4: filter here with `crate::config::enabled(Service::Wikipedia)` etc.
    pub fn enabled_scopes() -> &'static [Scope] {
        &[Scope::Section, Scope::Page, Scope::Book, Scope::Library]
    }

    pub fn label(self) -> &'static str {
        match self {
            Scope::Section => "Section",
            Scope::Page => "Page",
            Scope::Book => "Book",
            Scope::Library => "Library",
        }
    }

    /// The one-letter prefix (`s:`, `p:`, …) that selects this scope.
    pub fn prefix(self) -> &'static str {
        match self {
            Scope::Section => "s:",
            Scope::Page => "p:",
            Scope::Book => "b:",
            Scope::Library => "l:",
        }
    }

    /// Parse a scope from its prefix (`"s:"` → `Section`).
    /// Used by `detect_scope_prefix` and reserved for D.5 (`--in` on the CLI).
    #[allow(dead_code)]
    pub fn from_prefix(s: &str) -> Option<Scope> {
        match s {
            "s:" => Some(Scope::Section),
            "p:" => Some(Scope::Page),
            "b:" => Some(Scope::Book),
            "l:" => Some(Scope::Library),
            // D.4: "w:", "a:", "d:", "h:", "e:"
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
            _ => None,
        }
    }

    /// The next scope in the row (wraps around).
    pub fn next(self) -> Scope {
        let all = Self::enabled_scopes();
        let i = all.iter().position(|s| *s == self).unwrap_or(0);
        all[(i + 1) % all.len()]
    }

    /// The previous scope in the row (wraps around).
    pub fn prev(self) -> Scope {
        let all = Self::enabled_scopes();
        let i = all.iter().position(|s| *s == self).unwrap_or(0);
        all[(i + all.len() - 1) % all.len()]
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

    /// Open the unified search picker at `scope`. Called by `open_find` (Book)
    /// and `open_find_all` (Library), and by the `Ctrl-p` action handler.
    pub fn open_search(&mut self, scope: Scope) {
        if scope == Scope::Library || scope == Scope::Book {
            // Start indexing your books in the background if not already done
            self.start_lib_index();
        }
        if scope == Scope::Book {
            // Make sure the current book is fully indexed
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
        self.last_search_scope = scope;
        if self.config.search_scope == "last" {
            self.state.last_scope = Some(scope.label().to_lowercase());
            self.state.save();
        }
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Search { scope },
            title: search_title(scope),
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
                // Strip any existing prefix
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
            self.state.save();
        }
        if let Mode::Picker(p) = &mut self.mode {
            p.kind = PickerKind::Search { scope };
            p.title = search_title(scope);
            p.input = query;
            p.selected = 0;
            p.scroll = 0;
        }
        if scope == Scope::Library {
            self.start_lib_index();
        }
        if scope == Scope::Book {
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

        // If the prefix changed the scope, switch it
        if effective_scope != scope {
            self.switch_scope(effective_scope);
            return;
        }

        // `>` command palette (only in Book scope)
        if query.starts_with('>') && scope == Scope::Book {
            let q = query.trim_start_matches('>').to_string();
            let items = self.palette_items(&q);
            if let Mode::Picker(p) = &mut self.mode {
                p.items = items;
                p.selected = 0;
                p.scroll = 0;
            }
            return;
        }

        let items = match scope {
            Scope::Section => self.search_section(&query),
            Scope::Page => self.search_page(&query),
            Scope::Book => self.search_book(&query),
            Scope::Library => self.search_library(&query),
        };

        if let Mode::Picker(p) = &mut self.mode {
            p.items = items;
            p.selected = 0;
            p.scroll = 0;
        }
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
        // Build a temporary index with only the filtered entries, or search
        // the full index and filter the results (simpler but wastes some work).
        // For Section/Page the index is small enough that filtering is fine.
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
fn search_title(scope: Scope) -> String {
    match scope {
        Scope::Section => " Search the section (#headings $code @tools !figures ^footnotes) · > commands ".into(),
        Scope::Page => " Search the page (#headings $code @tools !figures ^footnotes) · > commands ".into(),
        Scope::Book => " Search the book (#headings $code @tools !figures ^footnotes) · > commands ".into(),
        Scope::Library => " Search your books (#headings $code @tools !figures ^footnotes) ".into(),
    }
}

/// Strip the scope prefix from the query, returning the rest.
pub fn strip_scope_prefix(input: &str) -> &str {
    for scope in Scope::enabled_scopes() {
        if let Some(rest) = input.strip_prefix(scope.prefix()) {
            return rest;
        }
    }
    input
}

/// If the query starts with a scope prefix, return the scope and the rest.
fn detect_scope_prefix(input: &str) -> Option<(Scope, &str)> {
    for scope in Scope::enabled_scopes() {
        if let Some(rest) = input.strip_prefix(scope.prefix()) {
            return Some((*scope, rest));
        }
    }
    None
}
