//! A command's `--help` as a page: `tomes help rg`. The command runs with
//! `--help` (or `-h` when that says nothing), without input and for 5
//! seconds at most. Lines like `Options:` are headings, options with what
//! they do a list of terms, the rest paragraphs and examples.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::model::build::PageBuilder;
use crate::model::{Block, Run, Style};
use crate::source::Source;

/// Locations like `help:rg`
pub const PREFIX: &str = "help:";

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// What `cmd flag` prints (both streams), within 5 seconds
fn run(cmd: &str, flag: &str) -> Option<String> {
    let mut child = Command::new(cmd)
        .arg(flag)
        .env("NO_COLOR", "1")
        .env("COLUMNS", "100")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    let mut out = child.stdout.take()?;
    let mut err = child.stderr.take()?;
    let reader = std::thread::spawn(move || {
        let mut a = Vec::new();
        let mut b = Vec::new();
        let _ = out.read_to_end(&mut a);
        let _ = err.read_to_end(&mut b);
        (a, b)
    });
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() < Duration::from_secs(5) => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                break;
            }
        }
    }
    let (a, b) = reader.join().ok()?;
    let text = if a.iter().any(|c| !c.is_ascii_whitespace()) { a } else { b };
    // Without the backspaces some tools use for bold
    let text = String::from_utf8_lossy(&text).to_string();
    let bs = regex::Regex::new(r".\x08").expect("a regex");
    let ansi = regex::Regex::new(r"\x1b\[[0-9;]*[A-Za-z]").expect("a regex");
    let text = ansi.replace_all(&bs.replace_all(&text, ""), "").to_string();
    (!text.trim().is_empty()).then_some(text)
}

/// The help of a command: `--help`, or `-h`
pub fn help_of(cmd: &str) -> Option<String> {
    if cmd.is_empty() || cmd.contains(['/', ' ']) && !std::path::Path::new(cmd).exists() {
        return None;
    }
    run(cmd, "--help").filter(|t| t.lines().count() > 1).or_else(|| run(cmd, "-h"))
}

/// Help text as HTML
pub fn to_html(text: &str, cmd: &str) -> String {
    let heading = regex::Regex::new(r"^([A-Z][A-Za-z0-9 /_-]{0,40}):\s*$").expect("a regex");
    let caps = regex::Regex::new(r"^[A-Z][A-Z0-9 _-]{2,40}$").expect("a regex");
    // `  -n, --lines <N>    What it does`
    let option = regex::Regex::new(r"^\s{0,8}(-{1,2}[^\s].*?)(\s{2,}|\t)(\S.*)$").expect("a regex");
    let alone = regex::Regex::new(r"^\s{0,8}(-{1,2}[^\s].*)$").expect("a regex");
    // `  run      Run a command` (a subcommand)
    let command = regex::Regex::new(r"^\s{1,8}([a-z][\w.:-]*(?:, [a-z][\w.:-]*)*)\s{2,}(\S.*)$").expect("a regex");
    let mut body = String::new();
    let mut para: Vec<String> = Vec::new();
    let mut list = false;
    let lines: Vec<&str> = text.lines().collect();
    let flush = |body: &mut String, para: &mut Vec<String>| {
        if para.is_empty() {
            return;
        }
        // Indented, or with a `$`: an example, as it is
        let code = para.iter().all(|l| l.starts_with("  "))
            || para.iter().any(|l| l.trim_start().starts_with("$ "))
            || para[0].to_lowercase().starts_with("usage:");
        if code {
            let indent = para.iter().map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
            let lines: Vec<String> = para.iter().map(|l| escape(l.get(indent..).unwrap_or(l))).collect();
            body.push_str(&format!("<pre><code>{}</code></pre>\n", lines.join("\n")));
        } else {
            body.push_str(&format!(
                "<p>{}</p>\n",
                escape(&para.iter().map(|l| l.trim()).collect::<Vec<_>>().join(" "))
            ));
        }
        para.clear();
    };
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i].trim_end();
        let close_list = |body: &mut String, list: &mut bool| {
            if *list {
                body.push_str("</dl>\n");
                *list = false;
            }
        };
        if l.trim().is_empty() {
            flush(&mut body, &mut para);
            i += 1;
            continue;
        }
        let head = heading.captures(l).map(|c| c[1].to_string()).or_else(|| caps.is_match(l).then(|| l.to_string()));
        if let Some(h) = head {
            flush(&mut body, &mut para);
            close_list(&mut body, &mut list);
            body.push_str(&format!("<h2>{}</h2>\n", escape(h.trim())));
            i += 1;
            continue;
        }
        // An option: its names, then what it does (on the line, or on the
        // more indented lines below)
        let opt = option
            .captures(l)
            .map(|c| (c[1].trim().to_string(), Some(c[3].to_string())))
            .or_else(|| alone.captures(l).filter(|_| para.is_empty()).map(|c| (c[1].trim().to_string(), None)))
            .or_else(|| {
                command.captures(l).filter(|_| para.is_empty()).map(|c| (c[1].to_string(), Some(c[2].to_string())))
            });
        if let Some((names, what)) = opt {
            flush(&mut body, &mut para);
            if !list {
                body.push_str("<dl>\n");
                list = true;
            }
            let indent = l.len() - l.trim_start().len();
            let mut desc: Vec<String> = what.into_iter().collect();
            while let Some(next) = lines.get(i + 1) {
                let n_indent = next.len() - next.trim_start().len();
                if next.trim().is_empty() || n_indent <= indent || next.trim_start().starts_with('-') {
                    break;
                }
                desc.push(next.trim().to_string());
                i += 1;
            }
            body.push_str(&format!(
                "<dt><code>{}</code></dt><dd><p>{}</p></dd>\n",
                escape(&names),
                escape(&desc.join(" "))
            ));
            i += 1;
            continue;
        }
        close_list(&mut body, &mut list);
        para.push(l.to_string());
        i += 1;
    }
    flush(&mut body, &mut para);
    if list {
        body.push_str("</dl>\n");
    }
    format!(
        "<html><head><meta name=\"generator\" content=\"tomes man\"><title>{} --help</title></head><body><main class=\"manual-text\">{body}</main></body></html>",
        escape(cmd)
    )
}

/// Help text as a model Page (the model equivalent of `to_html`)
pub fn to_page(text: &str, cmd: &str) -> crate::model::Page {
    let heading = regex::Regex::new(r"^([A-Z][A-Za-z0-9 /_-]{0,40}):\s*$").expect("a regex");
    let caps = regex::Regex::new(r"^[A-Z][A-Z0-9 _-]{2,40}$").expect("a regex");
    let option = regex::Regex::new(r"^\s{0,8}(-{1,2}[^\s].*?)(\s{2,}|\t)(\S.*)$").expect("a regex");
    let alone = regex::Regex::new(r"^\s{0,8}(-{1,2}[^\s].*)$").expect("a regex");
    let command = regex::Regex::new(r"^\s{1,8}([a-z][\w.:-]*(?:, [a-z][\w.:-]*)*)\s{2,}(\S.*)$").expect("a regex");
    let mut pb = PageBuilder::new("index.html").title(format!("{cmd} --help"));
    let mut para: Vec<String> = Vec::new();
    let mut deflist: Vec<(Vec<Run>, Vec<Block>)> = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let flush_para = |pb: &mut PageBuilder, para: &mut Vec<String>| {
        if para.is_empty() {
            return;
        }
        let code = para.iter().all(|l| l.starts_with("  "))
            || para.iter().any(|l| l.trim_start().starts_with("$ "))
            || para[0].to_lowercase().starts_with("usage:");
        if code {
            let indent = para.iter().map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
            let lines: Vec<Vec<Run>> = para.iter().map(|l| vec![Run::plain(l.get(indent..).unwrap_or(l))]).collect();
            *pb = std::mem::replace(pb, PageBuilder::new("")).code_block(None, lines);
        } else {
            let text = para.iter().map(|l| l.trim()).collect::<Vec<_>>().join(" ");
            *pb = std::mem::replace(pb, PageBuilder::new("")).p(text);
        }
        para.clear();
    };
    let flush_deflist = |pb: &mut PageBuilder, deflist: &mut Vec<(Vec<Run>, Vec<Block>)>| {
        if !deflist.is_empty() {
            *pb = std::mem::replace(pb, PageBuilder::new("")).push(Block::DefList(std::mem::take(deflist)));
        }
    };
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i].trim_end();
        if l.trim().is_empty() {
            flush_para(&mut pb, &mut para);
            i += 1;
            continue;
        }
        let head = heading.captures(l).map(|c| c[1].to_string()).or_else(|| caps.is_match(l).then(|| l.to_string()));
        if let Some(h) = head {
            flush_para(&mut pb, &mut para);
            flush_deflist(&mut pb, &mut deflist);
            pb = pb.h(2, h.trim());
            i += 1;
            continue;
        }
        let opt = option
            .captures(l)
            .map(|c| (c[1].trim().to_string(), Some(c[3].to_string())))
            .or_else(|| alone.captures(l).filter(|_| para.is_empty()).map(|c| (c[1].trim().to_string(), None)))
            .or_else(|| {
                command.captures(l).filter(|_| para.is_empty()).map(|c| (c[1].to_string(), Some(c[2].to_string())))
            });
        if let Some((names, what)) = opt {
            flush_para(&mut pb, &mut para);
            let indent = l.len() - l.trim_start().len();
            let mut desc: Vec<String> = what.into_iter().collect();
            while let Some(next) = lines.get(i + 1) {
                let n_indent = next.len() - next.trim_start().len();
                if next.trim().is_empty() || n_indent <= indent || next.trim_start().starts_with('-') {
                    break;
                }
                desc.push(next.trim().to_string());
                i += 1;
            }
            let key = vec![Run { text: names, style: Style { code: true, ..Default::default() }, link: None }];
            let val_text = desc.join(" ");
            let val_block = if val_text.is_empty() { None } else { Some(Block::Para(vec![Run::plain(val_text)])) };
            deflist.push((key, val_block.into_iter().collect()));
            i += 1;
            continue;
        }
        flush_deflist(&mut pb, &mut deflist);
        para.push(l.to_string());
        i += 1;
    }
    flush_para(&mut pb, &mut para);
    flush_deflist(&mut pb, &mut deflist);
    pb.build()
}

/// A command's help, as a book of one page
pub struct HelpSource {
    cmd: String,
    html: String,
    text: String,
}

impl HelpSource {
    pub fn new(cmd: &str) -> anyhow::Result<Self> {
        let cmd = cmd.trim();
        let text = help_of(cmd)
            .ok_or_else(|| anyhow::anyhow!("{cmd}: no help (it isn't a command here, or it says nothing to --help)"))?;
        let html = to_html(&text, cmd);
        Ok(HelpSource { cmd: cmd.to_string(), html, text })
    }
}

impl Source for HelpSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        (path == "index.html").then(|| self.html.clone().into_bytes())
    }
    fn page(&self, path: &str) -> Option<crate::model::Page> {
        (path == "index.html").then(|| to_page(&self.text, &self.cmd))
    }
    fn key(&self) -> String {
        format!("{PREFIX}{}", self.cmd)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_as_html() {
        let text = "Usage: hello [OPTIONS] NAME\n\nSay hello to NAME.\n\nOptions:\n  -n, --count <N>   How often\n                    (at least once)\n  -q, --quiet       Say nothing\n\nEXAMPLES\n  $ hello -n 2 you\n";
        let html = to_html(text, "hello");
        assert!(html.contains("<h2>Options</h2>"), "{html}");
        assert!(
            html.contains("<dt><code>-n, --count &lt;N&gt;</code></dt><dd><p>How often (at least once)</p></dd>"),
            "{html}"
        );
        assert!(html.contains("<dt><code>-q, --quiet</code></dt>"), "{html}");
        assert!(html.contains("<h2>EXAMPLES</h2>"));
        assert!(html.contains("<pre><code>$ hello -n 2 you</code></pre>"), "{html}");
        assert!(html.contains("<pre><code>Usage: hello [OPTIONS] NAME</code></pre>"), "{html}");
    }
}
