//! The library page: your books and the list of free books, with filters.
//! `Space o`, `tomes library`, and `tomes` the first time open it.

use std::time::Instant;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style as TStyle};
use unicode_width::UnicodeWidthStr;

use crate::config::State;
use crate::library::{self, Entry, Kind};
use crate::theme::{ColorMode, Theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Yours,
    Discover,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    List,
    Grid,
}

/// A book on the page
#[derive(Clone, Debug)]
pub struct Item {
    pub entry: Entry,
    /// What opens it (a URL, a path, or the key of the built-in book)
    pub location: String,
    /// What its saved state is under
    pub key: Option<String>,
    /// `ch. 5 of 29`
    pub progress: Option<String>,
    pub finished: bool,
    pub built_in: bool,
    /// The book you're reading
    pub current: bool,
    /// Its saved state, or its cache: what `d` and `D` remove
    pub in_state: bool,
    pub cached: bool,
    /// Last opened or downloaded (seconds since 1970)
    pub opened: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Topic,
    Format,
    Language,
}

/// A small list to pick a filter from (`t`, `F`, `L`)
pub struct Chooser {
    pub what: Choice,
    /// (value, label, books)
    pub options: Vec<(Option<String>, String, usize)>,
    pub selected: usize,
}

pub struct Library {
    pub section: Section,
    #[allow(dead_code)]
    pub view: View,
    pub yours: Vec<Item>,
    pub discover: Vec<Item>,
    pub query: String,
    /// Typing in the filter (after `/`)
    pub typing: bool,
    pub topic: Option<String>,
    pub format: Option<Kind>,
    pub language: Option<String>,
    pub chooser: Option<Chooser>,
    pub selected: usize,
    pub scroll: usize,
    pending_g: bool,
    pending_space: bool,
    last_click: Option<(Instant, usize)>,
    /// No book behind the page: closing it quits
    pub no_book: bool,
    /// Set when drawn: where the first book is, and how many fit
    list_top: u16,
    fits: usize,
}

/// What the app should do after a key or a click
pub enum Outcome {
    Stay,
    Open(String),
    Browser(String),
    Remove { key: Option<String>, location: String, cache: bool },
    Close,
    Quit,
}

/// Seconds since 1970
fn mtime_secs(p: &std::path::Path) -> u64 {
    crate::source::fetched_at(p)
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl Library {
    /// The page for the state as it is; `current` is the key of the book
    /// being read
    pub fn new(state: &State, current: &str, no_book: bool) -> Library {
        let (books, _) = library::books();
        let built_in = crate::source::built_in();
        let item = |e: &Entry| {
            let is_built_in = built_in.as_ref().is_some_and(|b| b.url == e.url);
            let location = match &built_in {
                Some(b) if is_built_in => b.key.to_string(),
                _ => e.location(),
            };
            let key = crate::source::key_of(&location);
            let mut it = Item {
                entry: e.clone(),
                location,
                key: key.clone(),
                progress: None,
                finished: false,
                built_in: is_built_in,
                current: key.as_deref() == Some(current),
                in_state: false,
                cached: crate::source::cache_dir_of(&e.url).is_some(),
                opened: 0,
            };
            if let Some(b) = key.as_ref().and_then(|k| state.books.get(k)) {
                it.in_state = b.location.is_some();
                it.opened = b.opened;
                it.finished = b.finished;
                if b.chapters > 1 && b.chapter > 0 {
                    it.progress = Some(format!("ch. {} of {}", b.chapter, b.chapters));
                }
            }
            it
        };
        // Discover: the list, with the book built into this program first
        let mut discover: Vec<Item> = books.iter().filter(|e| !e.mine).map(item).collect();
        if let Some(i) = discover.iter().position(|it| it.built_in) {
            let it = discover.remove(i);
            discover.insert(0, it);
        }
        // Your books: the ones you've read, the built-in one, your list,
        // and the cached ones
        let mut yours: Vec<Item> = Vec::new();
        let known: Vec<Item> = books.iter().map(item).collect();
        for (key, b) in &state.books {
            let Some(location) = &b.location else { continue };
            if location == crate::source::NO_BOOK {
                continue;
            }
            let mut it = match known.iter().find(|it| it.key.as_deref() == Some(key)) {
                Some(it) => it.clone(),
                None => {
                    let mut it = item(&Entry {
                        title: b.title.clone().unwrap_or_else(|| location.clone()),
                        edition: None,
                        authors: Vec::new(),
                        publisher: None,
                        year: None,
                        url: location.clone(),
                        format: None,
                        topics: Vec::new(),
                        language: None,
                        license: None,
                        cover: None,
                        description: None,
                        mine: false,
                    });
                    it.built_in = built_in.as_ref().is_some_and(|bi| bi.key == location);
                    it.location = location.clone();
                    it
                }
            };
            it.key = Some(key.clone());
            it.current = key == current;
            yours.push(it);
        }
        for it in known {
            let seen = yours.iter().any(|y| y.key.is_some() && y.key == it.key);
            if !seen && (it.built_in || it.entry.mine || it.cached) {
                let mut it = it;
                if it.cached && it.opened == 0 {
                    it.opened = crate::source::cache_dir_of(&it.entry.url).map(|d| mtime_secs(&d)).unwrap_or(0);
                }
                yours.push(it);
            }
        }
        yours.sort_by_key(|it| std::cmp::Reverse((it.current, it.opened)));
        let section = if yours.iter().any(|it| it.in_state) { Section::Yours } else { Section::Discover };
        let view = match state.library_view.as_deref() {
            Some("grid") => View::Grid,
            _ => View::List,
        };
        Library {
            section,
            view,
            yours,
            discover,
            query: String::new(),
            typing: false,
            topic: None,
            format: None,
            language: None,
            chooser: None,
            selected: 0,
            scroll: 0,
            pending_g: false,
            pending_space: false,
            last_click: None,
            no_book,
            list_top: 0,
            fits: 1,
        }
    }

    pub fn items(&self) -> &[Item] {
        match self.section {
            Section::Yours => &self.yours,
            Section::Discover => &self.discover,
        }
    }

    fn filtering(&self) -> bool {
        !self.query.is_empty() || self.topic.is_some() || self.format.is_some() || self.language.is_some()
    }

    fn matches(&self, it: &Item, skip: Option<Choice>) -> bool {
        let e = &it.entry;
        if skip != Some(Choice::Topic) && self.topic.as_ref().is_some_and(|t| !e.topics.contains(t)) {
            return false;
        }
        if skip != Some(Choice::Format) && self.format.is_some() && e.format != self.format {
            return false;
        }
        if skip != Some(Choice::Language) && self.language.as_ref().is_some_and(|l| e.language() != l) {
            return false;
        }
        let q = self.query.trim().to_lowercase();
        if q.is_empty() || looks_like_location(&q) {
            return true;
        }
        let hay = format!(
            "{} {} {} {} {}",
            e.full_title(),
            e.authors.join(" "),
            e.publisher.as_deref().unwrap_or(""),
            e.topics.join(" "),
            e.format.map(Kind::label).unwrap_or("")
        )
        .to_lowercase();
        q.split_whitespace().all(|w| hay.contains(w))
    }

    /// The books shown, as indexes into `items()`
    pub fn visible(&self) -> Vec<usize> {
        let items = self.items();
        (0..items.len()).filter(|i| self.matches(&items[*i], None)).collect()
    }

    pub fn selected_item(&self) -> Option<&Item> {
        self.visible().get(self.selected).map(|i| &self.items()[*i])
    }

    fn move_by(&mut self, d: isize) {
        let n = self.visible().len();
        if n > 0 {
            self.selected = (self.selected as isize + d).clamp(0, n as isize - 1) as usize;
        }
    }

    fn open_chooser(&mut self, what: Choice) {
        let items = self.items();
        let mut counts: Vec<(String, String, usize)> = Vec::new();
        for it in items.iter().filter(|it| self.matches(it, Some(what))) {
            let values: Vec<(String, String)> = match what {
                Choice::Topic => it.entry.topics.iter().map(|t| (t.clone(), t.clone())).collect(),
                Choice::Format => {
                    it.entry.format.map(|k| (format!("{k:?}"), k.label().to_string())).into_iter().collect()
                }
                Choice::Language => vec![(it.entry.language().to_string(), it.entry.language().to_string())],
            };
            for (v, label) in values {
                match counts.iter_mut().find(|c| c.0 == v) {
                    Some(c) => c.2 += 1,
                    None => counts.push((v, label, 1)),
                }
            }
        }
        counts.sort_by(|a, b| b.2.cmp(&a.2).then(a.1.cmp(&b.1)));
        let all = items.iter().filter(|it| self.matches(it, Some(what))).count();
        let mut options = vec![(None, "all".to_string(), all)];
        options.extend(counts.into_iter().map(|(v, l, n)| (Some(v), l, n)));
        let current = match what {
            Choice::Topic => self.topic.clone(),
            Choice::Format => self.format.map(|k| format!("{k:?}")),
            Choice::Language => self.language.clone(),
        };
        let selected = options.iter().position(|o| o.0 == current).unwrap_or(0);
        self.chooser = Some(Chooser { what, options, selected });
    }

    fn choose(&mut self) {
        let Some(c) = self.chooser.take() else { return };
        let value = c.options.get(c.selected).and_then(|o| o.0.clone());
        match c.what {
            Choice::Topic => self.topic = value,
            Choice::Format => {
                self.format = value.and_then(|v| {
                    [Kind::Quarto, Kind::Bookdown, Kind::JupyterBook, Kind::Mdbook, Kind::Epub, Kind::Texinfo]
                        .into_iter()
                        .find(|k| format!("{k:?}") == v)
                })
            }
            Choice::Language => self.language = value,
        }
        self.selected = 0;
        self.scroll = 0;
    }

    fn open_selected(&self) -> Outcome {
        let q = self.query.trim();
        if looks_like_location(q) {
            return Outcome::Open(q.to_string());
        }
        match self.selected_item() {
            Some(it) => Outcome::Open(it.location.clone()),
            None if !q.is_empty() => Outcome::Open(q.to_string()),
            None => Outcome::Stay,
        }
    }

    fn close(&self) -> Outcome {
        if self.no_book {
            Outcome::Quit
        } else {
            Outcome::Close
        }
    }

    pub fn key(&mut self, k: crossterm::event::KeyEvent) -> Outcome {
        use crossterm::event::{KeyCode, KeyModifiers};
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && k.code == KeyCode::Char('c') {
            return Outcome::Quit;
        }
        if let Some(c) = &mut self.chooser {
            let n = c.options.len();
            match k.code {
                KeyCode::Esc | KeyCode::Char('q') => self.chooser = None,
                KeyCode::Enter => self.choose(),
                KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => c.selected = (c.selected + 1).min(n - 1),
                KeyCode::Up | KeyCode::Char('k') | KeyCode::BackTab => c.selected = c.selected.saturating_sub(1),
                KeyCode::Char('g') | KeyCode::Home => c.selected = 0,
                KeyCode::Char('G') | KeyCode::End => c.selected = n - 1,
                _ => {}
            }
            return Outcome::Stay;
        }
        if self.typing {
            match k.code {
                KeyCode::Esc => {
                    self.typing = false;
                    self.query.clear();
                }
                KeyCode::Enter => {
                    self.typing = false;
                    return self.open_selected();
                }
                KeyCode::Backspace => {
                    if self.query.pop().is_none() {
                        self.typing = false;
                    }
                    self.selected = 0;
                }
                KeyCode::Char('u') if ctrl => self.query.clear(),
                KeyCode::Down | KeyCode::Tab => self.move_by(1),
                KeyCode::Up | KeyCode::BackTab => self.move_by(-1),
                KeyCode::Char('n') | KeyCode::Char('j') if ctrl => self.move_by(1),
                KeyCode::Char('p') | KeyCode::Char('k') if ctrl => self.move_by(-1),
                KeyCode::Char(c) if !ctrl => {
                    self.query.push(c);
                    self.selected = 0;
                    self.scroll = 0;
                }
                _ => {}
            }
            return Outcome::Stay;
        }
        let g = std::mem::take(&mut self.pending_g);
        // `Space o` is how the page was opened: pressed again, it does nothing
        let space = std::mem::take(&mut self.pending_space);
        if k.code == KeyCode::Char(' ') {
            self.pending_space = true;
            return Outcome::Stay;
        }
        if space && k.code == KeyCode::Char('o') {
            return Outcome::Stay;
        }
        let half = (self.fits.max(2) / 2) as isize;
        match k.code {
            KeyCode::Esc if self.filtering() => {
                self.query.clear();
                self.topic = None;
                self.format = None;
                self.language = None;
                self.selected = 0;
            }
            KeyCode::Esc | KeyCode::Char('q') => return self.close(),
            KeyCode::Enter => return self.open_selected(),
            KeyCode::Char('o') => {
                if let Some(it) = self.selected_item() {
                    if it.entry.url.starts_with("http") {
                        return Outcome::Browser(it.entry.url.clone());
                    }
                }
            }
            KeyCode::Tab | KeyCode::BackTab => {
                self.section = if self.section == Section::Yours { Section::Discover } else { Section::Yours };
                self.selected = 0;
                self.scroll = 0;
            }
            KeyCode::Char('/') => {
                self.typing = true;
                self.query.clear();
                self.selected = 0;
            }
            KeyCode::Char('t') => self.open_chooser(Choice::Topic),
            KeyCode::Char('F') => self.open_chooser(Choice::Format),
            KeyCode::Char('L') => self.open_chooser(Choice::Language),
            KeyCode::Char('d') if ctrl => self.move_by(half),
            KeyCode::Char('u') if ctrl => self.move_by(-half),
            KeyCode::Char('f') if ctrl => self.move_by(self.fits as isize),
            KeyCode::Char('b') if ctrl => self.move_by(-(self.fits as isize)),
            KeyCode::PageDown => self.move_by(self.fits as isize),
            KeyCode::PageUp => self.move_by(-(self.fits as isize)),
            KeyCode::Down | KeyCode::Char('j') => self.move_by(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_by(-1),
            KeyCode::Char('g') if g => self.selected = 0,
            KeyCode::Char('g') => self.pending_g = true,
            KeyCode::Home => self.selected = 0,
            KeyCode::Char('G') | KeyCode::End => self.move_by(isize::MAX / 2),
            KeyCode::Char(c @ ('d' | 'D')) if self.section == Section::Yours => {
                if let Some(it) = self.selected_item() {
                    if it.built_in && !it.in_state {
                        return Outcome::Stay;
                    }
                    let out = Outcome::Remove { key: it.key.clone(), location: it.location.clone(), cache: c == 'D' };
                    let i = self.visible()[self.selected];
                    self.yours.remove(i);
                    self.selected = self.selected.min(self.visible().len().saturating_sub(1));
                    return out;
                }
            }
            _ => {}
        }
        Outcome::Stay
    }

    pub fn mouse(&mut self, m: crossterm::event::MouseEvent) -> Outcome {
        use crossterm::event::{MouseButton, MouseEventKind};
        match m.kind {
            MouseEventKind::ScrollDown => self.move_by(1),
            MouseEventKind::ScrollUp => self.move_by(-1),
            MouseEventKind::Down(MouseButton::Left) => {
                if self.chooser.is_some() {
                    self.chooser = None;
                    return Outcome::Stay;
                }
                if m.row < self.list_top {
                    return Outcome::Stay;
                }
                let row = self.scroll + ((m.row - self.list_top) / 2) as usize;
                if row >= self.visible().len() || (m.row - self.list_top) as usize / 2 >= self.fits {
                    return Outcome::Stay;
                }
                let double = self.last_click.is_some_and(|(t, r)| r == row && t.elapsed().as_millis() < 400);
                self.selected = row;
                self.last_click = Some((Instant::now(), row));
                if double {
                    return self.open_selected();
                }
            }
            _ => {}
        }
        Outcome::Stay
    }

    /// Draw the page over the whole screen
    pub fn draw(&mut self, buf: &mut Buffer, area: Rect, theme: &Theme, toast: Option<&str>) {
        let base = theme.base();
        let dim = base.patch(theme.dim());
        let accent = base.fg(theme.accent());
        let x0 = area.x + 1;
        let w = area.width.saturating_sub(2);
        if area.height < 6 || w < 20 {
            return;
        }
        // The tabs
        let mut x = put(buf, x0, area.y, w, "Library  ", accent.add_modifier(Modifier::BOLD));
        for (s, name, n) in
            [(Section::Yours, "Your books", self.yours.len()), (Section::Discover, "Discover", self.discover.len())]
        {
            let st = if s == self.section { base.add_modifier(Modifier::BOLD | Modifier::UNDERLINED) } else { dim };
            x = put(buf, x, area.y, (x0 + w).saturating_sub(x), &format!("{name} ({n})"), st);
            x = put(buf, x, area.y, (x0 + w).saturating_sub(x), "   ", base);
        }
        // The filters
        let y = area.y + 1;
        let mut x = x0;
        if self.typing || !self.query.is_empty() {
            x = put(buf, x, y, w, "/ ", accent.add_modifier(Modifier::BOLD));
            x = put(buf, x, y, (x0 + w).saturating_sub(x), &self.query, base);
            if self.typing {
                x = put(buf, x, y, 1, "▏", accent);
            }
            x = put(buf, x, y, 3, "   ", base);
        }
        let chips: Vec<String> = [
            self.topic.as_ref().map(|t| format!("topic: {t}")),
            self.format.map(|k| format!("format: {}", k.label())),
            self.language.as_ref().map(|l| format!("language: {l}")),
        ]
        .into_iter()
        .flatten()
        .collect();
        for c in &chips {
            x = put(buf, x, y, (x0 + w).saturating_sub(x), &format!("[{c}]"), accent);
            x = put(buf, x, y, 1, " ", base);
        }
        if !self.typing && self.query.is_empty() && chips.is_empty() {
            put(buf, x, y, w, "/ filter, or type a URL or a path · t topic · F format · L language", dim);
        } else if !self.typing {
            put(buf, x, y, (x0 + w).saturating_sub(x), "  Esc clears", dim);
        }
        put(buf, area.x, area.y + 2, area.width, &"─".repeat(area.width as usize), base.patch(theme.border()));

        // The books
        let visible = self.visible();
        let top = area.y + 3;
        let bottom = area.y + area.height - 1;
        self.list_top = top;
        self.fits = ((bottom - top) / 2).max(1) as usize;
        if self.selected >= visible.len() {
            self.selected = visible.len().saturating_sub(1);
        }
        if self.selected < self.scroll {
            self.scroll = self.selected;
        }
        if self.selected >= self.scroll + self.fits {
            self.scroll = self.selected + 1 - self.fits;
        }
        let items = self.items();
        for (row, i) in visible.iter().skip(self.scroll).take(self.fits).enumerate() {
            let it = &items[*i];
            let y = top + 2 * row as u16;
            let sel = self.scroll + row == self.selected;
            let mut st = base;
            if sel {
                st = st.bg(theme.tint(0.18));
                if theme.mode == ColorMode::Terminal {
                    st = st.add_modifier(Modifier::BOLD);
                }
                for k in 0..2 {
                    put(buf, area.x, y + k, area.width, &" ".repeat(area.width as usize), st);
                }
            }
            let icon = if it.current {
                "▶"
            } else if it.finished {
                "✓"
            } else if it.in_state {
                "↺"
            } else {
                "◇"
            };
            let x = put(buf, x0, y, 2, icon, st.fg(theme.accent()));
            let right = if it.built_in {
                "in this program".to_string()
            } else if let Some(p) = &it.progress {
                p.clone()
            } else {
                it.entry.format.map(|k| k.label().to_string()).unwrap_or_default()
            };
            let rw = right.width() as u16;
            let tw = (x0 + w).saturating_sub(x + 1 + rw + 2) as usize;
            put(buf, x + 1, y, tw as u16, &truncate(&it.entry.full_title(), tw), st.add_modifier(Modifier::BOLD));
            put(buf, (x0 + w).saturating_sub(rw), y, rw, &right, st.patch(theme.dim()));
            let mut detail = Vec::new();
            let authors = it.entry.authors_text();
            if !authors.is_empty() {
                detail.push(authors);
            }
            detail.extend(it.entry.publisher.clone());
            if let Some(year) = it.entry.year {
                detail.push(year.to_string());
            }
            if self.section == Section::Discover && !it.entry.topics.is_empty() {
                detail.push(it.entry.topics.join(", "));
            }
            if detail.is_empty() {
                detail.push(it.location.clone());
            }
            let dw = w.saturating_sub(3) as usize;
            put(buf, x0 + 3, y + 1, dw as u16, &truncate(&detail.join(" · "), dw), st.patch(theme.dim()));
        }
        if visible.is_empty() {
            let msg = if looks_like_location(self.query.trim()) {
                "Enter opens it".to_string()
            } else if self.filtering() {
                "No books match. Esc clears the filters.".to_string()
            } else if self.section == Section::Yours {
                "No books yet. Tab shows the list of free books; / and a URL or a path opens any book.".to_string()
            } else {
                "No books in the list.".to_string()
            };
            put(buf, x0 + 2, top + 1, w.saturating_sub(2), &msg, dim);
        }

        // The keys, or a message
        let footer = match toast {
            Some(t) => t.to_string(),
            None => {
                let close = if self.no_book { "q quit" } else { "q back to the book" };
                let remove = if self.section == Section::Yours { " · d remove" } else { "" };
                format!(
                    "Enter open · o in the browser · Tab {}{remove} · {close}",
                    match self.section {
                        Section::Yours => "Discover",
                        Section::Discover => "Your books",
                    }
                )
            }
        };
        let count = format!("{} of {}", visible.len(), items.len());
        put(buf, x0, bottom, w.saturating_sub(count.width() as u16 + 2), &footer, dim);
        put(buf, (x0 + w).saturating_sub(count.width() as u16), bottom, count.width() as u16, &count, dim);

        if let Some(c) = &self.chooser {
            draw_chooser(buf, area, theme, c);
        }
    }
}

fn draw_chooser(buf: &mut Buffer, area: Rect, theme: &Theme, c: &Chooser) {
    use ratatui::widgets::{Block, BorderType, Borders, Clear, Widget};
    let title = match c.what {
        Choice::Topic => " Topic ",
        Choice::Format => " Format ",
        Choice::Language => " Language ",
    };
    let lw = c.options.iter().map(|o| o.1.width() + 6).max().unwrap_or(10).max(20) as u16;
    let w = (lw + 4).min(area.width);
    let h = (c.options.len() as u16 + 2).min(area.height.saturating_sub(2));
    let rect = Rect { x: area.x + (area.width - w) / 2, y: area.y + (area.height - h) / 3, width: w, height: h };
    Clear.render(rect, buf);
    let base = theme.base();
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(base.fg(theme.accent()))
        .title(ratatui::text::Span::styled(title, base.fg(theme.accent()).add_modifier(Modifier::BOLD)))
        .style(base);
    let inner = block.inner(rect);
    block.render(rect, buf);
    let rows = inner.height as usize;
    let scroll = c.selected.saturating_sub(rows.saturating_sub(1));
    for (row, (_, label, n)) in c.options.iter().enumerate().skip(scroll).take(rows) {
        let y = inner.y + (row - scroll) as u16;
        let mut st = base;
        if row == c.selected {
            st = st.bg(theme.tint(0.18)).add_modifier(Modifier::BOLD);
            put(buf, inner.x, y, inner.width, &" ".repeat(inner.width as usize), st);
        }
        put(buf, inner.x + 1, y, inner.width.saturating_sub(2), label, st);
        let count = n.to_string();
        put(
            buf,
            inner.x + inner.width.saturating_sub(count.len() as u16 + 1),
            y,
            count.len() as u16,
            &count,
            st.patch(theme.dim()),
        );
    }
}

/// A URL or a path, typed in the filter
fn looks_like_location(q: &str) -> bool {
    ["http://", "https://", "file://", "/", "~/", "./", "../"].iter().any(|p| q.starts_with(p))
}

fn put(buf: &mut Buffer, x: u16, y: u16, max_w: u16, text: &str, style: TStyle) -> u16 {
    if max_w == 0 {
        return x;
    }
    buf.set_stringn(x, y, text, max_w as usize, style).0
}

fn truncate(s: &str, w: usize) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    if s.width() <= w {
        return s.to_string();
    }
    let mut out = String::new();
    let mut cw = 0;
    for g in s.graphemes(true) {
        let gw = g.width();
        if cw + gw + 1 > w {
            break;
        }
        out.push_str(g);
        cw += gw;
    }
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    fn key(lib: &mut Library, c: KeyCode) -> Outcome {
        lib.key(KeyEvent::new(c, KeyModifiers::NONE))
    }

    fn typed(lib: &mut Library, s: &str) {
        for c in s.chars() {
            key(lib, KeyCode::Char(c));
        }
    }

    #[test]
    fn filters_and_topics() {
        let mut lib = Library::new(&State::default(), "", true);
        assert_eq!(lib.section, Section::Discover);
        let all = lib.visible().len();
        assert!(all >= 39);
        typed(&mut lib, "/wickham");
        assert!(lib.visible().len() < all);
        assert!(lib.visible().iter().all(|i| lib.items()[*i].entry.authors_text().contains("Wickham")));
        key(&mut lib, KeyCode::Esc);
        assert_eq!(lib.visible().len(), all);
        key(&mut lib, KeyCode::Char('t'));
        let rust = lib.chooser.as_ref().unwrap().options.iter().position(|o| o.1 == "rust").unwrap();
        lib.chooser.as_mut().unwrap().selected = rust;
        key(&mut lib, KeyCode::Enter);
        assert_eq!(lib.topic.as_deref(), Some("rust"));
        assert!(lib.visible().iter().all(|i| lib.items()[*i].entry.topics.contains(&"rust".to_string())));
        // Esc clears the filters, then closes (here: quits)
        key(&mut lib, KeyCode::Esc);
        assert_eq!(lib.visible().len(), all);
        assert!(matches!(key(&mut lib, KeyCode::Esc), Outcome::Quit));
    }

    #[test]
    fn a_url_opens() {
        let mut lib = Library::new(&State::default(), "", false);
        typed(&mut lib, "/https://example.com/book/");
        match key(&mut lib, KeyCode::Enter) {
            Outcome::Open(l) => assert_eq!(l, "https://example.com/book/"),
            _ => panic!("doesn't open"),
        }
    }

    #[test]
    fn your_books_come_from_the_state() {
        let mut state = State::default();
        let st = state.books.entry("https://r4ds.hadley.nz/".into()).or_default();
        st.location = Some("https://r4ds.hadley.nz/".into());
        st.title = Some("R for Data Science (2e)".into());
        st.chapter = 5;
        st.chapters = 29;
        st.opened = 10;
        let lib = Library::new(&state, "", false);
        assert_eq!(lib.section, Section::Yours);
        let it = lib.yours.iter().find(|it| it.in_state).unwrap();
        assert_eq!(it.entry.authors_text(), "Hadley Wickham, Mine Çetinkaya-Rundel, and Garrett Grolemund");
        assert_eq!(it.progress.as_deref(), Some("ch. 5 of 29"));
    }
}
