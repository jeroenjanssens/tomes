use super::*;

impl App {
    // ---------------------------------------------------------------- colors

    /// What `Space c` switches to: terminal → book → scheme (the book's
    /// colors only when it has its own)
    pub(crate) fn next_colors(&self) -> ColorMode {
        match self.theme.mode {
            ColorMode::Terminal if self.theme_needs_palettes() => ColorMode::Book,
            ColorMode::Terminal | ColorMode::Book => ColorMode::Scheme,
            ColorMode::Scheme => ColorMode::Terminal,
        }
    }

    pub fn set_colors(&mut self, mode: ColorMode) {
        self.theme.mode = mode;
        self.state.colors = Some(mode);
        self.needs_clear = true;
        // A style can lay things out differently per mode
        self.layout_dirty = true;
    }

    /// `:reload`: read the style in config.toml again
    pub(crate) fn reload_config(&mut self) {
        let (config, error) = Config::load();
        if let Some(e) = error {
            self.toast(format!("Config error: {e}"));
            return;
        }
        let (sheet, warnings) = config.style_sheet();
        *self.loaded = config.clone();
        self.config.style = config.style;
        self.theme.sheet = std::sync::Arc::new(sheet);
        self.layout_dirty = true;
        self.needs_clear = true;
        self.build_sidebar();
        match warnings.first() {
            Some(w) if warnings.len() > 1 => {
                self.toast(format!("Style: {w} (and {} more: tomes config --check)", warnings.len() - 1))
            }
            Some(w) => self.toast(format!("Style: {w}")),
            None => self.toast("Reloaded the style from config.toml"),
        }
    }

    /// Light or dark. With the terminal's colors the terminal decides the
    /// background, so this switches to the book's colors (or a scheme)
    pub(crate) fn set_dark(&mut self, dark: bool) {
        if self.theme.mode == ColorMode::Terminal {
            let mode = if self.theme_needs_palettes() { ColorMode::Book } else { ColorMode::Scheme };
            self.set_colors(mode);
        }
        self.theme.dark = dark;
        self.state.dark = Some(dark);
        self.needs_clear = true;
        self.layout_dirty = true;
    }

    pub(crate) fn colors_message(&self) -> String {
        let shade = if self.theme.dark { "dark" } else { "light" };
        match self.theme.mode {
            ColorMode::Terminal => "Colors: your terminal's palette (Space c: the next colors)".into(),
            ColorMode::Book => format!("Colors: the book's {shade} palette (Space c: the next colors)"),
            ColorMode::Scheme => {
                format!(
                    "Colors: the scheme {} (Space C: another scheme, Space l: light or dark)",
                    self.theme.scheme_name()
                )
            }
        }
    }

    /// Use a scheme: for dark or light, whichever it is, and switch to it
    pub(crate) fn use_scheme(&mut self, s: &crate::schemes::Scheme) {
        self.theme.set_scheme(&s.name, s.palette);
        if s.dark() {
            self.state.dark_scheme = Some(s.name.clone());
        } else {
            self.state.light_scheme = Some(s.name.clone());
        }
        self.set_colors(ColorMode::Scheme);
        self.theme.dark = s.dark();
        self.state.dark = Some(s.dark());
        self.state.mark_dirty();
    }

    /// A style preset, and its changes in `[style]` on top (`:style NAME`)
    pub(crate) fn set_style(&mut self, name: &str) -> Result<(), String> {
        let (sheet, warnings) = self.config.style_sheet_with(Some(name), None);
        if let Some(w) = warnings.iter().find(|w| w.line.is_none()) {
            return Err(w.message.clone());
        }
        self.theme.sheet = std::sync::Arc::new(sheet);
        // The style's outline width, unless you dragged its edge
        if self.state.sidebar_width.is_none() {
            self.outline.width = self.theme.props(crate::style::Element::Sidebar).width.unwrap_or(34);
        }
        self.layout_dirty = true;
        self.needs_clear = true;
        self.build_sidebar();
        Ok(())
    }

    pub(crate) fn use_style(&mut self, name: &str) {
        match self.set_style(name) {
            Ok(()) => {
                self.state.style = Some(name.to_string());
                self.state.mark_dirty();
                let configured = self.config.style.contains_key("preset");
                self.toast(if configured {
                    format!("Style: {name} (preset in config.toml chooses the style when tomes starts)")
                } else {
                    format!("Style: {name} (Space S: another style)")
                });
            }
            Err(e) => self.toast(e),
        }
    }

    /// What the toggles popup lists: (action, name, on)
    pub(crate) fn toggles(&self) -> Vec<(Action, &'static str, bool)> {
        vec![
            (Action::ToggleImages, "Images", self.images_on),
            (Action::ToggleMouse, "Mouse", self.mouse),
            (Action::ToggleSidebar, "Outline", self.outline.is_visible()),
            (Action::ToggleOutlineWrap, "Outline: wrap long titles", self.outline.wrap),
            (Action::ToggleOutlineMarks, "Outline: ✓ after chapters you've read", self.outline.marks),
            (Action::ToggleReadingTime, "Reading time in the status line", self.reading_time),
            (Action::ToggleCodeStyle, "Code blocks with a border or round corners", self.theme.code_border),
            (Action::ToggleSmoothScroll, "Smooth scrolling", self.config.smooth_scroll),
            (Action::ToggleDark, "Dark", self.theme.dark),
        ]
    }

    /// The settings as they are now, and as `config.toml` had them (`None`:
    /// not there, so the state keeps your choice): (name, now, in the file)
    pub(crate) fn settings(&self) -> Vec<(&'static str, toml::Value, Option<toml::Value>)> {
        use toml::Value::{Boolean as B, Integer as I, String as S};
        let c = &self.loaded;
        let clip = |m: crate::clipboard::Method| {
            serde_json::to_value(m).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
        };
        vec![
            ("width", I(self.config.width as i64), Some(I(c.width as i64))),
            ("mouse", B(self.mouse), c.mouse.map(B)),
            ("sidebar", B(self.outline.is_visible()), c.sidebar.map(B)),
            ("sidebar_wrap", B(self.outline.wrap), c.sidebar_wrap.map(B)),
            ("sidebar_marks", B(self.outline.marks), c.sidebar_marks.map(B)),
            ("reading_time", B(self.reading_time), c.reading_time.map(B)),
            ("dark", B(self.theme.dark), c.dark.map(B)),
            ("code_blocks", S(self.code_style_name().into()), c.code_blocks.clone().map(S)),
            ("cursor", S(self.config.cursor.name().into()), Some(S(c.cursor.name().into()))),
            ("address_bar", B(self.config.address_bar), Some(B(c.address_bar))),
            ("code_header", B(self.config.code_header), Some(B(c.code_header))),
            ("line_numbers", S(self.config.line_numbers.name().into()), Some(S(c.line_numbers.name().into()))),
            ("focus", S(self.config.focus.name().into()), Some(S(c.focus.name().into()))),
            ("smooth_scroll", B(self.config.smooth_scroll), Some(B(c.smooth_scroll))),
            ("scrolloff", I(self.config.scrolloff as i64), Some(I(c.scrolloff as i64))),
            ("fold_output_after", I(self.config.fold_output_after as i64), Some(I(c.fold_output_after as i64))),
            ("hyperlinks", B(self.config.hyperlinks), Some(B(c.hyperlinks))),
            ("terminal_position", S(self.config.terminal_position.clone()), Some(S(c.terminal_position.clone()))),
            ("clipboard", S(clip(self.config.clipboard)), Some(S(clip(c.clipboard)))),
            ("keys_preset", S(self.config.keys_preset.clone()), Some(S(c.keys_preset.clone()))),
            (
                "outline.guides",
                S(self.config.outline.guides.name().into()),
                Some(S(self.loaded.outline.guides.name().into())),
            ),
            (
                "outline.show",
                toml::Value::Array(self.config.outline.show.iter().map(|s| toml::Value::String(s.clone())).collect()),
                Some(toml::Value::Array(
                    self.loaded.outline.show.iter().map(|s| toml::Value::String(s.clone())).collect(),
                )),
            ),
        ]
    }

    /// `:save`: write the settings you changed to `config.toml` (only those
    /// lines; the rest of the file stays as it is)
    /// The settings that differ from config.toml's (the ones it has)
    pub fn changed_settings(&self) -> Vec<(&'static str, toml::Value)> {
        self.settings()
            .into_iter()
            .filter(|(_, now, was)| was.as_ref().is_some_and(|w| w != now))
            .map(|(k, now, _)| (k, now))
            .collect()
    }

    pub(crate) fn save_settings(&mut self) {
        let changed = self.changed_settings();
        // Tests never write anyone's configuration
        if cfg!(test) {
            return;
        }
        if changed.is_empty() {
            self.toast("Nothing to save: config.toml has these settings already (the others are kept for you)");
            return;
        }
        let Some(path) = crate::config::config_path() else { return };
        match crate::config::set_values(&path, &changed) {
            Ok(()) => {
                let names: Vec<&str> = changed.iter().map(|(k, _)| *k).collect();
                self.toast(format!("Saved {} in {}", names.join(", "), path.display()));
                if let (c, None) = Config::load() {
                    *self.loaded = c;
                }
            }
            Err(e) => self.toast(format!("Can't save: {e}")),
        }
    }

    /// `Space a`: read the page aloud from the cursor (not its code), with
    /// the system's speech; again: stop
    pub(crate) fn read_aloud(&mut self) {
        if let Some(mut c) = self.speech.take() {
            if c.try_wait().ok().flatten().is_none() {
                let _ = c.kill();
                self.toast("Stopped reading aloud");
                return;
            }
        }
        let text: String = self
            .layout
            .lines
            .iter()
            .skip(self.cursor)
            .filter(|l| l.fill.is_none() && l.edge.is_none())
            .map(|l| l.text())
            .collect::<Vec<_>>()
            .join("\n");
        if text.trim().is_empty() {
            self.toast("Nothing to read here");
            return;
        }
        match speak(&text) {
            Some((child, how)) => {
                self.speech = Some(child);
                self.toast(format!("Reading aloud ({how}) · Space a stops"));
            }
            None => self.toast("Nothing here reads aloud: install espeak-ng (or spd-say), or use macOS's say"),
        }
    }

    /// `8 min · 5 h left`: the rest of the chapter (from the top of the
    /// screen), and of the book (the pages that loaded), at 230 words a
    /// minute
    pub fn reading_time_label(&self) -> Option<String> {
        if !self.reading_time {
            return None;
        }
        let here: usize = self.layout.lines.iter().skip(self.top).map(|l| l.text().split_whitespace().count()).sum();
        let after: usize = match self.book.index_of(&self.page.href) {
            Some(i) => self.book.order[i + 1..].iter().filter_map(|h| self.page_words.get(h)).sum(),
            None => 0,
        };
        let minutes = |w: usize| (w as f64 / 230.0).ceil() as usize;
        let human = |m: usize| match m {
            0 => "<1 min".to_string(),
            m if m < 60 => format!("{m} min"),
            m if m < 600 => format!("{}.{} h", m / 60, (m % 60) / 6),
            m => format!("{} h", m / 60),
        };
        if here < 50 && after == 0 {
            return None;
        }
        Some(if after == 0 {
            format!("{} left", human(minutes(here)))
        } else {
            format!("{} · {} left", human(minutes(here)), human(minutes(here + after)))
        })
    }

    /// What a setting is now, for the command palette (`on`, `dark`, …)
    pub(crate) fn setting_of(&self, a: Action) -> Option<String> {
        if let Some((_, _, on)) = self.toggles().into_iter().find(|t| t.0 == a) {
            if a == Action::ToggleDark {
                return Some(if on { "dark" } else { "light" }.into());
            }
            return Some(if on { "on" } else { "off" }.into());
        }
        match a {
            Action::ToggleTerminal => Some(if self.term_visible { "shown" } else { "hidden" }.into()),
            Action::ToggleColors => Some(
                match self.theme.mode {
                    ColorMode::Terminal => "the terminal's",
                    ColorMode::Book => "the book's",
                    ColorMode::Scheme => "a scheme",
                }
                .into(),
            ),
            _ => None,
        }
    }

    /// The command palette (`Ctrl-p`, then `>`): every action and `:`
    /// command whose words match all of `query`'s, the ones whose name
    /// starts with it first
    pub(crate) fn palette_items(&self, query: &str) -> Vec<PickItem> {
        // `:` commands that aren't an action: (command, what it does, whether
        // it needs more typed after it)
        const COMMANDS: &[(&str, &str, bool)] = &[
            ("chapter NAME", "Go to a chapter by its name or number", true),
            ("tool NAME", "Go to a tool's section", true),
            ("find TEXT", "Search the whole book for TEXT", true),
            ("open LOCATION", "Open a book: a URL, a path, man:jq, tldr:tar, …", true),
            ("man NAME", "Open a man page", true),
            ("man", "All man pages, as one book", false),
            ("tldr NAME", "Open a command's tldr page", true),
            ("tldr", "All tldr pages, as one book", false),
            ("info NAME", "Open an info manual", true),
            ("info", "About this book: its format, address, and pages", false),
            ("hn", "Hacker News, with the comments", false),
            ("hn LIST", "Hacker News at a list: top, new, ask, show", true),
            ("slashdot", "Slashdot, with the comments", false),
            ("lobsters", "Lobsters (lobste.rs), with the comments", false),
            ("wikipedia TITLE", "A Wikipedia article (fr:Paris for another language)", true),
            ("help COMMAND", "A command's --help, as a page", true),
            ("doc NAME", "Look up NAME in the API docs (DevDocs) that fit: :doc open, :doc python open", true),
            ("docs", "The API docs (DevDocs): the ones you have, and all of them", false),
            ("arxiv NUMBER", "An arXiv paper (2401.04088): its HTML version, with the math", true),
            ("scheme NAME", "Use a color scheme", true),
            ("style NAME", "Use a style preset", true),
            ("colors terminal", "Colors: the terminal's", false),
            ("colors book", "Colors: the book's", false),
            ("colors scheme", "Colors: a color scheme", false),
            ("light", "Light mode", false),
            ("dark", "Dark mode", false),
            ("width N", "Make the text N columns wide", true),
            ("note TEXT", "A note on the paragraph at the cursor", true),
            ("target tmux", "Send commands to another tmux pane", false),
            ("target terminal", "Send commands to the terminal inside the reader", false),
            ("target clipboard", "Copy commands instead of sending them", false),
            ("target auto", "Send commands where it makes sense", false),
            ("run docker", "Run commands in the book's Docker image", false),
            ("run local", "Run commands on this computer", false),
            ("subscribe URL", "Add a feed to your library.toml", true),
            ("subscribe", "Subscribe to the feed on the page you're reading", false),
            ("refresh", "Fetch the book (a feed or a web book) again now", false),
            ("download", "Keep the whole book on this computer, to read offline", false),
            ("save", "Save the current page as Markdown (save FILE to name it)", false),
            ("settings", "Save the style settings you changed in config.toml", false),
            ("reload", "Read the configuration again", false),
            ("quit", "Quit", false),
        ];
        let words: Vec<String> = query.split_whitespace().map(|w| w.to_lowercase()).collect();
        let matches = |hay: &str| {
            let hay = hay.to_lowercase();
            words.iter().all(|w| hay.contains(w.as_str()))
        };
        let mut found: Vec<(bool, PickItem)> = Vec::new();
        let groups = crate::keys::groups();
        // In the help screen's groups, in their order
        for (group, &a) in groups.iter().flat_map(|(g, acts)| acts.iter().map(move |a| (*g, a))) {
            if matches!(a, Action::Commands | Action::Command) {
                continue;
            }
            // `Looks · toggle-dark · Space l · dark`
            let keys = self.keymap.keys_for(a);
            let mut detail = vec![group.to_string(), a.name().to_string()];
            if !keys.is_empty() {
                detail.push(keys.join("  "));
            }
            if let Some(s) = self.setting_of(a) {
                detail.push(s);
            }
            let detail = detail.join(" · ");
            if matches(&format!("{} {detail}", a.help())) {
                let first = words.first().is_some_and(|w| a.name().starts_with(w.as_str()));
                let icon = if self.setting_of(a).is_some() { "⚙" } else { "›" };
                found.push((
                    first,
                    PickItem { icon: icon.into(), text: a.help().into(), detail, action: PickAction::Run(a) },
                ));
            }
        }
        for (cmd, what, more) in COMMANDS {
            let hay = format!("{what} :{cmd}");
            if matches(&hay) {
                let name = cmd.split(' ').next().unwrap_or(cmd);
                let first = words.first().is_some_and(|w| name.starts_with(w.as_str()));
                let action = if *more {
                    // `man NAME`: type the name on the command line
                    let fixed: Vec<&str> = cmd.split(' ').take_while(|w| w.chars().any(|c| c.is_lowercase())).collect();
                    let fixed = fixed.join(" ").split('=').next().unwrap_or("").to_string();
                    let sep = if cmd.contains('=') { "=" } else { " " };
                    PickAction::Prompt(format!("{fixed}{sep}"))
                } else {
                    PickAction::Exec(cmd.to_string())
                };
                found.push((
                    first,
                    PickItem { icon: ":".into(), text: (*what).into(), detail: format!(":{cmd}"), action },
                ));
            }
        }
        // The settings that are only in config.toml: what they are now, and
        // `:set` to change one
        let now: std::collections::HashMap<&str, String> = self
            .settings()
            .into_iter()
            .map(|(k, v, _)| (k, v.as_str().map(String::from).unwrap_or_else(|| v.to_string())))
            .collect();
        for (set, key, what, choices) in [
            ("scrolloff", "scrolloff", "Lines kept around the cursor", "a number"),
            ("fold", "fold_output_after", "Output longer than this many lines is folded", "a number"),
            ("hyperlinks", "hyperlinks", "Clickable links (OSC 8)", "on, off"),
            ("terminal", "terminal_position", "Where the terminal goes", "auto, bottom, right"),
            ("clipboard", "clipboard", "How copying works", "auto, system, tmux, osc52"),
            ("keys", "keys_preset", "The keys", "vim, less"),
            ("smooth", "smooth_scroll", "Smooth scrolling", "on, off"),
        ] {
            let value = now.get(key).cloned().unwrap_or_default();
            let value = match value.as_str() {
                "true" => "on".to_string(),
                "false" => "off".to_string(),
                v => v.to_string(),
            };
            let hay = format!("{what} setting :set {set} {key} {choices}");
            if matches(&hay) {
                let first = words.first().is_some_and(|w| set.starts_with(w.as_str()));
                found.push((
                    first,
                    PickItem {
                        icon: "⚙".into(),
                        text: format!("{what} ({choices})"),
                        detail: format!(":set {set}= · now {value}"),
                        action: PickAction::Prompt(format!("set {set}=")),
                    },
                ));
            }
        }
        // Names that start with what you typed first, then the ones you used
        // lately (the last first); the order stays otherwise
        let recent = |it: &PickItem| {
            let id = match &it.action {
                PickAction::Run(a) => a.name().to_string(),
                PickAction::Exec(c) => format!(":{c}"),
                PickAction::Prompt(c) => format!(":{c}"),
                _ => String::new(),
            };
            self.state.recent_commands.iter().position(|r| *r == id).unwrap_or(usize::MAX)
        };
        found.sort_by_key(|(first, it)| (!first || words.is_empty(), recent(it)));
        found.into_iter().map(|(_, it)| it).collect()
    }

    /// A command from the palette, for the next time: the last 20, the last
    /// first
    pub(crate) fn used_command(&mut self, id: &str) {
        let r = &mut self.state.recent_commands;
        r.retain(|x| x != id);
        r.insert(0, id.to_string());
        r.truncate(20);
        self.state.mark_dirty();
    }

    /// `Space p`: the command palette
    pub(crate) fn open_commands(&mut self) {
        self.open_find();
        if let Mode::Picker(p) = &mut self.mode {
            p.input = ">".into();
        }
        self.update_search();
    }

    /// `Space T`: settings to switch on and off; `Enter` switches one and
    /// the popup stays open
    pub(crate) fn open_toggles(&mut self) {
        let keep = match &self.mode {
            Mode::Picker(p) if p.kind == PickerKind::Toggles => p.selected,
            _ => 0,
        };
        let items = self
            .toggles()
            .into_iter()
            .map(|(a, name, on)| PickItem {
                icon: if on { "●".into() } else { "○".into() },
                text: name.into(),
                detail: if on { "on".into() } else { "off".into() },
                action: PickAction::Toggle(a),
            })
            .collect();
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Toggles,
            title: " Settings (Enter switches one) ".into(),
            input: String::new(),
            items,
            selected: keep,
            scroll: 0,
        });
    }

    /// `Space S`: every preset, previewed on the page as you move
    pub(crate) fn open_styles(&mut self) {
        let current = self.theme.sheet.preset.clone().unwrap_or_else(|| "default".into());
        let items: Vec<PickItem> = crate::style::presets()
            .into_iter()
            .map(|p| PickItem {
                icon: if p.name == current { "▸".into() } else { " ".into() },
                text: p.name.clone(),
                detail: if p.yours { format!("{} · yours", p.description) } else { p.description },
                action: PickAction::Style(p.name),
            })
            .collect();
        let selected = items.iter().position(|i| i.icon == "▸").unwrap_or(0);
        self.before_preview = Some(self.theme.clone());
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Styles,
            title: " Styles (previewed as you move) ".into(),
            input: String::new(),
            items,
            selected,
            scroll: 0,
        });
        self.preview_style();
    }

    pub(crate) fn preview_style(&mut self) {
        let Mode::Picker(p) = &self.mode else { return };
        if p.kind != PickerKind::Styles {
            return;
        }
        let vis = Self::filtered_items(p);
        let Some(PickAction::Style(name)) = vis.get(p.selected).map(|i| p.items[*i].action.clone()) else { return };
        let _ = self.set_style(&name);
    }

    /// `Space C`: every scheme, previewed on the page as you move
    pub(crate) fn open_schemes(&mut self) {
        let schemes = crate::schemes::all();
        let current = (self.theme.mode == ColorMode::Scheme).then(|| self.theme.scheme_name().to_string());
        let mut items = Vec::new();
        // Dark ones first, then light ones
        for dark in [true, false] {
            for s in schemes.iter().filter(|s| s.dark() == dark) {
                items.push(PickItem {
                    icon: if current.as_deref() == Some(&s.name) { "▸".into() } else { " ".into() },
                    text: s.name.clone(),
                    detail: format!("{}{}", if dark { "dark" } else { "light" }, if s.yours { " · yours" } else { "" }),
                    action: PickAction::Scheme(s.name.clone()),
                });
            }
        }
        let selected = items.iter().position(|i| i.icon == "▸").unwrap_or(0);
        self.before_preview = Some(self.theme.clone());
        self.schemes = schemes;
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Schemes,
            title: " Color schemes (previewed as you move) ".into(),
            input: String::new(),
            items,
            selected,
            scroll: 0,
        });
        self.preview_scheme();
    }

    /// Show the scheme that's selected in the picker
    pub(crate) fn preview_scheme(&mut self) {
        let Mode::Picker(p) = &self.mode else { return };
        if p.kind != PickerKind::Schemes {
            return;
        }
        let vis = Self::filtered_items(p);
        let Some(PickAction::Scheme(name)) = vis.get(p.selected).map(|i| p.items[*i].action.clone()) else { return };
        if let Some(s) = self.schemes.iter().find(|s| s.name == name) {
            self.theme.set_scheme(&s.name, s.palette);
            self.theme.mode = ColorMode::Scheme;
            self.theme.dark = s.dark();
            self.needs_clear = true;
            self.layout_dirty = true;
        }
    }

    /// Put the colors back when the scheme picker closes without a choice
    pub(crate) fn end_preview(&mut self) {
        if self.before_preview.is_some()
            && !matches!(&self.mode, Mode::Picker(p) if matches!(p.kind, PickerKind::Schemes | PickerKind::Styles))
        {
            if let Some(t) = self.before_preview.take() {
                self.theme = t;
                self.needs_clear = true;
                self.layout_dirty = true;
            }
        }
    }

    pub(crate) fn open_chapters(&mut self) {
        let items = self
            .book
            .info
            .chapters
            .iter()
            .filter(|c| !c.is_part)
            .map(|c| PickItem {
                icon: if c.href == self.page.href { "▸".into() } else { " ".into() },
                text: match &c.number {
                    Some(n) => format!("{n}  {}", c.title),
                    None => c.title.clone(),
                },
                detail: String::new(),
                action: PickAction::Entry(c.href.clone(), c.anchor.clone()),
            })
            .collect::<Vec<_>>();
        let selected = items.iter().position(|i| i.icon == "▸").unwrap_or(0);
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Chapters,
            title: " Chapters ".into(),
            input: String::new(),
            items,
            selected,
            scroll: 0,
        });
    }

    pub(crate) fn open_bookmarks(&mut self) {
        let key = self.book.source.key();
        let bms = self.state.books.get(&key).map(|b| b.bookmarks.clone()).unwrap_or_default();
        if bms.is_empty() {
            self.toast("No bookmarks yet (B adds one)");
            return;
        }
        let items = bms
            .iter()
            .rev()
            .map(|b| PickItem {
                icon: "★".into(),
                text: b.label.clone(),
                detail: self.book.label(&b.at.page),
                action: PickAction::Location(b.at.clone()),
            })
            .collect();
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Bookmarks,
            title: " Bookmarks (d deletes) ".into(),
            input: String::new(),
            items,
            selected: 0,
            scroll: 0,
        });
    }

    pub(crate) fn open_targets(&mut self) {
        let mut items = Vec::new();
        if tmux::inside() {
            items.push(PickItem {
                icon: "⧉".into(),
                text: "tmux: the last active pane in this window".into(),
                detail: String::new(),
                action: PickAction::SendTo(SendTo::Tmux),
            });
            for (id, label) in tmux::other_panes() {
                items.push(PickItem {
                    icon: " ".into(),
                    text: format!("tmux pane {label}"),
                    detail: id.clone(),
                    action: PickAction::Pane(id),
                });
            }
        }
        items.push(PickItem {
            icon: "▣".into(),
            text: "The terminal in the reader".into(),
            detail: String::new(),
            action: PickAction::SendTo(SendTo::Terminal),
        });
        if self.toolbox_image().is_some() && !in_toolbox() {
            items.push(PickItem {
                icon: " ".into(),
                text: "  … running the Data Science Toolbox (Docker)".into(),
                detail: String::new(),
                action: PickAction::RunIn(RunIn::Docker),
            });
            items.push(PickItem {
                icon: " ".into(),
                text: "  … running a shell on this machine".into(),
                detail: String::new(),
                action: PickAction::RunIn(RunIn::Local),
            });
        }
        items.push(PickItem {
            icon: "⎘".into(),
            text: "The clipboard".into(),
            detail: String::new(),
            action: PickAction::SendTo(SendTo::Clipboard),
        });
        self.mode = Mode::Picker(Picker {
            kind: PickerKind::Targets,
            title: " Send commands to ".into(),
            input: String::new(),
            items,
            selected: 0,
            scroll: 0,
        });
    }

    pub fn filtered_items(p: &Picker) -> Vec<usize> {
        if matches!(p.kind, PickerKind::Search { .. }) || p.input.is_empty() {
            return (0..p.items.len()).collect();
        }
        let q = p.input.to_lowercase();
        (0..p.items.len())
            .filter(|i| {
                let it = &p.items[*i];
                it.text.to_lowercase().contains(&q)
            })
            .collect()
    }

    pub(crate) fn pick(&mut self, action: PickAction) {
        self.mode = Mode::Normal;
        match action {
            PickAction::Goto { page, unit, query } => {
                self.push_jump();
                self.folded.remove(&page);
                self.goto_location(&Location { page: page.clone(), unit, offset: 0 }, false);
                // Put the cursor on the line with the match, and highlight it
                if let Some(q) = query {
                    let q = q.trim_start_matches(['#', '$', '@', '!', '^']).trim().to_string();
                    let first = q.split_whitespace().next().unwrap_or("").to_lowercase();
                    let start = self.cursor;
                    let mut l = start;
                    while l < self.layout.lines.len() && self.layout.lines[l].unit == unit {
                        if !first.is_empty() && self.layout.lines[l].text().to_lowercase().contains(&first) {
                            self.cursor = l;
                            break;
                        }
                        l += 1;
                    }
                    if !first.is_empty() {
                        self.search = Some(SearchState { pattern: first, hits: Vec::new() });
                        self.refresh_search();
                    }
                    self.top = self.cursor.saturating_sub(self.view_h() / 3);
                    self.clamp();
                }
            }
            PickAction::Entry(href, anchor) => self.goto(&href, anchor.as_deref(), true),
            PickAction::Location(loc) => self.goto_location(&loc, true),
            PickAction::SendTo(s) => {
                self.send_to = Some(s);
                if s == SendTo::Tmux {
                    self.tmux_pane = None;
                }
                self.toast(format!("Commands go to: {}", self.target_label()));
            }
            PickAction::Pane(id) => {
                self.send_to = Some(SendTo::Tmux);
                self.tmux_pane = Some(id.clone());
                self.toast(format!("Commands go to tmux pane {id}"));
            }
            PickAction::Man(spec) => self.open_man(&spec),
            PickAction::BookGoto { location, key, page, unit, query } => {
                let goto = PickAction::Goto { page, unit, query: Some(query) };
                if key == self.book.source.key() {
                    self.pick(goto);
                } else {
                    let read = self.read_state(&location);
                    let l = location.clone();
                    self.load_book(
                        OpenRequest { location, from: OpenedFrom::Link, then: AfterOpen::GoTo(goto) },
                        move || {
                            let source = crate::source::open_location(&l)?;
                            source.set_read_state(read);
                            Ok(source)
                        },
                    );
                }
            }
            PickAction::Run(a) => {
                self.used_command(a.name());
                self.action(a, None);
            }
            PickAction::Exec(cmd) => {
                self.used_command(&format!(":{cmd}"));
                self.run_command(&cmd);
            }
            PickAction::Prompt(start) => {
                self.used_command(&format!(":{start}"));
                self.mode = Mode::Command { input: start };
            }
            PickAction::Toggle(a) => {
                self.action(a, None);
                let at = self.toggles().iter().position(|t| t.0 == a).unwrap_or(0);
                self.open_toggles();
                if let Mode::Picker(p) = &mut self.mode {
                    p.selected = at;
                }
            }
            PickAction::BookKind(kind) => {
                self.mode = crate::app::Mode::Normal;
                self.start_book_kind_outline(kind);
            }
            PickAction::ToggleKind(kind) => {
                let key = kind.show_key().to_string();
                let was_on = self.config.outline.show.iter().any(|s| s == &key);
                if was_on {
                    self.config.outline.show.retain(|s| s != &key);
                } else {
                    self.config.outline.show.push(key.clone());
                }
                self.build_sidebar();
                // Reopen the picker so the ● / ○ updates
                let at_kind = kind;
                self.open_outline_kinds_picker();
                if let Mode::Picker(p) = &mut self.mode {
                    if let Some(pos) =
                        p.items.iter().position(|it| matches!(&it.action, PickAction::ToggleKind(k) if *k == at_kind))
                    {
                        p.selected = pos;
                    }
                }
            }
            PickAction::Style(name) => {
                self.before_preview = None;
                self.use_style(&name);
            }
            PickAction::Scheme(name) => {
                if let Some(s) = self.schemes.iter().find(|s| s.name == name).cloned() {
                    self.before_preview = None;
                    self.use_scheme(&s);
                    self.toast(self.colors_message());
                }
            }
            PickAction::RunIn(r) => {
                self.state.run_in = Some(r);
                self.state.mark_dirty();
                self.send_to = Some(SendTo::Terminal);
                if let Some(t) = self.term.as_mut() {
                    t.kill();
                }
                self.term = None;
                self.spawn_terminal(r);
            }
            PickAction::HistoryIdx(i) => {
                if let Some(entry) = self.history.entries().get(i).cloned() {
                    self.history.set_idx(i);
                    self.navigate_to_entry(entry);
                }
            }
            PickAction::TryPage(href) => {
                if self.book.page(&href).is_some() {
                    self.goto(&href, None, false);
                }
            }
            PickAction::DocSwitch { slug, page } => {
                let doc_location = crate::address::Address::Docs(slug).to_string();
                let read = self.read_state(&doc_location);
                let l = doc_location.clone();
                self.load_book(
                    OpenRequest {
                        location: doc_location,
                        from: OpenedFrom::Command,
                        then: AfterOpen::GoTo(PickAction::TryPage(page)),
                    },
                    move || {
                        let source = crate::source::open_location(&l)?;
                        source.set_read_state(read);
                        Ok(source)
                    },
                );
            }
            PickAction::RemoveDownload(key, title) => {
                match crate::downloads::remove(&key) {
                    Ok(()) => {
                        self.toast(format!("Removed the download of {title}"));
                    }
                    Err(e) => {
                        self.toast(format!("Can't remove download of {title}: {e}"));
                    }
                }
                // Return to the library so the marks update
                self.open_library();
            }
            PickAction::DocRemoveFamily(family) => {
                let cache = crate::config::data_dir().map(|d| d.join("devdocs"));
                let catalog = crate::devdocs::catalog_cached();
                let have = crate::devdocs::downloaded();
                let mut removed = 0usize;
                for (slug, _) in &have {
                    let is_family = catalog
                        .iter()
                        .find(|d| d.slug == *slug)
                        .is_some_and(|d| d.family().to_lowercase() == family.to_lowercase());
                    if is_family {
                        if let Some(dir) = cache.as_ref().map(|c| c.join(slug)) {
                            if std::fs::remove_dir_all(&dir).is_ok() {
                                removed += 1;
                            }
                        }
                        // Remove from state
                        let key = crate::address::Address::Docs(slug.clone()).to_string();
                        self.state.books.remove(&key);
                    }
                }
                self.state.docs_versions.remove(&family.to_lowercase());
                self.state.mark_dirty();
                if removed > 0 {
                    self.toast(format!("Removed {removed} downloaded version(s) of {family}"));
                } else {
                    self.toast(format!("Nothing downloaded for {family}"));
                }
            }
        }
    }

    pub fn target_label(&self) -> String {
        match self.resolved_send_to() {
            SendTo::Tmux => match &self.tmux_pane {
                Some(p) => format!("tmux {p}"),
                None => "tmux".into(),
            },
            SendTo::Terminal => "terminal".into(),
            _ => "clipboard".into(),
        }
    }
}

/// Speak text with the system's speech: macOS's `say`, `espeak-ng`,
/// `espeak`, or `spd-say`; the program, and which one
fn speak(text: &str) -> Option<(std::process::Child, &'static str)> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    // Tests never speak
    if cfg!(test) {
        return None;
    }
    let tries: [(&str, &[&str], bool); 4] = [
        ("say", &["-f", "-"], true),
        ("espeak-ng", &["--stdin"], true),
        ("espeak", &["--stdin"], true),
        ("spd-say", &["--wait"], false),
    ];
    for (prog, args, stdin) in tries {
        let mut cmd = Command::new(prog);
        cmd.args(args).stdout(Stdio::null()).stderr(Stdio::null());
        if !stdin {
            cmd.arg(text);
        }
        let Ok(mut child) = cmd.stdin(if stdin { Stdio::piped() } else { Stdio::null() }).spawn() else { continue };
        if stdin {
            if let Some(mut s) = child.stdin.take() {
                let t = text.to_string();
                std::thread::spawn(move || {
                    let _ = s.write_all(t.as_bytes());
                });
            }
        }
        return Some((child, prog));
    }
    None
}
