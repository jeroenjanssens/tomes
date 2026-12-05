//! Drawing functions for the library page.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style as TStyle};
use unicode_width::UnicodeWidthStr;

use crate::library::Entry;
use crate::style::Element;
use crate::theme::Theme;

use super::{Choice, Chooser, Library, Section, View};

impl Library {
    /// Draw the page over the whole screen
    pub fn draw(&mut self, buf: &mut Buffer, area: Rect, theme: &Theme, toast: Option<&str>, grid: Option<Grid>) {
        let base = theme.base();
        let dim = base.patch(theme.dim());
        let accent = base.fg(theme.accent());
        let x0 = area.x + 1;
        let w = area.width.saturating_sub(2);
        if area.height < 6 || w < 20 {
            return;
        }
        // The tabs
        // Record tab row y for mouse handling
        self.header_y = area.y;
        self.tab_positions.clear();
        let mut x = put(buf, x0, area.y, w, "Library  ", accent.add_modifier(Modifier::BOLD));
        for s in Section::visible() {
            // The Docs tab counts families, not every version
            let n = if s == Section::Docs {
                self.docs.iter().filter(|it| it.doc_level == 1).count()
            } else {
                self.section_items(s).len()
            };
            let name = s.name();
            let st = if s == self.section { base.add_modifier(Modifier::BOLD | Modifier::UNDERLINED) } else { dim };
            let tab_x0 = x;
            x = put(buf, x, area.y, (x0 + w).saturating_sub(x), &format!("{name} ({n})"), st);
            self.tab_positions.push((s, tab_x0, x));
            x = put(buf, x, area.y, (x0 + w).saturating_sub(x), "   ", base);
        }
        // The filters
        let y = area.y + 1;
        let mut x = x0;
        if self.typing || !self.query.is_empty() {
            x = put(buf, x, y, w, "/ ", accent.add_modifier(Modifier::BOLD));
            x = put(buf, x, y, (x0 + w).saturating_sub(x), &self.query, base);
            if self.typing {
                x = put(buf, x, y, 1, "▏", accent);
            }
            x = put(buf, x, y, 3, "   ", base);
        }
        let chips: Vec<String> = [
            self.topic.as_ref().map(|t| format!("topic: {t}")),
            self.format.map(|k| format!("format: {}", k.label())),
            self.language.as_ref().map(|l| format!("language: {l}")),
        ]
        .into_iter()
        .flatten()
        .collect();
        for c in &chips {
            x = put(buf, x, y, (x0 + w).saturating_sub(x), &format!("[{c}]"), accent);
            x = put(buf, x, y, 1, " ", base);
        }
        if !self.typing && self.query.is_empty() && chips.is_empty() {
            put(buf, x, y, w, "/ filter, or type a URL or a path · t topic · F format · L language", dim);
        } else if !self.typing {
            put(buf, x, y, (x0 + w).saturating_sub(x), "  Esc clears", dim);
        }
        put(buf, area.x, area.y + 2, area.width, &"─".repeat(area.width as usize), base.patch(theme.border()));

        // The books
        let visible = self.visible();
        let top = area.y + 3;
        let bottom = area.y + area.height - 1;
        let grid = grid.filter(|g| self.view == View::Grid && w >= g.cover_width.max(8) + 2);
        if let Some(g) = grid {
            self.draw_grid(buf, theme, Rect { x: x0, y: top, width: w, height: bottom - top }, &visible, g);
        } else {
            self.cols = 1;
            self.draw_list(buf, area, theme, &visible);
        }
        if visible.is_empty() {
            let msg = if super::looks_like_location(self.query.trim()) {
                "Enter opens it".to_string()
            } else if let Some(q) = &self.searching {
                format!("Searching Project Gutenberg and Standard Ebooks for {q:?} …")
            } else if self.section == Section::Discover && !self.query.trim().is_empty() {
                "No books match. Enter searches Project Gutenberg and Standard Ebooks.".to_string()
            } else if self.filtering() {
                "No books match. Esc clears the filters.".to_string()
            } else if self.section == Section::Yours {
                "No books yet. Tab shows the list of free books; / and a URL or a path opens any book.".to_string()
            } else if self.section == Section::Computer {
                "No man pages or info manuals found.".to_string()
            } else if self.section == Section::Docs {
                "No API docs: DevDocs can't be reached (offline?)".to_string()
            } else if self.section == Section::Feeds {
                "No feeds yet. Open one with / and its address, or add a [[feed]] entry to your library.toml."
                    .to_string()
            } else {
                "No books in the list.".to_string()
            };
            put(buf, x0 + 2, top + 1, w.saturating_sub(2), &msg, dim);
        }
        self.draw_footer(buf, area, theme, toast, visible.len());
        if let Some(c) = &self.chooser {
            draw_chooser(buf, area, theme, c);
        }
    }

    fn draw_list(&mut self, buf: &mut Buffer, area: Rect, theme: &Theme, visible: &[usize]) {
        let base = theme.base();
        let x0 = area.x + 1;
        let w = area.width.saturating_sub(2);
        let top = area.y + 3;
        let bottom = area.y + area.height - 1;
        self.list_top = top;
        self.fits = ((bottom - top) / 2).max(1) as usize;
        if self.selected >= visible.len() {
            self.selected = visible.len().saturating_sub(1);
        }
        if self.selected < self.scroll {
            self.scroll = self.selected;
        }
        if self.selected >= self.scroll + self.fits {
            self.scroll = self.selected + 1 - self.fits;
        }
        let items = self.items();
        for (row, i) in visible.iter().skip(self.scroll).take(self.fits).enumerate() {
            let it = &items[*i];
            let y = top + 2 * row as u16;
            let sel = self.scroll + row == self.selected;
            let mut st = base;
            if sel {
                st = st.patch(theme.el(Element::PopupSelected));
                for k in 0..2 {
                    put(buf, area.x, y + k, area.width, &" ".repeat(area.width as usize), st);
                }
            }
            if it.doc_level == 1 {
                // Docs tab family header: ▸/▾ + family name + right + detail
                // Effectively expanded if manually expanded or auto-expanded by filter
                let q = self.query.trim().to_lowercase();
                let filter_len = q.split('~').next().unwrap_or(&q).trim().len();
                let auto_expanded = filter_len > 1;
                let expanded = self.docs_expanded.contains(&it.entry.title) || auto_expanded;
                let arrow = if expanded { "▾" } else { "▸" };
                // A family with one version has no expand arrow
                let has_versions = self
                    .docs
                    .iter()
                    .any(|d| d.doc_level == 2 && d.doc_family_name.as_deref() == Some(it.entry.title.as_str()));
                let icon = if has_versions { arrow } else { "◇" };
                let x = put(buf, x0, y, 2, icon, st.fg(theme.accent()));
                let right = it.progress.clone().unwrap_or_default();
                let rw = right.width() as u16;
                let tw = (x0 + w).saturating_sub(x + 1 + rw + 2) as usize;
                put(buf, x + 1, y, tw as u16, &truncate(&it.entry.title, tw), st.add_modifier(Modifier::BOLD));
                put(buf, (x0 + w).saturating_sub(rw), y, rw, &right, st.patch(theme.dim()));
                let detail = it.entry.description.clone().unwrap_or_default();
                let dw = w.saturating_sub(3) as usize;
                put(buf, x0 + 3, y + 1, dw as u16, &truncate(&detail, dw), st.patch(theme.dim()));
            } else if it.doc_level == 2 {
                // Docs tab version row: indented, existing-style icon
                let icon = if it.current {
                    "▶"
                } else if it.cached {
                    "↺"
                } else {
                    "◇"
                };
                let x = put(buf, x0 + 2, y, 2, icon, st.fg(theme.accent()));
                let right = it.progress.clone().unwrap_or_default();
                let rw = right.width() as u16;
                let tw = (x0 + w).saturating_sub(x + 1 + rw + 2) as usize;
                put(buf, x + 1, y, tw as u16, &truncate(&it.entry.title, tw), st.add_modifier(Modifier::BOLD));
                put(buf, (x0 + w).saturating_sub(rw), y, rw, &right, st.patch(theme.dim()));
                let detail = it.entry.description.clone().unwrap_or_default();
                let dw = w.saturating_sub(5) as usize;
                put(buf, x0 + 5, y + 1, dw as u16, &truncate(&detail, dw), st.patch(theme.dim()));
            } else {
                let icon = if it.current {
                    "▶"
                } else if it.finished {
                    "✓"
                } else if it.in_state {
                    "↺"
                } else {
                    "◇"
                };
                let x = put(buf, x0, y, 2, icon, st.fg(theme.accent()));
                let right = if it.built_in {
                    "in this program".to_string()
                } else if let Some(p) = &it.progress {
                    p.clone()
                } else {
                    it.entry.format.map(|k| k.label().to_string()).unwrap_or_default()
                };
                let rw = right.width() as u16;
                let tw = (x0 + w).saturating_sub(x + 1 + rw + 2) as usize;
                put(buf, x + 1, y, tw as u16, &truncate(&it.entry.full_title(), tw), st.add_modifier(Modifier::BOLD));
                put(buf, (x0 + w).saturating_sub(rw), y, rw, &right, st.patch(theme.dim()));
                let mut detail = Vec::new();
                let authors = it.entry.authors_text();
                if !authors.is_empty() {
                    detail.push(authors);
                }
                detail.extend(it.entry.publisher.clone());
                if let Some(year) = it.entry.year {
                    detail.push(year.to_string());
                }
                if self.section == Section::Discover && !it.entry.topics.is_empty() {
                    detail.push(it.entry.topics.join(", "));
                }
                if detail.is_empty() {
                    let about = matches!(self.section, Section::Computer | Section::Feeds | Section::Docs);
                    let url = match crate::address::Address::parse(&it.location).ok() {
                        Some(crate::address::Address::Feed(u)) => u,
                        _ => it.location.clone(),
                    };
                    detail.push(it.entry.description.clone().filter(|_| about).unwrap_or(url));
                }
                let dw = w.saturating_sub(3) as usize;
                put(buf, x0 + 3, y + 1, dw as u16, &truncate(&detail.join(" · "), dw), st.patch(theme.dim()));
            }
        }
    }

    fn draw_footer(&self, buf: &mut Buffer, area: Rect, theme: &Theme, toast: Option<&str>, shown: usize) {
        let dim = theme.base().patch(theme.dim());
        let x0 = area.x + 1;
        let w = area.width.saturating_sub(2);
        let bottom = area.y + area.height - 1;
        let footer = match toast {
            Some(t) => t.to_string(),
            None => {
                let close = if self.no_book { "q quit" } else { "q back to the book" };
                let remove = if self.section == Section::Yours { " · d remove" } else { "" };
                let other = self.section.step(false).name();
                let view = if self.view == View::List { "grid" } else { "list" };
                if let Some(q) = &self.searching {
                    format!("Searching Project Gutenberg and Standard Ebooks for {q:?} …")
                } else if self.section == Section::Discover && !self.query.trim().is_empty() {
                    format!("Enter open · S search Gutenberg and Standard Ebooks · Tab {other} · {close}")
                } else {
                    format!("Enter open · Ctrl-p search your books · Tab {other} · v {view}{remove} · {close}")
                }
            }
        };
        let total = self.items().len();
        let count = format!("{shown} of {total}");
        put(buf, x0, bottom, w.saturating_sub(count.width() as u16 + 2), &footer, dim);
        put(buf, (x0 + w).saturating_sub(count.width() as u16), bottom, count.width() as u16, &count, dim);
    }

    fn draw_grid(&mut self, buf: &mut Buffer, theme: &Theme, area: Rect, visible: &[usize], g: Grid) {
        let base = theme.base();
        let cw = g.cover_width.max(8).min(area.width.saturating_sub(2));
        let cover_rows = ((cw as f32 * 1.5 / g.aspect.max(0.5)).round() as u16).max(4);
        let (cell_w, cell_h) = (cw + 2, cover_rows + 4);
        let cols = (area.width / cell_w).max(1);
        let rows = (area.height / cell_h).max(1);
        let gx = area.x + (area.width - cols * cell_w) / 2;
        self.cols = cols as usize;
        self.fits = (rows * cols) as usize;
        self.list_top = area.y;
        self.grid_x = gx;
        self.cell = (cell_w, cell_h);
        // Scroll by rows
        let sel_row = self.selected / self.cols;
        if sel_row < self.scroll {
            self.scroll = sel_row;
        }
        if sel_row >= self.scroll + rows as usize {
            self.scroll = sel_row + 1 - rows as usize;
        }
        if self.selected >= visible.len() {
            self.selected = visible.len().saturating_sub(1);
        }
        let first = self.scroll * self.cols;
        let items = self.items().to_vec();
        let mut spots = Vec::new();
        let covers = g.covers;
        for (n, i) in visible.iter().enumerate().skip(first).take(self.fits + self.fits) {
            let it = &items[*i];
            let key = crate::images::Covers::key(it.entry.cover.as_deref(), &it.location);
            if g.picker.is_some() && covers.get(&key).is_none() {
                let tx = g.tx.clone();
                covers.request(it.entry.cover.as_deref(), &it.location, move |k, img| {
                    let _ = tx.send(crate::app::Msg::Cover(k, img));
                });
            }
            // Only the ones on the screen are drawn; the next screen is fetched
            if n >= first + self.fits {
                continue;
            }
            let pos = (n - first) as u16;
            let x = gx + (pos % cols) * cell_w;
            let y = area.y + (pos / cols) * cell_h;
            let cover = Rect { x: x + 1, y: y + 1, width: cw, height: cover_rows };
            let mut drawn = false;
            if let (Some(picker), Some(Some(_))) = (g.picker, covers.get(&key)) {
                if let Some((proto, fc, fr)) = covers.protocol(picker, &key, cw, cover_rows) {
                    let r = Rect { x: cover.x + (cw - fc) / 2, y: cover.y + (cover_rows - fr), width: fc, height: fr };
                    ratatui::widgets::Widget::render(ratatui_image::Image::new(proto), r, buf);
                    spots.push((key.clone(), r.x, r.y));
                    drawn = true;
                }
            }
            if !drawn {
                generated_cover(buf, cover, theme, &it.entry);
            }
            let sel = first + pos as usize == self.selected;
            let selected = theme.props(Element::LibrarySelected);
            let tst = if sel {
                base.patch(theme.el(Element::LibraryTitle)).patch(theme.line_style(selected.border_color))
            } else {
                base.patch(theme.el(Element::LibraryTitle))
            };
            let title = truncate(&it.entry.full_title(), cw as usize);
            put(buf, x + 1, y + 1 + cover_rows, cw, &title, tst);
            let below = if it.built_in {
                "in this program".to_string()
            } else if let Some(p) = &it.progress {
                if it.finished {
                    format!("✓ {p}")
                } else {
                    p.clone()
                }
            } else {
                it.entry.authors_text()
            };
            put(buf, x + 1, y + 2 + cover_rows, cw, &truncate(&below, cw as usize), base.patch(theme.dim()));
            if sel {
                use ratatui::widgets::{Block, Borders, Widget};
                let r = Rect { x, y, width: cell_w, height: cell_h.min(area.y + area.height - y) };
                Block::default()
                    .borders(Borders::ALL)
                    .border_set(crate::ui::border_set(selected.border))
                    .border_style(base.patch(theme.line_style(selected.border_color)))
                    .render(r, buf);
            }
        }
        if spots != self.spots {
            self.spots = spots;
            self.moved = true;
        }
    }
}

/// A cover for a book without one: a box in a color from its title, with
/// the title and the authors
fn generated_cover(buf: &mut Buffer, r: Rect, theme: &Theme, e: &Entry) {
    let colors = [1u8, 2, 3, 4, 5, 6];
    let h = e.title.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    let bg = theme.ansi(colors[(h % colors.len() as u32) as usize]);
    let fg = if theme.dark { theme.ansi(0) } else { theme.ansi(15) };
    let st = TStyle::default().bg(bg).fg(fg);
    for y in r.y..r.y + r.height {
        put(buf, r.x, y, r.width, &" ".repeat(r.width as usize), st);
    }
    let inner = r.width.saturating_sub(2) as usize;
    let title = wrap(&e.full_title(), inner);
    let authors = wrap(&e.authors_text(), inner);
    let mut y = r.y + r.height / 4;
    for l in title.iter().take((r.height / 2) as usize) {
        let pad = (r.width as usize - l.width()) / 2;
        put(buf, r.x + pad as u16, y, r.width, l, st.add_modifier(Modifier::BOLD));
        y += 1;
    }
    y += 1;
    for l in authors.iter() {
        if y >= r.y + r.height - 1 {
            break;
        }
        let pad = (r.width as usize - l.width()) / 2;
        put(buf, r.x + pad as u16, y, r.width, l, st);
        y += 1;
    }
}

/// Words in lines of at most `w` columns
fn wrap(s: &str, w: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in s.split_whitespace() {
        let word = truncate(word, w);
        if !line.is_empty() && line.width() + 1 + word.width() > w {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(&word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// What the grid needs to draw covers
pub struct Grid<'a> {
    pub covers: &'a mut crate::images::Covers,
    /// `None`: no images (generated covers)
    pub picker: Option<&'a ratatui_image::picker::Picker>,
    /// Height of a cell divided by its width
    pub aspect: f32,
    pub cover_width: u16,
    pub tx: std::sync::mpsc::Sender<crate::app::Msg>,
}

pub(super) fn draw_chooser(buf: &mut Buffer, area: Rect, theme: &Theme, c: &Chooser) {
    use ratatui::widgets::{Block, BorderType, Borders, Clear, Widget};
    let title = match c.what {
        Choice::Topic => " Topic ",
        Choice::Format => " Format ",
        Choice::Language => " Language ",
    };
    let lw = c.options.iter().map(|o| o.1.width() + 6).max().unwrap_or(10).max(20) as u16;
    let w = (lw + 4).min(area.width);
    let h = (c.options.len() as u16 + 2).min(area.height.saturating_sub(2));
    let rect = Rect { x: area.x + (area.width - w) / 2, y: area.y + (area.height - h) / 3, width: w, height: h };
    Clear.render(rect, buf);
    let base = theme.base();
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(base.fg(theme.accent()))
        .title(ratatui::text::Span::styled(title, base.fg(theme.accent()).add_modifier(Modifier::BOLD)))
        .style(base);
    let inner = block.inner(rect);
    block.render(rect, buf);
    let rows = inner.height as usize;
    let scroll = c.selected.saturating_sub(rows.saturating_sub(1));
    for (row, (_, label, n)) in c.options.iter().enumerate().skip(scroll).take(rows) {
        let y = inner.y + (row - scroll) as u16;
        let mut st = base;
        if row == c.selected {
            st = st.patch(theme.el(Element::PopupSelected));
            put(buf, inner.x, y, inner.width, &" ".repeat(inner.width as usize), st);
        }
        put(buf, inner.x + 1, y, inner.width.saturating_sub(2), label, st);
        let count = n.to_string();
        put(
            buf,
            inner.x + inner.width.saturating_sub(count.len() as u16 + 1),
            y,
            count.len() as u16,
            &count,
            st.patch(theme.dim()),
        );
    }
}

fn put(buf: &mut Buffer, x: u16, y: u16, max_w: u16, text: &str, style: TStyle) -> u16 {
    if max_w == 0 {
        return x;
    }
    buf.set_stringn(x, y, text, max_w as usize, style).0
}

fn truncate(s: &str, w: usize) -> String {
    use unicode_segmentation::UnicodeSegmentation;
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
