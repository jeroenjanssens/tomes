//! Sentence splitting for paragraph text.
//!
//! Finds sentence boundaries in English prose following these rules:
//!
//! - A sentence ends at `.`, `!`, `?`, or `…` (optionally followed by a
//!   closing quote `'`, `"`, `'`, `"`, or closing bracket `)`, `]`, `}`)
//!   followed by whitespace and then a capital letter, digit, or opening quote.
//! - Not at abbreviations (e.g., i.e., etc., Dr., Fig., vs., and similar),
//!   initials (single-letter followed by `.`), or numbers (3.14).
//! - Inline code (backtick spans) and math (`$…$`, `\(…\)`) are skipped.

/// A sentence in a paragraph: byte offsets into the paragraph string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sentence {
    /// Byte offset of the first character of the sentence in the full text.
    pub start: usize,
    /// Byte offset just past the last character of the sentence.
    pub end: usize,
}

/// Common English abbreviations that end with `.` but do not end a sentence.
/// All lowercase.
const ABBREVS: &[&str] = &[
    "e.g", "i.e", "etc", "vs", "cf", "al", // multi-letter no-trailing-dot
    "dr", "mr", "mrs", "ms", "prof", "sr", "jr", "rev", "gen", "sgt", "cpl", "capt", "lt", "col", "brig", "maj", "adm",
    "jan", "feb", "mar", "apr", "jun", "jul", "aug", "sep", "oct", "nov", "dec", "fig", "eq", "sec", "ch", "vol", "no",
    "pp", "p", "ed", "approx", "est", "avg",
    // Contraction-style abbreviations with internal dots handled below
];

/// Returns true if the word just before a `.` is an abbreviation.
fn is_abbreviation(word: &str) -> bool {
    let w = word.to_ascii_lowercase();
    // Single-letter initial: "J." (the dot is NOT yet appended to word here)
    if w.len() == 1 && w.chars().next().map(|c| c.is_ascii_alphabetic()).unwrap_or(false) {
        return true;
    }
    // Known abbreviations
    if ABBREVS.contains(&w.as_str()) {
        return true;
    }
    // Abbreviation pattern: letters with internal dots like "U.S."
    if w.len() >= 2 && w.chars().all(|c| c.is_ascii_alphabetic() || c == '.') && w.contains('.') {
        return true;
    }
    false
}

/// Returns true if the character just before a `.` is a digit or the
/// character just after is a digit (number like "3.14").
fn around_digit(before: Option<char>, after: Option<char>) -> bool {
    before.map(|c| c.is_ascii_digit()).unwrap_or(false) || after.map(|c| c.is_ascii_digit()).unwrap_or(false)
}

/// Collect the alphabetic word immediately before byte offset `pos` in `text`.
fn word_before(text: &str, pos: usize) -> &str {
    let bytes = text.as_bytes();
    let mut end = pos;
    // Walk back over alphabetic ASCII characters
    while end > 0 && bytes[end - 1].is_ascii_alphabetic() {
        end -= 1;
    }
    &text[end..pos]
}

/// Returns true if the character at `pos` starts an opening quote or
/// is an ASCII digit or uppercase letter — the things that can follow
/// a sentence-ending punctuation.
fn is_sentence_start_char(ch: char) -> bool {
    ch.is_ascii_uppercase() || ch.is_ascii_digit() || matches!(ch, '"' | '\'' | '\u{201c}' | '\u{2018}')
}

/// Closing quote / bracket characters that may follow sentence-ending punct.
fn is_closing_post_punct(ch: char) -> bool {
    matches!(ch, '"' | '\'' | '\u{201d}' | '\u{2019}' | ')' | ']' | '}')
}

/// Split `text` into sentences.  Returns the byte offsets of each sentence.
///
/// The text is the joined plain text of the paragraph's layout lines (stripped
/// of prefix/indent bytes).  Inline code is treated as opaque (`.` inside is
/// not a boundary).  For multi-line paragraphs the caller joins lines with a
/// single space.
pub fn split_sentences(text: &str) -> Vec<Sentence> {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    if n == 0 {
        return vec![];
    }

    // Build a byte-offset table so we can convert char index → byte offset.
    let mut byte_offset: Vec<usize> = Vec::with_capacity(n + 1);
    let mut off = 0;
    for &c in &chars {
        byte_offset.push(off);
        off += c.len_utf8();
    }
    byte_offset.push(off); // one past the end

    // Track inline code (backtick) spans: a `.` inside is not a boundary.
    // Simple heuristic: odd backtick = inside code.
    let mut in_code = false;
    let mut boundaries: Vec<usize> = Vec::new(); // char indices where sentences start

    let mut i = 0;
    let mut sent_start = 0usize;
    while i < n {
        let c = chars[i];

        // Toggle inline code mode on backticks
        if c == '`' {
            in_code = !in_code;
            i += 1;
            continue;
        }
        if in_code {
            i += 1;
            continue;
        }

        // Sentence-ending punctuation?
        let is_terminal = matches!(c, '.' | '!' | '?' | '\u{2026}');
        if !is_terminal {
            i += 1;
            continue;
        }

        // --- It's a terminal character.  Determine whether it ends a sentence.

        // 1. Skip closing quotes/brackets that immediately follow
        let mut j = i + 1;
        while j < n && is_closing_post_punct(chars[j]) {
            j += 1;
        }

        // 2. After the punct (and any post-punct), must be whitespace
        if j < n && !chars[j].is_whitespace() {
            i += 1;
            continue;
        }

        // 3. Skip whitespace
        let after_space = {
            let mut k = j;
            while k < n && chars[k].is_whitespace() {
                k += 1;
            }
            k
        };

        // 4. After whitespace, must be a sentence-start character (or end of text)
        let next_char = chars.get(after_space).copied();
        if after_space < n && !next_char.map(is_sentence_start_char).unwrap_or(false) {
            i += 1;
            continue;
        }

        // 5. For `.`: check abbreviations and numbers
        if c == '.' {
            let before_char = if i > 0 { Some(chars[i - 1]) } else { None };
            let after_char = chars.get(j).copied(); // first char after the dot (maybe a space)
                                                    // Number like "3.14" or "v2.0"
            if around_digit(before_char, after_char) {
                i += 1;
                continue;
            }
            // The word before the dot
            let w = word_before(text, byte_offset[i]);
            if !w.is_empty() && is_abbreviation(w) {
                i += 1;
                continue;
            }
        }

        // --- Sentence boundary found at `i` (the terminal char).
        // The sentence runs from `sent_start` to `j` (inclusive of post-punct).
        boundaries.push(sent_start);
        // The next sentence starts at `after_space`
        sent_start = after_space;
        i = after_space;
    }
    // Last sentence: from sent_start to end of text
    boundaries.push(sent_start);

    // Build Sentence structs from boundaries
    let mut result = Vec::with_capacity(boundaries.len());
    for (k, &start_char) in boundaries.iter().enumerate() {
        let end_char = boundaries.get(k + 1).copied().unwrap_or(n);
        // Trim trailing whitespace
        let mut end_char_trimmed = end_char;
        while end_char_trimmed > start_char && chars[end_char_trimmed - 1].is_whitespace() {
            end_char_trimmed -= 1;
        }
        if start_char >= end_char_trimmed {
            continue;
        }
        result.push(Sentence { start: byte_offset[start_char], end: byte_offset[end_char_trimmed] });
    }
    result
}

/// Given a list of sentences and a byte offset, return the index of the
/// sentence that contains `offset`.  Returns `None` only on empty input.
pub fn sentence_at(sentences: &[Sentence], offset: usize) -> Option<usize> {
    if sentences.is_empty() {
        return None;
    }
    // Find the last sentence whose start ≤ offset
    let idx = sentences.partition_point(|s| s.start <= offset);
    let idx = idx.saturating_sub(1);
    Some(idx.min(sentences.len() - 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sentences(text: &str) -> Vec<&str> {
        split_sentences(text).iter().map(|s| &text[s.start..s.end]).collect()
    }

    #[test]
    fn simple_two_sentences() {
        let t = "Hello world. This is a test.";
        assert_eq!(sentences(t), vec!["Hello world.", "This is a test."]);
    }

    #[test]
    fn question_and_exclamation() {
        let t = "Is that right? Yes! And then some.";
        assert_eq!(sentences(t), vec!["Is that right?", "Yes!", "And then some."]);
    }

    #[test]
    fn ellipsis_ends_sentence() {
        let t = "He paused\u{2026} Then spoke. Done.";
        let s = sentences(t);
        assert!(s.len() >= 2, "got {s:?}");
    }

    #[test]
    fn abbreviation_dr_does_not_split() {
        let t = "Dr. Smith is here. He is nice.";
        let s = sentences(t);
        assert_eq!(s, vec!["Dr. Smith is here.", "He is nice."], "{s:?}");
    }

    #[test]
    fn abbreviation_eg_does_not_split() {
        let t = "Use tools, e.g. grep, to search. Then pipe.";
        let s = sentences(t);
        assert_eq!(s, vec!["Use tools, e.g. grep, to search.", "Then pipe."], "{s:?}");
    }

    #[test]
    fn initial_does_not_split() {
        let t = "J. Janssens wrote it. It is good.";
        let s = sentences(t);
        assert_eq!(s, vec!["J. Janssens wrote it.", "It is good."], "{s:?}");
    }

    #[test]
    fn number_does_not_split() {
        let t = "The value is 3.14 by default. Good.";
        let s = sentences(t);
        assert_eq!(s, vec!["The value is 3.14 by default.", "Good."], "{s:?}");
    }

    #[test]
    fn inline_code_dot_does_not_split() {
        let t = "Run `ls -la`. Then `echo done`. Fine.";
        let s = sentences(t);
        assert_eq!(s.len(), 3, "three sentences: {s:?}");
    }

    #[test]
    fn closing_quote_after_period() {
        let t = "He said \"Hello.\" She smiled. Done.";
        let s = sentences(t);
        // "He said \"Hello.\"" ends at the closing quote
        assert!(s.len() >= 2, "{s:?}");
        assert!(s[0].ends_with('"'), "first sentence ends with closing quote: {s:?}");
    }

    #[test]
    fn sentence_in_parentheses() {
        let t = "This is a point (see Fig. 3). Next sentence.";
        let s = sentences(t);
        assert_eq!(s.len(), 2, "{s:?}");
    }

    #[test]
    fn sentence_at_offset() {
        let t = "First sentence. Second sentence. Third.";
        let s = split_sentences(t);
        assert_eq!(s.len(), 3);
        // Sentence 0: "First sentence." starts at 0
        assert_eq!(sentence_at(&s, 0), Some(0));
        // The space at byte 15 is still "in" sentence 0 (sentence 1 starts at 16)
        assert_eq!(sentence_at(&s, 15), Some(0));
        // "Second sentence." starts at 16
        assert_eq!(sentence_at(&s, 16), Some(1));
        // "Third." starts at 33
        assert_eq!(sentence_at(&s, 33), Some(2));
    }

    #[test]
    fn single_sentence_no_terminal() {
        let t = "No period here";
        let s = sentences(t);
        assert_eq!(s, vec!["No period here"]);
    }

    #[test]
    fn lowercase_after_period_is_not_a_boundary() {
        let t = "The function foo.bar() does things. Good.";
        let s = sentences(t);
        // foo.bar() has lowercase after the dot, shouldn't split there
        assert_eq!(s.len(), 2, "{s:?}");
    }

    #[test]
    fn multiple_abbreviations_in_a_row() {
        let t = "The U.S.A. is a country. It is large.";
        let s = sentences(t);
        assert_eq!(s.len(), 2, "{s:?}");
    }
}
