use super::*;

impl App {
    pub fn run_command(&mut self, input: &str) {
        let input = input.trim();
        let (cmd, arg) = match input.split_once(' ') {
            Some((c, a)) => (c, a.trim()),
            None => (input, ""),
        };
        if let Some(svc) = source_of_command(cmd, arg).filter(|s| !crate::config::enabled(*s)) {
            self.toast(svc.off_message());
            return;
        }
        if let Ok(n) = cmd.parse::<usize>() {
            // :5 opens chapter 5
            match self.book.find(&n.to_string()) {
                Some(h) => self.goto(&h, None, true),
                None => self.toast(format!("No chapter {n}")),
            }
            return;
        }
        match cmd {
            "q" | "quit" | "q!" | "wq" | "x" => self.quit = true,
            "toc" | "chapters" => self.open_chapters(),
            "refresh" => self.refresh_book(),
            "reload" => self.reload_config(),
            "info" if !arg.is_empty() => {
                self.open_book(&crate::address::Address::InfoManuals(Some(arg.to_string())).to_string());
            }
            "info" => {
                let b = &self.book;
                let pages = b.order.len();
                let loaded = b.order.iter().filter(|h| b.parsed.contains_key(*h)).count();
                self.toast(format!(
                    "{} · {} · {} · {loaded}/{pages} pages loaded",
                    b.info.title,
                    b.format.name(),
                    b.source.key()
                ));
            }
            "welcome" => self.open_welcome_page(),
            "explore" => self.goto_tab(3),
            "open" | "o" | "e" | "book" | "library" if !arg.is_empty() || cmd != "e" => self.open_book(arg),
            "ch" | "chapter" | "c" => match self.book.find(arg) {
                Some(h) => self.goto(&h, None, true),
                None => self.toast(format!("No chapter {arg:?}")),
            },
            "man" if !arg.is_empty() => {
                let spec = arg.split_whitespace().rev().collect::<Vec<_>>();
                let spec = match spec.as_slice() {
                    [name, section] => format!("{name}.{section}"),
                    _ => arg.to_string(),
                };
                self.open_man(&spec);
            }
            "man" => {
                self.open_book(&crate::address::Address::Man(None).to_string());
            }
            "save" | "w" | "write" => self.save_page(arg),
            "settings" => self.save_settings(),
            "subscribe" => self.subscribe_feed(arg),
            "note" => {
                let (a, b) = self.pending_note.take().unwrap_or((self.cursor, self.cursor));
                let note = arg.trim();
                self.highlight(a, b, Some(note.to_string()).filter(|n| !n.is_empty()));
            }
            "hn" => match crate::news::hn_list(arg.trim()) {
                Some(url) => self.open_book(&url),
                None => self.toast("Lists of Hacker News: top, new, ask, show"),
            },
            "slashdot" => {
                self.open_book("https://slashdot.org/");
            }
            "lobsters" => {
                self.open_book("https://lobste.rs/");
            }
            "arxiv" if !arg.is_empty() => {
                self.open_book(&crate::address::Address::Arxiv(arg.trim().to_string()).to_string());
            }
            "wikipedia" | "wp" | "wiki" if !arg.is_empty() => {
                // wikipedia:en:TITLE opens the English article; a user may
                // include a language prefix like "fr:Paris".
                let (lang, title) = match arg.trim().split_once(':') {
                    Some((l, t)) if l.len() <= 3 && l.chars().all(|c| c.is_ascii_lowercase()) => {
                        (l.to_string(), t.to_string())
                    }
                    _ => ("en".to_string(), arg.trim().to_string()),
                };
                self.open_book(&crate::address::Address::Wikipedia { lang, title }.to_string());
            }
            "doc" | "docs" if arg == "version" => {
                self.open_doc_version_picker();
            }
            "doc" | "docs" if !arg.is_empty() => {
                // `:doc open` (the doc that fits), `:doc python open`
                let (doc, name) = match arg.split_once(char::is_whitespace) {
                    Some((d, n))
                        if crate::devdocs::downloaded()
                            .iter()
                            .any(|(s, _)| s == d || s.split('~').next() == Some(d)) =>
                    {
                        (Some(d.to_string()), n.trim().to_string())
                    }
                    _ => (None, arg.trim().to_string()),
                };
                self.doc_lookup(&[name], doc);
            }
            "doc" | "docs" => {
                self.open_library();
                if let Mode::Library(lib) = &mut self.mode {
                    lib.section = crate::libpage::ModelSection::ApiDocs;
                }
            }
            "tldr" if !arg.is_empty() => {
                self.open_tldr(arg);
            }
            "tldr" => {
                self.open_book(&crate::address::Address::Tldr(None).to_string());
            }
            "tool" => match self.book.tool(arg) {
                Some((href, anchor)) => {
                    self.goto(&href, Some(&anchor), true);
                    if crate::man::find(arg.trim(), None).is_some() {
                        self.toast(format!("{} · gm opens its man page", arg.trim()));
                    }
                }
                None => self.toast(format!("No tool {arg:?} in this book")),
            },
            "find" | "search" | "s" => {
                self.open_find();
                if let Mode::Picker(p) = &mut self.mode {
                    p.input = arg.to_string();
                }
                self.update_search();
            }
            "colors" | "colours" => {
                let mode = match arg {
                    "book" => ColorMode::Book,
                    "terminal" => ColorMode::Terminal,
                    "scheme" => ColorMode::Scheme,
                    _ => self.next_colors(),
                };
                self.set_colors(mode);
                self.toast(self.colors_message());
            }
            "style" if arg.is_empty() => self.open_styles(),
            "style" => self.use_style(arg),
            "scheme" if arg.is_empty() => self.open_schemes(),
            "scheme" => match crate::schemes::get(arg) {
                Some(s) => {
                    self.use_scheme(&s);
                    self.toast(self.colors_message());
                }
                None => self.toast(format!("No scheme {arg:?} (Space C lists them)")),
            },
            "code" => match arg {
                "border" => self.set_code_style("border"),
                "rounded" | "round" => self.set_code_style("rounded"),
                "fill" | "background" => self.set_code_style("fill"),
                _ => self.set_code_style(if self.theme.code_border { "fill" } else { "border" }),
            },
            "light" => self.set_dark(false),
            "dark" => self.set_dark(true),
            "width" => match arg.parse::<usize>() {
                Ok(w) if w >= 30 => {
                    self.config.width = w;
                    self.layout_dirty = true;
                    self.compute_geo(self.geo.frame);
                }
                _ => self.toast("Usage: :width 80"),
            },
            "set" => {
                // `:set cursor=block` or `:set cursor block`
                let (k, v) = arg.split_once('=').or_else(|| arg.trim().split_once(' ')).unwrap_or((arg, ""));
                match k.trim() {
                    "width" => self.run_command(&format!("width {v}")),
                    "mouse" | "nomouse" => {
                        self.mouse = k == "mouse" && v != "off" && v != "false";
                        self.mouse_changed = true;
                    }
                    "images" | "noimages" => {
                        self.images_on = k == "images" && v != "off" && v != "false" && self.images.enabled();
                        self.layout_dirty = true;
                        self.needs_clear = true;
                    }
                    "fold" => {
                        if let Ok(n) = v.trim().parse() {
                            self.config.fold_output_after = n;
                            self.layout_dirty = true;
                        }
                    }
                    "scrolloff" | "so" => {
                        if let Ok(n) = v.trim().parse() {
                            self.config.scrolloff = n;
                        }
                    }
                    "smooth" => self.config.smooth_scroll = v != "off" && v != "false",
                    "hyperlinks" => {
                        self.config.hyperlinks = v != "off" && v != "false";
                        self.needs_clear = true;
                    }
                    "terminal" | "terminal_position" => match v.trim() {
                        p @ ("auto" | "bottom" | "right") => {
                            self.config.terminal_position = p.into();
                            self.needs_clear = true;
                        }
                        _ => self.toast("Where the terminal goes: auto, bottom, or right"),
                    },
                    "clipboard" => {
                        match serde_json::from_value::<crate::clipboard::Method>(serde_json::Value::String(
                            v.trim().into(),
                        )) {
                            Ok(m) => self.config.clipboard = m,
                            Err(_) => self.toast("The clipboard: auto, system, tmux, or osc52"),
                        }
                    }
                    "keys" | "keys_preset" => match v.trim() {
                        p @ ("vim" | "less") => {
                            self.config.keys_preset = p.into();
                            self.keymap = crate::keys::Keymap::new(p, &self.config.keys).0;
                        }
                        _ => self.toast("The keys: vim or less"),
                    },
                    "cursor" => {
                        match serde_json::from_value::<crate::config::CursorKind>(serde_json::Value::String(
                            v.trim().into(),
                        )) {
                            Ok(k) => {
                                self.config.cursor = k;
                            }
                            Err(_) => {
                                self.toast("The cursor: line, block, sentence, text, margin, or none");
                            }
                        }
                    }
                    "code_header" => {
                        self.config.code_header = !matches!(v.trim(), "false" | "off" | "no");
                        self.layout_dirty = true;
                    }
                    "address_bar" => {
                        self.config.address_bar = !matches!(v.trim(), "false" | "off" | "no");
                        self.compute_geo(self.geo.frame);
                    }
                    "line_numbers" | "numbers" => {
                        match serde_json::from_value::<crate::config::LineNumbers>(serde_json::Value::String(
                            v.trim().into(),
                        )) {
                            Ok(n) => {
                                self.config.line_numbers = n;
                                self.compute_geo(self.geo.frame);
                            }
                            Err(_) => self.toast("Line numbers: off, absolute, relative, or both"),
                        }
                    }
                    "guides" => {
                        match serde_json::from_value::<crate::config::Guides>(serde_json::Value::String(
                            v.trim().into(),
                        )) {
                            Ok(g) => self.config.outline.guides = g,
                            Err(_) => self.toast("The outline's guides: rounded, square, or none"),
                        }
                    }
                    other => self.toast(format!("Unknown setting {other}")),
                }
            }
            "mouse" => {
                self.mouse = arg != "off";
                self.mouse_changed = true;
            }
            "images" if arg.is_empty() => {
                let state = if self.images_on { "on" } else { "off" };
                self.toast(format!("Images {state}: {}", self.images.describe()));
            }
            "images" => {
                self.images_on = arg != "off" && self.images.enabled();
                self.layout_dirty = true;
                self.needs_clear = true;
            }
            "target" | "send" => match arg {
                "tmux" => self.pick(PickAction::SendTo(SendTo::Tmux)),
                "terminal" | "term" => self.pick(PickAction::SendTo(SendTo::Terminal)),
                "clipboard" | "copy" => self.pick(PickAction::SendTo(SendTo::Clipboard)),
                "auto" => {
                    self.send_to = None;
                    self.toast(format!("Commands go to: {}", self.target_label()));
                }
                "" => self.open_targets(),
                other => self.toast(format!("Unknown target {other} (tmux, terminal, clipboard)")),
            },
            "run" => match arg {
                "docker" => self.pick(PickAction::RunIn(RunIn::Docker)),
                "local" => self.pick(PickAction::RunIn(RunIn::Local)),
                _ => self.toast("Usage: :run docker or :run local"),
            },
            "terminal" | "term" => self.toggle_terminal(),
            "sidebar" | "outline" => self.action(Action::ToggleSidebar, None),
            // `:help rg`: its --help; `:help` alone: the keys
            "help" | "h" if !arg.is_empty() => {
                self.open_book(&crate::address::Address::Help(arg.trim().to_string()).to_string());
            }
            "help" | "h" | "keys" => self.goto_tab(4),
            "history" => self.open_history_picker(),
            "fold" => self.fold_all(true),
            "unfold" => self.fold_all(false),
            "bookmark" | "mark" => self.add_bookmark(),
            "bookmarks" | "marks" => self.open_bookmarks(),
            "web" | "browser" => self.open_web(),
            "next" | "n" => self.chapter_step(1),
            "prev" | "previous" | "p" => self.chapter_step(-1),
            "copy" | "yank" | "y" => match arg {
                "output" => self.yank_cursor('o'),
                "block" => self.yank_cursor('b'),
                _ => self.yank_cursor('c'),
            },
            "download" => self.start_download(),
            "zen" => self.toggle_zen(),
            "focus" => {
                use crate::config::FocusKind;
                match arg {
                    "none" => self.config.focus = FocusKind::None,
                    "paragraph" | "para" => self.config.focus = FocusKind::Paragraph,
                    "sentence" => self.config.focus = FocusKind::Sentence,
                    "line" => self.config.focus = FocusKind::Line,
                    _ => {
                        self.config.focus = self.config.focus.next();
                    }
                }
                self.toast(format!("Focus: {}", self.config.focus.name()));
            }
            "" => {}
            other => {
                if let Some(h) = self.book.find(input) {
                    self.goto(&h, None, true);
                } else {
                    self.toast(format!("Unknown command :{other} (try :help)"));
                }
            }
        }
    }

    /// Subscribe to a feed: add it to `library.toml`. With no arg, uses the
    /// feed found on the current web page (if any).
    pub(crate) fn subscribe_feed(&mut self, arg: &str) {
        let (url, title) = if arg.is_empty() {
            match self.pending_feed.clone() {
                Some(pair) => pair,
                None => {
                    self.toast("No feed found on this page (open a web page with a feed first)");
                    return;
                }
            }
        } else {
            // arg is a URL; fetch the title from the feed
            (arg.to_string(), String::new())
        };
        let Some(list) = crate::library::user_path() else {
            self.toast("Can't find your library.toml (is TOMES_HOME set?)");
            return;
        };
        match crate::feed::subscribe_feed(&url, &title, &list) {
            Ok(()) => {
                self.pending_feed = None;
                self.toast(format!("Subscribed · added to {}", list.display()));
            }
            Err(e) if e.to_string().contains("already") => {
                self.toast(format!("Already subscribed to {url}"));
            }
            Err(e) => self.toast(format!("Can't subscribe: {e}")),
        }
    }

    /// Toggle Zen mode: `Space z` or `:zen`.
    /// Entering saves the current cursor and focus kind; leaving restores them.
    pub(crate) fn toggle_zen(&mut self) {
        if self.zen {
            // Leaving Zen mode: restore saved cursor and focus
            if let Some(c) = self.zen_saved_cursor.take() {
                self.config.cursor = c;
            }
            if let Some(f) = self.zen_saved_focus.take() {
                self.config.focus = f;
            }
            self.zen = false;
            self.compute_geo(self.geo.frame);
            self.layout_dirty = true;
            self.toast("Zen mode off");
        } else {
            // Entering Zen mode: save current cursor and focus, apply zen overrides
            self.zen_saved_cursor = Some(self.config.cursor);
            self.zen_saved_focus = Some(self.config.focus);
            self.zen = true;
            self.compute_geo(self.geo.frame);
            self.layout_dirty = true;
            self.toast("Zen mode · Space z exits");
        }
    }

    /// Save the current page as Markdown. `arg` is an optional file path;
    /// default is the page title slugified, in the current directory.
    pub(crate) fn save_page(&mut self, arg: &str) {
        let page = Arc::clone(&self.page);
        let md = crate::save::page_to_markdown(&page);
        let path = if arg.is_empty() {
            // Sanitize the page title into a filename
            let slug: String = page
                .title
                .chars()
                .map(|c| if c.is_alphanumeric() || c == '-' { c } else { '-' })
                .collect::<String>()
                .split('-')
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("-")
                .to_lowercase();
            let name = if slug.is_empty() { "page".to_string() } else { slug };
            std::path::PathBuf::from(format!("{name}.md"))
        } else {
            if let Some(rest) = arg.strip_prefix("~/") {
                dirs::home_dir().map(|h| h.join(rest)).unwrap_or_else(|| std::path::PathBuf::from(arg))
            } else {
                std::path::PathBuf::from(arg)
            }
        };
        match std::fs::write(&path, md.as_bytes()) {
            Ok(()) => {
                let abs = path.canonicalize().unwrap_or(path);
                self.toast(format!("Saved to {}", abs.display()));
            }
            Err(e) => self.toast(format!("Can't save: {e}")),
        }
    }
}

const ALL_COMMANDS: &[&str] = &[
    "quit",
    "welcome",
    "explore",
    "note",
    "toc",
    "chapter",
    "tool",
    "man",
    "tldr",
    "doc",
    "hn",
    "slashdot",
    "lobsters",
    "wikipedia",
    "arxiv",
    "find",
    "colors",
    "scheme",
    "style",
    "light",
    "dark",
    "width",
    "set",
    "mouse",
    "images",
    "info",
    "refresh",
    "reload",
    "target",
    "run",
    "terminal",
    "sidebar",
    "help",
    "history",
    "fold",
    "unfold",
    "bookmark",
    "bookmarks",
    "web",
    "next",
    "prev",
    "copy",
    "save",
    "settings",
    "subscribe",
    "download",
    "zen",
    "focus",
];

/// Commands that require a service; filtered out when it's off
/// The commands that open a source, and whether only with something after
/// them (`:info` alone is about this book, `:help` alone lists the keys)
const SOURCE_COMMANDS: &[(&[&str], crate::config::Service, bool)] = {
    use crate::config::Service::*;
    &[
        (&["man"], Man, false),
        (&["tldr"], Tldr, false),
        (&["doc", "docs"], Devdocs, false),
        (&["hn"], HackerNews, false),
        (&["slashdot"], Slashdot, false),
        (&["lobsters"], Lobsters, false),
        (&["wikipedia", "wp", "wiki"], Wikipedia, false),
        (&["arxiv"], Arxiv, false),
        (&["info"], Info, true),
        (&["help", "h"], Help, true),
    ]
};

/// The source a command opens (`:hn`), when it opens one
fn source_of_command(cmd: &str, arg: &str) -> Option<crate::config::Service> {
    SOURCE_COMMANDS
        .iter()
        .find(|(names, _, with_arg)| names.contains(&cmd) && (!with_arg || !arg.is_empty()))
        .map(|(_, svc, _)| *svc)
}

/// The commands to complete: not those of a source that's off
fn enabled_commands() -> Vec<&'static str> {
    ALL_COMMANDS.iter().filter(|c| source_of_command(c, "").is_none_or(crate::config::enabled)).copied().collect()
}

pub(crate) fn complete_command(input: &str) -> Option<String> {
    if let Some(prefix) = input.strip_prefix("style ") {
        let names: Vec<String> =
            crate::style::presets().into_iter().map(|p| p.name).filter(|n| n.starts_with(prefix.trim())).collect();
        return match names.as_slice() {
            [one] => Some(format!("style {one}")),
            _ => None,
        };
    }
    if let Some(prefix) = input.strip_prefix("scheme ") {
        let names: Vec<String> =
            crate::schemes::all().into_iter().map(|s| s.name).filter(|n| n.starts_with(prefix.trim())).collect();
        return match names.as_slice() {
            [one] => Some(format!("scheme {one}")),
            [] => None,
            many => {
                // As far as they agree
                let first = &many[0];
                let n = (0..first.len())
                    .take_while(|i| many.iter().all(|m| m.as_bytes().get(*i) == first.as_bytes().get(*i)))
                    .count();
                Some(format!("scheme {}", &first[..n]))
            }
        };
    }
    if input.contains(' ') {
        return None;
    }
    let commands = enabled_commands();
    let m: Vec<&&str> = commands.iter().filter(|c| c.starts_with(input)).collect();
    if m.len() == 1 {
        return Some(format!("{} ", m[0]));
    }
    None
}
