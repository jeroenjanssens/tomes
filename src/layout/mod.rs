//! Layout: wraps a page to a width and produces styled lines. Each line knows
//! where it came from (for search, yanking, folding, and links). Layout runs
//! again only when the width, folds, or image settings change.

mod code;
pub mod comment;
mod table;

use std::collections::{HashMap, HashSet};

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::model::*;
use crate::style::{Align as BlockAlign, Border, BoxWidth, Case, Element, Props, RuleWidth, Show};
use crate::theme::{callout_kind, Role};

#[derive(Clone, Debug, PartialEq)]
pub struct Seg {
    pub text: String,
    pub style: Style,
    pub role: Role,
    pub link: Option<usize>,
}

impl Seg {
    pub fn new(text: impl Into<String>, role: Role) -> Self {
        Seg { text: text.into(), style: Style::default(), role, link: None }
    }
    pub fn width(&self) -> usize {
        self.text.width()
    }
}

/// A right-to-left line's text in reading order, and each character's
/// column on screen (for search and copying)
type LogicalMap = (String, Vec<usize>);

#[derive(Clone, Debug, Default)]
pub struct Line {
    pub segs: Vec<Seg>,
    /// Paint the background from the end of the prefix to the right edge
    pub fill: Option<Role>,
    /// Don't wrap: scroll sideways instead (code, tables)
    pub nowrap: bool,
    /// Width of the prefix (indent, bars) that doesn't scroll sideways
    pub prefix_w: usize,
    /// The block this line belongs to (stable across widths)
    pub unit: u32,
    /// Index into `Layout::targets`
    pub target: Option<usize>,
    /// Index into `Layout::images`
    pub image: Option<usize>,
    /// Index into `Layout::headings` (on the heading's first line)
    pub heading: Option<usize>,
    /// The top or bottom edge of a code block (drawn half height, with
    /// rounded corners)
    pub edge: Option<Edge>,
    /// For RTL lines: the original logical text (before Arabic shaping and
    /// bidi reordering).  Used by page search and copy so they operate on
    /// readable Arabic/Hebrew rather than presentation forms.
    pub logical: Option<String>,
    /// For RTL lines: for each logical character index in `logical`, the
    /// visual column of that character in the final rendered line (including
    /// the prefix indent and right-alignment padding).  Used to map a search
    /// hit in logical text to the correct highlight columns.
    pub logical_to_col: Option<Vec<usize>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Bottom,
}

impl Line {
    pub fn text(&self) -> String {
        self.segs.iter().map(|s| s.text.as_str()).collect()
    }
    pub fn width(&self) -> usize {
        self.segs.iter().map(|s| s.width()).sum()
    }
}

#[derive(Clone, Debug)]
pub enum TargetKind {
    Term {
        commands: String,
        output: String,
        transcript: String,
        foldable: bool,
    },
    /// `foldable`: it has hidden lines
    Code {
        text: String,
        foldable: bool,
    },
    Figure {
        src: String,
        caption: String,
    },
    Table {
        tsv: String,
        /// The table's caption text (empty when there is none)
        caption: String,
        /// Whether the layout was built with fold_tables = true
        foldable: bool,
        /// The table's `collapsed` flag from the model
        default_folded: bool,
    },
    Callout {
        /// The callout's title text
        title: String,
    },
    Heading,
    /// Display math: its TeX, and its image
    Math {
        tex: String,
        src: Option<String>,
    },
    /// An autodoc function/class/method signature (Sphinx `dl.py.*`).
    /// `name` is the display label: the id minus the leading module name
    /// (e.g. `fixture.Fixture.execute` → `Fixture.execute`).
    Function {
        name: String,
    },
}

#[derive(Clone, Debug)]
pub struct BlockTarget {
    pub kind: TargetKind,
    pub start: usize,
    pub end: usize,
    pub unit: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeadingKind {
    /// A regular heading (h1–h6)
    Heading,
    /// A discussion comment; the String is the comment's id (for folding)
    Comment { id: String },
}

#[derive(Clone, Debug)]
pub struct HeadingInfo {
    pub line: usize,
    pub level: u8,
    pub number: Option<String>,
    pub title: String,
    pub id: Option<String>,
    pub unit: u32,
    pub folded: bool,
    pub kind: HeadingKind,
    /// For comment headings: total number of descendant comments (all depths).
    /// Zero for section headings.
    pub comment_children: usize,
}

#[derive(Clone, Debug)]
pub struct ImageSlot {
    pub line: usize,
    pub rows: usize,
    pub cols: usize,
    /// Columns from the left of the text area
    pub col: usize,
    pub src: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonAction {
    Copy,
    Send,
    Toggle,
}

#[derive(Clone, Debug)]
pub struct Button {
    pub line: usize,
    pub col: usize,
    pub width: usize,
    pub target: usize,
    pub action: ButtonAction,
}

#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub width: usize,
    pub lines: Vec<Line>,
    pub anchors: HashMap<String, usize>,
    pub headings: Vec<HeadingInfo>,
    pub targets: Vec<BlockTarget>,
    pub images: Vec<ImageSlot>,
    pub buttons: Vec<Button>,
    /// First line of each unit
    pub units: HashMap<u32, usize>,
    /// Where the footnotes start
    pub footnotes_start: Option<usize>,
    /// Formulas to draw (shown as TeX until they are)
    pub math: Vec<String>,
}

impl Layout {
    pub fn target_at(&self, line: usize) -> Option<usize> {
        self.lines.get(line).and_then(|l| l.target)
    }

    /// The heading whose section contains `line`
    pub fn heading_at(&self, line: usize) -> Option<usize> {
        self.headings.iter().rposition(|h| h.line <= line)
    }
}

pub struct Options<'a> {
    pub width: usize,
    /// Headings (by unit) whose sections are folded
    pub folded: &'a HashSet<u32>,
    /// Comments (by id string) whose replies are folded
    pub folded_comments: &'a HashSet<String>,
    /// Blocks (by unit) toggled from their default (long output, callouts)
    pub toggled: &'a HashSet<u32>,
    /// Fold output of terminal blocks longer than this (0: never)
    pub fold_output_after: usize,
    /// Allow tables to fold (true in the reader; false for cat and search)
    pub fold_tables: bool,
    pub images: bool,
    pub image_size: &'a dyn Fn(&str) -> Option<(u32, u32)>,
    /// Height of a cell divided by its width (in pixels)
    pub cell_aspect: f32,
    pub max_image_rows: usize,
    pub buttons: bool,
    /// The style: alignment, margins, rules, borders, …
    pub theme: &'a crate::theme::Theme,
    /// The image of a formula (`None`: math is shown as TeX)
    pub math: Option<&'a dyn Fn(&str) -> String>,
    /// A cell's size in pixels
    pub cell_px: (u16, u16),
    /// Math as Unicode where it can be (not for the search index, which
    /// keeps the TeX)
    pub unicode_math: bool,
    /// Base direction of the page (from the HTML)
    pub page_dir: crate::model::Direction,
    /// How to handle bidirectional / RTL text
    pub bidi: crate::config::BidiMode,
}

#[derive(Clone)]
struct Ctx {
    first: Option<Vec<Seg>>,
    rest: Vec<Seg>,
    width: usize,
    text_role: Role,
    list_depth: usize,
}

impl Ctx {
    fn prefix(&mut self) -> Vec<Seg> {
        self.first.take().unwrap_or_else(|| self.rest.clone())
    }
    fn prefix_w(&self) -> usize {
        self.rest.iter().map(|s| s.width()).sum()
    }
    fn avail(&self) -> usize {
        self.width.saturating_sub(self.prefix_w()).max(8)
    }
    fn child(&mut self, first_add: Vec<Seg>, rest_add: Vec<Seg>) -> Ctx {
        let mut first = self.prefix();
        first.extend(first_add);
        let mut rest = self.rest.clone();
        rest.extend(rest_add);
        Ctx { first: Some(first), rest, width: self.width, text_role: self.text_role, list_depth: self.list_depth }
    }
}

struct Builder<'a> {
    opts: &'a Options<'a>,
    out: Layout,
    seq: u32,
    pending_anchors: Vec<String>,
    cur_unit: u32,
    cur_target: Option<usize>,
    /// The page's TeX macros, for its math
    macros: &'a str,
    /// Set by `Block::Anchor(id)` when the anchor precedes an autodoc
    /// signature code block; taken and cleared at the start of every
    /// subsequent `block()` call.
    last_autodoc_anchor: Option<String>,
    /// Per-block direction override: set while processing a `Block::Dir(dir, …)`
    /// or while processing a `Block::Para` / `Block::Heading` whose first
    /// strong character determines an explicit direction.  `None` means fall
    /// back to `opts.page_dir`.
    block_dir: Option<crate::model::Direction>,
}

/// Whether an anchor before a Python code block names a function, class,
/// or method (Sphinx autodoc's `pandas.DataFrame.merge`, `fixture.run`):
/// a dotted Python name. Quarto gives every code block an id (`cb2`), with
/// no dot, so those aren't.
fn is_autodoc_id(id: &str) -> bool {
    id.contains('.')
        && id.split('.').all(|p| {
            let mut c = p.chars();
            c.next().is_some_and(|f| f.is_alphabetic() || f == '_') && c.all(|ch| ch.is_alphanumeric() || ch == '_')
        })
}

/// Display name for an autodoc id: drop the leading lowercase module
/// segment(s), keep from the first uppercase component onwards.
/// `fixture.Fixture.execute` → `Fixture.execute`, `fixture.run` → `run`.
pub(crate) fn short_autodoc_name(id: &str) -> String {
    let parts: Vec<&str> = id.split('.').collect();
    let start =
        parts.iter().position(|p| p.chars().next().is_some_and(|c| c.is_uppercase())).unwrap_or(parts.len() - 1);
    parts[start..].join(".")
}

pub fn layout(page: &Page, opts: &Options) -> Layout {
    let mut b = Builder {
        opts,
        out: Layout { width: opts.width, ..Default::default() },
        seq: 0,
        pending_anchors: Vec::new(),
        cur_unit: 0,
        cur_target: None,
        macros: &page.macros,
        last_autodoc_anchor: None,
        block_dir: None,
    };
    let mut ctx = Ctx { first: None, rest: Vec::new(), width: opts.width, text_role: Role::Text, list_depth: 0 };
    b.blank(&ctx);
    b.blocks(&page.blocks, &mut ctx, false, true);
    if !page.footnotes.is_empty() {
        b.blank(&ctx);
        b.cur_unit = b.next_seq();
        b.out.footnotes_start = Some(b.out.lines.len());
        let fp = opts.theme.props(Element::Footnotes).clone();
        let rule = fp.rule.as_deref().unwrap_or("─");
        if !rule.is_empty() {
            let w = rule_width(fp.rule_width.unwrap_or(RuleWidth::Cols(20)), opts.width, opts.width);
            b.emit(&mut ctx, vec![Seg::new(repeat_to(rule, w), Role::FootnoteRule)], LineOpts::default());
        }
        let title = fp.title.as_deref().unwrap_or("Footnotes");
        if !title.is_empty() {
            b.emit(&mut ctx, vec![Seg::new(title, Role::Heading(3))], LineOpts::default());
        }
        b.blank(&ctx);
        let label_w = page.footnotes.iter().map(|f| f.label.width()).max().unwrap_or(1) + 2;
        for f in &page.footnotes {
            b.cur_unit = b.next_seq();
            b.pending_anchors.push(f.id.clone());
            let marker = format!("{:>w$} ", format!("{}.", f.label), w = label_w - 1);
            let mut child =
                ctx.child(vec![Seg::new(marker, Role::FootnoteLabel)], vec![Seg::new(" ".repeat(label_w), Role::Text)]);
            b.blocks(&f.blocks, &mut child, true, false);
        }
    }
    b.blank(&ctx);
    b.blank(&ctx);
    b.out
}

#[derive(Default, Clone, Copy)]
struct LineOpts {
    fill: Option<Role>,
    nowrap: bool,
    image: Option<usize>,
    heading: Option<usize>,
    edge: Option<Edge>,
}

/// How many units a block (and everything in it) takes, so folded blocks
/// keep the numbering stable
fn count_units(b: &Block) -> u32 {
    if let Block::Anchor(_) = b {
        return 0;
    }
    // Dir is a transparent wrapper: its unit count is the sum of its children.
    if let Block::Dir(_, blocks) = b {
        return blocks.iter().map(count_units).sum();
    }
    1 + match b {
        Block::List { items, .. } => items.iter().flatten().map(count_units).sum(),
        Block::DefList(items) => items.iter().flat_map(|(_, d)| d).map(count_units).sum(),
        Block::Quote(bs) => bs.iter().map(count_units).sum(),
        Block::Callout { body, .. } => body.iter().map(count_units).sum(),
        Block::Tabset { panes, .. } => panes.iter().flatten().map(count_units).sum(),
        Block::Comment { body, replies, .. } => {
            body.iter().map(count_units).sum::<u32>() + replies.iter().map(count_units).sum::<u32>()
        }
        _ => 0,
    }
}

impl<'a> Builder<'a> {
    fn next_seq(&mut self) -> u32 {
        self.seq += 1;
        self.seq
    }

    fn emit(&mut self, ctx: &mut Ctx, mut segs: Vec<Seg>, o: LineOpts) -> usize {
        let mut prefix = ctx.prefix();
        let prefix_w = prefix.iter().map(|s| s.width()).sum();
        prefix.append(&mut segs);
        let idx = self.out.lines.len();
        for a in self.pending_anchors.drain(..) {
            self.out.anchors.entry(a).or_insert(idx);
        }
        self.out.units.entry(self.cur_unit).or_insert(idx);
        self.out.lines.push(Line {
            segs: prefix,
            fill: o.fill,
            nowrap: o.nowrap,
            prefix_w,
            unit: self.cur_unit,
            target: self.cur_target,
            image: o.image,
            heading: o.heading,
            edge: o.edge,
            logical: None,
            logical_to_col: None,
        });
        idx
    }

    fn props(&self, e: Element) -> Props {
        self.opts.theme.props(e).clone()
    }

    fn placeholder_mark(&self) -> String {
        self.props(Element::FigurePlaceholder).mark.unwrap_or_else(|| "▣".into())
    }

    /// Wrap runs, with what the style adds to text: prefixes and suffixes
    /// of inline code, emphasis, and strong text, and footnote marks as
    /// `[1]` instead of `¹`
    fn wrap(&self, runs: &[Run], width: usize) -> Vec<Vec<Seg>> {
        let theme = self.opts.theme;
        let affix = |e: Element| {
            let p = theme.props(e);
            (p.prefix.clone().unwrap_or_default(), p.suffix.clone().unwrap_or_default())
        };
        type Is = fn(&Style) -> bool;
        let kinds: [(Element, Is); 4] = [
            (Element::Code, |s| s.code),
            (Element::Strong, |s| s.bold),
            (Element::Emphasis, |s| s.italic),
            (Element::Strikethrough, |s| s.strike),
        ];
        let affixes: Vec<_> = kinds
            .iter()
            .map(|(e, f)| (affix(*e), *f))
            .filter(|((pre, suf), _)| !pre.is_empty() || !suf.is_empty())
            .collect();
        let superscript = theme.props(Element::FootnoteRef).superscript.unwrap_or(true);
        let unicode = self.opts.unicode_math && runs.iter().any(|r| r.style.math);
        if affixes.is_empty() && superscript && !unicode {
            return wrap(runs, width);
        }
        let mut out: Vec<Run> = Vec::new();
        for (i, r) in runs.iter().enumerate() {
            let mut r = r.clone();
            if r.style.note && !superscript {
                r.text = format!("[{}]", normal_digits(&r.text));
            }
            if r.style.math && unicode {
                r.text = crate::unimath::convert_with(&r.text, self.macros);
            }
            for ((pre, suf), is) in &affixes {
                let prev = i > 0 && is(&runs[i - 1].style);
                let next = runs.get(i + 1).is_some_and(|n| is(&n.style));
                if is(&r.style) {
                    if !prev {
                        r.text = format!("{pre}{}", r.text);
                    }
                    if !next {
                        r.text.push_str(suf);
                    }
                }
            }
            out.push(r);
        }
        wrap(&out, width)
    }

    /// `n` blank lines between blocks
    fn gap(&mut self, ctx: &Ctx, n: u16) {
        if n == 0 {
            return;
        }
        self.blank(ctx);
        for _ in 1..n {
            let segs = blank_segs(ctx);
            self.out.lines.push(Line { segs, unit: self.cur_unit, target: None, ..Default::default() });
        }
    }

    fn blank(&mut self, ctx: &Ctx) {
        let segs = blank_segs(ctx);
        if self.out.lines.last().is_some_and(|l| l.text().trim().is_empty() && l.fill.is_none() && l.image.is_none())
            && segs.is_empty()
        {
            // Never two blank lines in a row at the top level
            if self.out.lines.len() > 1 {
                return;
            }
        }
        let idx = self.out.lines.len();
        self.out.lines.push(Line { segs, unit: self.cur_unit, target: None, ..Default::default() });
        let _ = idx;
    }

    fn blocks(&mut self, blocks: &[Block], ctx: &mut Ctx, tight: bool, top: bool) {
        let mut prev: Option<Element> = None;
        let mut i = 0;
        while i < blocks.len() {
            let b = &blocks[i];
            if let Block::Anchor(id) = b {
                self.pending_anchors.push(id.clone());
                // Also track as a potential autodoc anchor: a python Code block
                // that immediately follows picks this up as a Function target.
                self.last_autodoc_anchor = Some(id.clone());
                i += 1;
                continue;
            }
            let el = element_of(b);
            if let Some(p) = prev {
                if !tight {
                    let below = self.opts.theme.props(p).margin_bottom.unwrap_or(1);
                    let above = self.opts.theme.props(el).margin_top.unwrap_or(1);
                    self.gap(ctx, below.max(above));
                }
            }
            prev = Some(el);
            if top {
                // Comment blocks handle their own folding via folded_comments
                if let Block::Comment { .. } = b {
                    self.cur_unit = self.next_seq();
                    self.comment(b, 0, ctx);
                    i += 1;
                    continue;
                }
                if let Block::Heading { level, .. } = b {
                    let unit = self.seq + 1;
                    let folded = self.opts.folded.contains(&unit);
                    self.block(b, ctx, folded);
                    if folded {
                        // Skip the section
                        let mut j = i + 1;
                        while j < blocks.len() {
                            if let Block::Heading { level: l2, .. } = &blocks[j] {
                                if l2 <= level {
                                    break;
                                }
                            }
                            if let Block::Anchor(_) = &blocks[j] {
                                // Anchors in a folded section point at the heading
                                if let Block::Anchor(id) = &blocks[j] {
                                    let line = self.out.lines.len().saturating_sub(1);
                                    self.out.anchors.entry(id.clone()).or_insert(line);
                                }
                            }
                            self.seq += count_units(&blocks[j]);
                            j += 1;
                        }
                        i = j;
                        continue;
                    }
                    i += 1;
                    continue;
                }
            }
            self.block(b, ctx, false);
            i += 1;
        }
    }

    fn add_target(&mut self, kind: TargetKind, start: usize) -> usize {
        self.out.targets.push(BlockTarget { kind, start, end: start, unit: self.cur_unit });
        self.out.targets.len() - 1
    }

    fn close_target(&mut self, t: usize) {
        self.out.targets[t].end = self.out.lines.len();
        self.cur_target = None;
    }

    /// Whether the page uses RTL bidi processing.
    /// The effective text direction for the block currently being laid out.
    /// Respects the block-level override (`Block::Dir` or first-strong
    /// detection), falling back to the page direction.
    fn effective_dir(&self) -> crate::model::Direction {
        self.block_dir.unwrap_or(self.opts.page_dir)
    }

    fn is_rtl(&self) -> bool {
        self.effective_dir() == crate::model::Direction::Rtl && self.opts.bidi != crate::config::BidiMode::Off
    }

    /// Shape and reorder a line of segments when bidi is active.
    /// For `bidi = "terminal"` the text is passed through unchanged (the
    /// terminal handles both shaping and reordering itself).
    /// For `bidi = "off"` this is a no-op.
    ///
    /// For `bidi = "tomes"`, shape and reorder whenever the line contains RTL
    /// characters, even in an LTR block.  An Arabic word inside an English
    /// sentence must be shaped and placed in visual order just like it would be
    /// in a pure RTL paragraph; only the paragraph base direction differs.
    fn bidi_line(&self, segs: Vec<Seg>) -> Vec<Seg> {
        use crate::config::BidiMode;
        match self.opts.bidi {
            BidiMode::Off | BidiMode::Terminal => segs,
            BidiMode::Tomes => {
                let has_rtl = segs.iter().any(|s| crate::bidi::has_rtl(&s.text));
                if has_rtl || self.effective_dir() == crate::model::Direction::Rtl {
                    let shaped = crate::bidi::shape_runs(&segs);
                    crate::bidi::reorder_line(&shaped, self.effective_dir())
                } else {
                    segs
                }
            }
        }
    }

    /// Determine the base direction for a block whose text has no explicit
    /// `dir` attribute.
    ///
    /// - In an RTL page: the block is RTL when its text contains any RTL
    ///   strong character, and LTR when it contains none (English paragraphs
    ///   and code blocks stay LTR).
    /// - In an LTR page: use first-strong (Unicode Bidi P2/P3), as before.
    ///
    /// A block that already has an explicit direction from an ancestor
    /// `Block::Dir` or the HTML `dir` attribute is not passed to this
    /// function; callers check `self.block_dir.is_none()` first.
    fn detect_block_dir(&self, text: &str) -> crate::model::Direction {
        if self.opts.page_dir == crate::model::Direction::Rtl {
            if crate::bidi::has_rtl(text) {
                crate::model::Direction::Rtl
            } else {
                crate::model::Direction::Ltr
            }
        } else {
            crate::bidi::first_strong_direction(text)
        }
    }

    /// Convert a "logical" alignment (from style properties) to a physical
    /// screen alignment, flipping Left↔Right for RTL pages.
    ///
    /// Style properties use logical start/end: `align = "left"` means "align
    /// to the start of the line".  For RTL pages, the start is on the right.
    fn physical_align(&self, logical: BlockAlign) -> BlockAlign {
        if self.is_rtl() {
            match logical {
                BlockAlign::Left => BlockAlign::Right,
                BlockAlign::Right => BlockAlign::Left,
                BlockAlign::Center => BlockAlign::Center,
            }
        } else {
            logical
        }
    }

    /// A paragraph (or a caption, a term) as its element says: indent,
    /// case, prefix and suffix, and alignment
    fn para(&mut self, runs: &[Run], ctx: &mut Ctx, role: Role, el: Element) {
        let p = self.props(el);
        let indent = p.indent.unwrap_or(0) as usize;
        let mut child;
        let ctx = if indent > 0 {
            child = ctx
                .child(vec![Seg::new(" ".repeat(indent), Role::Text)], vec![Seg::new(" ".repeat(indent), Role::Text)]);
            &mut child
        } else {
            ctx
        };
        let runs = decorate(runs, &p);
        let width = ctx.avail();
        let align = self.physical_align(p.align.unwrap_or(BlockAlign::Left));
        // Always use bidi_line_with_map when bidi = "tomes": it short-circuits
        // for lines with no RTL characters (returns segs unchanged with None),
        // and correctly shapes + reorders LTR lines that contain Arabic words.
        let needs_map = self.opts.bidi == crate::config::BidiMode::Tomes;
        for mut line in self.wrap(&runs, width) {
            for s in &mut line {
                if s.role == Role::Text {
                    s.role = role;
                }
            }
            let (visual, bidi_map) = if needs_map {
                crate::bidi::bidi_line_with_map(&line, self.effective_dir())
            } else {
                (self.bidi_line(line), None)
            };
            // Compute the left-offset that precedes the content in the final line:
            // prefix indent + alignment padding.
            let content_w: usize = visual.iter().map(|s| s.width()).sum();
            let pad = width.saturating_sub(content_w);
            let align_w = match align {
                BlockAlign::Left => 0,
                BlockAlign::Right => pad,
                BlockAlign::Center => pad / 2,
            };
            let prefix_offset = ctx.prefix_w() + align_w;
            self.emit(ctx, aligned(visual, width, align), LineOpts::default());
            // Patch the last-emitted line with logical text and final column map.
            if let Some((logical_text, content_cols)) = bidi_map {
                let final_cols: Vec<usize> = content_cols.iter().map(|&c| prefix_offset + c).collect();
                if let Some(last) = self.out.lines.last_mut() {
                    last.logical = Some(logical_text);
                    last.logical_to_col = Some(final_cols);
                }
            }
        }
    }

    fn block(&mut self, b: &Block, ctx: &mut Ctx, folded: bool) {
        self.cur_unit = self.next_seq();
        let unit = self.cur_unit;
        // Take any pending autodoc anchor.  It was set by the previous
        // Block::Anchor and is consumed here; for Code blocks it may
        // become a Function target; for all others it is simply dropped.
        let pending_anchor = self.last_autodoc_anchor.take();
        match b {
            Block::Anchor(id) => {
                self.last_autodoc_anchor = Some(id.clone());
            }
            Block::Heading { level, number, runs, id } => {
                // Detect base direction when no ancestor Block::Dir has set an
                // explicit one.  Uses the page-direction-aware rule so that a
                // mixed "R لعلم البيانات" title in an RTL book is treated as
                // RTL (right-aligned, "R" at visual right), not LTR.
                let old_dir = self.block_dir;
                if self.block_dir.is_none() {
                    let text: String = runs.iter().map(|r| r.text.as_str()).collect();
                    self.block_dir = Some(self.detect_block_dir(&text));
                }
                let level = *level;
                let hp = self.props(Element::heading(level));
                let np = self.props(Element::heading_number(level));
                if let Some(id) = id {
                    self.pending_anchors.push(id.clone());
                }
                let mut head_runs = Vec::new();
                if folded {
                    head_runs.push(Run::plain("▸ "));
                }
                if let Some(p) = hp.prefix.as_deref().filter(|p| !p.is_empty()) {
                    head_runs.push(Run::plain(p));
                }
                let show = match np.show.unwrap_or(Show::Yes) {
                    Show::Yes => true,
                    Show::No => false,
                    Show::Chapters => level == 1,
                };
                if let (Some(n), true) = (number, show) {
                    let mut r = Run::plain(number_text(np.format.as_deref().unwrap_or("{n} "), n));
                    r.style.number = has_text(&np);
                    head_runs.push(r);
                }
                head_runs.extend(with_case(runs, hp.case));
                if let Some(p) = hp.suffix.as_deref().filter(|p| !p.is_empty()) {
                    head_runs.push(Run::plain(p));
                }
                if folded {
                    head_runs.push(Run::styled(" …", Style { dim: true, ..Default::default() }));
                }
                let hidx = self.out.headings.len();
                self.out.headings.push(HeadingInfo {
                    line: self.out.lines.len(),
                    level,
                    number: number.clone(),
                    // (its math as it reads, not as TeX: the outline and
                    // `toc` show it)
                    title: runs
                        .iter()
                        .map(|r| {
                            if r.style.math {
                                crate::unimath::convert_with(&r.text, self.macros)
                            } else {
                                r.text.clone()
                            }
                        })
                        .collect(),
                    id: id.clone(),
                    unit,
                    folded,
                    kind: HeadingKind::Heading,
                    comment_children: 0,
                });
                let t = self.add_target(TargetKind::Heading, self.out.lines.len());
                self.cur_target = Some(t);
                let indent = hp.indent.unwrap_or(0) as usize;
                let mut child;
                let ctx = if indent > 0 {
                    child = ctx.child(
                        vec![Seg::new(" ".repeat(indent), Role::Text)],
                        vec![Seg::new(" ".repeat(indent), Role::Text)],
                    );
                    &mut child
                } else {
                    ctx
                };
                let width = ctx.avail();
                let align = self.physical_align(hp.align.unwrap_or(BlockAlign::Left));
                let chars = hp.border.and_then(box_chars);
                let (pad_lines, pad_cols) = hp.padding.unwrap_or((0, if chars.is_some() { 1 } else { 0 }));
                let (pad_lines, pad_cols) = (pad_lines as usize, pad_cols as usize);
                let inner = if chars.is_some() { width.saturating_sub(2 + 2 * pad_cols).max(1) } else { width };
                let mut lines = self.wrap(&head_runs, inner);
                for line in &mut lines {
                    for s in line.iter_mut() {
                        s.role = Role::Heading(level);
                    }
                }
                // Same as para: always use bidi_line_with_map when Tomes so
                // LTR headings with Arabic words are shaped and reordered.
                let needs_map = self.opts.bidi == crate::config::BidiMode::Tomes;
                let lines_and_maps: Vec<(Vec<Seg>, Option<LogicalMap>)> = if needs_map {
                    lines.into_iter().map(|l| crate::bidi::bidi_line_with_map(&l, self.effective_dir())).collect()
                } else {
                    lines.into_iter().map(|l| (self.bidi_line(l), None)).collect()
                };
                let max_w = lines_and_maps.iter().map(|(l, _)| line_w(l)).max().unwrap_or(0);
                let mut first = true;
                let mut emit = |b: &mut Self, ctx: &mut Ctx, segs: Vec<Seg>, bidi_map: Option<(String, Vec<usize>)>| {
                    let o = LineOpts { heading: if first { Some(hidx) } else { None }, ..Default::default() };
                    first = false;
                    let content_w: usize = segs.iter().map(|s| s.width()).sum();
                    let pad = width.saturating_sub(content_w);
                    let align_w = match align {
                        BlockAlign::Left => 0,
                        BlockAlign::Right => pad,
                        BlockAlign::Center => pad / 2,
                    };
                    let prefix_offset = ctx.prefix_w() + align_w;
                    b.emit(ctx, aligned(segs, width, align), o);
                    if let Some((logical_text, content_cols)) = bidi_map {
                        let final_cols: Vec<usize> = content_cols.iter().map(|&c| prefix_offset + c).collect();
                        if let Some(last) = b.out.lines.last_mut() {
                            last.logical = Some(logical_text);
                            last.logical_to_col = Some(final_cols);
                        }
                    }
                };
                let mut box_w = max_w;
                if let Some(c) = chars {
                    let content = match hp.box_width.unwrap_or(BoxWidth::Text) {
                        BoxWidth::Text => max_w,
                        BoxWidth::Full => inner,
                    }
                    .min(inner);
                    box_w = content + 2 * pad_cols + 2;
                    let edge = Role::Border(Element::heading(level));
                    let text_align = hp.text_align.or(hp.align).unwrap_or(BlockAlign::Left);
                    let side = |segs: Vec<Seg>| {
                        let body = aligned(segs, content, text_align);
                        let fill = content.saturating_sub(line_w(&body)) + pad_cols;
                        let mut v = vec![Seg::new(c.v, edge), Seg::new(" ".repeat(pad_cols), Role::Text)];
                        v.extend(body);
                        v.push(Seg::new(" ".repeat(fill), Role::Text));
                        v.push(Seg::new(c.v, edge));
                        v
                    };
                    // Box headings: bidi map is omitted (column offset is complex inside borders)
                    emit(
                        self,
                        ctx,
                        vec![Seg::new(format!("{}{}{}", c.tl, repeat_to(c.h, box_w - 2), c.tr), edge)],
                        None,
                    );
                    for _ in 0..pad_lines {
                        emit(self, ctx, side(Vec::new()), None);
                    }
                    for (line, _) in lines_and_maps {
                        emit(self, ctx, side(line), None);
                    }
                    for _ in 0..pad_lines {
                        emit(self, ctx, side(Vec::new()), None);
                    }
                    emit(
                        self,
                        ctx,
                        vec![Seg::new(format!("{}{}{}", c.bl, repeat_to(c.h, box_w - 2), c.br), edge)],
                        None,
                    );
                } else {
                    for (line, bidi_map) in lines_and_maps {
                        emit(self, ctx, line, bidi_map);
                    }
                }
                let rule = hp.rule.as_deref().unwrap_or("");
                if !rule.is_empty() && !folded {
                    let w = rule_width(hp.rule_width.unwrap_or(RuleWidth::Text), width, box_w);
                    let segs = vec![Seg::new(repeat_to(rule, w), Role::HeadingRule(level))];
                    self.emit(ctx, aligned(segs, width, align), LineOpts::default());
                }
                self.close_target(t);
                self.block_dir = old_dir;
            }
            Block::Para(runs) => {
                // When there is no ancestor Block::Dir, detect the base
                // direction using the page-direction-aware rule:
                // - RTL page: RTL if any RTL strong character, else LTR.
                // - LTR page: first-strong (P2/P3).
                // This keeps English paragraphs in Arabic books left-aligned
                // while giving a "R لعلم البيانات"-style title its correct
                // RTL treatment.
                let old_dir = self.block_dir;
                if self.block_dir.is_none() {
                    let text: String = runs.iter().map(|r| r.text.as_str()).collect();
                    self.block_dir = Some(self.detect_block_dir(&text));
                }
                let role = ctx.text_role;
                self.para(runs, ctx, role, Element::Paragraph);
                self.block_dir = old_dir;
            }
            Block::List { ordered, start, markers, items } => {
                let n = items.len();
                let bullets = self.props(Element::ListBullet).bullets.unwrap_or_default();
                let number = self.props(Element::ListNumber).format.unwrap_or_else(|| "{n}.".into());
                let labels: Vec<String> = (0..n)
                    .map(|i| match markers {
                        Some(m) => m.get(i).cloned().unwrap_or_else(|| format!("{}.", i + 1)),
                        None if *ordered => number_text(&number, &(*start as usize + i).to_string()),
                        None if bullets.is_empty() => "•".to_string(),
                        None => bullets[ctx.list_depth % bullets.len()].clone(),
                    })
                    .collect();
                let mw = labels.iter().map(|l| l.width()).max().unwrap_or(1) + 1;
                let tight = items.iter().all(|it| it.iter().filter(|b| !matches!(b, Block::Anchor(_))).count() <= 1);
                for (i, item) in items.iter().enumerate() {
                    if i > 0 && !tight {
                        self.blank(ctx);
                    }
                    let role = match (markers.is_some(), *ordered) {
                        (true, _) => Role::Marker,
                        (false, true) => Role::ListNumber,
                        (false, false) => Role::ListMarker,
                    };
                    if self.is_rtl() {
                        // RTL: bullet on the right, just past the text.
                        // The bullet takes `mw` columns from the right edge.
                        // Mirror the LTR layout: use an indent prefix on the
                        // left for continuation lines, but reduce the content
                        // width by `mw` so the bullet suffix fits.
                        let indent = Seg::new(" ".repeat(mw), Role::Text);
                        let mut child = ctx.child(vec![indent.clone()], vec![indent]);
                        // Reserve mw columns on the right for the bullet
                        child.width = child.width.saturating_sub(mw);
                        child.list_depth += 1;
                        let item_start = self.out.lines.len();
                        if item.iter().all(|b| matches!(b, Block::Anchor(_))) {
                            self.emit(&mut child, Vec::new(), LineOpts::default());
                        }
                        self.blocks(item, &mut child, false, false);
                        // Append bullet as a right-side suffix to the first
                        // content line of the item
                        let bullet_str = format!(" {}", labels[i].trim());
                        let mut appended = false;
                        for line in &mut self.out.lines[item_start..] {
                            if !appended && line.segs.iter().any(|s| !s.text.trim().is_empty()) {
                                line.segs.push(Seg::new(bullet_str.clone(), role));
                                appended = true;
                            }
                        }
                    } else {
                        let label = format!("{:>w$} ", labels[i], w = mw - 1);
                        let mut child =
                            ctx.child(vec![Seg::new(label, role)], vec![Seg::new(" ".repeat(mw), Role::Text)]);
                        child.list_depth += 1;
                        if item.iter().all(|b| matches!(b, Block::Anchor(_))) {
                            self.emit(&mut child, Vec::new(), LineOpts::default());
                        }
                        self.blocks(item, &mut child, false, false);
                    }
                }
            }
            Block::DefList(items) => {
                for (i, (term, defs)) in items.iter().enumerate() {
                    if i > 0 {
                        self.blank(ctx);
                    }
                    self.para(term, ctx, Role::DefinitionTerm, Element::DefinitionTerm);
                    let indent = " ".repeat(self.props(Element::DefinitionBody).indent.unwrap_or(4) as usize);
                    let mut child =
                        ctx.child(vec![Seg::new(indent.clone(), Role::Text)], vec![Seg::new(indent, Role::Text)]);
                    self.blocks(defs, &mut child, false, false);
                }
            }
            Block::Quote(blocks) => {
                let qp = self.props(Element::Quote);
                let mut pre = " ".repeat(qp.indent.unwrap_or(0) as usize);
                if let Some(bar) = qp.bar.as_deref().filter(|b| !b.is_empty()) {
                    pre.push_str(bar);
                    pre.push(' ');
                }
                let mut child = ctx.child(vec![Seg::new(pre.clone(), Role::Quote)], vec![Seg::new(pre, Role::Quote)]);
                child.text_role = Role::Quote;
                self.blocks(blocks, &mut child, false, false);
            }
            Block::Callout { kind, title, body, collapsed } => {
                let k = callout_kind(kind);
                let collapsed = *collapsed ^ self.opts.toggled.contains(&unit);
                let title_text = crate::model::runs_text(title);
                let t = self.add_target(TargetKind::Callout { title: title_text }, self.out.lines.len());
                self.cur_target = Some(t);
                let cp = self.props(Element::callout(k));
                let chars = cp.border.and_then(box_chars);
                let bar = match chars {
                    Some(c) => format!("{} ", c.v),
                    None => cp.bar.as_deref().filter(|b| !b.is_empty()).map(|b| format!("{b} ")).unwrap_or_default(),
                };
                let first_line = self.out.lines.len();
                // The box's right edge is at the end of the text column
                let right = ctx.width.saturating_sub(1);
                if let Some(c) = chars {
                    let w = ctx.avail().saturating_sub(2);
                    let edge = vec![Seg::new(format!("{}{}{}", c.tl, repeat_to(c.h, w), c.tr), Role::CalloutBar(k))];
                    self.emit(ctx, edge, LineOpts::default());
                }
                let mut head = vec![Seg::new(bar.clone(), Role::CalloutBar(k))];
                if collapsed {
                    let m = cp.collapsed_marker.as_deref().unwrap_or("▸");
                    head.push(Seg::new(format!("{m} "), Role::CalloutTitle(k)));
                }
                if let Some(icon) = cp.icon.as_deref().filter(|i| !i.is_empty()) {
                    head.push(Seg::new(format!("{icon} "), Role::CalloutTitle(k)));
                }
                let width = ctx.avail().saturating_sub(4);
                for (i, mut line) in self.wrap(title, width).into_iter().enumerate() {
                    for s in &mut line {
                        s.role = Role::CalloutTitle(k);
                    }
                    let line = self.bidi_line(line);
                    let mut segs = if i == 0 { head.clone() } else { vec![Seg::new(bar.clone(), Role::CalloutBar(k))] };
                    segs.extend(line);
                    self.emit(ctx, segs, LineOpts::default());
                }
                let mut child = ctx.child(
                    vec![Seg::new(bar.clone(), Role::CalloutBar(k))],
                    vec![Seg::new(bar.clone(), Role::CalloutBar(k))],
                );
                self.close_target(t);
                if collapsed {
                    self.seq += body.iter().map(count_units).sum::<u32>();
                } else {
                    self.blank(&child);
                    self.blocks(body, &mut child, false, false);
                }
                if let Some(c) = chars {
                    // Close the box: the right edge, and the bottom
                    let start = first_line + 1;
                    for line in &mut self.out.lines[start..] {
                        let w = line.width();
                        if w < right {
                            line.segs.push(Seg::new(" ".repeat(right - w), Role::Text));
                        }
                        if w <= right {
                            line.segs.push(Seg::new(c.v, Role::CalloutBar(k)));
                        }
                    }
                    let w = ctx.avail().saturating_sub(2);
                    let edge = vec![Seg::new(format!("{}{}{}", c.bl, repeat_to(c.h, w), c.br), Role::CalloutBar(k))];
                    self.emit(ctx, edge, LineOpts::default());
                }
            }
            Block::Term(tb) => self.term(tb, ctx, unit),
            Block::Code { lang, lines, hidden } => {
                let text = lines.iter().map(|l| runs_text(l)).collect::<Vec<_>>().join("\n");
                let n_hidden = hidden.iter().filter(|h| **h).count();
                let shown = n_hidden == 0 || self.opts.toggled.contains(&unit);
                let start = self.out.lines.len();
                // A python code block immediately preceded by Block::Anchor is an
                // autodoc function/class/method signature → emit a Function target.
                let target_kind = if lang.as_deref() == Some("python") {
                    if let Some(id) = pending_anchor.filter(|id| is_autodoc_id(id)) {
                        TargetKind::Function { name: short_autodoc_name(&id) }
                    } else {
                        TargetKind::Code { text, foldable: n_hidden > 0 }
                    }
                } else {
                    TargetKind::Code { text, foldable: n_hidden > 0 }
                };
                let t = self.add_target(target_kind, start);
                self.cur_target = Some(t);
                let fill = LineOpts { fill: Some(Role::CodeBg), nowrap: true, ..Default::default() };
                let top = self.emit(ctx, Vec::new(), LineOpts { edge: Some(Edge::Top), ..fill });
                let label = match (lang, n_hidden, shown) {
                    (_, 0, _) => lang.clone(),
                    (Some(l), n, false) => {
                        Some(format!("{l} · {n} hidden {} (za)", if n == 1 { "line" } else { "lines" }))
                    }
                    (None, n, false) => Some(format!("{n} hidden {} (za)", if n == 1 { "line" } else { "lines" })),
                    (l, _, true) => l.clone(),
                };
                self.add_buttons(top, t, ctx, label.as_deref(), false);
                for (i, l) in lines.iter().enumerate() {
                    let is_hidden = hidden.get(i).copied().unwrap_or(false);
                    if is_hidden && !shown {
                        continue;
                    }
                    let mut segs = vec![Seg::new(" ", Role::Text)];
                    segs.extend(l.iter().map(|r| Seg {
                        text: r.text.replace('\t', "    "),
                        style: if is_hidden { Style { dim: true, ..r.style } } else { r.style },
                        role: if is_hidden { Role::Hidden } else { Role::Text },
                        link: r.link,
                    }));
                    self.emit(ctx, segs, fill);
                }
                self.emit(ctx, Vec::new(), LineOpts { edge: Some(Edge::Bottom), ..fill });
                self.close_target(t);
            }
            Block::Figure { src, alt, caption, width } => {
                let cap = runs_text(caption);
                let t = self.add_target(TargetKind::Figure { src: src.clone(), caption: cap }, self.out.lines.len());
                self.cur_target = Some(t);
                let avail = ctx.avail();
                let size = if self.opts.images { (self.opts.image_size)(src) } else { None };
                match size {
                    Some((w, h)) if w > 0 && h > 0 => {
                        let mut cols = ((avail as f32) * width.unwrap_or(1.0).min(1.0)).round().max(10.0) as usize;
                        cols = cols.min(avail);
                        let mut rows =
                            ((cols as f32) * (h as f32) / (w as f32) / self.opts.cell_aspect).round().max(1.0) as usize;
                        if rows > self.opts.max_image_rows {
                            rows = self.opts.max_image_rows;
                            cols = ((rows as f32) * self.opts.cell_aspect * (w as f32) / (h as f32)).round().max(1.0)
                                as usize;
                            cols = cols.min(avail);
                        }
                        let col = match self.props(Element::Figure).align.unwrap_or(BlockAlign::Center) {
                            BlockAlign::Left => 0,
                            BlockAlign::Center => (avail - cols) / 2,
                            BlockAlign::Right => avail - cols,
                        };
                        let slot = self.out.images.len();
                        let first = self.out.lines.len();
                        self.out.images.push(ImageSlot { line: first, rows, cols, col, src: src.clone() });
                        for _ in 0..rows {
                            self.emit(ctx, Vec::new(), LineOpts { image: Some(slot), ..Default::default() });
                        }
                    }
                    _ => {
                        let name = src.rsplit('/').next().unwrap_or(src);
                        // Notebook outputs are named by their hash
                        let stem = name.split('.').next().unwrap_or(name);
                        let hashed = stem.len() >= 32 && stem.chars().all(|c| c.is_ascii_hexdigit());
                        let label = if !alt.is_empty() {
                            alt.clone()
                        } else if hashed {
                            String::new()
                        } else {
                            name.to_string()
                        };
                        self.emit(
                            ctx,
                            vec![Seg::new(
                                if label.is_empty() {
                                    format!("{} Image  (Enter to view)", self.placeholder_mark())
                                } else {
                                    format!("{} Image: {label}  (Enter to view)", self.placeholder_mark())
                                },
                                Role::Placeholder,
                            )],
                            LineOpts::default(),
                        );
                    }
                }
                if !caption.is_empty() {
                    self.para(caption, ctx, Role::Caption, Element::FigureCaption);
                }
                self.close_target(t);
            }
            Block::Table(table) => self.table(table, ctx, unit),
            Block::Math(tex) => {
                // MathJax gets the page's macros before the formula
                let src = self.opts.math.map(|m| m(&format!("{}{}", self.macros, tex.trim())));
                let t = self.add_target(
                    TargetKind::Math { tex: tex.trim().to_string(), src: src.clone() },
                    self.out.lines.len(),
                );
                self.cur_target = Some(t);
                let size = src.as_deref().and_then(|s| (self.opts.image_size)(s));
                match (src, size) {
                    // Drawn: an image, in whole cells, centered
                    (Some(src), Some((w, h))) if w > 0 && h > 0 => {
                        let (cw, ch) = (self.opts.cell_px.0.max(1) as usize, self.opts.cell_px.1.max(1) as usize);
                        let avail = ctx.avail();
                        let cols = (w as usize).div_ceil(cw).min(avail);
                        let rows = (h as usize).div_ceil(ch).max(1);
                        let col = (avail - cols) / 2;
                        let slot = self.out.images.len();
                        self.out.images.push(ImageSlot { line: self.out.lines.len(), rows, cols, col, src });
                        for _ in 0..rows {
                            self.emit(ctx, Vec::new(), LineOpts { image: Some(slot), ..Default::default() });
                        }
                    }
                    (src, _) => {
                        if let Some(s) = src {
                            self.out.math.push(s);
                        }
                        let indent = " ".repeat(self.props(Element::MathDisplay).indent.unwrap_or(4) as usize);
                        // As Unicode when all of it converts, else its TeX
                        let text = if self.opts.unicode_math {
                            let u = crate::unimath::convert_with(tex.trim(), self.macros);
                            if u != tex.trim() {
                                u
                            } else {
                                tex.clone()
                            }
                        } else {
                            tex.clone()
                        };
                        for l in text.lines() {
                            self.emit(
                                ctx,
                                vec![Seg::new(format!("{indent}{}", l.trim()), Role::Math)],
                                LineOpts { nowrap: true, ..Default::default() },
                            );
                        }
                    }
                }
                self.close_target(t);
            }
            Block::Tabset { titles, panes } => {
                for (i, pane) in panes.iter().enumerate() {
                    if i > 0 {
                        self.blank(ctx);
                    }
                    let title = titles.get(i).cloned().unwrap_or_default();
                    let marker = self.props(Element::TabsetTitle).marker.unwrap_or_else(|| "▍".into());
                    let segs = if marker.is_empty() {
                        vec![Seg::new(title, Role::TabsetTitle)]
                    } else {
                        vec![Seg::new(marker, Role::TabsetMarker), Seg::new(format!(" {title}"), Role::TabsetTitle)]
                    };
                    self.emit(ctx, segs, LineOpts::default());
                    self.blank(ctx);
                    self.blocks(pane, ctx, false, false);
                }
            }
            Block::Rule => {
                let rp = self.props(Element::Rule);
                let w = rule_width(rp.rule_width.unwrap_or(RuleWidth::Full), ctx.avail(), ctx.avail());
                let rule = rp.rule.unwrap_or_else(|| "─".into());
                if !rule.is_empty() {
                    let align = rp.align.unwrap_or(BlockAlign::Left);
                    let avail = ctx.avail();
                    self.emit(
                        ctx,
                        aligned(vec![Seg::new(repeat_to(&rule, w), Role::Rule)], avail, align),
                        LineOpts::default(),
                    );
                }
            }
            Block::Unsupported(what) => {
                self.emit(
                    ctx,
                    vec![Seg::new(
                        format!("{} Not shown here: {what} (gx opens the page in a browser)", self.placeholder_mark()),
                        Role::Placeholder,
                    )],
                    LineOpts::default(),
                );
            }
            // Comments at the top level are handled by the `blocks` function
            // calling `comment()` directly. When called from `block()` (e.g.
            // nested inside another block), render inline.
            Block::Comment { .. } => {
                self.comment(b, 0, ctx);
            }
            // Direction override: process inner blocks with the given base direction.
            // The Dir wrapper itself has no visual output; it only changes what
            // `is_rtl()` returns while its inner blocks are laid out.
            Block::Dir(dir, blocks) => {
                let old = self.block_dir;
                self.block_dir = Some(*dir);
                self.blocks(blocks, ctx, false, false);
                self.block_dir = old;
            }
        }
    }
}

/// Superscript digits back to normal ones: `¹²` → `12`
fn normal_digits(s: &str) -> String {
    s.chars()
        .map(|c| match "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|d| d == c) {
            Some(i) => char::from(b'0' + i as u8),
            None => c,
        })
        .collect()
}

/// The element whose margins a block has
fn element_of(b: &Block) -> Element {
    match b {
        Block::Heading { level, .. } => Element::heading(*level),
        Block::List { ordered: true, .. } => Element::ListNumber,
        Block::List { .. } => Element::ListBullet,
        Block::DefList(_) => Element::Definition,
        Block::Quote(_) => Element::Quote,
        Block::Callout { kind, .. } => Element::callout(callout_kind(kind)),
        Block::Term(_) => Element::TerminalBlock,
        Block::Code { .. } => Element::CodeBlock,
        Block::Figure { .. } => Element::Figure,
        Block::Table(_) => Element::Table,
        Block::Math(_) => Element::MathDisplay,
        Block::Tabset { .. } => Element::Tabset,
        Block::Rule => Element::Rule,
        Block::Comment { .. } => Element::CommentBlock,
        _ => Element::Paragraph,
    }
}

/// The prefix of a blank line: the bars of quotes and callouts, without
/// trailing spaces
fn blank_segs(ctx: &Ctx) -> Vec<Seg> {
    let mut segs = ctx.rest.clone();
    while let Some(last) = segs.last_mut() {
        let t = last.text.trim_end().to_string();
        if t.is_empty() {
            segs.pop();
        } else {
            last.text = t;
            break;
        }
    }
    segs
}

fn line_w(segs: &[Seg]) -> usize {
    segs.iter().map(|s| s.width()).sum()
}

/// Spaces in front, for a line that's centered or at the right
fn aligned(segs: Vec<Seg>, width: usize, align: BlockAlign) -> Vec<Seg> {
    let pad = width.saturating_sub(line_w(&segs));
    let left = match align {
        BlockAlign::Left => return segs,
        BlockAlign::Center => pad / 2,
        BlockAlign::Right => pad,
    };
    if left == 0 {
        return segs;
    }
    let mut v = vec![Seg::new(" ".repeat(left), Role::Text)];
    v.extend(segs);
    v
}

/// A character repeated to fill `w` columns
fn repeat_to(s: &str, w: usize) -> String {
    let cw = s.width().max(1);
    s.repeat(w / cw)
}

fn rule_width(rw: RuleWidth, full: usize, text: usize) -> usize {
    match rw {
        RuleWidth::Full => full,
        RuleWidth::Text => text,
        RuleWidth::Cols(n) => (n as usize).min(full),
    }
}

/// `{n}` is the whole number (`5.1`), `{last}` its last part, `{chapter}` its first
fn number_text(format: &str, n: &str) -> String {
    let last = n.rsplit('.').next().unwrap_or(n);
    let chapter = n.split('.').next().unwrap_or(n);
    format.replace("{n}", n).replace("{last}", last).replace("{chapter}", chapter)
}

/// Whether properties change how text looks (so it needs a segment of its own)
fn has_text(p: &Props) -> bool {
    p.color.is_some()
        || p.background.is_some()
        || p.bold.is_some()
        || p.italic.is_some()
        || p.dim.is_some()
        || p.reverse.is_some()
        || p.strikethrough.is_some()
        || p.underline.is_some()
}

fn with_case(runs: &[Run], case: Option<Case>) -> Vec<Run> {
    let mut start = true;
    runs.iter()
        .map(|r| {
            let text = match case {
                None | Some(Case::AsIs) => r.text.clone(),
                Some(Case::Upper) => r.text.to_uppercase(),
                Some(Case::Lower) => r.text.to_lowercase(),
                Some(Case::Title) => r
                    .text
                    .chars()
                    .map(|c| {
                        let up = start && c.is_alphabetic();
                        start = c.is_whitespace();
                        if up {
                            c.to_uppercase().collect::<String>()
                        } else {
                            c.to_string()
                        }
                    })
                    .collect(),
            };
            Run { text, ..r.clone() }
        })
        .collect()
}

/// Case, prefix, and suffix
fn decorate(runs: &[Run], p: &Props) -> Vec<Run> {
    let mut v = Vec::new();
    if let Some(pre) = p.prefix.as_deref().filter(|s| !s.is_empty()) {
        v.push(Run::plain(pre));
    }
    if p.case.is_some() {
        v.extend(with_case(runs, p.case));
    } else {
        v.extend(runs.iter().cloned());
    }
    if let Some(suf) = p.suffix.as_deref().filter(|s| !s.is_empty()) {
        v.push(Run::plain(suf));
    }
    v
}

#[derive(Clone, Copy)]
struct BoxChars {
    tl: &'static str,
    tr: &'static str,
    bl: &'static str,
    br: &'static str,
    h: &'static str,
    v: &'static str,
}

/// The characters of a box (`none` and `minimal`: no box)
fn box_chars(b: Border) -> Option<BoxChars> {
    let c = |tl, tr, bl, br, h, v| Some(BoxChars { tl, tr, bl, br, h, v });
    match b {
        Border::Rounded => c("╭", "╮", "╰", "╯", "─", "│"),
        Border::Square => c("┌", "┐", "└", "┘", "─", "│"),
        Border::Heavy => c("┏", "┓", "┗", "┛", "━", "┃"),
        Border::Double => c("╔", "╗", "╚", "╝", "═", "║"),
        Border::Ascii => c("+", "+", "+", "+", "-", "|"),
        Border::None | Border::Minimal => None,
    }
}

enum Tok {
    Word(Vec<Seg>),
    Space(Seg),
    Break,
}

fn push_seg(v: &mut Vec<Seg>, text: &str, style: Style, link: Option<usize>) {
    if let Some(last) = v.last_mut() {
        if last.style == style && last.link == link {
            last.text.push_str(text);
            return;
        }
    }
    v.push(Seg { text: text.to_string(), style, role: Role::Text, link });
}

fn tokens(runs: &[Run]) -> Vec<Tok> {
    let mut toks = Vec::new();
    let mut word: Vec<Seg> = Vec::new();
    for r in runs {
        let mut buf = String::new();
        for ch in r.text.chars() {
            if ch == ' ' || ch == '\n' {
                if !buf.is_empty() {
                    push_seg(&mut word, &buf, r.style, r.link);
                    buf.clear();
                }
                if !word.is_empty() {
                    toks.push(Tok::Word(std::mem::take(&mut word)));
                }
                if ch == ' ' {
                    toks.push(Tok::Space(Seg { text: " ".into(), style: r.style, role: Role::Text, link: r.link }));
                } else {
                    toks.push(Tok::Break);
                }
            } else {
                buf.push(if ch == '\u{a0}' { ' ' } else { ch });
            }
        }
        if !buf.is_empty() {
            push_seg(&mut word, &buf, r.style, r.link);
        }
    }
    if !word.is_empty() {
        toks.push(Tok::Word(word));
    }
    toks
}

/// Greedy word wrap. Words longer than the width are split.
pub fn wrap(runs: &[Run], width: usize) -> Vec<Vec<Seg>> {
    let width = width.max(1);
    let mut lines: Vec<Vec<Seg>> = Vec::new();
    let mut cur: Vec<Seg> = Vec::new();
    let mut cur_w = 0usize;
    let mut space: Option<Seg> = None;
    let flush = |cur: &mut Vec<Seg>, lines: &mut Vec<Vec<Seg>>, cur_w: &mut usize| {
        lines.push(std::mem::take(cur));
        *cur_w = 0;
    };
    for tok in tokens(runs) {
        match tok {
            Tok::Break => {
                flush(&mut cur, &mut lines, &mut cur_w);
                space = None;
            }
            Tok::Space(s) => {
                if cur_w > 0 {
                    space = Some(s);
                }
            }
            Tok::Word(segs) => {
                let w: usize = segs.iter().map(|s| s.width()).sum();
                let sp = if space.is_some() { 1 } else { 0 };
                if cur_w > 0 && cur_w + sp + w > width {
                    flush(&mut cur, &mut lines, &mut cur_w);
                    space = None;
                }
                if let Some(s) = space.take() {
                    if cur_w > 0 {
                        push_seg(&mut cur, &s.text, s.style, s.link);
                        cur_w += 1;
                    }
                }
                if w <= width {
                    for s in segs {
                        push_seg(&mut cur, &s.text, s.style, s.link);
                    }
                    cur_w += w;
                } else {
                    // Split a long word over lines
                    for s in segs {
                        for ch in s.text.chars() {
                            let cw = ch.width().unwrap_or(0);
                            if cur_w + cw > width && cur_w > 0 {
                                flush(&mut cur, &mut lines, &mut cur_w);
                            }
                            let mut b = [0u8; 4];
                            push_seg(&mut cur, ch.encode_utf8(&mut b), s.style, s.link);
                            cur_w += cw;
                        }
                    }
                }
            }
        }
    }
    if !cur.is_empty() || lines.is_empty() {
        lines.push(cur);
    }
    lines
}

/// Plain text of blocks (for table cells with block content, and the index)
pub fn plain_text(blocks: &[Block]) -> String {
    let mut out = Vec::new();
    for b in blocks {
        match b {
            Block::Heading { runs, .. } | Block::Para(runs) => out.push(runs_text(runs)),
            Block::List { items, .. } => {
                for it in items {
                    out.push(plain_text(it));
                }
            }
            Block::DefList(items) => {
                for (t, d) in items {
                    out.push(runs_text(t));
                    out.push(plain_text(d));
                }
            }
            Block::Quote(bs) => out.push(plain_text(bs)),
            Block::Callout { title, body, .. } => {
                out.push(runs_text(title));
                out.push(plain_text(body));
            }
            Block::Term(t) => out.push(t.transcript()),
            Block::Code { lines, .. } => out.push(lines.iter().map(|l| runs_text(l)).collect::<Vec<_>>().join("\n")),
            Block::Figure { caption, .. } => out.push(runs_text(caption)),
            Block::Table(t) => out.push(t.to_tsv()),
            Block::Math(t) => out.push(t.clone()),
            Block::Tabset { panes, .. } => {
                for p in panes {
                    out.push(plain_text(p));
                }
            }
            Block::Comment { author, meta, body, replies, .. } => {
                out.push(runs_text(author));
                out.push(runs_text(meta));
                out.push(plain_text(body));
                out.push(plain_text(replies));
            }
            Block::Dir(_, inner) => out.push(plain_text(inner)),
            _ => {}
        }
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_words() {
        let runs = vec![Run::plain("the quick brown fox jumps over the lazy dog")];
        let lines: Vec<String> = wrap(&runs, 10).iter().map(|l| l.iter().map(|s| s.text.as_str()).collect()).collect();
        assert_eq!(lines, vec!["the quick", "brown fox", "jumps over", "the lazy", "dog"]);
    }

    #[test]
    fn splits_long_words() {
        let runs = vec![Run::plain("abcdefghijkl")];
        let lines: Vec<String> = wrap(&runs, 5).iter().map(|l| l.iter().map(|s| s.text.as_str()).collect()).collect();
        assert_eq!(lines, vec!["abcde", "fghij", "kl"]);
    }

    #[test]
    fn keeps_styles_across_words() {
        let runs = vec![
            Run::plain("see "),
            Run { text: "Chapter 2".into(), style: Style::default(), link: Some(0) },
            Run::plain("."),
        ];
        let lines = wrap(&runs, 80);
        assert_eq!(lines.len(), 1);
        assert_eq!(
            lines[0].iter().filter(|s| s.link == Some(0)).map(|s| s.text.as_str()).collect::<String>(),
            "Chapter 2"
        );
    }
}
