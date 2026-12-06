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
        let mut end =
            (line..n).take_while(|&i| self.layout.lines[i].unit == cur_unit).last().map(|i| i + 1).unwrap_or(line + 1);
        // Not the blank lines around it (the space between paragraphs), a
        // code block's blank lines are part of it (they have its background)
        let blank = |i: usize| {
            let l = &self.layout.lines[i];
            l.fill.is_none() && l.segs.iter().all(|s| s.text.trim().is_empty())
        };
        let mut start = start;
        while start < line && blank(start) {
            start += 1;
        }
        while end > line + 1 && blank(end - 1) {
            end -= 1;
        }
        start..end
    }

    /// The sentence at the cursor's position within its paragraph block.
    ///
    /// Uses `self.sentence` as a hint when it matches the current block so
    /// that two sentences sharing a line can be distinguished.  Falls back to
    /// a byte-offset search when the hint is absent or stale.
    ///
    /// Returns `None` for non-paragraph blocks (code, tables, …) or when the
    /// block has no text.
    pub fn cursor_sentence(&self) -> Option<SentenceSpan> {
        let block = self.block_span(self.cursor);
        let lines = self.layout.lines.get(block.clone())?;
        if lines.is_empty() {
            return None;
        }
        // Don't split code or table blocks into sentences
        if lines[0].fill.is_some() || lines[0].nowrap {
            return None;
        }

        let (line_starts, sentences) = block_text_and_sentences(lines)?;
        let cursor_idx = self.cursor.saturating_sub(block.start).min(line_starts.len().saturating_sub(1));
        let cursor_byte = line_starts[cursor_idx];

        // Use the saved sentence hint when it's for this block and the cursor
        // line is still within that sentence's laid-out lines.
        let sent_idx = if let Some((bstart, idx)) = self.sentence {
            if bstart == block.start && idx < sentences.len() {
                let s = &sentences[idx];
                let first = line_index_at(&line_starts, s.start);
                let last = line_index_at(&line_starts, s.end.saturating_sub(1));
                if cursor_idx >= first && cursor_idx <= last {
                    idx
                } else {
                    crate::sentences::sentence_at(&sentences, cursor_byte)?
                }
            } else {
                crate::sentences::sentence_at(&sentences, cursor_byte)?
            }
        } else {
            crate::sentences::sentence_at(&sentences, cursor_byte)?
        };

        span_for_sentence(block.start, &line_starts, &sentences, sent_idx)
    }

    /// Go to the previous sentence (`(` in vim).
    pub(crate) fn prev_sentence(&mut self) {
        let n = self.layout.lines.len();
        if n == 0 {
            return;
        }
        let block = self.block_span(self.cursor);
        let lines = match self.layout.lines.get(block.clone()) {
            Some(l) => l,
            None => return,
        };

        // For non-paragraph blocks or cursor already at block start: go to
        // the first sentence of the previous paragraph.
        if lines[0].fill.is_some() || lines[0].nowrap {
            // Not a text paragraph — just go up a block
            self.sentence = None;
            self.prev_sentence_block();
            return;
        }

        let Some((line_starts, sentences)) = block_text_and_sentences(lines) else {
            self.sentence = None;
            self.prev_sentence_block();
            return;
        };

        let cursor_idx = self.cursor.saturating_sub(block.start).min(line_starts.len().saturating_sub(1));
        let cursor_byte = line_starts[cursor_idx];

        // Find the current sentence index, using the hint if applicable.
        let cur_idx =
            resolve_sentence_idx(self.sentence, block.start, &line_starts, &sentences, cursor_idx, cursor_byte);

        let Some(cur_idx) = cur_idx else {
            self.sentence = None;
            self.prev_sentence_block();
            return;
        };

        if cur_idx == 0 {
            // At the first sentence of this block: go to the previous block.
            self.sentence = None;
            self.prev_sentence_block();
            return;
        }

        let prev_idx = cur_idx - 1;
        let prev_first = line_index_at(&line_starts, sentences[prev_idx].start);
        self.cursor = block.start + prev_first;
        self.sentence = Some((block.start, prev_idx));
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
        let new_block = self.block_span(self.cursor);
        let lines = match self.layout.lines.get(new_block.clone()) {
            Some(l) => l,
            None => {
                self.clamp();
                return;
            }
        };

        if let Some((line_starts, sentences)) = block_text_and_sentences(lines) {
            let last_idx = sentences.len() - 1;
            let first = line_index_at(&line_starts, sentences[last_idx].start);
            self.cursor = new_block.start + first;
            self.sentence = Some((new_block.start, last_idx));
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
            self.sentence = None;
            self.next_sentence_block();
            return;
        }

        let Some((line_starts, sentences)) = block_text_and_sentences(lines) else {
            self.sentence = None;
            self.next_sentence_block();
            return;
        };

        let cursor_idx = self.cursor.saturating_sub(block.start).min(line_starts.len().saturating_sub(1));
        let cursor_byte = line_starts[cursor_idx];

        let cur_idx =
            resolve_sentence_idx(self.sentence, block.start, &line_starts, &sentences, cursor_idx, cursor_byte);

        let Some(cur_idx) = cur_idx else {
            self.sentence = None;
            self.next_sentence_block();
            return;
        };

        let next_idx = cur_idx + 1;
        if next_idx >= sentences.len() {
            // At the last sentence: move to the next block.
            self.sentence = None;
            self.next_sentence_block();
            return;
        }

        let next_first = line_index_at(&line_starts, sentences[next_idx].start);
        self.cursor = block.start + next_first;
        self.sentence = Some((block.start, next_idx));
        self.clamp();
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
        let new_block = self.block_span(self.cursor);
        let lines = match self.layout.lines.get(new_block.clone()) {
            Some(l) => l,
            None => {
                self.clamp();
                return;
            }
        };
        if let Some((line_starts, sentences)) = block_text_and_sentences(lines) {
            let first = line_index_at(&line_starts, sentences[0].start);
            self.cursor = new_block.start + first;
            self.sentence = Some((new_block.start, 0));
        }
        self.clamp();
    }
}

/// Build the plain text and sentence splits for a block's lines.
///
/// Returns `None` for code/table blocks or blocks with no sentences.
pub(crate) fn block_text_and_sentences(
    lines: &[crate::layout::Line],
) -> Option<(Vec<usize>, Vec<crate::sentences::Sentence>)> {
    if lines.is_empty() {
        return None;
    }
    if lines[0].fill.is_some() || lines[0].nowrap {
        return None;
    }
    let mut block_text = String::new();
    let mut line_starts: Vec<usize> = Vec::with_capacity(lines.len());
    for l in lines {
        line_starts.push(block_text.len());
        let line_text: String =
            l.segs.iter().filter(|s| s.role != crate::theme::Role::Button).map(|s| s.text.as_str()).collect();
        let stripped = strip_prefix(&line_text, l.prefix_w);
        block_text.push_str(stripped);
        block_text.push(' ');
    }
    let sentences = crate::sentences::split_sentences(&block_text);
    if sentences.is_empty() {
        return None;
    }
    Some((line_starts, sentences))
}

/// Build a `SentenceSpan` for the sentence at index `idx` in a block.
pub(crate) fn span_for_sentence(
    block_start: usize,
    line_starts: &[usize],
    sentences: &[crate::sentences::Sentence],
    idx: usize,
) -> Option<SentenceSpan> {
    let sent = sentences.get(idx)?;
    let first_line = line_index_at(line_starts, sent.start);
    let last_line = line_index_at(line_starts, sent.end.saturating_sub(1));
    let first_line_start = line_starts[first_line];
    let last_line_start = line_starts[last_line];
    let col_start = sent.start.saturating_sub(first_line_start);
    let col_end = sent.end.saturating_sub(last_line_start);
    Some(SentenceSpan { lines: block_start + first_line..block_start + last_line + 1, col_start, col_end })
}

/// Resolve the current sentence index using `sentence` hint if applicable,
/// otherwise find it by byte offset.
fn resolve_sentence_idx(
    hint: Option<(usize, usize)>,
    block_start: usize,
    line_starts: &[usize],
    sentences: &[crate::sentences::Sentence],
    cursor_idx: usize,
    cursor_byte: usize,
) -> Option<usize> {
    if let Some((bstart, idx)) = hint {
        if bstart == block_start && idx < sentences.len() {
            let s = &sentences[idx];
            let first = line_index_at(line_starts, s.start);
            let last = line_index_at(line_starts, s.end.saturating_sub(1));
            if cursor_idx >= first && cursor_idx <= last {
                return Some(idx);
            }
        }
    }
    crate::sentences::sentence_at(sentences, cursor_byte)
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

        // Find a paragraph with multiple non-blank wrapped lines.
        // block_span strips leading/trailing blank lines, so we look for one
        // with no blanks to make the count unambiguous.
        let para_start = (0..n).find(|&i| {
            let u = app.layout.lines[i].unit;
            if app.layout.lines[i].fill.is_some() {
                return false; // skip code blocks
            }
            // At least two non-blank consecutive lines with the same unit
            (i + 1 < n)
                && app.layout.lines[i + 1].unit == u
                && !app.layout.lines[i].text().trim().is_empty()
                && !app.layout.lines[i + 1].text().trim().is_empty()
        });

        if let Some(start) = para_start {
            app.cursor = start + 1; // somewhere in the middle
            let span = app.block_span(app.cursor);
            // Span must start at or before `start` and cover at least two lines.
            assert!(span.start <= start, "span should start at or before the first found line");
            assert!(span.end >= start + 2, "span should include at least two wrapped lines");
            // Every line in the span must have the same unit as the cursor line.
            let cu = app.layout.lines[app.cursor].unit;
            for i in span {
                assert_eq!(app.layout.lines[i].unit, cu, "line {i} in span has a different unit");
            }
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

    /// Three sentences spread across two wrapped lines.
    /// `)` visits all three in order, then moves to the next paragraph.
    /// `(` goes back through them in reverse order.
    #[test]
    fn sentence_nav_two_sentences_on_one_line() {
        use crate::layout::{Line, Seg};
        use crate::theme::Role;

        // Build two layout lines that together hold three sentences.
        // Line 0: "Hello world. How are you?"
        // Line 1: "Fine thanks."
        // All belong to the same block (unit = 1).
        // A second block follows (unit = 2): "Next paragraph."
        fn seg(t: &str) -> Seg {
            Seg::new(t, Role::Text)
        }
        fn line(unit: u32, text: &str) -> Line {
            Line { unit, segs: vec![seg(text)], ..Default::default() }
        }

        let lines = vec![line(1, "Hello world. How are you? "), line(1, "Fine thanks."), line(2, "Next paragraph.")];

        // Build an app and replace its layout lines with our synthetic ones.
        let mut app = make_app("index.html", 60);
        app.layout.lines = lines;
        app.layout.units = {
            let mut m = std::collections::HashMap::new();
            m.insert(1, 0);
            m.insert(2, 2);
            m
        };
        app.cursor = 0;
        app.sentence = None;

        // Block 0 has 3 sentences:
        //   0: "Hello world."  → line 0
        //   1: "How are you?"  → line 0  (shares the same wrapped line)
        //   2: "Fine thanks."  → line 1
        // Block 1 (unit=2):
        //   0: "Next paragraph." → line 2

        // ── Forward: `)` visits all three then crosses to next block

        // We start at cursor=0, sentence=None, so we're at sentence 0.
        // First `)` moves us to sentence 1 (still line 0).
        app.next_sentence();
        assert_eq!(app.sentence, Some((0, 1)), "after 1st ): at sentence 1");
        assert_eq!(app.cursor, 0, "sentence 1 starts on line 0");

        // Second `)` moves us to sentence 2 ("Fine thanks." on line 1).
        app.next_sentence();
        assert_eq!(app.sentence, Some((0, 2)), "after 2nd ): at sentence 2");
        assert_eq!(app.cursor, 1, "sentence 2 starts on line 1");

        // Third `)` crosses into the next block (unit=2, line 2).
        app.next_sentence();
        assert_eq!(app.cursor, 2, "after crossing to next block, cursor on line 2");

        // ── Backward: `(` goes back through the same sentences

        // `(` from the first sentence of block 1 → last sentence of block 0
        // ("Fine thanks.", line 1).
        app.prev_sentence();
        assert_eq!(app.cursor, 1, "back to line 1 (Fine thanks.)");

        // `(` again → sentence 1 "How are you?" (line 0)
        app.prev_sentence();
        assert_eq!(app.cursor, 0, "back to line 0 (How are you?)");

        // `(` again → sentence 0 "Hello world." (line 0)
        app.prev_sentence();
        assert_eq!(app.cursor, 0, "back to line 0 (Hello world.)");
    }
}
