use super::*;

impl App {
    // ---------------------------------------------------------------- mouse

    pub(crate) fn on_mouse(&mut self, m: MouseEvent) {
        // Any mouse action that changes the cursor clears the sentence hint.
        self.sentence = None;
        let (x, y) = (m.column, m.row);
        let inside =
            |r: Option<Rect>| r.is_some_and(|r| x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height);
        // Tab bar clicks (before popups, so you can always navigate tabs)
        if let MouseEventKind::Down(MouseButton::Left) = m.kind {
            if let Some(tab_r) = self.geo.tab_bar {
                if y == tab_r.y {
                    for &(x0, x1, tab) in &self.geo.tab_hits.clone() {
                        if x >= x0 && x < x1 {
                            self.goto_tab(tab);
                            return;
                        }
                    }
                }
            }
        }
        // Popups and pickers first
        if matches!(self.mode, Mode::Library(_)) {
            if let Mode::Library(mut lib) = std::mem::replace(&mut self.mode, Mode::Normal) {
                let out = lib.mouse(m);
                self.library_outcome(lib, out);
            }
            return;
        }
        match &mut self.mode {
            Mode::Popup(p) => {
                match m.kind {
                    MouseEventKind::ScrollDown => p.scroll = (p.scroll + 3).min(p.layout.lines.len().saturating_sub(1)),
                    MouseEventKind::ScrollUp => p.scroll = p.scroll.saturating_sub(3),
                    MouseEventKind::Down(MouseButton::Left) => self.mode = Mode::Normal,
                    _ => {}
                }
                return;
            }
            Mode::Help { scroll } => {
                match m.kind {
                    MouseEventKind::ScrollDown => *scroll += 3,
                    MouseEventKind::ScrollUp => *scroll = scroll.saturating_sub(3),
                    MouseEventKind::Down(_) => self.mode = Mode::Normal,
                    _ => {}
                }
                return;
            }
            Mode::Picker(p) => {
                match m.kind {
                    MouseEventKind::ScrollDown => p.selected = (p.selected + 1).min(p.items.len().saturating_sub(1)),
                    MouseEventKind::ScrollUp => p.selected = p.selected.saturating_sub(1),
                    MouseEventKind::Down(MouseButton::Left) => {
                        let r = picker_rect(&self.geo, p);
                        let in_box = x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height;
                        if let Some(scope) = scope_at_click(&self.geo, p, x, y) {
                            self.switch_scope(scope);
                        } else if let Some(row) = picker_row_at(&self.geo, p, y) {
                            let vis = Self::filtered_items(p);
                            if let Some(i) = vis.get(row) {
                                let a = p.items[*i].action.clone();
                                self.pick(a);
                            }
                        } else if !in_box {
                            // Outside the box: it closes (a click anywhere
                            // else in it, between scopes or on the input,
                            // does nothing)
                            self.mode = Mode::Normal;
                        }
                    }
                    _ => {}
                }
                return;
            }
            Mode::Dialog(d) => {
                if let MouseEventKind::Down(MouseButton::Left) = m.kind {
                    if let Some(i) = dialog_option_at(&self.geo, d, y) {
                        let a = d.options[i].1.clone();
                        self.pick(a);
                    }
                }
                return;
            }
            Mode::Image { .. } | Mode::Hints(_) => {
                if let MouseEventKind::Down(_) = m.kind {
                    self.mode = Mode::Normal;
                    self.needs_clear = true;
                }
                return;
            }
            _ => {}
        }
        // Dragging borders
        if let Some(d) = self.drag {
            match m.kind {
                MouseEventKind::Drag(MouseButton::Left) => {
                    match d {
                        Drag::SidebarBorder => {
                            self.outline.width = x.saturating_sub(self.geo.frame.x).clamp(16, self.geo.frame.width / 2);
                            self.state.sidebar_width = Some(self.outline.width);
                        }
                        Drag::TermBorder => {
                            if let Some(t) = self.geo.term {
                                let right = t.height == self.geo.main.height;
                                let frame = self.geo.frame;
                                self.term_ratio = if right {
                                    1.0 - (x.saturating_sub(self.geo.main.x) as f32
                                        / (self.geo.main.width + t.width) as f32)
                                } else {
                                    1.0 - (y.saturating_sub(frame.y) as f32 / (frame.height.saturating_sub(1)) as f32)
                                }
                                .clamp(0.15, 0.85);
                            }
                        }
                        Drag::Scrollbar => self.scrollbar_jump(y),
                        Drag::SidebarThumb { grab } => self.sidebar_thumb_to(y.saturating_sub(grab)),
                        Drag::Select { anchor } => {
                            if y < self.geo.text.y {
                                self.scroll_by(-1);
                            } else if y >= self.geo.text.y + self.geo.text.height {
                                self.scroll_by(1);
                            }
                            let line = self.line_at_y(y);
                            self.cursor = line;
                            self.clamp();
                            if line != anchor {
                                self.mode = Mode::Visual { anchor };
                            }
                        }
                    }
                    self.layout_dirty |= matches!(d, Drag::SidebarBorder | Drag::TermBorder);
                    return;
                }
                MouseEventKind::Up(_) => {
                    self.drag = None;
                    if let (Drag::Select { anchor }, Mode::Visual { .. }) = (d, &self.mode) {
                        let t = self.lines_text(anchor, self.cursor);
                        self.copy(&t, "selection");
                        self.mode = Mode::Normal;
                    }
                    return;
                }
                _ => {}
            }
        }
        if let Some(t) = self.geo.term {
            let border =
                if t.height == self.geo.main.height { x + 1 == t.x || x == t.x } else { y + 1 == t.y || y == t.y };
            if border
                && matches!(m.kind, MouseEventKind::Down(MouseButton::Left))
                && !inside(Some(Rect {
                    x: t.x + 1,
                    y: t.y + 1,
                    width: t.width.saturating_sub(2),
                    height: t.height.saturating_sub(2),
                }))
            {
                self.drag = Some(Drag::TermBorder);
                return;
            }
            if inside(Some(t)) {
                match m.kind {
                    MouseEventKind::Down(_) => self.focus = Focus::Terminal,
                    k @ (MouseEventKind::ScrollUp | MouseEventKind::ScrollDown) => {
                        if let Some(tp) = self.term.as_mut() {
                            tp.mouse(k);
                        }
                    }
                    _ => {}
                }
                return;
            }
        }
        if let Some(s) = self.geo.sidebar {
            // The border: its scrollbar's thumb scrolls the outline, the
            // rest of it changes the outline's width.
            // With Shift, a drag anywhere on the border (thumb included) resizes.
            let shift = m.modifiers.contains(KeyModifiers::SHIFT);
            if x == s.x + s.width - 1 && matches!(m.kind, MouseEventKind::Down(MouseButton::Left)) {
                if !self.geo.sidebar_overlay {
                    if shift {
                        // Shift: resize regardless of whether we're on the thumb
                        self.drag = Some(Drag::SidebarBorder);
                        return;
                    }
                    if let Some((top, _)) = self.sidebar_thumb().filter(|&(top, len)| y >= top && y < top + len) {
                        self.drag = Some(Drag::SidebarThumb { grab: y - top });
                    } else {
                        self.drag = Some(Drag::SidebarBorder);
                    }
                    return;
                }
                // Overlay mode: only thumb-scroll, no resize
                if let Some((top, _)) = self.sidebar_thumb().filter(|&(top, len)| y >= top && y < top + len) {
                    self.drag = Some(Drag::SidebarThumb { grab: y - top });
                    return;
                }
            }
            if inside(Some(s)) {
                match m.kind {
                    MouseEventKind::ScrollDown => {
                        self.outline.scroll_by(3);
                    }
                    MouseEventKind::ScrollUp => {
                        self.outline.scroll_by(-3);
                    }
                    MouseEventKind::Down(MouseButton::Left) => {
                        let row = (y - s.y) as usize;
                        let item_start_row = 1 + self.outline.chips as usize;
                        if row == 1 && self.outline.chips {
                            // Click on the chips row: open the outline-kinds picker
                            self.open_outline_kinds_picker();
                        } else if row >= item_start_row {
                            // A pinned entry at the top, or the row under it
                            let r = row - item_start_row;
                            let pinned = self.outline.sticky.get(r).copied();
                            let row = r + self.outline.scroll_offset();
                            if let Some(i) = pinned.or_else(|| self.outline.item_at_row(row)) {
                                self.outline.select(i);
                                self.focus = Focus::Sidebar;
                                // Clicking on the fold indicator column (▸/▾):
                                // guide is 2*depth chars starting at s.x; fold char follows.
                                let d = self.outline.items[i].depth as u16;
                                let fold_col = s.x + 2 * d;
                                let (is_group, is_comment) = {
                                    let it = &self.outline.items[i];
                                    (it.is_group(), it.is_comment())
                                };
                                if is_group && x == fold_col {
                                    // Click on ▸/▾: toggle the group
                                    self.outline.toggle_node_open(i);
                                    if is_comment {
                                        self.rebuild_comment_sidebar_keep_selection();
                                    }
                                } else {
                                    // A click on the title: as Enter, go there
                                    self.open_outline_item(i);
                                }
                            }
                        }
                    }
                    _ => {}
                }
                return;
            }
        }
        if let Some(sb) = self.geo.scrollbar {
            // The scrollbar column and one column to its left (outside the text area)
            // both count as a click on the scrollbar, to make it easier to grab.
            let near_sb = y >= sb.y
                && y < sb.y + sb.height
                && (x == sb.x || (x + 1 == sb.x && x >= self.geo.text.x + self.geo.text.width));
            if near_sb {
                if let MouseEventKind::Down(MouseButton::Left) = m.kind {
                    self.drag = Some(Drag::Scrollbar);
                    self.scrollbar_jump(y);
                    return;
                }
            }
        }
        // Shift and the wheel: sideways, like the wheel's own sideways
        let shift = m.modifiers.contains(KeyModifiers::SHIFT);
        if shift && matches!(m.kind, MouseEventKind::ScrollDown | MouseEventKind::ScrollUp) {
            if y >= self.geo.text.y && y < self.geo.text.y + self.geo.text.height {
                let line = self.line_at_y(y);
                self.scroll_block(line, if m.kind == MouseEventKind::ScrollDown { 4 } else { -4 });
            }
            return;
        }
        match m.kind {
            MouseEventKind::ScrollDown => {
                self.scroll_by(3);
                if self.focus == Focus::Terminal {
                    self.focus = Focus::Text;
                }
            }
            MouseEventKind::ScrollUp => self.scroll_by(-3),
            // Sideways: only the block under the mouse, if it's wider
            MouseEventKind::ScrollRight | MouseEventKind::ScrollLeft => {
                if y >= self.geo.text.y && y < self.geo.text.y + self.geo.text.height {
                    let line = self.line_at_y(y);
                    let d = if m.kind == MouseEventKind::ScrollRight { 4 } else { -4 };
                    self.scroll_block(line, d);
                }
            }
            MouseEventKind::Down(MouseButton::Left) => {
                self.focus = Focus::Text;
                if matches!(self.mode, Mode::Visual { .. }) {
                    self.mode = Mode::Normal;
                }
                if y < self.geo.text.y || y >= self.geo.text.y + self.geo.text.height {
                    return;
                }
                // A click on the sticky line goes to the clicked heading part.
                if y == self.geo.text.y && self.geo.sticky_active {
                    let rel_x = x.saturating_sub(self.geo.text.x);
                    let hits = self.geo.sticky_hits.clone();
                    for (x0, x1, anchor) in &hits {
                        if rel_x >= *x0 && rel_x < *x1 {
                            let page = self.page.href.clone();
                            self.push_jump();
                            self.goto(&page, anchor.as_deref(), false);
                            return;
                        }
                    }
                    return;
                }
                let line = self.line_at_y(y);
                // A link?
                if let Some(sl) = self.screen_links.iter().find(|s| s.y == y && x >= s.x0 && x < s.x1).cloned() {
                    self.cursor = line;
                    self.clamp();
                    let link = self.page.links[sl.link].clone();
                    self.follow(&link);
                    return;
                }
                // A button?
                let col = self.col_at(line, x);
                if let Some(b) = self
                    .layout
                    .buttons
                    .iter()
                    .find(|b| b.line == line && col >= b.col && col < b.col + b.width)
                    .cloned()
                {
                    self.cursor = line;
                    match b.action {
                        ButtonAction::Copy => {
                            let (text, what) = self.target_text(b.target, 'c');
                            self.copy(&text, what);
                        }
                        ButtonAction::Send => self.send_target(b.target, false),
                        ButtonAction::Toggle => {
                            let unit = self.layout.targets[b.target].unit;
                            self.toggle_unit(unit);
                        }
                    }
                    return;
                }
                self.cursor = line;
                self.clamp();
                // Click on a comment author line (or its fold marker) folds/unfolds it.
                if let Some(hidx) = self.layout.lines.get(line).and_then(|l| l.heading) {
                    if let crate::layout::HeadingKind::Comment { id } = &self.layout.headings[hidx].kind {
                        let id = id.clone();
                        self.fold_comment_id(&id, None);
                        return;
                    }
                }
                if let Some(t) = self.layout.target_at(line) {
                    match self.layout.targets[t].kind {
                        TargetKind::Heading | TargetKind::Callout { .. } | TargetKind::Table { foldable: true, .. } => {
                            if self.layout.targets[t].start == line {
                                self.fold_at_cursor(None);
                                return;
                            }
                        }
                        TargetKind::Figure { .. } if self.layout.lines[line].image.is_some() => {
                            self.open_at_cursor();
                            return;
                        }
                        _ => {}
                    }
                }
                self.drag = Some(Drag::Select { anchor: line });
            }
            MouseEventKind::Down(MouseButton::Right) => {
                // Right click: copy the block under the mouse
                let line = self.line_at_y(y);
                if let Some(t) = self.layout.target_at(line) {
                    let (text, what) = self.target_text(t, 'c');
                    self.copy(&text, what);
                }
            }
            MouseEventKind::Down(MouseButton::Middle) => {
                let line = self.line_at_y(y);
                self.cursor = line;
                self.peek();
            }
            _ => {}
        }
    }

    /// The outline's scrollbar thumb (on its border), when the outline is
    /// longer than it has room for: (first row on the screen, rows)
    pub fn sidebar_thumb(&self) -> Option<(u16, u16)> {
        let s = self.geo.sidebar?;
        self.outline.thumb(s)
    }

    /// Drag the outline's thumb so its top is at `top` (a screen row)
    pub(crate) fn sidebar_thumb_to(&mut self, top: u16) {
        let (Some(s), Some((_, thumb))) = (self.geo.sidebar, self.sidebar_thumb()) else { return };
        let chips = self.outline.chips as u16;
        let (n, h) = (self.outline.row_count(), s.height.saturating_sub(1 + chips) as usize);
        let room = h.saturating_sub(thumb as usize).max(1);
        let pos = (top.saturating_sub(s.y + 1 + chips) as usize).min(room);
        self.outline.set_scroll(((pos as f32 / room as f32) * (n - h) as f32).round() as usize);
    }

    pub(crate) fn scrollbar_jump(&mut self, y: u16) {
        let Some(sb) = self.geo.scrollbar else { return };
        let frac = (y.saturating_sub(sb.y)) as f32 / (sb.height.max(1) as f32);
        let n = self.layout.lines.len();
        let h = self.view_h();
        self.top = ((n.saturating_sub(h)) as f32 * frac).round() as usize;
        self.cursor = self.cursor.clamp(self.top, (self.top + h).saturating_sub(1));
        self.clamp();
    }

    pub(crate) fn line_at_y(&self, y: u16) -> usize {
        let y = y.clamp(self.geo.text.y, self.geo.text.y + self.geo.text.height.saturating_sub(1));
        (self.top + (y - self.geo.text.y) as usize).min(self.layout.lines.len().saturating_sub(1))
    }

    /// The column within a line's logical text for a screen x
    pub(crate) fn col_at(&self, line: usize, x: u16) -> usize {
        let rel = x.saturating_sub(self.geo.text.x) as usize;
        match self.layout.lines.get(line) {
            Some(l) if l.nowrap && rel >= l.prefix_w => rel + self.hscroll_of(line),
            _ => rel,
        }
    }

    pub fn save_state(&mut self) {
        let here = self.location_of(self.cursor);
        let key = self.book.source.key();
        self.state.books.entry(key).or_default().at = Some(here);
        self.state.mark_dirty();
    }
}

/// Which search scope (if any) the user clicked.  The scope row is the first
/// inner row of a Search picker; the x positions mirror `draw_picker`.
pub(crate) fn scope_at_click(geo: &Geo, p: &Picker, mx: u16, my: u16) -> Option<crate::app::search_picker::Scope> {
    use crate::app::search_picker::Scope;
    use unicode_width::UnicodeWidthStr;
    if !matches!(p.kind, PickerKind::Search { .. }) {
        return None;
    }
    let area = picker_rect(geo, p);
    // The scope row is the first inner row: area.y + 1 (border above it).
    if area.height < 2 || my != area.y + 1 {
        return None;
    }
    let scopes = Scope::enabled_scopes();
    // Drawing starts at inner.x + 1 = area.x + 2
    let mut sx = area.x + 2;
    for (i, s) in scopes.iter().enumerate() {
        if i > 0 {
            sx += 3; // " · "
        }
        let lw = s.label().width() as u16;
        // The name, and the space before and after it (only the · between
        // two is neither's)
        if mx + 1 >= sx && mx <= sx + lw {
            return Some(*s);
        }
        sx = sx.saturating_add(lw);
        if sx >= area.x + area.width {
            break;
        }
    }
    None
}

fn picker_row_at(geo: &Geo, p: &Picker, y: u16) -> Option<usize> {
    let r = picker_rect(geo, p);
    // For Search: border, scope row, input line, separator = 4 rows before items
    // For other pickers: border, input line, separator = 3 rows before items
    let is_search = matches!(p.kind, PickerKind::Search { .. });
    let header = if is_search { 4 } else { 3 };
    let first = r.y + header;
    let rows = r.height.saturating_sub(header + 1) as usize;
    if y >= first && ((y - first) as usize) < rows {
        let per = if is_search { 2 } else { 1 };
        return Some(p.scroll + (y - first) as usize / per);
    }
    None
}

fn dialog_option_at(geo: &Geo, d: &Dialog, y: u16) -> Option<usize> {
    let r = dialog_rect(geo, d);
    let first = r.y + 1 + d.lines.len() as u16 + 1;
    if y >= first && ((y - first) as usize) < d.options.len() {
        return Some((y - first) as usize);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::search_picker::Scope;

    /// A click on the scope row of a Search picker returns the clicked scope;
    /// a click outside it (wrong row, wrong column) returns None.
    #[test]
    fn scope_at_click_returns_the_right_scope() {
        // Build a minimal Geo with a 120x40 frame
        let geo = Geo { frame: ratatui::layout::Rect::new(0, 0, 120, 40), ..Default::default() };

        let p = Picker {
            kind: PickerKind::Search { scope: Scope::Book },
            title: "Search".to_string(),
            input: String::new(),
            items: Vec::new(),
            selected: 0,
            scroll: 0,
        };

        // For a 120x40 frame, picker_rect gives:
        //   w = (116).clamp(20, 110) = 110
        //   h = (36).clamp(6, 30)   = 30
        //   x = 0 + (120 - 110) / 2 = 5
        //   y = 0 + (40 - 30) / 3   = 3
        let area = picker_rect(&geo, &p);
        let scope_row = area.y + 1; // first inner row

        // The first four scopes are always Section, Page, Book, Library.
        // Drawing starts at area.x + 2.
        // Section (7) · Page (4) · Book (4) · …
        let x_section = area.x + 2;
        let x_page = x_section + 7 + 3; // "Section" + " · "
        let x_book = x_page + 4 + 3; // "Page"    + " · "

        // Click on "Section" (first scope)
        assert_eq!(scope_at_click(&geo, &p, x_section, scope_row), Some(Scope::Section));
        // Click at the last char of "Section"
        assert_eq!(scope_at_click(&geo, &p, x_section + 6, scope_row), Some(Scope::Section));
        // Click on "Book" (third scope)
        assert_eq!(scope_at_click(&geo, &p, x_book, scope_row), Some(Scope::Book));

        // Click before the scope row (wrong row) → None
        assert_eq!(scope_at_click(&geo, &p, x_section, scope_row + 1), None);
        // Click in the left margin (before area.x + 2) → None
        assert_eq!(scope_at_click(&geo, &p, area.x, scope_row), None);

        // A non-Search picker → None
        let chapters = Picker {
            kind: PickerKind::Chapters,
            title: "Chapters".to_string(),
            input: String::new(),
            items: Vec::new(),
            selected: 0,
            scroll: 0,
        };
        assert_eq!(scope_at_click(&geo, &chapters, x_section, scope_row), None);
    }
}
