//! Styles: what every element looks like. A color scheme says what the
//! colors are; a style says which element gets which color, and how it
//! looks (bold, a rule under it, a border, …).
//!
//! The default is `assets/style.toml`; a preset and `[style]` in
//! `config.toml` change parts of it. Every element and every property is
//! registered here, with a description, so the reference on the website is
//! made from the same list that the code uses.

use std::collections::HashMap;

use crate::theme::ColorMode;

// ---------------------------------------------------------------- elements

/// What an element is, for the reference
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Text,
    Headings,
    Blocks,
    Code,
    Syntax,
    Figures,
    Footnotes,
    Outline,
    Around,
    Comments,
}

impl Group {
    pub fn name(self) -> &'static str {
        match self {
            Group::Text => "Text",
            Group::Headings => "Headings",
            Group::Blocks => "Blocks",
            Group::Code => "Code",
            Group::Syntax => "Syntax",
            Group::Figures => "Figures and tables",
            Group::Footnotes => "Footnotes",
            Group::Outline => "The outline",
            Group::Around => "Around the text",
            Group::Comments => "Discussion comments",
        }
    }
}

macro_rules! elements {
    ($($v:ident => $name:literal, $parent:expr, $group:ident, $about:literal;)*) => {
        /// Every element that can be styled
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum Element { $($v),* }

        impl Element {
            pub const ALL: &'static [Element] = &[$(Element::$v),*];

            /// As written in TOML: `heading.h1`
            pub fn name(self) -> &'static str {
                match self { $(Element::$v => $name),* }
            }

            /// What it inherits from
            pub fn parent(self) -> Option<Element> {
                match self { $(Element::$v => $parent),* }
            }

            pub fn group(self) -> Group {
                match self { $(Element::$v => Group::$group),* }
            }

            /// What it is on the screen
            pub fn about(self) -> &'static str {
                match self { $(Element::$v => $about),* }
            }

            pub fn from_name(s: &str) -> Option<Element> {
                match s { $($name => Some(Element::$v),)* _ => None }
            }
        }
    };
}

use Element as E;

elements! {
    Text => "text", None, Text, "All text that has no element of its own";
    Emphasis => "emphasis", None, Text, "Emphasized text (`*text*`, `<em>`)";
    Strong => "strong", None, Text, "Strong text (`**text**`, `<strong>`), and bold terminal output";
    Strikethrough => "strikethrough", None, Text, "Struck-through text (`~~text~~`)";
    Code => "code", None, Text, "Inline code, and keys (`<kbd>`)";
    Link => "link", None, Text, "A link";
    LinkVisited => "link_visited", Some(E::Link), Text, "A link to a page you've read";
    FootnoteRef => "footnote_ref", None, Text, "The mark of a footnote in the text";
    Math => "math", None, Text, "Inline math";

    Heading => "heading", None, Headings, "Every heading";
    H1 => "heading.h1", Some(E::Heading), Headings, "A chapter title";
    H2 => "heading.h2", Some(E::Heading), Headings, "A section heading";
    H3 => "heading.h3", Some(E::Heading), Headings, "A subsection heading";
    H4 => "heading.h4", Some(E::Heading), Headings, "A heading of level 4 (also the title of a tab)";
    H5 => "heading.h5", Some(E::Heading), Headings, "A heading of level 5";
    H6 => "heading.h6", Some(E::Heading), Headings, "A heading of level 6";
    HeadingNumber => "heading.number", None, Headings, "The number of a heading (`5.1`)";
    H1Number => "heading.h1.number", Some(E::HeadingNumber), Headings, "The number of a chapter";
    H2Number => "heading.h2.number", Some(E::HeadingNumber), Headings, "The number of a section";
    H3Number => "heading.h3.number", Some(E::HeadingNumber), Headings, "The number of a subsection";
    H4Number => "heading.h4.number", Some(E::HeadingNumber), Headings, "The number of a level-4 heading";
    H5Number => "heading.h5.number", Some(E::HeadingNumber), Headings, "The number of a level-5 heading";
    H6Number => "heading.h6.number", Some(E::HeadingNumber), Headings, "The number of a level-6 heading";

    Paragraph => "paragraph", None, Blocks, "A paragraph";
    Quote => "quote", None, Blocks, "A block quote, with its bar";
    List => "list", None, Blocks, "Lists";
    ListBullet => "list.bullet", Some(E::List), Blocks, "The bullet of an item in a list";
    ListNumber => "list.number", Some(E::List), Blocks, "The number of an item in a numbered list";
    Definition => "definition", None, Blocks, "Definition lists";
    DefinitionTerm => "definition.term", Some(E::Definition), Blocks, "The term of a definition";
    DefinitionBody => "definition.body", Some(E::Definition), Blocks, "What a term means";
    Rule => "rule", None, Blocks, "A horizontal line in the text (`---`)";
    Tabset => "tabset", None, Blocks, "Quarto's tabsets";
    TabsetTitle => "tabset.title", Some(E::Tabset), Blocks, "The title of a tab, with its marker";
    Callout => "callout", None, Blocks, "Every callout (note, tip, warning, …), with its bar";
    CalloutTitle => "callout.title", Some(E::Callout), Blocks, "The title of a callout (its color is the kind's)";
    CalloutBody => "callout.body", Some(E::Callout), Blocks, "The text in a callout";
    CalloutNote => "callout.note", Some(E::Callout), Blocks, "A note";
    CalloutTip => "callout.tip", Some(E::Callout), Blocks, "A tip";
    CalloutWarning => "callout.warning", Some(E::Callout), Blocks, "A warning";
    CalloutImportant => "callout.important", Some(E::Callout), Blocks, "Something important";
    CalloutCaution => "callout.caution", Some(E::Callout), Blocks, "A caution";
    CalloutDetails => "callout.details", Some(E::Callout), Blocks, "Other callouts, and details that unfold";

    CodeBlock => "code_block", None, Code, "A block of code";
    CodeBlockLabel => "code_block.label", None, Code, "The language of a code block, top left";
    CodeBlockButton => "code_block.button", None, Code, "The buttons of a block (⧉ copy, ▶ send)";
    CodeBlockHidden => "code_block.hidden", None, Code, "mdBook's hidden lines, when shown, and folded output";
    TerminalBlock => "terminal_block", None, Code, "A terminal session (from quarto-term)";
    TerminalPrompt => "terminal_block.prompt", None, Code, "The prompt in a terminal session";
    TerminalCommand => "terminal_block.command", None, Code, "A command in a terminal session";
    TerminalOutput => "terminal_block.output", None, Code, "The output in a terminal session";
    TerminalCalloutMarker => "terminal_block.callout_marker", None, Code, "A code annotation marker (➊)";
    Syntax => "syntax", None, Syntax, "Every token in colored code";
    Keyword => "syntax.keyword", Some(E::Syntax), Syntax, "Keywords: `if`, `fn`, `library`";
    String => "syntax.string", Some(E::Syntax), Syntax, "Strings and characters";
    Number => "syntax.number", Some(E::Syntax), Syntax, "Numbers";
    Constant => "syntax.constant", Some(E::Syntax), Syntax, "Constants, data types, and attributes";
    Comment => "syntax.comment", Some(E::Syntax), Syntax, "Comments and documentation";
    Function => "syntax.function", Some(E::Syntax), Syntax, "Functions, classes, imports, and tags";
    Type => "syntax.type", Some(E::Syntax), Syntax, "Type names";
    Variable => "syntax.variable", Some(E::Syntax), Syntax, "Variables";
    Builtin => "syntax.builtin", Some(E::Syntax), Syntax, "Built-in names";
    Operator => "syntax.operator", Some(E::Syntax), Syntax, "Operators";
    Error => "syntax.error", Some(E::Syntax), Syntax, "Errors and alerts";

    Figure => "figure", None, Figures, "A figure (an image), with its caption";
    FigureCaption => "figure.caption", None, Figures, "The caption of a figure";
    FigurePlaceholder => "figure.placeholder", None, Figures, "What's shown instead of an image (▣ Image: …)";
    MathDisplay => "math_display", None, Figures, "Math on lines of its own";
    Table => "table", None, Figures, "A table; its text properties are for the border";
    TableHeader => "table.header", None, Figures, "The header row of a table";
    TableCaption => "table.caption", None, Figures, "The caption of a table";

    Footnotes => "footnotes", None, Footnotes, "The footnotes at the end of a page, and the rule above them";
    FootnotesLabel => "footnotes.label", None, Footnotes, "The number of a footnote";
    FootnotesText => "footnotes.text", None, Footnotes, "The text of a footnote";

    Sidebar => "sidebar", None, Outline, "The outline on the left";
    SidebarTitle => "sidebar.title", Some(E::Sidebar), Outline, "The book's title at the top of the outline";
    SidebarPart => "sidebar.part", Some(E::Sidebar), Outline, "A part (a group of chapters)";
    SidebarChapter => "sidebar.chapter", Some(E::Sidebar), Outline, "A chapter";
    SidebarChapterCurrent => "sidebar.chapter_current", Some(E::SidebarChapter), Outline, "The chapter you're in";
    SidebarChapterRead => "sidebar.chapter_read", Some(E::SidebarChapter), Outline, "The mark after a chapter you've read";
    SidebarSection => "sidebar.section", Some(E::Sidebar), Outline, "A section of the chapter you're in";
    SidebarSectionCurrent => "sidebar.section_current", Some(E::SidebarSection), Outline, "The section you're in";
    SidebarCurrentMarker => "sidebar.current_marker", Some(E::Sidebar), Outline, "The mark before the chapter you're in";
    SidebarSelected => "sidebar.selected", Some(E::Sidebar), Outline, "The selected line, with the outline focused";
    SidebarNumber => "sidebar.number", Some(E::HeadingNumber), Outline, "Chapter numbers in the outline";
    SidebarGuide => "sidebar.guide", Some(E::Sidebar), Outline, "The tree guide lines (├─ └─ │) in the outline";
    SidebarPinned => "sidebar.pinned", Some(E::Sidebar), Outline, "The outline's entries pinned at its top while you scroll";
    SidebarIconFigure => "sidebar.icon_figure", Some(E::Sidebar), Outline, "Icon for a figure in the outline (▣)";
    SidebarIconTable => "sidebar.icon_table", Some(E::Sidebar), Outline, "Icon for a table in the outline (▦)";
    SidebarIconCode => "sidebar.icon_code", Some(E::Sidebar), Outline, "Icon for a code block in the outline (❮)";
    SidebarIconCallout => "sidebar.icon_callout", Some(E::Sidebar), Outline, "Icon for a callout in the outline (ⓘ)";
    SidebarIconEquation => "sidebar.icon_equation", Some(E::Sidebar), Outline, "Icon for an equation in the outline (∑)";
    SidebarIconComment => "sidebar.icon_comment", Some(E::Sidebar), Outline, "Icon for a comment thread in the outline (✎)";
    SidebarIconFunction => "sidebar.icon_function", Some(E::Sidebar), Outline, "Icon for a function definition in the outline (ƒ)";

    Unfocused => "unfocused", None, Around, "Lines outside the focus (focus = \"paragraph\" / \"sentence\" / \"line\")";
    CursorLine => "cursor_line", None, Around, "The line with the cursor";
    CursorLineCode => "cursor_line.code", Some(E::CursorLine), Around, "The cursor line in a code block";
    CursorBlock => "cursor_block", Some(E::CursorLine), Around, "The paragraph block the cursor is in (cursor = \"block\")";
    CursorSentence => "cursor_sentence", Some(E::CursorLine), Around, "The sentence the cursor is on (cursor = \"sentence\")";
    CursorText => "cursor_text", None, Around, "The paragraph's text brighter or bolder (cursor = \"text\")";
    CursorMargin => "cursor_margin", None, Around, "The left-margin marker (cursor = \"margin\")";
    AddressBar => "address_bar", None, Around, "The address bar: where you are (address_bar = true)";
    LineNumber => "line_number", None, Around, "The line numbers beside the text (line_numbers)";
    LineNumberCurrent => "line_number.current", Some(E::LineNumber), Around, "The cursor line's number";
    Selection => "selection", None, Around, "Lines selected with `V`";
    Highlight => "highlight", None, Around, "Passages you highlighted (`v`, then `h`)";
    HighlightNote => "highlight.note", Some(E::Highlight), Around, "The ✎ after a highlight with a note";
    Search => "search", None, Around, "Matches of a search";
    SearchMatch => "search.match", Some(E::Search), Around, "A match of a search";
    SearchCurrent => "search.current", Some(E::Search), Around, "The match the cursor is on";
    Hint => "hint", None, Around, "The labels of `f` and `Y`";
    Status => "status", None, Around, "The status line";
    StatusTarget => "status.target", Some(E::Status), Around, "Where `s` sends commands (▶ tmux)";
    CommandLine => "command_line", None, Around, "The command line (`:`)";
    Toast => "toast", None, Around, "A message in the status line";
    Popup => "popup", None, Around, "Pickers, footnotes, and the help screen";
    PopupSelected => "popup.selected", Some(E::Popup), Around, "The selected line in a picker";
    PopupMatch => "popup.match", Some(E::Popup), Around, "What matches what you typed";
    PopupDetail => "popup.detail", Some(E::Popup), Around, "The second line or the right side of an item";
    TerminalPane => "terminal_pane", None, Around, "The terminal inside the reader";
    TerminalPaneFocused => "terminal_pane.focused", Some(E::TerminalPane), Around, "The terminal, when it has the keys";
    Library => "library", None, Around, "The library page";
    LibraryCover => "library.cover", Some(E::Library), Around, "A generated cover";
    LibraryTitle => "library.title", Some(E::Library), Around, "A title under a cover";
    LibrarySelected => "library.selected", Some(E::Library), Around, "The selected book";
    LibraryOfflineYes => "library.offline_yes", Some(E::Library), Around, "Offline mark ● (fully available offline)";
    LibraryOfflinePartly => "library.offline_partly", Some(E::Library), Around, "Offline mark ◐ (partly available offline)";
    LibraryOfflineNo => "library.offline_no", Some(E::Library), Around, "Offline mark ○ (not available offline)";

    CommentBlock => "comment", None, Comments, "A discussion comment (Hacker News, Lobsters, Slashdot)";
    CommentAuthor => "comment.author", Some(E::CommentBlock), Comments, "The author of a comment";
    CommentOp => "comment.op", Some(E::CommentAuthor), Comments, "The story's original poster";
    CommentMeta => "comment.meta", Some(E::CommentBlock), Comments, "The timestamp, score, and reply count";
    CommentGuide => "comment.guide", Some(E::CommentBlock), Comments, "The vertical guide line beside a reply";
    CommentFold => "comment.fold", Some(E::CommentBlock), Comments, "The fold marker ([–] or [+N])";

    WhichKey => "which_key", None, Around, "The which-key panel (prefix key hints)";
    WhichKeyKey => "which_key.key", Some(E::WhichKey), Around, "A key in the which-key panel";
    WhichKeyGroup => "which_key.group", Some(E::WhichKey), Around, "A group key (itself a prefix) in the which-key panel";

    Tabs => "tabs", None, Around, "The tab bar at the top";
    TabsCurrent => "tabs.current", Some(E::Tabs), Around, "The active tab in the tab bar";

}

impl Element {
    /// From the root to this element
    pub fn chain(self) -> Vec<Element> {
        let mut v = vec![self];
        let mut e = self;
        while let Some(p) = e.parent() {
            v.push(p);
            e = p;
        }
        v.reverse();
        v
    }

    pub fn heading(level: u8) -> Element {
        [E::H1, E::H2, E::H3, E::H4, E::H5, E::H6][(level.clamp(1, 6) - 1) as usize]
    }

    pub fn heading_number(level: u8) -> Element {
        [E::H1Number, E::H2Number, E::H3Number, E::H4Number, E::H5Number, E::H6Number][(level.clamp(1, 6) - 1) as usize]
    }

    /// A callout of a kind (see `theme::callout_kind`)
    pub fn callout(kind: u8) -> Element {
        [E::CalloutNote, E::CalloutTip, E::CalloutWarning, E::CalloutImportant, E::CalloutCaution, E::CalloutDetails]
            [(kind as usize).min(5)]
    }

    pub fn of_token(t: Token) -> Element {
        match t {
            Token::Keyword => E::Keyword,
            Token::String => E::String,
            Token::Number => E::Number,
            Token::Constant => E::Constant,
            Token::Comment => E::Comment,
            Token::Function => E::Function,
            Token::Type => E::Type,
            Token::Variable => E::Variable,
            Token::Builtin => E::Builtin,
            Token::Operator => E::Operator,
            Token::Error => E::Error,
        }
    }
}

/// A kind of token in colored code
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Token {
    Keyword,
    String,
    Number,
    Constant,
    Comment,
    Function,
    Type,
    Variable,
    Builtin,
    Operator,
    Error,
}

// ---------------------------------------------------------------- values

/// A color in a style
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorSpec {
    /// The terminal's (or the palette's) text color or background
    Default,
    /// Color 0–15 of the palette
    Palette(u8),
    Hex(u8, u8, u8),
    /// An xterm color, 16–255
    Xterm(u8),
    /// `mix:6`: 6% from the background to the text color
    Mix(u8),
    /// `blend:4:35`: 35% from the background to palette color 4
    Blend(u8, u8),
    /// Dimmed text
    Dim,
    /// The text color
    Text,
    /// The background
    Background,
}

const COLOR_NAMES: [&str; 8] = ["black", "red", "green", "yellow", "blue", "magenta", "cyan", "white"];

fn palette_color(s: &str) -> Option<u8> {
    if let Ok(n) = s.parse::<u8>() {
        return (n < 16).then_some(n);
    }
    let (bright, name) = match s.strip_prefix("bright-") {
        Some(n) => (8, n),
        None => (0, s),
    };
    COLOR_NAMES.iter().position(|c| *c == name).map(|i| i as u8 + bright)
}

impl ColorSpec {
    pub fn parse(v: &toml::Value) -> Result<ColorSpec, String> {
        if let Some(n) = v.as_integer() {
            return match n {
                0..=15 => Ok(ColorSpec::Palette(n as u8)),
                16..=255 => Ok(ColorSpec::Xterm(n as u8)),
                _ => Err(format!("{n} isn't a color (0–255)")),
            };
        }
        let Some(s) = v.as_str() else { return Err("a color is a name, a number, or \"#rrggbb\"".into()) };
        let s = s.trim();
        let pct = |p: &str| p.parse::<u8>().ok().filter(|n| *n <= 100);
        match s {
            "default" => return Ok(ColorSpec::Default),
            "dim" => return Ok(ColorSpec::Dim),
            "text" => return Ok(ColorSpec::Text),
            "background" => return Ok(ColorSpec::Background),
            _ => {}
        }
        if let Some(n) = palette_color(s) {
            return Ok(ColorSpec::Palette(n));
        }
        if let Some(p) = s.strip_prefix("mix:") {
            return pct(p).map(ColorSpec::Mix).ok_or_else(|| format!("{s:?}: mix:N needs a percentage, 0–100"));
        }
        if let Some(rest) = s.strip_prefix("blend:") {
            let (c, p) = rest.split_once(':').unwrap_or((rest, ""));
            return match (palette_color(c), pct(p)) {
                (Some(c), Some(p)) => Ok(ColorSpec::Blend(c, p)),
                _ => Err(format!("{s:?}: blend:C:N needs a palette color and a percentage, like blend:4:35")),
            };
        }
        if s.starts_with('#') {
            if let Some(crate::model::Color::Rgb(r, g, b)) = crate::formats::css::parse_hex(s) {
                return Ok(ColorSpec::Hex(r, g, b));
            }
        }
        if let Ok(n) = s.parse::<u8>() {
            return Ok(ColorSpec::Xterm(n));
        }
        Err(format!("{s:?} isn't a color"))
    }
}

macro_rules! choice {
    ($(#[$doc:meta])* $name:ident { $($v:ident => $s:literal, $about:literal;)* }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($v),* }
        impl $name {
            pub const VALUES: &'static [(&'static str, &'static str)] = &[$(($s, $about)),*];
            pub fn parse(s: &str) -> Option<$name> {
                match s { $($s => Some($name::$v),)* _ => None }
            }
        }
    };
}

choice!(
    /// Where a block (and its text) goes
    Align {
        Left => "left", "At the left";
        Center => "center", "In the middle";
        Right => "right", "At the right";
    }
);

choice!(
    /// Upper case, lower case, …
    Case {
        Upper => "upper", "UPPER CASE";
        Lower => "lower", "lower case";
        Title => "title", "Title Case";
        AsIs => "as-is", "As the book has it";
    }
);

choice!(
    /// A border around a block, or a table's lines
    Border {
        None => "none", "No border";
        Rounded => "rounded", "╭─╮ rounded corners";
        Square => "square", "┌─┐ square corners";
        Heavy => "heavy", "┏━┓ thick lines";
        Double => "double", "╔═╗ double lines";
        Ascii => "ascii", "+-+ ASCII only";
        Minimal => "minimal", "Tables: only a line under the header";
    }
);

choice!(
    /// How wide a box is
    BoxWidth {
        Text => "text", "As wide as what's in it";
        Full => "full", "As wide as the text column";
    }
);

choice!(
    /// The kind of underline
    Underline {
        None => "false", "No underline";
        Single => "true", "A single line";
        Double => "double", "Two lines";
        Curly => "curly", "A wavy line";
        Dotted => "dotted", "Dots";
        Dashed => "dashed", "Dashes";
    }
);

/// How wide a rule is
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleWidth {
    /// The whole text column
    Full,
    /// As wide as the heading
    Text,
    Cols(u16),
}

/// Whether to show numbers
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Show {
    Yes,
    No,
    /// Only chapter numbers
    Chapters,
}

// ---------------------------------------------------------------- properties

/// Every property of an element; `None` is "not set here"
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Props {
    pub color: Option<ColorSpec>,
    pub background: Option<ColorSpec>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub dim: Option<bool>,
    pub reverse: Option<bool>,
    pub strikethrough: Option<bool>,
    pub underline: Option<Underline>,
    pub underline_color: Option<ColorSpec>,
    pub superscript: Option<bool>,
    pub width: Option<u16>,
    pub align: Option<Align>,
    pub text_align: Option<Align>,
    pub margin_top: Option<u16>,
    pub margin_bottom: Option<u16>,
    pub indent: Option<u16>,
    pub case: Option<Case>,
    pub prefix: Option<String>,
    pub suffix: Option<String>,
    pub rule: Option<String>,
    pub rule_width: Option<RuleWidth>,
    pub rule_color: Option<ColorSpec>,
    pub border: Option<Border>,
    pub border_color: Option<ColorSpec>,
    pub padding: Option<(u16, u16)>,
    pub box_width: Option<BoxWidth>,
    pub bar: Option<String>,
    pub icon: Option<String>,
    pub marker: Option<String>,
    pub marker_color: Option<ColorSpec>,
    pub collapsed_marker: Option<String>,
    pub bullets: Option<Vec<String>>,
    pub mark: Option<String>,
    pub show: Option<Show>,
    pub format: Option<String>,
    pub title: Option<String>,
    pub header_rule: Option<Border>,
    pub stripes: Option<Option<ColorSpec>>,
}

/// The kind of value a property takes
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Color,
    Bool,
    Underline,
    Align,
    Lines,
    Columns,
    Case,
    Text,
    RuleWidth,
    Border,
    Padding,
    BoxWidth,
    Bullets,
    Show,
    Format,
    Stripes,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Color => "color",
            Kind::Bool => "true or false",
            Kind::Underline => "underline",
            Kind::Align => "alignment",
            Kind::Lines => "lines",
            Kind::Columns => "columns",
            Kind::Case => "case",
            Kind::Text => "text",
            Kind::RuleWidth => "rule width",
            Kind::Border => "border",
            Kind::Padding => "padding",
            Kind::BoxWidth => "box width",
            Kind::Bullets => "list of bullets",
            Kind::Show => "true, false, or \"chapters\"",
            Kind::Format => "number format",
            Kind::Stripes => "false or a color",
        }
    }
}

/// Which elements a property is for
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Applies {
    /// Every element
    All,
    /// Elements with lines of their own
    Blocks,
    /// Those, and some text elements
    BlocksAnd(&'static [Element]),
    Only(&'static [Element]),
}

pub struct Property {
    pub name: &'static str,
    pub kind: Kind,
    pub about: &'static str,
    pub applies: Applies,
}

const BLOCKS_WITH_BARS: &[Element] = &[E::Quote, E::Callout];
/// Text elements that can have a prefix and a suffix (like `` ` `` around code)
const INLINE_AFFIXES: &[Element] = &[E::Code, E::Emphasis, E::Strong, E::Strikethrough];
const NUMBERS: &[Element] = &[
    E::HeadingNumber,
    E::H1Number,
    E::H2Number,
    E::H3Number,
    E::H4Number,
    E::H5Number,
    E::H6Number,
    E::SidebarNumber,
    E::ListNumber,
];

/// Every property, in the order of the reference
pub const PROPERTIES: &[Property] = &[
    Property { name: "color", kind: Kind::Color, about: "The text color", applies: Applies::All },
    Property { name: "background", kind: Kind::Color, about: "The background", applies: Applies::All },
    Property { name: "bold", kind: Kind::Bool, about: "Bold text", applies: Applies::All },
    Property { name: "italic", kind: Kind::Bool, about: "Italic text", applies: Applies::All },
    Property { name: "dim", kind: Kind::Bool, about: "Dimmed text", applies: Applies::All },
    Property { name: "reverse", kind: Kind::Bool, about: "Text and background swapped", applies: Applies::All },
    Property { name: "strikethrough", kind: Kind::Bool, about: "A line through the text", applies: Applies::All },
    Property { name: "underline", kind: Kind::Underline, about: "A line under the text", applies: Applies::All },
    Property { name: "underline_color", kind: Kind::Color, about: "The color of the underline", applies: Applies::All },
    Property {
        name: "superscript",
        kind: Kind::Bool,
        about: "Footnote marks as ¹ (false: [1])",
        applies: Applies::Only(&[E::FootnoteRef]),
    },
    Property {
        name: "width",
        kind: Kind::Columns,
        about: "How wide the outline is (dragging its edge changes it too)",
        applies: Applies::Only(&[E::Sidebar]),
    },
    Property {
        name: "align",
        kind: Kind::Align,
        about: "Where the block goes, and its text",
        applies: Applies::Blocks,
    },
    Property {
        name: "text_align",
        kind: Kind::Align,
        about: "The text inside a box, when it differs from `align`",
        applies: Applies::Blocks,
    },
    Property { name: "margin_top", kind: Kind::Lines, about: "Blank lines above", applies: Applies::Blocks },
    Property { name: "margin_bottom", kind: Kind::Lines, about: "Blank lines below", applies: Applies::Blocks },
    Property { name: "indent", kind: Kind::Columns, about: "Columns of space on the left", applies: Applies::Blocks },
    Property {
        name: "case",
        kind: Kind::Case,
        about: "Upper case, lower case, or title case",
        applies: Applies::Blocks,
    },
    Property {
        name: "prefix",
        kind: Kind::Text,
        about: "Text before it, like \"§ \"",
        applies: Applies::BlocksAnd(INLINE_AFFIXES),
    },
    Property { name: "suffix", kind: Kind::Text, about: "Text after it", applies: Applies::BlocksAnd(INLINE_AFFIXES) },
    Property {
        name: "rule",
        kind: Kind::Text,
        about: "The character of the line under it (\"\": none)",
        applies: Applies::Only(&[E::Heading, E::H1, E::H2, E::H3, E::H4, E::H5, E::H6, E::Rule, E::Footnotes]),
    },
    Property {
        name: "rule_width",
        kind: Kind::RuleWidth,
        about: "How wide that line is",
        applies: Applies::Only(&[E::Heading, E::H1, E::H2, E::H3, E::H4, E::H5, E::H6, E::Rule, E::Footnotes]),
    },
    Property {
        name: "rule_color",
        kind: Kind::Color,
        about: "The color of that line (default: the text color)",
        applies: Applies::Only(&[E::Heading, E::H1, E::H2, E::H3, E::H4, E::H5, E::H6]),
    },
    Property { name: "border", kind: Kind::Border, about: "A border around it", applies: Applies::Blocks },
    Property { name: "border_color", kind: Kind::Color, about: "The color of the border", applies: Applies::Blocks },
    Property {
        name: "padding",
        kind: Kind::Padding,
        about: "Space inside the border: columns, or [lines, columns]",
        applies: Applies::Blocks,
    },
    Property { name: "box_width", kind: Kind::BoxWidth, about: "How wide the box is", applies: Applies::Blocks },
    Property {
        name: "bar",
        kind: Kind::Text,
        about: "The character on the left",
        applies: Applies::Only(BLOCKS_WITH_BARS),
    },
    Property {
        name: "icon",
        kind: Kind::Text,
        about: "A symbol before the title, like \"ℹ\"",
        applies: Applies::Only(&[
            E::Callout,
            E::CalloutNote,
            E::CalloutTip,
            E::CalloutWarning,
            E::CalloutImportant,
            E::CalloutCaution,
            E::CalloutDetails,
        ]),
    },
    Property {
        name: "marker",
        kind: Kind::Text,
        about: "The character before a tab's title",
        applies: Applies::Only(&[E::TabsetTitle]),
    },
    Property {
        name: "marker_color",
        kind: Kind::Color,
        about: "The color of that character",
        applies: Applies::Only(&[E::TabsetTitle]),
    },
    Property {
        name: "collapsed_marker",
        kind: Kind::Text,
        about: "The mark before the title of a callout that unfolds",
        applies: Applies::Only(&[E::Callout]),
    },
    Property {
        name: "bullets",
        kind: Kind::Bullets,
        about: "One bullet per level",
        applies: Applies::Only(&[E::ListBullet]),
    },
    Property {
        name: "mark",
        kind: Kind::Text,
        about: "A symbol in the outline",
        applies: Applies::Only(&[
            E::SidebarChapterRead,
            E::SidebarCurrentMarker,
            E::SidebarIconFigure,
            E::SidebarIconTable,
            E::SidebarIconCode,
            E::SidebarIconCallout,
            E::SidebarIconEquation,
            E::SidebarIconComment,
            E::SidebarIconFunction,
            E::FigurePlaceholder,
            E::CodeBlockHidden,
        ]),
    },
    Property { name: "show", kind: Kind::Show, about: "Whether numbers are shown", applies: Applies::Only(NUMBERS) },
    Property { name: "format", kind: Kind::Format, about: "How a number is written", applies: Applies::Only(NUMBERS) },
    Property {
        name: "title",
        kind: Kind::Text,
        about: "The title above the footnotes",
        applies: Applies::Only(&[E::Footnotes]),
    },
    Property {
        name: "header_rule",
        kind: Kind::Border,
        about: "The line under a table's header",
        applies: Applies::Only(&[E::Table]),
    },
    Property {
        name: "stripes",
        kind: Kind::Stripes,
        about: "A background on every other row",
        applies: Applies::Only(&[E::Table]),
    },
];

impl Property {
    pub fn get(name: &str) -> Option<&'static Property> {
        PROPERTIES.iter().find(|p| p.name == name)
    }

    /// Whether it's for this element
    pub fn applies_to(&self, e: Element) -> bool {
        match self.applies {
            Applies::All => true,
            Applies::Blocks => !matches!(e.group(), Group::Text | Group::Syntax),
            Applies::BlocksAnd(list) => !matches!(e.group(), Group::Text | Group::Syntax) || list.contains(&e),
            // Also for what inherits from them (`bar` on `callout.note`)
            Applies::Only(list) => e.chain().iter().any(|c| list.contains(c)),
        }
    }
}

fn as_bool(v: &toml::Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| "needs true or false".to_string())
}

fn as_u16(v: &toml::Value, what: &str) -> Result<u16, String> {
    v.as_integer()
        .filter(|n| (0..=200).contains(n))
        .map(|n| n as u16)
        .ok_or_else(|| format!("needs a number of {what}"))
}

fn as_text(v: &toml::Value) -> Result<String, String> {
    v.as_str().map(String::from).ok_or_else(|| "needs text in quotes".to_string())
}

fn as_choice<T>(v: &toml::Value, parse: fn(&str) -> Option<T>, values: &[(&str, &str)]) -> Result<T, String> {
    let s = match v {
        toml::Value::Boolean(b) => b.to_string(),
        toml::Value::String(s) => s.clone(),
        _ => String::new(),
    };
    parse(&s).ok_or_else(|| {
        let names: Vec<String> = values.iter().map(|(n, _)| format!("{n:?}")).collect();
        format!("needs one of {}", names.join(", "))
    })
}

impl Props {
    /// Set a property from TOML
    fn set(&mut self, name: &str, v: &toml::Value) -> Result<(), String> {
        match name {
            "color" => self.color = Some(ColorSpec::parse(v)?),
            "background" => self.background = Some(ColorSpec::parse(v)?),
            "underline_color" => self.underline_color = Some(ColorSpec::parse(v)?),
            "rule_color" => self.rule_color = Some(ColorSpec::parse(v)?),
            "border_color" => self.border_color = Some(ColorSpec::parse(v)?),
            "marker_color" => self.marker_color = Some(ColorSpec::parse(v)?),
            "bold" => self.bold = Some(as_bool(v)?),
            "superscript" => self.superscript = Some(as_bool(v)?),
            "width" => self.width = Some(as_u16(v, "columns")?),
            "italic" => self.italic = Some(as_bool(v)?),
            "dim" => self.dim = Some(as_bool(v)?),
            "reverse" => self.reverse = Some(as_bool(v)?),
            "strikethrough" => self.strikethrough = Some(as_bool(v)?),
            "underline" => self.underline = Some(as_choice(v, Underline::parse, Underline::VALUES)?),
            "align" => self.align = Some(as_choice(v, Align::parse, Align::VALUES)?),
            "text_align" => self.text_align = Some(as_choice(v, Align::parse, Align::VALUES)?),
            "case" => self.case = Some(as_choice(v, Case::parse, Case::VALUES)?),
            "border" => self.border = Some(as_choice(v, Border::parse, Border::VALUES)?),
            "header_rule" => self.header_rule = Some(as_choice(v, Border::parse, Border::VALUES)?),
            "box_width" => self.box_width = Some(as_choice(v, BoxWidth::parse, BoxWidth::VALUES)?),
            "margin_top" => self.margin_top = Some(as_u16(v, "lines")?),
            "margin_bottom" => self.margin_bottom = Some(as_u16(v, "lines")?),
            "indent" => self.indent = Some(as_u16(v, "columns")?),
            "prefix" => self.prefix = Some(as_text(v)?),
            "suffix" => self.suffix = Some(as_text(v)?),
            "rule" => self.rule = Some(as_text(v)?),
            "bar" => self.bar = Some(as_text(v)?),
            "icon" => self.icon = Some(as_text(v)?),
            "marker" => self.marker = Some(as_text(v)?),
            "collapsed_marker" => self.collapsed_marker = Some(as_text(v)?),
            "mark" => self.mark = Some(as_text(v)?),
            "title" => self.title = Some(as_text(v)?),
            "format" => {
                let f = as_text(v)?;
                if !f.contains('{') {
                    return Err(format!("{f:?} has no {{n}}, {{last}}, or {{chapter}}"));
                }
                self.format = Some(f)
            }
            "rule_width" => {
                self.rule_width = Some(match v {
                    toml::Value::String(s) if s == "full" => RuleWidth::Full,
                    toml::Value::String(s) if s == "text" => RuleWidth::Text,
                    toml::Value::Integer(_) => RuleWidth::Cols(as_u16(v, "columns")?),
                    _ => return Err("needs \"full\", \"text\", or a number of columns".into()),
                })
            }
            "padding" => {
                self.padding = Some(match v {
                    toml::Value::Integer(_) => (0, as_u16(v, "columns")?),
                    toml::Value::Array(a) if a.len() == 2 => (as_u16(&a[0], "lines")?, as_u16(&a[1], "columns")?),
                    _ => return Err("needs columns, or [lines, columns]".into()),
                })
            }
            "bullets" => {
                let a = v.as_array().ok_or("needs a list, like [\"•\", \"◦\"]")?;
                let b: Vec<String> = a.iter().filter_map(|x| x.as_str().map(String::from)).collect();
                if b.is_empty() || b.len() != a.len() {
                    return Err("needs a list of text, like [\"•\", \"◦\"]".into());
                }
                self.bullets = Some(b)
            }
            "show" => {
                self.show = Some(match v {
                    toml::Value::Boolean(true) => Show::Yes,
                    toml::Value::Boolean(false) => Show::No,
                    toml::Value::String(s) if s == "chapters" => Show::Chapters,
                    _ => return Err("needs true, false, or \"chapters\"".into()),
                })
            }
            "stripes" => {
                self.stripes = Some(match v {
                    toml::Value::Boolean(false) => None,
                    _ => Some(ColorSpec::parse(v)?),
                })
            }
            _ => return Err("isn't a property".into()),
        }
        Ok(())
    }

    /// What's set in `other` replaces what's here
    pub fn patch(&mut self, o: &Props) {
        macro_rules! take {
            ($($f:ident),*) => { $(if o.$f.is_some() { self.$f = o.$f.clone(); })* };
        }
        take!(
            color,
            background,
            bold,
            italic,
            dim,
            reverse,
            strikethrough,
            underline,
            underline_color,
            superscript,
            width,
            align,
            text_align,
            margin_top,
            margin_bottom,
            indent,
            case,
            prefix,
            suffix,
            rule,
            rule_width,
            rule_color,
            border,
            border_color,
            padding,
            box_width,
            bar,
            icon,
            marker,
            marker_color,
            collapsed_marker,
            bullets,
            mark,
            show,
            format,
            title,
            header_rule,
            stripes
        );
    }
}

// ---------------------------------------------------------------- the sheet

/// The layers of a style, in the order they apply: everything, then light
/// or dark, then the colors (terminal, book, scheme), then both
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Layer {
    pub mode: Option<ColorMode>,
    pub dark: Option<bool>,
}

const MODES: [(&str, ColorMode); 3] =
    [("terminal", ColorMode::Terminal), ("book", ColorMode::Book), ("scheme", ColorMode::Scheme)];
const SHADES: [(&str, bool); 2] = [("dark", true), ("light", false)];

/// A whole style: the properties per element and layer, and each element
/// resolved for every mode
#[derive(Clone, Debug, Default)]
pub struct StyleSheet {
    /// Per source (the default, a preset, yours: later ones win), per layer
    sources: Vec<HashMap<Layer, HashMap<Element, Props>>>,
    /// No colors at all, only bold, italic, underline, …
    pub monochrome: Option<bool>,
    /// The preset it's made from
    pub preset: Option<String>,
    /// [mode][dark] → element → props, with inheritance and layers applied
    resolved: Vec<Vec<HashMap<Element, Props>>>,
}

/// The default, compiled in
pub const DEFAULT: &str = include_str!("../assets/style.toml");

/// The default style, parsed once
pub fn default_arc() -> std::sync::Arc<StyleSheet> {
    static SHEET: std::sync::OnceLock<std::sync::Arc<StyleSheet>> = std::sync::OnceLock::new();
    SHEET.get_or_init(|| std::sync::Arc::new(StyleSheet::default_sheet())).clone()
}

/// A problem in a style file
#[derive(Clone, Debug, PartialEq)]
pub struct Warning {
    pub file: String,
    pub line: Option<usize>,
    pub message: String,
}

impl std::fmt::Display for Warning {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.line {
            Some(l) => write!(f, "{}, line {l}: {}", self.file, self.message),
            None => write!(f, "{}: {}", self.file, self.message),
        }
    }
}

/// The line of `[style.a.b]` (or `[a.b]`) and of `key` under it
fn find_line(text: &str, path: &[&str], key: Option<&str>) -> Option<usize> {
    let headers = if path.is_empty() {
        vec!["[style]".to_string()]
    } else {
        vec![format!("[style.{}]", path.join(".")), format!("[{}]", path.join("."))]
    };
    let mut in_table = false;
    for (i, l) in text.lines().enumerate() {
        let t = l.trim();
        if t.starts_with('[') {
            in_table = headers.iter().any(|h| t.starts_with(h.as_str()));
            if in_table && key.is_none() {
                return Some(i + 1);
            }
            continue;
        }
        if in_table {
            if let Some(k) = key {
                let name = t.split('=').next().unwrap_or("").trim().trim_matches('"');
                if name == k {
                    return Some(i + 1);
                }
            }
        }
    }
    None
}

impl StyleSheet {
    /// The default style
    pub fn default_sheet() -> StyleSheet {
        let mut s = StyleSheet::default();
        let w = s.add_toml(DEFAULT, "assets/style.toml");
        debug_assert!(w.is_empty(), "{w:?}");
        s.resolve();
        s
    }

    /// Add a style in TOML: a file with a `[style]` table, or (with
    /// `bare`) the elements at the top. Returns what's wrong with it; the
    /// rest applies.
    pub fn add_toml(&mut self, text: &str, file: &str) -> Vec<Warning> {
        let mut warnings = Vec::new();
        let table: toml::Table = match toml::from_str(text) {
            Ok(t) => t,
            Err(e) => {
                warnings.push(Warning {
                    file: file.into(),
                    line: e.span().map(|s| text[..s.start].lines().count().max(1)),
                    message: e.message().to_string(),
                });
                return warnings;
            }
        };
        if let Some(style) = table.get("style").and_then(|s| s.as_table()) {
            self.add_table(style, text, file, &mut warnings);
        }
        warnings
    }

    /// Add the contents of a `[style]` table
    pub fn add_table(&mut self, style: &toml::Table, text: &str, file: &str, warnings: &mut Vec<Warning>) {
        for (k, v) in style {
            if TOP_KEYS.contains(&k.as_str()) {
                continue;
            }
            let mut layer = Layer { mode: None, dark: None };
            let mut path = vec![k.as_str()];
            if let (Some(m), Some(t)) = (MODES.iter().find(|m| m.0 == k), v.as_table()) {
                layer.mode = Some(m.1);
                for (k2, v2) in t {
                    if let (Some(s), Some(t2)) = (SHADES.iter().find(|s| s.0 == k2), v2.as_table()) {
                        let l = Layer { mode: Some(m.1), dark: Some(s.1) };
                        for (k3, v3) in t2 {
                            self.add_element(l, vec![k, k2, k3.as_str()], 2, v3, text, file, warnings);
                        }
                    } else {
                        self.add_element(layer, vec![k, k2.as_str()], 1, v2, text, file, warnings);
                    }
                }
                continue;
            }
            if let (Some(s), Some(t)) = (SHADES.iter().find(|s| s.0 == k), v.as_table()) {
                layer.dark = Some(s.1);
                for (k2, v2) in t {
                    self.add_element(layer, vec![k, k2.as_str()], 1, v2, text, file, warnings);
                }
                continue;
            }
            path.truncate(1);
            self.add_element(layer, path, 0, v, text, file, warnings);
        }
    }

    /// `path[skip..]` is the element (so far); `v` its table
    #[allow(clippy::too_many_arguments)]
    fn add_element(
        &mut self,
        layer: Layer,
        path: Vec<&str>,
        skip: usize,
        v: &toml::Value,
        text: &str,
        file: &str,
        warnings: &mut Vec<Warning>,
    ) {
        let name = path[skip..].join(".");
        let warn = |w: &mut Vec<Warning>, key: Option<&str>, message: String| {
            w.push(Warning { file: file.into(), line: find_line(text, &path, key), message })
        };
        let Some(el) = Element::from_name(&name) else {
            warn(warnings, None, format!("there's no element `{name}` (`tomes config --reference` lists them)"));
            return;
        };
        let Some(t) = v.as_table() else {
            warn(warnings, None, format!("`{name}` needs a table of properties"));
            return;
        };
        for (k, v) in t {
            if v.is_table() {
                let mut sub = path.clone();
                sub.push(k);
                self.add_element(layer, sub, skip, v, text, file, warnings);
                continue;
            }
            let Some(p) = Property::get(k) else {
                warn(warnings, Some(k), format!("`{name}` has no property `{k}`"));
                continue;
            };
            if !p.applies_to(el) {
                warn(warnings, Some(k), format!("`{k}` isn't for `{name}`"));
                continue;
            }
            if self.sources.is_empty() {
                self.sources.push(HashMap::new());
            }
            let source = self.sources.last_mut().expect("a source");
            let props = source.entry(layer).or_default().entry(el).or_default();
            if let Err(e) = props.set(k, v) {
                warn(warnings, Some(k), format!("`{name}.{k}` {e}"));
            }
        }
    }

    /// Another style on top of this one
    pub fn merge(&mut self, other: &StyleSheet) {
        if other.monochrome.is_some() {
            self.monochrome = other.monochrome;
        }
        self.sources.extend(other.sources.iter().cloned());
    }

    /// Work out every element for every mode
    pub fn resolve(&mut self) {
        let mut resolved = Vec::new();
        for (_, mode) in MODES {
            let mut per = Vec::new();
            for dark in [false, true] {
                let order = [
                    Layer { mode: None, dark: None },
                    Layer { mode: None, dark: Some(dark) },
                    Layer { mode: Some(mode), dark: None },
                    Layer { mode: Some(mode), dark: Some(dark) },
                ];
                let mut map = HashMap::new();
                for &el in Element::ALL {
                    let mut p = Props::default();
                    for source in &self.sources {
                        for layer in &order {
                            let Some(els) = source.get(layer) else { continue };
                            for e in el.chain() {
                                if let Some(own) = els.get(&e) {
                                    p.patch(own);
                                }
                            }
                        }
                    }
                    map.insert(el, p);
                }
                per.push(map);
            }
            resolved.push(per);
        }
        self.resolved = resolved;
    }

    /// An element, resolved
    pub fn get(&self, el: Element, mode: ColorMode, dark: bool) -> &Props {
        static EMPTY: std::sync::OnceLock<Props> = std::sync::OnceLock::new();
        let m = match mode {
            ColorMode::Terminal => 0,
            ColorMode::Book => 1,
            ColorMode::Scheme => 2,
        };
        self.resolved
            .get(m)
            .and_then(|v| v.get(dark as usize))
            .and_then(|h| h.get(&el))
            .unwrap_or_else(|| EMPTY.get_or_init(Props::default))
    }

    /// What's set on an element in a layer (not inherited), for the reference
    pub fn own(&self, el: Element, layer: Layer) -> Option<Props> {
        let mut p: Option<Props> = None;
        for source in &self.sources {
            if let Some(own) = source.get(&layer).and_then(|l| l.get(&el)) {
                p.get_or_insert_with(Props::default).patch(own);
            }
        }
        p
    }
}

// ---------------------------------------------------------------- presets

macro_rules! presets {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!("../assets/styles/", $name, ".toml")))),*]
    };
}

/// The presets that come with tomes (`default` is the default itself)
pub const PRESETS: &[(&str, &str)] =
    presets!["minimal", "high-contrast", "classic", "boxed", "compact", "markdown", "no-color", "ascii"];

/// Where your own presets go: `styles/<name>.toml` next to `config.toml`
pub fn user_dir() -> Option<std::path::PathBuf> {
    crate::config::config_path().and_then(|p| p.parent().map(|d| d.join("styles")))
}

/// A preset: its name, what it's for, its TOML, and whether it's yours
#[derive(Clone, Debug)]
pub struct Preset {
    pub name: String,
    pub description: String,
    pub text: String,
    pub yours: bool,
}

fn description_of(text: &str) -> String {
    toml::from_str::<toml::Table>(text)
        .ok()
        .and_then(|t| t.get("description").and_then(|d| d.as_str()).map(String::from))
        .unwrap_or_default()
}

/// Every preset, `default` first; yours replace built-in ones of the same name
pub fn presets() -> Vec<Preset> {
    let mut v = vec![Preset {
        name: "default".into(),
        description: "What tomes looks like out of the box".into(),
        text: String::new(),
        yours: false,
    }];
    for (name, text) in PRESETS {
        v.push(Preset {
            name: name.to_string(),
            description: description_of(text),
            text: text.to_string(),
            yours: false,
        });
    }
    if let Some(entries) = user_dir().and_then(|d| std::fs::read_dir(d).ok()) {
        let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        for path in paths {
            if path.extension().and_then(|e| e.to_str()) != Some("toml") {
                continue;
            }
            let (Some(name), Ok(text)) = (path.file_stem(), std::fs::read_to_string(&path)) else { continue };
            let p = Preset {
                name: name.to_string_lossy().to_string(),
                description: description_of(&text),
                text,
                yours: true,
            };
            match v.iter_mut().find(|x| x.name == p.name) {
                Some(x) => *x = p,
                None => v.push(p),
            }
        }
    }
    v
}

/// A preset's text and where it's from: a name, or a path to a file
fn find_preset(name: &str) -> Result<(String, String), String> {
    if name.contains('/') || name.ends_with(".toml") {
        let path = match name.strip_prefix("~/") {
            Some(rest) => dirs::home_dir().map(|h| h.join(rest)).unwrap_or_else(|| name.into()),
            None => std::path::PathBuf::from(name),
        };
        return std::fs::read_to_string(&path)
            .map(|t| (t, path.display().to_string()))
            .map_err(|e| format!("can't read the style {}: {e}", path.display()));
    }
    let all = presets();
    match all.iter().find(|p| p.name == name) {
        Some(p) => {
            Ok((p.text.clone(), if p.yours { format!("styles/{name}.toml") } else { format!("the preset {name}") }))
        }
        None => {
            let names: Vec<String> = all.iter().map(|p| p.name.clone()).collect();
            Err(format!("there's no preset {name:?} (there are {})", names.join(", ")))
        }
    }
}

/// A preset and the ones it extends, the base first. Loops are a warning.
fn preset_chain(name: &str, warnings: &mut Vec<Warning>, file: &str) -> Vec<(String, String)> {
    let mut chain: Vec<(String, String)> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut next = Some(name.to_string());
    while let Some(n) = next.take() {
        if n == "default" {
            break;
        }
        if seen.contains(&n) {
            seen.push(n.clone());
            warnings.push(Warning {
                file: file.into(),
                line: None,
                message: format!("the presets extend each other in a loop: {}", seen.join(" → ")),
            });
            break;
        }
        seen.push(n.clone());
        match find_preset(&n) {
            Ok((text, from)) => {
                next = toml::from_str::<toml::Table>(&text)
                    .ok()
                    .and_then(|t| t.get("extends").and_then(|e| e.as_str()).map(String::from));
                chain.push((text, from));
            }
            Err(e) => {
                warnings.push(Warning { file: file.into(), line: None, message: e });
                break;
            }
        }
    }
    chain.reverse();
    chain
}

/// Keys at the top of a preset, or of `[style]`, that aren't elements
const TOP_KEYS: &[&str] = &["preset", "extends", "description", "monochrome"];

/// The style: the default, the preset (and what it extends), and a
/// `[style]` table (from `config.toml`) on top. `preset` overrides the one
/// in the table (`--style`, `:style`); without either, `NO_COLOR` picks
/// `no-color`.
pub fn load_with(
    table: &toml::Table,
    text: &str,
    file: &str,
    preset: Option<&str>,
    saved: Option<&str>,
) -> (StyleSheet, Vec<Warning>) {
    let mut sheet = StyleSheet::default();
    sheet.add_toml(DEFAULT, "assets/style.toml");
    let mut warnings = Vec::new();
    let mut table = table.clone();
    let named = table.remove("preset").and_then(|p| p.as_str().map(String::from));
    let no_color = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()).then(|| "no-color".to_string());
    let name = preset.map(String::from).or(named).or(saved.map(String::from)).or(no_color);
    if let Some(name) = name {
        for (text, from) in preset_chain(&name, &mut warnings, file) {
            let mut p = StyleSheet::default();
            warnings.extend(p.add_toml(&text, &from));
            if let Ok(t) = toml::from_str::<toml::Table>(&text) {
                if let Some(m) = t.get("monochrome").and_then(|m| m.as_bool()) {
                    p.monochrome = Some(m);
                }
            }
            sheet.merge(&p);
        }
        sheet.preset = Some(name);
    }
    if let Some(m) = table.remove("monochrome") {
        sheet.monochrome = m.as_bool();
    }
    for k in TOP_KEYS {
        table.remove(*k);
    }
    let mut mine = StyleSheet::default();
    mine.add_table(&table, text, file, &mut warnings);
    sheet.merge(&mine);
    sheet.resolve();
    (sheet, warnings)
}

/// The default style with a `[style]` table on top
#[cfg(test)]
pub fn load(table: &toml::Table, text: &str, file: &str) -> (StyleSheet, Vec<Warning>) {
    load_with(table, text, file, None, None)
}

// ---------------------------------------------------------------- writing

fn color_text(c: ColorSpec) -> String {
    match c {
        ColorSpec::Default => "\"default\"".into(),
        ColorSpec::Palette(n) => {
            let name = COLOR_NAMES[(n % 8) as usize];
            if n >= 8 {
                format!("\"bright-{name}\"")
            } else {
                format!("\"{name}\"")
            }
        }
        ColorSpec::Hex(r, g, b) => format!("\"#{r:02x}{g:02x}{b:02x}\""),
        ColorSpec::Xterm(i) => i.to_string(),
        ColorSpec::Mix(n) => format!("\"mix:{n}\""),
        ColorSpec::Blend(c, n) => format!("\"blend:{c}:{n}\""),
        ColorSpec::Dim => "\"dim\"".into(),
        ColorSpec::Text => "\"text\"".into(),
        ColorSpec::Background => "\"background\"".into(),
    }
}

fn quoted(s: &str) -> String {
    toml::Value::String(s.to_string()).to_string()
}

fn choice_text<T: PartialEq + Copy>(v: T, values: &[(&str, &str)], parse: fn(&str) -> Option<T>) -> String {
    let name = values.iter().map(|(n, _)| *n).find(|n| parse(n) == Some(v)).unwrap_or("");
    match name {
        "true" | "false" => name.to_string(),
        _ => quoted(name),
    }
}

impl Props {
    /// Every property that's set, as `key = value` lines
    pub fn to_toml(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut put = |k: &str, v: String| out.push(format!("{k} = {v}"));
        for p in PROPERTIES {
            let k = p.name;
            match k {
                "color" => self.color.map(|c| put(k, color_text(c))),
                "background" => self.background.map(|c| put(k, color_text(c))),
                "underline_color" => self.underline_color.map(|c| put(k, color_text(c))),
                "rule_color" => self.rule_color.map(|c| put(k, color_text(c))),
                "border_color" => self.border_color.map(|c| put(k, color_text(c))),
                "marker_color" => self.marker_color.map(|c| put(k, color_text(c))),
                "bold" => self.bold.map(|b| put(k, b.to_string())),
                "italic" => self.italic.map(|b| put(k, b.to_string())),
                "dim" => self.dim.map(|b| put(k, b.to_string())),
                "reverse" => self.reverse.map(|b| put(k, b.to_string())),
                "strikethrough" => self.strikethrough.map(|b| put(k, b.to_string())),
                "superscript" => self.superscript.map(|b| put(k, b.to_string())),
                "width" => self.width.map(|n| put(k, n.to_string())),
                "underline" => self.underline.map(|u| put(k, choice_text(u, Underline::VALUES, Underline::parse))),
                "align" => self.align.map(|a| put(k, choice_text(a, Align::VALUES, Align::parse))),
                "text_align" => self.text_align.map(|a| put(k, choice_text(a, Align::VALUES, Align::parse))),
                "case" => self.case.map(|c| put(k, choice_text(c, Case::VALUES, Case::parse))),
                "border" => self.border.map(|b| put(k, choice_text(b, Border::VALUES, Border::parse))),
                "header_rule" => self.header_rule.map(|b| put(k, choice_text(b, Border::VALUES, Border::parse))),
                "box_width" => self.box_width.map(|b| put(k, choice_text(b, BoxWidth::VALUES, BoxWidth::parse))),
                "margin_top" => self.margin_top.map(|n| put(k, n.to_string())),
                "margin_bottom" => self.margin_bottom.map(|n| put(k, n.to_string())),
                "indent" => self.indent.map(|n| put(k, n.to_string())),
                "prefix" => self.prefix.as_ref().map(|s| put(k, quoted(s))),
                "suffix" => self.suffix.as_ref().map(|s| put(k, quoted(s))),
                "rule" => self.rule.as_ref().map(|s| put(k, quoted(s))),
                "bar" => self.bar.as_ref().map(|s| put(k, quoted(s))),
                "icon" => self.icon.as_ref().map(|s| put(k, quoted(s))),
                "marker" => self.marker.as_ref().map(|s| put(k, quoted(s))),
                "collapsed_marker" => self.collapsed_marker.as_ref().map(|s| put(k, quoted(s))),
                "mark" => self.mark.as_ref().map(|s| put(k, quoted(s))),
                "title" => self.title.as_ref().map(|s| put(k, quoted(s))),
                "format" => self.format.as_ref().map(|s| put(k, quoted(s))),
                "rule_width" => self.rule_width.map(|r| {
                    put(
                        k,
                        match r {
                            RuleWidth::Full => "\"full\"".into(),
                            RuleWidth::Text => "\"text\"".into(),
                            RuleWidth::Cols(n) => n.to_string(),
                        },
                    )
                }),
                "padding" => self.padding.map(|(l, c)| put(k, format!("[{l}, {c}]"))),
                "bullets" => self
                    .bullets
                    .as_ref()
                    .map(|b| put(k, format!("[{}]", b.iter().map(|x| quoted(x)).collect::<Vec<_>>().join(", ")))),
                "show" => self.show.map(|s| {
                    put(
                        k,
                        match s {
                            Show::Yes => "true".into(),
                            Show::No => "false".into(),
                            Show::Chapters => "\"chapters\"".into(),
                        },
                    )
                }),
                "stripes" => self.stripes.map(|s| put(k, s.map(color_text).unwrap_or_else(|| "false".into()))),
                _ => None,
            };
        }
        out
    }
}

impl StyleSheet {
    /// The whole style as TOML, with everything filled in: what an element
    /// looks like in every mode, then what differs per mode, and per mode
    /// and shade
    pub fn to_toml(&self) -> String {
        let mut out = String::new();
        if self.monochrome == Some(true) {
            out.push_str("[style]\nmonochrome = true\n\n");
        }
        let combos: Vec<(usize, &str, ColorMode, bool, &str)> = MODES
            .iter()
            .enumerate()
            .flat_map(|(i, (m, mode))| SHADES.iter().map(move |(s, d)| (i, *m, *mode, *d, *s)))
            .collect();
        let mut sections: Vec<(String, Element, Vec<String>)> = Vec::new();
        for &el in Element::ALL {
            let all: Vec<Vec<String>> = combos.iter().map(|c| self.get(el, c.2, c.3).to_toml()).collect();
            let common: Vec<String> = all[0].iter().filter(|l| all.iter().all(|a| a.contains(l))).cloned().collect();
            sections.push((String::new(), el, common.clone()));
            for (m, _) in MODES {
                let mine: Vec<&Vec<String>> =
                    combos.iter().zip(&all).filter(|(c, _)| c.1 == m).map(|(_, a)| a).collect();
                let per_mode: Vec<String> = mine[0]
                    .iter()
                    .filter(|l| !common.contains(l) && mine.iter().all(|a| a.contains(l)))
                    .cloned()
                    .collect();
                if !per_mode.is_empty() {
                    sections.push((format!("{m}."), el, per_mode.clone()));
                }
                for (c, a) in combos.iter().zip(&all).filter(|(c, _)| c.1 == m) {
                    let rest: Vec<String> =
                        a.iter().filter(|l| !common.contains(l) && !per_mode.contains(l)).cloned().collect();
                    if !rest.is_empty() {
                        sections.push((format!("{m}.{}.", c.4), el, rest));
                    }
                }
            }
        }
        // Everything first, then each layer
        let order = |p: &str| {
            if p.is_empty() {
                0
            } else if p.matches('.').count() == 1 {
                1
            } else {
                2
            }
        };
        sections.sort_by_key(|(p, _, _)| order(p));
        for (prefix, el, lines) in sections {
            out.push_str(&format!("[style.{prefix}{}]\n", el.name()));
            for l in lines {
                out.push_str(&l);
                out.push('\n');
            }
            out.push('\n');
        }
        out
    }
}

// ---------------------------------------------------------------- the reference

/// The values a kind of property takes, each with what it does
pub fn kind_values(k: Kind) -> Vec<(String, String)> {
    let v = |pairs: &[(&str, &str)]| pairs.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    match k {
        Kind::Color => {
            let mut out: Vec<(String, String)> = Vec::new();
            for (i, n) in COLOR_NAMES.iter().enumerate() {
                out.push((format!("\"{n}\""), format!("Palette color {i} (also `{i}`)")));
            }
            for (i, n) in COLOR_NAMES.iter().enumerate() {
                out.push((format!("\"bright-{n}\""), format!("Palette color {} (also `{}`)", i + 8, i + 8)));
            }
            out.extend(v(&[
                ("\"#88c0d0\"", "An exact color (with your terminal's colors: the nearest xterm color)"),
                ("16–255", "An xterm color, like `236`"),
                ("\"mix:6\"", "6% of the way from the background to the text color: subtle backgrounds"),
                ("\"blend:4:35\"", "35% of the way from the background to palette color 4 (or `blend:blue:35`)"),
                ("\"dim\"", "Dimmed text"),
                ("\"text\"", "The text color"),
                ("\"background\"", "The background color"),
                ("\"default\"", "Your terminal's own text color or background"),
            ]));
            out
        }
        Kind::Bool => v(&[("true", "On"), ("false", "Off (also to turn off what a parent or preset turned on)")]),
        Kind::Underline => v(Underline::VALUES),
        Kind::Align => v(Align::VALUES),
        Kind::Case => v(Case::VALUES),
        Kind::Border => v(Border::VALUES),
        Kind::BoxWidth => v(BoxWidth::VALUES),
        Kind::Lines => v(&[("0, 1, 2, …", "Blank lines")]),
        Kind::Columns => v(&[("0, 1, 2, …", "Columns")]),
        Kind::Text => v(&[("\"…\"", "Any text; \"\" for none")]),
        Kind::RuleWidth => v(&[
            ("\"full\"", "The whole text column"),
            ("\"text\"", "As wide as the heading"),
            ("20", "A number of columns"),
        ]),
        Kind::Padding => {
            v(&[("1", "Columns on both sides"), ("[1, 2]", "Lines above and below, and columns on both sides")])
        }
        Kind::Bullets => v(&[("[\"•\", \"◦\"]", "One per level of a list; the last repeats")]),
        Kind::Show => v(&[("true", "Show numbers"), ("false", "Hide them"), ("\"chapters\"", "Only chapter numbers")]),
        Kind::Format => v(&[
            ("\"{n} \"", "`{n}` is the whole number (`5.1`)"),
            ("\"{last}) \"", "`{last}` is its last part (`1`)"),
            ("\"Chapter {chapter}: \"", "`{chapter}` is its first part (`5`)"),
        ]),
        Kind::Stripes => v(&[("false", "No stripes"), ("\"mix:4\"", "A background (any color) on every other row")]),
    }
}

fn default_values(sheet: &StyleSheet, el: Element, layer: Layer) -> serde_json::Map<String, serde_json::Value> {
    let mut m = serde_json::Map::new();
    if let Some(p) = sheet.own(el, layer) {
        for line in p.to_toml() {
            if let Some((k, v)) = line.split_once(" = ") {
                m.insert(k.to_string(), serde_json::Value::String(v.to_string()));
            }
        }
    }
    m
}

/// Every element and property, for `tomes config --reference` and the website
pub fn reference_json() -> serde_json::Value {
    use serde_json::json;
    let sheet = StyleSheet::default_sheet();
    let mut layers = Vec::new();
    for (s, d) in SHADES {
        layers.push((s.to_string(), Layer { mode: None, dark: Some(d) }));
    }
    for (m, mode) in MODES {
        layers.push((m.to_string(), Layer { mode: Some(mode), dark: None }));
        for (s, d) in SHADES {
            layers.push((format!("{m}.{s}"), Layer { mode: Some(mode), dark: Some(d) }));
        }
    }
    let elements: Vec<serde_json::Value> = Element::ALL
        .iter()
        .map(|&e| {
            let mut modes = serde_json::Map::new();
            for (name, layer) in &layers {
                let d = default_values(&sheet, e, *layer);
                if !d.is_empty() {
                    modes.insert(name.clone(), serde_json::Value::Object(d));
                }
            }
            json!({
                "name": e.name(),
                "parent": e.parent().map(|p| p.name()),
                "group": e.group().name(),
                "about": e.about(),
                "properties": PROPERTIES.iter().filter(|p| p.applies_to(e)).map(|p| p.name).collect::<Vec<_>>(),
                "default": default_values(&sheet, e, Layer { mode: None, dark: None }),
                "modes": modes,
            })
        })
        .collect();
    let properties: Vec<serde_json::Value> = PROPERTIES
        .iter()
        .map(|p| {
            json!({
                "name": p.name,
                "kind": p.kind.name(),
                "about": p.about,
                "applies": match p.applies {
                    Applies::All => "every element".to_string(),
                    Applies::Blocks => "elements with lines of their own".to_string(),
                    Applies::BlocksAnd(l) => format!(
                        "elements with lines of their own, and {}",
                        l.iter().map(|e| e.name()).collect::<Vec<_>>().join(", ")
                    ),
                    Applies::Only(l) => l.iter().map(|e| e.name()).collect::<Vec<_>>().join(", "),
                },
                "elements": Element::ALL.iter().filter(|e| p.applies_to(**e)).map(|e| e.name()).collect::<Vec<_>>(),
                "values": kind_values(p.kind).into_iter().map(|(v, a)| json!({"value": v, "about": a})).collect::<Vec<_>>(),
            })
        })
        .collect();
    let groups = [
        Group::Text,
        Group::Headings,
        Group::Blocks,
        Group::Code,
        Group::Syntax,
        Group::Figures,
        Group::Footnotes,
        Group::Outline,
        Group::Around,
    ];
    json!({
        "groups": groups.iter().map(|g| g.name()).collect::<Vec<_>>(),
        "elements": elements,
        "properties": properties,
        "layers": ["light", "dark", "terminal", "book", "scheme", "book.light", "…"],
        "top": {
            "preset": "The preset to start from (in [style]), or a path to a style file",
            "extends": "In a preset: the preset it builds on",
            "description": "In a preset: what it's for",
            "monochrome": "No colors at all: only bold, italic, underline, …",
        },
    })
}

/// The reference as Markdown tables
pub fn reference_markdown() -> String {
    let r = reference_json();
    let mut out = String::from("## Properties\n\n| Property | Values | What | For |\n|---|---|---|---|\n");
    for p in r["properties"].as_array().into_iter().flatten() {
        let values: Vec<String> = p["values"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|v| format!("`{}`", v["value"].as_str().unwrap_or("")))
            .collect();
        out.push_str(&format!(
            "| `{}` | {} | {} | {} |\n",
            p["name"].as_str().unwrap_or(""),
            values.join(", ").replace('|', "\\|"),
            p["about"].as_str().unwrap_or(""),
            p["applies"].as_str().unwrap_or("")
        ));
    }
    for g in r["groups"].as_array().into_iter().flatten() {
        let g = g.as_str().unwrap_or("");
        out.push_str(&format!("\n## {g}\n\n| Element | Inherits from | What | Default |\n|---|---|---|---|\n"));
        for e in r["elements"].as_array().into_iter().flatten().filter(|e| e["group"] == g) {
            let default: Vec<String> = e["default"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(k, v)| format!("`{k} = {}`", v.as_str().unwrap_or("")))
                .collect();
            out.push_str(&format!(
                "| `{}` | {} | {} | {} |\n",
                e["name"].as_str().unwrap_or(""),
                e["parent"].as_str().map(|p| format!("`{p}`")).unwrap_or_default(),
                e["about"].as_str().unwrap_or("").replace('|', "\\|"),
                default.join("<br>").replace('|', "\\|")
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_parses_without_warnings() {
        let mut s = StyleSheet::default();
        let w = s.add_toml(DEFAULT, "assets/style.toml");
        assert!(w.is_empty(), "{w:?}");
    }

    #[test]
    fn colors() {
        let p = |s: &str| ColorSpec::parse(&toml::Value::String(s.into()));
        assert_eq!(p("blue"), Ok(ColorSpec::Palette(4)));
        assert_eq!(p("bright-blue"), Ok(ColorSpec::Palette(12)));
        assert_eq!(p("mix:6"), Ok(ColorSpec::Mix(6)));
        assert_eq!(p("blend:4:35"), Ok(ColorSpec::Blend(4, 35)));
        assert_eq!(p("blend:blue:35"), Ok(ColorSpec::Blend(4, 35)));
        assert_eq!(p("#88c0d0"), Ok(ColorSpec::Hex(0x88, 0xc0, 0xd0)));
        assert_eq!(ColorSpec::parse(&toml::Value::Integer(236)), Ok(ColorSpec::Xterm(236)));
        assert_eq!(ColorSpec::parse(&toml::Value::Integer(4)), Ok(ColorSpec::Palette(4)));
        assert!(p("bleu").is_err());
        assert!(p("mix:200").is_err());
    }

    #[test]
    fn inheritance_and_modes() {
        let mut s = StyleSheet::default_sheet();
        let mut mine = StyleSheet::default();
        let w = mine.add_toml(
            r#"
[style.heading]
color = "red"
[style.heading.h1]
italic = true
[style.light.heading.h2]
color = "green"
[style.book.light.heading.h3]
color = "yellow"
"#,
            "mine",
        );
        assert!(w.is_empty(), "{w:?}");
        s.merge(&mine);
        s.resolve();
        let h1 = s.get(Element::H1, ColorMode::Terminal, true);
        // Yours win over the default, also over its h1
        assert_eq!(h1.color, Some(ColorSpec::Palette(1)));
        assert_eq!(h1.italic, Some(true));
        assert_eq!(h1.bold, Some(true));
        assert_eq!(s.get(Element::H3, ColorMode::Terminal, true).color, Some(ColorSpec::Palette(1)));
        assert_eq!(s.get(Element::H2, ColorMode::Terminal, false).color, Some(ColorSpec::Palette(2)));
        assert_eq!(s.get(Element::H2, ColorMode::Terminal, true).color, Some(ColorSpec::Palette(1)));
        assert_eq!(s.get(Element::H3, ColorMode::Book, false).color, Some(ColorSpec::Palette(3)));
        assert_eq!(s.get(Element::H3, ColorMode::Book, true).color, Some(ColorSpec::Palette(1)));
    }

    #[test]
    fn warnings_have_lines_and_the_rest_applies() {
        let text = "[style.heading]\ncolor = \"bleu\"\nbold = false\nwobble = 1\n\n[style.nothing]\ncolor = 1\n\n[style.quote]\nbullets = [\"x\"]\n";
        let mut s = StyleSheet::default_sheet();
        let w = s.add_toml(text, "mine.toml");
        s.resolve();
        let lines: Vec<Option<usize>> = w.iter().map(|w| w.line).collect();
        assert_eq!(w.len(), 4, "{w:?}");
        assert!(lines.contains(&Some(2)) && lines.contains(&Some(4)) && lines.contains(&Some(6)), "{w:?}");
        assert!(w.iter().any(|w| w.message.contains("isn't for `quote`")), "{w:?}");
        assert_eq!(s.get(Element::Heading, ColorMode::Terminal, true).bold, Some(false));
    }

    #[test]
    fn every_element_has_a_parent_that_comes_first_and_a_description() {
        for (i, e) in Element::ALL.iter().enumerate() {
            assert!(!e.about().is_empty());
            if let Some(p) = e.parent() {
                assert!(Element::ALL[..i].contains(&p), "{} before its parent", e.name());
            }
            assert_eq!(Element::from_name(e.name()), Some(*e));
        }
    }
}

#[cfg(test)]
mod preset_tests {
    use super::*;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("tomes-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn every_preset_parses_without_warnings() {
        for (name, text) in PRESETS {
            let mut s = StyleSheet::default();
            let w = s.add_toml(text, name);
            assert!(w.is_empty(), "{name}: {w:?}");
            assert!(!description_of(text).is_empty(), "{name} has no description");
            let (_, w) = load_with(&toml::Table::new(), "", "", Some(name), None);
            assert!(w.is_empty(), "{name}: {w:?}");
        }
    }

    #[test]
    fn presets_extend_and_loops_are_warnings() {
        let d = temp_dir("presets");
        let mine = d.join("mine.toml");
        std::fs::write(&mine, "extends = \"minimal\"\n[style.quote]\nbar = \"!\"\n").unwrap();
        let (s, w) = load_with(&toml::Table::new(), "", "", Some(mine.to_str().unwrap()), None);
        assert!(w.is_empty(), "{w:?}");
        assert_eq!(s.get(E::Quote, ColorMode::Terminal, true).bar.as_deref(), Some("!"));
        // From minimal
        assert_eq!(s.get(E::H1, ColorMode::Terminal, true).rule.as_deref(), Some(""));
        let (a, b) = (d.join("a.toml"), d.join("b.toml"));
        std::fs::write(&a, format!("extends = {:?}\n", b.to_str().unwrap())).unwrap();
        std::fs::write(&b, format!("extends = {:?}\n", a.to_str().unwrap())).unwrap();
        let (_, w) = load_with(&toml::Table::new(), "", "", Some(a.to_str().unwrap()), None);
        assert!(w.iter().any(|w| w.message.contains("loop")), "{w:?}");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn writing_a_style_and_reading_it_back_gives_the_same_style() {
        for name in std::iter::once("default").chain(PRESETS.iter().map(|p| p.0)) {
            let (s, _) = load_with(&toml::Table::new(), "", "", Some(name), None);
            let text = s.to_toml();
            let mut back = StyleSheet::default();
            let w = back.add_toml(&text, "back");
            assert!(w.is_empty(), "{name}: {w:?}");
            let t: toml::Table = toml::from_str(&text).unwrap();
            back.monochrome = t.get("style").and_then(|s| s.get("monochrome")).and_then(|m| m.as_bool());
            back.resolve();
            assert_eq!(back.monochrome, s.monochrome.filter(|m| *m), "{name}");
            for &e in Element::ALL {
                for mode in [ColorMode::Terminal, ColorMode::Book, ColorMode::Scheme] {
                    for dark in [true, false] {
                        assert_eq!(back.get(e, mode, dark), s.get(e, mode, dark), "{name}: {}", e.name());
                    }
                }
            }
        }
    }

    #[test]
    fn the_registry_is_complete() {
        // Every element has a table in the default, every property is in it
        for e in Element::ALL {
            assert!(DEFAULT.contains(&format!("[style.{}]", e.name())), "{} has no default", e.name());
        }
        for p in PROPERTIES {
            assert!(!p.about.is_empty());
            assert!(DEFAULT.contains(p.name), "{} isn't in assets/style.toml", p.name);
            assert!(Element::ALL.iter().any(|e| p.applies_to(*e)), "{} is for no element", p.name);
            for (v, about) in kind_values(p.kind) {
                assert!(!about.is_empty(), "{} = {v}", p.name);
            }
        }
        for values in [Align::VALUES, Case::VALUES, Border::VALUES, BoxWidth::VALUES, Underline::VALUES] {
            assert!(values.iter().all(|(_, a)| !a.is_empty()));
        }
        // The reference has them all
        let r = reference_json();
        assert_eq!(r["elements"].as_array().unwrap().len(), Element::ALL.len());
        assert_eq!(r["properties"].as_array().unwrap().len(), PROPERTIES.len());
        assert!(reference_markdown().contains("| `heading.h1` |"));
    }
}
