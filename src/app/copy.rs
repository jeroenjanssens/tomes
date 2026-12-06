use super::*;

impl App {
    // ---------------------------------------------------------------- copying and sending

    pub(crate) fn target_at_cursor(&self) -> Option<usize> {
        self.layout.target_at(self.cursor)
    }

    pub fn copy(&mut self, text: &str, what: &str) {
        if text.is_empty() {
            self.toast(format!("No {what} here"));
            return;
        }
        let how = clipboard::copy(text, self.config.clipboard);
        let n = text.lines().count();
        self.toast(format!("Copied {what} ({n} line{}) to the {how}", if n == 1 { "" } else { "s" }));
    }

    pub(crate) fn target_text(&self, t: usize, which: char) -> (String, &'static str) {
        match &self.layout.targets[t].kind {
            TargetKind::Term { commands, output, transcript, .. } => match which {
                'o' => (output.clone(), "output"),
                'b' => (transcript.clone(), "block"),
                _ => (commands.clone(), "commands"),
            },
            TargetKind::Code { text, .. } => (text.clone(), "code"),
            TargetKind::Table { tsv, .. } => (tsv.clone(), "table"),
            TargetKind::Math { tex, .. } => (tex.clone(), "TeX"),
            TargetKind::Figure { src, caption } => {
                if which == 'b' {
                    (caption.clone(), "caption")
                } else {
                    (src.clone(), "image path")
                }
            }
            _ => {
                let tg = &self.layout.targets[t];
                (self.lines_text(tg.start, tg.end.saturating_sub(1)), "text")
            }
        }
    }

    pub fn lines_text(&self, a: usize, b: usize) -> String {
        let (a, b) = (a.min(b), a.max(b));
        let mut out = Vec::new();
        for l in self.layout.lines.get(a..=b.min(self.layout.lines.len().saturating_sub(1))).unwrap_or(&[]) {
            // For RTL lines, use the original logical text: it is already the
            // meaningful Arabic/Hebrew content without presentation forms,
            // alignment spaces, or bidi reordering.
            if let Some(ref logical) = l.logical {
                out.push(logical.trim_end().to_string());
                continue;
            }
            let t: String =
                l.segs.iter().filter(|s| s.role != crate::theme::Role::Button).map(|s| s.text.as_str()).collect();
            // Drop the prefix (bars, list indent)
            let mut w = 0;
            let mut skip = 0;
            for (i, ch) in t.char_indices() {
                if w >= l.prefix_w {
                    skip = i;
                    break;
                }
                w += unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
                skip = i + ch.len_utf8();
            }
            let rest = &t[skip.min(t.len())..];
            // Code blocks have one column of padding
            let rest = if l.fill.is_some() { rest.strip_prefix(' ').unwrap_or(rest) } else { rest };
            out.push(rest.trim_end().to_string());
        }
        out.join("\n").trim_matches('\n').to_string()
    }

    pub(crate) fn yank_cursor(&mut self, which: char) {
        if which == 'y' {
            let t = self.lines_text(self.cursor, self.cursor);
            self.copy(t.trim(), "line");
            return;
        }
        // `y p`: copy the paragraph (block) at the cursor regardless of kind
        if which == 'p' {
            let span = self.cursor_span(crate::app::cursor::CursorUnit::Block);
            let text = self.lines_text(span.start, span.end.saturating_sub(1));
            self.copy(text.trim(), "paragraph");
            return;
        }
        // `y s`: copy the sentence at the cursor (or the one last visited
        // by `(` / `)` via `self.sentence`).  `cursor_sentence` already
        // applies the hint; we just need the sentence text from the block.
        if which == 's' {
            use crate::app::cursor::block_text_and_sentences;
            let block = self.block_span(self.cursor);
            let lines = &self.layout.lines[block.clone()];
            if let Some((line_starts, sentences)) = block_text_and_sentences(lines) {
                let cursor_idx = self.cursor.saturating_sub(block.start).min(line_starts.len().saturating_sub(1));
                let cursor_byte = line_starts[cursor_idx];
                // Resolve via hint (same logic as cursor_sentence).
                let sent_idx = if let Some((bstart, idx)) = self.sentence {
                    if bstart == block.start && idx < sentences.len() {
                        let s = &sentences[idx];
                        let first = line_starts.partition_point(|&o| o <= s.start).saturating_sub(1);
                        let last = line_starts.partition_point(|&o| o <= s.end.saturating_sub(1)).saturating_sub(1);
                        if cursor_idx >= first && cursor_idx <= last {
                            Some(idx)
                        } else {
                            crate::sentences::sentence_at(&sentences, cursor_byte)
                        }
                    } else {
                        crate::sentences::sentence_at(&sentences, cursor_byte)
                    }
                } else {
                    crate::sentences::sentence_at(&sentences, cursor_byte)
                };
                if let Some(idx) = sent_idx {
                    let mut block_text = String::new();
                    for l in lines {
                        let lt: String = l
                            .segs
                            .iter()
                            .filter(|s| s.role != crate::theme::Role::Button)
                            .map(|s| s.text.as_str())
                            .collect();
                        let stripped = crate::app::cursor::strip_prefix(&lt, l.prefix_w);
                        block_text.push_str(stripped);
                        block_text.push(' ');
                    }
                    let sent = &sentences[idx];
                    self.copy(block_text[sent.start..sent.end].trim(), "sentence");
                    return;
                }
            }
            // Fallback: copy the sentence's line span as returned by cursor_sentence.
            let ss = self.cursor_sentence().map(|ss| ss.lines);
            let span = ss.unwrap_or_else(|| self.cursor_span(crate::app::cursor::CursorUnit::Sentence));
            let text = self.lines_text(span.start, span.end.saturating_sub(1));
            self.copy(text.trim(), "sentence");
            return;
        }
        match self.target_at_cursor() {
            Some(t) if !matches!(self.layout.targets[t].kind, TargetKind::Heading | TargetKind::Callout { .. }) => {
                let (text, what) = self.target_text(t, which);
                self.copy(&text, what);
            }
            _ => self.toast("The cursor isn't on a code block (Y shows labels)"),
        }
    }

    pub(crate) fn command_text(&self, t: usize) -> Option<String> {
        match &self.layout.targets[t].kind {
            TargetKind::Term { commands, .. } if !commands.is_empty() => Some(commands.clone()),
            TargetKind::Code { text, .. } => Some(text.clone()),
            _ => None,
        }
    }

    pub fn send_target(&mut self, t: usize, run: bool) {
        match self.command_text(t) {
            Some(text) => self.send(text, run),
            None => self.toast("That block has no commands"),
        }
    }

    pub fn resolved_send_to(&self) -> SendTo {
        match self.send_to.unwrap_or(self.config.send) {
            SendTo::Auto => {
                if tmux::inside() {
                    SendTo::Tmux
                } else {
                    SendTo::Terminal
                }
            }
            s => s,
        }
    }

    pub fn send(&mut self, text: String, run: bool) {
        match self.resolved_send_to() {
            SendTo::Clipboard | SendTo::Auto => self.copy(&text, "commands"),
            SendTo::Tmux => {
                let pane = match &self.tmux_pane {
                    Some(p) if tmux::exists(p) => Some(p.clone()),
                    _ => tmux::default_pane(),
                };
                let pane = match pane {
                    Some(p) => Some(p),
                    None => {
                        let p = tmux::split();
                        if p.is_some() {
                            self.toast("Opened a tmux pane for the commands");
                        }
                        p
                    }
                };
                match pane {
                    Some(p) => {
                        if tmux::send(&p, &text, run) {
                            self.toast(format!("{} to tmux pane {p}", if run { "Ran" } else { "Sent" }));
                        } else {
                            self.toast("Couldn't send to tmux");
                        }
                        self.tmux_pane = Some(p);
                    }
                    None => self.toast("No tmux pane to send to"),
                }
            }
            SendTo::Terminal => {
                if self.term.as_ref().is_none_or(|t| t.exited) {
                    self.pending_send = Some((text, run));
                    self.start_terminal();
                    return;
                }
                self.term_visible = true;
                if let Some(t) = self.term.as_mut() {
                    t.send_text(&text, run);
                }
                self.toast(if run {
                    "Ran it in the terminal"
                } else {
                    "Typed it in the terminal (press Enter there to run it)"
                });
            }
        }
    }

    /// The Docker image with the tools for the book you're reading
    pub(crate) fn toolbox_image(&self) -> Option<String> {
        if let Some(i) = &self.config.docker_image {
            return Some(i.clone());
        }
        let c = crate::cli::companion()?;
        let key = self.book.source.key();
        let ours = key == c.key || key == c.url || self.book.info.site_url.as_deref() == Some(c.url);
        if ours {
            c.docker_image.map(String::from)
        } else {
            None
        }
    }

    pub(crate) fn docker_available() -> bool {
        std::process::Command::new("docker")
            .args(["info", "--format", "{{.ServerVersion}}"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    pub fn start_terminal(&mut self) {
        let image = self.toolbox_image();
        let run_in =
            if in_toolbox() || image.is_none() { Some(RunIn::Local) } else { self.config.run_in.or(self.state.run_in) };
        let run_in = match run_in {
            Some(r) => r,
            None => {
                if Self::docker_available() {
                    self.mode = Mode::Dialog(Dialog {
                        title: "Where should commands run?".into(),
                        lines: vec![
                            "The book's commands expect the tools in the Data Science Toolbox.".into(),
                            "Your choice is saved; change it later with :run docker or :run local.".into(),
                        ],
                        options: vec![
                            (
                                format!("In the book's Docker image ({})", image.clone().unwrap_or_default()),
                                PickAction::RunIn(RunIn::Docker),
                            ),
                            ("On this machine".into(), PickAction::RunIn(RunIn::Local)),
                        ],
                        selected: 0,
                    });
                    return;
                }
                RunIn::Local
            }
        };
        self.spawn_terminal(run_in);
    }

    pub fn spawn_terminal(&mut self, run_in: RunIn) {
        let shell =
            self.config.shell.clone().or_else(|| std::env::var("SHELL").ok()).unwrap_or_else(|| "/bin/sh".into());
        let (argv, title) = match run_in {
            RunIn::Docker => {
                let cwd = std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_else(|_| ".".into());
                (
                    vec![
                        "docker".into(),
                        "run".into(),
                        "--rm".into(),
                        "-it".into(),
                        "-v".into(),
                        format!("{cwd}:/data"),
                        self.toolbox_image().unwrap_or_default(),
                    ],
                    format!("Docker: {}", self.toolbox_image().unwrap_or_default()),
                )
            }
            RunIn::Local => (vec![shell.clone()], shell),
        };
        self.term_visible = true;
        self.compute_geo(self.geo.frame);
        let area = self.geo.term.unwrap_or(Rect { x: 0, y: 0, width: 80, height: 12 });
        let (cols, rows) = (area.width.saturating_sub(2).max(10), area.height.saturating_sub(2).max(3));
        match TermPane::spawn(&argv, title, cols, rows, self.tx.clone(), Msg::Pty) {
            Ok(t) => {
                self.term = Some(t);
                self.focus = Focus::Text;
                if let Some((text, run)) = self.pending_send.take() {
                    // Give the shell a moment to start
                    let tx = self.tx.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_millis(if run_in == RunIn::Docker { 1500 } else { 400 }));
                        let _ = tx.send(Msg::Paste(format!("\u{0}send:{}:{}", if run { 1 } else { 0 }, text)));
                    });
                }
                self.toast("Terminal opened (Ctrl-w w switches to it)");
            }
            Err(e) => {
                self.term_visible = false;
                self.toast(format!("Can't start {}: {e}", argv[0]));
            }
        }
    }

    pub(crate) fn toggle_terminal(&mut self) {
        if self.term.as_ref().is_some_and(|t| !t.exited) {
            self.term_visible = !self.term_visible;
            if !self.term_visible && self.focus == Focus::Terminal {
                self.focus = Focus::Text;
            }
        } else {
            self.start_terminal();
        }
    }
}
