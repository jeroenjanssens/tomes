//! Layout for `Block::Comment`: the author line, guide-line indentation,
//! per-level colors, and folding.

use unicode_width::UnicodeWidthStr;

use crate::layout::*;
use crate::model::*;
use crate::style::Element;
use crate::theme::Role;

/// Maximum nesting depth shown with guide lines (deeper comments are capped here)
pub const MAX_DEPTH: u8 = 8;

impl<'a> Builder<'a> {
    /// Lay out one `Block::Comment` at the given nesting depth.
    ///
    /// * `depth` – how many levels deep this comment is (0 = top-level)
    /// * `op_author` – the original poster's name (unused here; `op` flag in block)
    pub fn comment(&mut self, b: &Block, depth: u8, ctx: &mut Ctx) {
        let Block::Comment { id, author, meta, op, body, replies } = b else { return };

        let visual_depth = depth.min(MAX_DEPTH);
        let folded = self.opts.folded_comments.contains(id.as_str());

        // Count total hidden comments when folded
        let hidden_count = count_comment_children(replies);

        // Build the guide-line prefix segments for this depth (needed below)
        let guide_char = self.props(Element::CommentGuide).bar.clone().unwrap_or_else(|| "│".to_string());
        let prefix_segs: Vec<Seg> = build_guide_segs(visual_depth, &guide_char);

        // Blank separator line before each reply (depth > 0), with guide lines
        // continuing. Emitted before the heading/units registration so that
        // the registered line index points at the author line, not this blank.
        if depth > 0 {
            let mut blank = build_guide_segs(visual_depth, &guide_char);
            blank.push(Seg::new(" ".to_string(), Role::Text));
            let prefix_w: usize = prefix_segs.iter().map(|s| s.width()).sum();
            self.out.lines.push(Line {
                segs: blank,
                fill: None,
                nowrap: false,
                prefix_w,
                unit: self.cur_unit,
                target: None,
                image: None,
                heading: None,
                edge: None,
                logical: None,
                logical_to_col: None,
            });
        }

        // Register as a heading entry (for outline, ]]/ navigation)
        let unit = self.cur_unit;
        let hidx = self.out.headings.len();
        self.out.headings.push(HeadingInfo {
            line: self.out.lines.len(),
            level: visual_depth + 1, // level 1 = top, deeper = higher level
            number: None,
            title: runs_text(author),
            id: Some(id.clone()),
            unit,
            folded,
            kind: HeadingKind::Comment { id: id.clone() },
            comment_children: hidden_count,
        });
        self.out.units.entry(unit).or_insert(self.out.lines.len());

        let prefix_w: usize = prefix_segs.iter().map(|s| s.width()).sum();

        // Build the author line
        let avail = ctx.width.saturating_sub(prefix_w);
        let fold_marker = if folded { format!("[+{}]", hidden_count) } else { "[–]".to_string() };
        let fold_w = fold_marker.width();
        // Right-align the fold marker; author + meta fill the rest
        let text_avail = avail.saturating_sub(fold_w + 1);

        let author_role = if *op { Role::CommentOp } else { Role::CommentAuthor };
        let mut header_segs: Vec<Seg> = Vec::new();

        // Author runs
        for r in author {
            let role = author_role;
            header_segs.push(Seg { text: r.text.clone(), style: r.style, role, link: r.link });
        }

        // Meta (dimmed)
        if !meta.is_empty() {
            header_segs.push(Seg::new(" · ".to_string(), Role::CommentMeta));
            for r in meta {
                header_segs.push(Seg { text: r.text.clone(), style: r.style, role: Role::CommentMeta, link: r.link });
            }
        }

        // Truncate to available width
        let header_text: String = header_segs.iter().map(|s| s.text.as_str()).collect();
        let header_len = header_text.width();
        let pad = text_avail.saturating_sub(header_len);

        let mut line_segs: Vec<Seg> = prefix_segs.clone();
        line_segs.extend(header_segs);
        // Pad to right-align fold marker
        if pad > 0 {
            line_segs.push(Seg::new(" ".repeat(pad), Role::Text));
        }
        line_segs.push(Seg::new(" ".to_string(), Role::Text));
        line_segs.push(Seg { text: fold_marker, style: Style::default(), role: Role::CommentFold, link: None });

        let line_idx = self.out.lines.len();
        self.out.lines.push(Line {
            segs: line_segs,
            fill: None,
            nowrap: false,
            prefix_w,
            unit,
            target: None,
            image: None,
            heading: Some(hidx),
            edge: None,
            logical: None,
            logical_to_col: None,
        });
        let _ = line_idx;

        if !folded {
            // Body: indented with guide lines
            let body_prefix: Vec<Seg> = build_guide_segs(visual_depth, &guide_char);
            {
                let mut child = ctx.child(body_prefix.clone(), body_prefix.clone());
                child.text_role = Role::Text;
                self.blocks(body, &mut child, false, false);
            }

            // Replies (each one level deeper)
            for reply in replies {
                self.cur_unit = self.next_seq();
                self.comment(reply, depth + 1, ctx);
            }
        } else {
            // Skip all nested unit ids when folded
            for reply in replies {
                self.seq += count_units(reply);
            }
        }
    }
}

/// Build the guide-line prefix segments for `depth` levels.
/// Each segment is `│ ` with its own color by level.
fn build_guide_segs(depth: u8, guide_char: &str) -> Vec<Seg> {
    if depth == 0 {
        return Vec::new();
    }
    let mut segs = Vec::new();
    for level in 0..depth {
        segs.push(Seg {
            text: guide_char.to_string(),
            style: Style::default(),
            role: Role::CommentGuide(level),
            link: None,
        });
        segs.push(Seg::new(" ".to_string(), Role::Text));
    }
    segs
}

/// Total number of replies in this comment's tree (all levels)
pub fn count_comment_children(replies: &[Block]) -> usize {
    replies
        .iter()
        .map(|r| if let Block::Comment { replies: sub, .. } = r { 1 + count_comment_children(sub) } else { 0 })
        .sum()
}
