//! Sticky headings, table headers, and code labels.
//!
//! When a section heading has scrolled off the top of the text column, it
//! stays on the first line as a dim breadcrumb: `3 Data transformation › 3.2
//! Rows › 3.2.1 filter()`.  When you are inside a long table the header row
//! sticks below that; inside a long code block the label and buttons stick.
//!
//! Nothing sticks at scroll position 0 (the snapshots are taken from the top).

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::layout::{HeadingInfo, HeadingKind, Layout, TargetKind};

// ---------------------------------------------------------------- public types

/// A clickable part of the sticky breadcrumb.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StickyPart {
    /// The text shown for this part (number + title, already trimmed)
    pub text: String,
    /// The HTML id of the heading (for `goto(&page, Some(id), true)`)
    pub id: Option<String>,
}

/// What the sticky line shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StickyKind {
    /// One or more heading parts joined by ` › `.
    Heading(Vec<StickyPart>),
    /// The header row of a table that spans the full view, as a plain string.
    TableHeader(String),
    /// A code block's label (language) that spans the full view.
    CodeLabel(String),
}

/// The computed sticky line.
#[derive(Clone, Debug)]
pub struct StickyLine {
    pub kind: StickyKind,
}

// ---------------------------------------------------------------- public logic

/// Compute the sticky line for `top` lines scrolled in `layout`.
///
/// Returns `None` when nothing should be sticky (top == 0, no headings above
/// the fold, etc.).  The function does **not** check the `sticky` config flag;
/// the caller decides whether to show it.
pub fn sticky_for(layout: &Layout, top: usize, at: usize) -> Option<StickyLine> {
    if top == 0 || layout.lines.is_empty() {
        return None;
    }

    // 1. The section you're in, as the outline has it: the last heading at
    //    or above where you are (`at`: the cursor, or the top when the
    //    cursor is above it), so the breadcrumb ends where the outline is.
    //    Only once its outermost heading has gone off the top.
    let pos = at.max(top);
    let heading_idx = layout
        .headings
        .iter()
        .rposition(|h| h.line <= pos && matches!(h.kind, HeadingKind::Heading))
        .filter(|&i| build_breadcrumb_first_line(layout, i) < top);

    // 2. When inside a table with headers, the table header sticks.
    if let Some(sl) = sticky_table(layout, top) {
        // A table sticky replaces the heading sticky (shows below it in the
        // future; for now one line only).
        if let Some(hidx) = heading_idx {
            // Show heading breadcrumb if the table is NOT in the first row
            return Some(StickyLine { kind: StickyKind::Heading(build_breadcrumb(layout, hidx)) });
        }
        return Some(sl);
    }

    // 3. When inside a code block, the code label sticks.
    if let Some(sl) = sticky_code(layout, top) {
        if let Some(hidx) = heading_idx {
            return Some(StickyLine { kind: StickyKind::Heading(build_breadcrumb(layout, hidx)) });
        }
        return Some(sl);
    }

    // 4. Heading breadcrumb.
    let hidx = heading_idx?;
    Some(StickyLine { kind: StickyKind::Heading(build_breadcrumb(layout, hidx)) })
}

/// Render the sticky line to a single string, truncated to `width` columns.
/// The returned `Vec<(usize, usize)>` holds `(start_col, end_col)` for each
/// part in `StickyKind::Heading` (for click detection).
pub fn render_sticky(sticky: &StickyLine, width: usize) -> (String, Vec<(usize, usize)>) {
    match &sticky.kind {
        StickyKind::Heading(parts) => render_breadcrumb(parts, width),
        StickyKind::TableHeader(s) | StickyKind::CodeLabel(s) => {
            let t = truncate_middle(s, width);
            (t, vec![])
        }
    }
}

// ---------------------------------------------------------------- private helpers

/// The line of the outermost heading in `hidx`'s breadcrumb
fn build_breadcrumb_first_line(layout: &Layout, hidx: usize) -> usize {
    let h = &layout.headings[hidx];
    (1..h.level)
        .filter_map(|l| {
            layout.headings.iter().take(hidx + 1).rfind(|a| a.level == l && matches!(a.kind, HeadingKind::Heading))
        })
        .map(|a| a.line)
        .min()
        .unwrap_or(h.line)
}

fn build_breadcrumb(layout: &Layout, hidx: usize) -> Vec<StickyPart> {
    let h = &layout.headings[hidx];
    let level = h.level;
    // Find ancestors: for each level L from 1 to level-1, the last heading at
    // that level whose line is <= h.line.
    let mut parts: Vec<StickyPart> = Vec::new();
    for l in 1..level {
        if let Some(ancestor) =
            layout.headings.iter().take(hidx + 1).rfind(|a| a.level == l && matches!(a.kind, HeadingKind::Heading))
        {
            parts.push(heading_part(ancestor));
        }
    }
    parts.push(heading_part(h));
    parts
}

fn heading_part(h: &HeadingInfo) -> StickyPart {
    let text = match &h.number {
        Some(n) => format!("{} {}", n, h.title),
        None => h.title.clone(),
    };
    StickyPart { text, id: h.id.clone() }
}

fn render_breadcrumb(parts: &[StickyPart], width: usize) -> (String, Vec<(usize, usize)>) {
    if parts.is_empty() {
        return (String::new(), vec![]);
    }
    // Build the full string to check if it fits.
    let sep = " › ";
    let full: String = parts.iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join(sep);
    let mut hit_areas: Vec<(usize, usize)> = Vec::new();

    if full.width() <= width {
        // It fits — record hit areas.
        let mut col = 0usize;
        for (i, p) in parts.iter().enumerate() {
            let start = col;
            col += p.text.width();
            hit_areas.push((start, col));
            if i + 1 < parts.len() {
                col += sep.width();
            }
        }
        return (full, hit_areas);
    }

    // Too long: keep the last part whole, truncate the prefix.
    let last = parts.last().unwrap();
    let last_w = last.text.width();
    let sep_w = sep.width();

    if last_w + sep_w + 1 >= width {
        // Even the last part barely fits.
        let t = truncate_middle(&last.text, width);
        let col = t.width();
        return (t, vec![(0, col)]);
    }

    // Available for the prefix (all parts except the last, joined).
    // We reserve sep_w for the separator before the last part.
    let avail_prefix = width.saturating_sub(last_w + sep_w);
    let prefix_parts = &parts[..parts.len() - 1];
    let prefix_full: String = prefix_parts.iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join(sep);

    // Truncate the prefix to fit (truncate_end adds "…" at the end when needed).
    let prefix_text = if prefix_full.width() <= avail_prefix {
        prefix_full.clone()
    } else {
        truncate_end(&prefix_full, avail_prefix)
    };
    let result = format!("{prefix_text}{sep}{}", last.text);

    // Hit areas: prefix collapses to one clickable area, last part is another.
    let p_end = prefix_text.width();
    let last_start = p_end + sep_w;
    let last_end = last_start + last.text.width();
    hit_areas.push((0, p_end));
    hit_areas.push((last_start, last_end));

    (result, hit_areas)
}

/// Truncate from the middle: keep start and end, put … in the center.
pub fn truncate_middle(s: &str, width: usize) -> String {
    if s.width() <= width {
        return s.to_string();
    }
    let ellipsis = "…";
    let ew = ellipsis.width();
    if width <= ew {
        return ellipsis.to_string();
    }
    let avail = width - ew;
    let left = avail / 2;
    let right = avail - left;
    let l = take_cols(s, left);
    let r = take_cols_from_end(s, right);
    format!("{l}{ellipsis}{r}")
}

fn truncate_end(s: &str, width: usize) -> String {
    if s.width() <= width {
        return s.to_string();
    }
    let ellipsis = "…";
    let ew = ellipsis.width();
    if width <= ew {
        return ellipsis.to_string();
    }
    let avail = width.saturating_sub(ew);
    format!("{}{}", take_cols(s, avail), ellipsis)
}

fn take_cols(s: &str, cols: usize) -> &str {
    let mut w = 0;
    for (i, c) in s.char_indices() {
        let cw = c.width().unwrap_or(0);
        if w + cw > cols {
            return &s[..i];
        }
        w += cw;
    }
    s
}

fn take_cols_from_end(s: &str, cols: usize) -> &str {
    let mut w = 0;
    let mut start = s.len();
    for (i, c) in s.char_indices().rev() {
        let cw = c.width().unwrap_or(0);
        if w + cw > cols {
            break;
        }
        w += cw;
        start = i;
    }
    &s[start..]
}

fn sticky_table(layout: &Layout, top: usize) -> Option<StickyLine> {
    // Find a table target that contains `top` and has header rows.
    for t in &layout.targets {
        if top < t.start || top >= t.end {
            continue;
        }
        if let TargetKind::Table { .. } = &t.kind {
            // The table spans from t.start to t.end. Check if there is a
            // header separator line within the first few rows of the table.
            // A table has header rows when its first body row is preceded by a
            // border row emitted with `hc` (the header rule). We detect this
            // by looking for `TableHeader` role segments near the top of the
            // table.
            let header_lines: Vec<_> = layout.lines[t.start..t.end.min(layout.lines.len())]
                .iter()
                .take(10)
                .filter(|l| l.segs.iter().any(|s| s.role == crate::theme::Role::TableHeader))
                .collect();
            if header_lines.is_empty() {
                return None;
            }
            // The table has a header; extract its text as a plain string.
            let header_text: String =
                header_lines.iter().map(|l| l.text().trim().to_string()).collect::<Vec<_>>().join(" │ ");
            return Some(StickyLine { kind: StickyKind::TableHeader(header_text) });
        }
    }
    None
}

fn sticky_code(layout: &Layout, top: usize) -> Option<StickyLine> {
    for t in &layout.targets {
        if top < t.start || top >= t.end {
            continue;
        }
        if let TargetKind::Code { .. } | TargetKind::Term { .. } = &t.kind {
            // The code label is on the first line of the code block (top of the
            // block = t.start, which has the edge+buttons line).  Extract it.
            let label_line = layout.lines.get(t.start)?;
            let label_text: String = label_line
                .segs
                .iter()
                .filter(|s| s.role != crate::theme::Role::Button)
                .map(|s| s.text.as_str())
                .collect();
            let label_text = label_text.trim().to_string();
            if label_text.is_empty() {
                return None;
            }
            return Some(StickyLine { kind: StickyKind::CodeLabel(label_text) });
        }
    }
    None
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{HeadingInfo, HeadingKind, Layout, Line, Seg};
    use crate::model::Style;
    use crate::theme::Role;

    fn heading(line: usize, level: u8, number: Option<&str>, title: &str, id: Option<&str>) -> HeadingInfo {
        HeadingInfo {
            line,
            level,
            number: number.map(|s| s.to_string()),
            title: title.to_string(),
            id: id.map(|s| s.to_string()),
            unit: 0,
            folded: false,
            kind: HeadingKind::Heading,
            comment_children: 0,
        }
    }

    fn empty_line(unit: u32) -> Line {
        Line { unit, ..Default::default() }
    }

    fn make_layout_with_headings(headings: Vec<HeadingInfo>, n_lines: usize) -> Layout {
        let lines = (0..n_lines).map(|i| empty_line(i as u32)).collect();
        Layout { lines, headings, ..Default::default() }
    }

    // ------------------------------------------------- which heading sticks

    #[test]
    fn no_sticky_at_top() {
        let layout = make_layout_with_headings(vec![heading(0, 1, Some("1"), "Chapter", Some("ch1"))], 20);
        assert!(sticky_for(&layout, 0, 0).is_none());
    }

    #[test]
    fn no_sticky_when_no_heading_above_fold() {
        // heading is at line 5, we scrolled to line 3 — heading is still visible
        let layout = make_layout_with_headings(vec![heading(5, 1, Some("1"), "Chapter", Some("ch1"))], 20);
        assert!(sticky_for(&layout, 3, 3).is_none());
    }

    #[test]
    fn heading_sticks_when_above_fold() {
        let layout = make_layout_with_headings(vec![heading(0, 1, Some("1"), "Chapter", Some("ch1"))], 20);
        let s = sticky_for(&layout, 5, 5).unwrap();
        match s.kind {
            StickyKind::Heading(parts) => {
                assert_eq!(parts.len(), 1);
                assert_eq!(parts[0].text, "1 Chapter");
                assert_eq!(parts[0].id, Some("ch1".to_string()));
            }
            _ => panic!("expected Heading"),
        }
    }

    #[test]
    fn breadcrumb_includes_ancestors() {
        // h1 at 0, h2 at 2, h3 at 4; scroll to 6 → breadcrumb has all three
        let layout = make_layout_with_headings(
            vec![
                heading(0, 1, Some("1"), "Part", Some("p1")),
                heading(2, 2, Some("1.1"), "Chapter", Some("c1")),
                heading(4, 3, Some("1.1.1"), "Section", Some("s1")),
            ],
            20,
        );
        let s = sticky_for(&layout, 6, 6).unwrap();
        match s.kind {
            StickyKind::Heading(parts) => {
                assert_eq!(parts.len(), 3);
                assert_eq!(parts[0].text, "1 Part");
                assert_eq!(parts[1].text, "1.1 Chapter");
                assert_eq!(parts[2].text, "1.1.1 Section");
            }
            _ => panic!("expected Heading"),
        }
    }

    #[test]
    fn push_next_heading_of_same_level() {
        // h1 at 0, h1 at 5; scroll to 5 → first h1 at 5 is now VISIBLE (line < top),
        // so the sticky shows the second heading
        let layout = make_layout_with_headings(
            vec![heading(0, 1, Some("1"), "First", Some("h1")), heading(5, 1, Some("2"), "Second", Some("h2"))],
            20,
        );
        // top=6 means both h1(0) and h1(5) are above the fold
        let s = sticky_for(&layout, 6, 6).unwrap();
        match s.kind {
            StickyKind::Heading(parts) => {
                assert_eq!(parts.len(), 1);
                assert_eq!(parts[0].text, "2 Second");
            }
            _ => panic!("expected Heading"),
        }
        // top=5: "Second" is on the first line itself, where you are as
        // the outline has it: no breadcrumb over it
        assert!(sticky_for(&layout, 5, 5).is_none());
    }

    /// The breadcrumb ends where the outline is: at the section the cursor
    /// is in, also when that heading is still on the screen
    #[test]
    fn the_breadcrumb_follows_the_cursor_as_the_outline_does() {
        let layout = make_layout_with_headings(
            vec![
                heading(0, 1, Some("1"), "Chapter", Some("c")),
                heading(4, 2, Some("1.1"), "One", Some("a")),
                heading(12, 2, Some("1.2"), "Two", Some("b")),
            ],
            30,
        );
        let texts = |top, at| match sticky_for(&layout, top, at).map(|s| s.kind) {
            Some(StickyKind::Heading(parts)) => parts.into_iter().map(|p| p.text).collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        // The top is in 1.1, the cursor in 1.2: the outline is at 1.2, and so
        // is the breadcrumb
        assert_eq!(texts(6, 14), ["1 Chapter", "1.2 Two"]);
        assert_eq!(texts(6, 8), ["1 Chapter", "1.1 One"]);
    }

    // ------------------------------------------------- breadcrumb rendering

    #[test]
    fn short_breadcrumb_fits() {
        let parts = vec![StickyPart { text: "1 Intro".into(), id: Some("h1".into()) }];
        let (text, hits) = render_breadcrumb(&parts, 80);
        assert_eq!(text, "1 Intro");
        assert_eq!(hits, vec![(0, 7)]);
    }

    #[test]
    fn breadcrumb_cut_in_middle() {
        // A very long breadcrumb that must be cut
        let parts = vec![
            StickyPart { text: "1 Data transformation".into(), id: Some("h1".into()) },
            StickyPart { text: "1.2 Rows".into(), id: Some("h2".into()) },
            StickyPart { text: "1.2.1 filter()".into(), id: Some("h3".into()) },
        ];
        let (text, hits) = render_breadcrumb(&parts, 30);
        // Should keep the last part whole
        assert!(text.contains("1.2.1 filter()"), "last part preserved: {text}");
        assert!(text.width() <= 30, "fits in 30 cols: {}", text.width());
        assert_eq!(hits.len(), 2, "prefix + last");
    }

    #[test]
    fn breadcrumb_separator_in_full_text() {
        let parts = vec![
            StickyPart { text: "1".into(), id: Some("h1".into()) },
            StickyPart { text: "1.1".into(), id: Some("h2".into()) },
        ];
        let (text, _hits) = render_breadcrumb(&parts, 80);
        assert_eq!(text, "1 › 1.1");
    }

    // ------------------------------------------------- sticky = false (config gate is in App)

    // The function itself doesn't check the config flag; the caller does.
    // So we just verify it returns Some even when sticky is true in app.

    #[test]
    fn truncate_middle_works() {
        let s = "abcdefghijklmnopqrstuvwxyz";
        let t = truncate_middle(s, 10);
        assert_eq!(t.width(), 10, "got: {t}");
        assert!(t.contains('…'), "has ellipsis: {t}");
    }

    #[test]
    fn truncate_middle_short_string_unchanged() {
        let s = "hello";
        assert_eq!(truncate_middle(s, 20), "hello");
    }

    // ------------------------------------------------- sticky disabled when sticky=false

    #[test]
    fn no_sticky_when_no_headings_at_all() {
        let layout = make_layout_with_headings(vec![], 20);
        assert!(sticky_for(&layout, 5, 5).is_none());
    }

    // ------------------------------------------------- table header sticky (basic check)

    #[test]
    fn table_header_detected() {
        // Build a minimal layout with a table target that has TableHeader-role segments
        let mut layout = Layout { ..Default::default() };
        // Line 0: table top border
        let header_seg = Seg { text: "Col A".into(), style: Style::default(), role: Role::TableHeader, link: None };
        let header_line = Line { segs: vec![header_seg], unit: 1, ..Default::default() };
        // Add 10 body lines
        layout.lines.push(empty_line(1)); // start of table (top border)
        layout.lines.push(header_line);
        for i in 2..12 {
            layout.lines.push(empty_line(1 + i as u32));
        }
        layout.targets.push(crate::layout::BlockTarget {
            kind: TargetKind::Table {
                tsv: String::new(),
                foldable: true,
                default_folded: false,
                caption: String::new(),
            },
            start: 0,
            end: 12,
            unit: 1,
        });
        // top=3: inside the table, past the header
        let result = sticky_for(&layout, 3, 3);
        assert!(result.is_some(), "should stick inside table");
    }
}
