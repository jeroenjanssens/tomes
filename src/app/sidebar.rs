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
        // A discussion's comments go right after its story's entry: where,
        // and the page (added after the loop, which borrows the book)
        let mut comments_at: Option<(usize, String)> = None;
        for c in &self.book.info.chapters {
            if c.is_part {
                items.push(SidebarItem {
                    anchor: None,
                    depth: 0,
                    label: c.title.clone(),
                    href: None,
                    heading_line: None,
                    is_part: true,
                    is_comment: false,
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
                is_comment: false,
                current,
            });
            if current && on_page == 1 {
                for (i, h) in self.layout.headings.iter().enumerate() {
                    // Skip comment headings here; they're added separately below
                    if matches!(&h.kind, crate::layout::HeadingKind::Comment { .. }) {
                        continue;
                    }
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
                        is_comment: false,
                        current: false,
                    });
                }
                comments_at = Some((items.len(), c.href.clone()));
            }
        }
        // Add comment entries now (loop is done, no more immutable self.book borrow)
        if let Some((at, href)) = comments_at {
            let mut comments = Vec::new();
            self.build_comment_sidebar(&mut comments, &href);
            // Under the entry before them ("Comments (365)")
            let under = at.checked_sub(1).map_or(0, |i| items[i].depth + 1);
            for c in &mut comments {
                c.depth += under;
            }
            items.splice(at..at, comments);
        }
        if !items.iter().any(|i| i.current) {
            items.push(SidebarItem {
                anchor: None,
                depth: 0,
                label: self.page.title.clone(),
                href: Some(self.page.href.clone()),
                heading_line: None,
                is_part: false,
                is_comment: false,
                current: true,
            });
            // Also add section headings for this page, same as the
            // `current && on_page == 1` branch above.  Wikipedia articles
            // that are reached by following a link are not in info.chapters,
            // so they always fall into this fallback.
            let page_href = self.page.href.clone();
            let page_title = self.page.title.clone();
            for (i, h) in self.layout.headings.iter().enumerate() {
                if matches!(&h.kind, crate::layout::HeadingKind::Comment { .. }) {
                    continue;
                }
                if h.level < 2 || h.level > 3 || (i <= 1 && h.title == page_title) {
                    continue;
                }
                let label = match &h.number {
                    Some(n) => format!("{n} {}", h.title),
                    None => h.title.clone(),
                };
                items.push(SidebarItem {
                    anchor: None,
                    depth: h.level - 1,
                    label: if h.folded { format!("{label} ▸") } else { label },
                    href: Some(page_href.clone()),
                    heading_line: Some(h.line),
                    is_part: false,
                    is_comment: false,
                    current: false,
                });
            }
        }
        self.outline.items = items;
        if self.focus != Focus::Sidebar {
            self.outline.select(self.sidebar_current());
        }
    }

    /// The outline item for where the cursor is (scrollspy)
    pub fn sidebar_current(&self) -> usize {
        self.outline.current_item(&self.page.href, self.cursor, self.top)
    }

    pub(crate) fn sidebar_open(&mut self, i: usize) {
        let Some(it) = self.outline.items.get(i).cloned() else { return };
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

    /// Indices of sidebar items visible under the current filter. Delegates
    /// to `Outline::visible_items` so callers don't have to change.
    pub fn sidebar_visible_items(&self) -> Vec<usize> {
        self.outline.visible_items()
    }

    /// Build comment entries for the sidebar: the comment tree for discussions.
    /// Shows all top-level comments (with reply counts), the branch to the
    /// current comment, and the current comment's direct replies. Caches the
    /// result and rebuilds only when the cursor moves to a different comment.
    fn build_comment_sidebar(&mut self, items: &mut Vec<SidebarItem>, href: &str) {
        // Collect all comment headings for the current page
        let has_comments =
            self.layout.headings.iter().any(|h| matches!(&h.kind, crate::layout::HeadingKind::Comment { .. }));
        if !has_comments {
            self.outline.clear_comment();
            return;
        }
        // Find the comment the cursor is currently in
        let cur_comment_id = self.layout.headings[..]
            .iter()
            .rposition(|h| matches!(&h.kind, crate::layout::HeadingKind::Comment { .. }) && h.line <= self.cursor)
            .and_then(|i| {
                if let crate::layout::HeadingKind::Comment { id } = &self.layout.headings[i].kind {
                    Some(id.clone())
                } else {
                    None
                }
            });
        // Cache hit: same comment under cursor — reuse cached items
        if self.outline.has_comment_cache(&cur_comment_id) {
            items.extend(self.outline.comment_cache().iter().cloned());
            return;
        }
        let items_start = items.len();
        let comment_headings: Vec<_> = self
            .layout
            .headings
            .iter()
            .filter(|h| matches!(&h.kind, crate::layout::HeadingKind::Comment { .. }))
            .collect();

        // Collect the ids on the path from root to cursor
        let mut path_ids: std::collections::HashSet<String> = std::collections::HashSet::new();
        if let Some(ref cur_id) = cur_comment_id {
            path_ids.insert(cur_id.clone());
            // Walk up the ancestor chain
            let mut check_id = cur_id.clone();
            loop {
                // Find this comment's level and find the nearest shallower one above it
                let pos = comment_headings.iter().rposition(|h| {
                    if let crate::layout::HeadingKind::Comment { id } = &h.kind {
                        id == &check_id
                    } else {
                        false
                    }
                });
                let Some(pos) = pos else { break };
                let level = comment_headings[pos].level;
                if level <= 1 {
                    break;
                }
                let parent = comment_headings[..pos].iter().rposition(|h| h.level < level);
                let Some(parent_pos) = parent else { break };
                if let crate::layout::HeadingKind::Comment { id } = &comment_headings[parent_pos].kind {
                    path_ids.insert(id.clone());
                    check_id = id.clone();
                } else {
                    break;
                }
            }
        }

        for h in &comment_headings {
            let crate::layout::HeadingKind::Comment { id } = &h.kind else { continue };
            let level = h.level;
            // Always show top-level (level == 1)
            // For deeper levels, only show if the parent is in the path or current
            let show = level == 1
                || path_ids.contains(
                    // Find parent's id
                    comment_headings[..comment_headings
                        .iter()
                        .position(|x| {
                            if let crate::layout::HeadingKind::Comment { id: xid } = &x.kind {
                                xid == id
                            } else {
                                false
                            }
                        })
                        .unwrap_or(0)]
                        .iter()
                        .rposition(|p| p.level < level)
                        .and_then(|pi| {
                            if let crate::layout::HeadingKind::Comment { id: pid } = &comment_headings[pi].kind {
                                Some(pid.as_str())
                            } else {
                                None
                            }
                        })
                        .unwrap_or(""),
                );
            if !show {
                continue;
            }

            let is_folded = h.folded;
            // Build label: author name, then reply count if any
            let base = h.title.as_str();
            let label = if is_folded {
                if h.comment_children > 0 {
                    format!("▸ {} (+{})", base, h.comment_children)
                } else {
                    format!("▸ {}", base)
                }
            } else if h.comment_children > 0 {
                format!("{} ({})", base, h.comment_children)
            } else {
                base.to_string()
            };
            items.push(SidebarItem {
                anchor: Some(id.clone()),
                depth: level.saturating_sub(1),
                label,
                href: Some(href.to_string()),
                heading_line: Some(h.line),
                is_part: false,
                is_comment: true,
                current: cur_comment_id.as_deref() == Some(id.as_str()),
            });
        }
        // Cache the comment items we just built
        self.outline.set_comment_cache(cur_comment_id, items[items_start..].to_vec());
    }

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
