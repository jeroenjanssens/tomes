//! Key bindings: Vim-style sequences (`g g`, `z a`, `<leader> e`), counts,
//! and overrides from the configuration.

use std::collections::HashMap;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

macro_rules! actions {
    ($($variant:ident => $name:literal, $help:literal;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Action { $($variant),* }
        impl Action {
            /// Every action, in the order of the help screen's groups
            pub const ALL: &'static [Action] = &[$(Action::$variant),*];
            pub fn help(self) -> &'static str {
                match self { $(Action::$variant => $help),* }
            }
            /// The name for `[keys]` in the configuration (`next-chapter`)
            pub fn name(self) -> &'static str {
                match self { $(Action::$variant => $name),* }
            }
            pub fn from_name(s: &str) -> Option<Action> {
                match s { $($name => Some(Action::$variant),)* _ => None }
            }
        }
    };
}

actions! {
    Down => "down", "Down a line";
    Up => "up", "Up a line";
    HalfDown => "half-down", "Down half a screen";
    HalfUp => "half-up", "Up half a screen";
    PageDown => "page-down", "Down a screen";
    PageUp => "page-up", "Up a screen";
    ScrollDown => "scroll-down", "Scroll the text down a line";
    ScrollUp => "scroll-up", "Scroll the text up a line";
    Top => "top", "Go to the top (with a count: line N)";
    Bottom => "bottom", "Go to the bottom";
    ScreenTop => "screen-top", "Cursor to the top of the screen";
    ScreenMiddle => "screen-middle", "Cursor to the middle of the screen";
    ScreenBottom => "screen-bottom", "Cursor to the bottom of the screen";
    Center => "center", "Center the cursor line";
    CursorTop => "cursor-top", "Scroll the cursor line to the top";
    CursorBottom => "cursor-bottom", "Scroll the cursor line to the bottom";
    Percent => "percent", "Go to N% of the page";
    NextPara => "next-para", "Next paragraph";
    PrevPara => "prev-para", "Previous paragraph";
    NextSection => "next-section", "Next section";
    PrevSection => "prev-section", "Previous section";
    NextBlock => "next-block", "Next code block";
    PrevBlock => "prev-block", "Previous code block";
    NextSentenceNav => "next-sentence", "Next sentence";
    PrevSentenceNav => "prev-sentence", "Previous sentence";
    NextFigure => "next-figure", "Next figure or table";
    PrevFigure => "prev-figure", "Previous figure or table";
    NextChapter => "next-chapter", "Next chapter";
    PrevChapter => "prev-chapter", "Previous chapter";
    ScrollLeft => "scroll-left", "Scroll code and tables left";
    ScrollRight => "scroll-right", "Scroll code and tables right";
    Search => "search", "Search this page";
    SearchNext => "search-next", "Next match";
    SearchPrev => "search-prev", "Previous match";
    SearchWord => "search-word", "Search the word under the cursor";
    Find => "find", "Search: the book first, Ctrl-r for the section, page, library, or the web";
    FindAll => "find-all", "Search your library (the books that open offline, and your feeds)";
    FindWikipedia => "find-wikipedia", "Search Wikipedia";
    ManPage => "man-page", "The man page of a command on this line";
    ManPages => "man-pages", "Pick a man page";
    Refresh => "refresh", "Fetch the book (a feed, Hacker News, a book on the web) again now";
    RefreshAllFeeds => "refresh-all-feeds", "Fetch all your feeds again now";
    MarkUnread => "mark-unread", "Mark this feed item unread";
    MarkFeedRead => "mark-feed-read", "Mark the whole feed read, or unread if all are already read";
    MarkAllFeedsRead => "mark-all-feeds-read", "Mark all your feeds read";
    HideReadItems => "hide-read-items", "Hide or show the items you've read in feeds";
    StarItem => "star-item", "Star or unstar this feed item";
    FullArticle => "full-article", "A feed item's full article, from its page on the web (and back)";
    DocLookup => "doc-lookup", "Look up a word on this line in the API docs (DevDocs) that fit";
    DocVersion => "doc-version", "Another version of this API doc, at the same page";
    Tldr => "tldr", "The tldr page of a command on this line: its common uses";
    Chapters => "chapters", "Pick a chapter";
    OpenBook => "open-book", "The library: your books, free books, or a URL or a path";
    OpenWelcome => "open-welcome", "The welcome page";
    LinkHints => "link-hints", "Open a link (with labels)";
    CopyUrlHints => "copy-url-hints", "Copy a link's URL (with labels)";
    CopyHints => "copy-hints", "Copy a block's commands (with labels)";
    YankCommands => "yank-commands", "Copy the commands of the block at the cursor";
    YankOutput => "yank-output", "Copy the output of the block at the cursor";
    YankBlock => "yank-block", "Copy the block at the cursor as it looks";
    YankLine => "yank-line", "Copy the cursor line";
    YankPara => "yank-para", "Copy the paragraph (block) at the cursor";
    YankSentence => "yank-sentence", "Copy the sentence at the cursor";
    Send => "send", "Send commands to the target (tmux, the terminal, or the clipboard)";
    SendRun => "send-run", "Send commands to the target and run them";
    Open => "open", "Follow the link / open the figure / toggle the fold at the cursor";
    Peek => "peek", "Show the footnote or reference at the cursor";
    NextLink => "next-link", "Select the next link";
    PrevLink => "prev-link", "Select the previous link";
    FoldToggle => "fold-toggle", "Fold or unfold the section, comment, table, or block at the cursor";
    FoldOpen => "fold-open", "Unfold the section, comment, table, or block at the cursor";
    FoldClose => "fold-close", "Fold the section, comment, table, or block at the cursor";
    FoldAll => "fold-all", "Fold all sections, comments, and tables";
    UnfoldAll => "unfold-all", "Unfold everything";
    Back => "back", "Back to where you were: in this book, another one, or the library";
    Forward => "forward", "Forward again, after going back";
    History => "history", "Where you have been, to go back to any of it";
    SetMark => "set-mark", "Set a mark (m + letter)";
    GotoMark => "goto-mark", "Go to a mark (' + letter)";
    Bookmark => "bookmark", "Bookmark this place";
    Bookmarks => "bookmarks", "List bookmarks";
    Visual => "visual", "Select lines (y copies, h highlights, n adds a note)";
    Highlights => "highlights", "Your highlights and notes in this book";
    Command => "command", "Command line";
    ReadAloud => "read-aloud", "Read the page aloud from the cursor (again: stop)";
    Commands => "commands", "Every command, by name and group (also Ctrl-p, then >)";
    Help => "help", "The keys on one page (also in the outline, the library, the terminal)";
    Quit => "quit", "Quit";
    ToggleSidebar => "toggle-sidebar", "Show or hide the outline";
    FocusSidebar => "focus-sidebar", "Move to the outline";
    ToggleTerminal => "toggle-terminal", "Show or hide the terminal";
    FocusTerminal => "focus-terminal", "Move to the terminal (starts one if there is none)";
    ToggleColors => "toggle-colors", "Colors: the terminal's, the book's, or a scheme";
    ToggleDark => "toggle-dark", "Light or dark";
    PickScheme => "pick-scheme", "Pick a color scheme (previewed as you move)";
    PickStyle => "pick-style", "Pick a style preset (previewed as you move)";
    ToggleMouse => "toggle-mouse", "Mouse on or off";
    ToggleImages => "toggle-images", "Images on or off";
    ToggleOutlineWrap => "toggle-outline-wrap", "Long titles in the outline: wrapped or cut off";
    ToggleReadingTime => "toggle-reading-time", "How long the chapter and the book take to read, in the status line, or not";
    ToggleOutlineMarks => "toggle-outline-marks", "A ✓ after chapters you've read, or not";
    OutlineKinds => "outline-kinds", "Toggle which kinds of entries show in the outline (figures, tables, …)";
    BookKindOutline => "book-kind-outline", "List all entries of one kind (figures, tables, …) across the whole book";
    ResetWidth => "reset-width", "The text as wide as it was when tomes started";
    Toggles => "toggles", "Settings to switch on and off (images, the mouse, the outline, …)";
    ToggleSmoothScroll => "toggle-smooth-scroll", "Smooth scrolling on or off";
    ToggleCodeStyle => "toggle-code-style", "Code blocks with a background or a border";
    ToggleCodeHeader => "toggle-code-header", "Code blocks' language and copy and send buttons: shown or not";
    ToggleAddressBar => "toggle-address-bar", "The address bar: where you are, at the top";
    CopyAddress => "copy-address", "Copy where you are: the page's address, with the section";
    EditAddress => "edit-address", "Open an address, starting from where you are (as a browser's address bar)";
    CycleLineNumbers => "cycle-line-numbers", "Line numbers: off → absolute → relative → both → …";
    CycleCursor => "cycle-cursor", "Cycle the cursor look: line → block → sentence → text → margin → none → …";
    ToggleZen => "toggle-zen", "Zen mode: only the text (Space z again leaves)";
    CycleFocus => "cycle-focus", "Cycle focus: none → paragraph → sentence → line → …";
    ChooseTarget => "choose-target", "Choose where commands are sent";
    OpenWeb => "open-web", "Open this section in the browser";
    WiderText => "wider", "Wider text";
    NarrowerText => "narrower", "Narrower text";
    CommentParent => "comment-parent", "Go to the parent comment";
    CommentNext => "comment-next", "Next comment at the same level";
    CommentPrev => "comment-prev", "Previous comment at the same level";
    CommentRoot => "comment-root", "Go to the start of this thread";
    GotoTab1 => "goto-tab-1", "Go to the Start tab";
    GotoTab2 => "goto-tab-2", "Go to the Library tab";
    GotoTab3 => "goto-tab-3", "Go to the Reading tab";
    GotoTab4 => "goto-tab-4", "Go to the Explore tab";
    GotoTab5 => "goto-tab-5", "Go to the Help tab";
    NextTab => "next-tab", "Next tab (wrapping); with a count: go to that tab";
    PrevTab => "prev-tab", "Previous tab (wrapping); with a count: go that many tabs back";
    OpenBrowserHints => "open-browser-hints", "Open a link in the browser (with labels)";
    Download => "download", "Download the book for offline reading";
}

pub fn key_token(k: &KeyEvent) -> String {
    let mut mods = String::new();
    let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
    let alt = k.modifiers.contains(KeyModifiers::ALT);
    let shift = k.modifiers.contains(KeyModifiers::SHIFT);
    if ctrl {
        mods.push_str("ctrl-");
    }
    if alt {
        mods.push_str("alt-");
    }
    // Shift is only included for special keys where it changes meaning
    // (not for plain chars, where it's already reflected in the character)
    let base = match k.code {
        KeyCode::Backspace if shift => "shift-backspace".into(),
        KeyCode::Char(' ') => "space".to_string(),
        KeyCode::Char(c) => {
            if ctrl {
                c.to_ascii_lowercase().to_string()
            } else {
                c.to_string()
            }
        }
        KeyCode::Enter => "enter".into(),
        KeyCode::Esc => "esc".into(),
        KeyCode::Tab => "tab".into(),
        KeyCode::BackTab => "backtab".into(),
        KeyCode::Backspace => "backspace".into(),
        KeyCode::Up => "up".into(),
        KeyCode::Down => "down".into(),
        KeyCode::Left => "left".into(),
        KeyCode::Right => "right".into(),
        KeyCode::PageUp => "pageup".into(),
        KeyCode::PageDown => "pagedown".into(),
        KeyCode::Home => "home".into(),
        KeyCode::End => "end".into(),
        KeyCode::Delete => "delete".into(),
        KeyCode::F(n) => format!("f{n}"),
        _ => "?unknown".into(),
    };
    format!("{mods}{base}")
}

/// A value in `[keys]`: one key (or an action, the older way), or a list
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(untagged)]
pub enum KeyValue {
    One(String),
    Many(Vec<String>),
}

impl KeyValue {
    fn keys(&self) -> Vec<String> {
        match self {
            KeyValue::One(k) => vec![k.clone()],
            KeyValue::Many(ks) => ks.clone(),
        }
    }
}

/// The service an action requires, if any; `None` for actions that are always available
pub fn action_service(a: Action) -> Option<crate::config::Service> {
    match a {
        Action::ManPage | Action::ManPages => Some(crate::config::Service::Man),
        Action::DocLookup => Some(crate::config::Service::Devdocs),
        Action::Tldr => Some(crate::config::Service::Tldr),
        _ => None,
    }
}

/// The actions by group, as the help screen and the command palette show
/// them
pub fn groups() -> &'static [(&'static str, &'static [Action])] {
    &[
        (
            "Moving",
            &[
                Action::Down,
                Action::Up,
                Action::HalfDown,
                Action::HalfUp,
                Action::PageDown,
                Action::PageUp,
                Action::ScrollDown,
                Action::ScrollUp,
                Action::Top,
                Action::Bottom,
                Action::Percent,
                Action::ScreenTop,
                Action::ScreenMiddle,
                Action::ScreenBottom,
                Action::Center,
                Action::CursorTop,
                Action::CursorBottom,
                Action::NextPara,
                Action::PrevPara,
                Action::NextSentenceNav,
                Action::PrevSentenceNav,
                Action::NextSection,
                Action::PrevSection,
                Action::NextBlock,
                Action::PrevBlock,
                Action::NextFigure,
                Action::PrevFigure,
                Action::NextChapter,
                Action::PrevChapter,
                Action::ScrollLeft,
                Action::ScrollRight,
            ],
        ),
        (
            "Searching",
            &[
                Action::Search,
                Action::SearchNext,
                Action::SearchPrev,
                Action::SearchWord,
                Action::Find,
                Action::FindAll,
                Action::FindWikipedia,
                Action::Chapters,
                Action::OpenBook,
                Action::ManPage,
                Action::ManPages,
                Action::Tldr,
                Action::DocLookup,
                Action::DocVersion,
                Action::FullArticle,
                Action::Refresh,
                Action::RefreshAllFeeds,
                Action::MarkUnread,
                Action::MarkFeedRead,
                Action::MarkAllFeedsRead,
                Action::HideReadItems,
                Action::StarItem,
            ],
        ),
        (
            "Links and references",
            &[
                Action::Open,
                Action::LinkHints,
                Action::OpenBrowserHints,
                Action::CopyUrlHints,
                Action::NextLink,
                Action::PrevLink,
                Action::Peek,
                Action::Back,
                Action::Forward,
                Action::History,
                Action::OpenWeb,
            ],
        ),
        (
            "Copying and running commands",
            &[
                Action::YankCommands,
                Action::CopyAddress,
                Action::ReadAloud,
                Action::YankOutput,
                Action::YankBlock,
                Action::YankLine,
                Action::YankPara,
                Action::YankSentence,
                Action::CopyHints,
                Action::Visual,
                Action::Highlights,
                Action::Commands,
                Action::Send,
                Action::SendRun,
                Action::ChooseTarget,
                Action::ToggleTerminal,
                Action::FocusTerminal,
            ],
        ),
        ("Folding", &[Action::FoldToggle, Action::FoldOpen, Action::FoldClose, Action::FoldAll, Action::UnfoldAll]),
        (
            "Discussion comments",
            &[Action::CommentParent, Action::CommentNext, Action::CommentPrev, Action::CommentRoot],
        ),
        ("Marks and bookmarks", &[Action::SetMark, Action::GotoMark, Action::Bookmark, Action::Bookmarks]),
        (
            "Looks",
            &[
                Action::ToggleSidebar,
                Action::FocusSidebar,
                Action::ToggleColors,
                Action::ToggleDark,
                Action::PickScheme,
                Action::PickStyle,
                Action::ToggleImages,
                Action::ToggleOutlineWrap,
                Action::ToggleOutlineMarks,
                Action::OutlineKinds,
                Action::BookKindOutline,
                Action::ResetWidth,
                Action::Toggles,
                Action::ToggleCodeStyle,
                Action::ToggleMouse,
                Action::ToggleSmoothScroll,
                Action::ToggleReadingTime,
                Action::WiderText,
                Action::NarrowerText,
                Action::CycleCursor,
                Action::CycleLineNumbers,
                Action::ToggleAddressBar,
                Action::ToggleCodeHeader,
                Action::ToggleZen,
                Action::CycleFocus,
            ],
        ),
        (
            "Other",
            &[
                Action::Command,
                Action::EditAddress,
                Action::Help,
                Action::Quit,
                Action::OpenWelcome,
                Action::GotoTab1,
                Action::GotoTab2,
                Action::GotoTab3,
                Action::GotoTab4,
                Action::GotoTab5,
                Action::NextTab,
                Action::PrevTab,
                Action::Download,
            ],
        ),
    ]
}

pub struct Keymap {
    pub map: HashMap<String, Action>,
}

const VIM: &[(&str, Action)] = &[
    ("j", Action::Down),
    ("down", Action::Down),
    ("k", Action::Up),
    ("up", Action::Up),
    ("ctrl-d", Action::HalfDown),
    ("ctrl-u", Action::HalfUp),
    ("ctrl-f", Action::PageDown),
    ("pagedown", Action::PageDown),
    ("ctrl-b", Action::PageUp),
    ("pageup", Action::PageUp),
    ("ctrl-e", Action::ScrollDown),
    ("ctrl-y", Action::ScrollUp),
    ("g g", Action::Top),
    ("home", Action::Top),
    ("G", Action::Bottom),
    ("end", Action::Bottom),
    ("H", Action::ScreenTop),
    ("M", Action::ScreenMiddle),
    ("L", Action::ScreenBottom),
    ("z z", Action::Center),
    ("z t", Action::CursorTop),
    ("z b", Action::CursorBottom),
    ("%", Action::Percent),
    ("}", Action::NextPara),
    ("{", Action::PrevPara),
    (")", Action::NextSentenceNav),
    ("(", Action::PrevSentenceNav),
    ("] ]", Action::NextSection),
    ("[ [", Action::PrevSection),
    ("] c", Action::NextBlock),
    ("[ c", Action::PrevBlock),
    ("] f", Action::NextFigure),
    ("[ f", Action::PrevFigure),
    // next/prev chapter: > / <  and  ] C / [ C
    (">", Action::NextChapter),
    ("<", Action::PrevChapter),
    ("] C", Action::NextChapter),
    ("[ C", Action::PrevChapter),
    // g t / g T: next/prev tab (wrapping; count → that tab)
    ("g t", Action::NextTab),
    ("g T", Action::PrevTab),
    // sideways scroll: zh/zl, arrow keys, and h/l in the text
    ("z h", Action::ScrollLeft),
    ("z l", Action::ScrollRight),
    ("left", Action::ScrollLeft),
    ("right", Action::ScrollRight),
    ("h", Action::ScrollLeft),
    ("l", Action::ScrollRight),
    ("/", Action::Search),
    ("n", Action::SearchNext),
    ("N", Action::SearchPrev),
    ("*", Action::SearchWord),
    ("ctrl-p", Action::Find),
    ("<leader> <leader>", Action::Chapters),
    ("<leader> o", Action::OpenBook),
    // f: follow link, F: open in browser, y f: copy URL
    ("f", Action::LinkHints),
    ("F", Action::OpenBrowserHints),
    ("y f", Action::CopyUrlHints),
    ("Y", Action::CopyHints),
    ("y c", Action::YankCommands),
    ("y o", Action::YankOutput),
    ("y b", Action::YankBlock),
    ("y y", Action::YankLine),
    ("y p", Action::YankPara),
    ("y s", Action::YankSentence),
    ("s", Action::Send),
    ("S", Action::SendRun),
    ("enter", Action::Open),
    ("K", Action::Peek),
    ("tab", Action::NextLink),
    ("backtab", Action::PrevLink),
    ("z a", Action::FoldToggle),
    ("z o", Action::FoldOpen),
    ("z c", Action::FoldClose),
    ("z M", Action::FoldAll),
    ("z R", Action::UnfoldAll),
    ("[ p", Action::CommentParent),
    ("] n", Action::CommentNext),
    ("[ n", Action::CommentPrev),
    ("] r", Action::CommentRoot),
    ("ctrl-o", Action::Back),
    ("backspace", Action::Back),
    ("alt-left", Action::Back),
    // ctrl-i: Forward (safe when DISAMBIGUATE_ESCAPE_CODES is active;
    // on terminals without keyboard-enhancement it arrives as Tab = NextLink)
    ("ctrl-i", Action::Forward),
    ("alt-right", Action::Forward),
    ("g backspace", Action::History),
    ("m", Action::SetMark),
    ("'", Action::GotoMark),
    ("`", Action::GotoMark),
    ("B", Action::Bookmark),
    ("<leader> b", Action::Bookmarks),
    ("V", Action::Visual),
    ("v", Action::Visual),
    (":", Action::Command),
    ("?", Action::Commands),
    ("f1", Action::Help),
    ("q", Action::Quit),
    ("<leader> e", Action::ToggleSidebar),
    ("<leader> E", Action::FocusSidebar),
    ("ctrl-w h", Action::FocusSidebar),
    ("ctrl-w left", Action::FocusSidebar),
    ("<leader> t", Action::ToggleTerminal),
    ("ctrl-w j", Action::FocusTerminal),
    ("ctrl-w l", Action::FocusTerminal),
    ("ctrl-w w", Action::FocusTerminal),
    ("ctrl-w ctrl-w", Action::FocusTerminal),
    ("ctrl-w down", Action::FocusTerminal),
    ("ctrl-w right", Action::FocusTerminal),
    // color / scheme / style pickers stay at Space C and Space S
    ("<leader> C", Action::PickScheme),
    ("<leader> S", Action::PickStyle),
    ("<leader> /", Action::FindAll),
    ("<leader> w", Action::FindWikipedia),
    ("g m", Action::ManPage),
    ("g e", Action::Tldr),
    ("g K", Action::DocLookup),
    ("g v", Action::DocVersion),
    ("g f", Action::FullArticle),
    ("g r", Action::Refresh),
    ("g R", Action::RefreshAllFeeds),
    ("g u", Action::MarkUnread),
    ("g U", Action::MarkFeedRead),
    ("g a", Action::MarkAllFeedsRead),
    ("g h", Action::HideReadItems),
    ("g s", Action::StarItem),
    ("<leader> M", Action::ManPages),
    ("<leader> s", Action::ChooseTarget),
    ("g x", Action::OpenWeb),
    ("g w", Action::OpenWelcome),
    ("g 1", Action::GotoTab1),
    ("g 2", Action::GotoTab2),
    ("g 3", Action::GotoTab3),
    ("g 4", Action::GotoTab4),
    ("g 5", Action::GotoTab5),
    ("alt-1", Action::GotoTab1),
    ("alt-2", Action::GotoTab2),
    ("alt-3", Action::GotoTab3),
    ("alt-4", Action::GotoTab4),
    ("alt-5", Action::GotoTab5),
    ("<leader> +", Action::WiderText),
    ("<leader> -", Action::NarrowerText),
    ("<leader> 0", Action::ResetWidth),
    // Space u = toggles (LazyVim "UI" group)
    ("<leader> u m", Action::ToggleMouse),
    ("<leader> u i", Action::ToggleImages),
    ("<leader> u k", Action::ToggleCodeStyle),
    ("<leader> u C", Action::ToggleColors),
    ("<leader> u l", Action::ToggleDark),
    ("<leader> u w", Action::ToggleOutlineWrap),
    ("<leader> u r", Action::ToggleOutlineMarks),
    ("<leader> u c", Action::CycleCursor),
    ("<leader> u n", Action::CycleLineNumbers),
    ("<leader> u a", Action::ToggleAddressBar),
    ("<leader> u h", Action::ToggleCodeHeader),
    ("y u", Action::CopyAddress),
    ("ctrl-l", Action::EditAddress),
    ("<leader> u o", Action::OutlineKinds),
    ("<leader> u O", Action::BookKindOutline),
    ("<leader> u f", Action::CycleFocus),
    ("<leader> u u", Action::Toggles),
    ("<leader> z", Action::ToggleZen),
    ("<leader> h", Action::Highlights),
    ("<leader> a", Action::ReadAloud),
    // O: download the current book for offline reading
    ("O", Action::Download),
];

const LESS: &[(&str, Action)] = &[
    ("space", Action::PageDown),
    ("b", Action::PageUp),
    ("d", Action::HalfDown),
    ("u", Action::HalfUp),
    ("g", Action::Top),
    ("e", Action::Down),
    ("y", Action::Up),
    ("h", Action::Help),
];

pub enum Lookup {
    Action(Action),
    Pending,
    None,
}

/// Extract the leader from `[keys]`, falling back to the preset default.
/// The leader must be a single key token (no spaces). Returns the leader
/// string and an optional warning if the value is invalid.
fn resolve_leader(preset: &str, extra: &HashMap<String, KeyValue>) -> (String, Option<String>) {
    let default = if preset == "less" { "," } else { "space" };
    match extra.get("leader") {
        None => (default.to_string(), None),
        Some(KeyValue::One(s)) => {
            let s = s.trim().to_string();
            if s.is_empty() || s.contains(' ') {
                (
                    default.to_string(),
                    Some(format!(
                        "[keys] leader = {s:?}: not a valid key token (must be a single key, e.g. \"space\", \",\", \"\\\\\"); using the default {default:?}"
                    )),
                )
            } else {
                (s, None)
            }
        }
        Some(KeyValue::Many(_)) => (
            default.to_string(),
            Some(format!(
                "[keys] leader must be a single key token (e.g. \"space\" or \",\"); using the default {default:?}"
            )),
        ),
    }
}

impl Keymap {
    /// The preset's keys, with `[keys]` from the configuration: `action =
    /// keys` replaces that action's keys (`[]`: none); the older `"key" =
    /// "action"` adds one.  The special key `leader` sets the leader
    /// (default: `"space"` for vim, `","` for less).
    pub fn new(preset: &str, extra: &HashMap<String, KeyValue>) -> (Keymap, Vec<String>) {
        let (leader, leader_warn) = resolve_leader(preset, extra);
        let mut map = HashMap::new();
        for (k, a) in VIM {
            map.insert(k.replace("<leader>", &leader), *a);
        }
        if preset == "less" {
            map.retain(|k, _| !k.starts_with("g ") && !k.starts_with("y "));
            for (k, a) in LESS {
                map.insert(k.to_string(), *a);
            }
        }
        let mut errors: Vec<String> = leader_warn.into_iter().collect();
        // In a fixed order: first the older form, then the actions
        let mut entries: Vec<(&String, &KeyValue)> = extra.iter().collect();
        entries.sort_by_key(|(k, _)| (Action::from_name(k).is_some(), k.to_string()));
        for (k, v) in entries {
            // `leader` is a setting, not an action — skip it here
            if k == "leader" {
                continue;
            }
            match (Action::from_name(k), v) {
                // `next-chapter = ["ctrl-n", "] C"]`: these keys, no others
                (Some(a), v) => {
                    map.retain(|_, x| *x != a);
                    for key in v.keys() {
                        if key.trim().is_empty() {
                            errors.push(format!("an empty key for {k:?}"));
                            continue;
                        }
                        map.insert(key.trim().replace("<leader>", &leader), a);
                    }
                }
                // `"ctrl-n" = "next-chapter"` (as 0.2.0 had it)
                (None, KeyValue::One(a)) => match Action::from_name(a) {
                    Some(a) => {
                        map.insert(k.replace("<leader>", &leader), a);
                    }
                    None => errors.push(format!("unknown action {a:?} for key {k:?}")),
                },
                (None, KeyValue::Many(_)) => {
                    errors.push(format!("unknown action {k:?} (`{k} = [keys]` needs an action's name)"))
                }
            }
        }
        (Keymap { map }, errors)
    }

    /// What's wrong with `[keys]` beyond unknown names: a key of yours that
    /// hides a sequence (`g` alone keeps `g g` from working), and an action
    /// that lost all its keys to others (not one you gave `[]`)
    pub fn problems(preset: &str, extra: &HashMap<String, KeyValue>) -> Vec<String> {
        let (defaults, _) = Keymap::new(preset, &HashMap::new());
        let (km, _) = Keymap::new(preset, extra);
        let (leader, _) = resolve_leader(preset, extra);
        let mine: Vec<String> = extra
            .iter()
            .filter(|(k, _)| k.as_str() != "leader") // leader is a setting, not a key
            .flat_map(|(k, v)| match Action::from_name(k) {
                Some(_) => v.keys(),
                None => vec![k.clone()],
            })
            .map(|k| k.trim().replace("<leader>", &leader))
            .collect();
        let mut out = Vec::new();
        for k in &mine {
            let longer: Vec<&String> = km.map.keys().filter(|o| o.starts_with(&format!("{k} "))).collect();
            if let (Some(a), Some(o)) = (km.map.get(k), longer.first()) {
                out.push(format!(
                    "[keys]: {} ({}) keeps {} ({}) from working: a key that starts a sequence can't be one too",
                    pretty(k),
                    a.name(),
                    pretty(o),
                    km.map[*o].name()
                ));
            }
        }
        for &a in Action::ALL {
            let had = !defaults.keys_for(a).is_empty();
            if had && km.keys_for(a).is_empty() && !extra.contains_key(a.name()) {
                out.push(format!(
                    "[keys]: {} has no key anymore (its keys went to other actions); give it one, or `{} = []` if that's what you want",
                    a.name(),
                    a.name()
                ));
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// `[keys]` written the older way (`"key" = "action"`), as it's written
    /// now: for `tomes config --check`
    pub fn older_form(extra: &HashMap<String, KeyValue>) -> Vec<String> {
        let mut by_action: std::collections::BTreeMap<String, Vec<String>> = Default::default();
        for (k, v) in extra {
            if k == "leader" {
                continue; // `leader` is a setting, not an action
            }
            if let (None, KeyValue::One(a)) = (Action::from_name(k), v) {
                if Action::from_name(a).is_some() {
                    by_action.entry(a.clone()).or_default().push(k.clone());
                }
            }
        }
        if by_action.is_empty() {
            return Vec::new();
        }
        let lines: Vec<String> = by_action
            .iter()
            .map(|(a, ks)| {
                let mut ks = ks.clone();
                ks.sort();
                let list = ks.iter().map(|k| format!("{k:?}")).collect::<Vec<_>>().join(", ");
                format!("  {a} = [{list}]")
            })
            .collect();
        vec![format!(
            "[keys] is written the older way (key = action); it still works. Written the new way, \
             with each action's keys (these replace its default keys, so add those you want to keep):\n{}",
            lines.join("\n")
        )]
    }

    pub fn lookup(&self, seq: &[String]) -> Lookup {
        let s = seq.join(" ");
        if let Some(a) = self.map.get(&s) {
            return Lookup::Action(*a);
        }
        let prefix = format!("{s} ");
        if self.map.keys().any(|k| k.starts_with(&prefix)) {
            return Lookup::Pending;
        }
        Lookup::None
    }

    /// Keys for an action, for the help screen
    pub fn keys_for(&self, a: Action) -> Vec<String> {
        let mut ks: Vec<String> = self.map.iter().filter(|(_, v)| **v == a).map(|(k, _)| pretty(k)).collect();
        ks.sort_by_key(|k| (k.len(), k.clone()));
        ks
    }
}

/// A key that follows a prefix: either a direct action or another prefix group
#[derive(Debug, Clone)]
pub enum Continuation {
    Action(Action),
    Group(&'static str),
    /// A context-specific description not tied to a keymap action (used when
    /// the which-key panel needs focus-specific entries, e.g. ctrl-w in the
    /// sidebar or terminal).
    Label(&'static str),
}

/// Names shown in the which-key panel for known prefix sequences
pub fn prefix_name(seq: &[String]) -> Option<&'static str> {
    let s = seq.join(" ");
    match s.as_str() {
        "g" => Some("go"),
        "z" => Some("fold/view"),
        "[" => Some("previous"),
        "]" => Some("next"),
        "ctrl-w" => Some("panes"),
        "space" => Some("leader"),
        "space u" => Some("toggles"),
        "y" => Some("copy"),
        // The leader is substituted at build-time; we match the most common
        // defaults here (comma for the less preset).
        "," => Some("leader"),
        ", u" => Some("toggles"),
        _ => None,
    }
}

fn sort_key_rank(k: &str) -> (u8, &str) {
    let first = k.chars().next();
    match first {
        Some(c) if c.is_ascii_lowercase() && k.len() == 1 => (0, k),
        Some(c) if c.is_ascii_uppercase() && k.len() == 1 => (1, k),
        Some(c) if (c.is_ascii_digit() || c.is_ascii_punctuation()) && k.len() == 1 => (2, k),
        _ => (3, k),
    }
}

impl Action {
    /// A few words for the which-key panel: the action's name (`next-chapter`
    /// is "next chapter"), unless that says too little
    pub fn label(self) -> String {
        let custom = match self {
            Action::Find => "search",
            Action::FindAll => "search your library",
            Action::FindWikipedia => "search Wikipedia",
            Action::ToggleSidebar => "show or hide the outline",
            Action::FocusSidebar => "go to the outline",
            Action::ToggleTerminal => "show or hide the terminal",
            Action::FocusTerminal => "go to the terminal",
            Action::Send => "send to target",
            Action::SendRun => "send and run",
            Action::YankCommands => "copy the commands",
            Action::YankOutput => "copy the output",
            Action::YankBlock => "copy the block",
            Action::YankLine => "copy the line",
            Action::YankPara => "copy the paragraph",
            Action::YankSentence => "copy the sentence",
            Action::NextSentenceNav => "next sentence",
            Action::PrevSentenceNav => "previous sentence",
            Action::CycleCursor => "the cursor's look",
            Action::CycleLineNumbers => "line numbers",
            Action::ToggleAddressBar => "address bar",
            Action::ToggleCodeHeader => "code blocks: language and buttons",
            Action::CopyAddress => "copy the address",
            Action::EditAddress => "open an address",
            Action::ToggleZen => "zen mode",
            Action::CycleFocus => "focus",
            Action::CopyHints => "copy (pick a block)",
            Action::CopyUrlHints => "copy a link's URL",
            Action::LinkHints => "open a link",
            Action::OpenBrowserHints => "open a link in the browser",
            Action::OpenBook => "library",
            Action::OpenWelcome => "welcome page",
            Action::Toggles => "all of these",
            Action::ToggleMouse => "mouse",
            Action::ToggleImages => "images",
            Action::ToggleCodeStyle => "code blocks: border or not",
            Action::ToggleOutlineWrap => "outline: wrap long titles",
            Action::ToggleOutlineMarks => "outline: ✓ read chapters",
            Action::OutlineKinds => "outline: which kinds",
            Action::BookKindOutline => "outline: list one kind",
            Action::Percent => "go to a percentage",
            Action::Peek => "show the footnote",
            Action::Visual => "select lines",
            Action::Command => "a command",
            Action::Commands => "every command",
            Action::PickScheme => "color scheme",
            Action::PickStyle => "style",
            Action::ToggleDark => "light or dark",
            Action::ToggleColors => "colors: book or terminal",
            Action::ChooseTarget => "where s sends",
            Action::OpenWeb => "open on the web",
            Action::WiderText => "wider text",
            Action::NarrowerText => "narrower text",
            Action::ManPage => "man page of the word",
            Action::ManPages => "all man pages",
            Action::Tldr => "tldr page of the word",
            Action::DocLookup => "API docs of the word",
            Action::DocVersion => "another version",
            Action::StarItem => "star or unstar",
            Action::MarkUnread => "mark unread",
            Action::CommentRoot => "start of the thread",
            Action::NextTab => "next tab",
            Action::PrevTab => "previous tab",
            Action::Download => "download for offline",
            _ => "",
        };
        if !custom.is_empty() {
            return custom.to_string();
        }
        let words = self.name().replace('-', " ");
        match words.strip_prefix("prev ") {
            Some(rest) => format!("previous {rest}"),
            None => words,
        }
    }
}

impl Keymap {
    /// What keys can follow `pending` given the current keymap, with disabled
    /// services filtered out. Groups are prefixes with a name.
    /// Results are sorted: lowercase letters, then uppercase, then others.
    pub fn continuations(&self, pending: &[String]) -> Vec<(String, Continuation)> {
        let prefix = if pending.is_empty() { String::new() } else { format!("{} ", pending.join(" ")) };
        // next-token → Continuation; prefer Action if a key is both a direct
        // action and a prefix (conflict the user created; we show the action).
        let mut by_key: std::collections::HashMap<String, Continuation> = Default::default();
        for (key, &action) in &self.map {
            let rest = if pending.is_empty() { Some(key.as_str()) } else { key.strip_prefix(&prefix) };
            let Some(rest) = rest else { continue };
            let first = match rest.split(' ').next() {
                Some(f) if !f.is_empty() => f.to_string(),
                _ => continue,
            };
            let is_direct = !rest.contains(' ');
            if is_direct {
                // Direct action: skip if its service is disabled
                if crate::keys::action_service(action).is_some_and(|s| !crate::config::enabled(s)) {
                    continue;
                }
                // A direct action wins over a group for the same first token
                by_key.insert(first, Continuation::Action(action));
            } else {
                // A group prefix — only insert if there's no direct action already
                by_key.entry(first.clone()).or_insert_with(|| {
                    let mut sub = pending.to_vec();
                    sub.push(first);
                    let name = prefix_name(&sub).unwrap_or("more");
                    Continuation::Group(name)
                });
            }
        }
        let mut result: Vec<(String, Continuation)> = by_key.into_iter().collect();
        result.sort_by(|(a, _), (b, _)| sort_key_rank(a).cmp(&sort_key_rank(b)).then(a.cmp(b)));
        result
    }
}

/// Format a single key token for display (e.g. "space" → "Space", "ctrl-w" → "Ctrl-w")
pub fn pretty_token(k: &str) -> String {
    pretty(k)
}

fn pretty(k: &str) -> String {
    let toks: Vec<String> = k
        .split(' ')
        .map(|t| {
            let (mods, base) = if let Some(b) = t.strip_prefix("ctrl-") {
                ("Ctrl-", b)
            } else if let Some(b) = t.strip_prefix("alt-") {
                ("Alt-", b)
            } else {
                ("", t)
            };
            let base = match base {
                "space" => "Space".to_string(),
                "enter" => "Enter".to_string(),
                "esc" => "Esc".to_string(),
                "tab" => "Tab".to_string(),
                "backtab" => "Shift-Tab".to_string(),
                "backspace" => "Backspace".to_string(),
                "pagedown" => "PageDown".to_string(),
                "pageup" => "PageUp".to_string(),
                "home" => "Home".to_string(),
                "end" => "End".to_string(),
                "up" => "↑".to_string(),
                "down" => "↓".to_string(),
                "left" => "←".to_string(),
                "right" => "→".to_string(),
                b if b.starts_with('f') && b.len() > 1 && b[1..].chars().all(|c| c.is_ascii_digit()) => {
                    b.to_uppercase()
                }
                b => b.to_string(),
            };
            format!("{mods}{base}")
        })
        .collect();
    if toks.iter().all(|t| t.chars().count() == 1) {
        toks.concat()
    } else {
        toks.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pretty_keys() {
        assert_eq!(pretty("g g"), "gg");
        assert_eq!(pretty("ctrl-w w"), "Ctrl-w w");
        assert_eq!(pretty("space e"), "Space e");
        assert_eq!(pretty("ctrl-d"), "Ctrl-d");
    }

    #[test]
    fn sequences() {
        let (km, errs) = Keymap::new("vim", &HashMap::new());
        assert!(errs.is_empty());
        assert!(matches!(km.lookup(&["g".into()]), Lookup::Pending));
        assert!(matches!(km.lookup(&["g".into(), "g".into()]), Lookup::Action(Action::Top)));
        assert!(matches!(km.lookup(&["]".into(), "c".into()]), Lookup::Action(Action::NextBlock)));
        assert!(matches!(km.lookup(&["space".into(), "e".into()]), Lookup::Action(Action::ToggleSidebar)));
    }

    #[test]
    fn keys_in_the_configuration() {
        let one = |s: &str| KeyValue::One(s.into());
        let many = |v: &[&str]| KeyValue::Many(v.iter().map(|s| s.to_string()).collect());
        let extra: HashMap<String, KeyValue> = [
            // An action and its keys: instead of its own
            ("next-chapter".to_string(), many(&["ctrl-n", "<leader> n"])),
            ("half-down".to_string(), many(&[])),
            ("refresh".to_string(), one("g R")),
            // The older way: a key and its action, added
            ("ctrl-x".to_string(), one("quit")),
            ("ctrl-y".to_string(), one("no-such-action")),
        ]
        .into_iter()
        .collect();
        let (km, errs) = Keymap::new("vim", &extra);
        assert_eq!(km.keys_for(Action::NextChapter), ["Ctrl-n", "Space n"]);
        assert!(km.keys_for(Action::HalfDown).is_empty(), "[] takes the keys away");
        assert_eq!(km.keys_for(Action::Refresh), ["gR"]);
        assert!(km.keys_for(Action::Quit).contains(&"Ctrl-x".to_string()));
        assert!(km.keys_for(Action::Quit).contains(&"q".to_string()), "the older way adds a key");
        assert_eq!(errs, ["unknown action \"no-such-action\" for key \"ctrl-y\""]);
        let hint = Keymap::older_form(&extra);
        assert!(hint[0].contains("quit = [\"ctrl-x\"]"), "{hint:?}");
        // A whole configuration, as TOML
        let cfg: crate::config::Config =
            toml::from_str("[keys]\nnext-chapter = [\"ctrl-n\"]\n\"ctrl-q\" = \"quit\"\n").unwrap();
        assert_eq!(cfg.keys["next-chapter"], many(&["ctrl-n"]));
        assert_eq!(cfg.keys["ctrl-q"], one("quit"));
        // Keys that keep others from working, and an action left without one
        let extra: HashMap<String, KeyValue> = [
            ("g".to_string(), one("top")),
            ("refresh".to_string(), many(&["g x"])),
            ("half-up".to_string(), many(&[])),
        ]
        .into_iter()
        .collect();
        let p = Keymap::problems("vim", &extra);
        assert!(p.iter().any(|x| x.starts_with("[keys]: g (top) keeps g")), "{p:?}");
        assert!(p.iter().any(|x| x.starts_with("[keys]: open-web has no key")), "{p:?}");
        assert!(!p.iter().any(|x| x.contains("half-up")), "[] on purpose: {p:?}");
        assert!(Keymap::problems("vim", &HashMap::new()).is_empty());
    }

    #[test]
    fn every_action_is_in_a_group() {
        let grouped: Vec<Action> = groups().iter().flat_map(|(_, a)| a.iter().copied()).collect();
        let missing: Vec<&str> = Action::ALL.iter().filter(|a| !grouped.contains(a)).map(|a| a.name()).collect();
        assert!(missing.is_empty(), "not in a group: {missing:?}");
        let mut twice: Vec<&str> =
            grouped.iter().filter(|a| grouped.iter().filter(|b| b == a).count() > 1).map(|a| a.name()).collect();
        twice.dedup();
        assert!(twice.is_empty(), "in two groups: {twice:?}");
    }

    // ── new-bindings tests ────────────────────────────────────────────────────

    #[test]
    fn leader_setting_comma() {
        // `leader = ","` makes `, e` toggle the outline and `space e` not
        let extra: HashMap<String, KeyValue> =
            [("leader".to_string(), KeyValue::One(",".into()))].into_iter().collect();
        let (km, errs) = Keymap::new("vim", &extra);
        assert!(errs.is_empty(), "no errors for valid leader: {errs:?}");
        assert!(
            matches!(km.lookup(&[",".into(), "e".into()]), Lookup::Action(Action::ToggleSidebar)),
            ", e should toggle the outline"
        );
        // space e should NOT work anymore
        assert!(
            !matches!(km.lookup(&["space".into(), "e".into()]), Lookup::Action(_)),
            "space e should not map to anything when leader is ,"
        );
    }

    #[test]
    fn leader_setting_invalid_gives_warning() {
        // A leader with spaces is invalid; default is used
        let extra: HashMap<String, KeyValue> =
            [("leader".to_string(), KeyValue::One("g t".into()))].into_iter().collect();
        let (km, errs) = Keymap::new("vim", &extra);
        assert!(!errs.is_empty(), "should warn about invalid leader");
        // Falls back to space
        assert!(
            matches!(km.lookup(&["space".into(), "e".into()]), Lookup::Action(Action::ToggleSidebar)),
            "falls back to space leader"
        );
    }

    #[test]
    fn leader_setting_not_treated_as_action() {
        // `leader` in older_form should be skipped
        let extra: HashMap<String, KeyValue> =
            [("leader".to_string(), KeyValue::One(",".into()))].into_iter().collect();
        let older = Keymap::older_form(&extra);
        assert!(older.is_empty(), "leader is not an older-form action");
    }

    #[test]
    fn g_t_is_next_tab_not_next_chapter() {
        let (km, _) = Keymap::new("vim", &HashMap::new());
        assert!(
            matches!(km.lookup(&["g".into(), "t".into()]), Lookup::Action(Action::NextTab)),
            "g t should be NextTab"
        );
        assert!(
            matches!(km.lookup(&["g".into(), "T".into()]), Lookup::Action(Action::PrevTab)),
            "g T should be PrevTab"
        );
    }

    #[test]
    fn bracket_c_is_next_prev_chapter() {
        let (km, _) = Keymap::new("vim", &HashMap::new());
        assert!(
            matches!(km.lookup(&["]".into(), "C".into()]), Lookup::Action(Action::NextChapter)),
            "] C should be NextChapter"
        );
        assert!(
            matches!(km.lookup(&["[".into(), "C".into()]), Lookup::Action(Action::PrevChapter)),
            "[ C should be PrevChapter"
        );
        // > and < still work
        assert!(matches!(km.lookup(&[">".into()]), Lookup::Action(Action::NextChapter)));
        assert!(matches!(km.lookup(&["<".into()]), Lookup::Action(Action::PrevChapter)));
    }

    #[test]
    fn f_and_yf_hints() {
        let (km, _) = Keymap::new("vim", &HashMap::new());
        // F = open in browser hints
        assert!(
            matches!(km.lookup(&["F".into()]), Lookup::Action(Action::OpenBrowserHints)),
            "F should be OpenBrowserHints"
        );
        // y f = copy URL hints
        assert!(
            matches!(km.lookup(&["y".into(), "f".into()]), Lookup::Action(Action::CopyUrlHints)),
            "y f should be CopyUrlHints"
        );
        // f = follow link (unchanged)
        assert!(matches!(km.lookup(&["f".into()]), Lookup::Action(Action::LinkHints)));
    }

    #[test]
    fn h_l_scroll_in_text() {
        let (km, _) = Keymap::new("vim", &HashMap::new());
        assert!(matches!(km.lookup(&["h".into()]), Lookup::Action(Action::ScrollLeft)), "h should scroll left in text");
        assert!(
            matches!(km.lookup(&["l".into()]), Lookup::Action(Action::ScrollRight)),
            "l should scroll right in text"
        );
    }

    #[test]
    fn space_u_toggles_group() {
        let (km, _) = Keymap::new("vim", &HashMap::new());
        // All the Space u toggles
        let cases = [
            (vec!["space", "u", "m"], Action::ToggleMouse),
            (vec!["space", "u", "i"], Action::ToggleImages),
            (vec!["space", "u", "k"], Action::ToggleCodeStyle),
            (vec!["space", "u", "C"], Action::ToggleColors),
            (vec!["space", "u", "l"], Action::ToggleDark),
            (vec!["space", "u", "w"], Action::ToggleOutlineWrap),
            (vec!["space", "u", "r"], Action::ToggleOutlineMarks),
            (vec!["space", "u", "c"], Action::CycleCursor),
            (vec!["space", "u", "o"], Action::OutlineKinds),
            (vec!["space", "u", "O"], Action::BookKindOutline),
            (vec!["space", "u", "f"], Action::CycleFocus),
            (vec!["space", "u", "u"], Action::Toggles),
        ];
        for (seq, expected) in &cases {
            let keys: Vec<String> = seq.iter().map(|s| s.to_string()).collect();
            assert!(
                matches!(km.lookup(&keys), Lookup::Action(a) if a == *expected),
                "{} should be {:?}",
                seq.join(" "),
                expected.name()
            );
        }
        // Old Space m/i/k/c/l no longer work
        for removed in [
            vec!["space", "m"],
            vec!["space", "i"],
            vec!["space", "k"],
            vec!["space", "c"],
            vec!["space", "l"],
            vec!["space", "p"],
            vec!["space", "="],
        ] {
            let keys: Vec<String> = removed.iter().map(|s| s.to_string()).collect();
            assert!(
                !matches!(km.lookup(&keys), Lookup::Action(_)),
                "{} should not be an action anymore",
                removed.join(" ")
            );
        }
    }

    #[test]
    fn removed_action_in_config_gives_warning() {
        // A user config that names an action that still exists but has no key
        // assigned at all, or names a non-existent action, should warn.
        let extra: HashMap<String, KeyValue> =
            [("no-such-action".to_string(), KeyValue::One("ctrl-x".into()))].into_iter().collect();
        let (_, errs) = Keymap::new("vim", &extra);
        assert!(!errs.is_empty(), "unknown action should produce a warning");
        assert!(errs[0].contains("no-such-action"), "warning should name the action: {errs:?}");
    }

    #[test]
    fn which_key_space_u_is_labelled_toggles() {
        let (km, _) = Keymap::new("vim", &HashMap::new());
        let conts = km.continuations(&["space".into()]);
        let u_entry = conts.iter().find(|(k, _)| k == "u");
        assert!(u_entry.is_some(), "u should appear under Space");
        if let Some((_, Continuation::Group(name))) = u_entry {
            assert_eq!(*name, "toggles", "Space u group should be labelled 'toggles'");
        } else {
            panic!("space u should be a Group, not an Action: {u_entry:?}");
        }
    }
}
