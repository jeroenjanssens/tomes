//! arXiv papers: `tomes arxiv 2401.04088` (or an arxiv.org address). A
//! paper is a book of two pages: its abstract (from arXiv's API: title,
//! authors, date, categories) and, when arXiv has one, its HTML version
//! (LaTeXML's: sections, math, figures, the bibliography). Both are cached.

use std::path::PathBuf;

use crate::source::Source;

/// Locations like `arxiv:2401.04088`
pub const PREFIX: &str = "arxiv:";

const UA: &str = concat!("tomes/", env!("CARGO_PKG_VERSION"), " (a terminal reader)");

/// `arxiv:2401.04088`, `https://arxiv.org/abs/2401.04088v2`, `…/pdf/…`,
/// `…/html/…`, or the number alone (also old ones: `hep-th/9901001`)
pub fn paper_of(location: &str) -> Option<String> {
    let l = location.trim();
    let id = if let Some(rest) = l.strip_prefix(PREFIX) {
        rest.to_string()
    } else if let Some(u) = l.strip_prefix("https://").or_else(|| l.strip_prefix("http://")) {
        let u = u.strip_prefix("www.").unwrap_or(u);
        let rest = u.strip_prefix("arxiv.org/")?;
        let rest = ["abs/", "pdf/", "html/"].iter().find_map(|p| rest.strip_prefix(p))?;
        rest.trim_end_matches(".pdf").trim_end_matches('/').to_string()
    } else {
        l.to_string()
    };
    let new = regex::Regex::new(r"^\d{4}\.\d{4,5}(v\d+)?$").expect("a regex");
    let old = regex::Regex::new(r"^[a-z-]+(\.[A-Z]{2})?/\d{7}(v\d+)?$").expect("a regex");
    (new.is_match(&id) || old.is_match(&id)).then_some(id)
}

fn get(url: &str) -> Option<Vec<u8>> {
    let mut resp = ureq::get(url).header("User-Agent", UA).call().ok()?;
    resp.body_mut().with_config().limit(64 * 1024 * 1024).read_to_vec().ok()
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// What the API says about a paper
#[derive(Debug, Default, PartialEq)]
pub struct Paper {
    pub title: String,
    pub authors: Vec<String>,
    pub summary: String,
    pub published: Option<String>,
    pub categories: Vec<String>,
}

/// The API's answer (an Atom feed with one entry)
pub fn parse_api(xml: &str) -> Option<Paper> {
    let doc = roxmltree::Document::parse(xml).ok()?;
    let entry = doc.descendants().find(|n| n.has_tag_name("entry"))?;
    let text = |n: roxmltree::Node, name: &str| {
        n.children()
            .find(|c| c.tag_name().name() == name)
            .map(|c| c.descendants().filter(|t| t.is_text()).filter_map(|t| t.text()).collect::<String>())
            .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
    };
    let title = text(entry, "title").filter(|t| !t.is_empty() && t != "Error")?;
    Some(Paper {
        title,
        authors: entry.children().filter(|c| c.tag_name().name() == "author").filter_map(|a| text(a, "name")).collect(),
        // The abstract's paragraphs stay paragraphs
        summary: entry
            .children()
            .find(|c| c.tag_name().name() == "summary")
            .and_then(|c| c.text())
            .unwrap_or("")
            .trim()
            .to_string(),
        published: text(entry, "published").map(|d| d.chars().take(10).collect()),
        categories: entry
            .children()
            .filter(|c| c.tag_name().name() == "category")
            .filter_map(|c| c.attribute("term").map(String::from))
            .collect(),
    })
}

/// The HTML version as a page of the book: the article, with images and
/// links as full addresses
pub fn tidy_html(html: &str, id: &str) -> Option<String> {
    let start = html.find("<article")?;
    let end = html[start..].rfind("</article>").map(|e| start + e + "</article>".len())?;
    let article = &html[start..end];
    let base = format!("https://arxiv.org/html/{id}");
    let page = crate::feed::absolute_links(article, &base);
    let title = regex::Regex::new(r"(?s)<h1[^>]*>(.*?)</h1>")
        .ok()
        .and_then(|r| r.captures(article).map(|c| c[1].to_string()))
        .map(|t| {
            regex::Regex::new(r"<[^>]+>")
                .expect("a regex")
                .replace_all(&t, "")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_else(|| id.to_string());
    Some(format!(
        "<html><head><meta name=\"generator\" content=\"tomes arxiv\"><title>{}</title></head><body><main>{page}</main></body></html>",
        escape(&title)
    ))
}

/// A paper as a book
pub struct ArxivSource {
    id: String,
    paper: Paper,
    /// arXiv has an HTML version of it
    html: bool,
    cache: Option<PathBuf>,
}

impl ArxivSource {
    pub fn new(id: &str) -> anyhow::Result<Self> {
        let cache = crate::config::cache_dir().map(|d| d.join("arxiv").join(id.replace('/', "_")));
        let api = cache.as_ref().map(|c| c.join("api.xml"));
        let xml = match api.as_ref().and_then(|f| std::fs::read_to_string(f).ok()) {
            Some(x) => x,
            None => {
                let x = String::from_utf8_lossy(
                    &get(&format!("https://export.arxiv.org/api/query?id_list={id}"))
                        .ok_or_else(|| anyhow::anyhow!("arXiv can't be reached (offline?)"))?,
                )
                .to_string();
                if let (Some(c), Some(f)) = (&cache, &api) {
                    let _ = std::fs::create_dir_all(c);
                    let _ = std::fs::write(f, &x);
                }
                x
            }
        };
        let paper = parse_api(&xml).ok_or_else(|| anyhow::anyhow!("no paper {id} on arXiv"))?;
        let mut s = ArxivSource { id: id.to_string(), paper, html: false, cache };
        s.html = s.read("paper.html").is_some();
        Ok(s)
    }

    fn abstract_page(&self) -> String {
        let p = &self.paper;
        let mut nav = String::from("<nav id=\"tomes-files\"><ul>");
        nav.push_str("<li data-depth=\"0\"><a href=\"abs.html\">Abstract</a></li>");
        if self.html {
            nav.push_str(&format!("<li data-depth=\"0\"><a href=\"paper.html\">{}</a></li>", escape(&p.title)));
        }
        nav.push_str("</ul></nav>");
        let paras: String = p
            .summary
            .split("\n\n")
            .map(|para| format!("<p>{}</p>", escape(&para.split_whitespace().collect::<Vec<_>>().join(" "))))
            .collect();
        let paper = if self.html {
            "<p><a href=\"paper.html\">Read the paper</a> · ".to_string()
        } else {
            "<p>arXiv has no HTML version of this paper · ".to_string()
        };
        format!(
            "<html><head><meta name=\"generator\" content=\"tomes arxiv\"><title>{}</title><meta name=\"author\" content=\"{}\"><meta property=\"article:published_time\" content=\"{}\"><meta property=\"og:site_name\" content=\"arXiv:{}\"></head><body>{nav}<main><h1>{}</h1><h2>Abstract</h2>{paras}{paper}<a href=\"https://arxiv.org/pdf/{}\">PDF</a> · <a href=\"https://arxiv.org/abs/{}\">arXiv</a></p><p><em>{}</em></p></main></body></html>",
            escape(&p.title),
            escape(&p.authors.join(", ")),
            escape(p.published.as_deref().unwrap_or("")),
            escape(&self.id),
            escape(&p.title),
            escape(&self.id),
            escape(&self.id),
            escape(&p.categories.join(", ")),
        )
    }
}

impl Source for ArxivSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        match path {
            "abs.html" => Some(self.abstract_page().into_bytes()),
            "paper.html" => {
                let file = self.cache.as_ref().map(|c| c.join("paper.html"));
                if let Some(d) = file.as_ref().and_then(|f| std::fs::read(f).ok()) {
                    return Some(d);
                }
                let html = String::from_utf8_lossy(&get(&format!("https://arxiv.org/html/{}", self.id))?).to_string();
                let page = tidy_html(&html, &self.id)?;
                if let Some(f) = &file {
                    let _ = std::fs::create_dir_all(f.parent().unwrap_or(std::path::Path::new(".")));
                    let _ = std::fs::write(f, &page);
                }
                Some(page.into_bytes())
            }
            _ => None,
        }
    }
    fn key(&self) -> String {
        format!("{PREFIX}{}", self.id)
    }
    fn start(&self) -> String {
        "abs.html".to_string()
    }
    fn wanted(&self) -> Option<String> {
        // The paper itself, when there's an HTML version of it
        self.html.then(|| "paper.html".to_string())
    }
    fn web_url(&self, path: &str) -> Option<String> {
        Some(match path {
            "paper.html" => format!("https://arxiv.org/html/{}", self.id),
            _ => format!("https://arxiv.org/abs/{}", self.id),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn papers() {
        assert_eq!(paper_of("2401.04088").as_deref(), Some("2401.04088"));
        assert_eq!(paper_of("arxiv:2401.04088v2").as_deref(), Some("2401.04088v2"));
        assert_eq!(paper_of("https://arxiv.org/abs/2401.04088").as_deref(), Some("2401.04088"));
        assert_eq!(paper_of("https://arxiv.org/pdf/2401.04088v1.pdf").as_deref(), Some("2401.04088v1"));
        assert_eq!(paper_of("https://arxiv.org/html/2401.04088v1/").as_deref(), Some("2401.04088v1"));
        assert_eq!(paper_of("arxiv:hep-th/9901001").as_deref(), Some("hep-th/9901001"));
        assert_eq!(paper_of("README.md"), None);
        assert_eq!(paper_of("https://example.org/abs/2401.04088"), None);
    }
}
