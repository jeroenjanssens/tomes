use super::*;

impl App {
    // ---------------------------------------------------------------- search

    pub fn refresh_search(&mut self) {
        let Some(s) = &self.search else { return };
        let pat = s.pattern.clone();
        let hits = self.find_hits(&pat);
        self.search = Some(SearchState { pattern: pat, hits });
    }

    pub(crate) fn find_hits(&self, pattern: &str) -> Vec<(usize, usize, usize)> {
        if pattern.is_empty() {
            return Vec::new();
        }
        let smart = pattern.chars().any(|c| c.is_uppercase());
        let pat = if smart { pattern.to_string() } else { pattern.to_lowercase() };
        let mut hits = Vec::new();
        for (i, line) in self.layout.lines.iter().enumerate() {
            // For RTL lines with a logical text + column map, search in the
            // logical (pre-shaping, pre-reordering) text so that an Arabic
            // query like "رابط" matches even though the display stores
            // presentation forms in visual order.
            if let (Some(logical), Some(l2c)) = (&line.logical, &line.logical_to_col) {
                let hay = if smart { logical.clone() } else { logical.to_lowercase() };
                // Collect logical chars for position arithmetic
                let chars: Vec<char> = logical.chars().collect();
                let hay_chars: Vec<char> = hay.chars().collect();
                let pat_chars: Vec<char> = pat.chars().collect();
                if pat_chars.is_empty() || hay_chars.len() < pat_chars.len() {
                    continue;
                }
                for lo in 0..=(hay_chars.len() - pat_chars.len()) {
                    if hay_chars[lo..lo + pat_chars.len()] == pat_chars[..] {
                        let hi = lo + pat_chars.len();
                        // Map logical char range [lo, hi) to visual column range.
                        // For RTL text the mapping reverses, so min/max is needed.
                        let col_min = l2c[lo..hi].iter().copied().min().unwrap_or(0);
                        let col_max = l2c[lo..hi].iter().copied().max().unwrap_or(0);
                        // col_max is the column of the last char; add its display
                        // width (all Arabic pres-forms are width 1) to get the
                        // exclusive end.
                        let last_w = unicode_width::UnicodeWidthChar::width(chars[hi - 1]).unwrap_or(1).max(1);
                        hits.push((i, col_min, col_max + last_w));
                    }
                }
                continue;
            }
            // LTR path: search in the visual text as before.
            let text = line.text();
            let hay = if smart { text.clone() } else { text.to_lowercase() };
            if hay.len() != text.len() {
                // Lowercasing changed byte offsets; fall back to a char search
                let tl: Vec<char> = text.chars().flat_map(|c| c.to_lowercase().next()).collect();
                let pl: Vec<char> = pat.chars().collect();
                if pl.is_empty() || tl.len() < pl.len() {
                    continue;
                }
                for s in 0..=(tl.len() - pl.len()) {
                    if tl[s..s + pl.len()] == pl[..] {
                        let pre: String = text.chars().take(s).collect();
                        let m: String = text.chars().skip(s).take(pl.len()).collect();
                        let c0 = pre.width();
                        hits.push((i, c0, c0 + m.width()));
                    }
                }
                continue;
            }
            let mut start = 0;
            while let Some(p) = hay[start..].find(&pat) {
                let b = start + p;
                let c0 = text[..b].width();
                let c1 = c0 + text[b..b + pat.len()].width();
                hits.push((i, c0, c1));
                start = b + pat.len().max(1);
            }
        }
        hits
    }

    pub(crate) fn search_jump(&mut self, forward: bool, include_current: bool) {
        let Some(s) = &self.search else {
            self.toast("No search yet (press /)");
            return;
        };
        if s.hits.is_empty() {
            self.toast(format!("Not found: {}", s.pattern));
            return;
        }
        let cur = self.cursor;
        let hit = if forward {
            s.hits.iter().find(|h| if include_current { h.0 >= cur } else { h.0 > cur }).or(s.hits.first())
        } else {
            s.hits.iter().rev().find(|h| h.0 < cur).or(s.hits.last())
        };
        if let Some(h) = hit.copied() {
            let h = &h;
            let wrapped = if forward { h.0 < cur } else { h.0 > cur };
            let line = h.0;
            let n = s.hits.iter().position(|x| x == h).unwrap_or(0) + 1;
            let total = s.hits.len();
            self.cursor = line;
            self.clamp();
            self.ensure_visible_hscroll(h.1, h.2);
            self.toast(format!("{}{n}/{total}", if wrapped { "Wrapped · " } else { "" }));
        }
    }

    pub(crate) fn ensure_visible_hscroll(&mut self, c0: usize, c1: usize) {
        let Some(t) = self.wide_block_at(self.cursor) else { return };
        let Some(l) = self.layout.lines.get(self.cursor) else { return };
        let w = self.width;
        let unit = self.layout.targets[t].unit;
        let cur = self.hscroll.get(&unit).copied().unwrap_or(0);
        let max = self.max_hscroll(t);
        let new = if c1 > cur + w {
            c1.saturating_sub(w) + 4
        } else if c0 < cur + l.prefix_w {
            c0.saturating_sub(l.prefix_w + 4)
        } else {
            cur
        };
        self.hscroll.insert(unit, new.min(max));
    }

    /// The block (code, output, a table) at a line, if it's wider than the text
    pub fn wide_block_at(&self, line: usize) -> Option<usize> {
        let t = self.layout.lines.get(line)?.target?;
        let tg = self.layout.targets.get(t)?;
        let wide = matches!(tg.kind, TargetKind::Code { .. } | TargetKind::Term { .. } | TargetKind::Table { .. });
        (wide && self.max_hscroll(t) > 0).then_some(t)
    }

    /// How far a block can scroll: its widest line beyond the text
    pub fn max_hscroll(&self, t: usize) -> usize {
        let tg = &self.layout.targets[t];
        let w = self.width;
        (tg.start..tg.end.min(self.layout.lines.len()))
            .map(|i| &self.layout.lines[i])
            .filter(|l| l.nowrap && l.edge.is_none())
            .map(|l| l.width().saturating_sub(w))
            .max()
            .unwrap_or(0)
    }

    /// How far a line is scrolled sideways: by its block, and never the
    /// top and bottom lines of a code block (its language and buttons stay)
    pub fn hscroll_of(&self, line: usize) -> usize {
        let Some(l) = self.layout.lines.get(line) else { return 0 };
        if !l.nowrap || l.edge.is_some() {
            return 0;
        }
        l.target.and_then(|t| self.layout.targets.get(t)).and_then(|t| self.hscroll.get(&t.unit)).copied().unwrap_or(0)
    }

    /// Scroll the block at a line sideways
    pub(crate) fn scroll_block(&mut self, line: usize, delta: isize) -> bool {
        let Some(t) = self.wide_block_at(line) else { return false };
        let unit = self.layout.targets[t].unit;
        let max = self.max_hscroll(t);
        let cur = self.hscroll.get(&unit).copied().unwrap_or(0) as isize;
        let new = (cur + delta).clamp(0, max as isize) as usize;
        self.hscroll.insert(unit, new);
        true
    }

    pub(crate) fn word_at_cursor(&self) -> Option<String> {
        let line = self.layout.lines.get(self.cursor)?;
        // For RTL lines use the logical text so the word is in original
        // script (Arabic/Hebrew), not presentation forms.
        let text = line.logical.as_deref().map(str::to_owned).unwrap_or_else(|| line.text());
        text.split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_')
            .filter(|w| w.chars().count() > 2)
            .max_by_key(|w| w.len())
            .map(String::from)
    }
}
