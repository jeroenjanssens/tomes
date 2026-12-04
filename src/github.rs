//! The docs of a GitHub repo, as a Markdown book: `tomes github.com/BurntSushi/ripgrep`.
//! The README first, then the other Markdown files at the top (the
//! changelog last), then the ones in `docs/` (or `doc/`, `documentation/`,
//! `guide/`), nested by folder. GitHub's API gives the default branch and
//! the list of files (two requests, cached for `cache_days`); the files
//! come from raw.githubusercontent.com, and are cached too.

use std::path::PathBuf;
use std::time::Duration;

use crate::source::Source;

/// Locations like `github:BurntSushi/ripgrep`
pub const PREFIX: &str = "github:";

/// `github.com/user/repo`, `https://github.com/user/repo/` (or `.git`, or
/// `/tree/…`): `user/repo`
pub fn repo_of(location: &str) -> Option<String> {
    let l = location.trim();
    let l = l.strip_prefix(PREFIX).map(|r| format!("github.com/{r}")).unwrap_or_else(|| l.to_string());
    let l = l.strip_prefix("https://").or_else(|| l.strip_prefix("http://")).unwrap_or(&l);
    let rest = l.strip_prefix("github.com/").or_else(|| l.strip_prefix("www.github.com/"))?;
    let mut parts = rest.split('/').filter(|p| !p.is_empty());
    let (user, repo) = (parts.next()?, parts.next()?.trim_end_matches(".git"));
    // Not a repo: github.com/settings, github.com/user/repo/blob/…/x.html is
    // still the repo
    if ["settings", "orgs", "topics", "explore", "marketplace", "sponsors"].contains(&user) {
        return None;
    }
    Some(format!("{user}/{repo}"))
}

/// Files that aren't docs
const NOT_DOCS: &[&str] = &[
    "code_of_conduct",
    "security",
    "pull_request_template",
    "issue_template",
    "funding",
    "support",
    "governance",
    "codeowners",
];

const DOC_DIRS: &[&str] = &["docs", "doc", "documentation", "guide"];

/// The Markdown files of a repo that are its docs, in reading order, with
/// their depth in the outline
pub fn docs_of(paths: &[String]) -> Vec<(String, u8)> {
    let md = |p: &str| {
        let l = p.to_lowercase();
        l.ends_with(".md") || l.ends_with(".markdown")
    };
    let stem = |p: &str| p.rsplit('/').next().unwrap_or(p).split('.').next().unwrap_or("").to_lowercase();
    let mut top: Vec<&String> =
        paths.iter().filter(|p| !p.contains('/') && md(p) && !NOT_DOCS.contains(&stem(p).as_str())).collect();
    // README, the others, the changelog
    top.sort_by_key(|p| {
        let s = stem(p);
        (
            if s == "readme" {
                0
            } else if s == "changelog" || s == "changes" || s == "history" {
                2
            } else {
                1
            },
            s,
        )
    });
    let mut out: Vec<(String, u8)> = top.into_iter().map(|p| (p.clone(), 0)).collect();
    let Some(dir) = DOC_DIRS.iter().find(|d| paths.iter().any(|p| p.starts_with(&format!("{d}/")) && md(p))) else {
        return out;
    };
    let mut docs: Vec<&String> = paths.iter().filter(|p| p.starts_with(&format!("{dir}/")) && md(p)).collect();
    // A folder's index or README first, then the rest by name
    docs.sort_by_key(|p| {
        let (folder, _) = p.rsplit_once('/').unwrap_or(("", p));
        let s = stem(p);
        (folder.to_lowercase(), !(s == "index" || s == "readme"), s)
    });
    for p in docs {
        let depth = p.matches('/').count().saturating_sub(1) as u8;
        out.push((p.clone(), depth));
    }
    out
}

/// `getting-started.md` is `Getting started`; short words in capitals stay
/// (`AI_POLICY.md` is `AI policy`, `FAQ.md` is `FAQ`)
pub fn title_of_path(path: &str) -> String {
    let stem = path.rsplit('/').next().unwrap_or(path);
    let stem = stem.rsplit_once('.').map(|(s, _)| s).unwrap_or(stem);
    let words: Vec<String> =
        stem.split(['-', '_', ' '])
            .filter(|w| !w.is_empty())
            .map(|w| {
                if w.len() <= 3 && w.chars().all(|c| c.is_ascii_uppercase()) {
                    w.to_string()
                } else {
                    w.to_lowercase()
                }
            })
            .collect();
    let t = words.join(" ");
    let mut c = t.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

type Fetch = Box<dyn Fn(&str) -> Option<Vec<u8>> + Send + Sync>;

/// A repo's docs as a book
pub struct GitHubSource {
    repo: String,
    description: Option<String>,
    /// (path, depth)
    docs: Vec<(String, u8)>,
    /// A file of the repo, by its path
    fetch: Fetch,
}

/// A request to GitHub, cached for `cache_days` (and when offline)
fn cached_get(url: &str, file: Option<PathBuf>) -> Option<Vec<u8>> {
    let days = crate::source::cache_days().max(1);
    let fresh = file.as_ref().and_then(|f| f.metadata().ok()?.modified().ok()?.elapsed().ok());
    if fresh.is_some_and(|age| age < Duration::from_secs(days * 86400)) {
        if let Some(d) = file.as_ref().and_then(|f| std::fs::read(f).ok()) {
            return Some(d);
        }
    }
    match crate::source::http_get(url) {
        Ok(d) => {
            if let Some(f) = &file {
                let _ = std::fs::create_dir_all(f.parent().unwrap_or(std::path::Path::new(".")));
                let _ = std::fs::write(f, &d);
            }
            Some(d)
        }
        Err(_) => file.and_then(|f| std::fs::read(f).ok()),
    }
}

impl GitHubSource {
    /// `user/repo`, from GitHub
    pub fn new(repo: &str) -> anyhow::Result<Self> {
        let dir = crate::config::cache_dir().map(|d| d.join("github").join(repo.replace('/', "_")));
        let info =
            cached_get(&format!("https://api.github.com/repos/{repo}"), dir.as_ref().map(|d| d.join("repo.json")))
                .ok_or_else(|| anyhow::anyhow!("github.com/{repo}: not found (only public repos can be read)"))?;
        let info: serde_json::Value = serde_json::from_slice(&info)?;
        let branch = info.get("default_branch").and_then(|b| b.as_str()).unwrap_or("main").to_string();
        let description = info.get("description").and_then(|d| d.as_str()).map(String::from);
        let tree = cached_get(
            &format!("https://api.github.com/repos/{repo}/git/trees/{branch}?recursive=1"),
            dir.as_ref().map(|d| d.join("tree.json")),
        )
        .ok_or_else(|| anyhow::anyhow!("github.com/{repo}: can't list its files"))?;
        let tree: serde_json::Value = serde_json::from_slice(&tree)?;
        let paths: Vec<String> = tree
            .get("tree")
            .and_then(|t| t.as_array())
            .map(|t| {
                t.iter()
                    .filter(|e| e.get("type").and_then(|x| x.as_str()) == Some("blob"))
                    .filter_map(|e| e.get("path").and_then(|p| p.as_str()).map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        let raw = format!("https://raw.githubusercontent.com/{repo}/{branch}/");
        let files = dir.map(|d| d.join("files"));
        let fetch: Fetch = Box::new(move |path: &str| {
            if path.contains("..") {
                return None;
            }
            cached_get(&format!("{raw}{path}"), files.as_ref().map(|f| f.join(path)))
        });
        Self::from_parts(repo, description, &paths, fetch)
    }

    /// A repo from its list of files and a way to read one (for tests)
    pub fn from_parts(repo: &str, description: Option<String>, paths: &[String], fetch: Fetch) -> anyhow::Result<Self> {
        let docs = docs_of(paths);
        if docs.is_empty() {
            anyhow::bail!("github.com/{repo}: no Markdown files to read (README, docs/)");
        }
        Ok(GitHubSource { repo: repo.to_string(), description, docs, fetch })
    }
}

impl Source for GitHubSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        let data = (self.fetch)(path)?;
        if !self.docs.iter().any(|(p, _)| p == path) {
            // An image, or another file a page links to
            return Some(data);
        }
        let text = String::from_utf8_lossy(&data).to_string();
        let mut html = crate::formats::markdown::to_html(&text, &[]);
        if path == self.start() {
            // The outline: the docs, nested by folder
            let mut nav = String::from("<nav id=\"tomes-files\"><ul>");
            for (p, depth) in &self.docs {
                let title = if *p == self.start() {
                    self.repo.rsplit('/').next().unwrap_or(&self.repo).to_string()
                } else {
                    // A folder's index or README: the folder's name
                    match p.rsplit_once('/') {
                        Some((folder, f))
                            if ["index", "readme"].contains(&title_of_path(f).to_lowercase().as_str()) =>
                        {
                            title_of_path(folder)
                        }
                        _ => title_of_path(p),
                    }
                };
                nav.push_str(&format!(
                    "<li data-depth=\"{depth}\"><a href=\"{}\">{}</a></li>",
                    escape(p),
                    escape(&title)
                ));
            }
            nav.push_str("</ul></nav>");
            html = html.replacen("<body>", &format!("<body>{nav}"), 1);
            // The book's title: the repo's, with what it is
            let title = match &self.description {
                Some(d) if !d.is_empty() => format!("{} — {d}", self.repo),
                _ => self.repo.clone(),
            };
            html = regex::Regex::new(r"<title>.*?</title>")
                .expect("a regex")
                .replace(&html, format!("<title>{}</title>", escape(&title)).as_str())
                .to_string();
        }
        Some(html.into_bytes())
    }
    fn key(&self) -> String {
        format!("{PREFIX}{}", self.repo)
    }
    fn start(&self) -> String {
        self.docs[0].0.clone()
    }
    fn web_url(&self, path: &str) -> Option<String> {
        Some(format!("https://github.com/{}/blob/HEAD/{path}", self.repo))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repos() {
        assert_eq!(repo_of("github.com/BurntSushi/ripgrep").as_deref(), Some("BurntSushi/ripgrep"));
        assert_eq!(repo_of("https://github.com/BurntSushi/ripgrep/").as_deref(), Some("BurntSushi/ripgrep"));
        assert_eq!(repo_of("https://github.com/a/b.git").as_deref(), Some("a/b"));
        assert_eq!(repo_of("https://github.com/a/b/tree/main/docs").as_deref(), Some("a/b"));
        assert_eq!(repo_of("github:a/b").as_deref(), Some("a/b"));
        assert_eq!(repo_of("https://github.com/a"), None);
        assert_eq!(repo_of("https://example.org/a/b"), None);
    }

    #[test]
    fn which_files_are_docs() {
        let paths: Vec<String> = [
            "CHANGELOG.md",
            "README.md",
            "GUIDE.md",
            "CODE_OF_CONDUCT.md",
            ".github/ISSUE_TEMPLATE/bug.md",
            "src/lib.rs",
            "crates/x/README.md",
            "docs/usage/advanced.md",
            "docs/index.md",
            "docs/usage/README.md",
            "docs/install.md",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let docs = docs_of(&paths);
        let docs: Vec<(&str, u8)> = docs.iter().map(|(p, d)| (p.as_str(), *d)).collect();
        assert_eq!(
            docs,
            [
                ("README.md", 0),
                ("GUIDE.md", 0),
                ("CHANGELOG.md", 0),
                ("docs/index.md", 0),
                ("docs/install.md", 0),
                ("docs/usage/README.md", 1),
                ("docs/usage/advanced.md", 1),
            ]
        );
        assert_eq!(title_of_path("docs/getting-started.md"), "Getting started");
        assert_eq!(title_of_path("FAQ.md"), "FAQ");
        assert_eq!(title_of_path("AI_POLICY.md"), "AI policy");
        assert_eq!(title_of_path("RELEASE-CHECKLIST.md"), "Release checklist");
    }
}
