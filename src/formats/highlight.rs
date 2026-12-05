//! The colors of code. Books mark tokens with classes: Pandoc's (Quarto,
//! bookdown) or Pygments' (Sphinx, Jupyter Book). Code without classes
//! (mdBook's: the browser colors it) is highlighted here, with syntect. All
//! map to kinds of tokens (keyword, string, …), whose colors come from the
//! style, so code follows the reader's palette and all books look alike.

use std::sync::OnceLock;

use syntect::parsing::{ParseState, Scope, ScopeStack, SyntaxSet};

use crate::model::{Color, Run, Style};
use crate::style::Token;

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

/// Pandoc's highlighting classes
fn pandoc(style: &mut Style, class: &str) {
    style.token = match class {
        "kw" | "cf" => Some(Token::Keyword),
        "dv" | "bn" | "fl" => Some(Token::Number),
        "dt" | "cn" | "at" => Some(Token::Constant),
        "ch" | "st" | "vs" | "ss" | "sc" => Some(Token::String),
        "co" | "do" | "an" | "cv" | "in" | "wa" => Some(Token::Comment),
        "fu" | "im" | "pp" => Some(Token::Function),
        "va" => Some(Token::Variable),
        "bu" | "ex" => Some(Token::Builtin),
        "al" | "er" => Some(Token::Error),
        "op" => Some(Token::Operator),
        _ => style.token,
    }
}

/// Pygments' short classes: `k*` keywords, `n*` names, `s*` strings, `m*`
/// numbers, `c*` comments, `o*` operators, `g*` generic (diffs, prompts)
fn pygments(style: &mut Style, class: &str) {
    let c = |n| Some(Color::Ansi(n));
    let token = match class {
        "k" | "kc" | "kd" | "kn" | "kp" | "kr" | "kt" | "ow" => Token::Keyword,
        "nb" | "bp" => Token::Builtin,
        "nv" | "vc" | "vg" | "vi" | "vm" | "ni" | "py" => Token::Variable,
        "nf" | "fm" | "nc" | "nn" | "nd" | "ne" | "nt" => Token::Function,
        "na" => Token::Constant,
        "m" | "mi" | "mf" | "mh" | "mo" | "mb" | "il" => Token::Number,
        "err" | "gr" | "gt" => Token::Error,
        "o" => Token::Operator,
        // Generic tokens (prompts, diffs) keep their own look
        "gp" => return style.dim = true,
        "gh" | "gu" => return style.bold = true,
        "gi" => return style.fg = c(2),
        "gd" => return style.fg = c(1),
        s if s.starts_with('s') && s.len() <= 2 => Token::String,
        s if s.starts_with('c') && s.len() <= 2 => Token::Comment,
        _ => return,
    };
    style.token = Some(token);
}

static SYNTAXES: OnceLock<SyntaxSet> = OnceLock::new();

/// syntect's name for a language as books write it (`sh` is `bash`)
fn token_of(lang: &str) -> &str {
    match lang {
        "sh" | "shell" | "zsh" | "console" => "bash",
        "py" | "python3" => "python",
        "javascript" => "js",
        l => l,
    }
}

/// Whether a class names a language: syntect knows it, or it's one of a
/// few it doesn't (for code block labels)
pub fn is_known_language(lang: &str) -> bool {
    // Not in syntect's default set by this name
    const EXTRA: &[&str] = &[
        "r",             // R: syntect's default set uses "R" as the name token
        "julia",         // not in syntect's defaults
        "shell-session", // fenced-code-blocks style for interactive sessions
        "make",          // may not be in syntect's default set
        "makefile",
        "awk",
        "diff",
        "dockerfile",
        "nginx",
    ];
    if EXTRA.contains(&lang) {
        return true;
    }
    let set = SYNTAXES.get_or_init(SyntaxSet::load_defaults_newlines);
    set.find_syntax_by_token(token_of(lang)).is_some()
}

/// Highlight the lines of a code block in `lang`; `None` when syntect
/// doesn't know the language
pub fn syntect(lang: &str, lines: &[String]) -> Option<Vec<Vec<Run>>> {
    let set = SYNTAXES.get_or_init(SyntaxSet::load_defaults_newlines);
    let syntax = set.find_syntax_by_token(token_of(lang))?;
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
    let mut style = Style::default();
    let mut tok = |t| style.token = Some(t);
    for scope in scopes.iter().rev() {
        let name = scope.build_string();
        let is = |p: &str| name == p || name.starts_with(&format!("{p}."));
        if is("comment") {
            tok(Token::Comment);
        } else if is("string") || is("constant.character") {
            tok(Token::String);
        } else if is("constant.numeric") {
            tok(Token::Number);
        } else if is("constant.language") || is("entity.other.attribute-name") {
            tok(Token::Constant);
        } else if is("keyword.operator") || is("punctuation") {
            continue;
        } else if is("keyword") || is("storage") {
            tok(Token::Keyword);
        } else if is("entity.name.function")
            || is("support.function")
            || is("variable.function")
            || is("support.macro")
            || is("entity.name.macro")
            || is("entity.name.tag")
        {
            tok(Token::Function);
        } else if is("entity.name.type") || is("support.type") || is("entity.name.class") {
            tok(Token::Type);
        } else if is("variable.language") {
            tok(Token::Variable);
        } else if is("invalid") {
            // Red, but not bold like errors
            style.fg = Some(Color::Ansi(1));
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
        assert_eq!(s.token, Some(Token::Keyword));
        let mut s = Style::default();
        apply(Highlighting::Pygments, &mut s, "s1");
        assert_eq!(s.token, Some(Token::String));
        let mut s = Style::default();
        apply(Highlighting::Pygments, &mut s, "c1");
        assert_eq!(s.token, Some(Token::Comment));
        let mut s = Style::default();
        apply(Highlighting::Pygments, &mut s, "n");
        assert_eq!(s, Style::default());
    }

    #[test]
    fn maps_pandoc() {
        let mut s = Style::default();
        apply(Highlighting::Pandoc, &mut s, "kw");
        assert_eq!(s.token, Some(Token::Keyword));
        let mut s = Style::default();
        apply(Highlighting::None, &mut s, "kw");
        assert_eq!(s, Style::default());
    }

    #[test]
    fn highlights_rust() {
        let lines = syntect("rust", &["let answer = 42; // the answer".to_string()]).unwrap();
        let find = |t: &str| lines[0].iter().find(|r| r.text.contains(t)).unwrap().style;
        assert_eq!(find("let").token, Some(Token::Keyword));
        assert_eq!(find("42").token, Some(Token::Number));
        assert_eq!(find("the answer").token, Some(Token::Comment));
        assert!(syntect("no-such-language", &[]).is_none());
    }
}
