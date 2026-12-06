use super::*;

impl App {
    // ---------------------------------------------------------------- popups

    pub(crate) fn popup_width(&self) -> usize {
        (self.geo.main.width as usize).saturating_sub(8).clamp(30, 76)
    }

    pub(crate) fn popup_layout(&self, page: &Page, width: usize) -> Layout {
        let none = HashSet::new();
        let size = |_: &str| None;
        let none_str: HashSet<String> = HashSet::new();
        let opts = Options {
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
            theme: &self.theme,
            math: None,
            cell_px: (10, 20),
            unicode_math: true,
            page_dir: page.dir,
            bidi: self.config.bidi,
        };
        layout::layout(page, &opts)
    }

    pub fn show_footnote(&mut self, id: &str) {
        let Some(f) = self.page.footnotes.iter().find(|f| f.id == id).cloned() else {
            self.toast(format!("Footnote {id} not found"));
            return;
        };
        let page = Page {
            href: self.page.href.clone(),
            title: String::new(),
            blocks: f.blocks.clone(),
            footnotes: Vec::new(),
            links: self.page.links.clone(),
            palettes: Vec::new(),
            macros: self.page.macros.clone(),
            dir: self.page.dir,
        };
        let w = self.popup_width();
        let mut lay = self.popup_layout(&page, w);
        trim_layout(&mut lay);
        self.mode = Mode::Popup(Box::new(Popup {
            title: format!(" Footnote {} ", f.label),
            layout: lay,
            page: Arc::new(page),
            scroll: 0,
            hscroll: 0,
            goto: Some((self.page.href.clone(), Some(f.id.clone()))),
            wide: false,
        }));
    }

    pub(crate) fn peek_link(&mut self, link: &Link) {
        match &link.target {
            Target::Footnote(id) => self.show_footnote(&id.clone()),
            Target::Internal { page, anchor } => {
                let Some(p) = self.book.page(page) else { return };
                let w = self.popup_width();
                let lay = self.popup_layout(&p, w);
                let start = anchor.as_ref().and_then(|a| lay.anchors.get(a).copied()).unwrap_or(0);
                let end = (start + 14).min(lay.lines.len());
                let mut sub = Layout { width: lay.width, ..Default::default() };
                sub.lines = lay.lines[start..end].to_vec();
                for l in &mut sub.lines {
                    l.target = None;
                    l.image = None;
                    l.heading = None;
                }
                trim_layout(&mut sub);
                let title = format!(" {} ", self.book.label(page));
                self.mode = Mode::Popup(Box::new(Popup {
                    title,
                    layout: sub,
                    page: p,
                    scroll: 0,
                    hscroll: 0,
                    goto: Some((page.clone(), anchor.clone())),
                    wide: false,
                }));
            }
            Target::External(u) | Target::File(u) => self.toast(u.clone()),
        }
    }

    pub(crate) fn links_on_line(&self, line: usize) -> Vec<usize> {
        let mut v = Vec::new();
        if let Some(l) = self.layout.lines.get(line) {
            for s in &l.segs {
                if let Some(k) = s.link {
                    if !v.contains(&k) {
                        v.push(k);
                    }
                }
            }
        }
        v
    }

    pub(crate) fn peek(&mut self) {
        let link = match self.selected_link {
            Some((line, l)) if line >= self.top && line < self.top + self.view_h() => Some(l),
            _ => {
                let ls = self.links_on_line(self.cursor);
                ls.iter()
                    .copied()
                    .find(|l| matches!(self.page.links[*l].target, Target::Footnote(_)))
                    .or_else(|| {
                        ls.iter().copied().find(|l| matches!(self.page.links[*l].target, Target::Internal { .. }))
                    })
                    .or(ls.first().copied())
            }
        };
        match link {
            Some(l) => {
                let link = self.page.links[l].clone();
                self.peek_link(&link);
            }
            None => self.toast("No footnote or reference on this line"),
        }
    }

    pub(crate) fn open_at_cursor(&mut self) {
        if let Some((line, l)) = self.selected_link {
            if line >= self.top && line < self.top + self.view_h() {
                let link = self.page.links[l].clone();
                self.follow(&link);
                return;
            }
        }
        if let Some(t) = self.target_at_cursor() {
            match self.layout.targets[t].kind.clone() {
                TargetKind::Figure { src, .. } => {
                    if self.images.enabled() {
                        self.images.request(&src, &self.tx, Msg::Image);
                        self.mode = Mode::Image { src };
                    } else {
                        self.open_file(&src);
                    }
                    return;
                }
                TargetKind::Table { foldable: true, default_folded, .. } => {
                    // If the table is currently folded, Enter opens it
                    let unit = self.layout.targets[t].unit;
                    let is_toggled = self.toggled.get(&self.page.href).is_some_and(|s| s.contains(&unit));
                    if default_folded ^ is_toggled {
                        self.fold_at_cursor(None);
                        return;
                    }
                    self.show_table(t);
                    return;
                }
                TargetKind::Table { .. } => {
                    self.show_table(t);
                    return;
                }
                TargetKind::Math { src: Some(src), .. } if self.images.decoded(&src).is_some() => {
                    self.mode = Mode::Image { src };
                    return;
                }
                TargetKind::Callout { .. }
                | TargetKind::Heading
                | TargetKind::Term { foldable: true, .. }
                | TargetKind::Code { foldable: true, .. } => {
                    let links = self.links_on_line(self.cursor);
                    if links.is_empty() {
                        self.fold_at_cursor(None);
                        return;
                    }
                }
                _ => {}
            }
        }
        let links = self.links_on_line(self.cursor);
        match links.len() {
            0 => self.toast("Nothing to open here (f shows labels for links)"),
            1 => {
                let link = self.page.links[links[0]].clone();
                self.follow(&link);
            }
            _ => {
                self.start_hints(HintPurpose::OpenLink);
                if let Mode::Hints(h) = &mut self.mode {
                    let y = self.geo.text.y + (self.cursor.saturating_sub(self.top)) as u16;
                    h.labels.retain(|l| l.y == y);
                    let names = hint_labels(h.labels.len());
                    for (l, n) in h.labels.iter_mut().zip(names) {
                        l.label = n;
                    }
                }
            }
        }
    }

    pub(crate) fn open_file(&mut self, path: &str) {
        match self.book.source.local_path(path) {
            Some(p) => {
                let _ = open::that_detached(&p);
                self.toast(format!("Opened {path}"));
            }
            None => self.toast(format!("Can't open {path}")),
        }
    }

    pub(crate) fn show_table(&mut self, t: usize) {
        let tg = &self.layout.targets[t];
        let unit = tg.unit;
        // Lay the page out wide, and take the table from it
        let lay = crate::search::flat_layout(&self.page);
        let Some(tt) = lay.targets.iter().find(|x| x.unit == unit) else { return };
        let mut sub = Layout { width: lay.width, ..Default::default() };
        sub.lines = lay.lines[tt.start..tt.end].to_vec();
        for l in &mut sub.lines {
            l.target = None;
            l.prefix_w = 0;
            l.nowrap = true;
        }
        self.mode = Mode::Popup(Box::new(Popup {
            title: " Table (h/l scroll, yt copies) ".into(),
            layout: sub,
            page: self.page.clone(),
            scroll: 0,
            hscroll: 0,
            goto: None,
            wide: true,
        }));
    }
}

fn trim_layout(lay: &mut Layout) {
    while lay.lines.first().is_some_and(|l| l.text().trim().is_empty() && l.image.is_none()) {
        lay.lines.remove(0);
    }
    while lay.lines.last().is_some_and(|l| l.text().trim().is_empty() && l.image.is_none()) {
        lay.lines.pop();
    }
}
