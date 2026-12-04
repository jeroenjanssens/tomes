//! tldr pages: short Markdown pages with a command's common uses
//! (<https://tldr.sh>). They come from tealdeer's cache (and its custom
//! pages), the other clients' caches, or else from tldr-pages on GitHub,
//! which tomes then keeps in its own cache. Each example's command becomes a
//! code block, so `yc` and `s` work on it.

use std::path::PathBuf;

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

/// Where tomes keeps the pages it fetched
fn own_cache() -> Option<PathBuf> {
    crate::config::cache_dir().map(|d| d.join("tldr"))
}

/// A page on this computer: tealdeer's custom page, or one from a cache
/// (with tealdeer's custom additions to it)
pub fn find(name: &str) -> Option<String> {
    let name = normalize(name);
    if name.is_empty() || name.contains('/') {
        return None;
    }
    let (_, custom) = tealdeer_dirs();
    if let Some(c) = &custom {
        if let Ok(t) = std::fs::read_to_string(c.join(format!("{name}.page.md"))) {
            return Some(t);
        }
    }
    let dirs = page_dirs();
    let page = platforms()
        .iter()
        .find_map(|p| dirs.iter().find_map(|d| std::fs::read_to_string(d.join(p).join(format!("{name}.md"))).ok()))?;
    match custom.and_then(|c| std::fs::read_to_string(c.join(format!("{name}.patch.md"))).ok()) {
        Some(patch) => Some(format!("{}\n\n{patch}", page.trim_end())),
        None => Some(page),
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

/// One tldr page, as a book of one page
pub struct TldrSource {
    name: String,
    markdown: String,
}

impl TldrSource {
    pub fn new(name: &str) -> anyhow::Result<Self> {
        let name = normalize(name);
        let page = find(&name).or_else(|| fetch(&name)).ok_or_else(|| anyhow::anyhow!("no tldr page for {name}"))?;
        Ok(TldrSource { markdown: to_markdown(&page), name })
    }
}

impl Source for TldrSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        (path == self.start()).then(|| {
            let title = crate::formats::markdown::title_of(&self.markdown).unwrap_or_else(|| self.name.clone());
            crate::formats::markdown::to_html(&self.markdown, &[(self.start(), title)]).into_bytes()
        })
    }
    fn key(&self) -> String {
        format!("{PREFIX}{}", self.name)
    }
    fn start(&self) -> String {
        format!("{}.md", self.name)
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
