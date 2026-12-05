use super::*;

impl App {
    // ---------------------------------------------------------------- sidebar

    pub fn build_sidebar(&mut self) {
        let mut items = Vec::new();
        // How many entries each page has, and the pages with an item so far
        // (counted once: man pages have 29,000 entries)
        let mut per_page: HashMap<&str, usize> = HashMap::new();
        for e in self.book.entries() {
            *per_page.entry(e.href.as_str()).or_default() += 1;
        }
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        let np = self.theme.props(crate::style::Element::SidebarNumber);
        for c in &self.book.info.chapters {
            if c.is_part {
                items.push(SidebarItem {
                    anchor: None,
                    depth: 0,
                    label: c.title.clone(),
                    href: None,
                    heading_line: None,
                    is_part: true,
                    current: false,
                });
                continue;
            }
            // Several entries on this page: the first is the current one, the
            // others are marked by where the cursor is (like sections)
            let on_page = per_page.get(c.href.as_str()).copied().unwrap_or(0);
            let first_on_page = seen.insert(c.href.clone());
            let current = c.href == self.page.href && first_on_page;
            let heading_line = match &c.anchor {
                Some(a) if c.href == self.page.href => self.layout.anchors.get(a).copied(),
                _ => None,
            };
            let indent = "  ".repeat(c.depth as usize);
            let show = match np.show.unwrap_or(crate::style::Show::Yes) {
                crate::style::Show::Yes => true,
                crate::style::Show::No => false,
                crate::style::Show::Chapters => c.depth == 0,
            };
            let label = match &c.number {
                Some(n) if show => {
                    let f = np.format.as_deref().unwrap_or("{n}  ");
                    let num = f
                        .replace("{n}", n)
                        .replace("{last}", n.rsplit('.').next().unwrap_or(n))
                        .replace("{chapter}", n.split('.').next().unwrap_or(n));
                    format!("{indent}{num}{}", c.title)
                }
                _ => format!("{indent}{}", c.title),
            };
            items.push(SidebarItem {
                anchor: c.anchor.clone(),
                depth: 0,
                label,
                href: Some(c.href.clone()),
                heading_line,
                is_part: false,
                current,
            });
            if current && on_page == 1 {
                for (i, h) in self.layout.headings.iter().enumerate() {
                    if h.level < 2 || h.level > 3 || (i <= 1 && h.title == c.title) {
                        continue;
                    }
                    let label = match &h.number {
                        Some(n) => format!("{n} {}", h.title),
                        None => h.title.clone(),
                    };
                    items.push(SidebarItem {
                        anchor: None,
                        depth: h.level - 1 + c.depth,
                        label: if h.folded { format!("{label} ▸") } else { label },
                        href: Some(c.href.clone()),
                        heading_line: Some(h.line),
                        is_part: false,
                        current: false,
                    });
                }
            }
        }
        if !items.iter().any(|i| i.current) {
            items.push(SidebarItem {
                anchor: None,
                depth: 0,
                label: self.page.title.clone(),
                href: Some(self.page.href.clone()),
                heading_line: None,
                is_part: false,
                current: true,
            });
        }
        self.sidebar_items = items;
        if self.focus != Focus::Sidebar {
            self.sidebar_sel = self.sidebar_current();
        }
    }

    /// The sidebar item for where the cursor is (scrollspy)
    pub fn sidebar_current(&self) -> usize {
        let mut best = None;
        for (i, it) in self.sidebar_items.iter().enumerate() {
            if it.current {
                best = Some(i);
            }
            if let (Some(l), Some(href)) = (it.heading_line, &it.href) {
                if href == &self.page.href && l <= self.cursor.max(self.top) {
                    best = Some(i);
                }
            }
        }
        best.unwrap_or(0)
    }

    pub(crate) fn sidebar_open(&mut self, i: usize) {
        let Some(it) = self.sidebar_items.get(i).cloned() else { return };
        let Some(href) = it.href else { return };
        if let (Some(l), true) = (it.heading_line, href == self.page.href) {
            self.push_jump();
            self.cursor = l;
            self.top = l.saturating_sub(1);
            self.clamp();
        } else {
            self.goto(&href, it.anchor.as_deref(), true);
        }
    }

    /// Indices of sidebar items visible under the current filter (all if no
    /// filter); part headers are excluded from filter results
    pub fn sidebar_visible_items(&self) -> Vec<usize> {
        if self.sidebar_filter.is_empty() {
            (0..self.sidebar_items.len()).collect()
        } else {
            let filter = self.sidebar_filter.to_lowercase();
            self.sidebar_items
                .iter()
                .enumerate()
                .filter(|(_, it)| !it.is_part && it.label.to_lowercase().contains(&filter))
                .map(|(i, _)| i)
                .collect()
        }
    }

    /// `zM` / `zR` in the outline: fold or unfold every heading on this page
    pub(crate) fn fold_all_in_sidebar(&mut self, close: bool) {
        let page = self.page.href.clone();
        let lines: Vec<usize> = self.layout.headings.iter().filter(|h| h.level >= 2).map(|h| h.line).collect();
        for line in lines {
            if let Some(h) = self.layout.headings.iter().position(|h| h.line == line) {
                if close && !self.layout.headings[h].folded {
                    self.fold_heading(h, Some(true));
                } else if !close && self.layout.headings[h].folded {
                    self.fold_heading(h, Some(false));
                }
            }
        }
        self.build_sidebar();
        let _ = page;
    }
}
