//! Drawing functions for the library page: two-column layout (sidebar + list).

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style as TStyle};
use unicode_width::UnicodeWidthStr;

use crate::library::Entry;
use crate::style::Element;
use crate::theme::Theme;

use super::{Choice, Chooser, HeaderChip, Library, LibraryFocus, ModelSection, Offline, View};

// ── threshold ────────────────────────────────────────────────────────────────

/// Below this width the sidebar becomes an overlay.
const NARROW: u16 = 80;

// ── Library::draw ─────────────────────────────────────────────────────────────

impl Library {
    /// Draw the whole library page.
    pub fn draw(&mut self, buf: &mut Buffer, area: Rect, theme: &Theme, toast: Option<&str>, grid: Option<Grid>) {
        let base = theme.base();
        let dim = base.patch(theme.dim());
        let border_st = base.patch(theme.border());
        let accent = base.fg(theme.accent());

        if area.height < 6 || area.width < 10 {
            return;
        }

        // ── Measure sidebar ───────────────────────────────────────────────────
        let sections = self.sidebar_sections_with_counts();
        // Compute content width: group label or "  " prefix + name + " " + count
        // Add 1 for right margin (space before │).
        let sidebar_content_w = {
            let mut max_w = 0usize;
            for (s, count_opt) in &sections {
                let group_prefix = if s.group().is_some() { 2 } else { 0 };
                let count_w = count_opt.map(|n| n.to_string().len() + 1).unwrap_or(0); // +1 for space
                let w = group_prefix + s.name().width() + 1 + count_w;
                max_w = max_w.max(w);
            }
            // Also account for group headers ("Yours", "Discover")
            for (s, _) in &sections {
                if let Some(g) = s.group() {
                    max_w = max_w.max(g.width());
                }
            }
            // +1 for the right margin (space before the │ separator)
            (max_w as u16 + 1).clamp(16, 32)
        };

        self.narrow = area.width < NARROW;

        // Layout (wide mode):
        //   area.x + 1 .. sidebar_x0 + sidebar_content_w = sidebar area
        //   sidebar_x0 + sidebar_content_w = │ separator
        //   sidebar_x0 + sidebar_content_w + 1 = list start (with 1-space left margin built in)
        //   area.x + area.width - 1 = right border (implicit)
        let sidebar_x0 = area.x + 1;
        let sidebar_w = if self.narrow { 0 } else { sidebar_content_w };
        // list_x0 is after the │; list itself has a leading space handled by the item draw
        let list_x0 = if self.narrow { area.x + 1 } else { sidebar_x0 + sidebar_w + 1 };
        let list_w = area.width.saturating_sub(list_x0 - area.x + 1);

        self.sidebar_x0 = sidebar_x0;
        self.sidebar_w = sidebar_w;
        self.list_x0 = list_x0;
        self.list_w = list_w;

        // ── Row layout ────────────────────────────────────────────────────────
        // Row 0: header ("Library" left, chips right)
        // Row 1: ────┬──── separator
        // Rows 2..H-2: content
        // Row H-1: footer
        let header_y = area.y;
        let sep_y = area.y + 1;
        let content_top = area.y + 2;
        let footer_y = area.y + area.height - 1;
        let content_h = footer_y.saturating_sub(content_top);

        self.header_y = header_y;
        self.list_top = content_top;
        self.sidebar_top = content_top;
        self.fits = (content_h / 2).max(1) as usize;
        self.sidebar_fits = content_h as usize;

        // ── Draw header ───────────────────────────────────────────────────────
        {
            self.header_chips.clear();
            let w = area.width.saturating_sub(2);
            let x0 = area.x + 1;
            let right_edge = x0 + w;

            // "Library" bold on the left
            put(buf, x0, header_y, w, "Library", accent.add_modifier(Modifier::BOLD));

            // Build chips (right-aligned): sort (always), offline (when on),
            // topic/format/language chips, and "/" hint
            // Render right-to-left so we can track positions for mouse.
            let sort_label = match self.sort {
                super::SortBy::Recent => "↕ recent",
                super::SortBy::Title => "↕ title",
                super::SortBy::Progress => "↕ progress",
            };
            let sort_st = if self.sort == super::SortBy::Recent { dim } else { accent };

            // Filter chips (topic/format/language)
            let filter_chips: Vec<String> = [
                self.topic.as_ref().map(|t| format!("[topic:{t}]")),
                self.format.map(|k| format!("[fmt:{}]", k.label())),
                self.language.as_ref().map(|l| format!("[lang:{l}]")),
            ]
            .into_iter()
            .flatten()
            .collect();

            // Compute total width of right side: sort + (1 space) + optional offline + filter chips
            let offline_chip = if self.offline_only { "⊙ offline " } else { "" };
            let filter_chips_text =
                if filter_chips.is_empty() { String::new() } else { format!("{} ", filter_chips.join(" ")) };
            // "/" hint when nothing else is shown
            let hint =
                if !self.typing && self.query.is_empty() && filter_chips.is_empty() { "/ filter or URL" } else { "" };

            let right_text_w = {
                // We'll lay out: [filter_chips] [offline_chip] [sort_label]
                let mut w_acc = sort_label.width();
                if self.offline_only {
                    w_acc += offline_chip.width();
                }
                if !filter_chips_text.is_empty() {
                    w_acc += filter_chips_text.width();
                }
                w_acc as u16
            };

            // Right side starts at: right_edge - right_text_w
            let chips_start = right_edge.saturating_sub(right_text_w);

            // Draw in left-to-right order: filter chips, offline, sort
            let mut cx = chips_start;
            if !filter_chips_text.is_empty() {
                cx = put(buf, cx, header_y, right_text_w, &filter_chips_text, accent);
            }
            if self.offline_only {
                let x0c = cx;
                cx = put(buf, cx, header_y, right_text_w, offline_chip, accent.add_modifier(Modifier::BOLD));
                self.header_chips.push((HeaderChip::Offline, x0c, cx));
            }
            {
                let x0c = cx;
                cx = put(buf, cx, header_y, right_text_w, sort_label, sort_st);
                self.header_chips.push((HeaderChip::Sort, x0c, cx));
            }
            let _ = cx;

            // Filter bar (typing): shown after "Library", before chips
            if self.typing || !self.query.is_empty() {
                // Compute available space between "Library " and the chips
                let lib_w = "Library ".width() as u16;
                let available = chips_start.saturating_sub(x0 + lib_w + 1);
                let fx = x0 + lib_w;
                let mut qx = put(buf, fx, header_y, 3, "/ ", accent.add_modifier(Modifier::BOLD));
                let q_max = available.saturating_sub(2);
                qx = put(buf, qx, header_y, q_max, &self.query, base);
                if self.typing {
                    put(buf, qx, header_y, 1, "▏", accent);
                }
            } else if !hint.is_empty() {
                // Show hint after "Library  "
                let lib_w = "Library  ".width() as u16;
                let available = chips_start.saturating_sub(x0 + lib_w);
                put(buf, x0 + lib_w, header_y, available, hint, dim);
            }
        }

        // ── Draw separator ────────────────────────────────────────────────────
        {
            let total_w = area.width as usize;
            let sep_line: String = if !self.narrow {
                // ─────┬──────────
                // The ┬ is at position (sidebar_w + 1) from area.x (1 margin + sidebar_w = separator col)
                let left_w = (sidebar_w + 1) as usize;
                let mut s = "─".repeat(left_w.min(total_w));
                if left_w < total_w {
                    s.push('┬');
                    let right_w = total_w.saturating_sub(left_w + 1);
                    s.push_str(&"─".repeat(right_w));
                }
                s
            } else {
                "─".repeat(total_w)
            };
            put(buf, area.x, sep_y, area.width, &sep_line, border_st);
        }

        // ── Draw sidebar (wide mode, drawn before list) ───────────────────────
        self.sidebar_section_rows.clear();

        if !self.narrow {
            let sb_area_x = sidebar_x0;
            let sb_w = sidebar_content_w;
            let mut y = content_top;
            let mut last_group: Option<&'static str> = None;
            let focus_sidebar = self.focus == LibraryFocus::Sidebar;

            for (s, count_opt) in &sections {
                let group = s.group();

                if group != last_group {
                    if last_group.is_none() && group.is_some() && y > content_top {
                        y += 1;
                    }
                    if let Some(prev_g) = last_group {
                        if prev_g != group.unwrap_or("") && y > content_top {
                            y += 1;
                        }
                    }
                    if let Some(g) = group {
                        if y < footer_y {
                            put(buf, sb_area_x, y, sb_w, g, dim.add_modifier(Modifier::BOLD));
                            y += 1;
                        }
                    }
                    last_group = group;
                }
                if y >= footer_y {
                    break;
                }

                let is_sel = *s == self.section;
                let st = if is_sel && focus_sidebar {
                    base.patch(theme.el(Element::PopupSelected))
                } else if is_sel {
                    dim.add_modifier(Modifier::BOLD)
                } else {
                    base
                };

                if is_sel {
                    put(buf, sb_area_x, y, sb_w, &" ".repeat(sb_w as usize), st);
                }

                let indent = if group.is_some() { 2u16 } else { 0u16 };
                let count_str = count_opt.map(|n| n.to_string()).unwrap_or_default();
                let count_w = count_str.width() as u16;
                let name_max = if count_w > 0 {
                    sb_w.saturating_sub(indent + 1 + count_w + 1)
                } else {
                    sb_w.saturating_sub(indent + 1)
                };

                let nx = sb_area_x + indent;
                let nx2 = put(buf, nx, y, name_max, &truncate(s.name(), name_max as usize), st);

                if count_w > 0 {
                    let count_x = sb_area_x + sb_w - 1 - count_w;
                    if count_x > nx2 {
                        let gap = count_x.saturating_sub(nx2);
                        put(buf, nx2, y, gap, &" ".repeat(gap as usize), st);
                    }
                    put(buf, count_x, y, count_w, &count_str, st.patch(dim));
                }

                self.sidebar_section_rows.push((*s, y));
                y += 1;
            }

            // Vertical separator between sidebar and list
            let sep_x = sidebar_x0 + sidebar_w;
            for vy in content_top..footer_y {
                put(buf, sep_x, vy, 1, "│", border_st);
            }
        }

        // ── Draw list ─────────────────────────────────────────────────────────
        let visible = self.visible();
        // list_x0 points right after the │; we add 1 space padding inside the list
        let lx = list_x0 + 1; // 1 space after │
        let lw = list_w.saturating_sub(1); // compensate for the leading space

        // Build sorted items for display
        let mut items = self.section_items_vec(self.section);
        if self.section == ModelSection::ApiDocs {
            items = self.docs.clone();
        } else if self.section == ModelSection::ContinueReading {
            items.sort_by_key(|it| std::cmp::Reverse(it.opened));
        } else {
            super::sort_items(&mut items, self.sort);
        }

        let grid_obj = grid.filter(|g| self.view == View::Grid && lw >= g.cover_width.max(8) + 2);
        if let Some(g) = grid_obj {
            let grid_area = Rect { x: lx, y: content_top, width: lw, height: content_h };
            self.draw_grid(buf, theme, grid_area, &visible, g, &items);
        } else {
            self.cols = 1;
            // Scroll management
            if self.selected >= visible.len() && !visible.is_empty() {
                self.selected = visible.len() - 1;
            }
            if self.selected < self.scroll {
                self.scroll = self.selected;
            }
            let fits = self.fits;
            if self.selected >= self.scroll + fits {
                self.scroll = self.selected + 1 - fits;
            }
            let list_focused = self.focus == LibraryFocus::List;
            for (row, &vi) in visible.iter().skip(self.scroll).take(fits).enumerate() {
                let it = &items[vi];
                let y = content_top + 2 * row as u16;
                if y + 1 >= footer_y {
                    break;
                }
                let sel = self.scroll + row == self.selected;
                let mut st = base;
                if sel && list_focused {
                    // List has focus: full highlight
                    st = st.patch(theme.el(Element::PopupSelected));
                    for k in 0..2u16 {
                        if y + k < footer_y {
                            put(buf, lx, y + k, lw, &" ".repeat(lw as usize), st);
                        }
                    }
                } else if sel {
                    // Sidebar has focus: subtle indicator — bold title only,
                    // no background fill. The user sees where they'll return to.
                    st = base.add_modifier(Modifier::BOLD);
                }
                self.draw_item(buf, theme, it, lx, y, lw, st, sel);
            }
        }

        // Empty state message
        if visible.is_empty() {
            let msg = self.empty_msg();
            put(buf, lx + 2, content_top + 1, lw.saturating_sub(2), &msg, dim);
        }

        // ── Footer ────────────────────────────────────────────────────────────
        let total = visible.len();
        let count = format!("{total}");
        let footer_text = match toast {
            Some(t) => t.to_string(),
            None => {
                let close = if self.no_book { "q quit" } else { "q back" };
                let view = if self.view == View::List { "v grid" } else { "v list" };
                if let Some(q) = &self.searching {
                    format!("Searching Gutenberg and Standard Ebooks for {q:?} …")
                } else {
                    // Context-sensitive keys for the selected item
                    let download_key = self.selected_item().and_then(|it| it.key).unwrap_or_default();
                    let is_complete = !download_key.is_empty() && crate::downloads::is_complete(&download_key);
                    let is_downloading = !download_key.is_empty()
                        && crate::downloads::status(&download_key).is_some_and(|s| !s.complete);
                    let is_web = download_key.starts_with("http://") || download_key.starts_with("https://");
                    let more = match self.section {
                        ModelSection::YourFeeds => " · d drop".to_string(),
                        ModelSection::YourBooks | ModelSection::ContinueReading | ModelSection::YourWeb => {
                            let mut s = " · d remove".to_string();
                            if is_complete {
                                s.push_str(" · D remove download");
                            } else if is_web && !is_downloading {
                                s.push_str(" · O download");
                            }
                            s
                        }
                        ModelSection::YourReference => {
                            let mut s = " · d remove".to_string();
                            if is_complete {
                                s.push_str(" · D remove download");
                            }
                            s
                        }
                        ModelSection::ApiDocs => " · D remove".to_string(),
                        _ if is_web && !is_complete && !is_downloading => " · O download".to_string(),
                        _ => String::new(),
                    };
                    format!("Enter open · Tab section · o offline · s sort · g x browser · {view}{more} · {close}")
                }
            }
        };
        let count_w = count.width() as u16;
        let footer_w = area.width.saturating_sub(2);
        put(buf, area.x + 1, footer_y, footer_w.saturating_sub(count_w + 2), &footer_text, dim);
        put(buf, area.x + 1 + footer_w.saturating_sub(count_w), footer_y, count_w, &count, dim);

        // ── Sidebar overlay (narrow mode, drawn after list to appear on top) ──
        // Drawing after the list ensures the overlay cells overwrite list cells.
        if self.narrow && self.sidebar_overlay {
            let sb_area_x = area.x;
            let sb_w = sidebar_content_w;
            let focus_sidebar = self.focus == LibraryFocus::Sidebar;

            // Clear the overlay area so blank rows don't expose list content
            let blank = " ".repeat(sb_w as usize);
            for vy in content_top..footer_y {
                put(buf, sb_area_x, vy, sb_w, &blank, base);
            }

            let mut y = content_top;
            let mut last_group: Option<&'static str> = None;

            for (s, count_opt) in &sections {
                let group = s.group();

                if group != last_group {
                    if last_group.is_none() && group.is_some() && y > content_top {
                        y += 1;
                    }
                    if let Some(prev_g) = last_group {
                        if prev_g != group.unwrap_or("") && y > content_top {
                            y += 1;
                        }
                    }
                    if let Some(g) = group {
                        if y < footer_y {
                            put(buf, sb_area_x, y, sb_w, g, dim.add_modifier(Modifier::BOLD));
                            y += 1;
                        }
                    }
                    last_group = group;
                }
                if y >= footer_y {
                    break;
                }

                let is_sel = *s == self.section;
                let st = if is_sel && focus_sidebar {
                    base.patch(theme.el(Element::PopupSelected))
                } else if is_sel {
                    dim.add_modifier(Modifier::BOLD)
                } else {
                    base
                };

                if is_sel {
                    put(buf, sb_area_x, y, sb_w, &" ".repeat(sb_w as usize), st);
                }

                let indent = if group.is_some() { 2u16 } else { 0u16 };
                let count_str = count_opt.map(|n| n.to_string()).unwrap_or_default();
                let count_w = count_str.width() as u16;
                let name_max = if count_w > 0 {
                    sb_w.saturating_sub(indent + 1 + count_w + 1)
                } else {
                    sb_w.saturating_sub(indent + 1)
                };

                let nx = sb_area_x + indent;
                let nx2 = put(buf, nx, y, name_max, &truncate(s.name(), name_max as usize), st);

                if count_w > 0 {
                    let count_x = sb_area_x + sb_w - 1 - count_w;
                    if count_x > nx2 {
                        let gap = count_x.saturating_sub(nx2);
                        put(buf, nx2, y, gap, &" ".repeat(gap as usize), st);
                    }
                    put(buf, count_x, y, count_w, &count_str, st.patch(dim));
                }

                self.sidebar_section_rows.push((*s, y));
                y += 1;
            }

            // Right border
            let sep_x = sb_area_x + sb_w;
            for vy in content_top..footer_y {
                put(buf, sep_x, vy, 1, "│", border_st);
            }
        }

        // ── Chooser overlay ───────────────────────────────────────────────────
        if let Some(c) = &self.chooser {
            draw_chooser(buf, area, theme, c);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_item(
        &self,
        buf: &mut Buffer,
        theme: &Theme,
        it: &super::Item,
        lx: u16,
        y: u16,
        lw: u16,
        st: TStyle,
        _sel: bool,
    ) {
        let dim_st = st.patch(theme.dim());
        let accent_st = st.fg(theme.accent());
        let base_st = theme.base();

        // Offline mark (B.3): ●/◐/○ before the icon
        let mark = match super::offline(it) {
            Offline::Yes => "●",
            Offline::Partly => "◐",
            Offline::No => "○",
        };
        let mark_st = match super::offline(it) {
            Offline::Yes => st.fg(theme.el(Element::LibraryOfflineYes).fg.unwrap_or_else(|| theme.ansi(2))),
            Offline::Partly => st.fg(theme.el(Element::LibraryOfflinePartly).fg.unwrap_or_else(|| theme.ansi(3))),
            Offline::No => dim_st,
        };
        let mut x = put(buf, lx, y, 2, mark, mark_st);

        if it.doc_level == 1 {
            // Docs family header
            let q = self.query.trim().to_lowercase();
            let filter_len = q.split('~').next().unwrap_or(&q).trim().len();
            let auto_expanded = filter_len > 1;
            let expanded = self.docs_expanded.contains(&it.entry.title) || auto_expanded;
            let has_versions = self
                .docs
                .iter()
                .any(|d| d.doc_level == 2 && d.doc_family_name.as_deref() == Some(it.entry.title.as_str()));
            let icon = if has_versions {
                if expanded {
                    "▾"
                } else {
                    "▸"
                }
            } else {
                "◇"
            };
            x = put(buf, x, y, 2, icon, accent_st);
            let right = it.progress.clone().unwrap_or_default();
            let rw = right.width() as u16;
            let tw = (lx + lw).saturating_sub(x + 1 + rw + 2) as usize;
            put(buf, x + 1, y, tw as u16, &truncate(&it.entry.title, tw), st.add_modifier(Modifier::BOLD));
            put(buf, (lx + lw).saturating_sub(rw), y, rw, &right, dim_st);
            let detail = it.entry.description.clone().unwrap_or_default();
            let dw = lw.saturating_sub(5) as usize;
            put(buf, lx + 5, y + 1, dw as u16, &truncate(&detail, dw), dim_st);
        } else if it.doc_level == 2 {
            // Docs version row (indented)
            let icon = if it.current {
                "▶"
            } else if it.cached {
                "↺"
            } else {
                "◇"
            };
            x = put(buf, x, y, 2, icon, accent_st);
            let right = it.progress.clone().unwrap_or_default();
            let rw = right.width() as u16;
            let tw = (lx + lw).saturating_sub(x + 1 + rw + 2) as usize;
            put(buf, x + 1, y, tw as u16, &truncate(&it.entry.title, tw), st.add_modifier(Modifier::BOLD));
            put(buf, (lx + lw).saturating_sub(rw), y, rw, &right, dim_st);
            let detail = it.entry.description.clone().unwrap_or_default();
            let dw = lw.saturating_sub(7) as usize;
            put(buf, lx + 7, y + 1, dw as u16, &truncate(&detail, dw), dim_st);
        } else {
            // Normal book/feed/reference row
            let icon = if it.current {
                "▶"
            } else if it.finished {
                "✓"
            } else if it.in_state {
                "↺"
            } else {
                "◇"
            };
            x = put(buf, x, y, 2, icon, accent_st);
            // If a download is in progress, show its progress (e.g. "12/29")
            let dl_progress = it
                .key
                .as_deref()
                .and_then(crate::downloads::status)
                .filter(|s| !s.complete)
                .map(|s| format!("{}/{}", s.done, s.total));
            let right = if it.built_in {
                "in this program".to_string()
            } else if let Some(p) = dl_progress {
                p
            } else if let Some(p) = &it.progress {
                p.clone()
            } else {
                it.entry.format.map(|k| k.label().to_string()).unwrap_or_default()
            };
            let rw = right.width() as u16;
            let tw = (lx + lw).saturating_sub(x + 1 + rw + 2) as usize;
            put(buf, x + 1, y, tw as u16, &truncate(&it.entry.full_title(), tw), st.add_modifier(Modifier::BOLD));
            put(buf, (lx + lw).saturating_sub(rw), y, rw, &right, dim_st);
            // Detail line
            let mut detail = Vec::new();
            let authors = it.entry.authors_text();
            if !authors.is_empty() {
                detail.push(authors);
            }
            detail.extend(it.entry.publisher.clone());
            if let Some(year) = it.entry.year {
                detail.push(year.to_string());
            }
            if matches!(self.section, ModelSection::FreeBooks | ModelSection::EbookCatalogs)
                && !it.entry.topics.is_empty()
            {
                detail.push(it.entry.topics.join(", "));
            }
            if detail.is_empty() {
                let about = matches!(
                    self.section,
                    ModelSection::YourReference | ModelSection::YourFeeds | ModelSection::ApiDocs
                );
                let url = match crate::address::Address::parse(&it.location).ok() {
                    Some(crate::address::Address::Feed(u)) => u,
                    _ => it.location.clone(),
                };
                detail.push(it.entry.description.clone().filter(|_| about).unwrap_or(url));
            }
            let dw = lw.saturating_sub(5) as usize;
            put(buf, lx + 5, y + 1, dw as u16, &truncate(&detail.join(" · "), dw), dim_st);
        }
        let _ = base_st;
    }

    fn empty_msg(&self) -> String {
        if super::looks_like_location(self.query.trim()) {
            return "Enter opens it".to_string();
        }
        if let Some(q) = &self.searching {
            return format!("Searching Gutenberg and Standard Ebooks for {q:?} …");
        }
        match self.section {
            ModelSection::EbookCatalogs | ModelSection::FreeBooks if !self.query.trim().is_empty() => {
                "No books match. Enter searches Gutenberg and Standard Ebooks.".to_string()
            }
            _ if self.filtering() || self.offline_only => "No books match. Esc clears.".to_string(),
            ModelSection::YourBooks => "No books yet. Tab shows free books; / and a URL opens any book.".to_string(),
            ModelSection::YourReference => "No man pages or info manuals found.".to_string(),
            ModelSection::ApiDocs => "No API docs: DevDocs can't be reached (offline?)".to_string(),
            ModelSection::YourFeeds => {
                "No feeds yet. Open one with / and its address, or add a [[feed]] entry to your library.toml."
                    .to_string()
            }
            _ => "No books in the list.".to_string(),
        }
    }

    fn draw_grid(
        &mut self,
        buf: &mut Buffer,
        theme: &Theme,
        area: Rect,
        visible: &[usize],
        g: Grid,
        items: &[super::Item],
    ) {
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
