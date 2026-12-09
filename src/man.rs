//! Man pages, as one book: `grep.1.html` is the man page grep(1), rendered
//! when it's read with mandoc (`-O man=%N.%S.html`, so SEE ALSO links are
//! links within the book), or groff, or, without either, from what `man`
//! prints. `man -w` finds the files; `.gz` files are unpacked here.

use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::model::build::{linked, PageBuilder};
use crate::model::{Block, Run, Style};
use crate::source::Source;

/// Locations like `man:jq` and `man:printf.1`
pub const PREFIX: &str = "man:";

/// `jq` or `printf.1` (or `printf(1)`): the name and the section
pub fn parse_spec(spec: &str) -> (String, Option<String>) {
    let spec = spec.trim().trim_end_matches(".html");
    if let Some((name, rest)) = spec.split_once('(') {
        return (name.to_string(), Some(rest.trim_end_matches(')').to_string()).filter(|s| !s.is_empty()));
    }
    match spec.rsplit_once('.') {
        Some((name, sec)) if sec.chars().next().is_some_and(|c| c.is_ascii_digit()) || sec == "n" => {
            (name.to_string(), Some(sec.to_string()))
        }
        _ => (spec.to_string(), None),
    }
}

/// The file of a man page (`man -w [section] name`)
pub fn find(name: &str, section: Option<&str>) -> Option<PathBuf> {
    if name.is_empty() || name.starts_with('-') {
        return None;
    }
    let mut cmd = Command::new("man");
    cmd.arg("-w");
    if let Some(s) = section {
        cmd.arg(s);
    }
    let out = cmd.arg(name).stderr(Stdio::null()).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let path = String::from_utf8_lossy(&out.stdout).lines().next()?.trim().to_string();
    (!path.is_empty()).then(|| PathBuf::from(path))
}

/// The section of a man page's file: `…/man1/grep.1.gz` is 1
fn section_of(path: &Path) -> String {
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let name = name.trim_end_matches(".gz");
    name.rsplit_once('.').map(|(_, s)| s.to_string()).unwrap_or_else(|| "1".into())
}

/// Whether a tool is installed (asked once: rendering every man page asks)
fn has(tool: &str) -> bool {
    static KNOWN: std::sync::Mutex<Option<HashMap<String, bool>>> = std::sync::Mutex::new(None);
    let known = KNOWN.lock().ok().and_then(|k| k.as_ref().and_then(|m| m.get(tool).copied()));
    if let Some(known) = known {
        return known;
    }
    let found = installed(tool);
    if let Ok(mut k) = KNOWN.lock() {
        k.get_or_insert_with(HashMap::new).insert(tool.to_string(), found);
    }
    found
}

fn installed(tool: &str) -> bool {
    Command::new(tool).arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok()
        || Command::new("which").arg(tool).stdout(Stdio::null()).status().is_ok_and(|s| s.success())
}

/// The roff source of a man page (unpacked if it's `.gz`)
fn roff(path: &Path) -> Option<Vec<u8>> {
    let data = std::fs::read(path).ok()?;
    if data.starts_with(&[0x1f, 0x8b]) {
        let mut out = Vec::new();
        flate2::read::GzDecoder::new(&data[..]).read_to_end(&mut out).ok()?;
        return Some(out);
    }
    Some(data)
}

fn run(cmd: &mut Command, input: &[u8]) -> Option<Vec<u8>> {
    let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut stdin = child.stdin.take()?;
    let input = input.to_vec();
    let writer = std::thread::spawn(move || {
        let _ = std::io::Write::write_all(&mut stdin, &input);
    });
    let out = child.wait_with_output().ok()?;
    let _ = writer.join();
    (out.status.success() && !out.stdout.is_empty()).then_some(out.stdout)
}

/// `<b>sed</b>(1)` → a link to `sed.1.html` (groff and `man`'s text don't
/// make links), and groff's `man:re_format(7)` links → `re_format.7.html`
pub fn link_refs(html: &str) -> String {
    let re = regex::Regex::new(r"<b>([A-Za-z0-9_.+\-]+)</b>\(([0-9][a-z]*|n)\)").expect("a regex");
    let html = re.replace_all(html, r#"<a class="Xr" href="$1.$2.html">$1($2)</a>"#);
    let man = regex::Regex::new(r#"href="man:([A-Za-z0-9_.+\-]+)\(([0-9][a-z]*|n)\)""#).expect("a regex");
    man.replace_all(&html, r#"href="$1.$2.html""#).to_string()
}

/// groff's HTML of an mdoc page (BSD's, like macOS's) has no headings or
/// lists: a heading is a paragraph of bold capitals, an option a bold
/// paragraph followed by indented ones. Make those headings and definition
/// lists, and leave out the page's header and footer.
pub fn tidy_groff(html: &str, name: &str) -> String {
    use scraper::{Html, Node, Selector};
    let doc = Html::parse_document(html);
    let Some(body) = doc.select(&Selector::parse("body").expect("a selector")).next() else { return html.to_string() };
    let margin = |e: &scraper::node::Element| -> u32 {
        e.attr("style")
            .and_then(|s| s.split("margin-left:").nth(1))
            .and_then(|s| s.split('%').next())
            .and_then(|n| n.trim().parse().ok())
            .unwrap_or(0)
    };
    let kids: Vec<scraper::ElementRef> = body.children().filter_map(scraper::ElementRef::wrap).collect();
    let mut out = String::new();
    let mut title = String::new();
    let mut seen_heading = false;
    let mut i = 0;
    let bold_only = |e: &scraper::ElementRef| {
        e.children().all(|c| match c.value() {
            Node::Text(t) => t.trim().is_empty(),
            Node::Element(x) => x.name() == "b",
            _ => true,
        }) && e.children().any(|c| c.value().as_element().is_some())
    };
    while i < kids.len() {
        let k = kids[i];
        let el = k.value();
        let text = k.text().collect::<String>().trim().to_string();
        // Rules, and groff's links to the sections at the top of man(7) pages
        let toc_link = el.name() == "a" && el.attr("href").is_some_and(|h| h.starts_with('#'));
        if el.name() == "hr" || el.name() == "br" || (!seen_heading && toc_link) || el.name() == "h1" {
            i += 1;
            continue;
        }
        if el.name() != "p" {
            if matches!(el.name(), "h1" | "h2" | "h3") {
                seen_heading = true;
            }
            out.push_str(&k.html());
            i += 1;
            continue;
        }
        // The header: `SED(1) General Commands Manual SED(1)`
        if !seen_heading && margin(el) == 0 && !bold_only(&k) {
            if title.is_empty() {
                title = text.split_whitespace().next().unwrap_or("").to_string();
            }
            i += 1;
            continue;
        }
        // `NAME`, `SEE ALSO` (not an option like `-E`)
        let heading = text.chars().next().is_some_and(|c| c.is_alphabetic())
            && text.chars().filter(|c| c.is_alphabetic()).count() >= 2
            && text == text.to_uppercase();
        if margin(el) == 0 && bold_only(&k) && heading {
            seen_heading = true;
            out.push_str(&format!("<h2>{}</h2>\n", k.inner_html()));
            i += 1;
            continue;
        }
        // A term (no indent) and the indented paragraphs after it
        let next_indented = kids.get(i + 1).is_some_and(|n| n.value().name() == "p" && margin(n.value()) > 6);
        if margin(el) == 0 && next_indented {
            out.push_str(&format!("<dl><dt>{}</dt><dd>", k.inner_html()));
            let indent = margin(kids[i + 1].value());
            i += 1;
            while i < kids.len() && kids[i].value().name() == "p" && margin(kids[i].value()) >= indent {
                out.push_str(&format!("<p>{}</p>", kids[i].inner_html()));
                i += 1;
            }
            out.push_str("</dd></dl>\n");
            continue;
        }
        out.push_str(&k.html());
        i += 1;
    }
    // The footer ends the last paragraph: `GNU December 17, 2024 <i>SED</i>(1)`
    let footer = regex::Regex::new(r"\s+\S+ [A-Z][a-z]+ \d{1,2}, \d{4}\s*<i>[A-Z0-9_.+\-]+</i>\(\d[a-z]*\)(</p>)?\s*$")
        .expect("a regex");
    let out = footer.replace(out.trim_end(), "$1").to_string();
    if !name.is_empty() {
        title = name.to_string();
    }
    format!(
        "<html><head><meta name=\"generator\" content=\"groff -Thtml\"><title>{}</title></head><body>\n{}</body></html>",
        escape(&title),
        link_refs(&out)
    )
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// `man`'s formatted text (with overstrike for bold and underline) as
/// HTML: section headings are unindented lines, options are terms with an
/// indented body, and `name(N)` becomes a link
pub fn text_to_html(text: &str, title: &str) -> String {
    // Overstrike: `c\bc` is bold, `_\bc` underlined; also SGR, which some
    // `man`s write instead
    let sgr = regex::Regex::new(r"\x1b\[[0-9;]*m").expect("a regex");
    let lines: Vec<String> = text.lines().map(|l| sgr.replace_all(l, "").to_string()).collect();
    let render = |line: &str| -> (String, bool) {
        let chars: Vec<char> = line.chars().collect();
        let mut out = String::new();
        let mut all_bold = true;
        let mut any = false;
        let mut cur: Option<&str> = None;
        let mut i = 0;
        let close = |out: &mut String, cur: &mut Option<&str>| {
            if let Some(t) = cur.take() {
                out.push_str(&format!("</{t}>"));
            }
        };
        while i < chars.len() {
            let (ch, kind) = if i + 2 < chars.len() && chars[i + 1] == '\u{8}' {
                let k = if chars[i] == '_' && chars[i + 2] != '_' { "i" } else { "b" };
                let mut j = i + 2;
                // `c\bc\bc` (bold, written twice)
                while j + 2 < chars.len() && chars[j + 1] == '\u{8}' {
                    j += 2;
                }
                i = j + 1;
                (chars[j], Some(k))
            } else {
                i += 1;
                (chars[i - 1], None)
            };
            if !ch.is_whitespace() {
                any = true;
                if kind != Some("b") {
                    all_bold = false;
                }
            }
            if kind != cur {
                close(&mut out, &mut cur);
                if let Some(k) = kind {
                    out.push_str(&format!("<{k}>"));
                    cur = Some(k);
                }
            }
            out.push_str(&escape(&ch.to_string()));
        }
        close(&mut out, &mut cur);
        (out, any && all_bold)
    };
    let indent = |l: &str| l.chars().take_while(|c| *c == ' ').count();
    let plain = |l: &str| {
        let mut s = String::new();
        let mut it = l.chars().peekable();
        while let Some(c) = it.next() {
            if it.peek() == Some(&'\u{8}') {
                it.next();
                continue;
            }
            s.push(c);
        }
        s
    };
    let mut body = String::new();
    // The first and last lines are the header and footer: `SED(1) … SED(1)`
    let (first, last) = (1, lines.len().saturating_sub(1));
    let mut para: Vec<String> = Vec::new();
    let flush = |body: &mut String, para: &mut Vec<String>| {
        if !para.is_empty() {
            body.push_str(&format!("<p>{}</p>\n", para.join(" ")));
            para.clear();
        }
    };
    let mut i_line = first;
    let mut see_also = false;
    let plain_refs = regex::Regex::new(r"\b([A-Za-z][A-Za-z0-9_.+\-]*)\(([0-9][a-z]*|n)\)").expect("a regex");
    while i_line < last {
        let raw = &lines[i_line];
        let text = plain(raw);
        if text.trim().is_empty() {
            flush(&mut body, &mut para);
            i_line += 1;
            continue;
        }
        let ind = indent(&text);
        let (html, bold) = render(raw.trim_start_matches(' '));
        if ind == 0 {
            flush(&mut body, &mut para);
            see_also = text.trim() == "SEE ALSO";
            let id = text.trim().replace(' ', "_");
            body.push_str(&format!("<h2 id=\"{id}\">{}</h2>\n", escape(text.trim())));
            i_line += 1;
            continue;
        }
        // A term: a short bold line followed by a more indented body, or a
        // term and its text on one line, apart by 2 or more spaces
        let next_ind = lines.get(i_line + 1).map(|l| plain(l)).filter(|l| !l.trim().is_empty()).map(|l| indent(&l));
        let starts_bold = raw.trim_start().chars().nth(1) == Some('\u{8}');
        // `-E      Interpret …`: the term, 2 or more spaces, and its text
        let trimmed = text.trim_start();
        let split = trimmed.find("  ").filter(|p| *p > 0 && *p < 30);
        let one_line = starts_bold && split.is_some() && next_ind.is_some_and(|n| n > ind);
        if starts_bold && (bold || one_line || text.trim().len() < 30) && next_ind.is_some_and(|n| n > ind) {
            flush(&mut body, &mut para);
            let mut dd = Vec::new();
            if let (true, Some(p)) = (one_line && !bold, split) {
                // Split the raw line where the plain text splits
                let raw = lines[i_line].trim_start_matches(' ');
                let mut seen = 0;
                let mut cut = raw.len();
                let mut it = raw.char_indices().peekable();
                while let Some((bi, c)) = it.next() {
                    if it.peek().map(|x| x.1) == Some('\u{8}') {
                        it.next();
                        continue;
                    }
                    if seen == p {
                        cut = bi;
                        break;
                    }
                    let _ = c;
                    seen += 1;
                }
                body.push_str(&format!("<dl><dt>{}</dt><dd>", render(&raw[..cut]).0));
                dd.push(render(raw[cut..].trim_start()).0);
            } else {
                body.push_str(&format!("<dl><dt>{html}</dt><dd>"));
            }
            i_line += 1;
            while i_line < last {
                let t = plain(&lines[i_line]);
                if !t.trim().is_empty() && indent(&t) <= ind {
                    break;
                }
                if t.trim().is_empty() {
                    if !dd.is_empty() {
                        body.push_str(&format!("<p>{}</p>", dd.join(" ")));
                        dd.clear();
                    }
                } else {
                    dd.push(render(lines[i_line].trim_start_matches(' ')).0);
                }
                i_line += 1;
            }
            if !dd.is_empty() {
                body.push_str(&format!("<p>{}</p>", dd.join(" ")));
            }
            body.push_str("</dd></dl>\n");
            continue;
        }
        // In SEE ALSO, `name(N)` is a link even when it isn't bold
        para.push(if see_also {
            plain_refs.replace_all(&html, r#"<a class="Xr" href="$1.$2.html">$1($2)</a>"#).to_string()
        } else {
            html
        });
        i_line += 1;
    }
    flush(&mut body, &mut para);
    format!(
        "<html><head><meta name=\"generator\" content=\"tomes man\"><title>{}</title></head><body>\n{}</body></html>",
        escape(title),
        link_refs(&body)
    )
}

/// A man page as HTML, with whatever there is to render it
pub fn render(path: &Path, name: &str, section: &str) -> Option<String> {
    let src = roff(path)?;
    if has("mandoc") {
        if let Some(out) = run(Command::new("mandoc").args(["-T", "html", "-O", "man=%N.%S.html"]), &src) {
            return Some(String::from_utf8_lossy(&out).to_string());
        }
    }
    if has("groff") {
        // `-mandoc` reads both man(7) and mdoc(7) pages (BSD's are mdoc)
        if let Some(out) = run(Command::new("groff").args(["-mandoc", "-Thtml"]), &src) {
            return Some(tidy_groff(&String::from_utf8_lossy(&out), &format!("{}({section})", name.to_uppercase())));
        }
    }
    // What `man` prints, at a fixed width
    let out = Command::new("man")
        .arg(path)
        .env("MANWIDTH", "80")
        .env("MANPAGER", "cat")
        .env("PAGER", "cat")
        .env("MAN_KEEP_FORMATTING", "1")
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    (!text.trim().is_empty()).then(|| text_to_html(&text, &format!("{}({section})", name.to_uppercase())))
}

/// Where man pages are: `manpath` (or `man -w`), else the usual places
fn manpath() -> Vec<PathBuf> {
    let from = |out: Option<std::process::Output>| {
        out.filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .filter(|s| !s.is_empty())
    };
    let path = std::env::var("MANPATH")
        .ok()
        .filter(|p| !p.is_empty() && !p.starts_with(':') && !p.ends_with(':'))
        .or_else(|| from(Command::new("manpath").stderr(Stdio::null()).output().ok()))
        .or_else(|| from(Command::new("man").arg("-w").stderr(Stdio::null()).output().ok()))
        .unwrap_or_else(|| "/usr/local/share/man:/usr/share/man".into());
    path.split(':').filter(|d| !d.is_empty()).map(PathBuf::from).collect()
}

/// Whether there are man pages here (a directory in the man path exists).
/// Quick: the usual directories first (asking `manpath` takes a while, and
/// the library page asks this when it opens).
pub fn available() -> bool {
    let set = std::env::var("MANPATH").unwrap_or_default();
    if set.split(':').any(|d| !d.is_empty() && Path::new(d).is_dir()) {
        return true;
    }
    // Empty, or with an empty part: the usual places too
    let usual = ["/usr/share/man", "/usr/local/share/man", "/opt/homebrew/share/man"];
    if (set.is_empty() || set.split(':').any(str::is_empty)) && usual.iter().any(|d| Path::new(d).is_dir()) {
        return true;
    }
    manpath().iter().any(|d| d.is_dir())
}

/// Every man page file: `name.section` → path, the first in the man path
/// winning (as `man` does)
fn index(dirs: &[PathBuf]) -> BTreeMap<(String, String), PathBuf> {
    let mut pages = BTreeMap::new();
    let mut seen = std::collections::HashSet::new();
    for dir in dirs {
        let Ok(subs) = std::fs::read_dir(dir) else { continue };
        for sub in subs.flatten() {
            let s = sub.file_name().to_string_lossy().to_string();
            if !s.starts_with("man") || !sub.path().is_dir() {
                continue;
            }
            let Ok(files) = std::fs::read_dir(sub.path()) else { continue };
            for f in files.flatten() {
                let n = f.file_name().to_string_lossy().to_string();
                let n = n.strip_suffix(".gz").unwrap_or(&n);
                let Some((name, section)) = n.rsplit_once('.') else { continue };
                if name.is_empty() || !section.starts_with(|c: char| c.is_ascii_digit() || c == 'n') {
                    continue;
                }
                if seen.insert((name.to_string(), section.to_string())) {
                    pages.insert((section_key(section), name.to_string()), f.path());
                }
            }
        }
    }
    pages
}

/// Sections in order: 1, 1ssl, 2, 3, 3pm, …, n
fn section_key(section: &str) -> String {
    let main = section.chars().next().unwrap_or('9');
    let main = if main == 'n' { 'z' } else { main };
    format!("{main}{section}")
}

fn section_name(section: &str) -> String {
    let (main, rest) = section.split_at(1);
    let name = match main {
        "1" => "Commands",
        "2" => "System calls",
        "3" => "Library functions",
        "4" => "Devices",
        "5" => "File formats",
        "6" => "Games",
        "7" => "Overviews and conventions",
        "8" => "System administration",
        "9" => "Kernel",
        "n" => "Tcl and Tk",
        _ => "Other",
    };
    if rest.is_empty() {
        name.to_string()
    } else {
        format!("{name} ({rest})")
    }
}

/// The descriptions of man pages (`man -k`, 3 seconds), cached for a week
fn descriptions() -> &'static HashMap<String, String> {
    static D: std::sync::OnceLock<HashMap<String, String>> = std::sync::OnceLock::new();
    D.get_or_init(|| {
        let file = crate::config::cache_dir().map(|d| d.join("man/whatis.tsv"));
        let fresh = file
            .as_ref()
            .and_then(|f| f.metadata().ok()?.modified().ok()?.elapsed().ok())
            .is_some_and(|age| age.as_secs() < 7 * 24 * 3600);
        let text = match file.as_ref().filter(|_| fresh).and_then(|f| std::fs::read_to_string(f).ok()) {
            Some(t) => t,
            None => {
                let t: String = list().into_iter().map(|(n, d)| format!("{n}\t{d}\n")).collect();
                if let Some(f) = &file {
                    let _ = std::fs::create_dir_all(f.parent().unwrap_or(Path::new(".")));
                    let _ = std::fs::write(f, &t);
                }
                t
            }
        };
        text.lines().filter_map(|l| l.split_once('\t')).map(|(n, d)| (n.to_string(), d.to_string())).collect()
    })
}

/// A rendered page from the cache (by the file's path, size, and time)
fn cached_render(path: &Path, name: &str, section: &str) -> Option<String> {
    let meta = path.metadata().ok()?;
    let stamp = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs());
    // FNV-1a: the same name on every run
    let mut h: u64 = 0xcbf29ce484222325;
    for b in format!("{}|{}|{stamp:?}", path.display(), meta.len()).bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    // Compressed: a page is 26 KB of HTML, 5 KB packed
    let file = crate::config::cache_dir().map(|d| d.join(format!("man/pages/{h:016x}.html.gz")));
    if let Some(data) = file.as_ref().and_then(|f| std::fs::read(f).ok()) {
        let mut html = String::new();
        if flate2::read::GzDecoder::new(&data[..]).read_to_string(&mut html).is_ok() {
            return Some(html);
        }
    }
    let html = render(path, name, section)?;
    if let Some(f) = &file {
        let _ = std::fs::create_dir_all(f.parent().unwrap_or(Path::new(".")));
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        if std::io::Write::write_all(&mut gz, html.as_bytes()).is_ok() {
            if let Ok(data) = gz.finish() {
                let _ = std::fs::write(f, data);
            }
        }
    }
    Some(html)
}

/// All man pages, as one book: a page per man page (`grep.1.html`), and one
/// per section listing its pages
pub struct ManSource {
    /// (section, name, file), in the outline's order
    pages: Vec<(String, String, PathBuf)>,
    by_page: HashMap<String, PathBuf>,
    wanted: Option<String>,
}

impl ManSource {
    /// All pages, opened at `jq`, `printf.1`, or `printf(1)` if asked
    pub fn new(spec: &str) -> anyhow::Result<Self> {
        Self::from_dirs(&manpath(), spec)
    }

    /// The pages in these directories (each with `man1/`, `man5/`, …)
    pub fn from_dirs(dirs: &[PathBuf], spec: &str) -> anyhow::Result<Self> {
        let index = index(dirs);
        let mut pages: Vec<(String, String, PathBuf)> =
            index.into_iter().map(|((key, name), path)| (key[1..].to_string(), name, path)).collect();
        let mut wanted = None;
        if !spec.trim().is_empty() {
            let (name, section) = parse_spec(spec);
            // In the index (the first section that has it, as `man` does), or
            // wherever `man` finds it
            let known = pages
                .iter()
                .filter(|(s, n, _)| *n == name && section.as_ref().is_none_or(|want| want == s))
                .min_by_key(|(s, _, _)| section_key(s))
                .map(|(s, _, _)| s.clone());
            let section = match known {
                Some(s) => s,
                None => {
                    let Some(path) = find(&name, section.as_deref()) else {
                        anyhow::bail!("no man page for {spec}");
                    };
                    let section = section_of(&path);
                    pages.push((section.clone(), name.clone(), path));
                    section
                }
            };
            wanted = Some(format!("{name}.{section}.html"));
        }
        if pages.is_empty() {
            anyhow::bail!("no man pages found (is man installed?)");
        }
        let by_page = pages.iter().map(|(s, n, p)| (format!("{n}.{s}.html"), p.clone())).collect();
        Ok(ManSource { pages, by_page, wanted })
    }

    fn sections(&self) -> Vec<&str> {
        let mut v: Vec<&str> = Vec::new();
        for (s, _, _) in &self.pages {
            if !v.contains(&s.as_str()) {
                v.push(s);
            }
        }
        v
    }

    fn page(title: &str, body: &str, nav: &str) -> Vec<u8> {
        format!(
            "<html><head><meta name=\"generator\" content=\"tomes man\"><title>{}</title></head><body>{nav}<main class=\"manual-text\">{body}</main></body></html>",
            escape(title)
        )
        .into_bytes()
    }
}

/// A page's address: `man:ls.1`, which opens that page again
pub(crate) fn address_of(path: &str) -> String {
    match path.trim_end_matches(".html") {
        "index" => PREFIX.to_string(),
        page => format!("{PREFIX}{page}"),
    }
}

impl Source for ManSource {
    fn address(&self, path: &str) -> String {
        address_of(path)
    }
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        if path == "index.html" {
            let mut nav = String::from("<nav id=\"tomes-files\"><ul>");
            nav.push_str("<li data-depth=\"0\"><a href=\"index.html\">Man pages</a></li>");
            let mut body = format!(
                "<h2>Man pages</h2><p>The {} man pages on this computer, by section.</p><ul>",
                self.pages.len()
            );
            for s in self.sections() {
                let n = self.pages.iter().filter(|(x, _, _)| x == s).count();
                nav.push_str(&format!(
                    "<li data-depth=\"0\"><a href=\"section-{s}.html\">{s} {}</a></li>",
                    escape(&section_name(s))
                ));
                body.push_str(&format!(
                    "<li><a href=\"section-{s}.html\">{s} {}</a>: {n} pages</li>",
                    escape(&section_name(s))
                ));
                for (_, name, _) in self.pages.iter().filter(|(x, _, _)| x == s) {
                    nav.push_str(&format!(
                        "<li data-depth=\"1\"><a href=\"{}.{s}.html\">{}</a></li>",
                        escape(name),
                        escape(name)
                    ));
                }
            }
            nav.push_str("</ul></nav>");
            body.push_str("</ul>");
            return Some(Self::page("Man pages", &body, &nav));
        }
        if let Some(s) = path.strip_prefix("section-").and_then(|p| p.strip_suffix(".html")) {
            let desc = descriptions();
            let mut body = format!("<h2>{s} {}</h2><ul>", escape(&section_name(s)));
            for (_, name, _) in self.pages.iter().filter(|(x, _, _)| x == s) {
                let d = desc.get(&format!("{name}({s})")).map(|d| format!(": {}", escape(d))).unwrap_or_default();
                body.push_str(&format!(
                    "<li><a href=\"{}.{s}.html\"><b>{}</b></a>{d}</li>",
                    escape(name),
                    escape(name)
                ));
            }
            body.push_str("</ul>");
            return Some(Self::page(&format!("{s} {}", section_name(s)), &body, ""));
        }
        let (name, section) = parse_spec(path);
        let file = match self.by_page.get(path) {
            Some(f) => f.clone(),
            None => find(&name, section.as_deref())?,
        };
        let section = section.unwrap_or_else(|| section_of(&file));
        cached_render(&file, &name, &section).map(String::into_bytes)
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
    fn preload(&self, path: &str) -> bool {
        // Commands, file formats, overviews, and administration: what you
        // read (and search); not the library functions
        let (_, section) = parse_spec(path);
        section.is_some_and(|s| s.starts_with(['1', '5', '7', '8']))
    }

    fn page(&self, path: &str) -> Option<crate::model::Page> {
        if path == "index.html" {
            let mut pb = PageBuilder::new(path);
            pb = pb.h(2, "Man pages");
            pb = pb.p(format!("The {} man pages on this computer, by section.", self.pages.len()));
            let mut items = Vec::new();
            for s in self.sections() {
                let n = self.pages.iter().filter(|(x, _, _)| x == s).count();
                let idx = pb.internal(format!("section-{s}.html"));
                let runs = vec![linked(format!("{s} {}", section_name(s)), idx), Run::plain(format!(": {n} pages"))];
                items.push(vec![Block::Para(runs)]);
            }
            pb = pb.list(false, items);
            return Some(pb.build());
        }
        if let Some(s) = path.strip_prefix("section-").and_then(|p| p.strip_suffix(".html")) {
            let desc = descriptions();
            let mut pb = PageBuilder::new(path);
            pb = pb.h(2, format!("{s} {}", section_name(s)));
            let mut items = Vec::new();
            for (_, name, _) in self.pages.iter().filter(|(x, _, _)| x == s) {
                let idx = pb.internal(format!("{name}.{s}.html"));
                let name_run =
                    Run { text: name.clone(), style: Style { bold: true, ..Default::default() }, link: Some(idx) };
                let d = desc.get(&format!("{name}({s})")).map(|d| format!(": {d}")).unwrap_or_default();
                let mut runs = vec![name_run];
                if !d.is_empty() {
                    runs.push(Run::plain(d));
                }
                items.push(vec![Block::Para(runs)]);
            }
            pb = pb.list(false, items);
            return Some(pb.build());
        }
        None
    }
}

/// Man pages for a picker: (name(section), description), from `apropos`
pub fn list() -> Vec<(String, String)> {
    let Ok(out) = Command::new("man").args(["-k", "."]).stderr(Stdio::null()).output() else { return Vec::new() };
    let mut v: Vec<(String, String)> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| {
            let (names, desc) = l.split_once(" - ")?;
            let first = names.split(',').next()?.trim();
            // `grep(1)` or `grep (1)`
            let name = first.replace(" (", "(");
            name.contains('(').then(|| (name, desc.trim().to_string()))
        })
        .collect();
    v.sort();
    v.dedup_by(|a, b| a.0 == b.0);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specs() {
        assert_eq!(parse_spec("jq"), ("jq".into(), None));
        assert_eq!(parse_spec("printf.1"), ("printf".into(), Some("1".into())));
        assert_eq!(parse_spec("printf(3)"), ("printf".into(), Some("3".into())));
        assert_eq!(parse_spec("grep.1.html"), ("grep".into(), Some("1".into())));
    }

    #[test]
    fn links_in_groff_and_text() {
        assert_eq!(link_refs("<b>sed</b>(1), x"), r#"<a class="Xr" href="sed.1.html">sed(1)</a>, x"#);
    }
}
