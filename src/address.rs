//! Every place you can open: a path, a URL, or a service key like `man:ls`.
//! Parsed once; every piece of code that needs to know what kind of address
//! it is calls a method here rather than matching prefix strings.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::config::Service;
use crate::source::{OpenOptions, Source};

/// Every kind of address the user can open
#[derive(Debug, Clone, PartialEq)]
pub enum Address {
    // ── Local files and directories ─────────────────────────────────────
    /// A directory with a book's rendered HTML, or a single HTML file
    Dir(PathBuf),
    /// An EPUB file, or a directory containing exactly one EPUB
    Epub(PathBuf),
    /// A `.info` or `.info.gz` file (a single Info manual)
    InfoFile(PathBuf),
    /// A Markdown file, or a directory of Markdown files
    Markdown(PathBuf),

    // ── Web ─────────────────────────────────────────────────────────────
    /// A plain HTTP(S) URL
    Web(String),
    /// An EPUB file on the web (from a catalog; downloaded once)
    WebEpub(String),

    // ── Built-in ────────────────────────────────────────────────────────
    /// The book embedded in this binary (dsatcl, etc.)
    BuiltIn,
    /// The welcome page (`tomes:welcome`)
    Welcome,

    // ── Feeds ───────────────────────────────────────────────────────────
    /// A feed URL (without the `feed:` prefix); also news sites and HN items
    Feed(String),
    /// The "all unread" river (`feeds:unread` or `feeds:unread:TAG`)
    River(Option<String>),
    /// The starred-items virtual book (`feeds:starred`)
    Starred,

    // ── Local documentation sources ─────────────────────────────────────
    /// A man page (`man:ls`) or the whole collection (`man:`)
    Man(Option<String>),
    /// An Info manual by name (`info:bash`) or all manuals (`info:`)
    InfoManuals(Option<String>),
    /// A tldr page (`tldr:tar`) or the whole collection (`tldr:`)
    Tldr(Option<String>),
    /// A DevDocs slug (`devdocs:python~3.12`)
    Docs(String),
    /// A command's `--help` output (`help:rg`)
    Help(String),

    // ── External services ────────────────────────────────────────────────
    /// An arXiv paper ID (`arxiv:2401.04088`)
    Arxiv(String),
    /// A Wikipedia article (`wikipedia:en:Paris`)
    Wikipedia { lang: String, title: String },
    /// A GitHub repository (`github:user/repo`)
    GitHub(String),
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Address::Dir(p) | Address::Epub(p) | Address::Markdown(p) => {
                write!(f, "{}", p.display())
            }
            Address::InfoFile(p) => {
                // Preserve the info: prefix so the round-trip re-enters the
                // info: branch rather than the local-file branch
                write!(f, "{}{}", crate::info::PREFIX, p.display())
            }
            Address::Web(url) | Address::WebEpub(url) => write!(f, "{url}"),
            Address::BuiltIn => {
                if let Some(b) = crate::source::built_in() {
                    write!(f, "{}", b.key)
                } else {
                    write!(f, "tomes:builtin")
                }
            }
            Address::Welcome => write!(f, "{}", crate::welcome::KEY),
            Address::Feed(url) => write!(f, "{}{url}", crate::feed::PREFIX),
            Address::River(None) => write!(f, "{}", crate::feed::unread::UNREAD_PREFIX),
            Address::River(Some(tag)) => {
                write!(f, "{}:{tag}", crate::feed::unread::UNREAD_PREFIX)
            }
            Address::Starred => write!(f, "{}", crate::feed::starred::STARRED_KEY),
            Address::Man(None) => write!(f, "{}", crate::man::PREFIX),
            Address::Man(Some(s)) => write!(f, "{}{s}", crate::man::PREFIX),
            Address::InfoManuals(None) => write!(f, "{}", crate::info::PREFIX),
            Address::InfoManuals(Some(s)) => write!(f, "{}{s}", crate::info::PREFIX),
            Address::Tldr(None) => write!(f, "{}", crate::tldr::PREFIX),
            Address::Tldr(Some(s)) => write!(f, "{}{s}", crate::tldr::PREFIX),
            Address::Docs(slug) => write!(f, "{}{slug}", crate::devdocs::PREFIX),
            Address::Help(cmd) => write!(f, "{}{cmd}", crate::cmdhelp::PREFIX),
            Address::Arxiv(id) => write!(f, "{}{id}", crate::arxiv::PREFIX),
            Address::Wikipedia { lang, title } => {
                write!(f, "{}{lang}:{title}", crate::wikipedia::PREFIX)
            }
            Address::GitHub(repo) => write!(f, "{}{repo}", crate::github::PREFIX),
        }
    }
}

impl Address {
    /// Parse a location string into a typed address.  The decisions follow
    /// the same order as `source::open_location_with`, including the arXiv
    /// number-only-when-no-such-file rule and `~/` expansion.
    pub fn parse(location: &str) -> anyhow::Result<Address> {
        let location = location.trim();

        // Welcome page
        if location == crate::welcome::KEY {
            return Ok(Address::Welcome);
        }

        // Built-in first: the book embedded in the binary
        if let Some(b) = crate::source::built_in() {
            if location == b.key || location == b.url {
                return Ok(Address::BuiltIn);
            }
        }

        // arXiv: `arxiv:...`, an arxiv.org URL, or a bare paper ID —
        // but only if there is no local file with that name
        if let Some(id) = crate::arxiv::paper_of(location).filter(|_| !Path::new(location).exists()) {
            return Ok(Address::Arxiv(id));
        }

        // Wikipedia article
        if let Some((lang, title)) = crate::wikipedia::article_of(location) {
            return Ok(Address::Wikipedia { lang, title });
        }

        // HN and other news sites (site_of matches site-level URLs)
        if let Some(site) = crate::news::site_of(location) {
            return Ok(Address::Feed(crate::news::address(site)));
        }
        // A single HN story (item?id=…)
        if crate::news::hn_item_of(location).is_some() {
            return Ok(Address::Feed(location.to_string()));
        }

        // EPUB on the web (catalog download)
        if crate::catalog::is_epub_url(location) {
            return Ok(Address::WebEpub(location.to_string()));
        }

        // GitHub repository URL or `github:` prefix
        if let Some(repo) = crate::github::repo_of(location) {
            return Ok(Address::GitHub(repo));
        }

        // Plain web URL
        if location.starts_with("http://") || location.starts_with("https://") {
            return Ok(Address::Web(location.to_string()));
        }

        // `man:` — the whole collection or a specific page
        if let Some(spec) = location.strip_prefix(crate::man::PREFIX) {
            let spec = spec.trim();
            return Ok(Address::Man((!spec.is_empty()).then(|| spec.to_string())));
        }

        // `feeds:unread` / `feeds:unread:TAG`
        if location == crate::feed::unread::UNREAD_PREFIX {
            return Ok(Address::River(None));
        }
        if let Some(tag) = location.strip_prefix(&format!("{}:", crate::feed::unread::UNREAD_PREFIX)) {
            return Ok(Address::River(Some(tag.to_string())));
        }

        // `feeds:starred`
        if location == crate::feed::starred::STARRED_KEY {
            return Ok(Address::Starred);
        }

        // `feed:URL` — normalize news-site addresses to their canonical form
        if let Some(url) = location.strip_prefix(crate::feed::PREFIX) {
            let url = match crate::news::site_of(url) {
                Some(site) => crate::news::address(site),
                None => url.to_string(),
            };
            return Ok(Address::Feed(url));
        }

        // `devdocs:slug`
        if let Some(spec) = location.strip_prefix(crate::devdocs::PREFIX) {
            return Ok(Address::Docs(spec.to_string()));
        }

        // `help:cmd`
        if let Some(cmd) = location.strip_prefix(crate::cmdhelp::PREFIX) {
            return Ok(Address::Help(cmd.to_string()));
        }

        // `tldr:` — the whole collection or a specific page
        if let Some(name) = location.strip_prefix(crate::tldr::PREFIX) {
            let name = name.trim();
            return Ok(Address::Tldr((!name.is_empty()).then(|| name.to_string())));
        }

        // `info:` — either a file, a named manual, or all manuals
        if let Some(spec) = location.strip_prefix(crate::info::PREFIX) {
            if Path::new(spec).is_file() {
                let path = PathBuf::from(spec).canonicalize().unwrap_or_else(|_| PathBuf::from(spec));
                return Ok(Address::InfoFile(path));
            }
            let spec = spec.trim();
            return Ok(Address::InfoManuals((!spec.is_empty()).then(|| spec.to_string())));
        }

        // Local file or directory
        let expanded = crate::source::expand(location);
        if !expanded.exists() {
            anyhow::bail!("{location}: no such file or directory, and not a URL");
        }
        let canonical = expanded.canonicalize().unwrap_or_else(|_| expanded.clone());

        if canonical.is_file() && canonical.extension().is_some_and(|e| e.eq_ignore_ascii_case("epub")) {
            return Ok(Address::Epub(canonical));
        }
        if canonical.is_dir() {
            if let Some(epub) = crate::source::single_epub(&canonical) {
                return Ok(Address::Epub(epub.canonicalize().unwrap_or(epub)));
            }
        }
        let name = canonical.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        if canonical.is_file() && (name.ends_with(".info") || name.ends_with(".info.gz")) {
            return Ok(Address::InfoFile(canonical));
        }
        if canonical.is_file() && crate::source::is_markdown(&canonical)
            || canonical.is_dir() && crate::source::markdown_dir(&canonical)
        {
            return Ok(Address::Markdown(canonical));
        }

        Ok(Address::Dir(canonical))
    }

    /// The key this address is stored under in `state.json`, without opening
    /// it.  Returns `None` only for `WebEpub` before the file is downloaded.
    pub fn key(&self) -> Option<String> {
        match self {
            // DirSource uses the root directory, which for a single HTML file
            // is the parent directory, not the file itself.
            Address::Dir(p) => {
                if p.is_file() {
                    p.parent().map(|d| d.display().to_string())
                } else {
                    // A project: its output directory, as DirSource opens it
                    Some(crate::source::dir_root(p).display().to_string())
                }
            }
            // A folder with one Markdown file is that file: the source knows
            // (making it only lists the files)
            Address::Markdown(p) => crate::source::MarkdownSource::new(p).ok().map(|s| s.key()),
            Address::Epub(p) => Some(p.display().to_string()),
            Address::InfoFile(p) => Some(format!("{}{}", crate::info::PREFIX, p.display())),
            Address::Web(url) => Some(crate::source::split_url(url).0),
            Address::WebEpub(url) => {
                crate::catalog::epub_file(url).and_then(|f| f.canonicalize().ok()).map(|p| p.display().to_string())
            }
            Address::BuiltIn => crate::source::built_in().map(|b| b.key.to_string()),
            Address::Welcome => Some(crate::welcome::KEY.to_string()),
            Address::Feed(url) => {
                // All HN list and item URLs share one key (the base HN URL),
                // matching the behaviour of the original key_from_address.
                let url = match crate::news::site_of(url) {
                    Some(crate::news::Site::Hn(_)) => crate::news::address(crate::news::Site::Hn("")),
                    Some(site) => crate::news::address(site),
                    None if crate::news::hn_item_of(url).is_some() => crate::news::address(crate::news::Site::Hn("")),
                    None => url.clone(),
                };
                Some(format!("{}{url}", crate::feed::PREFIX))
            }
            Address::River(None) => Some(crate::feed::unread::UNREAD_PREFIX.to_string()),
            Address::River(Some(tag)) => Some(format!("{}:{tag}", crate::feed::unread::UNREAD_PREFIX)),
            Address::Starred => Some(crate::feed::starred::STARRED_KEY.to_string()),
            Address::Man(_) => Some(crate::man::PREFIX.to_string()),
            Address::InfoManuals(_) => Some(crate::info::PREFIX.to_string()),
            Address::Tldr(_) => Some(crate::tldr::PREFIX.to_string()),
            Address::Docs(slug) => Some(format!("{}{slug}", crate::devdocs::PREFIX)),
            Address::Help(cmd) => Some(format!("{}{cmd}", crate::cmdhelp::PREFIX)),
            Address::Arxiv(id) => Some(format!("{}{id}", crate::arxiv::PREFIX)),
            Address::Wikipedia { lang, .. } => Some(format!("{}{lang}", crate::wikipedia::PREFIX)),
            Address::GitHub(repo) => Some(format!("{}{repo}", crate::github::PREFIX)),
        }
    }

    /// A short human-readable name for a book that is loading ("man ls",
    /// "r4ds.hadley.nz", "Hacker News", …).  Mirrors `source::describe`.
    pub fn describe(&self) -> String {
        match self {
            Address::Arxiv(id) => format!("arXiv {id}"),
            Address::Wikipedia { title, .. } => title.replace('_', " "),
            Address::GitHub(repo) => repo.clone(),
            Address::River(None) => "All unread".to_string(),
            Address::River(Some(tag)) => format!("All unread: {tag}"),
            Address::Starred => "Starred".to_string(),
            Address::Man(None) => "the man pages".to_string(),
            Address::Man(Some(s)) => format!("man {s}"),
            Address::InfoManuals(None) => "the GNU manuals".to_string(),
            Address::InfoManuals(Some(s)) => format!("info {s}"),
            Address::Tldr(None) => "the tldr pages".to_string(),
            Address::Tldr(Some(s)) => format!("tldr {s}"),
            Address::Docs(slug) => {
                if slug.is_empty() {
                    "DevDocs".to_string()
                } else {
                    format!("the docs of {slug}")
                }
            }
            Address::Help(cmd) => {
                if cmd.is_empty() {
                    "the help".to_string()
                } else {
                    format!("the help of {cmd}")
                }
            }
            Address::Feed(url) => {
                // News sites get a friendly name
                if let Some(site) = crate::news::site_of(url) {
                    return match site {
                        crate::news::Site::Hn(_) => "Hacker News".to_string(),
                        crate::news::Site::Slashdot => "Slashdot".to_string(),
                        crate::news::Site::Lobsters => "Lobsters".to_string(),
                    };
                }
                if crate::news::hn_item_of(url).is_some() {
                    return "Hacker News".to_string();
                }
                // Plain feed: show the domain
                let url = url.trim();
                let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")).unwrap_or(url);
                let rest = rest.strip_prefix("www.").unwrap_or(rest);
                let rest = rest.split(['?', '#']).next().unwrap_or(rest).trim_end_matches('/');
                rest.strip_suffix("/index.html").unwrap_or(rest).to_string()
            }
            Address::Web(url) | Address::WebEpub(url) => {
                let rest = url
                    .trim()
                    .strip_prefix("https://")
                    .or_else(|| url.trim().strip_prefix("http://"))
                    .unwrap_or(url.trim());
                let rest = rest.strip_prefix("www.").unwrap_or(rest);
                let rest = rest.split(['?', '#']).next().unwrap_or(rest).trim_end_matches('/');
                rest.strip_suffix("/index.html").unwrap_or(rest).to_string()
            }
            Address::Welcome => "welcome".to_string(),
            Address::BuiltIn => crate::source::built_in()
                .map(|b| {
                    let url = b.url;
                    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")).unwrap_or(url);
                    rest.trim_end_matches('/').to_string()
                })
                .unwrap_or_default(),
            Address::Dir(p) | Address::Epub(p) | Address::InfoFile(p) | Address::Markdown(p) => {
                p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
            }
        }
    }

    /// The `Service` this address belongs to, for `[sources]` enable/disable
    /// checks.  Returns `None` for plain web books, local files, and the
    /// built-in book (those are always available).
    pub fn service(&self) -> Option<Service> {
        match self {
            Address::Man(_) => Some(Service::Man),
            Address::Tldr(_) => Some(Service::Tldr),
            Address::InfoManuals(_) | Address::InfoFile(_) => Some(Service::Info),
            Address::Docs(_) => Some(Service::Devdocs),
            Address::Help(_) => Some(Service::Help),
            Address::Arxiv(_) => Some(Service::Arxiv),
            Address::Wikipedia { .. } => Some(Service::Wikipedia),
            Address::GitHub(_) => Some(Service::Github),
            Address::Feed(url) => {
                if let Some(site) = crate::news::site_of(url) {
                    return Some(match site {
                        crate::news::Site::Hn(_) => Service::HackerNews,
                        crate::news::Site::Slashdot => Service::Slashdot,
                        crate::news::Site::Lobsters => Service::Lobsters,
                    });
                }
                if crate::news::hn_item_of(url).is_some() {
                    return Some(Service::HackerNews);
                }
                Some(Service::Feeds)
            }
            Address::River(_) | Address::Starred => Some(Service::Feeds),
            Address::Dir(_)
            | Address::Epub(_)
            | Address::Markdown(_)
            | Address::Web(_)
            | Address::WebEpub(_)
            | Address::BuiltIn
            | Address::Welcome => None,
        }
    }

    /// Open this address and return a `Source` for the book.  Each variant's
    /// behavior lives in its own module; this function only dispatches.
    pub fn open(&self, opts: &OpenOptions) -> anyhow::Result<Arc<dyn Source>> {
        use crate::config::enabled;
        match self {
            Address::BuiltIn => {
                let b = crate::source::built_in().ok_or_else(|| anyhow::anyhow!("no built-in book"))?;
                // If the binary was built without embedded files, read from the web
                if (b.files)("index.html").is_none() {
                    return Ok(Arc::new(crate::source::UrlSource::new_with(b.url, opts.refresh)));
                }
                Ok(b)
            }
            // The welcome page is opened by the app (it needs the keymap and
            // state); calling open() here is a programming error.
            Address::Welcome => anyhow::bail!("tomes:welcome is opened by open_welcome_page(), not open_location()"),

            Address::Arxiv(id) => {
                if enabled(Service::Arxiv) {
                    return Ok(Arc::new(crate::arxiv::ArxivSource::new(id)?));
                }
                // Service off: open the arxiv.org page as a plain web book
                Ok(Arc::new(crate::source::UrlSource::new(&format!("https://arxiv.org/abs/{id}"))))
            }

            Address::Wikipedia { lang, title } => {
                if enabled(Service::Wikipedia) {
                    return Ok(Arc::new(crate::wikipedia::WikipediaSource::new(lang, title)?));
                }
                Ok(Arc::new(crate::source::UrlSource::new(&format!("https://{lang}.wikipedia.org/wiki/{title}"))))
            }

            Address::Feed(url) => {
                // Decide which service gate to check
                if let Some(site) = crate::news::site_of(url) {
                    let svc = match site {
                        crate::news::Site::Hn(_) => Service::HackerNews,
                        crate::news::Site::Slashdot => Service::Slashdot,
                        crate::news::Site::Lobsters => Service::Lobsters,
                    };
                    if enabled(svc) {
                        return Ok(Arc::new(crate::feed::FeedSource::new(url, false, opts.refresh)?));
                    }
                    // Service off: open as a plain web page
                    return Ok(Arc::new(crate::source::UrlSource::new(url)));
                }
                if crate::news::hn_item_of(url).is_some() {
                    if enabled(Service::HackerNews) {
                        return Ok(Arc::new(crate::feed::FeedSource::new(url, false, opts.refresh)?));
                    }
                    return Ok(Arc::new(crate::source::UrlSource::new(url)));
                }
                Service::Feeds.require()?;
                let full_text = crate::library::books().0.iter().any(|e| e.url == *url && e.full_text == Some(true));
                Ok(Arc::new(crate::feed::FeedSource::new(url, full_text, opts.refresh)?))
            }

            Address::River(_) | Address::Starred => {
                Service::Feeds.require()?;
                let state = crate::config::State::load();
                match self {
                    Address::River(_) => crate::feed::unread::open(&self.to_string(), &state),
                    Address::Starred => Ok(Arc::new(crate::feed::starred::StarredSource::new(&state)?)),
                    _ => unreachable!(),
                }
            }

            Address::GitHub(repo) => {
                if enabled(Service::Github) {
                    return Ok(Arc::new(crate::github::GitHubSource::new(repo)?));
                }
                // Service off: open github.com URL in the browser-like reader
                Ok(Arc::new(crate::source::UrlSource::new_with(&format!("https://github.com/{repo}"), opts.refresh)))
            }

            Address::Web(url) => Ok(Arc::new(crate::source::UrlSource::new_with(url, opts.refresh))),

            Address::WebEpub(url) => {
                Ok(Arc::new(crate::source::EpubSource::new(&crate::catalog::download_epub(url)?)?))
            }

            Address::Man(spec) => {
                Service::Man.require()?;
                Ok(Arc::new(crate::man::ManSource::new(spec.as_deref().unwrap_or(""))?))
            }

            Address::InfoManuals(spec) => {
                Service::Info.require()?;
                Ok(Arc::new(crate::info::InfoCollection::new(spec.as_deref().unwrap_or(""))?))
            }

            Address::InfoFile(path) => {
                Service::Info.require()?;
                Ok(Arc::new(crate::info::InfoSource::new(&path.display().to_string())?))
            }

            Address::Tldr(name) => {
                Service::Tldr.require()?;
                Ok(Arc::new(crate::tldr::TldrSource::new(name.as_deref().unwrap_or(""))?))
            }

            Address::Docs(spec) => {
                Service::Devdocs.require()?;
                Ok(Arc::new(crate::devdocs::DocSource::new(spec)?))
            }

            Address::Help(cmd) => {
                Service::Help.require()?;
                Ok(Arc::new(crate::cmdhelp::HelpSource::new(cmd)?))
            }

            Address::Epub(path) => Ok(Arc::new(crate::source::EpubSource::new(path)?)),

            Address::Markdown(path) => Ok(Arc::new(crate::source::MarkdownSource::new(path)?)),

            Address::Dir(path) => Ok(Arc::new(crate::source::DirSource::new(path)?)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── Round-trip ──────────────────────────────────────────────────────────
    // Every canonical address string must survive parse → Display unchanged.

    fn rt(s: &str) -> String {
        Address::parse(s).unwrap_or_else(|e| panic!("parse({s:?}) failed: {e}")).to_string()
    }

    #[test]
    fn round_trip_service_prefixes() {
        assert_eq!(rt("man:"), "man:");
        assert_eq!(rt("man:ls"), "man:ls");
        assert_eq!(rt("man:ls.1"), "man:ls.1");
        assert_eq!(rt("tldr:"), "tldr:");
        assert_eq!(rt("tldr:tar"), "tldr:tar");
        assert_eq!(rt("info:"), "info:");
        assert_eq!(rt("info:bash"), "info:bash");
        assert_eq!(rt("devdocs:python~3.12"), "devdocs:python~3.12");
        assert_eq!(rt("devdocs:family:ruby"), "devdocs:family:ruby");
        assert_eq!(rt("help:rg"), "help:rg");
        assert_eq!(rt("arxiv:2401.04088"), "arxiv:2401.04088");
        assert_eq!(rt("wikipedia:Rust"), "wikipedia:en:Rust");
        assert_eq!(rt("wikipedia:fr:Paris"), "wikipedia:fr:Paris");
        assert_eq!(rt("github:jqlang/jq"), "github:jqlang/jq");
    }

    #[test]
    fn round_trip_feed_addresses() {
        assert_eq!(rt("feed:https://example.org/rss"), "feed:https://example.org/rss");
        assert_eq!(rt("feed:https://jvns.ca/atom.xml"), "feed:https://jvns.ca/atom.xml");
        assert_eq!(rt("feeds:unread"), "feeds:unread");
        assert_eq!(rt("feeds:unread:tech"), "feeds:unread:tech");
        assert_eq!(rt("feeds:starred"), "feeds:starred");
    }

    #[test]
    fn round_trip_news_site_normalization() {
        // News site URLs are normalized to their canonical feed: form
        assert_eq!(rt("https://news.ycombinator.com/"), "feed:https://news.ycombinator.com/");
        assert_eq!(rt("feed:https://news.ycombinator.com/ask"), "feed:https://news.ycombinator.com/ask");
        assert_eq!(rt("https://lobste.rs/"), "feed:https://lobste.rs/");
        assert_eq!(rt("https://slashdot.org/"), "feed:https://slashdot.org/");
    }

    #[test]
    fn round_trip_web_and_epub_urls() {
        assert_eq!(rt("https://r4ds.hadley.nz/"), "https://r4ds.hadley.nz/");
        assert_eq!(rt("https://r4ds.hadley.nz"), "https://r4ds.hadley.nz");
        assert_eq!(rt("http://example.org/book/"), "http://example.org/book/");
    }

    #[test]
    fn round_trip_arxiv_url_normalizes() {
        // An arxiv.org URL is normalized to the arxiv: prefix form
        assert_eq!(rt("arxiv:2401.04088"), "arxiv:2401.04088");
        // Old-style id
        assert_eq!(rt("arxiv:hep-th/9901001"), "arxiv:hep-th/9901001");
    }

    #[test]
    fn round_trip_wikipedia_url_normalizes() {
        assert_eq!(rt("wikipedia:en:Rust"), "wikipedia:en:Rust");
    }

    #[test]
    fn round_trip_github_url_normalizes() {
        assert_eq!(rt("github:jqlang/jq"), "github:jqlang/jq");
    }

    #[test]
    fn round_trip_local_paths() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/mdbook/book");
        let parsed = Address::parse(dir).unwrap();
        assert!(matches!(parsed, Address::Dir(_)));
        assert_eq!(Address::parse(&parsed.to_string()).unwrap(), parsed);

        let md = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/markdown");
        let parsed = Address::parse(md).unwrap();
        assert!(matches!(parsed, Address::Markdown(_)));
        assert_eq!(Address::parse(&parsed.to_string()).unwrap(), parsed);

        let epub = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/epub/quarto.epub");
        let parsed = Address::parse(epub).unwrap();
        assert!(matches!(parsed, Address::Epub(_)));
        assert_eq!(Address::parse(&parsed.to_string()).unwrap(), parsed);
    }

    // ── Table tests for key(), describe(), service() ─────────────────────────
    // These are written against the results of the OLD source::key_of,
    // source::describe, and source::service_of functions, and must pass
    // unchanged after the refactor in C.2.

    fn parsed(s: &str) -> Address {
        Address::parse(s).unwrap_or_else(|e| panic!("parse({s:?}) failed: {e}"))
    }

    #[test]
    fn key_matches_old_key_of() {
        assert_eq!(parsed("https://r4ds.hadley.nz/intro.html").key().as_deref(), Some("https://r4ds.hadley.nz/"));
        assert_eq!(parsed("https://r4ds.hadley.nz").key().as_deref(), Some("https://r4ds.hadley.nz/"));
        assert_eq!(
            parsed("https://news.ycombinator.com/newest").key().as_deref(),
            Some("feed:https://news.ycombinator.com/")
        );
        assert_eq!(
            parsed("https://news.ycombinator.com/item?id=42").key().as_deref(),
            Some("feed:https://news.ycombinator.com/")
        );
        // HN sub-lists (ask, show, …) normalise to the base HN key
        assert_eq!(
            parsed("feed:https://news.ycombinator.com/ask").key().as_deref(),
            Some("feed:https://news.ycombinator.com/")
        );
        assert_eq!(parsed("feed:https://example.org/rss").key().as_deref(), Some("feed:https://example.org/rss"));
        assert_eq!(parsed("https://lobste.rs/").key().as_deref(), Some("feed:https://lobste.rs/"));
        assert_eq!(parsed("arxiv:2401.04088").key().as_deref(), Some("arxiv:2401.04088"));
        assert_eq!(parsed("https://github.com/jqlang/jq").key().as_deref(), Some("github:jqlang/jq"));
        assert_eq!(parsed("man:ls").key().as_deref(), Some("man:"));
        assert_eq!(parsed("tldr:tar").key().as_deref(), Some("tldr:"));
    }

    #[test]
    fn describe_matches_old_describe() {
        assert_eq!(parsed("https://news.ycombinator.com/").describe(), "Hacker News");
        assert_eq!(parsed("https://news.ycombinator.com/item?id=42").describe(), "Hacker News");
        assert_eq!(parsed("https://lobste.rs/").describe(), "Lobsters");
        assert_eq!(parsed("https://r4ds.hadley.nz/").describe(), "r4ds.hadley.nz");
        assert_eq!(parsed("https://www.example.org/book/index.html").describe(), "example.org/book");
        assert_eq!(parsed("man:ls").describe(), "man ls");
        assert_eq!(parsed("man:").describe(), "the man pages");
        assert_eq!(parsed("tldr:tar").describe(), "tldr tar");
        assert_eq!(parsed("arxiv:2401.04088").describe(), "arXiv 2401.04088");
        assert_eq!(parsed("github:jqlang/jq").describe(), "jqlang/jq");
    }

    #[test]
    fn service_matches_old_service_of() {
        use crate::config::Service;
        assert_eq!(parsed("man:ls.1").service(), Some(Service::Man));
        assert_eq!(parsed("tldr:tar").service(), Some(Service::Tldr));
        assert_eq!(parsed("info:bash").service(), Some(Service::Info));
        assert_eq!(parsed("devdocs:javascript/array").service(), Some(Service::Devdocs));
        assert_eq!(parsed("help:git").service(), Some(Service::Help));
        assert_eq!(parsed("arxiv:2401.04088").service(), Some(Service::Arxiv));
        assert_eq!(parsed("wikipedia:Rust").service(), Some(Service::Wikipedia));
        assert_eq!(parsed("github:rust-lang/rust").service(), Some(Service::Github));
        assert_eq!(parsed("feed:https://news.ycombinator.com/").service(), Some(Service::HackerNews));
        assert_eq!(parsed("feed:https://lobste.rs/").service(), Some(Service::Lobsters));
        assert_eq!(parsed("feed:https://slashdot.org/").service(), Some(Service::Slashdot));
        assert_eq!(parsed("feed:https://example.com/rss.xml").service(), Some(Service::Feeds));
        assert_eq!(parsed("https://example.com").service(), None);
    }

    #[test]
    fn a_project_has_the_key_of_its_output_directory() {
        // tomes ~/projects/mybook reads mybook/_book: the key is that, as
        // when the book is opened
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/quarto-book");
        let opened = crate::source::open_location(dir).unwrap().key();
        assert!(opened.ends_with("_book"), "{opened}");
        assert_eq!(Address::parse(dir).unwrap().key(), Some(opened));
    }

    #[test]
    fn a_book_on_disk_has_the_key_it_has_when_opened() {
        // The key is what the state and the library know a book by: from
        // the address alone it must be the same as when the book is open
        let root = env!("CARGO_MANIFEST_DIR");
        let mut checked = 0;
        for dir in ["tests/fixtures", "tests/fixtures/epub", "tests/fixtures/markdown", "tests/fixtures/texinfo"] {
            for e in std::fs::read_dir(format!("{root}/{dir}")).unwrap().flatten() {
                let path = e.path();
                let location = path.display().to_string();
                let (Ok(address), Ok(source)) = (Address::parse(&location), crate::source::open_location(&location))
                else {
                    continue;
                };
                assert_eq!(address.key(), Some(source.key()), "{location}");
                checked += 1;
            }
        }
        assert!(checked > 10, "only {checked} books");
    }
}
