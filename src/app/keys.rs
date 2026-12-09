use super::commands::complete_command;
use super::*;

impl App {
    pub(crate) fn on_key(&mut self, k: KeyEvent) {
        if k.kind == crossterm::event::KeyEventKind::Release {
            return;
        }
        // Esc stops loading a book (before it closes anything else)
        if self.loader.is_loading() && k.code == KeyCode::Esc && matches!(self.mode, Mode::Normal | Mode::Library(_)) {
            self.cancel_opening();
            return;
        }
        // Ctrl-c quits from anywhere but the terminal
        if self.focus == Focus::Terminal && matches!(self.mode, Mode::Normal) {
            self.terminal_key(k);
            return;
        }
        match std::mem::replace(&mut self.mode, Mode::Normal) {
            Mode::Normal => self.normal_key(k),
            Mode::Search { mut input, saved } => match k.code {
                KeyCode::Esc => {
                    self.cursor = saved.0;
                    self.top = saved.1;
                    self.clamp();
                }
                KeyCode::Enter => {
                    self.push_jump_from(saved.0);
                    if input.is_empty() {
                        return;
                    }
                    self.search = Some(SearchState { pattern: input, hits: Vec::new() });
                    self.refresh_search();
                    self.search_jump(true, true);
                }
                KeyCode::Backspace => {
                    if input.pop().is_none() {
                        self.cursor = saved.0;
                        self.top = saved.1;
                        self.clamp();
                        return;
                    }
                    self.incremental(&input, saved);
                    self.mode = Mode::Search { input, saved };
                }
                KeyCode::Char(c) => {
                    if k.modifiers.contains(KeyModifiers::CONTROL) {
                        if c == 'u' {
                            input.clear();
                        } else if c == 'c' {
                            self.cursor = saved.0;
                            return;
                        }
                    } else {
                        input.push(c);
                    }
                    self.incremental(&input, saved);
                    self.mode = Mode::Search { input, saved };
                }
                _ => self.mode = Mode::Search { input, saved },
            },
            Mode::Command { mut input } => match k.code {
                KeyCode::Esc => self.pending_note = None,
                KeyCode::Enter => self.run_command(&input),
                KeyCode::Backspace => {
                    if input.pop().is_some() {
                        self.mode = Mode::Command { input };
                    }
                }
                KeyCode::Char(c) if !k.modifiers.contains(KeyModifiers::CONTROL) => {
                    input.push(c);
                    self.mode = Mode::Command { input };
                }
                KeyCode::Tab => {
                    if let Some(c) = complete_command(&input) {
                        input = c;
                    }
                    self.mode = Mode::Command { input };
                }
                _ => self.mode = Mode::Command { input },
            },
            Mode::Picker(mut p) => self.picker_key(k, &mut p),
            Mode::Library(mut lib) => {
                let out = lib.key(k);
                self.library_outcome(lib, out);
            }
            Mode::Hints(mut h) => match k.code {
                KeyCode::Esc => {}
                KeyCode::Backspace => {
                    h.typed.pop();
                    self.mode = Mode::Hints(h);
                }
                KeyCode::Char(c) => {
                    h.typed.push(c);
                    let matches: Vec<&HintLabel> = h.labels.iter().filter(|l| l.label.starts_with(&h.typed)).collect();
                    match matches.len() {
                        0 => {}
                        1 if matches[0].label == h.typed => {
                            let p = matches[0].payload.clone();
                            self.do_hint(h.purpose, p);
                        }
                        _ => self.mode = Mode::Hints(h),
                    }
                }
                _ => self.mode = Mode::Hints(h),
            },
            Mode::Popup(mut p) => self.popup_key(k, &mut p),
            Mode::Help { mut scroll } => match k.code {
                KeyCode::Char('j') | KeyCode::Down => {
                    scroll += 1;
                    self.mode = Mode::Help { scroll };
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    scroll = scroll.saturating_sub(1);
                    self.mode = Mode::Help { scroll };
                }
                KeyCode::Char('d') | KeyCode::PageDown | KeyCode::Char(' ') => {
                    scroll += 10;
                    self.mode = Mode::Help { scroll };
                }
                KeyCode::Char('u') | KeyCode::PageUp => {
                    scroll = scroll.saturating_sub(10);
                    self.mode = Mode::Help { scroll };
                }
                KeyCode::Char('g') => self.mode = Mode::Help { scroll: 0 },
                KeyCode::Char('G') => self.mode = Mode::Help { scroll: usize::MAX / 2 },
                _ => {}
            },
            Mode::Visual { anchor } => match k.code {
                KeyCode::Esc | KeyCode::Char('v') | KeyCode::Char('V') => {}
                KeyCode::Char('y') | KeyCode::Enter => {
                    let t = self.lines_text(anchor, self.cursor);
                    self.copy(&t, "selection");
                }
                KeyCode::Char('h') => self.highlight(anchor, self.cursor, None),
                KeyCode::Char('n') => {
                    // The note goes with these lines: type it on the command line
                    self.pending_note = Some((anchor, self.cursor));
                    self.mode = Mode::Command { input: "note ".into() };
                }
                _ => {
                    self.mode = Mode::Visual { anchor };
                    self.normal_key(k);
                    if !matches!(self.mode, Mode::Normal) && !matches!(self.mode, Mode::Visual { .. }) {
                        return;
                    }
                    self.mode = Mode::Visual { anchor };
                }
            },
            Mode::Dialog(mut d) => match k.code {
                KeyCode::Esc | KeyCode::Char('q') => {
                    self.pending_send = None;
                }
                KeyCode::Char('j') | KeyCode::Down | KeyCode::Tab => {
                    d.selected = (d.selected + 1) % d.options.len();
                    self.mode = Mode::Dialog(d);
                }
                KeyCode::Char('k') | KeyCode::Up | KeyCode::BackTab => {
                    d.selected = (d.selected + d.options.len() - 1) % d.options.len();
                    self.mode = Mode::Dialog(d);
                }
                KeyCode::Char(c @ '1'..='9') => {
                    let i = c as usize - '1' as usize;
                    if let Some((_, a)) = d.options.get(i).cloned() {
                        self.pick(a);
                    } else {
                        self.mode = Mode::Dialog(d);
                    }
                }
                KeyCode::Enter => {
                    let a = d.options[d.selected].1.clone();
                    self.pick(a);
                }
                _ => self.mode = Mode::Dialog(d),
            },
            Mode::Image { src } => match k.code {
                KeyCode::Char('o') => {
                    self.open_file(&src);
                    self.needs_clear = true;
                }
                KeyCode::Char('y') => {
                    self.copy(&src, "image path");
                    self.mode = Mode::Image { src };
                }
                _ => self.needs_clear = true,
            },
            Mode::Mark { set } => {
                if let KeyCode::Char(c) = k.code {
                    let key = self.book.source.key();
                    if set {
                        let here = self.here();
                        self.state.books.entry(key).or_default().marks.insert(c, here);
                        self.toast(format!("Mark {c} set"));
                    } else if c == '\'' || c == '`' {
                        self.back();
                    } else {
                        let loc = self.state.books.get(&key).and_then(|b| b.marks.get(&c)).cloned();
                        match loc {
                            Some(l) => self.goto_location(&l, true),
                            None => self.toast(format!("No mark {c}")),
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn incremental(&mut self, input: &str, saved: (usize, usize)) {
        self.cursor = saved.0;
        self.top = saved.1;
        if input.is_empty() {
            self.search = None;
            return;
        }
        self.search = Some(SearchState { pattern: input.to_string(), hits: Vec::new() });
        self.refresh_search();
        if let Some(s) = &self.search {
            if let Some(h) = s.hits.iter().find(|h| h.0 >= saved.0).or(s.hits.first()) {
                self.cursor = h.0;
                self.clamp();
            }
        }
    }

    pub(crate) fn terminal_key(&mut self, k: KeyEvent) {
        let tok = key_token(&k);
        if self.pending.first().is_some_and(|p| p == "ctrl-w") {
            self.pending.clear();
            self.which_key_start = None;
            self.pane_step(PaneStep::after_ctrl_w(CTRL_W_IN_TERMINAL, &tok));
            return;
        }
        if tok == "ctrl-w" {
            self.pending = vec![tok];
            self.which_key_start = Some(std::time::Instant::now());
            return;
        }
        if let Some(t) = self.term.as_mut() {
            if t.scroll > 0
                && k.modifiers.contains(KeyModifiers::SHIFT)
                && matches!(k.code, KeyCode::PageUp | KeyCode::PageDown)
            {
                if k.code == KeyCode::PageUp {
                    t.scroll += t.rows as usize / 2;
                } else {
                    t.scroll = t.scroll.saturating_sub(t.rows as usize / 2);
                }
                return;
            }
            if k.modifiers.contains(KeyModifiers::SHIFT) && k.code == KeyCode::PageUp {
                t.scroll += t.rows as usize / 2;
                return;
            }
            t.key(k);
        }
    }

    pub(crate) fn sidebar_key(&mut self, tok: &str) -> bool {
        // While typing the filter, only handle navigation-confirming keys here;
        // character input is handled before this call in normal_key.
        if self.outline.typing {
            match tok {
                "esc" => {
                    self.outline.filter.clear();
                    self.outline.typing = false;
                }
                "enter" => {
                    self.outline.typing = false;
                    let vis = self.sidebar_visible_items();
                    if !vis.contains(&self.outline.selected()) {
                        self.outline.select(vis.first().copied().unwrap_or(self.outline.selected()));
                    }
                }
                "backspace" => {
                    self.outline.filter.pop();
                }
                _ => {}
            }
            return true;
        }
        let visible = self.sidebar_visible_items();
        let n = self.outline.items.len();
        match tok {
            // ── movement ────────────────────────────────────────────────────
            "j" | "down" => {
                if let Some(pos) = visible.iter().position(|&i| i == self.outline.selected()) {
                    self.outline.select(visible.get(pos + 1).copied().unwrap_or(self.outline.selected()));
                } else {
                    self.outline.select(visible.first().copied().unwrap_or(0));
                }
            }
            "k" | "up" => {
                if let Some(pos) = visible.iter().position(|&i| i == self.outline.selected()) {
                    self.outline.select(if pos > 0 { visible[pos - 1] } else { self.outline.selected() });
                } else {
                    self.outline.select(visible.first().copied().unwrap_or(0));
                }
            }
            "g" | "home" => self.outline.select(visible.first().copied().unwrap_or(0)),
            "G" | "end" => self.outline.select(visible.last().copied().unwrap_or(n.saturating_sub(1))),
            "ctrl-d" => {
                if let Some(pos) = visible.iter().position(|&i| i == self.outline.selected()) {
                    self.outline.select(
                        visible
                            .get(pos + 10)
                            .copied()
                            .unwrap_or_else(|| visible.last().copied().unwrap_or(self.outline.selected())),
                    );
                }
            }
            "ctrl-u" => {
                if let Some(pos) = visible.iter().position(|&i| i == self.outline.selected()) {
                    self.outline
                        .select(visible.get(pos.saturating_sub(10)).copied().unwrap_or(self.outline.selected()));
                }
            }

            // ── open (l / →): expand closed group, or enter open group ──────
            "l" | "right" => {
                let i = self.outline.selected();
                let (is_group, is_open, is_comment) =
                    self.outline.items.get(i).map(|it| (it.is_group(), it.open, it.is_comment())).unwrap_or_default();
                if is_group && !is_open {
                    // Closed group: open it
                    self.outline.set_node_open(i, true);
                    if is_comment {
                        // Reload the comment sidebar to fetch this comment's replies
                        self.rebuild_comment_sidebar_keep_selection();
                    }
                } else if is_group && is_open {
                    // Open group: move into first child
                    let vis2 = self.sidebar_visible_items();
                    if let Some(pos) = vis2.iter().position(|&v| v == i) {
                        if let Some(&child) = vis2.get(pos + 1) {
                            self.outline.select(child);
                        }
                    }
                } else {
                    // Leaf: navigate to the item (like Enter)
                    self.sidebar_open(i);
                }
            }

            // ── close (h / ←): collapse open group, or move to parent ───────
            "h" | "left" => {
                let i = self.outline.selected();
                let (is_group, is_open, is_comment) =
                    self.outline.items.get(i).map(|it| (it.is_group(), it.open, it.is_comment())).unwrap_or_default();
                if is_group && is_open {
                    // Open group: close it
                    self.outline.set_node_open(i, false);
                    if is_comment {
                        // Rebuild to remove loaded replies from the sidebar
                        self.rebuild_comment_sidebar_keep_selection();
                    }
                } else {
                    // Already closed or leaf: move to parent
                    if let Some(parent) = self.outline.items.get(i).and_then(|it| it.parent) {
                        self.outline.select(parent);
                    }
                }
            }

            // ── Enter / o: navigate to item ──────────────────────────────────
            "enter" | "o" => self.open_outline_item(self.outline.selected()),

            // ── za: toggle fold of the current item ──────────────────────────
            // (also folds the section heading in the text when it's a section;
            // Space is the leader here too: its keys and which-key, as anywhere)
            "za" => {
                let i = self.outline.selected();
                if let Some(it) = self.outline.items.get(i).cloned() {
                    if it.is_group() {
                        // Toggle the outline tree group
                        self.outline.toggle_node_open(i);
                        if it.is_comment() {
                            self.rebuild_comment_sidebar_keep_selection();
                        }
                    } else if it.is_comment() {
                        if let Some(anchor) = &it.anchor {
                            self.fold_comment_id(anchor, None);
                        }
                    } else if let Some(l) = it.heading_line {
                        if let Some(h) = self.layout.headings.iter().position(|h| h.line == l) {
                            self.fold_heading(h, None);
                        }
                    }
                }
            }

            // ── kinds toggle ─────────────────────────────────────────────────
            "t" => self.open_outline_kinds_picker(),
            "T" => self.open_book_kind_outline(),

            // ── filter ───────────────────────────────────────────────────────
            "/" => {
                self.outline.typing = true;
                self.outline.filter.clear();
                self.outline.select(visible.first().copied().unwrap_or(0));
            }

            // ── exit ─────────────────────────────────────────────────────────
            "esc" | "tab" | "q" => {
                self.outline.filter.clear();
                self.outline.typing = false;
                if self.outline.book_kind.is_some() {
                    self.outline.exit_book_kind();
                    // Stay in sidebar after exiting book-kind mode
                    return true;
                }
                self.focus = Focus::Text;
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn normal_key(&mut self, k: KeyEvent) {
        let tok = key_token(&k);
        // While typing the outline filter, feed characters directly
        if self.focus == Focus::Sidebar && self.outline.typing && self.pending.is_empty() {
            if let KeyCode::Char(c) = k.code {
                if !k.modifiers.contains(KeyModifiers::CONTROL) {
                    self.outline.filter.push(c);
                    // keep selection on the first visible match
                    let vis = self.sidebar_visible_items();
                    if !vis.contains(&self.outline.selected()) {
                        self.outline.select(vis.first().copied().unwrap_or(self.outline.selected()));
                    }
                    return;
                }
            }
        }
        if self.focus == Focus::Sidebar && self.pending.is_empty() && self.sidebar_key(&tok) {
            return;
        }
        if self.focus == Focus::Sidebar && tok == "ctrl-w" {
            self.pending = vec![tok];
            self.which_key_start = Some(std::time::Instant::now());
            return;
        }
        if self.focus == Focus::Sidebar && self.pending.first().is_some_and(|p| p == "ctrl-w") {
            self.pending.clear();
            self.which_key_start = None;
            self.pane_step(PaneStep::after_ctrl_w(CTRL_W_IN_OUTLINE, &tok));
            return;
        }
        if tok == "esc" {
            self.pending.clear();
            self.which_key_start = None;
            self.count = None;
            self.selected_link = None;
            if self.search.is_some() {
                self.search = None;
            }
            return;
        }
        // While a which-key panel is showing, Backspace pops the last prefix level
        if !self.pending.is_empty() && self.which_key_showing() && tok == "backspace" {
            if self.pending.len() <= 1 {
                self.pending.clear();
                self.which_key_start = None;
            } else {
                self.pending.pop();
                // Show the panel immediately at the new (shorter) prefix
                self.which_key_start = Some(std::time::Instant::now() - std::time::Duration::from_secs(10));
            }
            return;
        }
        if self.pending.is_empty() {
            if let KeyCode::Char(c @ '0'..='9') = k.code {
                if !k.modifiers.contains(KeyModifiers::CONTROL) && (c != '0' || self.count.is_some()) {
                    let d = c as usize - '0' as usize;
                    self.count = Some(self.count.unwrap_or(0).saturating_mul(10).saturating_add(d).min(100_000));
                    return;
                }
            }
        }
        self.pending.push(tok);
        // Track when the pending prefix last changed, for the which-key delay
        self.which_key_start = Some(std::time::Instant::now());
        match self.keymap.lookup(&self.pending) {
            Lookup::Action(a) => {
                self.pending.clear();
                self.which_key_start = None;
                let count = self.count.take();
                self.action(a, count);
            }
            Lookup::Pending => {}
            Lookup::None => {
                let last = self.pending.pop();
                let had = !self.pending.is_empty();
                self.pending.clear();
                self.which_key_start = None;
                // Try the last key on its own ("gq" → "q")
                if had {
                    if let Some(l) = last {
                        if let Lookup::Action(a) = self.keymap.lookup(&[l]) {
                            let count = self.count.take();
                            self.action(a, count);
                            return;
                        }
                    }
                }
                self.count = None;
            }
        }
    }

    pub fn action(&mut self, a: Action, count: Option<usize>) {
        let n = count.unwrap_or(1) as isize;
        let h = self.view_h() as isize;
        if !matches!(a, Action::NextLink | Action::PrevLink | Action::Open | Action::Peek)
            && !matches!(a, Action::LinkHints | Action::CopyUrlHints)
        {
            self.selected_link = None;
        }
        // Sentence navigation sets this itself; every other action clears it
        // so cursor_sentence falls back to position-based lookup.
        if !matches!(a, Action::NextSentenceNav | Action::PrevSentenceNav | Action::YankSentence) {
            self.sentence = None;
        }
        match a {
            Action::Down => {
                if self.effective_cursor() == crate::config::CursorKind::None {
                    self.scroll_by(n);
                } else {
                    self.move_cursor(n);
                }
            }
            Action::Up => {
                if self.effective_cursor() == crate::config::CursorKind::None {
                    self.scroll_by(-n);
                } else {
                    self.move_cursor(-n);
                }
            }
            Action::HalfDown => self.page_move(h / 2 * n),
            Action::HalfUp => self.page_move(-(h / 2) * n),
            Action::PageDown => self.page_move((h - 2).max(1) * n),
            Action::PageUp => self.page_move(-(h - 2).max(1) * n),
            Action::ScrollDown => self.scroll_by(n),
            Action::ScrollUp => self.scroll_by(-n),
            Action::Top => {
                self.push_jump();
                self.cursor = count.map(|c| c.saturating_sub(1)).unwrap_or(0);
                if count.is_none() {
                    self.top = 0;
                }
                self.clamp();
            }
            Action::Bottom => {
                self.push_jump();
                self.cursor = match count {
                    Some(c) => c.saturating_sub(1),
                    None => self.layout.lines.len().saturating_sub(1),
                };
                self.clamp();
            }
            Action::ScreenTop => {
                self.cursor = self.top + self.config.scrolloff.min(self.top);
                self.clamp();
            }
            Action::ScreenMiddle => {
                let n = self.layout.lines.len();
                self.cursor = (self.top + (h as usize).min(n.saturating_sub(self.top)) / 2).min(n.saturating_sub(1));
                self.clamp();
            }
            Action::ScreenBottom => {
                self.cursor = (self.top + h as usize).saturating_sub(1 + self.config.scrolloff);
                self.clamp();
            }
            Action::Center => {
                self.top = self.cursor.saturating_sub(h as usize / 2);
                self.clamp();
            }
            Action::CursorTop => {
                self.top = self.cursor.saturating_sub(self.config.scrolloff);
                self.clamp();
            }
            Action::CursorBottom => {
                self.top = (self.cursor + self.config.scrolloff + 1).saturating_sub(h as usize);
                self.clamp();
            }
            Action::Percent => {
                let p = count.unwrap_or(50).min(100);
                self.push_jump();
                self.cursor = self.layout.lines.len().saturating_sub(1) * p / 100;
                self.clamp();
            }
            Action::NextSentenceNav => {
                for _ in 0..n {
                    self.next_sentence();
                }
            }
            Action::PrevSentenceNav => {
                for _ in 0..n {
                    self.prev_sentence();
                }
            }
            Action::NextPara | Action::PrevPara => {
                let fwd = a == Action::NextPara;
                for _ in 0..n {
                    self.cursor = self.find_line(fwd, |l, _| l.text().trim().is_empty() && l.fill.is_none());
                }
                self.clamp();
            }
            Action::NextSection | Action::PrevSection => {
                let fwd = a == Action::NextSection;
                for _ in 0..n {
                    self.cursor = self.find_line(fwd, |l, _| l.heading.is_some());
                }
                self.top = self.cursor.saturating_sub(1);
                self.clamp();
            }
            Action::NextBlock | Action::PrevBlock => {
                let fwd = a == Action::NextBlock;
                for _ in 0..n {
                    self.jump_target(fwd, |k| matches!(k, TargetKind::Term { .. } | TargetKind::Code { .. }));
                }
            }
            Action::NextFigure | Action::PrevFigure => {
                let fwd = a == Action::NextFigure;
                for _ in 0..n {
                    self.jump_target(fwd, |k| matches!(k, TargetKind::Figure { .. } | TargetKind::Table { .. }));
                }
            }
            Action::NextChapter => self.chapter_step(n),
            Action::PrevChapter => self.chapter_step(-n),
            Action::ScrollLeft | Action::ScrollRight => {
                let d = if a == Action::ScrollLeft { -8 } else { 8 } * n;
                if !self.scroll_block(self.cursor, d) {
                    self.toast("Only code and tables wider than the text scroll sideways");
                }
            }
            Action::Search => self.mode = Mode::Search { input: String::new(), saved: (self.cursor, self.top) },
            Action::SearchNext => {
                self.push_jump();
                for _ in 0..n {
                    self.search_jump(true, false);
                }
            }
            Action::SearchPrev => {
                self.push_jump();
                for _ in 0..n {
                    self.search_jump(false, false);
                }
            }
            Action::SearchWord => {
                if let Some(w) = self.word_at_cursor() {
                    self.search = Some(SearchState { pattern: w.to_lowercase(), hits: Vec::new() });
                    self.refresh_search();
                    self.search_jump(true, false);
                }
            }
            Action::Find => self.open_find(),
            Action::Chapters => self.open_chapters(),
            Action::LinkHints => self.start_hints(HintPurpose::OpenLink),
            Action::OpenBrowserHints => self.start_hints(HintPurpose::OpenInBrowser),
            Action::CopyUrlHints => self.start_hints(HintPurpose::CopyUrl),
            Action::CopyHints => self.start_hints(HintPurpose::Copy),
            Action::YankCommands => self.yank_cursor('c'),
            Action::YankOutput => self.yank_cursor('o'),
            Action::YankBlock => self.yank_cursor('b'),
            Action::YankLine => self.yank_cursor('y'),
            Action::YankPara => self.yank_cursor('p'),
            Action::YankSentence => self.yank_cursor('s'),
            Action::Send | Action::SendRun => {
                let run = a == Action::SendRun;
                match self.target_at_cursor().filter(|t| self.command_text(*t).is_some()) {
                    Some(t) => self.send_target(t, run),
                    None => self.start_hints(HintPurpose::Send { run }),
                }
            }
            Action::Open => self.open_at_cursor(),
            Action::Peek => self.peek(),
            Action::NextLink | Action::PrevLink => self.cycle_link(a == Action::NextLink),
            Action::FoldToggle => self.fold_at_cursor(None),
            Action::FoldOpen => self.fold_at_cursor(Some(false)),
            Action::FoldClose => self.fold_at_cursor(Some(true)),
            Action::FoldAll => {
                if self.focus == Focus::Sidebar {
                    self.fold_all_in_sidebar(true);
                } else {
                    self.fold_all(true);
                }
            }
            Action::UnfoldAll => {
                if self.focus == Focus::Sidebar {
                    self.fold_all_in_sidebar(false);
                } else {
                    self.fold_all(false);
                }
            }
            Action::CommentParent => self.comment_navigate(CommentNav::Parent),
            Action::CommentNext => self.comment_navigate(CommentNav::Next),
            Action::CommentPrev => self.comment_navigate(CommentNav::Prev),
            Action::CommentRoot => self.comment_navigate(CommentNav::Root),
            Action::Back => self.back(),
            Action::Forward => self.forward(),
            Action::History => self.open_history_picker(),
            Action::SetMark => self.mode = Mode::Mark { set: true },
            Action::GotoMark => self.mode = Mode::Mark { set: false },
            Action::Bookmark => self.add_bookmark(),
            Action::Bookmarks => self.open_bookmarks(),
            Action::Commands => self.open_commands(),
            Action::Highlights => self.open_highlights(),
            Action::Visual => self.mode = Mode::Visual { anchor: self.cursor },
            Action::Command => self.mode = Mode::Command { input: String::new() },
            Action::Help => self.mode = Mode::Help { scroll: 0 },
            Action::Quit => self.quit = true,
            Action::ToggleSidebar => {
                if self.geo.frame.width < 100 {
                    // Narrow: the sidebar is an overlay that has the focus
                    if self.focus == Focus::Sidebar {
                        self.focus = Focus::Text;
                    } else {
                        self.outline.show();
                        self.focus = Focus::Sidebar;
                        self.outline.select(self.sidebar_current());
                    }
                } else {
                    self.outline.toggle_visible();
                    if !self.outline.is_visible() && self.focus == Focus::Sidebar {
                        self.focus = Focus::Text;
                    }
                }
                self.state.sidebar = Some(self.outline.is_visible());
                self.needs_clear = true;
            }
            Action::FocusSidebar => {
                // Space E: toggle between the outline and the text
                if self.focus == Focus::Sidebar {
                    self.outline.typing = false;
                    self.outline.filter.clear();
                    self.focus = Focus::Text;
                } else {
                    self.outline.show();
                    self.focus = Focus::Sidebar;
                    self.outline.select(self.sidebar_current());
                }
            }
            Action::ToggleTerminal => self.toggle_terminal(),
            Action::FocusTerminal => {
                if self.term.as_ref().is_some_and(|t| !t.exited) {
                    self.term_visible = true;
                    self.focus = Focus::Terminal;
                } else {
                    self.start_terminal();
                    if self.term.is_some() {
                        self.focus = Focus::Terminal;
                    }
                }
            }
            Action::ToggleColors => {
                let next = self.next_colors();
                self.set_colors(next);
                self.toast(self.colors_message());
            }
            Action::ToggleDark => {
                let dark = !self.theme.dark;
                self.set_dark(dark);
                self.toast(self.colors_message());
            }
            Action::PickScheme => self.open_schemes(),
            Action::PickStyle => self.open_styles(),
            Action::FindAll => self.open_find_all(),
            Action::FindWikipedia => self.open_find_wikipedia(),
            Action::ManPage => self.man_at_cursor(),
            Action::ManPages => self.open_mans(),
            Action::Tldr => self.tldr_at_cursor(),
            Action::DocLookup => self.doc_at_cursor(),
            Action::DocVersion => self.open_doc_version_picker(),
            Action::FullArticle => self.toggle_full_article(),
            Action::Refresh => self.refresh_book(),
            Action::RefreshAllFeeds => self.refresh_all_feeds(),
            Action::MarkUnread => self.mark_item_unread(),
            Action::MarkFeedRead => self.mark_feed_read(),
            Action::MarkAllFeedsRead => self.mark_all_feeds_read(),
            Action::HideReadItems => self.toggle_hide_read(),
            Action::StarItem => self.toggle_star(),
            Action::ToggleMouse => {
                self.mouse = !self.mouse;
                self.mouse_changed = true;
                self.state.mouse = Some(self.mouse);
                self.toast(if self.mouse {
                    "Mouse on (Shift-drag selects text)"
                } else {
                    "Mouse off (the terminal selects text)"
                });
            }
            Action::ToggleImages => {
                if self.images.picker.is_none() {
                    self.toast("Images aren't available in this terminal");
                } else {
                    self.images_on = !self.images_on;
                    self.layout_dirty = true;
                    self.needs_clear = true;
                    self.toast(if self.images_on { "Images on" } else { "Images off" });
                }
            }
            Action::ToggleCodeStyle => {
                // fill → border → rounded → fill
                let next = match (self.theme.code_border, self.theme.code_rounded) {
                    (false, _) => "border",
                    (true, false) => "rounded",
                    (true, true) => "fill",
                };
                self.set_code_style(next);
            }
            // In Zen mode these change Zen mode's own cursor and focus
            Action::ToggleCodeHeader => {
                self.config.code_header = !self.config.code_header;
                self.layout_dirty = true;
                self.toast(if self.config.code_header {
                    "Code blocks with their language and buttons"
                } else {
                    "Code blocks without their language and buttons"
                });
            }
            Action::ToggleAddressBar => {
                self.config.address_bar = !self.config.address_bar;
                self.compute_geo(self.geo.frame);
                self.toast(if self.config.address_bar { "Address bar on" } else { "Address bar off" });
            }
            Action::CopyAddress => {
                let a = self.address_here();
                self.copy(&a, "address");
            }
            Action::EditAddress => self.edit_address(),
            Action::CycleLineNumbers => {
                self.config.line_numbers = self.config.line_numbers.next();
                self.compute_geo(self.geo.frame);
                self.toast(format!("Line numbers: {}", self.config.line_numbers.name()));
            }
            Action::CycleCursor => {
                let c = if self.zen { &mut self.config.zen.cursor } else { &mut self.config.cursor };
                *c = c.next();
                let name = c.name();
                self.toast(format!("Cursor: {name}"));
            }
            Action::ToggleZen => self.toggle_zen(),
            Action::CycleFocus => {
                let f = if self.zen { &mut self.config.zen.focus } else { &mut self.config.focus };
                *f = f.next();
                let name = f.name();
                self.toast(format!("Focus: {name}"));
            }
            Action::ChooseTarget => self.open_targets(),
            Action::OpenBook => self.open_library(),
            Action::OpenWelcome => self.open_welcome_page(),
            Action::OpenWeb => self.open_web(),
            Action::WiderText => {
                self.config.width = (self.config.width + 10).min(400);
                self.layout_dirty = true;
                self.compute_geo(self.geo.frame);
                self.toast(format!("Width {}", self.config.width));
            }
            Action::Toggles => self.open_toggles(),
            Action::ToggleSmoothScroll => {
                self.config.smooth_scroll = !self.config.smooth_scroll;
                self.toast(if self.config.smooth_scroll { "Smooth scrolling on" } else { "Smooth scrolling off" });
            }
            Action::ResetWidth => {
                self.config.width = self.default_width;
                self.layout_dirty = true;
                self.compute_geo(self.geo.frame);
                self.toast(format!("Width {}", self.config.width));
            }
            Action::ToggleOutlineWrap => {
                self.outline.wrap = !self.outline.wrap;
                self.state.sidebar_wrap = Some(self.outline.wrap);
                self.state.mark_dirty();
                self.toast(if self.outline.wrap {
                    "Long titles in the outline wrap"
                } else {
                    "Long titles in the outline are cut off"
                });
            }
            Action::ReadAloud => self.read_aloud(),
            Action::ToggleReadingTime => {
                self.reading_time = !self.reading_time;
                self.state.reading_time = Some(self.reading_time);
                self.state.mark_dirty();
                self.toast(if self.reading_time { "Reading time in the status line" } else { "No reading time" });
            }
            Action::ToggleOutlineMarks => {
                self.outline.marks = !self.outline.marks;
                self.state.sidebar_marks = Some(self.outline.marks);
                self.state.mark_dirty();
                self.toast(if self.outline.marks {
                    "✓ after chapters you've read"
                } else {
                    "No ✓ after chapters you've read"
                });
            }
            Action::OutlineKinds => self.open_outline_kinds_picker(),
            Action::BookKindOutline => self.open_book_kind_outline(),
            Action::NarrowerText => {
                self.config.width = self.config.width.saturating_sub(10).max(40);
                self.layout_dirty = true;
                self.compute_geo(self.geo.frame);
                self.toast(format!("Width {}", self.config.width));
            }
            Action::GotoTab1 => self.goto_tab(0),
            Action::GotoTab2 => self.goto_tab(1),
            Action::GotoTab3 => self.goto_tab(2),
            Action::GotoTab4 => self.goto_tab(3),
            Action::GotoTab5 => self.goto_tab(4),
            Action::NextTab => {
                if let Some(c) = count {
                    // `Ng t` → go to tab N (1-based, like Vim's Ngt)
                    self.goto_tab((c.saturating_sub(1)).min(4));
                } else {
                    let cur = crate::app::tabs::active_tab(self);
                    self.goto_tab((cur + 1) % 5);
                }
            }
            Action::PrevTab => {
                let steps = count.unwrap_or(1);
                let cur = crate::app::tabs::active_tab(self);
                self.goto_tab((cur + 5 - (steps % 5)) % 5);
            }
            Action::Download => self.start_download(),
        }
    }

    /// Code blocks: `fill` (a background), `border` (lines), or `rounded`
    /// (a block with round corners)
    pub fn set_code_style(&mut self, style: &str) {
        self.theme.code_border = style == "border" || style == "rounded";
        self.theme.code_rounded = style == "rounded";
        self.state.code_blocks = Some(self.code_style_name().into());
        self.needs_clear = true;
        self.toast(match style {
            "border" => "Code blocks with a border",
            "rounded" => "Code blocks with round corners",
            _ => "Code blocks with a background",
        });
    }

    pub fn code_style_name(&self) -> &'static str {
        match (self.theme.code_border, self.theme.code_rounded) {
            (false, _) => "fill",
            (true, false) => "border",
            (true, true) => "rounded",
        }
    }

    pub(crate) fn add_bookmark(&mut self) {
        let here = self.here();
        let section = self
            .layout
            .heading_at(self.cursor)
            .map(|h| {
                let h = &self.layout.headings[h];
                match &h.number {
                    Some(n) => format!("{n} {}", h.title),
                    None => h.title.clone(),
                }
            })
            .unwrap_or_else(|| self.page.title.clone());
        let line = self.lines_text(self.cursor, self.cursor);
        let line = line.trim();
        let label = if line.is_empty() || section.ends_with(line) || line.ends_with(&section) {
            section.clone()
        } else {
            format!("{section}: {line}")
        };
        let label: String = label.chars().take(90).collect();
        let key = self.book.source.key();
        self.state.books.entry(key).or_default().bookmarks.push(Bookmark { at: here, label });
        self.state.mark_dirty();
        self.toast(format!("Bookmarked: {section}"));
    }

    pub(crate) fn open_web(&mut self) {
        let anchor =
            self.layout.heading_at(self.cursor).and_then(|h| self.layout.headings[h].id.clone()).or_else(|| {
                // The nearest anchor above the cursor
                self.layout
                    .anchors
                    .iter()
                    .filter(|(_, l)| **l <= self.cursor)
                    .max_by_key(|(_, l)| **l)
                    .map(|(a, _)| a.clone())
            });
        let path = match &anchor {
            Some(a) => format!("{}#{a}", self.page.href),
            None => self.page.href.clone(),
        };
        let url = self
            .book
            .source
            .web_url(&path)
            .or_else(|| self.book.info.site_url.as_ref().map(|s| format!("{s}{path}")))
            .or_else(|| self.book.source.local_path(&self.page.href).map(|p| format!("file://{}", p.display())));
        match url {
            Some(u) => {
                let _ = open::that_detached(&u);
                self.toast(format!("Opened {u}"));
            }
            None => self.toast("This book has no web address"),
        }
    }

    pub(crate) fn find_line(&self, fwd: bool, pred: impl Fn(&crate::layout::Line, usize) -> bool) -> usize {
        let n = self.layout.lines.len();
        if fwd {
            let mut i = self.cursor + 1;
            while i < n {
                if pred(&self.layout.lines[i], i) && !pred(&self.layout.lines[i - 1], i - 1) {
                    return i;
                }
                i += 1;
            }
            n.saturating_sub(1)
        } else {
            let mut i = self.cursor;
            while i > 0 {
                i -= 1;
                if pred(&self.layout.lines[i], i) && (i == 0 || !pred(&self.layout.lines[i - 1], i - 1)) {
                    return i;
                }
            }
            0
        }
    }

    pub(crate) fn jump_target(&mut self, fwd: bool, pred: impl Fn(&TargetKind) -> bool) {
        let cur = self.target_at_cursor();
        let t = if fwd {
            self.layout
                .targets
                .iter()
                .enumerate()
                .find(|(i, t)| pred(&t.kind) && t.start > self.cursor && Some(*i) != cur)
        } else {
            self.layout
                .targets
                .iter()
                .enumerate()
                .rev()
                .find(|(i, t)| pred(&t.kind) && t.start < self.cursor && Some(*i) != cur)
        };
        match t {
            Some((_, t)) => {
                let (s, e) = (t.start, t.end);
                self.cursor = (s + 1).min(e.saturating_sub(1)).max(s);
                // Show the whole block if it fits
                let h = self.view_h();
                if e > self.top + h || s < self.top {
                    self.top = s.saturating_sub(2);
                }
                self.clamp();
            }
            None => self.toast(if fwd { "No more blocks below" } else { "No more blocks above" }),
        }
    }

    pub(crate) fn cycle_link(&mut self, fwd: bool) {
        let links = &self.screen_links;
        if links.is_empty() {
            self.toast("No links on screen");
            return;
        }
        let cur = self.selected_link.and_then(|(line, l)| links.iter().position(|s| s.line == line && s.link == l));
        let next = match cur {
            Some(i) => {
                if fwd {
                    (i + 1) % links.len()
                } else {
                    (i + links.len() - 1) % links.len()
                }
            }
            None => {
                if fwd {
                    links.iter().position(|s| s.line >= self.cursor).unwrap_or(0)
                } else {
                    links.iter().rposition(|s| s.line <= self.cursor).unwrap_or(links.len() - 1)
                }
            }
        };
        let s = links[next].clone();
        self.selected_link = Some((s.line, s.link));
        self.cursor = s.line;
        self.clamp();
        let href = self.page.links[s.link].href.clone();
        self.toast(href);
    }

    pub(crate) fn picker_key(&mut self, k: KeyEvent, p: &mut Picker) {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        let is_search = matches!(p.kind, PickerKind::Search { .. });
        let visible = Self::filtered_items(p);
        let n = visible.len();
        let mv = |p: &mut Picker, d: isize| {
            if n > 0 {
                p.selected = (p.selected as isize + d).clamp(0, n as isize - 1) as usize;
            }
        };
        match k.code {
            KeyCode::Esc => return,
            KeyCode::Enter => {
                if let Some(i) = visible.get(p.selected) {
                    let a = p.items[*i].action.clone();
                    self.pick(a);
                }
                return;
            }
            // Ctrl-s: toggle HN sort between best and newest (HN scope only)
            KeyCode::Char('s') if ctrl && is_search => {
                if let PickerKind::Search { scope: crate::app::search_picker::Scope::HackerNews } = p.kind {
                    let kind = p.kind;
                    self.mode = Mode::Picker(std::mem::replace(
                        p,
                        Picker {
                            kind,
                            title: String::new(),
                            input: String::new(),
                            items: Vec::new(),
                            selected: 0,
                            scroll: 0,
                        },
                    ));
                    self.toggle_hn_sort();
                }
                return;
            }
            // Ctrl-r: next scope; Ctrl-e: previous scope (Search picker only)
            KeyCode::Char('r') if ctrl && is_search => {
                let scope = if let PickerKind::Search { scope } = p.kind { scope } else { return };
                let next = scope.next();
                let kind = p.kind;
                self.mode = Mode::Picker(std::mem::replace(
                    p,
                    Picker {
                        kind,
                        title: String::new(),
                        input: String::new(),
                        items: Vec::new(),
                        selected: 0,
                        scroll: 0,
                    },
                ));
                self.switch_scope(next);
                return;
            }
            KeyCode::Char('e') if ctrl && is_search => {
                let scope = if let PickerKind::Search { scope } = p.kind { scope } else { return };
                let prev = scope.prev();
                let kind = p.kind;
                self.mode = Mode::Picker(std::mem::replace(
                    p,
                    Picker {
                        kind,
                        title: String::new(),
                        input: String::new(),
                        items: Vec::new(),
                        selected: 0,
                        scroll: 0,
                    },
                ));
                self.switch_scope(prev);
                return;
            }
            // Tab: move down in list; at the last item (or no items), switch to
            // next scope in the Search picker.
            KeyCode::Tab => {
                if is_search && (n == 0 || p.selected + 1 >= n) {
                    let scope = if let PickerKind::Search { scope } = p.kind { scope } else { return };
                    let next = scope.next();
                    let kind = p.kind;
                    self.mode = Mode::Picker(std::mem::replace(
                        p,
                        Picker {
                            kind,
                            title: String::new(),
                            input: String::new(),
                            items: Vec::new(),
                            selected: 0,
                            scroll: 0,
                        },
                    ));
                    self.switch_scope(next);
                    return;
                }
                mv(p, 1);
            }
            // Shift-Tab: move up; at the first item (or no items), switch to
            // previous scope in the Search picker.
            KeyCode::BackTab => {
                if is_search && (n == 0 || p.selected == 0) {
                    let scope = if let PickerKind::Search { scope } = p.kind { scope } else { return };
                    let prev = scope.prev();
                    let kind = p.kind;
                    self.mode = Mode::Picker(std::mem::replace(
                        p,
                        Picker {
                            kind,
                            title: String::new(),
                            input: String::new(),
                            items: Vec::new(),
                            selected: 0,
                            scroll: 0,
                        },
                    ));
                    self.switch_scope(prev);
                    return;
                }
                mv(p, -1);
            }
            KeyCode::Down => mv(p, 1),
            KeyCode::Up => mv(p, -1),
            KeyCode::PageDown => mv(p, 10),
            KeyCode::PageUp => mv(p, -10),
            KeyCode::Char('n') | KeyCode::Char('j') if ctrl => mv(p, 1),
            KeyCode::Char('p') | KeyCode::Char('k') if ctrl => mv(p, -1),
            KeyCode::Char('d') if ctrl => mv(p, 10),
            KeyCode::Char('u') if ctrl => {
                p.input.clear();
                p.selected = 0;
            }
            KeyCode::Char('c') if ctrl => return,
            KeyCode::Char('d') if p.kind == PickerKind::Highlights && p.input.is_empty() => {
                if let Some(i) = visible.get(p.selected).copied() {
                    if let PickAction::Location(loc) = &p.items[i].action {
                        let key = self.book.source.key();
                        if let Some(b) = self.state.books.get_mut(&key) {
                            b.highlights.retain(|h| !(h.page == loc.page && h.units.contains(&loc.unit)));
                        }
                        self.state.mark_dirty();
                        p.items.remove(i);
                        p.selected = p.selected.min(p.items.len().saturating_sub(1));
                        if p.items.is_empty() {
                            return;
                        }
                    }
                }
            }
            KeyCode::Char('d') if p.kind == PickerKind::Bookmarks && p.input.is_empty() => {
                if let Some(i) = visible.get(p.selected).copied() {
                    if let PickAction::Location(loc) = &p.items[i].action {
                        let key = self.book.source.key();
                        if let Some(b) = self.state.books.get_mut(&key) {
                            b.bookmarks.retain(|x| &x.at != loc);
                        }
                        self.state.mark_dirty();
                        p.items.remove(i);
                        p.selected = p.selected.min(p.items.len().saturating_sub(1));
                        if p.items.is_empty() {
                            return;
                        }
                    }
                }
            }
            KeyCode::Char(c) if !ctrl => {
                p.input.push(c);
                p.selected = 0;
            }
            KeyCode::Backspace => {
                p.input.pop();
                p.selected = 0;
            }
            _ => {}
        }
        let kind = p.kind;
        self.mode = Mode::Picker(std::mem::replace(
            p,
            Picker { kind, title: String::new(), input: String::new(), items: Vec::new(), selected: 0, scroll: 0 },
        ));
        if matches!(kind, PickerKind::Search { .. })
            && (matches!(k.code, KeyCode::Char(_) | KeyCode::Backspace) && !ctrl
                || ctrl && k.code == KeyCode::Char('u'))
        {
            self.update_search();
        }
        if kind == PickerKind::Schemes {
            self.preview_scheme();
        }
        if kind == PickerKind::Styles {
            self.preview_style();
        }
    }

    pub(crate) fn popup_key(&mut self, k: KeyEvent, p: &mut Popup) {
        let n = p.layout.lines.len();
        let tok = key_token(&k);
        match tok.as_str() {
            "esc" | "q" | "K" => return,
            "j" | "down" | "ctrl-e" => p.scroll = (p.scroll + 1).min(n.saturating_sub(1)),
            "k" | "up" | "ctrl-y" => p.scroll = p.scroll.saturating_sub(1),
            "ctrl-d" | "space" | "pagedown" => p.scroll = (p.scroll + 10).min(n.saturating_sub(1)),
            "ctrl-u" | "pageup" => p.scroll = p.scroll.saturating_sub(10),
            "h" | "left" => p.hscroll = p.hscroll.saturating_sub(8),
            "l" | "right" => p.hscroll += 8,
            "g" => p.scroll = 0,
            "G" => p.scroll = n.saturating_sub(1),
            "y" => {
                let t: Vec<String> = p.layout.lines.iter().map(|l| l.text().trim_end().to_string()).collect();
                let t = t.join("\n");
                self.copy(t.trim_matches('\n'), "text");
            }
            "enter" => {
                if let Some((href, anchor)) = p.goto.clone() {
                    self.goto(&href, anchor.as_deref(), true);
                    return;
                }
            }
            "f" => {
                // Open the first external link in the popup
                let link = p.layout.lines.iter().flat_map(|l| l.segs.iter()).find_map(|s| s.link);
                if let Some(l) = link {
                    let link = p.page.links[l].clone();
                    self.follow(&link);
                    return;
                }
            }
            _ => {}
        }
        let taken = std::mem::replace(
            p,
            Popup {
                title: String::new(),
                layout: Layout::default(),
                page: Arc::new(Page::default()),
                scroll: 0,
                hscroll: 0,
                goto: None,
                wide: false,
            },
        );
        self.mode = Mode::Popup(Box::new(taken));
    }

    /// Which-key entries for the current focus and pending prefix.
    ///
    /// When in Sidebar or Terminal focus with "ctrl-w" pending, the keymap is
    /// not consulted — the focus-specific handler's actions are listed directly
    /// so the panel always matches what will actually happen.
    pub(crate) fn which_key_entries(&self) -> Vec<(String, crate::keys::Continuation)> {
        use crate::keys::Continuation;
        // In the outline and the terminal, Ctrl-w's keys are their own
        let table = match self.focus {
            Focus::Sidebar => Some(CTRL_W_IN_OUTLINE),
            Focus::Terminal => Some(CTRL_W_IN_TERMINAL),
            Focus::Text => None,
        };
        if let Some(table) = table.filter(|_| self.pending.first().is_some_and(|p| p == "ctrl-w")) {
            return table
                .iter()
                .map(|(key, step)| {
                    let label = step.label(self.term_visible, self.outline.is_visible());
                    (crate::keys::pretty_token(key), Continuation::Label(label))
                })
                .collect();
        }
        self.keymap.continuations(&self.pending)
    }
}

/// What a key after Ctrl-w does in the outline or in the terminal: the
/// handlers and the which-key panel both read these tables
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum PaneStep {
    /// To the text
    Text,
    /// To the terminal when it's shown, else the text
    TerminalOrText,
    /// To the outline when it's shown, else the text
    OutlineOrText,
    /// Ctrl-w itself, to the program in the terminal
    SendCtrlW,
    CloseTerminal,
}

/// Ctrl-w in the outline (any other key: to the text)
pub(crate) const CTRL_W_IN_OUTLINE: &[(&str, PaneStep)] = &[
    ("l", PaneStep::Text),
    ("right", PaneStep::Text),
    ("j", PaneStep::TerminalOrText),
    ("down", PaneStep::TerminalOrText),
    ("w", PaneStep::TerminalOrText),
    ("ctrl-w", PaneStep::TerminalOrText),
];

/// Ctrl-w in the terminal (any other key: to the text)
pub(crate) const CTRL_W_IN_TERMINAL: &[(&str, PaneStep)] = &[
    ("h", PaneStep::OutlineOrText),
    ("left", PaneStep::OutlineOrText),
    (".", PaneStep::SendCtrlW),
    ("c", PaneStep::CloseTerminal),
    ("q", PaneStep::CloseTerminal),
];

impl PaneStep {
    fn after_ctrl_w(table: &[(&str, PaneStep)], tok: &str) -> PaneStep {
        table.iter().find(|(k, _)| *k == tok).map_or(PaneStep::Text, |(_, s)| *s)
    }

    pub(crate) fn label(self, term_visible: bool, outline_visible: bool) -> &'static str {
        match self {
            PaneStep::Text => "go to the text",
            PaneStep::TerminalOrText if term_visible => "go to the terminal",
            PaneStep::TerminalOrText => "go to the text",
            PaneStep::OutlineOrText if outline_visible => "go to the outline",
            PaneStep::OutlineOrText => "go to the text",
            PaneStep::SendCtrlW => "Ctrl-w to the terminal's program",
            PaneStep::CloseTerminal => "close the terminal",
        }
    }
}

impl App {
    fn pane_step(&mut self, step: PaneStep) {
        match step {
            PaneStep::Text => self.focus = Focus::Text,
            PaneStep::TerminalOrText => {
                self.focus = if self.term_visible { Focus::Terminal } else { Focus::Text };
            }
            PaneStep::OutlineOrText => {
                self.focus = if self.outline.is_visible() { Focus::Sidebar } else { Focus::Text };
            }
            PaneStep::SendCtrlW => {
                if let Some(t) = self.term.as_mut() {
                    t.write(&[23]);
                }
            }
            PaneStep::CloseTerminal => {
                if let Some(t) = self.term.as_mut() {
                    t.kill();
                }
                self.term_visible = false;
                self.focus = Focus::Text;
            }
        }
    }
}

impl App {
    /// Go to an outline item and back to the text (Enter, or a click)
    pub(crate) fn open_outline_item(&mut self, i: usize) {
        self.outline.select(i);
        self.sidebar_open(i);
        self.outline.filter.clear();
        self.outline.typing = false;
        self.focus = Focus::Text;
        if self.geo.sidebar_overlay {
            self.outline.show();
        }
    }
}
