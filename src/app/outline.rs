//! The outline (sidebar): items, selection, filter, scroll, and comment cache.
//!
//! `Outline` owns all the sidebar state and provides methods for the scroll
//! management, thumb calculation, comment cache, and tree fold/unfold that
//! would otherwise require many separate fields to coordinate.  Fields that
//! are only interesting to `sidebar.rs` or the outline itself are private;
//! the ones that drawing and key handling read directly stay `pub`.

use std::collections::HashMap;

use ratatui::layout::Rect;

use super::{OutlineKind, SidebarItem};

/// Saved state for the book-wide kind view (entered with `T`).
pub struct BookKindMode {
    pub kind: OutlineKind,
    pub saved_items: Vec<SidebarItem>,
    pub saved_sel: usize,
    added: std::collections::HashSet<String>,
}

/// Sidebar / outline state.
#[derive(Default)]
pub struct Outline {
    // ----- public: read directly by drawing and key handling -----
    /// Width in columns (read by geometry.rs, written by mouse resize)
    pub width: u16,
    /// All outline items for the current book and page (the full tree, with
    /// parent/children/open fields).  Drawing and key handling walk this
    /// together with `visible_items()` to find the displayed set.
    pub items: Vec<SidebarItem>,
    /// Long titles wrap to multiple rows (toggled in keys.rs)
    pub wrap: bool,
    /// Show bookmark marks (bullets) next to items (toggled in keys.rs)
    pub marks: bool,
    /// Live filter text (pushed/popped character by character in keys.rs)
    pub filter: String,
    /// Actively typing the outline filter
    pub typing: bool,
    /// Whether the chips row (kind toggles) is shown above the items.
    /// Written by `draw_sidebar()`, read by `mouse.rs` for click offsets.
    pub chips: bool,
    /// Book-wide kind view state (entered with `T`).
    pub book_kind: Option<BookKindMode>,
    /// The entries pinned at the top while you scroll (the chapter and
    /// sections the top rows are in), top first. Written by `draw_sidebar()`,
    /// read by `mouse.rs`.
    pub sticky: Vec<usize>,

    // ----- private: accessed only through methods below -----
    /// Outline panel is showing
    visible: bool,
    /// Selected item index
    sel: usize,
    /// First visible row (scroll offset into `rows`)
    scroll: usize,
    /// Which item each row of the outline shows (long titles can wrap).
    /// Written by `ui.rs` after laying out lines; read via `row_count` /
    /// `item_at_row` / `thumb`.
    rows: Vec<usize>,
    /// For discussion pages: the comment the cursor was in when the outline
    /// was last built. The comment subtree is only rebuilt when this changes.
    comment_id: Option<String>,
    /// Cached comment items (valid while `comment_id` matches)
    comment_cache: Vec<SidebarItem>,
    /// What the outline last kept in view: (item, lines_len, rows, focus).
    /// Only when that changes does it auto-scroll to the item.
    kept: Option<(usize, usize, usize, bool)>,
    /// You scrolled the outline manually (wheel, scrollbar): it stays there
    /// until the item you're on changes.
    scrolled: bool,
    /// User-set open/close states keyed by `SidebarItem::node_key()`.  These
    /// override the automatic "open the current branch" logic and persist
    /// across sidebar rebuilds while the book is open.
    user_open: HashMap<String, bool>,
}

impl Outline {
    pub fn new(visible: bool, width: u16, wrap: bool, marks: bool) -> Self {
        Outline { visible, width, wrap, marks, ..Default::default() }
    }

    // ------------------------------------------------- visibility

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn show(&mut self) {
        self.visible = true;
    }

    // used in tests
    #[allow(dead_code)]
    pub fn hide(&mut self) {
        self.visible = false;
    }

    pub fn toggle_visible(&mut self) {
        self.visible = !self.visible;
    }

    // ------------------------------------------------- selection

    pub fn selected(&self) -> usize {
        self.sel
    }

    pub fn select(&mut self, i: usize) {
        self.sel = i;
    }

    // ------------------------------------------------- scroll

    /// Current scroll offset (first visible row in `rows`).
    pub fn scroll_offset(&self) -> usize {
        self.scroll
    }

    /// Scroll by `delta` rows (positive = down, negative = up), marks the
    /// scroll as "user-driven" so auto-scroll doesn't override it.
    pub fn scroll_by(&mut self, delta: i32) {
        if delta >= 0 {
            self.scroll = self.scroll.saturating_add(delta as usize);
        } else {
            self.scroll = self.scroll.saturating_sub((-delta) as usize);
        }
        self.scrolled = true;
    }

    /// Set the scroll offset directly (e.g. from thumb-drag), marks as
    /// user-driven.
    pub fn set_scroll(&mut self, n: usize) {
        self.scroll = n;
        self.scrolled = true;
    }

    // ------------------------------------------------- rows

    /// Number of rendered rows (may exceed `items.len()` when wrapping).
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    /// The item index displayed on `row`, or `None` if out of range.
    pub fn item_at_row(&self, row: usize) -> Option<usize> {
        self.rows.get(row).copied()
    }

    /// Read the full row→item mapping (for tests that inspect it).
    #[allow(dead_code)]
    pub fn rows(&self) -> &[usize] {
        &self.rows
    }

    /// Scroll so that row `scroll` is the first (drawing uses it to keep the
    /// selection out from under the pinned entries; not a scroll of yours)
    pub fn keep_scroll(&mut self, scroll: usize) {
        self.scroll = scroll;
    }

    /// Replace the row→item mapping (called by `ui.rs` after drawing lines).
    pub fn set_rows(&mut self, rows: Vec<usize>) {
        self.rows = rows;
    }

    // ------------------------------------------------- scroll management

    /// Keep `anchor`'s lines in view, unless the user is manually scrolling.
    /// Call after computing lines; returns the clamped scroll offset.
    ///
    /// `first_row` / `last_row`: the first and last row occupied by `anchor`.
    /// `lines_len`: total rendered rows. `rows`: visible row count (height − 1).
    /// `focus`: whether the sidebar has keyboard focus.
    pub fn update_scroll(
        &mut self,
        anchor: usize,
        first_row: usize,
        last_row: usize,
        lines_len: usize,
        rows: usize,
        focus: bool,
    ) -> usize {
        let kept = (anchor, lines_len, rows, focus);
        let moved = self.kept.map(|k| (k.0, k.3)) != Some((anchor, focus));
        if self.kept != Some(kept) && (moved || !self.scrolled) {
            self.scrolled = false;
            let out_of_view = first_row < self.scroll || last_row >= self.scroll + rows;
            if out_of_view && !focus {
                // Reading jumped past the view: centre the selection
                self.scroll = first_row.saturating_sub(rows.saturating_sub(last_row + 1 - first_row) / 2);
            }
            if first_row < self.scroll {
                self.scroll = first_row;
            }
            if last_row >= self.scroll + rows {
                self.scroll = last_row + 1 - rows;
            }
        }
        self.kept = Some(kept);
        self.scroll = self.scroll.min(lines_len.saturating_sub(rows.min(lines_len)));
        self.scroll
    }

    // ------------------------------------------------- scrollbar thumb

    /// The outline's scrollbar thumb on its border: `(top_row, height)`.
    /// Returns `None` when the outline fits without scrolling.
    pub fn thumb(&self, sidebar: Rect) -> Option<(u16, u16)> {
        let (n, h) = (self.rows.len(), sidebar.height.saturating_sub(1) as usize);
        if n <= h || h == 0 {
            return None;
        }
        let thumb = ((h * h) / n).max(1);
        let scroll = self.scroll.min(n - h);
        let pos = ((scroll as f32 / (n - h) as f32) * (h - thumb) as f32).round() as usize;
        Some((sidebar.y + 1 + pos as u16, thumb as u16))
    }

    /// Discard the "kept in view" state so the outline re-centres on the next
    /// draw — called after switching to a different book.
    pub(crate) fn invalidate_kept(&mut self) {
        self.kept = None;
        self.scrolled = false;
    }

    // ------------------------------------------------- comment cache

    /// Whether the cache matches the given comment id and is non-empty.
    pub fn has_comment_cache(&self, id: &Option<String>) -> bool {
        &self.comment_id == id && !self.comment_cache.is_empty()
    }

    /// The cached comment items (empty if the cache is stale).
    pub fn comment_cache(&self) -> &[SidebarItem] {
        &self.comment_cache
    }

    /// Store a fresh comment cache with its id.
    pub fn set_comment_cache(&mut self, id: Option<String>, items: Vec<SidebarItem>) {
        self.comment_id = id;
        self.comment_cache = items;
    }

    /// Clear the comment id and cache (called when the page has no comments).
    pub fn clear_comment(&mut self) {
        self.comment_id = None;
        self.comment_cache.clear();
    }

    // ------------------------------------------------- tree fold / open state

    /// Toggle the open state of item `i`.  Records the new state in
    /// `user_open` so it survives the next `build_sidebar` call.
    pub fn toggle_node_open(&mut self, i: usize) {
        if let Some(item) = self.items.get_mut(i) {
            if !item.is_group() {
                return;
            }
            item.open = !item.open;
            let key = item.node_key();
            let open = item.open;
            self.user_open.insert(key, open);
        }
    }

    /// Set item `i` to `open` and record in `user_open`.
    pub fn set_node_open(&mut self, i: usize, open: bool) {
        if let Some(item) = self.items.get_mut(i) {
            if !item.is_group() {
                return;
            }
            item.open = open;
            let key = item.node_key();
            self.user_open.insert(key, open);
        }
    }

    /// Open or close every group.  Clears `user_open` (zM/zR start fresh).
    /// When opening, saves each group's key so that `opened_comment_ids`
    /// can include them even before the sidebar is rebuilt.
    pub fn set_all_open(&mut self, open: bool) {
        self.user_open.clear();
        for item in &mut self.items {
            if item.is_group() {
                item.open = open;
                if open {
                    let key = item.node_key();
                    self.user_open.insert(key, true);
                }
            }
        }
    }

    /// Apply `user_open` overrides after `items` has been rebuilt.  Called by
    /// `sidebar.rs` at the end of `build_sidebar`.
    pub fn apply_user_open(&mut self) {
        let overrides: Vec<(String, bool)> = self.user_open.iter().map(|(k, v)| (k.clone(), *v)).collect();
        for (key, open) in overrides {
            for item in &mut self.items {
                if item.node_key() == key && item.is_group() {
                    item.open = open;
                }
            }
        }
    }

    /// Return the comment ids (without "cmt:" prefix) that the user has
    /// explicitly opened.  Used by `build_comment_sidebar` to include their
    /// direct replies even when the cursor isn't on that branch.
    pub fn opened_comment_ids(&self) -> Vec<String> {
        self.user_open
            .iter()
            .filter_map(|(k, &v)| if v { k.strip_prefix("cmt:").map(|s| s.to_string()) } else { None })
            .collect()
    }

    // ------------------------------------------------- book-wide kind view

    /// Enter book-wide kind view: save normal items and replace with an empty list.
    pub fn enter_book_kind(&mut self, kind: OutlineKind) {
        if self.book_kind.is_some() {
            return;
        }
        let saved_items = std::mem::take(&mut self.items);
        let saved_sel = self.sel;
        self.book_kind = Some(BookKindMode { kind, saved_items, saved_sel, added: Default::default() });
        self.items = Vec::new();
        self.sel = 0;
        self.scroll = 0;
        self.kept = None;
        self.scrolled = false;
        self.filter.clear();
        self.typing = false;
    }

    /// Exit book-wide kind view: restore normal items.
    pub fn exit_book_kind(&mut self) {
        if let Some(bkm) = self.book_kind.take() {
            self.items = bkm.saved_items;
            self.sel = bkm.saved_sel;
            self.kept = None;
            self.scrolled = false;
        }
    }

    pub fn book_kind_has_href(&self, href: &str) -> bool {
        self.book_kind.as_ref().is_some_and(|bk| bk.added.contains(href))
    }

    pub fn book_kind_mark_href(&mut self, href: &str) {
        if let Some(bk) = &mut self.book_kind {
            bk.added.insert(href.to_string());
        }
    }

    // ------------------------------------------------- pure logic

    /// Indices of outline items visible in the tree with the current filter
    /// applied.  Without a filter, only expanded branches are shown.  With a
    /// filter, matching items are shown together with all their ancestors
    /// (ancestors are shown open regardless of their fold state).
    pub fn visible_items(&self) -> Vec<usize> {
        if self.filter.is_empty() {
            self.visible_in_tree()
        } else {
            self.visible_filtered()
        }
    }

    /// DFS walk of the tree, including only open branches.
    fn visible_in_tree(&self) -> Vec<usize> {
        let roots: Vec<usize> =
            self.items.iter().enumerate().filter(|(_, it)| it.parent.is_none()).map(|(i, _)| i).collect();
        let mut result = Vec::new();
        self.collect_visible(&roots, &mut result);
        result
    }

    fn collect_visible(&self, nodes: &[usize], result: &mut Vec<usize>) {
        for &i in nodes {
            result.push(i);
            if self.items[i].open {
                let children = self.items[i].children.clone();
                self.collect_visible(&children, result);
            }
        }
    }

    /// DFS walk including only items that match the filter or are ancestors of
    /// a matching item.
    fn visible_filtered(&self) -> Vec<usize> {
        use std::collections::HashSet;
        let filter = self.filter.to_lowercase();
        // Items that match (excluding parts, which aren't searched)
        let matching: HashSet<usize> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, it)| !it.is_part() && it.label.to_lowercase().contains(&filter))
            .map(|(i, _)| i)
            .collect();
        // Include every ancestor of a matching item
        let mut to_show: HashSet<usize> = matching.clone();
        for &i in &matching {
            let mut cur = i;
            while let Some(p) = self.items[cur].parent {
                to_show.insert(p);
                cur = p;
            }
        }
        let roots: Vec<usize> =
            self.items.iter().enumerate().filter(|(_, it)| it.parent.is_none()).map(|(i, _)| i).collect();
        let mut result = Vec::new();
        self.collect_filtered(&roots, &to_show, &mut result);
        result
    }

    fn collect_filtered(&self, nodes: &[usize], to_show: &std::collections::HashSet<usize>, result: &mut Vec<usize>) {
        for &i in nodes {
            if to_show.contains(&i) {
                result.push(i);
                // Always recurse into children when filtering (ancestors open automatically)
                let children = self.items[i].children.clone();
                self.collect_filtered(&children, to_show, result);
            }
        }
    }

    /// The outline item for where the cursor is (scrollspy): the last item
    /// on `page_href` whose heading starts at or above `cursor`.
    pub fn current_item(&self, page_href: &str, cursor: usize, top: usize) -> usize {
        let mut best: Option<usize> = None;
        let mut best_line: Option<usize> = None;
        for (i, it) in self.items.iter().enumerate() {
            if it.current {
                best = Some(i);
                best_line = None; // reset so a heading_line match can still win
            }
            if let (Some(l), Some(href)) = (it.heading_line, &it.href) {
                if href == page_href && l <= cursor.max(top) {
                    // prefer the highest line number at or below the cursor
                    if best_line.is_none_or(|bl| l >= bl) {
                        best = Some(i);
                        best_line = Some(l);
                    }
                }
            }
        }
        best.unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::OutlineKind;

    /// Minimal leaf node (no children, no parent)
    fn leaf(label: &str, current: bool, heading_line: Option<usize>, href: Option<&str>) -> SidebarItem {
        SidebarItem {
            depth: 0,
            label: label.to_string(),
            href: href.map(|s| s.to_string()),
            anchor: None,
            heading_line,
            kind: OutlineKind::Chapter,
            current,
            parent: None,
            children: vec![],
            open: false,
            reply_count: 0,
        }
    }

    // ------------------------------------------------- visible_items (no filter)

    #[test]
    fn visible_items_no_filter_flat() {
        // Two root items, both open=false (no children so open doesn't matter)
        let o =
            Outline { items: vec![leaf("A", false, None, None), leaf("B", false, None, None)], ..Default::default() };
        assert_eq!(o.visible_items(), vec![0, 1]);
    }

    #[test]
    fn visible_items_closed_group_hides_children() {
        // Parent (index 0) is closed; child (index 1) should be hidden.
        let items = vec![
            SidebarItem {
                depth: 0,
                label: "parent".into(),
                href: None,
                anchor: None,
                heading_line: None,
                kind: OutlineKind::Chapter,
                current: false,
                parent: None,
                children: vec![1],
                open: false,
                reply_count: 0,
            },
            SidebarItem {
                depth: 1,
                label: "child".into(),
                href: None,
                anchor: None,
                heading_line: None,
                kind: OutlineKind::Chapter,
                current: false,
                parent: Some(0),
                children: vec![],
                open: false,
                reply_count: 0,
            },
        ];
        let o = Outline { items, ..Default::default() };
        assert_eq!(o.visible_items(), vec![0]); // child hidden
    }

    #[test]
    fn visible_items_open_group_shows_children() {
        let items = vec![
            SidebarItem {
                depth: 0,
                label: "parent".into(),
                href: None,
                anchor: None,
                heading_line: None,
                kind: OutlineKind::Chapter,
                current: false,
                parent: None,
                children: vec![1],
                open: true, // open!
                reply_count: 0,
            },
            SidebarItem {
                depth: 1,
                label: "child".into(),
                href: None,
                anchor: None,
                heading_line: None,
                kind: OutlineKind::Chapter,
                current: false,
                parent: Some(0),
                children: vec![],
                open: false,
                reply_count: 0,
            },
        ];
        let o = Outline { items, ..Default::default() };
        assert_eq!(o.visible_items(), vec![0, 1]);
    }

    // ------------------------------------------------- visible_items (filter)

    #[test]
    fn filter_shows_match_and_ancestor() {
        // items: Part (0) → Chapter (1) → Section (2 "scrubbing")
        let items = vec![
            SidebarItem {
                depth: 0,
                label: "Part 1".into(),
                href: None,
                anchor: None,
                heading_line: None,
                kind: OutlineKind::Part,
                current: false,
                parent: None,
                children: vec![1],
                open: false,
                reply_count: 0,
            },
            SidebarItem {
                depth: 1,
                label: "Chapter".into(),
                href: Some("ch.html".into()),
                anchor: None,
                heading_line: None,
                kind: OutlineKind::Chapter,
                current: false,
                parent: Some(0),
                children: vec![2],
                open: false,
                reply_count: 0,
            },
            SidebarItem {
                depth: 2,
                label: "scrubbing data".into(),
                href: Some("ch.html".into()),
                anchor: None,
                heading_line: Some(10),
                kind: OutlineKind::Chapter,
                current: false,
                parent: Some(1),
                children: vec![],
                open: false,
                reply_count: 0,
            },
        ];
        let o = Outline { items, filter: "scrub".into(), ..Default::default() };
        // Part (index 0) is an ancestor of the match, so it's shown too.
        // Chapter (index 1) is an ancestor of the match, so it's shown.
        assert_eq!(o.visible_items(), vec![0, 1, 2]);
    }

    #[test]
    fn filter_excludes_non_matching_branch() {
        let items = vec![
            SidebarItem {
                depth: 0,
                label: "Chapter A".into(),
                href: Some("a.html".into()),
                anchor: None,
                heading_line: None,
                kind: OutlineKind::Chapter,
                current: false,
                parent: None,
                children: vec![],
                open: false,
                reply_count: 0,
            },
            SidebarItem {
                depth: 0,
                label: "other".into(),
                href: Some("b.html".into()),
                anchor: None,
                heading_line: None,
                kind: OutlineKind::Chapter,
                current: false,
                parent: None,
                children: vec![],
                open: false,
                reply_count: 0,
            },
        ];
        let o = Outline { items, filter: "chapter".into(), ..Default::default() };
        assert_eq!(o.visible_items(), vec![0]);
    }

    // ------------------------------------------------- tree fold

    #[test]
    fn toggle_node_open_flips_and_records() {
        let items = vec![SidebarItem {
            depth: 0,
            label: "group".into(),
            href: Some("g.html".into()),
            anchor: None,
            heading_line: None,
            kind: OutlineKind::Chapter,
            current: false,
            parent: None,
            children: vec![1],
            open: false,
            reply_count: 0,
        }];
        // Push a placeholder child so we can clone
        let mut o = Outline { items, ..Default::default() };
        o.items.push(leaf("child", false, None, Some("g.html")));
        o.items[0].children = vec![1];
        o.items[1].parent = Some(0);

        o.toggle_node_open(0);
        assert!(o.items[0].open);
        assert_eq!(o.user_open.get("ch:g.html"), Some(&true));

        o.toggle_node_open(0);
        assert!(!o.items[0].open);
        assert_eq!(o.user_open.get("ch:g.html"), Some(&false));
    }

    #[test]
    fn set_all_open_clears_user_open() {
        let mut items = vec![SidebarItem {
            depth: 0,
            label: "group".into(),
            href: Some("g.html".into()),
            anchor: None,
            heading_line: None,
            kind: OutlineKind::Chapter,
            current: false,
            parent: None,
            children: vec![1],
            open: false,
            reply_count: 0,
        }];
        items.push(leaf("child", false, None, Some("g.html")));
        let mut o = Outline { items, ..Default::default() };
        o.user_open.insert("ch:g.html".into(), false);

        o.set_all_open(true);
        assert!(o.items[0].open);
        // set_all_open(true) records each group's key so opened_comment_ids works
        assert_eq!(o.user_open.get("ch:g.html"), Some(&true));
    }

    // ------------------------------------------------- current_item

    #[test]
    fn current_item_uses_heading_line() {
        let o = Outline {
            items: vec![
                leaf("ch1", true, None, Some("p1")),
                leaf("sec1", false, Some(5), Some("p1")),
                leaf("sec2", false, Some(15), Some("p1")),
            ],
            ..Default::default()
        };
        assert_eq!(o.current_item("p1", 10, 10), 1);
        assert_eq!(o.current_item("p1", 20, 20), 2);
    }

    #[test]
    fn current_item_falls_back_to_current_flag() {
        let o = Outline { items: vec![leaf("ch1", true, None, Some("p1"))], ..Default::default() };
        assert_eq!(o.current_item("p1", 0, 0), 0);
    }

    // ------------------------------------------------- scroll

    #[test]
    fn scroll_by_positive_increases() {
        let mut o = Outline::default();
        o.set_rows(vec![0; 20]);
        o.scroll_by(5);
        assert_eq!(o.scroll_offset(), 5);
        assert!(o.scrolled, "should be marked as user-scrolled");
    }

    #[test]
    fn scroll_by_negative_clamps_at_zero() {
        let mut o = Outline::default();
        o.scroll_by(-5);
        assert_eq!(o.scroll_offset(), 0, "can't scroll past the top");
    }

    // ------------------------------------------------- visibility

    #[test]
    fn toggle_visible_flips() {
        let mut o = Outline::new(true, 34, false, true);
        assert!(o.is_visible());
        o.toggle_visible();
        assert!(!o.is_visible());
        o.toggle_visible();
        assert!(o.is_visible());
    }

    #[test]
    fn selected_and_select() {
        let mut o =
            Outline { items: vec![leaf("a", false, None, None), leaf("b", false, None, None)], ..Default::default() };
        o.select(1);
        assert_eq!(o.selected(), 1);
    }

    // ------------------------------------------------- thumb

    #[test]
    fn thumb_none_when_fits() {
        let o = Outline::default();
        let r = Rect::new(0, 0, 36, 10);
        assert!(o.thumb(r).is_none());
    }

    #[test]
    fn thumb_some_when_longer() {
        let mut o = Outline::default();
        o.set_rows(vec![0; 50]);
        let r = Rect::new(0, 0, 36, 10);
        assert!(o.thumb(r).is_some(), "thumb should be present");
    }

    // ------------------------------------------------- comment cache

    #[test]
    fn comment_cache_round_trip() {
        let mut o = Outline::default();
        let id = Some("hn:1".to_string());
        let items = vec![leaf("reply", false, None, None)];
        o.set_comment_cache(id.clone(), items.clone());
        assert!(o.has_comment_cache(&id));
        assert_eq!(o.comment_cache().len(), 1);
        o.clear_comment();
        assert!(!o.has_comment_cache(&id));
    }

    // ------------------------------------------------- node_key

    #[test]
    fn node_key_chapter_vs_comment() {
        let ch = SidebarItem {
            depth: 0,
            label: "chapter".into(),
            href: Some("ch.html".into()),
            anchor: None,
            heading_line: None,
            kind: OutlineKind::Chapter,
            current: false,
            parent: None,
            children: vec![],
            open: false,
            reply_count: 0,
        };
        assert_eq!(ch.node_key(), "ch:ch.html");

        let cmt = SidebarItem {
            depth: 1,
            label: "alice".into(),
            href: Some("discussion.html".into()),
            anchor: Some("cmt-42".into()),
            heading_line: Some(5),
            kind: OutlineKind::Comment,
            current: false,
            parent: None,
            children: vec![],
            open: false,
            reply_count: 0,
        };
        assert_eq!(cmt.node_key(), "cmt:cmt-42");
    }

    // ------------------------------------------------- apply_user_open

    #[test]
    fn apply_user_open_overrides_auto_state() {
        // Build a group, auto-open = true; user_open says false.
        let items = vec![SidebarItem {
            depth: 0,
            label: "group".into(),
            href: Some("g.html".into()),
            anchor: None,
            heading_line: None,
            kind: OutlineKind::Chapter,
            current: false,
            parent: None,
            children: vec![1],
            open: true, // auto-open from branch
            reply_count: 0,
        }];
        let mut o = Outline { items, ..Default::default() };
        o.items.push(leaf("child", false, None, Some("g.html")));
        o.items[0].children = vec![1];
        o.items[1].parent = Some(0);
        o.user_open.insert("ch:g.html".into(), false); // user closed it

        o.apply_user_open();
        assert!(!o.items[0].open, "user_open=false should override auto-open=true");
    }

    // ------------------------------------------------- virtual groups (reply_count)

    #[test]
    fn comment_with_reply_count_is_group() {
        // A comment with no children in items but reply_count > 0 is a group.
        let cmt = SidebarItem {
            depth: 1,
            label: "bob".into(),
            href: Some("hn.html".into()),
            anchor: Some("cmt-99".into()),
            heading_line: Some(10),
            kind: OutlineKind::Comment,
            current: false,
            parent: None,
            children: vec![],
            open: false,
            reply_count: 5,
        };
        assert!(cmt.is_group(), "reply_count > 0 makes it a group");
    }

    #[test]
    fn toggle_virtual_group_records_key() {
        // toggle_node_open should work for a comment with reply_count > 0.
        let items = vec![SidebarItem {
            depth: 1,
            label: "bob".into(),
            href: Some("hn.html".into()),
            anchor: Some("cmt-99".into()),
            heading_line: Some(10),
            kind: OutlineKind::Comment,
            current: false,
            parent: None,
            children: vec![],
            open: false,
            reply_count: 3,
        }];
        let mut o = Outline { items, ..Default::default() };
        o.toggle_node_open(0);
        assert!(o.items[0].open, "virtual group should open");
        assert_eq!(o.user_open.get("cmt:cmt-99"), Some(&true));
    }

    #[test]
    fn opened_comment_ids_returns_open_comments() {
        let mut o = Outline::default();
        o.user_open.insert("cmt:cmt-42".into(), true);
        o.user_open.insert("cmt:cmt-99".into(), false); // closed, not returned
        o.user_open.insert("ch:page.html".into(), true); // chapter, not a comment
        let mut ids = o.opened_comment_ids();
        ids.sort();
        assert_eq!(ids, vec!["cmt-42".to_string()]);
    }

    #[test]
    fn set_all_open_true_records_virtual_group() {
        // set_all_open(true) should record virtual groups (reply_count > 0)
        // in user_open so that opened_comment_ids returns them.
        let items = vec![SidebarItem {
            depth: 1,
            label: "bob".into(),
            href: Some("hn.html".into()),
            anchor: Some("cmt-55".into()),
            heading_line: Some(5),
            kind: OutlineKind::Comment,
            current: false,
            parent: None,
            children: vec![],
            open: false,
            reply_count: 2,
        }];
        let mut o = Outline { items, ..Default::default() };
        o.set_all_open(true);
        assert!(o.items[0].open);
        assert_eq!(o.user_open.get("cmt:cmt-55"), Some(&true));
        assert_eq!(o.opened_comment_ids(), vec!["cmt-55".to_string()]);
    }
}
