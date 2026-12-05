//! Info files (`.info`, `.info.gz`, and split ones with `.info-1`, …): the
//! manuals that `info` and Emacs read. A node is a page; the outline is the
//! nodes, nested by their `Up:` lines. Each node's text becomes HTML here:
//! headings from their underlines (`***`, `===`, `---`), menus and `*Note`
//! cross-references as links between nodes, indented blocks as examples.

use std::io::Read;
use std::path::{Path, PathBuf};

use crate::model::build::{linked, PageBuilder};
use crate::model::{Block, Footnote, Run, Style};
use crate::source::Source;

/// Locations like `info:sed`
pub const PREFIX: &str = "info:";

/// A node: its name, where it goes up to, and its text
#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub up: Option<String>,
    pub text: String,
}

/// Where info files are: `INFOPATH`, and the usual places
fn info_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> =
        std::env::var("INFOPATH").unwrap_or_default().split(':').filter(|d| !d.is_empty()).map(PathBuf::from).collect();
    for d in [
        "/usr/share/info",
        "/usr/local/share/info",
        "/opt/homebrew/share/info",
        "/usr/local/opt/texinfo/share/info",
        "/opt/homebrew/opt/texinfo/share/info",
        "/run/current-system/sw/share/info",
    ] {
        dirs.push(PathBuf::from(d));
    }
    if let Some(h) = dirs::home_dir() {
        dirs.push(h.join(".local/share/info"));
    }
    dirs
}

/// The file of a manual by name (`sed`: `sed.info` or `sed.info.gz`)
pub fn find(name: &str) -> Option<PathBuf> {
    for d in info_dirs() {
        for f in [format!("{name}.info"), format!("{name}.info.gz"), name.to_string(), format!("{name}.gz")] {
            let p = d.join(&f);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

/// A file's text, unpacked if it's `.gz`, with `\n` line ends (a file
/// copied on Windows has `\r\n`)
fn read_maybe_gz(path: &Path) -> Option<String> {
    let mut data = std::fs::read(path).ok()?;
    if data.starts_with(&[0x1f, 0x8b]) {
        let mut out = Vec::new();
        flate2::read::GzDecoder::new(&data[..]).read_to_end(&mut out).ok()?;
        data = out;
    }
    Some(String::from_utf8_lossy(&data).replace("\r\n", "\n"))
}

/// `File: sed.info,  Node: Overview,  Next: …,  Up: Invoking sed`
fn header_field<'a>(header: &'a str, field: &str) -> Option<&'a str> {
    let key = format!("{field}:");
    let start = header.find(&key)? + key.len();
    let rest = &header[start..];
    let end = rest.find(",  ").or_else(|| rest.find('\t')).unwrap_or(rest.len());
    Some(rest[..end].trim())
}

/// Every node of a manual, in order (the parts of a split one too)
pub fn nodes(path: &Path) -> Option<Vec<Node>> {
    let text = read_maybe_gz(path)?;
    let mut chunks: Vec<String> = Vec::new();
    // A split manual: the main file lists its parts
    if let Some(ind) = text.split('\u{1f}').find(|c| c.trim_start().starts_with("Indirect:")) {
        let dir = path.parent().unwrap_or(Path::new("."));
        for line in ind.lines().skip(1) {
            let Some((file, _)) = line.split_once(':') else { continue };
            let file = file.trim();
            if file.is_empty() {
                continue;
            }
            let part = dir.join(file);
            let part = if part.exists() { part } else { dir.join(format!("{file}.gz")) };
            if let Some(t) = read_maybe_gz(&part) {
                chunks.extend(t.split('\u{1f}').map(String::from));
            }
        }
    } else {
        chunks.extend(text.split('\u{1f}').map(String::from));
    }
    let mut out = Vec::new();
    for c in chunks {
        let c = c.trim_start_matches(['\n', '\x0c']);
        let Some((header, body)) = c.split_once('\n') else { continue };
        if !header.starts_with("File:") {
            continue;
        }
        let Some(name) = header_field(header, "Node") else { continue };
        out.push(Node {
            name: name.to_string(),
            up: header_field(header, "Up").map(String::from).filter(|u| !u.starts_with('(')),
            text: body.to_string(),
        });
    }
    (!out.is_empty()).then_some(out)
}

/// A node's page: `Command-Line Options` → `Command-Line-Options.html`
pub fn page_of(node: &str) -> String {
    let mut s: String =
        node.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).collect();
    while s.contains("--") {
        s = s.replace("--", "-");
    }
    format!("{}.html", s.trim_matches('-'))
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Where a reference goes: `Overview` is `Overview.html`; `(sed)Overview`,
/// in another manual, is `../sed/Overview.html` when all manuals are one
/// book (`cross`), and nowhere otherwise
fn target(node: &str, cross: bool) -> Option<String> {
    let node = node.trim();
    match node.strip_prefix('(').and_then(|r| r.split_once(')')) {
        Some((manual, rest)) if cross => {
            let manual = manual.trim_end_matches(".info");
            Some(format!("../{manual}/{}", page_of(if rest.trim().is_empty() { "Top" } else { rest.trim() })))
        }
        Some(_) => None,
        None => Some(page_of(node)),
    }
}

/// `*Note Overview::` and `*note Invoking: Invoking sed.` as links, and
/// footnote marks (`word(1)`) as links to the footnotes
fn link_notes(text: &str, cross: bool) -> String {
    let marks = regex::Regex::new(r"(\w|[.,;:!?)])\((\d+)\)").expect("a regex");
    let html = link_notes_only(text, cross);
    marks
        .replace_all(&html, r##"$1<a href="#fn$2" class="footnote-ref" role="doc-noteref"><sup>$2</sup></a>"##)
        .to_string()
}

fn link_notes_only(text: &str, cross: bool) -> String {
    let re =
        regex::Regex::new(r"\*[Nn]ote[ \n]+([^:*]+?)::|\*[Nn]ote[ \n]+([^:*]+?):[ \n]+([^.,]+)[.,]").expect("a regex");
    let mut out = String::new();
    let mut last = 0;
    for c in re.captures_iter(text) {
        let m = c.get(0).expect("a match");
        out.push_str(&escape(&text[last..m.start()]));
        let (label, node) = match (c.get(1), c.get(2), c.get(3)) {
            (Some(n), _, _) => (n.as_str(), n.as_str()),
            (_, Some(l), Some(n)) => (l.as_str(), n.as_str()),
            _ => (m.as_str(), m.as_str()),
        };
        let (label, node) = (squash(label), squash(node));
        // `*Note` stands for "See"; `*note` follows a "see" of its own
        let see = if m.as_str().starts_with("*N") { "See " } else { "" };
        match target(&node, cross) {
            Some(href) => out.push_str(&format!("{see}<a href=\"{href}\">{}</a>", escape(&label))),
            // Another manual, in a book of its own: as text
            None => out.push_str(&escape(&format!("{see}{label}"))),
        }
        // Keep the punctuation that ended a `*note Label: Node.`
        if c.get(3).is_some() {
            out.push_str(&escape(&m.as_str()[m.as_str().len() - 1..]));
        }
        last = m.end();
    }
    out.push_str(&escape(&text[last..]));
    out
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A heading's level from its underline: `*` chapter, `=` section, `-`, `.`
fn underline_level(line: &str, above: &str) -> Option<u8> {
    let t = line.trim_end();
    let c = t.chars().next()?;
    let level = match c {
        '*' => 1,
        '=' => 2,
        '-' => 3,
        '.' => 4,
        _ => return None,
    };
    (t.chars().all(|x| x == c) && t.chars().count() >= 3 && !above.trim().is_empty()).then_some(level)
}

/// A node's text as HTML
pub fn node_html(node: &Node, cross: bool) -> String {
    let lines: Vec<&str> = node.text.lines().collect();
    let mut body = String::new();
    let mut i = 0;
    let mut para: Vec<String> = Vec::new();
    let flush = |body: &mut String, para: &mut Vec<String>| {
        if !para.is_empty() {
            body.push_str(&format!("<p>{}</p>\n", link_notes(&para.join("\n"), cross)));
            para.clear();
        }
    };
    let mut footnotes = false;
    let item = regex::Regex::new(r"^\* ([^:]+)::\s*(.*)$|^\* ([^:]+): ([^.,\t]+)[.,\t]\s*(.*)$").expect("a regex");
    while i < lines.len() {
        let l = lines[i];
        // Footnotes come last: `---------- Footnotes ----------`
        if l.trim() == "---------- Footnotes ----------" {
            flush(&mut body, &mut para);
            body.push_str("<section class=\"footnotes\" id=\"footnotes\"><ol>\n");
            footnotes = true;
            i += 1;
            continue;
        }
        if footnotes {
            let t = l.trim();
            if let Some(rest) = t.strip_prefix('(').and_then(|r| r.split_once(')')) {
                let (n, text) = rest;
                let mut text = text.trim().to_string();
                i += 1;
                while i < lines.len() && !lines[i].trim().is_empty() && !lines[i].trim().starts_with('(') {
                    text.push(' ');
                    text.push_str(lines[i].trim());
                    i += 1;
                }
                body.push_str(&format!("<li id=\"fn{n}\"><p>{}</p></li>\n", link_notes(&text, cross)));
                continue;
            }
            i += 1;
            continue;
        }
        if let Some(next) = lines.get(i + 1) {
            if let Some(level) = underline_level(next, l) {
                flush(&mut body, &mut para);
                let t = l.trim();
                let id = page_of(&node.name).trim_end_matches(".html").to_string();
                // The number apart, as Pandoc writes it
                let heading = match t.split_once(' ') {
                    Some((n, rest))
                        if n.chars().next().is_some_and(|c| c.is_ascii_digit() || c.is_ascii_uppercase())
                            && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '.')
                            && n.chars().any(|c| c.is_ascii_digit()) =>
                    {
                        format!("<span class=\"header-section-number\">{}</span> {}", escape(n), escape(rest))
                    }
                    _ => escape(t),
                };
                body.push_str(&format!("<h{level} id=\"{}\">{heading}</h{level}>\n", escape(&id)));
                i += 2;
                continue;
            }
        }
        // A menu: `* Menu:`, then `* Label::  what` or `* Label: Node.  what`
        if l.trim() == "* Menu:" {
            flush(&mut body, &mut para);
            body.push_str("<ul class=\"menu\">\n");
            i += 1;

            while i < lines.len() {
                let t = lines[i];
                if let Some(c) = item.captures(t) {
                    let (label, node, what) = match (c.get(1), c.get(3)) {
                        (Some(l), _) => (l.as_str(), l.as_str(), c.get(2).map(|m| m.as_str()).unwrap_or("")),
                        (_, Some(l)) => (
                            l.as_str(),
                            c.get(4).map(|m| m.as_str()).unwrap_or(""),
                            c.get(5).map(|m| m.as_str()).unwrap_or(""),
                        ),
                        _ => break,
                    };
                    let what =
                        if what.trim().is_empty() { String::new() } else { format!(": {}", escape(what.trim())) };
                    match target(node, cross) {
                        Some(href) => {
                            body.push_str(&format!("<li><a href=\"{href}\">{}</a>{what}</li>\n", escape(label.trim())))
                        }
                        None => body.push_str(&format!("<li>{}{what}</li>\n", escape(label.trim()))),
                    }
                } else if (!t.trim().is_empty() && !t.starts_with(' ')) || t.trim().starts_with("----------") {
                    break;
                }
                i += 1;
            }
            body.push_str("</ul>\n");
            continue;
        }
        if l.trim().is_empty() {
            flush(&mut body, &mut para);
            i += 1;
            continue;
        }
        // An example: lines indented by 5 or more, in a block of their own
        if l.starts_with("     ") && para.is_empty() {
            let mut ex = Vec::new();
            while i < lines.len() && (lines[i].starts_with("     ") || lines[i].trim().is_empty()) {
                if lines[i].trim().is_empty() && lines.get(i + 1).is_none_or(|n| !n.starts_with("     ")) {
                    break;
                }
                ex.push(lines[i].get(5..).unwrap_or("").to_string());
                i += 1;
            }
            body.push_str(&format!("<pre><code>{}</code></pre>\n", escape(&ex.join("\n"))));
            continue;
        }
        // A table entry (`@table`): names on unindented lines, then their
        // text indented by 5
        if para.is_empty() && !l.starts_with(' ') {
            let mut j = i;
            while j < lines.len() && !lines[j].trim().is_empty() && !lines[j].starts_with(' ') {
                j += 1;
            }
            let indented = lines.get(j).is_some_and(|n| n.starts_with("     ") && !n.trim().is_empty());
            if indented && j - i <= 4 && lines[i..j].iter().all(|t| t.trim().chars().count() < 60) {
                let terms: Vec<String> = lines[i..j].iter().map(|t| link_notes(t.trim(), cross)).collect();
                let mut dd = Vec::new();
                let mut k = j;
                while k < lines.len() && lines[k].starts_with("     ") && !lines[k].trim().is_empty() {
                    dd.push(lines[k].trim().to_string());
                    k += 1;
                }
                body.push_str(&format!(
                    "<dl><dt>{}</dt><dd><p>{}</p></dd></dl>\n",
                    terms.join(", "),
                    link_notes(&dd.join("\n"), cross)
                ));
                i = k;
                continue;
            }
        }
        para.push(l.trim().to_string());
        i += 1;
    }
    flush(&mut body, &mut para);
    if footnotes {
        body.push_str("</ol></section>\n");
    }
    // Table entries one after another are one list
    body.replace("</dl>\n<dl>", "")
}

/// Inline text from an info node with `*Note` references and footnote markers
/// converted to `Run`s with registered links.
///
/// `page_href` is the page's href (for resolving relative cross-links).
fn note_runs(text: &str, cross: bool, page_href: &str, pb: &mut PageBuilder) -> Vec<Run> {
    let re =
        regex::Regex::new(r"\*[Nn]ote[ \n]+([^:*]+?)::|\*[Nn]ote[ \n]+([^:*]+?):[ \n]+([^.,]+)[.,]").expect("a regex");
    let mark = regex::Regex::new(r"(\w|[.,;:!?)])\((\d+)\)").expect("a regex");
    let mut runs = Vec::new();
    let squash_note = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");

    let mut pos = 0;
    for c in re.captures_iter(text) {
        let m = c.get(0).expect("match");
        if m.start() > pos {
            runs.extend(plain_runs(&text[pos..m.start()], pb, &mark));
        }
        let (label, node_name) = match (c.get(1), c.get(2), c.get(3)) {
            (Some(n), _, _) => (squash_note(n.as_str()), squash_note(n.as_str())),
            (_, Some(l), Some(n)) => (squash_note(l.as_str()), squash_note(n.as_str())),
            _ => (m.as_str().to_string(), m.as_str().to_string()),
        };
        let see = m.as_str().starts_with("*N");
        match target(&node_name, cross) {
            Some(rel_href) => {
                let abs_href = crate::formats::html::resolve_path(page_href, &rel_href);
                let idx = pb.internal(abs_href);
                if see {
                    runs.push(Run::plain("See "));
                }
                runs.push(linked(label, idx));
            }
            None => {
                if see {
                    runs.push(Run::plain(format!("See {label}")));
                } else {
                    runs.push(Run::plain(label));
                }
            }
        }
        // Keep trailing punctuation for `*note Label: Node.`
        if c.get(3).is_some() {
            let tail = m.as_str();
            runs.push(Run::plain(tail[tail.len() - 1..].to_string()));
        }
        pos = m.end();
    }
    if pos < text.len() {
        runs.extend(plain_runs(&text[pos..], pb, &mark));
    }
    runs
}

/// Convert plain text (no `*Note`) to runs, converting `word(N)` footnote markers.
fn plain_runs(text: &str, pb: &mut PageBuilder, mark: &regex::Regex) -> Vec<Run> {
    let mut runs = Vec::new();
    let mut pos = 0;
    for c in mark.captures_iter(text) {
        let m = c.get(0).expect("match");
        let n = c.get(2).expect("n").as_str();
        if m.start() + 1 > pos {
            runs.push(Run::plain(&text[pos..m.start() + 1])); // the char before `(`
        }
        let fn_id = format!("fn{n}");
        let idx = pb.footnote_ref(fn_id);
        runs.push(Run {
            text: crate::formats::html::superscript(n),
            style: Style { note: true, ..Default::default() },
            link: Some(idx),
        });
        pos = m.end();
    }
    if pos < text.len() {
        runs.push(Run::plain(&text[pos..]));
    }
    runs
}

/// Build a node's page model directly via [`PageBuilder`] (no HTML round-trip).
///
/// `page_href` is the absolute path of this page within the book (e.g.
/// `companion/Top.html`), used to resolve relative cross-manual links.
pub fn node_to_page(node: &Node, cross: bool, page_href: &str) -> crate::model::Page {
    // Keep blocks in a separate Vec so we can merge adjacent DefLists at the end.
    // `pb` is used only for link/footnote registration.
    let mut pb = PageBuilder::new(page_href);
    let mut blocks: Vec<Block> = Vec::new();
    let mut footnotes: Vec<Footnote> = Vec::new();
    let lines: Vec<&str> = node.text.lines().collect();
    let mut i = 0;
    let mut para_lines: Vec<String> = Vec::new();
    let item = regex::Regex::new(r"^\* ([^:]+)::\s*(.*)$|^\* ([^:]+): ([^.,\t]+)[.,\t]\s*(.*)$").expect("a regex");
    let mut in_footnotes = false;

    macro_rules! flush_para {
        () => {
            if !para_lines.is_empty() {
                // Join with a space: in HTML, whitespace is normalized, so
                // para_lines.join("\n") and para_lines.join(" ") produce the
                // same visual output after parsing.
                let joined = para_lines.join(" ");
                para_lines.clear();
                let runs = note_runs(&joined, cross, page_href, &mut pb);
                if !runs.is_empty() {
                    blocks.push(Block::Para(runs));
                }
            }
        };
    }

    while i < lines.len() {
        let l = lines[i];

        if l.trim() == "---------- Footnotes ----------" {
            flush_para!();
            in_footnotes = true;
            i += 1;
            continue;
        }
        if in_footnotes {
            let t = l.trim();
            if let Some(rest) = t.strip_prefix('(').and_then(|r| r.split_once(')')) {
                let (n, text_start) = rest;
                let fn_id = format!("fn{n}");
                let mut fn_text = text_start.trim().to_string();
                i += 1;
                while i < lines.len() && !lines[i].trim().is_empty() && !lines[i].trim().starts_with('(') {
                    fn_text.push(' ');
                    fn_text.push_str(lines[i].trim());
                    i += 1;
                }
                let fn_runs = note_runs(&fn_text, cross, page_href, &mut pb);
                let fn_blocks = if fn_runs.is_empty() { vec![] } else { vec![Block::Para(fn_runs)] };
                footnotes.push(Footnote { id: fn_id, label: n.to_string(), blocks: fn_blocks });
                continue;
            }
            i += 1;
            continue;
        }

        // Heading from underline
        if let Some(next) = lines.get(i + 1) {
            if let Some(level) = underline_level(next, l) {
                flush_para!();
                let t = l.trim();
                let (num, title_text) = match t.split_once(' ') {
                    Some((n, rest))
                        if n.chars().next().is_some_and(|c| c.is_ascii_digit() || c.is_ascii_uppercase())
                            && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '.')
                            && n.chars().any(|c| c.is_ascii_digit()) =>
                    {
                        (Some(n.to_string()), rest.trim().to_string())
                    }
                    _ => (None, t.to_string()),
                };
                let runs = vec![Run::plain(&title_text)];
                blocks.push(Block::Heading { level, number: num, runs, id: None });
                i += 2;
                continue;
            }
        }

        // Menu
        if l.trim() == "* Menu:" {
            flush_para!();
            let mut items: Vec<Vec<Block>> = Vec::new();
            i += 1;
            while i < lines.len() {
                let t = lines[i];
                if let Some(c) = item.captures(t) {
                    let (label, node_name, what) = match (c.get(1), c.get(3)) {
                        (Some(l_m), _) => (
                            squash(l_m.as_str()),
                            l_m.as_str().to_string(),
                            c.get(2).map(|m| m.as_str()).unwrap_or("").to_string(),
                        ),
                        (_, Some(l_m)) => (
                            squash(l_m.as_str()),
                            c.get(4).map(|m| m.as_str()).unwrap_or("").to_string(),
                            c.get(5).map(|m| m.as_str()).unwrap_or("").to_string(),
                        ),
                        _ => break,
                    };
                    let what_trimmed = what.trim();
                    let mut runs: Vec<Run> = Vec::new();
                    match target(&node_name, cross) {
                        Some(rel_href) => {
                            let abs_href = crate::formats::html::resolve_path(page_href, &rel_href);
                            let idx = pb.internal(abs_href);
                            runs.push(linked(label, idx));
                        }
                        None => {
                            runs.push(Run::plain(label));
                        }
                    }
                    if !what_trimmed.is_empty() {
                        runs.push(Run::plain(format!(": {what_trimmed}")));
                    }
                    items.push(vec![Block::Para(runs)]);
                } else if (!t.trim().is_empty() && !t.starts_with(' ')) || t.trim().starts_with("----------") {
                    break;
                }
                i += 1;
            }
            if !items.is_empty() {
                blocks.push(Block::List { ordered: false, start: 1, markers: None, items });
            }
            continue;
        }

        if l.trim().is_empty() {
            flush_para!();
            i += 1;
            continue;
        }

        // Example block: 5+ space indent
        if l.starts_with("     ") && para_lines.is_empty() {
            let mut ex_lines: Vec<Vec<Run>> = Vec::new();
            while i < lines.len() && (lines[i].starts_with("     ") || lines[i].trim().is_empty()) {
                if lines[i].trim().is_empty() && lines.get(i + 1).is_none_or(|n| !n.starts_with("     ")) {
                    break;
                }
                ex_lines.push(vec![Run::plain(lines[i].get(5..).unwrap_or(""))]);
                i += 1;
            }
            if !ex_lines.is_empty() {
                blocks.push(Block::Code { lang: None, lines: ex_lines, hidden: Vec::new() });
            }
            continue;
        }

        // Table entry
        if para_lines.is_empty() && !l.starts_with(' ') {
            let mut j = i;
            while j < lines.len() && !lines[j].trim().is_empty() && !lines[j].starts_with(' ') {
                j += 1;
            }
            let indented = lines.get(j).is_some_and(|n| n.starts_with("     ") && !n.trim().is_empty());
            if indented && j - i <= 4 && lines[i..j].iter().all(|t| t.trim().chars().count() < 60) {
                let mut key_runs: Vec<Run> = Vec::new();
                for (ti, term) in lines[i..j].iter().enumerate() {
                    if ti > 0 {
                        key_runs.push(Run::plain(", "));
                    }
                    key_runs.extend(note_runs(term.trim(), cross, page_href, &mut pb));
                }
                let mut dd_lines: Vec<String> = Vec::new();
                let mut k = j;
                while k < lines.len() && lines[k].starts_with("     ") && !lines[k].trim().is_empty() {
                    dd_lines.push(lines[k].trim().to_string());
                    k += 1;
                }
                let dd_runs = note_runs(&dd_lines.join("\n"), cross, page_href, &mut pb);
                let dd_blocks = if dd_runs.is_empty() { vec![] } else { vec![Block::Para(dd_runs)] };
                blocks.push(Block::DefList(vec![(key_runs, dd_blocks)]));
                i = k;
                continue;
            }
        }

        para_lines.push(l.trim().to_string());
        i += 1;
    }
    flush_para!();

    // Merge adjacent DefList blocks (matches node_html's `body.replace("</dl>\n<dl>", "")`)
    let mut merged: Vec<Block> = Vec::new();
    for block in blocks {
        if let Block::DefList(ref new_entries) = block {
            if let Some(Block::DefList(prev)) = merged.last_mut() {
                prev.extend(new_entries.clone());
                continue;
            }
        }
        merged.push(block);
    }

    // Build the final Page from the parts we collected separately.
    let mut page = pb.build();
    page.blocks = merged;
    page.footnotes = footnotes;
    // Set the title from the first heading
    page.title = page
        .blocks
        .iter()
        .find_map(|b| if let Block::Heading { runs, .. } = b { Some(crate::model::runs_text(runs)) } else { None })
        .unwrap_or_else(|| node.name.clone());
    page
}

/// A manual's nodes, as a book with a page per node
pub struct InfoSource {
    path: PathBuf,
    nodes: Vec<Node>,
    title: String,
}

impl InfoSource {
    /// A file, or a manual by name (`sed`)
    pub fn new(spec: &str) -> anyhow::Result<Self> {
        let p = PathBuf::from(spec);
        let path = if p.is_file() {
            p.canonicalize()?
        } else {
            find(spec).ok_or_else(|| anyhow::anyhow!("no info manual for {spec}"))?
        };
        let nodes = nodes(&path).ok_or_else(|| anyhow::anyhow!("{}: not an info file", path.display()))?;
        let title = title_of(&nodes, &path);
        Ok(InfoSource { path, nodes, title })
    }

    /// The outline: every node but Top and the indexes, nested by `Up:`
    fn outline(&self) -> String {
        let mut nav = String::from("<nav id=\"tomes-files\"><ul>");
        nav.push_str(&format!("<li data-depth=\"0\"><a href=\"{}\">{}</a></li>", page_of("Top"), escape(&self.title)));
        nav.push_str(&outline_items(&self.nodes, "", 0));
        nav.push_str("</ul></nav>");
        nav
    }
}

/// A manual's title: the Top node's first heading
fn title_of(nodes: &[Node], path: &Path) -> String {
    let top = nodes.iter().find(|n| n.name == "Top").unwrap_or(&nodes[0]);
    top.text
        .lines()
        .zip(top.text.lines().skip(1))
        .find(|(l, n)| underline_level(n, l).is_some())
        .map(|(l, _)| l.trim().to_string())
        .unwrap_or_else(|| manual_name(path))
}

/// `bash.info.gz` is `bash`
fn manual_name(path: &Path) -> String {
    let n = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let n = n.strip_suffix(".gz").unwrap_or(&n);
    n.strip_suffix(".info").unwrap_or(n).to_string()
}

/// Every manual in these directories (the first of a name winning), and
/// what their `dir` files say about them
fn manuals(dirs: &[PathBuf]) -> (Vec<PathBuf>, std::collections::HashMap<String, String>) {
    let mut found = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut about = std::collections::HashMap::new();
    let entry = regex::Regex::new(r"^\* [^:]+: \(([^)]+)\)[^.]*\.\s+(.+)$").expect("a regex");
    for d in dirs {
        let Ok(files) = std::fs::read_dir(d) else { continue };
        let mut files: Vec<PathBuf> = files.flatten().map(|f| f.path()).collect();
        files.sort();
        for f in files {
            let n = f.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            if n == "dir" || n == "dir.gz" {
                for l in read_maybe_gz(&f).unwrap_or_default().lines() {
                    if let Some(c) = entry.captures(l) {
                        let manual = c[1].trim_end_matches(".info").to_string();
                        about.entry(manual).or_insert_with(|| c[2].trim().to_string());
                    }
                }
                continue;
            }
            if (n.ends_with(".info") || n.ends_with(".info.gz")) && f.is_file() && seen.insert(manual_name(&f)) {
                found.push(f);
            }
        }
    }
    (found, about)
}

/// Whether there are info manuals here
pub fn available() -> bool {
    !manuals(&info_dirs()).0.is_empty()
}

/// All info manuals, as one book: `bash/Top.html` is the Top node of the
/// Bash manual, and references between manuals are links
pub struct InfoCollection {
    /// (name, title, nodes), by title
    manuals: Vec<(String, String, Vec<Node>)>,
    about: std::collections::HashMap<String, String>,
    wanted: Option<String>,
}

impl InfoCollection {
    /// All manuals, opened at one (`bash`) if asked
    pub fn new(name: &str) -> anyhow::Result<Self> {
        Self::from_dirs(&info_dirs(), name)
    }

    pub fn from_dirs(dirs: &[PathBuf], name: &str) -> anyhow::Result<Self> {
        let (files, about) = manuals(dirs);
        let mut manuals: Vec<(String, String, Vec<Node>)> = files
            .iter()
            .filter_map(|f| {
                let nodes = nodes(f)?;
                Some((manual_name(f), title_of(&nodes, f), nodes))
            })
            .collect();
        if manuals.is_empty() {
            anyhow::bail!("no info manuals found (INFOPATH, /usr/share/info, …)");
        }
        manuals.sort_by_key(|(_, t, _)| t.to_lowercase());
        let name = name.trim().trim_end_matches(".info");
        let wanted = match name {
            "" => None,
            n if manuals.iter().any(|(m, _, _)| m == n) => Some(format!("{n}/{}", page_of("Top"))),
            n => anyhow::bail!("no info manual for {n}"),
        };
        Ok(InfoCollection { manuals, about, wanted })
    }

    fn page(title: &str, nav: &str, body: &str) -> Vec<u8> {
        format!(
            "<html><head><meta name=\"generator\" content=\"tomes info\"><title>{}</title></head><body>{nav}<main>{body}</main></body></html>",
            escape(title)
        )
        .into_bytes()
    }
}

impl Source for InfoCollection {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        // index.html is kept as HTML so book_info can extract the outline from
        // the nav; page() provides its content.  Node pages use page() only.
        if path == "index.html" {
            let mut nav = String::from("<nav id=\"tomes-files\"><ul>");
            nav.push_str("<li data-depth=\"0\"><a href=\"index.html\">Info manuals</a></li>");
            let mut body =
                format!("<h1>Info manuals</h1>\n<p>The {} manuals on this computer.</p>\n<ul>", self.manuals.len());
            for (name, title, nodes) in &self.manuals {
                let top = format!("{name}/{}", page_of("Top"));
                nav.push_str(&format!("<li data-depth=\"0\"><a href=\"{top}\">{}</a></li>", escape(title)));
                nav.push_str(&outline_items(nodes, &format!("{name}/"), 1));
                let about = self.about.get(name).map(|a| format!(": {}", escape(a))).unwrap_or_default();
                body.push_str(&format!("<li><a href=\"{top}\">{}</a>{about}</li>", escape(title)));
            }
            nav.push_str("</ul></nav>");
            body.push_str("</ul>");
            return Some(Self::page("Info manuals", &nav, &body));
        }
        None
    }
    fn key(&self) -> String {
        PREFIX.to_string()
    }
    fn start(&self) -> String {
        "index.html".to_string()
    }
    fn wanted(&self) -> Option<String> {
        self.wanted.clone()
    }

    fn page(&self, path: &str) -> Option<crate::model::Page> {
        if path == "index.html" {
            let mut pb = PageBuilder::new(path);
            pb = pb.h(1, "Info manuals");
            pb = pb.p(format!("The {} manuals on this computer.", self.manuals.len()));
            let mut items = Vec::new();
            for (name, title, _) in &self.manuals {
                let top = format!("{name}/{}", page_of("Top"));
                let idx = pb.internal(top);
                let mut runs = vec![linked(title.clone(), idx)];
                if let Some(about) = self.about.get(name) {
                    runs.push(Run::plain(format!(": {about}")));
                }
                items.push(vec![Block::Para(runs)]);
            }
            pb = pb.list(false, items);
            return Some(pb.build());
        }
        let (manual, pg) = path.split_once('/')?;
        let (_, title, nodes) = self.manuals.iter().find(|(m, _, _)| m == manual)?;
        let node = nodes.iter().find(|n| page_of(&n.name) == pg)?;
        let mut p = node_to_page(node, true, path);
        if node.name == "Top" {
            p.title = title.clone();
        }
        Some(p)
    }
}

/// A manual's nodes for an outline: every one but Top and the indexes,
/// nested by `Up:`, their pages after `prefix`, `depth` deeper
fn outline_items(nodes: &[Node], prefix: &str, depth: u8) -> String {
    let by_name: std::collections::HashMap<&str, &Node> = nodes.iter().map(|n| (n.name.as_str(), n)).collect();
    let level = |n: &Node| {
        let mut d = 0;
        let mut up = n.up.as_deref();
        while let Some(u) = up {
            if u == "Top" || d > 8 {
                break;
            }
            d += 1;
            up = by_name.get(u).and_then(|x| x.up.as_deref());
        }
        d
    };
    let mut out = String::new();
    for n in nodes {
        if n.name == "Top" || n.name.ends_with("Index") {
            continue;
        }
        out.push_str(&format!(
            "<li data-depth=\"{}\"><a href=\"{prefix}{}\">{}</a></li>",
            level(n) + depth,
            page_of(&n.name),
            escape(&heading_of(n))
        ));
    }
    out
}

/// The number and title from a node's heading, if it has one
fn heading_of(n: &Node) -> String {
    n.text
        .lines()
        .zip(n.text.lines().skip(1))
        .find(|(l, nx)| underline_level(nx, l).is_some())
        .map(|(l, _)| l.trim().to_string())
        .unwrap_or_else(|| n.name.clone())
}

impl Source for InfoSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        // The Top node includes the outline nav; page() provides the content.
        // For the Top page we still return HTML so book_info gets the nav.
        // Other nodes are handled entirely by page().
        let node = self.nodes.iter().find(|n| page_of(&n.name) == path)?;
        if node.name != "Top" {
            return None;
        }
        let nav = self.outline();
        let html = format!(
            "<html><head><meta name=\"generator\" content=\"tomes info\"><title>{}</title></head><body>{nav}<main>{}</main></body></html>",
            escape(&self.title),
            node_html(node, false)
        );
        Some(html.into_bytes())
    }
    fn key(&self) -> String {
        format!("{PREFIX}{}", self.path.display())
    }
    fn start(&self) -> String {
        page_of(if self.nodes.iter().any(|n| n.name == "Top") { "Top" } else { &self.nodes[0].name })
    }

    fn page(&self, path: &str) -> Option<crate::model::Page> {
        let node = self.nodes.iter().find(|n| page_of(&n.name) == path)?;
        let mut p = node_to_page(node, false, path);
        if node.name == "Top" {
            p.title = self.title.clone();
        }
        Some(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_and_notes() {
        assert_eq!(page_of("Command-Line Options"), "Command-Line-Options.html");
        assert_eq!(page_of("sed scripts"), "sed-scripts.html");
        let html = link_notes("*Note Details::, or *note the usage: Usage.", false);
        assert!(html.contains("See <a href=\"Details.html\">Details</a>"), "{html}");
        assert!(html.contains("or <a href=\"Usage.html\">the usage</a>."), "{html}");
        assert!(link_notes("a footnote(1).", false).contains("href=\"#fn1\""));
    }

    #[test]
    fn windows_line_ends() {
        let dir = std::env::temp_dir().join(format!("tomes-info-crlf-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("crlf.info");
        let text = "This is crlf.info\n\u{1f}\nFile: crlf.info,  Node: Top,  Next: Usage\n\nCRLF\n****\n\n\u{1f}\nFile: crlf.info,  Node: Usage,  Up: Top\n\n1 Usage\n*******\n";
        std::fs::write(&f, text.replace('\n', "\r\n")).unwrap();
        let names: Vec<String> = nodes(&f).unwrap().into_iter().map(|n| n.name).collect();
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(names, ["Top", "Usage"]);
    }
}
