//! Highlights and notes as Markdown (`tomes notes`)

use crate::config::{BookState, Highlight};

/// A book's highlights by chapter, as a quote each, with its note after it
pub fn markdown(books: &[(&String, &BookState)]) -> String {
    let mut out = String::new();
    for (key, b) in books {
        let title = b.title.clone().unwrap_or_else(|| key.to_string());
        out.push_str(&format!("# {title}\n\n"));
        let mut hs: Vec<&Highlight> = b.highlights.iter().collect();
        // In the order you made them, by chapter as they come
        hs.sort_by_key(|h| h.created);
        let mut chapters: Vec<&str> = Vec::new();
        for h in &hs {
            if !chapters.contains(&h.chapter.as_str()) {
                chapters.push(&h.chapter);
            }
        }
        for c in chapters {
            if !c.is_empty() {
                out.push_str(&format!("## {}\n\n", c.split_whitespace().collect::<Vec<_>>().join(" ")));
            }
            for h in hs.iter().filter(|h| h.chapter == c) {
                for l in h.text.lines() {
                    out.push_str(if l.trim().is_empty() { ">" } else { "> " });
                    out.push_str(l.trim_end());
                    out.push('\n');
                }
                out.push('\n');
                if let Some(n) = &h.note {
                    out.push_str(n);
                    out.push_str("\n\n");
                }
            }
        }
    }
    out.trim_end().to_string()
}

/// A file name for a book's notes: its title, without what a file name
/// can't have
pub fn file_name(key: &str, b: &BookState) -> String {
    let title = b.title.clone().unwrap_or_else(|| key.to_string());
    let name: String = title.chars().map(|c| if "/\\:*?\"<>|".contains(c) { '-' } else { c }).collect();
    format!("{}.md", name.trim())
}

/// A book's highlights for Obsidian: front matter, then a quote each (as a
/// callout) with its note
pub fn obsidian(key: &str, b: &BookState) -> String {
    let title = b.title.clone().unwrap_or_else(|| key.to_string());
    let source = b.location.clone().unwrap_or_else(|| key.to_string());
    let yaml = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""));
    let mut out = format!(
        "---\ntitle: {}\nsource: {}\ntags: [tomes, highlights]\n---\n\n# {title}\n",
        yaml(&title),
        yaml(&source)
    );
    let mut hs: Vec<&Highlight> = b.highlights.iter().collect();
    hs.sort_by_key(|h| h.created);
    let mut chapter = "";
    for h in hs {
        if h.chapter != chapter {
            chapter = &h.chapter;
            out.push_str(&format!("\n## {}\n", h.chapter.split_whitespace().collect::<Vec<_>>().join(" ")));
        }
        out.push_str("\n> [!quote]\n");
        for l in h.text.lines() {
            out.push_str(&format!("> {}\n", l.trim_end()));
        }
        if let Some(n) = &h.note {
            out.push_str(&format!("\n{n}\n"));
        }
    }
    out
}

/// Readwise's CSV: Highlight, Title, Author, URL, Note, Location, Date
pub fn readwise(books: &[(&String, &BookState)]) -> String {
    let field = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    let mut out = String::from("Highlight,Title,Author,URL,Note,Location,Date\n");
    for (key, b) in books {
        let title = b.title.clone().unwrap_or_else(|| key.to_string());
        let url = b.location.clone().filter(|l| l.starts_with("http")).unwrap_or_default();
        let mut hs: Vec<&Highlight> = b.highlights.iter().collect();
        hs.sort_by_key(|h| h.created);
        for h in hs {
            out.push_str(&format!(
                "{},{},,{},{},{},{}\n",
                field(&h.text),
                field(&title),
                field(&url),
                field(h.note.as_deref().unwrap_or("")),
                field(&h.chapter.split_whitespace().collect::<Vec<_>>().join(" ")),
                field(&date(h.created)),
            ));
        }
    }
    out.trim_end().to_string()
}

/// `2026-12-04 10:00` (UTC)
fn date(secs: u64) -> String {
    let days = (secs / 86400) as i64;
    let rem = secs % 86400;
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", rem / 3600, rem % 3600 / 60)
}

/// `tomes review`: `n` highlights to look at again (the due ones first,
/// then the ones seen least lately), marked as seen, as text
pub fn review(state: &mut crate::config::State, n: usize) -> Option<String> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    review_at(state, n, now)
}

pub fn review_at(state: &mut crate::config::State, n: usize, now: u64) -> Option<String> {
    let mut all: Vec<(String, usize, u64, bool)> = Vec::new();
    for (key, b) in &state.books {
        for (i, h) in b.highlights.iter().enumerate() {
            let due = h.reviewed + h.interval as u64 * 86400 <= now;
            all.push((key.clone(), i, h.reviewed, due));
        }
    }
    if all.is_empty() {
        return None;
    }
    // Due first, then the ones seen longest ago
    all.sort_by_key(|(k, i, reviewed, due)| (!due, *reviewed, k.clone(), *i));
    let mut out = String::new();
    for (key, i, _, _) in all.into_iter().take(n) {
        let Some(b) = state.books.get_mut(&key) else { continue };
        let title = b.title.clone().unwrap_or_else(|| key.clone());
        let h = &mut b.highlights[i];
        out.push_str(&format!("{title} · {}\n", h.chapter.split_whitespace().collect::<Vec<_>>().join(" ")));
        for l in h.text.lines() {
            out.push_str(&format!("  │ {}\n", l.trim_end()));
        }
        if let Some(note) = &h.note {
            out.push_str(&format!("  {note}\n"));
        }
        out.push('\n');
        h.interval = if h.reviewed == 0 { 1 } else { (h.interval.max(1) * 2).min(365) };
        h.reviewed = now;
    }
    Some(out.trim_end().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_markdown() {
        let mut b = BookState { title: Some("A Book".into()), ..Default::default() };
        let h = |chapter: &str, text: &str, note: Option<&str>, created| Highlight {
            page: "p.html".into(),
            units: vec![1],
            chapter: chapter.into(),
            text: text.into(),
            note: note.map(String::from),
            created,
            ..Default::default()
        };
        b.highlights = vec![h("1  One", "First line\nsecond line", None, 1), h("2  Two", "Elsewhere", Some("Why?"), 2)];
        let key = "k".to_string();
        assert_eq!(
            markdown(&[(&key, &b)]),
            "# A Book\n\n## 1 One\n\n> First line\n> second line\n\n## 2 Two\n\n> Elsewhere\n\nWhy?"
        );
    }

    #[test]
    fn obsidian_readwise_and_review() {
        let mut b = BookState {
            title: Some("A \"Book\"".into()),
            location: Some("https://a.org/".into()),
            ..Default::default()
        };
        b.highlights = vec![
            Highlight { chapter: "1  One".into(), text: "First".into(), created: 86400, ..Default::default() },
            Highlight {
                chapter: "2  Two".into(),
                text: "Say \"hi\"".into(),
                note: Some("Why?".into()),
                created: 2 * 86400,
                ..Default::default()
            },
        ];
        let key = "k".to_string();
        let o = obsidian(&key, &b);
        assert!(
            o.starts_with(
                "---\ntitle: \"A \\\"Book\\\"\"\nsource: \"https://a.org/\"\ntags: [tomes, highlights]\n---\n"
            ),
            "{o}"
        );
        assert!(o.contains("## 2 Two\n\n> [!quote]\n> Say \"hi\"\n\nWhy?\n"), "{o}");
        assert_eq!(file_name(&key, &b), "A -Book-.md");
        let csv = readwise(&[(&key, &b)]);
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines[0], "Highlight,Title,Author,URL,Note,Location,Date");
        assert_eq!(
            lines[2],
            "\"Say \"\"hi\"\"\",\"A \"\"Book\"\"\",,\"https://a.org/\",\"Why?\",\"2 Two\",\"1970-01-03 00:00\""
        );
        // Review: both are due; then neither until a day later, then the
        // one seen longest ago
        let mut state = crate::config::State::default();
        state.books.insert(key.clone(), b);
        let day = 86400;
        assert!(review_at(&mut state, 5, 10 * day).unwrap().contains("First"));
        let hs = &state.books[&key].highlights;
        assert_eq!((hs[0].reviewed, hs[0].interval), (10 * day, 1));
        let again = review_at(&mut state, 1, 12 * day).unwrap();
        assert!(again.contains("First") || again.contains("Say"));
        let h = state.books[&key].highlights.iter().find(|h| h.reviewed == 12 * day).unwrap();
        assert_eq!(h.interval, 2, "doubles");
    }
}
