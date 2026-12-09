//! Configuration (`config.toml`, written by you) and state (`state.json`,
//! written by the reader: where you were, your settings, bookmarks).
//!
//! Both live in `$XDG_CONFIG_HOME/<app>` and `$XDG_STATE_HOME/<app>`
//! (`~/.config` and `~/.local/state` by default), where the app is `tomes`
//! or a program built on it (like `dsatcl`). `TOMES_HOME` (or `DSATCL_HOME`)
//! puts both in one directory.

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::clipboard::Method;
use crate::theme::ColorMode;

/// One of the named external sources (not the `Source` trait, which books
/// are read through). These are the names in `[sources] include/exclude`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Service {
    Books,
    Gutenberg,
    StandardEbooks,
    Feeds,
    HackerNews,
    Lobsters,
    Slashdot,
    Wikipedia,
    Arxiv,
    Github,
    Devdocs,
    Man,
    Info,
    Tldr,
    Help,
}

#[allow(dead_code)]
impl Service {
    /// All services, in the order shown by `tomes sources`
    pub const ALL: &'static [Service] = &[
        Service::Books,
        Service::Gutenberg,
        Service::StandardEbooks,
        Service::Feeds,
        Service::HackerNews,
        Service::Lobsters,
        Service::Slashdot,
        Service::Wikipedia,
        Service::Arxiv,
        Service::Github,
        Service::Devdocs,
        Service::Man,
        Service::Info,
        Service::Tldr,
        Service::Help,
    ];

    /// The kebab-case name as it appears in the config and in `tomes sources`
    pub fn name(self) -> &'static str {
        match self {
            Service::Books => "books",
            Service::Gutenberg => "gutenberg",
            Service::StandardEbooks => "standard-ebooks",
            Service::Feeds => "feeds",
            Service::HackerNews => "hacker-news",
            Service::Lobsters => "lobsters",
            Service::Slashdot => "slashdot",
            Service::Wikipedia => "wikipedia",
            Service::Arxiv => "arxiv",
            Service::Github => "github",
            Service::Devdocs => "devdocs",
            Service::Man => "man",
            Service::Info => "info",
            Service::Tldr => "tldr",
            Service::Help => "help",
        }
    }

    /// A one-line description shown in `tomes sources`
    pub fn what(self) -> &'static str {
        match self {
            Service::Books => "curated list of free books (Discover)",
            Service::Gutenberg => "Project Gutenberg ebook catalog",
            Service::StandardEbooks => "Standard Ebooks catalog",
            Service::Feeds => "your feeds (the Feeds tab)",
            Service::HackerNews => "Hacker News stories and discussions",
            Service::Lobsters => "Lobsters stories and discussions",
            Service::Slashdot => "Slashdot news and discussions",
            Service::Wikipedia => "Wikipedia articles",
            Service::Arxiv => "arXiv papers",
            Service::Github => "GitHub repositories",
            Service::Devdocs => "API docs from DevDocs (the Docs tab)",
            Service::Man => "man pages on this computer",
            Service::Info => "Info manuals on this computer",
            Service::Tldr => "tldr pages",
            Service::Help => "a command's --help as a page",
        }
    }

    /// What messages call it ("Hacker News is off")
    pub fn label(self) -> &'static str {
        match self {
            Service::Books => "The list of books",
            Service::Gutenberg => "Project Gutenberg",
            Service::StandardEbooks => "Standard Ebooks",
            Service::Feeds => "Feeds",
            Service::HackerNews => "Hacker News",
            Service::Lobsters => "Lobsters",
            Service::Slashdot => "Slashdot",
            Service::Wikipedia => "Wikipedia",
            Service::Arxiv => "arXiv",
            Service::Github => "GitHub",
            Service::Devdocs => "DevDocs",
            Service::Man => "man",
            Service::Info => "info",
            Service::Tldr => "tldr",
            Service::Help => "help",
        }
    }

    /// The command (`tomes hn`, `:hn`) that opens it, if it has one
    pub fn command(self) -> Option<&'static str> {
        Some(match self {
            Service::HackerNews => "hn",
            Service::Lobsters => "lobsters",
            Service::Slashdot => "slashdot",
            Service::Wikipedia => "wikipedia",
            Service::Arxiv => "arxiv",
            Service::Devdocs => "docs",
            Service::Man => "man",
            Service::Info => "info",
            Service::Tldr => "tldr",
            Service::Help => "help",
            _ => return None,
        })
    }

    /// An error when it's off: "Hacker News is off ([sources] in config.toml)"
    pub fn require(self) -> anyhow::Result<()> {
        if enabled(self) {
            Ok(())
        } else {
            Err(anyhow::anyhow!("{}", self.off_message()))
        }
    }

    pub fn off_message(self) -> String {
        format!("{} is off ([sources] in config.toml)", self.label())
    }

    /// Parse a name; returns `None` for unknown names
    pub fn from_name(s: &str) -> Option<Service> {
        Service::ALL.iter().find(|sv| sv.name() == s).copied()
    }

    /// All names, comma-separated, for error messages
    pub fn names_list() -> String {
        Service::ALL.iter().map(|s| s.name()).collect::<Vec<_>>().join(", ")
    }
}

/// Which sources are on (`[sources]` in `config.toml`)
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Sources {
    /// Only these (sources added in a later version stay off until you add them)
    pub include: Option<Vec<Service>>,
    /// All except these (sources added in a later version come on)
    #[serde(default)]
    pub exclude: Vec<Service>,
}

impl Sources {
    /// Whether `service` is on: in `include` (if set) and not in `exclude`
    pub fn is_enabled(&self, service: Service) -> bool {
        let in_include = self.include.as_ref().is_none_or(|inc| inc.contains(&service));
        let in_exclude = self.exclude.contains(&service);
        in_include && !in_exclude
    }
}

/// Set all service-enabled flags from the configuration, once at start-up
/// Whether a source is on (`[sources]`, read at start-up)
pub fn enabled(s: Service) -> bool {
    crate::env::get().enabled(s)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SendTo {
    Auto,
    Tmux,
    Terminal,
    Clipboard,
}

/// What the reader shows when you start it without a book
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Start {
    /// The book you read last (or the built-in book)
    #[default]
    Last,
    /// The library
    Library,
    /// The welcome page
    Welcome,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RunIn {
    Docker,
    Local,
}

/// What to focus (dim everything else): `none`, `paragraph`, `sentence`, `line`.
/// Used at the top level and inside `[zen]`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FocusKind {
    #[default]
    None,
    Paragraph,
    Sentence,
    Line,
}

impl FocusKind {
    /// Cycle none → paragraph → sentence → line → none.
    pub fn next(self) -> Self {
        match self {
            FocusKind::None => FocusKind::Paragraph,
            FocusKind::Paragraph => FocusKind::Sentence,
            FocusKind::Sentence => FocusKind::Line,
            FocusKind::Line => FocusKind::None,
        }
    }

    /// The name shown in status/toast messages.
    pub fn name(self) -> &'static str {
        match self {
            FocusKind::None => "none",
            FocusKind::Paragraph => "paragraph",
            FocusKind::Sentence => "sentence",
            FocusKind::Line => "line",
        }
    }
}

/// Settings for Zen mode (`[zen]` in `config.toml`).
/// Set `enabled = true` under `[zen]` to start in Zen mode.
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ZenConfig {
    /// Start in Zen mode (default: false)
    pub enabled: bool,
    /// Show the outline in Zen mode (default: false)
    pub outline: bool,
    /// Show the status line in Zen mode (default: false; shown when needed)
    pub status: bool,
    /// Show the tab bar in Zen mode (default: false)
    pub tabs: bool,
    /// Show the scrollbar in Zen mode (default: false)
    pub scrollbar: bool,
    /// Focus kind in Zen mode (default: "paragraph")
    pub focus: FocusKind,
    /// Cursor kind in Zen mode (default: "none")
    pub cursor: CursorKind,
}

impl Default for ZenConfig {
    fn default() -> Self {
        ZenConfig {
            enabled: false,
            outline: false,
            status: false,
            tabs: false,
            scrollbar: false,
            focus: FocusKind::Paragraph,
            cursor: CursorKind::None,
        }
    }
}

/// How tomes handles bidirectional (right-to-left) text.
///
/// - `tomes` (default): tomes reorders and shapes Arabic/Hebrew text itself,
///   so it looks right in kitty, tmux, and other terminals that do not do
///   their own bidi.
/// - `terminal`: leave text in logical order for terminals that do bidi
///   themselves (GNOME Terminal / VTE, Konsole, mlterm, iTerm2 with its
///   "Unicode bidirectional text" option).
/// - `off`: no reordering or shaping; text appears as the HTML source gives
///   it (logical order, unshaped).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BidiMode {
    /// tomes reorders and shapes (default)
    #[default]
    Tomes,
    /// logical order for bidi-capable terminals
    Terminal,
    /// no reordering or shaping
    Off,
}

/// Line numbers beside the text (`line_numbers`), as Vim's `number` and
/// `relativenumber`: the lines as they're on the screen
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LineNumbers {
    #[default]
    Off,
    /// 1, 2, 3, …
    Absolute,
    /// How far each line is from the cursor's (`5j` goes to the one with 5)
    Relative,
    /// Relative, and the cursor line's own number (Vim's `number` and
    /// `relativenumber` together)
    Both,
}

impl LineNumbers {
    pub fn next(self) -> Self {
        match self {
            LineNumbers::Off => LineNumbers::Absolute,
            LineNumbers::Absolute => LineNumbers::Relative,
            LineNumbers::Relative => LineNumbers::Both,
            LineNumbers::Both => LineNumbers::Off,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            LineNumbers::Off => "off",
            LineNumbers::Absolute => "absolute",
            LineNumbers::Relative => "relative",
            LineNumbers::Both => "both",
        }
    }
}

/// Which visual cursor look is active.
///
/// - `line`: highlight the cursor line (default, same as before)
/// - `block`: highlight the whole paragraph/block the cursor is in
/// - `sentence`: highlight the sentence the cursor is on
/// - `text`: no highlight — the cursor is implicit (the first visible line)
/// - `margin`: a marker in the left margin only
/// - `none`: no cursor, `j`/`k` scroll the view
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CursorKind {
    #[default]
    Line,
    Block,
    Sentence,
    Text,
    Margin,
    None,
}

impl CursorKind {
    /// Cycle to the next cursor kind.
    pub fn next(self) -> Self {
        match self {
            CursorKind::Line => CursorKind::Block,
            CursorKind::Block => CursorKind::Sentence,
            CursorKind::Sentence => CursorKind::Text,
            CursorKind::Text => CursorKind::Margin,
            CursorKind::Margin => CursorKind::None,
            CursorKind::None => CursorKind::Line,
        }
    }

    /// The name shown in status/toast messages.
    pub fn name(self) -> &'static str {
        match self {
            CursorKind::Line => "line",
            CursorKind::Block => "block",
            CursorKind::Sentence => "sentence",
            CursorKind::Text => "text",
            CursorKind::Margin => "margin",
            CursorKind::None => "none",
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Without a book: `last` (the book you read last) or `library`
    pub start: Start,
    /// `terminal`, `book`, or `scheme` (overrides the saved choice)
    pub colors: Option<ColorMode>,
    /// The schemes for `colors = "scheme"`, dark and light (override the saved choice)
    pub dark_scheme: Option<String>,
    pub light_scheme: Option<String>,
    /// Light or dark (overrides detection and the saved choice)
    pub dark: Option<bool>,
    /// Maximum width of the text
    pub width: usize,
    /// Code blocks: `fill` (a background) or `border` (a rounded border)
    pub code_blocks: Option<String>,
    /// `auto`, `kitty`, `iterm2`, `sixel`, `halfblocks`, or `none`
    pub images: String,
    /// The tallest an image may be, in rows
    pub max_image_rows: usize,
    pub mouse: Option<bool>,
    /// Clickable links (OSC 8)
    pub hyperlinks: bool,
    pub sidebar: Option<bool>,
    /// Long titles in the outline: wrapped (true) or cut off with … (false)
    pub sidebar_wrap: Option<bool>,
    /// A ✓ after the chapters you've read
    pub sidebar_marks: Option<bool>,
    /// How long the chapter and the book take to read, in the status line
    pub reading_time: Option<bool>,
    /// Fold the output of terminal blocks with more lines than this (0: never)
    pub fold_output_after: usize,
    pub clipboard: Method,
    /// Visual cursor: `line` (default), `block`, `sentence`, `text`, `margin`, or `none`
    pub cursor: CursorKind,
    /// Line numbers: `off` (default), `absolute`, `relative`, or `both`
    pub line_numbers: LineNumbers,
    /// A line at the top with where you are: the page's address
    pub address_bar: bool,
    /// Code blocks show their language and their `⧉ copy` / `▶ send` buttons
    pub code_header: bool,
    /// Where `s` sends commands
    pub send: SendTo,
    /// `auto`, `bottom`, or `right`
    pub terminal_position: String,
    /// Run the follow-along terminal in Docker or locally (overrides the saved choice)
    pub run_in: Option<RunIn>,
    /// The Docker image for the terminal in the reader (default: the one
    /// that comes with the built-in book)
    pub docker_image: Option<String>,
    pub shell: Option<String>,
    /// Lines to keep above and below the cursor
    pub scrolloff: usize,
    /// Animate half-page and page scrolling
    pub smooth_scroll: bool,
    /// `vim` or `less`
    pub keys_preset: String,
    /// Actions and their keys (instead of their own): `next-chapter =
    /// ["ctrl-n", "g t"]`; the older `"ctrl-n" = "next-chapter"` adds a key
    pub keys: HashMap<String, crate::keys::KeyValue>,
    /// Read a book from the web from the cache for this many days after
    /// downloading it, then check the web again (0: always check)
    pub cache_days: u64,
    /// Maximum size of the cache (`cache_dir()`): "500 MB", "1 GB", a number
    /// of bytes, or "0" (no cap). Oldest files are removed first.
    pub cache_size: String,
    /// Where the list of books in the library comes from (`""`: only the
    /// copy built into the program, and yours)
    pub library_url: String,
    /// The width of a cover in the library's grid, in columns
    pub cover_width: u16,
    /// What every element looks like, on top of the default (and a preset)
    pub style: toml::Table,
    /// Which sources are on (default: all)
    pub sources: Sources,
    /// Where `Ctrl-p` starts searching: `"book"` (default), `"section"`,
    /// `"page"`, `"library"`, or `"last"` (keep the last scope across runs)
    pub search_scope: String,
    /// Show the which-key panel after a prefix key (e.g. Space, g, z)
    pub which_key: bool,
    /// Milliseconds to wait before the which-key panel opens (default 300)
    pub which_key_delay: u32,
    /// Global feed filters: items matching any pattern are hidden everywhere
    pub feeds: FeedsConfig,
    /// The tab bar: `"auto"` (shown when the terminal has at least 24 lines),
    /// `"always"`, or `"never"`
    pub tabs: String,
    /// Outline (sidebar) display options
    pub outline: OutlineConfig,
    /// What to focus (dim everything else): `"none"`, `"paragraph"`, `"sentence"`, `"line"`
    pub focus: FocusKind,
    /// Settings for Zen mode (`[zen]` in config.toml; `[zen] enabled = true` starts in Zen mode)
    pub zen: ZenConfig,
    /// How to handle right-to-left text: `"tomes"` (default), `"terminal"`,
    /// or `"off"`
    pub bidi: BidiMode,
}

/// `[feeds]` in `config.toml`
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FeedsConfig {
    /// Patterns to ignore across all feeds: `title:word`, `author:name`,
    /// `link:domain`, or plain text (matches the title)
    pub ignore: Vec<String>,
}

/// `[outline]` in `config.toml`
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OutlineConfig {
    /// Which entry kinds to show: "headings", "comments", "figures",
    /// "tables", "code", "callouts", "equations", "functions"
    pub show: Vec<String>,
    /// Show an icon before non-heading entries
    pub icons: bool,
    /// The tree's guide lines: `"rounded"` (`╰─`), `"square"` (`└─`), or
    /// `"none"` (only the indent)
    pub guides: Guides,
    /// While you scroll the outline, the chapter and sections its top rows
    /// are in stay at the top
    pub sticky: bool,
}

impl Default for OutlineConfig {
    fn default() -> Self {
        OutlineConfig {
            show: vec!["headings".into(), "comments".into(), "functions".into()],
            icons: true,
            guides: Guides::Rounded,
            sticky: true,
        }
    }
}

/// How the outline draws its tree: `[outline] guides`
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Guides {
    #[default]
    Rounded,
    Square,
    None,
}

impl Guides {
    pub fn name(self) -> &'static str {
        match self {
            Guides::Rounded => "rounded",
            Guides::Square => "square",
            Guides::None => "none",
        }
    }

    /// The four pieces: a later sibling's branch, the last one's, a line
    /// going on down, and nothing
    pub fn pieces(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Guides::Rounded => ("├─", "╰─", "│ "),
            Guides::Square => ("├─", "└─", "│ "),
            Guides::None => ("  ", "  ", "  "),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            start: Start::Last,
            colors: None,
            dark_scheme: None,
            light_scheme: None,
            dark: None,
            width: 82,
            code_blocks: None,
            images: "auto".into(),
            max_image_rows: 30,
            mouse: None,
            hyperlinks: true,
            sidebar: None,
            sidebar_wrap: None,
            sidebar_marks: None,
            reading_time: None,
            fold_output_after: 30,
            clipboard: Method::Auto,
            cursor: CursorKind::Line,
            line_numbers: LineNumbers::Off,
            address_bar: false,
            code_header: true,
            send: SendTo::Auto,
            terminal_position: "auto".into(),
            run_in: None,
            docker_image: None,
            shell: None,
            scrolloff: 4,
            smooth_scroll: false,
            keys_preset: "vim".into(),
            keys: HashMap::new(),
            cache_days: 7,
            cache_size: crate::cache::DEFAULT_CACHE_SIZE.into(),
            library_url: crate::library::DEFAULT_URL.into(),
            cover_width: 20,
            style: toml::Table::new(),
            sources: Sources::default(),
            search_scope: "book".into(),
            which_key: true,
            which_key_delay: 300,
            feeds: FeedsConfig::default(),
            tabs: "auto".into(),
            outline: OutlineConfig::default(),
            focus: FocusKind::None,
            zen: ZenConfig::default(),
            bidi: BidiMode::Tomes,
        }
    }
}

static APP: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();

/// `tomes`, or a program built on it: each has its own configuration and state
pub fn set_app(name: &'static str) {
    let _ = APP.set(name);
}

pub fn app_name() -> &'static str {
    APP.get().copied().unwrap_or("tomes")
}

/// `TOMES_HOME` or `DSATCL_HOME` puts the configuration, state, and cache in one directory
#[cfg(not(test))]
fn home_override() -> Option<PathBuf> {
    std::env::var_os(format!("{}_HOME", app_name().to_uppercase())).map(PathBuf::from)
}

/// Tests never read or write anyone's files: their own home, or one for the
/// whole run
#[cfg(test)]
fn home_override() -> Option<PathBuf> {
    static RUN_HOME: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    let own = TEST_HOME.with(|h| h.borrow().clone());
    Some(own.unwrap_or_else(|| {
        RUN_HOME.get_or_init(|| std::env::temp_dir().join(format!("tomes-tests-{}", std::process::id()))).clone()
    }))
}

#[cfg(test)]
thread_local! {
    /// A test's own TOMES_HOME (a test runs on a thread of its own; the
    /// environment is the whole process's)
    static TEST_HOME: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// Run `f` with `TOMES_HOME` as a new temporary directory, on this thread
#[cfg(test)]
pub fn with_test_home<R>(f: impl FnOnce(&std::path::Path) -> R) -> R {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("tomes-test-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    TEST_HOME.with(|h| *h.borrow_mut() = Some(dir.clone()));
    let result = f(&dir);
    TEST_HOME.with(|h| *h.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
    result
}

fn xdg(var: &str, default: &str) -> Option<PathBuf> {
    if let Some(v) = std::env::var_os(var) {
        if !v.is_empty() {
            return Some(PathBuf::from(v));
        }
    }
    dirs::home_dir().map(|h| h.join(default))
}

/// Where automatically cached pages go: `TOMES_HOME/cache`, or the
/// system's cache folder. The OS may empty this when the disk is full.
pub fn cache_dir() -> Option<PathBuf> {
    home_override().map(|h| h.join("cache")).or_else(|| dirs::cache_dir().map(|d| d.join(app_name())))
}

/// Where downloads you chose to keep go: `TOMES_HOME/data`, or the
/// system's data directory (`~/Library/Application Support/tomes` on macOS,
/// `~/.local/share/tomes` on Linux). These are yours and won't be cleared
/// automatically.
pub fn data_dir() -> Option<PathBuf> {
    home_override().map(|h| h.join("data")).or_else(|| dirs::data_dir().map(|d| d.join(app_name())))
}

pub fn config_path() -> Option<PathBuf> {
    home_override()
        .or_else(|| xdg("XDG_CONFIG_HOME", ".config").map(|d| d.join(app_name())))
        .map(|d| d.join("config.toml"))
}

pub fn state_path() -> Option<PathBuf> {
    home_override()
        .or_else(|| xdg("XDG_STATE_HOME", ".local/state").map(|d| d.join(app_name())))
        .map(|d| d.join("state.json"))
}

impl Config {
    /// The style: the default with `[style]` on top, and what's wrong with it
    pub fn style_sheet(&self) -> (crate::style::StyleSheet, Vec<crate::style::Warning>) {
        self.style_sheet_with(None, None)
    }

    /// The style with a preset chosen on the command line (it wins over the
    /// configuration's) or saved (the configuration's wins over it)
    pub fn style_sheet_with(
        &self,
        preset: Option<&str>,
        saved: Option<&str>,
    ) -> (crate::style::StyleSheet, Vec<crate::style::Warning>) {
        let path = config_path().map(|p| p.display().to_string()).unwrap_or_else(|| "config.toml".into());
        let text = config_path().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        crate::style::load_with(&self.style, &text, &path, preset.filter(|p| !p.is_empty()), saved)
    }

    pub fn load() -> (Config, Option<String>) {
        let Some(path) = config_path() else { return (Config::default(), None) };
        match std::fs::read_to_string(&path) {
            Ok(s) => match toml::from_str(&s) {
                Ok(c) => (c, None),
                Err(e) => (Config::default(), Some(format!("{}: {e}", path.display()))),
            },
            Err(_) => (Config::default(), None),
        }
    }
}

/// Set settings in a `config.toml`, keeping the rest of it.
///
/// For flat keys (`mouse = true`): replaces or inserts before the first table.
/// For dotted keys (`outline.show = [...]`): finds/creates `[outline]` section.
pub fn set_values(path: &std::path::Path, values: &[(&str, toml::Value)]) -> anyhow::Result<()> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let first_table =
        |lines: &[String]| lines.iter().position(|l| l.trim_start().starts_with('[')).unwrap_or(lines.len());
    for (key, value) in values {
        if let Some(dot) = key.find('.') {
            let table = &key[..dot];
            let subkey = &key[dot + 1..];
            let section_header = format!("[{table}]");
            let entry = format!("{subkey} = {value}");
            let is_subkey = |l: &str, commented: bool| {
                let l = l.trim_start();
                let l = if commented { l.strip_prefix('#').map(str::trim_start).unwrap_or("") } else { l };
                l.strip_prefix(subkey).is_some_and(|r| r.trim_start().starts_with('='))
            };
            match lines.iter().position(|l| l.trim() == section_header) {
                Some(s) => {
                    let end = s
                        + 1
                        + lines[s + 1..]
                            .iter()
                            .position(|l| l.trim_start().starts_with('['))
                            .unwrap_or(lines.len() - s - 1);
                    if let Some(i) = (s + 1..end).find(|i| is_subkey(&lines[*i], false)) {
                        lines[i] = entry;
                    } else if let Some(i) = (s + 1..end).find(|i| is_subkey(&lines[*i], true)) {
                        lines.insert(i + 1, entry);
                    } else {
                        lines.insert(end, entry);
                    }
                }
                None => {
                    while lines.last().is_some_and(|l: &String| l.trim().is_empty()) {
                        lines.pop();
                    }
                    lines.push(String::new());
                    lines.push(section_header);
                    lines.push(entry);
                }
            }
        } else {
            let line = format!("{key} = {value}");
            let top = first_table(&lines);
            let is = |l: &str, commented: bool| {
                let l = l.trim_start();
                let l = if commented { l.strip_prefix('#').map(str::trim_start).unwrap_or("") } else { l };
                l.strip_prefix(key).is_some_and(|r| r.trim_start().starts_with('='))
            };
            if let Some(i) = (0..top).find(|i| is(&lines[*i], false)) {
                lines[i] = line;
            } else if let Some(i) = (0..top).find(|i| is(&lines[*i], true)) {
                lines.insert(i + 1, line);
            } else {
                let mut at = top;
                while at > 0 && lines[at - 1].trim().is_empty() {
                    at -= 1;
                }
                lines.insert(at, line);
            }
        }
    }
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let mut out = lines.join("\n");
    out.push('\n');
    toml::from_str::<Config>(&out).map_err(|e| anyhow::anyhow!("the file wouldn't be valid: {}", e.message()))?;
    std::fs::write(path, out)?;
    Ok(())
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Location {
    pub page: String,
    pub unit: u32,
    /// Lines into the unit
    pub offset: usize,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Bookmark {
    pub at: Location,
    pub label: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BookState {
    pub at: Option<Location>,
    pub marks: HashMap<char, Location>,
    pub bookmarks: Vec<Bookmark>,
    /// Pages you've opened (a sorted set; saved as a sorted list)
    pub visited: BTreeSet<String>,
    /// Feed items explicitly marked unread (a page href: `items/{id}.html`)
    pub unread_marked: BTreeSet<String>,
    /// Feed items starred with `g s` (a page href: `items/{id}.html`).
    /// Starred items are kept even when the item leaves the archive.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub starred: BTreeSet<String>,
    /// The book's title and where it came from (for the list of books)
    pub title: Option<String>,
    pub location: Option<String>,
    /// When it was last opened (seconds since 1970)
    pub opened: u64,
    /// Where you are: chapter `chapter` (from 1) of `chapters`
    pub chapter: usize,
    pub chapters: usize,
    /// You've been in the last chapter
    pub finished: bool,
    /// The detected format name (e.g. "pkgdown", "Sphinx") saved when the book
    /// was first opened.  Used to classify package-docs sites as Reference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format_name: Option<String>,
    /// Passages you highlighted, some with a note
    pub highlights: Vec<Highlight>,
}

/// A highlighted passage: whole paragraphs and blocks (their units, which
/// stay the same at any width) of a page
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Highlight {
    pub page: String,
    pub units: Vec<u32>,
    /// The chapter, for the list and `tomes notes`
    pub chapter: String,
    pub text: String,
    pub note: Option<String>,
    /// Seconds since 1970
    pub created: u64,
    /// `tomes review`: when it was last shown, and the days until the next
    /// time (doubling each time)
    pub reviewed: u64,
    pub interval: u32,
}

/// Version 2: `visited`, `unread_marked`, `starred` are sets (sorted lists in JSON).
/// Version 1: same fields as Vec (no version key in the file).
/// Version 0: same as 1 (the missing-version sentinel; never written).
/// A file with a version higher than known: read what can be read, keep the
/// file (don't overwrite it; a newer build may have fields we'd lose).
const CURRENT_VERSION: u32 = 2;

/// At most this often between coalesced saves during normal use
const SAVE_INTERVAL: std::time::Duration = std::time::Duration::from_secs(5);

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// Format version; 0 (absent) is treated as version 1 on load
    pub version: u32,
    pub books: HashMap<String, BookState>,
    pub colors: Option<ColorMode>,
    pub dark: Option<bool>,
    pub mouse: Option<bool>,
    pub sidebar: Option<bool>,
    pub sidebar_wrap: Option<bool>,
    pub sidebar_marks: Option<bool>,
    /// How long the chapter and the book take to read, in the status line
    pub reading_time: Option<bool>,
    /// The command palette's commands you used, the last first
    pub recent_commands: Vec<String>,
    /// The API doc (DevDocs) you looked something up in last
    pub last_doc: Option<String>,
    /// Your preferred version per DevDocs family: family name → slug
    /// (e.g. `{"python": "python~3.12"}`); set when you open or switch
    pub docs_versions: HashMap<String, String>,
    pub run_in: Option<RunIn>,
    pub sidebar_width: Option<u16>,
    pub code_blocks: Option<String>,
    /// The library: `list` or `grid`
    pub library_view: Option<String>,
    /// The style preset chosen with `:style` or `Space S`
    pub style: Option<String>,
    /// The color schemes chosen with `:scheme` or `Space C`
    pub dark_scheme: Option<String>,
    pub light_scheme: Option<String>,
    /// The search scope from the last run, when `search_scope = "last"`
    pub last_scope: Option<String>,
    /// Whether to hide read items in feeds (toggled with `g h` / `H`)
    pub hide_read_feeds: bool,

    // ---- not stored ----
    /// Changed since the last write
    #[serde(skip)]
    pub dirty: bool,
    /// When the state was last written (for coalescing)
    #[serde(skip)]
    pub last_saved: Option<std::time::Instant>,
    /// Loaded from a file with a version newer than `CURRENT_VERSION`;
    /// never overwrite it (we might drop fields the newer version added)
    #[serde(skip)]
    pub newer_version: bool,
}

impl State {
    pub fn load() -> State {
        let Some(text) = state_path().and_then(|p| std::fs::read_to_string(p).ok()) else {
            return State::default();
        };
        let file_version = serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|v| v.get("version").and_then(|v| v.as_u64()))
            .map(|v| v as u32)
            .unwrap_or(0); // No "version" key → version 1 (the old format)
        let mut state: State = serde_json::from_str(&text).unwrap_or_default();
        if file_version > CURRENT_VERSION {
            // Newer version: read what we can, but never overwrite the file
            state.newer_version = true;
        }
        state
    }

    /// Mark the state as changed; `save_if_needed` decides when to write.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Write to disk if the state is dirty and either `force` is true (quit)
    /// or enough time has passed since the last save. Does nothing in tests.
    pub fn save_if_needed(&mut self, force: bool) {
        if cfg!(test) {
            return;
        }
        if !self.dirty {
            return;
        }
        if !force {
            if let Some(last) = self.last_saved {
                if last.elapsed() < SAVE_INTERVAL {
                    return;
                }
            }
        }
        if self.newer_version {
            // Don't overwrite a file from a newer version of tomes
            return;
        }
        self.write();
    }

    fn write(&mut self) {
        self.version = CURRENT_VERSION;
        if let Some(p) = state_path() {
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Ok(s) = serde_json::to_string_pretty(self) {
                let tmp = p.with_extension("json.tmp");
                if std::fs::write(&tmp, s).is_ok() {
                    let _ = std::fs::rename(tmp, p);
                }
            }
        }
        self.dirty = false;
        self.last_saved = Some(std::time::Instant::now());
    }
}

pub const EXAMPLE: &str = r#"# Configuration of tomes / dsatcl (all settings are optional)

# start = "last"             # without a book: "last", "library", or "welcome"
# colors = "terminal"        # "book": the book's own palette; "scheme": a color scheme
# dark_scheme = "github-dark"   # the schemes for dark and light (tomes schemes lists them)
# light_scheme = "github-light"
# dark = true                # light or dark (default: follow the terminal)
# code_blocks = "fill"       # or "border" (a rounded border), or "rounded" (round corners)
# width = 82                 # maximum width of the text (82 fits 80-column code)
# images = "auto"            # kitty, iterm2, sixel, halfblocks, or none
# max_image_rows = 30
# mouse = true
# hyperlinks = true          # clickable links (OSC 8)
# sidebar = true
# sidebar_wrap = false       # wrap long titles in the outline instead of cutting them off
# sidebar_marks = true       # a ✓ after chapters you've read
# reading_time = true        # how long the chapter and the book take to read
# fold_output_after = 30     # fold long output (0: never)
# search_scope = "book"      # where Ctrl-p starts: "book", "section", "page", "library", or "last" (keep across runs)
# which_key = true           # show available keys after a prefix (Space, g, z, …)
# which_key_delay = 300      # milliseconds to wait before the panel opens
# cache_days = 7             # read books from the web from the cache for 7 days (0: always check the web)
# cache_size = "500 MB"      # maximum cache size; oldest files go first ("0": no cap)
# library_url = "https://tomes.jeroenjanssens.com/library.toml"  # the list of books ("": don't fetch it)
# cover_width = 20           # covers in the library's grid (v), in columns
# clipboard = "auto"         # system, tmux, or osc52
# send = "auto"              # where `s` sends commands: tmux, terminal, or clipboard
# terminal_position = "auto" # bottom or right
# run_in = "docker"          # or "local"
# docker_image = "datasciencetoolbox/dsatcl2e"  # for :run docker
# shell = "/bin/zsh"
# scrolloff = 4
# smooth_scroll = false
# keys_preset = "vim"        # or "less"

[keys]
# An action and its keys (instead of its default keys); the names are in
# the command palette (Ctrl-p, then >)
# next-chapter = ["ctrl-n", "g t"]
# refresh = "g r"
# half-down = []            # no key

# [sources]
# Which sources are on. No [sources]: all on (including ones a later version adds).
# include = ["books", "wikipedia", "man", "tldr", "devdocs", "github"]  # only these
# exclude = ["hacker-news", "slashdot", "lobsters"]                     # all but these
# (tomes sources lists them all, with whether each is on)
"#;
