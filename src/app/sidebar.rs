use super::*;

impl App {
    // ---------------------------------------------------------------- sidebar

    /// (Re)build `self.outline.items` as a tree.
    ///
    /// Structure:
    /// - Parts (is_part=true) are root nodes that own the chapters beneath them.
    /// - Chapters with c.depth=0 are children of the most recent part, or root
    ///   nodes when there is no part above them.
    /// - Chapters with c.depth>0 are children of the nearest preceding chapter
    ///   with c.depth−1 (mdBook nested chapters).
    /// - For the current page (and pages with a single entry), section headings
    ///   become children of their chapter node.
    /// - Comments become children of the chapter node of the current page.
    /// - A page that is not in the book's chapter list is added as an orphan
    ///   root node with its section headings as children.
    ///
    /// Open state: groups on the path from root to the current page are opened
    /// by default; `Outline::apply_user_open` then applies any user overrides.
    pub fn build_sidebar(&mut self) {
        // If currently in book-kind mode, exit it first (page navigation resets the view)
        self.outline.exit_book_kind();
        let mut items: Vec<SidebarItem> = Vec::new();

        // ── 1. Count entries per page and track which pages we've seen ──────
        let mut per_page: HashMap<&str, usize> = HashMap::new();
        for e in self.book.entries() {
            *per_page.entry(e.href.as_str()).or_default() += 1;
        }
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        let np = self.theme.props(crate::style::Element::SidebarNumber);

        // ── 2. Build flat list with parent indices ───────────────────────────
        // last_part_idx: the index of the most recently pushed part header.
        let mut last_part_idx: Option<usize> = None;
        // depth_stack[d] = last item pushed at visual tree-depth d.
        // depth 0 = directly under a part (or root when no parts).
        let mut depth_stack: Vec<Option<usize>> = vec![None; 16];

        // Where to splice comment items (index, href)
        let mut comments_at: Option<(usize, String)> = None;

        for c in &self.book.info.chapters {
            if c.is_part {
                let i = items.len();
                items.push(SidebarItem {
                    depth: 0,
                    label: c.title.clone(),
                    href: None,
                    anchor: None,
                    heading_line: None,
                    kind: OutlineKind::Part,
                    current: false,
                    parent: None,
                    children: vec![],
                    open: false,
                    reply_count: 0,
                });
                last_part_idx = Some(i);
                // Reset the depth stack; children of this part start at depth 1
                depth_stack.iter_mut().for_each(|x| *x = None);
                depth_stack[0] = Some(i); // depth-0 TOC items → child of part at visual depth 1
                continue;
            }

            // Visual tree depth: shift by 1 when under a part
            let tree_depth: u8 = if last_part_idx.is_some() { c.depth + 1 } else { c.depth };

            // Parent: the depth_stack entry for tree_depth−1
            let parent: Option<usize> = if tree_depth == 0 {
                None
            } else {
                // For depth 1 items directly under a part we stored the part at depth_stack[0]
                depth_stack.get(tree_depth as usize - 1).copied().flatten()
            };

            let on_page = per_page.get(c.href.as_str()).copied().unwrap_or(0);
            let first_on_page = seen.insert(c.href.clone());
            let current = c.href == self.page.href && first_on_page;
            let heading_line = match &c.anchor {
                Some(a) if c.href == self.page.href => self.layout.anchors.get(a).copied(),
                _ => None,
            };

            let show_number = match np.show.unwrap_or(crate::style::Show::Yes) {
                crate::style::Show::Yes => true,
                crate::style::Show::No => false,
                crate::style::Show::Chapters => c.depth == 0,
            };
            let label = match &c.number {
                Some(n) if show_number => {
                    let f = np.format.as_deref().unwrap_or("{n}  ");
                    let num = f
                        .replace("{n}", n)
                        .replace("{last}", n.rsplit('.').next().unwrap_or(n))
                        .replace("{chapter}", n.split('.').next().unwrap_or(n));
                    format!("{num}{}", c.title)
                }
                _ => c.title.clone(),
            };

            let i = items.len();
            items.push(SidebarItem {
                depth: tree_depth,
                label,
                href: Some(c.href.clone()),
                anchor: c.anchor.clone(),
                heading_line,
                kind: OutlineKind::Chapter,
                current,
                parent,
                children: vec![],
                open: false,
                reply_count: 0,
            });

            // Update the depth stack
            if (tree_depth as usize) < depth_stack.len() {
                depth_stack[tree_depth as usize] = Some(i);
            }
            // Clear deeper levels (we went up or sideways)
            for slot in depth_stack[(tree_depth as usize + 1)..].iter_mut() {
                *slot = None;
            }

            // Section headings and block entries for the current page
            // (single-entry pages), merged in page order.
            //
            // A depth stack tracks the last item at each visual depth.
            // Headings nest properly (h3 under h2, etc.); block entries
            // become children of their enclosing heading.
            if current && on_page == 1 {
                // Collect entries sorted by line number.
                // PageEntry::Heading(index) / PageEntry::Block(index) into
                // self.layout.headings / self.layout.targets respectively.
                enum PageEntry {
                    Heading(usize),
                    Block(usize),
                }
                let mut page_entries: Vec<(usize, PageEntry)> = Vec::new();
                for (hi, h) in self.layout.headings.iter().enumerate() {
                    if matches!(&h.kind, crate::layout::HeadingKind::Comment { .. }) {
                        continue;
                    }
                    if h.level < 2 || h.level > 3 || (hi <= 1 && h.title == c.title) {
                        continue;
                    }
                    page_entries.push((h.line, PageEntry::Heading(hi)));
                }
                for (ti, target) in self.layout.targets.iter().enumerate() {
                    if let Some((kind, _)) = outline_entry_from_target(target) {
                        if self.config.outline.show.iter().any(|s| s == kind.show_key()) {
                            page_entries.push((target.start, PageEntry::Block(ti)));
                        }
                    }
                }
                // Stable sort: headings before same-line blocks.
                page_entries.sort_by_key(|(line, e)| (*line, matches!(e, PageEntry::Block(_)) as u8));

                // Page-local depth stack: page_stack[d] = last item at visual depth d.
                let max_d = 16usize;
                let mut page_stack: Vec<Option<usize>> = vec![None; max_d];
                page_stack[tree_depth as usize] = Some(i);

                for (line, entry) in &page_entries {
                    match entry {
                        PageEntry::Heading(hi) => {
                            let h = &self.layout.headings[*hi];
                            let h_depth = tree_depth + (h.level - 1);
                            // Parent: last item at h_depth − 1 (or chapter if none).
                            let parent_idx = if h_depth > 0 {
                                page_stack[(h_depth as usize).saturating_sub(1)].unwrap_or(i)
                            } else {
                                i
                            };
                            let hlabel = match &h.number {
                                Some(n) => format!("{n} {}", h.title),
                                None => h.title.clone(),
                            };
                            let idx = items.len();
                            items.push(SidebarItem {
                                depth: h_depth,
                                label: if h.folded { format!("{hlabel} ▸") } else { hlabel },
                                href: Some(c.href.clone()),
                                anchor: None,
                                heading_line: Some(*line),
                                kind: OutlineKind::Heading,
                                current: false,
                                parent: Some(parent_idx),
                                children: vec![],
                                open: false,
                                reply_count: 0,
                            });
                            if (h_depth as usize) < max_d {
                                page_stack[h_depth as usize] = Some(idx);
                                for slot in page_stack[(h_depth as usize + 1)..].iter_mut() {
                                    *slot = None;
                                }
                            }
                        }
                        PageEntry::Block(ti) => {
                            let target = &self.layout.targets[*ti];
                            let (kind, label) = match outline_entry_from_target(target) {
                                Some(pair) => pair,
                                None => continue,
                            };
                            // Parent: deepest item in page_stack above tree_depth.
                            let parent_idx =
                                page_stack[(tree_depth as usize + 1)..].iter().rev().find_map(|x| *x).unwrap_or(i);
                            let depth = items[parent_idx].depth + 1;
                            items.push(SidebarItem {
                                depth,
                                label,
                                href: Some(c.href.clone()),
                                anchor: None,
                                heading_line: Some(*line),
                                kind,
                                current: false,
                                parent: Some(parent_idx),
                                children: vec![],
                                open: false,
                                reply_count: 0,
                            });
                        }
                    }
                }
                comments_at = Some((items.len(), c.href.clone()));
            }
        }

        // ── 3. Wire up children arrays (second pass, no borrow issues) ───────
        {
            let n = items.len();
            let mut children_map: Vec<Vec<usize>> = vec![Vec::new(); n];
            for (i, it) in items.iter().enumerate() {
                if let Some(p) = it.parent {
                    children_map[p].push(i);
                }
            }
            for (i, ch) in children_map.into_iter().enumerate() {
                items[i].children = ch;
            }
        }

        // ── 4. Add comment entries ───────────────────────────────────────────
        if let Some((at, href)) = comments_at {
            let mut comments = Vec::new();
            self.build_comment_sidebar(&mut comments, &href);
            if !comments.is_empty() {
                // The chapter node is at `at − 1` (adjusted for sections that may
                // have been pushed).  Find the chapter node: the last non-comment
                // item at or before `at`.
                let chapter_idx = (0..at)
                    .rev()
                    .find(|&i| !items[i].is_comment() && items[i].href.as_deref() == Some(href.as_str()))
                    .unwrap_or(0);
                // Under "Comments (N)", the entry right before them (a
                // heading of this page), else the page
                let chapter_idx = at
                    .checked_sub(1)
                    .filter(|&i| i > chapter_idx && items[i].href.as_deref() == Some(href.as_str()))
                    .unwrap_or(chapter_idx);
                let base = items[chapter_idx].depth + 1;
                for c in &mut comments {
                    c.depth += base;
                }
                // Items after `at` move down by the comments' number: their
                // links to parents behind `at` move with them
                let k = comments.len();
                for it in &mut items {
                    if let Some(p) = it.parent.filter(|p| *p >= at) {
                        it.parent = Some(p + k);
                    }
                }
                items.splice(at..at, comments);
                // The comments' parents: by depth, the top ones under the page
                let mut stack: Vec<Option<usize>> = vec![None; 64];
                for (i, it) in items.iter_mut().enumerate().skip(at).take(k) {
                    let d = it.depth as usize;
                    let parent =
                        (d > 0).then(|| stack.get(d - 1).copied().flatten()).flatten().filter(|_| d > base as usize);
                    it.parent = parent.or(Some(chapter_idx));
                    if d < stack.len() {
                        stack[d] = Some(i);
                        stack[d + 1..].iter_mut().for_each(|s| *s = None);
                    }
                }
                // Every item's children, again, from the parent links
                for it in &mut items {
                    it.children.clear();
                }
                for i in 0..items.len() {
                    if let Some(p) = items[i].parent {
                        items[p].children.push(i);
                    }
                }
            }
        }

        // ── 5. Orphan page (not in chapters list) ───────────────────────────
        if !items.iter().any(|i| i.current) {
            let orphan_idx = items.len();
            items.push(SidebarItem {
                depth: 0,
                label: self.page.title.clone(),
                href: Some(self.page.href.clone()),
                anchor: None,
                heading_line: None,
                kind: OutlineKind::Chapter,
                current: true,
                parent: None,
                children: vec![],
                open: true, // orphan is open by default: its sections are shown
                reply_count: 0,
            });
            let page_href = self.page.href.clone();
            let page_title = self.page.title.clone();
            // Collect headings and block entries, sort by line, insert in page order.
            enum OrphanEntry {
                Heading(usize),
                Block(usize),
            }
            let mut orphan_entries: Vec<(usize, OrphanEntry)> = Vec::new();
            for (hi, h) in self.layout.headings.iter().enumerate() {
                if matches!(&h.kind, crate::layout::HeadingKind::Comment { .. }) {
                    continue;
                }
                if h.level < 2 || h.level > 3 || (hi <= 1 && h.title == page_title) {
                    continue;
                }
                orphan_entries.push((h.line, OrphanEntry::Heading(hi)));
            }
            for (ti, target) in self.layout.targets.iter().enumerate() {
                if let Some((kind, _)) = outline_entry_from_target(target) {
                    if self.config.outline.show.iter().any(|s| s == kind.show_key()) {
                        orphan_entries.push((target.start, OrphanEntry::Block(ti)));
                    }
                }
            }
            orphan_entries.sort_by_key(|(line, e)| (*line, matches!(e, OrphanEntry::Block(_)) as u8));

            let max_d = 16usize;
            let mut orphan_stack: Vec<Option<usize>> = vec![None; max_d];
            orphan_stack[0] = Some(orphan_idx);

            for (line, entry) in &orphan_entries {
                match entry {
                    OrphanEntry::Heading(hi) => {
                        let h = &self.layout.headings[*hi];
                        let h_depth = h.level - 1; // orphan is at depth 0
                        let parent_idx = if h_depth > 0 {
                            orphan_stack[(h_depth as usize).saturating_sub(1)].unwrap_or(orphan_idx)
                        } else {
                            orphan_idx
                        };
                        let hlabel = match &h.number {
                            Some(n) => format!("{n} {}", h.title),
                            None => h.title.clone(),
                        };
                        let idx = items.len();
                        items.push(SidebarItem {
                            depth: h_depth,
                            label: if h.folded { format!("{hlabel} ▸") } else { hlabel },
                            href: Some(page_href.clone()),
                            anchor: None,
                            heading_line: Some(*line),
                            kind: OutlineKind::Heading,
                            current: false,
                            parent: Some(parent_idx),
                            children: vec![],
                            open: false,
                            reply_count: 0,
                        });
                        if (h_depth as usize) < max_d {
                            orphan_stack[h_depth as usize] = Some(idx);
                            for slot in orphan_stack[(h_depth as usize + 1)..].iter_mut() {
                                *slot = None;
                            }
                        }
                    }
                    OrphanEntry::Block(ti) => {
                        let target = &self.layout.targets[*ti];
                        let (kind, label) = match outline_entry_from_target(target) {
                            Some(pair) => pair,
                            None => continue,
                        };
                        let parent_idx = orphan_stack[1..].iter().rev().find_map(|x| *x).unwrap_or(orphan_idx);
                        let depth = items[parent_idx].depth + 1;
                        items.push(SidebarItem {
                            depth,
                            label,
                            href: Some(page_href.clone()),
                            anchor: None,
                            heading_line: Some(*line),
                            kind,
                            current: false,
                            parent: Some(parent_idx),
                            children: vec![],
                            open: false,
                            reply_count: 0,
                        });
                    }
                }
            }
        }

        // ── 6. Set open state for the current branch ────────────────────────
        // Find the current item and open every ancestor.
        for i in 0..items.len() {
            if items[i].current || items[i].href.as_deref() == Some(self.page.href.as_str()) {
                // Open all ancestors
                let mut cur = i;
                loop {
                    let parent = items[cur].parent;
                    items[cur].open = items[cur].open || !items[cur].children.is_empty();
                    match parent {
                        Some(p) => {
                            items[p].open = true;
                            cur = p;
                        }
                        None => break,
                    }
                }
            }
        }
        // Open the chapter node itself so sections are shown
        for it in items.iter_mut() {
            if it.current && !it.children.is_empty() {
                it.open = true;
            }
        }

        self.outline.items = items;
        self.outline.apply_user_open();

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
        let has_comments =
            self.layout.headings.iter().any(|h| matches!(&h.kind, crate::layout::HeadingKind::Comment { .. }));
        if !has_comments {
            self.outline.clear_comment();
            return;
        }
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

        let mut path_ids: std::collections::HashSet<String> = std::collections::HashSet::new();
        if let Some(ref cur_id) = cur_comment_id {
            path_ids.insert(cur_id.clone());
            let mut check_id = cur_id.clone();
            loop {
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
        // Also show direct replies of any comment the user has explicitly opened.
        for id in self.outline.opened_comment_ids() {
            path_ids.insert(id);
        }

        for h in &comment_headings {
            let crate::layout::HeadingKind::Comment { id } = &h.kind else { continue };
            let level = h.level;
            let show = level == 1
                || path_ids.contains(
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

            let base = h.title.as_str();
            // The label is just the author / title; fold state and child count are
            // rendered by draw_sidebar from item.open, item.children.len(), and
            // item.reply_count.
            let label = base.to_string();
            items.push(SidebarItem {
                anchor: Some(id.clone()),
                // depth here is 0-based relative (the caller adds the chapter offset)
                depth: level.saturating_sub(1),
                label,
                href: Some(href.to_string()),
                heading_line: Some(h.line),
                kind: OutlineKind::Comment,
                current: cur_comment_id.as_deref() == Some(id.as_str()),
                parent: None, // wired by build_sidebar after the splice
                children: vec![],
                // Open when the comment is on the path to the current cursor or
                // when the user has explicitly opened it via l/za/zR.
                open: !h.folded && path_ids.contains(id.as_str()),
                // Total reply count so the fold indicator shows even when
                // replies aren't listed yet.
                reply_count: h.comment_children,
            });
        }
        self.outline.set_comment_cache(cur_comment_id, items[items_start..].to_vec());
    }

    /// Rebuild the comment sidebar after a user fold action (l, h, za, zM,
    /// zR on a comment group).  Clears the comment cache so the next
    /// `build_sidebar` picks up the new `user_open` state, then re-anchors
    /// the selection by node key so the cursor doesn't jump.
    pub(crate) fn rebuild_comment_sidebar_keep_selection(&mut self) {
        let key = self.outline.items.get(self.outline.selected()).map(|it| it.node_key());
        self.outline.clear_comment();
        self.outline.invalidate_kept();
        self.build_sidebar();
        if let Some(key) = key {
            if let Some(new_i) = self.outline.items.iter().position(|it| it.node_key() == key) {
                self.outline.select(new_i);
            }
        }
    }

    /// Close (zM) or open (zR) all groups in the outline tree.
    pub(crate) fn fold_all_in_sidebar(&mut self, close: bool) {
        self.outline.set_all_open(!close);
        // Rebuild so comment reply loading reflects the new user_open state.
        self.rebuild_comment_sidebar_keep_selection();
    }

    /// Open the outline-kinds picker: a toggle menu showing all block entry
    /// kinds that can appear in the outline.
    pub(crate) fn open_outline_kinds_picker(&mut self) {
        use crate::app::{Mode, PickAction, PickItem, Picker, PickerKind};
        let all_kinds = [
            (OutlineKind::Figure, "figures", "▣ Figures"),
            (OutlineKind::Table, "tables", "▦ Tables"),
            (OutlineKind::Code, "code", "❮ Code blocks"),
            (OutlineKind::Callout, "callouts", "ⓘ Callouts"),
            (OutlineKind::Equation, "equations", "∑ Equations"),
        ];
        let show = &self.config.outline.show;
        let items: Vec<PickItem> = all_kinds
            .iter()
            .map(|(kind, _key, name)| {
                let on = show.iter().any(|s| s == kind.show_key());
                PickItem {
                    icon: if on { "●".into() } else { "○".into() },
                    text: (*name).into(),
                    detail: if on { "shown".into() } else { "hidden".into() },
                    action: PickAction::ToggleKind(*kind),
                }
            })
            .collect();
        let keep_sel = match &self.mode {
            Mode::Picker(p) if p.kind == PickerKind::OutlineKinds => p.selected,
            _ => 0,
        };
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::OutlineKinds,
            title: " Outline kinds (Enter shows or hides) ".into(),
            input: String::new(),
            items,
            selected: keep_sel,
            scroll: 0,
        });
    }

    /// `T` in the sidebar: start a book-wide listing of one kind (figures, tables, …).
    /// If the selected entry is already a block kind, use it directly;
    /// otherwise open a small kind picker.
    pub(crate) fn open_book_kind_outline(&mut self) {
        let selected_kind = self.outline.items.get(self.outline.selected()).and_then(|it| match it.kind {
            OutlineKind::Figure
            | OutlineKind::Table
            | OutlineKind::Code
            | OutlineKind::Callout
            | OutlineKind::Equation
            | OutlineKind::Function => Some(it.kind),
            _ => None,
        });
        if let Some(kind) = selected_kind {
            self.start_book_kind_outline(kind);
        } else {
            use crate::app::{Mode, PickAction, PickItem, Picker, PickerKind};
            let all_kinds = [
                (OutlineKind::Figure, "▣ Figures"),
                (OutlineKind::Table, "▦ Tables"),
                (OutlineKind::Code, "❮ Code blocks"),
                (OutlineKind::Callout, "ⓘ Callouts"),
                (OutlineKind::Equation, "∑ Equations"),
                (OutlineKind::Function, "ƒ Functions"),
            ];
            let items: Vec<PickItem> = all_kinds
                .iter()
                .map(|(kind, name)| PickItem {
                    icon: String::new(),
                    text: (*name).into(),
                    detail: String::new(),
                    action: PickAction::BookKind(*kind),
                })
                .collect();
            self.mode = Mode::Picker(Picker {
                kind: PickerKind::BookKindKinds,
                title: " List in this book (Enter to pick) ".into(),
                input: String::new(),
                items,
                selected: 0,
                scroll: 0,
            });
        }
    }

    pub(crate) fn start_book_kind_outline(&mut self, kind: OutlineKind) {
        self.outline.enter_book_kind(kind);
        // Add entries for pages already loaded
        let hrefs: Vec<String> = self.book.order.clone();
        for href in hrefs {
            if let Some(page) = self.book.parsed.get(&href).cloned() {
                self.add_page_to_book_kind(&page);
            }
        }
        // Start background loading for remaining pages
        let gen = self.book_gen;
        self.book.load_all(self.tx.clone(), move |p| crate::app::Msg::Page(gen, p));
        // Show and focus sidebar
        self.outline.show();
        self.focus = crate::app::Focus::Sidebar;
        if !self.outline.items.is_empty() {
            self.outline.select(0);
        }
    }

    pub(crate) fn add_page_to_book_kind(&mut self, page: &std::sync::Arc<crate::model::Page>) {
        let href = page.href.clone();
        if self.outline.book_kind_has_href(&href) {
            return;
        }
        let kind = match &self.outline.book_kind {
            Some(bk) => bk.kind,
            None => return,
        };
        self.outline.book_kind_mark_href(&href);

        // Lay out the page to find its targets
        let lay = crate::search::flat_layout(page);
        let entries: Vec<(usize, String)> = lay
            .targets
            .iter()
            .filter_map(|t| {
                if let Some((entry_kind, label)) = outline_entry_from_target(t) {
                    if entry_kind == kind {
                        return Some((t.start, label));
                    }
                }
                None
            })
            .collect();

        if entries.is_empty() {
            return;
        }

        let chapter_label = self.book.label(&href);
        let chapter_idx = self.outline.items.len();
        self.outline.items.push(SidebarItem {
            depth: 0,
            label: chapter_label,
            href: Some(href.clone()),
            anchor: None,
            heading_line: None,
            kind: OutlineKind::Chapter,
            current: href == self.page.href,
            parent: None,
            children: vec![],
            open: true,
            reply_count: 0,
        });
        let entry_start = self.outline.items.len();
        for (line, label) in entries {
            self.outline.items.push(SidebarItem {
                depth: 1,
                label,
                href: Some(href.clone()),
                anchor: None,
                heading_line: Some(line),
                kind,
                current: false,
                parent: Some(chapter_idx),
                children: vec![],
                open: false,
                reply_count: 0,
            });
        }
        self.outline.items[chapter_idx].children = (entry_start..self.outline.items.len()).collect();
    }
}

// ─── Free functions ───────────────────────────────────────────────────────────

/// Map a `BlockTarget` to an `(OutlineKind, label)` pair for the sidebar.
/// Returns `None` for target kinds that are not block entries (e.g. Heading).
pub(crate) fn outline_entry_from_target(target: &crate::layout::BlockTarget) -> Option<(OutlineKind, String)> {
    use crate::layout::TargetKind;
    match &target.kind {
        TargetKind::Figure { caption, .. } => {
            Some((OutlineKind::Figure, if caption.is_empty() { "Figure".to_string() } else { caption.clone() }))
        }
        TargetKind::Table { caption, .. } => {
            Some((OutlineKind::Table, if caption.is_empty() { "Table".to_string() } else { caption.clone() }))
        }
        TargetKind::Code { text, .. } => {
            let first: String = text.lines().next().unwrap_or("").trim().chars().take(50).collect();
            Some((OutlineKind::Code, if first.is_empty() { "Code".to_string() } else { first }))
        }
        TargetKind::Callout { title } => {
            Some((OutlineKind::Callout, if title.is_empty() { "Callout".to_string() } else { title.clone() }))
        }
        TargetKind::Math { tex, .. } => Some((OutlineKind::Equation, outline_eq_label(tex))),
        TargetKind::Function { name } => Some((OutlineKind::Function, name.clone())),
        TargetKind::Heading | TargetKind::Term { .. } => None,
    }
}

/// Extract a human-readable label from display-math TeX.
/// Uses the `\tag{...}` number when present, otherwise the first 30 characters.
fn outline_eq_label(tex: &str) -> String {
    if let Some(pos) = tex.find(r"\tag{") {
        let start = pos + 5;
        if let Some(end) = tex[start..].find('}') {
            let tag = tex[start..start + end].trim();
            if !tag.is_empty() {
                return format!("({})", tag);
            }
        }
    }
    let trimmed = tex.trim();
    let chars: String = trimmed.chars().take(30).collect();
    if chars.chars().count() < trimmed.chars().count() {
        format!("{}…", chars)
    } else {
        chars
    }
}
