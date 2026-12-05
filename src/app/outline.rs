//! The outline (sidebar): items, selection, filter, scroll, and comment cache.
//!
//! `Outline` owns all the sidebar state. Its pure methods (visible items,
//! current item) take what they need as arguments so they can be tested
//! without an `App`. Building items and drawing are done by `App` and
//! `ui.rs`; they read from and write to the public fields here.

use super::SidebarItem;

/// Sidebar / outline state.
#[derive(Default)]
pub struct Outline {
    /// Outline panel is showing
    pub visible: bool,
    /// Width in columns
    pub width: u16,
    /// Selected item index
    pub sel: usize,
    /// First visible row (scroll offset into `rows`)
    pub scroll: usize,
    /// For discussion pages: the comment the cursor was in when the outline
    /// was last built. The comment subtree is only rebuilt when this changes.
    pub comment_id: Option<String>,
    /// Cached comment items (valid while `comment_id` matches)
    pub comment_cache: Vec<SidebarItem>,
    /// What the outline last kept in view: (item, lines, rows, focus). Only
    /// when that changes does it scroll to the item again, so scrolling it
    /// with the mouse stays.
    pub kept: Option<(usize, usize, usize, bool)>,
    /// You scrolled the outline (wheel, scrollbar): it stays there until the
    /// item you're on changes, also when the window does
    pub scrolled: bool,
    /// All outline items for the current book and page
    pub items: Vec<SidebarItem>,
    /// Which item each row of the outline shows (long titles can wrap)
    pub rows: Vec<usize>,
    /// Long titles wrap to multiple rows
    pub wrap: bool,
    /// Show bookmark marks (bullets) next to items
    pub marks: bool,
    /// Live filter text in the outline (`/` to type)
    pub filter: String,
    /// Actively typing the outline filter
    pub typing: bool,
}

impl Outline {
    pub fn new(visible: bool, width: u16, wrap: bool, marks: bool) -> Self {
        Outline { visible, width, wrap, marks, ..Default::default() }
    }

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
}
