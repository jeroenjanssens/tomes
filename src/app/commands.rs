use super::*;

impl App {
    pub fn run_command(&mut self, input: &str) {
        let input = input.trim();
        let (cmd, arg) = match input.split_once(' ') {
            Some((c, a)) => (c, a.trim()),
            None => (input, ""),
        };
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
                if !crate::config::enabled(crate::config::Service::Info) {
                    self.toast("info is off (sources in config.toml)");
                    return;
                }
                self.open_book(&format!("{}{arg}", crate::info::PREFIX));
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
            "open" | "o" | "e" | "book" | "library" if !arg.is_empty() || cmd != "e" => self.open_book(arg),
            "ch" | "chapter" | "c" => match self.book.find(arg) {
                Some(h) => self.goto(&h, None, true),
                None => self.toast(format!("No chapter {arg:?}")),
            },
            "man" if !arg.is_empty() => {
                if !crate::config::enabled(crate::config::Service::Man) {
                    self.toast("man is off (sources in config.toml)");
                    return;
                }
                let spec = arg.split_whitespace().rev().collect::<Vec<_>>();
                let spec = match spec.as_slice() {
                    [name, section] => format!("{name}.{section}"),
                    _ => arg.to_string(),
                };
                self.open_man(&spec);
            }
            "man" => {
                if !crate::config::enabled(crate::config::Service::Man) {
                    self.toast("man is off (sources in config.toml)");
                    return;
                }
                self.open_book(crate::man::PREFIX);
            }
            "save" | "w" | "write" => self.save_settings(),
            "note" => {
                let (a, b) = self.pending_note.take().unwrap_or((self.cursor, self.cursor));
                let note = arg.trim();
                self.highlight(a, b, Some(note.to_string()).filter(|n| !n.is_empty()));
            }
            "hn" => {
                if !crate::config::enabled(crate::config::Service::HackerNews) {
                    self.toast("Hacker News is off (sources in config.toml)");
                    return;
                }
                match crate::news::hn_list(arg.trim()) {
                    Some(url) => self.open_book(&url),
                    None => self.toast("Lists of Hacker News: top, new, ask, show"),
                }
            }
            "slashdot" => {
                if !crate::config::enabled(crate::config::Service::Slashdot) {
                    self.toast("Slashdot is off (sources in config.toml)");
                    return;
                }
                self.open_book("https://slashdot.org/");
            }
            "lobsters" => {
                if !crate::config::enabled(crate::config::Service::Lobsters) {
                    self.toast("Lobsters is off (sources in config.toml)");
                    return;
                }
                self.open_book("https://lobste.rs/");
            }
            "arxiv" if !arg.is_empty() => {
                if !crate::config::enabled(crate::config::Service::Arxiv) {
                    self.toast("arXiv is off (sources in config.toml)");
                    return;
                }
                self.open_book(&format!("{}{}", crate::arxiv::PREFIX, arg.trim()));
            }
            "wikipedia" | "wp" | "wiki" if !arg.is_empty() => {
                if !crate::config::enabled(crate::config::Service::Wikipedia) {
                    self.toast("Wikipedia is off (sources in config.toml)");
                    return;
                }
                self.open_book(&format!("{}{}", crate::wikipedia::PREFIX, arg.trim()));
            }
            "doc" | "docs" if !arg.is_empty() => {
                if !crate::config::enabled(crate::config::Service::Devdocs) {
                    self.toast("DevDocs is off (sources in config.toml)");
                    return;
                }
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
                if !crate::config::enabled(crate::config::Service::Devdocs) {
                    self.toast("DevDocs is off (sources in config.toml)");
                    return;
                }
                self.open_library();
                if let Mode::Library(lib) = &mut self.mode {
                    lib.section = crate::libpage::Section::Docs;
                }
            }
            "tldr" if !arg.is_empty() => {
                if !crate::config::enabled(crate::config::Service::Tldr) {
                    self.toast("tldr is off (sources in config.toml)");
                    return;
                }
                self.open_tldr(arg);
            }
            "tldr" => {
                if !crate::config::enabled(crate::config::Service::Tldr) {
                    self.toast("tldr is off (sources in config.toml)");
                    return;
                }
                self.open_book(crate::tldr::PREFIX);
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
                self.update_find();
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
                "border" => self.set_code_border(true),
                "fill" | "background" => self.set_code_border(false),
                _ => self.set_code_border(!self.theme.code_border),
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
                let (k, v) = arg.split_once('=').unwrap_or((arg, ""));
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
                if !crate::config::enabled(crate::config::Service::Help) {
                    self.toast("help is off (sources in config.toml)");
                    return;
                }
                self.open_book(&format!("{}{}", crate::cmdhelp::PREFIX, arg.trim()));
            }
            "help" | "h" | "keys" => self.mode = Mode::Help { scroll: 0 },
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
}

const ALL_COMMANDS: &[&str] = &[
    "quit",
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
];

/// Commands that require a service; filtered out when it's off
const SOURCE_COMMANDS: &[(&str, crate::config::Service)] = &[
    ("man", crate::config::Service::Man),
    ("tldr", crate::config::Service::Tldr),
    ("doc", crate::config::Service::Devdocs),
    ("hn", crate::config::Service::HackerNews),
    ("slashdot", crate::config::Service::Slashdot),
    ("lobsters", crate::config::Service::Lobsters),
    ("wikipedia", crate::config::Service::Wikipedia),
    ("arxiv", crate::config::Service::Arxiv),
    ("info", crate::config::Service::Info),
    ("help", crate::config::Service::Help),
];

fn enabled_commands() -> Vec<&'static str> {
    ALL_COMMANDS
        .iter()
        .filter(|&&c| {
            SOURCE_COMMANDS
                .iter()
                .find(|(cmd, _)| *cmd == c)
                .is_none_or(|(_, svc)| crate::config::enabled(*svc))
        })
        .copied()
        .collect()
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
