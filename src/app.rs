//! The application: state, navigation, and actions. Drawing is in `ui.rs`.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;
use unicode_width::UnicodeWidthStr;

use crate::book::Book;
use crate::clipboard;
use crate::config::{Bookmark, Config, Location, RunIn, SendTo, State};
use crate::images::{ImageMsg, Images};
use crate::keys::{key_token, Action, Keymap, Lookup};
use crate::layout::{self, ButtonAction, Layout, Options, TargetKind};
use crate::model::{Link, Page, Target};
use crate::search::{self, Index};
use crate::termpane::{tmux, PtyMsg, TermPane};
use crate::theme::{ColorMode, Theme};

pub enum Msg {
    Key(KeyEvent),
    Mouse(MouseEvent),
    Paste(String),
    Resize,
    /// (book generation, page)
    Page(u64, Arc<Page>),
    Image(ImageMsg),
    /// Another book, opened on a background thread: (which opening, the
    /// location, the book)
    BookOpened(u64, String, Result<Box<Book>, String>),
    Pty(PtyMsg),
    /// A cover for the library: (key, image)
    Cover(String, Option<image::DynamicImage>),
    /// A book indexed for searching all your books (`None`: it can't be read
    /// without downloading)
    LibIndexed(Option<Box<crate::libsearch::Indexed>>),
    /// What the ebook catalogs found: (the words, the books)
    Catalog(String, Vec<crate::library::Entry>),
    /// DevDocs' list of docs was downloaded (for the library's Docs tab)
    DocsCatalog,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Text,
    Sidebar,
    Terminal,
}

#[derive(Clone, Debug)]
pub enum PickAction {
    Goto {
        page: String,
        unit: u32,
        query: Option<String>,
    },
    /// An outline entry: a page, and where on it
    Entry(String, Option<String>),
    Location(Location),
    SendTo(SendTo),
    Pane(String),
    RunIn(RunIn),
    Scheme(String),
    Style(String),
    /// Switch a setting (the toggles popup stays open)
    Toggle(Action),
    /// From the command palette: an action, a `:` command, or a `:` command
    /// to finish typing
    Run(Action),
    Exec(String),
    Prompt(String),
    /// A man page: `grep.1`
    Man(String),
    /// A result in one of your books: (location, key, page, unit, query)
    BookGoto {
        location: String,
        key: String,
        page: String,
        unit: u32,
        query: String,
    },
}

#[derive(Clone, Debug)]
pub struct PickItem {
    pub icon: String,
    pub text: String,
    pub detail: String,
    pub action: PickAction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerKind {
    Find,
    Chapters,
    Bookmarks,
    Targets,
    Schemes,
    Styles,
    /// Search all your books
    FindAll,
    /// Settings to switch on and off
    Toggles,
    Highlights,
}

pub struct Picker {
    pub kind: PickerKind,
    pub title: String,
    pub input: String,
    pub items: Vec<PickItem>,
    pub selected: usize,
    pub scroll: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HintPurpose {
    OpenLink,
    CopyUrl,
    Copy,
    Send { run: bool },
}

#[derive(Clone, Debug)]
pub enum HintPayload {
    Link(usize),
    Target(usize),
}

#[derive(Clone, Debug)]
pub struct HintLabel {
    pub label: String,
    pub x: u16,
    pub y: u16,
    pub payload: HintPayload,
}

pub struct Hints {
    pub purpose: HintPurpose,
    pub labels: Vec<HintLabel>,
    pub typed: String,
}

pub struct Popup {
    pub title: String,
    pub layout: Layout,
    pub page: Arc<Page>,
    pub scroll: usize,
    pub hscroll: usize,
    /// Where "Enter" goes
    pub goto: Option<(String, Option<String>)>,
    pub wide: bool,
}

pub struct Dialog {
    pub title: String,
    pub lines: Vec<String>,
    pub options: Vec<(String, PickAction)>,
    pub selected: usize,
}

pub enum Mode {
    Normal,
    Search { input: String, saved: (usize, usize) },
    Command { input: String },
    Picker(Picker),
    Hints(Hints),
    Popup(Popup),
    Help { scroll: usize },
    Visual { anchor: usize },
    Dialog(Dialog),
    Image { src: String },
    Mark { set: bool },
    Library(Box<crate::libpage::Library>),
}

#[derive(Clone, Debug, Default)]
pub struct Geo {
    pub frame: Rect,
    pub main: Rect,
    pub text: Rect,
    pub sidebar: Option<Rect>,
    pub sidebar_overlay: bool,
    pub term: Option<Rect>,
    pub status: Rect,
    pub scrollbar: Option<Rect>,
}

/// A link on screen (for the mouse, hints, and OSC 8)
#[derive(Clone, Debug)]
pub struct ScreenLink {
    pub y: u16,
    pub x0: u16,
    pub x1: u16,
    pub link: usize,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub struct SidebarItem {
    pub depth: u8,
    pub label: String,
    pub href: Option<String>,
    /// Where on its page an outline entry starts
    pub anchor: Option<String>,
    pub heading_line: Option<usize>,
    pub is_part: bool,
    pub current: bool,
}

pub struct SearchState {
    pub pattern: String,
    pub hits: Vec<(usize, usize, usize)>,
}

pub struct App {
    /// The configuration as it was read (for `:save`: what changed since)
    pub loaded: Box<Config>,
    pub book: Book,
    pub config: Config,
    pub state: State,
    pub theme: Theme,
    pub keymap: Keymap,
    pub images: Images,
    pub covers: crate::images::Covers,
    /// The colors before the scheme picker previewed others
    pub before_preview: Option<Theme>,
    /// The schemes in the picker
    pub schemes: Vec<crate::schemes::Scheme>,
    /// Your books, indexed for `Space /`, and how many there are to index
    pub lib_index: Vec<crate::libsearch::Indexed>,
    pub lib_total: Option<usize>,
    pub lib_done: usize,
    /// Where to go once the book that's opening is open
    pub pending_goto: Option<PickAction>,
    /// A picker to show once the book that's opening is open
    pub pending_picker: Option<Picker>,
    /// The lines a note (`v`, then `n`) is for, while it's typed
    pub pending_note: Option<(usize, usize)>,
    /// The books we came from (a man page from a book): `Ctrl-o` goes back
    pub book_back: Vec<String>,
    /// A formula couldn't be drawn (said once)
    pub math_failed: bool,
    pub index: Index,
    pub tx: Sender<Msg>,

    pub page: Arc<Page>,
    pub layout: Layout,
    pub layout_dirty: bool,
    pub folded: HashMap<String, HashSet<u32>>,
    pub toggled: HashMap<String, HashSet<u32>>,
    pub top: usize,
    pub cursor: usize,
    /// How far each wide block (code, output, a table) is scrolled sideways,
    /// by its unit; only that block moves
    pub hscroll: HashMap<u32, usize>,
    pub width: usize,
    pub geo: Geo,

    pub mode: Mode,
    pub focus: Focus,
    pub pending: Vec<String>,
    pub count: Option<usize>,
    pub search: Option<SearchState>,
    pub jumps: Vec<Location>,
    pub jump_idx: usize,
    pub toast: Option<(String, Instant)>,
    pub selected_link: Option<(usize, usize)>,
    pub screen_links: Vec<ScreenLink>,

    pub sidebar_visible: bool,
    pub sidebar_width: u16,
    pub sidebar_sel: usize,
    pub sidebar_scroll: usize,
    /// What the outline last kept in view: (item, lines, rows, focus). Only
    /// when that changes does it scroll to the item again, so scrolling it
    /// with the mouse stays.
    pub sidebar_kept: Option<(usize, usize, usize, bool)>,
    /// You scrolled the outline (wheel, scrollbar): it stays there until the
    /// item you're on changes, also when the window does
    pub sidebar_scrolled: bool,
    pub sidebar_items: Vec<SidebarItem>,
    /// Which item each row of the outline shows (long titles can wrap)
    pub sidebar_rows: Vec<usize>,
    pub sidebar_wrap: bool,
    pub sidebar_marks: bool,
    pub reading_time: bool,
    /// Reading aloud (`Space a`): the speech program, while it speaks
    pub speech: Option<std::process::Child>,
    /// The words of the pages that loaded (for the reading time)
    pub page_words: HashMap<String, usize>,
    /// The width the text had when tomes started (`Space 0` goes back to it)
    pub default_width: usize,

    pub term: Option<TermPane>,
    pub term_visible: bool,
    pub term_ratio: f32,
    pub send_to: Option<SendTo>,
    pub tmux_pane: Option<String>,
    pub pending_send: Option<(String, bool)>,

    pub mouse: bool,
    pub mouse_changed: bool,
    pub images_on: bool,
    pub quit: bool,
    pub last_scroll: Instant,
    pub drag: Option<Drag>,
    pub anim: Option<(usize, usize, Instant)>,
    pub needs_clear: bool,
    pub total_pages_loaded: usize,
    /// Where images were drawn last time (to clear leftovers of Sixel and iTerm2 images)
    pub image_spots: Vec<(String, i16)>,
    /// Goes up when another book is opened, so late messages are ignored
    pub book_gen: u64,
    /// The book being opened (on a thread), shown in a popup with a spinner
    pub opening: Option<Opening>,
    /// Counts the books opened, so one that's no longer wanted is ignored
    pub opening_id: u64,
    /// What the command line asked for, once its book is open
    pub startup: Option<Startup>,
    /// Why the reader stopped (the book on the command line can't be read)
    pub fatal: Option<String>,
}

/// A book being opened
pub struct Opening {
    pub id: u64,
    /// What the popup calls it ("Loading Hacker News …")
    pub name: String,
    pub since: Instant,
}

/// What the command line asked for, done once the book is open
#[derive(Default)]
pub struct Startup {
    /// `tomes tool NAME`
    pub tool: Option<String>,
    /// `tomes -c CHAPTER`
    pub chapter: Option<String>,
    /// `tomes library`: the library, over the book
    pub library: bool,
    /// The book you read last: when it can't be opened, the library (not an
    /// error)
    pub last: bool,
    /// A message that wins over the book's (an error in the configuration)
    pub toast: Option<String>,
}

#[derive(Clone, Copy, Debug)]
pub enum Drag {
    Select {
        anchor: usize,
    },
    SidebarBorder,
    TermBorder,
    Scrollbar,
    /// The outline's scrollbar, held this many rows below the thumb's top
    SidebarThumb {
        grab: u16,
    },
}

const HINT_CHARS: &str = "asdfghjklqwertyuiopzxcvbnm";

pub fn hint_labels(n: usize) -> Vec<String> {
    let chars: Vec<char> = HINT_CHARS.chars().collect();
    if n <= chars.len() {
        return chars[..n].iter().map(|c| c.to_string()).collect();
    }
    let mut out = Vec::new();
    'outer: for a in &chars {
        for b in &chars {
            out.push(format!("{a}{b}"));
            if out.len() == n {
                break 'outer;
            }
        }
    }
    out
}

/// Inside the Docker image of the built-in book (its tools are right here)
pub fn in_toolbox() -> bool {
    crate::cli::companion().and_then(|c| c.toolbox_env).is_some_and(|var| std::env::var(var).is_ok_and(|v| v == "1"))
}

impl App {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        book: Book,
        config: Config,
        state: State,
        theme: Theme,
        keymap: Keymap,
        images: Images,
        tx: Sender<Msg>,
        start: Option<(String, Option<String>)>,
    ) -> App {
        let key = book.source.key();
        let resume = state.books.get(&key).and_then(|b| b.at.clone());
        let first = book.start();
        let page = book.parsed.get(&first).cloned().unwrap_or_default();
        let mouse = config.mouse.or(state.mouse).unwrap_or(true);
        let sidebar_visible = config.sidebar.or(state.sidebar).unwrap_or(true);
        let sidebar_width = state.sidebar_width.or(theme.props(crate::style::Element::Sidebar).width).unwrap_or(34);
        let sidebar_wrap = config.sidebar_wrap.or(state.sidebar_wrap).unwrap_or(false);
        let sidebar_marks = config.sidebar_marks.or(state.sidebar_marks).unwrap_or(true);
        let reading_time = config.reading_time.or(state.reading_time).unwrap_or(true);
        let default_width = config.width;
        let images_on = images.enabled();
        let mut app = App {
            loaded: Box::new(config.clone()),
            book,
            config,
            state,
            theme,
            keymap,
            images,
            covers: Default::default(),
            before_preview: None,
            schemes: Vec::new(),
            lib_index: Vec::new(),
            lib_total: None,
            lib_done: 0,
            pending_goto: None,
            pending_note: None,
            pending_picker: None,
            book_back: Vec::new(),
            math_failed: false,
            index: Index::default(),
            tx,
            page,
            layout: Layout::default(),
            layout_dirty: true,
            folded: HashMap::new(),
            toggled: HashMap::new(),
            top: 0,
            cursor: 0,
            hscroll: HashMap::new(),
            width: 80,
            geo: Geo::default(),
            mode: Mode::Normal,
            focus: Focus::Text,
            pending: Vec::new(),
            count: None,
            search: None,
            jumps: Vec::new(),
            jump_idx: 0,
            toast: None,
            selected_link: None,
            screen_links: Vec::new(),
            sidebar_visible,
            sidebar_width,
            sidebar_sel: 0,
            sidebar_scroll: 0,
            sidebar_kept: None,
            sidebar_scrolled: false,
            sidebar_items: Vec::new(),
            sidebar_rows: Vec::new(),
            sidebar_wrap,
            sidebar_marks,
            reading_time,
            page_words: HashMap::new(),
            speech: None,
            default_width,
            term: None,
            term_visible: false,
            term_ratio: 0.4,
            send_to: None,
            tmux_pane: None,
            pending_send: None,
            mouse,
            mouse_changed: false,
            images_on,
            quit: false,
            last_scroll: Instant::now() - Duration::from_secs(1),
            drag: None,
            anim: None,
            needs_clear: false,
            total_pages_loaded: 0,
            image_spots: Vec::new(),
            book_gen: 0,
            opening: None,
            opening_id: 0,
            startup: None,
            fatal: None,
        };
        let chapter = app.book.label(&app.page.href);
        let p = app.page.clone();
        app.index.add(&p, &chapter);
        match start {
            Some((href, anchor)) => app.goto(&href, anchor.as_deref(), false),
            None => {
                if let Some(loc) = resume {
                    app.goto_location(&loc, false);
                }
            }
        }
        app.mark_visited();
        app
    }

    // ---------------------------------------------------------------- geometry

    pub fn compute_geo(&mut self, frame: Rect) {
        let mut g = Geo { frame, ..Default::default() };
        let status = Rect { x: frame.x, y: frame.y + frame.height.saturating_sub(1), width: frame.width, height: 1 };
        g.status = status;
        let mut body = Rect { height: frame.height.saturating_sub(1), ..frame };
        // Sidebar: beside the text if there's room, otherwise on top of it
        if self.sidebar_visible {
            let w = self.sidebar_width.min(frame.width.saturating_sub(20)).max(16);
            if frame.width >= 100 {
                g.sidebar = Some(Rect { x: body.x, y: body.y, width: w, height: body.height });
                body.x += w;
                body.width -= w;
            } else if self.focus == Focus::Sidebar {
                g.sidebar = Some(Rect { x: body.x, y: body.y, width: w.min(body.width), height: body.height });
                g.sidebar_overlay = true;
            }
        }
        if self.term_visible && self.term.is_some() {
            let right = match self.config.terminal_position.as_str() {
                "right" => true,
                "bottom" => false,
                _ => body.width >= 170,
            };
            if right {
                let w = ((body.width as f32) * self.term_ratio).round() as u16;
                let w = w.clamp(20, body.width.saturating_sub(40).max(20));
                g.term = Some(Rect { x: body.x + body.width - w, y: body.y, width: w, height: body.height });
                body.width -= w;
            } else {
                let h = ((body.height as f32) * self.term_ratio).round() as u16;
                let h = h.clamp(5, body.height.saturating_sub(6).max(5));
                g.term = Some(Rect { x: body.x, y: body.y + body.height - h, width: body.width, height: h });
                body.height -= h;
            }
        }
        g.main = body;
        let avail = body.width.saturating_sub(4) as usize;
        let text_w = self.config.width.min(avail).max(20.min(avail)) as u16;
        let x = body.x + (body.width.saturating_sub(text_w + 1)) / 2;
        g.text = Rect { x, y: body.y, width: text_w, height: body.height };
        if body.width > 2 {
            g.scrollbar = Some(Rect { x: body.x + body.width - 1, y: body.y, width: 1, height: body.height });
        }
        if text_w as usize != self.width {
            self.width = text_w as usize;
            self.layout_dirty = true;
        }
        self.geo = g;
    }

    pub fn view_h(&self) -> usize {
        (self.geo.text.height as usize).max(1)
    }

    // ---------------------------------------------------------------- layout

    pub fn ensure_layout(&mut self) {
        if !self.layout_dirty {
            return;
        }
        let keep_top = self.location_of(self.top);
        let keep_cursor = self.location_of(self.cursor);
        let empty = HashSet::new();
        let folded = self.folded.get(&self.page.href).unwrap_or(&empty);
        let toggled = self.toggled.get(&self.page.href).unwrap_or(&empty);
        let images = &self.images;
        let size = |s: &str| images.dims(s);
        // Display math as images, with a protocol that shows real pixels
        let math_on = cfg!(feature = "math")
            && self.images_on
            && self
                .images
                .picker
                .as_ref()
                .is_some_and(|p| !matches!(p.protocol_type(), ratatui_image::picker::ProtocolType::Halfblocks));
        let sixel = self
            .images
            .picker
            .as_ref()
            .is_some_and(|p| matches!(p.protocol_type(), ratatui_image::picker::ProtocolType::Sixel));
        let cell = self.images.picker.as_ref().map(|p| (p.font_size().width, p.font_size().height)).unwrap_or((10, 20));
        let (fg, bg) = (self.theme.text_rgb(), self.theme.bg_rgb());
        // Sixel has no transparency: the formula gets the background
        let math_src = move |tex: &str| crate::images::math_src(tex, fg, sixel.then_some(bg), cell);
        let opts = Options {
            width: self.width.max(20),
            folded,
            toggled,
            fold_output_after: self.config.fold_output_after,
            images: self.images_on,
            image_size: &size,
            cell_aspect: images.cell_aspect(),
            max_image_rows: self.config.max_image_rows.min(self.view_h().saturating_sub(2)).max(4),
            buttons: true,
            theme: &self.theme,
            math: if math_on { Some(&math_src) } else { None },
            cell_px: cell,
            unicode_math: true,
        };
        let had = !self.layout.lines.is_empty() && self.layout.width > 0;
        self.layout = layout::layout(&self.page, &opts);
        self.layout_dirty = false;
        // The formulas that aren't drawn yet: they show as TeX until they are
        for src in self.layout.math.clone() {
            self.images.request(&src, &self.tx, Msg::Image);
        }
        if had {
            self.top = self.line_of(&keep_top);
            self.cursor = self.line_of(&keep_cursor);
        }
        self.refresh_search();
        self.clamp();
        self.build_sidebar();
    }

    pub fn location_of(&self, line: usize) -> Location {
        let l = self.layout.lines.get(line.min(self.layout.lines.len().saturating_sub(1)));
        match l {
            Some(l) => {
                let first = self.layout.units.get(&l.unit).copied().unwrap_or(line);
                Location { page: self.page.href.clone(), unit: l.unit, offset: line.saturating_sub(first) }
            }
            None => Location { page: self.page.href.clone(), unit: 0, offset: 0 },
        }
    }

    pub fn line_of(&self, loc: &Location) -> usize {
        if let Some(first) = self.layout.units.get(&loc.unit) {
            let mut l = *first;
            let mut n = 0;
            while n < loc.offset && l + 1 < self.layout.lines.len() && self.layout.lines[l + 1].unit == loc.unit {
                l += 1;
                n += 1;
            }
            return l;
        }
        // The unit is folded away: find the nearest earlier one
        let mut best = 0;
        for (u, line) in &self.layout.units {
            if *u <= loc.unit && *line >= best {
                best = *line;
            }
        }
        best
    }

    pub fn clamp(&mut self) {
        let n = self.layout.lines.len();
        if n == 0 {
            self.cursor = 0;
            self.top = 0;
            return;
        }
        self.cursor = self.cursor.min(n - 1);
        let h = self.view_h();
        let so = self.config.scrolloff.min(h.saturating_sub(1) / 2);
        if self.cursor < self.top + so {
            self.top = self.cursor.saturating_sub(so);
        }
        if self.cursor + so >= self.top + h {
            self.top = (self.cursor + so + 1).saturating_sub(h);
        }
        self.top = self.top.min(n.saturating_sub(h));
    }

    /// Scroll the view; the cursor stays on screen
    fn scroll_by(&mut self, delta: isize) {
        let n = self.layout.lines.len();
        let h = self.view_h();
        let max_top = n.saturating_sub(h);
        let new_top = (self.top as isize + delta).clamp(0, max_top as isize) as usize;
        self.top = new_top;
        let so = self.config.scrolloff.min(h.saturating_sub(1) / 2);
        if self.cursor < self.top + so {
            self.cursor = (self.top + so).min(n.saturating_sub(1));
        }
        if self.cursor + so >= self.top + h {
            self.cursor = (self.top + h).saturating_sub(so + 1);
        }
        if self.top == 0 && delta < 0 {
            self.cursor = self.cursor.min(self.top + h.saturating_sub(1));
        }
        self.last_scroll = Instant::now();
    }

    fn move_cursor(&mut self, delta: isize) {
        let n = self.layout.lines.len() as isize;
        self.cursor = (self.cursor as isize + delta).clamp(0, (n - 1).max(0)) as usize;
        self.clamp();
        self.last_scroll = Instant::now();
    }

    fn page_move(&mut self, delta: isize) {
        let before = self.top;
        if self.config.smooth_scroll {
            self.scroll_by(delta);
            self.move_cursor(delta);
            let after = self.top;
            self.top = before;
            self.anim = Some((before, after, Instant::now()));
        } else {
            self.scroll_by(delta);
            let h = self.view_h() as isize;
            if delta.abs() < h {
                self.move_cursor(delta);
            }
        }
    }

    pub fn tick_anim(&mut self) -> bool {
        if let Some((from, to, start)) = self.anim {
            let t = start.elapsed().as_secs_f32() / 0.12;
            if t >= 1.0 {
                self.top = to;
                self.anim = None;
            } else {
                let e = 1.0 - (1.0 - t).powi(3);
                self.top = (from as f32 + (to as f32 - from as f32) * e).round() as usize;
            }
            return true;
        }
        false
    }

    // ---------------------------------------------------------------- navigation

    pub fn here(&self) -> Location {
        self.location_of(self.cursor)
    }

    fn push_jump(&mut self) {
        let here = self.here();
        self.jumps.truncate(self.jump_idx);
        if self.jumps.last() != Some(&here) {
            self.jumps.push(here);
        }
        self.jump_idx = self.jumps.len();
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

    fn mark_visited(&mut self) {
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

    fn back(&mut self) {
        if self.jump_idx == 0 {
            // Back to the book we came from (it opens where we were)
            if let Some(location) = self.book_back.pop() {
                self.open_book(&location);
                return;
            }
            self.toast("Nothing to go back to");
            return;
        }
        if self.jump_idx == self.jumps.len() {
            let here = self.here();
            self.jumps.push(here);
        }
        self.jump_idx -= 1;
        let loc = self.jumps[self.jump_idx].clone();
        self.goto_location(&loc, false);
    }

    fn forward(&mut self) {
        if self.jump_idx + 1 >= self.jumps.len() {
            self.toast("Nothing to go forward to");
            return;
        }
        self.jump_idx += 1;
        let loc = self.jumps[self.jump_idx].clone();
        self.goto_location(&loc, false);
    }

    /// The outline entry the cursor is in: the last one on this page that
    /// starts at or above it
    fn current_entry(&self) -> Option<usize> {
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
    fn chapter_step(&mut self, delta: isize) {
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

    // ---------------------------------------------------------------- folding

    fn toggle_unit(&mut self, unit: u32) {
        let set = self.toggled.entry(self.page.href.clone()).or_default();
        if !set.remove(&unit) {
            set.insert(unit);
        }
        self.layout_dirty = true;
    }

    fn fold_heading(&mut self, h: usize, want: Option<bool>) {
        let info = &self.layout.headings[h];
        if info.level <= 1 {
            return;
        }
        let unit = info.unit;
        let line = info.line;
        let set = self.folded.entry(self.page.href.clone()).or_default();
        let is = set.contains(&unit);
        let fold = want.unwrap_or(!is);
        if fold {
            set.insert(unit);
        } else {
            set.remove(&unit);
        }
        self.layout_dirty = true;
        self.ensure_layout();
        // Keep the cursor on the heading
        if fold {
            if let Some(hh) = self.layout.headings.iter().find(|x| x.unit == unit) {
                self.cursor = hh.line;
            } else {
                self.cursor = line.min(self.layout.lines.len().saturating_sub(1));
            }
            self.clamp();
        }
    }

    fn fold_at_cursor(&mut self, want: Option<bool>) {
        if let Some(t) = self.layout.target_at(self.cursor) {
            let tg = &self.layout.targets[t];
            let unit = tg.unit;
            match &tg.kind {
                TargetKind::Term { foldable: true, .. }
                | TargetKind::Code { foldable: true, .. }
                | TargetKind::Callout => {
                    self.toggle_unit(unit);
                    self.ensure_layout();
                    if let Some(l) = self.layout.units.get(&unit) {
                        if self.cursor < *l || matches!(want, Some(true)) {
                            self.cursor = *l;
                        }
                    }
                    self.clamp();
                    return;
                }
                TargetKind::Heading => {
                    if let Some(h) = self.layout.headings.iter().position(|h| h.unit == unit) {
                        self.fold_heading(h, want);
                        return;
                    }
                }
                _ => {}
            }
        }
        // The section the cursor is in
        let mut h = self.layout.heading_at(self.cursor);
        while let Some(i) = h {
            if self.layout.headings[i].level >= 2 {
                break;
            }
            h = None;
        }
        match h {
            Some(i) => self.fold_heading(i, want),
            None => self.toast("Nothing to fold here"),
        }
    }

    fn fold_all(&mut self, fold: bool) {
        let set = self.folded.entry(self.page.href.clone()).or_default();
        set.clear();
        if fold {
            for h in &self.layout.headings {
                if h.level == 2 {
                    set.insert(h.unit);
                }
            }
        } else {
            self.toggled.remove(&self.page.href);
        }
        self.layout_dirty = true;
        self.ensure_layout();
    }

    // ---------------------------------------------------------------- search

    pub fn refresh_search(&mut self) {
        let Some(s) = &self.search else { return };
        let pat = s.pattern.clone();
        let hits = self.find_hits(&pat);
        self.search = Some(SearchState { pattern: pat, hits });
    }

    fn find_hits(&self, pattern: &str) -> Vec<(usize, usize, usize)> {
        if pattern.is_empty() {
            return Vec::new();
        }
        let smart = pattern.chars().any(|c| c.is_uppercase());
        let pat = if smart { pattern.to_string() } else { pattern.to_lowercase() };
        let mut hits = Vec::new();
        for (i, line) in self.layout.lines.iter().enumerate() {
            let text = line.text();
            let hay = if smart { text.clone() } else { text.to_lowercase() };
            if hay.len() != text.len() {
                // Lowercasing changed byte offsets; fall back to a char search
                let tl: Vec<char> = text.chars().flat_map(|c| c.to_lowercase().next()).collect();
                let pl: Vec<char> = pat.chars().collect();
                if pl.is_empty() || tl.len() < pl.len() {
                    continue;
                }
                for s in 0..=(tl.len() - pl.len()) {
                    if tl[s..s + pl.len()] == pl[..] {
                        let pre: String = text.chars().take(s).collect();
                        let m: String = text.chars().skip(s).take(pl.len()).collect();
                        let c0 = pre.width();
                        hits.push((i, c0, c0 + m.width()));
                    }
                }
                continue;
            }
            let mut start = 0;
            while let Some(p) = hay[start..].find(&pat) {
                let b = start + p;
                let c0 = text[..b].width();
                let c1 = c0 + text[b..b + pat.len()].width();
                hits.push((i, c0, c1));
                start = b + pat.len().max(1);
            }
        }
        hits
    }

    fn search_jump(&mut self, forward: bool, include_current: bool) {
        let Some(s) = &self.search else {
            self.toast("No search yet (press /)");
            return;
        };
        if s.hits.is_empty() {
            self.toast(format!("Not found: {}", s.pattern));
            return;
        }
        let cur = self.cursor;
        let hit = if forward {
            s.hits.iter().find(|h| if include_current { h.0 >= cur } else { h.0 > cur }).or(s.hits.first())
        } else {
            s.hits.iter().rev().find(|h| h.0 < cur).or(s.hits.last())
        };
        if let Some(h) = hit.copied() {
            let h = &h;
            let wrapped = if forward { h.0 < cur } else { h.0 > cur };
            let line = h.0;
            let n = s.hits.iter().position(|x| x == h).unwrap_or(0) + 1;
            let total = s.hits.len();
            self.cursor = line;
            self.clamp();
            self.ensure_visible_hscroll(h.1, h.2);
            self.toast(format!("{}{n}/{total}", if wrapped { "Wrapped · " } else { "" }));
        }
    }

    fn ensure_visible_hscroll(&mut self, c0: usize, c1: usize) {
        let Some(t) = self.wide_block_at(self.cursor) else { return };
        let Some(l) = self.layout.lines.get(self.cursor) else { return };
        let w = self.width;
        let unit = self.layout.targets[t].unit;
        let cur = self.hscroll.get(&unit).copied().unwrap_or(0);
        let max = self.max_hscroll(t);
        let new = if c1 > cur + w {
            c1.saturating_sub(w) + 4
        } else if c0 < cur + l.prefix_w {
            c0.saturating_sub(l.prefix_w + 4)
        } else {
            cur
        };
        self.hscroll.insert(unit, new.min(max));
    }

    /// The block (code, output, a table) at a line, if it's wider than the text
    pub fn wide_block_at(&self, line: usize) -> Option<usize> {
        let t = self.layout.lines.get(line)?.target?;
        let tg = self.layout.targets.get(t)?;
        let wide = matches!(tg.kind, TargetKind::Code { .. } | TargetKind::Term { .. } | TargetKind::Table { .. });
        (wide && self.max_hscroll(t) > 0).then_some(t)
    }

    /// How far a block can scroll: its widest line beyond the text
    pub fn max_hscroll(&self, t: usize) -> usize {
        let tg = &self.layout.targets[t];
        let w = self.width;
        (tg.start..tg.end.min(self.layout.lines.len()))
            .map(|i| &self.layout.lines[i])
            .filter(|l| l.nowrap && l.edge.is_none())
            .map(|l| l.width().saturating_sub(w))
            .max()
            .unwrap_or(0)
    }

    /// How far a line is scrolled sideways: by its block, and never the
    /// top and bottom lines of a code block (its language and buttons stay)
    pub fn hscroll_of(&self, line: usize) -> usize {
        let Some(l) = self.layout.lines.get(line) else { return 0 };
        if !l.nowrap || l.edge.is_some() {
            return 0;
        }
        l.target.and_then(|t| self.layout.targets.get(t)).and_then(|t| self.hscroll.get(&t.unit)).copied().unwrap_or(0)
    }

    /// Scroll the block at a line sideways
    fn scroll_block(&mut self, line: usize, delta: isize) -> bool {
        let Some(t) = self.wide_block_at(line) else { return false };
        let unit = self.layout.targets[t].unit;
        let max = self.max_hscroll(t);
        let cur = self.hscroll.get(&unit).copied().unwrap_or(0) as isize;
        let new = (cur + delta).clamp(0, max as isize) as usize;
        self.hscroll.insert(unit, new);
        true
    }

    fn word_at_cursor(&self) -> Option<String> {
        let text = self.layout.lines.get(self.cursor)?.text();
        text.split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_')
            .filter(|w| w.chars().count() > 2)
            .max_by_key(|w| w.len())
            .map(String::from)
    }

    // ---------------------------------------------------------------- copying and sending

    fn target_at_cursor(&self) -> Option<usize> {
        self.layout.target_at(self.cursor)
    }

    pub fn copy(&mut self, text: &str, what: &str) {
        if text.is_empty() {
            self.toast(format!("No {what} here"));
            return;
        }
        let how = clipboard::copy(text, self.config.clipboard);
        let n = text.lines().count();
        self.toast(format!("Copied {what} ({n} line{}) to the {how}", if n == 1 { "" } else { "s" }));
    }

    fn target_text(&self, t: usize, which: char) -> (String, &'static str) {
        match &self.layout.targets[t].kind {
            TargetKind::Term { commands, output, transcript, .. } => match which {
                'o' => (output.clone(), "output"),
                'b' => (transcript.clone(), "block"),
                _ => (commands.clone(), "commands"),
            },
            TargetKind::Code { text, .. } => (text.clone(), "code"),
            TargetKind::Table { tsv } => (tsv.clone(), "table"),
            TargetKind::Math { tex, .. } => (tex.clone(), "TeX"),
            TargetKind::Figure { src, caption } => {
                if which == 'b' {
                    (caption.clone(), "caption")
                } else {
                    (src.clone(), "image path")
                }
            }
            _ => {
                let tg = &self.layout.targets[t];
                (self.lines_text(tg.start, tg.end.saturating_sub(1)), "text")
            }
        }
    }

    pub fn lines_text(&self, a: usize, b: usize) -> String {
        let (a, b) = (a.min(b), a.max(b));
        let mut out = Vec::new();
        for l in self.layout.lines.get(a..=b.min(self.layout.lines.len().saturating_sub(1))).unwrap_or(&[]) {
            let t: String =
                l.segs.iter().filter(|s| s.role != crate::theme::Role::Button).map(|s| s.text.as_str()).collect();
            // Drop the prefix (bars, list indent)
            let mut w = 0;
            let mut skip = 0;
            for (i, ch) in t.char_indices() {
                if w >= l.prefix_w {
                    skip = i;
                    break;
                }
                w += unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
                skip = i + ch.len_utf8();
            }
            let rest = &t[skip.min(t.len())..];
            // Code blocks have one column of padding
            let rest = if l.fill.is_some() { rest.strip_prefix(' ').unwrap_or(rest) } else { rest };
            out.push(rest.trim_end().to_string());
        }
        out.join("\n").trim_matches('\n').to_string()
    }

    fn yank_cursor(&mut self, which: char) {
        if which == 'y' {
            let t = self.lines_text(self.cursor, self.cursor);
            self.copy(t.trim(), "line");
            return;
        }
        match self.target_at_cursor() {
            Some(t) if !matches!(self.layout.targets[t].kind, TargetKind::Heading | TargetKind::Callout) => {
                let (text, what) = self.target_text(t, which);
                self.copy(&text, what);
            }
            _ => self.toast("The cursor isn't on a code block (Y shows labels)"),
        }
    }

    fn command_text(&self, t: usize) -> Option<String> {
        match &self.layout.targets[t].kind {
            TargetKind::Term { commands, .. } if !commands.is_empty() => Some(commands.clone()),
            TargetKind::Code { text, .. } => Some(text.clone()),
            _ => None,
        }
    }

    pub fn send_target(&mut self, t: usize, run: bool) {
        match self.command_text(t) {
            Some(text) => self.send(text, run),
            None => self.toast("That block has no commands"),
        }
    }

    pub fn resolved_send_to(&self) -> SendTo {
        match self.send_to.unwrap_or(self.config.send) {
            SendTo::Auto => {
                if tmux::inside() {
                    SendTo::Tmux
                } else {
                    SendTo::Terminal
                }
            }
            s => s,
        }
    }

    pub fn send(&mut self, text: String, run: bool) {
        match self.resolved_send_to() {
            SendTo::Clipboard | SendTo::Auto => self.copy(&text, "commands"),
            SendTo::Tmux => {
                let pane = match &self.tmux_pane {
                    Some(p) if tmux::exists(p) => Some(p.clone()),
                    _ => tmux::default_pane(),
                };
                let pane = match pane {
                    Some(p) => Some(p),
                    None => {
                        let p = tmux::split();
                        if p.is_some() {
                            self.toast("Opened a tmux pane for the commands");
                        }
                        p
                    }
                };
                match pane {
                    Some(p) => {
                        if tmux::send(&p, &text, run) {
                            self.toast(format!("{} to tmux pane {p}", if run { "Ran" } else { "Sent" }));
                        } else {
                            self.toast("Couldn't send to tmux");
                        }
                        self.tmux_pane = Some(p);
                    }
                    None => self.toast("No tmux pane to send to"),
                }
            }
            SendTo::Terminal => {
                if self.term.as_ref().is_none_or(|t| t.exited) {
                    self.pending_send = Some((text, run));
                    self.start_terminal();
                    return;
                }
                self.term_visible = true;
                if let Some(t) = self.term.as_mut() {
                    t.send_text(&text, run);
                }
                self.toast(if run {
                    "Ran it in the terminal"
                } else {
                    "Typed it in the terminal (press Enter there to run it)"
                });
            }
        }
    }

    /// The Docker image with the tools for the book you're reading
    fn toolbox_image(&self) -> Option<String> {
        if let Some(i) = &self.config.docker_image {
            return Some(i.clone());
        }
        let c = crate::cli::companion()?;
        let key = self.book.source.key();
        let ours = key == c.key || key == c.url || self.book.info.site_url.as_deref() == Some(c.url);
        if ours {
            c.docker_image.map(String::from)
        } else {
            None
        }
    }

    fn docker_available() -> bool {
        std::process::Command::new("docker")
            .args(["info", "--format", "{{.ServerVersion}}"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    pub fn start_terminal(&mut self) {
        let image = self.toolbox_image();
        let run_in =
            if in_toolbox() || image.is_none() { Some(RunIn::Local) } else { self.config.run_in.or(self.state.run_in) };
        let run_in = match run_in {
            Some(r) => r,
            None => {
                if Self::docker_available() {
                    self.mode = Mode::Dialog(Dialog {
                        title: "Where should commands run?".into(),
                        lines: vec![
                            "The book's commands expect the tools in the Data Science Toolbox.".into(),
                            "Your choice is saved; change it later with :run docker or :run local.".into(),
                        ],
                        options: vec![
                            (
                                format!("In the book's Docker image ({})", image.clone().unwrap_or_default()),
                                PickAction::RunIn(RunIn::Docker),
                            ),
                            ("On this machine".into(), PickAction::RunIn(RunIn::Local)),
                        ],
                        selected: 0,
                    });
                    return;
                }
                RunIn::Local
            }
        };
        self.spawn_terminal(run_in);
    }

    pub fn spawn_terminal(&mut self, run_in: RunIn) {
        let shell =
            self.config.shell.clone().or_else(|| std::env::var("SHELL").ok()).unwrap_or_else(|| "/bin/sh".into());
        let (argv, title) = match run_in {
            RunIn::Docker => {
                let cwd = std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_else(|_| ".".into());
                (
                    vec![
                        "docker".into(),
                        "run".into(),
                        "--rm".into(),
                        "-it".into(),
                        "-v".into(),
                        format!("{cwd}:/data"),
                        self.toolbox_image().unwrap_or_default(),
                    ],
                    format!("Docker: {}", self.toolbox_image().unwrap_or_default()),
                )
            }
            RunIn::Local => (vec![shell.clone()], shell),
        };
        self.term_visible = true;
        self.compute_geo(self.geo.frame);
        let area = self.geo.term.unwrap_or(Rect { x: 0, y: 0, width: 80, height: 12 });
        let (cols, rows) = (area.width.saturating_sub(2).max(10), area.height.saturating_sub(2).max(3));
        match TermPane::spawn(&argv, title, cols, rows, self.tx.clone(), Msg::Pty) {
            Ok(t) => {
                self.term = Some(t);
                self.focus = Focus::Text;
                if let Some((text, run)) = self.pending_send.take() {
                    // Give the shell a moment to start
                    let tx = self.tx.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_millis(if run_in == RunIn::Docker { 1500 } else { 400 }));
                        let _ = tx.send(Msg::Paste(format!("\u{0}send:{}:{}", if run { 1 } else { 0 }, text)));
                    });
                }
                self.toast("Terminal opened (Ctrl-w w switches to it)");
            }
            Err(e) => {
                self.term_visible = false;
                self.toast(format!("Can't start {}: {e}", argv[0]));
            }
        }
    }

    fn toggle_terminal(&mut self) {
        if self.term.as_ref().is_some_and(|t| !t.exited) {
            self.term_visible = !self.term_visible;
            if !self.term_visible && self.focus == Focus::Terminal {
                self.focus = Focus::Text;
            }
        } else {
            self.start_terminal();
        }
    }

    // ---------------------------------------------------------------- hints

    fn start_hints(&mut self, purpose: HintPurpose) {
        let mut labels = Vec::new();
        match purpose {
            HintPurpose::OpenLink | HintPurpose::CopyUrl => {
                let mut seen = HashSet::new();
                let links: Vec<ScreenLink> = self.screen_links.clone();
                let names = hint_labels(links.len());
                for (sl, name) in links.iter().zip(names) {
                    if purpose == HintPurpose::CopyUrl && !seen.insert(sl.link) {
                        continue;
                    }
                    labels.push(HintLabel { label: name, x: sl.x0, y: sl.y, payload: HintPayload::Link(sl.link) });
                }
            }
            HintPurpose::Copy | HintPurpose::Send { .. } => {
                let h = self.view_h();
                let mut vis = Vec::new();
                for (i, t) in self.layout.targets.iter().enumerate() {
                    let wanted = match &t.kind {
                        TargetKind::Term { commands, .. } => !commands.is_empty(),
                        TargetKind::Code { .. } => true,
                        TargetKind::Table { .. } => purpose == HintPurpose::Copy,
                        _ => false,
                    };
                    if wanted && t.end > self.top && t.start < self.top + h {
                        vis.push(i);
                    }
                }
                let names = hint_labels(vis.len());
                for (t, name) in vis.into_iter().zip(names) {
                    let tg = &self.layout.targets[t];
                    let line = tg.start.max(self.top);
                    let y = self.geo.text.y + (line - self.top) as u16;
                    labels.push(HintLabel { label: name, x: self.geo.text.x, y, payload: HintPayload::Target(t) });
                }
            }
        }
        if labels.is_empty() {
            self.toast(match purpose {
                HintPurpose::OpenLink | HintPurpose::CopyUrl => "No links on screen",
                _ => "No code blocks on screen",
            });
            return;
        }
        if labels.len() == 1 {
            let p = labels[0].payload.clone();
            self.do_hint(purpose, p);
            return;
        }
        self.mode = Mode::Hints(Hints { purpose, labels, typed: String::new() });
    }

    fn do_hint(&mut self, purpose: HintPurpose, payload: HintPayload) {
        match (purpose, payload) {
            (HintPurpose::OpenLink, HintPayload::Link(l)) => {
                let link = self.page.links[l].clone();
                self.follow(&link);
            }
            (HintPurpose::CopyUrl, HintPayload::Link(l)) => {
                let link = self.page.links[l].clone();
                let url = match &link.target {
                    Target::External(u) => u.clone(),
                    Target::Internal { .. } | Target::File(_) | Target::Footnote(_) => {
                        self.book.source.web_url(&link.href).unwrap_or(link.href.clone())
                    }
                };
                self.copy(&url, "URL");
            }
            (HintPurpose::Copy, HintPayload::Target(t)) => {
                let (text, what) = self.target_text(t, 'c');
                self.copy(&text, what);
            }
            (HintPurpose::Send { run }, HintPayload::Target(t)) => self.send_target(t, run),
            _ => {}
        }
    }

    // ---------------------------------------------------------------- popups

    fn popup_width(&self) -> usize {
        (self.geo.main.width as usize).saturating_sub(8).clamp(30, 76)
    }

    fn popup_layout(&self, page: &Page, width: usize) -> Layout {
        let none = HashSet::new();
        let size = |_: &str| None;
        let opts = Options {
            width,
            folded: &none,
            toggled: &none,
            fold_output_after: 0,
            images: false,
            image_size: &size,
            cell_aspect: 2.0,
            max_image_rows: 1,
            buttons: false,
            theme: &self.theme,
            math: None,
            cell_px: (10, 20),
            unicode_math: true,
        };
        layout::layout(page, &opts)
    }

    pub fn show_footnote(&mut self, id: &str) {
        let Some(f) = self.page.footnotes.iter().find(|f| f.id == id).cloned() else {
            self.toast(format!("Footnote {id} not found"));
            return;
        };
        let page = Page {
            href: self.page.href.clone(),
            title: String::new(),
            blocks: f.blocks.clone(),
            footnotes: Vec::new(),
            links: self.page.links.clone(),
            palettes: Vec::new(),
            macros: self.page.macros.clone(),
        };
        let w = self.popup_width();
        let mut lay = self.popup_layout(&page, w);
        trim_layout(&mut lay);
        self.mode = Mode::Popup(Popup {
            title: format!(" Footnote {} ", f.label),
            layout: lay,
            page: Arc::new(page),
            scroll: 0,
            hscroll: 0,
            goto: Some((self.page.href.clone(), Some(f.id.clone()))),
            wide: false,
        });
    }

    fn peek_link(&mut self, link: &Link) {
        match &link.target {
            Target::Footnote(id) => self.show_footnote(&id.clone()),
            Target::Internal { page, anchor } => {
                let Some(p) = self.book.page(page) else { return };
                let w = self.popup_width();
                let lay = self.popup_layout(&p, w);
                let start = anchor.as_ref().and_then(|a| lay.anchors.get(a).copied()).unwrap_or(0);
                let end = (start + 14).min(lay.lines.len());
                let mut sub = Layout { width: lay.width, ..Default::default() };
                sub.lines = lay.lines[start..end].to_vec();
                for l in &mut sub.lines {
                    l.target = None;
                    l.image = None;
                    l.heading = None;
                }
                trim_layout(&mut sub);
                let title = format!(" {} ", self.book.label(page));
                self.mode = Mode::Popup(Popup {
                    title,
                    layout: sub,
                    page: p,
                    scroll: 0,
                    hscroll: 0,
                    goto: Some((page.clone(), anchor.clone())),
                    wide: false,
                });
            }
            Target::External(u) | Target::File(u) => self.toast(u.clone()),
        }
    }

    fn links_on_line(&self, line: usize) -> Vec<usize> {
        let mut v = Vec::new();
        if let Some(l) = self.layout.lines.get(line) {
            for s in &l.segs {
                if let Some(k) = s.link {
                    if !v.contains(&k) {
                        v.push(k);
                    }
                }
            }
        }
        v
    }

    fn peek(&mut self) {
        let link = match self.selected_link {
            Some((line, l)) if line >= self.top && line < self.top + self.view_h() => Some(l),
            _ => {
                let ls = self.links_on_line(self.cursor);
                ls.iter()
                    .copied()
                    .find(|l| matches!(self.page.links[*l].target, Target::Footnote(_)))
                    .or_else(|| {
                        ls.iter().copied().find(|l| matches!(self.page.links[*l].target, Target::Internal { .. }))
                    })
                    .or(ls.first().copied())
            }
        };
        match link {
            Some(l) => {
                let link = self.page.links[l].clone();
                self.peek_link(&link);
            }
            None => self.toast("No footnote or reference on this line"),
        }
    }

    fn open_at_cursor(&mut self) {
        if let Some((line, l)) = self.selected_link {
            if line >= self.top && line < self.top + self.view_h() {
                let link = self.page.links[l].clone();
                self.follow(&link);
                return;
            }
        }
        if let Some(t) = self.target_at_cursor() {
            match self.layout.targets[t].kind.clone() {
                TargetKind::Figure { src, .. } => {
                    if self.images.enabled() {
                        self.images.request(&src, &self.tx, Msg::Image);
                        self.mode = Mode::Image { src };
                    } else {
                        self.open_file(&src);
                    }
                    return;
                }
                TargetKind::Table { .. } => {
                    self.show_table(t);
                    return;
                }
                TargetKind::Math { src: Some(src), .. } if self.images.decoded(&src).is_some() => {
                    self.mode = Mode::Image { src };
                    return;
                }
                TargetKind::Callout
                | TargetKind::Heading
                | TargetKind::Term { foldable: true, .. }
                | TargetKind::Code { foldable: true, .. } => {
                    let links = self.links_on_line(self.cursor);
                    if links.is_empty() {
                        self.fold_at_cursor(None);
                        return;
                    }
                }
                _ => {}
            }
        }
        let links = self.links_on_line(self.cursor);
        match links.len() {
            0 => self.toast("Nothing to open here (f shows labels for links)"),
            1 => {
                let link = self.page.links[links[0]].clone();
                self.follow(&link);
            }
            _ => {
                self.start_hints(HintPurpose::OpenLink);
                if let Mode::Hints(h) = &mut self.mode {
                    let y = self.geo.text.y + (self.cursor.saturating_sub(self.top)) as u16;
                    h.labels.retain(|l| l.y == y);
                    let names = hint_labels(h.labels.len());
                    for (l, n) in h.labels.iter_mut().zip(names) {
                        l.label = n;
                    }
                }
            }
        }
    }

    fn open_file(&mut self, path: &str) {
        match self.book.source.local_path(path) {
            Some(p) => {
                let _ = open::that_detached(&p);
                self.toast(format!("Opened {path}"));
            }
            None => self.toast(format!("Can't open {path}")),
        }
    }

    fn show_table(&mut self, t: usize) {
        let tg = &self.layout.targets[t];
        let unit = tg.unit;
        // Lay the page out wide, and take the table from it
        let lay = search::flat_layout(&self.page);
        let Some(tt) = lay.targets.iter().find(|x| x.unit == unit) else { return };
        let mut sub = Layout { width: lay.width, ..Default::default() };
        sub.lines = lay.lines[tt.start..tt.end].to_vec();
        for l in &mut sub.lines {
            l.target = None;
            l.prefix_w = 0;
            l.nowrap = true;
        }
        self.mode = Mode::Popup(Popup {
            title: " Table (h/l scroll, yt copies) ".into(),
            layout: sub,
            page: self.page.clone(),
            scroll: 0,
            hscroll: 0,
            goto: None,
            wide: true,
        });
    }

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
    fn start_lib_index(&mut self) {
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
    fn open_man(&mut self, spec: &str) {
        if crate::man::find(&crate::man::parse_spec(spec).0, crate::man::parse_spec(spec).1.as_deref()).is_none() {
            self.toast(format!("No man page for {spec}"));
            return;
        }
        if self.book.source.key() != crate::man::PREFIX {
            self.remember_book();
        }
        self.open_book(&format!("{}{spec}", crate::man::PREFIX));
    }

    /// `gm`: the man page of a word on this line (a tool's name)
    fn man_at_cursor(&mut self) {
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
    fn open_tldr(&mut self, name: &str) {
        if crate::tldr::find(name).is_none() && crate::tldr::fetch(name).is_none() {
            self.toast(format!("No tldr page for {name}"));
            return;
        }
        if self.book.source.key() != crate::tldr::PREFIX {
            self.remember_book();
        }
        self.open_book(&format!("{}{}", crate::tldr::PREFIX, crate::tldr::normalize(name)));
    }

    /// `gK`: a word on this line in the API docs that fit; the words before
    /// a `(` first
    fn doc_at_cursor(&mut self) {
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
    fn fitting_doc(&self) -> Option<String> {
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
        lang.and_then(|l| have.iter().find(|(s, _)| base(s) == l).map(|(s, _)| s.clone()))
            .or_else(|| self.state.last_doc.clone().filter(|d| have.iter().any(|(s, _)| s == d)))
            .or_else(|| (have.len() == 1).then(|| have[0].0.clone()))
    }

    /// Look up the first of `names` that's an entry in a doc: one match
    /// opens it, several are a picker
    fn doc_lookup(&mut self, names: &[String], doc: Option<String>) {
        self.doc_lookup_with(names, doc, true)
    }

    /// `starting`: also entries that only start with a name
    fn doc_lookup_with(&mut self, names: &[String], doc: Option<String>, starting: bool) {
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
                self.remember_book();
                self.pending_goto = Some(target);
                self.open_book(&format!("{}{slug}", crate::devdocs::PREFIX));
            }
            return;
        }
        // Several: pick one (in this doc, or after it opens)
        if !here {
            self.remember_book();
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
    fn tldr_at_cursor(&mut self) {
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
    fn units_of(&self, a: usize, b: usize) -> Vec<u32> {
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
    fn highlight(&mut self, a: usize, b: usize, note: Option<String>) {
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
    fn open_highlights(&mut self) {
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
    fn toggle_full_article(&mut self) {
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

    /// Where we are, for `Ctrl-o` after a switch to another book
    fn remember_book(&mut self) {
        let key = self.book.source.key();
        if key == crate::source::NO_BOOK {
            return;
        }
        self.save_state();
        if let Some(location) = self.state.books.get(&key).and_then(|b| b.location.clone()) {
            self.book_back.push(location);
        }
    }

    /// `Space M`: every man page there is (from `apropos`)
    fn open_mans(&mut self) {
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

    // ---------------------------------------------------------------- colors

    /// What `Space c` switches to: terminal → book → scheme (the book's
    /// colors only when it has its own)
    fn next_colors(&self) -> ColorMode {
        match self.theme.mode {
            ColorMode::Terminal if self.theme_needs_palettes() => ColorMode::Book,
            ColorMode::Terminal | ColorMode::Book => ColorMode::Scheme,
            ColorMode::Scheme => ColorMode::Terminal,
        }
    }

    pub fn set_colors(&mut self, mode: ColorMode) {
        self.theme.mode = mode;
        self.state.colors = Some(mode);
        self.needs_clear = true;
        // A style can lay things out differently per mode
        self.layout_dirty = true;
    }

    /// `:reload`: read the style in config.toml again
    fn reload_config(&mut self) {
        let (config, error) = Config::load();
        if let Some(e) = error {
            self.toast(format!("Config error: {e}"));
            return;
        }
        let (sheet, warnings) = config.style_sheet();
        *self.loaded = config.clone();
        self.config.style = config.style;
        self.theme.sheet = std::sync::Arc::new(sheet);
        self.layout_dirty = true;
        self.needs_clear = true;
        self.build_sidebar();
        match warnings.first() {
            Some(w) if warnings.len() > 1 => {
                self.toast(format!("Style: {w} (and {} more: tomes config --check)", warnings.len() - 1))
            }
            Some(w) => self.toast(format!("Style: {w}")),
            None => self.toast("Reloaded the style from config.toml"),
        }
    }

    /// Light or dark. With the terminal's colors the terminal decides the
    /// background, so this switches to the book's colors (or a scheme)
    fn set_dark(&mut self, dark: bool) {
        if self.theme.mode == ColorMode::Terminal {
            let mode = if self.theme_needs_palettes() { ColorMode::Book } else { ColorMode::Scheme };
            self.set_colors(mode);
        }
        self.theme.dark = dark;
        self.state.dark = Some(dark);
        self.needs_clear = true;
        self.layout_dirty = true;
    }

    fn colors_message(&self) -> String {
        let shade = if self.theme.dark { "dark" } else { "light" };
        match self.theme.mode {
            ColorMode::Terminal => "Colors: your terminal's palette (Space c: the next colors)".into(),
            ColorMode::Book => format!("Colors: the book's {shade} palette (Space c: the next colors)"),
            ColorMode::Scheme => {
                format!(
                    "Colors: the scheme {} (Space C: another scheme, Space l: light or dark)",
                    self.theme.scheme_name()
                )
            }
        }
    }

    /// Use a scheme: for dark or light, whichever it is, and switch to it
    fn use_scheme(&mut self, s: &crate::schemes::Scheme) {
        self.theme.set_scheme(&s.name, s.palette);
        if s.dark() {
            self.state.dark_scheme = Some(s.name.clone());
        } else {
            self.state.light_scheme = Some(s.name.clone());
        }
        self.set_colors(ColorMode::Scheme);
        self.theme.dark = s.dark();
        self.state.dark = Some(s.dark());
        self.state.save();
    }

    /// A style preset, and its changes in `[style]` on top (`:style NAME`)
    fn set_style(&mut self, name: &str) -> Result<(), String> {
        let (sheet, warnings) = self.config.style_sheet_with(Some(name), None);
        if let Some(w) = warnings.iter().find(|w| w.line.is_none()) {
            return Err(w.message.clone());
        }
        self.theme.sheet = std::sync::Arc::new(sheet);
        // The style's outline width, unless you dragged its edge
        if self.state.sidebar_width.is_none() {
            self.sidebar_width = self.theme.props(crate::style::Element::Sidebar).width.unwrap_or(34);
        }
        self.layout_dirty = true;
        self.needs_clear = true;
        self.build_sidebar();
        Ok(())
    }

    fn use_style(&mut self, name: &str) {
        match self.set_style(name) {
            Ok(()) => {
                self.state.style = Some(name.to_string());
                self.state.save();
                let configured = self.config.style.contains_key("preset");
                self.toast(if configured {
                    format!("Style: {name} (preset in config.toml chooses the style when tomes starts)")
                } else {
                    format!("Style: {name} (Space S: another style)")
                });
            }
            Err(e) => self.toast(e),
        }
    }

    /// What the toggles popup lists: (action, name, on)
    fn toggles(&self) -> Vec<(Action, &'static str, bool)> {
        vec![
            (Action::ToggleImages, "Images", self.images_on),
            (Action::ToggleMouse, "Mouse", self.mouse),
            (Action::ToggleSidebar, "Outline", self.sidebar_visible),
            (Action::ToggleOutlineWrap, "Outline: wrap long titles", self.sidebar_wrap),
            (Action::ToggleOutlineMarks, "Outline: ✓ after chapters you've read", self.sidebar_marks),
            (Action::ToggleReadingTime, "Reading time in the status line", self.reading_time),
            (Action::ToggleCodeStyle, "Code blocks with a border", self.theme.code_border),
            (Action::ToggleSmoothScroll, "Smooth scrolling", self.config.smooth_scroll),
            (Action::ToggleDark, "Dark", self.theme.dark),
        ]
    }

    /// The settings as they are now, and as `config.toml` had them (`None`:
    /// not there, so the state keeps your choice): (name, now, in the file)
    fn settings(&self) -> Vec<(&'static str, toml::Value, Option<toml::Value>)> {
        use toml::Value::{Boolean as B, Integer as I, String as S};
        let c = &self.loaded;
        let clip = |m: crate::clipboard::Method| {
            serde_json::to_value(m).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
        };
        vec![
            ("width", I(self.config.width as i64), Some(I(c.width as i64))),
            ("mouse", B(self.mouse), c.mouse.map(B)),
            ("sidebar", B(self.sidebar_visible), c.sidebar.map(B)),
            ("sidebar_wrap", B(self.sidebar_wrap), c.sidebar_wrap.map(B)),
            ("sidebar_marks", B(self.sidebar_marks), c.sidebar_marks.map(B)),
            ("reading_time", B(self.reading_time), c.reading_time.map(B)),
            ("dark", B(self.theme.dark), c.dark.map(B)),
            (
                "code_blocks",
                S(if self.theme.code_border { "border" } else { "fill" }.into()),
                c.code_blocks.clone().map(S),
            ),
            ("smooth_scroll", B(self.config.smooth_scroll), Some(B(c.smooth_scroll))),
            ("scrolloff", I(self.config.scrolloff as i64), Some(I(c.scrolloff as i64))),
            ("fold_output_after", I(self.config.fold_output_after as i64), Some(I(c.fold_output_after as i64))),
            ("hyperlinks", B(self.config.hyperlinks), Some(B(c.hyperlinks))),
            ("terminal_position", S(self.config.terminal_position.clone()), Some(S(c.terminal_position.clone()))),
            ("clipboard", S(clip(self.config.clipboard)), Some(S(clip(c.clipboard)))),
            ("keys_preset", S(self.config.keys_preset.clone()), Some(S(c.keys_preset.clone()))),
        ]
    }

    /// `:save`: write the settings you changed to `config.toml` (only those
    /// lines; the rest of the file stays as it is)
    /// The settings that differ from config.toml's (the ones it has)
    pub fn changed_settings(&self) -> Vec<(&'static str, toml::Value)> {
        self.settings()
            .into_iter()
            .filter(|(_, now, was)| was.as_ref().is_some_and(|w| w != now))
            .map(|(k, now, _)| (k, now))
            .collect()
    }

    fn save_settings(&mut self) {
        let changed = self.changed_settings();
        // Tests never write anyone's configuration
        if cfg!(test) {
            return;
        }
        if changed.is_empty() {
            self.toast("Nothing to save: config.toml has these settings already (the others are kept for you)");
            return;
        }
        let Some(path) = crate::config::config_path() else { return };
        match crate::config::set_values(&path, &changed) {
            Ok(()) => {
                let names: Vec<&str> = changed.iter().map(|(k, _)| *k).collect();
                self.toast(format!("Saved {} in {}", names.join(", "), path.display()));
                if let (c, None) = Config::load() {
                    *self.loaded = c;
                }
            }
            Err(e) => self.toast(format!("Can't save: {e}")),
        }
    }

    /// `Space a`: read the page aloud from the cursor (not its code), with
    /// the system's speech; again: stop
    fn read_aloud(&mut self) {
        if let Some(mut c) = self.speech.take() {
            if c.try_wait().ok().flatten().is_none() {
                let _ = c.kill();
                self.toast("Stopped reading aloud");
                return;
            }
        }
        let text: String = self
            .layout
            .lines
            .iter()
            .skip(self.cursor)
            .filter(|l| l.fill.is_none() && l.edge.is_none())
            .map(|l| l.text())
            .collect::<Vec<_>>()
            .join("\n");
        if text.trim().is_empty() {
            self.toast("Nothing to read here");
            return;
        }
        match speak(&text) {
            Some((child, how)) => {
                self.speech = Some(child);
                self.toast(format!("Reading aloud ({how}) · Space a stops"));
            }
            None => self.toast("Nothing here reads aloud: install espeak-ng (or spd-say), or use macOS's say"),
        }
    }

    /// `8 min · 5 h left`: the rest of the chapter (from the top of the
    /// screen), and of the book (the pages that loaded), at 230 words a
    /// minute
    pub fn reading_time_label(&self) -> Option<String> {
        if !self.reading_time {
            return None;
        }
        let here: usize = self.layout.lines.iter().skip(self.top).map(|l| l.text().split_whitespace().count()).sum();
        let after: usize = match self.book.index_of(&self.page.href) {
            Some(i) => self.book.order[i + 1..].iter().filter_map(|h| self.page_words.get(h)).sum(),
            None => 0,
        };
        let minutes = |w: usize| (w as f64 / 230.0).ceil() as usize;
        let human = |m: usize| match m {
            0 => "<1 min".to_string(),
            m if m < 60 => format!("{m} min"),
            m if m < 600 => format!("{}.{} h", m / 60, (m % 60) / 6),
            m => format!("{} h", m / 60),
        };
        if here < 50 && after == 0 {
            return None;
        }
        Some(if after == 0 {
            format!("{} left", human(minutes(here)))
        } else {
            format!("{} · {} left", human(minutes(here)), human(minutes(here + after)))
        })
    }

    /// What a setting is now, for the command palette (`on`, `dark`, …)
    fn setting_of(&self, a: Action) -> Option<String> {
        if let Some((_, _, on)) = self.toggles().into_iter().find(|t| t.0 == a) {
            if a == Action::ToggleDark {
                return Some(if on { "dark" } else { "light" }.into());
            }
            return Some(if on { "on" } else { "off" }.into());
        }
        match a {
            Action::ToggleTerminal => Some(if self.term_visible { "shown" } else { "hidden" }.into()),
            Action::ToggleColors => Some(
                match self.theme.mode {
                    ColorMode::Terminal => "the terminal's",
                    ColorMode::Book => "the book's",
                    ColorMode::Scheme => "a scheme",
                }
                .into(),
            ),
            _ => None,
        }
    }

    /// The command palette (`Ctrl-p`, then `>`): every action and `:`
    /// command whose words match all of `query`'s, the ones whose name
    /// starts with it first
    fn palette_items(&self, query: &str) -> Vec<PickItem> {
        // `:` commands that aren't an action: (command, what it does, whether
        // it needs more typed after it)
        const COMMANDS: &[(&str, &str, bool)] = &[
            ("chapter NAME", "Go to a chapter by its name or number", true),
            ("tool NAME", "Go to a tool's section", true),
            ("find TEXT", "Search the whole book for TEXT", true),
            ("open LOCATION", "Open a book: a URL, a path, man:jq, tldr:tar, …", true),
            ("man NAME", "Open a man page", true),
            ("man", "All man pages, as one book", false),
            ("tldr NAME", "Open a command's tldr page", true),
            ("tldr", "All tldr pages, as one book", false),
            ("info NAME", "Open an info manual", true),
            ("info", "About this book: its format, address, and pages", false),
            ("hn", "Hacker News, with the comments", false),
            ("hn LIST", "Hacker News at a list: top, new, ask, show", true),
            ("slashdot", "Slashdot, with the comments", false),
            ("lobsters", "Lobsters (lobste.rs), with the comments", false),
            ("wikipedia TITLE", "A Wikipedia article (fr:Paris for another language)", true),
            ("help COMMAND", "A command's --help, as a page", true),
            ("doc NAME", "Look up NAME in the API docs (DevDocs) that fit: :doc open, :doc python open", true),
            ("docs", "The API docs (DevDocs): the ones you have, and all of them", false),
            ("arxiv NUMBER", "An arXiv paper (2401.04088): its HTML version, with the math", true),
            ("scheme NAME", "Use a color scheme", true),
            ("style NAME", "Use a style preset", true),
            ("colors terminal", "Colors: the terminal's", false),
            ("colors book", "Colors: the book's", false),
            ("colors scheme", "Colors: a color scheme", false),
            ("light", "Light mode", false),
            ("dark", "Dark mode", false),
            ("width N", "Make the text N columns wide", true),
            ("note TEXT", "A note on the paragraph at the cursor", true),
            ("target tmux", "Send commands to another tmux pane", false),
            ("target terminal", "Send commands to the terminal inside the reader", false),
            ("target clipboard", "Copy commands instead of sending them", false),
            ("target auto", "Send commands where it makes sense", false),
            ("run docker", "Run commands in the book's Docker image", false),
            ("run local", "Run commands on this computer", false),
            ("save", "Save the settings you changed in config.toml", false),
            ("reload", "Read the configuration again", false),
            ("quit", "Quit", false),
        ];
        let words: Vec<String> = query.split_whitespace().map(|w| w.to_lowercase()).collect();
        let matches = |hay: &str| {
            let hay = hay.to_lowercase();
            words.iter().all(|w| hay.contains(w.as_str()))
        };
        let mut found: Vec<(bool, PickItem)> = Vec::new();
        let groups = crate::keys::groups();
        // In the help screen's groups, in their order
        for (group, &a) in groups.iter().flat_map(|(g, acts)| acts.iter().map(move |a| (*g, a))) {
            if matches!(a, Action::Commands | Action::Command) {
                continue;
            }
            // `Looks · toggle-dark · Space l · dark`
            let keys = self.keymap.keys_for(a);
            let mut detail = vec![group.to_string(), a.name().to_string()];
            if !keys.is_empty() {
                detail.push(keys.join("  "));
            }
            if let Some(s) = self.setting_of(a) {
                detail.push(s);
            }
            let detail = detail.join(" · ");
            if matches(&format!("{} {detail}", a.help())) {
                let first = words.first().is_some_and(|w| a.name().starts_with(w.as_str()));
                let icon = if self.setting_of(a).is_some() { "⚙" } else { "›" };
                found.push((
                    first,
                    PickItem { icon: icon.into(), text: a.help().into(), detail, action: PickAction::Run(a) },
                ));
            }
        }
        for (cmd, what, more) in COMMANDS {
            let hay = format!("{what} :{cmd}");
            if matches(&hay) {
                let name = cmd.split(' ').next().unwrap_or(cmd);
                let first = words.first().is_some_and(|w| name.starts_with(w.as_str()));
                let action = if *more {
                    // `man NAME`: type the name on the command line
                    let fixed: Vec<&str> = cmd.split(' ').take_while(|w| w.chars().any(|c| c.is_lowercase())).collect();
                    let fixed = fixed.join(" ").split('=').next().unwrap_or("").to_string();
                    let sep = if cmd.contains('=') { "=" } else { " " };
                    PickAction::Prompt(format!("{fixed}{sep}"))
                } else {
                    PickAction::Exec(cmd.to_string())
                };
                found.push((
                    first,
                    PickItem { icon: ":".into(), text: (*what).into(), detail: format!(":{cmd}"), action },
                ));
            }
        }
        // The settings that are only in config.toml: what they are now, and
        // `:set` to change one
        let now: std::collections::HashMap<&str, String> = self
            .settings()
            .into_iter()
            .map(|(k, v, _)| (k, v.as_str().map(String::from).unwrap_or_else(|| v.to_string())))
            .collect();
        for (set, key, what, choices) in [
            ("scrolloff", "scrolloff", "Lines kept around the cursor", "a number"),
            ("fold", "fold_output_after", "Output longer than this many lines is folded", "a number"),
            ("hyperlinks", "hyperlinks", "Clickable links (OSC 8)", "on, off"),
            ("terminal", "terminal_position", "Where the terminal goes", "auto, bottom, right"),
            ("clipboard", "clipboard", "How copying works", "auto, system, tmux, osc52"),
            ("keys", "keys_preset", "The keys", "vim, less"),
            ("smooth", "smooth_scroll", "Smooth scrolling", "on, off"),
        ] {
            let value = now.get(key).cloned().unwrap_or_default();
            let value = match value.as_str() {
                "true" => "on".to_string(),
                "false" => "off".to_string(),
                v => v.to_string(),
            };
            let hay = format!("{what} setting :set {set} {key} {choices}");
            if matches(&hay) {
                let first = words.first().is_some_and(|w| set.starts_with(w.as_str()));
                found.push((
                    first,
                    PickItem {
                        icon: "⚙".into(),
                        text: format!("{what} ({choices})"),
                        detail: format!(":set {set}= · now {value}"),
                        action: PickAction::Prompt(format!("set {set}=")),
                    },
                ));
            }
        }
        // Names that start with what you typed first, then the ones you used
        // lately (the last first); the order stays otherwise
        let recent = |it: &PickItem| {
            let id = match &it.action {
                PickAction::Run(a) => a.name().to_string(),
                PickAction::Exec(c) => format!(":{c}"),
                PickAction::Prompt(c) => format!(":{c}"),
                _ => String::new(),
            };
            self.state.recent_commands.iter().position(|r| *r == id).unwrap_or(usize::MAX)
        };
        found.sort_by_key(|(first, it)| (!first || words.is_empty(), recent(it)));
        found.into_iter().map(|(_, it)| it).collect()
    }

    /// A command from the palette, for the next time: the last 20, the last
    /// first
    fn used_command(&mut self, id: &str) {
        let r = &mut self.state.recent_commands;
        r.retain(|x| x != id);
        r.insert(0, id.to_string());
        r.truncate(20);
        self.state.save();
    }

    /// `Space p`: the command palette
    fn open_commands(&mut self) {
        self.open_find();
        if let Mode::Picker(p) = &mut self.mode {
            p.input = ">".into();
        }
        self.update_find();
    }

    /// `Space T`: settings to switch on and off; `Enter` switches one and
    /// the popup stays open
    fn open_toggles(&mut self) {
        let keep = match &self.mode {
            Mode::Picker(p) if p.kind == PickerKind::Toggles => p.selected,
            _ => 0,
        };
        let items = self
            .toggles()
            .into_iter()
            .map(|(a, name, on)| PickItem {
                icon: if on { "●".into() } else { "○".into() },
                text: name.into(),
                detail: if on { "on".into() } else { "off".into() },
                action: PickAction::Toggle(a),
            })
            .collect();
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Toggles,
            title: " Settings (Enter switches one) ".into(),
            input: String::new(),
            items,
            selected: keep,
            scroll: 0,
        });
    }

    /// `Space S`: every preset, previewed on the page as you move
    fn open_styles(&mut self) {
        let current = self.theme.sheet.preset.clone().unwrap_or_else(|| "default".into());
        let items: Vec<PickItem> = crate::style::presets()
            .into_iter()
            .map(|p| PickItem {
                icon: if p.name == current { "▸".into() } else { " ".into() },
                text: p.name.clone(),
                detail: if p.yours { format!("{} · yours", p.description) } else { p.description },
                action: PickAction::Style(p.name),
            })
            .collect();
        let selected = items.iter().position(|i| i.icon == "▸").unwrap_or(0);
        self.before_preview = Some(self.theme.clone());
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Styles,
            title: " Styles (previewed as you move) ".into(),
            input: String::new(),
            items,
            selected,
            scroll: 0,
        });
        self.preview_style();
    }

    fn preview_style(&mut self) {
        let Mode::Picker(p) = &self.mode else { return };
        if p.kind != PickerKind::Styles {
            return;
        }
        let vis = Self::filtered_items(p);
        let Some(PickAction::Style(name)) = vis.get(p.selected).map(|i| p.items[*i].action.clone()) else { return };
        let _ = self.set_style(&name);
    }

    /// `Space C`: every scheme, previewed on the page as you move
    fn open_schemes(&mut self) {
        let schemes = crate::schemes::all();
        let current = (self.theme.mode == ColorMode::Scheme).then(|| self.theme.scheme_name().to_string());
        let mut items = Vec::new();
        // Dark ones first, then light ones
        for dark in [true, false] {
            for s in schemes.iter().filter(|s| s.dark() == dark) {
                items.push(PickItem {
                    icon: if current.as_deref() == Some(&s.name) { "▸".into() } else { " ".into() },
                    text: s.name.clone(),
                    detail: format!("{}{}", if dark { "dark" } else { "light" }, if s.yours { " · yours" } else { "" }),
                    action: PickAction::Scheme(s.name.clone()),
                });
            }
        }
        let selected = items.iter().position(|i| i.icon == "▸").unwrap_or(0);
        self.before_preview = Some(self.theme.clone());
        self.schemes = schemes;
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Schemes,
            title: " Color schemes (previewed as you move) ".into(),
            input: String::new(),
            items,
            selected,
            scroll: 0,
        });
        self.preview_scheme();
    }

    /// Show the scheme that's selected in the picker
    fn preview_scheme(&mut self) {
        let Mode::Picker(p) = &self.mode else { return };
        if p.kind != PickerKind::Schemes {
            return;
        }
        let vis = Self::filtered_items(p);
        let Some(PickAction::Scheme(name)) = vis.get(p.selected).map(|i| p.items[*i].action.clone()) else { return };
        if let Some(s) = self.schemes.iter().find(|s| s.name == name) {
            self.theme.set_scheme(&s.name, s.palette);
            self.theme.mode = ColorMode::Scheme;
            self.theme.dark = s.dark();
            self.needs_clear = true;
            self.layout_dirty = true;
        }
    }

    /// Put the colors back when the scheme picker closes without a choice
    fn end_preview(&mut self) {
        if self.before_preview.is_some()
            && !matches!(&self.mode, Mode::Picker(p) if matches!(p.kind, PickerKind::Schemes | PickerKind::Styles))
        {
            if let Some(t) = self.before_preview.take() {
                self.theme = t;
                self.needs_clear = true;
                self.layout_dirty = true;
            }
        }
    }

    fn open_chapters(&mut self) {
        let items = self
            .book
            .info
            .chapters
            .iter()
            .filter(|c| !c.is_part)
            .map(|c| PickItem {
                icon: if c.href == self.page.href { "▸".into() } else { " ".into() },
                text: match &c.number {
                    Some(n) => format!("{n}  {}", c.title),
                    None => c.title.clone(),
                },
                detail: String::new(),
                action: PickAction::Entry(c.href.clone(), c.anchor.clone()),
            })
            .collect::<Vec<_>>();
        let selected = items.iter().position(|i| i.icon == "▸").unwrap_or(0);
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Chapters,
            title: " Chapters ".into(),
            input: String::new(),
            items,
            selected,
            scroll: 0,
        });
    }

    fn open_bookmarks(&mut self) {
        let key = self.book.source.key();
        let bms = self.state.books.get(&key).map(|b| b.bookmarks.clone()).unwrap_or_default();
        if bms.is_empty() {
            self.toast("No bookmarks yet (B adds one)");
            return;
        }
        let items = bms
            .iter()
            .rev()
            .map(|b| PickItem {
                icon: "★".into(),
                text: b.label.clone(),
                detail: self.book.label(&b.at.page),
                action: PickAction::Location(b.at.clone()),
            })
            .collect();
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Bookmarks,
            title: " Bookmarks (d deletes) ".into(),
            input: String::new(),
            items,
            selected: 0,
            scroll: 0,
        });
    }

    fn open_targets(&mut self) {
        let mut items = Vec::new();
        if tmux::inside() {
            items.push(PickItem {
                icon: "⧉".into(),
                text: "tmux: the last active pane in this window".into(),
                detail: String::new(),
                action: PickAction::SendTo(SendTo::Tmux),
            });
            for (id, label) in tmux::other_panes() {
                items.push(PickItem {
                    icon: " ".into(),
                    text: format!("tmux pane {label}"),
                    detail: id.clone(),
                    action: PickAction::Pane(id),
                });
            }
        }
        items.push(PickItem {
            icon: "▣".into(),
            text: "The terminal in the reader".into(),
            detail: String::new(),
            action: PickAction::SendTo(SendTo::Terminal),
        });
        if self.toolbox_image().is_some() && !in_toolbox() {
            items.push(PickItem {
                icon: " ".into(),
                text: "  … running the Data Science Toolbox (Docker)".into(),
                detail: String::new(),
                action: PickAction::RunIn(RunIn::Docker),
            });
            items.push(PickItem {
                icon: " ".into(),
                text: "  … running a shell on this machine".into(),
                detail: String::new(),
                action: PickAction::RunIn(RunIn::Local),
            });
        }
        items.push(PickItem {
            icon: "⎘".into(),
            text: "The clipboard".into(),
            detail: String::new(),
            action: PickAction::SendTo(SendTo::Clipboard),
        });
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Targets,
            title: " Send commands to ".into(),
            input: String::new(),
            items,
            selected: 0,
            scroll: 0,
        });
    }

    pub fn filtered_items(p: &Picker) -> Vec<usize> {
        if matches!(p.kind, PickerKind::Find | PickerKind::FindAll) || p.input.is_empty() {
            return (0..p.items.len()).collect();
        }
        let q = p.input.to_lowercase();
        (0..p.items.len())
            .filter(|i| {
                let it = &p.items[*i];
                it.text.to_lowercase().contains(&q)
            })
            .collect()
    }

    fn pick(&mut self, action: PickAction) {
        self.mode = Mode::Normal;
        match action {
            PickAction::Goto { page, unit, query } => {
                self.push_jump();
                self.folded.remove(&page);
                self.goto_location(&Location { page: page.clone(), unit, offset: 0 }, false);
                // Put the cursor on the line with the match, and highlight it
                if let Some(q) = query {
                    let q = q.trim_start_matches(['#', '$', '@', '!', '^']).trim().to_string();
                    let first = q.split_whitespace().next().unwrap_or("").to_lowercase();
                    let start = self.cursor;
                    let mut l = start;
                    while l < self.layout.lines.len() && self.layout.lines[l].unit == unit {
                        if !first.is_empty() && self.layout.lines[l].text().to_lowercase().contains(&first) {
                            self.cursor = l;
                            break;
                        }
                        l += 1;
                    }
                    if !first.is_empty() {
                        self.search = Some(SearchState { pattern: first, hits: Vec::new() });
                        self.refresh_search();
                    }
                    self.top = self.cursor.saturating_sub(self.view_h() / 3);
                    self.clamp();
                }
            }
            PickAction::Entry(href, anchor) => self.goto(&href, anchor.as_deref(), true),
            PickAction::Location(loc) => self.goto_location(&loc, true),
            PickAction::SendTo(s) => {
                self.send_to = Some(s);
                if s == SendTo::Tmux {
                    self.tmux_pane = None;
                }
                self.toast(format!("Commands go to: {}", self.target_label()));
            }
            PickAction::Pane(id) => {
                self.send_to = Some(SendTo::Tmux);
                self.tmux_pane = Some(id.clone());
                self.toast(format!("Commands go to tmux pane {id}"));
            }
            PickAction::Man(spec) => self.open_man(&spec),
            PickAction::BookGoto { location, key, page, unit, query } => {
                let goto = PickAction::Goto { page, unit, query: Some(query) };
                if key == self.book.source.key() {
                    self.pick(goto);
                } else {
                    self.pending_goto = Some(goto);
                    self.open_book(&location);
                }
            }
            PickAction::Run(a) => {
                self.used_command(a.name());
                self.action(a, None);
            }
            PickAction::Exec(cmd) => {
                self.used_command(&format!(":{cmd}"));
                self.run_command(&cmd);
            }
            PickAction::Prompt(start) => {
                self.used_command(&format!(":{start}"));
                self.mode = Mode::Command { input: start };
            }
            PickAction::Toggle(a) => {
                self.action(a, None);
                let at = self.toggles().iter().position(|t| t.0 == a).unwrap_or(0);
                self.open_toggles();
                if let Mode::Picker(p) = &mut self.mode {
                    p.selected = at;
                }
            }
            PickAction::Style(name) => {
                self.before_preview = None;
                self.use_style(&name);
            }
            PickAction::Scheme(name) => {
                if let Some(s) = self.schemes.iter().find(|s| s.name == name).cloned() {
                    self.before_preview = None;
                    self.use_scheme(&s);
                    self.toast(self.colors_message());
                }
            }
            PickAction::RunIn(r) => {
                self.state.run_in = Some(r);
                self.state.save();
                self.send_to = Some(SendTo::Terminal);
                if let Some(t) = self.term.as_mut() {
                    t.kill();
                }
                self.term = None;
                self.spawn_terminal(r);
            }
        }
    }

    pub fn target_label(&self) -> String {
        match self.resolved_send_to() {
            SendTo::Tmux => match &self.tmux_pane {
                Some(p) => format!("tmux {p}"),
                None => "tmux".into(),
            },
            SendTo::Terminal => "terminal".into(),
            _ => "clipboard".into(),
        }
    }

    // ---------------------------------------------------------------- other books

    fn theme_needs_palettes(&self) -> bool {
        !self.book.info.palettes.is_empty()
    }

    /// Open another book (on a background thread; a website can be slow)
    pub fn open_book(&mut self, location: &str) {
        let location = location.trim().to_string();
        if location.is_empty() {
            self.open_library();
            return;
        }
        let l = location.clone();
        self.load_book(location, move || crate::source::open_location(&l));
    }

    /// Open a book on a thread (finding it too: that can mean downloading
    /// it); `Msg::BookOpened` switches to it. A popup says what's loading.
    pub fn load_book(
        &mut self,
        location: String,
        source: impl FnOnce() -> anyhow::Result<Arc<dyn crate::source::Source>> + Send + 'static,
    ) {
        self.opening_id += 1;
        let id = self.opening_id;
        let name = self.name_of(&location);
        self.opening = Some(Opening { id, name, since: Instant::now() });
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let result = source().and_then(Book::open).map(Box::new).map_err(|e| format!("{e:#}"));
            let _ = tx.send(Msg::BookOpened(id, location, result));
        });
    }

    /// What a book is called, before it's open: its title if it was read
    /// before or is in the list of books, otherwise from its address
    pub fn name_of(&self, location: &str) -> String {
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

    /// Stop opening a book (Esc while the popup is up)
    fn cancel_opening(&mut self) {
        let Some(o) = self.opening.take() else { return };
        self.pending_goto = None;
        self.pending_picker = None;
        // Nothing to read yet: the library
        if self.startup.take().is_some() && self.book.source.key() == crate::source::NO_BOOK {
            self.open_library();
        }
        self.toast(format!("Stopped loading {}", o.name));
    }

    /// Download the book from the web again (`:refresh`)
    fn refresh_book(&mut self) {
        let key = self.book.source.key();
        if !key.starts_with("http://") && !key.starts_with("https://") && !key.starts_with(crate::feed::PREFIX) {
            self.toast("This book isn't from the web, so it's always up to date");
            return;
        }
        self.save_state();
        let location = self.state.books.get(&key).and_then(|b| b.location.clone()).unwrap_or(key);
        let l = location.clone();
        self.load_book(location, move || {
            crate::source::refresh_next();
            crate::source::open_location(&l)
        });
    }

    /// The book that opened on a thread
    fn book_opened(&mut self, id: u64, location: String, result: Result<Box<Book>, String>) {
        // Cancelled, or another book was asked for since
        if self.opening.as_ref().is_none_or(|o| o.id != id) {
            return;
        }
        let name = self.opening.take().map(|o| o.name).unwrap_or_default();
        let mut book = match result {
            Ok(b) => b,
            Err(e) => {
                match self.startup.take() {
                    // The book you read last is gone: the library
                    Some(st) if st.last => {
                        self.open_library();
                        self.toast(format!("Can't open the book you read last: {e}"));
                    }
                    // The book on the command line: an error, as before the
                    // reader started
                    Some(_) => {
                        self.fatal = Some(e);
                        self.quit = true;
                    }
                    None => self.toast(format!("Can't open {name}: {e}")),
                }
                return;
            }
        };
        // The book you're reading: the page asked for
        if self.startup.is_none() && book.source.key() == self.book.source.key() {
            match book.source.wanted() {
                Some(w) if w != self.page.href => self.goto(&w, None, true),
                _ => self.toast("That's the book you're reading"),
            }
            return;
        }
        let startup = self.startup.take();
        // The chapter or tool asked for (before switching, so an error
        // leaves nothing half done)
        let mut start = None;
        if let Some(st) = &startup {
            if let Some(name) = &st.tool {
                match book.tool(name) {
                    Some((href, anchor)) => start = Some((href, Some(anchor))),
                    None => {
                        self.fatal = Some(format!("no tool {name:?} in the book"));
                        self.quit = true;
                        return;
                    }
                }
            } else if let Some(c) = &st.chapter {
                match book.find(c) {
                    Some(href) => start = Some((href, None)),
                    None => {
                        self.fatal = Some(format!("no chapter {c:?} (try `{} toc`)", crate::config::app_name()));
                        self.quit = true;
                        return;
                    }
                }
            }
        }
        let first_time = self.state.books.get(&book.source.key()).is_none_or(|b| b.visited.len() <= 1);
        self.switch_book(*book, &location);
        let Some(st) = startup else { return };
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
            self.toast("Welcome! Press ? for every command, Space e for the outline, Ctrl-p to search");
        }
    }

    fn switch_book(&mut self, book: Book, location: &str) {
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
        {
            let st = self.state.books.entry(key.clone()).or_default();
            st.title = Some(book.info.title.clone());
            // A page of a collection (`tldr:tar`): the collection
            st.location = Some(if book.source.wanted().is_some() { key.clone() } else { location.to_string() });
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
        self.jumps.clear();
        self.jump_idx = 0;
        self.search = None;
        self.selected_link = None;
        self.top = 0;
        self.cursor = 0;
        self.hscroll.clear();
        self.sidebar_kept = None;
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
        self.state.save();
        self.toast(match &self.book.info.note {
            Some(note) => note.clone(),
            None => format!("{} · Space o opens the library", self.book.info.title),
        });
        if let Some(goto) = self.pending_goto.take() {
            self.ensure_layout();
            self.pick(goto);
        }
        if let Some(p) = self.pending_picker.take() {
            self.mode = Mode::Picker(p);
        }
    }

    /// The library page: your books and the list of free books
    pub fn open_library(&mut self) {
        let key = self.book.source.key();
        // Where you are, so the page shows it
        if key != crate::source::NO_BOOK {
            self.save_state();
        }
        let lib = crate::libpage::Library::new(&self.state, &key, key == crate::source::NO_BOOK);
        self.mode = Mode::Library(Box::new(lib));
        self.needs_clear = true;
        // The Docs tab shows the list of DevDocs in the cache; a newer one
        // comes in later (once a run)
        static ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !crate::devdocs::catalog_is_fresh() && !ASKED.swap(true, std::sync::atomic::Ordering::Relaxed) {
            let tx = self.tx.clone();
            std::thread::spawn(move || {
                if !crate::devdocs::catalog().is_empty() {
                    let _ = tx.send(Msg::DocsCatalog);
                }
            });
        }
    }

    fn library_outcome(&mut self, lib: Box<crate::libpage::Library>, out: crate::libpage::Outcome) {
        use crate::libpage::Outcome;
        match out {
            Outcome::Stay => {
                let view = if lib.view == crate::libpage::View::Grid { "grid" } else { "list" };
                if self.state.library_view.as_deref().unwrap_or("list") != view {
                    self.state.library_view = Some(view.into());
                    self.state.save();
                }
                self.mode = Mode::Library(lib);
            }
            Outcome::Close => self.needs_clear = true,
            Outcome::FindAll => {
                self.needs_clear = true;
                self.open_find_all();
            }
            Outcome::SearchCatalogs(query) => {
                let mut lib = lib;
                lib.searching = Some(query.clone());
                self.mode = Mode::Library(lib);
                let tx = self.tx.clone();
                std::thread::spawn(move || {
                    let found = crate::catalog::search(&query);
                    let _ = tx.send(Msg::Catalog(query, found));
                });
            }
            Outcome::Quit => self.quit = true,
            Outcome::Open(location) => {
                if crate::source::key_of(&location).is_some_and(|k| k == self.book.source.key()) {
                    self.needs_clear = true;
                    return;
                }
                // The page stays until the book is open (or can't be)
                self.mode = Mode::Library(lib);
                self.open_book(&location);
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
                    self.state.save();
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
        }
    }

    // ---------------------------------------------------------------- sidebar

    pub fn build_sidebar(&mut self) {
        let mut items = Vec::new();
        // How many entries each page has, and the pages with an item so far
        // (counted once: man pages have 29,000 entries)
        let mut per_page: HashMap<&str, usize> = HashMap::new();
        for e in self.book.entries() {
            *per_page.entry(e.href.as_str()).or_default() += 1;
        }
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        let np = self.theme.props(crate::style::Element::SidebarNumber);
        for c in &self.book.info.chapters {
            if c.is_part {
                items.push(SidebarItem {
                    anchor: None,
                    depth: 0,
                    label: c.title.clone(),
                    href: None,
                    heading_line: None,
                    is_part: true,
                    current: false,
                });
                continue;
            }
            // Several entries on this page: the first is the current one, the
            // others are marked by where the cursor is (like sections)
            let on_page = per_page.get(c.href.as_str()).copied().unwrap_or(0);
            let first_on_page = seen.insert(c.href.clone());
            let current = c.href == self.page.href && first_on_page;
            let heading_line = match &c.anchor {
                Some(a) if c.href == self.page.href => self.layout.anchors.get(a).copied(),
                _ => None,
            };
            let indent = "  ".repeat(c.depth as usize);
            let show = match np.show.unwrap_or(crate::style::Show::Yes) {
                crate::style::Show::Yes => true,
                crate::style::Show::No => false,
                crate::style::Show::Chapters => c.depth == 0,
            };
            let label = match &c.number {
                Some(n) if show => {
                    let f = np.format.as_deref().unwrap_or("{n}  ");
                    let num = f
                        .replace("{n}", n)
                        .replace("{last}", n.rsplit('.').next().unwrap_or(n))
                        .replace("{chapter}", n.split('.').next().unwrap_or(n));
                    format!("{indent}{num}{}", c.title)
                }
                _ => format!("{indent}{}", c.title),
            };
            items.push(SidebarItem {
                anchor: c.anchor.clone(),
                depth: 0,
                label,
                href: Some(c.href.clone()),
                heading_line,
                is_part: false,
                current,
            });
            if current && on_page == 1 {
                for (i, h) in self.layout.headings.iter().enumerate() {
                    if h.level < 2 || h.level > 3 || (i <= 1 && h.title == c.title) {
                        continue;
                    }
                    let label = match &h.number {
                        Some(n) => format!("{n} {}", h.title),
                        None => h.title.clone(),
                    };
                    items.push(SidebarItem {
                        anchor: None,
                        depth: h.level - 1 + c.depth,
                        label: if h.folded { format!("{label} ▸") } else { label },
                        href: Some(c.href.clone()),
                        heading_line: Some(h.line),
                        is_part: false,
                        current: false,
                    });
                }
            }
        }
        if !items.iter().any(|i| i.current) {
            items.push(SidebarItem {
                anchor: None,
                depth: 0,
                label: self.page.title.clone(),
                href: Some(self.page.href.clone()),
                heading_line: None,
                is_part: false,
                current: true,
            });
        }
        self.sidebar_items = items;
        if self.focus != Focus::Sidebar {
            self.sidebar_sel = self.sidebar_current();
        }
    }

    /// The sidebar item for where the cursor is (scrollspy)
    pub fn sidebar_current(&self) -> usize {
        let mut best = None;
        for (i, it) in self.sidebar_items.iter().enumerate() {
            if it.current {
                best = Some(i);
            }
            if let (Some(l), Some(href)) = (it.heading_line, &it.href) {
                if href == &self.page.href && l <= self.cursor.max(self.top) {
                    best = Some(i);
                }
            }
        }
        best.unwrap_or(0)
    }

    fn sidebar_open(&mut self, i: usize) {
        let Some(it) = self.sidebar_items.get(i).cloned() else { return };
        let Some(href) = it.href else { return };
        if let (Some(l), true) = (it.heading_line, href == self.page.href) {
            self.push_jump();
            self.cursor = l;
            self.top = l.saturating_sub(1);
            self.clamp();
        } else {
            self.goto(&href, it.anchor.as_deref(), true);
        }
    }

    // ---------------------------------------------------------------- messages

    pub fn on_msg(&mut self, msg: Msg) {
        match msg {
            Msg::Key(k) => {
                self.on_key(k);
                self.end_preview();
            }
            Msg::Mouse(m) => {
                self.on_mouse(m);
                self.end_preview();
            }
            Msg::Paste(s) => {
                if let Some(rest) = s.strip_prefix("\u{0}send:") {
                    let run = rest.starts_with('1');
                    let text = &rest[2..];
                    if let Some(t) = self.term.as_mut() {
                        t.send_text(text, run);
                    }
                    return;
                }
                match &mut self.mode {
                    Mode::Search { input, .. } | Mode::Command { input } => input.push_str(&s.replace('\n', " ")),
                    Mode::Picker(p) => {
                        p.input.push_str(&s.replace('\n', " "));
                        self.update_find();
                        self.update_find_all();
                    }
                    Mode::Library(lib) => {
                        lib.typing = true;
                        lib.query.push_str(s.trim());
                    }
                    _ => {
                        if self.focus == Focus::Terminal {
                            if let Some(t) = self.term.as_mut() {
                                t.paste(&s);
                            }
                        }
                    }
                }
            }
            Msg::Resize => {}
            Msg::Page(gen, p) => {
                if gen != self.book_gen {
                    return;
                }
                self.total_pages_loaded += 1;
                if self.book.add_palettes(&p) {
                    self.theme.set_palettes(&self.book.info.palettes);
                }
                let label = self.book.label(&p.href);
                self.index.add(&p, &label);
                self.page_words.insert(p.href.clone(), words_of(&p));
                self.book.parsed.entry(p.href.clone()).or_insert(p);
                if matches!(&self.mode, Mode::Picker(pk) if pk.kind == PickerKind::Find) {
                    self.update_find();
                }
            }
            Msg::Cover(key, img) => self.covers.on_fetched(key, img),
            Msg::Catalog(query, found) => {
                if let Mode::Library(lib) = &mut self.mode {
                    let n = found.len();
                    lib.add_catalog(&query, found);
                    self.toast(match n {
                        0 => format!("Nothing for {query:?} in Project Gutenberg or Standard Ebooks"),
                        n => format!("{n} books for {query:?} from Project Gutenberg and Standard Ebooks"),
                    });
                }
            }
            Msg::LibIndexed(indexed) => {
                self.lib_done += 1;
                if let Some(b) = indexed {
                    self.lib_index.push(*b);
                }
                if matches!(&self.mode, Mode::Picker(pk) if pk.kind == PickerKind::FindAll) {
                    let keep = if let Mode::Picker(p) = &self.mode { p.selected } else { 0 };
                    self.update_find_all();
                    if let Mode::Picker(p) = &mut self.mode {
                        p.selected = keep.min(p.items.len().saturating_sub(1));
                    }
                }
            }
            Msg::Image(ImageMsg::Decoded(gen, src, img)) => {
                if src.starts_with("math:") {
                    if img.is_none() && !self.math_failed {
                        self.math_failed = true;
                        self.toast("Some math can't be drawn here: it's shown as TeX");
                    }
                    // Its size is known now
                    self.layout_dirty = true;
                }
                self.images.on_decoded(gen, src, img);
            }
            Msg::BookOpened(id, location, result) => self.book_opened(id, location, result),
            Msg::DocsCatalog => {
                let key = self.book.source.key();
                if let Mode::Library(lib) = &mut self.mode {
                    lib.reload_docs(&self.state, &key);
                }
            }
            Msg::Pty(PtyMsg::Output(b)) => {
                if let Some(t) = self.term.as_mut() {
                    t.feed(&b);
                }
            }
            Msg::Pty(PtyMsg::Exited) => {
                if let Some(t) = self.term.as_mut() {
                    t.exited = true;
                    t.check_exit();
                }
                if self.focus == Focus::Terminal {
                    self.focus = Focus::Text;
                }
                self.term_visible = false;
                self.toast("The terminal exited");
            }
        }
    }

    fn on_key(&mut self, k: KeyEvent) {
        if k.kind == crossterm::event::KeyEventKind::Release {
            return;
        }
        // Esc stops loading a book (before it closes anything else)
        if self.opening.is_some() && k.code == KeyCode::Esc && matches!(self.mode, Mode::Normal | Mode::Library(_)) {
            self.cancel_opening();
            return;
        }
        // Ctrl-c quits from anywhere but the terminal
        if self.focus == Focus::Terminal && matches!(self.mode, Mode::Normal) {
            self.terminal_key(k);
            return;
        }
        match std::mem::replace(&mut self.mode, Mode::Normal) {
            Mode::Normal => self.normal_key(k),
            Mode::Search { mut input, saved } => match k.code {
                KeyCode::Esc => {
                    self.cursor = saved.0;
                    self.top = saved.1;
                    self.clamp();
                }
                KeyCode::Enter => {
                    self.push_jump_from(saved.0);
                    if input.is_empty() {
                        return;
                    }
                    self.search = Some(SearchState { pattern: input, hits: Vec::new() });
                    self.refresh_search();
                    self.search_jump(true, true);
                }
                KeyCode::Backspace => {
                    if input.pop().is_none() {
                        self.cursor = saved.0;
                        self.top = saved.1;
                        self.clamp();
                        return;
                    }
                    self.incremental(&input, saved);
                    self.mode = Mode::Search { input, saved };
                }
                KeyCode::Char(c) => {
                    if k.modifiers.contains(KeyModifiers::CONTROL) {
                        if c == 'u' {
                            input.clear();
                        } else if c == 'c' {
                            self.cursor = saved.0;
                            return;
                        }
                    } else {
                        input.push(c);
                    }
                    self.incremental(&input, saved);
                    self.mode = Mode::Search { input, saved };
                }
                _ => self.mode = Mode::Search { input, saved },
            },
            Mode::Command { mut input } => match k.code {
                KeyCode::Esc => self.pending_note = None,
                KeyCode::Enter => self.run_command(&input),
                KeyCode::Backspace => {
                    if input.pop().is_some() {
                        self.mode = Mode::Command { input };
                    }
                }
                KeyCode::Char(c) if !k.modifiers.contains(KeyModifiers::CONTROL) => {
                    input.push(c);
                    self.mode = Mode::Command { input };
                }
                KeyCode::Tab => {
                    if let Some(c) = complete_command(&input) {
                        input = c;
                    }
                    self.mode = Mode::Command { input };
                }
                _ => self.mode = Mode::Command { input },
            },
            Mode::Picker(mut p) => self.picker_key(k, &mut p),
            Mode::Library(mut lib) => {
                let out = lib.key(k);
                self.library_outcome(lib, out);
            }
            Mode::Hints(mut h) => match k.code {
                KeyCode::Esc => {}
                KeyCode::Backspace => {
                    h.typed.pop();
                    self.mode = Mode::Hints(h);
                }
                KeyCode::Char(c) => {
                    h.typed.push(c);
                    let matches: Vec<&HintLabel> = h.labels.iter().filter(|l| l.label.starts_with(&h.typed)).collect();
                    match matches.len() {
                        0 => {}
                        1 if matches[0].label == h.typed => {
                            let p = matches[0].payload.clone();
                            self.do_hint(h.purpose, p);
                        }
                        _ => self.mode = Mode::Hints(h),
                    }
                }
                _ => self.mode = Mode::Hints(h),
            },
            Mode::Popup(mut p) => self.popup_key(k, &mut p),
            Mode::Help { mut scroll } => match k.code {
                KeyCode::Char('j') | KeyCode::Down => {
                    scroll += 1;
                    self.mode = Mode::Help { scroll };
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    scroll = scroll.saturating_sub(1);
                    self.mode = Mode::Help { scroll };
                }
                KeyCode::Char('d') | KeyCode::PageDown | KeyCode::Char(' ') => {
                    scroll += 10;
                    self.mode = Mode::Help { scroll };
                }
                KeyCode::Char('u') | KeyCode::PageUp => {
                    scroll = scroll.saturating_sub(10);
                    self.mode = Mode::Help { scroll };
                }
                KeyCode::Char('g') => self.mode = Mode::Help { scroll: 0 },
                KeyCode::Char('G') => self.mode = Mode::Help { scroll: usize::MAX / 2 },
                _ => {}
            },
            Mode::Visual { anchor } => match k.code {
                KeyCode::Esc | KeyCode::Char('v') | KeyCode::Char('V') => {}
                KeyCode::Char('y') | KeyCode::Enter => {
                    let t = self.lines_text(anchor, self.cursor);
                    self.copy(&t, "selection");
                }
                KeyCode::Char('h') => self.highlight(anchor, self.cursor, None),
                KeyCode::Char('n') => {
                    // The note goes with these lines: type it on the command line
                    self.pending_note = Some((anchor, self.cursor));
                    self.mode = Mode::Command { input: "note ".into() };
                }
                _ => {
                    self.mode = Mode::Visual { anchor };
                    self.normal_key(k);
                    if !matches!(self.mode, Mode::Normal) && !matches!(self.mode, Mode::Visual { .. }) {
                        return;
                    }
                    self.mode = Mode::Visual { anchor };
                }
            },
            Mode::Dialog(mut d) => match k.code {
                KeyCode::Esc | KeyCode::Char('q') => {
                    self.pending_send = None;
                }
                KeyCode::Char('j') | KeyCode::Down | KeyCode::Tab => {
                    d.selected = (d.selected + 1) % d.options.len();
                    self.mode = Mode::Dialog(d);
                }
                KeyCode::Char('k') | KeyCode::Up | KeyCode::BackTab => {
                    d.selected = (d.selected + d.options.len() - 1) % d.options.len();
                    self.mode = Mode::Dialog(d);
                }
                KeyCode::Char(c @ '1'..='9') => {
                    let i = c as usize - '1' as usize;
                    if let Some((_, a)) = d.options.get(i).cloned() {
                        self.pick(a);
                    } else {
                        self.mode = Mode::Dialog(d);
                    }
                }
                KeyCode::Enter => {
                    let a = d.options[d.selected].1.clone();
                    self.pick(a);
                }
                _ => self.mode = Mode::Dialog(d),
            },
            Mode::Image { src } => match k.code {
                KeyCode::Char('o') => {
                    self.open_file(&src);
                    self.needs_clear = true;
                }
                KeyCode::Char('y') => {
                    self.copy(&src, "image path");
                    self.mode = Mode::Image { src };
                }
                _ => self.needs_clear = true,
            },
            Mode::Mark { set } => {
                if let KeyCode::Char(c) = k.code {
                    let key = self.book.source.key();
                    if set {
                        let here = self.here();
                        self.state.books.entry(key).or_default().marks.insert(c, here);
                        self.toast(format!("Mark {c} set"));
                    } else if c == '\'' || c == '`' {
                        self.back();
                    } else {
                        let loc = self.state.books.get(&key).and_then(|b| b.marks.get(&c)).cloned();
                        match loc {
                            Some(l) => self.goto_location(&l, true),
                            None => self.toast(format!("No mark {c}")),
                        }
                    }
                }
            }
        }
    }

    fn push_jump_from(&mut self, line: usize) {
        let loc = self.location_of(line);
        self.jumps.truncate(self.jump_idx);
        if self.jumps.last() != Some(&loc) {
            self.jumps.push(loc);
        }
        self.jump_idx = self.jumps.len();
    }

    fn incremental(&mut self, input: &str, saved: (usize, usize)) {
        self.cursor = saved.0;
        self.top = saved.1;
        if input.is_empty() {
            self.search = None;
            return;
        }
        self.search = Some(SearchState { pattern: input.to_string(), hits: Vec::new() });
        self.refresh_search();
        if let Some(s) = &self.search {
            if let Some(h) = s.hits.iter().find(|h| h.0 >= saved.0).or(s.hits.first()) {
                self.cursor = h.0;
                self.clamp();
            }
        }
    }

    fn terminal_key(&mut self, k: KeyEvent) {
        let tok = key_token(&k);
        if self.pending.first().is_some_and(|p| p == "ctrl-w") {
            self.pending.clear();
            match tok.as_str() {
                "." => {
                    if let Some(t) = self.term.as_mut() {
                        t.write(&[23]);
                    }
                }
                "c" | "q" => {
                    if let Some(t) = self.term.as_mut() {
                        t.kill();
                    }
                    self.term_visible = false;
                    self.focus = Focus::Text;
                }
                "h" | "left" => {
                    self.focus = if self.sidebar_visible { Focus::Sidebar } else { Focus::Text };
                }
                _ => self.focus = Focus::Text,
            }
            return;
        }
        if tok == "ctrl-w" {
            self.pending = vec![tok];
            return;
        }
        if let Some(t) = self.term.as_mut() {
            if t.scroll > 0
                && k.modifiers.contains(KeyModifiers::SHIFT)
                && matches!(k.code, KeyCode::PageUp | KeyCode::PageDown)
            {
                if k.code == KeyCode::PageUp {
                    t.scroll += t.rows as usize / 2;
                } else {
                    t.scroll = t.scroll.saturating_sub(t.rows as usize / 2);
                }
                return;
            }
            if k.modifiers.contains(KeyModifiers::SHIFT) && k.code == KeyCode::PageUp {
                t.scroll += t.rows as usize / 2;
                return;
            }
            t.key(k);
        }
    }

    fn sidebar_key(&mut self, tok: &str) -> bool {
        let n = self.sidebar_items.len();
        match tok {
            "j" | "down" => self.sidebar_sel = (self.sidebar_sel + 1).min(n.saturating_sub(1)),
            "k" | "up" => self.sidebar_sel = self.sidebar_sel.saturating_sub(1),
            "g" | "home" => self.sidebar_sel = 0,
            "G" | "end" => self.sidebar_sel = n.saturating_sub(1),
            "ctrl-d" => self.sidebar_sel = (self.sidebar_sel + 10).min(n.saturating_sub(1)),
            "ctrl-u" => self.sidebar_sel = self.sidebar_sel.saturating_sub(10),
            "enter" | "l" | "right" | "o" => {
                self.sidebar_open(self.sidebar_sel);
                if tok == "enter" || tok == "o" {
                    self.focus = Focus::Text;
                    if self.geo.sidebar_overlay {
                        self.sidebar_visible = true;
                    }
                }
            }
            "h" | "left" => {
                // Go to the chapter of this item
                let i = self.sidebar_sel;
                if let Some(it) = self.sidebar_items.get(i) {
                    if it.depth > 0 {
                        if let Some(p) = self.sidebar_items[..i].iter().rposition(|x| x.depth == 0) {
                            self.sidebar_sel = p;
                        }
                    }
                }
            }
            "za" | "space" => {
                if let Some(it) = self.sidebar_items.get(self.sidebar_sel).cloned() {
                    if let Some(l) = it.heading_line {
                        if let Some(h) = self.layout.headings.iter().position(|h| h.line == l) {
                            self.fold_heading(h, None);
                        }
                    }
                }
            }
            "esc" | "tab" | "q" => self.focus = Focus::Text,
            _ => return false,
        }
        true
    }

    fn normal_key(&mut self, k: KeyEvent) {
        let tok = key_token(&k);
        if self.focus == Focus::Sidebar && self.pending.is_empty() && self.sidebar_key(&tok) {
            return;
        }
        if self.focus == Focus::Sidebar && tok == "ctrl-w" {
            self.pending = vec![tok];
            return;
        }
        if self.focus == Focus::Sidebar && self.pending.first().is_some_and(|p| p == "ctrl-w") {
            self.pending.clear();
            match tok.as_str() {
                "j" | "l" | "w" | "ctrl-w" | "right" | "down" => {
                    self.focus =
                        if self.term_visible && tok != "l" && tok != "right" { Focus::Terminal } else { Focus::Text }
                }
                _ => self.focus = Focus::Text,
            }
            return;
        }
        if tok == "esc" {
            self.pending.clear();
            self.count = None;
            self.selected_link = None;
            if self.search.is_some() {
                self.search = None;
            }
            return;
        }
        if self.pending.is_empty() {
            if let KeyCode::Char(c @ '0'..='9') = k.code {
                if !k.modifiers.contains(KeyModifiers::CONTROL) && (c != '0' || self.count.is_some()) {
                    let d = c as usize - '0' as usize;
                    self.count = Some(self.count.unwrap_or(0).saturating_mul(10).saturating_add(d).min(100_000));
                    return;
                }
            }
        }
        self.pending.push(tok);
        match self.keymap.lookup(&self.pending) {
            Lookup::Action(a) => {
                self.pending.clear();
                let count = self.count.take();
                self.action(a, count);
            }
            Lookup::Pending => {}
            Lookup::None => {
                let last = self.pending.pop();
                let had = !self.pending.is_empty();
                self.pending.clear();
                // Try the last key on its own ("gq" → "q")
                if had {
                    if let Some(l) = last {
                        if let Lookup::Action(a) = self.keymap.lookup(&[l]) {
                            let count = self.count.take();
                            self.action(a, count);
                            return;
                        }
                    }
                }
                self.count = None;
            }
        }
    }

    pub fn action(&mut self, a: Action, count: Option<usize>) {
        let n = count.unwrap_or(1) as isize;
        let h = self.view_h() as isize;
        if !matches!(a, Action::NextLink | Action::PrevLink | Action::Open | Action::Peek)
            && !matches!(a, Action::LinkHints | Action::CopyUrlHints)
        {
            self.selected_link = None;
        }
        match a {
            Action::Down => self.move_cursor(n),
            Action::Up => self.move_cursor(-n),
            Action::HalfDown => self.page_move(h / 2 * n),
            Action::HalfUp => self.page_move(-(h / 2) * n),
            Action::PageDown => self.page_move((h - 2).max(1) * n),
            Action::PageUp => self.page_move(-(h - 2).max(1) * n),
            Action::ScrollDown => self.scroll_by(n),
            Action::ScrollUp => self.scroll_by(-n),
            Action::Top => {
                self.push_jump();
                self.cursor = count.map(|c| c.saturating_sub(1)).unwrap_or(0);
                if count.is_none() {
                    self.top = 0;
                }
                self.clamp();
            }
            Action::Bottom => {
                self.push_jump();
                self.cursor = match count {
                    Some(c) => c.saturating_sub(1),
                    None => self.layout.lines.len().saturating_sub(1),
                };
                self.clamp();
            }
            Action::ScreenTop => {
                self.cursor = self.top + self.config.scrolloff.min(self.top);
                self.clamp();
            }
            Action::ScreenMiddle => {
                let n = self.layout.lines.len();
                self.cursor = (self.top + (h as usize).min(n.saturating_sub(self.top)) / 2).min(n.saturating_sub(1));
                self.clamp();
            }
            Action::ScreenBottom => {
                self.cursor = (self.top + h as usize).saturating_sub(1 + self.config.scrolloff);
                self.clamp();
            }
            Action::Center => {
                self.top = self.cursor.saturating_sub(h as usize / 2);
                self.clamp();
            }
            Action::CursorTop => {
                self.top = self.cursor.saturating_sub(self.config.scrolloff);
                self.clamp();
            }
            Action::CursorBottom => {
                self.top = (self.cursor + self.config.scrolloff + 1).saturating_sub(h as usize);
                self.clamp();
            }
            Action::Percent => {
                let p = count.unwrap_or(50).min(100);
                self.push_jump();
                self.cursor = self.layout.lines.len().saturating_sub(1) * p / 100;
                self.clamp();
            }
            Action::NextPara | Action::PrevPara => {
                let fwd = a == Action::NextPara;
                for _ in 0..n {
                    self.cursor = self.find_line(fwd, |l, _| l.text().trim().is_empty() && l.fill.is_none());
                }
                self.clamp();
            }
            Action::NextSection | Action::PrevSection => {
                let fwd = a == Action::NextSection;
                for _ in 0..n {
                    self.cursor = self.find_line(fwd, |l, _| l.heading.is_some());
                }
                self.top = self.cursor.saturating_sub(1);
                self.clamp();
            }
            Action::NextBlock | Action::PrevBlock => {
                let fwd = a == Action::NextBlock;
                for _ in 0..n {
                    self.jump_target(fwd, |k| matches!(k, TargetKind::Term { .. } | TargetKind::Code { .. }));
                }
            }
            Action::NextFigure | Action::PrevFigure => {
                let fwd = a == Action::NextFigure;
                for _ in 0..n {
                    self.jump_target(fwd, |k| matches!(k, TargetKind::Figure { .. } | TargetKind::Table { .. }));
                }
            }
            Action::NextChapter => self.chapter_step(n),
            Action::PrevChapter => self.chapter_step(-n),
            Action::ScrollLeft | Action::ScrollRight => {
                let d = if a == Action::ScrollLeft { -8 } else { 8 } * n;
                if !self.scroll_block(self.cursor, d) {
                    self.toast("Only code and tables wider than the text scroll sideways");
                }
            }
            Action::Search => self.mode = Mode::Search { input: String::new(), saved: (self.cursor, self.top) },
            Action::SearchNext => {
                self.push_jump();
                for _ in 0..n {
                    self.search_jump(true, false);
                }
            }
            Action::SearchPrev => {
                self.push_jump();
                for _ in 0..n {
                    self.search_jump(false, false);
                }
            }
            Action::SearchWord => {
                if let Some(w) = self.word_at_cursor() {
                    self.search = Some(SearchState { pattern: w.to_lowercase(), hits: Vec::new() });
                    self.refresh_search();
                    self.search_jump(true, false);
                }
            }
            Action::Find => self.open_find(),
            Action::Chapters => self.open_chapters(),
            Action::LinkHints => self.start_hints(HintPurpose::OpenLink),
            Action::CopyUrlHints => self.start_hints(HintPurpose::CopyUrl),
            Action::CopyHints => self.start_hints(HintPurpose::Copy),
            Action::YankCommands => self.yank_cursor('c'),
            Action::YankOutput => self.yank_cursor('o'),
            Action::YankBlock => self.yank_cursor('b'),
            Action::YankLine => self.yank_cursor('y'),
            Action::Send | Action::SendRun => {
                let run = a == Action::SendRun;
                match self.target_at_cursor().filter(|t| self.command_text(*t).is_some()) {
                    Some(t) => self.send_target(t, run),
                    None => self.start_hints(HintPurpose::Send { run }),
                }
            }
            Action::Open => self.open_at_cursor(),
            Action::Peek => self.peek(),
            Action::NextLink | Action::PrevLink => self.cycle_link(a == Action::NextLink),
            Action::FoldToggle => self.fold_at_cursor(None),
            Action::FoldOpen => self.fold_at_cursor(Some(false)),
            Action::FoldClose => self.fold_at_cursor(Some(true)),
            Action::FoldAll => self.fold_all(true),
            Action::UnfoldAll => self.fold_all(false),
            Action::Back => self.back(),
            Action::Forward => self.forward(),
            Action::SetMark => self.mode = Mode::Mark { set: true },
            Action::GotoMark => self.mode = Mode::Mark { set: false },
            Action::Bookmark => self.add_bookmark(),
            Action::Bookmarks => self.open_bookmarks(),
            Action::Commands => self.open_commands(),
            Action::Highlights => self.open_highlights(),
            Action::Visual => self.mode = Mode::Visual { anchor: self.cursor },
            Action::Command => self.mode = Mode::Command { input: String::new() },
            Action::Help => self.mode = Mode::Help { scroll: 0 },
            Action::Quit => self.quit = true,
            Action::ToggleSidebar => {
                if self.geo.frame.width < 100 {
                    // Narrow: the sidebar is an overlay that has the focus
                    if self.focus == Focus::Sidebar {
                        self.focus = Focus::Text;
                    } else {
                        self.sidebar_visible = true;
                        self.focus = Focus::Sidebar;
                        self.sidebar_sel = self.sidebar_current();
                    }
                } else {
                    self.sidebar_visible = !self.sidebar_visible;
                    if !self.sidebar_visible && self.focus == Focus::Sidebar {
                        self.focus = Focus::Text;
                    }
                }
                self.state.sidebar = Some(self.sidebar_visible);
                self.needs_clear = true;
            }
            Action::FocusSidebar => {
                self.sidebar_visible = true;
                self.focus = Focus::Sidebar;
                self.sidebar_sel = self.sidebar_current();
            }
            Action::ToggleTerminal => self.toggle_terminal(),
            Action::FocusTerminal => {
                if self.term.as_ref().is_some_and(|t| !t.exited) {
                    self.term_visible = true;
                    self.focus = Focus::Terminal;
                } else {
                    self.start_terminal();
                    if self.term.is_some() {
                        self.focus = Focus::Terminal;
                    }
                }
            }
            Action::ToggleColors => {
                let next = self.next_colors();
                self.set_colors(next);
                self.toast(self.colors_message());
            }
            Action::ToggleDark => {
                let dark = !self.theme.dark;
                self.set_dark(dark);
                self.toast(self.colors_message());
            }
            Action::PickScheme => self.open_schemes(),
            Action::PickStyle => self.open_styles(),
            Action::FindAll => self.open_find_all(),
            Action::ManPage => self.man_at_cursor(),
            Action::ManPages => self.open_mans(),
            Action::Tldr => self.tldr_at_cursor(),
            Action::DocLookup => self.doc_at_cursor(),
            Action::FullArticle => self.toggle_full_article(),
            Action::Refresh => self.refresh_book(),
            Action::ToggleMouse => {
                self.mouse = !self.mouse;
                self.mouse_changed = true;
                self.state.mouse = Some(self.mouse);
                self.toast(if self.mouse {
                    "Mouse on (Shift-drag selects text)"
                } else {
                    "Mouse off (the terminal selects text)"
                });
            }
            Action::ToggleImages => {
                if self.images.picker.is_none() {
                    self.toast("Images aren't available in this terminal");
                } else {
                    self.images_on = !self.images_on;
                    self.layout_dirty = true;
                    self.needs_clear = true;
                    self.toast(if self.images_on { "Images on" } else { "Images off" });
                }
            }
            Action::ToggleCodeStyle => self.set_code_border(!self.theme.code_border),
            Action::ChooseTarget => self.open_targets(),
            Action::OpenBook => self.open_library(),
            Action::OpenWeb => self.open_web(),
            Action::WiderText => {
                self.config.width = (self.config.width + 10).min(400);
                self.layout_dirty = true;
                self.compute_geo(self.geo.frame);
                self.toast(format!("Width {}", self.config.width));
            }
            Action::Toggles => self.open_toggles(),
            Action::ToggleSmoothScroll => {
                self.config.smooth_scroll = !self.config.smooth_scroll;
                self.toast(if self.config.smooth_scroll { "Smooth scrolling on" } else { "Smooth scrolling off" });
            }
            Action::ResetWidth => {
                self.config.width = self.default_width;
                self.layout_dirty = true;
                self.compute_geo(self.geo.frame);
                self.toast(format!("Width {}", self.config.width));
            }
            Action::ToggleOutlineWrap => {
                self.sidebar_wrap = !self.sidebar_wrap;
                self.state.sidebar_wrap = Some(self.sidebar_wrap);
                self.state.save();
                self.toast(if self.sidebar_wrap {
                    "Long titles in the outline wrap"
                } else {
                    "Long titles in the outline are cut off"
                });
            }
            Action::ReadAloud => self.read_aloud(),
            Action::ToggleReadingTime => {
                self.reading_time = !self.reading_time;
                self.state.reading_time = Some(self.reading_time);
                self.state.save();
                self.toast(if self.reading_time { "Reading time in the status line" } else { "No reading time" });
            }
            Action::ToggleOutlineMarks => {
                self.sidebar_marks = !self.sidebar_marks;
                self.state.sidebar_marks = Some(self.sidebar_marks);
                self.state.save();
                self.toast(if self.sidebar_marks {
                    "✓ after chapters you've read"
                } else {
                    "No ✓ after chapters you've read"
                });
            }
            Action::NarrowerText => {
                self.config.width = self.config.width.saturating_sub(10).max(40);
                self.layout_dirty = true;
                self.compute_geo(self.geo.frame);
                self.toast(format!("Width {}", self.config.width));
            }
        }
    }

    pub fn set_code_border(&mut self, border: bool) {
        self.theme.code_border = border;
        self.state.code_blocks = Some(if border { "border" } else { "fill" }.into());
        self.needs_clear = true;
        self.toast(if border { "Code blocks with a border" } else { "Code blocks with a background" });
    }

    fn add_bookmark(&mut self) {
        let here = self.here();
        let section = self
            .layout
            .heading_at(self.cursor)
            .map(|h| {
                let h = &self.layout.headings[h];
                match &h.number {
                    Some(n) => format!("{n} {}", h.title),
                    None => h.title.clone(),
                }
            })
            .unwrap_or_else(|| self.page.title.clone());
        let line = self.lines_text(self.cursor, self.cursor);
        let line = line.trim();
        let label = if line.is_empty() || section.ends_with(line) || line.ends_with(&section) {
            section.clone()
        } else {
            format!("{section}: {line}")
        };
        let label: String = label.chars().take(90).collect();
        let key = self.book.source.key();
        self.state.books.entry(key).or_default().bookmarks.push(Bookmark { at: here, label });
        self.state.save();
        self.toast(format!("Bookmarked: {section}"));
    }

    fn open_web(&mut self) {
        let anchor =
            self.layout.heading_at(self.cursor).and_then(|h| self.layout.headings[h].id.clone()).or_else(|| {
                // The nearest anchor above the cursor
                self.layout
                    .anchors
                    .iter()
                    .filter(|(_, l)| **l <= self.cursor)
                    .max_by_key(|(_, l)| **l)
                    .map(|(a, _)| a.clone())
            });
        let path = match &anchor {
            Some(a) => format!("{}#{a}", self.page.href),
            None => self.page.href.clone(),
        };
        let url = self
            .book
            .source
            .web_url(&path)
            .or_else(|| self.book.info.site_url.as_ref().map(|s| format!("{s}{path}")))
            .or_else(|| self.book.source.local_path(&self.page.href).map(|p| format!("file://{}", p.display())));
        match url {
            Some(u) => {
                let _ = open::that_detached(&u);
                self.toast(format!("Opened {u}"));
            }
            None => self.toast("This book has no web address"),
        }
    }

    fn find_line(&self, fwd: bool, pred: impl Fn(&crate::layout::Line, usize) -> bool) -> usize {
        let n = self.layout.lines.len();
        if fwd {
            let mut i = self.cursor + 1;
            while i < n {
                if pred(&self.layout.lines[i], i) && !pred(&self.layout.lines[i - 1], i - 1) {
                    return i;
                }
                i += 1;
            }
            n.saturating_sub(1)
        } else {
            let mut i = self.cursor;
            while i > 0 {
                i -= 1;
                if pred(&self.layout.lines[i], i) && (i == 0 || !pred(&self.layout.lines[i - 1], i - 1)) {
                    return i;
                }
            }
            0
        }
    }

    fn jump_target(&mut self, fwd: bool, pred: impl Fn(&TargetKind) -> bool) {
        let cur = self.target_at_cursor();
        let t = if fwd {
            self.layout
                .targets
                .iter()
                .enumerate()
                .find(|(i, t)| pred(&t.kind) && t.start > self.cursor && Some(*i) != cur)
        } else {
            self.layout
                .targets
                .iter()
                .enumerate()
                .rev()
                .find(|(i, t)| pred(&t.kind) && t.start < self.cursor && Some(*i) != cur)
        };
        match t {
            Some((_, t)) => {
                let (s, e) = (t.start, t.end);
                self.cursor = (s + 1).min(e.saturating_sub(1)).max(s);
                // Show the whole block if it fits
                let h = self.view_h();
                if e > self.top + h || s < self.top {
                    self.top = s.saturating_sub(2);
                }
                self.clamp();
            }
            None => self.toast(if fwd { "No more blocks below" } else { "No more blocks above" }),
        }
    }

    fn cycle_link(&mut self, fwd: bool) {
        let links = &self.screen_links;
        if links.is_empty() {
            self.toast("No links on screen");
            return;
        }
        let cur = self.selected_link.and_then(|(line, l)| links.iter().position(|s| s.line == line && s.link == l));
        let next = match cur {
            Some(i) => {
                if fwd {
                    (i + 1) % links.len()
                } else {
                    (i + links.len() - 1) % links.len()
                }
            }
            None => {
                if fwd {
                    links.iter().position(|s| s.line >= self.cursor).unwrap_or(0)
                } else {
                    links.iter().rposition(|s| s.line <= self.cursor).unwrap_or(links.len() - 1)
                }
            }
        };
        let s = links[next].clone();
        self.selected_link = Some((s.line, s.link));
        self.cursor = s.line;
        self.clamp();
        let href = self.page.links[s.link].href.clone();
        self.toast(href);
    }

    fn picker_key(&mut self, k: KeyEvent, p: &mut Picker) {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        let visible = Self::filtered_items(p);
        let n = visible.len();
        let mv = |p: &mut Picker, d: isize| {
            if n > 0 {
                p.selected = (p.selected as isize + d).clamp(0, n as isize - 1) as usize;
            }
        };
        match k.code {
            KeyCode::Esc => return,
            KeyCode::Enter => {
                if let Some(i) = visible.get(p.selected) {
                    let a = p.items[*i].action.clone();
                    self.pick(a);
                }
                return;
            }
            KeyCode::Down | KeyCode::Tab => mv(p, 1),
            KeyCode::Up | KeyCode::BackTab => mv(p, -1),
            KeyCode::PageDown => mv(p, 10),
            KeyCode::PageUp => mv(p, -10),
            KeyCode::Char('n') | KeyCode::Char('j') if ctrl => mv(p, 1),
            KeyCode::Char('p') | KeyCode::Char('k') if ctrl => mv(p, -1),
            KeyCode::Char('d') if ctrl => mv(p, 10),
            KeyCode::Char('u') if ctrl => {
                p.input.clear();
                p.selected = 0;
            }
            KeyCode::Char('c') if ctrl => return,
            KeyCode::Char('d') if p.kind == PickerKind::Highlights && p.input.is_empty() => {
                if let Some(i) = visible.get(p.selected).copied() {
                    if let PickAction::Location(loc) = &p.items[i].action {
                        let key = self.book.source.key();
                        if let Some(b) = self.state.books.get_mut(&key) {
                            b.highlights.retain(|h| !(h.page == loc.page && h.units.contains(&loc.unit)));
                        }
                        self.state.save();
                        p.items.remove(i);
                        p.selected = p.selected.min(p.items.len().saturating_sub(1));
                        if p.items.is_empty() {
                            return;
                        }
                    }
                }
            }
            KeyCode::Char('d') if p.kind == PickerKind::Bookmarks && p.input.is_empty() => {
                if let Some(i) = visible.get(p.selected).copied() {
                    if let PickAction::Location(loc) = &p.items[i].action {
                        let key = self.book.source.key();
                        if let Some(b) = self.state.books.get_mut(&key) {
                            b.bookmarks.retain(|x| &x.at != loc);
                        }
                        self.state.save();
                        p.items.remove(i);
                        p.selected = p.selected.min(p.items.len().saturating_sub(1));
                        if p.items.is_empty() {
                            return;
                        }
                    }
                }
            }
            KeyCode::Char(c) if !ctrl => {
                p.input.push(c);
                p.selected = 0;
            }
            KeyCode::Backspace => {
                p.input.pop();
                p.selected = 0;
            }
            _ => {}
        }
        let kind = p.kind;
        self.mode = Mode::Picker(std::mem::replace(
            p,
            Picker { kind, title: String::new(), input: String::new(), items: Vec::new(), selected: 0, scroll: 0 },
        ));
        if kind == PickerKind::Find && matches!(k.code, KeyCode::Char(_) | KeyCode::Backspace) && !ctrl
            || kind == PickerKind::Find && ctrl && k.code == KeyCode::Char('u')
        {
            self.update_find();
        }
        if kind == PickerKind::FindAll
            && (matches!(k.code, KeyCode::Char(_) | KeyCode::Backspace) && !ctrl
                || ctrl && k.code == KeyCode::Char('u'))
        {
            self.update_find_all();
        }
        if kind == PickerKind::Schemes {
            self.preview_scheme();
        }
        if kind == PickerKind::Styles {
            self.preview_style();
        }
    }

    fn popup_key(&mut self, k: KeyEvent, p: &mut Popup) {
        let n = p.layout.lines.len();
        let tok = key_token(&k);
        match tok.as_str() {
            "esc" | "q" | "K" => return,
            "j" | "down" | "ctrl-e" => p.scroll = (p.scroll + 1).min(n.saturating_sub(1)),
            "k" | "up" | "ctrl-y" => p.scroll = p.scroll.saturating_sub(1),
            "ctrl-d" | "space" | "pagedown" => p.scroll = (p.scroll + 10).min(n.saturating_sub(1)),
            "ctrl-u" | "pageup" => p.scroll = p.scroll.saturating_sub(10),
            "h" | "left" => p.hscroll = p.hscroll.saturating_sub(8),
            "l" | "right" => p.hscroll += 8,
            "g" => p.scroll = 0,
            "G" => p.scroll = n.saturating_sub(1),
            "y" => {
                let t: Vec<String> = p.layout.lines.iter().map(|l| l.text().trim_end().to_string()).collect();
                let t = t.join("\n");
                self.copy(t.trim_matches('\n'), "text");
            }
            "enter" => {
                if let Some((href, anchor)) = p.goto.clone() {
                    self.goto(&href, anchor.as_deref(), true);
                    return;
                }
            }
            "f" => {
                // Open the first external link in the popup
                let link = p.layout.lines.iter().flat_map(|l| l.segs.iter()).find_map(|s| s.link);
                if let Some(l) = link {
                    let link = p.page.links[l].clone();
                    self.follow(&link);
                    return;
                }
            }
            _ => {}
        }
        let taken = std::mem::replace(
            p,
            Popup {
                title: String::new(),
                layout: Layout::default(),
                page: Arc::new(Page::default()),
                scroll: 0,
                hscroll: 0,
                goto: None,
                wide: false,
            },
        );
        self.mode = Mode::Popup(taken);
    }

    pub fn run_command(&mut self, input: &str) {
        let input = input.trim();
        let (cmd, arg) = match input.split_once(' ') {
            Some((c, a)) => (c, a.trim()),
            None => (input, ""),
        };
        if let Ok(n) = cmd.parse::<usize>() {
            // :5 opens chapter 5
            match self.book.find(&n.to_string()) {
                Some(h) => self.goto(&h, None, true),
                None => self.toast(format!("No chapter {n}")),
            }
            return;
        }
        match cmd {
            "q" | "quit" | "q!" | "wq" | "x" => self.quit = true,
            "toc" | "chapters" => self.open_chapters(),
            "refresh" => self.refresh_book(),
            "reload" => self.reload_config(),
            "info" if !arg.is_empty() => {
                if self.book.source.key() != crate::info::PREFIX {
                    self.remember_book();
                }
                self.open_book(&format!("{}{arg}", crate::info::PREFIX));
            }
            "info" => {
                let b = &self.book;
                let pages = b.order.len();
                let loaded = b.order.iter().filter(|h| b.parsed.contains_key(*h)).count();
                self.toast(format!(
                    "{} · {} · {} · {loaded}/{pages} pages loaded",
                    b.info.title,
                    b.format.name(),
                    b.source.key()
                ));
            }
            "open" | "o" | "e" | "book" | "library" if !arg.is_empty() || cmd != "e" => self.open_book(arg),
            "ch" | "chapter" | "c" => match self.book.find(arg) {
                Some(h) => self.goto(&h, None, true),
                None => self.toast(format!("No chapter {arg:?}")),
            },
            "man" if !arg.is_empty() => {
                let spec = arg.split_whitespace().rev().collect::<Vec<_>>();
                let spec = match spec.as_slice() {
                    [name, section] => format!("{name}.{section}"),
                    _ => arg.to_string(),
                };
                self.open_man(&spec);
            }
            "man" => {
                if self.book.source.key() != crate::man::PREFIX {
                    self.remember_book();
                }
                self.open_book(crate::man::PREFIX);
            }
            "save" | "w" | "write" => self.save_settings(),
            "note" => {
                let (a, b) = self.pending_note.take().unwrap_or((self.cursor, self.cursor));
                let note = arg.trim();
                self.highlight(a, b, Some(note.to_string()).filter(|n| !n.is_empty()));
            }
            "hn" => match crate::news::hn_list(arg.trim()) {
                Some(url) => {
                    self.remember_book();
                    self.open_book(&url);
                }
                None => self.toast("Lists of Hacker News: top, new, ask, show"),
            },
            "slashdot" => {
                self.remember_book();
                self.open_book("https://slashdot.org/");
            }
            "lobsters" => {
                self.remember_book();
                self.open_book("https://lobste.rs/");
            }
            "arxiv" if !arg.is_empty() => {
                self.remember_book();
                self.open_book(&format!("{}{}", crate::arxiv::PREFIX, arg.trim()));
            }
            "wikipedia" | "wp" | "wiki" if !arg.is_empty() => {
                if !self.book.source.key().starts_with(crate::wikipedia::PREFIX) {
                    self.remember_book();
                }
                self.open_book(&format!("{}{}", crate::wikipedia::PREFIX, arg.trim()));
            }
            "doc" | "docs" if !arg.is_empty() => {
                // `:doc open` (the doc that fits), `:doc python open`
                let (doc, name) = match arg.split_once(char::is_whitespace) {
                    Some((d, n))
                        if crate::devdocs::downloaded()
                            .iter()
                            .any(|(s, _)| s == d || s.split('~').next() == Some(d)) =>
                    {
                        (Some(d.to_string()), n.trim().to_string())
                    }
                    _ => (None, arg.trim().to_string()),
                };
                self.doc_lookup(&[name], doc);
            }
            "doc" | "docs" => {
                self.open_library();
                if let Mode::Library(lib) = &mut self.mode {
                    lib.section = crate::libpage::Section::Docs;
                }
            }
            "tldr" if !arg.is_empty() => self.open_tldr(arg),
            "tldr" => {
                self.remember_book();
                self.open_book(crate::tldr::PREFIX);
            }
            "tool" => match self.book.tool(arg) {
                Some((href, anchor)) => {
                    self.goto(&href, Some(&anchor), true);
                    if crate::man::find(arg.trim(), None).is_some() {
                        self.toast(format!("{} · gm opens its man page", arg.trim()));
                    }
                }
                None => self.toast(format!("No tool {arg:?} in this book")),
            },
            "find" | "search" | "s" => {
                self.open_find();
                if let Mode::Picker(p) = &mut self.mode {
                    p.input = arg.to_string();
                }
                self.update_find();
            }
            "colors" | "colours" => {
                let mode = match arg {
                    "book" => ColorMode::Book,
                    "terminal" => ColorMode::Terminal,
                    "scheme" => ColorMode::Scheme,
                    _ => self.next_colors(),
                };
                self.set_colors(mode);
                self.toast(self.colors_message());
            }
            "style" if arg.is_empty() => self.open_styles(),
            "style" => self.use_style(arg),
            "scheme" if arg.is_empty() => self.open_schemes(),
            "scheme" => match crate::schemes::get(arg) {
                Some(s) => {
                    self.use_scheme(&s);
                    self.toast(self.colors_message());
                }
                None => self.toast(format!("No scheme {arg:?} (Space C lists them)")),
            },
            "code" => match arg {
                "border" => self.set_code_border(true),
                "fill" | "background" => self.set_code_border(false),
                _ => self.set_code_border(!self.theme.code_border),
            },
            "light" => self.set_dark(false),
            "dark" => self.set_dark(true),
            "width" => match arg.parse::<usize>() {
                Ok(w) if w >= 30 => {
                    self.config.width = w;
                    self.layout_dirty = true;
                    self.compute_geo(self.geo.frame);
                }
                _ => self.toast("Usage: :width 80"),
            },
            "set" => {
                let (k, v) = arg.split_once('=').unwrap_or((arg, ""));
                match k.trim() {
                    "width" => self.run_command(&format!("width {v}")),
                    "mouse" | "nomouse" => {
                        self.mouse = k == "mouse" && v != "off" && v != "false";
                        self.mouse_changed = true;
                    }
                    "images" | "noimages" => {
                        self.images_on = k == "images" && v != "off" && v != "false" && self.images.enabled();
                        self.layout_dirty = true;
                        self.needs_clear = true;
                    }
                    "fold" => {
                        if let Ok(n) = v.trim().parse() {
                            self.config.fold_output_after = n;
                            self.layout_dirty = true;
                        }
                    }
                    "scrolloff" | "so" => {
                        if let Ok(n) = v.trim().parse() {
                            self.config.scrolloff = n;
                        }
                    }
                    "smooth" => self.config.smooth_scroll = v != "off" && v != "false",
                    "hyperlinks" => {
                        self.config.hyperlinks = v != "off" && v != "false";
                        self.needs_clear = true;
                    }
                    "terminal" | "terminal_position" => match v.trim() {
                        p @ ("auto" | "bottom" | "right") => {
                            self.config.terminal_position = p.into();
                            self.needs_clear = true;
                        }
                        _ => self.toast("Where the terminal goes: auto, bottom, or right"),
                    },
                    "clipboard" => {
                        match serde_json::from_value::<crate::clipboard::Method>(serde_json::Value::String(
                            v.trim().into(),
                        )) {
                            Ok(m) => self.config.clipboard = m,
                            Err(_) => self.toast("The clipboard: auto, system, tmux, or osc52"),
                        }
                    }
                    "keys" | "keys_preset" => match v.trim() {
                        p @ ("vim" | "less") => {
                            self.config.keys_preset = p.into();
                            self.keymap = crate::keys::Keymap::new(p, &self.config.keys).0;
                        }
                        _ => self.toast("The keys: vim or less"),
                    },
                    other => self.toast(format!("Unknown setting {other}")),
                }
            }
            "mouse" => {
                self.mouse = arg != "off";
                self.mouse_changed = true;
            }
            "images" if arg.is_empty() => {
                let state = if self.images_on { "on" } else { "off" };
                self.toast(format!("Images {state}: {}", self.images.describe()));
            }
            "images" => {
                self.images_on = arg != "off" && self.images.enabled();
                self.layout_dirty = true;
                self.needs_clear = true;
            }
            "target" | "send" => match arg {
                "tmux" => self.pick(PickAction::SendTo(SendTo::Tmux)),
                "terminal" | "term" => self.pick(PickAction::SendTo(SendTo::Terminal)),
                "clipboard" | "copy" => self.pick(PickAction::SendTo(SendTo::Clipboard)),
                "auto" => {
                    self.send_to = None;
                    self.toast(format!("Commands go to: {}", self.target_label()));
                }
                "" => self.open_targets(),
                other => self.toast(format!("Unknown target {other} (tmux, terminal, clipboard)")),
            },
            "run" => match arg {
                "docker" => self.pick(PickAction::RunIn(RunIn::Docker)),
                "local" => self.pick(PickAction::RunIn(RunIn::Local)),
                _ => self.toast("Usage: :run docker or :run local"),
            },
            "terminal" | "term" => self.toggle_terminal(),
            "sidebar" | "outline" => self.action(Action::ToggleSidebar, None),
            // `:help rg`: its --help; `:help` alone: the keys
            "help" | "h" if !arg.is_empty() => {
                self.remember_book();
                self.open_book(&format!("{}{}", crate::cmdhelp::PREFIX, arg.trim()));
            }
            "help" | "h" | "keys" => self.mode = Mode::Help { scroll: 0 },
            "fold" => self.fold_all(true),
            "unfold" => self.fold_all(false),
            "bookmark" | "mark" => self.add_bookmark(),
            "bookmarks" | "marks" => self.open_bookmarks(),
            "web" | "browser" => self.open_web(),
            "next" | "n" => self.chapter_step(1),
            "prev" | "previous" | "p" => self.chapter_step(-1),
            "copy" | "yank" | "y" => match arg {
                "output" => self.yank_cursor('o'),
                "block" => self.yank_cursor('b'),
                _ => self.yank_cursor('c'),
            },
            "" => {}
            other => {
                if let Some(h) = self.book.find(input) {
                    self.goto(&h, None, true);
                } else {
                    self.toast(format!("Unknown command :{other} (try :help)"));
                }
            }
        }
    }

    // ---------------------------------------------------------------- mouse

    fn on_mouse(&mut self, m: MouseEvent) {
        let (x, y) = (m.column, m.row);
        let inside =
            |r: Option<Rect>| r.is_some_and(|r| x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height);
        // Popups and pickers first
        if matches!(self.mode, Mode::Library(_)) {
            if let Mode::Library(mut lib) = std::mem::replace(&mut self.mode, Mode::Normal) {
                let out = lib.mouse(m);
                self.library_outcome(lib, out);
            }
            return;
        }
        match &mut self.mode {
            Mode::Popup(p) => {
                match m.kind {
                    MouseEventKind::ScrollDown => p.scroll = (p.scroll + 3).min(p.layout.lines.len().saturating_sub(1)),
                    MouseEventKind::ScrollUp => p.scroll = p.scroll.saturating_sub(3),
                    MouseEventKind::Down(MouseButton::Left) => self.mode = Mode::Normal,
                    _ => {}
                }
                return;
            }
            Mode::Help { scroll } => {
                match m.kind {
                    MouseEventKind::ScrollDown => *scroll += 3,
                    MouseEventKind::ScrollUp => *scroll = scroll.saturating_sub(3),
                    MouseEventKind::Down(_) => self.mode = Mode::Normal,
                    _ => {}
                }
                return;
            }
            Mode::Picker(p) => {
                match m.kind {
                    MouseEventKind::ScrollDown => p.selected = (p.selected + 1).min(p.items.len().saturating_sub(1)),
                    MouseEventKind::ScrollUp => p.selected = p.selected.saturating_sub(1),
                    MouseEventKind::Down(MouseButton::Left) => {
                        if let Some(row) = picker_row_at(&self.geo, p, y) {
                            let vis = Self::filtered_items(p);
                            if let Some(i) = vis.get(row) {
                                let a = p.items[*i].action.clone();
                                self.pick(a);
                            }
                        } else {
                            self.mode = Mode::Normal;
                        }
                    }
                    _ => {}
                }
                return;
            }
            Mode::Dialog(d) => {
                if let MouseEventKind::Down(MouseButton::Left) = m.kind {
                    if let Some(i) = dialog_option_at(&self.geo, d, y) {
                        let a = d.options[i].1.clone();
                        self.pick(a);
                    }
                }
                return;
            }
            Mode::Image { .. } | Mode::Hints(_) => {
                if let MouseEventKind::Down(_) = m.kind {
                    self.mode = Mode::Normal;
                    self.needs_clear = true;
                }
                return;
            }
            _ => {}
        }
        // Dragging borders
        if let Some(d) = self.drag {
            match m.kind {
                MouseEventKind::Drag(MouseButton::Left) => {
                    match d {
                        Drag::SidebarBorder => {
                            self.sidebar_width = x.saturating_sub(self.geo.frame.x).clamp(16, self.geo.frame.width / 2);
                            self.state.sidebar_width = Some(self.sidebar_width);
                        }
                        Drag::TermBorder => {
                            if let Some(t) = self.geo.term {
                                let right = t.height == self.geo.main.height;
                                let frame = self.geo.frame;
                                self.term_ratio = if right {
                                    1.0 - (x.saturating_sub(self.geo.main.x) as f32
                                        / (self.geo.main.width + t.width) as f32)
                                } else {
                                    1.0 - (y.saturating_sub(frame.y) as f32 / (frame.height.saturating_sub(1)) as f32)
                                }
                                .clamp(0.15, 0.85);
                            }
                        }
                        Drag::Scrollbar => self.scrollbar_jump(y),
                        Drag::SidebarThumb { grab } => self.sidebar_thumb_to(y.saturating_sub(grab)),
                        Drag::Select { anchor } => {
                            if y < self.geo.text.y {
                                self.scroll_by(-1);
                            } else if y >= self.geo.text.y + self.geo.text.height {
                                self.scroll_by(1);
                            }
                            let line = self.line_at_y(y);
                            self.cursor = line;
                            self.clamp();
                            if line != anchor {
                                self.mode = Mode::Visual { anchor };
                            }
                        }
                    }
                    self.layout_dirty |= matches!(d, Drag::SidebarBorder | Drag::TermBorder);
                    return;
                }
                MouseEventKind::Up(_) => {
                    self.drag = None;
                    if let (Drag::Select { anchor }, Mode::Visual { .. }) = (d, &self.mode) {
                        let t = self.lines_text(anchor, self.cursor);
                        self.copy(&t, "selection");
                        self.mode = Mode::Normal;
                    }
                    return;
                }
                _ => {}
            }
        }
        if let Some(t) = self.geo.term {
            let border =
                if t.height == self.geo.main.height { x + 1 == t.x || x == t.x } else { y + 1 == t.y || y == t.y };
            if border
                && matches!(m.kind, MouseEventKind::Down(MouseButton::Left))
                && !inside(Some(Rect {
                    x: t.x + 1,
                    y: t.y + 1,
                    width: t.width.saturating_sub(2),
                    height: t.height.saturating_sub(2),
                }))
            {
                self.drag = Some(Drag::TermBorder);
                return;
            }
            if inside(Some(t)) {
                match m.kind {
                    MouseEventKind::Down(_) => self.focus = Focus::Terminal,
                    k @ (MouseEventKind::ScrollUp | MouseEventKind::ScrollDown) => {
                        if let Some(tp) = self.term.as_mut() {
                            tp.mouse(k);
                        }
                    }
                    _ => {}
                }
                return;
            }
        }
        if let Some(s) = self.geo.sidebar {
            // The border: its scrollbar's thumb scrolls the outline, the
            // rest of it changes the outline's width
            if x == s.x + s.width - 1 && matches!(m.kind, MouseEventKind::Down(MouseButton::Left)) {
                if let Some((top, _)) = self.sidebar_thumb().filter(|&(top, len)| y >= top && y < top + len) {
                    self.drag = Some(Drag::SidebarThumb { grab: y - top });
                    return;
                }
                if !self.geo.sidebar_overlay {
                    self.drag = Some(Drag::SidebarBorder);
                    return;
                }
            }
            if inside(Some(s)) {
                match m.kind {
                    MouseEventKind::ScrollDown => {
                        self.sidebar_scroll += 3;
                        self.sidebar_scrolled = true;
                    }
                    MouseEventKind::ScrollUp => {
                        self.sidebar_scroll = self.sidebar_scroll.saturating_sub(3);
                        self.sidebar_scrolled = true;
                    }
                    MouseEventKind::Down(MouseButton::Left) => {
                        let row = (y - s.y) as usize;
                        if row >= 1 {
                            let row = row - 1 + self.sidebar_scroll;
                            if let Some(&i) = self.sidebar_rows.get(row) {
                                self.sidebar_sel = i;
                                self.sidebar_open(i);
                                if self.geo.sidebar_overlay {
                                    self.focus = Focus::Text;
                                }
                            }
                        }
                    }
                    _ => {}
                }
                return;
            }
        }
        if let Some(sb) = self.geo.scrollbar {
            if x == sb.x && y >= sb.y && y < sb.y + sb.height {
                if let MouseEventKind::Down(MouseButton::Left) = m.kind {
                    self.drag = Some(Drag::Scrollbar);
                    self.scrollbar_jump(y);
                    return;
                }
            }
        }
        // Shift and the wheel: sideways, like the wheel's own sideways
        let shift = m.modifiers.contains(KeyModifiers::SHIFT);
        if shift && matches!(m.kind, MouseEventKind::ScrollDown | MouseEventKind::ScrollUp) {
            if y >= self.geo.text.y && y < self.geo.text.y + self.geo.text.height {
                let line = self.line_at_y(y);
                self.scroll_block(line, if m.kind == MouseEventKind::ScrollDown { 4 } else { -4 });
            }
            return;
        }
        match m.kind {
            MouseEventKind::ScrollDown => {
                self.scroll_by(3);
                if self.focus == Focus::Terminal {
                    self.focus = Focus::Text;
                }
            }
            MouseEventKind::ScrollUp => self.scroll_by(-3),
            // Sideways: only the block under the mouse, if it's wider
            MouseEventKind::ScrollRight | MouseEventKind::ScrollLeft => {
                if y >= self.geo.text.y && y < self.geo.text.y + self.geo.text.height {
                    let line = self.line_at_y(y);
                    let d = if m.kind == MouseEventKind::ScrollRight { 4 } else { -4 };
                    self.scroll_block(line, d);
                }
            }
            MouseEventKind::Down(MouseButton::Left) => {
                self.focus = Focus::Text;
                if matches!(self.mode, Mode::Visual { .. }) {
                    self.mode = Mode::Normal;
                }
                if y < self.geo.text.y || y >= self.geo.text.y + self.geo.text.height {
                    return;
                }
                let line = self.line_at_y(y);
                // A link?
                if let Some(sl) = self.screen_links.iter().find(|s| s.y == y && x >= s.x0 && x < s.x1).cloned() {
                    self.cursor = line;
                    self.clamp();
                    let link = self.page.links[sl.link].clone();
                    self.follow(&link);
                    return;
                }
                // A button?
                let col = self.col_at(line, x);
                if let Some(b) = self
                    .layout
                    .buttons
                    .iter()
                    .find(|b| b.line == line && col >= b.col && col < b.col + b.width)
                    .cloned()
                {
                    self.cursor = line;
                    match b.action {
                        ButtonAction::Copy => {
                            let (text, what) = self.target_text(b.target, 'c');
                            self.copy(&text, what);
                        }
                        ButtonAction::Send => self.send_target(b.target, false),
                        ButtonAction::Toggle => {
                            let unit = self.layout.targets[b.target].unit;
                            self.toggle_unit(unit);
                        }
                    }
                    return;
                }
                self.cursor = line;
                self.clamp();
                if let Some(t) = self.layout.target_at(line) {
                    match self.layout.targets[t].kind {
                        TargetKind::Heading | TargetKind::Callout => {
                            if self.layout.targets[t].start == line {
                                self.fold_at_cursor(None);
                                return;
                            }
                        }
                        TargetKind::Figure { .. } if self.layout.lines[line].image.is_some() => {
                            self.open_at_cursor();
                            return;
                        }
                        _ => {}
                    }
                }
                self.drag = Some(Drag::Select { anchor: line });
            }
            MouseEventKind::Down(MouseButton::Right) => {
                // Right click: copy the block under the mouse
                let line = self.line_at_y(y);
                if let Some(t) = self.layout.target_at(line) {
                    let (text, what) = self.target_text(t, 'c');
                    self.copy(&text, what);
                }
            }
            MouseEventKind::Down(MouseButton::Middle) => {
                let line = self.line_at_y(y);
                self.cursor = line;
                self.peek();
            }
            _ => {}
        }
    }

    /// The outline's scrollbar thumb (on its border), when the outline is
    /// longer than it has room for: (first row on the screen, rows)
    pub fn sidebar_thumb(&self) -> Option<(u16, u16)> {
        let s = self.geo.sidebar?;
        let (n, h) = (self.sidebar_rows.len(), s.height.saturating_sub(1) as usize);
        if n <= h || h == 0 {
            return None;
        }
        let thumb = ((h * h) / n).max(1);
        let scroll = self.sidebar_scroll.min(n - h);
        let pos = ((scroll as f32 / (n - h) as f32) * (h - thumb) as f32).round() as usize;
        Some((s.y + 1 + pos as u16, thumb as u16))
    }

    /// Drag the outline's thumb so its top is at `top` (a screen row)
    fn sidebar_thumb_to(&mut self, top: u16) {
        let (Some(s), Some((_, thumb))) = (self.geo.sidebar, self.sidebar_thumb()) else { return };
        let (n, h) = (self.sidebar_rows.len(), s.height.saturating_sub(1) as usize);
        let room = h.saturating_sub(thumb as usize).max(1);
        let pos = (top.saturating_sub(s.y + 1) as usize).min(room);
        self.sidebar_scroll = ((pos as f32 / room as f32) * (n - h) as f32).round() as usize;
        self.sidebar_scrolled = true;
    }

    fn scrollbar_jump(&mut self, y: u16) {
        let Some(sb) = self.geo.scrollbar else { return };
        let frac = (y.saturating_sub(sb.y)) as f32 / (sb.height.max(1) as f32);
        let n = self.layout.lines.len();
        let h = self.view_h();
        self.top = ((n.saturating_sub(h)) as f32 * frac).round() as usize;
        self.cursor = self.cursor.clamp(self.top, (self.top + h).saturating_sub(1));
        self.clamp();
    }

    fn line_at_y(&self, y: u16) -> usize {
        let y = y.clamp(self.geo.text.y, self.geo.text.y + self.geo.text.height.saturating_sub(1));
        (self.top + (y - self.geo.text.y) as usize).min(self.layout.lines.len().saturating_sub(1))
    }

    /// The column within a line's logical text for a screen x
    fn col_at(&self, line: usize, x: u16) -> usize {
        let rel = x.saturating_sub(self.geo.text.x) as usize;
        match self.layout.lines.get(line) {
            Some(l) if l.nowrap && rel >= l.prefix_w => rel + self.hscroll_of(line),
            _ => rel,
        }
    }

    pub fn save_state(&mut self) {
        let here = self.location_of(self.cursor);
        let key = self.book.source.key();
        self.state.books.entry(key).or_default().at = Some(here);
        self.state.save();
    }
}

fn trim_layout(lay: &mut Layout) {
    while lay.lines.first().is_some_and(|l| l.text().trim().is_empty() && l.image.is_none()) {
        lay.lines.remove(0);
    }
    while lay.lines.last().is_some_and(|l| l.text().trim().is_empty() && l.image.is_none()) {
        lay.lines.pop();
    }
}

pub fn picker_rect(geo: &Geo, p: &Picker) -> Rect {
    let f = geo.frame;
    if matches!(p.kind, PickerKind::Schemes | PickerKind::Styles | PickerKind::Toggles) {
        // Small and at the bottom right, so the page it previews shows
        let w = (f.width.saturating_sub(4)).clamp(20, 72);
        let h = (p.items.len() as u16 + 4).min(f.height.saturating_sub(4) / 2).max(6);
        return Rect { x: f.x + f.width - w - 2, y: f.y + f.height.saturating_sub(h + 1), width: w, height: h };
    }
    let w = (f.width.saturating_sub(4)).clamp(20, 110);
    let h = (f.height.saturating_sub(4)).clamp(6, 30);
    Rect { x: f.x + (f.width - w) / 2, y: f.y + (f.height.saturating_sub(h)) / 3, width: w, height: h }
}

fn picker_row_at(geo: &Geo, p: &Picker, y: u16) -> Option<usize> {
    let r = picker_rect(geo, p);
    // Border, input line, separator
    let first = r.y + 3;
    let rows = r.height.saturating_sub(4) as usize;
    if y >= first && ((y - first) as usize) < rows {
        let per = if matches!(p.kind, PickerKind::Find | PickerKind::FindAll) { 2 } else { 1 };
        return Some(p.scroll + (y - first) as usize / per);
    }
    None
}

pub fn dialog_rect(geo: &Geo, d: &Dialog) -> Rect {
    let f = geo.frame;
    let w = (f.width.saturating_sub(4)).min(84);
    let h = (d.lines.len() + d.options.len() + 5) as u16;
    Rect {
        x: f.x + (f.width.saturating_sub(w)) / 2,
        y: f.y + (f.height.saturating_sub(h)) / 3,
        width: w,
        height: h.min(f.height),
    }
}

fn dialog_option_at(geo: &Geo, d: &Dialog, y: u16) -> Option<usize> {
    let r = dialog_rect(geo, d);
    let first = r.y + 1 + d.lines.len() as u16 + 1;
    if y >= first && ((y - first) as usize) < d.options.len() {
        return Some((y - first) as usize);
    }
    None
}

const COMMANDS: &[&str] = &[
    "quit",
    "note",
    "toc",
    "chapter",
    "tool",
    "man",
    "tldr",
    "doc",
    "hn",
    "slashdot",
    "lobsters",
    "wikipedia",
    "arxiv",
    "find",
    "colors",
    "scheme",
    "style",
    "light",
    "dark",
    "width",
    "set",
    "mouse",
    "images",
    "info",
    "refresh",
    "reload",
    "target",
    "run",
    "terminal",
    "sidebar",
    "help",
    "fold",
    "unfold",
    "bookmark",
    "bookmarks",
    "web",
    "next",
    "prev",
    "copy",
];

fn complete_command(input: &str) -> Option<String> {
    if let Some(prefix) = input.strip_prefix("style ") {
        let names: Vec<String> =
            crate::style::presets().into_iter().map(|p| p.name).filter(|n| n.starts_with(prefix.trim())).collect();
        return match names.as_slice() {
            [one] => Some(format!("style {one}")),
            _ => None,
        };
    }
    if let Some(prefix) = input.strip_prefix("scheme ") {
        let names: Vec<String> =
            crate::schemes::all().into_iter().map(|s| s.name).filter(|n| n.starts_with(prefix.trim())).collect();
        return match names.as_slice() {
            [one] => Some(format!("scheme {one}")),
            [] => None,
            many => {
                // As far as they agree
                let first = &many[0];
                let n = (0..first.len())
                    .take_while(|i| many.iter().all(|m| m.as_bytes().get(*i) == first.as_bytes().get(*i)))
                    .count();
                Some(format!("scheme {}", &first[..n]))
            }
        };
    }
    if input.contains(' ') {
        return None;
    }
    let m: Vec<&&str> = COMMANDS.iter().filter(|c| c.starts_with(input)).collect();
    if m.len() == 1 {
        return Some(format!("{} ", m[0]));
    }
    None
}

/// How many words a page has (for the reading time)
pub fn words_of(page: &Page) -> usize {
    crate::search::flat_layout(page).lines.iter().map(|l| l.text().split_whitespace().count()).sum()
}

/// Speak text with the system's speech: macOS's `say`, `espeak-ng`,
/// `espeak`, or `spd-say`; the program, and which one
fn speak(text: &str) -> Option<(std::process::Child, &'static str)> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    // Tests never speak
    if cfg!(test) {
        return None;
    }
    let tries: [(&str, &[&str], bool); 4] = [
        ("say", &["-f", "-"], true),
        ("espeak-ng", &["--stdin"], true),
        ("espeak", &["--stdin"], true),
        ("spd-say", &["--wait"], false),
    ];
    for (prog, args, stdin) in tries {
        let mut cmd = Command::new(prog);
        cmd.args(args).stdout(Stdio::null()).stderr(Stdio::null());
        if !stdin {
            cmd.arg(text);
        }
        let Ok(mut child) = cmd.stdin(if stdin { Stdio::piped() } else { Stdio::null() }).spawn() else { continue };
        if stdin {
            if let Some(mut s) = child.stdin.take() {
                let t = text.to_string();
                std::thread::spawn(move || {
                    let _ = s.write_all(t.as_bytes());
                });
            }
        }
        return Some((child, prog));
    }
    None
}

impl Drop for App {
    /// Quitting stops reading aloud
    fn drop(&mut self) {
        if let Some(mut c) = self.speech.take() {
            let _ = c.kill();
        }
    }
}
