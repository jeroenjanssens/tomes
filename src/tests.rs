//! Tests against real output: Data Science at the Command Line
//! (tests/fixtures/dsatcl, a copy of its HTML), a small Quarto book with the
//! things DSatCL doesn't have (tables, tabsets, collapsed callouts, SVG,
//! math), and the same small book in the other formats. Re-render the
//! fixtures with `tests/fixtures/render.sh`.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::book::Book;
use crate::layout::{self, Options, TargetKind};
use crate::model::{Block, Page, Target, TermLineKind};
use crate::search::{self, Index, Kind};
use crate::source::DirSource;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn open(path: &Path) -> Book {
    let mut b = Book::open(Arc::new(DirSource::new(path).unwrap())).unwrap();
    b.load_all_now();
    b
}

fn dsatcl() -> Option<Book> {
    let p = root().join("tests/fixtures/dsatcl");
    p.join("index.html").exists().then(|| open(&p))
}

fn fixture() -> Book {
    open(&root().join("tests/fixtures/quarto-book/_book"))
}

fn lay(page: &Page, width: usize) -> layout::Layout {
    let none = HashSet::new();
    let size = |_: &str| Some((400, 200));
    let opts = Options {
        width,
        folded: &none,
        toggled: &none,
        fold_output_after: 30,
        images: true,
        image_size: &size,
        cell_aspect: 2.0,
        max_image_rows: 20,
        buttons: true,
    };
    layout::layout(page, &opts)
}

fn walk<'a>(blocks: &'a [Block], out: &mut Vec<&'a Block>) {
    for b in blocks {
        out.push(b);
        match b {
            Block::List { items, .. } => items.iter().for_each(|i| walk(i, out)),
            Block::Quote(bs) | Block::Callout { body: bs, .. } => walk(bs, out),
            Block::DefList(items) => items.iter().for_each(|(_, d)| walk(d, out)),
            Block::Tabset { panes, .. } => panes.iter().for_each(|p| walk(p, out)),
            _ => {}
        }
    }
}

#[test]
fn dsatcl_outline_and_pages() {
    let Some(book) = dsatcl() else { return };
    assert!(book.info.title.starts_with("Data Science at the Command Line"));
    assert_eq!(book.order.len(), 16);
    assert_eq!(book.find("5").as_deref(), Some("chapter-5-scrubbing-data.html"));
    assert_eq!(book.find("scrubbing").as_deref(), Some("chapter-5-scrubbing-data.html"));
    assert_eq!(book.info.palettes.len(), 2, "light and dark terminal palettes");
    let mut terms = 0;
    let mut footnotes = 0;
    let mut figures = 0;
    for href in &book.order {
        let p = &book.parsed[href];
        let mut all = Vec::new();
        walk(&p.blocks, &mut all);
        terms += all.iter().filter(|b| matches!(b, Block::Term(_))).count();
        figures += all.iter().filter(|b| matches!(b, Block::Figure { .. })).count();
        footnotes += p.footnotes.len();
    }
    assert!(terms > 400, "{terms} terminal blocks");
    assert_eq!(footnotes, 116);
    assert!(figures >= 37, "{figures} figures");
}

/// Internal links and footnote references that go nowhere
fn unresolved(book: &Book) -> Vec<String> {
    let mut missing = Vec::new();
    for href in &book.order {
        let p = &book.parsed[href];
        for l in &p.links {
            match &l.target {
                Target::Internal { page, anchor } => {
                    let Some(target) = book.parsed.get(page) else {
                        if !page.ends_with("404.html") {
                            missing.push(format!("{href}: page {page}"));
                        }
                        continue;
                    };
                    if let Some(a) = anchor {
                        let lay = lay(target, 80);
                        if !lay.anchors.contains_key(a) {
                            missing.push(format!("{href}: {page}#{a}"));
                        }
                    }
                }
                Target::Footnote(id) => {
                    if !p.footnotes.iter().any(|f| &f.id == id) {
                        missing.push(format!("{href}: footnote {id}"));
                    }
                }
                _ => {}
            }
        }
    }
    missing
}

/// Every page of a book as plain text
fn book_text(book: &Book) -> String {
    book.order
        .iter()
        .map(|h| lay(&book.parsed[h], 80).lines.iter().map(|l| l.text()).collect::<Vec<_>>().join("\n"))
        .collect()
}

/// Every block of a page, nested ones too
fn blocks_of(book: &Book, href: &str) -> Vec<Block> {
    let mut all = Vec::new();
    walk(&book.parsed[href].blocks, &mut all);
    all.into_iter().cloned().collect()
}

#[test]
fn dsatcl_links_resolve() {
    let Some(book) = dsatcl() else { return };
    let missing = unresolved(&book);
    assert!(missing.is_empty(), "unresolved: {missing:#?}");
}

#[test]
fn dsatcl_commands_are_clean() {
    let Some(book) = dsatcl() else { return };
    let p = &book.parsed["chapter-5-scrubbing-data.html"];
    let lay = lay(p, 80);
    let cmds: Vec<&String> = lay
        .targets
        .iter()
        .filter_map(|t| match &t.kind {
            TargetKind::Term { commands, .. } => Some(commands),
            _ => None,
        })
        .collect();
    assert_eq!(cmds[0], "cd /data/ch05\nl");
    for c in &cmds {
        assert!(!c.contains('➊') && !c.contains("$ "), "{c}");
    }
    // Continuation lines are kept
    assert!(cmds.iter().any(|c| c.starts_with("seq 100 |\n/data/ch04/fizzbuzz.py |\ntee fb.seq")), "{:?}", &cmds[..3]);
}

#[test]
fn dsatcl_layout_every_width() {
    let Some(book) = dsatcl() else { return };
    for href in &book.order {
        let p = &book.parsed[href];
        for w in [20, 45, 80, 120] {
            let l = lay(p, w);
            assert!(!l.lines.is_empty());
            for line in &l.lines {
                if !line.nowrap && line.image.is_none() {
                    assert!(line.width() <= w.max(8) + 1, "{href} at {w}: {:?} is {} wide", line.text(), line.width());
                }
            }
        }
    }
}

#[test]
fn dsatcl_search() {
    let Some(book) = dsatcl() else { return };
    let mut idx = Index::default();
    for h in &book.order {
        idx.add(&book.parsed[h], &book.label(h));
    }
    let hits = idx.search("csvsql", 10);
    let first = idx.entry(&hits[0]);
    assert_eq!(first.kind, Kind::Tool);
    assert_eq!(first.text, "csvsql");
    let hits = idx.search("$parallel", 5);
    assert!(hits.iter().all(|h| idx.entry(h).kind == Kind::Command));
    assert!(!idx.search("obtain scrub", 5).is_empty());
    assert!(!idx.search("^GNU", 5).is_empty());
}

#[test]
fn fixture_tables() {
    let book = fixture();
    let p = &book.parsed["tables.html"];
    let tables: Vec<_> = p
        .blocks
        .iter()
        .filter_map(|b| match b {
            Block::Table(t) => Some(t),
            _ => None,
        })
        .collect();
    assert_eq!(tables.len(), 4);
    assert_eq!(crate::model::runs_text(&tables[0].caption).replace('\u{a0}', " "), "Table 1.1: Some tools");
    assert_eq!(tables[0].header_rows, 1);
    assert_eq!(tables[0].rows[1][2].align, crate::model::Align::Right);
    assert_eq!(tables[2].rows[0][0].colspan, 2);
    assert_eq!(tables[3].columns(), 12);
    // The wide table scrolls instead of wrapping
    let l = lay(p, 60);
    assert!(l.lines.iter().any(|x| x.nowrap && x.width() > 60));
    // Narrow tables fit
    let t0 = l.lines.iter().find(|x| x.text().starts_with("┌")).unwrap();
    assert!(t0.width() <= 60);
    assert!(l.anchors.contains_key("tbl-tools"));
}

#[test]
fn fixture_blocks() {
    let book = fixture();
    let p = &book.parsed["code.html"];
    let mut all = Vec::new();
    walk(&p.blocks, &mut all);
    assert!(all.iter().any(|b| matches!(b, Block::Tabset { titles, .. } if titles == &["R", "Python"])));
    assert!(all.iter().any(|b| matches!(b, Block::Callout { kind, collapsed: true, title, .. } if kind == "warning" && crate::model::runs_text(title) == "Collapsed warning")));
    assert!(all.iter().any(
        |b| matches!(b, Block::Figure { src, width: Some(w), .. } if src == "circle.svg" && (*w - 0.5).abs() < 0.01)
    ));
    assert!(all.iter().any(|b| matches!(b, Block::Code { lang: Some(l), .. } if l == "python")));
    assert!(all.iter().any(|b| matches!(b, Block::DefList(_))));
    let svg = std::fs::read(root().join("tests/fixtures/quarto-book/_book/circle.svg")).unwrap();
    let img = crate::images::decode("circle.svg", &svg).expect("SVG renders");
    assert!(img.width() >= 200);
    let idx = book.parsed["index.html"].clone();
    assert_eq!(idx.footnotes.len(), 1);
    let t = book.parsed["tables.html"].clone();
    let mut all = Vec::new();
    walk(&t.blocks, &mut all);
    assert!(all.iter().any(|b| matches!(b, Block::Math(m) if m.contains("\\sum"))));
    assert_eq!(book.info.chapters.iter().filter(|c| c.is_part).count(), 1);
}

#[test]
fn folding_keeps_units_stable() {
    let Some(book) = dsatcl() else { return };
    let p = &book.parsed["chapter-5-scrubbing-data.html"];
    let full = search::flat_layout(p);
    let h = full.headings.iter().find(|h| h.level == 2).unwrap();
    let mut folded = HashSet::new();
    folded.insert(h.unit);
    let none = HashSet::new();
    let size = |_: &str| None;
    let opts = Options {
        width: 80,
        folded: &folded,
        toggled: &none,
        fold_output_after: 30,
        images: false,
        image_size: &size,
        cell_aspect: 2.0,
        max_image_rows: 20,
        buttons: true,
    };
    let l = layout::layout(p, &opts);
    assert!(l.lines.len() < lay(p, 80).lines.len());
    // A unit after the folded section has the same number
    let later = full.headings.iter().filter(|x| x.level == 2).nth(1).unwrap();
    assert!(l.headings.iter().any(|x| x.unit == later.unit && x.title == later.title));
}

#[test]
fn long_output_folds() {
    let Some(book) = dsatcl() else { return };
    let mut seen = false;
    for href in &book.order {
        let p = &book.parsed[href];
        let mut all = Vec::new();
        walk(&p.blocks, &mut all);
        let longest = all
            .iter()
            .filter_map(|b| match b {
                Block::Term(t) => Some(t.lines.iter().filter(|l| l.kind == TermLineKind::Output).count()),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        if longest > 40 {
            let l = lay(p, 80);
            assert!(l.lines.iter().any(|x| x.text().contains("more lines (za to show)")), "{href}");
            seen = true;
        }
    }
    assert!(seen, "no long output anywhere");
}

/// What every fixture book other than Quarto's has: the outline with a part
/// and numbers, callouts, a figure with a caption, footnotes, code with
/// colors, a table, and links that resolve
fn check_fixture(book: &Book, format: &str) {
    assert_eq!(book.format.name(), format);
    let outline: Vec<_> = book
        .info
        .chapters
        .iter()
        .map(|c| format!("{}{} {}", if c.is_part { "# " } else { "" }, c.number.as_deref().unwrap_or("-"), c.title))
        .collect();
    assert_eq!(outline[2..], ["1 Code", "2 Notes"], "{outline:?}");
    assert!(outline[1].starts_with("# ") && outline[1].ends_with("Part One"), "{outline:?}");
    assert!(outline[0].ends_with("Preface"), "{outline:?}");
    assert_eq!(book.order.len(), 3);

    let notes = blocks_of(book, "notes.html");
    let kinds: Vec<_> = notes
        .iter()
        .filter_map(|b| if let Block::Callout { kind, .. } = b { Some(kind.as_str()) } else { None })
        .collect();
    assert_eq!(kinds, ["note", "warning"]);
    assert!(notes.iter().any(|b| matches!(b, Block::Figure { src, caption, .. }
        if src.ends_with("circle.svg") && crate::model::runs_text(caption).contains("A circle"))));
    assert!(notes.iter().any(|b| matches!(b, Block::Math(m) if m.contains("\\sum"))));
    assert_eq!(book.parsed["notes.html"].footnotes.len(), 1);
    assert_eq!(book.parsed[&book.order[0]].footnotes.len(), 1, "the preface's footnote");

    let code = blocks_of(book, "code.html");
    assert!(code.iter().any(|b| matches!(b, Block::Heading { number: Some(n), .. } if n == "1.1")));
    assert!(code.iter().any(|b| matches!(b, Block::Table(_))));
    assert!(code.iter().any(|b| matches!(b, Block::Code { lines, .. }
        if lines.iter().flatten().any(|r| r.text == "30" && r.style.token.is_some()))));

    let missing = unresolved(book);
    assert!(missing.is_empty(), "unresolved: {missing:#?}");
    // No `#` or `¶` links after headings
    for href in &book.order {
        for b in blocks_of(book, href) {
            if let Block::Heading { runs, .. } = b {
                let t = crate::model::runs_text(&runs);
                assert!(!t.contains('¶') && !t.contains('#') && t.trim() == t, "{href}: heading {t:?}");
            }
        }
    }
    assert!(!book_text(book).contains('¶'));
}

#[test]
fn bookdown_gitbook() {
    let book = open(&root().join("tests/fixtures/bookdown/_book-gitbook"));
    check_fixture(&book, "bookdown (GitBook)");
    assert_eq!(book.info.title, "Fixture Book (bookdown)");
    assert_eq!(book.parsed["code.html"].title, "1 Code");
}

#[test]
fn bookdown_bs4_book() {
    let book = open(&root().join("tests/fixtures/bookdown/_book-bs4_book"));
    check_fixture(&book, "bookdown (bs4_book)");
    assert_eq!(book.info.title, "Fixture Book (bookdown)");
    // The footnotes are popovers: their text comes from `data-content`
    let f = &book.parsed["notes.html"].footnotes[0];
    assert_eq!(crate::layout::plain_text(&f.blocks), "The second footnote.");
}

#[test]
fn jupyter_book() {
    let book = open(&root().join("tests/fixtures/jupyterbook/html"));
    // index.html only redirects to the first page
    assert_eq!(book.start(), "intro.html");
    assert_eq!(book.order, ["intro.html", "code.html", "notes.html"]);
    check_fixture(&book, "Jupyter Book");
    assert_eq!(book.info.title, "Fixture Book (Jupyter Book)");
    assert_eq!(book.parsed["code.html"].title, "1. Code");

    let code = blocks_of(&book, "code.html");
    let langs: Vec<_> = code
        .iter()
        .filter_map(|b| if let Block::Code { lang, .. } = b { Some(lang.as_deref()) } else { None })
        .collect();
    assert_eq!(langs[..2], [Some("python"), None], "a cell's input, then its output");
    // ANSI colors in output
    let red = code.iter().any(|b| {
        matches!(b, Block::Code { lines, .. }
        if lines.iter().flatten().any(|r| r.text == "red" && r.style.fg == Some(crate::model::Color::Ansi(1))))
    });
    assert!(red, "ANSI colors");
    let bold_green = code.iter().any(|b| matches!(b, Block::Code { lines, .. }
        if lines.iter().flatten().any(|r| r.text == "bold green" && r.style.bold && r.style.fg == Some(crate::model::Color::Ansi(2)))));
    assert!(bold_green, "bold and colored");
    // An image as output
    assert!(code
        .iter()
        .any(|b| matches!(b, Block::Figure { src, .. } if src.starts_with("_images/") && src.ends_with(".svg"))));
}

#[test]
fn mdbook() {
    let book = open(&root().join("tests/fixtures/mdbook/book"));
    assert_eq!(book.format.name(), "mdBook");
    assert_eq!(book.info.title, "Fixture Book (mdBook)");
    // index.html is a copy of the first chapter
    assert_eq!(book.start(), "intro.html");
    let outline: Vec<_> = book
        .info
        .chapters
        .iter()
        .map(|c| format!("{}{} {}", if c.is_part { "# " } else { "" }, c.number.as_deref().unwrap_or("-"), c.title))
        .collect();
    // Nested chapters are pages too; drafts (no link) aren't
    assert_eq!(outline, ["- Preface", "# - Part One", "1 Code", "1.1 Numbers", "2 Notes"]);
    assert_eq!(book.parsed["code.html"].title, "Code");

    let code = blocks_of(&book, "code.html");
    let Some(Block::Code { lang, lines, hidden }) = code.iter().find(|b| matches!(b, Block::Code { .. })) else {
        panic!("no code")
    };
    assert_eq!(lang.as_deref(), Some("rust"));
    assert_eq!(hidden, &[true, false, false, true], "the `# ` lines");
    assert!(
        lines[1].iter().any(|r| r.text == "let" && r.style.token == Some(crate::style::Token::Keyword)),
        "highlighted"
    );
    // Hidden lines are left out, but copied
    let l = lay(&book.parsed["code.html"], 80);
    let text: Vec<_> = l.lines.iter().map(|l| l.text()).collect();
    assert!(!text.iter().any(|t| t.contains("fn main")));
    assert!(text.iter().any(|t| t.contains("2 hidden lines")));
    let copied = l.targets.iter().find_map(|t| match &t.kind {
        TargetKind::Code { text, foldable: true } => Some(text.clone()),
        _ => None,
    });
    assert_eq!(copied.as_deref(), Some("fn main() {\nlet answer = 30 + 12; // the answer\nprintln!(\"{answer}\");\n}"));
    assert!(code.iter().any(|b| matches!(b, Block::Table(_))));
    let langs: Vec<_> = blocks_of(&book, "numbers.html")
        .iter()
        .filter_map(|b| if let Block::Code { lang, .. } = b { lang.clone() } else { None })
        .collect();
    assert_eq!(langs, ["rust"], "`ignore` isn't the language");

    let notes = blocks_of(&book, "notes.html");
    assert!(notes.iter().any(|b| matches!(b, Block::Callout { kind, title, .. }
        if kind == "note" && crate::model::runs_text(title).trim() == "Note")));
    assert!(notes
        .iter()
        .any(|b| matches!(b, Block::Figure { src, alt, .. } if src == "circle.svg" && alt == "A circle")));
    assert!(!notes.iter().any(|b| matches!(b, Block::Rule)), "no line above the footnotes");
    assert_eq!(book.parsed["notes.html"].footnotes.len(), 1);
    assert_eq!(book.parsed["intro.html"].footnotes.len(), 1);
    let missing = unresolved(&book);
    assert!(missing.is_empty(), "unresolved: {missing:#?}");
    for href in &book.order {
        for b in blocks_of(&book, href) {
            if let Block::Heading { runs, .. } = b {
                assert!(runs.iter().all(|r| r.link.is_none()), "{href}: a heading is a link");
            }
        }
    }
}

#[test]
fn formats_are_detected() {
    assert_eq!(fixture().format.name(), "Quarto");
    let doc = scraper::Html::parse_document("<html><body><main><h1>Hi</h1></main></body></html>");
    assert_eq!(crate::formats::detect(&doc).name(), "HTML");
}

#[test]
fn library_formats_exist() {
    for f in crate::formats::all() {
        let kind = crate::library::Kind::of_format(f.name());
        assert_eq!(kind.is_none(), f.name() == "HTML", "{}", f.name());
    }
}

#[test]
fn covers_are_found_on_the_start_page() {
    let html = std::fs::read_to_string(root().join("tests/fixtures/dsatcl/index.html")).unwrap();
    let doc = scraper::Html::parse_document(&html);
    assert_eq!(crate::formats::cover_image(&doc).as_deref(), Some("images/cover-small.png"));
    let doc = scraper::Html::parse_document("<html><body><p>No cover</p></body></html>");
    assert_eq!(crate::formats::cover_image(&doc), None);
}

#[test]
fn a_scheme_gives_its_colors() {
    let book = fixture();
    let page = book.parsed.get(&book.start()).cloned().unwrap();
    let l = lay(&page, 80);
    let nord = crate::schemes::get("nord").unwrap();
    let mut theme = crate::theme::Theme::new(crate::theme::ColorMode::Scheme, true, true, &[]);
    theme.set_scheme(&nord.name, nord.palette);
    let out = crate::ui::ansi(&l, &theme, true);
    // Headings are color 4: Nord's #81a1c1
    assert!(out.contains("38;2;129;161;193"), "{out}");
}
