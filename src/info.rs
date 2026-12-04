//! Info files (`.info`, `.info.gz`, and split ones with `.info-1`, …): the
//! manuals that `info` and Emacs read. A node is a page; the outline is the
//! nodes, nested by their `Up:` lines. Each node's text becomes HTML here:
//! headings from their underlines (`***`, `===`, `---`), menus and `*Note`
//! cross-references as links between nodes, indented blocks as examples.

use std::io::Read;
use std::path::{Path, PathBuf};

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

/// `*Note Overview::` and `*note Invoking: Invoking sed.` as links, and
/// footnote marks (`word(1)`) as links to the footnotes
fn link_notes(text: &str) -> String {
    let marks = regex::Regex::new(r"(\w|[.,;:!?)])\((\d+)\)").expect("a regex");
    let html = link_notes_only(text);
    marks
        .replace_all(&html, r##"$1<a href="#fn$2" class="footnote-ref" role="doc-noteref"><sup>$2</sup></a>"##)
        .to_string()
}

fn link_notes_only(text: &str) -> String {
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
        if node.starts_with('(') {
            // Another manual: as text
            out.push_str(&escape(&format!("{see}{label}")));
        } else {
            out.push_str(&format!("{see}<a href=\"{}\">{}</a>", page_of(&node), escape(&label)));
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
pub fn node_html(node: &Node) -> String {
    let lines: Vec<&str> = node.text.lines().collect();
    let mut body = String::new();
    let mut i = 0;
    let mut para: Vec<String> = Vec::new();
    let flush = |body: &mut String, para: &mut Vec<String>| {
        if !para.is_empty() {
            body.push_str(&format!("<p>{}</p>\n", link_notes(&para.join("\n"))));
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
                body.push_str(&format!("<li id=\"fn{n}\"><p>{}</p></li>\n", link_notes(&text)));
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
                    body.push_str(&format!(
                        "<li><a href=\"{}\">{}</a>{}</li>\n",
                        page_of(node.trim()),
                        escape(label.trim()),
                        if what.trim().is_empty() { String::new() } else { format!(": {}", escape(what.trim())) }
                    ));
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
                let terms: Vec<String> = lines[i..j].iter().map(|t| link_notes(t.trim())).collect();
                let mut dd = Vec::new();
                let mut k = j;
                while k < lines.len() && lines[k].starts_with("     ") && !lines[k].trim().is_empty() {
                    dd.push(lines[k].trim().to_string());
                    k += 1;
                }
                body.push_str(&format!(
                    "<dl><dt>{}</dt><dd><p>{}</p></dd></dl>\n",
                    terms.join(", "),
                    link_notes(&dd.join("\n"))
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
        // The title: the Top node's first heading
        let top = nodes.iter().find(|n| n.name == "Top").unwrap_or(&nodes[0]);
        let title = top
            .text
            .lines()
            .zip(top.text.lines().skip(1))
            .find(|(l, n)| underline_level(n, l).is_some())
            .map(|(l, _)| l.trim().to_string())
            .unwrap_or_else(|| path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
        Ok(InfoSource { path, nodes, title })
    }

    /// The outline: every node but Top and the indexes, nested by `Up:`
    fn outline(&self) -> String {
        let depth = |n: &Node| {
            let mut d = 0;
            let mut up = n.up.clone();
            while let Some(u) = up {
                if u == "Top" || d > 8 {
                    break;
                }
                d += 1;
                up = self.nodes.iter().find(|x| x.name == u).and_then(|x| x.up.clone());
            }
            d
        };
        let mut nav = String::from("<nav id=\"tomes-files\"><ul>");
        nav.push_str(&format!("<li data-depth=\"0\"><a href=\"{}\">{}</a></li>", page_of("Top"), escape(&self.title)));
        for n in &self.nodes {
            if n.name == "Top" || n.name.ends_with("Index") {
                continue;
            }
            // The number and title from the node's heading, if it has one
            let heading = n
                .text
                .lines()
                .zip(n.text.lines().skip(1))
                .find(|(l, nx)| underline_level(nx, l).is_some())
                .map(|(l, _)| l.trim().to_string())
                .unwrap_or_else(|| n.name.clone());
            nav.push_str(&format!(
                "<li data-depth=\"{}\"><a href=\"{}\">{}</a></li>",
                depth(n),
                page_of(&n.name),
                escape(&heading)
            ));
        }
        nav.push_str("</ul></nav>");
        nav
    }
}

impl Source for InfoSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        let node = self.nodes.iter().find(|n| page_of(&n.name) == path)?;
        let nav = if node.name == "Top" { self.outline() } else { String::new() };
        let html = format!(
            "<html><head><meta name=\"generator\" content=\"tomes info\"><title>{}</title></head><body>{nav}<main>{}</main></body></html>",
            escape(if node.name == "Top" { &self.title } else { &node.name }),
            node_html(node)
        );
        Some(html.into_bytes())
    }
    fn key(&self) -> String {
        format!("{PREFIX}{}", self.path.display())
    }
    fn start(&self) -> String {
        page_of(if self.nodes.iter().any(|n| n.name == "Top") { "Top" } else { &self.nodes[0].name })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_and_notes() {
        assert_eq!(page_of("Command-Line Options"), "Command-Line-Options.html");
        assert_eq!(page_of("sed scripts"), "sed-scripts.html");
        let html = link_notes("*Note Details::, or *note the usage: Usage.");
        assert!(html.contains("See <a href=\"Details.html\">Details</a>"), "{html}");
        assert!(html.contains("or <a href=\"Usage.html\">the usage</a>."), "{html}");
        assert!(link_notes("a footnote(1).").contains("href=\"#fn1\""));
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
