//! Cursor model: what the cursor's position means in terms of blocks and
//! sentences. Drawing (R.2), focus, and copying all use this.

use super::*;

/// The unit a cursor span covers
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorUnit {
    /// The single cursor line
    #[allow(dead_code)]
    Line,
    /// The whole block (paragraph, list item, code block, table, …)
    Block,
    /// The sentence the cursor is on
    Sentence,
}

/// A sentence's position in the laid-out text: line range (like a block span)
/// plus the first and last columns on the boundary lines.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SentenceSpan {
    /// Line range (same semantics as `cursor_span(Sentence)`)
    pub lines: std::ops::Range<usize>,
    /// First column of the sentence on `lines.start`
    pub col_start: usize,
    /// One past the last column of the sentence on `lines.end - 1`
    pub col_end: usize,
}

impl App {
    /// The range of lines the cursor is in, for the given unit.
    ///
    /// - `Line`: the single cursor line.
    /// - `Block`: all consecutive lines that share the cursor line's block id
    ///   (`line.unit`).  Paragraphs, list items, code blocks, tables, and
    ///   figures each get their own id.
    /// - `Sentence`: the sentence the cursor is on.
    pub fn cursor_span(&self, unit: CursorUnit) -> std::ops::Range<usize> {
        let n = self.layout.lines.len();
        if n == 0 {
            return 0..0;
        }
        match unit {
            CursorUnit::Line => self.cursor..self.cursor + 1,
            CursorUnit::Block => self.block_span(self.cursor),
            CursorUnit::Sentence => {
                self.cursor_sentence().map(|s| s.lines).unwrap_or_else(|| self.block_span(self.cursor))
            }
        }
    }

    /// The range of lines for the block that contains `line`.
    pub fn block_span(&self, line: usize) -> std::ops::Range<usize> {
        let n = self.layout.lines.len();
        if n == 0 || line >= n {
            return 0..0;
        }
        let cur_unit = self.layout.lines[line].unit;
        // Walk backward to the first line of this unit
        let start = (0..=line).rev().take_while(|&i| self.layout.lines[i].unit == cur_unit).last().unwrap_or(line);
        // Walk forward to the last line of this unit
        let end =
            (line..n).take_while(|&i| self.layout.lines[i].unit == cur_unit).last().map(|i| i + 1).unwrap_or(line + 1);
        start..end
    }

    /// The sentence at the cursor's position within its paragraph block.
    ///
    /// Returns `None` for non-paragraph blocks (code, tables, …) or when the
    /// block has no text.
    pub fn cursor_sentence(&self) -> Option<SentenceSpan> {
        let block = self.block_span(self.cursor);
        // Only operate on paragraph-like blocks (no fill = not a code block)
        let lines = self.layout.lines.get(block.clone())?;
        if lines.is_empty() {
            return None;
        }
        // Don't split code or table blocks into sentences
        if lines[0].fill.is_some() || lines[0].nowrap {
            return None;
        }

        // Build the block's plain text with per-line byte offsets so we can
        // map back from character position to layout line index.
        let mut block_text = String::new();
        let mut line_starts: Vec<usize> = Vec::with_capacity(lines.len());
        for l in lines {
            line_starts.push(block_text.len());
            let line_text: String =
                l.segs.iter().filter(|s| s.role != crate::theme::Role::Button).map(|s| s.text.as_str()).collect();
            // Strip the prefix (indent, bars, etc.)
            let stripped = strip_prefix(&line_text, l.prefix_w);
            block_text.push_str(stripped);
            block_text.push(' '); // join wrapped lines with a space
        }
        // The cursor is at layout line `self.cursor`, which is at index
        // `self.cursor - block.start` within `lines`.
        let cursor_idx = self.cursor.saturating_sub(block.start).min(line_starts.len().saturating_sub(1));
        let cursor_byte = line_starts[cursor_idx];

        let sentences = crate::sentences::split_sentences(&block_text);
        if sentences.is_empty() {
            return None;
        }

        let sent_idx = crate::sentences::sentence_at(&sentences, cursor_byte)?;
        let sent = &sentences[sent_idx];

        // Map sentence byte offsets back to layout line indices
        let first_line = block.start + line_index_at(&line_starts, sent.start);
        let last_line = block.start + line_index_at(&line_starts, sent.end.saturating_sub(1));

        // Column offsets within the first and last lines
        let first_line_start = line_starts[first_line.saturating_sub(block.start)];
        let last_line_start = line_starts[last_line.saturating_sub(block.start)];
        let col_start = sent.start.saturating_sub(first_line_start);
        let col_end = sent.end.saturating_sub(last_line_start);

        Some(SentenceSpan { lines: first_line..last_line + 1, col_start, col_end })
    }

    /// Go to the previous sentence (`(` in vim).
    pub(crate) fn prev_sentence(&mut self) {
        let n = self.layout.lines.len();
        if n == 0 {
            return;
        }
        // Find the block; if cursor is at the start of the block (or the first
        // sentence), move to the previous block.
        let block = self.block_span(self.cursor);
        let lines = match self.layout.lines.get(block.clone()) {
            Some(l) => l,
            None => return,
        };

        // For non-paragraph blocks or cursor already at block start: go to
        // the first sentence of the previous paragraph.
        if lines[0].fill.is_some() || lines[0].nowrap {
            // Not a text paragraph — just go up a block
            self.prev_sentence_block();
            return;
        }

        // Try to find the previous sentence within the same block.
        let sent = self.cursor_sentence();
        let at_first = sent.as_ref().map(|s| s.lines.start <= block.start + 1).unwrap_or(true);

        if at_first || sent.is_none() {
            // Move to the previous paragraph block
            self.prev_sentence_block();
        } else {
            // Move the cursor to the start of the previous sentence
            if let Some(s) = sent {
                // Go one line above the current sentence start and find that sentence
                let prev_line = s.lines.start.saturating_sub(1).max(block.start);
                self.cursor = prev_line;
                // Recalculate to land at the start of the sentence there
                if let Some(ps) = self.cursor_sentence() {
                    self.cursor = ps.lines.start;
                } else {
                    self.cursor = prev_line;
                }
            }
        }
        self.clamp();
    }

    fn prev_sentence_block(&mut self) {
        // Go to the last sentence of the previous paragraph block.
        let block = self.block_span(self.cursor);
        if block.start == 0 {
            self.toast("At the beginning");
            return;
        }
        let prev_line = block.start.saturating_sub(1);
        self.cursor = prev_line;
        // Skip over blank lines
        while self.cursor > 0 && self.layout.lines[self.cursor].text().trim().is_empty() {
            self.cursor -= 1;
        }
        // Now go to the first line of the sentence at the top of this block
        if let Some(s) = self.cursor_sentence() {
            self.cursor = s.lines.start;
        }
        self.clamp();
    }

    /// Go to the next sentence (`)` in vim).
    pub(crate) fn next_sentence(&mut self) {
        let n = self.layout.lines.len();
        if n == 0 {
            return;
        }
        let block = self.block_span(self.cursor);
        let lines = match self.layout.lines.get(block.clone()) {
            Some(l) => l,
            None => return,
        };

        if lines[0].fill.is_some() || lines[0].nowrap {
            self.next_sentence_block();
            return;
        }

        // Find the current sentence and jump past it.
        let sent = self.cursor_sentence();
        match sent {
            None => self.next_sentence_block(),
            Some(s) => {
                let next_line = s.lines.end;
                if next_line >= block.end {
                    // Already at the last sentence — go to the next block
                    self.next_sentence_block();
                } else {
                    self.cursor = next_line;
                    // Snap to the start of the sentence we landed on
                    if let Some(ns) = self.cursor_sentence() {
                        self.cursor = ns.lines.start;
                    }
                    self.clamp();
                }
            }
        }
    }

    fn next_sentence_block(&mut self) {
        let n = self.layout.lines.len();
        let block = self.block_span(self.cursor);
        if block.end >= n {
            self.toast("At the end");
            return;
        }
        // Skip blank lines after the current block
        let mut next = block.end;
        while next < n && self.layout.lines[next].text().trim().is_empty() {
            next += 1;
        }
        if next >= n {
            self.toast("At the end");
            return;
        }
        self.cursor = next;
        if let Some(s) = self.cursor_sentence() {
            self.cursor = s.lines.start;
        }
        self.clamp();
    }
}

/// Find which layout line (as an index into `line_starts`) a byte offset
/// falls on.
fn line_index_at(line_starts: &[usize], byte: usize) -> usize {
    line_starts.partition_point(|&s| s <= byte).saturating_sub(1)
}

/// Strip `prefix_w` visual columns from the start of `text`.
pub(crate) fn strip_prefix(text: &str, prefix_w: usize) -> &str {
    use unicode_width::UnicodeWidthChar;
    let mut w = 0usize;
    let mut start = 0usize;
    for (i, c) in text.char_indices() {
        if w >= prefix_w {
            start = i;
            break;
        }
        w += c.width().unwrap_or(0);
        start = i + c.len_utf8();
    }
    &text[start.min(text.len())..]
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use crate::app::cursor::CursorUnit;
    use crate::book::Book;
    use crate::source::DirSource;

    fn fixture() -> Book {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let p = root.join("tests/fixtures/quarto-book/_book");
        let mut b = Book::open(Arc::new(DirSource::new(&p).unwrap())).unwrap();
        b.load_all_now();
        b
    }

    fn make_app(page: &str, width: usize) -> crate::app::App {
        let b = fixture();
        let images = crate::images::Images::new(None, b.source.clone());
        let config = crate::config::Config { width, ..Default::default() };
        let (keymap, _) = crate::keys::Keymap::new("vim", &Default::default());
        let (tx, _rx) = std::sync::mpsc::channel();
        let theme = crate::theme::Theme::new(crate::theme::ColorMode::Terminal, true, true, &[]);
        let mut app = crate::app::App::new(
            b,
            config,
            crate::config::State::default(),
            theme,
            keymap,
            images,
            tx,
            Some((page.to_string(), None)),
        );
        app.compute_geo(ratatui::layout::Rect::new(0, 0, 120, 40));
        app.ensure_layout();
        app
    }

    #[test]
    fn block_span_covers_all_lines_of_a_paragraph() {
        let mut app = make_app("index.html", 60);
        let n = app.layout.lines.len();
        assert!(n > 1);

        // Find a paragraph with multiple wrapped lines
        let para_start = (0..n).find(|&i| {
            let u = app.layout.lines[i].unit;
            // A paragraph: more than one line with the same unit, no fill (not code)
            (i + 1 < n) && app.layout.lines[i + 1].unit == u && app.layout.lines[i].fill.is_none()
        });

        if let Some(start) = para_start {
            let u = app.layout.lines[start].unit;
            // Count how many lines share this unit
            let count = app.layout.lines.iter().filter(|l| l.unit == u).count();
            app.cursor = start + 1; // somewhere in the middle
            let span = app.block_span(app.cursor);
            assert_eq!(span.start, start);
            assert_eq!(span.end - span.start, count);
        }
    }

    #[test]
    fn block_span_single_line_block() {
        let mut app = make_app("index.html", 60);
        let n = app.layout.lines.len();
        assert!(n > 0);

        // Find a line that is the only line of its unit
        let single = (0..n).find(|&i| {
            let u = app.layout.lines[i].unit;
            (i == 0 || app.layout.lines[i - 1].unit != u) && (i + 1 >= n || app.layout.lines[i + 1].unit != u)
        });

        if let Some(i) = single {
            app.cursor = i;
            let span = app.block_span(app.cursor);
            assert_eq!(span, i..i + 1);
        }
    }

    #[test]
    fn cursor_span_line_is_single_line() {
        let mut app = make_app("index.html", 60);
        let n = app.layout.lines.len();
        assert!(n > 0);
        app.cursor = n / 2;
        let span = app.cursor_span(CursorUnit::Line);
        assert_eq!(span, app.cursor..app.cursor + 1);
    }

    #[test]
    fn cursor_span_block_matches_block_span() {
        let mut app = make_app("index.html", 60);
        let n = app.layout.lines.len();
        assert!(n > 0);
        for &i in &[0, n / 4, n / 2, n - 1] {
            app.cursor = i;
            let via_block = app.block_span(i);
            let via_span = app.cursor_span(CursorUnit::Block);
            assert_eq!(via_block, via_span, "cursor at line {i}");
        }
    }

    #[test]
    fn block_span_empty_layout() {
        use crate::app::App;
        let b = fixture();
        let images = crate::images::Images::new(None, b.source.clone());
        let config = crate::config::Config::default();
        let (keymap, _) = crate::keys::Keymap::new("vim", &Default::default());
        let (tx, _rx) = std::sync::mpsc::channel();
        let theme = crate::theme::Theme::new(crate::theme::ColorMode::Terminal, true, true, &[]);
        let app = App::new(b, config, crate::config::State::default(), theme, keymap, images, tx, None);
        // No layout yet: empty layout
        assert_eq!(app.block_span(0), 0..0);
        assert_eq!(app.cursor_span(CursorUnit::Block), 0..0);
    }

    /// A code block's span covers its top edge, label, body, and bottom edge
    #[test]
    fn block_span_code_block() {
        let mut app = make_app("index.html", 60);
        let n = app.layout.lines.len();
        assert!(n > 0);

        // Find a code block target
        let code_target = app.layout.targets.iter().find(|t| matches!(t.kind, crate::layout::TargetKind::Code { .. }));
        if let Some(tg) = code_target {
            let mid = tg.start + (tg.end - tg.start) / 2;
            app.cursor = mid;
            let span = app.block_span(app.cursor);
            // The span should contain the whole code block
            assert!(span.start <= tg.start, "span starts at or before block start");
            assert!(span.end >= tg.end.min(n), "span ends at or after block end");
        }
    }
}
