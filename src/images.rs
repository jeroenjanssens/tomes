//! Images: sizes for layout, decoding on a background thread, and protocols
//! (Kitty, iTerm2, Sixel, half blocks) via ratatui-image. Images are "sliced"
//! so they can scroll partly off screen.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::Cursor;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use image::DynamicImage;
use ratatui::layout::Size;
use ratatui_image::picker::Picker;
use ratatui_image::sliced::SlicedProtocol;

use crate::source::Source;

pub struct Images {
    pub picker: Option<Picker>,
    source: Arc<dyn Source>,
    dims: RefCell<HashMap<String, Option<(u32, u32)>>>,
    decoded: HashMap<String, Option<Arc<DynamicImage>>>,
    pending: HashSet<String>,
    protocols: HashMap<(String, u16, u16), SlicedProtocol>,
    order: VecDeque<(String, u16, u16)>,
    /// Which book the images are for (decoding can finish after a switch)
    gen: u64,
}

pub enum ImageMsg {
    /// (book generation, src, image)
    Decoded(u64, String, Option<DynamicImage>),
}

fn read_src(source: &dyn Source, src: &str) -> Option<Vec<u8>> {
    if let Some(data) = src.strip_prefix("data:") {
        let (meta, payload) = data.split_once(',')?;
        if meta.ends_with(";base64") {
            use base64::Engine;
            return base64::engine::general_purpose::STANDARD.decode(payload.trim()).ok();
        }
        return Some(payload.as_bytes().to_vec());
    }
    if src.starts_with("http://") || src.starts_with("https://") {
        return web_image(src);
    }
    if src.contains("://") {
        return None;
    }
    source.read(src)
}

/// An image on another site (in a web article or a feed), cached
fn web_image(url: &str) -> Option<Vec<u8>> {
    let file = crate::config::cache_dir().map(|d| d.join("images").join(format!("{:016x}", fnv(url))));
    if let Some(data) = file.as_ref().and_then(|f| std::fs::read(f).ok()) {
        return Some(data);
    }
    let data = crate::source::http_get(url).ok()?;
    if let Some(f) = &file {
        let _ = std::fs::create_dir_all(f.parent().unwrap_or(std::path::Path::new(".")));
        let _ = std::fs::write(f, &data);
    }
    Some(data)
}

fn is_svg(src: &str, data: &[u8]) -> bool {
    src.ends_with(".svg")
        || src.starts_with("data:image/svg")
        || data.starts_with(b"<svg")
        || data.starts_with(b"<?xml")
}

fn svg_tree(data: &[u8]) -> Option<resvg::usvg::Tree> {
    let mut opt = resvg::usvg::Options::default();
    opt.fontdb_mut().load_system_fonts();
    resvg::usvg::Tree::from_data(data, &opt).ok()
}

/// Decode an image; SVG is rendered at twice its size (sharper when scaled)
pub fn decode(src: &str, data: &[u8]) -> Option<DynamicImage> {
    if is_svg(src, data) {
        let tree = svg_tree(data)?;
        let size = tree.size();
        let scale = (1600.0 / size.width().max(1.0)).clamp(1.0, 4.0);
        let w = (size.width() * scale).ceil() as u32;
        let h = (size.height() * scale).ceil() as u32;
        let mut pixmap = resvg::tiny_skia::Pixmap::new(w.max(1), h.max(1))?;
        pixmap.fill(resvg::tiny_skia::Color::WHITE);
        resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
        let img = image::RgbaImage::from_raw(w, h, pixmap.take())?;
        return Some(DynamicImage::ImageRgba8(img));
    }
    image::load_from_memory(data).ok()
}

impl Images {
    pub fn new(picker: Option<Picker>, source: Arc<dyn Source>) -> Self {
        Images {
            picker,
            source,
            dims: RefCell::new(HashMap::new()),
            decoded: HashMap::new(),
            pending: HashSet::new(),
            protocols: HashMap::new(),
            order: VecDeque::new(),
            gen: 0,
        }
    }

    /// Forget everything: another book was opened
    pub fn reset(&mut self, source: Arc<dyn Source>, gen: u64) {
        self.source = source;
        self.dims.borrow_mut().clear();
        self.decoded.clear();
        self.pending.clear();
        self.clear();
        self.gen = gen;
    }

    pub fn enabled(&self) -> bool {
        self.picker.is_some()
    }

    /// The protocol, and the size of a cell in pixels
    pub fn describe(&self) -> String {
        match &self.picker {
            None => "off".into(),
            Some(p) => {
                let name = match p.protocol_type() {
                    ratatui_image::picker::ProtocolType::Kitty => "Kitty",
                    ratatui_image::picker::ProtocolType::Iterm2 => "iTerm2",
                    ratatui_image::picker::ProtocolType::Sixel => "Sixel",
                    ratatui_image::picker::ProtocolType::Halfblocks => "half blocks (no image protocol found)",
                };
                let f = p.font_size();
                format!("{name}, cells of {}×{} pixels", f.width, f.height)
            }
        }
    }

    /// Height of a cell divided by its width
    pub fn cell_aspect(&self) -> f32 {
        match &self.picker {
            Some(p) => {
                let f = p.font_size();
                if f.width > 0 {
                    f.height as f32 / f.width as f32
                } else {
                    2.0
                }
            }
            None => 2.0,
        }
    }

    pub fn dims(&self, src: &str) -> Option<(u32, u32)> {
        // A formula's size is known once it's drawn
        if src.starts_with("math:") {
            return self.decoded.get(src).and_then(|d| d.as_ref()).map(|i| (i.width(), i.height()));
        }
        if let Some(d) = self.dims.borrow().get(src) {
            return *d;
        }
        let d = read_src(self.source.as_ref(), src).and_then(|data| {
            if is_svg(src, &data) {
                let t = svg_tree(&data)?;
                return Some((t.size().width().ceil() as u32, t.size().height().ceil() as u32));
            }
            image::ImageReader::new(Cursor::new(&data)).with_guessed_format().ok()?.into_dimensions().ok()
        });
        self.dims.borrow_mut().insert(src.to_string(), d);
        d
    }

    pub fn clear(&mut self) {
        self.protocols.clear();
        self.order.clear();
    }

    pub fn on_decoded(&mut self, gen: u64, src: String, img: Option<DynamicImage>) {
        if gen != self.gen {
            return;
        }
        self.pending.remove(&src);
        self.decoded.insert(src, img.map(Arc::new));
    }

    /// Start decoding an image in the background
    pub fn request<T: Send + 'static>(&mut self, src: &str, tx: &Sender<T>, wrap: fn(ImageMsg) -> T) {
        if self.decoded.contains_key(src) || self.pending.contains(src) || self.picker.is_none() {
            return;
        }
        self.pending.insert(src.to_string());
        let src = src.to_string();
        let tx = tx.clone();
        let gen = self.gen;
        #[cfg(feature = "math")]
        if src.starts_with("math:") {
            let done: Done = Box::new(move |m| {
                let _ = tx.send(wrap(m));
            });
            if let Ok(w) = math_worker().lock() {
                let _ = w.send((gen, src, done));
            }
            return;
        }
        let source = self.source.clone();
        std::thread::spawn(move || {
            let img = read_src(source.as_ref(), &src).and_then(|d| decode(&src, &d));
            let _ = tx.send(wrap(ImageMsg::Decoded(gen, src, img)));
        });
    }

    pub fn decoded(&self, src: &str) -> Option<Arc<DynamicImage>> {
        self.decoded.get(src).cloned().flatten()
    }

    pub fn failed(&self, src: &str) -> bool {
        matches!(self.decoded.get(src), Some(None))
    }

    /// The protocol for an image at a size in cells (cached)
    pub fn protocol(&mut self, src: &str, cols: u16, rows: u16) -> Option<&SlicedProtocol> {
        let key = (src.to_string(), cols, rows);
        if !self.protocols.contains_key(&key) {
            let img = self.decoded(src)?;
            let picker = self.picker.as_ref()?;
            let fs = picker.font_size();
            // Resize ourselves, so the image fills the slot exactly
            let w = (cols as u32 * fs.width as u32).max(1);
            let h = (rows as u32 * fs.height as u32).max(1);
            let resized = img.resize_exact(w, h, image::imageops::FilterType::Triangle);
            let proto = SlicedProtocol::new(picker, resized, Some(Size::new(cols, rows))).ok()?;
            self.protocols.insert(key.clone(), proto);
            self.order.push_back(key.clone());
            while self.order.len() > 24 {
                if let Some(old) = self.order.pop_front() {
                    self.protocols.remove(&old);
                }
            }
        }
        self.protocols.get(&key)
    }
}

/// Book covers for the library's grid: fetched on a few threads, cached in
/// `cache/covers/`, and kept apart from the figures so neither evicts the
/// other.
#[derive(Default)]
pub struct Covers {
    /// By key (the cover's URL, or the book's location when the cover comes
    /// from its start page): the image, or `None` when there's none
    decoded: HashMap<String, Option<Arc<DynamicImage>>>,
    pending: HashSet<String>,
    protocols: HashMap<(String, u16, u16), ratatui_image::protocol::Protocol>,
    order: VecDeque<(String, u16, u16)>,
    jobs: Option<std::sync::mpsc::Sender<CoverJob>>,
}

struct CoverJob {
    key: String,
    cover: Option<String>,
    location: String,
    done: Box<dyn Fn(String, Option<DynamicImage>) + Send>,
}

/// Covers bigger than this aren't downloaded
const COVER_LIMIT: usize = crate::library::COVER_LIMIT;

fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Read a cover: from the cache when it's fresh, else from where it is
/// (falling back to the cache)
fn fetch_cover(key: &str, cover: Option<&str>, location: &str) -> Option<Vec<u8>> {
    let file = crate::config::cache_dir().map(|d| d.join("covers").join(format!("{:016x}", fnv(key))));
    let cached = || file.as_ref().and_then(|f| std::fs::read(f).ok());
    let days = crate::source::cache_days();
    let fresh =
        file.as_ref().and_then(|f| std::fs::metadata(f).ok()).and_then(|m| m.modified().ok()).is_some_and(|t| {
            t.elapsed().is_ok_and(|age| days > 0 && age < std::time::Duration::from_secs(days * 86400))
        });
    if fresh {
        return cached();
    }
    let read = |src: &str, source: Option<&dyn Source>, base: &str| -> Option<Vec<u8>> {
        if src.starts_with("http://") || src.starts_with("https://") {
            return crate::source::http_get(src).ok();
        }
        if let Some(s) = source {
            return s.read(&crate::formats::html::resolve_path(base, src));
        }
        let path = match src.strip_prefix("~/") {
            Some(rest) => dirs::home_dir()?.join(rest),
            None => std::path::PathBuf::from(src.strip_prefix("file://").unwrap_or(src)),
        };
        std::fs::read(path).ok()
    };
    let data = match cover {
        Some(c) => read(c, None, ""),
        None => {
            // An EPUB's own cover, or what the book's start page says
            let source = crate::source::open_location(location).ok()?;
            if source.is_epub() {
                let cover = crate::formats::epub::package(source.as_ref())?.cover?;
                return source.read(&cover);
            }
            let start = source.start();
            let html = String::from_utf8_lossy(&source.read(&start)?).to_string();
            let src = crate::formats::cover_image(&scraper::Html::parse_document(&html))?;
            read(&src, Some(source.as_ref()), &start)
        }
    };
    match data {
        Some(d) if d.len() <= COVER_LIMIT && (image::guess_format(&d).is_ok() || is_svg("", &d)) => {
            if let Some(f) = &file {
                if let Some(dir) = f.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                let _ = std::fs::write(f, &d);
            }
            Some(d)
        }
        _ => cached(),
    }
}

impl Covers {
    /// The key a book's cover is known by
    pub fn key(cover: Option<&str>, location: &str) -> String {
        match cover {
            Some(c) => c.to_string(),
            None => format!("page:{location}"),
        }
    }

    /// Start fetching a cover (if it isn't known or on its way)
    pub fn request(
        &mut self,
        cover: Option<&str>,
        location: &str,
        done: impl Fn(String, Option<DynamicImage>) + Send + 'static,
    ) {
        let key = Self::key(cover, location);
        if self.decoded.contains_key(&key) || self.pending.contains(&key) {
            return;
        }
        let jobs = self.jobs.get_or_insert_with(|| {
            let (tx, rx) = std::sync::mpsc::channel::<CoverJob>();
            let rx = Arc::new(std::sync::Mutex::new(rx));
            for _ in 0..4 {
                let rx = rx.clone();
                std::thread::spawn(move || loop {
                    let job = match rx.lock() {
                        Ok(r) => match r.recv() {
                            Ok(j) => j,
                            Err(_) => return,
                        },
                        Err(_) => return,
                    };
                    let img = fetch_cover(&job.key, job.cover.as_deref(), &job.location)
                        .and_then(|d| decode(job.cover.as_deref().unwrap_or(""), &d))
                        // Covers are small on screen
                        .map(|i| {
                            if i.height() > 900 {
                                i.resize(900, 900, image::imageops::FilterType::Triangle)
                            } else {
                                i
                            }
                        });
                    (job.done)(job.key, img);
                });
            }
            tx
        });
        self.pending.insert(key.clone());
        let _ = jobs.send(CoverJob {
            key,
            cover: cover.map(String::from),
            location: location.to_string(),
            done: Box::new(done),
        });
    }

    pub fn on_fetched(&mut self, key: String, img: Option<DynamicImage>) {
        self.pending.remove(&key);
        self.decoded.insert(key, img.map(Arc::new));
    }

    /// `None`: not fetched yet; `Some(None)`: there's no cover
    pub fn get(&self, key: &str) -> Option<Option<Arc<DynamicImage>>> {
        self.decoded.get(key).cloned()
    }

    /// The cover scaled to fit in `cols` × `rows` cells (keeping its shape),
    /// and its size in cells
    pub fn protocol(
        &mut self,
        picker: &Picker,
        key: &str,
        cols: u16,
        rows: u16,
    ) -> Option<(&ratatui_image::protocol::Protocol, u16, u16)> {
        let img = self.decoded.get(key)?.clone()?;
        let fs = picker.font_size();
        let (cw, ch) = (fs.width.max(1) as f32, fs.height.max(1) as f32);
        let scale = (cols as f32 * cw / img.width().max(1) as f32).min(rows as f32 * ch / img.height().max(1) as f32);
        let fc = ((img.width() as f32 * scale / cw).round() as u16).clamp(1, cols);
        let fr = ((img.height() as f32 * scale / ch).round() as u16).clamp(1, rows);
        let k = (key.to_string(), fc, fr);
        if !self.protocols.contains_key(&k) {
            let w = fc as u32 * fs.width as u32;
            let h = fr as u32 * fs.height as u32;
            let resized = img.resize_exact(w.max(1), h.max(1), image::imageops::FilterType::Triangle);
            let proto = picker.new_protocol(resized, Size::new(fc, fr), ratatui_image::Resize::Fit(None)).ok()?;
            self.protocols.insert(k.clone(), proto);
            self.order.push_back(k.clone());
            while self.order.len() > 96 {
                if let Some(old) = self.order.pop_front() {
                    self.protocols.remove(&old);
                }
            }
        }
        self.protocols.get(&k).map(|p| (p, fc, fr))
    }
}

// ---------------------------------------------------------------- math

/// The image of a formula: its key says everything it's drawn with, so a
/// change of colors or cell size draws it again
pub fn math_src(tex: &str, color: (u8, u8, u8), bg: Option<(u8, u8, u8)>, cell: (u16, u16)) -> String {
    let hex = |c: (u8, u8, u8)| format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2);
    let bg = bg.map(hex).unwrap_or_else(|| "none".into());
    format!("math:{}:{bg}:{}x{}:{tex}", hex(color), cell.0, cell.1)
}

/// A formula's key, read back: (color, background, cell size, TeX)
#[cfg(feature = "math")]
type MathKey = (String, Option<(u8, u8, u8)>, (u32, u32), String);

#[cfg(feature = "math")]
fn parse_math_src(src: &str) -> Option<MathKey> {
    let rest = src.strip_prefix("math:")?;
    let mut parts = rest.splitn(4, ':');
    let color = parts.next()?.to_string();
    let bg = parts.next()?;
    let (cw, ch) = parts.next()?.split_once('x')?;
    let tex = parts.next()?.to_string();
    let rgb = |s: &str| -> Option<(u8, u8, u8)> {
        let s = s.strip_prefix('#')?;
        Some((
            u8::from_str_radix(&s[0..2], 16).ok()?,
            u8::from_str_radix(&s[2..4], 16).ok()?,
            u8::from_str_radix(&s[4..6], 16).ok()?,
        ))
    };
    Some((color, if bg == "none" { None } else { rgb(bg) }, (cw.parse().ok()?, ch.parse().ok()?), tex))
}

#[cfg(feature = "math")]
type Done = Box<dyn FnOnce(ImageMsg) + Send>;

/// The thread that draws formulas: it starts MathJax the first time a
/// formula isn't in the cache, and keeps it
#[cfg(feature = "math")]
fn math_worker() -> &'static std::sync::Mutex<Sender<(u64, String, Done)>> {
    static W: std::sync::OnceLock<std::sync::Mutex<Sender<(u64, String, Done)>>> = std::sync::OnceLock::new();
    W.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<(u64, String, Done)>();
        // QuickJS recurses deeply while loading MathJax: more stack than
        // threads get by default (Windows gives 1 MB)
        let _ = std::thread::Builder::new().stack_size(crate::mathjax::STACK).spawn(move || {
            let mut mathjax: Option<Result<crate::mathjax::MathJax, String>> = None;
            for (gen, src, done) in rx {
                let img = draw_math(&src, &mut mathjax);
                done(ImageMsg::Decoded(gen, src, img));
            }
        });
        std::sync::Mutex::new(tx)
    })
}

#[cfg(feature = "math")]
fn draw_math(src: &str, mathjax: &mut Option<Result<crate::mathjax::MathJax, String>>) -> Option<DynamicImage> {
    let file = crate::config::cache_dir().map(|d| d.join("math").join(format!("{:016x}.png", fnv(src))));
    if let Some(img) = file.as_ref().and_then(|f| image::open(f).ok()) {
        return Some(img);
    }
    let (color, bg, (cw, ch), tex) = parse_math_src(src)?;
    let mj = mathjax.get_or_insert_with(crate::mathjax::MathJax::new).as_ref().ok()?;
    // The size of the text around it: a terminal font's x-height is about
    // 0.38 of a cell, so a line of math is about one row
    let img = mj.render(&tex, &color, ch as f32 * 0.38).ok()?;
    // Whole cells, centered, so the image isn't stretched to fit them
    let (w, h) = (img.width().div_ceil(cw).max(1) * cw, img.height().div_ceil(ch).max(1) * ch);
    let mut canvas = image::RgbaImage::from_pixel(
        w,
        h,
        match bg {
            Some((r, g, b)) => image::Rgba([r, g, b, 255]),
            None => image::Rgba([0, 0, 0, 0]),
        },
    );
    image::imageops::overlay(&mut canvas, &img, ((w - img.width()) / 2) as i64, ((h - img.height()) / 2) as i64);
    if let Some(f) = &file {
        if let Some(dir) = f.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = canvas.save(f);
    }
    Some(DynamicImage::ImageRgba8(canvas))
}
