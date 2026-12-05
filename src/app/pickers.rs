use super::*;

impl App {
    // ---------------------------------------------------------------- pickers

    pub fn open_find(&mut self) {
        // Make sure everything is indexed
        let hrefs = self.book.order.clone();
        for h in hrefs {
            if !self.index.has(&h) {
                if let Some(p) = self.book.parsed.get(&h).cloned() {
                    let label = self.book.label(&h);
                    self.index.add(&p, &label);
                }
            }
        }
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Find,
            title: " Search the book (#headings $code @tools !figures ^footnotes) · > commands ".into(),
            input: String::new(),
            items: Vec::new(),
            selected: 0,
            scroll: 0,
        });
    }

    pub fn update_find(&mut self) {
        let Mode::Picker(p) = &mut self.mode else { return };
        if p.kind != PickerKind::Find {
            return;
        }
        // `>`: the commands, not the book
        if let Some(q) = p.input.strip_prefix('>') {
            let q = q.to_string();
            let items = self.palette_items(&q);
            if let Mode::Picker(p) = &mut self.mode {
                p.items = items;
                p.selected = 0;
                p.scroll = 0;
            }
            return;
        }
        let hits = self.index.search(&p.input, 200);
        p.items = hits
            .iter()
            .map(|h| {
                let e = self.index.entry(h);
                PickItem {
                    icon: e.kind.icon().to_string(),
                    text: e.text.clone(),
                    detail: e.section.clone(),
                    action: PickAction::Goto { page: e.page.clone(), unit: e.unit, query: Some(p.input.clone()) },
                }
            })
            .collect();
        p.selected = 0;
        p.scroll = 0;
    }

    /// Index your books on a thread (once)
    pub(crate) fn start_lib_index(&mut self) {
        if self.lib_total.is_some() {
            return;
        }
        let books = crate::libsearch::books(&self.state);
        self.lib_total = Some(books.len());
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            for (location, title) in books {
                let indexed = crate::libsearch::index_book(&location, &title).map(Box::new);
                if tx.send(Msg::LibIndexed(indexed)).is_err() {
                    break;
                }
            }
        });
    }

    /// A man page, as a switch from this book (`Ctrl-o` comes back)
    pub(crate) fn open_man(&mut self, spec: &str) {
        if crate::man::find(&crate::man::parse_spec(spec).0, crate::man::parse_spec(spec).1.as_deref()).is_none() {
            self.toast(format!("No man page for {spec}"));
            return;
        }
        self.open_book(&format!("{}{spec}", crate::man::PREFIX));
    }

    /// `gm`: the man page of a word on this line (a tool's name)
    pub(crate) fn man_at_cursor(&mut self) {
        let text = self.layout.lines.get(self.cursor).map(|l| l.text()).unwrap_or_default();
        let words: Vec<String> = text
            .split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_' && c != '.')
            .map(|w| w.trim_matches('.').to_string())
            .filter(|w| w.chars().count() > 1 && w.chars().next().is_some_and(|c| c.is_alphabetic()))
            .take(6)
            .collect();
        match words.iter().find(|w| crate::man::find(w, None).is_some()) {
            Some(w) => self.open_man(&w.clone()),
            None => self.toast("No man page for a word on this line"),
        }
    }

    /// A tldr page, as a switch from this book (`Ctrl-o` comes back)
    pub(crate) fn open_tldr(&mut self, name: &str) {
        if crate::tldr::find(name).is_none() && crate::tldr::fetch(name).is_none() {
            self.toast(format!("No tldr page for {name}"));
            return;
        }
        self.open_book(&format!("{}{}", crate::tldr::PREFIX, crate::tldr::normalize(name)));
    }

    /// `gK`: a word on this line in the API docs that fit; the words before
    /// a `(` first
    pub(crate) fn doc_at_cursor(&mut self) {
        let text = self.layout.lines.get(self.cursor).map(|l| l.text()).unwrap_or_default();
        let word = regex::Regex::new(r"[A-Za-z_][\w.:]*").expect("a regex");
        let mut words: Vec<(bool, String)> = word
            .find_iter(&text)
            .map(|m| (text[m.end()..].starts_with('('), m.as_str().trim_end_matches(['.', ':']).to_string()))
            .filter(|(_, w)| w.chars().count() > 1)
            .collect();
        words.sort_by_key(|(call, _)| !call);
        let words: Vec<String> = words.into_iter().map(|(_, w)| w).collect();
        self.doc_lookup_with(&words, None, false);
    }

    /// The doc to look things up in: the one being read, the one for the
    /// language of the code at the cursor, or the one used last (of the
    /// downloaded ones)
    pub(crate) fn fitting_doc(&self) -> Option<String> {
        let key = self.book.source.key();
        if let Some(s) = key.strip_prefix(crate::devdocs::PREFIX) {
            return Some(s.to_string());
        }
        let have = crate::devdocs::downloaded();
        let base = |s: &str| s.split('~').next().unwrap_or(s).to_string();
        // The language on the code block's top line
        let lang = self
            .layout
            .lines
            .get(self.cursor)
            .and_then(|l| l.target)
            .and_then(|t| self.layout.targets.get(t))
            .and_then(|t| self.layout.lines.get(t.start))
            .and_then(|l| l.text().split_whitespace().next().map(|w| w.to_lowercase()));
        let lang = lang.map(|l| match l.as_str() {
            "py" | "python3" | "pycon" | "ipython" => "python".to_string(),
            "sh" | "shell" | "zsh" | "console" | "shell-session" => "bash".to_string(),
            "js" | "jsx" | "node" => "javascript".to_string(),
            "ts" | "tsx" => "typescript".to_string(),
            "rs" => "rust".to_string(),
            "golang" => "go".to_string(),
            "sql" | "psql" => "postgresql".to_string(),
            l => l.to_string(),
        });
        lang.and_then(|l| {
            // Prefer your version if it's downloaded
            let catalog = crate::devdocs::catalog_cached();
            let your = crate::devdocs::resolve_your_version(&l, &self.state.docs_versions, &catalog)
                .map(|d| d.slug.clone())
                .filter(|s| have.iter().any(|(h, _)| h == s));
            your.or_else(|| have.iter().find(|(s, _)| base(s) == l).map(|(s, _)| s.clone()))
        })
        .or_else(|| self.state.last_doc.clone().filter(|d| have.iter().any(|(s, _)| s == d)))
        .or_else(|| (have.len() == 1).then(|| have[0].0.clone()))
    }

    /// `g v` / `:doc version`: pick a version of the current DevDocs family
    pub(crate) fn open_doc_version_picker(&mut self) {
        let key = self.book.source.key();
        let Some(slug) = key.strip_prefix(crate::devdocs::PREFIX) else {
            self.toast("g v: pick a version of this doc (open a DevDocs doc first)");
            return;
        };
        let slug = slug.to_string();
        let catalog = crate::devdocs::catalog_cached();
        let Some(doc) = catalog.iter().find(|d| d.slug == slug) else {
            self.toast("Can't find this doc in the catalog");
            return;
        };
        let family_name = doc.family().to_string();
        let have = crate::devdocs::downloaded();
        let have_set: std::collections::HashSet<&str> = have.iter().map(|(s, _)| s.as_str()).collect();
        // All versions of this family
        let versions: Vec<&crate::devdocs::Doc> = catalog.iter().filter(|d| d.family() == family_name).collect();
        let current_page = self.page.href.clone();
        let mut items: Vec<PickItem> = versions
            .iter()
            .map(|d| {
                let is_downloaded = have_set.contains(d.slug.as_str());
                let is_current = d.slug == slug;
                let ver_label = d.version_label().unwrap_or(&d.slug).to_string();
                let icon = if is_current {
                    "▶"
                } else if is_downloaded {
                    "↺"
                } else {
                    "◇"
                };
                let detail = if is_downloaded {
                    "downloaded".to_string()
                } else if d.db_size > 0 {
                    format!("{:.0} MB", (d.db_size as f64 / 1_000_000.0).max(1.0))
                } else {
                    String::new()
                };
                let target_slug = d.slug.clone();
                let page = current_page.clone();
                PickItem {
                    icon: icon.to_string(),
                    text: ver_label,
                    detail,
                    action: PickAction::DocSwitch { slug: target_slug, page },
                }
            })
            .collect();
        // Downloaded versions first (stable sort)
        items.sort_by_key(|it| if it.icon == "◇" { 1 } else { 0 });
        // Set selected to current
        let selected = items.iter().position(|it| it.icon == "▶").unwrap_or(0);
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Chapters,
            title: format!(" {} · pick a version · Enter opens ", family_name),
            input: String::new(),
            items,
            selected,
            scroll: 0,
        });
    }

    /// Look up the first of `names` that's an entry in a doc: one match
    /// opens it, several are a picker
    pub(crate) fn doc_lookup(&mut self, names: &[String], doc: Option<String>) {
        self.doc_lookup_with(names, doc, true)
    }

    /// `starting`: also entries that only start with a name
    pub(crate) fn doc_lookup_with(&mut self, names: &[String], doc: Option<String>, starting: bool) {
        let have = crate::devdocs::downloaded();
        let Some(slug) = doc
            .and_then(|d| crate::devdocs::resolve(&d, &[]))
            .filter(|d| have.iter().any(|(s, _)| s == d))
            .or_else(|| self.fitting_doc())
        else {
            self.toast(if have.is_empty() {
                "No API docs yet: :docs (or tomes docs --all) to pick one from DevDocs".to_string()
            } else {
                "Which docs? :doc python open (or read one: :docs)".to_string()
            });
            return;
        };
        let Some(dir) = crate::config::cache_dir().map(|c| c.join("devdocs").join(&slug)) else { return };
        let doc = match crate::devdocs::DocSource::from_dir(&dir) {
            Ok(d) => d,
            Err(e) => {
                self.toast(format!("{slug}: {e}"));
                return;
            }
        };
        // Every name the same first, then names that end in one (and, typed,
        // start with one)
        let levels = if starting { 0..3 } else { 0..2 };
        let Some((name, found)) = levels
            .flat_map(|level| names.iter().map(move |n| (n, level)))
            .map(|(n, level)| (n.clone(), crate::devdocs::lookup_at(doc.entries(), n, level)))
            .find(|(_, f)| !f.is_empty())
        else {
            self.toast(format!("Nothing for {} in {slug}", names.first().map(|n| n.as_str()).unwrap_or("that")));
            return;
        };
        self.state.last_doc = Some(slug.clone());
        let entries: Vec<crate::devdocs::Entry> = found.into_iter().cloned().collect();
        let here = self.book.source.key() == format!("{}{slug}", crate::devdocs::PREFIX);
        let goto = |e: &crate::devdocs::Entry| {
            let (page, anchor) = crate::devdocs::page_of(&e.path);
            PickAction::Entry(page, anchor)
        };
        if entries.len() == 1 {
            let target = goto(&entries[0]);
            if here {
                self.pick(target);
            } else {
                self.pending_goto = Some(target);
                self.open_book(&format!("{}{slug}", crate::devdocs::PREFIX));
            }
            return;
        }
        // Several: pick one (in this doc, or after it opens)
        if !here {
            self.open_book(&format!("{}{slug}", crate::devdocs::PREFIX));
        }
        let items = entries
            .iter()
            .map(|e| PickItem { icon: "›".into(), text: e.name.clone(), detail: e.kind.clone(), action: goto(e) })
            .collect();
        let picker = Picker {
            kind: PickerKind::Chapters,
            title: format!(" {name} in {slug} "),
            input: String::new(),
            items,
            selected: 0,
            scroll: 0,
        };
        if here {
            self.mode = Mode::Picker(picker);
        } else {
            self.pending_picker = Some(picker);
        }
    }

    /// `ge`: the tldr page of a command on this line (from the web if no
    /// cache has one)
    pub(crate) fn tldr_at_cursor(&mut self) {
        let text = self.layout.lines.get(self.cursor).map(|l| l.text()).unwrap_or_default();
        let words: Vec<String> = text
            .split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_' && c != '.')
            .map(|w| w.trim_matches('.').to_string())
            .filter(|w| w.chars().count() > 1 && w.chars().next().is_some_and(|c| c.is_alphabetic()))
            .take(6)
            .collect();
        match words.iter().find(|w| crate::tldr::find(w).is_some()).or_else(|| words.first()) {
            Some(w) => self.open_tldr(&w.clone()),
            None => self.toast("No command on this line"),
        }
    }

    /// The units of lines `a` to `b`: the paragraphs and blocks they're in
    pub(crate) fn units_of(&self, a: usize, b: usize) -> Vec<u32> {
        let (a, b) = (a.min(b), a.max(b));
        let mut units: Vec<u32> = Vec::new();
        for l in self.layout.lines.get(a..=b.min(self.layout.lines.len().saturating_sub(1))).unwrap_or(&[]) {
            // (A block's top line, with its language and buttons, is the block)
            if !units.contains(&l.unit) && (!l.text().trim().is_empty() || l.edge.is_some() || l.target.is_some()) {
                units.push(l.unit);
            }
        }
        units
    }

    /// `v` then `h`: highlight the lines (their paragraphs), or take the
    /// highlight off when they have one and there's no note to add; `n`
    /// (`:note`) adds a note
    pub(crate) fn highlight(&mut self, a: usize, b: usize, note: Option<String>) {
        let units = self.units_of(a, b);
        if units.is_empty() {
            self.toast("Nothing to highlight here");
            return;
        }
        let key = self.book.source.key();
        if key == crate::source::NO_BOOK {
            return;
        }
        let page = self.page.href.clone();
        let chapter = self.book.label(&page);
        // The whole paragraphs, as text
        let (first, last) = (
            self.layout.units.get(&units[0]).copied().unwrap_or(a.min(b)),
            self.layout.lines.iter().rposition(|l| Some(&l.unit) == units.last()).unwrap_or(a.max(b)),
        );
        // (Without a code block's top and bottom lines: its language and buttons)
        let text = (first..=last)
            .filter(|i| self.layout.lines.get(*i).is_some_and(|l| l.edge.is_none()))
            .map(|i| self.lines_text(i, i))
            .collect::<Vec<_>>()
            .join("\n")
            .trim_matches('\n')
            .to_string();
        let st = self.state.books.entry(key).or_default();
        let overlaps = |h: &crate::config::Highlight| h.page == page && h.units.iter().any(|u| units.contains(u));
        match (note, st.highlights.iter().position(overlaps)) {
            (None, Some(_)) => {
                st.highlights.retain(|h| !overlaps(h));
                self.toast("Highlight removed");
            }
            (note, Some(i)) => {
                let h = &mut st.highlights[i];
                for u in &units {
                    if !h.units.contains(u) {
                        h.units.push(*u);
                    }
                }
                h.note = note;
                self.toast("Note saved · Space h lists your highlights and notes");
            }
            (note, None) => {
                let created = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let with_note = note.is_some();
                st.highlights.push(crate::config::Highlight {
                    page,
                    units,
                    chapter,
                    text,
                    note,
                    created,
                    ..Default::default()
                });
                self.toast(if with_note {
                    "Note saved · Space h lists your highlights and notes"
                } else {
                    "Highlighted · Space h lists your highlights and notes"
                });
            }
        }
        self.state.save();
    }

    /// `Space h`: the highlights and notes of this book, in reading order
    pub(crate) fn open_highlights(&mut self) {
        let key = self.book.source.key();
        let mut hs = self.state.books.get(&key).map(|b| b.highlights.clone()).unwrap_or_default();
        if hs.is_empty() {
            self.toast("No highlights yet (v selects lines, then h highlights them, n adds a note)");
            return;
        }
        hs.sort_by_key(|h| (self.book.index_of(&h.page).unwrap_or(usize::MAX), h.units.iter().min().copied()));
        let items = hs
            .iter()
            .map(|h| PickItem {
                icon: if h.note.is_some() { "✎".into() } else { "▌".into() },
                text: h.note.clone().unwrap_or_else(|| h.text.split_whitespace().collect::<Vec<_>>().join(" ")),
                detail: if h.note.is_some() {
                    format!("{} · {}", h.chapter, h.text.split_whitespace().collect::<Vec<_>>().join(" "))
                } else {
                    h.chapter.clone()
                },
                action: PickAction::Location(crate::config::Location {
                    page: h.page.clone(),
                    unit: h.units.iter().min().copied().unwrap_or(0),
                    offset: 0,
                }),
            })
            .collect();
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Highlights,
            title: " Highlights and notes (d deletes) ".into(),
            input: String::new(),
            items,
            selected: 0,
            scroll: 0,
        });
    }

    /// `gf`: a feed item's full article (its page on the web, in reader
    /// mode), or back to the feed's text of it
    pub(crate) fn toggle_full_article(&mut self) {
        if !self.book.source.key().starts_with(crate::feed::PREFIX) {
            self.toast("gf is for a feed's items");
            return;
        }
        let href = self.page.href.clone();
        let other = match (href.strip_prefix("items/"), href.strip_prefix("full/")) {
            (Some(id), _) => format!("full/{id}"),
            (_, Some(id)) => format!("items/{id}"),
            _ => {
                self.toast("gf works on an item of the feed");
                return;
            }
        };
        self.goto(&other, None, true);
        if self.page.href != other {
            self.toast("Can't fetch the article (offline?)");
        } else if other.starts_with("full/") {
            self.toast("The full article · gf goes back to the feed's text");
        }
    }

    /// `g Backspace` / `:history`: the navigation history as a picker
    pub(crate) fn open_history_picker(&mut self) {
        if self.history.is_empty() {
            self.toast("No navigation history yet");
            return;
        }
        let items: Vec<PickItem> = self
            .history
            .iter()
            .enumerate()
            .rev()
            .map(|(i, entry)| match entry {
                HistoryEntry::Book { key, loc } => {
                    let title = self.state.books.get(key).and_then(|b| b.title.clone()).unwrap_or_else(|| key.clone());
                    let detail = loc.page.clone();
                    PickItem { icon: "›".into(), text: title, detail, action: PickAction::HistoryIdx(i) }
                }
                HistoryEntry::Library { section, .. } => PickItem {
                    icon: "󰂺".into(),
                    text: format!("Library · {}", section.name()),
                    detail: String::new(),
                    action: PickAction::HistoryIdx(i),
                },
            })
            .collect();
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Bookmarks,
            title: " Navigation history ".into(),
            input: String::new(),
            items,
            selected: 0,
            scroll: 0,
        });
    }

    /// `Space M`: every man page there is (from `apropos`)
    pub(crate) fn open_mans(&mut self) {
        let items: Vec<PickItem> = crate::man::list()
            .into_iter()
            .map(|(name, desc)| PickItem {
                icon: " ".into(),
                action: PickAction::Man(name.replace('(', ".").trim_end_matches(')').to_string()),
                text: name,
                detail: desc,
            })
            .collect();
        if items.is_empty() {
            self.toast("No man pages found (is man installed?)");
            return;
        }
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Chapters,
            title: " Man pages ".into(),
            input: String::new(),
            items,
            selected: 0,
            scroll: 0,
        });
    }

    /// `Space /`: search all your books
    pub fn open_find_all(&mut self) {
        self.start_lib_index();
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::FindAll,
            title: " Search your books (#headings $commands @tools !figures ^footnotes) ".into(),
            input: String::new(),
            items: Vec::new(),
            selected: 0,
            scroll: 0,
        });
    }

    pub fn update_find_all(&mut self) {
        let Mode::Picker(p) = &mut self.mode else { return };
        if p.kind != PickerKind::FindAll {
            return;
        }
        let hits = crate::libsearch::search(&self.lib_index, &p.input, 200);
        p.items = hits
            .iter()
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
                        query: p.input.clone(),
                    },
                }
            })
            .collect();
        p.selected = 0;
        p.scroll = 0;
    }
}
