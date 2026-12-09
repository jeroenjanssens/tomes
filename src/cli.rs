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
use std::time::Duration;

use anyhow::{bail, Context, Result};
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use crossterm::event::{self, Event};
use crossterm::terminal;
use ratatui_image::picker::ProtocolType;

use crate::app::{App, Msg};
use crate::book::Book;
use crate::config::{Config, State};
use crate::source::{Source, UrlSource};
use crate::theme::{ColorMode, Theme};

use crate::{config, images, keys, layout, library, schemes, search, source, ui};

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
    /// adds the feeds of an OPML file (from another feed reader) to your
    /// list; `--refresh` fetches all of them now; `--export` writes an
    /// OPML file (use `-` for stdout)
    Feeds {
        /// An OPML file to import
        #[arg(long, value_name = "FILE")]
        import: Option<PathBuf>,
        /// Fetch all feeds now, then list them
        #[arg(long)]
        refresh: bool,
        /// Export feeds to an OPML file (`-` for stdout)
        #[arg(long, value_name = "FILE")]
        export: Option<PathBuf>,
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
    /// List the sources: what each is and whether it's on (from `[sources]` in the configuration)
    Sources,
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
        /// Which scope to search: section, page, book (default), library, wikipedia,
        /// arxiv, devdocs, hn, ebooks (or their one-letter prefix: s, p, b, l, w, a, d, h, e)
        #[arg(long = "in", value_name = "SCOPE")]
        scope: Option<String>,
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
        about: "A terminal reader for books, articles, and docs: Quarto, bookdown, Jupyter Book, mdBook, Sphinx, MkDocs, pkgdown, EPUB, man pages, info files, tldr pages, Markdown, Wikipedia, arXiv, and feeds",
        examples: "Examples:\n  tomes                          Read where you left off (or pick a book)\n  tomes https://r4ds.hadley.nz/  Read R for Data Science\n  tomes ./_book                  Read a book on your computer\n  tomes -b ./_book toc           Print the outline\n  tomes -b ./_book cat 3         Print chapter 3\n  tomes -b ./_book search join   Search the book\n\nIn the reader, press ? for all keys and Space o for the library.\nMore at https://tomes.jeroenjanssens.com",
        companion: None,
    };
}

impl Cmd {
    /// The source this command opens (`tomes help` alone lists the keys:
    /// that's not the source)
    fn service(&self) -> Option<config::Service> {
        use config::Service as S;
        Some(match self {
            Cmd::Hn { .. } => S::HackerNews,
            Cmd::Lobsters => S::Lobsters,
            Cmd::Slashdot => S::Slashdot,
            Cmd::Wikipedia { .. } => S::Wikipedia,
            Cmd::Arxiv { .. } => S::Arxiv,
            Cmd::Docs { .. } => S::Devdocs,
            Cmd::Man { .. } => S::Man,
            Cmd::Info { .. } => S::Info,
            Cmd::Tldr { .. } => S::Tldr,
            Cmd::Help { command: Some(_) } => S::Help,
            _ => return None,
        })
    }
}

/// The book built into this program, with its extras
pub fn companion() -> Option<&'static Companion> {
    crate::env::companion()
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
    fn open_with(&self, opts: &source::OpenOptions) -> Result<Arc<dyn Source>> {
        match self {
            Wanted::At(l) => source::open_location_with(l, opts),
            Wanted::BuiltIn(key) => source::open_location_with(key, opts),
            Wanted::Online(url) => Ok(Arc::new(UrlSource::new(url))),
            Wanted::Last(Some(l)) => source::open_location_with(l, opts),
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

/// Parse `cache_size` from the configuration; return `(bytes, warning)`.
/// `bytes = 0` means no cap. A bad value returns the default and a warning.
fn parse_cache_size(s: &str) -> (u64, Option<String>) {
    match crate::cache::parse_size(s) {
        Some(n) => (n, None),
        None => (
            crate::cache::DEFAULT_CACHE_SIZE_BYTES,
            Some(format!(
                "cache_size {:?} isn't a valid size (e.g. \"500 MB\", \"1 GB\", \"0\"); using {}",
                s,
                crate::cache::DEFAULT_CACHE_SIZE
            )),
        ),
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
            man = crate::address::Address::Docs(what.join(" ")).to_string();
            Some(man.as_str())
        }
        Some(Cmd::Help { command: Some(command) }) => {
            man = crate::address::Address::Help(command.clone()).to_string();
            Some(man.as_str())
        }
        Some(Cmd::Arxiv { paper }) => {
            let id = crate::arxiv::paper_of(paper)
                .with_context(|| format!("{paper:?} isn't an arXiv paper's number (like 2401.04088)"))?;
            man = crate::address::Address::Arxiv(id).to_string();
            Some(man.as_str())
        }
        Some(Cmd::Wikipedia { title }) => {
            man = crate::address::Address::Wikipedia { lang: "en".to_string(), title: title.join(" ") }.to_string();
            Some(man.as_str())
        }
        Some(Cmd::Info { manual }) => {
            man = crate::address::Address::InfoManuals(manual.clone()).to_string();
            Some(man.as_str())
        }
        Some(Cmd::Tldr { name }) => {
            man = crate::address::Address::Tldr(Some(crate::tldr::normalize(&name.join(" ")))).to_string();
            Some(man.as_str())
        }
        Some(Cmd::Man { page }) => {
            man = match page.as_slice() {
                [section, name] if section.chars().next().is_some_and(|c| c.is_ascii_digit()) => {
                    crate::address::Address::Man(Some(format!("{name}.{section}"))).to_string()
                }
                [name] => crate::address::Address::Man(Some(name.to_string())).to_string(),
                [] => crate::address::Address::Man(None).to_string(),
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
        config.dark.or(state.dark).or_else(|| if detect { crate::reader::detect_dark() } else { None }).unwrap_or(true)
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
    let code_blocks = config.code_blocks.as_deref().or(state.code_blocks.as_deref());
    theme.code_border = match code_blocks {
        Some(v) => v == "border" || v == "rounded",
        None => theme.props(crate::style::Element::CodeBlock).border.is_some_and(|b| b != crate::style::Border::None),
    };
    theme.code_rounded = code_blocks == Some("rounded");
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
        crate::env::set_companion(c);
        source::set_built_in(source::StaticSource { key: c.key, url: c.url, files: c.files });
    }
    if let Err(e) = run(profile) {
        crate::reader::restore_terminal();
        eprintln!("{}: {e:#}", profile.name);
        std::process::exit(1);
    }
}

fn run(profile: &Profile) -> Result<()> {
    crate::reader::START.get_or_init(std::time::Instant::now);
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
    // The configuration first: the sources that are off hide their commands
    let (mut config, config_error) = Config::load();
    for svc in config::Service::ALL.iter().filter(|s| !config.sources.is_enabled(**s)) {
        if let Some(sub) = svc.command() {
            command = command.mut_subcommand(sub, |c| c.hide(true));
        }
    }
    let cli = Cli::from_arg_matches(&command.get_matches())?;
    // What the whole program reads, from now on as it is (`check-books`
    // looks at the web, not the cache)
    let cache_days = if matches!(cli.command, Some(Cmd::CheckBooks { .. })) { 0 } else { config.cache_days };
    crate::env::init(crate::env::Env::new(cache_days, &config.sources));
    if let Some(svc) = cli.command.as_ref().and_then(Cmd::service) {
        svc.require()?;
    }
    let data_url = companion.and_then(|c| c.data_url);
    let docker_image = companion.and_then(|c| c.docker_image);
    if matches!(cli.command, Some(Cmd::Data { .. })) && data_url.is_none()
        || matches!(cli.command, Some(Cmd::Docker { .. })) && docker_image.is_none()
        || cli.online && companion.is_none()
    {
        bail!("that's for a book built into the program, like Data Science at the Command Line: try `uvx dsatcl`");
    }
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
    let open_opts = source::OpenOptions { refresh: cli.refresh };

    match &cli.command {
        Some(Cmd::Cache { clear }) => {
            let cache = config::cache_dir().context("no cache directory")?;
            if *clear {
                // Clear the online cache (not the whole cache_dir: other
                // subdirectories like `embedded` are built-in books)
                let online = source::online_cache_dir().context("no cache directory")?;
                if online.exists() {
                    std::fs::remove_dir_all(&online)?;
                }
                say!("Cleared {}", online.display());
                if let Some(data) = crate::config::data_dir() {
                    say!("Downloads (API docs, EPUBs, feeds) are in {} and are not cleared.", data.display());
                }
                return Ok(());
            }
            // Cache
            let cache_bytes = crate::cache::size(&cache);
            let (cap, _) = parse_cache_size(&config.cache_size);
            let cap_text =
                if cap == 0 { "no cap".to_string() } else { format!("cap: {}", crate::cache::format_size(cap)) };
            say!("Cache: {} in {} ({})", crate::cache::format_size(cache_bytes), cache.display(), cap_text);
            let top = crate::cache::top_entries(&cache, 5);
            if !top.is_empty() {
                say!("");
                for (name, bytes) in &top {
                    say!("  {:>9}  {}", crate::cache::format_size(*bytes), name);
                }
            }
            // Downloads
            if let Some(data) = crate::config::data_dir() {
                say!("");
                let data_bytes = crate::cache::size(&data);
                say!("Downloads: {} in {}", crate::cache::format_size(data_bytes), data.display());
                let top = crate::cache::top_entries(&data, 5);
                if !top.is_empty() {
                    say!("");
                    for (name, bytes) in &top {
                        say!("  {:>9}  {}", crate::cache::format_size(*bytes), name);
                    }
                }
            }
            return Ok(());
        }
        Some(Cmd::Search { query, limit, scope, .. })
            if scope.as_deref().and_then(crate::app::search_picker::Scope::from_name).is_some_and(|s| s.is_far()) =>
        {
            use crate::app::search_picker::Scope;
            let q = query.join(" ");
            let scope_name = scope.as_deref().unwrap_or("book");
            let sc = Scope::from_name(scope_name).unwrap();
            let items = match sc {
                Scope::Wikipedia => crate::scopes::wikipedia::search("en", &q),
                Scope::Arxiv => crate::scopes::arxiv::search(&q),
                Scope::Devdocs => crate::scopes::devdocs::search(&q),
                Scope::HackerNews => crate::scopes::hn::search(&q, crate::scopes::hn::HnSort::Best),
                Scope::Ebooks => crate::scopes::ebooks::search(&q),
                _ => unreachable!(),
            };
            let display_limit = *limit;
            if items.is_empty() {
                eprintln!("No matches for {q:?} in {scope_name}");
                std::process::exit(1);
            }
            let tty = std::io::stdout().is_terminal();
            for item in items.into_iter().take(display_limit) {
                let location = match &item.action {
                    crate::app::PickAction::BookGoto { location, page, .. } => format!("{location}#{page}"),
                    crate::app::PickAction::Exec(cmd) => cmd.trim_start_matches("open ").to_string(),
                    _ => String::new(),
                };
                if tty {
                    say!("\x1b[2m{}\x1b[0m\n  {}", item.detail, item.text);
                } else {
                    say!("{}\t{}\t{}", item.text, location, item.detail);
                }
            }
            return Ok(());
        }
        Some(Cmd::Search { query, limit, all: true, .. }) => {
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
        Some(Cmd::Sources) => {
            let is_tty = std::io::stdout().is_terminal();
            for &s in config::Service::ALL {
                let on = config::enabled(s);
                if is_tty {
                    let status = if on { "on" } else { "off" };
                    say!("{:<20}  {}  {}", s.name(), status, s.what());
                } else {
                    say!("{}\t{}", s.name(), if on { "on" } else { "off" });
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
            let catalog = crate::devdocs::catalog();
            let groups = crate::devdocs::group_catalog(&catalog);
            if *all {
                // One line per family: Python  3.14 3.13 3.12 …
                for f in &groups {
                    let versions: Vec<&str> = f.versions.iter().filter_map(|d| d.version_label()).collect();
                    say!("{:<24} {}", f.name, versions.join("  "));
                }
                return Ok(());
            }
            let have = crate::devdocs::downloaded();
            if have.is_empty() {
                say!(
                    "No API docs yet. `{0} docs --all` lists them; `{0} docs python` downloads and reads one.",
                    profile.name
                );
                return Ok(());
            }
            let have_set: std::collections::HashSet<&str> = have.iter().map(|(s, _)| s.as_str()).collect();
            // One line per family you have, with its downloaded versions
            for f in &groups {
                let dl: Vec<&str> = f
                    .versions
                    .iter()
                    .filter(|d| have_set.contains(d.slug.as_str()))
                    .filter_map(|d| d.version_label())
                    .collect();
                if !dl.is_empty() {
                    say!("{:<24} {}", f.name, dl.join("  "));
                }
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
                    state.mark_dirty();
                    state.save_if_needed(true);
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
        Some(Cmd::Feeds { import, refresh, export }) => {
            if let Some(opml) = import {
                let list = library::user_path().context("no configuration directory")?;
                let n = crate::feed::import_opml(opml, &list)?;
                say!("Added {n} feeds to {}", list.display());
                return Ok(());
            }
            // Build the list of feeds from the library and state
            let state = State::load();
            let mut feeds: Vec<(String, String)> = library::books()
                .0
                .into_iter()
                .filter(|e| e.format == Some(library::Kind::Feed))
                .map(|e| (e.title, e.url))
                .collect();
            for (key, b) in &state.books {
                if let Ok(crate::address::Address::Feed(url)) = crate::address::Address::parse(key) {
                    if !feeds.iter().any(|(_, u)| u == &url) {
                        feeds.push((b.title.clone().unwrap_or_else(|| url.clone()), url));
                    }
                }
            }
            if let Some(out_path) = export {
                // Export to OPML
                let entries: Vec<crate::feed::OpmlEntry> = feeds
                    .iter()
                    .map(|(title, url)| {
                        // Look up tags from library
                        let tags = library::books()
                            .0
                            .iter()
                            .find(|e| &e.url == url)
                            .map(|e| e.topics.clone())
                            .unwrap_or_default();
                        crate::feed::OpmlEntry { title: title.clone(), url: url.clone(), tags }
                    })
                    .collect();
                let opml = crate::feed::export_opml(&entries);
                let path_str = out_path.to_string_lossy();
                if path_str == "-" {
                    say!("{opml}");
                } else {
                    std::fs::write(out_path, opml + "\n")?;
                    say!(
                        "Exported {} feed{} to {}",
                        entries.len(),
                        if entries.len() == 1 { "" } else { "s" },
                        path_str
                    );
                }
                return Ok(());
            }
            if feeds.is_empty() {
                say!("No feeds yet: `{} URL-OF-A-FEED`, or add a [[feed]] entry to your library.toml", profile.name);
                return Ok(());
            }
            if *refresh {
                // Refresh all feeds (up to 4 at once)
                let urls: Vec<String> =
                    feeds.iter().filter(|(_, u)| crate::news::site_of(u).is_none()).map(|(_, u)| u.clone()).collect();
                let n = urls.len();
                eprintln!("Refreshing {n} feed{}…", if n == 1 { "" } else { "s" });
                let sem = std::sync::Arc::new(std::sync::Mutex::new(0u8));
                let mut handles = Vec::new();
                for url in urls {
                    loop {
                        if *sem.lock().unwrap() < 4 {
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(100));
                    }
                    *sem.lock().unwrap() += 1;
                    let sem2 = sem.clone();
                    let u = url.clone();
                    handles.push(std::thread::spawn(move || {
                        crate::feed::refresh_feed(&u);
                        *sem2.lock().unwrap() -= 1;
                    }));
                }
                for h in handles {
                    let _ = h.join();
                }
            }
            let empty = std::collections::BTreeSet::new();
            for (title, url) in &feeds {
                let key = crate::address::Address::Feed(url.clone()).to_string();
                let (visited, unread_marked) =
                    state.books.get(&key).map(|b| (&b.visited, &b.unread_marked)).unwrap_or((&empty, &empty));
                let unread = crate::feed::unread(url, visited, unread_marked)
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
            Wanted::Last(_) => wanted.open_with(&open_opts).unwrap_or_else(|_| Arc::new(source::NoBook)),
            _ => wanted.open_with(&open_opts)?,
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
                let none_str: std::collections::HashSet<String> = std::collections::HashSet::new();
                let opts = layout::Options {
                    width,
                    folded: &none,
                    folded_comments: &none_str,
                    toggled: &none,
                    fold_output_after: 0,
                    fold_tables: false,
                    images: false,
                    image_size: &size,
                    cell_aspect: 2.0,
                    max_image_rows: 1,
                    buttons: false,
                    theme: &theme,
                    math: None,
                    cell_px: (10, 20),
                    unicode_math: true,
                    page_dir: page.dir,
                    bidi: crate::config::BidiMode::Tomes,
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

    // Skip fetching the curated list when `books` is off (library_url="" also skips it)
    let library_url = if config::enabled(config::Service::Books) { config.library_url.as_str() } else { "" };
    library::refresh_in_background(library_url, config.cache_days);
    crate::migration::migrate_downloads_to_data_dir_in_background();
    let (cache_cap, cache_size_warning) = parse_cache_size(&config.cache_size);
    crate::cache::trim_in_background(config::cache_dir(), cache_cap);
    let config_style_warning =
        config.style_sheet_with(cli.style.as_deref(), state.style.as_deref()).1.first().map(|w| w.to_string());
    let (keymap, key_errors) = keys::Keymap::new(&config.keys_preset, &config.keys);
    if cli.no_mouse {
        config.mouse = Some(false);
    }

    crate::reader::setup_terminal()?;
    std::panic::set_hook(Box::new(|info| {
        crate::reader::restore_terminal();
        eprintln!("{info}");
    }));

    // Images: ask the terminal what it can do
    let image_setting =
        if cli.no_images { "none".to_string() } else { cli.images.clone().unwrap_or(config.images.clone()) };
    let picker = match image_setting.as_str() {
        "none" | "off" | "false" => None,
        setting => {
            // Ask the terminal only when we have to
            let mut p = if setting == "auto" && !crate::reader::no_query() {
                crate::reader::image_picker()
            } else {
                crate::reader::picker_without_query()
            };
            if setting == "auto" && crate::reader::no_query() {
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
    if crate::reader::UNANSWERED.load(std::sync::atomic::Ordering::Relaxed) {
        while event::poll(Duration::from_millis(30)).unwrap_or(false) {
            let _ = event::read();
        }
    }

    // No book given: the book you read last (or the built-in one), or with
    // `start = "library"`, the library, or `start = "welcome"` / first run,
    // the welcome page.
    let no_explicit_book =
        cli.command.is_none() && cli.chapter.is_none() && matches!(wanted, Wanted::Last(_) | Wanted::BuiltIn(_));
    let library_first = config.start == config::Start::Library && no_explicit_book;
    // Show the welcome page when the user asked for it, or on the very first
    // run (no book read yet and `start` is the default "last").
    let first_run = matches!(wanted, Wanted::Last(None));
    let welcome_first = no_explicit_book
        && (config.start == config::Start::Welcome || (first_run && config.start == config::Start::Last));
    let (tx, rx) = mpsc::channel::<Msg>();
    let mut app = App::new(book, config, state, theme, keymap, images, tx.clone(), None);
    startup.toast = if let Some(e) = config_error {
        Some(format!("Config error: {e}"))
    } else if let Some(e) = key_errors.first() {
        Some(format!("Config: {e}"))
    } else if let Some(w) = config_style_warning {
        Some(format!("Style: {w}"))
    } else if let Some(w) = cache_size_warning {
        Some(format!("Config: {w}"))
    } else {
        library::books().1.first().cloned()
    };
    match wanted.location().filter(|_| !library_first && !welcome_first) {
        Some(location) => {
            app.load_book(
                crate::app::OpenRequest {
                    location,
                    from: crate::app::OpenedFrom::Startup,
                    then: crate::app::AfterOpen::Startup(startup),
                },
                move || wanted.open_with(&open_opts),
            );
        }
        // No book yet, `start = "welcome"`, or `start = "library"`: show that page
        None => {
            if welcome_first {
                app.open_welcome_page();
                if let Some(t) = startup.toast {
                    app.toast(t);
                }
            } else {
                app.open_library();
                if let Some(t) = startup.toast {
                    app.toast(t);
                }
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

    let result = crate::reader::event_loop(&mut app, rx);
    // The book on the command line can't be read
    if let Some(e) = app.loader.take_fatal() {
        crate::reader::restore_terminal();
        bail!("{e}");
    }
    app.save_state();
    app.state.save_if_needed(true);
    if let Some(t) = app.term.as_mut() {
        t.kill();
    }
    crate::reader::restore_terminal();
    result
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
