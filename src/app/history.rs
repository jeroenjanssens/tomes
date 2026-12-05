//! Navigation history: back and forward through books and positions.
//!
//! `History` owns the entry list and index; `App` decides when to record
//! and what to do with entries returned by `step_back`/`step_forward`.
//! No flag is checked inside `record` — callers choose whether to call it.

use super::HistoryEntry;

/// Session-only navigation history (not saved). Entries record where you
/// were; going back/forward moves the index without adding new entries.
#[derive(Default)]
pub struct History {
    entries: Vec<HistoryEntry>,
    /// Points at the current position. `entries.len()` means "at the tip"
    /// (after the last recorded entry).
    idx: usize,
}

impl History {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record an entry at the current index, truncating any forward history.
    /// Consecutive duplicates are not recorded. Capped at 100 entries.
    /// The caller is responsible for not calling this during back/forward.
    pub fn record(&mut self, entry: HistoryEntry) {
        self.entries.truncate(self.idx);
        if self.entries.last() != Some(&entry) {
            self.entries.push(entry);
            if self.entries.len() > 100 {
                self.entries.remove(0);
            }
        }
        self.idx = self.entries.len();
    }

    /// At the tip, insert `entry` if it differs from the last entry.
    /// Used by `back()` to anchor "where we are" so forward returns here.
    pub fn anchor_tip(&mut self, entry: HistoryEntry) {
        if self.idx == self.entries.len() && self.entries.last() != Some(&entry) {
            self.entries.push(entry);
        }
    }

    /// Go back one step. Returns the entry to navigate to, or `None` if
    /// already at the start.
    pub fn step_back(&mut self) -> Option<HistoryEntry> {
        if self.idx == 0 {
            return None;
        }
        self.idx -= 1;
        Some(self.entries[self.idx].clone())
    }

    /// Go forward one step. Returns the entry to navigate to, or `None` if
    /// already at the tip.
    pub fn step_forward(&mut self) -> Option<HistoryEntry> {
        if self.idx + 1 >= self.entries.len() {
            return None;
        }
        self.idx += 1;
        Some(self.entries[self.idx].clone())
    }

    pub fn at_tip(&self) -> bool {
        self.idx == self.entries.len()
    }

    // Used in unit tests; not needed in production code but public for visibility.
    #[allow(dead_code)]
    pub fn idx(&self) -> usize {
        self.idx
    }

    /// Set the index (clamped to valid range). Used by the history picker
    /// to jump to a specific entry.
    pub fn set_idx(&mut self, idx: usize) {
        self.idx = idx.min(self.entries.len());
    }

    pub fn entries(&self) -> &[HistoryEntry] {
        &self.entries
    }

    // Used in tests; not needed in production code but public for test inspection.
    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Location;

    fn book(key: &str, page: &str) -> HistoryEntry {
        HistoryEntry::Book { key: key.to_string(), loc: Location { page: page.to_string(), ..Default::default() } }
    }

    #[test]
    fn record_basic() {
        let mut h = History::new();
        h.record(book("a", "p1"));
        assert_eq!(h.idx(), 1);
        assert_eq!(h.len(), 1);
        assert!(h.at_tip());
    }

    #[test]
    fn no_consecutive_duplicate() {
        let mut h = History::new();
        h.record(book("a", "p1"));
        h.record(book("a", "p1"));
        assert_eq!(h.len(), 1);
    }

    #[test]
    fn back_and_forward() {
        let mut h = History::new();
        h.record(book("a", "p1"));
        h.record(book("a", "p2"));
        h.record(book("b", "p1"));
        assert!(h.at_tip()); // idx=3, len=3
        assert_eq!(h.step_back(), Some(book("b", "p1"))); // idx=2
        assert_eq!(h.step_back(), Some(book("a", "p2"))); // idx=1
        assert_eq!(h.step_forward(), Some(book("b", "p1"))); // idx=2
                                                             // idx+1=3 >= len=3: can't go forward past the last entry
        assert_eq!(h.step_forward(), None);
        // idx=2, len=3: not at the tip (the tip is idx=len)
        assert!(!h.at_tip());
    }

    #[test]
    fn record_truncates_forward() {
        let mut h = History::new();
        h.record(book("a", "p1"));
        h.record(book("a", "p2"));
        h.step_back();
        h.record(book("b", "p1")); // truncates p2
        assert_eq!(h.len(), 2);
        assert_eq!(h.step_forward(), None);
    }

    #[test]
    fn anchor_tip_inserts_new() {
        let mut h = History::new();
        h.record(book("a", "p1"));
        h.anchor_tip(book("b", "p1"));
        assert_eq!(h.len(), 2);
        h.anchor_tip(book("b", "p1")); // duplicate: not added
        assert_eq!(h.len(), 2);
    }

    #[test]
    fn anchor_tip_only_at_tip() {
        let mut h = History::new();
        h.record(book("a", "p1"));
        h.record(book("a", "p2"));
        h.step_back(); // idx=1, not at tip
        h.anchor_tip(book("b", "p1")); // should NOT insert (not at tip)
        assert_eq!(h.len(), 2);
    }

    #[test]
    fn capped_at_100() {
        let mut h = History::new();
        for i in 0..110u32 {
            h.record(book("a", &i.to_string()));
        }
        assert_eq!(h.len(), 100);
        assert!(h.at_tip());
    }

    #[test]
    fn set_idx_clamps() {
        let mut h = History::new();
        h.record(book("a", "p1"));
        h.set_idx(999);
        assert_eq!(h.idx(), 1);
    }
}
