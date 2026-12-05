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

    pub(crate) fn fold_at_cursor(&mut self, want: Option<bool>) {
        if let Some(t) = self.layout.target_at(self.cursor) {
            let tg = &self.layout.targets[t];
            let unit = tg.unit;
            match &tg.kind {
                TargetKind::Term { foldable: true, .. }
                | TargetKind::Code { foldable: true, .. }
                | TargetKind::Callout => {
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
        let set = self.folded.entry(self.page.href.clone()).or_default();
        set.clear();
        if fold {
            for h in &self.layout.headings {
                if h.level == 2 {
                    set.insert(h.unit);
                }
            }
        } else {
            self.toggled.remove(&self.page.href);
        }
        self.layout_dirty = true;
        self.ensure_layout();
    }
}
