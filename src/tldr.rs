//! tldr pages: short Markdown pages with a command's common uses
//! (<https://tldr.sh>). They come from tealdeer's cache (and its custom
//! pages), the other clients' caches, or else from tldr-pages on GitHub,
//! which tomes then keeps in its own cache. Each example's command becomes a
//! code block, so `yc` and `s` work on it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::model::build::{linked, PageBuilder};
use crate::model::{Block, Run, Style};
use crate::source::Source;

/// Locations like `tldr:tar`
pub const PREFIX: &str = "tldr:";

/// The platforms to look in, this computer's first after `common`
fn platforms() -> Vec<&'static str> {
    let own = if cfg!(target_os = "macos") {
        "osx"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    };
    let mut p = vec!["common", own];
    for o in ["linux", "osx", "windows", "freebsd", "openbsd", "netbsd", "sunos", "android"] {
        if !p.contains(&o) {
            p.push(o);
        }
    }
    p
}

/// `git commit` and `Git Commit` are `git-commit`
pub fn normalize(name: &str) -> String {
    name.trim().to_lowercase().split_whitespace().collect::<Vec<_>>().join("-")
}

fn expand_home(p: &str) -> PathBuf {
    match p.strip_prefix("~/") {
        Some(rest) => dirs::home_dir().map(|h| h.join(rest)).unwrap_or_else(|| PathBuf::from(p)),
        None => PathBuf::from(p),
    }
}

/// tealdeer's configuration: its cache and its custom pages, if set
fn tealdeer_dirs() -> (Option<PathBuf>, Option<PathBuf>) {
    let mut configs = Vec::new();
    if let Ok(d) = std::env::var("TEALDEER_CONFIG_DIR") {
        configs.push(PathBuf::from(d).join("config.toml"));
    }
    if let Some(h) = dirs::home_dir() {
        configs.push(h.join(".config/tealdeer/config.toml"));
    }
    if let Some(d) = dirs::config_dir() {
        configs.push(d.join("tealdeer/config.toml"));
    }
    let Some(text) = configs.iter().find_map(|c| std::fs::read_to_string(c).ok()) else { return (None, None) };
    let Ok(v) = text.parse::<toml::Table>() else { return (None, None) };
    let dir = |key: &str| v.get("directories").and_then(|d| d.get(key)).and_then(|p| p.as_str()).map(expand_home);
    (dir("cache_dir"), dir("custom_pages_dir"))
}

/// The directories with `common/`, `linux/`, … in them
fn page_dirs() -> Vec<PathBuf> {
    let (cache, _) = tealdeer_dirs();
    let mut caches: Vec<PathBuf> = Vec::new();
    if let Ok(d) = std::env::var("TEALDEER_CACHE_DIR") {
        caches.push(PathBuf::from(d));
    }
    caches.extend(cache);
    if let Some(h) = dirs::home_dir() {
        caches.push(h.join(".cache/tealdeer"));
    }
    if let Some(d) = dirs::cache_dir() {
        caches.push(d.join("tealdeer"));
    }
    let mut out = Vec::new();
    for c in caches {
        out.push(c.join("tldr-pages/pages.en"));
        out.push(c.join("tldr-pages/pages"));
        out.push(c.join("tldr-master/pages"));
    }
    if let Some(h) = dirs::home_dir() {
        // The C client and the Node one
        out.push(h.join(".tldrc/tldr/pages"));
        out.push(h.join(".tldr/cache/pages"));
    }
    out.extend(own_cache());
    out
}

/// Where tomes keeps the pages it fetched (like tealdeer's: a folder per
/// platform)
fn own_cache() -> Option<PathBuf> {
    crate::config::cache_dir().map(|d| d.join("tldr/pages.en"))
}

/// tealdeer's custom pages: `NAME.page.md` replaces a page, `NAME.patch.md`
/// adds to it
fn custom_dir() -> Option<PathBuf> {
    tealdeer_dirs().1.filter(|d| d.is_dir())
}

/// Every page there is: (platform, name) → file, the first directory that
/// has it winning
fn collect(dirs: &[PathBuf], custom: Option<&Path>) -> BTreeMap<(usize, String), PathBuf> {
    let order = platforms();
    let mut pages = BTreeMap::new();
    let mut seen = std::collections::HashSet::new();
    for d in dirs {
        let Ok(entries) = std::fs::read_dir(d) else { continue };
        for e in entries.flatten() {
            let platform = e.file_name().to_string_lossy().to_string();
            let i = match order.iter().position(|p| *p == platform) {
                Some(i) => i,
                None if e.path().is_dir() => order.len(),
                None => continue,
            };
            let Ok(files) = std::fs::read_dir(e.path()) else { continue };
            for f in files.flatten() {
                let n = f.file_name().to_string_lossy().to_string();
                let Some(name) = n.strip_suffix(".md") else { continue };
                if seen.insert((platform.clone(), name.to_string())) {
                    pages.insert((i, format!("{platform}/{name}")), f.path());
                }
            }
        }
    }
    // Custom pages that replace none are common ones
    if let Some(c) = custom {
        for f in std::fs::read_dir(c).into_iter().flatten().flatten() {
            let n = f.file_name().to_string_lossy().to_string();
            let Some(name) = n.strip_suffix(".page.md") else { continue };
            if !pages.keys().any(|(_, k)| k.rsplit('/').next() == Some(name)) {
                pages.insert((0, format!("common/{name}")), f.path());
            }
        }
    }
    pages
}

/// Download all pages (tldr-pages' archive, 3.5 MB) into tomes' cache, for
/// a computer without a tldr client
fn download_all() -> anyhow::Result<()> {
    let dir = own_cache().ok_or_else(|| anyhow::anyhow!("no cache directory"))?;
    let data =
        crate::source::http_get("https://github.com/tldr-pages/tldr/releases/latest/download/tldr-pages.en.zip")?;
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(data))?;
    for i in 0..zip.len() {
        let mut f = zip.by_index(i)?;
        let Some(path) = f.enclosed_name() else { continue };
        if !f.is_file() || path.extension().is_none_or(|e| e != "md") {
            continue;
        }
        let out = dir.join(path);
        if let Some(p) = out.parent() {
            std::fs::create_dir_all(p)?;
        }
        let mut buf = Vec::new();
        std::io::Read::read_to_end(&mut f, &mut buf)?;
        std::fs::write(out, buf)?;
    }
    Ok(())
}

/// A page on this computer, by name: its text (with tealdeer's custom
/// additions)
pub fn find(name: &str) -> Option<String> {
    let name = normalize(name);
    if name.is_empty() || name.contains('/') {
        return None;
    }
    if let Some(t) = custom_dir().and_then(|c| std::fs::read_to_string(c.join(format!("{name}.page.md"))).ok()) {
        return Some(t);
    }
    let dirs = page_dirs();
    let page = platforms()
        .iter()
        .find_map(|p| dirs.iter().find_map(|d| std::fs::read_to_string(d.join(p).join(format!("{name}.md"))).ok()))?;
    Some(with_patch(custom_dir().as_deref(), &name, page))
}

fn with_patch(custom: Option<&Path>, name: &str, page: String) -> String {
    match custom.and_then(|c| std::fs::read_to_string(c.join(format!("{name}.patch.md"))).ok()) {
        Some(patch) => format!("{}\n\n{patch}", page.trim_end()),
        None => page,
    }
}

/// A page from tldr-pages on GitHub, kept in tomes' cache
pub fn fetch(name: &str) -> Option<String> {
    let name = normalize(name);
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || "-_.+".contains(c)) {
        return None;
    }
    for p in platforms() {
        let url = format!("https://raw.githubusercontent.com/tldr-pages/tldr/main/pages/{p}/{name}.md");
        let Ok(data) = crate::source::http_get(&url) else { continue };
        let text = String::from_utf8_lossy(&data).to_string();
        if !text.starts_with('#') {
            continue;
        }
        if let Some(dir) = own_cache().map(|d| d.join(p)) {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(dir.join(format!("{name}.md")), &text);
        }
        return Some(text);
    }
    None
}

/// A tldr page as Markdown that reads well: each command a code block
/// without the `{{ }}` around its placeholders, the mnemonic letters
/// (`[c]reate`) bold
pub fn to_markdown(page: &str) -> String {
    let alt = regex::Regex::new(r"\{\{\[([^|\]]+)\|([^\]]+)\]\}\}").expect("a regex");
    let letter = regex::Regex::new(r"\[(\w+)\]").expect("a regex");
    let mut out = String::new();
    for line in page.lines() {
        let t = line.trim_end();
        if let Some(cmd) = t.strip_prefix('`').and_then(|r| r.strip_suffix('`')) {
            // `{{[-C|--directory]}}`: the long option
            let cmd = alt.replace_all(cmd, "$2");
            let cmd = cmd.replace("{{", "").replace("}}", "");
            out.push_str(&format!("```bash\n{cmd}\n```\n"));
        } else if t.starts_with("> ") {
            // The description's lines stay lines
            out.push_str(t);
            out.push_str("  \n");
        } else if let Some(what) = t.strip_prefix("- ") {
            out.push_str(&letter.replace_all(what, "**$1**"));
            out.push('\n');
        } else {
            out.push_str(t);
            out.push('\n');
        }
    }
    out
}

/// A page's description: its first `>` line
fn description(path: &std::path::Path) -> String {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.lines().find_map(|l| l.strip_prefix("> ")).unwrap_or("").trim().to_string()
}

/// `osx` is macOS
fn platform_name(p: &str) -> String {
    match p {
        "common" => "Common".into(),
        "osx" => "macOS".into(),
        "linux" => "Linux".into(),
        "windows" => "Windows".into(),
        "freebsd" => "FreeBSD".into(),
        "openbsd" => "OpenBSD".into(),
        "netbsd" => "NetBSD".into(),
        "sunos" => "SunOS".into(),
        "android" => "Android".into(),
        "cisco-ios" => "Cisco IOS".into(),
        "dos" => "DOS".into(),
        other => other.to_string(),
    }
}

/// All tldr pages, as one book: a page per command (`common/tar.md`), and
/// one per platform listing its commands
pub struct TldrSource {
    /// (platform/name, file), in the outline's order
    pages: Vec<(String, PathBuf)>,
    wanted: Option<String>,
    custom: Option<PathBuf>,
}

impl TldrSource {
    /// All pages, opened at `name` if there is one
    pub fn new(name: &str) -> anyhow::Result<Self> {
        Self::from_dirs(&page_dirs(), custom_dir(), name)
    }

    /// The pages in these directories (each with `common/`, `linux/`, …)
    pub fn from_dirs(dirs: &[PathBuf], custom: Option<PathBuf>, name: &str) -> anyhow::Result<Self> {
        let name = normalize(name);
        let mut pages = collect(dirs, custom.as_deref());
        if pages.is_empty() {
            download_all()?;
            pages = collect(dirs, custom.as_deref());
        }
        let path_of = |pages: &BTreeMap<(usize, String), PathBuf>| {
            pages.keys().find(|(_, k)| k.rsplit('/').next() == Some(name.as_str())).map(|(_, k)| format!("{k}.md"))
        };
        let mut wanted = None;
        if !name.is_empty() {
            wanted = path_of(&pages);
            if wanted.is_none() {
                fetch(&name).ok_or_else(|| anyhow::anyhow!("no tldr page for {name}"))?;
                pages = collect(dirs, custom.as_deref());
                wanted = path_of(&pages);
            }
        }
        Ok(TldrSource { pages: pages.into_iter().map(|((_, k), v)| (k, v)).collect(), wanted, custom })
    }

    fn platforms(&self) -> Vec<&str> {
        let mut v: Vec<&str> = Vec::new();
        for (k, _) in &self.pages {
            let p = k.split('/').next().unwrap_or("");
            if v.last() != Some(&p) {
                v.push(p);
            }
        }
        v
    }

    fn html(&self, markdown: &str, nav: &str) -> Vec<u8> {
        crate::formats::markdown::to_html(markdown, &[]).replacen("<body>", &format!("<body>{nav}"), 1).into_bytes()
    }
}

/// A name in a link: `%`, `#`, and `?` would mean something else
fn encode(name: &str) -> String {
    name.replace('%', "%25").replace('#', "%23").replace('?', "%3F")
}

fn decode(href: &str) -> String {
    href.replace("%23", "#").replace("%3F", "?").replace("%25", "%")
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Convert a description string (with backtick-quoted code) to Runs.
fn desc_to_runs(desc: &str) -> Vec<Run> {
    let code = regex::Regex::new(r"`([^`]+)`").expect("a regex");
    let mut runs = Vec::new();
    let mut pos = 0;
    for c in code.captures_iter(desc) {
        let m = c.get(0).expect("match");
        let word = c.get(1).expect("word").as_str();
        if m.start() > pos {
            runs.push(Run::plain(&desc[pos..m.start()]));
        }
        runs.push(Run { text: word.to_string(), style: Style { code: true, ..Default::default() }, link: None });
        pos = m.end();
    }
    if pos < desc.len() {
        runs.push(Run::plain(&desc[pos..]));
    }
    runs
}

/// A page's address: `tldr:tar`, which opens that page again
pub(crate) fn address_of(path: &str) -> String {
    match path.rsplit('/').next().unwrap_or(path).trim_end_matches(".md") {
        "index" => PREFIX.to_string(),
        page => format!("{PREFIX}{page}"),
    }
}

impl Source for TldrSource {
    fn address(&self, path: &str) -> String {
        address_of(path)
    }
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        if path == "index.md" {
            // The outline: the platforms, their commands below
            let mut nav = String::from("<nav id=\"tomes-files\"><ul>");
            nav.push_str("<li data-depth=\"0\"><a href=\"index.md\">tldr pages</a></li>");
            let mut md = format!(
                "# tldr pages\n\nThe common uses of {} commands, from [tldr-pages](https://tldr.sh).\n\n",
                self.pages.len()
            );
            for p in self.platforms() {
                let n = self.pages.iter().filter(|(k, _)| k.split('/').next() == Some(p)).count();
                nav.push_str(&format!(
                    "<li data-depth=\"0\"><a href=\"{p}/index.md\">{}</a></li>",
                    escape(&platform_name(p))
                ));
                md.push_str(&format!("- [{}]({p}/index.md): {n} commands\n", platform_name(p)));
                for (k, _) in self.pages.iter().filter(|(k, _)| k.split('/').next() == Some(p)) {
                    let name = k.rsplit('/').next().unwrap_or(k);
                    nav.push_str(&format!(
                        "<li data-depth=\"1\"><a href=\"{}.md\">{}</a></li>",
                        escape(&encode(k)),
                        escape(name)
                    ));
                }
            }
            nav.push_str("</ul></nav>");
            return Some(self.html(&md, &nav));
        }
        if let Some(p) = path.strip_suffix("/index.md") {
            // As HTML: names like `$` and `((` aren't Markdown links
            let code = regex::Regex::new(r"`([^`]+)`").expect("a regex");
            let mut list = String::from("<ul>");
            for (k, f) in self.pages.iter().filter(|(k, _)| k.split('/').next() == Some(p)) {
                let name = k.rsplit('/').next().unwrap_or(k);
                list.push_str(&format!(
                    "<li><a href=\"{}.md\"><code>{}</code></a>: {}</li>",
                    escape(&encode(name)),
                    escape(name),
                    code.replace_all(&escape(&description(f)), "<code>$1</code>")
                ));
            }
            list.push_str("</ul>");
            let html = self.html(&format!("# {}\n\n<!-- list -->\n", platform_name(p)), "");
            return Some(String::from_utf8_lossy(&html).replacen("<!-- list -->", &list, 1).into_bytes());
        }
        let key = decode(path.strip_suffix(".md")?);
        let key = key.as_str();
        let (_, file) = self.pages.iter().find(|(k, _)| k == key)?;
        let name = key.rsplit('/').next().unwrap_or(key);
        let text = std::fs::read_to_string(file).ok()?;
        Some(self.html(&to_markdown(&with_patch(self.custom.as_deref(), name, text)), ""))
    }
    fn page(&self, path: &str) -> Option<crate::model::Page> {
        if path == "index.md" {
            let mut pb = PageBuilder::new(path);
            let tldr_link = pb.external("https://tldr.sh");
            pb = pb.h(1, "tldr pages");
            let intro_runs = vec![
                Run::plain(format!("The common uses of {} commands, from ", self.pages.len())),
                linked("tldr-pages", tldr_link),
                Run::plain("."),
            ];
            pb = pb.para(intro_runs);
            let mut items = Vec::new();
            for p in self.platforms() {
                let n = self.pages.iter().filter(|(k, _)| k.split('/').next() == Some(p)).count();
                let idx = pb.internal(format!("{p}/index.md"));
                let runs = vec![linked(platform_name(p), idx), Run::plain(format!(": {n} commands"))];
                items.push(vec![Block::Para(runs)]);
            }
            pb = pb.list(false, items);
            return Some(pb.build());
        }
        if let Some(p) = path.strip_suffix("/index.md") {
            let mut pb = PageBuilder::new(path);
            pb = pb.h(1, platform_name(p));
            let mut items = Vec::new();
            for (k, f) in self.pages.iter().filter(|(k, _)| k.split('/').next() == Some(p)) {
                let name = k.rsplit('/').next().unwrap_or(k);
                let idx = pb.internal(format!("{}.md", encode(name)));
                let name_run =
                    Run { text: name.to_string(), style: Style { code: true, ..Default::default() }, link: Some(idx) };
                let desc = description(f);
                let desc_runs = desc_to_runs(&desc);
                let mut runs = vec![name_run];
                if !desc.is_empty() {
                    runs.push(Run::plain(": "));
                    runs.extend(desc_runs);
                }
                items.push(vec![Block::Para(runs)]);
            }
            pb = pb.list(false, items);
            return Some(pb.build());
        }
        None
    }

    fn key(&self) -> String {
        PREFIX.to_string()
    }
    fn start(&self) -> String {
        "index.md".to_string()
    }
    fn wanted(&self) -> Option<String> {
        self.wanted.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_as_code() {
        let page = "# tar\n\n> Archiving utility.\n\n- [c]reate an archive:\n\n`tar cf {{path/to/target.tar}} {{[-C|--directory]}} {{dir}}`\n";
        let md = to_markdown(page);
        assert!(md.contains("```bash\ntar cf path/to/target.tar --directory dir\n```"), "{md}");
        assert!(md.contains("**c**reate an archive:"), "{md}");
        assert_eq!(normalize("Git Commit"), "git-commit");
    }
}
