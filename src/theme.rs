//! Color modes: the terminal's own palette (default), the book's palette, or
//! a color scheme, in light or dark mode. Layout stores semantic roles; the theme turns them
//! into terminal styles at draw time, so switching modes is instant.

use ratatui::style::{Color as TColor, Modifier, Style as TStyle};
use serde::{Deserialize, Serialize};

use crate::formats::css::xterm_rgb;
use crate::model::{Color, Palette, Style};
use crate::style::{ColorSpec, Element, Props, StyleSheet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorMode {
    Terminal,
    Book,
    Scheme,
}

/// What a piece of text is, for picking its color
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Text,
    Heading(u8),
    HeadingRule(u8),
    Quote,
    /// The bar and title of a callout; the kind is an index (see `callout_kind`)
    CalloutBar(u8),
    CalloutTitle(u8),
    Prompt,
    Marker,
    /// Background of code and terminal blocks
    CodeBg,
    Caption,
    Dim,
    Rule,
    TableBorder,
    TableHeader,
    /// A bullet; a list number is `ListNumber`
    ListMarker,
    ListNumber,
    Placeholder,
    Button,
    Math,
    /// The background of terminal sessions (`CodeBg` is for code)
    TermBg,
    TableCaption,
    /// The rule above the footnotes, and their labels
    FootnoteRule,
    FootnoteLabel,
    TabsetMarker,
    TabsetTitle,
    /// mdBook's hidden lines, and folded output
    Hidden,
    DefinitionTerm,
    /// The border of a box around an element
    Border(Element),
    /// The author of a comment (not OP)
    CommentAuthor,
    /// The original poster's name
    CommentOp,
    /// Comment metadata (timestamp, score, reply count)
    CommentMeta,
    /// A vertical guide line beside a reply; the u8 is the level (0-7)
    CommentGuide(u8),
    /// The fold marker `[–]` or `[+N]`
    CommentFold,
}

pub fn callout_kind(kind: &str) -> u8 {
    match kind {
        "note" => 0,
        "tip" => 1,
        "warning" => 2,
        "important" => 3,
        "caution" => 4,
        _ => 5,
    }
}

pub const FRAPPE: Palette = Palette {
    colors: [
        (0x51, 0x57, 0x6d),
        (0xe7, 0x82, 0x84),
        (0xa6, 0xd1, 0x89),
        (0xe5, 0xc8, 0x90),
        (0x8c, 0xaa, 0xee),
        (0xf4, 0xb8, 0xe4),
        (0x81, 0xc8, 0xbe),
        (0xb5, 0xbf, 0xe2),
        (0x62, 0x68, 0x80),
        (0xe7, 0x82, 0x84),
        (0xa6, 0xd1, 0x89),
        (0xe5, 0xc8, 0x90),
        (0x8c, 0xaa, 0xee),
        (0xf4, 0xb8, 0xe4),
        (0x81, 0xc8, 0xbe),
        (0xa5, 0xad, 0xce),
    ],
    fg: (0xc6, 0xd0, 0xf5),
    bg: (0x30, 0x34, 0x46),
};

pub const LATTE: Palette = Palette {
    colors: [
        (0x5c, 0x5f, 0x77),
        (0xd2, 0x0f, 0x39),
        (0x40, 0xa0, 0x2b),
        (0xdf, 0x8e, 0x1d),
        (0x1e, 0x66, 0xf5),
        (0xea, 0x76, 0xcb),
        (0x17, 0x92, 0x99),
        (0xac, 0xb0, 0xbe),
        (0x6c, 0x6f, 0x85),
        (0xd2, 0x0f, 0x39),
        (0x40, 0xa0, 0x2b),
        (0xdf, 0x8e, 0x1d),
        (0x1e, 0x66, 0xf5),
        (0xea, 0x76, 0xcb),
        (0x17, 0x92, 0x99),
        (0xbc, 0xc0, 0xcc),
    ],
    fg: (0x4c, 0x4f, 0x69),
    bg: (0xef, 0xf1, 0xf5),
};

#[derive(Clone, Debug)]
pub struct Theme {
    pub mode: ColorMode,
    /// Light or dark: picks the book palette, and the tints in terminal mode
    pub dark: bool,
    pub truecolor: bool,
    pub light_palette: Palette,
    pub dark_palette: Palette,
    /// The schemes for `ColorMode::Scheme`: (name, palette), dark and light
    pub dark_scheme: (String, Palette),
    pub light_scheme: (String, Palette),
    /// Code blocks with a border (or rounded blocks) instead of only a background
    pub code_border: bool,
    /// ... and that border is the block itself, with round corners
    /// (`code_blocks = "rounded"`): thin edges and quarter circles in the
    /// code's background color, no gap
    pub code_rounded: bool,
    /// What every element looks like
    pub sheet: std::sync::Arc<StyleSheet>,
}

fn blend(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

/// Nearest xterm-256 color, for terminals without truecolor
pub fn nearest_256((r, g, b): (u8, u8, u8)) -> u8 {
    let mut best = 16u8;
    let mut dist = u32::MAX;
    for i in 16..=255u8 {
        let (cr, cg, cb) = xterm_rgb(i);
        let d = (cr as i32 - r as i32).pow(2) as u32
            + (cg as i32 - g as i32).pow(2) as u32
            + (cb as i32 - b as i32).pow(2) as u32;
        if d < dist {
            dist = d;
            best = i;
        }
    }
    best
}

impl Theme {
    pub fn new(mode: ColorMode, dark: bool, truecolor: bool, palettes: &[Palette]) -> Self {
        let light_palette = palettes.iter().find(|p| !p.is_dark()).copied().unwrap_or(LATTE);
        let dark_palette = palettes.iter().find(|p| p.is_dark()).copied().unwrap_or(FRAPPE);
        Theme {
            mode,
            dark,
            truecolor,
            light_palette,
            dark_palette,
            dark_scheme: ("frappe".into(), FRAPPE),
            light_scheme: ("latte".into(), LATTE),
            code_border: false,
            code_rounded: false,
            sheet: crate::style::default_arc(),
        }
    }

    /// Terminal colors, dark, and the default style (for tests and the index)
    pub fn default_ref() -> &'static Theme {
        static T: std::sync::OnceLock<Theme> = std::sync::OnceLock::new();
        T.get_or_init(|| Theme::new(ColorMode::Terminal, true, true, &[]))
    }

    /// The book's own palettes (or the defaults)
    pub fn set_palettes(&mut self, palettes: &[Palette]) {
        self.light_palette = palettes.iter().find(|p| !p.is_dark()).copied().unwrap_or(LATTE);
        self.dark_palette = palettes.iter().find(|p| p.is_dark()).copied().unwrap_or(FRAPPE);
    }

    pub fn palette(&self) -> &Palette {
        match (self.mode, self.dark) {
            (ColorMode::Scheme, true) => &self.dark_scheme.1,
            (ColorMode::Scheme, false) => &self.light_scheme.1,
            (_, true) => &self.dark_palette,
            (_, false) => &self.light_palette,
        }
    }

    /// The scheme in use (dark or light)
    pub fn scheme_name(&self) -> &str {
        if self.dark {
            &self.dark_scheme.0
        } else {
            &self.light_scheme.0
        }
    }

    /// Use a scheme for dark or light (whichever it is)
    pub fn set_scheme(&mut self, name: &str, palette: Palette) {
        if palette.is_dark() {
            self.dark_scheme = (name.to_string(), palette);
        } else {
            self.light_scheme = (name.to_string(), palette);
        }
    }

    fn rgb(&self, c: (u8, u8, u8)) -> TColor {
        if self.truecolor {
            TColor::Rgb(c.0, c.1, c.2)
        } else {
            TColor::Indexed(nearest_256(c))
        }
    }

    /// Color `n` (0–15) of the palette in use
    pub fn ansi(&self, n: u8) -> TColor {
        if self.mono() {
            return TColor::Reset;
        }
        match self.mode {
            ColorMode::Terminal => TColor::Indexed(n),
            ColorMode::Book | ColorMode::Scheme => self.rgb(self.palette().colors[n as usize % 16]),
        }
    }

    fn model_color(&self, c: Color) -> TColor {
        match c {
            Color::Ansi(n) => self.ansi(n),
            Color::Indexed(i) if i < 16 => self.ansi(i),
            Color::Indexed(i) => match self.mode {
                ColorMode::Terminal => TColor::Indexed(i),
                ColorMode::Book | ColorMode::Scheme => self.rgb(xterm_rgb(i)),
            },
            Color::Rgb(r, g, b) => self.rgb((r, g, b)),
            Color::TermFg => self.fg(),
            Color::TermBg => self.bg(),
        }
    }

    pub fn fg(&self) -> TColor {
        if self.mono() {
            return TColor::Reset;
        }
        match self.mode {
            ColorMode::Terminal => TColor::Reset,
            ColorMode::Book | ColorMode::Scheme => self.rgb(self.palette().fg),
        }
    }

    pub fn bg(&self) -> TColor {
        if self.mono() {
            return TColor::Reset;
        }
        match self.mode {
            ColorMode::Terminal => TColor::Reset,
            ColorMode::Book | ColorMode::Scheme => self.rgb(self.palette().bg),
        }
    }

    /// The style for the whole window
    pub fn base(&self) -> TStyle {
        TStyle::default().fg(self.fg()).bg(self.bg())
    }

    /// A subtle background: code blocks, the cursor line, the status line
    pub fn tint(&self, amount: f32) -> TColor {
        if self.mono() {
            return TColor::Reset;
        }
        match self.mode {
            ColorMode::Terminal => {
                // Grays from the 256-color ramp
                let steps = (amount * 24.0).round() as u8;
                if self.dark {
                    TColor::Indexed(234u8.saturating_add(steps))
                } else {
                    TColor::Indexed(255u8.saturating_sub(1 + steps).max(232))
                }
            }
            ColorMode::Book | ColorMode::Scheme => {
                let p = self.palette();
                self.rgb(blend(p.bg, p.fg, amount))
            }
        }
    }

    pub fn accent(&self) -> TColor {
        self.ansi(4)
    }

    /// The text color as RGB (a guess with the terminal's colors)
    pub fn text_rgb(&self) -> (u8, u8, u8) {
        match self.mode {
            ColorMode::Terminal if self.dark => (0xe6, 0xe6, 0xe6),
            ColorMode::Terminal => (0x1e, 0x1e, 0x1e),
            _ => self.palette().fg,
        }
    }

    /// The background as RGB (a guess with the terminal's colors)
    pub fn bg_rgb(&self) -> (u8, u8, u8) {
        match self.mode {
            ColorMode::Terminal if self.dark => (0, 0, 0),
            ColorMode::Terminal => (0xff, 0xff, 0xff),
            _ => self.palette().bg,
        }
    }

    /// A style without colors (`monochrome = true`, the no-color preset)
    pub fn mono(&self) -> bool {
        self.sheet.monochrome == Some(true)
    }

    pub fn dim(&self) -> TStyle {
        if self.mono() {
            return TStyle::default().add_modifier(Modifier::DIM);
        }
        match self.mode {
            ColorMode::Terminal => TStyle::default().add_modifier(Modifier::DIM),
            ColorMode::Book | ColorMode::Scheme => {
                TStyle::default().fg(self.rgb(blend(self.palette().fg, self.palette().bg, 0.45)))
            }
        }
    }

    pub fn cursor_bg(&self) -> TColor {
        self.background(Element::CursorLine)
    }

    /// The cursor line in a code block
    pub fn cursor_code_bg(&self) -> TColor {
        self.background(Element::CursorLineCode)
    }

    /// Background for the block cursor look
    pub fn cursor_block_bg(&self) -> TColor {
        self.background(Element::CursorBlock)
    }

    /// Background for the sentence cursor look
    pub fn cursor_sentence_bg(&self) -> TColor {
        self.background(Element::CursorSentence)
    }

    /// Style for the cursor's paragraph text (cursor = "text")
    pub fn cursor_text_style(&self) -> TStyle {
        self.el(Element::CursorText)
    }

    /// Style for the margin cursor marker
    pub fn cursor_margin_style(&self) -> TStyle {
        self.el(Element::CursorMargin)
    }

    pub fn selection(&self) -> TStyle {
        self.el(Element::Selection)
    }

    pub fn search_hit(&self) -> TStyle {
        self.el(Element::SearchMatch)
    }

    pub fn hint_label(&self) -> TStyle {
        self.el(Element::Hint)
    }

    pub fn status(&self) -> TStyle {
        self.el(Element::Status)
    }

    pub fn border(&self) -> TStyle {
        self.dim()
    }

    /// An element as resolved for the colors in use
    pub fn props(&self, e: Element) -> &Props {
        self.sheet.get(e, self.mode, self.dark)
    }

    /// A color from a style
    pub fn color(&self, c: ColorSpec) -> TColor {
        if self.mono() {
            return TColor::Reset;
        }
        match c {
            ColorSpec::Default => TColor::Reset,
            ColorSpec::Palette(n) => self.ansi(n),
            ColorSpec::Hex(r, g, b) => self.rgb((r, g, b)),
            ColorSpec::Xterm(i) => self.model_color(Color::Indexed(i)),
            ColorSpec::Mix(n) => self.tint(n as f32 / 100.0),
            ColorSpec::Blend(c, n) => match self.mode {
                ColorMode::Terminal => self.ansi(c),
                ColorMode::Book | ColorMode::Scheme => {
                    let p = self.palette();
                    self.rgb(blend(p.bg, p.colors[c as usize % 16], n as f32 / 100.0))
                }
            },
            ColorSpec::Dim => self.dim().fg.unwrap_or(TColor::Reset),
            ColorSpec::Text => self.fg(),
            ColorSpec::Background => self.bg(),
        }
    }

    /// The background of an element (the terminal's when it has none)
    pub fn background(&self, e: Element) -> TColor {
        self.props(e).background.map(|c| self.color(c)).unwrap_or(TColor::Reset)
    }

    /// A color for lines: a border, a rule (`dim` dims them)
    pub fn line_style(&self, c: Option<ColorSpec>) -> TStyle {
        match c {
            Some(ColorSpec::Dim) => self.dim(),
            Some(c) => TStyle::default().fg(self.color(c)),
            None => TStyle::default(),
        }
    }

    /// The text attributes and colors of properties
    pub fn text_style(&self, p: &Props) -> TStyle {
        let mut t = TStyle::default();
        match p.color {
            Some(ColorSpec::Dim) => t = t.patch(self.dim()),
            Some(c) => t = t.fg(self.color(c)),
            None => {}
        }
        if let Some(c) = p.background {
            t = t.bg(self.color(c));
        }
        if let Some(c) = p.underline_color {
            t = t.underline_color(self.color(c));
        }
        let mut flag = |on: Option<bool>, m: Modifier| match on {
            Some(true) => t = t.add_modifier(m),
            Some(false) => t = t.remove_modifier(m),
            None => {}
        };
        flag(p.bold, Modifier::BOLD);
        flag(p.italic, Modifier::ITALIC);
        flag(p.reverse, Modifier::REVERSED);
        flag(p.strikethrough, Modifier::CROSSED_OUT);
        flag(p.underline.map(|u| u != crate::style::Underline::None), Modifier::UNDERLINED);
        match p.dim {
            Some(true) => t = t.patch(self.dim()),
            Some(false) => t = t.remove_modifier(Modifier::DIM),
            None => {}
        }
        t
    }

    /// The style of an element
    pub fn el(&self, e: Element) -> TStyle {
        self.text_style(self.props(e))
    }

    fn role_style(&self, role: Role) -> TStyle {
        match role {
            Role::Text => TStyle::default(),
            Role::Heading(l) => self.el(Element::heading(l)),
            Role::HeadingRule(l) => {
                let p = self.props(Element::heading(l));
                self.line_style(p.rule_color.or(p.color))
            }
            Role::Quote => self.el(Element::Quote),
            Role::CalloutBar(k) => self.el(Element::callout(k)),
            Role::CalloutTitle(k) => self.el(Element::callout(k)).patch(self.el(Element::CalloutTitle)),
            Role::Prompt => self.el(Element::TerminalPrompt),
            Role::Marker => self.el(Element::TerminalCalloutMarker),
            Role::CodeBg => self.el(Element::CodeBlock),
            Role::TermBg => self.el(Element::TerminalBlock),
            Role::Caption => self.el(Element::FigureCaption),
            Role::TableCaption => self.el(Element::TableCaption),
            Role::Dim => self.el(Element::CodeBlockLabel),
            Role::Rule => self.el(Element::Rule),
            Role::FootnoteRule => self.el(Element::Footnotes),
            Role::FootnoteLabel => self.el(Element::FootnotesLabel),
            Role::TableBorder => self.el(Element::Table),
            Role::TableHeader => self.el(Element::TableHeader),
            Role::ListMarker => self.el(Element::ListBullet),
            Role::ListNumber => self.el(Element::ListNumber),
            Role::TabsetMarker => self.line_style(self.props(Element::TabsetTitle).marker_color),
            Role::TabsetTitle => self.el(Element::TabsetTitle),
            Role::Placeholder => self.el(Element::FigurePlaceholder),
            Role::Hidden => self.el(Element::CodeBlockHidden),
            Role::Button => self.el(Element::CodeBlockButton),
            Role::Math => self.el(Element::MathDisplay),
            Role::DefinitionTerm => self.el(Element::DefinitionTerm),
            Role::Border(e) => {
                let p = self.props(e);
                self.line_style(p.border_color.or(p.color))
            }
            Role::CommentAuthor => self.el(Element::CommentAuthor),
            Role::CommentOp => self.el(Element::CommentOp),
            Role::CommentMeta => self.el(Element::CommentMeta),
            Role::CommentGuide(level) => {
                let p = self.props(Element::CommentGuide);
                if let Some(c) = p.color {
                    self.line_style(Some(c))
                } else {
                    // Cycle through palette colors 1-6 (skip 0=black,7=white), dimmed
                    let palette_idx = (level % 6) + 1;
                    TStyle::default().fg(self.ansi(palette_idx)).add_modifier(Modifier::DIM)
                }
            }
            Role::CommentFold => self.el(Element::CommentFold),
        }
    }

    /// Resolve a piece of text
    pub fn style(&self, role: Role, s: &Style, link: bool) -> TStyle {
        let mut t = self.role_style(role);
        if s.number {
            if let Role::Heading(l) = role {
                t = t.patch(self.el(Element::heading_number(l)));
            }
        }
        if s.stripe {
            if let Some(Some(c)) = self.props(Element::Table).stripes {
                t = t.bg(self.color(c));
            }
        }
        if let Some(tok) = s.token {
            t = t.patch(self.el(Element::of_token(tok)));
        }
        if let (Some(fg), false) = (s.fg, self.mono()) {
            t = t.fg(self.model_color(fg));
        }
        if let (Some(bg), false) = (s.bg, self.mono()) {
            t = t.bg(self.model_color(bg));
        }
        // Reverse video in terminal mode: let the terminal do it
        if self.mode == ColorMode::Terminal && s.fg == Some(Color::TermBg) && s.bg == Some(Color::TermFg) {
            t.fg = None;
            t.bg = None;
            t = t.add_modifier(Modifier::REVERSED);
        }
        if s.bold {
            t = t.patch(self.el(Element::Strong));
        }
        if s.italic {
            t = t.patch(self.el(Element::Emphasis));
        }
        if s.underline {
            t = t.add_modifier(Modifier::UNDERLINED);
        }
        if s.strike {
            t = t.patch(self.el(Element::Strikethrough));
        }
        if s.dim {
            t = t.patch(self.dim());
        }
        if s.code {
            t = t.patch(self.el(Element::Code));
        }
        if s.math {
            t = t.patch(self.el(Element::Math));
        }
        if s.note {
            t = t.patch(self.el(Element::FootnoteRef));
        }
        if link && !s.note {
            t = t.patch(self.el(Element::Link));
        }
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest() {
        assert_eq!(nearest_256((0x5f, 0x87, 0xaf)), 67);
        assert_eq!(nearest_256((255, 255, 255)), 231);
    }
}
