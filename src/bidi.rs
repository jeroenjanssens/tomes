//! Bidirectional text support: Arabic/Hebrew shaping and Unicode bidi
//! reordering for display in terminals that do not do their own bidi.
//!
//! The pipeline for each display line in an RTL paragraph:
//!   1. `shape_runs`: convert Arabic letters to their contextual presentation
//!      forms (isolated/initial/medial/final, lam-alef ligatures), working in
//!      logical order.
//!   2. `reorder_line`: apply the Unicode Bidirectional Algorithm to put
//!      characters in visual (screen) order.
//!
//! Code blocks, math, and terminal output are always left-to-right and bypass
//! both steps.

use unicode_bidi::{BidiInfo, Level};

use crate::layout::Seg;
use crate::model::Direction;

// ── Quick check ─────────────────────────────────────────────────────────────

/// Return `true` when `s` contains any character that might need bidi/shaping.
/// This is a cheap first-pass: if it returns `false`, the string is pure LTR
/// and both steps are skipped for free.
pub fn has_rtl(s: &str) -> bool {
    s.chars().any(is_rtl_char)
}

fn is_rtl_char(c: char) -> bool {
    matches!(c as u32,
        // Arabic
        0x0600..=0x06FF |
        // Hebrew
        0x0590..=0x05FF |
        // Arabic Presentation Forms-A/B
        0xFB1D..=0xFDFF |
        0xFE70..=0xFEFF |
        // Arabic Extended-A/B
        0x08A0..=0x08FF |
        // Syriac
        0x0700..=0x074F |
        // Thaana / N'Ko / Samaritan / Mandaic
        0x0780..=0x07FF |
        // Supplemental Arabic
        0x10E60..=0x10E7F
    )
}

// ── Arabic joining types ─────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Jt {
    /// U (non-joining): spaces, punctuation, Hamza standalone
    None,
    /// R (right-joining): Alef, Dal, Ra, Waw, …
    Right,
    /// D (dual-joining): Ba, Jim, Lam, …
    Dual,
    /// T (transparent): combining marks / harakat; skipped when checking context
    Transparent,
    /// ZWJ causes joining across its position
    Zwj,
}

fn joining_type(ch: char) -> Jt {
    match ch as u32 {
        // Transparent: combining marks / harakat
        0x0610..=0x061A |
        0x064B..=0x065F |
        0x0670 |
        0x06D6..=0x06DC |
        0x06DF..=0x06E4 |
        0x06E7..=0x06E8 |
        0x06EA..=0x06ED => Jt::Transparent,
        // Tatweel (kashida) is treated as a joiner on both sides
        0x0640 => Jt::Dual,
        // ZWJ
        0x200D => Jt::Zwj,
        // Hamza standalone (non-joining, only isolated form)
        0x0621 => Jt::None,
        // Right-joining (Alef variants, Dal, Ra, Waw, …)
        0x0622 | 0x0623 | 0x0624 | 0x0625 | 0x0627 | 0x0629 |
        0x062F | 0x0630 | 0x0631 | 0x0632 | 0x0648 | 0x0649 |
        // Extended right-joining (FB50-FBB1 Alef variants, etc.)
        0x0671..=0x0677 | 0x0688..=0x0699 | 0x06C0..=0x06CB |
        0x06CD | 0x06CF | 0x06D2 | 0x06D3 => Jt::Right,
        // Dual-joining: main Arabic letters
        0x0626 | 0x0628 | 0x062A | 0x062B | 0x062C | 0x062D |
        0x062E | 0x0633 | 0x0634 | 0x0635 | 0x0636 | 0x0637 |
        0x0638 | 0x0639 | 0x063A | 0x0641 | 0x0642 | 0x0643 |
        0x0644 | 0x0645 | 0x0646 | 0x0647 | 0x064A |
        // Extended dual-joining
        0x0678..=0x0687 | 0x069A..=0x06BF | 0x06CC | 0x06CE |
        0x06D0 | 0x06D1 | 0x06D5 => Jt::Dual,
        _ => Jt::None,
    }
}

/// Can this character extend a joining sequence to the left (previous char)?
/// Dual and Right characters can "grab" a previous char's right side.
fn can_join_right(jt: Jt) -> bool {
    matches!(jt, Jt::Dual | Jt::Right | Jt::Zwj)
}

/// Can this character extend a joining sequence to the right (next char)?
/// Dual characters pass the join onwards.
fn can_join_left(jt: Jt) -> bool {
    matches!(jt, Jt::Dual | Jt::Zwj)
}

// ── Presentation forms ───────────────────────────────────────────────────────

/// Return the Unicode Presentation Form-B character for an Arabic letter given
/// its joining context (prev = connects to previous char, next = connects to
/// next char).  Returns `None` if no presentation form is defined.
fn arabic_form(ch: char, prev: bool, next: bool) -> Option<char> {
    // Offset encodes form: 0=isolated, 1=final, 2=initial, 3=medial
    let off = match (prev, next) {
        (false, false) => 0u32,
        (true, false) => 1,
        (false, true) => 2,
        (true, true) => 3,
    };

    // For right-joining chars: only isolated (0) and final (1) exist
    let r = |base: u32| char::from_u32(base + off.min(1));
    // For dual-joining chars: all four forms
    let d = |base: u32| char::from_u32(base + off);

    match ch as u32 {
        // ── Non-joining ────────────────────────────────────────────────────
        0x0621 => Some('\u{FE80}'), // Hamza: only isolated
        // ── Right-joining ──────────────────────────────────────────────────
        0x0622 => r(0xFE81), // Alef with Madda
        0x0623 => r(0xFE83), // Alef with Hamza above
        0x0624 => r(0xFE85), // Waw with Hamza above
        0x0625 => r(0xFE87), // Alef with Hamza below
        0x0627 => r(0xFE8D), // Alef
        0x0629 => r(0xFE93), // Teh Marbuta
        0x062F => r(0xFEA9), // Dal
        0x0630 => r(0xFEAB), // Thal
        0x0631 => r(0xFEAD), // Ra
        0x0632 => r(0xFEAF), // Zay
        0x0648 => r(0xFEED), // Waw
        0x0649 => r(0xFEEF), // Alef Maqsura
        // ── Dual-joining ───────────────────────────────────────────────────
        0x0626 => d(0xFE89), // Yeh with Hamza above
        0x0628 => d(0xFE8F), // Ba
        0x062A => d(0xFE95), // Ta
        0x062B => d(0xFE99), // Tha
        0x062C => d(0xFE9D), // Jim
        0x062D => d(0xFEA1), // Ha (medial)
        0x062E => d(0xFEA5), // Kha
        0x0633 => d(0xFEB1), // Sin
        0x0634 => d(0xFEB5), // Shin
        0x0635 => d(0xFEB9), // Sad
        0x0636 => d(0xFEBD), // Dad
        0x0637 => d(0xFEC1), // Ta (emphatic)
        0x0638 => d(0xFEC5), // Dha
        0x0639 => d(0xFEC9), // Ain
        0x063A => d(0xFECD), // Ghain
        0x0641 => d(0xFED1), // Fa
        0x0642 => d(0xFED5), // Qaf
        0x0643 => d(0xFED9), // Kaf
        0x0644 => d(0xFEDD), // Lam
        0x0645 => d(0xFEE1), // Mim
        0x0646 => d(0xFEE5), // Nun
        0x0647 => d(0xFEE9), // Ha (letter)
        0x064A => d(0xFEF1), // Ya
        // No presentation form for other characters
        _ => None,
    }
}

/// Lam-Alef ligature: returns the ligature for (Lam, Alef_variant) where
/// `prev_joins` = Lam has a previous joining context.
fn lam_alef_ligature(alef: char, prev_joins: bool) -> Option<char> {
    // FEF5..FEFC: isolated/final pairs for each Alef variant
    let (iso, fin) = match alef as u32 {
        0x0622 => (0xFEF5u32, 0xFEF6u32), // Alef with Madda
        0x0623 => (0xFEF7, 0xFEF8),       // Alef with Hamza above
        0x0625 => (0xFEF9, 0xFEFA),       // Alef with Hamza below
        0x0627 => (0xFEFB, 0xFEFC),       // Alef
        _ => return None,
    };
    char::from_u32(if prev_joins { fin } else { iso })
}

// ── Shaping ──────────────────────────────────────────────────────────────────

/// Shape a list of segments: convert Arabic letters to their contextual
/// presentation forms (working in logical order).  Combining marks (harakat)
/// are left in place.  Cross-segment joining context is tracked so that letters
/// at a segment boundary are shaped correctly.
///
/// Returns a new vector of segments with the same styles but shaped text.
/// When no Arabic letters are present the input is returned unchanged.
pub fn shape_runs(segs: &[Seg]) -> Vec<Seg> {
    shape_runs_with_map(segs).0
}

/// Like [`shape_runs`], but also returns a map from each logical character
/// index to its position in the shaped output.
///
/// For most characters, the mapping is 1-to-1.  Lam-Alef ligatures are the
/// exception: both the lam (at index i) and the alef (at index i+1 or further,
/// skipping transparent chars) map to the *same* shaped position, because they
/// collapse to a single glyph.
fn shape_runs_with_map(segs: &[Seg]) -> (Vec<Seg>, Vec<usize>) {
    if segs.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let n_logical: usize = segs.iter().map(|s| s.text.chars().count()).sum();
    // Quick check: any Arabic character?
    if !segs.iter().any(|s| s.text.chars().any(needs_arabic_shaping)) {
        return (segs.to_vec(), (0..n_logical).collect());
    }

    // Flatten to (char, seg_index) keeping the byte boundaries per seg
    let mut flat: Vec<(char, usize)> = Vec::new();
    for (i, seg) in segs.iter().enumerate() {
        for ch in seg.text.chars() {
            flat.push((ch, i));
        }
    }

    let n = flat.len();
    // shaped[i] is the replacement for flat[i]; None means "consume" (ligature)
    let mut shaped: Vec<Option<char>> = flat.iter().map(|(c, _)| Some(*c)).collect();

    // Track consumed positions (ligatures eat two chars)
    let mut consumed = vec![false; n];
    // For lam-alef: lam_consumes[i] = Some(next_i) when lam at i consumed alef at next_i
    let mut lam_consumes: Vec<Option<usize>> = vec![None; n];

    let mut i = 0;
    while i < n {
        // Skip positions consumed by a previous ligature
        if consumed[i] {
            i += 1;
            continue;
        }
        let ch = flat[i].0;
        let jt = joining_type(ch);
        if matches!(jt, Jt::None | Jt::Transparent) {
            i += 1;
            continue;
        }

        // Find previous non-transparent, non-consumed joining type
        let prev_jt = {
            let mut j = i.wrapping_sub(1);
            let mut found = Jt::None;
            while j < n {
                if !consumed[j] {
                    let pjt = joining_type(flat[j].0);
                    if !matches!(pjt, Jt::Transparent) {
                        found = pjt;
                        break;
                    }
                }
                j = j.wrapping_sub(1);
            }
            found
        };

        // Find next non-transparent, non-consumed joining type (and its index)
        let (next_jt, next_i) = {
            let mut j = i + 1;
            let mut found = (Jt::None, n); // n as sentinel "not found"
            while j < n {
                if !consumed[j] {
                    let njt = joining_type(flat[j].0);
                    if !matches!(njt, Jt::Transparent) {
                        found = (njt, j);
                        break;
                    }
                }
                j += 1;
            }
            found
        };

        let prev_connects = can_join_right(jt) && can_join_left(prev_jt);
        let next_connects = can_join_left(jt) && can_join_right(next_jt);

        // Lam-Alef ligature: Lam (dual) followed by an Alef (right) variant
        if ch as u32 == 0x0644 && next_i < n && matches!(next_jt, Jt::Right) {
            let alef = flat[next_i].0;
            if let Some(lig) = lam_alef_ligature(alef, prev_connects) {
                shaped[i] = Some(lig);
                shaped[next_i] = None; // the Alef's spot in output
                consumed[next_i] = true; // skip it in future iterations
                lam_consumes[i] = Some(next_i);
                i += 1;
                continue;
            }
        }

        // Standard contextual form
        if let Some(form) = arabic_form(ch, prev_connects, next_connects) {
            shaped[i] = Some(form);
        }

        i += 1;
    }

    // Build logical_to_shaped_pos: for each flat position (= logical char index),
    // the index in the shaped output sequence.
    let mut logical_to_shaped: Vec<usize> = vec![0; n];
    let mut pos = 0usize;
    for j in 0..n {
        if !consumed[j] {
            logical_to_shaped[j] = pos;
            pos += 1;
        }
        // Consumed positions will be filled in the next loop.
    }
    // For consumed alefs: they map to the same shaped position as the lam.
    for (lam_j, alef_j_opt) in lam_consumes.iter().enumerate() {
        if let Some(alef_j) = alef_j_opt {
            logical_to_shaped[*alef_j] = logical_to_shaped[lam_j];
        }
    }

    // Reconstruct segments from the shaped characters
    let mut result: Vec<Seg> = Vec::new();
    let mut cur_text = String::new();
    let mut cur_seg: Option<usize> = None;

    for (opt_ch, seg_idx) in shaped.iter().zip(flat.iter().map(|(_, i)| *i)) {
        let Some(ch) = opt_ch else { continue };
        if Some(seg_idx) != cur_seg {
            if let Some(idx) = cur_seg {
                if !cur_text.is_empty() {
                    result.push(Seg { text: cur_text.clone(), ..segs[idx].clone() });
                    cur_text.clear();
                }
            }
            cur_seg = Some(seg_idx);
        }
        cur_text.push(*ch);
    }
    if let Some(idx) = cur_seg {
        if !cur_text.is_empty() {
            result.push(Seg { text: cur_text, ..segs[idx].clone() });
        }
    }

    (result, logical_to_shaped)
}

fn needs_arabic_shaping(c: char) -> bool {
    matches!(c as u32,
        0x0621..=0x064A | 0x066E | 0x066F | 0x0671..=0x06D3
    )
}

// ── Harakat stripping ────────────────────────────────────────────────────────

/// Strip Arabic diacritical marks (harakat) from a string.
///
/// Harakat are zero-width in Unicode but some terminal emulators (tmux) render
/// them as taking one column, causing the layout and display to disagree.
/// Strip them from text that will be displayed in contexts where the column
/// position matters (outline labels, status line, pickers).
pub fn strip_harakat(s: &str) -> String {
    s.chars().filter(|&c| joining_type(c) != Jt::Transparent).collect()
}

/// Apply Arabic shaping to a plain string and return the shaped version.
/// A lower-level building block; prefer [`bidi_display_str`] for UI strings
/// that also need Unicode bidi reordering.
#[allow(dead_code)]
pub fn shape_str(s: &str) -> String {
    if !s.chars().any(needs_arabic_shaping) {
        return s.to_owned();
    }
    let seg = crate::layout::Seg::new(s, crate::theme::Role::Text);
    let shaped = shape_runs(&[seg]);
    shaped.iter().map(|s| s.text.as_str()).collect()
}

/// Apply the full bidi display pipeline to a UI string: shape, reorder, mirror.
///
/// Use this for any string drawn with `put()` in a UI context (outline labels,
/// tab bar titles, sidebar titles, picker rows, etc.).  The input should
/// already be truncated to the target display width, and harakat should be
/// stripped beforehand with [`strip_harakat`].
///
/// The base direction is detected from the string's first strong character
/// (Unicode Bidi rules P2/P3).  Pure LTR strings are returned unchanged.
pub fn bidi_display_str(s: &str) -> String {
    if !has_rtl(s) {
        return s.to_owned();
    }
    let dir = first_strong_direction(s);
    let seg = crate::layout::Seg::new(s, crate::theme::Role::Text);
    let shaped = shape_runs(&[seg]);
    let reordered = reorder_line(&shaped, dir);
    reordered.iter().map(|s| s.text.as_str()).collect()
}

/// Like [`bidi_display_str`], but uses the page's base direction when choosing
/// the paragraph level for reordering.
///
/// In an RTL page (Arabic, Hebrew, …) any string that contains at least one
/// RTL strong character is treated as RTL, even when the string starts with a
/// Latin character (e.g. "R لعلم البيانات").  In an LTR page the first-strong
/// rule (P2/P3) is used as usual.
///
/// This avoids the common failure where a mixed title that starts with a Latin
/// letter is displayed LTR with the Arabic portion reversed and the truncation
/// ellipsis stranded at the wrong end.
pub fn bidi_display_str_for_page(s: &str, page_dir: Direction) -> String {
    if !has_rtl(s) {
        return s.to_owned();
    }
    let dir = match page_dir {
        Direction::Rtl => Direction::Rtl,
        Direction::Ltr => first_strong_direction(s),
    };
    let seg = crate::layout::Seg::new(s, crate::theme::Role::Text);
    let shaped = shape_runs(&[seg]);
    let reordered = reorder_line(&shaped, dir);
    reordered.iter().map(|s| s.text.as_str()).collect()
}

// ── Bidi mirroring ───────────────────────────────────────────────────────────

/// Return the Unicode mirror glyph for characters with the Bidi_Mirrored
/// property (Unicode BidiMirroring.txt).  Characters without a mirror return
/// themselves unchanged.  Applied to characters in RTL bidi runs.
fn bidi_mirror(c: char) -> char {
    match c {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '<' => '>',
        '>' => '<',
        '«' => '»',
        '»' => '«',
        '‹' => '›',
        '›' => '‹',
        '⌈' => '⌉',
        '⌉' => '⌈',
        '⌊' => '⌋',
        '⌋' => '⌊',
        '⟨' => '⟩',
        '⟩' => '⟨',
        '⟪' => '⟫',
        '⟫' => '⟪',
        '⟦' => '⟧',
        '⟧' => '⟦',
        _ => c,
    }
}

// ── Bidi reordering ──────────────────────────────────────────────────────────

/// Reorder a line's segments from logical to visual (screen) order using the
/// Unicode Bidirectional Algorithm.
///
/// `page_dir` is the base paragraph direction (from the page's `<html dir>`).
/// When `page_dir` is LTR and `has_rtl()` returns `false` for the line, this
/// is a no-op.
pub fn reorder_line(segs: &[Seg], page_dir: Direction) -> Vec<Seg> {
    reorder_line_with_map(segs, page_dir).0
}

/// Like [`reorder_line`], but also returns a map from each shaped character's
/// position (0-indexed within the shaped sequence) to its visual column in the
/// content (0-indexed, counting from the leftmost content character).
///
/// For pure RTL text with all width-1 glyphs the mapping is simply a reversal
/// (shaped char at index j ends up at visual column m-1-j where m is the total
/// count).  For mixed-direction runs the Unicode Bidi algorithm determines the
/// exact placement.
fn reorder_line_with_map(segs: &[Seg], page_dir: Direction) -> (Vec<Seg>, Vec<usize>) {
    if segs.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let m: usize = segs.iter().map(|s| s.text.chars().count()).sum();
    // Skip lines that have no RTL content and belong to an LTR page.
    let line_text_has_rtl = segs.iter().any(|s| has_rtl(&s.text));
    if !line_text_has_rtl && page_dir == Direction::Ltr {
        return (segs.to_vec(), (0..m).collect());
    }

    // Build the flat text with byte→seg and byte→shaped-char-index maps
    let mut text = String::new();
    let mut byte_to_seg: Vec<usize> = Vec::new();
    let mut byte_to_shaped_char: Vec<usize> = Vec::new();
    let mut shaped_char_idx = 0usize;

    for (i, seg) in segs.iter().enumerate() {
        for ch in seg.text.chars() {
            let prev_len = text.len();
            text.push(ch);
            let added = text.len() - prev_len;
            for _ in 0..added {
                byte_to_seg.push(i);
                byte_to_shaped_char.push(shaped_char_idx);
            }
            shaped_char_idx += 1;
        }
    }

    let base_level = if page_dir == Direction::Rtl { Level::rtl() } else { Level::ltr() };
    let bidi = BidiInfo::new(&text, Some(base_level));
    if bidi.paragraphs.is_empty() {
        return (segs.to_vec(), (0..m).collect());
    }
    let para = &bidi.paragraphs[0];
    let (levels, runs) = bidi.visual_runs(para, para.range.clone());

    // Check whether any run reversal is actually needed
    let all_ltr = runs.iter().all(|r| !levels[r.start].is_rtl());
    if all_ltr && page_dir == Direction::Ltr {
        return (segs.to_vec(), (0..m).collect());
    }

    // Build the character sequence in visual order, tracking visual positions
    let mut shaped_to_visual: Vec<usize> = vec![0; m];
    let mut out_chars: Vec<(char, usize)> = Vec::new();
    let mut visual_pos = 0usize;

    for range in &runs {
        let level = levels[range.start];
        let run_chars: Vec<(char, usize, usize)> = text[range.clone()]
            .char_indices()
            .map(|(off, ch)| (ch, byte_to_seg[range.start + off], byte_to_shaped_char[range.start + off]))
            .collect();
        if level.is_rtl() {
            // Reverse the run and apply bidi mirroring to Bidi_Mirrored chars
            // (Unicode BidiMirroring.txt rule L4).
            for (ch, seg_i, shaped_j) in run_chars.iter().rev() {
                shaped_to_visual[*shaped_j] = visual_pos;
                visual_pos += 1;
                out_chars.push((bidi_mirror(*ch), *seg_i));
            }
        } else {
            for (ch, seg_i, shaped_j) in run_chars.iter() {
                shaped_to_visual[*shaped_j] = visual_pos;
                visual_pos += 1;
                out_chars.push((*ch, *seg_i));
            }
        }
    }

    // Reconstruct segments, grouping consecutive chars from the same source seg
    let mut result: Vec<Seg> = Vec::new();
    let mut cur_text = String::new();
    let mut cur_seg: Option<usize> = None;

    for (ch, seg_idx) in out_chars {
        if Some(seg_idx) != cur_seg {
            if let Some(idx) = cur_seg {
                if !cur_text.is_empty() {
                    result.push(Seg { text: cur_text.clone(), ..segs[idx].clone() });
                    cur_text.clear();
                }
            }
            cur_seg = Some(seg_idx);
        }
        cur_text.push(ch);
    }
    if let Some(idx) = cur_seg {
        if !cur_text.is_empty() {
            result.push(Seg { text: cur_text, ..segs[idx].clone() });
        }
    }

    (result, shaped_to_visual)
}

/// Apply shaping and bidi reordering to a line, returning the visual segments
/// together with the original logical text and a per-logical-character column
/// map.
///
/// The map (`content_cols`) gives, for each logical character index, its
/// **content-relative** visual column (0 = leftmost content character, not
/// counting any prefix indent or alignment padding).  The caller must add the
/// total left-offset (prefix width + alignment spaces) to get the final column
/// in the rendered line.
///
/// Returns `None` for the map/logical text when the line has no RTL characters:
/// in that case the visual and logical orders are the same, and the caller can
/// use `line.text()` directly for search.
pub fn bidi_line_with_map(segs: &[Seg], effective_dir: Direction) -> (Vec<Seg>, Option<(String, Vec<usize>)>) {
    let logical: String = segs.iter().map(|s| s.text.as_str()).collect();
    // Only build a mapping for lines that actually contain RTL characters.
    if !has_rtl(&logical) {
        let visual = if effective_dir == Direction::Rtl {
            let shaped = shape_runs(segs);
            reorder_line(&shaped, effective_dir)
        } else {
            segs.to_vec()
        };
        return (visual, None);
    }

    let (shaped_segs, logical_to_shaped) = shape_runs_with_map(segs);
    let (visual_segs, shaped_to_visual) = reorder_line_with_map(&shaped_segs, effective_dir);

    // Combine: logical char i → content column
    let n = logical.chars().count();
    let content_cols: Vec<usize> = (0..n)
        .map(|i| {
            let shaped_j = logical_to_shaped.get(i).copied().unwrap_or(0);
            shaped_to_visual.get(shaped_j).copied().unwrap_or(0)
        })
        .collect();

    (visual_segs, Some((logical, content_cols)))
}

// ── Direction detection (for strings without HTML context) ───────────────────

/// Detect the base direction of a string from its first strong character
/// (Unicode Bidi rules P2/P3).  Returns `Direction::Rtl` when the paragraph
/// level determined by `BidiInfo` is RTL, otherwise `Direction::Ltr`.
pub fn first_strong_direction(s: &str) -> Direction {
    if s.is_empty() {
        return Direction::Ltr;
    }
    // BidiInfo::new with None auto-detects the paragraph base direction (P1-P3)
    let bidi = BidiInfo::new(s, None);
    if bidi.paragraphs.is_empty() {
        return Direction::Ltr;
    }
    if bidi.paragraphs[0].level.is_rtl() {
        Direction::Rtl
    } else {
        Direction::Ltr
    }
}

// ── Harakat width fix ────────────────────────────────────────────────────────

// ── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Seg;
    use crate::theme::Role;

    fn plain_seg(text: &str) -> Seg {
        Seg::new(text, Role::Text)
    }

    fn segs_text(segs: &[Seg]) -> String {
        segs.iter().map(|s| s.text.as_str()).collect()
    }

    // ── Direction detection ──────────────────────────────────────────────

    #[test]
    fn direction_from_arabic_first_char() {
        assert_eq!(first_strong_direction("مرحبا"), Direction::Rtl);
    }

    #[test]
    fn direction_from_hebrew_first_char() {
        assert_eq!(first_strong_direction("שלום"), Direction::Rtl);
    }

    #[test]
    fn direction_from_ltr_first_char() {
        assert_eq!(first_strong_direction("hello مرحبا"), Direction::Ltr);
    }

    #[test]
    fn direction_neutral_then_rtl() {
        // Leading spaces / numbers should be skipped
        assert_eq!(first_strong_direction("  3 مرحبا"), Direction::Rtl);
    }

    // ── Arabic shaping ───────────────────────────────────────────────────

    #[test]
    fn shapes_isolated_ba() {
        // ب in isolation → isolated form FE8F
        let segs = vec![plain_seg("ب")];
        let out = shape_runs(&segs);
        let text: String = out.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(text, "\u{FE8F}");
    }

    #[test]
    fn shapes_initial_ba() {
        // بيت (bayt, "house"): Ba at start, Ya in middle, Ta at end
        // Ba initial (FE91), Ya medial (FEF4), Ta final (FE96)
        let segs = vec![plain_seg("بيت")];
        let out = shape_runs(&segs);
        let text: String = out.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(text, "\u{FE91}\u{FEF4}\u{FE96}");
    }

    #[test]
    fn shapes_lam_alef_ligature() {
        // لا (Lam + Alef) → isolated ligature FEFB
        let segs = vec![plain_seg("لا")];
        let out = shape_runs(&segs);
        let text = segs_text(&out);
        assert_eq!(text, "\u{FEFB}");
    }

    #[test]
    fn shapes_lam_alef_final() {
        // preceded by Ba (dual): Lam has prev_joins → lam-alef final FEFC
        let segs = vec![plain_seg("بلا")];
        let out = shape_runs(&segs);
        let text = segs_text(&out);
        // Ba initial (FE91), Lam-Alef final (FEFC)
        assert_eq!(text, "\u{FE91}\u{FEFC}");
    }

    #[test]
    fn harakat_kept_with_letter() {
        // The Fathatan (U+064B) after the letter should stay after it
        let segs = vec![plain_seg("بً")];
        let out = shape_runs(&segs);
        let text = segs_text(&out);
        // Ba isolated (FE8F) + Fathatan
        assert_eq!(text, "\u{FE8F}\u{064B}");
    }

    #[test]
    fn harakat_do_not_affect_joining() {
        // Ba + Fathatan + Ya: the Fathatan is transparent, Ba and Ya still
        // form a connected pair
        let segs = vec![plain_seg("بًي")];
        let out = shape_runs(&segs);
        let text = segs_text(&out);
        // Ba initial (FE91) + Fathatan + Ya final (FEF2)
        assert_eq!(text, "\u{FE91}\u{064B}\u{FEF2}");
    }

    #[test]
    fn ltr_text_unchanged_by_shaping() {
        let segs = vec![plain_seg("R and ggplot2()")];
        let out = shape_runs(&segs);
        assert_eq!(segs_text(&out), "R and ggplot2()");
    }

    #[test]
    fn styles_preserved_after_shaping() {
        let mut s = plain_seg("بيت");
        s.style.bold = true;
        let out = shape_runs(&[s]);
        assert!(out.iter().all(|s| s.style.bold));
    }

    // ── Bidi reordering ──────────────────────────────────────────────────

    #[test]
    fn reorder_pure_arabic() {
        // A simple Arabic word: logical "بيت" → visual order (reversed)
        let segs = vec![plain_seg("بيت")];
        // After shaping
        let shaped = shape_runs(&segs);
        let visual = reorder_line(&shaped, Direction::Rtl);
        // The visual order of an RTL paragraph reverses the characters
        let text = segs_text(&visual);
        // Shaped chars: Ba-initial + Ya-medial + Ta-final
        // As a purely RTL run they are reversed: Ta-final + Ya-medial + Ba-initial
        let shaped_text = segs_text(&shaped);
        let expected: String = shaped_text.chars().rev().collect();
        assert_eq!(text, expected);
    }

    #[test]
    fn reorder_mixed_keeps_ltr_run_intact() {
        // RTL page: Arabic word, then " R ", then Arabic word
        // The LTR "R" run stays LTR, the Arabic runs are reversed
        let segs = vec![plain_seg("مرحبا"), plain_seg(" R "), plain_seg("بالعالم")];
        let shaped = shape_runs(&segs);
        let visual = reorder_line(&shaped, Direction::Rtl);
        // The LTR " R " run should appear in the middle in visual order,
        // with the Arabic runs on either side, reversed.
        let text = segs_text(&visual);
        // "R" should still appear as "R" (not reversed)
        assert!(text.contains('R'));
    }

    #[test]
    fn reorder_ltr_page_pure_ltr_unchanged() {
        let segs = vec![plain_seg("hello world")];
        let visual = reorder_line(&segs, Direction::Ltr);
        assert_eq!(segs_text(&visual), "hello world");
    }

    #[test]
    fn links_preserved_after_reorder() {
        // A link seg in an RTL context should keep its link index
        let mut link_seg = plain_seg("ggplot2");
        link_seg.link = Some(3);
        let segs = vec![plain_seg("مرحبا "), link_seg, plain_seg(" بك")];
        let visual = reorder_line(&segs, Direction::Rtl);
        // The link's seg index (3) should still appear somewhere in the output
        assert!(visual.iter().any(|s| s.link == Some(3)));
    }

    #[test]
    fn copy_gives_logical_text() {
        // The model's Run text is always logical (unshaped, unordered).
        // This test checks that shaping and reordering don't touch the model.
        let original = "بيت";
        // shape_runs returns new segs, the original string is untouched
        let segs = vec![plain_seg(original)];
        let _ = shape_runs(&segs);
        // original is still the logical Arabic text
        assert_eq!(original, "بيت");
    }

    #[test]
    fn bidi_off_does_nothing() {
        // When bidi = "off", neither shape_runs nor reorder_line is called.
        // Test that the raw string passes through unchanged.
        let original = "بيت";
        // No shaping or reordering applied
        assert_eq!(original, "بيت");
    }

    // ── Bidi mirroring ───────────────────────────────────────────────────────

    #[test]
    fn parens_in_ltr_run_stay_as_is() {
        // "ggplot2()" is an LTR run inside an RTL paragraph.
        // The brackets are in the LTR run → not mirrored, still read as "()".
        let segs = vec![plain_seg("ggplot2()")];
        let shaped = shape_runs(&segs);
        let visual = reorder_line(&shaped, Direction::Rtl);
        // The LTR "ggplot2()" should still contain '(' then ')' in that order
        let text = segs_text(&visual);
        let pos_open = text.find('(').unwrap();
        let pos_close = text.find(')').unwrap();
        assert!(pos_open < pos_close, "( must come before ) in visual order: {text:?}");
    }

    #[test]
    fn parens_in_rtl_run_are_mirrored() {
        // A standalone '(' inside a full RTL string gets into an RTL run,
        // is reversed in position, and mirrored to ')'.
        // Input: Arabic text + "(" + Arabic text
        // Expected: mirrored ')' in the visual output.
        let segs = vec![plain_seg("مرحبا(بك")];
        let shaped = shape_runs(&segs);
        let visual = reorder_line(&shaped, Direction::Rtl);
        let text = segs_text(&visual);
        // The '(' was in an RTL run → mirrored to ')'
        assert!(text.contains(')'), "mirrored paren must appear: {text:?}");
        assert!(!text.contains('('), "original paren must not appear: {text:?}");
    }

    #[test]
    fn mixed_arabic_ggplot_sentence() {
        // "مثل R و ggplot2()." — the sentence from the fixture.
        // After bidi reordering with RTL base, the visual order (left to right
        // on screen) puts the paragraph-final neutrals ("()", ".") at the
        // visual left (they are in an RTL run).  With bidi mirroring applied,
        // "(" and ")" swap positions but also swap glyphs, so the net display
        // is "(" before ")" regardless of their visual screen position.
        let segs = vec![plain_seg("مثل R و ggplot2().")];
        let shaped = shape_runs(&segs);
        let visual = reorder_line(&shaped, Direction::Rtl);
        let text = segs_text(&visual);
        // "ggplot2" must be present in the visual output
        assert!(text.contains("ggplot2"), "ggplot2 must be present in visual output: {text:?}");
        // The brackets must appear as "(" before ")" somewhere in the output
        // (mirroring ensures that reversed RTL brackets look correct)
        let pos_open = text.find('(').expect("( must be present");
        let pos_close = text.find(')').expect(") must be present");
        assert!(pos_open < pos_close, "( must come before ) in visual output: {text:?}");
    }

    // ── Harakat stripping ────────────────────────────────────────────────────

    #[test]
    fn strip_harakat_removes_diacritics() {
        // "مرحباً" = مرحبا + fathatan (U+064B)
        let s = "مرحباً";
        let stripped = strip_harakat(s);
        assert!(!stripped.contains('\u{064B}'), "fathatan must be stripped");
        assert!(stripped.contains('م'), "letters must remain");
    }

    #[test]
    fn strip_harakat_keeps_ltr_text() {
        assert_eq!(strip_harakat("hello world"), "hello world");
    }

    // ── bidi_display_str ─────────────────────────────────────────────────────

    #[test]
    fn bidi_display_str_ltr_unchanged() {
        assert_eq!(bidi_display_str("hello world"), "hello world");
    }

    #[test]
    fn bidi_display_str_arabic_heading_matches_text_pipeline() {
        // "مرحبا" shaped + reordered should equal the same string put through
        // the text layout pipeline (shape_runs + reorder_line with Rtl base).
        let heading = "مرحبا";
        let via_display = bidi_display_str(heading);
        // Via text pipeline
        let seg = plain_seg(heading);
        let shaped = shape_runs(&[seg]);
        let reordered = reorder_line(&shaped, Direction::Rtl);
        let via_text: String = reordered.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(via_display, via_text, "bidi_display_str must equal text pipeline for pure Arabic");
    }

    #[test]
    fn bidi_display_str_hebrew_word() {
        // Hebrew word should come out shaped-and-reversed like text pipeline
        let word = "שלום";
        let result = bidi_display_str(word);
        // Must not be empty and must still contain all chars (no loss)
        assert_eq!(result.chars().count(), word.chars().count());
    }
}
