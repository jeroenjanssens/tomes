use super::*;

impl App {
    // ---------------------------------------------------------------- tab bar

    /// Whether the tab bar should be shown for the given frame height.
    /// Used by `compute_geo` (before `self.geo` is updated) and by callers
    /// that already have the current frame (which is `self.geo.frame` at draw time).
    pub fn tab_bar_visible_for(&self, frame: Rect) -> bool {
        match self.config.tabs.as_str() {
            "always" => true,
            "never" => false,
            _ => frame.height >= 24, // "auto"
        }
    }

    /// Whether the tab bar is visible right now (uses the current geometry).
    /// Zen mode (T.2) will use this to hide the bar.
    #[allow(dead_code)]
    pub fn tab_bar_visible(&self) -> bool {
        self.geo.tab_bar.is_some()
    }

    // ---------------------------------------------------------------- geometry

    /// Whether Zen mode needs the status line right now (search/command input is
    /// active, or there is an active toast).
    pub fn zen_needs_status(&self) -> bool {
        if matches!(self.mode, Mode::Search { .. } | Mode::Command { .. } | Mode::Hints(_) | Mode::Mark { .. }) {
            return true;
        }
        // Show for active toasts
        if let Some((_, at)) = &self.toast {
            if at.elapsed() < std::time::Duration::from_millis(3500) {
                return true;
            }
        }
        false
    }

    /// The effective cursor kind: in Zen mode, uses `config.zen.cursor`.
    pub fn effective_cursor(&self) -> crate::config::CursorKind {
        if self.zen {
            self.config.zen.cursor
        } else {
            self.config.cursor
        }
    }

    /// The effective focus kind: in Zen mode, uses `config.zen.focus`.
    pub fn effective_focus(&self) -> crate::config::FocusKind {
        if self.zen {
            self.config.zen.focus
        } else {
            self.config.focus
        }
    }

    pub fn compute_geo(&mut self, frame: Rect) {
        let zen = self.zen;
        let zen_cfg_tabs = self.config.zen.tabs;
        let zen_cfg_status = self.config.zen.status;
        let zen_cfg_outline = self.config.zen.outline;
        let zen_cfg_scrollbar = self.config.zen.scrollbar;
        // Zen mode hides the tab bar unless [zen] tabs = true.
        let show_tabs = if zen { zen_cfg_tabs } else { self.tab_bar_visible_for(frame) };
        // Zen mode hides the status line unless [zen] status = true or input needs it.
        let needs_status = self.zen_needs_status();
        let show_status = if zen { zen_cfg_status || needs_status } else { true };
        let address_h = if self.config.address_bar && !zen { 1u16 } else { 0 };
        let tab_h = if show_tabs { 1u16 } else { 0 };
        let status_h = if show_status { 1u16 } else { 0 };
        let mut g = Geo { frame, ..Default::default() };
        if show_tabs {
            g.tab_bar = Some(Rect { x: frame.x, y: frame.y, width: frame.width, height: 1 });
        }
        if show_status {
            let status =
                Rect { x: frame.x, y: frame.y + frame.height.saturating_sub(1), width: frame.width, height: 1 };
            g.status = status;
        }
        if address_h > 0 {
            g.address_bar = Some(Rect { x: frame.x, y: frame.y + tab_h, width: frame.width, height: 1 });
        }
        let top_h = tab_h + address_h;
        let mut body = Rect { y: frame.y + top_h, height: frame.height.saturating_sub(status_h + top_h), ..frame };
        // Sidebar: beside the text if there's room, unless Zen hides it.
        let show_sidebar = if zen { zen_cfg_outline } else { true };
        if show_sidebar && self.outline.is_visible() {
            let w = self.outline.width.min(frame.width.saturating_sub(20)).max(16);
            if frame.width >= 100 {
                g.sidebar = Some(Rect { x: body.x, y: body.y, width: w, height: body.height });
                body.x += w;
                body.width -= w;
            } else if self.focus == Focus::Sidebar {
                g.sidebar = Some(Rect { x: body.x, y: body.y, width: w.min(body.width), height: body.height });
                g.sidebar_overlay = true;
            }
        }
        if self.term_visible && self.term.is_some() {
            let right = match self.config.terminal_position.as_str() {
                "right" => true,
                "bottom" => false,
                _ => body.width >= 170,
            };
            if right {
                let w = ((body.width as f32) * self.term_ratio).round() as u16;
                let w = w.clamp(20, body.width.saturating_sub(40).max(20));
                g.term = Some(Rect { x: body.x + body.width - w, y: body.y, width: w, height: body.height });
                body.width -= w;
            } else {
                let h = ((body.height as f32) * self.term_ratio).round() as u16;
                let h = h.clamp(5, body.height.saturating_sub(6).max(5));
                g.term = Some(Rect { x: body.x, y: body.y + body.height - h, width: body.width, height: h });
                body.height -= h;
            }
        }
        g.main = body;
        // Text uses `config.width` (centered), or the full body width when
        // the terminal is too narrow.  Zen mode keeps the same logic.
        let avail = body.width.saturating_sub(4) as usize;
        let text_w = self.config.width.min(avail).max(20.min(avail)) as u16;
        let mut x = body.x + (body.width.saturating_sub(text_w + 1)) / 2;
        let mut text_w = text_w;
        // Line numbers: in the margin left of the text when it has room,
        // else taken from the text
        if self.config.line_numbers != crate::config::LineNumbers::Off {
            let digits = self.layout.lines.len().max(1000).to_string().len() as u16;
            // The digits, and two spaces before the text
            let gw = digits + 2;
            if x < body.x + gw {
                let take = body.x + gw - x;
                text_w = text_w.saturating_sub(take).max(10);
                x = body.x + gw;
            }
            g.gutter = Some(Rect { x: x - gw, y: body.y, width: gw, height: body.height });
        }
        g.text = Rect { x, y: body.y, width: text_w, height: body.height };
        // Scrollbar: hidden in Zen unless [zen] scrollbar = true.
        let show_scrollbar = if zen { zen_cfg_scrollbar } else { true };
        if show_scrollbar && body.width > 2 {
            g.scrollbar = Some(Rect { x: body.x + body.width - 1, y: body.y, width: 1, height: body.height });
        }
        if text_w as usize != self.width {
            self.width = text_w as usize;
            self.layout_dirty = true;
        }
        self.geo = g;
    }

    pub fn view_h(&self) -> usize {
        (self.geo.text.height as usize).max(1)
    }

    // ---------------------------------------------------------------- layout

    pub fn ensure_layout(&mut self) {
        if !self.layout_dirty {
            return;
        }
        // The sentence hint is for the old layout; always clear it on rebuild.
        self.sentence = None;
        let keep_top = self.location_of(self.top);
        let keep_cursor = self.location_of(self.cursor);
        let empty = HashSet::new();
        let empty_str = HashSet::new();
        let folded = self.folded.get(&self.page.href).unwrap_or(&empty);
        let folded_comments = self.folded_comments.get(&self.page.href).unwrap_or(&empty_str);
        let toggled = self.toggled.get(&self.page.href).unwrap_or(&empty);
        let images = &self.images;
        let size = |s: &str| images.dims(s);
        // Display math as images, with a protocol that shows real pixels
        let math_on = cfg!(feature = "math")
            && self.images_on
            && self
                .images
                .picker
                .as_ref()
                .is_some_and(|p| !matches!(p.protocol_type(), ratatui_image::picker::ProtocolType::Halfblocks));
        let sixel = self
            .images
            .picker
            .as_ref()
            .is_some_and(|p| matches!(p.protocol_type(), ratatui_image::picker::ProtocolType::Sixel));
        let cell = self.images.picker.as_ref().map(|p| (p.font_size().width, p.font_size().height)).unwrap_or((10, 20));
        let (fg, bg) = (self.theme.text_rgb(), self.theme.bg_rgb());
        // Sixel has no transparency: the formula gets the background
        let math_src = move |tex: &str| crate::images::math_src(tex, fg, sixel.then_some(bg), cell);
        let opts = Options {
            width: self.width.max(20),
            folded,
            folded_comments,
            toggled,
            fold_output_after: self.config.fold_output_after,
            fold_tables: true,
            images: self.images_on,
            image_size: &size,
            cell_aspect: images.cell_aspect(),
            max_image_rows: self.config.max_image_rows.min(self.view_h().saturating_sub(2)).max(4),
            buttons: self.config.code_header,
            theme: &self.theme,
            math: if math_on { Some(&math_src) } else { None },
            cell_px: cell,
            unicode_math: true,
            page_dir: self.page.dir,
            bidi: self.config.bidi,
        };
        let had = !self.layout.lines.is_empty() && self.layout.width > 0;
        self.layout = layout::layout(&self.page, &opts);
        self.layout_dirty = false;
        // Invalidate the comment sidebar cache on any layout change
        self.outline.clear_comment();
        // The formulas that aren't drawn yet: they show as TeX until they are
        for src in self.layout.math.clone() {
            self.images.request(&src, &self.tx, Msg::Image);
        }
        if had {
            self.top = self.line_of(&keep_top);
            self.cursor = self.line_of(&keep_cursor);
        }
        self.refresh_search();
        self.clamp();
        self.build_sidebar();
    }

    pub fn location_of(&self, line: usize) -> Location {
        let l = self.layout.lines.get(line.min(self.layout.lines.len().saturating_sub(1)));
        match l {
            Some(l) => {
                let first = self.layout.units.get(&l.unit).copied().unwrap_or(line);
                Location { page: self.page.href.clone(), unit: l.unit, offset: line.saturating_sub(first) }
            }
            None => Location { page: self.page.href.clone(), unit: 0, offset: 0 },
        }
    }

    pub fn line_of(&self, loc: &Location) -> usize {
        if let Some(first) = self.layout.units.get(&loc.unit) {
            let mut l = *first;
            let mut n = 0;
            while n < loc.offset && l + 1 < self.layout.lines.len() && self.layout.lines[l + 1].unit == loc.unit {
                l += 1;
                n += 1;
            }
            return l;
        }
        // The unit is folded away: find the nearest earlier one
        let mut best = 0;
        for (u, line) in &self.layout.units {
            if *u <= loc.unit && *line >= best {
                best = *line;
            }
        }
        best
    }

    pub fn clamp(&mut self) {
        let n = self.layout.lines.len();
        if n == 0 {
            self.cursor = 0;
            self.top = 0;
            return;
        }
        self.cursor = self.cursor.min(n - 1);
        let h = self.view_h();
        let so = self.config.scrolloff.min(h.saturating_sub(1) / 2);
        if self.cursor < self.top + so {
            self.top = self.cursor.saturating_sub(so);
        }
        if self.cursor + so >= self.top + h {
            self.top = (self.cursor + so + 1).saturating_sub(h);
        }
        self.top = self.top.min(n.saturating_sub(h));
    }

    /// Scroll the view; the cursor stays on screen
    pub(crate) fn scroll_by(&mut self, delta: isize) {
        let n = self.layout.lines.len();
        let h = self.view_h();
        let max_top = n.saturating_sub(h);
        let new_top = (self.top as isize + delta).clamp(0, max_top as isize) as usize;
        self.top = new_top;
        let so = self.config.scrolloff.min(h.saturating_sub(1) / 2);
        if self.cursor < self.top + so {
            self.cursor = (self.top + so).min(n.saturating_sub(1));
        }
        if self.cursor + so >= self.top + h {
            self.cursor = (self.top + h).saturating_sub(so + 1);
        }
        if self.top == 0 && delta < 0 {
            self.cursor = self.cursor.min(self.top + h.saturating_sub(1));
        }
        self.last_scroll = Instant::now();
    }

    pub(crate) fn move_cursor(&mut self, delta: isize) {
        let n = self.layout.lines.len() as isize;
        self.cursor = (self.cursor as isize + delta).clamp(0, (n - 1).max(0)) as usize;
        self.clamp();
        self.last_scroll = Instant::now();
    }

    pub(crate) fn page_move(&mut self, delta: isize) {
        let before = self.top;
        if self.config.smooth_scroll {
            self.scroll_by(delta);
            self.move_cursor(delta);
            let after = self.top;
            self.top = before;
            self.anim = Some((before, after, Instant::now()));
        } else {
            self.scroll_by(delta);
            let h = self.view_h() as isize;
            if delta.abs() < h {
                self.move_cursor(delta);
            }
        }
    }

    pub fn tick_anim(&mut self) -> bool {
        if let Some((from, to, start)) = self.anim {
            let t = start.elapsed().as_secs_f32() / 0.12;
            if t >= 1.0 {
                self.top = to;
                self.anim = None;
            } else {
                let e = 1.0 - (1.0 - t).powi(3);
                self.top = (from as f32 + (to as f32 - from as f32) * e).round() as usize;
            }
            return true;
        }
        false
    }
}
