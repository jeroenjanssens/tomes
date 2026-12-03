//! Color schemes: the 16 colors, the text, and the background that tomes
//! uses with `colors = "scheme"`. The 29 schemes of quarto-term are built in
//! (`assets/schemes/`, copied by `scripts/sync-schemes.sh`); yours go in
//! `schemes/` next to `config.toml`, as CSS (`--term-fg`, `--term-bg`,
//! `--term-0` … `--term-15`) or TOML (`fg`, `bg`, `colors = [16 colors]`).

use std::path::PathBuf;

use serde::Deserialize;

use crate::model::{Color, Palette};

macro_rules! built_in {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!("../assets/schemes/", $name, ".css")))),*]
    };
}

/// The schemes that come with tomes, by name
const BUILT_IN: &[(&str, &str)] = built_in![
    "ayu-dark",
    "ayu-light",
    "campbell",
    "catppuccin-frappe",
    "catppuccin-latte",
    "catppuccin-macchiato",
    "catppuccin-mocha",
    "dracula",
    "everforest-dark",
    "everforest-light",
    "github-dark",
    "github-light",
    "gruvbox-dark",
    "gruvbox-light",
    "iterm2",
    "kanagawa",
    "material-ocean",
    "material-palenight",
    "monokai",
    "night-owl",
    "nightfox",
    "nord",
    "one-dark",
    "rose-pine",
    "rose-pine-dawn",
    "solarized-dark",
    "solarized-light",
    "tokyo-night",
    "ubuntu",
];

pub const DEFAULT_DARK: &str = "github-dark";
pub const DEFAULT_LIGHT: &str = "github-light";

#[derive(Clone, Debug)]
pub struct Scheme {
    pub name: String,
    pub palette: Palette,
    /// From your `schemes/` directory (it replaces a built-in one of the same name)
    pub yours: bool,
}

impl Scheme {
    pub fn dark(&self) -> bool {
        self.palette.is_dark()
    }
}

/// Where your own schemes go
pub fn user_dir() -> Option<PathBuf> {
    crate::config::config_path().and_then(|p| p.parent().map(|d| d.join("schemes")))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TomlScheme {
    fg: String,
    bg: String,
    colors: Vec<String>,
}

fn rgb(s: &str) -> Option<(u8, u8, u8)> {
    match crate::formats::css::parse_hex(s.trim())? {
        Color::Rgb(r, g, b) => Some((r, g, b)),
        Color::Indexed(i) => Some(crate::formats::css::xterm_rgb(i)),
        _ => None,
    }
}

/// A scheme in TOML
pub fn parse_toml(text: &str) -> Result<Palette, String> {
    let t: TomlScheme = toml::from_str(text).map_err(|e| e.message().to_string())?;
    if t.colors.len() != 16 {
        return Err(format!("`colors` needs 16 colors, not {}", t.colors.len()));
    }
    let mut p = Palette { colors: [(0, 0, 0); 16], fg: (0, 0, 0), bg: (0, 0, 0) };
    p.fg = rgb(&t.fg).ok_or_else(|| format!("`fg`: {:?} isn't a color like \"#d8dee9\"", t.fg))?;
    p.bg = rgb(&t.bg).ok_or_else(|| format!("`bg`: {:?} isn't a color like \"#2e3440\"", t.bg))?;
    for (i, c) in t.colors.iter().enumerate() {
        p.colors[i] = rgb(c).ok_or_else(|| format!("`colors[{i}]`: {c:?} isn't a color"))?;
    }
    Ok(p)
}

/// A scheme in quarto-term's CSS
pub fn parse_css(text: &str) -> Result<Palette, String> {
    crate::formats::quarto::parse_palettes(text)
        .into_iter()
        .next()
        .ok_or_else(|| "no --term-fg, --term-bg, and --term-0 … --term-15".to_string())
}

/// Your schemes, and what's wrong with the ones that don't parse
fn user_schemes() -> (Vec<Scheme>, Vec<String>) {
    match user_dir() {
        Some(dir) => schemes_in(&dir),
        None => (Vec::new(), Vec::new()),
    }
}

fn schemes_in(dir: &std::path::Path) -> (Vec<Scheme>, Vec<String>) {
    let mut out = Vec::new();
    let mut errors = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else { return (out, errors) };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        let (Some(name), Some(ext)) = (path.file_stem(), path.extension()) else { continue };
        let parse = match ext.to_str() {
            Some("css") => parse_css,
            Some("toml") => parse_toml,
            _ => continue,
        };
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        match parse(&text) {
            Ok(palette) => out.push(Scheme { name: name.to_string_lossy().to_string(), palette, yours: true }),
            Err(e) => errors.push(format!("{}: {e}", path.display())),
        }
    }
    (out, errors)
}

/// Every scheme, by name; yours replace built-in ones of the same name
pub fn all() -> Vec<Scheme> {
    with(user_schemes().0)
}

fn with(yours: Vec<Scheme>) -> Vec<Scheme> {
    let mut schemes: Vec<Scheme> = BUILT_IN
        .iter()
        .filter_map(|(name, css)| {
            parse_css(css).ok().map(|palette| Scheme { name: name.to_string(), palette, yours: false })
        })
        .collect();
    for s in yours {
        match schemes.iter_mut().find(|b| b.name == s.name) {
            Some(b) => *b = s,
            None => schemes.push(s),
        }
    }
    schemes.sort_by(|a, b| a.name.cmp(&b.name));
    schemes
}

/// What's wrong with your schemes (for `tomes config --check`)
pub fn warnings() -> Vec<String> {
    user_schemes().1
}

pub fn get(name: &str) -> Option<Scheme> {
    all().into_iter().find(|s| s.name == name)
}

/// A scheme's palette, or the default one for dark or light
pub fn palette_or_default(name: Option<&str>, dark: bool) -> (String, Palette) {
    if let Some(s) = name.and_then(get) {
        return (s.name, s.palette);
    }
    let name = if dark { DEFAULT_DARK } else { DEFAULT_LIGHT };
    let s = get(name).expect("the default schemes are built in");
    (s.name, s.palette)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_29_parse_and_are_dark_or_light() {
        let light = [
            "ayu-light",
            "catppuccin-latte",
            "everforest-light",
            "github-light",
            "gruvbox-light",
            "rose-pine-dawn",
            "solarized-light",
        ];
        assert_eq!(BUILT_IN.len(), 29);
        for (name, css) in BUILT_IN {
            let p = parse_css(css).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(!p.is_dark(), light.contains(name), "{name}");
            // All 16 colors are set
            assert!(p.colors.iter().filter(|c| **c != (0, 0, 0)).count() >= 14, "{name}");
        }
        assert_eq!(BUILT_IN.iter().filter(|(n, _)| light.contains(n)).count(), 7);
    }

    #[test]
    fn every_file_is_built_in() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/schemes");
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let name = e.path().file_stem().unwrap().to_string_lossy().to_string();
            assert!(BUILT_IN.iter().any(|(n, _)| *n == name), "{name} isn't in BUILT_IN");
        }
    }

    #[test]
    fn yours_replace_built_in_ones() {
        let dir = std::env::temp_dir().join(format!("tomes-schemes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let css = BUILT_IN.iter().find(|(n, _)| *n == "github-light").unwrap().1;
        std::fs::write(dir.join("nord.css"), css).unwrap();
        std::fs::write(
            dir.join("mine.toml"),
            "fg = \"#000000\"\nbg = \"#ffffff\"\ncolors = [\"#111111\", \"#222222\", \"#333333\", \"#444444\", \"#555555\", \"#666666\", \"#777777\", \"#888888\", \"#999999\", \"#aaaaaa\", \"#bbbbbb\", \"#cccccc\", \"#dddddd\", \"#eeeeee\", \"#123456\", \"#654321\"]\n",
        )
        .unwrap();
        std::fs::write(dir.join("broken.toml"), "fg = 1").unwrap();
        let (yours, errors) = schemes_in(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(errors.len(), 1, "{errors:?}");
        let all = with(yours);
        assert_eq!(all.len(), 30);
        let nord = all.iter().find(|s| s.name == "nord").unwrap();
        assert!(nord.yours && !nord.dark());
        let mine = all.iter().find(|s| s.name == "mine").unwrap();
        assert_eq!(mine.palette.colors[14], (0x12, 0x34, 0x56));
    }

    #[test]
    fn toml_schemes() {
        let p = parse_toml(
            r##"fg = "#d8dee9"
bg = "#2e3440"
colors = ["#3b4252", "#bf616a", "#a3be8c", "#ebcb8b", "#81a1c1", "#b48ead", "#88c0d0", "#e5e9f0",
          "#4c566a", "#bf616a", "#a3be8c", "#ebcb8b", "#81a1c1", "#b48ead", "#8fbcbb", "#eceff4"]"##,
        )
        .unwrap();
        assert_eq!(p.colors[4], (0x81, 0xa1, 0xc1));
        assert!(p.is_dark());
        assert!(parse_toml("fg = \"#fff\"\nbg = \"#000\"\ncolors = [\"#111\"]").unwrap_err().contains("16"));
    }
}
