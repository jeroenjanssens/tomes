//! Wikipedia as a book: `tomes wikipedia Rust`, `tomes wikipedia fr:Paris`,
//! or a Wikipedia address. An article comes from Wikipedia's REST API (its
//! Parsoid HTML: sections, references, the infobox), and a link to another
//! article opens it in the same book (`Ctrl-o` comes back). Articles are
//! cached for `cache_days`.

use std::path::PathBuf;
use std::time::Duration;

use crate::source::Source;

/// Locations like `wikipedia:Rust` or `wikipedia:fr:Paris`
pub const PREFIX: &str = "wikipedia:";

/// `https://fr.wikipedia.org/wiki/Paris#Histoire`: (`fr`, `Paris`)
pub fn article_of(location: &str) -> Option<(String, String)> {
    let l = location.trim();
    if let Some(rest) = l.strip_prefix(PREFIX) {
        let (lang, title) = match rest.split_once(':') {
            Some((lang, t)) if lang.len() <= 3 && lang.chars().all(|c| c.is_ascii_lowercase()) => (lang, t),
            _ => ("en", rest),
        };
        return Some((lang.to_string(), title.to_string()));
    }
    let u = l.strip_prefix("https://").or_else(|| l.strip_prefix("http://"))?;
    let (host, path) = u.split_once('/')?;
    let lang = host.strip_suffix(".wikipedia.org")?.trim_start_matches("www.");
    let lang = lang.strip_suffix(".m").unwrap_or(lang);
    let title = path.strip_prefix("wiki/")?.split('#').next()?.to_string();
    (!title.is_empty() && !lang.is_empty()).then(|| (lang.to_string(), title))
}

/// A title as it goes in an address: `Rust (programming language)` is
/// `Rust_(programming_language)`, other characters percent-encoded
fn encode(title: &str) -> String {
    title
        .trim()
        .replace(' ', "_")
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'_'
            | b'-'
            | b'.'
            | b'('
            | b')'
            | b','
            | b'\''
            | b'%'
            | b'!'
            | b'*' => (b as char).to_string(),
            b => format!("%{b:02X}"),
        })
        .collect()
}

/// `Rust_(programming_language)` as people write it
fn decode(title: &str) -> String {
    let bytes = title.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(b) = u8::from_str_radix(&title[i + 1..i + 3], 16) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(if bytes[i] == b'_' { b' ' } else { bytes[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

/// A request that gives up when there's no connection
fn get(url: &str) -> Option<Vec<u8>> {
    crate::source::http_get(url).ok()
}

/// The article people mean: the title as it is, or the first that
/// Wikipedia's title search finds
fn resolve(lang: &str, title: &str) -> Option<String> {
    let t = encode(title);
    if get(&format!("https://{lang}.wikipedia.org/api/rest_v1/page/title/{t}")).is_some() {
        return Some(t);
    }
    let q: String = title.split_whitespace().collect::<Vec<_>>().join("%20");
    let v: serde_json::Value = serde_json::from_slice(&get(&format!(
        "https://{lang}.wikipedia.org/w/rest.php/v1/search/title?q={q}&limit=1"
    ))?)
    .ok()?;
    v.pointer("/pages/0/key").and_then(|k| k.as_str()).map(encode)
}

/// The article's HTML from Wikipedia, as a page of the book: links to other
/// articles are pages of the book, images are full addresses
pub fn tidy(html: &str, lang: &str, title: &str) -> String {
    use regex::Regex;
    let body = html.split_once("<body").and_then(|(_, b)| b.split_once('>')).map(|(_, b)| b).unwrap_or(html);
    let body = body.rsplit_once("</body>").map(|(b, _)| b).unwrap_or(body);
    // Links to articles: `./Type_system#Affine` is `Type_system.html#Affine`
    let links = Regex::new(r##"href="\./([^"#?]+)(#[^"]*)?""##).expect("a regex");
    let body = links.replace_all(body, |c: &regex::Captures| {
        let page = &c[1];
        // Not files, categories, or help pages: those go to the web
        if page.contains(':') && !page.starts_with("%") {
            format!("href=\"https://{lang}.wikipedia.org/wiki/{page}{}\"", c.get(2).map(|m| m.as_str()).unwrap_or(""))
        } else {
            format!("href=\"{page}.html{}\"", c.get(2).map(|m| m.as_str()).unwrap_or(""))
        }
    });
    let images = Regex::new(r#"(src|href)="//"#).expect("a regex");
    let body = images.replace_all(&body, "$1=\"https://");
    // The pencils that link to Wikidata
    let edit = Regex::new(r#"<span[^>]*Edit this (?:on|at) Wikidata[^>]*>.*?</a></span>"#).expect("a regex");
    let body = edit.replace_all(&body, "");
    // The article's own title (`Rust (programming language)`), not the words
    // it was found with
    let name = Regex::new(r"<title>([^<]*)</title>")
        .ok()
        .and_then(|r| r.captures(html).map(|c| c[1].to_string()))
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| decode(title));
    let name = name.replace("&amp;", "&");
    format!(
        "<html><head><meta name=\"generator\" content=\"tomes wikipedia\"><title>{}</title></head><body><main>{body}</main></body></html>",
        name.replace('&', "&amp;").replace('<', "&lt;")
    )
}

/// One language's Wikipedia, open at an article
pub struct WikipediaSource {
    lang: String,
    start: String,
    cache: Option<PathBuf>,
}

impl WikipediaSource {
    pub fn new(lang: &str, title: &str) -> anyhow::Result<Self> {
        let cache = crate::config::cache_dir().map(|d| d.join("wikipedia").join(lang));
        let t = encode(title);
        // In the cache: no need to ask
        let cached = cache.as_ref().is_some_and(|c| c.join(format!("{t}.html")).exists());
        let t = if cached {
            t
        } else {
            resolve(lang, title).ok_or_else(|| anyhow::anyhow!("no article {title:?} on {lang}.wikipedia.org"))?
        };
        Ok(WikipediaSource { lang: lang.to_string(), start: format!("{t}.html"), cache })
    }
}

impl Source for WikipediaSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        let title = path.strip_suffix(".html")?;
        if title.contains('/') || title.contains("..") {
            return None;
        }
        let file = self.cache.as_ref().map(|c| c.join(format!("{title}.html")));
        let days = crate::source::cache_days().max(1);
        let fresh = file
            .as_ref()
            .and_then(|f| f.metadata().ok()?.modified().ok()?.elapsed().ok())
            .is_some_and(|age| age < Duration::from_secs(days * 86400));
        if fresh {
            if let Some(d) = file.as_ref().and_then(|f| std::fs::read(f).ok()) {
                return Some(d);
            }
        }
        match get(&format!("https://{}.wikipedia.org/api/rest_v1/page/html/{title}", self.lang)) {
            Some(data) => {
                let html = tidy(&String::from_utf8_lossy(&data), &self.lang, title).into_bytes();
                if let Some(f) = &file {
                    let _ = std::fs::create_dir_all(f.parent().unwrap_or(std::path::Path::new(".")));
                    let _ = std::fs::write(f, &html);
                }
                Some(html)
            }
            // Offline: the article as it was
            None => file.and_then(|f| std::fs::read(f).ok()),
        }
    }
    fn key(&self) -> String {
        format!("{PREFIX}{}", self.lang)
    }
    fn start(&self) -> String {
        self.start.clone()
    }
    fn wanted(&self) -> Option<String> {
        Some(self.start.clone())
    }
    fn web_url(&self, path: &str) -> Option<String> {
        Some(format!("https://{}.wikipedia.org/wiki/{}", self.lang, path.strip_suffix(".html").unwrap_or(path)))
    }
    fn preload(&self, _path: &str) -> bool {
        // Every other article is a download
        false
    }
    fn is_fast(&self, path: &str) -> bool {
        let Some(title) = path.strip_suffix(".html") else { return true };
        if title.contains('/') || title.contains("..") {
            return true;
        }
        let days = crate::source::cache_days().max(1);
        self.cache.as_ref().is_some_and(|c| {
            let f = c.join(format!("{title}.html"));
            f.metadata()
                .ok()
                .and_then(|m| m.modified().ok()?.elapsed().ok())
                .is_some_and(|age| age < std::time::Duration::from_secs(days * 86400))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_and_titles() {
        assert_eq!(article_of("wikipedia:Rust"), Some(("en".into(), "Rust".into())));
        assert_eq!(article_of("wikipedia:fr:Paris"), Some(("fr".into(), "Paris".into())));
        assert_eq!(article_of("https://fr.wikipedia.org/wiki/Paris#Histoire"), Some(("fr".into(), "Paris".into())));
        assert_eq!(
            article_of("https://en.m.wikipedia.org/wiki/Rust_(fungus)"),
            Some(("en".into(), "Rust_(fungus)".into()))
        );
        assert_eq!(article_of("https://example.org/wiki/Rust"), None);
        assert_eq!(encode("Rust (programming language)"), "Rust_(programming_language)");
        assert_eq!(encode("Zürich"), "Z%C3%BCrich");
        assert_eq!(decode("Z%C3%BCrich_(city)"), "Zürich (city)");
    }
}
