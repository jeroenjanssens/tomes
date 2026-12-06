use crate::layout::{HeadingKind, TargetKind};

use super::*;

impl App {
    // ---------------------------------------------------------------- folding

    pub(crate) fn toggle_unit(&mut self, unit: u32) {
        let set = self.toggled.entry(self.page.href.clone()).or_default();
        if !set.remove(&unit) {
            set.insert(unit);
        }
        self.layout_dirty = true;
    }

    pub(crate) fn fold_heading(&mut self, h: usize, want: Option<bool>) {
        let info = &self.layout.headings[h];
        if info.level <= 1 {
            return;
        }
        let unit = info.unit;
        let line = info.line;
        let set = self.folded.entry(self.page.href.clone()).or_default();
        let is = set.contains(&unit);
        let fold = want.unwrap_or(!is);
        if fold {
            set.insert(unit);
        } else {
            set.remove(&unit);
        }
        self.layout_dirty = true;
        self.ensure_layout();
        // Keep the cursor on the heading
        if fold {
            if let Some(hh) = self.layout.headings.iter().find(|x| x.unit == unit) {
                self.cursor = hh.line;
            } else {
                self.cursor = line.min(self.layout.lines.len().saturating_sub(1));
            }
            self.clamp();
        }
    }

    /// Fold or unfold a comment by its id
    pub(crate) fn fold_comment_id(&mut self, id: &str, want: Option<bool>) {
        let set = self.folded_comments.entry(self.page.href.clone()).or_default();
        let is = set.contains(id);
        let fold = want.unwrap_or(!is);
        if fold {
            set.insert(id.to_string());
        } else {
            set.remove(id);
        }
        self.layout_dirty = true;
        self.ensure_layout();
        // Keep cursor on the comment's author line
        if let Some(h) = self
            .layout
            .headings
            .iter()
            .find(|h| matches!(&h.kind, crate::layout::HeadingKind::Comment { id: cid } if cid == id))
        {
            self.cursor = h.line;
            self.clamp();
        }
    }

    pub(crate) fn fold_at_cursor(&mut self, want: Option<bool>) {
        // Check if the cursor is on a comment author line
        if let Some(h) =
            self.layout.lines.get(self.cursor).and_then(|l| l.heading).and_then(|hi| self.layout.headings.get(hi))
        {
            if let crate::layout::HeadingKind::Comment { id } = &h.kind {
                let id = id.clone();
                self.fold_comment_id(&id, want);
                return;
            }
        }
        // Also check the nearest comment heading above
        if let Some(hi) = self.layout.headings
            [..=self.layout.headings.iter().rposition(|h| h.line <= self.cursor).unwrap_or(0)]
            .iter()
            .rposition(|h| matches!(&h.kind, crate::layout::HeadingKind::Comment { .. }) && h.line <= self.cursor)
        {
            let h = &self.layout.headings[hi];
            if let crate::layout::HeadingKind::Comment { id } = &h.kind {
                // Only fold if cursor is within this comment's region
                let id = id.clone();
                self.fold_comment_id(&id, want);
                return;
            }
        }

        if let Some(t) = self.layout.target_at(self.cursor) {
            let tg = &self.layout.targets[t];
            let unit = tg.unit;
            match &tg.kind {
                TargetKind::Term { foldable: true, .. }
                | TargetKind::Code { foldable: true, .. }
                | TargetKind::Callout { .. }
                | TargetKind::Table { foldable: true, .. } => {
                    self.toggle_unit(unit);
                    self.ensure_layout();
                    if let Some(l) = self.layout.units.get(&unit) {
                        if self.cursor < *l || matches!(want, Some(true)) {
                            self.cursor = *l;
                        }
                    }
                    self.clamp();
                    return;
                }
                TargetKind::Heading => {
                    if let Some(h) = self.layout.headings.iter().position(|h| h.unit == unit) {
                        self.fold_heading(h, want);
                        return;
                    }
                }
                _ => {}
            }
        }
        // The section the cursor is in
        let mut h = self.layout.heading_at(self.cursor);
        while let Some(i) = h {
            if self.layout.headings[i].level >= 2 {
                break;
            }
            h = None;
        }
        match h {
            Some(i) => self.fold_heading(i, want),
            None => self.toast("Nothing to fold here"),
        }
    }

    pub(crate) fn fold_all(&mut self, fold: bool) {
        // Check if the page has comments
        let has_comments =
            self.layout.headings.iter().any(|h| matches!(&h.kind, crate::layout::HeadingKind::Comment { .. }));
        if has_comments {
            let set = self.folded_comments.entry(self.page.href.clone()).or_default();
            set.clear();
            if fold {
                for h in &self.layout.headings {
                    if matches!(&h.kind, crate::layout::HeadingKind::Comment { .. }) && h.level == 1 {
                        if let crate::layout::HeadingKind::Comment { id } = &h.kind {
                            set.insert(id.clone());
                        }
                    }
                }
            }
            self.layout_dirty = true;
            self.ensure_layout();
            return;
        }
        let set = self.folded.entry(self.page.href.clone()).or_default();
        set.clear();
        if fold {
            for h in &self.layout.headings {
                if h.level == 2 {
                    set.insert(h.unit);
                }
            }
            // Also fold all foldable tables that are open by default
            let table_units: Vec<(u32, bool)> = self
                .layout
                .targets
                .iter()
                .filter_map(|t| {
                    if let TargetKind::Table { foldable: true, default_folded, .. } = &t.kind {
                        Some((t.unit, *default_folded))
                    } else {
                        None
                    }
                })
                .collect();
            if !table_units.is_empty() {
                let ts = self.toggled.entry(self.page.href.clone()).or_default();
                for (u, def_folded) in table_units {
                    if !def_folded {
                        ts.insert(u);
                    }
                    // If def_folded=true, it's already folded by default; don't toggle
                }
            }
        } else {
            self.toggled.remove(&self.page.href);
        }
        self.layout_dirty = true;
        self.ensure_layout();
    }

    // ---------------------------------------------------------------- comment navigation

    /// Navigate through comments: parent, next/prev at the same level, root
    pub(crate) fn comment_navigate(&mut self, dir: CommentNav) {
        // Find the comment the cursor is currently in
        let cur_hi = self.layout.headings[..]
            .iter()
            .rposition(|h| matches!(&h.kind, HeadingKind::Comment { .. }) && h.line <= self.cursor);
        let Some(cur_hi) = cur_hi else {
            self.toast("Not in a comment");
            return;
        };
        let cur_level = self.layout.headings[cur_hi].level;

        match dir {
            CommentNav::Parent => {
                let target = self.layout.headings[..cur_hi]
                    .iter()
                    .rposition(|h| matches!(&h.kind, HeadingKind::Comment { .. }) && h.level < cur_level);
                match target {
                    Some(i) => {
                        self.push_jump();
                        self.cursor = self.layout.headings[i].line;
                        self.top = self.cursor.saturating_sub(1);
                        self.clamp();
                    }
                    None => self.toast("No parent comment"),
                }
            }
            CommentNav::Root => {
                let target = self.layout.headings[..=cur_hi]
                    .iter()
                    .rposition(|h| matches!(&h.kind, HeadingKind::Comment { .. }) && h.level == 1);
                match target {
                    Some(i) => {
                        self.push_jump();
                        self.cursor = self.layout.headings[i].line;
                        self.top = self.cursor.saturating_sub(1);
                        self.clamp();
                    }
                    None => self.toast("Already at the root"),
                }
            }
            CommentNav::Next => {
                let target = self.layout.headings[cur_hi + 1..]
                    .iter()
                    .position(|h| matches!(&h.kind, HeadingKind::Comment { .. }) && h.level == cur_level);
                match target {
                    Some(rel) => {
                        self.push_jump();
                        self.cursor = self.layout.headings[cur_hi + 1 + rel].line;
                        self.top = self.cursor.saturating_sub(1);
                        self.clamp();
                    }
                    None => self.toast("No next comment at this level"),
                }
            }
            CommentNav::Prev => {
                let target = self.layout.headings[..cur_hi]
                    .iter()
                    .rposition(|h| matches!(&h.kind, HeadingKind::Comment { .. }) && h.level == cur_level);
                match target {
                    Some(i) => {
                        self.push_jump();
                        self.cursor = self.layout.headings[i].line;
                        self.top = self.cursor.saturating_sub(1);
                        self.clamp();
                    }
                    None => self.toast("No previous comment at this level"),
                }
            }
        }
    }
}
