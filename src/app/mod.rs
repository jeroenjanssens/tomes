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
use crate::search::Index;
use crate::termpane::{tmux, PtyMsg, TermPane};
use crate::theme::{ColorMode, Theme};

pub use history::History;
pub use loader::{AfterOpen, Loader, OpenRequest, OpenedFrom};
pub use outline::Outline;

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
    /// A page fetched on a background thread: (task id, result).
    /// Used for slow (web) pages in the current book.
    PageOpened(u64, Result<std::sync::Arc<crate::model::Page>, String>),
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
    /// A far search scope returned results: (scope, query, hits).
    /// Dropped if the query no longer matches the picker's current input.
    Found(search_picker::Scope, String, Vec<PickItem>),
    /// A feed was refreshed in the background (url); update the library tab
    FeedRefreshed(String),
    /// A book download made progress: (key, title, done, total pages)
    DownloadProgress(String, String, usize, usize),
    /// A book download completed: (key, title)
    DownloadDone(String, String),
    /// A book download failed: (key, title, error)
    DownloadFailed(String, String, String),
    /// A downloaded book was fetched again in the background (key)
    DownloadRefreshed(String),
    /// Top stories fetched for the Explore page (from HN / Lobsters)
    ExploreStories(Vec<crate::explore::StoryLink>),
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
    /// Jump to a navigation history entry by index
    HistoryIdx(usize),
    /// A result in one of your books: (location, key, page, unit, query)
    BookGoto {
        location: String,
        key: String,
        page: String,
        unit: u32,
        query: String,
    },
    /// Go to a page if it exists in the current book; silently do nothing if not
    TryPage(String),
    /// Switch to another version of a DevDocs family, then try to open the given
    /// page (falling back to the start if that page doesn't exist in the new version)
    DocSwitch {
        slug: String,
        page: String,
    },
    /// Remove all downloaded versions of a DevDocs family (after confirm)
    DocRemoveFamily(String),
    /// Remove the download of a web book (key, title); called from the
    /// confirm dialog shown by `D` in the library.
    RemoveDownload(String, String),
    /// Toggle an outline kind (figures, tables, …) on/off
    ToggleKind(OutlineKind),
    /// Open book-wide listing for this kind
    BookKind(OutlineKind),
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
    /// The unified search picker (Section / Page / Book / Library, and D.4
    /// web scopes). Replaces the old `Find` (Book scope) and `FindAll`
    /// (Library scope).
    Search {
        scope: search_picker::Scope,
    },
    Chapters,
    Bookmarks,
    Targets,
    Schemes,
    Styles,
    /// Settings to switch on and off
    Toggles,
    Highlights,
    /// Which kinds of outline entries to show (figures, tables, …)
    OutlineKinds,
    /// Picker for which kind to show book-wide (from T)
    BookKindKinds,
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
    Popup(Box<Popup>),
    Help { scroll: usize },
    Visual { anchor: usize },
    Dialog(Dialog),
    Image { src: String },
    Mark { set: bool },
    Library(Box<crate::libpage::Library>),
}

/// One entry in the unified navigation history (session-only; not saved)
#[derive(Clone, Debug, PartialEq)]
pub enum HistoryEntry {
    /// A specific position in a book
    Book { key: String, loc: Location },
    /// The library page at a given position
    Library { section: crate::libpage::ModelSection, selected: usize, query: String },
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
    /// The tab bar at the top (None when hidden)
    pub tab_bar: Option<Rect>,
    /// Hit areas for each of the 5 tab labels: (x0, x1, tab_index)
    pub tab_hits: Vec<(u16, u16, usize)>,
    /// Whether a sticky line is showing (populated by draw_text)
    pub sticky_active: bool,
    /// Hit areas for the sticky line's parts: (x0, x1, anchor_id).
    /// Populated by draw_text; used by mouse.rs.
    pub sticky_hits: Vec<(u16, u16, Option<String>)>,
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

/// Direction for comment navigation
pub enum CommentNav {
    Parent,
    Next,
    Prev,
    Root,
}

/// The kind of an outline (sidebar) entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OutlineKind {
    Part,
    #[default]
    Chapter,
    Heading,
    Comment,
    Figure,
    Table,
    Code,
    Callout,
    Equation,
    /// An autodoc function/class/method signature
    Function,
}

impl OutlineKind {
    /// The config string used in `[outline] show`
    pub fn show_key(self) -> &'static str {
        match self {
            OutlineKind::Part | OutlineKind::Chapter | OutlineKind::Heading => "headings",
            OutlineKind::Comment => "comments",
            OutlineKind::Figure => "figures",
            OutlineKind::Table => "tables",
            OutlineKind::Code => "code",
            OutlineKind::Callout => "callouts",
            OutlineKind::Equation => "equations",
            OutlineKind::Function => "functions",
        }
    }
}

#[derive(Clone, Debug)]
pub struct SidebarItem {
    /// Visual depth in the tree (number of ancestors)
    pub depth: u8,
    pub label: String,
    pub href: Option<String>,
    /// Where on its page an outline entry starts
    pub anchor: Option<String>,
    pub heading_line: Option<usize>,
    /// The kind of this outline entry
    pub kind: OutlineKind,
    pub current: bool,
    // ── tree structure ────────────────────────────────────────────────────
    /// Index of the parent node in `Outline::items`, or `None` for a root node
    pub parent: Option<usize>,
    /// Indices of child nodes in `Outline::items`
    pub children: Vec<usize>,
    /// Whether this group is currently expanded (only meaningful when
    /// `is_group()` returns true)
    pub open: bool,
    /// For comment items: total reply count from `HeadingInfo::comment_children`.
    /// Non-zero means this comment has replies even when `children` is empty
    /// (replies are loaded on demand when the user opens the group).
    pub reply_count: usize,
}

impl SidebarItem {
    /// True when this item is a part header
    pub fn is_part(&self) -> bool {
        matches!(self.kind, OutlineKind::Part)
    }

    /// True when this item is a discussion comment
    pub fn is_comment(&self) -> bool {
        matches!(self.kind, OutlineKind::Comment)
    }

    /// True when this item is a group: either it has loaded children, or it
    /// is a comment with known replies that haven't been loaded yet.
    pub fn is_group(&self) -> bool {
        !self.children.is_empty() || self.reply_count > 0
    }

    /// A stable string key used to persist the user's open/close choice
    /// for this node across sidebar rebuilds.
    pub fn node_key(&self) -> String {
        match self.kind {
            OutlineKind::Comment => {
                format!("cmt:{}", self.anchor.as_deref().unwrap_or(&self.label))
            }
            OutlineKind::Part => format!("part:{}", self.label),
            OutlineKind::Figure => {
                format!("fig:{}:{}", self.href.as_deref().unwrap_or(""), self.heading_line.unwrap_or(0))
            }
            OutlineKind::Table => {
                format!("tbl:{}:{}", self.href.as_deref().unwrap_or(""), self.heading_line.unwrap_or(0))
            }
            OutlineKind::Code => {
                format!("code:{}:{}", self.href.as_deref().unwrap_or(""), self.heading_line.unwrap_or(0))
            }
            OutlineKind::Callout => {
                format!("clt:{}:{}", self.href.as_deref().unwrap_or(""), self.heading_line.unwrap_or(0))
            }
            OutlineKind::Equation => {
                format!("eq:{}:{}", self.href.as_deref().unwrap_or(""), self.heading_line.unwrap_or(0))
            }
            OutlineKind::Function => {
                format!("fn:{}:{}", self.href.as_deref().unwrap_or(""), self.heading_line.unwrap_or(0))
            }
            _ => {
                if let Some(anchor) = &self.anchor {
                    format!("sec:{}:{anchor}", self.href.as_deref().unwrap_or(""))
                } else if let Some(href) = &self.href {
                    format!("ch:{href}")
                } else {
                    format!("orphan:{}", self.label)
                }
            }
        }
    }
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
    /// The scope the last search used (session-level; persisted when
    /// `config.search_scope = "last"`)
    pub last_search_scope: search_picker::Scope,
    /// Opening a book, what to do after, and fatal errors
    pub loader: Loader,
    /// The lines a note (`v`, then `n`) is for, while it's typed
    pub pending_note: Option<(usize, usize)>,
    /// A feed found on the current page (`:subscribe` adds it)
    pub pending_feed: Option<(String, String)>, // (url, title)
    /// Unified navigation history (books + library positions), capped at 100
    pub history: History,
    /// A formula couldn't be drawn (said once)
    pub math_failed: bool,
    /// Handle for the in-flight far-scope search. Setting a new one cancels
    /// the old: the background thread checks the token before sending.
    pub far_search_handle: Option<crate::tasks::TaskHandle>,
    /// Whether HN search shows best (by relevance) or newest results
    pub hn_sort: crate::scopes::hn::HnSort,
    pub index: Index,
    pub tx: Sender<Msg>,

    pub page: Arc<Page>,
    pub layout: Layout,
    pub layout_dirty: bool,
    pub folded: HashMap<String, HashSet<u32>>,
    /// Comment ids (e.g. `hn:42`) that are folded, per page href
    pub folded_comments: HashMap<String, HashSet<String>>,
    pub toggled: HashMap<String, HashSet<u32>>,
    pub top: usize,
    pub cursor: usize,
    /// The sentence `(` / `)` last landed on: `(block start line, index in
    /// block)`.  Set by sentence navigation; cleared by any other cursor move
    /// or layout change so `cursor_sentence` falls back to position lookup.
    pub sentence: Option<(usize, usize)>,
    /// How far each wide block (code, output, a table) is scrolled sideways,
    /// by its unit; only that block moves
    pub hscroll: HashMap<u32, usize>,
    pub width: usize,
    pub geo: Geo,

    pub mode: Mode,
    pub focus: Focus,
    pub pending: Vec<String>,
    /// When the current pending prefix started (for the which-key panel delay)
    pub which_key_start: Option<Instant>,
    pub count: Option<usize>,
    pub search: Option<SearchState>,
    pub toast: Option<(String, Instant)>,
    pub selected_link: Option<(usize, usize)>,
    pub screen_links: Vec<ScreenLink>,

    /// Outline / sidebar: items, selection, filter, scroll, comment cache
    pub outline: Outline,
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
    /// DevDocs families already noted with the "older version" toast this session
    pub docs_noted: std::collections::HashSet<String>,
    /// Whether the DevDocs catalog refresh was already requested this session
    pub(crate) asked_docs: bool,
    /// Whether the feed background refresh was already requested this session
    pub(crate) asked_feeds: bool,
    /// Handles for in-flight downloads (key → handle); dropping cancels
    pub(crate) download_handles: HashMap<String, crate::tasks::TaskHandle>,
    /// Library state saved when switching away from the Library tab
    pub(crate) saved_library: Option<Box<crate::libpage::Library>>,
    /// Welcome-page location saved when switching away from the Start tab
    pub(crate) tab_welcome_loc: Option<crate::config::Location>,
    /// The whole book state parked when the user switches to Start or Library
    pub(crate) parked: Option<Box<Parked>>,
    /// Title of the last real book opened (shown in the third tab label)
    pub(crate) tab_reading_title: String,
    /// Welcome-page-style: Explore scroll position saved when switching away
    pub(crate) tab_explore_loc: Option<crate::config::Location>,
    /// Help page scroll position saved when switching away
    pub(crate) tab_help_loc: Option<crate::config::Location>,
    /// Stories last fetched for the Explore page (HN / Lobsters); reused when
    /// the Explore tab is re-opened within the same session.
    pub(crate) explore_stories: Vec<crate::explore::StoryLink>,
    /// Handle for the in-flight Explore story fetch; dropping it cancels.
    pub(crate) explore_task: Option<crate::tasks::TaskHandle>,
    /// Whether Zen mode is active
    pub zen: bool,
    /// The cursor kind before entering Zen mode (restored on exit)
    pub(crate) zen_saved_cursor: Option<crate::config::CursorKind>,
    /// The focus kind before entering Zen mode (restored on exit)
    pub(crate) zen_saved_focus: Option<crate::config::FocusKind>,
}

/// The full reading state saved when switching to the Start tab, so returning
/// costs nothing: no reload, no I/O.
pub(crate) struct Parked {
    pub book: Book,
    pub page: Arc<Page>,
    pub layout: Layout,
    pub layout_dirty: bool,
    pub folded: HashMap<String, HashSet<u32>>,
    pub folded_comments: HashMap<String, HashSet<String>>,
    pub toggled: HashMap<String, HashSet<u32>>,
    pub hscroll: HashMap<u32, usize>,
    pub top: usize,
    pub cursor: usize,
    pub width: usize,
    pub index: Index,
    pub outline: Outline,
    pub search: Option<SearchState>,
    pub page_words: HashMap<String, usize>,
    pub total_pages_loaded: usize,
    pub image_spots: Vec<(String, i16)>,
    pub book_gen: u64,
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
        let last_search_scope = {
            use search_picker::Scope;
            if config.search_scope == "last" {
                state.last_scope.as_deref().and_then(Scope::from_name).unwrap_or(Scope::Book)
            } else {
                Scope::from_name(&config.search_scope).unwrap_or(Scope::Book)
            }
        };
        let zen_start = config.zen.enabled;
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
            last_search_scope,
            loader: Loader::new(),
            pending_note: None,
            pending_feed: None,
            history: History::new(),
            math_failed: false,
            far_search_handle: None,
            hn_sort: crate::scopes::hn::HnSort::default(),
            index: Index::default(),
            tx,
            page,
            layout: Layout::default(),
            layout_dirty: true,
            folded: HashMap::new(),
            folded_comments: HashMap::new(),
            toggled: HashMap::new(),
            top: 0,
            cursor: 0,
            sentence: None,
            hscroll: HashMap::new(),
            width: 80,
            geo: Geo::default(),
            mode: Mode::Normal,
            focus: Focus::Text,
            pending: Vec::new(),
            which_key_start: None,
            count: None,
            search: None,
            toast: None,
            selected_link: None,
            screen_links: Vec::new(),
            outline: Outline::new(sidebar_visible, sidebar_width, sidebar_wrap, sidebar_marks),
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
            docs_noted: std::collections::HashSet::new(),
            asked_docs: false,
            asked_feeds: false,
            download_handles: HashMap::new(),
            saved_library: None,
            tab_welcome_loc: None,
            parked: None,
            tab_reading_title: String::new(),
            tab_explore_loc: None,
            tab_help_loc: None,
            explore_stories: Vec::new(),
            explore_task: None,
            zen: zen_start,
            zen_saved_cursor: None,
            zen_saved_focus: None,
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
}

mod books;
mod colors;
mod commands;
mod copy;
pub mod cursor;
pub(crate) mod feeds;
mod folding;
mod geometry;
mod hints;
pub mod history;
mod keys;
pub mod loader;
mod messages;
mod mouse;
mod navigation;
pub mod outline;
mod pickers;
mod popups;
mod search;
pub mod search_picker;
mod sidebar;
pub mod sticky;
pub(crate) mod tabs;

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

/// How many words a page has (for the reading time)
pub fn words_of(page: &Page) -> usize {
    crate::search::flat_layout(page).lines.iter().map(|l| l.text().split_whitespace().count()).sum()
}

impl Drop for App {
    /// Quitting stops reading aloud
    fn drop(&mut self) {
        if let Some(mut c) = self.speech.take() {
            let _ = c.kill();
        }
    }
}
