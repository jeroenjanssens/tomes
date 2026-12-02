//! Inline CSS: colors (also xterm's 256), bold, italics, underline, alignment.

use crate::model::{Align, Color, Style};

pub fn align_of(css: &str) -> Align {
    let css = css.to_ascii_lowercase();
    if css.contains("text-align: right") || css.contains("text-align:right") {
        Align::Right
    } else if css.contains("text-align: center") || css.contains("text-align:center") {
        Align::Center
    } else {
        Align::Left
    }
}

pub fn apply_css(style: &mut Style, css: &str) {
    for decl in css.split(';') {
        let Some((k, v)) = decl.split_once(':') else { continue };
        let k = k.trim().to_ascii_lowercase();
        let v = v.trim();
        match k.as_str() {
            "color" => {
                if let Some(c) = parse_color(v) {
                    style.fg = Some(c);
                }
            }
            "background" | "background-color" => {
                if let Some(c) = parse_color(v) {
                    style.bg = Some(c);
                }
            }
            "font-weight" => style.bold = v == "bold" || v == "bolder" || v.parse::<u32>().is_ok_and(|w| w >= 600),
            "font-style" => style.italic = v == "italic" || v == "oblique",
            "text-decoration" | "text-decoration-line" => {
                if v.contains("underline") {
                    style.underline = true;
                }
                if v.contains("line-through") {
                    style.strike = true;
                }
            }
            "opacity" if v.parse::<f32>().is_ok_and(|o| o < 0.8) => {
                style.dim = true;
            }
            _ => {}
        }
    }
}

pub fn parse_color(v: &str) -> Option<Color> {
    let v = v.trim();
    if let Some(inner) = v.strip_prefix("var(") {
        let name = inner.trim_end_matches(')').split(',').next()?.trim();
        let name = name.strip_prefix("--term-")?;
        return match name {
            "fg" => Some(Color::TermFg),
            "bg" => Some(Color::TermBg),
            n => {
                let i: u16 = n.parse().ok()?;
                if i < 16 {
                    Some(Color::Ansi(i as u8))
                } else if i < 256 {
                    Some(Color::Indexed(i as u8))
                } else {
                    None
                }
            }
        };
    }
    if v.starts_with('#') {
        return parse_hex(v);
    }
    if let Some(inner) = v.strip_prefix("rgb(").or_else(|| v.strip_prefix("rgba(")) {
        let nums: Vec<u8> = inner
            .trim_end_matches(')')
            .split(',')
            .take(3)
            .filter_map(|n| n.trim().parse::<f32>().ok().map(|f| f.clamp(0.0, 255.0) as u8))
            .collect();
        if nums.len() == 3 {
            return Some(Color::Rgb(nums[0], nums[1], nums[2]));
        }
    }
    None
}

pub fn parse_hex(v: &str) -> Option<Color> {
    let h = v.trim_start_matches('#');
    let (r, g, b) = match h.len() {
        3 => {
            let p = |i: usize| u8::from_str_radix(&h[i..i + 1], 16).ok().map(|x| x * 17);
            (p(0)?, p(1)?, p(2)?)
        }
        6 | 8 => {
            let p = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
            (p(0)?, p(2)?, p(4)?)
        }
        _ => return None,
    };
    Some(match xterm_index(r, g, b) {
        Some(i) => Color::Indexed(i),
        None => Color::Rgb(r, g, b),
    })
}

const CUBE: [u8; 6] = [0, 95, 135, 175, 215, 255];

/// The xterm-256 index (16–255) of an exact color
pub fn xterm_index(r: u8, g: u8, b: u8) -> Option<u8> {
    let pos = |v: u8| CUBE.iter().position(|&c| c == v);
    if let (Some(ri), Some(gi), Some(bi)) = (pos(r), pos(g), pos(b)) {
        return Some(16 + 36 * ri as u8 + 6 * gi as u8 + bi as u8);
    }
    if r == g && g == b && r >= 8 && (r - 8).is_multiple_of(10) && (r - 8) / 10 < 24 {
        return Some(232 + (r - 8) / 10);
    }
    None
}

pub fn xterm_rgb(i: u8) -> (u8, u8, u8) {
    match i {
        0..=15 => {
            const BASIC: [(u8, u8, u8); 16] = [
                (0, 0, 0),
                (205, 0, 0),
                (0, 205, 0),
                (205, 205, 0),
                (0, 0, 238),
                (205, 0, 205),
                (0, 205, 205),
                (229, 229, 229),
                (127, 127, 127),
                (255, 0, 0),
                (0, 255, 0),
                (255, 255, 0),
                (92, 92, 255),
                (255, 0, 255),
                (0, 255, 255),
                (255, 255, 255),
            ];
            BASIC[i as usize]
        }
        16..=231 => {
            let i = i - 16;
            (CUBE[(i / 36) as usize], CUBE[((i % 36) / 6) as usize], CUBE[(i % 6) as usize])
        }
        _ => {
            let l = 8 + 10 * (i - 232);
            (l, l, l)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_colors() {
        assert_eq!(parse_color("var(--term-2)"), Some(Color::Ansi(2)));
        assert_eq!(parse_color("var(--term-bg, #000)"), Some(Color::TermBg));
        assert_eq!(parse_color("#5f87af"), Some(Color::Indexed(67)));
        assert_eq!(parse_color("#080808"), Some(Color::Indexed(232)));
        assert_eq!(parse_color("#123456"), Some(Color::Rgb(0x12, 0x34, 0x56)));
    }
}
