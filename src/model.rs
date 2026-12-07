//! The document model: what the Quarto adapter makes out of the HTML, and what
//! the layout turns into lines. It knows nothing about HTML or terminals.

pub mod build;

/// The base text direction of a page or block
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Direction {
    #[default]
    Ltr,
    Rtl,
}

impl Direction {
    pub fn is_rtl(self) -> bool {
        self == Direction::Rtl
    }
}

/// A color as the book specifies it
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    /// `var(--term-N)`: entry N of the terminal palette (0–15)
    Ansi(u8),
    /// An xterm-256 color that was written as `#rrggbb`
    Indexed(u8),
    Rgb(u8, u8, u8),
    /// `var(--term-fg)` and `var(--term-bg)` (used for reverse video)
    TermFg,
    TermBg,
}

/// Inline style. `fg`/`bg` are literal colors from terminal output; the other
/// flags are semantic and the theme decides what they look like.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub dim: bool,
    /// Inline `code`
    pub code: bool,
    /// TeX source of math
    pub math: bool,
    /// A footnote reference marker
    pub note: bool,
    /// A kind of token in colored code (its color comes from the style)
    pub token: Option<crate::style::Token>,
    /// The number of a heading (styled with `heading.number`)
    pub number: bool,
    /// A striped row of a table
    pub stripe: bool,
}

/// A piece of text with one style, maybe part of a link
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub text: String,
    pub style: Style,
    /// Index into `Page::links`
    pub link: Option<usize>,
}

impl Run {
    pub fn plain(text: impl Into<String>) -> Self {
        Run { text: text.into(), style: Style::default(), link: None }
    }
    pub fn styled(text: impl Into<String>, style: Style) -> Self {
        Run { text: text.into(), style, link: None }
    }
}

pub fn runs_text(runs: &[Run]) -> String {
    runs.iter().map(|r| r.text.as_str()).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    /// http(s), mailto, … (or a file that isn't part of the book)
    External(String),
    /// A page of the book (href relative to the book root), maybe with an anchor
    Internal { page: String, anchor: Option<String> },
    /// A footnote on the same page
    Footnote(String),
    /// A file of the book that isn't a page (a PDF, an image, …), relative to
    /// the book root
    File(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    /// The href as written, resolved against the page (shown in the status line)
    pub href: String,
    pub target: Target,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TermLineKind {
    /// A line typed after a prompt (`$ `); `continuation` for `> ` lines
    Command {
        continuation: bool,
    },
    Output,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TermLine {
    pub kind: TermLineKind,
    pub prompt: String,
    pub runs: Vec<Run>,
    /// Callout marker (➊) at the end of the line
    pub callout: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TermBlock {
    pub lines: Vec<TermLine>,
}

impl TermBlock {
    /// The commands, as you'd type them: no prompts, no callout markers,
    /// continuation lines kept, empty lines dropped
    pub fn commands(&self) -> String {
        let mut out = Vec::new();
        for line in &self.lines {
            if let TermLineKind::Command { .. } = line.kind {
                let text = runs_text(&line.runs);
                let text = text.trim_end();
                if !text.is_empty() || line.callout.is_none() {
                    out.push(text.to_string());
                }
            }
        }
        while out.last().is_some_and(|l| l.is_empty()) {
            out.pop();
        }
        out.join("\n")
    }

    pub fn output(&self) -> String {
        self.lines
            .iter()
            .filter(|l| l.kind == TermLineKind::Output)
            .map(|l| runs_text(&l.runs).trim_end().to_string())
            .collect::<Vec<_>>()
            .join("\n")
            .trim_matches('\n')
            .to_string()
    }

    /// The block as it looks, with prompts
    pub fn transcript(&self) -> String {
        self.lines
            .iter()
            .map(|l| format!("{}{}", l.prompt, runs_text(&l.runs).trim_end()))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub runs: Vec<Run>,
    pub align: Align,
    pub colspan: usize,
    pub header: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub caption: Vec<Run>,
    /// Number of header rows at the top of `rows`
    pub header_rows: usize,
    pub rows: Vec<Vec<Cell>>,
    /// Start folded by default (Wikipedia infoboxes, navboxes, large tables)
    pub collapsed: bool,
}

impl Table {
    pub fn columns(&self) -> usize {
        self.rows.iter().map(|r| r.iter().map(|c| c.colspan.max(1)).sum::<usize>()).max().unwrap_or(0)
    }

    pub fn to_tsv(&self) -> String {
        self.rows
            .iter()
            .map(|r| {
                r.iter()
                    .map(|c| runs_text(&c.runs).replace(['\t', '\n'], " ").trim().to_string())
                    .collect::<Vec<_>>()
                    .join("\t")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    /// A target for links (`id="…"`); takes no space
    Anchor(String),
    /// Override the base text direction for a subtree of blocks.
    /// Produced when an HTML element carries an explicit `dir` attribute
    /// (`dir="ltr"` or `dir="rtl"`).  The direction applies to all contained
    /// blocks; blocks inside without their own `Dir` wrapper inherit it.
    Dir(Direction, Vec<Block>),
    Heading {
        level: u8,
        number: Option<String>,
        runs: Vec<Run>,
        id: Option<String>,
    },
    Para(Vec<Run>),
    List {
        ordered: bool,
        start: u32,
        markers: Option<Vec<String>>,
        items: Vec<Vec<Block>>,
    },
    DefList(Vec<(Vec<Run>, Vec<Block>)>),
    Quote(Vec<Block>),
    Callout {
        kind: String,
        title: Vec<Run>,
        body: Vec<Block>,
        collapsed: bool,
    },
    Term(TermBlock),
    Code {
        lang: Option<String>,
        lines: Vec<Vec<Run>>,
        /// Lines that are hidden until the block is unfolded, but copied
        /// (mdBook's `# ` lines in Rust); empty when none are
        hidden: Vec<bool>,
    },
    Figure {
        src: String,
        alt: String,
        caption: Vec<Run>,
        width: Option<f32>,
    },
    Table(Table),
    Math(String),
    Tabset {
        titles: Vec<String>,
        panes: Vec<Vec<Block>>,
    },
    Rule,
    /// A discussion comment with its replies (Hacker News, Lobsters, Slashdot)
    Comment {
        /// Unique id for the comment (e.g. `hn:42`), used as anchor and fold key
        id: String,
        author: Vec<Run>,
        /// When · score · N replies
        meta: Vec<Run>,
        /// The story's original poster
        op: bool,
        body: Vec<Block>,
        /// Nested Block::Comment
        replies: Vec<Block>,
    },
    /// Something we can't show (a widget, video, …)
    Unsupported(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Footnote {
    pub id: String,
    pub label: String,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, Default)]
pub struct Page {
    /// Path relative to the book root, e.g. `chapter-5-scrubbing-data.html`
    pub href: String,
    pub title: String,
    pub blocks: Vec<Block>,
    pub footnotes: Vec<Footnote>,
    pub links: Vec<Link>,
    /// quarto-term's palettes, if this page has terminal output
    pub palettes: Vec<Palette>,
    /// TeX macros the page defines, for its math
    pub macros: String,
    /// Base text direction of the page (from `<html dir>`, `lang`, or first
    /// strong character)
    pub dir: Direction,
}

/// The 16 terminal colors plus foreground and background, from the page's CSS
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub colors: [(u8, u8, u8); 16],
    pub fg: (u8, u8, u8),
    pub bg: (u8, u8, u8),
}

impl Palette {
    pub fn is_dark(&self) -> bool {
        luminance(self.bg) < 0.5
    }
}

pub fn luminance((r, g, b): (u8, u8, u8)) -> f32 {
    (0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32) / 255.0
}

/// An entry of the book's outline
#[derive(Clone, Debug, Default)]
pub struct Chapter {
    pub href: String,
    pub number: Option<String>,
    pub title: String,
    /// Part headings (`Part I`) are entries without a page
    pub is_part: bool,
    /// How deep in other chapters (mdBook's are pages too)
    pub depth: u8,
    /// Where on the page the entry starts, when it isn't the top (EPUBs
    /// with several chapters in one file, `chapter.xhtml#sec-2`)
    pub anchor: Option<String>,
}

// ------------------------------------------------------------------ emails

impl Page {
    /// Web and email addresses in the text that aren't links yet (a man
    /// page's SEE ALSO and AUTHORS, a README's contact line) become links:
    /// colored and followed like any other. Not in code, terminal output, or
    /// math.
    pub fn link_addresses(mut self) -> Page {
        static ADDRESS: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
            regex::Regex::new(
                r"https?://[^\s<>\x22'`]+|[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}",
            )
            .expect("a regex")
        });
        let mut links = std::mem::take(&mut self.links);
        let mut runs_fn = |runs: &mut Vec<Run>| {
            let maybe = |t: &str| t.contains('@') || t.contains("://");
            if !runs.iter().any(|r| r.link.is_none() && !r.style.code && maybe(&r.text)) {
                return;
            }
            let mut out = Vec::with_capacity(runs.len());
            for r in runs.drain(..) {
                if r.link.is_some() || r.style.code || !maybe(&r.text) {
                    out.push(r);
                    continue;
                }
                let mut last = 0;
                for m in ADDRESS.find_iter(&r.text) {
                    if m.start() < last {
                        continue;
                    }
                    let found = if m.as_str().contains("://") { url_end(m.as_str()) } else { m.as_str() };
                    let end = m.start() + found.len();
                    if m.start() > last {
                        out.push(Run { text: r.text[last..m.start()].to_string(), style: r.style, link: None });
                    }
                    let href = if found.contains("://") { found.to_string() } else { format!("mailto:{found}") };
                    links.push(Link { href: href.clone(), target: Target::External(href) });
                    out.push(Run { text: found.to_string(), style: r.style, link: Some(links.len() - 1) });
                    last = end;
                }
                if last < r.text.len() {
                    out.push(Run { text: r.text[last..].to_string(), style: r.style, link: None });
                }
            }
            *runs = out;
        };
        fn walk(blocks: &mut [Block], f: &mut dyn FnMut(&mut Vec<Run>)) {
            for b in blocks {
                match b {
                    Block::Dir(_, bs) | Block::Quote(bs) => walk(bs, f),
                    Block::Heading { runs, .. } | Block::Para(runs) => f(runs),
                    Block::List { items, .. } => items.iter_mut().for_each(|i| walk(i, f)),
                    Block::DefList(entries) => {
                        for (term, body) in entries {
                            f(term);
                            walk(body, f);
                        }
                    }
                    Block::Callout { title, body, .. } => {
                        f(title);
                        walk(body, f);
                    }
                    Block::Figure { caption, .. } => f(caption),
                    Block::Table(t) => t.rows.iter_mut().flatten().for_each(|c| f(&mut c.runs)),
                    Block::Tabset { panes, .. } => panes.iter_mut().for_each(|p| walk(p, f)),
                    Block::Comment { author, body, replies, .. } => {
                        f(author);
                        walk(body, f);
                        walk(replies, f);
                    }
                    Block::Anchor(_)
                    | Block::Term(_)
                    | Block::Code { .. }
                    | Block::Math(_)
                    | Block::Rule
                    | Block::Unsupported(_) => {}
                }
            }
        }
        walk(&mut self.blocks, &mut runs_fn);
        for fnote in &mut self.footnotes {
            walk(&mut fnote.blocks, &mut runs_fn);
        }
        self.links = links;
        self
    }
}

/// A web address found in text, without what ends the sentence after it:
/// `.`, `,`, `;`, `:`, `!`, `?`, and a `)` or `]` with no `(` / `[` of its
/// own in the address (Wikipedia's `…/Rust_(programming_language)` keeps
/// its `)`)
fn url_end(s: &str) -> &str {
    let mut end = s.len();
    loop {
        let t = &s[..end];
        let Some(c) = t.chars().last() else { break };
        let unbalanced = |open: char, close: char| c == close && t.matches(open).count() < t.matches(close).count();
        if ".,;:!?'\"".contains(c) || unbalanced('(', ')') || unbalanced('[', ']') {
            end -= c.len_utf8();
        } else {
            break;
        }
    }
    &s[..end]
}
