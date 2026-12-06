//! Save a page as Markdown. Uses the document model, not the HTML or the
//! terminal output, so the result is clean and re-editable.

use crate::model::*;

/// Convert a `Page` to Markdown text
pub fn page_to_markdown(page: &Page) -> String {
    let mut out = String::new();
    for block in &page.blocks {
        block_to_md(block, &mut out, 0, &page.links);
    }
    // Footnotes at the bottom
    if !page.footnotes.is_empty() {
        out.push_str("\n---\n\n");
        for fn_ in &page.footnotes {
            out.push_str(&format!("[^{}]: ", fn_.label));
            for b in &fn_.blocks {
                block_to_md(b, &mut out, 0, &page.links);
            }
        }
    }
    out.trim_start().to_string()
}

fn block_to_md(block: &Block, out: &mut String, list_depth: usize, links: &[Link]) {
    match block {
        Block::Anchor(_) => {}
        Block::Heading { level, runs, .. } => {
            out.push('\n');
            for _ in 0..*level {
                out.push('#');
            }
            out.push(' ');
            out.push_str(&runs_to_md(runs, links));
            out.push('\n');
        }
        Block::Para(runs) => {
            out.push('\n');
            out.push_str(&runs_to_md(runs, links));
            out.push('\n');
        }
        Block::List { ordered, start, items, .. } => {
            out.push('\n');
            for (i, item) in items.iter().enumerate() {
                let prefix = if *ordered { format!("{}. ", i as u32 + start) } else { "- ".to_string() };
                let indent = "  ".repeat(list_depth);
                let mut item_text = String::new();
                for b in item {
                    block_to_md(b, &mut item_text, list_depth + 1, links);
                }
                let item_text = item_text.trim_start_matches('\n');
                // First line gets the list marker; subsequent lines indented
                let lines: Vec<&str> = item_text.lines().collect();
                for (j, line) in lines.iter().enumerate() {
                    if j == 0 {
                        out.push_str(&format!("{indent}{prefix}{line}\n"));
                    } else {
                        out.push_str(&format!("{indent}  {line}\n"));
                    }
                }
            }
        }
        Block::DefList(defs) => {
            out.push('\n');
            for (term, body) in defs {
                out.push_str(&format!("**{}**\n", runs_to_md(term, links)));
                for b in body {
                    block_to_md(b, out, 0, links);
                }
            }
        }
        Block::Quote(blocks) => {
            out.push('\n');
            let mut inner = String::new();
            for b in blocks {
                block_to_md(b, &mut inner, 0, links);
            }
            for line in inner.lines() {
                out.push_str(&format!("> {line}\n"));
            }
        }
        Block::Callout { title, body, .. } => {
            out.push('\n');
            if !title.is_empty() {
                out.push_str(&format!("> **{}**\n", runs_to_md(title, links)));
            }
            let mut inner = String::new();
            for b in body {
                block_to_md(b, &mut inner, 0, links);
            }
            for line in inner.lines() {
                out.push_str(&format!("> {line}\n"));
            }
        }
        Block::Code { lang, lines, .. } => {
            out.push('\n');
            let fence = match lang.as_deref() {
                Some(l) => format!("```{l}"),
                None => "```".to_string(),
            };
            out.push_str(&fence);
            out.push('\n');
            for line in lines {
                let text: String = line.iter().map(|r| r.text.as_str()).collect();
                out.push_str(&text);
                out.push('\n');
            }
            out.push_str("```\n");
        }
        Block::Term(term) => {
            out.push('\n');
            out.push_str("```\n");
            out.push_str(&term.commands());
            out.push('\n');
            out.push_str("```\n");
        }
        Block::Figure { alt, caption, .. } => {
            out.push('\n');
            let cap = runs_to_md(caption, links);
            let label = if !cap.is_empty() { cap } else { alt.clone() };
            out.push_str(&format!("*[Figure: {label}]*\n"));
        }
        Block::Table(table) => {
            out.push('\n');
            if !table.caption.is_empty() {
                out.push_str(&format!("*{}*\n\n", runs_to_md(&table.caption, links)));
            }
            if table.rows.is_empty() {
                return;
            }
            // Header row
            if let Some(first) = table.rows.first() {
                let cols = first.len();
                let header: Vec<String> = first.iter().map(|c| runs_to_md(&c.runs, links)).collect();
                out.push_str(&format!("| {} |\n", header.join(" | ")));
                out.push_str(&format!("| {} |\n", vec!["---"; cols].join(" | ")));
                for row in table.rows.iter().skip(1) {
                    let cells: Vec<String> = row.iter().map(|c| runs_to_md(&c.runs, links)).collect();
                    out.push_str(&format!("| {} |\n", cells.join(" | ")));
                }
            }
        }
        Block::Math(tex) => {
            out.push('\n');
            out.push_str(&format!("$$\n{tex}\n$$\n"));
        }
        Block::Tabset { titles, panes } => {
            for (title, pane) in titles.iter().zip(panes.iter()) {
                out.push('\n');
                out.push_str(&format!("### {title}\n"));
                for b in pane {
                    block_to_md(b, out, 0, links);
                }
            }
        }
        Block::Rule => {
            out.push_str("\n---\n");
        }
        Block::Comment { author, body, replies, .. } => {
            out.push('\n');
            out.push_str(&format!("**{}**\n", runs_to_md(author, links)));
            for b in body {
                block_to_md(b, out, 0, links);
            }
            for r in replies {
                block_to_md(r, out, 0, links);
            }
        }
        Block::Unsupported(_) => {}
        Block::Dir(_, blocks) => {
            for b in blocks {
                block_to_md(b, out, list_depth, links);
            }
        }
    }
}

fn runs_to_md(runs: &[Run], links: &[Link]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < runs.len() {
        let run = &runs[i];
        let text = &run.text;
        // Bold and italic
        let bold = run.style.bold;
        let italic = run.style.italic;
        let code = run.style.code;
        let strike = run.style.strike;
        // If this is a link, collect all runs with the same link
        if let Some(link_idx) = run.link {
            let mut link_text = String::new();
            let href = links.get(link_idx).map(|l| l.href.as_str()).unwrap_or("#");
            while i < runs.len() && runs[i].link == Some(link_idx) {
                link_text.push_str(&runs[i].text);
                i += 1;
            }
            let inner = apply_style(&link_text, bold, italic, code, strike);
            out.push_str(&format!("[{inner}]({href})"));
        } else {
            out.push_str(&apply_style(text, bold, italic, code, strike));
            i += 1;
        }
    }
    out
}

fn apply_style(text: &str, bold: bool, italic: bool, code: bool, strike: bool) -> String {
    if text.trim().is_empty() {
        return text.to_string();
    }
    let mut s = text.to_string();
    if code {
        return format!("`{s}`");
    }
    if strike {
        s = format!("~~{s}~~");
    }
    match (bold, italic) {
        (true, true) => format!("***{s}***"),
        (true, false) => format!("**{s}**"),
        (false, true) => format!("*{s}*"),
        (false, false) => s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heading_to_md() {
        let page = Page {
            href: "test.html".into(),
            title: "Test".into(),
            blocks: vec![
                Block::Heading { level: 1, number: None, runs: vec![Run::plain("Title")], id: None },
                Block::Para(vec![Run::plain("Body text")]),
            ],
            footnotes: Vec::new(),
            links: Vec::new(),
            palettes: Vec::new(),
            macros: String::new(),
            dir: crate::model::Direction::Ltr,
        };
        let md = page_to_markdown(&page);
        assert!(md.contains("# Title"), "got: {md}");
        assert!(md.contains("Body text"), "got: {md}");
    }

    #[test]
    fn code_block_to_md() {
        let page = Page {
            href: "test.html".into(),
            title: "Test".into(),
            blocks: vec![Block::Code {
                lang: Some("rust".into()),
                lines: vec![vec![Run::plain("fn main() {}")]],
                hidden: Vec::new(),
            }],
            footnotes: Vec::new(),
            links: Vec::new(),
            palettes: Vec::new(),
            macros: String::new(),
            dir: crate::model::Direction::Ltr,
        };
        let md = page_to_markdown(&page);
        assert!(md.contains("```rust"), "got: {md}");
        assert!(md.contains("fn main() {}"), "got: {md}");
        assert!(md.contains("```"), "got: {md}");
    }
}
