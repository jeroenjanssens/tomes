//! Terminal setup and the main event loop, separated from argument parsing.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use anyhow::Result;
use crossterm::event::{
    DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture, KeyboardEnhancementFlags,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::terminal::{
    self, BeginSynchronizedUpdate, EndSynchronizedUpdate, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::{execute, queue};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use ratatui_image::picker::{Picker, ProtocolType};

use crate::app::{App, Mode, Msg};
use crate::{config, model, ui};

/// A question to the terminal went unanswered (its answer may still come)
pub(crate) static UNANSWERED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

static TERMINAL_SET_UP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// When run() began, for startup timing
pub(crate) static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

/// `TOMES_NO_QUERY=1`: don't ask the terminal anything (what it supports,
/// its colors). For terminals that don't answer, like the one quarto-term
/// uses to make screenshots.
pub(crate) fn no_query() -> bool {
    std::env::var("TOMES_NO_QUERY").is_ok_and(|v| v == "1")
}

pub(crate) fn detect_dark() -> Option<bool> {
    if no_query() {
        return None;
    }
    let mut opts = terminal_colorsaurus::QueryOptions::default();
    opts.timeout = Duration::from_millis(500);
    match terminal_colorsaurus::theme_mode(opts) {
        Ok(terminal_colorsaurus::ThemeMode::Dark) => Some(true),
        Ok(terminal_colorsaurus::ThemeMode::Light) => Some(false),
        Err(_) => {
            UNANSWERED.store(true, std::sync::atomic::Ordering::Relaxed);
            None
        }
    }
}

/// Which image protocol the terminal supports. Asking the terminal is the
/// reliable way, but in tmux without passthrough nobody answers (and the
/// question would eat a key press), so there we use half blocks.
#[allow(deprecated)]
pub(crate) fn image_picker() -> Picker {
    if std::env::var_os("TMUX").is_some() {
        let passthrough = std::process::Command::new("tmux")
            .args(["show", "-Av", "allow-passthrough"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        if passthrough != "on" && passthrough != "all" {
            let mut p = match terminal::window_size() {
                Ok(ws) if ws.width > 0 && ws.columns > 0 && ws.rows > 0 => {
                    Picker::from_fontsize(((ws.width / ws.columns).max(1), (ws.height / ws.rows).max(1)).into())
                }
                _ => Picker::halfblocks(),
            };
            p.set_protocol_type(ProtocolType::Halfblocks);
            return p;
        }
    }
    Picker::from_query_stdio().unwrap_or_else(|_| {
        UNANSWERED.store(true, std::sync::atomic::Ordering::Relaxed);
        Picker::halfblocks()
    })
}

/// A picker for a protocol we were told to use: no questions asked
#[allow(deprecated)]
pub(crate) fn picker_without_query() -> Picker {
    match terminal::window_size() {
        Ok(ws) if ws.width > 0 && ws.columns > 0 && ws.rows > 0 => {
            Picker::from_fontsize(((ws.width / ws.columns).max(1), (ws.height / ws.rows).max(1)).into())
        }
        _ => Picker::from_fontsize((8, 16).into()),
    }
}

pub(crate) fn setup_terminal() -> Result<()> {
    TERMINAL_SET_UP.store(true, std::sync::atomic::Ordering::SeqCst);
    terminal::enable_raw_mode()?;
    let mut out = std::io::stdout();
    execute!(out, EnterAlternateScreen, EnableBracketedPaste)?;
    if !no_query() && terminal::supports_keyboard_enhancement().unwrap_or(false) {
        let _ = execute!(out, PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES));
    }
    Ok(())
}

pub(crate) fn restore_terminal() {
    // Only when the reader changed the terminal (not after `cat` or an error)
    if !TERMINAL_SET_UP.swap(false, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    let mut out = std::io::stdout();
    let _ = execute!(
        out,
        PopKeyboardEnhancementFlags,
        DisableMouseCapture,
        DisableBracketedPaste,
        LeaveAlternateScreen,
        crossterm::cursor::Show
    );
    let _ = terminal::disable_raw_mode();
}

pub(crate) fn event_loop(app: &mut App, rx: mpsc::Receiver<Msg>) -> Result<()> {
    let mut term = Terminal::new(CrosstermBackend::new(std::io::stdout()))?;
    term.hide_cursor()?;
    let mut mouse_on = false;
    let mut last_toast_redraw = Instant::now();
    let mut first_frame = None;
    let mut book_open = None;
    let timing = std::env::var_os("TOMES_TIMING").is_some();
    loop {
        if app.mouse != mouse_on {
            mouse_on = app.mouse;
            if mouse_on {
                execute!(std::io::stdout(), EnableMouseCapture)?;
            } else {
                execute!(std::io::stdout(), DisableMouseCapture)?;
            }
        }
        app.tick_anim();
        queue!(std::io::stdout(), BeginSynchronizedUpdate)?;
        if app.needs_clear {
            app.needs_clear = false;
            // Not term.clear(): that asks for the cursor position, and the
            // input thread would eat the answer
            let size = term.size()?;
            term.resize(ratatui::layout::Rect::new(0, 0, size.width, size.height))?;
        }

        let completed = term.draw(|f| app.draw(f))?;
        // Clickable links
        if app.config.hyperlinks && matches!(app.mode, Mode::Normal | Mode::Visual { .. } | Mode::Search { .. }) {
            let links: Vec<(u16, u16, u16, String)> = app
                .screen_links
                .iter()
                .filter_map(|s| {
                    let link = app.page.links.get(s.link)?;
                    let url = match &link.target {
                        model::Target::External(u) => u.clone(),
                        model::Target::Footnote(_) => return None,
                        _ => app.book.source.web_url(&link.href)?,
                    };
                    Some((s.y, s.x0, s.x1, url))
                })
                .collect();
            let mut out = std::io::stdout();
            ui::hyperlinks(&mut out, completed.buffer, &links)?;
        }
        execute!(std::io::stdout(), EndSynchronizedUpdate)?;
        if first_frame.is_none() {
            first_frame = START.get().map(|s| s.elapsed());
        }
        if book_open.is_none() && app.loader.opening.is_none() {
            book_open = START.get().map(|s| s.elapsed());
        }
        if app.quit {
            if timing {
                if let Some(t) = first_frame {
                    app.toast(format!("first frame after {} ms", t.as_millis()));
                    eprintln!("{}: first frame after {} ms", config::app_name(), t.as_millis());
                }
                if let Some(t) = book_open {
                    eprintln!("{}: book open after {} ms", config::app_name(), t.as_millis());
                }
            }
            return Ok(());
        }
        // Drawing asked for a full redraw (images moved)
        if app.needs_clear {
            continue;
        }
        // Wait for something to happen
        let mut timeout = if app.anim.is_some() {
            Duration::from_millis(16)
        } else if app.loader.is_loading() {
            // The spinner
            Duration::from_millis(80)
        } else if app.toast.as_ref().is_some_and(|(_, t)| t.elapsed() < Duration::from_millis(3600)) {
            Duration::from_millis(250)
        } else {
            Duration::from_millis(1000)
        };
        // Wake up to show the which-key panel after the delay if a prefix is pending
        if app.config.which_key && !app.pending.is_empty() && !app.which_key_showing() {
            if let Some(start) = app.which_key_start {
                let delay = Duration::from_millis(app.config.which_key_delay as u64);
                if let Some(remaining) = delay.checked_sub(start.elapsed()) {
                    timeout = timeout.min(remaining + Duration::from_millis(1));
                } else {
                    // Delay already elapsed; redraw immediately
                    timeout = Duration::ZERO;
                }
            }
        }
        match rx.recv_timeout(timeout) {
            Ok(msg) => {
                app.on_msg(msg);
                // Handle everything that's waiting before drawing again
                let start = Instant::now();
                while let Ok(m) = rx.try_recv() {
                    app.on_msg(m);
                    if app.quit || start.elapsed() > Duration::from_millis(30) {
                        break;
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if last_toast_redraw.elapsed() > Duration::from_secs(1) {
                    last_toast_redraw = Instant::now();
                }
                if let Some(t) = app.term.as_mut() {
                    t.check_exit();
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(()),
        }
        // What changed is written at most every few seconds (also while you
        // keep pressing keys), and on quit
        app.state.save_if_needed(false);
    }
}
