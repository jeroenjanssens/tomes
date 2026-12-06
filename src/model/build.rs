//! Building pages from the model directly, without an HTML round-trip.
//!
//! Sources that make their own pages (feeds, discussions, man pages, …) use
//! this instead of writing HTML strings and re-parsing them.

use super::*;

/// Builds a [`Page`] block by block, tracking links automatically.
pub struct PageBuilder {
    href: String,
    title: String,
    blocks: Vec<Block>,
    links: Vec<Link>,
    footnotes: Vec<Footnote>,
}

impl PageBuilder {
    pub fn new(href: impl Into<String>) -> Self {
        PageBuilder {
            href: href.into(),
            title: String::new(),
            blocks: Vec::new(),
            links: Vec::new(),
            footnotes: Vec::new(),
        }
    }

    /// Set an explicit title (defaults to the first h1 heading).
    #[allow(dead_code)]
    pub fn title(mut self, t: impl Into<String>) -> Self {
        self.title = t.into();
        self
    }

    /// A heading from pre-built runs.
    pub fn heading(mut self, level: u8, runs: Vec<Run>) -> Self {
        if self.title.is_empty() && level == 1 {
            self.title = runs_text(&runs);
        }
        self.blocks.push(Block::Heading { level, number: None, runs, id: None });
        self
    }

    /// A heading from plain text.
    pub fn h(self, level: u8, text: impl Into<String>) -> Self {
        self.heading(level, vec![Run::plain(text)])
    }

    /// A paragraph from pre-built runs.
    pub fn para(mut self, runs: Vec<Run>) -> Self {
        if !runs.is_empty() {
            self.blocks.push(Block::Para(runs));
        }
        self
    }

    /// A paragraph from plain text.
    pub fn p(self, text: impl Into<String>) -> Self {
        self.para(vec![Run::plain(text)])
    }

    /// A horizontal rule.
    pub fn rule(mut self) -> Self {
        self.blocks.push(Block::Rule);
        self
    }

    /// An ordered or unordered list; each item is a list of blocks.
    pub fn list(mut self, ordered: bool, items: Vec<Vec<Block>>) -> Self {
        if !items.is_empty() {
            self.blocks.push(Block::List { ordered, start: 1, markers: None, items });
        }
        self
    }

    /// A code block from pre-built lines of runs.
    #[allow(dead_code)]
    pub fn code_block(mut self, lang: Option<String>, lines: Vec<Vec<Run>>) -> Self {
        self.blocks.push(Block::Code { lang, lines, hidden: Vec::new() });
        self
    }

    /// Push any block directly.
    pub fn push(mut self, block: Block) -> Self {
        self.blocks.push(block);
        self
    }

    /// Register a link; return its index for use in `Run.link`.
    pub fn link(&mut self, href: impl Into<String>, target: Target) -> usize {
        let idx = self.links.len();
        self.links.push(Link { href: href.into(), target });
        idx
    }

    /// Register an internal link to a page (optionally with an anchor).
    pub fn internal(&mut self, page: impl Into<String>) -> usize {
        let page = page.into();
        let (p, anchor) = match page.split_once('#') {
            Some((p, a)) => (p.to_string(), Some(a.to_string())),
            None => (page.clone(), None),
        };
        self.link(page, Target::Internal { page: p, anchor })
    }

    /// Register an external URL.
    pub fn external(&mut self, url: impl Into<String>) -> usize {
        let url = url.into();
        self.link(url.clone(), Target::External(url))
    }

    /// Register a link to a footnote on the same page.
    pub fn footnote_ref(&mut self, id: impl Into<String>) -> usize {
        let id = id.into();
        self.link(format!("#{id}"), Target::Footnote(id))
    }

    /// Add a footnote (collected at the bottom of the page).
    #[allow(dead_code)]
    pub fn add_footnote(&mut self, footnote: Footnote) {
        self.footnotes.push(footnote);
    }

    /// Absorb all blocks and links from `page` into this builder.
    ///
    /// Link indices inside `page`'s blocks are remapped so they point into
    /// the builder's (growing) link table.  Call this to embed a page whose
    /// blocks were parsed with their own link vector (e.g. from
    /// `formats::parse_page`).
    pub fn append_page(mut self, page: Page) -> Self {
        let offset = self.links.len();
        self.links.extend(page.links);
        self.footnotes.extend(page.footnotes);
        for block in page.blocks {
            self.blocks.push(remap_block(block, offset));
        }
        self
    }

    /// Finish building; consume the builder and return the [`Page`].
    pub fn build(self) -> Page {
        Page {
            href: self.href,
            title: self.title,
            blocks: self.blocks,
            links: self.links,
            footnotes: self.footnotes,
            palettes: Vec::new(),
            macros: String::new(),
            dir: crate::model::Direction::Ltr,
        }
    }
}

// ---------------------------------------------------------------- run helpers

/// A [`Run`] linked to an existing link index.
pub fn linked(text: impl Into<String>, link_idx: usize) -> Run {
    Run { text: text.into(), style: Style::default(), link: Some(link_idx) }
}

/// A dim [`Run`] (for bylines and secondary text).
pub fn dim(text: impl Into<String>) -> Run {
    Run { text: text.into(), style: Style { dim: true, ..Default::default() }, link: None }
}

/// An inline-code [`Run`].
#[allow(dead_code)]
pub fn code_run(text: impl Into<String>) -> Run {
    Run { text: text.into(), style: Style { code: true, ..Default::default() }, link: None }
}

// ---------------------------------------------------------------- link remapping

/// Shift every `Run.link` index in `runs` by `offset`.
fn remap_runs(runs: &mut Vec<Run>, offset: usize) {
    for r in runs {
        if let Some(i) = r.link {
            r.link = Some(i + offset);
        }
    }
}

/// Recursively remap link indices in a block by `offset`.
fn remap_block(block: Block, offset: usize) -> Block {
    if offset == 0 {
        return block;
    }
    match block {
        Block::Heading { level, number, mut runs, id } => {
            remap_runs(&mut runs, offset);
            Block::Heading { level, number, runs, id }
        }
        Block::Para(mut runs) => {
            remap_runs(&mut runs, offset);
            Block::Para(runs)
        }
        Block::List { ordered, start, markers, items } => {
            let items = items.into_iter().map(|i| i.into_iter().map(|b| remap_block(b, offset)).collect()).collect();
            Block::List { ordered, start, markers, items }
        }
        Block::DefList(entries) => {
            let entries = entries
                .into_iter()
                .map(|(mut k, v)| {
                    remap_runs(&mut k, offset);
                    (k, v.into_iter().map(|b| remap_block(b, offset)).collect())
                })
                .collect();
            Block::DefList(entries)
        }
        Block::Quote(bs) => Block::Quote(bs.into_iter().map(|b| remap_block(b, offset)).collect()),
        Block::Callout { kind, mut title, body, collapsed } => {
            remap_runs(&mut title, offset);
            let body = body.into_iter().map(|b| remap_block(b, offset)).collect();
            Block::Callout { kind, title, body, collapsed }
        }
        Block::Code { lang, mut lines, hidden } => {
            for line in &mut lines {
                remap_runs(line, offset);
            }
            Block::Code { lang, lines, hidden }
        }
        Block::Table(mut t) => {
            for row in &mut t.rows {
                for cell in row {
                    remap_runs(&mut cell.runs, offset);
                }
            }
            remap_runs(&mut t.caption, offset);
            Block::Table(t)
        }
        Block::Figure { src, alt, mut caption, width } => {
            remap_runs(&mut caption, offset);
            Block::Figure { src, alt, caption, width }
        }
        Block::Comment { id, mut author, mut meta, op, body, replies } => {
            remap_runs(&mut author, offset);
            remap_runs(&mut meta, offset);
            let body = body.into_iter().map(|b| remap_block(b, offset)).collect();
            let replies = replies.into_iter().map(|b| remap_block(b, offset)).collect();
            Block::Comment { id, author, meta, op, body, replies }
        }
        Block::Tabset { titles, panes } => {
            let panes = panes.into_iter().map(|p| p.into_iter().map(|b| remap_block(b, offset)).collect()).collect();
            Block::Tabset { titles, panes }
        }
        Block::Dir(dir, blocks) => Block::Dir(dir, blocks.into_iter().map(|b| remap_block(b, offset)).collect()),
        // Blocks without runs: pass through unchanged
        other => other,
    }
}
