//! The reader starts at once, however long its book takes: it draws a
//! "Loading …" popup first, and reads the book on a thread.
//!
//! These run the program in a terminal of its own (a pty). A book from a web
//! server that doesn't answer yet shows that the first frame doesn't wait
//! for the book. The time limit, on what `TOMES_TIMING` reports (from the
//! start of `run` to the first frame), catches anything slow that creeps
//! into the start: asking a program, reading a big file, downloading.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};

/// How long the first frame may take, as the program measures it. It's
/// about 10 ms in a release build, and 40 to 80 ms in a debug build; this is
/// for a debug build on a busy machine.
const FIRST_FRAME: Duration = Duration::from_millis(500);

/// How long until there's something on the screen, starting the program
/// included (that alone can take most of a second here: a debug build is
/// big, and a new one gets checked before it runs)
const LAUNCH: Duration = Duration::from_secs(10);

/// How long a book that's there may take to open (in a debug build)
const OPEN: Duration = Duration::from_secs(20);

const COLS: u16 = 100;
const ROWS: u16 = 30;

/// The program, running in a terminal
struct Reader {
    output: Receiver<Vec<u8>>,
    vt: avt::Terminal,
    pending: Vec<u8>,
    /// Everything it wrote
    raw: Vec<u8>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
    _master: Box<dyn MasterPty + Send>,
    started: Instant,
}

impl Reader {
    fn start(home: &Path, args: &[&str]) -> Reader {
        let pair = native_pty_system()
            .openpty(PtySize { rows: ROWS, cols: COLS, pixel_width: 0, pixel_height: 0 })
            .expect("a pty");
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
        let mut reader = pair.master.try_clone_reader().expect("the pty's output");
        let writer = pair.master.take_writer().expect("the pty's input");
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
        }
    }

    fn feed(&mut self, bytes: &[u8]) {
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

    fn screen(&self) -> String {
        self.vt.screen().visible_rows().map(|r| r.text()).collect::<Vec<_>>().join("\n")
    }

    /// When the text was on the screen (since the program started), if it
    /// was in time
    fn wait_for(&mut self, text: &str, within: Duration) -> Option<Duration> {
        let deadline = Instant::now() + within;
        loop {
            if self.screen().contains(text) {
                return Some(self.started.elapsed());
            }
            let left = deadline.checked_duration_since(Instant::now())?;
            match self.output.recv_timeout(left.min(Duration::from_millis(20))) {
                Ok(b) => self.feed(&b),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    return self.screen().contains(text).then(|| self.started.elapsed());
                }
            }
        }
    }

    fn press(&mut self, keys: &str) {
        self.writer.write_all(keys.as_bytes()).unwrap();
        self.writer.flush().unwrap();
    }

    /// The exit code, once the program is done
    fn exit_code(&mut self, within: Duration) -> Option<u32> {
        let deadline = Instant::now() + within;
        while Instant::now() < deadline {
            // Keep reading, so the program isn't stuck writing
            while let Ok(b) = self.output.try_recv() {
                self.feed(&b);
            }
            if let Ok(Some(status)) = self.child.try_wait() {
                while let Ok(b) = self.output.recv_timeout(Duration::from_millis(50)) {
                    self.feed(&b);
                }
                return Some(status.exit_code());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        None
    }

    /// The first frame, with this on it
    fn first_frame(&mut self, text: &str) {
        if self.wait_for(text, LAUNCH).is_none() {
            panic!("{text:?} wasn't on the screen within {} s; the screen:\n{}", LAUNCH.as_secs(), self.screen());
        }
    }

    /// Quit, and check how long the first frame took (as the program says
    /// when it's done, on the screen it then leaves)
    fn quit_in_time(&mut self) {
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
        assert!(
            Duration::from_millis(ms) < FIRST_FRAME,
            "the first frame took {ms} ms (at most {} ms)",
            FIRST_FRAME.as_millis()
        );
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

/// A `TOMES_HOME` of its own, with nothing to download: the list of books
/// isn't fetched, and DevDocs' list is there (empty)
fn home(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tomes-startup-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("cache/devdocs")).unwrap();
    std::fs::write(dir.join("config.toml"), "library_url = \"\"\nclipboard = \"osc52\"\nimages = \"none\"\n").unwrap();
    std::fs::write(dir.join("cache/devdocs/docs.json"), "[]").unwrap();
    dir
}

/// A web server with a book, that doesn't answer until it's let go
fn slow_server(root: &'static str) -> (String, Arc<AtomicBool>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let go = Arc::new(AtomicBool::new(false));
    let g = go.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let go = g.clone();
            std::thread::spawn(move || {
                while !go.load(Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_millis(10));
                }
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]);
                let path = request.split_whitespace().nth(1).unwrap_or("/").trim_start_matches('/');
                let path = path.split('?').next().unwrap_or("");
                let path =
                    if path.is_empty() || path.ends_with('/') { format!("{path}index.html") } else { path.into() };
                let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(root).join(&path);
                let response = match std::fs::read(&file) {
                    Ok(body) => {
                        let mut r =
                            format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len())
                                .into_bytes();
                        r.extend(body);
                        r
                    }
                    Err(_) => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
                };
                let _ = stream.write_all(&response);
            });
        }
    });
    (url, go)
}

#[test]
fn the_first_frame_doesnt_wait_for_the_book() {
    let home = home("slow");
    let (url, go) = slow_server("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home, &[&url]);
    // The server hasn't answered: this is drawn before the book is read
    r.first_frame("Loading 127.0.0.1:");
    assert!(r.screen().contains("Esc stops"), "{}", r.screen());
    // The book comes in, and the popup goes
    go.store(true, Ordering::SeqCst);
    assert!(r.wait_for("This is a fixture with a footnote", OPEN).is_some(), "{}", r.screen());
    assert!(!r.screen().contains("Loading"), "{}", r.screen());
    r.quit_in_time();
    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn esc_stops_loading() {
    let home = home("esc");
    let (url, _go) = slow_server("tests/fixtures/mdbook/book");
    let mut r = Reader::start(&home, &[&url]);
    r.first_frame("Loading 127.0.0.1:");
    r.press("\x1b");
    // Nothing to read yet: the library
    assert!(r.wait_for("Library", Duration::from_secs(5)).is_some(), "{}", r.screen());
    assert!(!r.screen().contains("Loading 127.0.0.1:"), "{}", r.screen());
    r.quit_in_time();
    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn a_big_book_on_disk_opens_at_once() {
    let home = home("disk");
    let mut r = Reader::start(&home, &["tests/fixtures/dsatcl"]);
    r.first_frame("Data Science at the Command Line");
    r.quit_in_time();
    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn the_library_opens_at_once() {
    // No book read yet: the library, which lists man pages, info manuals and
    // the API docs (none of which it may take long to find)
    let home = home("library");
    let mut r = Reader::start(&home, &[]);
    r.first_frame("Library");
    r.quit_in_time();
    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn a_book_that_isnt_there_is_an_error() {
    let home = home("missing");
    let mut r = Reader::start(&home, &["/no/such/book"]);
    assert_eq!(r.exit_code(OPEN), Some(1), "{}", r.screen());
    assert!(r.screen().contains("no such file or directory"), "{}", r.screen());
    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn a_chapter_that_isnt_there_is_an_error() {
    let home = home("chapter");
    let mut r = Reader::start(&home, &["-c", "99", "tests/fixtures/mdbook/book"]);
    assert_eq!(r.exit_code(OPEN), Some(1), "{}", r.screen());
    assert!(r.screen().contains("no chapter \"99\""), "{}", r.screen());
    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn the_book_you_read_last_is_gone_the_library() {
    let home = home("gone");
    std::fs::write(
        home.join("state.json"),
        r#"{"books": {"/no/such/book": {"location": "/no/such/book", "title": "Gone", "opened": 1}}}"#,
    )
    .unwrap();
    let mut r = Reader::start(&home, &[]);
    r.first_frame("Library");
    assert!(r.wait_for("Can't open the book you read last", Duration::from_secs(5)).is_some(), "{}", r.screen());
    r.quit_in_time();
    let _ = std::fs::remove_dir_all(home);
}

/// A home where you read the fixture mdBook last
fn home_with_last_book(name: &str, config: &str) -> PathBuf {
    let home = home(name);
    let book = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mdbook/book");
    let book = book.canonicalize().unwrap().display().to_string();
    let state = format!(r#"{{"books": {{"{book}": {{"location": "{book}", "title": "Fixture Book", "opened": 1}}}}}}"#);
    std::fs::write(home.join("state.json"), state).unwrap();
    let mut c = std::fs::read_to_string(home.join("config.toml")).unwrap();
    c.push_str(config);
    std::fs::write(home.join("config.toml"), c).unwrap();
    home
}

#[test]
fn without_a_book_the_book_you_read_last() {
    let home = home_with_last_book("last", "");
    let mut r = Reader::start(&home, &[]);
    assert!(r.wait_for("This is a fixture with a footnote", OPEN).is_some(), "{}", r.screen());
    r.quit_in_time();
    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn start_library_shows_the_library() {
    let home = home_with_last_book("start-library", "start = \"library\"\n");
    let mut r = Reader::start(&home, &[]);
    r.first_frame("Library");
    assert!(r.wait_for("Fixture Book", Duration::from_secs(5)).is_some(), "{}", r.screen());
    assert!(!r.screen().contains("Loading"), "{}", r.screen());
    // q quits: there's no book behind the library
    r.quit_in_time();
    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn start_library_still_opens_a_book_you_ask_for() {
    let home = home_with_last_book("start-library-book", "start = \"library\"\n");
    let mut r = Reader::start(&home, &["tests/fixtures/mdbook/book"]);
    assert!(r.wait_for("This is a fixture with a footnote", OPEN).is_some(), "{}", r.screen());
    r.quit_in_time();
    let _ = std::fs::remove_dir_all(home);
}
