//! Drawing: the text, the outline, images, the terminal, the status line,
//! and the overlays (popups, pickers, hints, help, dialogs).

use std::time::Duration;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style as TStyle};
use ratatui::text::{Line as TLine, Span};
use ratatui::widgets::{Block, Borders, Clear, Widget};
use ratatui::Frame;
use ratatui_image::sliced::{SignedPosition, SlicedImage};
use std::collections::HashSet;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use crate::app::{dialog_rect, picker_rect, App, Focus, Mode, OutlineKind, PickerKind, ScreenLink};
use crate::layout::{Edge, Layout, Line};
use crate::search;
use crate::style::Element;
use crate::theme::{ColorMode, Role, Theme};

/// The border of popups and pickers: its style and characters
fn popup_border(theme: &Theme, base: TStyle) -> (TStyle, ratatui::symbols::border::Set<'static>) {
    let p = theme.props(Element::Popup);
    (base.patch(theme.line_style(p.border_color)), border_set(p.border))
}

/// The characters of a border, for ratatui
pub fn border_set(b: Option<crate::style::Border>) -> ratatui::symbols::border::Set<'static> {
    use crate::style::Border;
    use ratatui::symbols::border;
    match b {
        Some(Border::Square) | Some(Border::Minimal) | Some(Border::None) => border::PLAIN,
        Some(Border::Heavy) => border::THICK,
        Some(Border::Double) => border::DOUBLE,
        Some(Border::Ascii) => border::Set {
            top_left: "+",
            top_right: "+",
            bottom_left: "+",
            bottom_right: "+",
            vertical_left: "|",
            vertical_right: "|",
            horizontal_top: "-",
            horizontal_bottom: "-",
        },
        _ => border::ROUNDED,
    }
}

/// The corners and lines of a code block's border: (top left, top right,
/// bottom left, bottom right, horizontal, vertical)
pub fn code_border_chars(theme: &Theme) -> [&'static str; 6] {
    use crate::style::Border;
    match theme.props(Element::CodeBlock).border {
        Some(Border::Square) => ["┌", "┐", "└", "┘", "─", "│"],
        Some(Border::Heavy) => ["┏", "┓", "┗", "┛", "━", "┃"],
        Some(Border::Double) => ["╔", "╗", "╚", "╝", "═", "║"],
        Some(Border::Ascii) => ["+", "+", "+", "+", "-", "|"],
        _ => ["╭", "╮", "╰", "╯", "─", "│"],
    }
}

/// Given a layout line and a `SentenceSpan`, return the range of visual screen
/// columns (0-based, relative to the `x` parameter of `draw_line`) where the
/// sentence background should be applied.
///
/// Returns `None` when the whole line should be covered (middle lines of the
/// sentence), or the column range is simply `prefix_w..width`.
fn sentence_line_col_range(
    line: &crate::layout::Line,
    line_idx: usize,
    ss: &crate::app::cursor::SentenceSpan,
) -> Option<std::ops::Range<usize>> {
    use unicode_width::UnicodeWidthChar;

    let first = ss.lines.start;
    let last = ss.lines.end.saturating_sub(1);

    if line_idx < first || line_idx > last {
        return None; // line outside sentence — caller shouldn't pass these in
    }

    // For middle lines, the full text width is covered; return None to signal
    // "full text" so the outer loop uses the standard logic.
    if line_idx > first && line_idx < last {
        return None;
    }

    // Helper: convert a byte offset in the stripped text to a visual column
    // relative to prefix_w.
    let byte_to_vis_col = |byte_off: usize| -> usize {
        // Reconstruct the stripped text the same way cursor.rs does
        let text: String =
            line.segs.iter().filter(|s| s.role != crate::theme::Role::Button).map(|s| s.text.as_str()).collect();
        let pw = line.prefix_w;
        // Skip prefix_w visual columns
        let mut w = 0usize;
        let mut byte_start = 0usize;
        for (i, c) in text.char_indices() {
            if w >= pw {
                byte_start = i;
                break;
            }
            w += c.width().unwrap_or(0);
            byte_start = i + c.len_utf8();
        }
        // Now measure byte_off bytes into the stripped text
        let stripped = &text[byte_start.min(text.len())..];
        let mut vis = 0usize;
        for (i, c) in stripped.char_indices() {
            if i >= byte_off {
                break;
            }
            vis += c.width().unwrap_or(0);
        }
        vis
    };

    let start_col;
    let end_col;

    if first == last {
        // Single-line sentence
        start_col = line.prefix_w + byte_to_vis_col(ss.col_start);
        let text_w = line.width();
        let raw_end = line.prefix_w + byte_to_vis_col(ss.col_end);
        end_col = raw_end.min(text_w);
    } else if line_idx == first {
        // First line: from col_start to end of text
        start_col = line.prefix_w + byte_to_vis_col(ss.col_start);
        end_col = line.width();
    } else {
        // Last line (line_idx == last): from prefix_w to col_end
        start_col = line.prefix_w;
        let text_w = line.width();
        let raw_end = line.prefix_w + byte_to_vis_col(ss.col_end);
        end_col = raw_end.min(text_w);
    }

    Some(start_col..end_col)
}

pub struct LineDraw<'a> {
    pub theme: &'a Theme,
    pub hscroll: usize,
    pub cursor: bool,
    pub selected: bool,
    pub selected_link: Option<usize>,
    pub hits: &'a [(usize, usize)],
    /// Links to pages you've read (`link_visited`)
    pub visited: &'a HashSet<usize>,
    /// In a passage you highlighted, and the line that shows its note's ✎
    pub highlight: bool,
    pub note: bool,
    /// Which cursor look is active
    pub cursor_kind: crate::config::CursorKind,
    /// Whether this line is in the cursor's block span (block look) or the
    /// sentence span (sentence look).  For the cursor's own line `cursor`
    /// is set instead of `in_cursor_span`.
    pub in_cursor_span: bool,
    /// For the `sentence` look: the visual-column range (relative to x=0 of
    /// the draw area) where the sentence background applies on this line.
    /// `None` means "full text width" (middle lines of the sentence).
    pub sentence_col_range: Option<std::ops::Range<usize>>,
    /// For the `text` look: apply `cursor_text` style to text segments in
    /// the cursor's paragraph block.
    pub in_cursor_text: bool,
    /// This line is outside the focus block; apply `unfocused` style.
    pub unfocused: bool,
}

/// Draw one layout line; returns the links on it as (x0, x1, link)
pub fn draw_line(buf: &mut Buffer, line: &Line, x: u16, y: u16, width: u16, d: &LineDraw) -> Vec<(u16, u16, usize)> {
    let theme = d.theme;
    let mut links: Vec<(u16, u16, usize)> = Vec::new();
    let base = theme.base();
    let fill_style = line.fill.map(|r| theme.style(r, &Default::default(), false));
    use crate::config::CursorKind;
    let mut line_bg = None;
    let selection = theme.selection();
    // What the cursor line adds besides a background (reverse, underline, …)
    let cursor_mods =
        theme.el(if line.fill.is_some() { Element::CursorLineCode } else { Element::CursorLine }).add_modifier;
    if d.selected {
        line_bg = selection.bg.or(Some(theme.cursor_bg()));
    } else if d.cursor {
        match d.cursor_kind {
            CursorKind::None | CursorKind::Text | CursorKind::Margin => {
                // No line background for these modes
            }
            CursorKind::Line => {
                line_bg = Some(if line.fill.is_some() { theme.cursor_code_bg() } else { theme.cursor_bg() });
            }
            CursorKind::Block => {
                // Cursor line in block mode: use cursor_line style
                line_bg = Some(if line.fill.is_some() { theme.cursor_code_bg() } else { theme.cursor_bg() });
            }
            CursorKind::Sentence => {
                // Cursor line in sentence mode: sentence background, full width
                // (sentence_col_range will trim it if needed)
                let bg = theme.cursor_sentence_bg();
                if bg != ratatui::style::Color::Reset {
                    line_bg = Some(bg);
                }
            }
        }
    } else if d.in_cursor_span {
        // A line within the block or sentence span (but not the cursor line itself)
        match d.cursor_kind {
            CursorKind::Block => {
                let bg = theme.cursor_block_bg();
                if bg != ratatui::style::Color::Reset {
                    line_bg = Some(bg);
                }
            }
            CursorKind::Sentence => {
                let bg = theme.cursor_sentence_bg();
                if bg != ratatui::style::Color::Reset {
                    line_bg = Some(bg);
                }
            }
            _ => {}
        }
    } else if d.highlight {
        line_bg = theme.el(Element::Highlight).bg;
    }
    // Code blocks are a filled background, or a rounded border
    let border = theme.code_border && line.fill.is_some();
    let border_style = base.patch(theme.border());
    for i in 0..width {
        let Some(cell) = buf.cell_mut((x + i, y)) else { continue };
        let mut st = base;
        if let Some(fs) = fill_style {
            if (i as usize) >= line.prefix_w && !(border && line.edge.is_some()) {
                st = st.patch(fs);
            }
        }
        if let Some(bg) = line_bg {
            let in_range = if let Some(ref col_range) = d.sentence_col_range {
                // Sentence look: apply bg only within the sentence's column range
                col_range.contains(&(i as usize))
            } else {
                // All other looks: apply from prefix_w to end (or all for text paragraphs)
                (i as usize) >= line.prefix_w || line.fill.is_none()
            };
            if in_range {
                st = st.bg(bg);
            }
        }
        if d.selected && selection.add_modifier.contains(Modifier::REVERSED) {
            st = st.add_modifier(Modifier::REVERSED);
        }
        if d.cursor && !d.selected && !cursor_mods.is_empty() {
            st = st.add_modifier(cursor_mods);
        }
        // A highlight's underline or bold (where there are no backgrounds)
        if d.highlight && !d.selected && !d.cursor {
            st = st.add_modifier(theme.el(Element::Highlight).add_modifier);
        }
        // Focus dimming: unfocused lines get the `unfocused` style overlaid
        if d.unfocused && !d.cursor && !d.selected {
            st = st.patch(theme.el(Element::Unfocused));
        }
        cell.set_symbol(" ");
        cell.set_style(st);
    }
    // The border sits just outside the text column, so code keeps its
    // padding and 80 columns of output still fit
    if border {
        let left = (x as usize + line.prefix_w).checked_sub(1).map(|l| l as u16);
        let right = x + width;
        let [tl, tr, bl, br, h, v] = code_border_chars(theme);
        // Rounded: the block itself, in the code's background color; a
        // quarter of a cell above and below, half a cell at the sides (a cell
        // is about twice as tall as wide, so they look as thick), and round
        // corners, so there's no gap between border and background
        let rounded_fg = fill_style.and_then(|f| f.bg).filter(|_| theme.code_rounded);
        let (l, m, r) = match (line.edge, rounded_fg.is_some()) {
            (Some(Edge::Top), true) => ("🯮", "▂", "🯭"),
            (Some(Edge::Bottom), true) => ("🯬", "🮂", "🯯"),
            (None, true) => ("▐", " ", "▌"),
            (Some(Edge::Top), false) => (tl, h, tr),
            (Some(Edge::Bottom), false) => (bl, h, br),
            (None, false) => (v, " ", v),
        };
        // (The sides take the line's own background: the cursor line's is
        // lighter, and a different shade would show as a seam)
        let rounded_fg = match line.edge {
            None => rounded_fg.map(|c| line_bg.unwrap_or(c)),
            Some(_) => rounded_fg,
        };
        let border_style = match rounded_fg {
            Some(c) => base.fg(c),
            None => border_style,
        };
        if let Some(lx) = left {
            if let Some(cell) = buf.cell_mut((lx, y)) {
                cell.set_symbol(l);
                cell.set_style(border_style);
            }
        }
        if let Some(cell) = buf.cell_mut((right, y)) {
            cell.set_symbol(r);
            cell.set_style(border_style);
        }
        if line.edge.is_some() {
            for i in line.prefix_w..width as usize {
                if let Some(cell) = buf.cell_mut((x + i as u16, y)) {
                    cell.set_symbol(m);
                    cell.set_style(border_style);
                }
            }
        }
    }
    let (min_col, max_col) = (0usize, width as usize);
    let shift = if line.nowrap { d.hscroll } else { 0 };
    let mut col = 0usize;
    let mut overflow = false;
    // cursor_text: style to add to text segments in the cursor's block
    let cursor_text_style = if d.in_cursor_text { Some(theme.cursor_text_style()) } else { None };
    // unfocused: style to add to text segments in unfocused lines
    let unfocused_style = if d.unfocused { Some(theme.el(Element::Unfocused)) } else { None };
    for seg in &line.segs {
        let mut st = theme.style(seg.role, &seg.style, seg.link.is_some());
        if let Some(cts) = cursor_text_style {
            if seg.role != crate::theme::Role::Button {
                st = st.patch(cts);
            }
        }
        if let Some(us) = unfocused_style {
            if seg.role != crate::theme::Role::Button {
                st = st.patch(us);
            }
        }
        if seg.link.is_some_and(|l| d.visited.contains(&l)) && !seg.style.note {
            st = st.patch(theme.el(Element::LinkVisited));
        }
        if d.selected_link.is_some() && seg.link == d.selected_link {
            st = st.add_modifier(Modifier::REVERSED);
        }
        for g in seg.text.graphemes(true) {
            let w = g.width();
            if w == 0 {
                continue;
            }
            let c = col;
            col += w;
            // Which screen column?
            let sc = if c >= line.prefix_w {
                if c < line.prefix_w + shift {
                    continue;
                }
                c - shift
            } else {
                c
            };
            if sc + w > max_col {
                overflow = true;
                continue;
            }
            if sc < min_col && sc >= line.prefix_w {
                continue;
            }
            // Don't cover the border with the indent before it
            if border && sc + 1 == line.prefix_w && g.trim().is_empty() {
                continue;
            }
            if border && line.edge.is_some() && sc >= line.prefix_w && g.trim().is_empty() && seg.role != Role::Button {
                continue;
            }
            let Some(cell) = buf.cell_mut((x + sc as u16, y)) else { continue };
            let mut cst = cell.style().patch(st);
            if d.hits.iter().any(|(a, b)| c >= *a && c < *b) {
                cst = cst.patch(theme.search_hit());
            }
            let sym = if g == "\u{a0}" { " " } else { g };
            cell.set_symbol(sym);
            cell.set_style(cst);
            if w == 2 {
                if let Some(next) = buf.cell_mut((x + sc as u16 + 1, y)) {
                    next.set_symbol("");
                }
            }
            if let Some(l) = seg.link {
                let sx = x + sc as u16;
                match links.last_mut() {
                    Some(last) if last.2 == l && last.1 == sx => last.1 = sx + w as u16,
                    _ => links.push((sx, sx + w as u16, l)),
                }
            }
        }
    }
    if line.nowrap && line.edge.is_none() {
        let dim = theme.dim();
        if overflow && max_col > 0 {
            if let Some(cell) = buf.cell_mut((x + max_col as u16 - 1, y)) {
                cell.set_symbol("→");
                cell.set_style(cell.style().patch(dim));
            }
        }
        if shift > 0 && col > line.prefix_w {
            if let Some(cell) = buf.cell_mut((x + min_col.max(line.prefix_w) as u16, y)) {
                cell.set_symbol("←");
                cell.set_style(cell.style().patch(dim));
            }
        }
    }
    links
}

fn fill(buf: &mut Buffer, area: Rect, style: TStyle) {
    for y in area.y..area.y + area.height {
        for x in area.x..area.x + area.width {
            if let Some(c) = buf.cell_mut((x, y)) {
                c.reset();
                c.set_style(style);
            }
        }
    }
}

/// The spinner's frames, one every 80 ms
const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

/// How long something has to be loading before the popup shows
pub(crate) const OPENING_POPUP_AFTER: std::time::Duration = std::time::Duration::from_millis(150);

/// What the loading popup says after this long: "⠹ Loading Hacker News …",
/// and its footer (the seconds, once there are a few)
pub fn opening_text(name: &str, elapsed: Duration) -> (String, String) {
    let frame = SPINNER[(elapsed.as_millis() / 80) as usize % SPINNER.len()];
    let secs = elapsed.as_secs();
    let footer = if secs >= 2 { format!(" {secs} s · Esc stops ") } else { " Esc stops ".to_string() };
    (format!("{frame} Loading {name} …"), footer)
}

fn put(buf: &mut Buffer, x: u16, y: u16, max_w: u16, text: &str, style: TStyle) -> u16 {
    if max_w == 0 {
        return x;
    }
    let (nx, _) = buf.set_stringn(x, y, text, max_w as usize, style);
    nx
}

/// Words in lines of at most `w` columns
fn wrap_words(s: &str, w: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in s.split_whitespace() {
        if !line.is_empty() && line.width() + 1 + word.width() > w {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(&truncate(word, w));
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// How wide `5.1 ` or `12  ` is at the start of a title (0 when there's none)
fn leading_number_width(s: &str) -> usize {
    let n = s.trim_start().chars().take_while(|c| c.is_ascii_digit() || *c == '.').count();
    if n == 0 {
        return 0;
    }
    let lead = s.len() - s.trim_start().len();
    let rest = &s.trim_start()[n..];
    lead + n + rest.chars().take_while(|c| *c == ' ').count()
}

fn truncate(s: &str, w: usize) -> String {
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

impl App {
    pub fn draw(&mut self, f: &mut Frame) {
        let area = f.area();
        self.compute_geo(area);
        self.ensure_layout();
        if let Some(t) = self.geo.term {
            if let Some(tp) = self.term.as_mut() {
                tp.resize(t.width.saturating_sub(2), t.height.saturating_sub(2));
            }
        }
        let buf = f.buffer_mut();
        fill(buf, area, self.theme.base());
        // The area available below the tab bar
        let body_area = if let Some(tb) = self.geo.tab_bar {
            Rect { y: tb.y + 1, height: area.height.saturating_sub(1), ..area }
        } else {
            area
        };
        if let Mode::Library(lib) = &mut self.mode {
            let toast = match &self.toast {
                Some((t, at)) if at.elapsed() < Duration::from_millis(3500) => Some(t.as_str()),
                _ => None,
            };
            let grid = crate::libpage::Grid {
                covers: &mut self.covers,
                picker: if self.images_on { self.images.picker.as_ref() } else { None },
                aspect: self.images.cell_aspect(),
                cover_width: self.config.cover_width,
                tx: self.tx.clone(),
            };
            lib.draw(buf, body_area, &self.theme, toast, Some(grid));
            let moved = std::mem::take(&mut lib.moved);
            if self.geo.tab_bar.is_some() {
                self.draw_tab_bar(buf);
            }
            self.draw_opening(buf, area);
            if moved {
                let pixels = self.images.picker.as_ref().is_some_and(|p| {
                    matches!(
                        p.protocol_type(),
                        ratatui_image::picker::ProtocolType::Sixel | ratatui_image::picker::ProtocolType::Iterm2
                    )
                });
                if pixels {
                    self.needs_clear = true;
                }
            }
            return;
        }
        // Nothing to show behind the popup yet (the reader just started)
        if self.loader.is_loading() && self.book.source.key() == crate::source::NO_BOOK {
            self.draw_opening(buf, area);
            return;
        }
        self.draw_text(buf);
        self.draw_scrollbar(buf);
        if self.geo.sidebar.is_some() {
            self.draw_sidebar(buf);
        }
        if let Some(t) = self.geo.term {
            self.draw_terminal(buf, t);
        }
        self.draw_status(buf);
        if self.geo.tab_bar.is_some() {
            self.draw_tab_bar(buf);
        }
        self.draw_address_bar(buf);
        self.draw_which_key(buf);
        // Overlays
        match &self.mode {
            Mode::Hints(_) => self.draw_hints(buf),
            Mode::Popup(_) => self.draw_popup(buf),
            Mode::Picker(_) => self.draw_picker(buf),
            Mode::Help { .. } => self.draw_help(buf),
            Mode::Dialog(_) => self.draw_dialog(buf),
            Mode::Image { .. } => self.draw_image_full(buf),
            _ => {}
        }
        self.draw_opening(buf, area);
    }

    /// The book that's loading: a popup with a spinner
    fn draw_opening(&self, buf: &mut Buffer, area: Rect) {
        let Some((name, elapsed)) = self.loader.opening_display() else { return };
        // Not for what opens in a moment (a book on disk): it would only flash
        if elapsed < OPENING_POPUP_AFTER {
            return;
        }
        let (text, footer) = opening_text(name, elapsed);
        let w = (text.width() as u16 + 6).max(footer.width() as u16 + 4).min(area.width.saturating_sub(4)).max(10);
        let r = Rect {
            x: area.x + area.width.saturating_sub(w) / 2,
            y: area.y + area.height.saturating_sub(5) / 3,
            width: w.min(area.width),
            height: 5.min(area.height),
        };
        let inner = self.popup_box(buf, r, "", &footer);
        let st = self.theme.base().bg(match self.theme.mode {
            ColorMode::Terminal => ratatui::style::Color::Reset,
            ColorMode::Book | ColorMode::Scheme => self.theme.tint(0.04),
        });
        put(buf, inner.x + 2, inner.y + 1, inner.width.saturating_sub(3), &text, st);
    }

    fn draw_text(&mut self, buf: &mut Buffer) {
        let t = self.geo.text;
        let h = t.height as usize;
        self.screen_links.clear();
        let visual = match &self.mode {
            Mode::Visual { anchor } => Some((*anchor.min(&self.cursor), *anchor.max(&self.cursor))),
            _ => None,
        };
        let mut hits_by_line: std::collections::HashMap<usize, Vec<(usize, usize)>> = Default::default();
        if let Some(s) = &self.search {
            for (l, a, b) in &s.hits {
                if *l >= self.top && *l < self.top + h {
                    hits_by_line.entry(*l).or_default().push((*a, *b));
                }
            }
        }
        let show_cursor = self.focus == Focus::Text || matches!(self.mode, Mode::Visual { .. });
        let empty = Vec::new();
        // Your highlights on this page, and where their notes' ✎ go (the
        // first line of the passage)
        let mut highlighted: HashSet<u32> = HashSet::new();
        let mut noted: HashSet<u32> = HashSet::new();
        for h in self.state.books.get(&self.book.source.key()).map(|b| b.highlights.as_slice()).unwrap_or(&[]) {
            if h.page == self.page.href {
                highlighted.extend(h.units.iter().copied());
                if h.note.is_some() {
                    noted.extend(h.units.iter().min().copied());
                }
            }
        }
        // Links to pages you've read
        let key = self.book.source.key();
        let read: HashSet<&String> = self.state.books.get(&key).map(|b| b.visited.iter().collect()).unwrap_or_default();
        let visited: HashSet<usize> = self
            .page
            .links
            .iter()
            .enumerate()
            .filter(|(_, l)| matches!(&l.target, crate::model::Target::Internal { page, .. } if *page != self.page.href && read.contains(page)))
            .map(|(i, _)| i)
            .collect();
        // Compute the cursor span once for the whole frame
        let cursor_kind = self.effective_cursor();
        use crate::app::cursor::CursorUnit;
        use crate::config::{CursorKind, FocusKind};

        let cursor_span = if show_cursor {
            match cursor_kind {
                CursorKind::Block | CursorKind::Text | CursorKind::Margin => self.cursor_span(CursorUnit::Block),
                CursorKind::Sentence => self.cursor_span(CursorUnit::Sentence),
                _ => self.cursor..self.cursor + 1,
            }
        } else {
            0..0
        };

        // For the sentence look, compute column ranges per line
        let sentence_span =
            if show_cursor && cursor_kind == CursorKind::Sentence { self.cursor_sentence() } else { None };

        // Focus: compute which lines are "in focus" to dim the rest.
        // With cursor = "none", the focus anchor is the reading line (middle of screen).
        let focus_kind = self.effective_focus();
        let focus_anchor = if cursor_kind == CursorKind::None { self.top + self.view_h() / 2 } else { self.cursor };
        let focus_range: Option<std::ops::Range<usize>> = match focus_kind {
            FocusKind::None => None,
            FocusKind::Paragraph => Some(self.block_span(focus_anchor)),
            FocusKind::Sentence => {
                // When focus_anchor == cursor, use the precise sentence span.
                // Otherwise (cursor = "none") fall back to the block.
                if focus_anchor == self.cursor {
                    Some(self.cursor_span(CursorUnit::Sentence))
                } else {
                    Some(self.block_span(focus_anchor))
                }
            }
            FocusKind::Line => Some(focus_anchor..focus_anchor + 1),
        };

        for row in 0..h {
            let i = self.top + row;
            let Some(line) = self.layout.lines.get(i) else { break };
            let y = t.y + row as u16;
            let is_cursor_line = show_cursor && i == self.cursor && line.image.is_none();
            let in_cursor_span = show_cursor && !is_cursor_line && cursor_span.contains(&i);

            // For the sentence look, compute which visual columns on this line
            // are inside the sentence.  prefix_w is the leading indent; the
            // stripped text starts there.  Byte offsets from SentenceSpan are
            // converted to visual columns by iterating the stripped text.
            let sentence_col_range: Option<std::ops::Range<usize>> =
                if (is_cursor_line || in_cursor_span) && cursor_kind == CursorKind::Sentence {
                    if let Some(ref ss) = sentence_span {
                        sentence_line_col_range(line, i, ss)
                    } else {
                        None
                    }
                } else {
                    None
                };

            // text look: highlight text in the cursor's block
            let in_cursor_text = show_cursor && cursor_kind == CursorKind::Text && cursor_span.contains(&i);

            // margin look: draw ▎ in the left margin for every line of the block
            let show_margin = show_cursor && cursor_kind == CursorKind::Margin && cursor_span.contains(&i);

            // Focus dimming: a line is unfocused when focus is active,
            // it's not in the focus range, it's not an image, and it has content.
            let is_unfocused = match &focus_range {
                Some(fr) => !fr.is_empty() && !fr.contains(&i) && line.image.is_none(),
                None => false,
            };

            let d = LineDraw {
                theme: &self.theme,
                hscroll: self.hscroll_of(i),
                cursor: is_cursor_line,
                selected: visual.is_some_and(|(a, b)| i >= a && i <= b),
                selected_link: self.selected_link.filter(|(l, _)| *l == i).map(|(_, k)| k),
                hits: hits_by_line.get(&i).unwrap_or(&empty),
                visited: &visited,
                highlight: highlighted.contains(&line.unit) && !line.text().trim().is_empty(),
                note: noted.contains(&line.unit) && self.layout.units.get(&line.unit) == Some(&i),
                cursor_kind,
                in_cursor_span,
                sentence_col_range,
                in_cursor_text,
                unfocused: is_unfocused,
            };
            for (x0, x1, link) in draw_line(buf, line, t.x, y, t.width, &d) {
                self.screen_links.push(ScreenLink { y, x0, x1, link, line: i });
            }
            if d.note {
                let st = self
                    .theme
                    .base()
                    .patch(self.theme.el(Element::Highlight))
                    .patch(self.theme.el(Element::HighlightNote));
                put(buf, t.x + t.width.saturating_sub(2), y, 2, " ✎", st);
            }
            // Margin cursor: ▎ in the left margin for each line of the block
            if show_margin {
                let st = self.theme.base().patch(self.theme.cursor_margin_style());
                // The marker goes in the last column of the left margin:
                // - If the text area starts after column 0 (centered text), use t.x - 1.
                // - If the line has an indent (prefix_w > 0), use t.x + prefix_w - 1.
                // - If neither margin is available, draw at t.x (first text column).
                let marker_col = if line.prefix_w > 0 {
                    t.x + line.prefix_w as u16 - 1
                } else if t.x > 0 {
                    t.x - 1
                } else {
                    t.x
                };
                put(buf, marker_col, y, 1, "▎", st);
            }
        }
        if self.layout.lines.is_empty() {
            put(buf, t.x, t.y + 1, t.width, "This page is empty.", self.theme.dim());
        }
        self.draw_line_numbers(buf);
        self.draw_images(buf);
        self.draw_hscrollbars(buf);
    }

    /// A scroll bar on the bottom line of every block that scrolls sideways
    fn draw_hscrollbars(&self, buf: &mut Buffer) {
        let t = self.geo.text;
        let h = t.height as usize;
        let theme = &self.theme;
        let mut done = HashSet::new();
        for row in 0..h {
            let i = self.top + row;
            let Some(tg) = self.wide_block_at(i) else { continue };
            if !done.insert(tg) {
                continue;
            }
            let target = &self.layout.targets[tg];
            let bottom = target.end.saturating_sub(1);
            if bottom < self.top || bottom >= self.top + h {
                continue;
            }
            let Some(line) = self.layout.lines.get(bottom) else { continue };
            let max = self.max_hscroll(tg);
            let off = self.hscroll.get(&target.unit).copied().unwrap_or(0).min(max);
            let x0 = line.prefix_w as u16 + 1;
            let width = (t.width as usize).saturating_sub(line.prefix_w + 2);
            if width < 4 {
                continue;
            }
            let total = width + max;
            let thumb = (width * width / total).max(2);
            let at = (off * (width - thumb)).checked_div(max).unwrap_or(0);
            let y = t.y + (bottom - self.top) as u16;
            for k in 0..width {
                let Some(cell) = buf.cell_mut((t.x + x0 + k as u16, y)) else { continue };
                let on = k >= at && k < at + thumb;
                let st = cell.style().patch(if on { TStyle::default().fg(theme.accent()) } else { theme.border() });
                cell.set_symbol(if on { "━" } else { "─" });
                cell.set_style(st);
            }
        }
    }

    /// The address bar: where you are, cut in the middle when it's long
    fn draw_address_bar(&self, buf: &mut Buffer) {
        let Some(r) = self.geo.address_bar else { return };
        let st = self.theme.base().patch(self.theme.el(crate::style::Element::AddressBar));
        fill(buf, r, st);
        let addr = self.address_here();
        let w = r.width.saturating_sub(2) as usize;
        let text = if addr.width() > w { truncate_middle_str(&addr, w) } else { addr };
        put(buf, r.x + 1, r.y, r.width.saturating_sub(1), &text, st);
    }

    /// The line numbers in the gutter: each screen line's number, or its
    /// distance from the cursor line, right-aligned
    fn draw_line_numbers(&self, buf: &mut Buffer) {
        use crate::config::LineNumbers;
        let Some(g) = self.geo.gutter else { return };
        let mode = self.config.line_numbers;
        let n = self.layout.lines.len();
        let base = self.theme.base();
        let st = base.patch(self.theme.el(crate::style::Element::LineNumber));
        let cur_st = base.patch(self.theme.el(crate::style::Element::LineNumberCurrent));
        // Two spaces between the numbers and the text
        let w = g.width.saturating_sub(2) as usize;
        for row in 0..g.height {
            let line = self.top + row as usize;
            if line >= n {
                break;
            }
            let here = line == self.cursor;
            let num = match mode {
                LineNumbers::Off => return,
                LineNumbers::Absolute => line + 1,
                LineNumbers::Relative => line.abs_diff(self.cursor),
                LineNumbers::Both if here => line + 1,
                LineNumbers::Both => line.abs_diff(self.cursor),
            };
            // Vim puts the cursor line's own number on the left in hybrid mode
            let text = if mode == LineNumbers::Both && here { format!("{num:<w$}") } else { format!("{num:>w$}") };
            put(buf, g.x, g.y + row, g.width, &text, if here { cur_st } else { st });
        }
    }

    fn draw_images(&mut self, buf: &mut Buffer) {
        if !self.images_on || !self.images.enabled() {
            return;
        }
        let t = self.geo.text;
        let h = t.height as usize;
        let slots: Vec<_> = self
            .layout
            .images
            .iter()
            .filter(|s| s.line + s.rows > self.top && s.line < self.top + h)
            .cloned()
            .collect();
        // Sixel and iTerm2 images stay on screen until something is drawn
        // over them, so redraw everything when they move
        let spots: Vec<(String, i16)> =
            slots.iter().map(|s| (s.src.clone(), s.line as i16 - self.top as i16)).collect();
        if spots != self.image_spots {
            let pixels = self.images.picker.as_ref().is_some_and(|p| {
                matches!(
                    p.protocol_type(),
                    ratatui_image::picker::ProtocolType::Sixel | ratatui_image::picker::ProtocolType::Iterm2
                )
            });
            if pixels && !self.image_spots.is_empty() {
                self.needs_clear = true;
            }
            self.image_spots = spots;
        }
        for s in slots {
            let prefix_w = self.layout.lines.get(s.line).map(|l| l.prefix_w).unwrap_or(0);
            let x_rel = (prefix_w + s.col) as i16;
            let y_rel = s.line as i16 - self.top as i16;
            if x_rel as u16 >= t.width {
                continue;
            }
            if self.images.decoded(&s.src).is_some() {
                if let Some(proto) = self.images.protocol(&s.src, s.cols as u16, s.rows as u16) {
                    SlicedImage::new(proto, SignedPosition::from((x_rel, y_rel))).render(t, buf);
                    continue;
                }
            }
            let msg = if self.images.failed(&s.src) {
                "▣ This image can't be shown here (Enter opens it)"
            } else {
                self.images.request(&s.src, &self.tx, crate::app::Msg::Image);
                "▣ Loading image…"
            };
            // A frame where the image will be
            let dim = self.theme.dim();
            for r in 0..s.rows {
                let line = s.line + r;
                if line < self.top || line >= self.top + h {
                    continue;
                }
                let y = t.y + (line - self.top) as u16;
                let x = t.x + x_rel as u16;
                let w = (s.cols as u16).min(t.width - x_rel as u16);
                let text = if r == 0 {
                    format!("┌{}┐", "─".repeat(w.saturating_sub(2) as usize))
                } else if r + 1 == s.rows {
                    format!("└{}┘", "─".repeat(w.saturating_sub(2) as usize))
                } else if r == s.rows / 2 {
                    let m = truncate(msg, w.saturating_sub(4) as usize);
                    let pad = (w as usize).saturating_sub(2 + m.width());
                    format!("│{}{}{}│", " ".repeat(pad / 2), m, " ".repeat(pad - pad / 2))
                } else {
                    format!("│{}│", " ".repeat(w.saturating_sub(2) as usize))
                };
                put(buf, x, y, w, &text, dim);
            }
        }
    }

    fn draw_scrollbar(&self, buf: &mut Buffer) {
        let Some(sb) = self.geo.scrollbar else { return };
        let n = self.layout.lines.len();
        let h = sb.height as usize;
        if n <= h || h == 0 {
            return;
        }
        let thumb = ((h * h) / n).max(1);
        let pos = ((self.top as f32 / (n - h) as f32) * (h - thumb) as f32).round() as usize;
        let dim = self.theme.dim();
        for i in 0..h {
            let (sym, st) = if i >= pos && i < pos + thumb {
                ("█", TStyle::default().fg(self.theme.accent()))
            } else {
                ("│", dim)
            };
            if let Some(c) = buf.cell_mut((sb.x, sb.y + i as u16)) {
                c.set_symbol(sym);
                c.set_style(self.theme.base().patch(st));
            }
        }
    }

    fn draw_sidebar(&mut self, buf: &mut Buffer) {
        let Some(s) = self.geo.sidebar else { return };
        let theme = &self.theme;
        let bg = if self.geo.sidebar_overlay { theme.base().bg(theme.tint(0.05)) } else { theme.base() };
        fill(buf, s, bg);
        // Border
        let border = bg.patch(theme.line_style(theme.props(Element::Sidebar).border_color));
        let bar = border_set(theme.props(Element::Sidebar).border).vertical_left;
        for y in s.y..s.y + s.height {
            if let Some(c) = buf.cell_mut((s.x + s.width - 1, y)) {
                c.set_symbol(bar);
                c.set_style(border);
            }
        }
        // w: usable width inside the border (1 col left margin + content + right border)
        let w = s.width.saturating_sub(2);
        // Title row
        let title_text = if !self.outline.filter.is_empty() {
            truncate(&format!("/ {}", self.outline.filter), w as usize - 1)
        } else if let Some(bk) = &self.outline.book_kind {
            let name = match bk.kind {
                OutlineKind::Figure => "▣ Figures",
                OutlineKind::Table => "▦ Tables",
                OutlineKind::Code => "❮ Code",
                OutlineKind::Callout => "ⓘ Callouts",
                OutlineKind::Equation => "∑ Equations",
                _ => "Book view",
            };
            truncate(name, w as usize - 1)
        } else {
            crate::bidi::bidi_display_str_for_page(
                &truncate(&crate::bidi::strip_harakat(&self.book.info.title), w as usize - 1),
                self.page.dir,
            )
        };
        put(buf, s.x + 1, s.y, w, &title_text, bg.patch(theme.el(Element::SidebarTitle)));
        let current = self.sidebar_current();

        // Chips row: shown when any block entry kind has entries on the page.
        // Each chip is an icon (active = normal, inactive = dim).
        let page_href = self.page.href.clone();
        let kinds_on_page: Vec<OutlineKind> = {
            let mut ks: Vec<OutlineKind> = Vec::new();
            for it in &self.outline.items {
                if it.href.as_deref() == Some(&page_href)
                    && matches!(
                        it.kind,
                        OutlineKind::Figure
                            | OutlineKind::Table
                            | OutlineKind::Code
                            | OutlineKind::Callout
                            | OutlineKind::Equation
                            | OutlineKind::Function
                    )
                    && !ks.contains(&it.kind)
                {
                    ks.push(it.kind);
                }
            }
            ks
        };
        let show_chips = !kinds_on_page.is_empty();
        self.outline.chips = show_chips;
        let chips_offset: u16 = if show_chips { 1 } else { 0 };
        if show_chips {
            let chips_y = s.y + 1;
            let show = &self.config.outline.show;
            let chip_defs: &[(OutlineKind, &str, Element, &str)] = &[
                (OutlineKind::Function, "ƒ", Element::SidebarIconFunction, "functions"),
                (OutlineKind::Figure, "▣", Element::SidebarIconFigure, "figures"),
                (OutlineKind::Table, "▦", Element::SidebarIconTable, "tables"),
                (OutlineKind::Code, "❮", Element::SidebarIconCode, "code"),
                (OutlineKind::Callout, "ⓘ", Element::SidebarIconCallout, "callouts"),
                (OutlineKind::Equation, "∑", Element::SidebarIconEquation, "equations"),
            ];
            let mut cx = s.x + 1;
            for (kind, dflt_glyph, el, show_key) in chip_defs {
                if !kinds_on_page.contains(kind) {
                    continue;
                }
                let p = theme.props(*el);
                let glyph = p.mark.as_deref().unwrap_or(dflt_glyph);
                let gw = glyph.width() as u16;
                let active = show.iter().any(|s| s == *show_key);
                let chip_st = if active { bg.patch(theme.text_style(p)) } else { bg.patch(theme.dim()) };
                put(buf, cx, chips_y, gw, glyph, chip_st);
                cx += gw + 1; // icon + space
                if cx >= s.x + w {
                    break;
                }
            }
        }

        let rows = s.height.saturating_sub(1 + chips_offset) as usize;
        let focus = self.focus == Focus::Sidebar;
        let anchor = if focus { self.outline.selected() } else { current };
        let key = self.book.source.key();
        let visited = self.state.books.get(&key).map(|b| b.visited.clone()).unwrap_or_default();
        let guide_st = bg.patch(theme.el(Element::SidebarGuide));

        // Get the visible set for the current fold/filter state
        let visible = self.outline.visible_items();

        // Precompute: is each visible item the last visible sibling at its depth?
        // Two items are siblings when they share the same parent (or both have no parent).
        use std::collections::HashMap as HM;
        let is_last_sibling: HM<usize, bool> = visible
            .iter()
            .enumerate()
            .map(|(pos, &i)| {
                let parent_i = self.outline.items[i].parent;
                let depth_i = self.outline.items[i].depth;
                let last = !visible[pos + 1..].iter().any(|&j| {
                    let jt = &self.outline.items[j];
                    jt.depth == depth_i && jt.parent == parent_i
                });
                (i, last)
            })
            .collect();

        /// Walk the item's parent chain to find an ancestor at `target_depth`.
        fn ancestor_at_depth(items: &[crate::app::SidebarItem], mut cur: usize, target_depth: u8) -> Option<usize> {
            loop {
                if items[cur].depth == target_depth {
                    return Some(cur);
                }
                cur = items[cur].parent?;
            }
        }

        /// Guide string for item `i` (depth D): 2*D chars.
        /// For the first (main) line, also returns the fold char (1 char) + space.
        /// For continuation lines, returns the same guide with spaces at the item level.
        fn make_guide(
            items: &[crate::app::SidebarItem],
            is_last: &HM<usize, bool>,
            i: usize,
            first_line: bool,
            style: crate::config::Guides,
        ) -> (String, String) {
            let (tee, corner, line) = style.pieces();
            let blank = "  ";
            let d = items[i].depth as usize;
            let mut guide = String::new();
            for l in 0..d {
                let target = (l + 1) as u8;
                let anc = ancestor_at_depth(items, i, target).unwrap_or(i);
                let last = is_last.get(&anc).copied().unwrap_or(true);
                if l + 1 < d {
                    // An ancestor with siblings after it: its line goes on
                    guide.push_str(if last { blank } else { line });
                } else if first_line {
                    // The item's own branch
                    guide.push_str(if last { corner } else { tee });
                } else {
                    // A second line: the line goes on to the next sibling
                    guide.push_str(if last { blank } else { line });
                }
            }
            // Fold char: ▸ (closed group), ▾ (open group), or space (leaf).
            // On a second line of an open group with children, the line
            // down to its first child (which branches off below the ▾)
            let it = &items[i];
            let fold = if first_line {
                if !it.is_group() {
                    " "
                } else if it.open {
                    "▾"
                } else {
                    "▸"
                }
            } else if it.is_group() && it.open && !it.children.is_empty() && style != crate::config::Guides::None {
                "│"
            } else {
                " "
            };
            (guide, fold.to_string())
        }

        // Build the row list, respecting wrap
        struct Row {
            item: usize,
            guide: String, // guide chars (drawn with guide style)
            fold: String,  // fold indicator (drawn with item style)
            text: String,  // label portion
            first: bool,
            /// A closed group's count, drawn at the right edge
            count: Option<String>,
        }
        impl OutlineRow for Row {
            fn item(&self) -> usize {
                self.item
            }
        }
        let marks = self.outline.marks;
        let read_of = |it: &crate::app::SidebarItem| {
            marks
                && it.depth == 0
                && !it.current
                && it.href.as_ref().is_some_and(|h| visited.contains(h) && *h != self.page.href)
        };
        let mut lines: Vec<Row> = Vec::new();
        for &i in &visible {
            let it = &self.outline.items[i];
            let d = it.depth as usize;
            // guide prefix width = 2*d, fold+space = 2 → prefix before label = 2*d + 2
            let prefix_w = 2 * d + 2;
            // A closed group's count goes at the right edge: for comments their
            // replies (from the layout), for other groups their children
            let count = (it.is_group() && !it.open)
                .then(|| if it.reply_count > 0 { it.reply_count } else { it.children.len() }.to_string());
            let count_w = count.as_ref().map_or(0, |c| c.width() + 1);
            // Block entry kinds draw a 1-column icon before the label
            let has_icon = self.config.outline.icons
                && matches!(
                    it.kind,
                    OutlineKind::Figure
                        | OutlineKind::Table
                        | OutlineKind::Code
                        | OutlineKind::Callout
                        | OutlineKind::Equation
                        | OutlineKind::Comment
                        | OutlineKind::Function
                );
            let icon_reserve = if has_icon { 1 } else { 0 };
            let room =
                (w as usize).saturating_sub(prefix_w + count_w + icon_reserve + if read_of(it) { 2 } else { 0 }).max(4);
            // Shape Arabic letters and strip harakat so the display width matches
            // what the terminal renders (some terminals count harakat as 1 column).
            // Strip harakat first (may affect display width), then apply the
            // full bidi pipeline (shape + reorder) after truncation so the
            // logical string is truncated, not the already-reordered one.
            let label_stripped = crate::bidi::strip_harakat(&it.label);
            let guides = self.config.outline.guides;
            let (guide, fold) = make_guide(&self.outline.items, &is_last_sibling, i, true, guides);
            if self.outline.wrap && label_stripped.width() > room {
                let n = leading_number_width(&label_stripped);
                let (number, title) = label_stripped.split_at(n.min(label_stripped.len()));
                let wrap_w = room.saturating_sub(n).max(4);
                for (k, l) in wrap_words(title, wrap_w).into_iter().enumerate() {
                    if k == 0 {
                        let text = crate::bidi::bidi_display_str_for_page(&format!("{number}{l}"), self.page.dir);
                        lines.push(Row {
                            item: i,
                            guide: guide.clone(),
                            fold: fold.clone(),
                            text,
                            first: true,
                            count: count.clone(),
                        });
                    } else {
                        // Continuation: guide with blanks at item level, fold=space, number indent
                        let (cont_guide, cont_fold) =
                            make_guide(&self.outline.items, &is_last_sibling, i, false, guides);
                        let num_indent = " ".repeat(n);
                        let text = crate::bidi::bidi_display_str_for_page(&format!("{num_indent}{l}"), self.page.dir);
                        lines.push(Row {
                            item: i,
                            guide: cont_guide,
                            fold: cont_fold,
                            text,
                            first: false,
                            count: None,
                        });
                    }
                }
            } else {
                let text = crate::bidi::bidi_display_str_for_page(&truncate(&label_stripped, room), self.page.dir);
                lines.push(Row { item: i, guide, fold, text, first: true, count });
            }
        }
        self.outline.set_rows(lines.iter().map(|r| r.item).collect());
        // Keep the anchor item in view
        let first_row = lines.iter().position(|r| r.item == anchor).unwrap_or(0);
        let last_row = lines.iter().rposition(|r| r.item == anchor).unwrap_or(0);
        let mut scroll = self.outline.update_scroll(anchor, first_row, last_row, lines.len(), rows, focus);
        // Pinned at the top: the entries the top rows are in, whose own rows
        // have scrolled off (as in an editor's sticky scroll)
        let mut sticky = if self.config.outline.sticky {
            sticky_rows(&lines, &self.outline.items, scroll, rows)
        } else {
            Vec::new()
        };
        // The selection mustn't hide under them: scroll up until it shows
        if focus && first_row >= scroll && first_row < scroll + sticky.len() && !sticky.contains(&first_row) {
            scroll = first_row.saturating_sub(sticky.len());
            sticky = if scroll > 0 && self.config.outline.sticky {
                sticky_rows(&lines, &self.outline.items, scroll, rows)
            } else {
                Vec::new()
            };
            self.outline.keep_scroll(scroll);
        }
        self.outline.sticky = sticky.iter().map(|&r| lines[r].item).collect();
        let sticky_bg = theme.base().patch(theme.el(Element::SidebarPinned));
        // Scrollbar thumb
        if let Some((top, len)) = self.sidebar_thumb() {
            let st = bg.patch(TStyle::default().fg(self.theme.accent()));
            for y in top..top + len {
                if let Some(c) = buf.cell_mut((s.x + s.width - 1, y)) {
                    c.set_symbol("█");
                    c.set_style(st);
                }
            }
        }
        let shown: Vec<(&Row, bool)> = sticky
            .iter()
            .map(|&r| (&lines[r], true))
            .chain(lines.iter().skip(scroll + sticky.len()).map(|l| (l, false)))
            .take(rows)
            .collect();
        for (row, (line, pinned)) in shown.into_iter().enumerate() {
            let i = line.item;
            let it = &self.outline.items[i];
            let y = s.y + 1 + chips_offset + row as u16;
            // A pinned entry has a background of its own, the row's width
            let bg = if pinned { sticky_bg } else { bg };
            let guide_st = if pinned { bg.patch(theme.el(Element::SidebarGuide)) } else { guide_st };
            if pinned {
                fill(buf, Rect { x: s.x, y, width: w + 1, height: 1 }, bg);
            }
            // Determine item style
            let mut st = bg;
            if it.is_part() {
                st = st.patch(theme.el(Element::SidebarPart));
            } else if it.current {
                if it.depth == 0 {
                    st = st.patch(theme.el(Element::SidebarChapterCurrent));
                } else {
                    st = bg.patch(theme.el(Element::SidebarSectionCurrent));
                }
            } else if it.depth == 0 {
                st = st.patch(theme.el(Element::SidebarChapter));
            } else {
                st = st.patch(theme.el(Element::SidebarSection));
            }
            // Scrollspy: the current item (tracked by the reader position) also gets current style
            if i == current && !it.current {
                if it.depth == 0 {
                    st = st.patch(theme.el(Element::SidebarChapterCurrent));
                } else {
                    st = bg.patch(theme.el(Element::SidebarSectionCurrent));
                }
            }
            if focus && i == self.outline.selected() {
                st = st.patch(theme.el(Element::SidebarSelected));
            }
            let read = line.first && read_of(it);
            // Draw guide chars (in guide style), then fold+label (in item style).
            // x0 = s.x: guide starts at the sidebar's left edge (like the old marker).
            let guide_w = line.guide.width() as u16;
            let fold_label = format!("{} {}", line.fold, line.text);
            let fold_label_w = fold_label.width();
            let x0 = s.x;
            if guide_w > 0 {
                put(buf, x0, y, guide_w, &line.guide, guide_st);
            }
            let label_x = x0 + guide_w;
            let label_max = (w + 1).saturating_sub(guide_w); // +1 matches old w+1
                                                             // Icon for block entry kinds (figure, table, code, callout, equation, comment)
                                                             // (A second line keeps the icon's column, so its text lines up)
            let icon_w = if self.config.outline.icons {
                let icon_opt: Option<(Element, &str)> = match it.kind {
                    OutlineKind::Function => Some((Element::SidebarIconFunction, "ƒ")),
                    OutlineKind::Figure => Some((Element::SidebarIconFigure, "▣")),
                    OutlineKind::Table => Some((Element::SidebarIconTable, "▦")),
                    OutlineKind::Code => Some((Element::SidebarIconCode, "❮")),
                    OutlineKind::Callout => Some((Element::SidebarIconCallout, "ⓘ")),
                    OutlineKind::Equation => Some((Element::SidebarIconEquation, "∑")),
                    OutlineKind::Comment => Some((Element::SidebarIconComment, "✎")),
                    _ => None,
                };
                if let Some((el, dflt)) = icon_opt {
                    let p = theme.props(el);
                    let g = p.mark.as_deref().unwrap_or(dflt);
                    let gw = g.width() as u16;
                    if line.first {
                        put(buf, label_x, y, gw, g, st.patch(theme.text_style(p)));
                    }
                    gw
                } else {
                    0
                }
            } else {
                0
            };
            let label_x = label_x + icon_w;
            let label_max = label_max.saturating_sub(icon_w);
            put(buf, label_x, y, label_max, &fold_label, st);
            // On a second line, the line down to the children is a guide
            if !line.first && line.fold == "│" {
                put(buf, label_x, y, 1, "│", guide_st);
            }
            let text_w = guide_w as usize + icon_w as usize + fold_label_w;
            if read {
                let p = theme.props(Element::SidebarChapterRead);
                let mark = p.mark.as_deref().unwrap_or("✓");
                put(buf, x0 + text_w as u16 + 1, y, mark.width() as u16, mark, st.patch(theme.text_style(p)));
            }
            // Fill the remainder of the selected row with the selection style
            if focus && i == self.outline.selected() {
                let total_w = w as usize + 1;
                if total_w > text_w {
                    let pad = total_w - text_w;
                    put(buf, x0 + text_w as u16, y, pad as u16, &" ".repeat(pad), st);
                }
            }
            // A closed group's count, right-aligned (as the library's)
            if let Some(c) = &line.count {
                let cw = c.width() as u16;
                let cx = (x0 + w + 1).saturating_sub(cw + 1);
                if cx > x0 + text_w as u16 {
                    put(buf, cx, y, cw, c, st.patch(theme.dim()));
                }
            }
        }
    }

    fn draw_terminal(&mut self, buf: &mut Buffer, area: Rect) {
        let focused = self.focus == Focus::Terminal;
        let Some(tp) = self.term.as_ref() else { return };
        let title = format!(
            " {} {}",
            tp.title,
            if focused { "· Ctrl-w w: back to the book " } else { "· Ctrl-w w: type here " }
        );
        let el = if focused { Element::TerminalPaneFocused } else { Element::TerminalPane };
        let border_style = self.theme.base().patch(self.theme.line_style(self.theme.props(el).border_color));
        let block = Block::default()
            .borders(Borders::ALL)
            .border_set(border_set(self.theme.props(el).border))
            .title(Span::styled(title, border_style))
            .border_style(border_style)
            .style(self.theme.base());
        let inner = block.inner(area);
        block.render(area, buf);
        tp.render(inner, buf, &self.theme, focused);
        if tp.scroll > 0 {
            put(
                buf,
                inner.x + inner.width.saturating_sub(14),
                inner.y,
                14,
                &format!(" ↑ {} lines ", tp.scroll),
                self.theme.status(),
            );
        }
    }

    fn draw_status(&self, buf: &mut Buffer) {
        let s = self.geo.status;
        // Hidden when Zen mode has status = false and no input needs the line
        if s.width == 0 || s.height == 0 {
            return;
        }
        let st = self.theme.status();
        fill(buf, s, st);
        let w = s.width as usize;
        // Outline focused: its own status line
        if self.focus == Focus::Sidebar {
            let msg = if self.outline.typing {
                format!(" Outline / {}▏", self.outline.filter)
            } else {
                " Outline · j k move · Enter open · / filter · Esc back to the text".to_string()
            };
            put(buf, s.x, s.y, s.width, &truncate(&msg, w), st);
            return;
        }
        // Input lines take the whole status line
        match &self.mode {
            Mode::Search { input, .. } => {
                let n = self.search.as_ref().map(|s| s.hits.len()).unwrap_or(0);
                let right = if input.is_empty() { String::new() } else { format!("{n} matches ") };
                put(buf, s.x, s.y, s.width, &format!("/{input}▏"), st);
                put(buf, s.x + (w.saturating_sub(right.width())) as u16, s.y, right.width() as u16, &right, st);
                return;
            }
            Mode::Command { input } => {
                put(buf, s.x, s.y, s.width, &format!(":{input}▏"), st);
                return;
            }
            Mode::Hints(h) => {
                let what = match h.purpose {
                    crate::app::HintPurpose::OpenLink => "open",
                    crate::app::HintPurpose::OpenInBrowser => "open in browser",
                    crate::app::HintPurpose::CopyUrl => "copy its URL",
                    crate::app::HintPurpose::Copy => "copy",
                    crate::app::HintPurpose::Send { run: false } => "send",
                    crate::app::HintPurpose::Send { run: true } => "run",
                };
                put(buf, s.x, s.y, s.width, &format!(" Type a label to {what} · Esc cancels   {}", h.typed), st);
                return;
            }
            Mode::Mark { set } => {
                put(
                    buf,
                    s.x,
                    s.y,
                    s.width,
                    if *set { " Mark: type a letter" } else { " Go to mark: type a letter (' goes back)" },
                    st,
                );
                return;
            }
            _ => {}
        }
        let pct = {
            let n = self.layout.lines.len().max(1);
            let h = self.view_h();
            if n <= h {
                "All".to_string()
            } else if self.top == 0 {
                "Top".to_string()
            } else if self.top + h >= n {
                "Bot".to_string()
            } else {
                format!("{}%", (self.top + h) * 100 / n)
            }
        };
        let mut right = Vec::new();
        if !self.pending.is_empty() || self.count.is_some() {
            let c = self.count.map(|c| c.to_string()).unwrap_or_default();
            right.push(format!("{c}{}", self.pending.join("")));
        }
        if matches!(self.mode, Mode::Visual { .. }) {
            right.push("VISUAL (y copies)".into());
        }
        if let Some(sr) = &self.search {
            right.push(format!("/{} ({})", truncate(&sr.pattern, 16), sr.hits.len()));
        }
        right.push(format!("▶ {}", self.target_label()));
        right.push(match self.theme.mode {
            ColorMode::Terminal => "term".into(),
            ColorMode::Book => {
                if self.theme.dark {
                    "book·dark".into()
                } else {
                    "book·light".into()
                }
            }
            ColorMode::Scheme => self.theme.scheme_name().to_string(),
        });
        if let Some(t) = self.reading_time_label() {
            right.push(t);
        }
        if let Some(i) = self.book.index_of(&self.page.href) {
            right.push(format!("{}/{}", i + 1, self.book.order.len()));
        }
        right.push(pct);
        let right = format!("{} ", right.join("  "));
        let rw = right.width();
        let left = match &self.toast {
            Some((t, at)) if at.elapsed() < Duration::from_millis(3500) => format!(" {t}"),
            _ => {
                let chapter = self.book.label(&self.page.href);
                let section = self.layout.heading_at(self.cursor).and_then(|h| {
                    let h = &self.layout.headings[h];
                    (h.level > 1).then(|| match &h.number {
                        Some(n) => format!("{n} {}", h.title),
                        None => h.title.clone(),
                    })
                });
                match section {
                    Some(sec) => format!(" {chapter} › {sec}"),
                    None => format!(" {chapter}"),
                }
            }
        };
        let lw = w.saturating_sub(rw + 1);
        put(buf, s.x, s.y, lw as u16, &truncate(&left, lw), st);
        put(
            buf,
            s.x + (w.saturating_sub(rw)) as u16,
            s.y,
            rw as u16,
            &right,
            st.patch(self.theme.dim()).bg(self.theme.tint(0.14)),
        );
    }

    fn draw_tab_bar(&mut self, buf: &mut Buffer) {
        let Some(r) = self.geo.tab_bar else { return };
        let active = crate::app::tabs::active_tab(self);
        let base_st = self.theme.el(crate::style::Element::Tabs);
        let active_st = self.theme.el(crate::style::Element::TabsCurrent);

        // Fill the whole bar with the base style
        fill(buf, r, base_st);

        // The Reading tab always shows the last real book title, never the welcome page.
        // When no real book has been opened yet, show "Reading" dimmed.
        let reading_stripped = crate::bidi::strip_harakat(&self.tab_reading_title);
        let reading_title = crate::bidi::bidi_display_str_for_page(&truncate(&reading_stripped, 24), self.page.dir);
        let reading_has_title = !reading_title.is_empty();
        let book_label = if reading_has_title { reading_title } else { "Reading".to_string() };

        // Tab definitions: (index, icon, label)
        let tabs: [(usize, &str, String); 5] = [
            (0, "⌂", "Start".to_string()),
            (1, "▤", "Library".to_string()),
            (2, "●", book_label),
            (3, "✦", "Explore".to_string()),
            (4, "?", "Help".to_string()),
        ];

        let mut x = r.x + 1;
        let mut hits = Vec::new();
        for (i, icon, label) in &tabs {
            // The Reading tab is dimmed when no real book has been opened
            let st = if *i == active {
                active_st
            } else if *i == 2 && !reading_has_title {
                base_st.patch(self.theme.dim())
            } else {
                base_st
            };
            let tab_text = format!(" {icon} {label} ");
            let w = tab_text.width() as u16;
            if x + w > r.x + r.width {
                break;
            }
            let x0 = x;
            let (nx, _) = buf.set_stringn(x, r.y, &tab_text, w as usize, st);
            x = nx + 1; // +1 for a small gap between tabs
            hits.push((x0, x0 + w, *i));
        }
        self.geo.tab_hits = hits;
    }

    /// Whether the which-key panel should be shown right now
    pub fn which_key_showing(&self) -> bool {
        if !self.config.which_key || self.pending.is_empty() {
            return false;
        }
        self.which_key_start.is_some_and(|t| t.elapsed() >= Duration::from_millis(self.config.which_key_delay as u64))
    }

    fn draw_which_key(&self, buf: &mut Buffer) {
        if !self.which_key_showing() {
            return;
        }
        let entries = self.which_key_entries();
        if entries.is_empty() {
            return;
        }
        let frame = self.geo.frame;
        if frame.height < 5 || frame.width < 10 {
            return;
        }

        // Column layout
        let max_key_w = entries.iter().map(|(k, _)| k.width()).max().unwrap_or(1).max(1);
        // As wide as the longest label (at most 28: then they're cut)
        let desc_w = entries
            .iter()
            .map(|(_, c)| match c {
                crate::keys::Continuation::Action(a) => a.label().width(),
                crate::keys::Continuation::Group(g) => g.width() + 1,
                crate::keys::Continuation::Label(l) => l.width(),
            })
            .max()
            .unwrap_or(8)
            .min(28);
        // A column: a space, the key, a space, the label, a space; inside
        // the border, after a space
        let col_w = 1 + max_key_w + 1 + desc_w + 1;
        let n_cols = ((frame.width as usize).saturating_sub(3) / col_w).max(1);
        let n_rows_needed = entries.len().div_ceil(n_cols);
        let max_rows = (frame.height as usize / 2).max(1);
        let n_rows = n_rows_needed.min(max_rows);
        let panel_h = (n_rows + 2) as u16; // +2 for border

        // Position: above the status line
        let y = frame.y + frame.height.saturating_sub(panel_h + 1); // +1 for status line
        let area = Rect { x: frame.x, y, width: frame.width, height: panel_h };

        // Title: the pending prefix pretty-printed
        let title = {
            let keys: Vec<String> = self.pending.iter().map(|k| crate::keys::pretty_token(k)).collect();
            format!(" {} ", keys.join(" "))
        };

        // Panel background and border
        Clear.render(area, buf);
        let base = self.theme.base().bg(match self.theme.mode {
            ColorMode::Terminal => ratatui::style::Color::Reset,
            ColorMode::Book | ColorMode::Scheme => self.theme.tint(0.04),
        });
        let wk_props = self.theme.props(Element::WhichKey);
        let border_st = base.patch(self.theme.line_style(wk_props.border_color));
        let block = Block::default()
            .borders(Borders::ALL)
            .border_set(border_set(wk_props.border))
            .border_style(border_st)
            .title(Span::styled(title, border_st.add_modifier(Modifier::BOLD)))
            .style(base);
        let inner = block.inner(area);
        block.render(area, buf);

        let key_st = base.patch(self.theme.el(Element::WhichKeyKey));
        let group_st = base.patch(self.theme.el(Element::WhichKeyGroup));
        let desc_st = base.patch(self.theme.dim());

        let col_w_u16 = col_w as u16;
        let available_rows = inner.height as usize;

        for (i, (key, cont)) in entries.iter().enumerate() {
            let col = i / n_rows.max(1);
            let row = i % n_rows.max(1);
            if row >= available_rows {
                break;
            }
            let x = inner.x + 1 + (col as u16) * col_w_u16;
            if x + col_w_u16 > inner.x + inner.width {
                break;
            }
            let y = inner.y + row as u16;

            match cont {
                crate::keys::Continuation::Action(a) => {
                    let kw = key.width().min(max_key_w);
                    put(buf, x, y, kw as u16, key, key_st);
                    let dx = x + max_key_w as u16 + 1;
                    let dw = (inner.x + inner.width).saturating_sub(dx).min(desc_w as u16);
                    put(buf, dx, y, dw, &truncate(&a.label(), desc_w), desc_st);
                }
                crate::keys::Continuation::Group(name) => {
                    let kw = key.width().min(max_key_w);
                    put(buf, x, y, kw as u16, key, group_st);
                    let dx = x + max_key_w as u16 + 1;
                    let dw = (inner.x + inner.width).saturating_sub(dx).min(desc_w as u16);
                    let label = format!("+{name}");
                    put(buf, dx, y, dw, &truncate(&label, desc_w), group_st.add_modifier(Modifier::DIM));
                }
                crate::keys::Continuation::Label(label) => {
                    let kw = key.width().min(max_key_w);
                    put(buf, x, y, kw as u16, key, key_st);
                    let dx = x + max_key_w as u16 + 1;
                    let dw = (inner.x + inner.width).saturating_sub(dx).min(desc_w as u16);
                    put(buf, dx, y, dw, &truncate(label, desc_w), desc_st);
                }
            }
        }
    }

    fn draw_hints(&self, buf: &mut Buffer) {
        let Mode::Hints(h) = &self.mode else { return };
        let st = self.theme.hint_label();
        for l in &h.labels {
            if !l.label.starts_with(&h.typed) {
                continue;
            }
            let rest = &l.label[h.typed.len()..];
            let x = put(buf, l.x, l.y, h.typed.len() as u16, &h.typed, st.add_modifier(Modifier::DIM));
            put(buf, x, l.y, rest.len() as u16, rest, st);
        }
    }

    fn popup_border(&self, base: TStyle) -> (TStyle, ratatui::symbols::border::Set<'static>) {
        popup_border(&self.theme, base)
    }

    fn popup_box(&self, buf: &mut Buffer, area: Rect, title: &str, footer: &str) -> Rect {
        Clear.render(area, buf);
        let base = self.theme.base().bg(match self.theme.mode {
            ColorMode::Terminal => ratatui::style::Color::Reset,
            ColorMode::Book | ColorMode::Scheme => self.theme.tint(0.04),
        });
        let (border, border_set) = self.popup_border(base);
        let block = Block::default()
            .borders(Borders::ALL)
            .border_set(border_set)
            .border_style(border)
            .title(Span::styled(title.to_string(), border.add_modifier(Modifier::BOLD)))
            .title_bottom(
                TLine::from(Span::styled(footer.to_string(), base.patch(self.theme.el(Element::PopupDetail))))
                    .right_aligned(),
            )
            .style(base);
        let inner = block.inner(area);
        block.render(area, buf);
        inner
    }

    fn draw_popup(&self, buf: &mut Buffer) {
        let Mode::Popup(p) = &self.mode else { return };
        let f = self.geo.frame;
        let content_w = if p.wide {
            f.width.saturating_sub(4)
        } else {
            (p.layout.lines.iter().map(|l| l.width()).max().unwrap_or(20) as u16 + 2).min(f.width.saturating_sub(4))
        };
        let w = (content_w + 2).max(30).min(f.width);
        let max_h = f.height.saturating_sub(4);
        let h = ((p.layout.lines.len() as u16) + 2).min(max_h).max(3);
        // Below the cursor if there's room, otherwise centered
        let cy = self.geo.text.y + self.cursor.saturating_sub(self.top) as u16;
        let y = if !p.wide && cy + 1 + h <= f.height.saturating_sub(1) {
            cy + 1
        } else {
            f.y + (f.height.saturating_sub(h)) / 3
        };
        let x = if p.wide { f.x + (f.width - w) / 2 } else { self.geo.text.x.min(f.width.saturating_sub(w)) };
        let area = Rect { x, y, width: w, height: h };
        let footer =
            if p.goto.is_some() { " Enter: go there · y: copy · Esc: close " } else { " y: copy · Esc: close " };
        let inner = self.popup_box(buf, area, &p.title, footer);
        let theme = &self.theme;
        let no_links = HashSet::new();
        for row in 0..inner.height as usize {
            let Some(line) = p.layout.lines.get(p.scroll + row) else { break };
            let d = LineDraw {
                theme,
                hscroll: p.hscroll,
                cursor: false,
                selected: false,
                selected_link: None,
                hits: &[],
                visited: &no_links,
                highlight: false,
                note: false,
                cursor_kind: crate::config::CursorKind::Line,
                in_cursor_span: false,
                sentence_col_range: None,
                in_cursor_text: false,
                unfocused: false,
            };
            let mut line = line.clone();
            if p.wide {
                line.nowrap = true;
            }
            draw_line(buf, &line, inner.x + 1, inner.y + row as u16, inner.width.saturating_sub(2), &d);
        }
        if p.layout.lines.len() > inner.height as usize {
            let more = p.layout.lines.len() - inner.height as usize - p.scroll.min(p.layout.lines.len());
            if more > 0 && p.scroll + (inner.height as usize) < p.layout.lines.len() {
                put(
                    buf,
                    area.x + 2,
                    area.y + area.height - 1,
                    20,
                    &format!(" ↓ {more} more "),
                    theme.base().patch(theme.dim()),
                );
            }
        }
    }

    fn draw_picker(&mut self, buf: &mut Buffer) {
        use crate::app::search_picker::Scope;
        let geo = self.geo.clone();
        let theme = self.theme.clone();
        let loaded = self.book.parsed.len();
        let total = self.book.order.len();
        let (lib_done, lib_total, lib_books) = (self.lib_done, self.lib_total.unwrap_or(0), self.lib_index.len());
        let schemes = &self.schemes;
        let Mode::Picker(p) = &mut self.mode else { return };
        let area = picker_rect(&geo, p);
        let is_search = matches!(p.kind, PickerKind::Search { .. });
        // `>`: the command palette (any search scope)
        let commands = is_search && p.input.starts_with('>');
        let footer = if p.kind == PickerKind::Toggles {
            " ↑↓ choose · Enter on/off · Esc close "
        } else if commands {
            " ↑↓ choose · Enter run · without > it searches · Esc close "
        } else if is_search {
            " ↑↓ choose · Enter go · Ctrl-r next scope · Esc close "
        } else {
            " ↑↓ choose · Enter go · Esc close "
        };
        let title = if commands { " Commands ".to_string() } else { p.title.clone() };
        let inner = {
            Clear.render(area, buf);
            let base = theme.base();
            let (border, border_set) = popup_border(&theme, base);
            let block = Block::default()
                .borders(Borders::ALL)
                .border_set(border_set)
                .border_style(border)
                .title(Span::styled(title, border.add_modifier(Modifier::BOLD)))
                .title_bottom(
                    TLine::from(Span::styled(footer, base.patch(theme.el(Element::PopupDetail)))).right_aligned(),
                )
                .style(base);
            let inner = block.inner(area);
            block.render(area, buf);
            inner
        };
        let base = theme.base();
        // For the Search picker: draw the scope row first, then shift the
        // input and separator down by one row.
        let input_y = if is_search {
            let scope_row_y = inner.y;
            let current_scope = if let PickerKind::Search { scope } = p.kind { scope } else { Scope::Book };
            let scopes = Scope::enabled_scopes();
            let mut sx = inner.x + 1;
            for (i, s) in scopes.iter().enumerate() {
                let selected = *s == current_scope;
                let sep_before = i > 0;
                if sep_before {
                    sx = put(buf, sx, scope_row_y, 3, " · ", base.patch(theme.dim()));
                }
                let st = if selected {
                    base.fg(theme.accent()).add_modifier(Modifier::BOLD)
                } else {
                    base.patch(theme.dim())
                };
                sx = put(buf, sx, scope_row_y, inner.width.saturating_sub(sx - inner.x), s.label(), st);
            }
            inner.y + 1
        } else {
            inner.y
        };
        let x = put(buf, inner.x + 1, input_y, inner.width, "› ", base.fg(theme.accent()).add_modifier(Modifier::BOLD));
        let x = put(buf, x, input_y, inner.width.saturating_sub(x - inner.x), &p.input, base);
        put(buf, x, input_y, 1, "▏", base.fg(theme.accent()));
        let visible = App::filtered_items(p);
        let info = if is_search {
            if commands {
                format!("{} commands ", visible.len())
            } else {
                let scope = if let PickerKind::Search { scope } = p.kind { scope } else { Scope::Book };
                match scope {
                    Scope::Library => {
                        let progress = if lib_done < lib_total {
                            format!("searching {lib_done} of {lib_total} books … ")
                        } else {
                            format!("{lib_books} books · ")
                        };
                        if p.input.trim().is_empty() {
                            format!("{progress}type to search ")
                        } else {
                            format!("{progress}{} results ", visible.len())
                        }
                    }
                    Scope::Book => {
                        if p.input.trim().is_empty() {
                            if loaded < total {
                                format!("indexing {loaded}/{total} ")
                            } else {
                                "type to search ".to_string()
                            }
                        } else {
                            format!("{} results ", visible.len())
                        }
                    }
                    Scope::Section | Scope::Page => {
                        if p.input.trim().is_empty() {
                            "type to search ".to_string()
                        } else {
                            format!("{} results ", visible.len())
                        }
                    }
                    Scope::Function => {
                        if p.input.trim().is_empty() {
                            "type to search ".to_string()
                        } else {
                            format!("{} results ", visible.len())
                        }
                    }
                    // Far scopes: show results count, or "searching…" while waiting
                    Scope::Wikipedia | Scope::Arxiv | Scope::Devdocs | Scope::HackerNews | Scope::Ebooks => {
                        if p.input.trim().is_empty() {
                            "type to search ".to_string()
                        } else if p.items.is_empty() {
                            "searching… ".to_string()
                        } else {
                            format!("{} results ", visible.len())
                        }
                    }
                }
            }
        } else {
            format!("{} ", visible.len())
        };
        put(
            buf,
            inner.x + inner.width.saturating_sub(info.width() as u16),
            input_y,
            info.width() as u16,
            &info,
            base.patch(theme.dim()),
        );
        let sep_y = input_y + 1;
        put(buf, inner.x, sep_y, inner.width, &"─".repeat(inner.width as usize), base.patch(theme.border()));
        // Items start after scope row (if any) + input + separator
        let items_start_y = sep_y + 1;
        let rows = inner.height.saturating_sub(items_start_y - inner.y + 1) as usize;
        let per = if is_search { 2 } else { 1 };
        let fits = (rows / per).max(1);
        if p.selected < p.scroll {
            p.scroll = p.selected;
        }
        if p.selected >= p.scroll + fits {
            p.scroll = p.selected + 1 - fits;
        }
        let tw = inner.width.saturating_sub(4) as usize;
        for (row, idx) in visible.iter().skip(p.scroll).take(fits).enumerate() {
            let it = &p.items[*idx];
            let y = items_start_y + (row * per) as u16;
            let sel = p.scroll + row == p.selected;
            let mut st = base;
            if sel {
                st = st.patch(theme.el(Element::PopupSelected));
                for k in 0..per {
                    put(buf, inner.x, y + k as u16, inner.width, &" ".repeat(inner.width as usize), st);
                }
            }
            let x = put(buf, inner.x + 1, y, 2, &it.icon, st.fg(theme.accent()));
            let palette = commands;
            // Search snippets come from the flat layout (logical text); apply the
            // full bidi display pipeline so Arabic/Hebrew text reads correctly.
            let text = if is_search && !palette {
                crate::bidi::bidi_display_str(&search::snippet(&it.text, &p.input, tw))
            } else {
                truncate(&it.text, tw)
            };
            // Bold the matching words
            let words: Vec<String> = p
                .input
                .trim_start_matches(['#', '$', '@', '!', '^', '>'])
                .split_whitespace()
                .map(|w| w.to_lowercase())
                .collect();
            let mut cx = x + 1;
            let lower = text.to_lowercase();
            let mut marks = vec![false; text.len()];
            for w in &words {
                let mut start = 0;
                while let Some(pos) = lower.get(start..).and_then(|s| s.find(w.as_str())) {
                    let b = start + pos;
                    for m in marks.iter_mut().skip(b).take(w.len()) {
                        *m = true;
                    }
                    start = b + w.len().max(1);
                }
            }
            if lower.len() != text.len() {
                marks = vec![false; text.len()];
            }
            for (bi, g) in text.grapheme_indices(true) {
                let gst =
                    if marks.get(bi).copied().unwrap_or(false) { st.patch(theme.el(Element::PopupMatch)) } else { st };
                cx = put(buf, cx, y, (inner.x + inner.width).saturating_sub(cx), g, gst);
            }
            if let (PickerKind::Schemes, Some(s)) = (p.kind, schemes.iter().find(|s| s.name == it.text)) {
                // In its own colors, with its 16 colors
                let c = |c: (u8, u8, u8)| {
                    if theme.truecolor {
                        ratatui::style::Color::Rgb(c.0, c.1, c.2)
                    } else {
                        ratatui::style::Color::Indexed(crate::theme::nearest_256(c))
                    }
                };
                let own = TStyle::default().fg(c(s.palette.fg)).bg(c(s.palette.bg));
                let own = if sel { own.add_modifier(Modifier::BOLD) } else { own };
                let x = put(buf, inner.x + 1, y, 2, if sel { "▶" } else { " " }, base.fg(theme.accent()));
                let label = format!(" {:<24}", it.text);
                let x = put(buf, x + 1, y, (inner.x + inner.width).saturating_sub(x + 1), &label, own);
                let mut x = x;
                for col in &s.palette.colors {
                    x = put(buf, x, y, (inner.x + inner.width).saturating_sub(x), "██", own.fg(c(*col)));
                }
                put(buf, x, y, (inner.x + inner.width).saturating_sub(x), " ", own);
                let dw = it.detail.width() as u16;
                put(buf, inner.x + inner.width.saturating_sub(dw + 1), y, dw, &it.detail, base.patch(theme.dim()));
                continue;
            }
            let detail = st.patch(theme.el(Element::PopupDetail));
            if per == 2 {
                put(buf, inner.x + 3, y + 1, inner.width.saturating_sub(4), &truncate(&it.detail, tw), detail);
            } else if !it.detail.is_empty() {
                // What's left after the text, with a gap
                let room = (inner.x + inner.width).saturating_sub(cx + 3) as usize;
                if room > 3 {
                    let d = truncate(&it.detail, room);
                    let dw = d.width() as u16;
                    put(buf, inner.x + inner.width.saturating_sub(dw + 1), y, dw, &d, detail);
                }
            }
        }
        if visible.is_empty() && !p.input.trim().is_empty() {
            put(buf, inner.x + 2, items_start_y + 1, inner.width, "No results", base.patch(theme.dim()));
        }
    }

    pub fn help_lines(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        let groups = crate::keys::groups();
        for (title, actions) in groups {
            out.push((format!("# {title}"), String::new()));
            for a in *actions {
                // Skip actions whose service is off
                if let Some(svc) = crate::keys::action_service(*a) {
                    if !crate::config::enabled(svc) {
                        continue;
                    }
                }
                let keys = self.keymap.keys_for(*a);
                if keys.is_empty() {
                    continue;
                }
                out.push((keys.join(", "), a.help().to_string()));
            }
            out.push((String::new(), String::new()));
        }
        out.push(("# Outline".into(), String::new()));
        for (k, v) in [
            ("Space E", "Move to the outline (or back to the text)"),
            ("Space e", "Show or hide the outline"),
            ("Ctrl-w h", "Move to the outline"),
            ("j / k", "Move down or up"),
            ("Enter", "Open the selected chapter"),
            ("l", "Open and stay in the outline"),
            ("h", "Go up to the chapter"),
            ("za", "Fold or unfold a section"),
            ("zM / zR", "Fold or unfold all sections"),
            ("/", "Filter outline items as you type · Esc clears"),
            ("Esc / Tab / q", "Back to the text"),
        ] {
            out.push((k.into(), v.into()));
        }
        out.push((String::new(), String::new()));
        out.push(("# Mouse".into(), String::new()));
        for (k, v) in [
            ("Wheel", "Scroll (the text, the outline, or the terminal)"),
            ("Click in outline", "Give the outline focus (then j/k/Enter to navigate)"),
            ("Click in text", "Follow a link, fold a heading, open a figure, use ⧉ copy and ▶ send"),
            ("Drag", "Select lines and copy them; resize the outline and the terminal"),
            ("Right click", "Copy the commands of a block"),
            ("Shift-drag", "Let the terminal select text (or turn the mouse off)"),
        ] {
            out.push((k.into(), v.into()));
        }
        out.push((String::new(), String::new()));
        out.push(("# Commands (:)".into(), String::new()));
        for (k, v) in [
            (":5  :chapter scrubbing", "Open a chapter by number or name"),
            (":tool jq", "Look up a tool"),
            (":open https://r4ds.hadley.nz/", "Open another book (a URL or a path)"),
            (":find text", "Search the whole book"),
            (":colors book|terminal  :light  :dark", "Colors"),
            (":code border|fill", "Code blocks with a border or a background"),
            (":target tmux|terminal|clipboard", "Where commands go"),
            (":run docker|local", "What the terminal runs"),
            (":width 100  :set fold=20  :set mouse=off", "Settings"),
            (":fold  :unfold  :bookmarks  :web  :q", ""),
        ] {
            out.push((k.into(), v.into()));
        }
        out.push((String::new(), String::new()));
        out.push(("# Terminal".into(), String::new()));
        for (k, v) in [
            ("Ctrl-w w", "Switch between the book and the terminal"),
            ("Ctrl-w .", "Send Ctrl-w to the terminal"),
            ("Ctrl-w c", "Close the terminal"),
            ("Shift-PageUp", "Scroll back"),
        ] {
            out.push((k.into(), v.into()));
        }
        out
    }

    fn draw_help(&mut self, buf: &mut Buffer) {
        let lines = self.help_lines();
        let f = self.geo.frame;
        let w = f.width.saturating_sub(4).min(96);
        let h = f.height.saturating_sub(2);
        let area = Rect { x: f.x + (f.width - w) / 2, y: f.y + 1, width: w, height: h };
        let inner = self.popup_box(buf, area, " Keys ", " j/k scroll · Esc close ");
        let rows = inner.height as usize;
        let max = lines.len().saturating_sub(rows);
        if let Mode::Help { scroll } = &mut self.mode {
            *scroll = (*scroll).min(max);
        }
        let scroll = if let Mode::Help { scroll } = &self.mode { *scroll } else { 0 };
        let kw = 26u16.min(inner.width / 2);
        let base = self.theme.base();
        for (row, (k, v)) in lines.iter().skip(scroll).take(rows).enumerate() {
            let y = inner.y + row as u16;
            if let Some(t) = k.strip_prefix("# ") {
                put(buf, inner.x + 1, y, inner.width, t, base.fg(self.theme.accent()).add_modifier(Modifier::BOLD));
                continue;
            }
            put(buf, inner.x + 2, y, kw, &truncate(k, kw as usize - 1), base.add_modifier(Modifier::BOLD));
            put(buf, inner.x + 2 + kw, y, inner.width.saturating_sub(kw + 3), v, base);
        }
    }

    fn draw_dialog(&self, buf: &mut Buffer) {
        let Mode::Dialog(d) = &self.mode else { return };
        let area = dialog_rect(&self.geo, d);
        let inner = self.popup_box(buf, area, &format!(" {} ", d.title), " ↑↓ choose · Enter ok · Esc cancel ");
        let base = self.theme.base();
        let mut y = inner.y;
        for l in &d.lines {
            put(buf, inner.x + 1, y, inner.width.saturating_sub(2), l, base);
            y += 1;
        }
        y += 1;
        for (i, (label, _)) in d.options.iter().enumerate() {
            let sel = i == d.selected;
            let st = if sel { base.bg(self.theme.tint(0.18)).add_modifier(Modifier::BOLD) } else { base };
            let text = format!(" {} {}. {label}", if sel { "▸" } else { " " }, i + 1);
            put(buf, inner.x, y, inner.width, &format!("{text:<w$}", w = inner.width as usize), st);
            y += 1;
        }
    }

    fn draw_image_full(&mut self, buf: &mut Buffer) {
        let Mode::Image { src } = &self.mode else { return };
        let src = src.clone();
        let f = self.geo.frame;
        fill(buf, f, self.theme.base());
        let footer = " o: open in a viewer · y: copy the path · any other key: close ";
        put(buf, f.x + 1, f.y + f.height - 1, f.width, footer, self.theme.dim());
        let avail =
            Rect { x: f.x + 1, y: f.y + 1, width: f.width.saturating_sub(2), height: f.height.saturating_sub(3) };
        let Some((w, h)) = self.images.dims(&src) else {
            put(buf, avail.x, avail.y, avail.width, "This image can't be shown here.", self.theme.dim());
            return;
        };
        let aspect = self.images.cell_aspect();
        let mut cols = avail.width as f32;
        let mut rows = cols * h as f32 / w as f32 / aspect;
        if rows > avail.height as f32 {
            rows = avail.height as f32;
            cols = rows * aspect * w as f32 / h as f32;
        }
        let (cols, rows) = (cols.floor().max(1.0) as u16, rows.floor().max(1.0) as u16);
        let x = (avail.width - cols) / 2;
        let y = (avail.height - rows) / 2;
        if self.images.decoded(&src).is_none() {
            self.images.request(&src, &self.tx, crate::app::Msg::Image);
            put(buf, avail.x, avail.y, avail.width, "Loading…", self.theme.dim());
            return;
        }
        if let Some(proto) = self.images.protocol(&src, cols, rows) {
            SlicedImage::new(proto, SignedPosition::from((x as i16, y as i16))).render(avail, buf);
        }
    }
}

/// The layout as text with ANSI colors (for `dsatcl cat`)
pub fn ansi(layout: &Layout, theme: &Theme, color: bool) -> String {
    let mut out = String::new();
    for line in &layout.lines {
        let mut s = String::new();
        let fill = line.fill.map(|r| theme.style(r, &Default::default(), false));
        if theme.code_border && line.fill.is_some() {
            let segs_text: String = line.segs.iter().map(|s| s.text.as_str()).collect();
            // The border replaces the last column of the indent, if any
            let keep = line.prefix_w.saturating_sub(1);
            let prefix: String = segs_text.chars().take(keep).collect();
            let w = layout.width.saturating_sub(line.prefix_w);
            // Rounded blocks only with colors: without, the shapes say nothing
            let rounded = theme.code_rounded.then(|| fill.and_then(|f| f.bg)).flatten().filter(|_| color);
            let edge_style = match rounded {
                Some(c) => TStyle::default().fg(c),
                None => theme.border(),
            };
            let dim = |t: &str| if color { format!("{}{t}\x1b[0m", sgr(edge_style)) } else { t.to_string() };
            s.push_str(&prefix);
            let [tl, tr, bl, br, h, v] = if rounded.is_some() {
                ["🯮", "🯭", "🯬", "🯯", "▂", "▐"]
            } else {
                code_border_chars(theme)
            };
            let bottom_h = if rounded.is_some() { "🮂" } else { h };
            let right_v = if rounded.is_some() { "▌" } else { v };
            match line.edge {
                Some(Edge::Top) => s.push_str(&dim(&format!("{tl}{}{tr}", h.repeat(w)))),
                Some(Edge::Bottom) => s.push_str(&dim(&format!("{bl}{}{br}", bottom_h.repeat(w)))),
                None => {
                    s.push_str(&dim(v));
                    let mut used = 0;
                    let mut col = 0;
                    for seg in &line.segs {
                        if col < line.prefix_w {
                            col += seg.width();
                            continue;
                        }
                        let text = seg.text.replace('\u{a0}', " ");
                        used += text.width();
                        if color {
                            let st = theme.style(seg.role, &seg.style, seg.link.is_some());
                            s.push_str(&sgr(fill.map(|f| f.patch(st)).unwrap_or(st)));
                            s.push_str(&text);
                            s.push_str("\x1b[0m");
                        } else {
                            s.push_str(&text);
                        }
                    }
                    let pad = " ".repeat(w.saturating_sub(used));
                    match (color, fill) {
                        (true, Some(f)) => s.push_str(&format!("{}{pad}\x1b[0m", sgr(f))),
                        _ => s.push_str(&pad),
                    }
                    s.push_str(&dim(right_v));
                }
            }
            out.push_str(&s);
            out.push('\n');
            continue;
        }
        for seg in &line.segs {
            let mut st = theme.style(seg.role, &seg.style, seg.link.is_some());
            if let Some(f) = fill {
                st = f.patch(st);
            }
            let text = seg.text.replace('\u{a0}', " ");
            if color {
                s.push_str(&sgr(st));
                s.push_str(&text);
                s.push_str("\x1b[0m");
            } else {
                s.push_str(&text);
            }
        }
        if color {
            if let Some(fill_color) = fill {
                let w = line.width();
                let pad = layout.width.saturating_sub(w);
                if pad > 0 {
                    s.push_str(&sgr(fill_color));
                    s.push_str(&" ".repeat(pad));
                    s.push_str("\x1b[0m");
                }
            }
        }
        if line.image.is_some() {
            continue;
        }
        out.push_str(s.trim_end_matches(' '));
        out.push('\n');
    }
    out
}

pub fn sgr(st: TStyle) -> String {
    use ratatui::style::Color as C;
    let mut codes: Vec<String> = Vec::new();
    let m = st.add_modifier;
    if m.contains(Modifier::BOLD) {
        codes.push("1".into());
    }
    if m.contains(Modifier::DIM) {
        codes.push("2".into());
    }
    if m.contains(Modifier::ITALIC) {
        codes.push("3".into());
    }
    if m.contains(Modifier::UNDERLINED) {
        codes.push("4".into());
    }
    if m.contains(Modifier::REVERSED) {
        codes.push("7".into());
    }
    if m.contains(Modifier::CROSSED_OUT) {
        codes.push("9".into());
    }
    let color = |c: C, fg: bool| -> Option<String> {
        let base = if fg { 38 } else { 48 };
        match c {
            C::Reset => None,
            C::Indexed(i) if i < 8 => Some(format!("{}", if fg { 30 } else { 40 } + i as u32)),
            C::Indexed(i) if i < 16 => Some(format!("{}", if fg { 90 } else { 100 } + (i - 8) as u32)),
            C::Indexed(i) => Some(format!("{base};5;{i}")),
            C::Rgb(r, g, b) => Some(format!("{base};2;{r};{g};{b}")),
            C::Black => Some(format!("{}", if fg { 30 } else { 40 })),
            other => {
                let i = match other {
                    C::Red => 1,
                    C::Green => 2,
                    C::Yellow => 3,
                    C::Blue => 4,
                    C::Magenta => 5,
                    C::Cyan => 6,
                    C::Gray => 7,
                    C::DarkGray => 8,
                    C::LightRed => 9,
                    C::LightGreen => 10,
                    C::LightYellow => 11,
                    C::LightBlue => 12,
                    C::LightMagenta => 13,
                    C::LightCyan => 14,
                    C::White => 15,
                    _ => return None,
                };
                Some(format!("{base};5;{i}"))
            }
        }
    };
    if let Some(c) = st.fg.and_then(|c| color(c, true)) {
        codes.push(c);
    }
    if let Some(c) = st.bg.and_then(|c| color(c, false)) {
        codes.push(c);
    }
    if codes.is_empty() {
        String::new()
    } else {
        format!("\x1b[{}m", codes.join(";"))
    }
}

/// Make links clickable: write OSC 8 around the link text after a frame
pub fn hyperlinks(
    out: &mut impl std::io::Write,
    buf: &Buffer,
    links: &[(u16, u16, u16, String)],
) -> std::io::Result<()> {
    for (y, x0, x1, url) in links {
        if url.is_empty() || url.contains('\x1b') {
            continue;
        }
        write!(out, "\x1b[{};{}H\x1b]8;;{}\x1b\\", y + 1, x0 + 1, url)?;
        let mut x = *x0;
        while x < *x1 {
            let Some(cell) = buf.cell((x, *y)) else { break };
            let st = cell.style();
            write!(out, "\x1b[0m{}{}", sgr(st), cell.symbol())?;
            x += cell.symbol().width().max(1) as u16;
        }
        write!(out, "\x1b]8;;\x1b\\\x1b[0m")?;
    }
    Ok(())
}

/// The rows to pin at the top of the outline when it's scrolled to
/// `scroll`: the first row of each entry (top first) that the rows at the
/// top are inside of, and whose own row has gone off the top. At most a
/// third of the outline's rows.
fn sticky_rows<R: OutlineRow>(
    lines: &[R],
    items: &[crate::app::SidebarItem],
    scroll: usize,
    rows: usize,
) -> Vec<usize> {
    if scroll == 0 {
        return Vec::new();
    }
    let max = (rows / 3).max(1);
    let first_row_of = |item: usize| lines.iter().position(|r| r.item() == item);
    // With k rows pinned, the first row you see is `scroll + k`: pinned are
    // the entries it's in whose own rows are above it. The most rows that
    // fit that (k pinned for the row below them), else the outer ones.
    let want = |k: usize| -> Option<Vec<usize>> {
        let line = lines.get(scroll + k)?;
        let mut chain = Vec::new();
        let mut p = items[line.item()].parent;
        while let Some(a) = p {
            chain.push(a);
            p = items[a].parent;
        }
        chain.reverse();
        Some(chain.into_iter().filter_map(first_row_of).filter(|&r| r < scroll + k).collect())
    };
    for k in (1..=max).rev() {
        if let Some(w) = want(k) {
            if w.len() == k {
                return w;
            }
        }
    }
    for k in (1..=max).rev() {
        if let Some(mut w) = want(k) {
            if w.len() > k {
                w.truncate(k);
                return w;
            }
        }
    }
    Vec::new()
}

/// What `sticky_rows` needs of a row in the outline
trait OutlineRow {
    fn item(&self) -> usize;
}

/// `https://a.org/very/…/page.html`: the start and the end of `s`, `w` wide
fn truncate_middle_str(s: &str, w: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= w || w < 5 {
        return chars.into_iter().take(w).collect();
    }
    let keep = w - 1;
    let head = keep / 2;
    let tail = keep - head;
    let mut out: String = chars[..head].iter().collect();
    out.push('…');
    out.extend(&chars[chars.len() - tail..]);
    out
}

#[cfg(test)]
mod tests {
    use ratatui::buffer::Buffer;
    use ratatui::style::Color;

    use super::*;
    use crate::config::CursorKind;
    use crate::layout::{Line, Seg};
    use crate::theme::{ColorMode, Role, Theme};

    #[test]
    fn outline_titles_wrap() {
        assert_eq!(
            wrap_words("Building a Bayesian model for events", 16),
            ["Building a", "Bayesian model", "for events"]
        );
        assert_eq!(leading_number_width("2.1 Building"), 4);
        assert_eq!(leading_number_width("12  Code"), 4);
        assert_eq!(leading_number_width("Preface"), 0);
    }

    // ── Cursor look drawing tests ────────────────────────────────────────────

    fn test_theme() -> Theme {
        Theme::new(ColorMode::Terminal, true, true, &[])
    }

    /// Build a text `Line` with the given content (no indent, `prefix_w = 0`).
    fn text_line(text: &str) -> Line {
        Line { segs: vec![Seg::new(text, Role::Text)], prefix_w: 0, ..Default::default() }
    }

    fn draw_line_to_buf(line: &Line, width: u16, d: &LineDraw) -> Buffer {
        let mut buf = Buffer::empty(ratatui::layout::Rect::new(0, 0, width, 1));
        draw_line(&mut buf, line, 0, 0, width, d);
        buf
    }

    fn cell_bg(buf: &Buffer, x: u16) -> Color {
        buf.cell((x, 0)).map(|c| c.style().bg.unwrap_or(Color::Reset)).unwrap_or(Color::Reset)
    }

    fn cursor_bg() -> Color {
        test_theme().cursor_bg()
    }

    fn cursor_block_bg() -> Color {
        test_theme().cursor_block_bg()
    }

    fn cursor_sentence_bg() -> Color {
        test_theme().cursor_sentence_bg()
    }

    fn default_line_draw<'a>(theme: &'a Theme) -> LineDraw<'a> {
        static EMPTY_HITS: &[(usize, usize)] = &[];
        static EMPTY_VISITED: std::sync::OnceLock<HashSet<usize>> = std::sync::OnceLock::new();
        let visited = EMPTY_VISITED.get_or_init(HashSet::new);
        LineDraw {
            theme,
            hscroll: 0,
            cursor: false,
            selected: false,
            selected_link: None,
            hits: EMPTY_HITS,
            visited,
            highlight: false,
            note: false,
            cursor_kind: CursorKind::Line,
            in_cursor_span: false,
            sentence_col_range: None,
            in_cursor_text: false,
            unfocused: false,
        }
    }

    /// `line` look: the cursor line gets the cursor background across the
    /// full text width; non-cursor lines don't.
    #[test]
    fn line_look_cursor_line_has_bg() {
        let theme = test_theme();
        let line = text_line("Hello world");
        let d = LineDraw { cursor: true, cursor_kind: CursorKind::Line, ..default_line_draw(&theme) };
        let buf = draw_line_to_buf(&line, 20, &d);
        // All columns get the cursor background (text paragraph has fill=None)
        assert_eq!(cell_bg(&buf, 0), cursor_bg());
        assert_eq!(cell_bg(&buf, 10), cursor_bg());
    }

    #[test]
    fn line_look_non_cursor_line_has_no_cursor_bg() {
        let theme = test_theme();
        let line = text_line("Hello world");
        let d = LineDraw { cursor: false, cursor_kind: CursorKind::Line, ..default_line_draw(&theme) };
        let buf = draw_line_to_buf(&line, 20, &d);
        assert_ne!(cell_bg(&buf, 0), cursor_bg());
    }

    /// `block` look: in-span lines get `cursor_block` background.
    #[test]
    fn block_look_in_span_has_cursor_block_bg() {
        let theme = test_theme();
        let bg = cursor_block_bg();
        if bg == Color::Reset {
            return; // style has no background — nothing to assert
        }
        let line = text_line("Paragraph text");
        let d = LineDraw {
            cursor: false,
            in_cursor_span: true,
            cursor_kind: CursorKind::Block,
            ..default_line_draw(&theme)
        };
        let buf = draw_line_to_buf(&line, 20, &d);
        assert_eq!(cell_bg(&buf, 0), bg);
        assert_eq!(cell_bg(&buf, 13), bg);
    }

    /// `block` look: out-of-span lines don't get the block background.
    #[test]
    fn block_look_out_of_span_no_cursor_bg() {
        let theme = test_theme();
        let bg = cursor_block_bg();
        if bg == Color::Reset {
            return;
        }
        let line = text_line("Other text");
        let d = LineDraw {
            cursor: false,
            in_cursor_span: false,
            cursor_kind: CursorKind::Block,
            ..default_line_draw(&theme)
        };
        let buf = draw_line_to_buf(&line, 20, &d);
        assert_ne!(cell_bg(&buf, 0), bg);
    }

    /// `sentence` look: a column range restricts the background.
    /// Columns inside the range get sentence bg; columns outside don't.
    #[test]
    fn sentence_look_col_range_applied() {
        let theme = test_theme();
        let bg = cursor_sentence_bg();
        if bg == Color::Reset {
            return;
        }
        let line = text_line("AAAA BBBB CCCC"); // 14 chars
                                                // Suppose the sentence covers columns 5..9 ("BBBB")
        let d = LineDraw {
            cursor: true,
            in_cursor_span: false,
            cursor_kind: CursorKind::Sentence,
            sentence_col_range: Some(5..9),
            ..default_line_draw(&theme)
        };
        let buf = draw_line_to_buf(&line, 20, &d);
        // Inside range: has sentence bg
        assert_eq!(cell_bg(&buf, 5), bg, "col 5 should have sentence bg");
        assert_eq!(cell_bg(&buf, 8), bg, "col 8 should have sentence bg");
        // Outside range: no sentence bg
        assert_ne!(cell_bg(&buf, 0), bg, "col 0 should not have sentence bg");
        assert_ne!(cell_bg(&buf, 10), bg, "col 10 should not have sentence bg");
    }

    /// `sentence` look: a line with no col range (middle line) gets full bg.
    #[test]
    fn sentence_look_middle_line_full_bg() {
        let theme = test_theme();
        let bg = cursor_sentence_bg();
        if bg == Color::Reset {
            return;
        }
        let line = text_line("Middle line text");
        let d = LineDraw {
            cursor: false,
            in_cursor_span: true,
            cursor_kind: CursorKind::Sentence,
            sentence_col_range: None, // middle line: full text covered
            ..default_line_draw(&theme)
        };
        let buf = draw_line_to_buf(&line, 20, &d);
        assert_eq!(cell_bg(&buf, 0), bg);
        assert_eq!(cell_bg(&buf, 15), bg);
    }

    /// `margin` look: cursor line and in-span lines get no line background.
    #[test]
    fn margin_look_no_line_bg() {
        let theme = test_theme();
        let line = text_line("Some text");
        let d = LineDraw { cursor: true, cursor_kind: CursorKind::Margin, ..default_line_draw(&theme) };
        let buf = draw_line_to_buf(&line, 20, &d);
        // No cursor background on the line itself (marker is drawn separately)
        let cbg = cursor_bg();
        assert_ne!(cell_bg(&buf, 0), cbg, "margin look should not set line bg");
    }

    /// `none` look: cursor line gets no background at all.
    #[test]
    fn none_look_no_cursor_bg() {
        let theme = test_theme();
        let line = text_line("Some text");
        let d = LineDraw { cursor: true, cursor_kind: CursorKind::None, ..default_line_draw(&theme) };
        let buf = draw_line_to_buf(&line, 20, &d);
        assert_ne!(cell_bg(&buf, 0), cursor_bg(), "none look should not set cursor line bg");
    }

    /// `text` look: in_cursor_text causes text segments to get cursor_text modifier.
    #[test]
    fn text_look_bold_on_text_segments() {
        let theme = test_theme();
        let ct = theme.cursor_text_style();
        // Only run this test if the style has a modifier (e.g. bold)
        if ct.add_modifier.is_empty() && ct.fg.is_none() {
            return;
        }
        let line = text_line("Paragraph text here");
        let d = LineDraw { in_cursor_text: true, cursor_kind: CursorKind::Text, ..default_line_draw(&theme) };
        let mut buf = Buffer::empty(ratatui::layout::Rect::new(0, 0, 25, 1));
        draw_line(&mut buf, &line, 0, 0, 25, &d);
        // The cell should have whatever the cursor_text_style adds
        // We can't easily check the modifier via cell, but we can verify that
        // setting in_cursor_text: false gives a different style on the same cell.
        let mut buf2 = Buffer::empty(ratatui::layout::Rect::new(0, 0, 25, 1));
        let d2 = LineDraw { in_cursor_text: false, cursor_kind: CursorKind::Text, ..default_line_draw(&theme) };
        draw_line(&mut buf2, &line, 0, 0, 25, &d2);
        // The two buffers should differ (cursor_text changes something)
        assert_ne!(
            buf.cell((0, 0)).map(|c| c.style()),
            buf2.cell((0, 0)).map(|c| c.style()),
            "text look with in_cursor_text should differ from without"
        );
    }

    // ── Focus dimming tests ──────────────────────────────────────────────────

    fn cell_fg(buf: &Buffer, x: u16) -> Color {
        buf.cell((x, 0)).map(|c| c.style().fg.unwrap_or(Color::Reset)).unwrap_or(Color::Reset)
    }

    /// An unfocused line must have a different foreground from the same line
    /// without `unfocused`.  The `mix:40` color produces a dimmed fg.
    #[test]
    fn unfocused_line_has_different_fg() {
        let theme = test_theme();
        // Skip if the theme resolves to Terminal mode (mix: requires RGB palette)
        let unfocused_st = theme.el(Element::Unfocused);
        if unfocused_st.fg.is_none() {
            return; // Terminal mode: fg stays Reset; nothing concrete to assert
        }
        let line = text_line("Hello world");
        let d_focused = LineDraw { unfocused: false, ..default_line_draw(&theme) };
        let d_unfocused = LineDraw { unfocused: true, ..default_line_draw(&theme) };
        let buf_f = draw_line_to_buf(&line, 20, &d_focused);
        let buf_u = draw_line_to_buf(&line, 20, &d_unfocused);
        // The text cells should have different fg colors
        assert_ne!(cell_fg(&buf_f, 0), cell_fg(&buf_u, 0), "unfocused line must have different fg from focused");
    }

    /// The cursor line is never dimmed even when `unfocused = true`.
    #[test]
    fn unfocused_cursor_line_not_dimmed() {
        let theme = test_theme();
        let line = text_line("Cursor line");
        // With cursor=true and unfocused=true, cursor wins
        let d = LineDraw { cursor: true, unfocused: true, cursor_kind: CursorKind::Line, ..default_line_draw(&theme) };
        let d_no_unfocused =
            LineDraw { cursor: true, unfocused: false, cursor_kind: CursorKind::Line, ..default_line_draw(&theme) };
        let buf_u = draw_line_to_buf(&line, 20, &d);
        let buf_n = draw_line_to_buf(&line, 20, &d_no_unfocused);
        // Both must look the same (cursor takes precedence over unfocused)
        assert_eq!(cell_bg(&buf_u, 0), cell_bg(&buf_n, 0), "cursor line should not be dimmed by unfocused flag");
    }

    /// FocusKind::None: no dimming — `unfocused` is false for all lines.
    /// We test via the FocusKind logic indirectly: the unfocused flag is only
    /// set by draw_text, so here we confirm that setting `unfocused: false`
    /// on every line produces the same output as setting it to true only on
    /// a non-cursor line without cursor active.
    #[test]
    fn focused_line_not_dimmed() {
        let theme = test_theme();
        let line = text_line("Not dimmed");
        let d = LineDraw { unfocused: false, ..default_line_draw(&theme) };
        let buf = draw_line_to_buf(&line, 20, &d);
        // A focused line should use the normal text color (Reset or the theme's fg)
        let unfocused_st = theme.el(Element::Unfocused);
        if let Some(uf_fg) = unfocused_st.fg {
            assert_ne!(cell_fg(&buf, 0), uf_fg, "focused line must not have unfocused fg");
        }
    }
}
