//! The colors of code. Books mark tokens with classes: Pandoc's (Quarto,
//! bookdown) or Pygments' (Sphinx, Jupyter Book). Both map to the 16
//! terminal colors, so code follows the reader's palette and all books look
//! alike.

use crate::model::{Color, Style};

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
}
