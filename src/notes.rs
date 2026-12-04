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
        };
        b.highlights = vec![h("1  One", "First line\nsecond line", None, 1), h("2  Two", "Elsewhere", Some("Why?"), 2)];
        let key = "k".to_string();
        assert_eq!(
            markdown(&[(&key, &b)]),
            "# A Book\n\n## 1 One\n\n> First line\n> second line\n\n## 2 Two\n\n> Elsewhere\n\nWhy?"
        );
    }
}
