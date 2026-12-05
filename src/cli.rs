//! The command line: the reader and the commands (`cat`, `toc`, …), for
//! `tomes` and for programs built on it with a book built in (like dsatcl).

/// `println!`, but stop quietly when the other end of the pipe is gone
/// (`tomes toc | head`), also on Windows
macro_rules! say {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        if writeln!(std::io::stdout(), $($arg)*).is_err() {
            std::process::exit(0);
        }
    }};
}

use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use crossterm::event::{
    self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture, Event,
    KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::terminal::{
    self, BeginSynchronizedUpdate, EndSynchronizedUpdate, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::{execute, queue};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use ratatui_image::picker::{Picker, ProtocolType};

use crate::app::{App, Mode, Msg};
use crate::book::Book;
use crate::config::{Config, State};
use crate::source::{Source, UrlSource};
use crate::theme::{ColorMode, Theme};

use crate::{config, images, keys, layout, library, model, schemes, search, source, ui};

#[derive(Parser)]
// `tomes help CMD` is a command's --help (`tomes --help` is tomes')
#[command(subcommand_precedence_over_arg = true, disable_help_subcommand = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Cmd>,
    /// A book to read: a URL, a directory with a book's output, an HTML file, or an EPUB
    location: Option<String>,
    /// Open this chapter (a number, a file name, or part of the title)
    #[arg(short, long, global = true)]
    chapter: Option<String>,
    /// Colors: `terminal` (your palette), `book` (the book's palette), or `scheme`
    #[arg(long, global = true, value_parser = ["terminal", "book", "scheme"])]
    colors: Option<String>,
    /// Use a color scheme, e.g. `nord` (`schemes` lists them)
    #[arg(long, global = true, value_name = "NAME")]
    scheme: Option<String>,
    /// Use a style preset, e.g. `minimal` (`styles` lists them); with
    /// `config`, print it
    #[arg(long, global = true, value_name = "NAME", num_args = 0..=1, default_missing_value = "")]
    style: Option<String>,
    /// Use the book's light colors
    #[arg(long, global = true, conflicts_with = "dark")]
    light: bool,
    /// Use the book's dark colors
    #[arg(long, global = true)]
    dark: bool,
    /// Images: auto, kitty, iterm2, sixel, halfblocks, or none
    #[arg(long, global = true)]
    images: Option<String>,
    /// Don't show images
    #[arg(long, global = true)]
    no_images: bool,
    /// Don't use the mouse (the terminal selects text as usual)
    #[arg(long, global = true)]
    no_mouse: bool,
    /// Maximum width of the text
    #[arg(long, global = true)]
    width: Option<usize>,
    /// Read the current website instead of the copy in this program
    #[arg(long, global = true)]
    online: bool,
    /// Download a book from the web again instead of reading it from the cache
    #[arg(long, global = true)]
    refresh: bool,
    /// Another book or website (a directory, an HTML file, or a URL)
    /// for any command, e.g. `--book ./_book toc`
    #[arg(short, long, global = true, value_name = "LOCATION")]
    book: Option<String>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Read another book or website: a directory, an HTML file, or a URL
    Open { location: String },
    /// Print a chapter (with colors when the output is a terminal)
    Cat {
        chapter: Option<String>,
        /// Colors: auto, always, or never
        #[arg(long, default_value = "auto")]
        color: String,
    },
    /// Open the library: your books, and free books to read
    Library,
    /// Read the info manuals: all of them (`tomes info`), or one (`tomes info
    /// sed`, or a file: `tomes info sed.info`)
    Info { manual: Option<String> },
    /// Read the tldr pages, the common uses of commands: all of them (`tomes
    /// tldr`), or one (`tomes tldr tar`); from tealdeer's cache, or the web
    Tldr {
        #[arg(num_args = 0..)]
        name: Vec<String>,
    },
    /// Read the man pages: all of them (`tomes man`), or one (`tomes man jq`,
    /// `tomes man 1 printf`)
    Man {
        /// The page, after its section if you like; without one, all of them
        #[arg(num_args = 0..=2)]
        page: Vec<String>,
    },
    /// List every action with its keys (after `[keys]` in the configuration)
    Keys,
    /// Read Hacker News, with the discussions: the front page, or `new`,
    /// `ask`, `show`
    Hn { list: Option<String> },
    /// Read Slashdot, with the discussions
    Slashdot,
    /// API docs from DevDocs: `tomes docs` lists the ones you have, `--all`
    /// every one; `tomes docs python open` reads the entry for `open` (and
    /// downloads the docs the first time)
    Docs {
        /// The docs (`python`, `python~3.14`, `rust`), and what to look up
        #[arg(num_args = 0..)]
        what: Vec<String>,
        /// List every doc DevDocs has
        #[arg(long)]
        all: bool,
    },
    /// A command's --help as a page: `tomes help rg` (`tomes --help` is
    /// tomes')
    Help { command: Option<String> },
    /// Read Lobsters (lobste.rs), with the discussions
    Lobsters,
    /// Read an arXiv paper: `tomes arxiv 2401.04088` (its HTML version, with
    /// the math, or its abstract)
    Arxiv { paper: String },
    /// Read a Wikipedia article: `tomes wikipedia Rust`, `tomes wikipedia
    /// fr:Paris` (another language)
    Wikipedia {
        #[arg(required = true, num_args = 1..)]
        title: Vec<String>,
    },
    /// Print your highlights and notes as Markdown: of one book (a URL or a
    /// path), or of all your books
    Notes {
        book: Option<String>,
        /// markdown, obsidian (front matter, a file per book with --out), or
        /// readwise (its CSV)
        #[arg(long, default_value = "markdown")]
        format: String,
        /// A directory for the files (with --format obsidian): your vault
        #[arg(long, value_name = "DIR")]
        out: Option<PathBuf>,
    },
    /// A few highlights to look at again: the ones that are due (after 1,
    /// 2, 4, … days), then the ones you saw least lately
    Review {
        /// How many
        #[arg(default_value_t = 5)]
        n: usize,
    },
    /// List your feeds, with how many items you haven't read; `--import`
    /// adds the feeds of an OPML file (from another feed reader) to your list
    Feeds {
        /// An OPML file
        #[arg(long, value_name = "FILE")]
        import: Option<PathBuf>,
    },
    /// List the style presets (for `--style`, `:style`, and `preset` in `[style]`)
    Styles {
        /// As JSON, with each preset's TOML
        #[arg(long)]
        json: bool,
    },
    /// List the color schemes (for `--scheme`, `:scheme`, and `dark_scheme`)
    Schemes {
        /// As JSON, with every color
        #[arg(long)]
        json: bool,
    },
    /// Print the outline
    Toc,
    /// Search the book and print the matches
    Search {
        query: Vec<String>,
        #[arg(short = 'n', long, default_value_t = 20)]
        limit: usize,
        /// Search all your books (the ones that open without downloading)
        #[arg(long)]
        all: bool,
    },
    /// Print every command of a chapter (as a script you can follow)
    Commands { chapter: Option<String> },
    /// Look up a command-line tool in the book
    Tool { name: String },
    /// Download the data files that the book uses (data.zip)
    Data {
        /// Where to save data.zip
        #[arg(long, default_value = ".")]
        dir: PathBuf,
    },
    /// Print (or run) the Docker command that starts the Data Science Toolbox
    Docker {
        /// Run it
        #[arg(long)]
        run: bool,
    },
    /// List the books from the web in the cache, or clear it
    Cache {
        /// Remove every cached book
        #[arg(long)]
        clear: bool,
    },
    /// Check every book in a list (default: the built-in library.toml): does
    /// it open, with an outline, in the listed format, with its cover?
    #[command(hide = true)]
    CheckBooks {
        file: Option<PathBuf>,
        /// Print a Markdown report (for an issue)
        #[arg(long)]
        markdown: bool,
    },
    /// Show where the configuration lives, or create it
    Config {
        /// Write an example configuration file if there is none
        #[arg(long)]
        init: bool,
        /// Check the configuration and your list of books, and say what's wrong
        #[arg(long)]
        check: bool,
        /// Print every element and property of a style, as JSON (or `markdown`)
        #[arg(long, value_name = "FORMAT", num_args = 0..=1, default_missing_value = "json")]
        reference: Option<String>,
    },
}

/// A book built into the program, and what comes with it
pub struct Companion {
    /// What it's called in the saved state and the list of books
    pub key: &'static str,
    /// Where the same book is on the web (`--online` reads it there)
    pub url: &'static str,
    /// The files of the rendered book (e.g. from `rust-embed`)
    pub files: fn(&str) -> Option<std::borrow::Cow<'static, [u8]>>,
    /// A ZIP file with the book's data (`data` downloads it)
    pub data_url: Option<&'static str>,
    /// The Docker image with the book's tools (`docker`, and the terminal in
    /// the reader)
    pub docker_image: Option<&'static str>,
    /// Set to `1` inside that image, so commands run right there
    pub toolbox_env: Option<&'static str>,
}

/// What a program built on tomes is called, and what it brings
pub struct Profile {
    pub name: &'static str,
    pub version: &'static str,
    pub about: &'static str,
    pub examples: &'static str,
    /// The book built in, which opens when no book is given
    pub companion: Option<Companion>,
}

impl Profile {
    pub const TOMES: Profile = Profile {
        name: "tomes",
        version: env!("CARGO_PKG_VERSION"),
        about: "Read books in your terminal: Quarto, bookdown, Jupyter Book, mdBook, EPUB, GNU manuals, man pages, info files, tldr pages, and Markdown",
        examples: "Examples:\n  tomes                          Read where you left off (or pick a book)\n  tomes https://r4ds.hadley.nz/  Read R for Data Science\n  tomes ./_book                  Read a book on your computer\n  tomes -b ./_book toc           Print the outline\n  tomes -b ./_book cat 3         Print chapter 3\n  tomes -b ./_book search join   Search the book\n\nIn the reader, press ? for all keys and Space o for the library.\nMore at https://tomes.jeroenjanssens.com",
        companion: None,
    };
}

static COMPANION: std::sync::OnceLock<&'static Companion> = std::sync::OnceLock::new();

/// The book built into this program, with its extras
pub fn companion() -> Option<&'static Companion> {
    COMPANION.get().copied()
}

/// Where the book to read is. Knowing that is quick; opening it can be slow
/// (downloading it), so the reader does that on a thread.
enum Wanted {
    At(String),
    /// The built-in book (none was given)
    BuiltIn(&'static str),
    /// The built-in book, from the web (`--online`)
    Online(&'static str),
    /// The book you read last (the library if there's none)
    Last(Option<String>),
}

impl Wanted {
    fn open(&self) -> Result<Arc<dyn Source>> {
        match self {
            Wanted::At(l) => source::open_location(l),
            Wanted::BuiltIn(key) => source::open_location(key),
            Wanted::Online(url) => Ok(Arc::new(UrlSource::new(url))),
            Wanted::Last(Some(l)) => source::open_location(l),
            Wanted::Last(None) => Ok(Arc::new(source::NoBook)),
        }
    }

    fn location(&self) -> Option<String> {
        match self {
            Wanted::At(l) | Wanted::Last(Some(l)) => Some(l.clone()),
            Wanted::Online(url) | Wanted::BuiltIn(url) => Some(url.to_string()),
            Wanted::Last(None) => None,
        }
    }
}

fn wanted_for(cli: &Cli, profile: &Profile, state: &State) -> Result<Wanted> {
    let man;
    let location = match &cli.command {
        Some(Cmd::Open { location }) => Some(location.as_str()),
        Some(Cmd::Hn { list }) => {
            let l = list.as_deref().unwrap_or("");
            man = crate::news::hn_list(l).with_context(|| format!("no list {l:?} (top, new, ask, show)"))?;
            Some(man.as_str())
        }
        Some(Cmd::Slashdot) => Some("https://slashdot.org/"),
        Some(Cmd::Lobsters) => Some("https://lobste.rs/"),
        Some(Cmd::Docs { what, .. }) if !what.is_empty() => {
            man = format!("{}{}", crate::devdocs::PREFIX, what.join(" "));
            Some(man.as_str())
        }
        Some(Cmd::Help { command: Some(command) }) => {
            man = format!("{}{command}", crate::cmdhelp::PREFIX);
            Some(man.as_str())
        }
        Some(Cmd::Arxiv { paper }) => {
            let id = crate::arxiv::paper_of(paper)
                .with_context(|| format!("{paper:?} isn't an arXiv paper's number (like 2401.04088)"))?;
            man = format!("{}{id}", crate::arxiv::PREFIX);
            Some(man.as_str())
        }
        Some(Cmd::Wikipedia { title }) => {
            man = format!("{}{}", crate::wikipedia::PREFIX, title.join(" "));
            Some(man.as_str())
        }
        Some(Cmd::Info { manual }) => {
            man = format!("{}{}", crate::info::PREFIX, manual.as_deref().unwrap_or(""));
            Some(man.as_str())
        }
        Some(Cmd::Tldr { name }) => {
            man = format!("{}{}", crate::tldr::PREFIX, crate::tldr::normalize(&name.join(" ")));
            Some(man.as_str())
        }
        Some(Cmd::Man { page }) => {
            man = match page.as_slice() {
                [section, name] if section.chars().next().is_some_and(|c| c.is_ascii_digit()) => {
                    format!("{}{name}.{section}", crate::man::PREFIX)
                }
                [name] => format!("{}{name}", crate::man::PREFIX),
                [] => crate::man::PREFIX.to_string(),
                _ => bail!("which page? `{0} man NAME` or `{0} man SECTION NAME`", profile.name),
            };
            Some(man.as_str())
        }
        _ => cli.location.as_deref().or(cli.book.as_deref()),
    };
    Ok(match location {
        Some(l) => Wanted::At(l.to_string()),
        None => match &profile.companion {
            Some(c) if cli.online => Wanted::Online(c.url),
            Some(c) => Wanted::BuiltIn(c.key),
            None => Wanted::Last(last_read(state)),
        },
    })
}

/// The book you read last (none: the library is shown, over an empty book)
fn last_read(state: &State) -> Option<String> {
    state
        .books
        .values()
        .filter(|b| b.location.as_deref().is_some_and(|l| l != source::NO_BOOK))
        .max_by_key(|b| b.opened)
        .and_then(|b| b.location.clone())
}

fn truecolor() -> bool {
    if let Ok(c) = std::env::var("COLORTERM") {
        if c == "truecolor" || c == "24bit" {
            return true;
        }
    }
    if std::env::var_os("KITTY_WINDOW_ID").is_some() || std::env::var_os("WEZTERM_EXECUTABLE").is_some() {
        return true;
    }
    matches!(
        std::env::var("TERM_PROGRAM").as_deref(),
        Ok("iTerm.app") | Ok("WezTerm") | Ok("ghostty") | Ok("vscode") | Ok("Hyper") | Ok("tmux")
    ) || std::env::var("TERM").is_ok_and(|t| {
        t.contains("truecolor")
            || t.contains("24bit")
            || t.contains("kitty")
            || t.contains("ghostty")
            || t.contains("direct")
    })
}

fn detect_dark() -> Option<bool> {
    if no_query() {
        return None;
    }
    let mut opts = terminal_colorsaurus::QueryOptions::default();
    opts.timeout = Duration::from_millis(500);
    match terminal_colorsaurus::theme_mode(opts) {
        Ok(terminal_colorsaurus::ThemeMode::Dark) => Some(true),
        Ok(terminal_colorsaurus::ThemeMode::Light) => Some(false),
        Err(_) => {
            UNANSWERED.store(true, std::sync::atomic::Ordering::Relaxed);
            None
        }
    }
}

/// A question to the terminal went unanswered (its answer may still come)
static UNANSWERED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn make_theme(cli: &Cli, config: &Config, state: &State, book: &Book, detect: bool) -> Theme {
    // --light and --dark are about the book's colors (in terminal colors,
    // your terminal decides the background)
    let scheme = cli.scheme.as_deref().and_then(schemes::get);
    let mode = match cli.colors.as_deref() {
        Some("book") => ColorMode::Book,
        Some("terminal") => ColorMode::Terminal,
        Some("scheme") => ColorMode::Scheme,
        _ if scheme.is_some() => ColorMode::Scheme,
        _ if cli.light || cli.dark => ColorMode::Book,
        _ => config.colors.or(state.colors).unwrap_or(ColorMode::Terminal),
    };
    let dark = if cli.dark {
        true
    } else if cli.light {
        false
    } else if let Some(s) = &scheme {
        s.dark()
    } else {
        config.dark.or(state.dark).or_else(|| if detect { detect_dark() } else { None }).unwrap_or(true)
    };
    let mut theme = Theme::new(mode, dark, truecolor(), &book.info.palettes);
    theme.sheet = std::sync::Arc::new(config.style_sheet_with(cli.style.as_deref(), state.style.as_deref()).0);
    theme.dark_scheme =
        schemes::palette_or_default(config.dark_scheme.as_deref().or(state.dark_scheme.as_deref()), true);
    theme.light_scheme =
        schemes::palette_or_default(config.light_scheme.as_deref().or(state.light_scheme.as_deref()), false);
    if let Some(s) = &scheme {
        theme.set_scheme(&s.name, s.palette);
    }
    theme.code_border = match config.code_blocks.as_deref().or(state.code_blocks.as_deref()) {
        Some(v) => v == "border",
        None => theme.props(crate::style::Element::CodeBlock).border.is_some_and(|b| b != crate::style::Border::None),
    };
    theme
}

fn chapter_of(book: &Book, arg: Option<&str>, state: &State) -> Result<String> {
    match arg {
        Some(a) => book.find(a).with_context(|| format!("no chapter {a:?} (try `{} toc`)", config::app_name())),
        None => Ok(book.source.wanted().unwrap_or_else(|| {
            state
                .books
                .get(&book.source.key())
                .and_then(|b| b.at.as_ref().map(|l| l.page.clone()))
                .unwrap_or_else(|| book.start())
        })),
    }
}

pub fn main(profile: Profile) {
    // `tomes toc | head`: stop quietly when the other end of the pipe is gone
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
    // The profile lives as long as the program
    let profile: &'static Profile = Box::leak(Box::new(profile));
    config::set_app(profile.name);
    if let Some(c) = &profile.companion {
        let _ = COMPANION.set(c);
        source::set_built_in(source::StaticSource { key: c.key, url: c.url, files: c.files });
    }
    if let Err(e) = run(profile) {
        restore_terminal();
        eprintln!("{}: {e:#}", profile.name);
        std::process::exit(1);
    }
}

static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

fn run(profile: &Profile) -> Result<()> {
    START.get_or_init(Instant::now);
    let mut command = Cli::command()
        .name(profile.name)
        .bin_name(profile.name)
        .version(profile.version)
        .about(profile.about)
        .long_about(if profile.companion.is_some() {
            format!(
                "{}, or another book: Quarto, bookdown, Jupyter Book, mdBook, EPUB, a GNU manual, or a man page.",
                profile.about
            )
        } else {
            format!("{}, on the web or on your computer.", profile.about)
        })
        .after_help(profile.examples);
    let companion = profile.companion.as_ref();
    if companion.is_none() {
        for sub in ["data", "docker", "tool"] {
            command = command.mut_subcommand(sub, |c| c.hide(true));
        }
        command = command.mut_arg("online", |a| a.hide(true));
    }
    let cli = Cli::from_arg_matches(&command.get_matches())?;
    let data_url = companion.and_then(|c| c.data_url);
    let docker_image = companion.and_then(|c| c.docker_image);
    if matches!(cli.command, Some(Cmd::Data { .. })) && data_url.is_none()
        || matches!(cli.command, Some(Cmd::Docker { .. })) && docker_image.is_none()
        || cli.online && companion.is_none()
    {
        bail!("that's for a book built into the program, like Data Science at the Command Line: try `uvx dsatcl`");
    }
    let (mut config, config_error) = Config::load();
    if let Some(name) = cli.style.as_deref().filter(|s| !s.is_empty()) {
        if !matches!(cli.command, Some(Cmd::Config { .. })) {
            let (_, w) = crate::style::load_with(&Default::default(), "", "--style", Some(name), None);
            if let Some(w) = w.first() {
                bail!("{}", w.message);
            }
        }
    }
    if let Some(name) = &cli.scheme {
        if schemes::get(name).is_none() {
            bail!("no scheme {name:?} (`{} schemes` lists them)", profile.name);
        }
    }
    if let Some(w) = cli.width {
        config.width = w.max(30);
    }
    let state = State::load();
    source::set_cache_days(config.cache_days);
    if cli.refresh {
        source::refresh_next();
    }

    match &cli.command {
        Some(Cmd::Cache { clear }) => {
            let dir = source::online_cache_dir().context("no cache directory")?;
            if *clear {
                if dir.exists() {
                    std::fs::remove_dir_all(&dir)?;
                }
                say!("Cleared {}", dir.display());
                return Ok(());
            }
            say!("Books from the web are cached in {}", dir.display());
            let mut entries: Vec<_> = std::fs::read_dir(&dir).map(|r| r.flatten().collect()).unwrap_or_default();
            entries.sort_by_key(|e| e.file_name());
            for e in entries {
                let path = e.path();
                if !path.is_dir() {
                    continue;
                }
                let size: u64 = walk_size(&path);
                let age = match source::fetched_at(&path).and_then(|t| t.elapsed().ok()) {
                    Some(a) if a.as_secs() < 86400 => "today".to_string(),
                    Some(a) => format!("{} days ago", a.as_secs() / 86400),
                    None => "-".to_string(),
                };
                say!("{:>8.1} MB  {:<14} {}", size as f64 / 1e6, age, e.file_name().to_string_lossy());
            }
            return Ok(());
        }
        Some(Cmd::Search { query, limit, all: true }) => {
            let books: Vec<_> = crate::libsearch::books(&state)
                .into_iter()
                .filter_map(|(location, title)| crate::libsearch::index_book(&location, &title))
                .collect();
            if books.is_empty() {
                bail!("none of your books can be read without downloading (open one first)");
            }
            let q = query.join(" ");
            let hits = crate::libsearch::search(&books, &q, *limit);
            if hits.is_empty() {
                eprintln!("No matches for {q:?} in {} books", books.len());
                std::process::exit(1);
            }
            let tty = std::io::stdout().is_terminal();
            for h in hits {
                let b = &books[h.book];
                let e = b.index.entry(&h.hit);
                let title = crate::libsearch::short_title(&b.title);
                if tty {
                    say!(
                        "\x1b[2m{title} › {}\x1b[0m\n  {} {}",
                        e.section,
                        e.kind.icon(),
                        search::snippet(&e.text, &q, 100)
                    );
                } else {
                    say!("{}\t{}\t{}\t{}", b.location, e.page, e.section, e.text);
                }
            }
            return Ok(());
        }
        Some(Cmd::Schemes { json }) => {
            let all = schemes::all();
            let hex = |c: (u8, u8, u8)| format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2);
            if *json {
                let list: Vec<serde_json::Value> = all
                    .iter()
                    .map(|s| {
                        serde_json::json!({
                            "name": s.name,
                            "dark": s.dark(),
                            "yours": s.yours,
                            "fg": hex(s.palette.fg),
                            "bg": hex(s.palette.bg),
                            "colors": s.palette.colors.iter().map(|c| hex(*c)).collect::<Vec<_>>(),
                        })
                    })
                    .collect();
                say!("{}", serde_json::to_string_pretty(&list)?);
                return Ok(());
            }
            let color = std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
            let width = all.iter().map(|s| s.name.len()).max().unwrap_or(10);
            for dark in [true, false] {
                say!("{}", if dark { "Dark" } else { "Light" });
                for s in all.iter().filter(|s| s.dark() == dark) {
                    let yours = if s.yours { "  (yours)" } else { "" };
                    if !color {
                        say!("  {}{yours}", s.name);
                        continue;
                    }
                    let (fg, bg) = (s.palette.fg, s.palette.bg);
                    let mut line = format!(
                        "  \x1b[38;2;{};{};{};48;2;{};{};{}m {:<width$} ",
                        fg.0, fg.1, fg.2, bg.0, bg.1, bg.2, s.name
                    );
                    for c in &s.palette.colors {
                        line.push_str(&format!("\x1b[38;2;{};{};{}m█", c.0, c.1, c.2));
                    }
                    line.push_str(&format!(" \x1b[0m{yours}"));
                    say!("{line}");
                }
                if dark {
                    say!("");
                }
            }
            return Ok(());
        }
        Some(Cmd::CheckBooks { file, markdown }) => {
            let text = match file {
                Some(f) => std::fs::read_to_string(f).with_context(|| format!("can't read {}", f.display()))?,
                None => library::BUILT_IN.to_string(),
            };
            let list = library::parse(&text, "library.toml");
            source::set_cache_days(0);
            let results: Vec<_> = std::thread::scope(|s| {
                let handles: Vec<_> = list
                    .books
                    .chunks(list.books.len().div_ceil(8).max(1))
                    .map(|chunk| s.spawn(move || chunk.iter().map(|e| (e, library::check(e))).collect::<Vec<_>>()))
                    .collect();
                handles.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
            });
            let broken: Vec<_> = results.iter().filter(|(_, p)| !p.is_empty()).collect();
            let errors = list.warnings.len() + broken.iter().filter(|(_, p)| p.iter().any(|(e, _)| *e)).count();
            if *markdown {
                say!(
                    "Checked {} books in library.toml: {} with problems.\n",
                    list.books.len(),
                    broken.len() + list.warnings.len()
                );
                for w in &list.warnings {
                    say!("- **library.toml**: {w}");
                }
                for (e, problems) in &broken {
                    for (error, p) in problems {
                        say!("- {} [{}]({}): {p}", if *error { "❌" } else { "⚠️" }, e.full_title(), e.url);
                    }
                }
            } else {
                for w in &list.warnings {
                    say!("library.toml: {w}");
                }
                for (e, problems) in &results {
                    if problems.is_empty() {
                        say!("ok    {}", e.full_title());
                    }
                    for (error, p) in problems {
                        say!("{} {}: {p}", if *error { "error" } else { "warn " }, e.full_title());
                    }
                }
            }
            std::process::exit(if errors > 0 {
                1
            } else if broken.is_empty() {
                0
            } else {
                2
            });
        }
        Some(Cmd::Config { reference: Some(format), .. }) => {
            match format.as_str() {
                "markdown" | "md" => say!("{}", crate::style::reference_markdown()),
                _ => say!("{}", serde_json::to_string_pretty(&crate::style::reference_json())?),
            }
            return Ok(());
        }
        Some(Cmd::Config { .. }) if cli.style.is_some() => {
            match cli.style.as_deref() {
                Some("") | Some("default") => print!("{}", crate::style::DEFAULT),
                Some(name) => {
                    let (sheet, warnings) = crate::style::load_with(&Default::default(), "", "", Some(name), None);
                    if let Some(w) = warnings.first() {
                        bail!("{w}");
                    }
                    print!("{}", sheet.to_toml());
                }
                None => {}
            }
            return Ok(());
        }
        Some(Cmd::Docs { what, all }) if what.is_empty() => {
            if *all {
                for d in crate::devdocs::catalog() {
                    say!("{:<24} {:<40} {:>4} MB", d.slug, d.title(), (d.db_size as f64 / 1e6).round().max(1.0));
                }
                return Ok(());
            }
            let have = crate::devdocs::downloaded();
            if have.is_empty() {
                say!(
                    "No API docs yet. `{0} docs --all` lists them; `{0} docs python` downloads and reads one.",
                    profile.name
                );
            }
            for (slug, title) in have {
                say!("{slug:<24} {title}");
            }
            return Ok(());
        }
        Some(Cmd::Help { command: None }) => {
            Cli::command().name(profile.name).print_long_help()?;
            return Ok(());
        }
        Some(Cmd::Keys) => {
            let (km, _) = keys::Keymap::new(&config.keys_preset, &config.keys);
            for &a in keys::Action::ALL {
                let ks = km.keys_for(a);
                say!(
                    "{:<22} {:<24} {}",
                    a.name(),
                    if ks.is_empty() { "—".to_string() } else { ks.join("  ") },
                    a.help()
                );
            }
            return Ok(());
        }
        Some(Cmd::Review { n }) => {
            let mut state = State::load();
            match crate::notes::review(&mut state, *n) {
                Some(text) => {
                    say!("{text}");
                    state.save();
                }
                None => say!("No highlights yet (in the reader: v selects lines, h highlights them, n adds a note)"),
            }
            return Ok(());
        }
        Some(Cmd::Notes { book, format, out }) => {
            let state = State::load();
            let key = match book {
                Some(b) => Some(source::open_location(b)?.key()),
                None => None,
            };
            let mut books: Vec<(&String, &config::BookState)> = state
                .books
                .iter()
                .filter(|(k, b)| !b.highlights.is_empty() && key.as_ref().is_none_or(|key| key == *k))
                .collect();
            if books.is_empty() {
                say!("No highlights yet (in the reader: v selects lines, h highlights them, n adds a note)");
                return Ok(());
            }
            books.sort_by_key(|(_, b)| std::cmp::Reverse(b.opened));
            match (format.as_str(), out) {
                ("markdown", None) => say!("{}", crate::notes::markdown(&books)),
                ("obsidian", None) => {
                    for (k, b) in &books {
                        say!("{}\n", crate::notes::obsidian(k, b));
                    }
                }
                ("obsidian" | "markdown", Some(dir)) => {
                    std::fs::create_dir_all(dir)?;
                    for (k, b) in &books {
                        let file = dir.join(crate::notes::file_name(k, b));
                        let text = if format == "obsidian" {
                            crate::notes::obsidian(k, b)
                        } else {
                            crate::notes::markdown(&[(k, b)])
                        };
                        std::fs::write(&file, text + "\n")?;
                        say!("{}", file.display());
                    }
                }
                ("readwise", _) => say!("{}", crate::notes::readwise(&books)),
                (f, _) => bail!("no format {f:?} (markdown, obsidian, readwise)"),
            }
            return Ok(());
        }
        Some(Cmd::Feeds { import }) => {
            if let Some(opml) = import {
                let list = library::user_path().context("no configuration directory")?;
                let n = crate::feed::import_opml(opml, &list)?;
                say!("Added {n} feeds to {}", list.display());
                return Ok(());
            }
            let state = State::load();
            let mut feeds: Vec<(String, String)> = library::books()
                .0
                .into_iter()
                .filter(|e| e.format == Some(library::Kind::Feed))
                .map(|e| (e.title, e.url))
                .collect();
            for (key, b) in &state.books {
                if let Some(url) = key.strip_prefix(crate::feed::PREFIX) {
                    if !feeds.iter().any(|(_, u)| u == url) {
                        feeds.push((b.title.clone().unwrap_or_else(|| url.to_string()), url.to_string()));
                    }
                }
            }
            if feeds.is_empty() {
                say!("No feeds yet: `{} URL-OF-A-FEED`, or add a [[feed]] entry to your library.toml", profile.name);
            }
            for (title, url) in feeds {
                let key = format!("{}{url}", crate::feed::PREFIX);
                let visited = state.books.get(&key).map(|b| b.visited.clone()).unwrap_or_default();
                let unread = crate::feed::unread(&url, &visited)
                    .map(|(n, _)| format!("{n} unread"))
                    .unwrap_or_else(|| "not read yet".into());
                say!("{title}\t{unread}\t{url}");
            }
            return Ok(());
        }
        Some(Cmd::Styles { json }) => {
            let all = crate::style::presets();
            if *json {
                let list: Vec<serde_json::Value> = all
                    .iter()
                    .map(|p| {
                        serde_json::json!({
                            "name": p.name,
                            "description": p.description,
                            "yours": p.yours,
                            "toml": p.text,
                        })
                    })
                    .collect();
                say!("{}", serde_json::to_string_pretty(&list)?);
                return Ok(());
            }
            let width = all.iter().map(|p| p.name.len()).max().unwrap_or(10);
            for p in &all {
                let yours = if p.yours { "  (yours)" } else { "" };
                say!("{:<width$}  {}{yours}", p.name, p.description);
            }
            return Ok(());
        }
        Some(Cmd::Config { check: true, .. }) => {
            let mut problems = Vec::new();
            problems.extend(config_error.clone());
            problems.extend(keys::Keymap::new(&config.keys_preset, &config.keys).1);
            problems.extend(keys::Keymap::older_form(&config.keys));
            problems.extend(keys::Keymap::problems(&config.keys_preset, &config.keys));
            problems.extend(library::books().1);
            problems.extend(schemes::warnings());
            problems.extend(config.style_sheet_with(cli.style.as_deref(), None).1.iter().map(|w| w.to_string()));
            for name in [&config.dark_scheme, &config.light_scheme].into_iter().flatten() {
                if schemes::get(name).is_none() {
                    problems.push(format!("No scheme {name:?} (`{} schemes` lists them)", profile.name));
                }
            }
            for p in &problems {
                say!("{p}");
            }
            if problems.is_empty() {
                say!("No problems found.");
                return Ok(());
            }
            std::process::exit(1);
        }
        Some(Cmd::Config { init, .. }) => {
            let path = config::config_path().context("no home directory")?;
            if *init && !path.exists() {
                if let Some(d) = path.parent() {
                    std::fs::create_dir_all(d)?;
                }
                std::fs::write(&path, config::EXAMPLE)?;
                say!("Wrote {}", path.display());
            } else {
                say!(
                    "Configuration: {}{}",
                    path.display(),
                    if path.exists() { "" } else { " (doesn't exist; --init creates it)" }
                );
                if let Some(s) = config::state_path() {
                    say!("State:         {}", s.display());
                }
                if let Some(e) = config_error {
                    say!("Error: {e}");
                }
            }
            return Ok(());
        }
        Some(Cmd::Docker { run }) => {
            let cwd = std::env::current_dir()?.display().to_string();
            let image = config.docker_image.clone().or(docker_image.map(String::from)).unwrap_or_default();
            let args = ["run", "--rm", "-it", "-v", &format!("{cwd}:/data"), &image];
            if *run {
                let status = std::process::Command::new("docker").args(args).status().context("can't run docker")?;
                std::process::exit(status.code().unwrap_or(1));
            }
            say!(
                "docker {}",
                args.iter()
                    .map(|a| if a.contains(' ') { format!("\"{a}\"") } else { a.to_string() })
                    .collect::<Vec<_>>()
                    .join(" ")
            );
            return Ok(());
        }
        Some(Cmd::Data { dir }) => {
            let url = data_url.unwrap_or_default().to_string();
            let path = dir.join("data.zip");
            eprintln!("Downloading {url} …");
            let data = source::http_get(&url)?;
            std::fs::write(&path, &data)?;
            say!("Saved {} ({} KB). Unpack it with: unzip {}", path.display(), data.len() / 1024, path.display());
            return Ok(());
        }
        _ => {}
    }

    let wanted = wanted_for(&cli, profile, &state)?;

    // Printing: the book now
    let printing = matches!(cli.command, Some(Cmd::Toc | Cmd::Search { .. } | Cmd::Commands { .. } | Cmd::Cat { .. }));
    if printing {
        let source = match &wanted {
            // The book you read last is gone: none
            Wanted::Last(_) => wanted.open().unwrap_or_else(|_| Arc::new(source::NoBook)),
            _ => wanted.open()?,
        };
        let mut book = Book::open(source)?;
        match &cli.command {
            Some(Cmd::Toc) => {
                book.load_all_now();
                for c in book.info.chapters.clone() {
                    if c.is_part {
                        say!("\n{}", c.title);
                        continue;
                    }
                    let indent = "  ".repeat(c.depth as usize);
                    match &c.number {
                        Some(n) if c.depth > 0 => say!("     {indent}{n} {}", c.title),
                        Some(n) => say!("{n:>3}  {}", c.title),
                        None => say!("     {indent}{}", c.title),
                    }
                    // A page with several entries: they are its sections
                    let shared = book.entries().iter().filter(|e| e.href == c.href).count() > 1;
                    // (Only the pages that loaded: not every man page)
                    if let Some(p) = book.parsed.get(&c.href).cloned().filter(|_| !shared) {
                        let lay = search::flat_layout(&p);
                        // A page's first heading can be its title again
                        let sections = lay
                            .headings
                            .iter()
                            .enumerate()
                            .filter(|(i, h)| h.level == 2 && !(*i <= 1 && h.title == c.title));
                        for (_, h) in sections {
                            match &h.number {
                                Some(n) => say!("       {indent}{n} {}", h.title),
                                None => say!("       {indent}{}", h.title),
                            }
                        }
                    }
                }
                return Ok(());
            }
            Some(Cmd::Search { query, limit, .. }) => {
                book.load_all_now();
                let mut index = search::Index::default();
                for h in book.order.clone() {
                    if let Some(p) = book.page(&h) {
                        index.add(&p, &book.label(&h));
                    }
                }
                let q = query.join(" ");
                let hits = index.search(&q, *limit);
                if hits.is_empty() {
                    eprintln!("No matches for {q:?}");
                    std::process::exit(1);
                }
                let tty = std::io::stdout().is_terminal();
                for h in hits {
                    let e = index.entry(&h);
                    if tty {
                        say!("\x1b[2m{}\x1b[0m\n  {} {}", e.section, e.kind.icon(), search::snippet(&e.text, &q, 100));
                    } else {
                        say!("{}\t{}\t{}", e.page, e.section, e.text);
                    }
                }
                return Ok(());
            }
            Some(Cmd::Commands { chapter }) => {
                let href = chapter_of(&book, chapter.as_deref().or(cli.chapter.as_deref()), &state)?;
                let page = book.page(&href).context("can't read the chapter")?;
                let lay = search::flat_layout(&page);
                say!("# {}", book.label(&href));
                let mut last_heading = None;
                for t in &lay.targets {
                    if let layout::TargetKind::Term { commands, .. } = &t.kind {
                        if commands.is_empty() {
                            continue;
                        }
                        let h = lay.heading_at(t.start);
                        if h != last_heading {
                            if let Some(h) = h {
                                let h = &lay.headings[h];
                                if h.level > 1 {
                                    say!(
                                        "\n# {}{}",
                                        h.number.as_ref().map(|n| format!("{n} ")).unwrap_or_default(),
                                        h.title
                                    );
                                }
                            }
                            last_heading = h;
                        }
                        say!("{commands}");
                    }
                }
                return Ok(());
            }
            Some(Cmd::Cat { chapter, color }) => {
                let href = chapter_of(&book, chapter.as_deref().or(cli.chapter.as_deref()), &state)?;
                let page = book.page(&href).context("can't read the chapter")?;
                let tty = std::io::stdout().is_terminal();
                let color = match color.as_str() {
                    "always" => true,
                    "never" => false,
                    _ => tty && std::env::var_os("NO_COLOR").is_none(),
                };
                let width = cli
                    .width
                    .or_else(|| {
                        if tty {
                            terminal::size().ok().map(|(w, _)| (w as usize).saturating_sub(2))
                        } else {
                            None
                        }
                    })
                    .unwrap_or(82)
                    .min(config.width.max(cli.width.unwrap_or(0)));
                let theme = make_theme(&cli, &config, &state, &book, false);
                let none = std::collections::HashSet::new();
                let size = |_: &str| None;
                let opts = layout::Options {
                    width,
                    folded: &none,
                    toggled: &none,
                    fold_output_after: 0,
                    images: false,
                    image_size: &size,
                    cell_aspect: 2.0,
                    max_image_rows: 1,
                    buttons: false,
                    theme: &theme,
                    math: None,
                    cell_px: (10, 20),
                    unicode_math: true,
                };
                let lay = layout::layout(&page, &opts);
                let text = ui::ansi(&lay, &theme, color);
                let mut out = std::io::stdout().lock();
                let _ = out.write_all(text.as_bytes());
                return Ok(());
            }
            _ => {}
        }
    }

    // The reader
    if !std::io::stdout().is_terminal() || !std::io::stdin().is_terminal() {
        bail!("the reader needs a terminal (try `{} cat`)", profile.name);
    }
    // The reader starts with an empty book, and opens this one on a thread
    let mut startup = crate::app::Startup {
        tool: match &cli.command {
            Some(Cmd::Tool { name }) => Some(name.clone()),
            _ => None,
        },
        chapter: cli.chapter.clone(),
        library: matches!(cli.command, Some(Cmd::Library)),
        last: matches!(wanted, Wanted::Last(_)),
        toast: None,
    };
    let book = Book::open(Arc::new(source::NoBook))?;

    library::refresh_in_background(&config.library_url, config.cache_days);
    let config_style_warning =
        config.style_sheet_with(cli.style.as_deref(), state.style.as_deref()).1.first().map(|w| w.to_string());
    let (keymap, key_errors) = keys::Keymap::new(&config.keys_preset, &config.keys);
    if cli.no_mouse {
        config.mouse = Some(false);
    }

    setup_terminal()?;
    std::panic::set_hook(Box::new(|info| {
        restore_terminal();
        eprintln!("{info}");
    }));

    // Images: ask the terminal what it can do
    let image_setting =
        if cli.no_images { "none".to_string() } else { cli.images.clone().unwrap_or(config.images.clone()) };
    let picker = match image_setting.as_str() {
        "none" | "off" | "false" => None,
        setting => {
            // Ask the terminal only when we have to
            let mut p = if setting == "auto" && !no_query() { image_picker() } else { picker_without_query() };
            if setting == "auto" && no_query() {
                p.set_protocol_type(ProtocolType::Halfblocks);
            }
            match setting {
                "kitty" => p.set_protocol_type(ProtocolType::Kitty),
                "iterm2" | "iterm" => p.set_protocol_type(ProtocolType::Iterm2),
                "sixel" => p.set_protocol_type(ProtocolType::Sixel),
                "halfblocks" | "blocks" => p.set_protocol_type(ProtocolType::Halfblocks),
                _ => {}
            }
            Some(p)
        }
    };
    let images = images::Images::new(picker, book.source.clone());
    // Only now ask for the background color: a late answer to that question
    // would otherwise be read as the answer about images
    let theme = make_theme(&cli, &config, &state, &book, true);
    // Drop answers that came in after their question timed out, so they
    // aren't read as key presses (only then: waiting for them takes a while)
    if UNANSWERED.load(std::sync::atomic::Ordering::Relaxed) {
        while event::poll(Duration::from_millis(30)).unwrap_or(false) {
            let _ = event::read();
        }
    }

    // No book given: the book you read last (or the built-in one), or with
    // `start = "library"`, the library
    let library_first = config.start == config::Start::Library
        && cli.command.is_none()
        && cli.chapter.is_none()
        && matches!(wanted, Wanted::Last(_) | Wanted::BuiltIn(_));
    let welcome = matches!(wanted, Wanted::Last(None));
    let (tx, rx) = mpsc::channel::<Msg>();
    let mut app = App::new(book, config, state, theme, keymap, images, tx.clone(), None);
    startup.toast = if let Some(e) = config_error {
        Some(format!("Config error: {e}"))
    } else if let Some(e) = key_errors.first() {
        Some(format!("Config: {e}"))
    } else if let Some(w) = config_style_warning {
        Some(format!("Style: {w}"))
    } else {
        library::books().1.first().cloned()
    };
    match wanted.location().filter(|_| !library_first) {
        Some(location) => {
            app.startup = Some(startup);
            app.load_book(location, move || wanted.open());
        }
        // No book yet (or `start = "library"`): the library
        None => {
            app.open_library();
            if let Some(t) = startup.toast {
                app.toast(t);
            } else if welcome {
                app.toast("Welcome! Pick a book with Enter; q quits");
            }
        }
    }

    // Read input on a thread, so everything arrives on one channel
    {
        let tx = tx.clone();
        std::thread::spawn(move || loop {
            match event::read() {
                Ok(Event::Key(k)) => {
                    if tx.send(Msg::Key(k)).is_err() {
                        break;
                    }
                }
                Ok(Event::Mouse(m)) => {
                    let _ = tx.send(Msg::Mouse(m));
                }
                Ok(Event::Paste(s)) => {
                    let _ = tx.send(Msg::Paste(s));
                }
                Ok(Event::Resize(_, _)) => {
                    let _ = tx.send(Msg::Resize);
                }
                Ok(_) => {}
                Err(_) => break,
            }
        });
    }

    let result = event_loop(&mut app, rx);
    // The book on the command line can't be read
    if let Some(e) = app.fatal.take() {
        restore_terminal();
        bail!("{e}");
    }
    app.save_state();
    if let Some(t) = app.term.as_mut() {
        t.kill();
    }
    restore_terminal();
    result
}

/// Which image protocol the terminal supports. Asking the terminal is the
/// reliable way, but in tmux without passthrough nobody answers (and the
/// question would eat a key press), so there we use half blocks.
#[allow(deprecated)]
fn image_picker() -> Picker {
    if std::env::var_os("TMUX").is_some() {
        let passthrough = std::process::Command::new("tmux")
            .args(["show", "-Av", "allow-passthrough"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        if passthrough != "on" && passthrough != "all" {
            let mut p = match terminal::window_size() {
                Ok(ws) if ws.width > 0 && ws.columns > 0 && ws.rows > 0 => {
                    Picker::from_fontsize(((ws.width / ws.columns).max(1), (ws.height / ws.rows).max(1)).into())
                }
                _ => Picker::halfblocks(),
            };
            p.set_protocol_type(ProtocolType::Halfblocks);
            return p;
        }
    }
    Picker::from_query_stdio().unwrap_or_else(|_| {
        UNANSWERED.store(true, std::sync::atomic::Ordering::Relaxed);
        Picker::halfblocks()
    })
}

/// `TOMES_NO_QUERY=1`: don't ask the terminal anything (what it supports,
/// its colors). For terminals that don't answer, like the one quarto-term
/// uses to make screenshots.
fn no_query() -> bool {
    std::env::var("TOMES_NO_QUERY").is_ok_and(|v| v == "1")
}

/// A picker for a protocol we were told to use: no questions asked
#[allow(deprecated)]
fn picker_without_query() -> Picker {
    match terminal::window_size() {
        Ok(ws) if ws.width > 0 && ws.columns > 0 && ws.rows > 0 => {
            Picker::from_fontsize(((ws.width / ws.columns).max(1), (ws.height / ws.rows).max(1)).into())
        }
        _ => Picker::from_fontsize((8, 16).into()),
    }
}

fn setup_terminal() -> Result<()> {
    TERMINAL_SET_UP.store(true, std::sync::atomic::Ordering::SeqCst);
    terminal::enable_raw_mode()?;
    let mut out = std::io::stdout();
    execute!(out, EnterAlternateScreen, EnableBracketedPaste)?;
    if !no_query() && terminal::supports_keyboard_enhancement().unwrap_or(false) {
        let _ = execute!(out, PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES));
    }
    Ok(())
}

static TERMINAL_SET_UP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn restore_terminal() {
    // Only when the reader changed the terminal (not after `cat` or an error)
    if !TERMINAL_SET_UP.swap(false, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    let mut out = std::io::stdout();
    let _ = execute!(
        out,
        PopKeyboardEnhancementFlags,
        DisableMouseCapture,
        DisableBracketedPaste,
        LeaveAlternateScreen,
        crossterm::cursor::Show
    );
    let _ = terminal::disable_raw_mode();
}

fn event_loop(app: &mut App, rx: mpsc::Receiver<Msg>) -> Result<()> {
    let mut term = Terminal::new(CrosstermBackend::new(std::io::stdout()))?;
    term.hide_cursor()?;
    let mut mouse_on = false;
    let mut last_toast_redraw = Instant::now();
    let mut first_frame = None;
    let mut book_open = None;
    let timing = std::env::var_os("TOMES_TIMING").is_some();
    loop {
        if app.mouse != mouse_on {
            mouse_on = app.mouse;
            if mouse_on {
                execute!(std::io::stdout(), EnableMouseCapture)?;
            } else {
                execute!(std::io::stdout(), DisableMouseCapture)?;
            }
        }
        app.tick_anim();
        queue!(std::io::stdout(), BeginSynchronizedUpdate)?;
        if app.needs_clear {
            app.needs_clear = false;
            // Not term.clear(): that asks for the cursor position, and the
            // input thread would eat the answer
            let size = term.size()?;
            term.resize(ratatui::layout::Rect::new(0, 0, size.width, size.height))?;
        }

        let completed = term.draw(|f| app.draw(f))?;
        // Clickable links
        if app.config.hyperlinks && matches!(app.mode, Mode::Normal | Mode::Visual { .. } | Mode::Search { .. }) {
            let links: Vec<(u16, u16, u16, String)> = app
                .screen_links
                .iter()
                .filter_map(|s| {
                    let link = app.page.links.get(s.link)?;
                    let url = match &link.target {
                        model::Target::External(u) => u.clone(),
                        model::Target::Footnote(_) => return None,
                        _ => app.book.source.web_url(&link.href)?,
                    };
                    Some((s.y, s.x0, s.x1, url))
                })
                .collect();
            let mut out = std::io::stdout();
            ui::hyperlinks(&mut out, completed.buffer, &links)?;
        }
        execute!(std::io::stdout(), EndSynchronizedUpdate)?;
        if first_frame.is_none() {
            first_frame = START.get().map(|s| s.elapsed());
        }
        if book_open.is_none() && app.opening.is_none() {
            book_open = START.get().map(|s| s.elapsed());
        }
        if app.quit {
            if timing {
                if let Some(t) = first_frame {
                    app.toast(format!("first frame after {} ms", t.as_millis()));
                    eprintln!("{}: first frame after {} ms", config::app_name(), t.as_millis());
                }
                if let Some(t) = book_open {
                    eprintln!("{}: book open after {} ms", config::app_name(), t.as_millis());
                }
            }
            return Ok(());
        }
        // Drawing asked for a full redraw (images moved)
        if app.needs_clear {
            continue;
        }
        // Wait for something to happen
        let timeout = if app.anim.is_some() {
            Duration::from_millis(16)
        } else if app.opening.is_some() {
            // The spinner
            Duration::from_millis(80)
        } else if app.toast.as_ref().is_some_and(|(_, t)| t.elapsed() < Duration::from_millis(3600)) {
            Duration::from_millis(250)
        } else {
            Duration::from_millis(1000)
        };
        match rx.recv_timeout(timeout) {
            Ok(msg) => {
                app.on_msg(msg);
                // Handle everything that's waiting before drawing again
                let start = Instant::now();
                while let Ok(m) = rx.try_recv() {
                    app.on_msg(m);
                    if app.quit || start.elapsed() > Duration::from_millis(30) {
                        break;
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if last_toast_redraw.elapsed() > Duration::from_secs(1) {
                    last_toast_redraw = Instant::now();
                }
                if let Some(t) = app.term.as_mut() {
                    t.check_exit();
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}

/// The size of the files in a directory, recursively
fn walk_size(dir: &std::path::Path) -> u64 {
    std::fs::read_dir(dir)
        .map(|r| {
            r.flatten()
                .map(|e| match e.metadata() {
                    Ok(m) if m.is_dir() => walk_size(&e.path()),
                    Ok(m) => m.len(),
                    Err(_) => 0,
                })
                .sum()
        })
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_command_line_is_well_formed() {
        // What clap checks in debug builds only (a `help` command twice, …)
        use clap::CommandFactory;
        super::Cli::command().debug_assert();
    }
}
