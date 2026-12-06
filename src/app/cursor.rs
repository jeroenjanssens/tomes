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
    /// - `Sentence`: the sentence the cursor is on (R.3 fills this in
    ///   properly; for now returns the cursor's block).
    pub fn cursor_span(&self, unit: CursorUnit) -> std::ops::Range<usize> {
        let n = self.layout.lines.len();
        if n == 0 {
            return 0..0;
        }
        match unit {
            CursorUnit::Line => self.cursor..self.cursor + 1,
            CursorUnit::Block => self.block_span(self.cursor),
            CursorUnit::Sentence => {
                // R.3 will implement real sentence boundaries.
                // For now, return the cursor's block.
                self.block_span(self.cursor)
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
