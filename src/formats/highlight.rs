//! The colors of code. Books mark tokens with classes: Pandoc's (Quarto,
//! bookdown) or Pygments' (Sphinx, Jupyter Book). Code without classes
//! (mdBook's: the browser colors it) is highlighted here, with syntect. All
//! map to the 16 terminal colors, so code follows the reader's palette and
//! all books look alike.

use std::sync::OnceLock;

use syntect::parsing::{ParseState, Scope, ScopeStack, SyntaxSet};

use crate::model::{Color, Run, Style};

/// How a format marks the tokens of code
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Highlighting {
    Pandoc,
    Pygments,
    /// No classes: the browser colors the code (mdBook)
    None,
}

pub fn apply(h: Highlighting, style: &mut Style, class: &str) {
    match h {
        Highlighting::Pandoc => pandoc(style, class),
        Highlighting::Pygments => pygments(style, class),
        Highlighting::None => {}
    }
}

/// Pandoc's highlighting classes, mapped to the 16 terminal colors so code
/// follows the reader's palette
fn pandoc(style: &mut Style, class: &str) {
    let c = |n| Some(Color::Ansi(n));
    match class {
        "kw" | "cf" => {
            style.fg = c(4);
            style.bold = true;
        }
        "dt" | "dv" | "bn" | "fl" | "cn" | "at" => style.fg = c(3),
        "ch" | "st" | "vs" | "ss" | "sc" => style.fg = c(2),
        "co" | "do" | "an" | "cv" | "in" | "wa" => {
            style.fg = c(8);
            style.italic = true;
        }
        "fu" | "im" | "pp" => style.fg = c(5),
        "va" | "bu" | "ex" => style.fg = c(6),
        "al" | "er" => {
            style.fg = c(1);
            style.bold = true;
        }
        _ => {}
    }
}

/// Pygments' short classes: `k*` keywords, `n*` names, `s*` strings, `m*`
/// numbers, `c*` comments, `o*` operators, `g*` generic (diffs, prompts)
fn pygments(style: &mut Style, class: &str) {
    let c = |n| Some(Color::Ansi(n));
    match class {
        "k" | "kc" | "kd" | "kn" | "kp" | "kr" | "kt" | "ow" => {
            style.fg = c(4);
            style.bold = true;
        }
        "nb" | "bp" | "nv" | "vc" | "vg" | "vi" | "vm" | "ni" | "py" => style.fg = c(6),
        "nf" | "fm" | "nc" | "nn" | "nd" | "ne" | "nt" => style.fg = c(5),
        "na" | "m" | "mi" | "mf" | "mh" | "mo" | "mb" | "il" => style.fg = c(3),
        "err" | "gr" | "gt" => {
            style.fg = c(1);
            style.bold = true;
        }
        "gp" => style.dim = true,
        "gh" | "gu" => style.bold = true,
        "gi" => style.fg = c(2),
        "gd" => style.fg = c(1),
        s if s.starts_with('s') && s.len() <= 2 => style.fg = c(2),
        s if s.starts_with('c') && s.len() <= 2 => {
            style.fg = c(8);
            style.italic = true;
        }
        _ => {}
    }
}

static SYNTAXES: OnceLock<SyntaxSet> = OnceLock::new();

/// Highlight the lines of a code block in `lang`; `None` when syntect
/// doesn't know the language
pub fn syntect(lang: &str, lines: &[String]) -> Option<Vec<Vec<Run>>> {
    let set = SYNTAXES.get_or_init(SyntaxSet::load_defaults_newlines);
    let token = match lang {
        "sh" | "shell" | "zsh" | "console" => "bash",
        "py" | "python3" => "python",
        "js" | "javascript" => "js",
        l => l,
    };
    let syntax = set.find_syntax_by_token(token)?;
    let mut state = ParseState::new(syntax);
    let mut stack = ScopeStack::new();
    let mut out = Vec::new();
    for line in lines {
        let text = format!("{line}\n");
        let Ok(ops) = state.parse_line(&text, set) else { return None };
        let mut runs = Vec::new();
        let mut pos = 0;
        for (at, op) in ops {
            if at > pos {
                push(&mut runs, &text[pos..at], &stack);
                pos = at;
            }
            if stack.apply(&op).is_err() {
                return None;
            }
        }
        push(&mut runs, &text[pos..], &stack);
        out.push(runs);
    }
    Some(out)
}

fn push(runs: &mut Vec<Run>, text: &str, stack: &ScopeStack) {
    let text = text.trim_end_matches('\n');
    if text.is_empty() {
        return;
    }
    let style = scope_style(stack.as_slice());
    match runs.last_mut() {
        Some(r) if r.style == style => r.text.push_str(text),
        _ => runs.push(Run::styled(text, style)),
    }
}

/// The innermost scope that means something decides
fn scope_style(scopes: &[Scope]) -> Style {
    let c = |n| Some(Color::Ansi(n));
    let mut style = Style::default();
    for scope in scopes.iter().rev() {
        let name = scope.build_string();
        let is = |p: &str| name == p || name.starts_with(&format!("{p}."));
        if is("comment") {
            style.fg = c(8);
            style.italic = true;
        } else if is("string") || is("constant.character") {
            style.fg = c(2);
        } else if is("constant.numeric") || is("constant.language") || is("entity.other.attribute-name") {
            style.fg = c(3);
        } else if is("keyword.operator") || is("punctuation") {
            continue;
        } else if is("keyword") || is("storage") {
            style.fg = c(4);
            style.bold = true;
        } else if is("entity.name.function")
            || is("support.function")
            || is("variable.function")
            || is("support.macro")
            || is("entity.name.macro")
            || is("entity.name.tag")
        {
            style.fg = c(5);
        } else if is("entity.name.type") || is("support.type") || is("entity.name.class") || is("variable.language") {
            style.fg = c(6);
        } else if is("invalid") {
            style.fg = c(1);
        } else {
            continue;
        }
        break;
    }
    style
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_pygments() {
        let mut s = Style::default();
        apply(Highlighting::Pygments, &mut s, "k");
        assert_eq!(s.fg, Some(Color::Ansi(4)));
        let mut s = Style::default();
        apply(Highlighting::Pygments, &mut s, "s1");
        assert_eq!(s.fg, Some(Color::Ansi(2)));
        let mut s = Style::default();
        apply(Highlighting::Pygments, &mut s, "c1");
        assert!(s.italic);
        let mut s = Style::default();
        apply(Highlighting::Pygments, &mut s, "n");
        assert_eq!(s, Style::default());
    }

    #[test]
    fn maps_pandoc() {
        let mut s = Style::default();
        apply(Highlighting::Pandoc, &mut s, "kw");
        assert_eq!(s.fg, Some(Color::Ansi(4)));
        let mut s = Style::default();
        apply(Highlighting::None, &mut s, "kw");
        assert_eq!(s, Style::default());
    }

    #[test]
    fn highlights_rust() {
        let lines = syntect("rust", &["let answer = 42; // the answer".to_string()]).unwrap();
        let find = |t: &str| lines[0].iter().find(|r| r.text.contains(t)).unwrap().style;
        assert!(find("let").bold);
        assert_eq!(find("42").fg, Some(Color::Ansi(3)));
        assert!(find("the answer").italic);
        assert!(syntect("no-such-language", &[]).is_none());
    }
}
