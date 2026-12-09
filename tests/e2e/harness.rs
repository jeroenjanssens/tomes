//! Shared harness for the end-to-end tests.
//!
//! [`Reader`] starts the program in a pty, sends key presses, and waits for
//! text to appear. [`TestHome`] creates an isolated `TOMES_HOME` with any
//! pre-populated caches the test needs. [`FixtureServer`] serves
//! `tests/fixtures/` over HTTP, with optional slow and offline modes.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};

// ------------------------------------------------------------------ constants

/// Visible columns and rows for the test terminal.
pub const COLS: u16 = 100;
pub const ROWS: u16 = 30;

/// How long the first frame may take (the program measures this itself).
/// A debug build takes about 150 ms on its own; with all the e2e tests at
/// once up to about 550 ms, so 1 s, which still catches a real slowdown
pub const FIRST_FRAME: Duration = Duration::from_millis(1000);

/// How long until there's something on the screen, program launch included.
pub const LAUNCH: Duration = Duration::from_secs(10);

/// How long a book that's locally available may take to open (debug builds).
pub const OPEN: Duration = Duration::from_secs(20);

/// How long for a UI action to take effect.
pub const ACTION: Duration = Duration::from_secs(5);

/// Time limits times `TOMES_E2E_SLOW` (e.g. `3` on CI's shared machines,
/// which are slower than a laptop now and then); 1 when it isn't set
pub fn slow(d: Duration) -> Duration {
    let f: f64 = std::env::var("TOMES_E2E_SLOW").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0);
    d.mul_f64(f.max(1.0))
}

// ------------------------------------------------------------------ Reader

/// The program running in a pty.
pub struct Reader {
    output: Receiver<Vec<u8>>,
    vt: avt::Terminal,
    pending: Vec<u8>,
    /// Everything ever written to the pty
    pub raw: Vec<u8>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
    _master: Box<dyn MasterPty + Send>,
    pub started: Instant,
    /// When a lone Esc was sent: a key right after it would read as Alt and
    /// that key, so the next one waits
    last_esc: Option<Instant>,
}

impl Reader {
    /// Start the program in a new pty with `TOMES_HOME` from `home`.
    pub fn start(home: &Path, args: &[&str]) -> Reader {
        // (Opening a pty can fail for a moment when many are open at once:
        // tests in parallel, next to other programs' terminals)
        let size = PtySize { rows: ROWS, cols: COLS, pixel_width: 0, pixel_height: 0 };
        let pair = (0..20)
            .find_map(|i| {
                native_pty_system().openpty(size).ok().or_else(|| {
                    std::thread::sleep(Duration::from_millis(50 * (i + 1)));
                    None
                })
            })
            .expect("open a pty");
        let mut cmd = CommandBuilder::new(env!("CARGO_BIN_EXE_tomes"));
        cmd.args(args);
        cmd.cwd(env!("CARGO_MANIFEST_DIR"));
        cmd.env("TERM", "xterm-256color");
        cmd.env("TOMES_HOME", home);
        cmd.env("TOMES_NO_QUERY", "1");
        cmd.env("TOMES_TIMING", "1");
        cmd.env_remove("TMUX");
        cmd.env_remove("TMUX_PANE");
        cmd.env_remove("COLORTERM");
        let started = Instant::now();
        let child = pair.slave.spawn_command(cmd).expect("tomes starts");
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader().expect("pty output");
        let writer = pair.master.take_writer().expect("pty input");
        let (tx, output) = channel();
        std::thread::spawn(move || {
            let mut buf = [0u8; 8192];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        Reader {
            output,
            vt: avt::Terminal::new(COLS as usize, ROWS as usize).expect("a terminal"),
            pending: Vec::new(),
            raw: Vec::new(),
            writer,
            child,
            _master: pair.master,
            started,
            last_esc: None,
        }
    }

    fn feed_bytes(&mut self, bytes: &[u8]) {
        self.raw.extend_from_slice(bytes);
        self.pending.extend_from_slice(bytes);
        let valid = match std::str::from_utf8(&self.pending) {
            Ok(_) => self.pending.len(),
            Err(e) if e.error_len().is_none() => e.valid_up_to(),
            Err(_) => self.pending.len(),
        };
        let chunk: Vec<u8> = self.pending.drain(..valid).collect();
        self.vt.feed(String::from_utf8_lossy(&chunk).as_ref());
    }

    /// The current screen content as a single string (rows joined by newlines).
    pub fn screen(&self) -> String {
        self.vt.screen().visible_rows().map(|r| r.text()).collect::<Vec<_>>().join("\n")
    }

    /// Wait until `text` appears on the screen, returning elapsed time since
    /// the program started, or `None` on timeout.
    pub fn wait_for(&mut self, text: &str, within: Duration) -> Option<Duration> {
        let within = slow(within);
        let deadline = Instant::now() + within;
        loop {
            if self.screen().contains(text) {
                return Some(self.started.elapsed());
            }
            let left = deadline.checked_duration_since(Instant::now())?;
            match self.output.recv_timeout(left.min(Duration::from_millis(20))) {
                Ok(b) => self.feed_bytes(&b),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    return self.screen().contains(text).then(|| self.started.elapsed());
                }
            }
        }
    }

    /// Wait for `text` on screen; panic with the current screen on timeout.
    pub fn expect(&mut self, text: &str, within: Duration) {
        if self.wait_for(text, within).is_none() {
            panic!("{text:?} not on screen within {within:?};\n{}", self.screen());
        }
    }

    /// Wait for `text` to disappear from the screen.
    pub fn wait_gone(&mut self, text: &str, within: Duration) {
        let within = slow(within);
        let deadline = Instant::now() + within;
        loop {
            if !self.screen().contains(text) {
                return;
            }
            let Some(left) = deadline.checked_duration_since(Instant::now()) else {
                panic!("{text:?} still on screen after {within:?};\n{}", self.screen());
            };
            if let Ok(b) = self.output.recv_timeout(left.min(Duration::from_millis(20))) {
                self.feed_bytes(&b);
            }
        }
    }

    /// Send bytes to the program's standard input (key presses).
    pub fn press(&mut self, keys: &str) {
        self.press_raw(keys.as_bytes());
    }

    /// Send raw bytes. A lone Esc is followed by a pause before the next
    /// bytes (as a terminal tells Esc from Alt: by the time in between).
    pub fn press_raw(&mut self, bytes: &[u8]) {
        const GAP: Duration = Duration::from_millis(150);
        if let Some(t) = self.last_esc.take() {
            if let Some(left) = GAP.checked_sub(t.elapsed()) {
                std::thread::sleep(left);
            }
        }
        self.writer.write_all(bytes).unwrap();
        self.writer.flush().unwrap();
        if bytes == b"\x1b" {
            self.last_esc = Some(Instant::now());
        }
    }

    /// Wait for the program to exit, returning its exit code or `None` on timeout.
    pub fn exit_code(&mut self, within: Duration) -> Option<u32> {
        let within = slow(within);
        let deadline = Instant::now() + within;
        while Instant::now() < deadline {
            while let Ok(b) = self.output.try_recv() {
                self.feed_bytes(&b);
            }
            if let Ok(Some(status)) = self.child.try_wait() {
                while let Ok(b) = self.output.recv_timeout(Duration::from_millis(50)) {
                    self.feed_bytes(&b);
                }
                return Some(status.exit_code());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        None
    }

    /// Press `q` and assert that the program exits 0.
    pub fn quit(&mut self) {
        self.press("q");
        assert_eq!(self.exit_code(Duration::from_secs(10)), Some(0), "quit failed\n{}", self.screen());
    }

    /// Press `q`, assert exit 0, and check that the first-frame time was under
    /// `FIRST_FRAME` (the startup timing test).
    pub fn quit_in_time(&mut self) {
        self.quit_in_time_limit(FIRST_FRAME);
    }

    /// Like `quit_in_time` but with a caller-supplied limit.
    /// Use a larger value for books that are big enough that parsing takes
    /// noticeably longer when many tests run in parallel.
    pub fn quit_in_time_limit(&mut self, limit: Duration) {
        let limit = slow(limit);
        self.press("q");
        assert_eq!(self.exit_code(Duration::from_secs(10)), Some(0), "{}", self.screen());
        let raw = String::from_utf8_lossy(&self.raw).to_string();
        let ms: u64 = raw
            .split("first frame after ")
            .nth(1)
            .and_then(|r| r.split(" ms").next())
            .and_then(|n| n.trim().parse().ok())
            .unwrap_or_else(|| panic!("no timing in:\n{raw}"));
        eprintln!("first frame after {ms} ms");
        assert!(Duration::from_millis(ms) < limit, "first frame took {ms} ms (limit {} ms)", limit.as_millis());
    }

    /// Wait for `text` to appear within `LAUNCH`; panic if it doesn't.
    pub fn first_frame(&mut self, text: &str) {
        if self.wait_for(text, LAUNCH).is_none() {
            panic!("{text:?} not on screen within {} s;\n{}", LAUNCH.as_secs(), self.screen());
        }
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

// ------------------------------------------------------------------ TestHome

/// An isolated `TOMES_HOME` directory for one test.
pub struct TestHome {
    pub path: PathBuf,
}

static HOME_N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

impl TestHome {
    /// Create a new, empty test home with the standard minimal configuration.
    ///
    /// `library_url = ""` prevents any network fetch of the book list.
    /// `clipboard = "osc52"` keeps the test from touching the OS clipboard.
    /// `images = "none"` skips image rendering.
    pub fn new(tag: &str) -> TestHome {
        let n = HOME_N.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("tomes-e2e-{}-{n}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("cache/devdocs")).unwrap();
        std::fs::write(dir.join("config.toml"), "library_url = \"\"\nclipboard = \"osc52\"\nimages = \"none\"\n")
            .unwrap();
        std::fs::write(dir.join("cache/devdocs/docs.json"), "[]").unwrap();
        TestHome { path: dir }
    }

    /// Append extra TOML to the config file.
    pub fn append_config(&self, extra: &str) {
        let mut c = std::fs::read_to_string(self.path.join("config.toml")).unwrap();
        c.push_str(extra);
        std::fs::write(self.path.join("config.toml"), c).unwrap();
    }

    /// Write `library.toml` in the home directory.
    pub fn write_library(&self, content: &str) {
        std::fs::write(self.path.join("library.toml"), content).unwrap();
    }

    /// Write `state.json` in the home directory.
    pub fn write_state(&self, content: &str) {
        std::fs::write(self.path.join("state.json"), content).unwrap();
    }

    /// Write the state so the program opens `book_path` on start.
    pub fn set_last_book(&self, book_path: &str) {
        let state = format!(
            r#"{{"books": {{"{book_path}": {{"location": "{book_path}", "title": "Fixture Book", "opened": 1}}}}}}"#
        );
        self.write_state(&state);
    }

    /// Write a fresh `feed.json` for `url` into the feed cache.
    ///
    /// `feed_json` is the serialised `Feed` struct, e.g.:
    /// ```json
    /// {"title":"...", "items":[...]}
    /// ```
    pub fn write_feed_cache(&self, url: &str, feed_json: &str) {
        let name = feed_cache_name(url);
        let dir = self.path.join("cache").join("feeds").join(&name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("feed.json"), feed_json).unwrap();
    }

    /// Pre-write a discussion HTML into the feed's `comments/` directory so
    /// the program reads it without hitting the network.
    pub fn write_discussion_cache(&self, feed_url: &str, item_id: &str, html: &str) {
        let name = feed_cache_name(feed_url);
        let dir = self.path.join("cache").join("feeds").join(&name).join("comments");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{}.html", page_id(item_id))), html).unwrap();
    }

    /// Pre-write a search scope cache entry for `query` under `scope_name`
    /// (e.g. `"wikipedia"`, `"hn_best"`).
    ///
    /// The file is written fresh (mtime = now), so the program treats it as
    /// valid and skips the network.
    pub fn write_search_cache(&self, scope_name: &str, query: &str, bytes: &[u8]) {
        let dir = self.path.join("cache").join("search").join(scope_name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{}.bin", query_cache_name(query))), bytes).unwrap();
    }
}

impl Drop for TestHome {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

// ------------------------------------------------------------------ hashes

/// The cache directory name for a feed URL (mirrors `feed::mod::cache_dir`).
pub fn feed_cache_name(url: &str) -> String {
    url.split("://")
        .nth(1)
        .unwrap_or(url)
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' })
        .collect()
}

/// A stable file name for a feed item id (FNV-1a of its bytes).
pub fn page_id(id: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in id.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

/// A stable file name for a search query (FNV-1a of its lowercased bytes).
pub fn query_cache_name(query: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in query.to_lowercase().bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

// ------------------------------------------------------------------ FixtureServer

/// An HTTP server that serves files from `tests/fixtures/` (rooted at the
/// repository root). The root path passed to `start` is relative to the
/// crate root (e.g. `"tests/fixtures"`).
///
/// Two control flags:
///
/// - **slow**: if set before the first request arrives, the response is
///   held until `release()` is called. Reset after each connection is
///   released so subsequent requests are fast.
/// - **offline**: all requests return 404.
#[allow(dead_code)]
pub struct FixtureServer {
    /// The base URL, e.g. `"http://127.0.0.1:12345"`.
    pub url: String,
    slow: Arc<AtomicBool>,
    offline: Arc<AtomicBool>,
}

impl FixtureServer {
    /// Start a server rooted at `root` (relative to the crate root).
    pub fn start(root: &'static str) -> FixtureServer {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let slow = Arc::new(AtomicBool::new(false));
        let offline = Arc::new(AtomicBool::new(false));
        let slow2 = slow.clone();
        let offline2 = offline.clone();
        std::thread::spawn(move || run_server(listener, root, slow2, offline2));
        FixtureServer { url, slow, offline }
    }

    /// Start a "slow" server: responses are held until `release()` is called.
    pub fn start_slow(root: &'static str) -> FixtureServer {
        let srv = FixtureServer::start(root);
        srv.slow.store(true, Ordering::SeqCst);
        srv
    }

    /// Hold the next request (set before the request arrives).
    #[allow(dead_code)]
    pub fn set_slow(&self) {
        self.slow.store(true, Ordering::SeqCst);
    }

    /// Let through all currently-waiting responses (and clear the slow flag).
    pub fn release(&self) {
        self.slow.store(false, Ordering::SeqCst);
    }

    /// All subsequent requests return 404.
    #[allow(dead_code)]
    pub fn go_offline(&self) {
        self.offline.store(true, Ordering::SeqCst);
    }

    /// Go back online.
    #[allow(dead_code)]
    pub fn go_online(&self) {
        self.offline.store(false, Ordering::SeqCst);
    }
}

fn run_server(listener: TcpListener, root: &'static str, slow: Arc<AtomicBool>, offline: Arc<AtomicBool>) {
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { break };
        let slow_flag = slow.clone();
        let offline_flag = offline.clone();
        std::thread::spawn(move || {
            // If slow, spin until the flag is cleared by the test.
            while slow_flag.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(10));
            }
            // Read the request.
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..n]);
            let path = request.split_whitespace().nth(1).unwrap_or("/").trim_start_matches('/');
            let path = path.split('?').next().unwrap_or("");
            let path = if path.is_empty() || path.ends_with('/') { format!("{path}index.html") } else { path.into() };
            let response = if offline_flag.load(Ordering::SeqCst) {
                b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()
            } else {
                let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(root).join(&path);
                match std::fs::read(&file) {
                    Ok(body) => {
                        let ct = content_type(&path);
                        let mut r = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: {ct}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            body.len()
                        )
                        .into_bytes();
                        r.extend(body);
                        r
                    }
                    Err(_) => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
                }
            };
            let _ = stream.write_all(&response);
        });
    }
}

fn content_type(path: &str) -> &'static str {
    if path.ends_with(".html") {
        "text/html; charset=utf-8"
    } else if path.ends_with(".xml") || path.ends_with(".atom") || path.ends_with(".rss") {
        "application/xml; charset=utf-8"
    } else if path.ends_with(".json") {
        "application/json; charset=utf-8"
    } else if path.ends_with(".css") {
        "text/css"
    } else if path.ends_with(".js") {
        "application/javascript"
    } else {
        "application/octet-stream"
    }
}

// ------------------------------------------------------------------ key helpers

/// Escape key byte.
pub const ESC: &str = "\x1b";
/// Enter / carriage return.
pub const ENTER: &str = "\r";
/// Backspace (DEL byte — the Back action).
pub const BACKSPACE: &str = "\x7f";
/// Ctrl-P (search/Find).
pub const CTRL_P: &str = "\x10";
/// Ctrl-R (next scope in search picker).
pub const CTRL_R: &str = "\x12";
/// Ctrl-O (Back action).
#[allow(dead_code)]
pub const CTRL_O: &str = "\x0f";
/// Tab byte.
pub const TAB: &str = "\x09";
/// Space (the leader key).
pub const SPACE: &str = " ";
