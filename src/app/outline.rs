//! The outline (sidebar): items, selection, filter, scroll, and comment cache.
//!
//! `Outline` owns all the sidebar state and provides methods for the scroll
//! management, thumb calculation, and comment cache that would otherwise
//! require three separate fields to coordinate. Fields that are only
//! interesting to `sidebar.rs` or the outline itself are private; the ones
//! that drawing and key handling read directly stay `pub`.

use ratatui::layout::Rect;

use super::SidebarItem;

/// Sidebar / outline state.
#[derive(Default)]
pub struct Outline {
    // ----- public: read directly by drawing and key handling -----
    /// Width in columns (read by geometry.rs, written by mouse resize)
    pub width: u16,
    /// All outline items for the current book and page (complex tree
    /// navigation in keys.rs reads and filters this directly)
    pub items: Vec<SidebarItem>,
    /// Long titles wrap to multiple rows (toggled in keys.rs)
    pub wrap: bool,
    /// Show bookmark marks (bullets) next to items (toggled in keys.rs)
    pub marks: bool,
    /// Live filter text (pushed/popped character by character in keys.rs)
    pub filter: String,
    /// Actively typing the outline filter
    pub typing: bool,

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

    // ------------------------------------------------- pure logic

    /// Indices of outline items visible under the current filter (all if no
    /// filter); part headers are excluded from filter results.
    pub fn visible_items(&self) -> Vec<usize> {
        if self.filter.is_empty() {
            (0..self.items.len()).collect()
        } else {
            let filter = self.filter.to_lowercase();
            self.items
                .iter()
                .enumerate()
                .filter(|(_, it)| !it.is_part && it.label.to_lowercase().contains(&filter))
                .map(|(i, _)| i)
                .collect()
        }
    }

    /// The outline item for where the cursor is (scrollspy): the last item
    /// on `page_href` whose heading starts at or above `cursor`.
    pub fn current_item(&self, page_href: &str, cursor: usize, top: usize) -> usize {
        let mut best = None;
        for (i, it) in self.items.iter().enumerate() {
            if it.current {
                best = Some(i);
            }
            if let (Some(l), Some(href)) = (it.heading_line, &it.href) {
                if href == page_href && l <= cursor.max(top) {
                    best = Some(i);
                }
            }
        }
        best.unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(label: &str, current: bool, heading_line: Option<usize>, href: Option<&str>) -> SidebarItem {
        SidebarItem {
            depth: 0,
            label: label.to_string(),
            href: href.map(|s| s.to_string()),
            anchor: None,
            heading_line,
            is_part: false,
            current,
            is_comment: false,
        }
    }

    #[test]
    fn visible_items_no_filter() {
        let o =
            Outline { items: vec![item("A", false, None, None), item("B", false, None, None)], ..Default::default() };
        assert_eq!(o.visible_items(), vec![0, 1]);
    }

    #[test]
    fn visible_items_with_filter() {
        let o = Outline {
            items: vec![item("scrubbing data", false, None, None), item("other", false, None, None)],
            filter: "scrub".to_string(),
            ..Default::default()
        };
        let v = o.visible_items();
        assert_eq!(v, vec![0]);
    }

    #[test]
    fn current_item_uses_heading_line() {
        let o = Outline {
            items: vec![
                item("ch1", true, None, Some("p1")),
                item("sec1", false, Some(5), Some("p1")),
                item("sec2", false, Some(15), Some("p1")),
            ],
            ..Default::default()
        };
        // cursor at line 10: sec1 heading (5) is in view, sec2 (15) is not
        assert_eq!(o.current_item("p1", 10, 10), 1);
        // cursor at line 20: sec2 heading (15) is in view
        assert_eq!(o.current_item("p1", 20, 20), 2);
    }

    #[test]
    fn current_item_falls_back_to_current_flag() {
        let o = Outline { items: vec![item("ch1", true, None, Some("p1"))], ..Default::default() };
        assert_eq!(o.current_item("p1", 0, 0), 0);
    }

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
            Outline { items: vec![item("a", false, None, None), item("b", false, None, None)], ..Default::default() };
        o.select(1);
        assert_eq!(o.selected(), 1);
    }

    #[test]
    fn thumb_none_when_fits() {
        let o = Outline::default(); // no rows
        let r = Rect::new(0, 0, 36, 10);
        assert!(o.thumb(r).is_none());
    }

    #[test]
    fn thumb_some_when_longer() {
        let mut o = Outline::default();
        o.set_rows(vec![0; 50]); // 50 items, only 9 visible rows
        let r = Rect::new(0, 0, 36, 10); // height=10 → rows=9
        let result = o.thumb(r);
        assert!(result.is_some(), "thumb should be present");
    }

    #[test]
    fn comment_cache_round_trip() {
        let mut o = Outline::default();
        let id = Some("hn:1".to_string());
        let items = vec![item("reply", false, None, None)];
        o.set_comment_cache(id.clone(), items.clone());
        assert!(o.has_comment_cache(&id));
        assert_eq!(o.comment_cache().len(), 1);
        o.clear_comment();
        assert!(!o.has_comment_cache(&id));
    }
}
