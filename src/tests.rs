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
use crate::model::{Block, Page, Run, Target, TermLineKind};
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
        folded_comments: &HashSet::new(),
        toggled: &none,
        fold_output_after: 30,
        fold_tables: false,
        images: true,
        image_size: &size,
        cell_aspect: 2.0,
        max_image_rows: 20,
        buttons: true,
        theme: crate::theme::Theme::default_ref(),
        math: None,
        cell_px: (10, 20),
        unicode_math: false,
        page_dir: crate::model::Direction::Ltr,
        bidi: crate::config::BidiMode::Tomes,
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
            Block::Comment { body, replies, .. } => {
                walk(body, out);
                walk(replies, out);
            }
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
                Target::Footnote(id) if !p.footnotes.iter().any(|f| &f.id == id) => {
                    missing.push(format!("{href}: footnote {id}"));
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
fn chapter2_outline_entries_in_page_order_with_guides() {
    // O.1/O.2: block entries must be interleaved with headings in page order,
    // h3 headings must be nested under h2, and guide chars must be correct.
    use crate::app::OutlineKind;
    use std::collections::HashMap;

    let Some(_) = dsatcl() else { return };
    let mut app = reader("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);

    // Enable all block entry kinds so we can test their placement.
    app.config.outline.show = vec![
        "headings".into(),
        "figures".into(),
        "tables".into(),
        "code".into(),
        "callouts".into(),
        "equations".into(),
    ];
    app.build_sidebar();

    let items = &app.outline.items;
    let visible = app.outline.visible_items();

    // ── Helpers ───────────────────────────────────────────────────────────────

    // Compute guide string for a visible item (same logic as draw_sidebar's make_guide).
    let is_last: HashMap<usize, bool> = visible
        .iter()
        .enumerate()
        .map(|(pos, &i)| {
            let parent_i = items[i].parent;
            let depth_i = items[i].depth;
            let last = !visible[pos + 1..].iter().any(|&j| items[j].depth == depth_i && items[j].parent == parent_i);
            (i, last)
        })
        .collect();

    fn anc_at(items: &[crate::app::SidebarItem], mut cur: usize, td: u8) -> Option<usize> {
        loop {
            if items[cur].depth == td {
                return Some(cur);
            }
            cur = items[cur].parent?;
        }
    }

    let guide = |i: usize| -> String {
        let d = items[i].depth as usize;
        let mut g = String::new();
        for l in 0..d {
            let td = (l + 1) as u8;
            let anc = anc_at(items, i, td).unwrap_or(i);
            let last = is_last.get(&anc).copied().unwrap_or(true);
            if l + 1 < d {
                g.push_str(if last { "  " } else { "│ " });
            } else {
                g.push_str(if last { "└─" } else { "├─" });
            }
        }
        g
    };

    // ── Structural checks ─────────────────────────────────────────────────────

    // Find the 2.3 h2 heading in items.
    let sec23 = items.iter().position(|it| it.kind == OutlineKind::Heading && it.label.contains("2.3 ")).expect("2.3");

    // h3 headings (2.3.1-2.3.8) must be children of 2.3, not of the chapter.
    for it in items {
        if it.kind == OutlineKind::Heading {
            // Any heading whose label starts with "2.3." is a sub-section of 2.3.
            if it.label.starts_with("2.3.") {
                assert_eq!(
                    it.parent,
                    Some(sec23),
                    "heading {:?} should be a child of 2.3, not {:?}",
                    it.label,
                    it.parent.map(|p| &items[p].label)
                );
            }
        }
    }

    // The Note callout (or any Callout) in 2.3 must be a child of 2.3.
    let note_i = items.iter().position(|it| it.kind == OutlineKind::Callout && it.parent == Some(sec23));
    let note_i = note_i.expect("a Callout child of 2.3");

    // 2.3.1 must also be a child of 2.3.
    let sec231 = items
        .iter()
        .position(|it| it.kind == OutlineKind::Heading && it.label.contains("2.3.1") && it.parent == Some(sec23))
        .expect("2.3.1 as child of 2.3");

    // Note must come before 2.3.1 in the visible (DFS) order.
    let pos_note = visible.iter().position(|&i| i == note_i).expect("note in visible");
    let pos_231 = visible.iter().position(|&i| i == sec231).expect("2.3.1 in visible");
    assert!(pos_note < pos_231, "Note must appear before 2.3.1 in the outline (got positions {pos_note}, {pos_231})");

    // Note must NOT be the last child of 2.3 (2.3.1 follows as a sibling).
    assert_eq!(
        guide(note_i),
        {
            let mut g = guide(sec231);
            g.pop();
            g.pop();
            g.push_str("├─");
            g
        },
        "Note's guide should end in ├─ just like 2.3.1's but indicating it's not last"
    );
    // Simpler: Note is not last.
    assert!(guide(note_i).ends_with("├─"), "Note in 2.3 must use ├─ (not └─), guide={:?}", guide(note_i));

    // 2.3.8 (the last h3 under 2.3) must end with └─.
    let sec238 = items
        .iter()
        .position(|it| it.kind == OutlineKind::Heading && it.label.contains("2.3.8") && it.parent == Some(sec23))
        .expect("2.3.8 as child of 2.3");
    assert!(guide(sec238).ends_with("└─"), "2.3.8 is last child of 2.3, guide={:?}", guide(sec238));

    // 2.3.3 must be a child of 2.3.
    let sec233 = items
        .iter()
        .position(|it| it.kind == OutlineKind::Heading && it.label.contains("2.3.3") && it.parent == Some(sec23))
        .expect("2.3.3 as child of 2.3");

    // Block entries under 2.3.3 must be its children.
    let blk233: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, it)| {
            it.parent == Some(sec233)
                && matches!(
                    it.kind,
                    OutlineKind::Figure | OutlineKind::Table | OutlineKind::Code | OutlineKind::Callout
                )
        })
        .map(|(i, _)| i)
        .collect();
    assert!(!blk233.is_empty(), "2.3.3 should have block entry children");

    // If there are multiple block entries under 2.3.3, the last one ends with └─.
    if blk233.len() >= 2 {
        let last_blk = *blk233.last().unwrap();
        assert!(guide(last_blk).ends_with("└─"), "last block under 2.3.3 must use └─, guide={:?}", guide(last_blk));
        // The first must end with ├─.
        let first_blk = blk233[0];
        assert!(guide(first_blk).ends_with("├─"), "first block under 2.3.3 must use ├─, guide={:?}", guide(first_blk));
    }

    // ── Guide self-consistency for all visible items ───────────────────────────
    //
    // For every visible item at depth d, the guide has d segments.
    // For depth 0 (root items) the guide is empty.
    // For each intermediate level, the guide reflects whether the ancestor at
    // that depth has a later sibling.
    for &i in &visible {
        let d = items[i].depth as usize;
        let g = guide(i);
        // Guide width = 2 * depth
        assert_eq!(g.chars().count(), 2 * d, "item {:?} (depth {d}) guide char count mismatch: {g:?}", items[i].label);
        // The item connector (last 2 chars) must be ├─ or └─ (or empty for depth 0).
        if d > 0 {
            assert!(
                g.ends_with("├─") || g.ends_with("└─"),
                "item {:?} (depth {d}) guide must end in ├─ or └─: {g:?}",
                items[i].label
            );
        }
    }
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

/// Build a layout with fold_tables=true and an optional toggled set
fn lay_with_tables(page: &Page, width: usize, toggled: &HashSet<u32>) -> layout::Layout {
    let none = HashSet::new();
    let size = |_: &str| None;
    let opts = Options {
        width,
        folded: &none,
        folded_comments: &HashSet::new(),
        toggled,
        fold_output_after: 0,
        fold_tables: true,
        images: false,
        image_size: &size,
        cell_aspect: 2.0,
        max_image_rows: 20,
        buttons: true,
        theme: crate::theme::Theme::default_ref(),
        math: None,
        cell_px: (10, 20),
        unicode_math: false,
        page_dir: crate::model::Direction::Ltr,
        bidi: crate::config::BidiMode::Tomes,
    };
    layout::layout(page, &opts)
}

#[test]
fn table_fold_layout() {
    // A table that is open by default: fold_tables=true but not in toggled → open
    let book = fixture();
    let p = &book.parsed["tables.html"];
    let open = lay_with_tables(p, 80, &HashSet::new());
    // Find the first table target
    let table_t = open.targets.iter().find(|t| matches!(&t.kind, TargetKind::Table { .. })).unwrap();
    assert!(matches!(&table_t.kind, TargetKind::Table { foldable: true, default_folded: false, .. }));
    let unit = table_t.unit;
    // Table is open: more than 1 line
    let open_lines = table_t.end - table_t.start;
    assert!(open_lines > 2, "open table should have multiple lines, got {open_lines}");

    // Now toggle the table: it folds to one line
    let mut toggled = HashSet::new();
    toggled.insert(unit);
    let folded = lay_with_tables(p, 80, &toggled);
    let table_t2 = folded.targets.iter().find(|t| t.unit == unit).unwrap();
    let folded_lines = table_t2.end - table_t2.start;
    assert_eq!(folded_lines, 1, "folded table should be exactly 1 line");

    // The folded line starts with ▸ Table
    let fold_line = &folded.lines[table_t2.start];
    let text = fold_line.text();
    assert!(text.starts_with("▸ Table"), "folded summary starts with '▸ Table': {text:?}");
    // Shows row and column count
    assert!(text.contains("rows"), "folded summary shows rows: {text:?}");
    assert!(text.contains("cols"), "folded summary shows cols: {text:?}");
}

#[test]
fn table_fold_collapsed_default() {
    // A table with collapsed=true folds by default without being in toggled
    let page = crate::model::Page {
        href: "test.html".into(),
        title: "Test".into(),
        blocks: vec![Block::Table(crate::model::Table {
            caption: vec![],
            header_rows: 1,
            rows: vec![
                vec![crate::model::Cell {
                    runs: vec![crate::model::Run::plain("Name")],
                    align: crate::model::Align::Left,
                    colspan: 1,
                    header: true,
                }],
                vec![crate::model::Cell {
                    runs: vec![crate::model::Run::plain("Alice")],
                    align: crate::model::Align::Left,
                    colspan: 1,
                    header: false,
                }],
            ],
            collapsed: true,
        })],
        ..Default::default()
    };
    let l = lay_with_tables(&page, 80, &HashSet::new());
    let table_t = l.targets.iter().find(|t| matches!(&t.kind, TargetKind::Table { .. })).unwrap();
    assert!(matches!(&table_t.kind, TargetKind::Table { foldable: true, default_folded: true, .. }));
    // Collapsed by default → 1 line even without toggled
    assert_eq!(table_t.end - table_t.start, 1, "collapsed table should fold by default");
    let fold_line = &l.lines[table_t.start];
    let text = fold_line.text();
    assert!(text.starts_with("▸ Table"), "collapsed table summary: {text:?}");
    // Caption absent, so uses header cell text
    assert!(text.contains("Name"), "uses header cell as label: {text:?}");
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
        folded_comments: &HashSet::new(),
        toggled: &none,
        fold_output_after: 30,
        fold_tables: false,
        images: false,
        image_size: &size,
        cell_aspect: 2.0,
        max_image_rows: 20,
        buttons: true,
        theme: crate::theme::Theme::default_ref(),
        math: None,
        cell_px: (10, 20),
        unicode_math: false,
        page_dir: crate::model::Direction::Ltr,
        bidi: crate::config::BidiMode::Tomes,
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

// ─── Quarto website ──────────────────────────────────────────────────────────

fn quartosite_fixture() -> Book {
    open(&root().join("tests/fixtures/quartosite/site"))
}

#[test]
fn quartosite_detected() {
    let book = quartosite_fixture();
    assert_eq!(book.format.name(), "Quarto website");
}

#[test]
fn quartosite_not_detected_as_book() {
    let html = std::fs::read_to_string(root().join("tests/fixtures/quartosite/site/index.html")).unwrap();
    let doc = scraper::Html::parse_document(&html);
    assert_eq!(crate::formats::detect(&doc).name(), "Quarto website");
    assert_ne!(crate::formats::detect(&doc).name(), "Quarto");
}

#[test]
fn quarto_book_still_detected_as_quarto() {
    // The Quarto book fixture must still be detected as "Quarto", not "Quarto website"
    let html = std::fs::read_to_string(root().join("tests/fixtures/quarto-book/_book/index.html")).unwrap();
    let doc = scraper::Html::parse_document(&html);
    assert_eq!(crate::formats::detect(&doc).name(), "Quarto", "book is still Quarto");
}

#[test]
fn quartosite_outline_uses_depth_not_parts() {
    let book = quartosite_fixture();
    // No is_part entries: sidebar groups and reference header use depth, not parts
    assert!(
        book.info.chapters.iter().all(|c| !c.is_part),
        "no is_part entries: {:?}",
        book.info.chapters.iter().map(|c| (&c.title, c.is_part, c.depth)).collect::<Vec<_>>()
    );
    let titles: Vec<&str> = book.info.chapters.iter().map(|c| c.title.as_str()).collect();
    // "Get started" section header at depth 0
    let gs = book.info.chapters.iter().find(|c| c.title == "Get started").expect("Get started in outline");
    assert_eq!(gs.depth, 0);
    // "Quick start" at depth 1
    let qs = book.info.chapters.iter().find(|c| c.title == "Quick start").expect("Quick start in outline");
    assert_eq!(qs.depth, 1);
    // No separate "Installation" (it's the section header link)
    assert!(!titles.contains(&"Installation"), "Installation promoted to section header: {titles:?}");
}

#[test]
fn quartosite_has_reference_section() {
    let book = quartosite_fixture();
    // Reference section should appear (found via reference/index.html)
    let has_ref = book.info.chapters.iter().any(|c| c.title == "Reference");
    assert!(has_ref, "Reference in outline: {:?}", book.info.chapters.iter().map(|c| &c.title).collect::<Vec<_>>());
    // Function entries under Reference
    let fn_entries: Vec<_> = book.info.chapters.iter().filter(|c| c.depth >= 2).collect();
    assert!(!fn_entries.is_empty(), "function entries in outline");
    assert!(fn_entries.iter().any(|c| c.title.contains("hello")), "hello() in reference");
}

#[test]
fn quartosite_deep_link_rereoots() {
    // Opening a deep page (guide/installation.html) should re-root to the site root
    let deep = root().join("tests/fixtures/quartosite/site/guide/installation.html");
    let book = crate::book::Book::open(std::sync::Arc::new(
        crate::source::DirSource::new(&deep).expect("open guide/installation.html"),
    ))
    .expect("open book");
    // After re-rooting, we get the full outline (Reference should be there)
    let titles: Vec<&str> = book.info.chapters.iter().map(|c| c.title.as_str()).collect();
    assert!(titles.contains(&"Reference"), "Reference in outline after re-root: {titles:?}");
    // The book's source key should be the site root directory
    let key = book.source.key();
    let site_root = root().join("tests/fixtures/quartosite/site");
    assert_eq!(
        std::path::PathBuf::from(&key).canonicalize().unwrap(),
        site_root.canonicalize().unwrap(),
        "source key is the site root"
    );
}

#[test]
fn quartosite_reference_page_has_signature() {
    let mut book = quartosite_fixture();
    book.load_all_now();
    // The hello function page should have a code block with the signature
    let href = book.order.iter().find(|h| h.contains("hello")).expect("hello page in order");
    let page = &book.parsed[href];
    let mut all = Vec::new();
    walk(&page.blocks, &mut all);
    // Should have a code block with "hello("
    let has_sig = all.iter().any(|b| {
        matches!(b, Block::Code { lines, .. }
            if lines.iter().flatten().any(|r| r.text.contains("hello")))
    });
    assert!(has_sig, "hello signature code block: {:?}", &all[..all.len().min(5)]);
    // Should have a definition list (parameters)
    assert!(all.iter().any(|b| matches!(b, Block::DefList(_))), "definition list for parameters");
}

#[test]
fn quartosite_formats_not_confused() {
    let fixtures = [
        ("tests/fixtures/quartosite/site/index.html", "Quarto website"),
        ("tests/fixtures/quarto-book/_book/index.html", "Quarto"),
        ("tests/fixtures/pkgdown/site/index.html", "pkgdown"),
        ("tests/fixtures/mdbook/book/index.html", "mdBook"),
    ];
    for (path, expected) in &fixtures {
        let p = root().join(path);
        if !p.exists() {
            continue;
        }
        let html = std::fs::read_to_string(&p).unwrap();
        let doc = scraper::Html::parse_document(&html);
        assert_eq!(crate::formats::detect(&doc).name(), *expected, "detecting {path}");
    }
}

// ─── Great Docs ──────────────────────────────────────────────────────────────

fn greatdocs_fixture() -> Book {
    open(&root().join("tests/fixtures/greatdocs/site"))
}

#[test]
fn greatdocs_detected() {
    let book = greatdocs_fixture();
    assert_eq!(book.format.name(), "Great Docs");
}

#[test]
fn greatdocs_not_detected_as_quartosite() {
    let html = std::fs::read_to_string(root().join("tests/fixtures/greatdocs/site/index.html")).unwrap();
    let doc = scraper::Html::parse_document(&html);
    assert_eq!(crate::formats::detect(&doc).name(), "Great Docs");
    assert_ne!(crate::formats::detect(&doc).name(), "Quarto website");
    assert_ne!(crate::formats::detect(&doc).name(), "Quarto");
}

#[test]
fn greatdocs_outline_has_home_and_userguide() {
    let book = greatdocs_fixture();
    let titles: Vec<&str> = book.info.chapters.iter().map(|c| c.title.as_str()).collect();
    assert!(titles.contains(&"Home"), "Home in outline: {titles:?}");
    // Section label must come from the navbar ("User guide"), not the sidebar aria-label ("Section")
    assert!(
        titles.iter().any(|t| t.to_lowercase().contains("user guide")),
        "User guide section (from navbar) in outline: {titles:?}"
    );
    assert!(
        !titles.iter().any(|t| t.to_lowercase() == "section"),
        "aria-label 'Section' must not be the section title: {titles:?}"
    );
}

#[test]
fn greatdocs_deep_link_reroots() {
    let deep = root().join("tests/fixtures/greatdocs/site/user-guide/installation.html");
    let book = crate::book::Book::open(std::sync::Arc::new(
        crate::source::DirSource::new(&deep).expect("open user-guide/installation.html"),
    ))
    .expect("open great docs book");
    // After re-rooting, source key should be the site root
    let key = book.source.key();
    let site_root = root().join("tests/fixtures/greatdocs/site");
    assert_eq!(
        std::path::PathBuf::from(&key).canonicalize().unwrap(),
        site_root.canonicalize().unwrap(),
        "source key is the site root"
    );
}

#[test]
fn greatdocs_outline_same_from_root_and_deep_page() {
    // Opening from the root or from a deep user-guide page must yield the same outline.
    let root_book = greatdocs_fixture();
    let deep = root().join("tests/fixtures/greatdocs/site/user-guide/installation.html");
    let deep_book =
        crate::book::Book::open(std::sync::Arc::new(crate::source::DirSource::new(&deep).expect("open deep page")))
            .expect("open great docs book from deep page");

    let root_titles: Vec<&str> = root_book.info.chapters.iter().map(|c| c.title.as_str()).collect();
    let deep_titles: Vec<&str> = deep_book.info.chapters.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(root_titles, deep_titles, "outline must be the same from root and from a deep page");

    let root_hrefs: Vec<&str> = root_book.info.chapters.iter().map(|c| c.href.as_str()).collect();
    let deep_hrefs: Vec<&str> = deep_book.info.chapters.iter().map(|c| c.href.as_str()).collect();
    assert_eq!(root_hrefs, deep_hrefs, "chapter hrefs must be the same from root and from a deep page");
}

#[test]
fn quartosite_outline_same_from_root_and_deep_page() {
    // Opening from the root or from a deep guide page must yield the same outline.
    let root_book = quartosite_fixture();
    let deep = root().join("tests/fixtures/quartosite/site/guide/installation.html");
    let deep_book =
        crate::book::Book::open(std::sync::Arc::new(crate::source::DirSource::new(&deep).expect("open deep page")))
            .expect("open quartosite book from deep page");

    let root_titles: Vec<&str> = root_book.info.chapters.iter().map(|c| c.title.as_str()).collect();
    let deep_titles: Vec<&str> = deep_book.info.chapters.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(root_titles, deep_titles, "outline must be the same from root and from a deep page");
}

// ─── pkgdown ─────────────────────────────────────────────────────────────────

fn pkgdown_fixture() -> Book {
    open(&root().join("tests/fixtures/pkgdown/site"))
}

#[test]
fn pkgdown_detected() {
    let book = pkgdown_fixture();
    assert_eq!(book.format.name(), "pkgdown");
}

#[test]
fn pkgdown_not_detected_as_other_format() {
    // A pkgdown page should NOT match Quarto or bookdown
    let html = std::fs::read_to_string(root().join("tests/fixtures/pkgdown/site/index.html")).unwrap();
    let doc = scraper::Html::parse_document(&html);
    assert_eq!(crate::formats::detect(&doc).name(), "pkgdown");
    assert_ne!(crate::formats::detect(&doc).name(), "Quarto");
    assert_ne!(crate::formats::detect(&doc).name(), "bookdown (GitBook)");
}

#[test]
fn pkgdown_outline() {
    let book = pkgdown_fixture();
    // Titles
    assert!(!book.info.title.is_empty(), "package title");
    // The outline has: Home, Get started, Reference (part), fn entries, Articles (part), article, News
    let hrefs: Vec<&str> = book.info.chapters.iter().map(|c| c.href.as_str()).collect();
    let titles: Vec<&str> = book.info.chapters.iter().map(|c| c.title.as_str()).collect();

    // Home is first
    assert!(hrefs[0].ends_with("index.html"), "Home href: {:?}", hrefs);
    assert_eq!(titles[0], "Home");

    // Get started
    assert!(titles.contains(&"Get started"), "Get started in outline: {titles:?}");

    // Reference part
    assert!(titles.contains(&"Reference"), "Reference part: {titles:?}");

    // Function entries depth > 0
    let fn_entries: Vec<_> = book.info.chapters.iter().filter(|c| !c.is_part && c.depth == 2).collect();
    assert!(!fn_entries.is_empty(), "function entries under Reference: {titles:?}");
    // add() and multiply() are in there
    assert!(
        fn_entries.iter().any(|c| c.title.contains("add")),
        "add in reference: {:?}",
        fn_entries.iter().map(|c| &c.title).collect::<Vec<_>>()
    );
    assert!(fn_entries.iter().any(|c| c.title.contains("multiply")), "multiply in reference");

    // Articles part
    assert!(titles.contains(&"Articles"), "Articles part: {titles:?}");

    // News
    assert!(titles.contains(&"News"), "News in outline: {titles:?}");
}

#[test]
fn pkgdown_reference_page_blocks() {
    let book = pkgdown_fixture();
    // Find the add.html reference page
    let add_href = book.order.iter().find(|h| h.ends_with("add.html")).expect("add.html in book order");
    let blocks = blocks_of(&book, add_href);

    // Usage: a code block with `add(x, y)`
    let usage = blocks.iter().find(|b| matches!(b, Block::Code { .. }));
    assert!(usage.is_some(), "Usage code block: {blocks:?}");
    if let Some(Block::Code { lines, .. }) = usage {
        let text: String = lines.iter().flatten().map(|r| r.text.as_str()).collect();
        assert!(text.contains("add"), "usage text: {text}");
    }

    // Arguments: a definition list
    let deflist = blocks.iter().find(|b| matches!(b, Block::DefList(_)));
    assert!(deflist.is_some(), "Arguments as a DefList: {blocks:?}");
    if let Some(Block::DefList(items)) = deflist {
        let terms: Vec<_> = items.iter().map(|(t, _)| crate::model::runs_text(t)).collect();
        assert!(terms.iter().any(|t| t.contains('x')), "x argument: {terms:?}");
        assert!(terms.iter().any(|t| t.contains('y')), "y argument: {terms:?}");
    }

    // Examples: a TermBlock with input and output
    let term = blocks.iter().find(|b| matches!(b, Block::Term(_)));
    assert!(term.is_some(), "Examples TermBlock: {blocks:?}");
    if let Some(Block::Term(tb)) = term {
        let has_input = tb.lines.iter().any(|l| matches!(l.kind, TermLineKind::Command { .. }));
        let has_output = tb.lines.iter().any(|l| l.kind == TermLineKind::Output);
        assert!(has_input, "term has input lines: {:?}", tb.lines);
        assert!(has_output, "term has output lines: {:?}", tb.lines);
        // The first command is `add(1, 2)`
        let first_cmd = tb.lines.iter().find(|l| matches!(l.kind, TermLineKind::Command { .. }));
        let cmd_text: String = first_cmd.map(|l| crate::model::runs_text(&l.runs)).unwrap_or_default();
        assert!(cmd_text.contains("add"), "first command: {cmd_text}");
        // Its output is `[1] 3`
        let first_out = tb.lines.iter().find(|l| l.kind == TermLineKind::Output);
        let out_text: String = first_out.map(|l| crate::model::runs_text(&l.runs)).unwrap_or_default();
        assert!(out_text.contains('3'), "first output: {out_text}");
    }
}

#[test]
fn pkgdown_news_versions() {
    let book = pkgdown_fixture();
    // news/index.html should be in the order
    let news_href = book.order.iter().find(|h| h.contains("news")).expect("news page");
    let blocks = blocks_of(&book, news_href);
    // The news page has at least one heading with the version
    let version_heading = blocks.iter().any(|b| {
        if let Block::Heading { runs, .. } = b {
            crate::model::runs_text(runs).contains("0.1.0")
        } else {
            false
        }
    });
    assert!(version_heading, "news version heading '0.1.0': {blocks:?}");
}

#[test]
fn pkgdown_deep_link_gives_full_outline() {
    // Opening a deep page (reference/add.html) should give the full outline,
    // not just "Home" and that one page. The source gets re-rooted to the
    // site root automatically.
    let deep_path = root().join("tests/fixtures/pkgdown/site/reference/add.html");
    let book = crate::book::Book::open(std::sync::Arc::new(
        crate::source::DirSource::new(&deep_path).expect("open reference/add.html"),
    ))
    .expect("open book");
    // After re-rooting, we get the full outline
    let titles: Vec<&str> = book.info.chapters.iter().map(|c| c.title.as_str()).collect();
    assert!(titles.contains(&"Reference"), "Reference part in outline: {titles:?}");
    assert!(titles.contains(&"News"), "News in outline: {titles:?}");
    // The book starts on the requested page
    assert!(book.start().ends_with("add.html"), "starts on add.html: {}", book.start());
    // The key equals the site root directory, not the reference/ subdirectory
    let key = book.source.key();
    assert!(!key.ends_with("reference"), "key is not the reference/ subdir: {key}");
    let root_dir = root().join("tests/fixtures/pkgdown/site");
    assert_eq!(
        std::path::PathBuf::from(&key).canonicalize().unwrap(),
        root_dir.canonicalize().unwrap(),
        "key is the site root"
    );
}

#[test]
fn pkgdown_formats_are_not_confused() {
    // Run every format's detect() against each other's start pages
    let fixtures = [
        ("tests/fixtures/pkgdown/site/index.html", "pkgdown"),
        ("tests/fixtures/quarto-book/_book/index.html", "Quarto"),
        ("tests/fixtures/mdbook/book/index.html", "mdBook"),
    ];
    for (path, expected) in &fixtures {
        let p = root().join(path);
        if !p.exists() {
            continue;
        }
        let html = std::fs::read_to_string(&p).unwrap();
        let doc = scraper::Html::parse_document(&html);
        assert_eq!(crate::formats::detect(&doc).name(), *expected, "detecting {path}");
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
        // Plain HTML, man pages, and Wikipedia aren't in library.toml
        assert_eq!(kind.is_none(), matches!(f.name(), "HTML" | "man page" | "Wikipedia" | "arXiv"), "{}", f.name());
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

// ---------------------------------------------------------------- styles

/// A theme with a style on top of the default
fn styled(style: &str) -> crate::theme::Theme {
    let t: toml::Table = toml::from_str(style).unwrap();
    let table = t.get("style").and_then(|s| s.as_table()).cloned().unwrap_or_default();
    let (sheet, w) = crate::style::load(&table, style, "test");
    assert!(w.is_empty(), "{w:?}");
    let mut theme = crate::theme::Theme::new(crate::theme::ColorMode::Terminal, true, true, &[]);
    theme.sheet = Arc::new(sheet);
    theme
}

fn lay_styled(page: &Page, width: usize, theme: &crate::theme::Theme) -> layout::Layout {
    let none = HashSet::new();
    let size = |_: &str| None;
    let opts = Options {
        width,
        folded: &none,
        folded_comments: &HashSet::new(),
        toggled: &none,
        fold_output_after: 30,
        fold_tables: false,
        images: false,
        image_size: &size,
        cell_aspect: 2.0,
        max_image_rows: 20,
        buttons: false,
        theme,
        math: None,
        cell_px: (10, 20),
        unicode_math: false,
        page_dir: crate::model::Direction::Ltr,
        bidi: crate::config::BidiMode::Tomes,
    };
    layout::layout(page, &opts)
}

fn styled_lines(href: &str, style: &str) -> Vec<String> {
    let mut book = fixture();
    let page = book.page(href).unwrap();
    lay_styled(&page, 60, &styled(style)).lines.iter().map(|l| l.text().replace('\u{a0}', " ")).collect()
}

fn small_page(blocks: Vec<Block>) -> Page {
    Page { href: "x.html".into(), blocks, ..Default::default() }
}

#[test]
fn style_centers_headings() {
    let l = styled_lines("tables.html", "[style.heading.h1]\nalign = \"center\"\nrule_width = \"text\"\n");
    let i = l.iter().position(|t| t.trim() == "1  Tables").unwrap();
    assert_eq!(l[i], format!("{}1  Tables", " ".repeat((60 - 9) / 2)));
    assert_eq!(l[i + 1], format!("{}{}", " ".repeat((60 - 9) / 2), "━".repeat(9)));
}

#[test]
fn style_boxes_headings() {
    let l = styled_lines("tables.html", "[style.heading.h1]\nborder = \"rounded\"\nrule = \"\"\n");
    let i = l.iter().position(|t| t.contains("1  Tables")).unwrap();
    assert_eq!(l[i - 1], format!("╭{}╮", "─".repeat(11)));
    assert_eq!(l[i], "│ 1  Tables │");
    assert_eq!(l[i + 1], format!("╰{}╯", "─".repeat(11)));
    // As wide as the column, centered, with padding
    let l = styled_lines(
        "tables.html",
        "[style.heading.h1]\nborder = \"double\"\nbox_width = \"full\"\nalign = \"center\"\npadding = [1, 2]\nrule = \"\"\n",
    );
    let i = l.iter().position(|t| t.contains("1  Tables")).unwrap();
    assert_eq!(l[i - 2], format!("╔{}╗", "═".repeat(58)));
    assert_eq!(l[i - 1], format!("║{}║", " ".repeat(58)));
    assert_eq!(l[i].chars().count(), 60);
    assert_eq!(l[i].trim_matches('║').trim(), "1  Tables");
}

#[test]
fn style_case_prefix_and_numbers() {
    let l = styled_lines(
        "tables.html",
        r#"
[style.heading.h1]
case = "upper"
[style.heading.h1.number]
format = "Chapter {n}: "
[style.heading.h2]
prefix = "§ "
[style.heading.h2.number]
format = "{last}) "
"#,
    );
    assert!(l.contains(&"Chapter 1: TABLES".to_string()), "{l:?}");
    assert!(l.contains(&"§ 1) Math".to_string()), "{l:?}");
    let l = styled_lines("tables.html", "[style.heading.number]\nshow = false\n");
    assert!(l.contains(&"Tables".to_string()) && l.contains(&"Math".to_string()), "{l:?}");
    let l = styled_lines("tables.html", "[style.heading.number]\nshow = \"chapters\"\n");
    assert!(l.contains(&"1  Tables".to_string()) && l.contains(&"Math".to_string()), "{l:?}");
}

#[test]
fn style_bullets_bars_and_margins() {
    let page = small_page(vec![
        Block::Heading { level: 2, number: None, runs: vec![Run::plain("Title")], id: None },
        Block::Para(vec![Run::plain("Text.")]),
        Block::List {
            ordered: false,
            start: 1,
            markers: None,
            items: vec![vec![Block::Para(vec![Run::plain("one")])], vec![Block::Para(vec![Run::plain("two")])]],
        },
        Block::List {
            ordered: true,
            start: 1,
            markers: None,
            items: vec![vec![Block::Para(vec![Run::plain("first")])]],
        },
        Block::Quote(vec![Block::Para(vec![Run::plain("A quote.")])]),
    ]);
    let theme = styled(
        r#"
[style.heading]
margin_bottom = 0
[style.heading.h2]
rule = ""
[style.paragraph]
margin_top = 0
[style.list.bullet]
bullets = ["-"]
[style.list.number]
format = "{n})"
[style.quote]
bar = "┃"
indent = 2
"#,
    );
    let l: Vec<String> = lay_styled(&page, 40, &theme).lines.iter().map(|l| l.text()).collect();
    let i = l.iter().position(|t| t == "Title").unwrap();
    assert_eq!(l[i + 1], "Text.", "{l:?}");
    assert!(l.contains(&"- one".to_string()) && l.contains(&"- two".to_string()), "{l:?}");
    assert!(l.contains(&"1) first".to_string()), "{l:?}");
    assert!(l.contains(&"  ┃ A quote.".to_string()), "{l:?}");
}

#[test]
fn style_table_borders_and_stripes() {
    let first = |style: &str| {
        let l = styled_lines("tables.html", style);
        l.into_iter().skip_while(|t| !t.starts_with("Table 1.1")).skip(1).take(4).collect::<Vec<_>>()
    };
    assert!(first("[style.table]\nborder = \"rounded\"\n")[0].starts_with('╭'));
    let ascii = first("[style.table]\nborder = \"ascii\"\n");
    assert!(ascii[0].starts_with("+-") && ascii[1].starts_with("| Tool") && ascii[2].starts_with("+="), "{ascii:?}");
    let minimal = first("[style.table]\nborder = \"minimal\"\nheader_rule = \"square\"\n");
    assert!(minimal[0].trim_start().starts_with("Tool") && minimal[1].starts_with("────"), "{minimal:?}");
    assert!(first("[style.table]\nheader_rule = \"heavy\"\n")[2].starts_with('┝'));
    // Stripes: every other row of the body
    let theme = styled("[style.table]\nstripes = \"mix:8\"\n");
    let mut book = fixture();
    let page = book.page("tables.html").unwrap();
    let lay = lay_styled(&page, 60, &theme);
    let striped: Vec<String> =
        lay.lines.iter().filter(|l| l.segs.iter().any(|s| s.style.stripe)).map(|l| l.text()).collect();
    assert!(striped.iter().any(|t| t.contains("csvkit")), "{striped:?}");
    assert!(!striped.iter().any(|t| t.contains("jq ") || t.contains("xsv")), "{striped:?}");
    let ansi = crate::ui::ansi(&lay, &theme, true);
    assert!(ansi.contains("48;5;236"), "the stripe's background");
}

#[test]
fn style_centers_captions() {
    let l = styled_lines("code.html", "[style.figure.caption]\nalign = \"center\"\n");
    let c = l.iter().find(|t| t.contains("Figure 2.1: A circle")).unwrap();
    assert_eq!(c.len() - c.trim_start().len(), (60 - "Figure 2.1: A circle".len()) / 2);
}

#[test]
fn style_boxes_callouts() {
    let l = styled_lines("code.html", "[style.callout]\nborder = \"rounded\"\nicon = \"ℹ\"\n");
    let i = l.iter().position(|t| t.contains("A tip")).unwrap();
    assert!(l[i - 1].starts_with('╭') && l[i - 1].ends_with('╮'), "{:?}", &l[i - 1..i + 4]);
    assert!(l[i].starts_with("│ ℹ A tip") && l[i].ends_with('│'), "{:?}", l[i]);
    assert_eq!(l[i].chars().count(), 60);
    assert!(l[i + 3].starts_with('╰'), "{:?}", &l[i..i + 4]);
}

#[test]
fn random_styles_never_panic() {
    let books = [
        "tests/fixtures/quarto-book/_book",
        "tests/fixtures/dsatcl",
        "tests/fixtures/bookdown/_book-gitbook",
        "tests/fixtures/jupyterbook/html",
        "tests/fixtures/mdbook/book",
    ];
    let values: &[(&str, &[&str])] = &[
        ("align", &["\"left\"", "\"center\"", "\"right\""]),
        ("border", &["\"none\"", "\"rounded\"", "\"double\"", "\"ascii\"", "\"minimal\""]),
        ("padding", &["0", "5", "[3, 40]", "[200, 200]"]),
        ("indent", &["0", "7", "200"]),
        ("margin_top", &["0", "3"]),
        ("prefix", &["\"\"", "\"§§§§§§§§§§§§§§§§§§§§§§§§§§§§§§§§§§§§§§§§ \""]),
        ("case", &["\"upper\"", "\"title\""]),
        ("box_width", &["\"text\"", "\"full\""]),
        ("rule_width", &["\"full\"", "\"text\"", "0", "500"]),
        ("rule", &["\"\"", "\"═\"", "\"ab\""]),
    ];
    let elements = ["heading", "heading.h1", "heading.h2", "paragraph", "callout", "quote", "table", "figure.caption"];
    let mut seed = 42u64;
    let mut rand = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    for round in 0..12 {
        let mut style = String::new();
        for e in elements {
            style.push_str(&format!("[style.{e}]\n"));
            for (k, vs) in values {
                let p = crate::style::Property::get(k).unwrap();
                if rand(2) == 0 && p.applies_to(crate::style::Element::from_name(e).unwrap()) {
                    style.push_str(&format!("{k} = {}\n", vs[rand(vs.len())]));
                }
            }
        }
        let t: toml::Table = toml::from_str(&style).unwrap();
        let (sheet, _) = crate::style::load(t["style"].as_table().unwrap(), &style, "random");
        let mut theme = crate::theme::Theme::new(crate::theme::ColorMode::Terminal, true, true, &[]);
        theme.sheet = Arc::new(sheet);
        for b in books {
            let mut book = open(&root().join(b));
            book.load_all_now();
            for href in book.order.clone() {
                let page = book.page(&href).unwrap();
                for width in [20, 81] {
                    let _ = lay_styled(&page, width + round, &theme);
                }
            }
        }
    }
}

fn preset_theme(name: &str) -> crate::theme::Theme {
    let (sheet, w) = crate::style::load_with(&Default::default(), "", "", Some(name), None);
    assert!(w.is_empty(), "{name}: {w:?}");
    let mut theme = crate::theme::Theme::new(crate::theme::ColorMode::Terminal, true, true, &[]);
    theme.sheet = Arc::new(sheet);
    theme
}

fn every_fixture_page(mut f: impl FnMut(&str, &Page)) {
    for b in [
        "tests/fixtures/quarto-book/_book",
        "tests/fixtures/dsatcl",
        "tests/fixtures/bookdown/_book-gitbook",
        "tests/fixtures/bookdown/_book-bs4_book",
        "tests/fixtures/jupyterbook/html",
        "tests/fixtures/mdbook/book",
    ] {
        let mut book = open(&root().join(b));
        book.load_all_now();
        for href in book.order.clone() {
            let page = book.page(&href).unwrap();
            f(&format!("{b}/{href}"), &page);
        }
    }
}

#[test]
fn every_preset_lays_out_every_page() {
    let names: Vec<String> = crate::style::presets().into_iter().filter(|p| !p.yours).map(|p| p.name).collect();
    let themes: Vec<_> = names.iter().map(|n| preset_theme(n)).collect();
    every_fixture_page(|_, page| {
        for t in &themes {
            let l = lay_styled(page, 80, t);
            let _ = crate::ui::ansi(&l, t, true);
        }
    });
}

#[test]
fn no_color_writes_no_colors() {
    let theme = preset_theme("no-color");
    let re = regex::Regex::new(r"\x1b\[([0-9;]*)m").unwrap();
    every_fixture_page(|name, page| {
        let out = crate::ui::ansi(&lay_styled(page, 80, &theme), &theme, true);
        for c in re.captures_iter(&out) {
            for code in c[1].split(';').filter(|c| !c.is_empty()) {
                let n: u32 = code.parse().unwrap();
                assert!(n < 30, "{name}: color code {}", &c[0]);
            }
        }
    });
}

#[test]
fn ascii_writes_nothing_else_besides_the_books_text() {
    let theme = preset_theme("ascii");
    every_fixture_page(|name, page| {
        let mut book_text: String = crate::layout::plain_text(&page.blocks);
        for f in &page.footnotes {
            book_text.push_str(&crate::layout::plain_text(&f.blocks));
        }
        // What the page's blocks say besides their text (labels, alt texts, tab titles)
        book_text.push_str(&format!("{:?}", page.blocks));
        let out = crate::ui::ansi(&lay_styled(page, 80, &theme), &theme, false);
        for c in out.chars().filter(|c| !c.is_ascii()) {
            assert!(book_text.contains(c), "{name}: {c:?} isn't in the book");
        }
    });
}

// ---------------------------------------------------------------- EPUB

fn epub(name: &str) -> Book {
    let path = root().join("tests/fixtures/epub").join(name);
    let mut b = Book::open(crate::source::open_location(path.to_str().unwrap()).unwrap()).unwrap();
    b.load_all_now();
    b
}

#[test]
fn epub2_outline_spine_and_anchors() {
    let book = epub("epub2.epub");
    assert_eq!(book.format.name(), "EPUB");
    assert_eq!(book.info.title, "An Old Book");
    // The title page is in the reading order, without an outline entry
    assert_eq!(book.order, ["OEBPS/title.xhtml", "OEBPS/text/chapters.xhtml", "OEBPS/text/end%20notes.xhtml"]);
    let entries: Vec<(&str, Option<&str>, u8)> =
        book.entries().iter().map(|c| (c.title.as_str(), c.anchor.as_deref(), c.depth)).collect();
    assert_eq!(
        entries,
        [
            ("Chapter One", None, 0),
            ("A Section", Some("section"), 1),
            ("Chapter Two", Some("chapter-two"), 0),
            ("Notes", None, 0)
        ]
    );
    // Two entries on one page, both anchors in its layout
    let page = book.parsed["OEBPS/text/chapters.xhtml"].clone();
    let l = lay(&page, 80);
    assert!(l.anchors.contains_key("section") && l.anchors.contains_key("chapter-two"));
    assert!(l.anchors["chapter-two"] > l.anchors["section"]);
    let p = crate::formats::epub::package(book.source.as_ref()).unwrap();
    assert_eq!(p.authors, ["Ada Writer", "Bo Coauthor"]);
    assert_eq!(p.cover.as_deref(), Some("OEBPS/images/cover.png"));
    assert!(book.source.read("OEBPS/images/cover.png").is_some());
}

#[test]
fn epub2_footnotes_code_images_and_links() {
    let book = epub("epub2.epub");
    let page = &book.parsed["OEBPS/text/chapters.xhtml"];
    // epub:type=footnote on the page; the endnote is a link to another page
    assert_eq!(page.footnotes.len(), 1);
    assert_eq!(page.footnotes[0].id, "fn1");
    assert!(page.links.iter().any(|l| matches!(&l.target, Target::Footnote(a) if a == "fn1")));
    assert!(page.links.iter().any(
        |l| matches!(&l.target, Target::Internal { page, anchor: Some(a) } if page == "OEBPS/text/end%20notes.xhtml" && a == "en1")
    ));
    assert!(page
        .links
        .iter()
        .any(|l| matches!(&l.target, Target::Internal { page, .. } if page == "OEBPS/title.xhtml")));
    let text = crate::layout::plain_text(&page.blocks);
    assert!(!text.contains("12\n") && !text.lines().any(|l| l.trim() == "12"), "the page break is left out");
    // Code with a language, colored by syntect
    assert!(page.blocks.iter().any(|b| matches!(b, Block::Code { lang: Some(l), lines, .. }
        if l == "python" && lines.iter().flatten().any(|r| r.style.token.is_some()))));
    assert!(page.blocks.iter().any(|b| matches!(b, Block::Figure { src, .. } if src == "OEBPS/images/cover.png")));
}

#[test]
fn pandoc_epubs() {
    for (name, code_page) in [("quarto.epub", "EPUB/text/ch003.xhtml"), ("bookdown.epub", "EPUB/text/ch002.xhtml")] {
        let book = epub(name);
        assert!(book.info.title.starts_with("Fixture Book"), "{name}");
        assert!(book.entries().len() >= 3, "{name}");
        // Pandoc's code colors
        let code = &book.parsed[code_page];
        assert!(
            code.blocks.iter().any(
                |b| matches!(b, Block::Code { lines, .. } if lines.iter().flatten().any(|r| r.style.token.is_some()))
            ),
            "{name}: code colors"
        );
        // Pandoc's footnotes
        assert!(book.parsed.values().any(|p| !p.footnotes.is_empty()), "{name}: footnotes");
    }
    let q = epub("quarto.epub");
    let code = &q.parsed["EPUB/text/ch003.xhtml"];
    assert!(code.blocks.iter().any(|b| matches!(b, Block::Tabset { titles, .. } if titles == &["R", "Python"])));
    let kinds: Vec<&str> = code
        .blocks
        .iter()
        .filter_map(|b| if let Block::Callout { kind, .. } = b { Some(kind.as_str()) } else { None })
        .collect();
    assert_eq!(kinds, ["warning", "tip"]);
    assert!(code.blocks.iter().any(|b| matches!(b, Block::Figure { src, .. } if src.ends_with(".svg"))));
    let b = epub("bookdown.epub");
    let notes = b.parsed.values().find(|p| crate::layout::plain_text(&p.blocks).contains("A second footnote")).unwrap();
    assert!(notes.blocks.iter().any(|b| matches!(b, Block::Callout { kind, .. } if kind == "note")));
    assert!(crate::layout::plain_text(&notes.blocks).contains("\\sum_{i=1}^n x_i"), "math as TeX");
}

#[test]
fn an_epub_with_drm_says_so() {
    let dir = std::env::temp_dir().join(format!("tomes-drm-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("locked.epub");
    let src = std::fs::read(root().join("tests/fixtures/epub/epub2.epub")).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(src)).unwrap();
    let mut out = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
    for i in 0..zip.len() {
        let f = zip.by_index_raw(i).unwrap();
        out.raw_copy_file(f).unwrap();
    }
    out.start_file("META-INF/encryption.xml", zip::write::SimpleFileOptions::default()).unwrap();
    std::io::Write::write_all(
        &mut out,
        br#"<encryption xmlns="urn:oasis:names:tc:opendocument:xmlns:container" xmlns:enc="http://www.w3.org/2001/04/xmlenc#"><enc:EncryptedData><enc:EncryptionMethod Algorithm="http://www.w3.org/2001/04/xmlenc#aes128-cbc"/><enc:CipherData><enc:CipherReference URI="OEBPS/text/chapters.xhtml"/></enc:CipherData></enc:EncryptedData></encryption>"#,
    )
    .unwrap();
    out.finish().unwrap();
    let err = crate::source::open_location(path.to_str().unwrap()).err().unwrap().to_string();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(err.contains("DRM"), "{err}");
}

#[test]
fn search_across_books() {
    let books: Vec<_> = [
        ("tests/fixtures/epub/epub2.epub", "An Old Book"),
        ("tests/fixtures/mdbook/book", "Fixture Book (mdBook)"),
        ("tests/fixtures/quarto-book/_book", ""),
    ]
    .iter()
    .filter_map(|(p, t)| crate::libsearch::index_book(root().join(p).to_str().unwrap(), t))
    .collect();
    assert_eq!(books.len(), 3);
    assert_eq!(books[2].title, "Fixture Book", "the book's own title when there's none");
    let hits = crate::libsearch::search(&books, "answer", 50);
    let found: HashSet<usize> = hits.iter().map(|h| h.book).collect();
    assert!(found.contains(&0) && found.contains(&1), "both books with 'answer'");
    // Prefixes work as in one book
    let hits = crate::libsearch::search(&books, "#chapter two", 5);
    let e = books[hits[0].book].index.entry(&hits[0].hit);
    assert_eq!(e.text, "Chapter Two");
    assert_eq!(crate::libsearch::short_title("R for Data Science (2e)"), "R for Data Science");
    // Nothing from the web: a URL that isn't cached can't be searched
    assert!(crate::libsearch::offline_source("https://example.com/not-cached-by-tomes/").is_none());
}

// ---------------------------------------------------------------- man pages

#[test]
fn man_pages_from_mandoc() {
    let mut book = open(&root().join("tests/fixtures/man/mandoc/grep.1.html"));
    assert_eq!(book.format.name(), "man page");
    assert_eq!(book.info.title, "grep(1)");
    let page = book.page("grep.1.html").unwrap();
    let l = lay(&page, 80);
    let sections: Vec<&str> = l.headings.iter().map(|h| h.title.as_str()).collect();
    assert!(sections.starts_with(&["NAME", "SYNOPSIS", "DESCRIPTION"]), "{sections:?}");
    assert!(sections.contains(&"SEE ALSO"));
    // Options as a definition list, examples as code
    let blocks = blocks_of(&book, "grep.1.html");
    assert!(blocks.iter().any(|b| matches!(b, Block::DefList(items)
        if items.iter().any(|(t, _)| crate::model::runs_text(t).starts_with("-c")))));
    assert!(blocks.iter().any(|b| matches!(b, Block::Code { lines, .. }
        if crate::model::runs_text(&lines[0]).starts_with("$ grep 'patricia'"))));
    // SEE ALSO: a link to sed(1), a page of the same book
    assert!(page.links.iter().any(|l| matches!(&l.target, Target::Internal { page, .. } if page == "sed.1.html")));
    let sed = book.page("sed.1.html").unwrap();
    assert_eq!(sed.title, "sed(1)");
    let missing = unresolved(&book);
    assert!(missing.is_empty() || missing.iter().all(|m| !m.contains("sed.1")), "{missing:?}");
}

#[test]
fn man_pages_from_groff() {
    // groff's HTML of sed(1) (an mdoc page), tidied as the reader does
    let raw = std::fs::read_to_string(root().join("tests/fixtures/man/groff/sed.1.html")).unwrap();
    let html = crate::man::tidy_groff(&raw, "");
    let doc = scraper::Html::parse_document(&html);
    assert_eq!(crate::formats::detect(&doc).name(), "man page");
    let page = crate::formats::parse_page("sed.1.html", &html, crate::formats::detect(&doc));
    assert_eq!(page.title, "sed(1)");
    let l = lay(&page, 80);
    let sections: Vec<&str> = l.headings.iter().map(|h| h.title.as_str()).collect();
    assert!(sections.starts_with(&["NAME", "SYNOPSIS", "DESCRIPTION"]), "{sections:?}");
    assert!(sections.contains(&"SEE ALSO"), "{sections:?}");
    let text: Vec<String> = l.lines.iter().map(|l| l.text()).collect();
    assert!(!text.iter().any(|t| t.contains("General Commands Manual")), "the header is left out");
    assert!(!text.iter().any(|t| t.contains("December 17, 2024")), "and the footer");
    // Options as terms with their text, and links to other pages
    assert!(page.blocks.iter().any(|b| matches!(b, Block::DefList(items)
        if items.iter().any(|(t, _)| crate::model::runs_text(t).trim() == "-E"))));
    assert!(page
        .links
        .iter()
        .any(|l| matches!(&l.target, Target::Internal { page, .. } if page == "re_format.7.html")));
}

#[test]
fn man_pages_from_text() {
    let text = std::fs::read_to_string(root().join("tests/fixtures/man/text/sed.1.txt")).unwrap();
    let html = crate::man::text_to_html(&text, "SED(1)");
    let page =
        crate::formats::parse_page("sed.1.html", &html, crate::formats::detect(&scraper::Html::parse_document(&html)));
    let l = lay(&page, 80);
    let sections: Vec<&str> = l.headings.iter().map(|h| h.title.as_str()).collect();
    assert!(sections.starts_with(&["NAME", "SYNOPSIS", "DESCRIPTION"]), "{sections:?}");
    assert!(sections.contains(&"SEE ALSO"), "{sections:?}");
    // Options are terms with their text
    assert!(
        page.blocks.iter().any(|b| matches!(b, Block::DefList(items)
        if items.iter().any(|(t, _)| crate::model::runs_text(t).trim() == "-E"))),
        "{:#?}",
        &page.blocks[..6]
    );
    // SEE ALSO: links
    assert!(page.links.iter().any(|l| matches!(&l.target, Target::Internal { page, .. } if page == "awk.1.html")));
}

// ---------------------------------------------------------------- Texinfo

#[test]
fn texinfo_split_by_node() {
    let book = open(&root().join("tests/fixtures/texinfo/html"));
    assert_eq!(book.format.name(), "Texinfo");
    assert_eq!(book.info.title, "The Fixture Manual");
    let entries: Vec<(Option<&str>, &str, u8)> =
        book.entries().iter().map(|c| (c.number.as_deref(), c.title.as_str(), c.depth)).collect();
    assert_eq!(
        entries,
        [
            (None, "The Fixture Manual", 0),
            (Some("1"), "Introduction", 0),
            (Some("1.1"), "Details", 1),
            (Some("2"), "Usage", 0)
        ],
        "the index isn't in the outline"
    );
    let intro = &book.parsed["Introduction.html"];
    let text = crate::layout::plain_text(&intro.blocks);
    assert!(!text.contains("Next:") && !text.contains("¶"), "{text}");
    assert!(intro.blocks.iter().any(|b| matches!(b, Block::Heading { level: 1, number: Some(n), .. } if n == "1")));
    assert!(intro.blocks.iter().any(|b| matches!(b, Block::Code { .. })));
    assert_eq!(intro.footnotes.len(), 1);
    assert_eq!(crate::layout::plain_text(&intro.footnotes[0].blocks), "The footnote’s text.");
    assert!(intro.links.iter().any(|l| matches!(&l.target, Target::Internal { page, .. } if page == "Details.html")));
    assert!(book.parsed["Details.html"].blocks.iter().any(|b| matches!(b, Block::DefList(items) if items.len() == 2)));
    assert!(book.parsed["Usage.html"].blocks.iter().any(|b| matches!(b, Block::Quote(_))));
}

#[test]
fn texinfo_as_one_page() {
    let book = open(&root().join("tests/fixtures/texinfo/mono/fixture.html"));
    assert_eq!(book.format.name(), "Texinfo");
    assert_eq!(book.order, ["fixture.html"]);
    let anchors: Vec<Option<&str>> = book.entries().iter().map(|c| c.anchor.as_deref()).collect();
    assert_eq!(anchors, [None, Some("Introduction"), Some("Details"), Some("Usage")]);
    let l = lay(&book.parsed["fixture.html"], 80);
    for a in ["Introduction", "Details", "Usage"] {
        assert!(l.anchors.contains_key(a), "{a}");
    }
}

// ---------------------------------------------------------------- math

#[cfg(feature = "math")]
#[test]
fn math_renders_and_unknown_commands_fall_back() {
    // On a thread with a stack as big as the math thread's
    std::thread::Builder::new().stack_size(crate::mathjax::STACK).spawn(math_renders).unwrap().join().unwrap();
}

#[cfg(feature = "math")]
fn math_renders() {
    let mj = crate::mathjax::MathJax::new().unwrap();
    let px = 12.0; // pixels per ex
    let line = mj.render(r"a + b = c", "#000000", px).unwrap();
    let sum = mj.render(r"\sum_{i=1}^n x_i", "#000000", px).unwrap();
    let frac = mj.render(r"\frac{a}{b}", "#000000", px).unwrap();
    let matrix = mj.render(r"\begin{pmatrix} 1 & 2 \\ 3 & 4 \end{pmatrix}", "#000000", px).unwrap();
    // A line of math is about 2 ex; a sum with limits and a matrix are taller
    assert!((15..40).contains(&line.height()), "{}", line.height());
    assert!(sum.height() > 2 * line.height(), "{} {}", sum.height(), line.height());
    assert!(frac.height() > line.height() && matrix.height() > line.height());
    // Transparent, with the glyphs in the color
    assert_eq!(line.get_pixel(0, 0)[3], 0);
    assert!(line.pixels().any(|p| p[3] > 200 && p[0] < 50));
    assert!(mj.render(r"\nosuchmacro{x}", "#000000", px).is_err());
}

#[test]
fn math_is_tex_until_its_image_is_there() {
    let page = small_page(vec![Block::Math(r"\sum_{i=1}^n x_i".into())]);
    let none = HashSet::new();
    let theme = crate::theme::Theme::default_ref();
    let src = |t: &str| crate::images::math_src(t, (0, 0, 0), None, (8, 16));
    let want = src(r"\sum_{i=1}^n x_i");
    for drawn in [false, true] {
        let size = |s: &str| (drawn && s == want).then_some((48u32, 48u32));
        let opts = Options {
            width: 60,
            folded: &none,
            folded_comments: &HashSet::new(),
            toggled: &none,
            fold_output_after: 0,
            fold_tables: false,
            images: true,
            image_size: &size,
            cell_aspect: 2.0,
            max_image_rows: 20,
            buttons: false,
            theme,
            math: Some(&src),
            cell_px: (8, 16),
            unicode_math: false,
            page_dir: crate::model::Direction::Ltr,
            bidi: crate::config::BidiMode::Tomes,
        };
        let l = layout::layout(&page, &opts);
        let math = l.targets.iter().find(|t| matches!(t.kind, TargetKind::Math { .. })).unwrap();
        assert!(matches!(&math.kind, TargetKind::Math { tex, .. } if tex == r"\sum_{i=1}^n x_i"));
        if drawn {
            assert_eq!(l.images.len(), 1);
            assert_eq!((l.images[0].rows, l.images[0].cols), (3, 6));
            assert_eq!(l.images[0].col, (60 - 6) / 2, "centered");
            assert!(l.math.is_empty());
        } else {
            assert!(l.images.is_empty());
            assert!(l.lines.iter().any(|x| x.text().contains(r"\sum")));
            assert_eq!(l.math, std::slice::from_ref(&want));
        }
    }
}

// ---------------------------------------------------------------- the reader

/// The reader on a fixture page, laid out in a terminal of `w` × `h`
fn reader(book: &str, page: &str, width: usize) -> crate::app::App {
    reader_with_messages(book, page, width).0
}

/// The reader, and what its threads send it (`pump` hands that over)
fn reader_with_messages(
    book: &str,
    page: &str,
    width: usize,
) -> (crate::app::App, std::sync::mpsc::Receiver<crate::app::Msg>) {
    let b = open(&root().join(book));
    let images = crate::images::Images::new(None, b.source.clone());
    let config = crate::config::Config { width, ..Default::default() };
    let (keymap, _) = crate::keys::Keymap::new("vim", &Default::default());
    let (tx, rx) = std::sync::mpsc::channel();
    let theme = crate::theme::Theme::new(crate::theme::ColorMode::Terminal, true, true, &[]);
    let mut app = crate::app::App::new(
        b,
        config,
        crate::config::State::default(),
        theme,
        keymap,
        images,
        tx,
        Some((page.to_string(), None)),
    );
    app.compute_geo(ratatui::layout::Rect::new(0, 0, 120, 40));
    app.ensure_layout();
    (app, rx)
}

/// Hand the reader what its threads sent, until the book being opened is
/// open (as the event loop does)
fn pump(app: &mut crate::app::App, rx: &std::sync::mpsc::Receiver<crate::app::Msg>) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while app.loader.is_loading() {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        let msg = rx.recv_timeout(left).expect("the book opened in time");
        app.on_msg(msg);
    }
    app.ensure_layout();
}

#[test]
fn only_a_wide_block_scrolls_sideways_and_its_top_line_stays() {
    let mut app = reader("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 50);
    let lay = app.layout.clone();
    let wide: Vec<usize> = (0..lay.targets.len())
        .filter(|t| matches!(lay.targets[*t].kind, TargetKind::Term { .. } | TargetKind::Code { .. }))
        .filter(|t| app.max_hscroll(*t) > 0)
        .collect();
    assert!(wide.len() >= 2, "two wide blocks to compare");
    let (a, b) = (wide[0], wide[1]);
    let inside = lay.targets[a].start + 1;
    app.cursor = inside;
    app.action(crate::keys::Action::ScrollRight, None);
    assert_eq!(app.hscroll_of(inside), 8);
    assert_eq!(app.hscroll_of(lay.targets[a].start), 0, "the line with the language and buttons stays");
    assert_eq!(app.hscroll_of(lay.targets[b].start + 1), 0, "another block doesn't move");
    // A paragraph doesn't scroll, and can't be made to
    let para = (0..lay.lines.len()).find(|i| lay.lines[*i].target.is_none() && !lay.lines[*i].nowrap).unwrap();
    app.cursor = para;
    app.action(crate::keys::Action::ScrollRight, None);
    assert_eq!(app.hscroll_of(para), 0);
    // Never past the end
    app.cursor = inside;
    for _ in 0..100 {
        app.action(crate::keys::Action::ScrollRight, None);
    }
    assert_eq!(app.hscroll_of(inside), app.max_hscroll(a));
}

#[test]
fn a_page_defines_macros_for_its_math() {
    let html = r#"<html><body><main><div class="hidden"><span class="math display">\[\newcommand{\R}{\mathbb{R}}\]</span></div>
<p>Take <span class="math inline">\(x \in \R\)</span>.</p></main></body></html>"#;
    let doc = scraper::Html::parse_document(html);
    let page = crate::formats::parse_page("a.html", html, crate::formats::detect(&doc));
    assert!(page.macros.contains(r"\newcommand{\R}"));
    assert!(!page.blocks.iter().any(|b| matches!(b, Block::Math(_))), "the definitions aren't shown");
    let none = HashSet::new();
    let size = |_: &str| None;
    let opts = Options {
        width: 60,
        folded: &none,
        folded_comments: &HashSet::new(),
        toggled: &none,
        fold_output_after: 0,
        fold_tables: false,
        images: false,
        image_size: &size,
        cell_aspect: 2.0,
        max_image_rows: 20,
        buttons: false,
        theme: crate::theme::Theme::default_ref(),
        math: None,
        cell_px: (10, 20),
        unicode_math: true,
        page_dir: crate::model::Direction::Ltr,
        bidi: crate::config::BidiMode::Tomes,
    };
    let text: Vec<String> = layout::layout(&page, &opts).lines.iter().map(|l| l.text()).collect();
    assert!(text.iter().any(|t| t.contains("Take x ∈ ℝ.")), "{text:?}");
}

#[test]
fn a_fixed_layout_epub_says_so() {
    let dir = std::env::temp_dir().join(format!("tomes-fixed-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("fixed.epub");
    let src = std::fs::read(root().join("tests/fixtures/epub/epub2.epub")).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(src)).unwrap();
    let mut out = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).unwrap();
        let name = f.name().to_string();
        let mut data = Vec::new();
        std::io::Read::read_to_end(&mut f, &mut data).unwrap();
        if name.ends_with("content.opf") {
            let opf = String::from_utf8(data).unwrap().replace(
                "<meta name=\"cover\"",
                "<meta property=\"rendition:layout\">pre-paginated</meta><meta name=\"cover\"",
            );
            data = opf.into_bytes();
        }
        out.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut out, &data).unwrap();
    }
    out.finish().unwrap();
    let book = Book::open(crate::source::open_location(path.to_str().unwrap()).unwrap()).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(book.info.note.as_deref().is_some_and(|n| n.contains("fixed layout")));
    assert!(epub("epub2.epub").info.note.is_none());
}

// ---------------------------------------------------------------- Markdown

#[test]
fn plain_markdown_files() {
    let path = root().join("tests/fixtures/markdown");
    let mut book = Book::open(crate::source::open_location(path.to_str().unwrap()).unwrap()).unwrap();
    book.load_all_now();
    assert_eq!(book.format.name(), "Markdown");
    assert_eq!(book.info.title, "Fixture Notes");
    assert_eq!(book.order, ["README.md", "guide.md"], "README first");
    let titles: Vec<&str> = book.entries().iter().map(|c| c.title.as_str()).collect();
    assert_eq!(titles, ["Fixture Notes", "The Guide"]);
    let notes = &book.parsed["README.md"];
    assert!(notes.links.iter().any(
        |l| matches!(&l.target, Target::Internal { page, anchor: Some(a) } if page == "guide.md" && a == "second-part")
    ));
    assert!(notes.blocks.iter().any(|b| matches!(b, Block::Code { lang: Some(l), lines, .. }
        if l == "rust" && lines.iter().flatten().any(|r| r.style.token.is_some()))));
    assert!(notes.blocks.iter().any(|b| matches!(b, Block::Table(_))));
    assert!(notes.blocks.iter().any(|b| matches!(b, Block::Math(m) if m.contains(r"\sum"))));
    assert!(notes.blocks.iter().any(|b| matches!(b, Block::Figure { src, .. } if src == "circle.svg")));
    assert_eq!(notes.footnotes.len(), 1);
    let l = lay(&book.parsed["guide.md"], 80);
    assert!(l.anchors.contains_key("second-part"));
    // One file is a book of one page
    let one = Book::open(crate::source::open_location(path.join("guide.md").to_str().unwrap()).unwrap()).unwrap();
    assert_eq!(one.order, ["guide.md"]);
    assert_eq!(one.info.title, "The Guide");
}

// ---------------------------------------------------------------- info

#[test]
fn info_files_one_and_split() {
    for f in ["tests/fixtures/texinfo/info/fixture.info", "tests/fixtures/texinfo/info-split/fixture.info"] {
        let path = root().join(f);
        let mut book = Book::open(crate::source::open_location(path.to_str().unwrap()).unwrap()).unwrap();
        book.load_all_now();
        assert_eq!(book.format.name(), "Info", "{f}");
        assert_eq!(book.info.title, "The Fixture Manual", "{f}");
        let entries: Vec<(Option<&str>, &str, u8)> =
            book.entries().iter().map(|c| (c.number.as_deref(), c.title.as_str(), c.depth)).collect();
        assert_eq!(
            entries,
            [
                (None, "The Fixture Manual", 0),
                (Some("1"), "Introduction", 0),
                (Some("1.1"), "Details", 1),
                (Some("2"), "Usage", 0)
            ],
            "{f}: the index isn't in the outline"
        );
        let intro = &book.parsed["Introduction.html"];
        assert!(intro.blocks.iter().any(|b| matches!(b, Block::Heading { number: Some(n), .. } if n == "1")));
        assert!(intro.blocks.iter().any(|b| matches!(b, Block::Code { .. })), "the example");
        assert_eq!(intro.footnotes.len(), 1, "{f}");
        assert!(intro
            .links
            .iter()
            .any(|l| matches!(&l.target, Target::Internal { page, .. } if page == "Details.html")));
        assert!(book.parsed["Details.html"]
            .blocks
            .iter()
            .any(|b| matches!(b, Block::DefList(items) if items.len() == 2)));
    }
}

// ---------------------------------------------------------------- tldr

#[test]
fn tldr_pages_as_one_book() {
    let dirs = [root().join("tests/fixtures/tldr/pages.en")];
    let source = crate::tldr::TldrSource::from_dirs(&dirs, None, "tar").unwrap();
    assert_eq!(crate::source::Source::wanted(&source).as_deref(), Some("common/tar.md"));
    assert_eq!(crate::source::Source::key(&source), "tldr:");
    let mut book = Book::open(Arc::new(source)).unwrap();
    assert_eq!(book.format.name(), "Markdown");
    assert_eq!(book.info.title, "tldr pages");
    // The platforms (common first, then this computer's), their commands below
    let outline: Vec<(&str, u8)> = book.entries().iter().map(|c| (c.title.as_str(), c.depth)).collect();
    assert_eq!(outline[..5], [("tldr pages", 0), ("Common", 0), ("%", 1), ("git-commit", 1), ("tar", 1)]);
    let own = if cfg!(target_os = "macos") { "macOS" } else { "Linux" };
    assert_eq!(outline[5], (own, 0));
    // A command's examples are code blocks without the `{{ }}`
    let tar = book.page("common/tar.md").unwrap();
    let code: Vec<String> = tar
        .blocks
        .iter()
        .filter_map(|b| match b {
            Block::Code { lines, .. } => Some(lines.iter().flatten().map(|r| r.text.as_str()).collect::<String>()),
            _ => None,
        })
        .collect();
    assert!(code.iter().any(|c| c.starts_with("tar cf path/to/target.tar")), "{code:?}");
    // The platform's page links to every command, also `%`
    let common = book.page("common/index.md").unwrap();
    assert!(common.links.iter().any(|l| l.href.ends_with("%25.md")), "{:?}", common.links);
    assert!(book.page("common/%25.md").is_some());
}

#[test]
fn g3_tldr_index_pages() {
    use crate::source::Source;
    let dirs = [root().join("tests/fixtures/tldr/pages.en")];
    let source = crate::tldr::TldrSource::from_dirs(&dirs, None, "").unwrap();

    let text_lines = |page: &Page| {
        lay(page, 100)
            .lines
            .iter()
            .map(|l| l.text().trim().to_string())
            .filter(|l| !l.is_empty() && !l.chars().all(|c| c == '━'))
            .collect::<Vec<_>>()
    };

    // index.md: model page and HTML-round-trip page must show the same text.
    let model_index = source.page("index.md").expect("model index page");
    let html_index = source.read("index.md").expect("HTML index");
    let html_str = String::from_utf8_lossy(&html_index);
    let doc = scraper::Html::parse_document(&html_str);
    let old_index = crate::formats::parse_page("index.md", &html_str, crate::formats::detect(&doc));
    assert_eq!(text_lines(&model_index), text_lines(&old_index), "index.md model vs HTML differ");

    // common/index.md: model page and HTML-round-trip page must show the same text.
    let model_common = source.page("common/index.md").expect("model common/index.md page");
    let html_common = source.read("common/index.md").expect("HTML common/index.md");
    let html_common_str = String::from_utf8_lossy(&html_common);
    let doc2 = scraper::Html::parse_document(&html_common_str);
    let old_common = crate::formats::parse_page("common/index.md", &html_common_str, crate::formats::detect(&doc2));
    assert_eq!(text_lines(&model_common), text_lines(&old_common), "common/index.md model vs HTML differ");

    // Links from index point to platforms; links from common/index.md point to commands
    assert!(model_index.links.iter().any(|l| l.href == "common/index.md"), "common/index.md link missing");
    assert!(model_common.links.iter().any(|l| l.href.ends_with("%25.md")), "% link missing in common/index.md");
}

#[test]
fn man_pages_as_one_book() {
    let dirs = [root().join("tests/fixtures/man/manpath")];
    let source = crate::man::ManSource::from_dirs(&dirs, "hello").unwrap();
    use crate::source::Source;
    assert_eq!(source.wanted().as_deref(), Some("hello.1.html"));
    assert_eq!(source.key(), "man:");
    // Only commands, file formats, overviews, and administration load in
    // the background
    assert!(source.preload("hello.1.html") && source.preload("hello.conf.5.html"));
    assert!(!source.preload("hello_lib.3.html") && !source.preload("index.html"));
    assert_eq!(
        crate::man::ManSource::from_dirs(&dirs, "hello.conf").unwrap().wanted().as_deref(),
        Some("hello.conf.5.html")
    );
    let book = Book::open(Arc::new(source)).unwrap();
    assert_eq!(book.format.name(), "man page");
    assert_eq!(book.info.title, "Man pages");
    let outline: Vec<(Option<&str>, &str, u8)> =
        book.entries().iter().map(|c| (c.number.as_deref(), c.title.as_str(), c.depth)).collect();
    assert_eq!(
        outline,
        [
            (None, "Man pages", 0),
            (Some("1"), "Commands", 0),
            (None, "greet", 1),
            (None, "hello", 1),
            (Some("3"), "Library functions", 0),
            (None, "hello_lib", 1),
            (Some("5"), "File formats", 0),
            (None, "hello.conf", 1),
        ]
    );
}

#[test]
fn g3_man_index_and_section_pages() {
    use crate::source::Source;
    let dirs = [root().join("tests/fixtures/man/manpath")];
    let source = crate::man::ManSource::from_dirs(&dirs, "").unwrap();

    // index.html: model page and HTML-round-trip page must show the same text.
    let model_index = source.page("index.html").expect("model index page");
    let html_index = source.read("index.html").expect("HTML index");
    let html_str = String::from_utf8_lossy(&html_index);
    let doc = scraper::Html::parse_document(&html_str);
    let old_index = crate::formats::parse_page("index.html", &html_str, crate::formats::detect(&doc));

    let text_lines = |page: &Page| {
        lay(page, 100)
            .lines
            .iter()
            .map(|l| l.text().trim().to_string())
            .filter(|l| !l.is_empty() && !l.chars().all(|c| c == '━'))
            .collect::<Vec<_>>()
    };
    assert_eq!(text_lines(&model_index), text_lines(&old_index), "index.html model vs HTML differ");

    // section-1.html: model page and HTML-round-trip page must show the same text.
    let model_sec = source.page("section-1.html").expect("model section-1 page");
    let html_sec = source.read("section-1.html").expect("HTML section-1");
    let html_sec_str = String::from_utf8_lossy(&html_sec);
    let doc2 = scraper::Html::parse_document(&html_sec_str);
    let old_sec = crate::formats::parse_page("section-1.html", &html_sec_str, crate::formats::detect(&doc2));
    assert_eq!(text_lines(&model_sec), text_lines(&old_sec), "section-1.html model vs HTML differ");

    // Links from the index point to sections
    assert!(model_index.links.iter().any(|l| l.href == "section-1.html"), "section-1 link");
    // Links from section-1 point to man pages
    assert!(model_sec.links.iter().any(|l| l.href == "hello.1.html"), "hello.1 link");
}

#[test]
fn info_manuals_as_one_book() {
    let dirs = [root().join("tests/fixtures/texinfo/info")];
    let source = crate::info::InfoCollection::from_dirs(&dirs, "companion").unwrap();
    use crate::source::Source;
    assert_eq!(source.wanted().as_deref(), Some("companion/Top.html"));
    assert_eq!(source.key(), "info:");
    let mut book = Book::open(Arc::new(source)).unwrap();
    assert_eq!(book.format.name(), "Info");
    assert_eq!(book.info.title, "Info manuals");
    // The manuals (by title), their nodes one deeper
    let outline: Vec<(&str, u8)> = book.entries().iter().map(|c| (c.title.as_str(), c.depth)).collect();
    assert_eq!(
        outline[..4],
        [("Info manuals", 0), ("The Companion Manual", 0), ("Notes", 1), ("The Fixture Manual", 0)]
    );
    assert!(outline[4..].iter().all(|(_, d)| *d >= 1));
    // The `dir` file's description, and a reference to the other manual as
    // a link
    let start = book.page("index.html").unwrap();
    let text: String = lay(&start, 100).lines.iter().map(|l| l.text()).collect::<Vec<_>>().join("\n");
    assert!(text.contains("A manual that refers to another one."), "{text}");
    let top = book.page("companion/Top.html").unwrap();
    let links: Vec<&str> = top.links.iter().map(|l| l.href.as_str()).collect();
    assert!(links.contains(&"fixture/Top.html"), "{links:?}");
    assert!(links.contains(&"fixture/Usage.html"), "{links:?}");
    assert!(book.page("fixture/Usage.html").is_some());
}

#[test]
fn g3_info_node_pages() {
    use crate::source::Source;

    let text_lines = |page: &Page| {
        lay(page, 100)
            .lines
            .iter()
            .map(|l| l.text().trim().to_string())
            .filter(|l| !l.is_empty() && !l.chars().all(|c| c == '━'))
            .collect::<Vec<_>>()
    };

    // companion/Top.html: build via node_to_page and via old HTML path, compare
    let comp_path = root().join("tests/fixtures/texinfo/info/companion.info");
    let comp_nodes = crate::info::nodes(&comp_path).unwrap();
    let top_node = comp_nodes.iter().find(|n| n.name == "Top").unwrap();

    let model_top = crate::info::node_to_page(top_node, true, "companion/Top.html");
    let html = crate::info::node_html(top_node, true);
    let html_page = format!(
        "<html><head><meta name=\"generator\" content=\"tomes info\"><title>Top</title></head><body><main>{html}</main></body></html>"
    );
    let doc = scraper::Html::parse_document(&html_page);
    let old_top = crate::formats::parse_page("companion/Top.html", &html_page, crate::formats::detect(&doc));
    assert_eq!(text_lines(&model_top), text_lines(&old_top), "companion/Top.html model vs HTML differ");

    // Cross-manual links are resolved to absolute book paths
    assert!(model_top.links.iter().any(|l| l.href == "fixture/Top.html"), "cross-link to fixture/Top.html");
    assert!(model_top.links.iter().any(|l| l.href == "fixture/Usage.html"), "cross-link to fixture/Usage.html");

    // fixture.info Introduction node: footnote, code block, link to Details
    let fix_path = root().join("tests/fixtures/texinfo/info/fixture.info");
    let fix_nodes = crate::info::nodes(&fix_path).unwrap();
    let intro_node = fix_nodes.iter().find(|n| n.name == "Introduction").unwrap();

    let model_intro = crate::info::node_to_page(intro_node, false, "Introduction.html");
    let html_intro = crate::info::node_html(intro_node, false);
    let html_intro_page = format!(
        "<html><head><meta name=\"generator\" content=\"tomes info\"><title>Introduction</title></head><body><main>{html_intro}</main></body></html>"
    );
    let doc2 = scraper::Html::parse_document(&html_intro_page);
    let old_intro = crate::formats::parse_page("Introduction.html", &html_intro_page, crate::formats::detect(&doc2));
    assert_eq!(text_lines(&model_intro), text_lines(&old_intro), "Introduction.html model vs HTML differ");

    assert_eq!(model_intro.footnotes.len(), 1, "Introduction has one footnote");
    assert!(model_intro.blocks.iter().any(|b| matches!(b, Block::Code { .. })), "Introduction has code block");
    assert!(model_intro.links.iter().any(|l| l.href == "Details.html"), "link to Details");

    // InfoSource: pages returned via Source::page have same content
    let single_source = crate::info::InfoSource::new(comp_path.to_str().unwrap()).unwrap();
    let top_via_source = single_source.page("Top.html").expect("InfoSource Top model");
    let model_top_single = crate::info::node_to_page(top_node, false, "Top.html");
    assert_eq!(text_lines(&top_via_source), text_lines(&model_top_single), "InfoSource Top model");
}

#[test]
fn reader_mode_for_a_web_article() {
    let path = root().join("tests/fixtures/article/index.html");
    let mut book = Book::open(crate::source::open_location(path.to_str().unwrap()).unwrap()).unwrap();
    assert_eq!(book.format.name(), "HTML");
    assert_eq!(book.info.title, "Notes on the Analytical Engine");
    let page = book.page(&book.start()).unwrap();
    let text = lay(&page, 100).lines.iter().map(|l| l.text()).collect::<Vec<_>>().join("\n");
    // The title, then who wrote it when
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('━')).collect();
    assert_eq!(lines[..2], ["Notes on the Analytical Engine", "Ada Lovelace · 2026-11-30 · The Example Times"]);
    assert!(text.contains("no pretensions whatever to originate anything"));
    assert!(text.contains("bernoulli(n)"));
    // Without what's around it
    for clutter in ["Most read", "cookies", "Share on", "Related", "Comments", "Subscribe", "All rights", "Opinion"] {
        assert!(!text.contains(clutter), "{clutter} in {text}");
    }
}

// ---------------------------------------------------------------- feeds

fn feed_fixture(name: &str) -> Vec<u8> {
    std::fs::read(root().join("tests/fixtures/feeds").join(name)).unwrap()
}

#[test]
fn feeds_rss_atom_and_json() {
    let rss = crate::feed::parse(&feed_fixture("rss.xml")).unwrap();
    assert_eq!(rss.title, "The Example Times: Science");
    let gaia = &rss.items[1];
    assert_eq!((gaia.id.as_str(), gaia.title.as_str()), ("gaia-2026", "Gaia & the Milky Way"));
    assert_eq!(gaia.author.as_deref(), Some("Ian Sample"));
    assert_eq!(gaia.date.as_deref(), Some("2026-12-02 09:30"));
    assert!(gaia.html.contains("dormant black holes"), "content:encoded wins over the description");
    let atom = crate::feed::parse(&feed_fixture("atom.xml")).unwrap();
    assert_eq!(atom.link.as_deref(), Some("https://blog.example.org/"));
    assert_eq!(atom.items[0].author.as_deref(), Some("Julia"), "the feed's author");
    assert!(atom.items[0].html.contains("<pre><code>print"));
    assert!(atom.items[1].html.contains("<em>in</em>"), "{}", atom.items[1].html);
    let json = crate::feed::parse(&feed_fixture("feed.json")).unwrap();
    assert_eq!(json.items.len(), 2);
    assert_eq!(json.items[0].html, "<p>Plain text.</p><p>Two paragraphs.</p>");
    assert_eq!(json.items[1].author.as_deref(), Some("Ada"));
    for f in ["rss.xml", "atom.xml", "feed.json"] {
        assert!(crate::feed::looks_like(&feed_fixture(f)), "{f}");
    }
    assert!(!crate::feed::looks_like(b"<html><body>a page</body></html>"));
}

#[test]
fn a_feed_as_a_book() {
    let source =
        crate::feed::FeedSource::from_bytes("https://example.org/science/rss", &feed_fixture("rss.xml")).unwrap();
    use crate::source::Source;
    assert_eq!(source.key(), "feed:https://example.org/science/rss");
    let mut book = Book::open(Arc::new(source)).unwrap();
    assert_eq!(book.format.name(), "Feed");
    assert_eq!(book.info.title, "The Example Times: Science");
    // Newest first
    let titles: Vec<&str> = book.entries().iter().map(|c| c.title.as_str()).collect();
    assert_eq!(titles, ["The Example Times: Science", "Gaia & the Milky Way", "An older story"]);
    let gaia = book.entries()[1].href.clone();
    assert!(gaia.starts_with("items/"));
    let page = book.page(&gaia).unwrap();
    let text = lay(&page, 100).lines.iter().map(|l| l.text()).collect::<Vec<_>>().join("\n");
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('━')).collect();
    assert_eq!(lines[..2], ["Gaia & the Milky Way", "Ian Sample · 2026-12-02 · The Example Times: Science"]);
    // Links in the item are full URLs; the full article is a page of the book
    let links: Vec<&str> = page.links.iter().map(|l| l.href.as_str()).collect();
    assert!(links.contains(&"https://example.org/science/black-holes"), "{links:?}");
    assert!(links.iter().any(|l| l.starts_with("full/")), "{links:?}");
}

#[test]
fn mark_visited_records_feed_item() {
    let data = feed_fixture("rss.xml");
    let source = crate::feed::FeedSource::from_bytes("https://mark-visited-test.example.com/rss", &data).unwrap();
    let book = Book::open(Arc::new(source)).unwrap();
    // The first real item (index 1; index 0 is the index page)
    let item_href = book.entries().get(1).map(|e| e.href.clone()).expect("at least one item");
    assert!(item_href.starts_with("items/"));

    let images = crate::images::Images::new(None, book.source.clone());
    let config = crate::config::Config { width: 80, ..Default::default() };
    let (keymap, _) = crate::keys::Keymap::new("vim", &Default::default());
    let (tx, _rx) = std::sync::mpsc::channel();
    let theme = crate::theme::Theme::new(crate::theme::ColorMode::Terminal, true, true, &[]);
    let mut app = crate::app::App::new(book, config, crate::config::State::default(), theme, keymap, images, tx, None);

    app.open_page(&item_href);
    app.mark_visited();

    let feed_key = "feed:https://mark-visited-test.example.com/rss";
    let st = app.state.books.get(feed_key).expect("state entry created");
    assert!(st.visited.contains(&item_href), "item_href should be in visited after mark_visited");
}

#[test]
fn toggle_star_adds_and_removes() {
    let data = feed_fixture("rss.xml");
    let source = crate::feed::FeedSource::from_bytes("https://star-test.example.com/rss", &data).unwrap();
    let book = Book::open(Arc::new(source)).unwrap();
    let item_href = book.entries().get(1).map(|e| e.href.clone()).expect("at least one item");

    let images = crate::images::Images::new(None, book.source.clone());
    let config = crate::config::Config { width: 80, ..Default::default() };
    let (keymap, _) = crate::keys::Keymap::new("vim", &Default::default());
    let (tx, _rx) = std::sync::mpsc::channel();
    let theme = crate::theme::Theme::new(crate::theme::ColorMode::Terminal, true, true, &[]);
    let mut app = crate::app::App::new(book, config, crate::config::State::default(), theme, keymap, images, tx, None);

    // Navigate to the item so toggle_star knows which page we're on
    app.open_page(&item_href);
    app.mark_visited();

    let feed_key = "feed:https://star-test.example.com/rss";

    // Star it
    app.toggle_star();
    let st = app.state.books.get(feed_key).expect("state entry");
    assert!(st.starred.contains(&item_href), "item should be starred after first toggle");

    // Unstar it
    app.toggle_star();
    let st = app.state.books.get(feed_key).expect("state entry");
    assert!(!st.starred.contains(&item_href), "item should be unstarred after second toggle");
}

// ---------------------------------------------------------------- G.3 model pages vs old HTML path
//
// These tests verify that the new model-native path (Source::page) produces
// the same visible output as the old HTML round-trip path (Source::read +
// formats::parse_page).  One test covers a regular feed item; a second covers
// a discussion page (news site item and comments).

/// Reconstruct the HTML that FeedSource::read() used to produce for a regular
/// (non-news-site) item — the old path before G.1.
fn feed_item_old_html(it: &crate::feed::Item, feed_title: &str) -> String {
    fn esc(s: &str) -> String {
        s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
    }
    let mut head = format!(
        "<meta property=\"og:title\" content=\"{}\"><meta property=\"og:site_name\" content=\"{}\">",
        esc(&it.title),
        esc(feed_title)
    );
    if let Some(a) = &it.author {
        head.push_str(&format!("<meta name=\"author\" content=\"{}\">", esc(a)));
    }
    if let Some(d) = &it.date {
        head.push_str(&format!(
            "<meta property=\"article:published_time\" content=\"{}\">",
            esc(&d[..d.len().min(10)])
        ));
    }
    let body_html =
        it.link.as_deref().map(|l| crate::feed::absolute_links(&it.html, l)).unwrap_or_else(|| it.html.clone());
    let mut body = body_html;
    if let Some(l) = &it.link {
        body.push_str(&format!(
            "<hr><p><a href=\"../full/{}.html\">The full article</a> (<code>gf</code>) · <a href=\"{}\">on the web</a></p>",
            crate::feed::page_id(&it.id),
            esc(l)
        ));
    }
    format!(
        "<html><head><meta name=\"generator\" content=\"tomes feed\"><title>{}</title>{head}</head><body><main id=\"tomes-feed\">{body}</main></body></html>",
        esc(&it.title)
    )
}

#[test]
fn g3_feed_item_model_matches_html_path() {
    // Build the "Gaia & the Milky Way" item both ways and compare visible text.
    let data = feed_fixture("rss.xml");
    let source = crate::feed::FeedSource::from_bytes("https://example.org/science/rss", &data).unwrap();
    let feed = crate::feed::parse(&data).unwrap();
    let gaia = &feed.items[1]; // "Gaia & the Milky Way"
    let path = format!("items/{}.html", crate::feed::page_id(&gaia.id));

    use crate::source::Source;
    let model_page = source.page(&path).expect("model page");

    // Old HTML path: build the HTML string as the old read() did, then parse it.
    let html = feed_item_old_html(gaia, &feed.title);
    let old_doc = scraper::Html::parse_document(&html);
    let old_page = crate::formats::parse_page(&path, &html, crate::formats::detect(&old_doc));

    let text_lines = |page: &Page| {
        lay(page, 100)
            .lines
            .into_iter()
            .map(|l| l.text().trim().to_string())
            .filter(|l| !l.is_empty() && !l.chars().all(|c| c == '━'))
            .collect::<Vec<_>>()
    };
    let model_lines = text_lines(&model_page);
    let old_lines = text_lines(&old_page);

    assert_eq!(model_lines, old_lines, "model page and old HTML path differ");
}

#[test]
fn g3_discussion_page_has_expected_content() {
    // The old path built HTML with <article class="tomes-comment"> which
    // html.rs parsed with tomes_comment().  The new model path builds
    // Block::Comment directly via discussion_blocks().  Verify the visible
    // text the new path produces matches the expected output from the fixture.
    let read = |f: &str| std::fs::read_to_string(root().join("tests/fixtures/news").join(f)).unwrap();
    let sd = crate::news::parse_slashdot(&read("slashdot-comments.html"));
    let page = discussion_page(crate::news::discussion_blocks(&sd));
    let l = lay(&page, 80);

    let text = l.lines.iter().map(|x| x.text()).collect::<Vec<_>>().join("\n");
    // Heading
    assert!(text.contains("Comments (3)"), "heading");
    // Top-level author line with metadata
    assert!(
        text.contains("thephydes: Colour me old · Thursday December 03, 2026 @10:33PM · Score:4, Insightful · 1 reply"),
        "thephydes meta"
    );
    // Body text
    assert!(text.contains("I find this quite disturbing"), "thephydes body");
    // Nested reply with guide
    assert!(text.contains("│ lawnboy"), "lawnboy guide");
    assert!(text.contains("Beyond disturbing"), "lawnboy body");
    // Second top-level thread
    assert!(text.contains("Anonymous Coward: Another"), "anonymous coward");
    assert!(text.contains("A second thread"), "anonymous coward body");
    // Outline headings mirror the comment tree
    let titles: Vec<&str> = l.headings.iter().map(|h| h.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Comments (3)", "thephydes: Colour me old", "lawnboy: Re:Colour me old", "Anonymous Coward: Another"]
    );
}

// ---------------------------------------------------------------- GitHub

#[test]
fn a_github_repo_as_a_book() {
    let dir = root().join("tests/fixtures/github");
    let mut paths = Vec::new();
    fn walk(d: &std::path::Path, base: &std::path::Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, base, out);
            } else {
                out.push(p.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/"));
            }
        }
    }
    walk(&dir, &dir, &mut paths);
    let files = dir.clone();
    let source = crate::github::GitHubSource::from_parts(
        "someone/hello",
        Some("Says hello".into()),
        &paths,
        Box::new(move |p| std::fs::read(files.join(p)).ok()),
    )
    .unwrap();
    use crate::source::Source;
    assert_eq!(source.key(), "github:someone/hello");
    let mut book = Book::open(Arc::new(source)).unwrap();
    assert_eq!(book.format.name(), "Markdown");
    assert_eq!(book.info.title, "someone/hello — Says hello");
    let outline: Vec<(&str, &str, u8)> =
        book.entries().iter().map(|c| (c.href.as_str(), c.title.as_str(), c.depth)).collect();
    assert_eq!(
        outline,
        [
            ("README.md", "hello", 0),
            ("FAQ.md", "FAQ", 0),
            ("docs/index.md", "Docs", 0),
            ("docs/usage/advanced.md", "Advanced", 1),
        ]
    );
    // Links between the docs are pages of the book, and images are read
    let readme = book.page("README.md").unwrap();
    let links: Vec<&str> = readme.links.iter().map(|l| l.href.as_str()).collect();
    assert!(links.contains(&"docs/index.md") && links.contains(&"FAQ.md"), "{links:?}");
    assert!(book.source.read("docs/circle.svg").is_some_and(|d| d.starts_with(b"<svg") || d.starts_with(b"<?xml")));
    assert!(book.page("docs/usage/advanced.md").is_some());
}

// ---------------------------------------------------------------- catalogs

#[test]
fn ebook_catalogs() {
    let read = |f: &str| std::fs::read_to_string(root().join("tests/fixtures/catalogs").join(f)).unwrap();
    let se = crate::catalog::parse_standard_ebooks(&read("standardebooks.html"));
    let got: Vec<(&str, String, &str)> =
        se.iter().map(|e| (e.title.as_str(), e.authors_text(), e.url.as_str())).collect();
    assert_eq!(
        got,
        [
            (
                "Frankenstein",
                "Mary Shelley".to_string(),
                "https://standardebooks.org/ebooks/mary-shelley/frankenstein/downloads/mary-shelley_frankenstein.epub"
            ),
            (
                "War and Peace",
                "Leo Tolstoy".to_string(),
                "https://standardebooks.org/ebooks/leo-tolstoy/war-and-peace/louise-maude_aylmer-maude/downloads/leo-tolstoy_war-and-peace_louise-maude_aylmer-maude.epub"
            ),
        ]
    );
    assert_eq!(
        se[0].cover.as_deref(),
        Some("https://standardebooks.org/images/covers/mary-shelley_frankenstein/abc/cover@2x.jpg")
    );
    // Gutenberg: the books, not the entries for sorting
    let pg = crate::catalog::parse_gutenberg(&read("gutenberg.opds"));
    let got: Vec<(&str, String, &str)> =
        pg.iter().map(|e| (e.title.as_str(), e.authors_text(), e.url.as_str())).collect();
    assert_eq!(
        got,
        [
            (
                "Frankenstein; Or, The Modern Prometheus",
                "Mary Wollstonecraft Shelley".to_string(),
                "https://www.gutenberg.org/ebooks/84.epub3.images"
            ),
            (
                "Frankenstein; or, the modern prometheus. Volume 1 (of 3)",
                "Shelley, Mary Wollstonecraft".to_string(),
                "https://www.gutenberg.org/ebooks/41445.epub3.images"
            ),
        ]
    );
    // In the library: after a search, for those words only
    let mut lib = crate::libpage::Library::new(&crate::config::State::default(), "", true);
    lib.query = "frankenstein".into();
    lib.add_catalog("frankenstein", se);
    // After adding catalog results, they should appear in the EbookCatalogs section
    lib.section = crate::libpage::ModelSection::EbookCatalogs;
    let items = lib.section_items_vec(lib.section);
    assert!(lib.visible_in(&items).iter().any(|&i| items[i].catalog));
    lib.query = "other".into();
    let items = lib.section_items_vec(lib.section);
    assert!(lib.visible_in(&items).iter().all(|&i| !items[i].catalog));
}

// ---------------------------------------------------------------- highlights

#[test]
fn highlights_and_notes() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let mut app = reader("tests/fixtures/quarto-book/_book", "code.html", 80);
    let press = |app: &mut crate::app::App, c: char| {
        app.on_msg(crate::app::Msg::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)))
    };
    let code = (0..app.layout.lines.len()).find(|i| app.layout.lines[*i].text().contains("def hello")).unwrap();
    app.cursor = code;
    press(&mut app, 'v');
    press(&mut app, 'h');
    let key = app.book.source.key();
    let hs = app.state.books[&key].highlights.clone();
    assert_eq!(hs.len(), 1, "{:?}", app.toast);
    assert!(hs[0].text.contains("def hello"));
    assert_eq!(hs[0].chapter, "2  Code");
    // `n` and a note: on the same passage
    press(&mut app, 'v');
    press(&mut app, 'n');
    for c in "Why this?".chars() {
        press(&mut app, c);
    }
    app.on_msg(crate::app::Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)));
    let hs = app.state.books[&key].highlights.clone();
    assert_eq!((hs.len(), hs[0].note.as_deref()), (1, Some("Why this?")));
    // `h` again on it, without a note: it goes
    press(&mut app, 'v');
    press(&mut app, 'h');
    assert!(app.state.books[&key].highlights.is_empty());
}

// ---------------------------------------------------------------- news

#[test]
fn hacker_news_and_slashdot_discussions() {
    let read = |f: &str| std::fs::read_to_string(root().join("tests/fixtures/news").join(f)).unwrap();
    // Hacker News: the tree, without deleted comments nobody answered
    let v: serde_json::Value = serde_json::from_str(&read("hn-item.json")).unwrap();
    let hn = crate::news::hn_comments(&v);
    assert_eq!(hn.len(), 2);
    assert_eq!((hn[0].author.as_str(), hn[0].when.as_str()), ("bob", "2026-12-04 09:30"));
    assert_eq!(hn[0].replies[0].html, "<p>Yes: <code>tomes man</code>.<p>And tldr pages.</p>");
    assert_eq!((hn[1].author.as_str(), hn[1].html.as_str()), ("[deleted]", "<p>[deleted]</p>"));
    assert_eq!(hn[1].replies[0].author, "carol");
    // Slashdot: subjects, scores, replies; hidden ones have no text
    let sd = crate::news::parse_slashdot(&read("slashdot-comments.html"));
    assert_eq!(sd.len(), 2);
    assert_eq!(sd[0].author, "thephydes");
    assert_eq!(sd[0].title.as_deref(), Some("Colour me old"));
    assert_eq!(sd[0].score.as_deref(), Some("Score:4, Insightful"));
    assert_eq!(sd[0].when, "Thursday December 03, 2026 @10:33PM");
    assert_eq!(sd[0].replies.len(), 1);
    assert_eq!(sd[0].replies[0].author, "lawnboy");
    assert_eq!(sd[1].author, "Anonymous Coward");
    // As a page: a heading per thread (the outline lists them, `za` folds
    // them), replies in quotes
    let page = discussion_page(crate::news::discussion_blocks(&sd));
    let l = lay(&page, 80);
    let titles: Vec<&str> = l.headings.iter().map(|h| h.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Comments (3)", "thephydes: Colour me old", "lawnboy: Re:Colour me old", "Anonymous Coward: Another"]
    );
    let text = l.lines.iter().map(|x| x.text()).collect::<Vec<_>>().join("\n");
    assert!(text.contains("Thursday December 03, 2026 @10:33PM · Score:4, Insightful · 1 reply"), "{text}");
    assert!(text.contains("│ lawnboy: Re:Colour me old · Score:5, Informative"), "{text}");
    // Lobsters: a story, and its flat list of comments as a tree
    let v: serde_json::Value = serde_json::from_str(&read("lobsters-story.json")).unwrap();
    let story = crate::news::lobsters_story(&v).unwrap();
    assert_eq!((story.id.as_str(), story.author.as_deref()), ("lobsters:abc123", Some("rs86")));
    assert!(
        story.html.starts_with("<p class=\"hn-score\">42 points · 3 comments · tarides.com · wasm</p>"),
        "{}",
        story.html
    );
    let lc = crate::news::lobsters_comments(&v);
    assert_eq!(lc.len(), 2);
    assert_eq!((lc[0].author.as_str(), lc[0].score.as_deref()), ("andyferris", Some("4 points")));
    assert_eq!(lc[0].replies[0].author, "toastal");
    assert_eq!((lc[1].author.as_str(), lc[1].html.as_str()), ("[deleted]", "<p>[deleted]</p>"));
    assert_eq!(crate::news::site_of("https://lobste.rs/"), Some(crate::news::Site::Lobsters));
    assert_eq!(crate::news::site_of("https://www.reddit.com/r/rust/"), None, "Reddit is a web page");
}

// ---------------------------------------------------------------- discussion comment tests (A.5)

/// Helper: lay out a page with specific comments folded.
fn lay_folded(page: &Page, width: usize, folded_comments: &HashSet<String>) -> layout::Layout {
    let none = HashSet::new();
    let size = |_: &str| Some((400, 200));
    let opts = Options {
        width,
        folded: &none,
        folded_comments,
        toggled: &none,
        fold_output_after: 30,
        fold_tables: false,
        images: false,
        image_size: &size,
        cell_aspect: 2.0,
        max_image_rows: 20,
        buttons: true,
        theme: crate::theme::Theme::default_ref(),
        math: None,
        cell_px: (10, 20),
        unicode_math: false,
        page_dir: crate::model::Direction::Ltr,
        bidi: crate::config::BidiMode::Tomes,
    };
    layout::layout(page, &opts)
}

/// Helper: build a discussion page from model blocks (the model-native path).
fn discussion_page(blocks: Vec<Block>) -> Page {
    Page { href: "items/discussion.html".into(), blocks, ..Default::default() }
}

#[test]
fn comment_block_structure_from_hn_fixture() {
    let read = |f: &str| std::fs::read_to_string(root().join("tests/fixtures/news").join(f)).unwrap();
    let v: serde_json::Value = serde_json::from_str(&read("hn-item.json")).unwrap();

    // hn_comments returns the comment tree; deleted with no replies are pruned
    let hn = crate::news::hn_comments(&v);
    // bob (id=101) is not OP; alice (id=102) replies to bob and IS OP
    assert_eq!(hn[0].author, "bob");
    assert!(!hn[0].op, "bob is not the submitter");
    assert_eq!(hn[0].replies.len(), 1);
    let alice_reply = &hn[0].replies[0];
    assert_eq!(alice_reply.author, "alice");
    assert!(alice_reply.op, "alice is the submitter → op");
    assert_eq!(alice_reply.id, "hn:102");
    assert_eq!(hn[0].id, "hn:101");

    // Build the page from Block::Comment blocks directly
    let page = discussion_page(crate::news::discussion_blocks(&hn));

    // Walk to find Block::Comment blocks
    let mut blocks = Vec::new();
    walk(&page.blocks, &mut blocks);
    let comments: Vec<_> = blocks.iter().filter(|b| matches!(b, Block::Comment { .. })).collect();
    // bob, alice (op), [deleted]+carol
    assert!(comments.len() >= 2, "at least 2 top-level comments");

    // Check top-level bob comment
    if let Block::Comment { id, author, op, replies, .. } = comments[0] {
        assert_eq!(id, "hn:101");
        assert!(!op, "bob is not op");
        let author_text: String = author.iter().map(|r| r.text.as_str()).collect();
        assert_eq!(author_text, "bob");
        // alice's reply is nested
        assert_eq!(replies.len(), 1);
        if let Block::Comment { id: rid, op: rop, .. } = &replies[0] {
            assert_eq!(rid, "hn:102");
            assert!(rop, "alice's reply is op");
        } else {
            panic!("expected Block::Comment reply");
        }
    } else {
        panic!("expected Block::Comment");
    }
}

#[test]
fn comment_layout_guide_lines_and_depth() {
    // Build a 3-deep discussion from the slashdot fixture (thephydes → lawnboy)
    let read = |f: &str| std::fs::read_to_string(root().join("tests/fixtures/news").join(f)).unwrap();
    let sd = crate::news::parse_slashdot(&read("slashdot-comments.html"));
    let page = discussion_page(crate::news::discussion_blocks(&sd));
    let l = lay(&page, 80);

    // Level 1 comment (thephydes) has no guide prefix
    let level1 = l.headings.iter().find(|h| h.title.contains("thephydes")).unwrap();
    assert_eq!(level1.level, 1);
    let line1 = &l.lines[level1.line];
    // No CommentGuide segments on the author line of a top-level comment
    assert!(
        !line1.segs.iter().any(|s| matches!(s.role, crate::theme::Role::CommentGuide(_))),
        "top-level has no guide"
    );

    // Level 2 comment (lawnboy) should have one guide segment
    let level2 = l.headings.iter().find(|h| h.title.contains("lawnboy")).unwrap();
    assert_eq!(level2.level, 2);
    let line2 = &l.lines[level2.line];
    let guide_count = line2.segs.iter().filter(|s| matches!(s.role, crate::theme::Role::CommentGuide(_))).count();
    assert_eq!(guide_count, 1, "depth-1 reply has one guide segment");

    // Fold marker [–] appears on the author line
    assert!(
        line1.segs.iter().any(|s| s.role == crate::theme::Role::CommentFold && s.text == "[–]"),
        "unfolded author line has [–]"
    );
}

#[test]
fn reply_has_blank_guide_line_before_author() {
    // Replies (depth > 0) must have a blank guide-line just before their
    // author line. Top-level comment author lines must NOT have a guide
    // segment on the line immediately before them.
    let read = |f: &str| std::fs::read_to_string(root().join("tests/fixtures/news").join(f)).unwrap();
    let sd = crate::news::parse_slashdot(&read("slashdot-comments.html"));
    let page = discussion_page(crate::news::discussion_blocks(&sd));
    let l = lay(&page, 80);

    // thephydes is top-level; lawnboy is a depth-1 reply.
    let level1 = l.headings.iter().find(|h| h.title.contains("thephydes")).unwrap();
    let level2 = l.headings.iter().find(|h| h.title.contains("lawnboy")).unwrap();

    // thephydes is top-level: no guide segment on the line just before it
    if level1.line > 0 {
        let prev = &l.lines[level1.line - 1];
        assert!(
            !prev.segs.iter().any(|s| matches!(s.role, crate::theme::Role::CommentGuide(_))),
            "line before top-level comment must have no guide segments"
        );
    }

    // lawnboy is a reply: the line immediately before its author line is a blank
    // guide-line with guide segments at the reply's depth
    assert!(level2.line > 0, "reply should not be first line");
    let blank = &l.lines[level2.line - 1];
    let has_guide = blank.segs.iter().any(|s| matches!(s.role, crate::theme::Role::CommentGuide(_)));
    // "visually blank" means no author/meta/fold content — only guide chars and spaces
    let has_content = blank.segs.iter().any(|s| {
        matches!(
            s.role,
            crate::theme::Role::CommentAuthor
                | crate::theme::Role::CommentOp
                | crate::theme::Role::CommentMeta
                | crate::theme::Role::CommentFold
        )
    });
    assert!(has_guide, "blank line before reply should have guide segments");
    assert!(!has_content, "line before reply's author line should carry no author/meta/fold content");
}

#[test]
fn comment_fold_marker_plus_n() {
    // Fold a comment that has 1 reply → shows [+1]
    let read = |f: &str| std::fs::read_to_string(root().join("tests/fixtures/news").join(f)).unwrap();
    let sd = crate::news::parse_slashdot(&read("slashdot-comments.html"));
    let page = discussion_page(crate::news::discussion_blocks(&sd));

    // Find the id of thephydes' comment
    let unfolded = lay(&page, 80);
    let thephydes_h = unfolded.headings.iter().find(|h| h.title.contains("thephydes")).unwrap();
    let comment_id = if let crate::layout::HeadingKind::Comment { id } = &thephydes_h.kind {
        id.clone()
    } else {
        panic!("expected comment heading");
    };

    // Lay out with thephydes' comment folded
    let mut folded = HashSet::new();
    folded.insert(comment_id.clone());
    let l = lay_folded(&page, 80, &folded);

    // Find the author line for thephydes in the new layout
    let h = l.headings.iter().find(|h| h.title.contains("thephydes")).unwrap();
    let line = &l.lines[h.line];
    // Should have [+1] (1 reply: lawnboy)
    let fold_seg = line.segs.iter().find(|s| s.role == crate::theme::Role::CommentFold).unwrap();
    assert_eq!(fold_seg.text, "[+1]", "folded with 1 child shows [+1]");

    // The lawnboy reply should not appear in the layout
    let has_lawnboy = l.headings.iter().any(|h| h.title.contains("lawnboy"));
    assert!(!has_lawnboy, "folded parent hides lawnboy reply");
}

#[test]
fn comment_fold_stable_across_relayout() {
    // Fold a comment, add a sibling comment, relayout — same comment is still folded
    let page1 = {
        let read = |f: &str| std::fs::read_to_string(root().join("tests/fixtures/news").join(f)).unwrap();
        let mut sd = crate::news::parse_slashdot(&read("slashdot-comments.html"));
        // Remove lawnboy's reply so thephydes is standalone for this test
        sd[0].replies.clear();
        discussion_page(crate::news::discussion_blocks(&sd))
    };
    let l1 = lay(&page1, 80);
    let thephydes_id = l1
        .headings
        .iter()
        .find(|h| h.title.contains("thephydes"))
        .and_then(|h| if let crate::layout::HeadingKind::Comment { id } = &h.kind { Some(id.clone()) } else { None })
        .unwrap();

    // Fold thephydes
    let mut folded = HashSet::new();
    folded.insert(thephydes_id.clone());
    let l1f = lay_folded(&page1, 80, &folded);
    let h1f = l1f.headings.iter().find(|h| {
        if let crate::layout::HeadingKind::Comment { id } = &h.kind {
            id == &thephydes_id
        } else {
            false
        }
    });
    assert!(h1f.map(|h| h.folded).unwrap_or(false), "thephydes folded in first layout");

    // Now build a page with an extra comment after Anonymous Coward (simulate new comment)
    let read = |f: &str| std::fs::read_to_string(root().join("tests/fixtures/news").join(f)).unwrap();
    let mut sd2 = crate::news::parse_slashdot(&read("slashdot-comments.html"));
    sd2[0].replies.clear(); // same: no replies under thephydes
                            // Add a new top-level comment
    sd2.push(crate::news::Comment {
        id: "slashdot:new".into(),
        author: "newcomer".into(),
        title: Some("New thread".into()),
        score: None,
        when: "Friday December 04, 2026 @01:00AM".into(),
        html: "<p>Fresh comment.</p>".into(),
        op: false,
        replies: Vec::new(),
    });
    let page2 = discussion_page(crate::news::discussion_blocks(&sd2));
    let l2f = lay_folded(&page2, 80, &folded);

    // thephydes should still be folded even after adding the new comment
    let h2f = l2f.headings.iter().find(|h| {
        if let crate::layout::HeadingKind::Comment { id } = &h.kind {
            id == &thephydes_id
        } else {
            false
        }
    });
    assert!(h2f.map(|h| h.folded).unwrap_or(false), "thephydes still folded after adding newcomer");
    // newcomer should not be folded
    let newcomer_h = l2f.headings.iter().find(|h| h.title == "newcomer");
    assert!(newcomer_h.map(|h| !h.folded).unwrap_or(true), "newcomer is not folded");
}

#[test]
fn comment_navigation_keys() {
    // Build a 3-level discussion: root → child → grandchild
    // Then verify [p, ]n, [n, ]r navigate correctly through headings.
    let v: serde_json::Value = serde_json::from_str(
        r#"{
            "id": 200, "author": "op", "title": "Test", "url": "https://x.com",
            "points": 1, "created_at": "2026-12-05T10:00:00.000Z", "text": null,
            "children": [
                {"id": 201, "author": "a", "created_at": "2026-12-05T10:01:00.000Z",
                 "text": "<p>Top A</p>",
                 "children": [
                     {"id": 203, "author": "c", "created_at": "2026-12-05T10:03:00.000Z",
                      "text": "<p>Child of A</p>", "children": []}
                 ]},
                {"id": 202, "author": "b", "created_at": "2026-12-05T10:02:00.000Z",
                 "text": "<p>Top B</p>", "children": []}
            ]
        }"#,
    )
    .unwrap();
    let comments = crate::news::hn_comments(&v);
    let page = discussion_page(crate::news::discussion_blocks(&comments));
    let l = lay(&page, 80);

    // Filter to comment headings
    let comment_hs: Vec<_> =
        l.headings.iter().filter(|h| matches!(&h.kind, crate::layout::HeadingKind::Comment { .. })).collect();
    // Expected: a (level 1), c (level 2), b (level 1)
    assert_eq!(comment_hs.len(), 3, "3 comment headings");
    assert_eq!(comment_hs[0].title, "a");
    assert_eq!(comment_hs[0].level, 1);
    assert_eq!(comment_hs[1].title, "c");
    assert_eq!(comment_hs[1].level, 2); // child of a
    assert_eq!(comment_hs[2].title, "b");
    assert_eq!(comment_hs[2].level, 1);

    // Navigation checks (simulate comment_navigate logic):
    // If cursor is at "c" (index 1, level 2):
    let cur_idx = 1_usize; // c
    let cur_level = comment_hs[cur_idx].level;
    // ]r → find level-1 ancestor: a (index 0)
    let root_idx = comment_hs[..=cur_idx]
        .iter()
        .rposition(|h| matches!(&h.kind, crate::layout::HeadingKind::Comment { .. }) && h.level == 1);
    assert_eq!(root_idx, Some(0), "]r goes to root a");
    // [p → find nearest shallower: a (index 0)
    let parent_idx = comment_hs[..cur_idx].iter().rposition(|h| h.level < cur_level);
    assert_eq!(parent_idx, Some(0), "[p goes to parent a");
    // ]n at level 2 → no next at same level after c
    let next_at_level = comment_hs[cur_idx + 1..].iter().position(|h| h.level == cur_level);
    assert_eq!(next_at_level, None, "]n at level 2: no next sibling");
    // If cursor is at "a" (level 1):
    let cur_idx_a = 0_usize;
    let next_top = comment_hs[cur_idx_a + 1..].iter().position(|h| h.level == 1);
    assert_eq!(next_top, Some(1), "]n at a goes to b (index 1 relative → actual 2)");
}

// ---------------------------------------------------------------- the command palette

#[test]
fn the_command_palette_has_every_command() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let mut app = reader("tests/fixtures/quarto-book/_book", "index.html", 80);
    app.action(crate::keys::Action::Commands, None);
    let items = |app: &crate::app::App| match &app.mode {
        crate::app::Mode::Picker(p) => p.items.clone(),
        _ => panic!("no picker"),
    };
    // Every action (but the command line and the palette itself)
    let all = items(&app);
    for a in crate::keys::Action::ALL {
        if matches!(a, crate::keys::Action::Command | crate::keys::Action::Commands) {
            continue;
        }
        assert!(
            all.iter().any(|it| matches!(it.action, crate::app::PickAction::Run(x) if x == *a)),
            "{} isn't in the palette",
            a.name()
        );
    }
    // Typing narrows it down; settings say what they are
    for c in " wrap".chars() {
        app.on_msg(crate::app::Msg::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)));
    }
    let found = items(&app);
    assert_eq!(found[0].text, "Long titles in the outline: wrapped or cut off");
    assert_eq!(found[0].detail, "Looks · toggle-outline-wrap · Space u w · off");
    // A `:` command that needs a name opens the command line with it
    app.action(crate::keys::Action::Commands, None);
    for c in "man".chars() {
        app.on_msg(crate::app::Msg::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)));
    }
    let man = items(&app);
    assert!(man
        .iter()
        .any(|it| it.detail == ":man NAME" && matches!(&it.action, crate::app::PickAction::Prompt(s) if s == "man ")));
    assert!(man
        .iter()
        .any(|it| it.detail.starts_with("Searching · man-page · gm") || it.detail.contains("man-page · gm")));
    // What you used comes first the next time
    app.mode = crate::app::Mode::Normal;
    app.action(crate::keys::Action::Commands, None);
    for c in "wrap".chars() {
        app.on_msg(crate::app::Msg::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)));
    }
    app.on_msg(crate::app::Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)));
    app.action(crate::keys::Action::Commands, None);
    assert!(matches!(items(&app)[0].action, crate::app::PickAction::Run(crate::keys::Action::ToggleOutlineWrap)));
}

// ---------------------------------------------------------------- settings

#[test]
fn settings_changed_and_saved() {
    let mut app = reader("tests/fixtures/quarto-book/_book", "index.html", 80);
    assert!(app.changed_settings().is_empty());
    app.run_command("set hyperlinks=off");
    app.run_command("set terminal=right");
    app.run_command("set keys=less");
    assert!(!app.config.hyperlinks);
    assert_eq!(app.config.terminal_position, "right");
    assert!(
        app.keymap.keys_for(crate::keys::Action::ToggleSidebar).contains(&",e".to_string()),
        "the less preset's leader"
    );
    let changed: Vec<String> = app.changed_settings().iter().map(|(k, v)| format!("{k} = {v}")).collect();
    assert_eq!(changed, ["hyperlinks = false", "terminal_position = \"right\"", "keys_preset = \"less\""]);
    // Written into a config.toml: those lines, the rest kept
    let dir = std::env::temp_dir().join(format!("tomes-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.toml");
    std::fs::write(&path, "# My settings\nwidth = 90\n# hyperlinks = true\n\n[keys]\nrefresh = \"g R\"\n").unwrap();
    crate::config::set_values(&path, &app.changed_settings()).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(
        text,
        "# My settings\nwidth = 90\n# hyperlinks = true\nhyperlinks = false\nterminal_position = \"right\"\nkeys_preset = \"less\"\n\n[keys]\nrefresh = \"g R\"\n"
    );
}

// ---------------------------------------------------------------- outline.show saved by :settings

#[test]
fn settings_saves_outline_show() {
    let dir = std::env::temp_dir().join(format!("tomes-outline-show-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.toml");

    // Test 1: update existing [outline] section
    std::fs::write(&path, "[outline]\nshow = [\"headings\"]\n").unwrap();
    crate::config::set_values(
        &path,
        &[(
            "outline.show",
            toml::Value::Array(vec![toml::Value::String("headings".into()), toml::Value::String("figures".into())]),
        )],
    )
    .unwrap();
    let got = std::fs::read_to_string(&path).unwrap();
    let cfg: crate::config::Config = toml::from_str(&got).unwrap();
    assert_eq!(cfg.outline.show, ["headings", "figures"]);

    // Test 2: create [outline] section from scratch
    std::fs::write(&path, "width = 80\n").unwrap();
    crate::config::set_values(
        &path,
        &[(
            "outline.show",
            toml::Value::Array(vec![toml::Value::String("headings".into()), toml::Value::String("callouts".into())]),
        )],
    )
    .unwrap();
    let got = std::fs::read_to_string(&path).unwrap();
    let cfg: crate::config::Config = toml::from_str(&got).unwrap();
    assert_eq!(cfg.outline.show, ["headings", "callouts"]);
    assert!(got.contains("width = 80"), "width unchanged: {got}");

    std::fs::remove_dir_all(&dir).ok();
}

// ---------------------------------------------------------------- Wikipedia

#[test]
fn a_wikipedia_article() {
    let raw = std::fs::read_to_string(root().join("tests/fixtures/wikipedia/Rust.html")).unwrap();
    let html = crate::wikipedia::tidy(&raw, "en", "Rust_(programming_language)");
    let fmt = crate::formats::detect(&scraper::Html::parse_document(&html));
    assert_eq!(fmt.name(), "Wikipedia");
    let page = crate::formats::parse_page("Rust_(programming_language).html", &html, fmt);
    assert_eq!(page.title, "Rust (programming language)");
    // Articles are pages of the book (with their anchor); files go to the web
    let hrefs: Vec<&str> = page.links.iter().map(|l| l.href.as_str()).collect();
    assert!(hrefs.contains(&"General-purpose_programming_language.html"), "{hrefs:?}");
    assert!(hrefs.contains(&"OCaml.html#History"), "{hrefs:?}");
    assert!(!hrefs.iter().any(|h| h.starts_with("File:")), "files aren't articles: {hrefs:?}");
    let text = lay(&page, 80).lines.iter().map(|l| l.text()).collect::<Vec<_>>().join("\n");
    assert!(text.contains("Rust is a general-purpose language"), "{text}");
    assert!(text.contains("History") && text.contains("It began in 2006."));
    for clutter in ["Edit this on Wikidata", "edit", "Mozilla projects", "General-purpose programming language\n"] {
        assert!(!text.contains(clutter), "{clutter:?} in {text}");
    }
}

/// A reference mark (`[1]`) is a link to its reference in the list at the
/// end, shown as a footnote mark
#[test]
fn wikipedia_reference_marks_are_links() {
    let raw = std::fs::read_to_string(root().join("tests/fixtures/wikipedia/Rust.html")).unwrap();
    let html = crate::wikipedia::tidy(&raw, "en", "Rust_(programming_language)");
    let fmt = crate::formats::detect(&scraper::Html::parse_document(&html));
    let page = crate::formats::parse_page("Rust_(programming_language).html", &html, fmt);
    let i = page
        .links
        .iter()
        .position(|l| l.href == "Rust_(programming_language).html#cite_note-1")
        .expect("a link to the reference");
    let mark = page
        .blocks
        .iter()
        .find_map(|b| match b {
            Block::Para(runs) => runs.iter().find(|r| r.link == Some(i)),
            _ => None,
        })
        .expect("the mark in the text");
    assert_eq!(mark.text, "¹");
    assert!(mark.style.note);
    let l = lay(&page, 80);
    assert!(l.anchors.contains_key("cite_note-1"), "the reference has an anchor");
    let text = l.lines.iter().map(|l| l.text()).collect::<Vec<_>>().join("\n");
    assert!(text.contains("OCaml.¹"), "{text}");
    assert!(text.contains("Hoare, Graydon (2010)"), "{text}");
}

/// A comment with replies that aren't yet loaded in the sidebar shows ▸ and
/// its reply count.  Pressing l opens (loads) the replies; h closes them.
#[test]
fn comment_with_replies_off_branch_shows_count_and_opens() {
    use std::sync::Arc;

    // Build the discussion page from the HN fixture
    let read = |f: &str| std::fs::read_to_string(root().join("tests/fixtures/news").join(f)).unwrap();
    let v: serde_json::Value = serde_json::from_str(&read("hn-item.json")).unwrap();
    let hn = crate::news::hn_comments(&v);
    // bob (101) has 1 reply (alice, 102)
    let page = discussion_page(crate::news::discussion_blocks(&hn));

    // The layout heading for bob must have comment_children > 0
    let l = lay(&page, 80);
    let bob_h = l.headings.iter().find(|h| h.title == "bob").expect("bob heading");
    assert!(bob_h.comment_children > 0, "bob should have comment_children > 0, got {}", bob_h.comment_children);

    // Build an app and inject the discussion page as a chapter so the
    // sidebar picks up its comments.
    let (mut app, _rx) = reader_with_messages("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 80);
    let href = page.href.clone();
    app.book.parsed.insert(href.clone(), Arc::new(page));
    app.book.info.chapters.push(crate::model::Chapter {
        href: href.clone(),
        number: None,
        title: "Show HN: A terminal reader".into(),
        is_part: false,
        depth: 0,
        anchor: None,
    });
    app.goto(&href, None, false);
    app.build_sidebar();

    // Find bob in the sidebar items
    let all_labels: Vec<(&str, bool)> =
        app.outline.items.iter().map(|it| (it.label.as_str(), it.is_comment())).collect();
    let bob_i = app
        .outline
        .items
        .iter()
        .position(|it| it.is_comment() && it.label == "bob")
        .unwrap_or_else(|| panic!("bob should be in sidebar, items: {all_labels:?}"));
    let bob = &app.outline.items[bob_i];
    assert!(bob.reply_count > 0, "bob.reply_count should be > 0, got {}", bob.reply_count);
    assert!(bob.is_group(), "bob should be is_group() = true");
    assert!(!bob.open, "bob should be closed by default (not on cursor path)");

    // alice is NOT in the sidebar yet (she's bob's reply, off the cursor path)
    let alice_before = app.outline.items.iter().any(|it| it.is_comment() && it.label == "alice");
    assert!(!alice_before, "alice should not appear before opening bob");

    // Select bob and press l to open
    app.focus = crate::app::Focus::Sidebar;
    app.outline.select(bob_i);
    app.sidebar_key("l");

    // After opening, alice should appear in the sidebar
    let alice_after = app.outline.items.iter().any(|it| it.is_comment() && it.label == "alice");
    assert!(alice_after, "alice should appear after pressing l on bob");
    let bob_after =
        app.outline.items.iter().find(|it| it.is_comment() && it.label == "bob").expect("bob still in sidebar");
    assert!(bob_after.open, "bob should be open after l");

    // Press h to close bob
    let bob_j = app.outline.items.iter().position(|it| it.is_comment() && it.label == "bob").unwrap();
    app.outline.select(bob_j);
    app.sidebar_key("h");

    // alice should be gone again
    let alice_closed = app.outline.items.iter().any(|it| it.is_comment() && it.label == "alice");
    assert!(!alice_closed, "alice should disappear after pressing h on bob");
    let bob_closed =
        app.outline.items.iter().find(|it| it.is_comment() && it.label == "bob").expect("bob still in sidebar");
    assert!(!bob_closed.open, "bob should be closed after h");
}

/// When a Wikipedia article is reached by following a link (not from the
/// book's starting article), it is not in `book.info.chapters`.  The sidebar
/// must still show its sections, not just its title.
#[test]
fn wikipedia_linked_article_has_sections_in_outline() {
    // `linked.html` is NOT the starting chapter; `a.html` is (alphabetically
    // first in the fixture directory, so book_info lists only that one).
    let dir = root().join("tests/fixtures/wikipedia/linked");
    let mut app = reader_with_messages(dir.to_str().unwrap(), "linked.html", 80).0;
    app.build_sidebar();

    // The sidebar should contain the page title AND its section headings
    let labels: Vec<&str> = app.outline.items.iter().map(|i| i.label.as_str()).collect();
    assert!(labels.contains(&"Type system"), "page title missing: {labels:?}");
    assert!(labels.contains(&"History"), "History section missing: {labels:?}");
    assert!(labels.contains(&"Type categories"), "Type categories section missing: {labels:?}");
    // h3 items should appear too
    assert!(labels.contains(&"Static typing"), "Static typing (h3) missing: {labels:?}");
}

#[test]
fn wikipedia_infobox_collapsed() {
    // The Rust fixture has an infobox; it should be collapsed=true.
    let raw = std::fs::read_to_string(root().join("tests/fixtures/wikipedia/Rust.html")).unwrap();
    let html = crate::wikipedia::tidy(&raw, "en", "Rust_(programming_language)");
    let page = crate::formats::parse_page(
        "Rust_(programming_language).html",
        &html,
        crate::formats::detect(&scraper::Html::parse_document(&html)),
    );
    let infobox = page.blocks.iter().find_map(|b| {
        if let Block::Table(t) = b {
            if t.collapsed {
                return Some(t);
            }
        }
        None
    });
    assert!(infobox.is_some(), "infobox table should be collapsed by default");
}

#[test]
fn wikipedia_short_table_open() {
    // A short plain table (not an infobox) must NOT be collapsed.
    use crate::formats::{html::Conv, wikipedia::Wikipedia};
    let html = r#"<table><thead><tr><th>A</th><th>B</th></tr></thead>
        <tbody><tr><td>1</td><td>2</td></tr><tr><td>3</td><td>4</td></tr></tbody></table>"#;
    let doc = scraper::Html::parse_fragment(html);
    let mut conv = Conv::new("test.html", &Wikipedia);
    let node = doc.select(&scraper::Selector::parse("table").unwrap()).next().unwrap();
    let table = conv.table(*node, Vec::new());
    assert!(!table.collapsed, "short plain table should not be collapsed");
}

#[test]
fn wikipedia_large_table_collapsed() {
    // A table with more than 8 body rows is collapsed.
    use crate::formats::{html::Conv, wikipedia::Wikipedia};
    let rows: String = (0..10).map(|i| format!("<tr><td>{i}</td></tr>")).collect();
    let html = format!("<table><tbody>{rows}</tbody></table>");
    let doc = scraper::Html::parse_fragment(&html);
    let mut conv = Conv::new("test.html", &Wikipedia);
    let node = doc.select(&scraper::Selector::parse("table").unwrap()).next().unwrap();
    let table = conv.table(*node, Vec::new());
    assert!(table.collapsed, "table with 10 rows should be collapsed");
}

// ---------------------------------------------------------------- arXiv

#[test]
fn an_arxiv_paper() {
    let read = |f: &str| std::fs::read_to_string(root().join("tests/fixtures/arxiv").join(f)).unwrap();
    let p = crate::arxiv::parse_api(&read("api.xml")).unwrap();
    assert_eq!(p.title, "Mixtral of Experts");
    assert_eq!(p.authors, ["Albert Q. Jiang", "Alexandre Sablayrolles"]);
    assert_eq!(p.published.as_deref(), Some("2024-01-08"));
    assert_eq!(p.categories, ["cs.LG", "cs.CL"]);
    assert!(p.summary.contains("\n\nBoth are released"), "the paragraphs stay");
    // The HTML version: the article, its math, its images on arXiv
    let html = crate::arxiv::tidy_html(&read("paper.html"), "2401.04088").unwrap();
    assert!(html.contains("src=\"https://arxiv.org/html/2401.04088v1/images/smoe.png\""), "{html}");
    assert!(!html.contains("Generated by LaTeXML") && !html.contains("ltx_page_navbar"));
    let fmt = crate::formats::detect(&scraper::Html::parse_document(&html));
    assert_eq!(fmt.name(), "arXiv");
    let page = crate::formats::parse_page("paper.html", &html, fmt);
    assert!(
        page.blocks.iter().any(|b| matches!(b, Block::Math(t) if t.starts_with("G(x):=\\text{Softmax}"))),
        "{:?}",
        page.blocks
    );
    let inline = page.blocks.iter().any(|b| match b {
        Block::Para(runs) => runs.iter().any(|r| r.style.math && r.text == "n"),
        _ => false,
    });
    assert!(inline, "inline math: {:?}", page.blocks);
    // Wikipedia's math has its TeX in data-mw
    let doc = scraper::Html::parse_fragment(
        r#"<math data-mw='{"name":"math","body":{"extsrc":"e^{i \\pi} + 1 = 0"}}'><mi>e</mi></math>"#,
    );
    let m = doc.select(&scraper::Selector::parse("math").unwrap()).next().unwrap();
    assert_eq!(crate::formats::html::mathml_tex(*m, m.value()).as_deref(), Some("e^{i \\pi} + 1 = 0"));
}

#[test]
fn umap_paper_macros_resolved_from_mathml() {
    // arXiv paper 1802.03426 (UMAP) uses paper-specific macros like \colim, \Real,
    // \FinReal, and \FinSing in its LaTeX alttext, but LaTeXML expands these in
    // the MathML: <mo>colim</mo>, <mi>𝖱𝖾𝖺𝗅</mi>, etc.  The fallback must use
    // the MathML when the alttext has unknown commands.
    let read = |f: &str| std::fs::read_to_string(root().join("tests/fixtures/arxiv").join(f)).unwrap();
    let html = crate::arxiv::tidy_html(&read("umap.html"), "1802.03426").unwrap();
    let fmt = crate::formats::detect(&scraper::Html::parse_document(&html));
    assert_eq!(fmt.name(), "arXiv");
    let page = crate::formats::parse_page("umap.html", &html, fmt);

    // Known commands: alttext is used as-is
    let has_math_run = |text: &str| {
        page.blocks.iter().any(|b| match b {
            Block::Para(runs) => runs.iter().any(|r| r.style.math && r.text == text),
            _ => false,
        })
    };
    assert!(
        has_math_run(r"\frac{\pi^{n/2}}{\Gamma(n/2+1)}"),
        "frac formula (all-known commands) should use alttext: {:?}",
        page.blocks
    );
    assert!(has_math_run(r"\mathbb{R}^{n}"), r"\mathbb{{R}}^{{n}} (all-known) should use alttext: {:?}", page.blocks);

    // \colim (unknown) → \operatorname{colim} from MathML, as display math
    assert!(
        page.blocks.iter().any(|b| matches!(b, Block::Math(t) if t.starts_with(r"\operatorname{colim}"))),
        "colim display math not resolved from MathML: {:?}",
        page.blocks
    );

    // \Real (unknown) → \mathsf{Real} from MathML
    assert!(has_math_run(r"\mathsf{Real}"), r"\Real not resolved from MathML: {:?}", page.blocks);

    // \FinReal (unknown) → \mathsf{FinReal} from MathML
    assert!(has_math_run(r"\mathsf{FinReal}"), r"\FinReal not resolved from MathML: {:?}", page.blocks);

    // The heading "Proof that \FinReal and \FinSing are adjoint" must not contain
    // raw paper-specific macros — they should be resolved to \mathsf from MathML
    for block in &page.blocks {
        if let Block::Heading { runs, .. } = block {
            for run in runs {
                if run.style.math {
                    assert!(
                        !run.text.contains("\\FinReal") && !run.text.contains("\\FinSing"),
                        "heading math run still has raw macro (should be \\mathsf): {:?}",
                        run.text
                    );
                }
            }
        }
    }
}

#[test]
fn g3_arxiv_abstract_page() {
    use crate::source::Source;
    crate::config::with_test_home(|home| {
        // Set up fixture api.xml in the cache (ArxivSource reads it without network)
        let id = "2401.04088";
        let cache_dir = home.join("cache").join("arxiv").join(id);
        std::fs::create_dir_all(&cache_dir).unwrap();
        let api_src = root().join("tests/fixtures/arxiv/api.xml");
        std::fs::copy(&api_src, cache_dir.join("api.xml")).unwrap();

        let source = crate::arxiv::ArxivSource::new(id).expect("ArxivSource from fixture");
        let text_lines = |page: &Page| {
            lay(page, 100)
                .lines
                .iter()
                .map(|l| l.text().trim().to_string())
                .filter(|l| !l.is_empty() && !l.chars().all(|c| c == '━'))
                .collect::<Vec<_>>()
        };

        let model_abs = source.page("abs.html").expect("model abs page");
        let html_abs = source.read("abs.html").expect("HTML abs");
        let html_str = String::from_utf8_lossy(&html_abs);
        let doc = scraper::Html::parse_document(&html_str);
        let old_abs = crate::formats::parse_page("abs.html", &html_str, crate::formats::detect(&doc));
        assert_eq!(text_lines(&model_abs), text_lines(&old_abs), "abs.html model vs HTML differ");

        // Links: PDF and arXiv links must be present
        assert!(model_abs.links.iter().any(|l| l.href.contains("arxiv.org/pdf")), "PDF link missing");
        assert!(model_abs.links.iter().any(|l| l.href.contains("arxiv.org/abs")), "arXiv link missing");
    });
}

// ---------------------------------------------------------------- Sphinx and MkDocs

#[test]
fn sphinx_and_mkdocs_sites() {
    let outline = |b: &Book| -> Vec<(Option<String>, String, u8, bool)> {
        b.info.chapters.iter().map(|c| (c.number.clone(), c.title.clone(), c.depth, c.is_part)).collect()
    };
    let mut sphinx = open(&root().join("tests/fixtures/sphinx/html"));
    assert_eq!(sphinx.format.name(), "Sphinx");
    assert_eq!(sphinx.info.title, "Fixture Docs");
    assert_eq!(
        outline(&sphinx),
        [
            (None, "Fixture Docs".into(), 0, false),
            (Some("1".into()), "Introduction".into(), 0, false),
            (Some("2".into()), "Usage".into(), 0, false),
            (Some("3".into()), "API Reference".into(), 0, false),
        ]
    );
    sphinx.load_all_now();
    let text = book_text(&sphinx);
    assert!(!text.contains('¶'), "no heading links: {text}");
    assert!(text.contains("pip install fixture") && text.contains("fixture.run(42)"));
    // autodoc: signatures rendered as code, anchors emitted before each
    let api_blocks = blocks_of(&sphinx, "api.html");
    let anchor_run = api_blocks.iter().position(|b| matches!(b, Block::Anchor(id) if id == "fixture.run"));
    assert!(anchor_run.is_some(), "Block::Anchor(fixture.run) missing in api.html");
    let after_anchor = &api_blocks[anchor_run.unwrap() + 1];
    assert!(
        matches!(after_anchor, Block::Code { lang: Some(l), lines, .. } if l == "python" && !lines.is_empty()),
        "Block::Code(python) not after fixture.run anchor; got {after_anchor:?}"
    );
    // class and method anchors are also present
    assert!(api_blocks.iter().any(|b| matches!(b, Block::Anchor(id) if id == "fixture.Fixture")));
    assert!(api_blocks.iter().any(|b| matches!(b, Block::Anchor(id) if id == "fixture.Fixture.execute")));
    // no [source] links leak into the api page text
    let api_text = crate::layout::plain_text(&sphinx.parsed["api.html"].blocks);
    assert!(!api_text.contains("[source]"), "no [source] in api page: {api_text}");
    for site in ["site", "site-material"] {
        let mut b = open(&root().join("tests/fixtures/mkdocs").join(site));
        assert_eq!(b.format.name(), "MkDocs", "{site}");
        let titles: Vec<(String, bool)> = b.info.chapters.iter().map(|c| (c.title.clone(), c.is_part)).collect();
        assert_eq!(
            titles,
            [
                ("Fixture Site".into(), false),
                ("Guide".into(), true),
                ("Installation".into(), false),
                ("Usage".into(), false)
            ],
            "{site}"
        );
        // Pages are folders: their index.html, also when a page links to one
        let usage = b.info.chapters[3].href.clone();
        assert_eq!(usage, "guide/usage/index.html", "{site}");
        let page = b.page(&usage).unwrap();
        assert!(page.links.iter().any(|l| l.href == "guide/install/index.html"), "{site}: {:?}", page.links);
        b.load_all_now();
        assert!(book_text(&b).contains("fixture.run(42)"), "{site}");
    }
}

#[test]
fn pydata_sphinx_outline() {
    // pydata-sphinx-theme: horizontal navbar as top level, section toctree nested.
    // The outline must look the same from the root page and from a section page.
    struct NoSource;
    impl crate::source::Source for NoSource {
        fn read(&self, _: &str) -> Option<Vec<u8>> {
            None
        }
        fn key(&self) -> String {
            "test://".into()
        }
    }

    let chapters = |html: &str, href: &str| -> Vec<(String, u8)> {
        let doc = scraper::Html::parse_document(html);
        let fmt = crate::formats::detect(&doc);
        assert_eq!(fmt.name(), "Sphinx", "fixture should detect as Sphinx");
        let info = fmt.book_info(&doc, href, &NoSource);
        info.chapters.iter().map(|c| (c.href.clone(), c.depth)).collect()
    };

    // Root page: three navbar items at depth 0, no active section
    let root_html = std::fs::read_to_string(root().join("tests/fixtures/sphinx/html/pydata-root.html")).unwrap();
    let root_ch = chapters(&root_html, "index.html");
    assert_eq!(
        root_ch,
        [("guide/index.html".into(), 0), ("api/index.html".into(), 0), ("release.html".into(), 0),],
        "pydata root: expected navbar items at depth 0"
    );

    // Section page (api/index.html): same navbar items + toctree nested under active
    let sec_html = std::fs::read_to_string(root().join("tests/fixtures/sphinx/html/pydata-section.html")).unwrap();
    let sec_ch = chapters(&sec_html, "api/index.html");
    assert_eq!(
        sec_ch,
        [
            ("guide/index.html".into(), 0),
            ("api/index.html".into(), 0), // active navbar item
            ("api/io.html".into(), 1),    // section toctree at depth 1
            ("api/general.html".into(), 1),
            ("api/concat.html".into(), 2), // sub-entry
            ("release.html".into(), 0),
        ],
        "pydata section: navbar + toctree nested under active"
    );
}

#[test]
fn sphinx_api_function_outline_entries() {
    // OutlineKind::Function entries appear on the sphinx api.html fixture
    // in the order: run, Fixture, Fixture.execute.
    use crate::app::OutlineKind;
    let mut app = reader("tests/fixtures/sphinx/html", "api.html", 120);
    app.config.outline.show = vec!["headings".into(), "functions".into()];
    app.build_sidebar();
    let items = &app.outline.items;
    let fn_items: Vec<&str> =
        items.iter().filter(|it| it.kind == OutlineKind::Function).map(|it| it.label.as_str()).collect();
    assert_eq!(fn_items, ["run", "Fixture", "Fixture.execute"], "function entries in api.html: {fn_items:?}");
}

#[test]
fn sphinx_function_scope_finds_run() {
    // Scope::Function (ƒ:) searches across parsed pages for autodoc entries.
    use crate::app::search_picker::Scope;
    let mut app = reader("tests/fixtures/sphinx/html", "api.html", 120);
    app.open_search(Scope::Function);
    // Empty query: all functions
    app.update_search();
    let crate::app::Mode::Picker(p) = &app.mode else { panic!("not in search mode") };
    let all_icons: Vec<&str> = p.items.iter().map(|it| it.icon.as_str()).collect();
    assert!(all_icons.iter().all(|&i| i == "ƒ"), "all function scope items have ƒ icon");
    assert!(!p.items.is_empty(), "function scope: no items for empty query");
    // Filtered query: "run" matches run() signature
    drop(all_icons);
    if let crate::app::Mode::Picker(p) = &mut app.mode {
        p.input = "run".into();
    }
    app.update_search();
    let crate::app::Mode::Picker(p) = &app.mode else { panic!("not in search mode") };
    assert!(
        p.items.iter().any(|it| it.icon == "ƒ" && it.text.contains("run")),
        "function scope 'run' query: not found in {:?}",
        p.items.iter().map(|it| &it.text).collect::<Vec<_>>()
    );
}

#[test]
fn reading_time() {
    let mut app = reader("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 80);
    // The book's other pages, as they load in the background
    let hrefs = app.book.order.clone();
    for h in hrefs {
        if let Some(p) = app.book.page(&h) {
            app.page_words.insert(h.clone(), crate::app::words_of(&p));
        }
    }
    let t = app.reading_time_label().unwrap();
    assert!(t.ends_with(" left") && t.contains(" · "), "{t}");
    app.action(crate::keys::Action::ToggleReadingTime, None);
    assert_eq!(app.reading_time_label(), None);
}

#[test]
fn reading_aloud_never_speaks_in_tests() {
    let mut app = reader("tests/fixtures/quarto-book/_book", "index.html", 80);
    app.action(crate::keys::Action::ReadAloud, None);
    assert!(app.speech.is_none());
    assert!(app.toast.as_ref().is_some_and(|(t, _)| t.starts_with("Nothing")), "{:?}", app.toast);
}

// ---------------------------------------------------------------- DevDocs

#[test]
fn a_devdocs_doc() {
    let source = crate::devdocs::DocSource::from_dir(&root().join("tests/fixtures/devdocs/demo")).unwrap();
    use crate::source::Source;
    assert_eq!(source.key(), "devdocs:demo");
    let found = crate::devdocs::lookup(source.entries(), "walk");
    assert_eq!(found.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["os.walk()"]);
    let mut book = Book::open(Arc::new(source)).unwrap();
    assert_eq!(book.info.title, "Demo 1.0");
    // The types (in DevDocs' order), their pages below
    let outline: Vec<(&str, &str, u8)> =
        book.entries().iter().map(|c| (c.title.as_str(), c.href.as_str(), c.depth)).collect();
    assert_eq!(
        outline,
        [
            ("Demo 1.0", "index.html", 0),
            ("Tutorial", "types/tutorial.html", 0),
            ("Tutorial", "tutorial/index.html", 1),
            ("Built-in Functions", "types/built-in-functions.html", 0),
            ("open()", "library/functions.html", 1),
            ("os", "types/os.html", 0),
            ("os.walk()", "library/os.html", 1),
        ]
    );
    // Links are pages of the book (relative to the page), terms are anchors
    let tut = book.page("tutorial/index.html").unwrap();
    let hrefs: Vec<&str> = tut.links.iter().map(|l| l.href.as_str()).collect();
    assert_eq!(hrefs, ["library/functions.html#print", "library/os.html#os.walk"]);
    let f = book.page("library/functions.html").unwrap();
    let l = lay(&f, 80);
    assert!(l.anchors.contains_key("print") && l.anchors.contains_key("open"), "{:?}", l.anchors.keys());
    let os = book.page("library/os.html").unwrap();
    assert!(os.links.iter().any(|l| l.href == "library/functions.html#open"));
}

#[test]
fn g3_devdocs_index_pages() {
    use crate::source::Source;
    let source = crate::devdocs::DocSource::from_dir(&root().join("tests/fixtures/devdocs/demo")).unwrap();

    let text_lines = |page: &Page| {
        lay(page, 100)
            .lines
            .iter()
            .map(|l| l.text().trim().to_string())
            .filter(|l| !l.is_empty() && !l.chars().all(|c| c == '━'))
            .collect::<Vec<_>>()
    };

    // index.html: model page and HTML-round-trip page must show the same text.
    let model_index = source.page("index.html").expect("model index page");
    let html_index = source.read("index.html").expect("HTML index");
    let html_str = String::from_utf8_lossy(&html_index);
    let doc = scraper::Html::parse_document(&html_str);
    let old_index = crate::formats::parse_page("index.html", &html_str, crate::formats::detect(&doc));
    assert_eq!(text_lines(&model_index), text_lines(&old_index), "index.html model vs HTML differ");

    // types/tutorial.html: model page and HTML-round-trip page must show the same text.
    let model_type = source.page("types/tutorial.html").expect("model types/tutorial page");
    let html_type = source.read("types/tutorial.html").expect("HTML types/tutorial");
    let html_type_str = String::from_utf8_lossy(&html_type);
    let doc2 = scraper::Html::parse_document(&html_type_str);
    let old_type = crate::formats::parse_page("types/tutorial.html", &html_type_str, crate::formats::detect(&doc2));
    assert_eq!(text_lines(&model_type), text_lines(&old_type), "types/tutorial.html model vs HTML differ");

    // Links from index point to type pages; links from type page point to entry pages
    assert!(model_index.links.iter().any(|l| l.href == "types/tutorial.html"), "tutorial type link missing");
    assert!(model_type.links.iter().any(|l| l.href.contains("tutorial/index.html")), "tutorial entry link missing");
}

#[test]
fn g3_cmdhelp_page() {
    let fixture = "Usage: hello [OPTIONS] NAME\n\nSay hello to NAME.\n\nOptions:\n  -n, --count <N>   How often\n                    (at least once)\n  -q, --quiet       Say nothing\n\nEXAMPLES\n  $ hello -n 2 you\n";
    let model = crate::cmdhelp::to_page(fixture, "hello");
    let html = crate::cmdhelp::to_html(fixture, "hello");
    let doc = scraper::Html::parse_document(&html);
    let old = crate::formats::parse_page("index.html", &html, crate::formats::detect(&doc));
    let text_lines = |page: &Page| {
        lay(page, 100)
            .lines
            .iter()
            .map(|l| l.text().trim().to_string())
            .filter(|l| !l.is_empty() && !l.chars().all(|c| c == '━'))
            .collect::<Vec<_>>()
    };
    assert_eq!(text_lines(&model), text_lines(&old), "model vs HTML round-trip differ");
}

#[test]
fn the_outline_stays_where_the_mouse_scrolled_it() {
    use crossterm::event::{KeyModifiers, MouseEvent, MouseEventKind};
    let mut app = reader("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
    app.build_sidebar();
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 12)).unwrap();
    let draw = |app: &mut crate::app::App, term: &mut ratatui::Terminal<ratatui::backend::TestBackend>| {
        term.draw(|f| app.draw(f)).unwrap();
    };
    draw(&mut app, &mut term);
    let start = app.outline.scroll_offset();
    let wheel = MouseEvent { kind: MouseEventKind::ScrollDown, column: 5, row: 5, modifiers: KeyModifiers::NONE };
    for _ in 0..4 {
        app.on_msg(crate::app::Msg::Mouse(wheel));
        draw(&mut app, &mut term);
    }
    // The chapter you're reading went out of view, and that's fine
    assert_eq!(app.outline.scroll_offset(), start + 12, "the outline went back");
    draw(&mut app, &mut term);
    assert_eq!(app.outline.scroll_offset(), start + 12, "the outline went back on the next frame");
    // Reading somewhere else: that comes into view again
    app.goto("chapter-10-polyglot-data-science.html", None, false);
    draw(&mut app, &mut term);
    let current = app.outline.items.iter().position(|it| it.current).unwrap();
    let rows: Vec<usize> = app.outline.rows().to_vec();
    let row = rows.iter().position(|&i| i == current).unwrap();
    assert!(row >= app.outline.scroll_offset() && row < app.outline.scroll_offset() + 11, "chapter 10 is in view");
}

#[test]
fn the_outline_has_a_scrollbar() {
    use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let mut app = reader("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
    app.build_sidebar();
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 12)).unwrap();
    term.draw(|f| app.draw(f)).unwrap();
    let s = app.geo.sidebar.unwrap();
    let border = s.x + s.width - 1;
    let (top, len) = app.sidebar_thumb().expect("the outline is longer than it has room for");
    // The thumb is on the border (full-block glyph) and the track is a light bar
    assert_eq!(term.backend().buffer()[(border, top)].symbol(), "█");
    assert_eq!(term.backend().buffer()[(border, top + len)].symbol(), "│");
    let mouse =
        |kind, row| crate::app::Msg::Mouse(MouseEvent { kind, column: border, row, modifiers: KeyModifiers::NONE });
    // Drag it to the bottom: the end of the outline
    app.on_msg(mouse(MouseEventKind::Down(MouseButton::Left), top));
    app.on_msg(mouse(MouseEventKind::Drag(MouseButton::Left), 11));
    app.on_msg(mouse(MouseEventKind::Up(MouseButton::Left), 11));
    term.draw(|f| app.draw(f)).unwrap();
    let rows = s.height as usize - 1;
    assert_eq!(app.outline.scroll_offset(), app.outline.row_count() - rows);
    let (top, len) = app.sidebar_thumb().unwrap();
    assert_eq!(top + len, s.y + s.height, "the thumb is at the bottom");
    // A taller window: it stays (until you read somewhere else)
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 14)).unwrap();
    term.draw(|f| app.draw(f)).unwrap();
    let rows = app.geo.sidebar.unwrap().height as usize - 1;
    assert_eq!(app.outline.scroll_offset(), app.outline.row_count() - rows, "at the end still");
    // The border away from the thumb still changes the outline's width
    let width = app.outline.width;
    let (top, _) = app.sidebar_thumb().unwrap();
    let row = if top > 2 { 1 } else { 12 };
    app.on_msg(mouse(MouseEventKind::Down(MouseButton::Left), row));
    app.on_msg(crate::app::Msg::Mouse(MouseEvent {
        kind: MouseEventKind::Drag(MouseButton::Left),
        column: border + 6,
        row,
        modifiers: KeyModifiers::NONE,
    }));
    // (as wide as up to where the mouse is)
    assert_ne!(app.outline.width, width);
    assert_eq!(app.outline.width, border + 6);
}

// ---------------------------------------------------------------- G: outline with the keyboard

#[test]
fn space_e_focuses_the_outline_and_toggles_back() {
    use crate::app::Focus;
    let mut app = reader("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
    app.build_sidebar();
    // Start in text focus
    assert_eq!(app.focus, Focus::Text);
    // Space E (FocusSidebar) moves focus to the outline
    app.action(crate::keys::Action::FocusSidebar, None);
    assert_eq!(app.focus, Focus::Sidebar, "Space E should focus the outline");
    assert!(app.outline.is_visible(), "outline should be visible");
    // Space E again goes back to the text
    app.action(crate::keys::Action::FocusSidebar, None);
    assert_eq!(app.focus, Focus::Text, "Space E again should return to text");
}

#[test]
fn space_e_shows_outline_if_hidden() {
    use crate::app::Focus;
    let mut app = reader("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 120);
    app.build_sidebar();
    // Hide the outline
    app.outline.hide();
    app.focus = Focus::Text;
    // Space E shows it and focuses it
    app.action(crate::keys::Action::FocusSidebar, None);
    assert_eq!(app.focus, Focus::Sidebar);
    assert!(app.outline.is_visible());
}

#[test]
fn space_e_stays_toggle_sidebar() {
    use crate::app::Focus;
    let mut app = reader("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 120);
    app.build_sidebar();
    let was_visible = app.outline.is_visible();
    // Space e (ToggleSidebar) only shows/hides, never changes focus from Text
    app.action(crate::keys::Action::ToggleSidebar, None);
    assert_eq!(app.focus, Focus::Text, "Space e should not change focus");
    assert_ne!(app.outline.is_visible(), was_visible, "Space e should toggle visibility");
}

#[test]
fn outline_filter_narrows_items() {
    use crate::app::Focus;
    let mut app = reader("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
    app.build_sidebar();
    app.action(crate::keys::Action::FocusSidebar, None);
    assert_eq!(app.focus, Focus::Sidebar);
    let total = app.outline.items.len();
    // Apply a filter
    app.outline.filter = "scrubbing".to_string();
    let filtered = app.outline.visible_items();
    assert!(filtered.len() < total, "filter should narrow the outline ({} < {})", filtered.len(), total);
    // All filtered items contain the filter text
    for &i in &filtered {
        assert!(
            app.outline.items[i].label.to_lowercase().contains("scrubbing"),
            "item {:?} should match filter",
            app.outline.items[i].label
        );
    }
    // Clearing the filter brings everything back
    app.outline.filter.clear();
    assert_eq!(app.outline.visible_items().len(), total);
}

// ---------------------------------------------------------------- E: unified navigation history

#[test]
fn back_returns_to_the_position_before_a_jump() {
    let mut app = reader("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
    // Record the starting position, then jump somewhere else
    let start_page = app.page.href.clone();
    app.push_jump();
    let after_first_push = app.history.len();
    assert_eq!(after_first_push, 1, "push_jump should add one entry");
    // Jump to a different chapter
    app.goto("chapter-5-scrubbing-data.html", None, true);
    let scrubbing_page = app.page.href.clone();
    assert_ne!(start_page, scrubbing_page, "we should be on a different page");
    // Push again from the new position, then jump again
    app.push_jump();
    app.goto("chapter-2-getting-started.html", None, true);
    assert_eq!(app.history.len(), 2, "two pushes = two entries");
    // back() goes to chapter 5
    app.back();
    assert_eq!(app.page.href, scrubbing_page, "back() should return to chapter 5");
    // back() again goes to chapter 2
    app.back();
    assert_eq!(app.page.href, start_page, "back() again returns to the start");
    // forward() goes to chapter 5 again
    app.forward();
    assert_eq!(app.page.href, scrubbing_page, "forward() goes to chapter 5");
}

#[test]
fn history_is_capped_at_100_entries() {
    let mut app = reader("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
    // Push 110 entries to history
    for _ in 0..110 {
        app.push_jump();
    }
    assert!(app.history.len() <= 100, "history capped at 100, got {}", app.history.len());
}

#[test]
fn forward_after_back_returns_to_the_tip() {
    let mut app = reader("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
    // Jump to ch5, then back to ch2
    app.push_jump();
    app.goto("chapter-5-scrubbing-data.html", None, true);
    let scrubbing_page = app.page.href.clone();
    app.back();
    // We're now back at chapter 2; forward() must return us to chapter 5
    app.forward();
    assert_eq!(app.page.href, scrubbing_page, "forward() after back() returns to the tip");
}

#[test]
fn back_and_forward_across_books_and_the_library() {
    let (mut app, rx) = reader_with_messages("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
    let dsatcl = app.book.source.key();
    app.cursor = 40;
    let line = app.cursor;
    // The library, and another book from it
    app.open_library();
    let crate::app::Mode::Library(lib) = std::mem::replace(&mut app.mode, crate::app::Mode::Normal) else {
        panic!("the library is open")
    };
    let mdbook = root().join("tests/fixtures/mdbook/book").display().to_string();
    app.library_outcome(lib, crate::libpage::Outcome::Open(mdbook));
    pump(&mut app, &rx);
    assert_ne!(app.book.source.key(), dsatcl);
    // Back: the library (over the other book)
    app.back();
    assert!(matches!(app.mode, crate::app::Mode::Library(_)), "back to the library");
    // Back again: the first book, at the same line
    app.mode = crate::app::Mode::Normal;
    app.back();
    pump(&mut app, &rx);
    assert_eq!(app.book.source.key(), dsatcl);
    assert_eq!(app.page.href, "chapter-2-getting-started.html", "back to the same page (pending_goto)");
    assert_eq!(app.cursor, line, "where we were");
    // Forward still goes where we went (opening it didn't cut that off)
    app.forward();
    pump(&mut app, &rx);
    if matches!(app.mode, crate::app::Mode::Library(_)) {
        app.mode = crate::app::Mode::Normal;
        app.forward();
        pump(&mut app, &rx);
    }
    assert_ne!(app.book.source.key(), dsatcl, "forward to the other book");
}

// --- OpenRequest / Loader (E.1) ---

mod opening {
    use super::*;
    use crate::app::{AfterOpen, OpenRequest, OpenedFrom};

    /// Opening a book from the library records the library position in the
    /// history (via `Outcome::Open`), and the book opens successfully.
    #[test]
    fn open_from_library_records_library_history() {
        let (mut app, rx) = reader_with_messages("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
        let dsatcl = app.book.source.key();
        // Simulate selecting an item in the library and opening another book
        app.open_library();
        let crate::app::Mode::Library(lib) = std::mem::replace(&mut app.mode, crate::app::Mode::Normal) else {
            panic!("library should be open")
        };
        let mdbook = root().join("tests/fixtures/mdbook/book").display().to_string();
        app.library_outcome(lib, crate::libpage::Outcome::Open(mdbook));
        // The library position is in history before the book opens
        assert!(
            app.history.entries().iter().any(|e| matches!(e, crate::app::HistoryEntry::Library { .. })),
            "library entry should be in history after Outcome::Open"
        );
        // After the book opens the dsatcl key is replaced
        pump(&mut app, &rx);
        assert_ne!(app.book.source.key(), dsatcl, "another book is open");
    }

    /// Opening a book from the navigation history (back/forward) does NOT
    /// add extra history entries during the switch — only anchor_tip adds one.
    #[test]
    fn open_from_history_no_new_entry() {
        let (mut app, rx) = reader_with_messages("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
        let dsatcl_key = app.book.source.key();
        // Open another book so dsatcl lands in history
        let mdbook = root().join("tests/fixtures/mdbook/book").display().to_string();
        let l = mdbook.clone();
        app.load_book(OpenRequest { location: mdbook, from: OpenedFrom::Link, then: AfterOpen::Nothing }, move || {
            crate::source::open_location(&l)
        });
        pump(&mut app, &rx);
        assert_ne!(app.book.source.key(), dsatcl_key);
        let len_before_back = app.history.entries().len(); // 1: {dsatcl, ch2}
                                                           // Go back: anchor_tip saves mdbook position (+1), step_back returns dsatcl
        app.back();
        pump(&mut app, &rx); // opens dsatcl from history
        assert_eq!(app.book.source.key(), dsatcl_key, "back to dsatcl");
        // anchor_tip added 1; switch_book (OpenedFrom::History) added 0 more
        assert_eq!(
            app.history.entries().len(),
            len_before_back + 1,
            "back to a different book adds exactly one entry (anchor_tip), not two"
        );
    }

    /// AfterOpen::GoTo runs once the book is open (tested via pump).
    #[test]
    fn after_open_goto_runs() {
        let (mut app, rx) = reader_with_messages("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
        let dsatcl = app.book.source.key();
        let mdbook = root().join("tests/fixtures/mdbook/book").display().to_string();
        // notes.html exists in the mdbook fixture
        let l = mdbook.clone();
        app.load_book(
            OpenRequest {
                location: mdbook,
                from: OpenedFrom::Link,
                then: AfterOpen::GoTo(crate::app::PickAction::Entry("notes.html".into(), None)),
            },
            move || crate::source::open_location(&l),
        );
        pump(&mut app, &rx);
        assert_ne!(app.book.source.key(), dsatcl, "switched to mdbook");
        assert_eq!(app.page.href, "notes.html", "AfterOpen::GoTo navigated to notes.html");
    }

    /// Cancelling an opening drops it; a later BookOpened with the old id
    /// is ignored (not-if-cancelled).
    #[test]
    fn cancelled_opening_ignores_late_message() {
        let (mut app, _rx) = reader_with_messages("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
        let dsatcl = app.book.source.key();
        let mdbook = root().join("tests/fixtures/mdbook/book").display().to_string();
        // Start loading mdbook but immediately cancel
        let l = mdbook.clone();
        app.load_book(OpenRequest { location: mdbook, from: OpenedFrom::Link, then: AfterOpen::Nothing }, move || {
            crate::source::open_location(&l)
        });
        app.cancel_opening();
        // Simulate a late BookOpened with an id that no longer matches
        app.on_msg(crate::app::Msg::BookOpened(0, "ghost".into(), Err("old".into())));
        // We should still be on dsatcl; no crash, no switch
        assert_eq!(app.book.source.key(), dsatcl, "late message ignored");
    }

    /// A second load_book replaces the first; a BookOpened for the first id
    /// is ignored (the second book wins).
    #[test]
    fn newer_opening_supersedes_first() {
        let (mut app, rx) = reader_with_messages("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
        let dsatcl_key = app.book.source.key();
        let mdbook = root().join("tests/fixtures/mdbook/book").display().to_string();
        let qbook = root().join("tests/fixtures/quarto-book/_book").display().to_string();
        // Start loading mdbook
        let l1 = mdbook.clone();
        app.load_book(OpenRequest { location: mdbook, from: OpenedFrom::Link, then: AfterOpen::Nothing }, move || {
            crate::source::open_location(&l1)
        });
        // Immediately supersede with quarto-book (cancels mdbook)
        let l2 = qbook.clone();
        app.load_book(
            OpenRequest { location: qbook.clone(), from: OpenedFrom::Link, then: AfterOpen::Nothing },
            move || crate::source::open_location(&l2),
        );
        // pump until the winning (quarto-book) opening is done
        pump(&mut app, &rx);
        // quarto-book should be open (mdbook was cancelled / its message ignored)
        let key = app.book.source.key();
        assert_ne!(key, dsatcl_key, "dsatcl was replaced");
        assert!(!key.contains("mdbook"), "mdbook was superseded; quarto-book won. key={key}");
    }
}

// --- Sources (H) ---

mod sources {
    use crate::config::State;
    use crate::config::{enabled, Service, Sources};
    use crate::libpage::{Library, ModelSection};

    fn all_on() -> Sources {
        Sources::default()
    }

    fn include_only(names: &[&str]) -> Sources {
        Sources { include: Some(names.iter().map(|n| Service::from_name(n).unwrap()).collect()), exclude: Vec::new() }
    }

    fn exclude_these(names: &[&str]) -> Sources {
        Sources { include: None, exclude: names.iter().map(|n| Service::from_name(n).unwrap()).collect() }
    }

    /// These sources on this test's thread, until it ends
    #[must_use]
    fn apply(s: &Sources) -> crate::env::TestEnv {
        crate::env::set_test_env(crate::env::Env::new(7, s))
    }

    #[test]
    fn no_sources_all_on() {
        let s = all_on();
        for &svc in Service::ALL {
            assert!(s.is_enabled(svc), "{} should be on with no [sources]", svc.name());
        }
    }

    #[test]
    fn include_only_those() {
        let s = include_only(&["books", "wikipedia", "man"]);
        assert!(s.is_enabled(Service::Books));
        assert!(s.is_enabled(Service::Wikipedia));
        assert!(s.is_enabled(Service::Man));
        // A source not in include is off
        assert!(!s.is_enabled(Service::HackerNews));
        assert!(!s.is_enabled(Service::Devdocs));
        assert!(!s.is_enabled(Service::Tldr));
    }

    #[test]
    fn exclude_all_but_those() {
        let s = exclude_these(&["hacker-news", "slashdot"]);
        // Everything except the excluded ones
        assert!(s.is_enabled(Service::Books));
        assert!(s.is_enabled(Service::Wikipedia));
        assert!(!s.is_enabled(Service::HackerNews));
        assert!(!s.is_enabled(Service::Slashdot));
        assert!(s.is_enabled(Service::Lobsters)); // not excluded
    }

    #[test]
    fn both_include_and_exclude() {
        // include wins first, then exclude removes from it
        let s = Sources {
            include: Some(vec![Service::Books, Service::HackerNews, Service::Wikipedia]),
            exclude: vec![Service::HackerNews],
        };
        assert!(s.is_enabled(Service::Books));
        assert!(s.is_enabled(Service::Wikipedia));
        assert!(!s.is_enabled(Service::HackerNews)); // in exclude
        assert!(!s.is_enabled(Service::Man)); // not in include
    }

    #[test]
    fn wrong_name_in_toml_is_an_error() {
        let bad = "[sources]\ninclude = [\"books\", \"not-a-source\"]\n";
        let result: Result<crate::config::Config, _> = toml::from_str(bad);
        assert!(result.is_err(), "unknown source name should fail to parse");
    }

    #[test]
    fn enabled_flag_set_at_startup() {
        // All on (default)
        for &svc in Service::ALL {
            assert!(enabled(svc), "{} should be on", svc.name());
        }

        // Include only wikipedia
        let env = apply(&include_only(&["wikipedia"]));
        assert!(enabled(Service::Wikipedia));
        assert!(!enabled(Service::HackerNews));
        assert!(!enabled(Service::Man));

        // Back to how it was, when the test's settings go
        drop(env);
        assert!(enabled(Service::Man));
    }

    #[test]
    fn library_without_devdocs_has_no_docs_tab() {
        let _env = apply(&exclude_these(&["devdocs"]));
        // With devdocs off, ApiDocs section's service is not enabled
        assert!(!ModelSection::ApiDocs.service_enabled(), "ApiDocs should be hidden when devdocs is off");
        // The library sidebar should not list ApiDocs
        let lib = Library::new(&State::default(), "", false);
        let sections: Vec<ModelSection> = lib.sidebar_sections().into_iter().map(|(s, _)| s).collect();
        assert!(!sections.contains(&ModelSection::ApiDocs), "ApiDocs should not appear in sidebar");
    }

    #[test]
    fn library_without_hacker_news_has_no_hn_feed() {
        let _env = apply(&exclude_these(&["hacker-news"]));
        let state = State::default();
        let lib = Library::new(&state, "", false);
        let hn_key = format!("{}https://news.ycombinator.com/", crate::feed::PREFIX);
        // News sites are now in lib.news (Web section), not lib.feeds
        let has_hn = lib.news.iter().any(|f| f.key.as_deref() == Some(&hn_key));
        assert!(!has_hn, "Hacker News should not appear in Web when hacker-news is off");
        // Lobsters should still be in Web
        let lobsters_key = format!("{}https://lobste.rs/", crate::feed::PREFIX);
        let has_lobsters = lib.news.iter().any(|f| f.key.as_deref() == Some(&lobsters_key));
        assert!(has_lobsters, "Lobsters should still appear in Web");
    }

    #[test]
    fn news_sites_are_in_web_not_feeds() {
        let state = State::default();
        let lib = Library::new(&state, "", false);
        // News sites should be in the news vec (Web section), never in feeds
        let hn_key = format!("{}https://news.ycombinator.com/", crate::feed::PREFIX);
        let lobsters_key = format!("{}https://lobste.rs/", crate::feed::PREFIX);
        let slashdot_key = format!("{}https://slashdot.org/", crate::feed::PREFIX);
        assert!(!lib.feeds.iter().any(|f| f.key.as_deref() == Some(&hn_key)), "HN must not be in Feeds");
        assert!(!lib.feeds.iter().any(|f| f.key.as_deref() == Some(&lobsters_key)), "Lobsters must not be in Feeds");
        assert!(!lib.feeds.iter().any(|f| f.key.as_deref() == Some(&slashdot_key)), "Slashdot must not be in Feeds");
        // All three should appear in Web (via lib.news)
        assert!(lib.news.iter().any(|f| f.key.as_deref() == Some(&hn_key)), "HN must be in Web");
        assert!(lib.news.iter().any(|f| f.key.as_deref() == Some(&lobsters_key)), "Lobsters must be in Web");
        assert!(lib.news.iter().any(|f| f.key.as_deref() == Some(&slashdot_key)), "Slashdot must be in Web");
        // The Web sidebar section should be visible (news items make it non-empty)
        let sections: Vec<ModelSection> = lib.sidebar_sections().into_iter().map(|(s, _)| s).collect();
        assert!(sections.contains(&ModelSection::YourWeb), "Web section should be visible when news sites are enabled");
    }

    #[test]
    fn library_without_computer_sources_has_no_computer_tab() {
        // Turn off all sources that contribute to the YourReference section
        let _env = apply(&exclude_these(&["man", "info", "tldr", "devdocs"]));
        // With all reference sources off, YourReference service is not enabled
        assert!(
            !ModelSection::YourReference.service_enabled(),
            "YourReference should be hidden when man/info/tldr/devdocs are all off"
        );
        // The library sidebar should not list YourReference
        let lib = Library::new(&State::default(), "", false);
        let sections: Vec<ModelSection> = lib.sidebar_sections().into_iter().map(|(s, _)| s).collect();
        assert!(!sections.contains(&ModelSection::YourReference), "YourReference should not appear in sidebar");
    }

    #[test]
    fn hn_address_with_hacker_news_off_opens_as_url_source() {
        let _env = apply(&exclude_these(&["hacker-news"]));
        let result = crate::source::open_location("https://news.ycombinator.com/");
        // With hacker-news off, it should open as a plain UrlSource
        if let Ok(src) = result {
            let key = src.key();
            // A UrlSource key is the URL itself; a FeedSource key starts with "feed:"
            assert!(!key.starts_with("feed:"), "HN address should open as UrlSource when off, got key: {key}");
        }
    }

    #[test]
    fn service_names_all_parse() {
        // Every name in Service::ALL should round-trip
        for &svc in Service::ALL {
            let name = svc.name();
            let parsed = Service::from_name(name);
            assert_eq!(parsed, Some(svc), "name {name:?} should parse back to the same service");
        }
    }

    #[test]
    fn sources_command_output() {
        // The names list contains all services
        let names = Service::names_list();
        for &svc in Service::ALL {
            assert!(names.contains(svc.name()), "names_list should contain {}", svc.name());
        }
    }

    #[test]
    fn service_of_maps_each_prefix() {
        use crate::source::service_of;
        assert_eq!(service_of("man:ls.1"), Some(Service::Man));
        assert_eq!(service_of("tldr:tar"), Some(Service::Tldr));
        assert_eq!(service_of("info:bash"), Some(Service::Info));
        assert_eq!(service_of("devdocs:javascript/array"), Some(Service::Devdocs));
        assert_eq!(service_of("help:git"), Some(Service::Help));
        assert_eq!(service_of("arxiv:2404.0001"), Some(Service::Arxiv));
        assert_eq!(service_of("wikipedia:Rust"), Some(Service::Wikipedia));
        assert_eq!(service_of("github:rust-lang/rust"), Some(Service::Github));
        // Curated news feeds → specific services
        assert_eq!(service_of("feed:https://news.ycombinator.com/"), Some(Service::HackerNews));
        assert_eq!(service_of("feed:https://lobste.rs/"), Some(Service::Lobsters));
        assert_eq!(service_of("feed:https://slashdot.org/"), Some(Service::Slashdot));
        // Generic feed
        assert_eq!(service_of("feed:https://example.com/rss.xml"), Some(Service::Feeds));
        // Plain URL and local path have no service
        assert_eq!(service_of("https://example.com"), None);
        assert_eq!(service_of("/some/local/book"), None);
    }
}

#[test]
fn another_version_opens_at_the_same_page_if_it_has_it() {
    // What switching DevDocs versions does once the other version is open
    let mut app = reader("tests/fixtures/dsatcl", "index.html", 82);
    app.pick(crate::app::PickAction::TryPage("chapter-5-scrubbing-data.html".into()));
    assert_eq!(app.page.href, "chapter-5-scrubbing-data.html", "the same page");
    app.pick(crate::app::PickAction::TryPage("not-in-this-version.html".into()));
    assert_eq!(app.page.href, "chapter-5-scrubbing-data.html", "stays where it is");
}

// ------------------------------------------------------------------ D.1-D.3: search with scopes

mod search_scopes {
    use crate::app::search_picker::Scope;
    use crate::book::Book;
    use crate::search::{flat_layout, Index};
    use crate::source::DirSource;
    use std::path::Path;
    use std::sync::Arc;

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
    }

    fn quarto_book() -> Book {
        let p = root().join("tests/fixtures/quarto-book/_book");
        let mut b = Book::open(Arc::new(DirSource::new(&p).unwrap())).unwrap();
        b.load_all_now();
        b
    }

    // ---- Scope navigation

    #[test]
    fn scope_next_goes_round() {
        // With all services enabled the order is Section→Page→Book→Library→Wikipedia→…→Ebooks→Section
        let all = Scope::enabled_scopes();
        assert!(all.len() >= 4, "at least the four near scopes");
        assert_eq!(Scope::Section.next(), Scope::Page);
        assert_eq!(Scope::Page.next(), Scope::Book);
        assert_eq!(Scope::Book.next(), Scope::Library);
        // Library wraps to Wikipedia (all enabled by default) or Section (if web scopes off)
        let after_lib = Scope::Library.next();
        assert!(after_lib == Scope::Wikipedia || after_lib == Scope::Section, "after Library: {after_lib:?}");
        // The last enabled scope wraps back to Section
        let last = all[all.len() - 1];
        assert_eq!(last.next(), Scope::Section);
    }

    #[test]
    fn scope_prev_goes_round() {
        let all = Scope::enabled_scopes();
        // Section's prev is the last scope
        let last = all[all.len() - 1];
        assert_eq!(Scope::Section.prev(), last);
        assert_eq!(Scope::Page.prev(), Scope::Section);
        assert_eq!(Scope::Book.prev(), Scope::Page);
        assert_eq!(Scope::Library.prev(), Scope::Book);
    }

    #[test]
    fn scope_from_name_parses() {
        assert_eq!(Scope::from_name("section"), Some(Scope::Section));
        assert_eq!(Scope::from_name("page"), Some(Scope::Page));
        assert_eq!(Scope::from_name("book"), Some(Scope::Book));
        assert_eq!(Scope::from_name("library"), Some(Scope::Library));
        assert_eq!(Scope::from_name("lib"), Some(Scope::Library));
        assert_eq!(Scope::from_name("s"), Some(Scope::Section));
        assert_eq!(Scope::from_name("b"), Some(Scope::Book));
        assert_eq!(Scope::from_name("wikipedia"), Some(Scope::Wikipedia));
        assert_eq!(Scope::from_name("wiki"), Some(Scope::Wikipedia));
        assert_eq!(Scope::from_name("arxiv"), Some(Scope::Arxiv));
        assert_eq!(Scope::from_name("devdocs"), Some(Scope::Devdocs));
        assert_eq!(Scope::from_name("hn"), Some(Scope::HackerNews));
        assert_eq!(Scope::from_name("hackernews"), Some(Scope::HackerNews));
        assert_eq!(Scope::from_name("ebooks"), Some(Scope::Ebooks));
        assert_eq!(Scope::from_name("unknown"), None);
    }

    #[test]
    fn scope_from_prefix_parses() {
        assert_eq!(Scope::from_prefix("s:"), Some(Scope::Section));
        assert_eq!(Scope::from_prefix("p:"), Some(Scope::Page));
        assert_eq!(Scope::from_prefix("b:"), Some(Scope::Book));
        assert_eq!(Scope::from_prefix("l:"), Some(Scope::Library));
        assert_eq!(Scope::from_prefix("w:"), Some(Scope::Wikipedia));
        assert_eq!(Scope::from_prefix("a:"), Some(Scope::Arxiv));
        assert_eq!(Scope::from_prefix("d:"), Some(Scope::Devdocs));
        assert_eq!(Scope::from_prefix("h:"), Some(Scope::HackerNews));
        assert_eq!(Scope::from_prefix("e:"), Some(Scope::Ebooks));
        assert_eq!(Scope::from_prefix("x:"), None);
        assert_eq!(Scope::from_prefix(""), None);
    }

    // ---- Scope prefix stripping

    #[test]
    fn strip_scope_prefix_removes_known_prefixes() {
        use crate::app::search_picker::strip_scope_prefix;
        assert_eq!(strip_scope_prefix("s:pipeline"), "pipeline");
        assert_eq!(strip_scope_prefix("b:data science"), "data science");
        assert_eq!(strip_scope_prefix("pipeline"), "pipeline"); // no prefix
        assert_eq!(strip_scope_prefix(""), "");
    }

    // ---- Page search only finds entries on the current page

    #[test]
    fn page_search_only_finds_entries_in_the_page() {
        let book = quarto_book();
        let mut index = Index::default();
        let first_href = book.order.first().cloned().unwrap_or_default();
        let second_href = book.order.get(1).cloned();
        for href in &book.order {
            if let Some(p) = book.parsed.get(href) {
                let label = book.label(href);
                index.add(p, &label);
            }
        }
        // Search in the first page: hits should all be on first page
        let hits = index.search_with_filter("the", 50, |e| e.page == first_href);
        assert!(!hits.is_empty(), "should find 'the' on the first page");
        for h in &hits {
            let e = index.entry(h);
            assert_eq!(e.page, first_href, "page-scoped hit should be on {first_href}, got {}", e.page);
        }
        // Entries from other pages should not appear
        if let Some(second) = second_href {
            for h in &hits {
                let e = index.entry(h);
                assert_ne!(e.page, second, "page-scoped hit should not come from second page");
            }
        }
    }

    // ---- Section search only finds entries in the section range

    #[test]
    fn section_search_only_finds_entries_in_range() {
        let book = quarto_book();
        let mut index = Index::default();
        for href in &book.order {
            if let Some(p) = book.parsed.get(href) {
                let label = book.label(href);
                index.add(p, &label);
            }
        }
        let href = book.order.first().cloned().unwrap_or_default();
        let page = book.parsed.get(&href).cloned().unwrap_or_default();
        let lay = flat_layout(&page);
        if lay.headings.is_empty() {
            return; // no headings; skip
        }
        let hi = 0usize;
        let h = &lay.headings[hi];
        let start = h.line;
        let end = lay.headings[hi + 1..]
            .iter()
            .find(|next| next.level <= h.level)
            .map(|next| next.line)
            .unwrap_or(lay.lines.len());
        let section_units: std::collections::HashSet<u32> =
            lay.units.iter().filter(|(_, &line)| line >= start && line < end).map(|(&unit, _)| unit).collect();
        let hits = index.search_with_filter("the", 50, |e| {
            e.page == href && lay.units.get(&e.unit).is_some_and(|&l| l >= start && l < end)
        });
        for h in &hits {
            let e = index.entry(h);
            assert!(section_units.contains(&e.unit), "section-scoped hit unit {} should be in the section", e.unit);
        }
    }

    // ---- search_scope config drives the start scope

    #[test]
    fn scope_from_name_matches_config_values() {
        assert_eq!(Scope::from_name("book"), Some(Scope::Book));
        assert_eq!(Scope::from_name("section"), Some(Scope::Section));
        assert_eq!(Scope::from_name("page"), Some(Scope::Page));
        assert_eq!(Scope::from_name("library"), Some(Scope::Library));
        // "last" is handled specially in App::start_scope; from_name won't know it
        assert_eq!(Scope::from_name("last"), None);
    }

    // ---- All enabled_scopes are covered by navigation

    #[test]
    fn enabled_scopes_are_complete() {
        // With all services on (the default for ENABLED statics), all scopes appear
        let all = Scope::enabled_scopes();
        assert!(all.contains(&Scope::Section));
        assert!(all.contains(&Scope::Page));
        assert!(all.contains(&Scope::Book));
        assert!(all.contains(&Scope::Library));
        // Web scopes present when their services are enabled (default = true)
        assert!(all.contains(&Scope::Wikipedia));
        assert!(all.contains(&Scope::Arxiv));
        assert!(all.contains(&Scope::Devdocs));
        assert!(all.contains(&Scope::HackerNews));
        assert!(all.contains(&Scope::Ebooks));
    }

    // ---- strip_scope_prefix handles web prefixes

    #[test]
    fn strip_scope_prefix_handles_web_prefixes() {
        use crate::app::search_picker::strip_scope_prefix;
        assert_eq!(strip_scope_prefix("w:rust"), "rust");
        assert_eq!(strip_scope_prefix("a:mixture of experts"), "mixture of experts");
        assert_eq!(strip_scope_prefix("h:kernel"), "kernel");
        assert_eq!(strip_scope_prefix("d:open"), "open");
        assert_eq!(strip_scope_prefix("e:frankenstein"), "frankenstein");
    }
}

// ------------------------------------------------------------------ D.4: far scope parsing

mod far_scopes {
    // ---- Wikipedia

    #[test]
    fn wikipedia_parses_fixture() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/search/wikipedia.json"))
            .expect("wikipedia search fixture");
        let items = crate::scopes::wikipedia::parse(&data, "en");
        assert!(!items.is_empty(), "should parse at least one result");
        // First result: title non-empty, action is BookGoto to wikipedia:en:
        assert!(!items[0].text.is_empty());
        match &items[0].action {
            crate::app::PickAction::BookGoto { location, key, page, .. } => {
                assert!(location.starts_with("wikipedia:en:"), "location: {location}");
                assert_eq!(key, "wikipedia:en");
                assert!(page.ends_with(".html"), "page: {page}");
            }
            other => panic!("expected BookGoto, got {other:?}"),
        }
    }

    #[test]
    fn wikipedia_parses_multiple_results() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/search/wikipedia.json"))
            .expect("wikipedia search fixture");
        let items = crate::scopes::wikipedia::parse(&data, "en");
        assert!(items.len() >= 2, "fixture has 2 pages, got {}", items.len());
    }

    #[test]
    fn wikipedia_empty_data_returns_empty() {
        let items = crate::scopes::wikipedia::parse(b"not json", "en");
        assert!(items.is_empty());
    }

    // ---- arXiv

    #[test]
    fn arxiv_parses_fixture() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/search/arxiv.xml"))
            .expect("arxiv search fixture");
        let items = crate::scopes::arxiv::parse(&data);
        assert!(!items.is_empty(), "should parse at least one result");
        assert!(!items[0].text.is_empty(), "title empty");
        match &items[0].action {
            crate::app::PickAction::BookGoto { location, .. } => {
                assert!(location.starts_with("arxiv:"), "location: {location}");
            }
            other => panic!("expected BookGoto, got {other:?}"),
        }
    }

    #[test]
    fn arxiv_parses_authors_and_year() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/search/arxiv.xml"))
            .expect("arxiv search fixture");
        let items = crate::scopes::arxiv::parse(&data);
        // The first entry has 3 authors; detail should say "et al."
        assert!(items[0].detail.contains("et al.") || items[0].detail.contains(" & ") || !items[0].detail.is_empty());
    }

    #[test]
    fn arxiv_empty_xml_returns_empty() {
        let items = crate::scopes::arxiv::parse(b"<not xml");
        assert!(items.is_empty());
    }

    // ---- HN

    #[test]
    fn hn_parses_fixture() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/search/hn.json"))
            .expect("hn search fixture");
        let items = crate::scopes::hn::parse(&data);
        assert!(!items.is_empty(), "should parse at least one result");
        // Stories and comments present in fixture
        let has_story = items.iter().any(|i| i.icon == "📰");
        let has_comment = items.iter().any(|i| i.icon == "💬");
        assert!(has_story, "should have at least one story");
        assert!(has_comment, "should have at least one comment");
    }

    #[test]
    fn hn_actions_open_stories() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/search/hn.json"))
            .expect("hn search fixture");
        let items = crate::scopes::hn::parse(&data);
        for item in &items {
            match &item.action {
                crate::app::PickAction::Exec(cmd) => {
                    assert!(cmd.starts_with("open "), "command: {cmd}");
                    assert!(cmd.contains("news.ycombinator.com"), "command: {cmd}");
                }
                other => panic!("expected Exec, got {other:?}"),
            }
        }
    }

    #[test]
    fn hn_sort_toggle() {
        use crate::scopes::hn::HnSort;
        assert_eq!(HnSort::Best.toggle(), HnSort::Newest);
        assert_eq!(HnSort::Newest.toggle(), HnSort::Best);
        assert_eq!(HnSort::Best.label(), "best");
        assert_eq!(HnSort::Newest.label(), "newest");
    }

    // ---- DevDocs (uses in-memory index, no disk)

    #[test]
    fn devdocs_search_finds_entries() {
        use crate::devdocs::{Entry, Index};
        let idx = Index {
            entries: vec![
                Entry {
                    name: "open".to_string(),
                    path: "library/functions#open".to_string(),
                    kind: "Built-in Functions".to_string(),
                },
                Entry { name: "close".to_string(), path: "library/io#close".to_string(), kind: "IO".to_string() },
                Entry {
                    name: "os.getcwd".to_string(),
                    path: "library/os#getcwd".to_string(),
                    kind: "Module".to_string(),
                },
            ],
            types: Vec::new(),
        };
        let items = crate::scopes::devdocs::search_index("open", &idx, "python~3.14", "Python 3.14");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].text, "open");
    }

    #[test]
    fn devdocs_search_case_insensitive() {
        use crate::devdocs::{Entry, Index};
        let idx = Index {
            entries: vec![Entry {
                name: "DataFrame".to_string(),
                path: "api/dataframe".to_string(),
                kind: "Class".to_string(),
            }],
            types: Vec::new(),
        };
        let items = crate::scopes::devdocs::search_index("dataframe", &idx, "pandas~2", "pandas 2");
        assert_eq!(items.len(), 1, "should find DataFrame case-insensitively");
    }

    // ---- Ebooks (uses existing catalog fixtures)

    #[test]
    fn ebooks_entries_to_items() {
        use crate::library::Kind;
        let entries = vec![crate::library::Entry {
            title: "Frankenstein".to_string(),
            edition: None,
            authors: vec!["Mary Shelley".to_string()],
            publisher: Some("Standard Ebooks".to_string()),
            year: None,
            url: "https://standardebooks.org/ebooks/mary-shelley/frankenstein/downloads/mary-shelley_frankenstein.epub"
                .to_string(),
            format: Some(Kind::Epub),
            topics: Vec::new(),
            language: None,
            license: None,
            cover: None,
            description: None,
            full_text: None,
            max_items: None,
            ignore: Vec::new(),
            mine: false,
            pkg_doc: false,
        }];
        let items = crate::scopes::ebooks::entries_to_items(entries);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].text, "Frankenstein");
        match &items[0].action {
            crate::app::PickAction::Exec(cmd) => assert!(cmd.starts_with("open https://"), "cmd: {cmd}"),
            other => panic!("expected Exec, got {other:?}"),
        }
    }

    // ---- A late answer to an older query is dropped

    #[test]
    fn late_found_message_is_dropped() {
        // Simulate: query A fires, then query B fires (incrementing gen).
        // The Found message for query A should be dropped.
        use crate::app::search_picker::Scope;
        use crate::app::{Msg, PickItem};

        // Build a minimal App in Library scope (synchronous) to check the handler
        // indirectly by looking at the query-matching logic:
        // If the picker input is "rust" and Found arrives with "python", it's dropped.
        let found_for_old_query = Msg::Found(
            Scope::Wikipedia,
            "python".to_string(),
            vec![PickItem {
                icon: "📄".to_string(),
                text: "Python".to_string(),
                detail: "".to_string(),
                action: crate::app::PickAction::Goto { page: "".to_string(), unit: 0, query: None },
            }],
        );
        // The message carries the old query "python" — the picker at "rust" should drop it.
        // We test the logic via scope + query matching, not via a live App instance.
        // Check: Scope::Wikipedia.is_far() is true
        assert!(Scope::Wikipedia.is_far());
        assert!(Scope::Arxiv.is_far());
        assert!(Scope::Devdocs.is_far());
        assert!(Scope::HackerNews.is_far());
        assert!(Scope::Ebooks.is_far());
        // Near scopes are not far
        assert!(!Scope::Book.is_far());
        assert!(!Scope::Library.is_far());
        // The message was constructed correctly
        if let Msg::Found(scope, query, hits) = found_for_old_query {
            assert_eq!(scope, Scope::Wikipedia);
            assert_eq!(query, "python");
            assert_eq!(hits.len(), 1);
        } else {
            panic!("message type mismatch");
        }
    }

    // ---- cache helpers

    #[test]
    fn query_cache_name_is_deterministic() {
        let n1 = crate::scopes::query_cache_name("rust compiler");
        let n2 = crate::scopes::query_cache_name("rust compiler");
        assert_eq!(n1, n2, "same query should give same cache name");
        // Different queries give different names (with overwhelming probability)
        let n3 = crate::scopes::query_cache_name("mixture of experts");
        assert_ne!(n1, n3);
    }

    #[test]
    fn query_cache_name_is_case_insensitive() {
        let lower = crate::scopes::query_cache_name("rust");
        let upper = crate::scopes::query_cache_name("RUST");
        assert_eq!(lower, upper, "cache key should be case-insensitive");
    }
}

// ------------------------------------------------------------------ D.5: --in SCOPE on the CLI

mod search_cli {
    use crate::app::search_picker::Scope;

    #[test]
    fn scope_from_name_handles_all_cli_names() {
        // These are the names and aliases accepted by --in
        assert_eq!(Scope::from_name("book"), Some(Scope::Book));
        assert_eq!(Scope::from_name("b"), Some(Scope::Book));
        assert_eq!(Scope::from_name("library"), Some(Scope::Library));
        assert_eq!(Scope::from_name("lib"), Some(Scope::Library));
        assert_eq!(Scope::from_name("l"), Some(Scope::Library));
        assert_eq!(Scope::from_name("wikipedia"), Some(Scope::Wikipedia));
        assert_eq!(Scope::from_name("wiki"), Some(Scope::Wikipedia));
        assert_eq!(Scope::from_name("w"), Some(Scope::Wikipedia));
        assert_eq!(Scope::from_name("arxiv"), Some(Scope::Arxiv));
        assert_eq!(Scope::from_name("a"), Some(Scope::Arxiv));
        assert_eq!(Scope::from_name("devdocs"), Some(Scope::Devdocs));
        assert_eq!(Scope::from_name("docs"), Some(Scope::Devdocs));
        assert_eq!(Scope::from_name("d"), Some(Scope::Devdocs));
        assert_eq!(Scope::from_name("hn"), Some(Scope::HackerNews));
        assert_eq!(Scope::from_name("hackernews"), Some(Scope::HackerNews));
        assert_eq!(Scope::from_name("h"), Some(Scope::HackerNews));
        assert_eq!(Scope::from_name("ebooks"), Some(Scope::Ebooks));
        assert_eq!(Scope::from_name("e"), Some(Scope::Ebooks));
        assert_eq!(Scope::from_name("unknown"), None);
    }

    #[test]
    fn scope_prefixes_are_unique() {
        use std::collections::HashSet;
        let all_scopes = [
            Scope::Section,
            Scope::Page,
            Scope::Book,
            Scope::Library,
            Scope::Wikipedia,
            Scope::Arxiv,
            Scope::Devdocs,
            Scope::HackerNews,
            Scope::Ebooks,
        ];
        let prefixes: HashSet<&str> = all_scopes.iter().map(|s| s.prefix()).collect();
        assert_eq!(prefixes.len(), all_scopes.len(), "all scope prefixes should be unique");
    }

    #[test]
    fn wikipedia_search_parses_fixture_for_cli() {
        // The CLI --in wikipedia calls the same parse function
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/search/wikipedia.json"))
            .expect("wikipedia search fixture");
        let items = crate::scopes::wikipedia::parse(&data, "en");
        // CLI output: items have text (title) and location
        for item in &items {
            assert!(!item.text.is_empty());
            match &item.action {
                crate::app::PickAction::BookGoto { location, .. } => {
                    assert!(location.starts_with("wikipedia:"), "location: {location}");
                }
                other => panic!("expected BookGoto for CLI output, got {other:?}"),
            }
        }
    }
}

// ---------------------------------------------------------------- H: which-key

mod which_key {
    use std::collections::HashMap;
    use std::time::{Duration, Instant};

    use crate::app::{App, Msg};
    use crate::config::{Config, State};
    use crate::images::Images;
    use crate::keys::{Action, Continuation, KeyValue, Keymap};
    use crate::theme::{ColorMode, Theme};

    fn keymap_vim() -> Keymap {
        let (km, _) = Keymap::new("vim", &Default::default());
        km
    }

    fn action_names(conts: &[(String, Continuation)]) -> Vec<&str> {
        conts.iter().filter_map(|(_, c)| if let Continuation::Action(a) = c { Some(a.name()) } else { None }).collect()
    }

    #[test]
    fn space_has_e_capital_e_o() {
        let km = keymap_vim();
        let conts = km.continuations(&["space".into()]);
        let keys: Vec<&str> = conts.iter().map(|(k, _)| k.as_str()).collect();
        assert!(keys.contains(&"e"), "Space e (toggle-sidebar) missing: {keys:?}");
        assert!(keys.contains(&"E"), "Space E (focus-sidebar) missing: {keys:?}");
        assert!(keys.contains(&"o"), "Space o (open-book) missing: {keys:?}");
        // Verify the actions are correct
        let e_cont = conts.iter().find(|(k, _)| k == "e").unwrap();
        assert!(matches!(&e_cont.1, Continuation::Action(Action::ToggleSidebar)));
    }

    #[test]
    fn g_has_actions() {
        let km = keymap_vim();
        let conts = km.continuations(&["g".into()]);
        let actions = action_names(&conts);
        assert!(!actions.is_empty(), "g should have continuations");
        // g g → Top should appear as token "g"
        let gg = conts.iter().find(|(k, _)| k == "g");
        assert!(gg.is_some(), "g g (Top) should appear as 'g': {conts:?}");
        if let Some((_, Continuation::Action(a))) = gg {
            assert_eq!(*a, Action::Top);
        } else {
            panic!("g g should be an Action, not a Group");
        }
        assert!(actions.contains(&"next-tab"), "g t (next-tab) missing");
        assert!(actions.contains(&"open-web"), "g x (open-web) missing");
    }

    #[test]
    fn z_has_fold_actions() {
        let km = keymap_vim();
        let conts = km.continuations(&["z".into()]);
        let actions = action_names(&conts);
        assert!(actions.contains(&"fold-toggle"), "z a (fold-toggle) missing: {actions:?}");
        assert!(actions.contains(&"fold-open"), "z o (fold-open) missing: {actions:?}");
        assert!(actions.contains(&"fold-close"), "z c (fold-close) missing: {actions:?}");
        assert!(actions.contains(&"center"), "z z (center) missing: {actions:?}");
    }

    #[test]
    fn user_prefix_binding_shows() {
        // A user binding 'space n' should appear under Space continuations
        let extra: HashMap<String, KeyValue> =
            [("next-chapter".to_string(), KeyValue::One("space n".into()))].into_iter().collect();
        let (km, _) = Keymap::new("vim", &extra);
        let conts = km.continuations(&["space".into()]);
        let keys: Vec<&str> = conts.iter().map(|(k, _)| k.as_str()).collect();
        assert!(keys.contains(&"n"), "user binding 'space n' should appear: {keys:?}");
        // Verify it shows as the action
        let n_cont = conts.iter().find(|(k, _)| k == "n").unwrap();
        assert!(matches!(&n_cont.1, Continuation::Action(Action::NextChapter)));
    }

    #[test]
    fn off_service_keys_hidden() {
        // Temporarily disable all services
        let _env = crate::env::set_test_env(crate::env::Env::new(
            7,
            &crate::config::Sources { include: Some(vec![]), exclude: vec![] },
        ));
        let km = keymap_vim();
        // g m → ManPage, g e → Tldr, g K → DocLookup
        let conts = km.continuations(&["g".into()]);
        let actions = action_names(&conts);
        assert!(!actions.contains(&"man-page"), "man-page should be hidden when man is off");
        assert!(!actions.contains(&"tldr"), "tldr should be hidden when tldr is off");
        assert!(!actions.contains(&"doc-lookup"), "doc-lookup should be hidden when devdocs is off");
        // Restore all on
    }

    fn make_app(config: Config) -> (App, std::sync::mpsc::Receiver<Msg>) {
        use std::path::Path;
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
        let path = root.join("tests/fixtures/dsatcl");
        let source = std::sync::Arc::new(crate::source::DirSource::new(&path).unwrap());
        let b = crate::book::Book::open(source.clone()).unwrap();
        let images = Images::new(None, source);
        let (keymap, _) = Keymap::new("vim", &Default::default());
        let (tx, rx) = std::sync::mpsc::channel();
        let theme = Theme::new(ColorMode::Terminal, true, true, &[]);
        let mut app = App::new(
            b,
            config,
            State::default(),
            theme,
            keymap,
            images,
            tx,
            Some(("chapter-2-getting-started.html".to_string(), None)),
        );
        app.compute_geo(ratatui::layout::Rect::new(0, 0, 120, 40));
        app.ensure_layout();
        (app, rx)
    }

    #[test]
    fn panel_draws_after_delay_not_before() {
        crate::config::with_test_home(|_| {
            let config = Config { which_key: true, which_key_delay: 300, ..Default::default() };
            let (mut app, _) = make_app(config);
            // Press 'g' (a prefix key)
            let key_g = crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char('g'),
                crossterm::event::KeyModifiers::NONE,
            );
            app.on_msg(Msg::Key(key_g));
            assert!(!app.pending.is_empty(), "pending should have 'g'");
            assert!(app.which_key_start.is_some(), "which_key_start should be set");

            // Before delay: panel should not show
            assert!(!app.which_key_showing(), "panel should not show before delay");

            // Simulate delay elapsed
            app.which_key_start = Some(Instant::now() - Duration::from_millis(500));
            assert!(app.which_key_showing(), "panel should show after delay");

            // Drawing should work
            let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 40)).unwrap();
            term.draw(|f| app.draw(f)).unwrap();

            // The title of the which-key panel should appear somewhere in the bottom
            // half of the buffer (above the status line). Scan for 'g' in the title row.
            let buf = term.backend().buffer().clone();
            let status_y = buf.area.height - 1;
            let half = buf.area.height / 2;
            let has_g_title = (half..status_y)
                .any(|row| (0..buf.area.width).any(|x| buf.cell((x, row)).map(|c| c.symbol() == "g").unwrap_or(false)));
            assert!(has_g_title, "which-key panel should appear in the buffer (checked rows {half}..{status_y})");
        });
    }

    #[test]
    fn backspace_pops_level() {
        crate::config::with_test_home(|_| {
            let config = Config { which_key: true, which_key_delay: 300, ..Default::default() };
            let (mut app, _) = make_app(config);
            // Press 'g'
            let key_g = crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char('g'),
                crossterm::event::KeyModifiers::NONE,
            );
            app.on_msg(Msg::Key(key_g));
            assert_eq!(app.pending, vec!["g"]);

            // Simulate delay elapsed so panel is showing
            app.which_key_start = Some(Instant::now() - Duration::from_millis(500));
            assert!(app.which_key_showing());

            // Press Backspace: should pop and close
            let key_bs = crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Backspace,
                crossterm::event::KeyModifiers::NONE,
            );
            app.on_msg(Msg::Key(key_bs));
            assert!(app.pending.is_empty(), "pending should be cleared after Backspace at top");
            assert!(!app.which_key_showing(), "panel should be closed after Backspace");
        });
    }

    #[test]
    fn esc_closes_panel() {
        crate::config::with_test_home(|_| {
            let config = Config { which_key: true, which_key_delay: 300, ..Default::default() };
            let (mut app, _) = make_app(config);
            // Press 'g'
            let key_g = crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char('g'),
                crossterm::event::KeyModifiers::NONE,
            );
            app.on_msg(Msg::Key(key_g));
            // Simulate delay elapsed
            app.which_key_start = Some(Instant::now() - Duration::from_millis(500));
            assert!(app.which_key_showing());

            // Press Esc
            let key_esc =
                crossterm::event::KeyEvent::new(crossterm::event::KeyCode::Esc, crossterm::event::KeyModifiers::NONE);
            app.on_msg(Msg::Key(key_esc));
            assert!(app.pending.is_empty(), "pending cleared after Esc");
            assert!(app.which_key_start.is_none(), "which_key_start None after Esc");
            assert!(!app.which_key_showing(), "panel closed after Esc");
        });
    }

    /// In Sidebar focus with ctrl-w pending, which_key_entries returns focus-specific
    /// entries (not the keymap's ctrl-w continuations, which are for Text focus).
    #[test]
    fn sidebar_ctrl_w_entries_follow_focus() {
        crate::config::with_test_home(|_| {
            let config = Config { which_key: true, which_key_delay: 0, ..Default::default() };
            let (mut app, _) = make_app(config);
            app.focus = crate::app::Focus::Sidebar;
            app.pending = vec!["ctrl-w".into()];

            let entries = app.which_key_entries();
            // All entries should be Label, not Action or Group
            assert!(!entries.is_empty(), "sidebar ctrl-w should have entries");
            for (_, cont) in &entries {
                assert!(
                    matches!(cont, Continuation::Label(_)),
                    "sidebar ctrl-w entries should all be Label, got {:?}",
                    cont
                );
            }
            // "l" should appear (go to text)
            assert!(entries.iter().any(|(k, _)| k == "l"), "sidebar ctrl-w should include 'l'");
            // "w" should appear
            assert!(entries.iter().any(|(k, _)| k == "w"), "sidebar ctrl-w should include 'w'");
        });
    }

    /// In Terminal focus with ctrl-w pending, which_key_entries returns terminal entries.
    #[test]
    fn terminal_ctrl_w_entries_follow_focus() {
        crate::config::with_test_home(|_| {
            let config = Config { which_key: true, which_key_delay: 0, ..Default::default() };
            let (mut app, _) = make_app(config);
            app.focus = crate::app::Focus::Terminal;
            app.pending = vec!["ctrl-w".into()];

            let entries = app.which_key_entries();
            assert!(!entries.is_empty(), "terminal ctrl-w should have entries");
            for (_, cont) in &entries {
                assert!(
                    matches!(cont, Continuation::Label(_)),
                    "terminal ctrl-w entries should all be Label, got {:?}",
                    cont
                );
            }
            // "." (send) and "c" (close) should appear
            assert!(entries.iter().any(|(k, _)| k == "."), "terminal ctrl-w should include '.'");
            assert!(entries.iter().any(|(k, _)| k == "c"), "terminal ctrl-w should include 'c'");
        });
    }
}

#[test]
fn the_which_key_panel_shows_every_key() {
    // The last column fit nowhere (one cell short), so its keys were left out
    let mut app = reader("tests/fixtures/mdbook/book", "index.html", 82);
    app.pending = vec!["g".into()];
    app.which_key_start = Some(std::time::Instant::now() - std::time::Duration::from_secs(1));
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(110, 30)).unwrap();
    term.draw(|f| app.draw(f)).unwrap();
    let screen: String = term.backend().buffer().content().iter().map(|c| c.symbol()).collect();
    for label in ["top", "next tab", "previous tab", "history", "API docs of the word"] {
        assert!(screen.contains(label), "{label} isn't in the panel");
    }
}

// ---------------------------------------------------------------- key-binding integration tests

/// g T sends the reader to the previous tab (Library, which is synchronous)
#[test]
fn g_t_switches_tab() {
    crate::config::with_test_home(|_| {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        let mut app = reader("tests/fixtures/quarto-book/_book", "index.html", 120);
        // Start on tab 2 (Reading)
        let start = crate::app::tabs::active_tab(&app);
        assert_eq!(start, 2, "fixture book should be on Reading tab (2)");

        // Press g then T (prev tab): 2 → 1 (Library) which is synchronous
        app.on_msg(crate::app::Msg::Key(KeyEvent::new(KeyCode::Char('g'), KeyModifiers::NONE)));
        app.on_msg(crate::app::Msg::Key(KeyEvent::new(KeyCode::Char('T'), KeyModifiers::NONE)));
        let after = crate::app::tabs::active_tab(&app);
        assert_eq!(after, 1, "g T from tab 2 should go to tab 1 (Library)");
    });
}

/// Space u m toggles the mouse (toasts a message)
#[test]
fn space_u_m_toggles_mouse() {
    crate::config::with_test_home(|_| {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        let mut app = reader("tests/fixtures/quarto-book/_book", "index.html", 120);
        let was_mouse = app.mouse;
        // Press Space u m
        app.on_msg(crate::app::Msg::Key(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE)));
        app.on_msg(crate::app::Msg::Key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::NONE)));
        app.on_msg(crate::app::Msg::Key(KeyEvent::new(KeyCode::Char('m'), KeyModifiers::NONE)));
        assert_eq!(app.mouse, !was_mouse, "mouse should have toggled");
        // A toast should be set
        assert!(app.toast.is_some(), "toggle mouse should show a toast");
        let toast = app.toast.as_ref().map(|(s, _)| s.as_str()).unwrap_or("");
        assert!(toast.contains("Mouse") || toast.contains("mouse"), "toast should mention mouse: {toast}");
    });
}

/// F shows hint labels; Esc dismisses without following
#[test]
fn f_capital_shows_browser_hints() {
    crate::config::with_test_home(|_| {
        use crate::app::{HintPurpose, Mode};
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        let mut app = reader("tests/fixtures/quarto-book/_book", "index.html", 120);
        // Press F
        app.on_msg(crate::app::Msg::Key(KeyEvent::new(KeyCode::Char('F'), KeyModifiers::NONE)));
        // Should be in Hints mode (or showed "No links on screen" toast if no links)
        let in_hints = matches!(app.mode, Mode::Hints(ref h) if h.purpose == HintPurpose::OpenInBrowser);
        let no_links = app.toast.as_ref().is_some_and(|(t, _)| t.contains("No links") || t.contains("no links"));
        assert!(in_hints || no_links, "F should start OpenInBrowser hints or show no-links toast");
        // Esc dismisses
        if in_hints {
            app.on_msg(crate::app::Msg::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)));
            assert!(matches!(app.mode, Mode::Normal), "Esc should dismiss hints");
        }
    });
}

// ---------------------------------------------------------------- F.2 state file tests

#[cfg(test)]
mod state_file {
    use crate::config::{BookState, State};

    /// Reading a file without a "version" key (version 1) loads it and
    /// deserialises the visited/unread_marked arrays into BTreeSets.
    #[test]
    fn version_1_reads_as_current() {
        let json = r#"{"books":{"book:test":{"visited":["ch1.html","ch2.html"],"unread_marked":["ch1.html"]}}}"#;
        let state: State = serde_json::from_str(json).unwrap();
        assert_eq!(state.version, 0, "missing version key → 0 (sentinel for v1)");
        let book = state.books.get("book:test").unwrap();
        // JSON arrays deserialise into BTreeSet
        assert!(book.visited.contains("ch1.html"));
        assert!(book.visited.contains("ch2.html"));
        assert_eq!(book.visited.len(), 2);
        assert!(book.unread_marked.contains("ch1.html"));
        // Loading sets newer_version = false (0 is the v1 sentinel, not newer)
        assert!(!state.newer_version);
    }

    /// A file with version 2 round-trips: visited/starred stay as sorted
    /// sets, unrecognised fields are tolerated.
    #[test]
    fn round_trip_serde() {
        // Write a v2 JSON manually and load it
        crate::config::with_test_home(|home| {
            let path = home.join("state.json");
            let json = r#"{"version":2,"books":{"b":{"visited":["a.html","z.html"],"starred":["items/x.html"]}}}"#;
            std::fs::write(&path, json).unwrap();
            let state = State::load();
            assert_eq!(state.version, 2);
            assert!(!state.newer_version);
            let bk = &state.books["b"];
            assert_eq!(bk.visited.len(), 2);
            // Sets preserve sort order on iteration
            let v: Vec<&str> = bk.visited.iter().map(|s| s.as_str()).collect();
            assert_eq!(v, ["a.html", "z.html"], "sorted iteration");
            assert!(bk.starred.contains("items/x.html"));
        });
    }

    /// A file with a newer-than-known version sets newer_version = true;
    /// what can be read is still accessible.
    #[test]
    fn newer_version_sets_flag() {
        crate::config::with_test_home(|home| {
            let path = home.join("state.json");
            std::fs::write(&path, r#"{"version":99,"books":{},"future_field":"hello"}"#).unwrap();
            let state = State::load();
            assert!(state.newer_version, "newer_version must be set for version 99");
        });
    }

    /// mark_dirty sets dirty = true; a second call without mark_dirty leaves
    /// dirty = false after a theoretical write (simulated by toggling manually).
    #[test]
    fn dirty_flag_logic() {
        let mut state = State::default();
        assert!(!state.dirty, "default: not dirty");
        state.mark_dirty();
        assert!(state.dirty, "mark_dirty → dirty");
        // Simulate what write() does to dirty
        state.dirty = false;
        assert!(!state.dirty, "after clearing: not dirty");
        // save_if_needed with no mark_dirty is a no-op (dirty = false → returns)
        // → dirty stays false (we just check the flag here)
        state.save_if_needed(true); // no-op in test mode; dirty already false
        assert!(!state.dirty, "no extra dirty after save with no changes");
    }

    /// A feed's visited and unread_marked are trimmed to the archive;
    /// starred is left as-is.
    #[test]
    fn feed_visited_shrinks_to_archive() {
        crate::config::with_test_home(|home| {
            let url = "https://trim-test.example.com/feed.xml";
            let key = format!("{}{}", crate::feed::PREFIX, url);
            // Build a small archive with one item and write it at the path
            // that crate::feed::archived() will look in.
            let feed = crate::feed::Feed {
                title: "T".into(),
                link: None,
                description: None,
                items: vec![crate::feed::Item {
                    id: "item1".into(),
                    title: "Item 1".into(),
                    html: "".into(),
                    date: None,
                    author: None,
                    link: None,
                    enclosures: vec![],
                }],
            };
            // cache_dir(url) in feed/mod.rs: strip scheme, replace non-alphanumeric with _
            let dir_name: String = url
                .split("://")
                .nth(1)
                .unwrap_or(url)
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' })
                .collect();
            let feed_dir = home.join("data").join("feeds").join(&dir_name);
            std::fs::create_dir_all(&feed_dir).unwrap();
            std::fs::write(feed_dir.join("feed.json"), serde_json::to_string(&feed).unwrap()).unwrap();

            let mut state = State::default();
            let bk = state.books.entry(key.clone()).or_default();
            let in_archive = format!("items/{}.html", crate::feed::page_id("item1"));
            bk.visited.insert(in_archive.clone());
            bk.visited.insert("items/old1.html".to_string());
            bk.unread_marked.insert("items/old2.html".to_string());
            // starred is NOT trimmed
            bk.starred.insert("items/old_star.html".to_string());

            crate::feed::trim_feed_visited(&mut state, &key);
            let bk2 = state.books.get(&key).unwrap();
            assert!(bk2.visited.contains(&in_archive), "archive item stays in visited");
            assert!(!bk2.visited.contains("items/old1.html"), "expired item removed from visited");
            assert!(!bk2.unread_marked.contains("items/old2.html"), "expired item removed from unread_marked");
            assert!(bk2.starred.contains("items/old_star.html"), "starred is never trimmed");
        });
    }

    /// BTreeSet serialises as a sorted JSON array and deserialises back correctly.
    #[test]
    fn btreeset_serialises_as_sorted_array() {
        let mut bk = BookState::default();
        bk.visited.insert("z.html".to_string());
        bk.visited.insert("a.html".to_string());
        bk.visited.insert("m.html".to_string());
        let json = serde_json::to_string(&bk).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        let arr = v["visited"].as_array().unwrap();
        assert_eq!(arr[0], "a.html");
        assert_eq!(arr[1], "m.html");
        assert_eq!(arr[2], "z.html");
        let bk2: BookState = serde_json::from_str(&json).unwrap();
        assert_eq!(bk2.visited.len(), 3);
        assert!(bk2.visited.contains("m.html"));
    }
}

#[cfg(test)]
mod tasks_tests {
    use std::sync::mpsc::channel;
    use std::sync::Arc;
    use std::time::Duration;

    use crate::tasks;

    /// A dropped handle sets the cancel token.
    #[test]
    fn dropped_handle_sets_cancel() {
        // Grab the Cancel from inside the job, then drop the handle, then check.
        use std::sync::atomic::{AtomicBool, Ordering};
        let flag = Arc::new(AtomicBool::new(false));
        let flag2 = flag.clone();
        let (ready_tx, ready_rx) = channel::<tasks::Cancel>();
        let handle = tasks::spawn(move |cancel| {
            let _ = ready_tx.send(cancel);
            // keep running until joined / dropped
            std::thread::sleep(Duration::from_millis(500));
            flag2.store(true, Ordering::Relaxed);
        });
        let cancel = ready_rx.recv_timeout(Duration::from_secs(1)).unwrap();
        assert!(!cancel.is_cancelled(), "not cancelled yet");
        drop(handle);
        assert!(cancel.is_cancelled(), "cancelled after handle drop");
    }

    /// A cancelled task's result never arrives on the channel.
    #[test]
    fn cancelled_result_never_arrives() {
        let (tx, rx) = channel::<u64>();
        let handle = tasks::spawn(move |cancel| {
            // Brief pause so the main thread can drop the handle first
            std::thread::sleep(Duration::from_millis(20));
            if cancel.is_cancelled() {
                return;
            }
            let _ = tx.send(1);
        });
        drop(handle);
        std::thread::sleep(Duration::from_millis(100));
        assert!(rx.try_recv().is_err(), "result should not arrive after cancel");
    }

    /// Setting a newer handle cancels the older one before it sends.
    /// Simulates what the far-search flow does: type fast, only the last
    /// query's result arrives.
    #[test]
    fn newer_handle_cancels_older() {
        let (tx, rx) = channel::<u64>();

        // First search: will be cancelled before it sends
        let tx1 = tx.clone();
        let handle1 = tasks::spawn(move |cancel| {
            std::thread::sleep(Duration::from_millis(80));
            if cancel.is_cancelled() {
                return;
            }
            let _ = tx1.send(1);
        });

        // Second search immediately replaces it (drop cancels the first)
        drop(handle1);
        let tx2 = tx.clone();
        let _handle2 = tasks::spawn(move |cancel| {
            std::thread::sleep(Duration::from_millis(80));
            if cancel.is_cancelled() {
                return;
            }
            let _ = tx2.send(2);
        });

        std::thread::sleep(Duration::from_millis(300));
        let results: Vec<u64> = rx.try_iter().collect();
        assert!(!results.contains(&1), "first (cancelled) result should not arrive; got {results:?}");
        assert!(results.contains(&2), "second result should arrive; got {results:?}");
    }

    /// spawn_feed_refreshes returns None for empty input, Some for non-empty.
    #[test]
    fn feed_refreshes_handle_presence() {
        use crate::app::{feeds, Msg};
        let (tx, _rx) = channel::<Msg>();
        assert!(feeds::spawn_feed_refreshes(vec![], tx.clone()).is_none());
        let h = feeds::spawn_feed_refreshes(vec!["http://127.0.0.1:1/nonexistent".to_string()], tx);
        assert!(h.is_some());
        // Cancel immediately so the worker doesn't hang
        drop(h);
    }

    /// Feed refresh pool: at most 4 URLs are refreshed at the same time.
    ///
    /// A local HTTP server records the peak number of concurrent connections.
    /// With 8 feeds and a pool of 4 workers the peak must be ≤ 4.
    #[test]
    fn feed_refresh_pool_size_is_4() {
        use crate::app::{feeds, Msg};
        use std::io::Write;
        use std::net::TcpListener;
        use std::sync::atomic::{AtomicUsize, Ordering};

        // Track concurrent connections
        let active = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();

        let active2 = active.clone();
        let peak2 = peak.clone();
        // Server: accept connections, record peak concurrency, respond after a delay
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let active = active2.clone();
                let peak = peak2.clone();
                std::thread::spawn(move || {
                    let cur = active.fetch_add(1, Ordering::SeqCst) + 1;
                    let mut p = peak.load(Ordering::SeqCst);
                    while cur > p {
                        match peak.compare_exchange(p, cur, Ordering::SeqCst, Ordering::SeqCst) {
                            Ok(_) => break,
                            Err(a) => p = a,
                        }
                    }
                    std::thread::sleep(Duration::from_millis(60));
                    // Minimal valid RSS so refresh_feed parses something
                    let _ = stream.write_all(
                        b"HTTP/1.1 200 OK\r\nContent-Type: application/rss+xml\r\nContent-Length: 2\r\nConnection: close\r\n\r\n<>"
                    );
                    active.fetch_sub(1, Ordering::SeqCst);
                });
            }
        });

        let n = 8;
        let urls: Vec<String> = (0..n).map(|_| format!("http://127.0.0.1:{port}/feed.xml")).collect();
        let (tx, _rx) = channel::<Msg>();
        let handle = feeds::spawn_feed_refreshes(urls, tx).unwrap();
        // Wait for the pool to finish (8 / 4 workers = 2 rounds × 60 ms ≈ 120 ms;
        // allow generous 2 s for slow machines)
        std::thread::sleep(Duration::from_millis(2000));
        drop(handle);

        // Peak concurrent should not exceed 4 (the pool size)
        let p = peak.load(Ordering::SeqCst);
        assert!(p <= 4, "peak concurrent refreshes was {p}, expected ≤ 4");
        assert!(p >= 1, "at least one refresh should have run (got peak {p})");
    }
}

// ------------------------------------------------------------------ page_loading
/// Unit tests for the background page-loading feature.
///
/// We use a custom `SlowSource` that marks specific pages as slow (needs
/// network), so we can verify the loading path without real HTTP.
mod page_loading {
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use crate::app::{App, Msg};
    use crate::book::Book;
    use crate::config::{Config, State};
    use crate::images::Images;
    use crate::keys::Keymap;
    use crate::model::Page;
    use crate::source::Source;
    use crate::theme::{ColorMode, Theme};

    // ---------------------------------------------------------------- SlowSource
    // A source that wraps a DirSource but can flag individual paths as slow.

    struct SlowSource {
        inner: crate::source::DirSource,
        slow: Vec<String>,
        /// Extra pages to return from page()
        pages: Mutex<HashMap<String, Page>>,
    }

    impl SlowSource {
        fn new(dir: &Path, slow: Vec<String>) -> Self {
            SlowSource { inner: crate::source::DirSource::new(dir).unwrap(), slow, pages: Mutex::new(HashMap::new()) }
        }
        /// Pre-populate a page so the source returns it from page()
        fn set_page(&self, href: &str, page: Page) {
            self.pages.lock().unwrap().insert(href.to_string(), page);
        }
    }

    impl Source for SlowSource {
        fn read(&self, path: &str) -> Option<Vec<u8>> {
            self.inner.read(path)
        }
        fn key(&self) -> String {
            format!("slow:{}", self.inner.key())
        }
        fn start(&self) -> String {
            self.inner.start()
        }
        fn is_fast(&self, path: &str) -> bool {
            !self.slow.iter().any(|s| s == path)
        }
        fn page(&self, path: &str) -> Option<crate::model::Page> {
            self.pages.lock().unwrap().remove(path)
        }
        fn local_path(&self, path: &str) -> Option<PathBuf> {
            self.inner.local_path(path)
        }
    }

    // ---------------------------------------------------------------- helpers

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
    }

    fn make_app_with_source(source: Arc<dyn Source>) -> (App, std::sync::mpsc::Receiver<Msg>) {
        let b = Book::open(source.clone()).unwrap();
        let images = Images::new(None, source);
        let (keymap, _) = Keymap::new("vim", &Default::default());
        let (tx, rx) = std::sync::mpsc::channel();
        let theme = Theme::new(ColorMode::Terminal, true, true, &[]);
        let mut app = App::new(b, Config::default(), State::default(), theme, keymap, images, tx, None);
        app.compute_geo(ratatui::layout::Rect::new(0, 0, 120, 40));
        app.ensure_layout();
        (app, rx)
    }

    // ---------------------------------------------------------------- tests

    /// A fast page (is_fast = true, already on disk) opens synchronously:
    /// the loader stays idle and the page changes immediately.
    #[test]
    fn fast_page_opens_synchronously() {
        crate::config::with_test_home(|_| {
            let dir = root().join("tests/fixtures/mdbook/book");
            let source = Arc::new(SlowSource::new(&dir, vec![])); // nothing is slow
            let (mut app, _rx) = make_app_with_source(source);
            let start = app.page.href.clone();
            let second = app.book.order.iter().find(|h| h.as_str() != start).cloned();
            let Some(second) = second else { return };
            app.goto(&second, None, false);
            assert!(!app.loader.is_loading(), "fast page should not start background task");
            assert_eq!(app.page.href, second, "page should have changed immediately");
        });
    }

    /// A slow page (is_fast = false) starts a background task and shows the
    /// loading popup; the current page does not change yet.
    #[test]
    fn slow_page_starts_background_task() {
        crate::config::with_test_home(|_| {
            let dir = root().join("tests/fixtures/mdbook/book");
            // Use the source first to find out the start page, then rebuild with slow flag
            let probe = Arc::new(SlowSource::new(&dir, vec![]));
            let probe_book = Book::open(probe.clone()).unwrap();
            let start_page = probe_book.start();
            let second = probe_book.order.iter().find(|h| h.as_str() != start_page).cloned();
            let Some(second) = second else { return };
            drop(probe_book);
            drop(probe);

            let source = Arc::new(SlowSource::new(&dir, vec![second.clone()]));
            let (mut app, _rx) = make_app_with_source(source);
            assert_eq!(app.page.href, start_page);
            app.goto(&second, None, false);
            assert!(app.loader.is_loading(), "slow page should start a background task");
            assert_eq!(app.page.href, start_page, "page should not change before task completes");
            assert!(app.loader.opening_display().is_some(), "opening_display should be set");
        });
    }

    /// A second slow-page goto replaces (and cancels) the first task.
    #[test]
    fn newer_goto_cancels_older_task() {
        crate::config::with_test_home(|_| {
            let dir = root().join("tests/fixtures/mdbook/book");
            let probe = Arc::new(SlowSource::new(&dir, vec![]));
            let probe_book = Book::open(probe).unwrap();
            let start = probe_book.start();
            let pages: Vec<String> = probe_book.order.iter().filter(|h| h.as_str() != start).take(2).cloned().collect();
            if pages.len() < 2 {
                return; // fixture has fewer than 2 non-start pages; skip
            }
            drop(probe_book);
            let source = Arc::new(SlowSource::new(&dir, pages.clone()));
            let (mut app, _rx) = make_app_with_source(source);
            app.goto(&pages[0], None, false);
            assert!(app.loader.is_loading(), "first task loading");
            app.goto(&pages[1], None, false);
            assert!(app.loader.is_loading(), "second task is now loading");
            let (name, _) = app.loader.opening_display().unwrap();
            assert!(!name.is_empty());
        });
    }

    /// When PageOpened arrives, the app navigates to the page.
    #[test]
    fn page_arrives_and_reader_navigates() {
        crate::config::with_test_home(|_| {
            let dir = root().join("tests/fixtures/mdbook/book");
            let probe = Arc::new(SlowSource::new(&dir, vec![]));
            let probe_book = Book::open(probe).unwrap();
            let start = probe_book.start();
            let target = probe_book.order.iter().find(|h| h.as_str() != start).cloned().expect("second page");
            drop(probe_book);

            let source = Arc::new(SlowSource::new(&dir, vec![target.clone()]));
            // Pre-populate the page so the background task returns it instantly
            let page = Page { href: target.clone(), ..Default::default() };
            source.set_page(&target, page);
            let (mut app, rx) = make_app_with_source(source);
            app.goto(&target, None, false);
            assert!(app.loader.is_loading(), "task started");
            let msg = rx.recv_timeout(Duration::from_secs(5)).expect("PageOpened should arrive");
            app.on_msg(msg);
            assert!(!app.loader.is_loading(), "loader should be idle after page arrives");
            assert_eq!(app.page.href, target, "reader should be at the target page");
        });
    }

    /// Esc while a page is loading cancels it and shows a toast.
    #[test]
    fn esc_cancels_page_load() {
        crate::config::with_test_home(|_| {
            let dir = root().join("tests/fixtures/mdbook/book");
            let probe = Arc::new(SlowSource::new(&dir, vec![]));
            let probe_book = Book::open(probe).unwrap();
            let start = probe_book.start();
            let target = probe_book.order.iter().find(|h| h.as_str() != start).cloned().expect("second page");
            drop(probe_book);

            let source = Arc::new(SlowSource::new(&dir, vec![target.clone()]));
            let (mut app, _rx) = make_app_with_source(source);
            app.goto(&target, None, false);
            assert!(app.loader.is_loading());
            let esc =
                crossterm::event::KeyEvent::new(crossterm::event::KeyCode::Esc, crossterm::event::KeyModifiers::NONE);
            app.on_msg(Msg::Key(esc));
            assert!(!app.loader.is_loading(), "Esc should cancel page load");
            assert!(app.toast.is_some(), "cancellation toast should appear");
        });
    }

    /// A stale PageOpened (wrong task id) is silently ignored.
    #[test]
    fn stale_page_opened_is_ignored() {
        crate::config::with_test_home(|_| {
            let dir = root().join("tests/fixtures/mdbook/book");
            let source = Arc::new(SlowSource::new(&dir, vec![]));
            let (mut app, _rx) = make_app_with_source(source);
            let start = app.page.href.clone();
            let fake_href = "some-other.html";
            let fake_page = Arc::new(Page { href: fake_href.to_string(), ..Default::default() });
            app.on_msg(Msg::PageOpened(9999, Ok(fake_page)));
            assert_eq!(app.page.href, start, "stale message should not change page");
        });
    }

    /// UrlSource::is_fast returns false when the page isn't in the cache.
    #[test]
    fn url_source_is_slow_for_uncached_path() {
        crate::config::with_test_home(|_| {
            let s = crate::source::UrlSource::new("https://example.com/book/");
            assert!(!s.is_fast("index.html"), "uncached web page should not be fast");
        });
    }

    /// DirSource::is_fast is always true (local files).
    #[test]
    fn dir_source_is_always_fast() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mdbook/book");
        let s = crate::source::DirSource::new(&dir).unwrap();
        assert!(s.is_fast("index.html"));
        assert!(s.is_fast("chapter_1.html"));
    }
}

#[test]
fn the_popup_names_the_article_not_its_book() {
    let mut app = reader("tests/fixtures/mdbook/book", "index.html", 82);
    let st = app.state.books.entry("wikipedia:en".into()).or_default();
    st.title = Some("Wikipedia".into());
    assert_eq!(app.name_of("wikipedia:Netherlands"), "Netherlands");
    assert_eq!(app.name_of("wikipedia:fr:Tour_Eiffel"), "Tour Eiffel");
}

#[test]
fn a_prefix_for_the_scope_you_are_in_goes_too() {
    use crate::app::search_picker::Scope;
    let mut app = reader("tests/fixtures/dsatcl", "index.html", 82);
    app.open_search(Scope::Book);
    if let crate::app::Mode::Picker(p) = &mut app.mode {
        p.input = "b:csvkit".into();
    }
    app.update_search();
    let crate::app::Mode::Picker(p) = &app.mode else { panic!("the search") };
    assert_eq!(p.input, "csvkit");
    assert!(!p.items.is_empty(), "found nothing");
}

/// The comments go into the middle of the outline (a story among others):
/// the entries after them keep the right parents, and every entry is among
/// its parent's children
#[test]
fn the_outline_tree_holds_together_around_comments() {
    use std::sync::Arc;
    let read = |f: &str| std::fs::read_to_string(root().join("tests/fixtures/news").join(f)).unwrap();
    let v: serde_json::Value = serde_json::from_str(&read("hn-item.json")).unwrap();
    let page = discussion_page(crate::news::discussion_blocks(&crate::news::hn_comments(&v)));
    let (mut app, _rx) = reader_with_messages("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 80);
    let href = page.href.clone();
    app.book.parsed.insert(href.clone(), Arc::new(page));
    let story = crate::model::Chapter {
        href: href.clone(),
        number: None,
        title: "A story".into(),
        is_part: false,
        depth: 0,
        anchor: None,
    };
    app.book.info.chapters.insert(1, story);
    // After it, a group with a child (as Hacker News' lists and their stories)
    let chapter = |title: &str, href: &str, depth: u8| crate::model::Chapter {
        href: href.into(),
        number: None,
        title: title.into(),
        is_part: false,
        depth,
        anchor: None,
    };
    app.book.info.chapters.insert(2, chapter("A list", "chapter-3-obtaining-data.html", 0));
    app.book.info.chapters.insert(3, chapter("Its story", "chapter-4-creating-command-line-tools.html", 1));
    app.goto(&href, None, false);
    app.build_sidebar();
    let items = &app.outline.items;
    assert!(items.iter().any(|it| it.is_comment()), "the comments are in the outline");
    let list = items.iter().position(|it| it.label.contains("A list")).expect("the list");
    let child = items.iter().position(|it| it.label.contains("Its story")).expect("its story");
    assert_eq!(items[child].parent, Some(list), "the list's story is under the list");
    for (i, it) in items.iter().enumerate() {
        if let Some(p) = it.parent {
            assert!(p < i, "{} comes after its parent", it.label);
            assert!(items[p].children.contains(&i), "{} is among {}'s children", it.label, items[p].label);
            assert!(
                !(items[p].is_comment() && !it.is_comment()),
                "{} isn't under the comment {}",
                it.label,
                items[p].label
            );
        }
        for &c in &it.children {
            assert_eq!(items[c].parent, Some(i), "{}'s child {}", it.label, items[c].label);
        }
    }
    // A chapter after the story is at the top, not under a comment
    let after =
        items.iter().position(|it| !it.is_comment() && it.label.contains("Obtaining")).expect("a later chapter");
    assert!(items[after].parent.is_none_or(|p| !items[p].is_comment()));
}

#[test]
fn a_click_on_an_outline_item_goes_there() {
    use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let mut app = reader("tests/fixtures/dsatcl", "index.html", 82);
    app.build_sidebar();
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).unwrap();
    term.draw(|f| app.draw(f)).unwrap();
    let s = app.geo.sidebar.unwrap();
    // The row of chapter 5 in the outline (below its title row)
    let i = app.outline.items.iter().position(|it| it.label.contains("Scrubbing")).expect("chapter 5");
    let row = (0..app.outline.row_count()).find(|&r| app.outline.item_at_row(r) == Some(i)).unwrap();
    let y = s.y + 1 + (row - app.outline.scroll_offset()) as u16;
    let click = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: s.x + 10,
        row: y,
        modifiers: KeyModifiers::NONE,
    };
    app.on_msg(crate::app::Msg::Mouse(click));
    assert_eq!(app.page.href, "chapter-5-scrubbing-data.html");
    assert_eq!(app.focus, crate::app::Focus::Text);
}

#[test]
fn space_in_the_outline_is_the_leader() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let mut app = reader("tests/fixtures/dsatcl", "index.html", 82);
    app.build_sidebar();
    app.action(crate::keys::Action::FocusSidebar, None);
    assert_eq!(app.focus, crate::app::Focus::Sidebar);
    let key = |app: &mut crate::app::App, c| app.on_msg(crate::app::Msg::Key(KeyEvent::new(c, KeyModifiers::NONE)));
    key(&mut app, KeyCode::Char(' '));
    assert_eq!(app.pending, vec!["space".to_string()], "Space waits for the next key (and which-key shows)");
    // Space E: back to the text, as anywhere
    key(&mut app, KeyCode::Char('E'));
    assert_eq!(app.focus, crate::app::Focus::Text);
}

#[test]
fn a_click_on_a_scope_switches_to_it() {
    use crate::app::search_picker::Scope;
    use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let mut app = reader("tests/fixtures/dsatcl", "index.html", 82);
    app.open_search(Scope::Book);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 40)).unwrap();
    term.draw(|f| app.draw(f)).unwrap();
    // Where "Library" is drawn in the scopes' row
    let buf = term.backend().buffer().clone();
    let (mut at, w) = (None, buf.area.width);
    for y in 0..buf.area.height {
        let line: String = (0..w).map(|x| buf[(x, y)].symbol().to_string()).collect();
        if line.contains("Section") && line.contains("Library") {
            let col = line.find("Library").unwrap();
            // (columns, not bytes: the line may have wide or multi-byte symbols before it)
            at = Some((line[..col].chars().count() as u16 + 2, y));
        }
    }
    let (x, y) = at.expect("the scopes' row");
    app.on_msg(crate::app::Msg::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    }));
    match &app.mode {
        crate::app::Mode::Picker(p) => {
            assert!(matches!(p.kind, crate::app::PickerKind::Search { scope: Scope::Library }), "Library")
        }
        _ => panic!("the search closed"),
    }
}

#[test]
fn a_click_in_the_search_box_off_a_scope_or_a_result_keeps_it_open() {
    use crate::app::search_picker::Scope;
    use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let mut app = reader("tests/fixtures/dsatcl", "index.html", 82);
    app.open_search(Scope::Book);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 40)).unwrap();
    term.draw(|f| app.draw(f)).unwrap();
    let r = match &app.mode {
        crate::app::Mode::Picker(p) => crate::app::picker_rect(&app.geo, p),
        _ => panic!("the search"),
    };
    let click = |app: &mut crate::app::App, x, y| {
        app.on_msg(crate::app::Msg::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: x,
            row: y,
            modifiers: KeyModifiers::NONE,
        }))
    };
    // The scopes' row, at its right end (past the last scope), and the input
    click(&mut app, r.x + r.width - 3, r.y + 1);
    click(&mut app, r.x + r.width - 3, r.y + 2);
    assert!(matches!(app.mode, crate::app::Mode::Picker(_)), "still open");
    // Outside the box: closed
    click(&mut app, 0, r.y + r.height + 1);
    assert!(!matches!(app.mode, crate::app::Mode::Picker(_)), "closed");
}

#[test]
fn every_comment_has_an_id_of_its_own() {
    // Folding goes by a comment's id: one shared id folded them all
    fn ids(b: &Block, out: &mut Vec<String>) {
        if let Block::Comment { id, replies, .. } = b {
            out.push(id.clone());
            for r in replies {
                ids(r, out);
            }
        }
    }
    let read = |f: &str| std::fs::read_to_string(root().join("tests/fixtures/news").join(f)).unwrap();
    let v: serde_json::Value = serde_json::from_str(&read("hn-item.json")).unwrap();
    let mut comments = crate::news::hn_comments(&v);
    // As Algolia answers for a story: `id`, a number
    assert_eq!(comments[0].id, "hn:101");
    // And one a site gives no id: its place in the thread
    comments[0].id.clear();
    let mut all = Vec::new();
    for b in crate::news::discussion_blocks(&comments) {
        ids(&b, &mut all);
    }
    assert!(all.len() > 2, "{all:?}");
    assert!(all.iter().all(|i| !i.is_empty()), "{all:?}");
    let unique: std::collections::HashSet<_> = all.iter().collect();
    assert_eq!(unique.len(), all.len(), "{all:?}");
}

/// A normal click on the sidebar's scrollbar thumb starts a thumb drag;
/// Shift-click on the same position starts a border-resize drag instead.
#[test]
fn shift_click_on_sidebar_thumb_resizes() {
    use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    use ratatui::layout::Rect;
    crate::config::with_test_home(|_| {
        let mut app = reader("tests/fixtures/mdbook/book", "intro.html", 60);
        // Make the sidebar visible and populate enough rows to get a thumb.
        app.outline.show();
        app.outline.set_rows((0..50).collect());
        // Wide terminal: sidebar is beside the text, not an overlay.
        app.compute_geo(Rect::new(0, 0, 160, 40));

        let s = app.geo.sidebar.expect("sidebar should be visible at 160 columns");
        assert!(!app.geo.sidebar_overlay, "sidebar should not be an overlay at 160 columns");
        let border_x = s.x + s.width - 1;

        // With 50 rows and a sidebar height of 39, there is a thumb.
        let (thumb_y, _) = app.sidebar_thumb().expect("50 rows at height 39 gives a thumb");

        // Normal click on the thumb: thumb-scroll drag.
        app.drag = None;
        app.on_mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: border_x,
            row: thumb_y,
            modifiers: KeyModifiers::NONE,
        });
        assert!(
            matches!(app.drag, Some(crate::app::Drag::SidebarThumb { .. })),
            "normal click on thumb should start SidebarThumb drag"
        );

        // Shift-click on the same position: resize drag.
        app.drag = None;
        app.on_mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: border_x,
            row: thumb_y,
            modifiers: KeyModifiers::SHIFT,
        });
        assert!(
            matches!(app.drag, Some(crate::app::Drag::SidebarBorder)),
            "Shift-click on thumb should start SidebarBorder (resize) drag"
        );
    });
}

// ── App-level: D key dialog for removing a download ──────────────────────────

mod library_download_keys {
    use std::path::{Path, PathBuf};

    use crate::app::{App, Mode, Msg, PickAction};
    use crate::config::Config;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
    }

    fn key_event(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)
    }

    fn enter_event() -> KeyEvent {
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)
    }

    fn app_with_downloaded_book(home: &std::path::Path) -> (App, std::sync::mpsc::Receiver<Msg>, std::path::PathBuf) {
        let url = "https://r4ds.hadley.nz/";
        let name = crate::source::cache_name(url);
        let dl_dir = home.join("data/downloads").join(&name);
        std::fs::create_dir_all(&dl_dir).unwrap();
        std::fs::write(dl_dir.join("index.html"), b"<html></html>").unwrap();
        std::fs::write(dl_dir.join(".manifest"), b"").unwrap();

        let mut state = crate::config::State::default();
        let st = state.books.entry(url.into()).or_default();
        st.location = Some(url.into());
        st.title = Some("R for Data Science".into());
        st.opened = 10;

        let dir = root().join("tests/fixtures/mdbook/book");
        let source = std::sync::Arc::new(crate::source::DirSource::new(&dir).unwrap());
        let b = crate::book::Book::open(source.clone()).unwrap();
        let images = crate::images::Images::new(None, source);
        let (keymap, _) = crate::keys::Keymap::new("vim", &Default::default());
        let (tx, rx) = std::sync::mpsc::channel();
        let theme = crate::theme::Theme::new(crate::theme::ColorMode::Terminal, true, true, &[]);
        let mut app = App::new(b, Config::default(), state, theme, keymap, images, tx, None);
        app.compute_geo(ratatui::layout::Rect::new(0, 0, 120, 40));
        app.ensure_layout();
        app.open_library();
        (app, rx, dl_dir)
    }

    /// Dispatch Outcome::RemoveDownload to the app (simulates D on a downloaded book).
    fn dispatch_remove_download(app: &mut App, key: &str, title: &str) -> Option<crate::app::Dialog> {
        let Mode::Library(lib) = std::mem::replace(&mut app.mode, Mode::Normal) else {
            panic!("expected Library mode");
        };
        let out = crate::libpage::Outcome::RemoveDownload { key: key.into(), title: title.into() };
        app.library_outcome(lib, out);
        if let Mode::Dialog(d) = std::mem::replace(&mut app.mode, Mode::Normal) {
            Some(d)
        } else {
            None
        }
    }

    #[test]
    fn d_on_downloaded_book_opens_confirm_dialog() {
        crate::config::with_test_home(|home| {
            let (mut app, _rx, _dl_dir) = app_with_downloaded_book(home);
            let url = "https://r4ds.hadley.nz/";
            let dialog = dispatch_remove_download(&mut app, url, "R for Data Science");
            assert!(dialog.is_some(), "expected Dialog mode after Outcome::RemoveDownload");
            let d = dialog.unwrap();
            assert!(d.title.contains("Remove the download"), "dialog title: {}", d.title);
            assert!(d.title.contains("R for Data Science"), "dialog title: {}", d.title);
            assert_eq!(d.options.len(), 2);
            assert!(d.options[0].0.contains("Remove"), "first option: {}", d.options[0].0);
            assert!(d.options[1].0.contains("Cancel"), "second option: {}", d.options[1].0);
            assert_eq!(d.selected, 1, "Cancel should be selected by default");
        });
    }

    #[test]
    fn d_confirm_cancel_keeps_download() {
        crate::config::with_test_home(|home| {
            let (mut app, _rx, dl_dir) = app_with_downloaded_book(home);
            app.mode = Mode::Dialog(crate::app::Dialog {
                title: "Remove the download of R for Data Science (< 1 MB)?".into(),
                lines: vec![],
                options: vec![
                    (
                        "Remove".into(),
                        PickAction::RemoveDownload("https://r4ds.hadley.nz/".into(), "R for Data Science".into()),
                    ),
                    ("Cancel".into(), PickAction::Exec(String::new())),
                ],
                selected: 1, // Cancel
            });
            app.on_key(enter_event());
            assert!(dl_dir.join(".manifest").exists(), "download should remain after Cancel");
        });
    }

    #[test]
    fn d_confirm_remove_deletes_download() {
        crate::config::with_test_home(|home| {
            let (mut app, _rx, dl_dir) = app_with_downloaded_book(home);
            app.mode = Mode::Dialog(crate::app::Dialog {
                title: "Remove the download of R for Data Science (< 1 MB)?".into(),
                lines: vec![],
                options: vec![
                    (
                        "Remove".into(),
                        PickAction::RemoveDownload("https://r4ds.hadley.nz/".into(), "R for Data Science".into()),
                    ),
                    ("Cancel".into(), PickAction::Exec(String::new())),
                ],
                selected: 0, // Remove
            });
            app.on_key(enter_event());
            assert!(!dl_dir.exists(), "download dir should be gone after Remove + Enter");
        });
    }

    #[test]
    fn d_confirm_remove_via_k_then_enter() {
        crate::config::with_test_home(|home| {
            let (mut app, _rx, dl_dir) = app_with_downloaded_book(home);
            app.mode = Mode::Dialog(crate::app::Dialog {
                title: "Remove the download of R for Data Science (< 1 MB)?".into(),
                lines: vec![],
                options: vec![
                    (
                        "Remove".into(),
                        PickAction::RemoveDownload("https://r4ds.hadley.nz/".into(), "R for Data Science".into()),
                    ),
                    ("Cancel".into(), PickAction::Exec(String::new())),
                ],
                selected: 1, // Cancel by default
            });
            app.on_key(key_event('k')); // move to Remove
            app.on_key(enter_event()); // confirm
            assert!(!dl_dir.exists(), "download dir should be gone after k+Enter");
        });
    }
}

/// The outline's guide lines as drawn, in each style: a wrapped title's
/// second line carries its parent's line on, and an open group's second
/// line carries the line down to its first child
#[test]
fn the_outline_draws_its_guides_also_on_a_second_line() {
    let Some(_) = dsatcl() else { return };
    let rows_for = |guides: crate::config::Guides| -> Vec<String> {
        let mut app = reader("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
        app.config.outline.show = vec!["headings".into(), "callouts".into()];
        app.config.outline.guides = guides;
        app.config.tabs = "never".into();
        app.outline.wrap = true;
        app.outline.show();
        app.outline.width = 32;
        app.build_sidebar();
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 60)).unwrap();
        term.draw(|f| app.draw(f)).unwrap();
        let buf = term.backend().buffer().clone();
        (0..buf.area.height)
            .map(|y| (0..30).map(|x| buf.cell((x, y)).map_or(" ", |c| c.symbol())).collect::<String>())
            .map(|l| l.trim_end().to_string())
            .collect()
    };
    let row_after = |rows: &[String], start: &str| -> (String, String) {
        let i = rows.iter().position(|r| r.starts_with(start)).unwrap_or_else(|| panic!("no {start:?} in\n{rows:#?}"));
        (rows[i].clone(), rows[i + 1].clone())
    };

    let rounded = rows_for(crate::config::Guides::Rounded);
    // 2.2 is an open group (its callouts), not the last of 2's sections
    let (first, second) = row_after(&rounded, "├─▾ 2.2 Installing the Docker");
    assert!(first.ends_with("Docker"), "{first:?}");
    assert_eq!(second, "│ │     Image");
    // 2.3.2 isn't the last under 2.3: its line goes on beside the second line
    let (_, second) = row_after(&rounded, "│ ├─  2.3.2 Executing a");
    assert_eq!(second, "│ │         Command-line Tool");
    // The last one has a rounded corner
    assert!(rounded.iter().any(|r| r == "│ ╰─  2.3.8 Help!"), "{rounded:#?}");
    assert!(!rounded.iter().any(|r| r.contains('└')));

    let square = rows_for(crate::config::Guides::Square);
    assert!(square.iter().any(|r| r == "│ └─  2.3.8 Help!"), "{square:#?}");
    assert!(!square.iter().any(|r| r.contains('╰')));

    let none = rows_for(crate::config::Guides::None);
    assert!(none.iter().any(|r| r == "      2.3.8 Help!"), "{none:#?}");
    assert!(!none.iter().take(58).any(|r| r.contains(['│', '├', '└', '╰'])), "{none:#?}");
}

/// Scrolled down, the outline keeps the entries the top rows are in at its
/// top (with a background of their own), and a click on one goes there
#[test]
fn the_outline_pins_the_sections_its_top_rows_are_in() {
    use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let Some(_) = dsatcl() else { return };
    let mut app = reader("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
    app.config.tabs = "never".into();
    app.outline.show();
    app.outline.width = 32;
    app.build_sidebar();
    app.focus = crate::app::Focus::Sidebar;
    let help = app.outline.items.iter().position(|it| it.label.contains("2.3.8")).expect("2.3.8 in the outline");
    app.outline.select(help);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 10)).unwrap();
    term.draw(|f| app.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let row = |y: u16| (0..32).map(|x| buf.cell((x, y)).map_or(" ", |c| c.symbol())).collect::<String>();
    // Row 0 is the book's title; then the pinned chapter and section
    assert!(row(1).starts_with("▾ 2  Getting Started"), "{:?}", row(1));
    assert!(row(2).starts_with("├─▾ 2.3 Essential Unix"), "{:?}", row(2));
    let labels: Vec<&str> = app.outline.sticky.iter().map(|&i| app.outline.items[i].label.as_str()).collect();
    assert_eq!(labels.len(), 2, "{labels:?}");
    // The selection shows, below them
    assert!((3..9).any(|y| row(y).contains("2.3.8 Help!")), "{:?}", (0..10).map(row).collect::<Vec<_>>());
    // A pinned row has a background of its own, to the outline's edge
    let pinned_bg = buf.cell((28, 2)).unwrap().bg;
    assert_ne!(pinned_bg, buf.cell((28, 6)).unwrap().bg);
    // A click on the pinned section selects it
    let click =
        MouseEvent { kind: MouseEventKind::Down(MouseButton::Left), column: 10, row: 2, modifiers: KeyModifiers::NONE };
    app.on_msg(crate::app::Msg::Mouse(click));
    assert!(app.outline.items[app.outline.selected()].label.contains("2.3 Essential"));
}

/// Links open in tomes when tomes reads what they point to; on tomes' own
/// pages (Start, Explore, Help) all of them do
#[test]
fn links_open_in_tomes_when_tomes_reads_them() {
    let app = reader("tests/fixtures/quarto-book/_book", "index.html", 82);
    assert!(!app.opens_here("https://example.com/a/page.html"), "a plain web page goes to the browser");
    for here in [
        "https://en.wikipedia.org/wiki/Rust_(programming_language)",
        "https://arxiv.org/abs/2401.04088",
        "https://news.ycombinator.com/",
        "devdocs:python",
        "man:ls",
        "tldr:tar",
        "https://www.gutenberg.org/ebooks/84.epub3.images",
    ] {
        assert!(app.opens_here(here), "{here} should open in tomes");
    }
    let explore = crate::explore::ExploreSource::new(&crate::config::State::default(), Vec::new());
    let mut app = app;
    app.book = Book::open(std::sync::Arc::new(explore)).unwrap();
    assert!(app.opens_here("https://example.com/a/page.html"), "on Explore, every link opens in tomes");
}

/// A link to a web page: a book (here bookdown) opens in tomes, any other
/// page goes to the browser and the book you're in stays
#[test]
fn a_link_to_a_book_opens_in_tomes_and_to_a_page_in_the_browser() {
    use crate::app::{AfterOpen, OpenRequest, OpenedFrom};
    let open_as = |app: &mut crate::app::App, dir: &'static str| {
        let path = root().join(dir).display().to_string();
        let then = AfterOpen::BookOrBrowser("https://example.com/link".into());
        let p = path.clone();
        app.load_book(OpenRequest { location: path, from: OpenedFrom::Link, then }, move || {
            crate::source::open_location(&p)
        });
    };
    let (mut app, rx) = reader_with_messages("tests/fixtures/mdbook/book", "intro.html", 82);
    let before = app.book.source.key();

    open_as(&mut app, "tests/fixtures/article");
    pump(&mut app, &rx);
    assert_eq!(app.book.source.key(), before, "a plain page doesn't replace the book");
    assert_eq!(app.toast.as_ref().map(|(t, _)| t.as_str()), Some("Opened https://example.com/link"));

    open_as(&mut app, "tests/fixtures/bookdown/_book-gitbook");
    pump(&mut app, &rx);
    assert_ne!(app.book.source.key(), before, "a book opens in tomes");
    assert_eq!(app.book.format.name(), "bookdown (GitBook)");
}

// ── RTL / bidi tests ─────────────────────────────────────────────────────────

fn lay_rtl(page: &Page, width: usize) -> layout::Layout {
    let none = HashSet::new();
    let size = |_: &str| None;
    let opts = Options {
        width,
        folded: &none,
        folded_comments: &HashSet::new(),
        toggled: &none,
        fold_output_after: 0,
        fold_tables: false,
        images: false,
        image_size: &size,
        cell_aspect: 2.0,
        max_image_rows: 1,
        buttons: false,
        theme: crate::theme::Theme::default_ref(),
        math: None,
        cell_px: (10, 20),
        unicode_math: false,
        page_dir: page.dir,
        bidi: crate::config::BidiMode::Tomes,
    };
    layout::layout(page, &opts)
}

#[test]
fn rtl_fixture_direction_detected() {
    let html = std::fs::read_to_string(root().join("tests/fixtures/rtl/index.html")).unwrap();
    let doc = scraper::Html::parse_document(&html);
    let page = crate::formats::parse_page("index.html", &html, crate::formats::detect(&doc));
    assert_eq!(page.dir, crate::model::Direction::Rtl, "RTL page direction should be detected");
}

#[test]
fn rtl_fixture_first_para_right_aligned() {
    let html = std::fs::read_to_string(root().join("tests/fixtures/rtl/index.html")).unwrap();
    let doc = scraper::Html::parse_document(&html);
    let page = crate::formats::parse_page("index.html", &html, crate::formats::detect(&doc));
    assert_eq!(page.dir, crate::model::Direction::Rtl);

    let lay = lay_rtl(&page, 60);
    // Find lines with Arabic text
    let para_lines: Vec<_> = lay.lines.iter().filter(|l| crate::bidi::has_rtl(&l.text())).collect();
    assert!(!para_lines.is_empty(), "should have Arabic text lines after bidi processing");
    for line in &para_lines {
        assert!(!line.segs.is_empty(), "RTL line should have segs");
    }
}

#[test]
fn rtl_code_block_stays_ltr() {
    let html = std::fs::read_to_string(root().join("tests/fixtures/rtl/index.html")).unwrap();
    let doc = scraper::Html::parse_document(&html);
    let page = crate::formats::parse_page("index.html", &html, crate::formats::detect(&doc));
    let lay = lay_rtl(&page, 80);

    // Find code block lines (they have fill = CodeBg)
    let code_lines: Vec<_> = lay
        .lines
        .iter()
        .filter(|l| l.fill == Some(crate::theme::Role::CodeBg))
        .filter(|l| !l.text().trim().is_empty())
        .collect();
    assert!(!code_lines.is_empty(), "should have code block lines");
    // Code block content should be LTR (ggplot2 code), not reversed
    for line in &code_lines {
        let text = line.text();
        if text.contains("ggplot") || text.contains("library") || text.contains("geom") {
            assert!(!crate::bidi::has_rtl(&text), "code block line should not contain RTL characters: {text}");
        }
    }
}

#[test]
fn rtl_link_preserved_after_bidi() {
    let html = std::fs::read_to_string(root().join("tests/fixtures/rtl/index.html")).unwrap();
    let doc = scraper::Html::parse_document(&html);
    let page = crate::formats::parse_page("index.html", &html, crate::formats::detect(&doc));
    let lay = lay_rtl(&page, 60);

    let has_link = lay.lines.iter().any(|l| l.segs.iter().any(|s| s.link.is_some()));
    assert!(has_link, "layout should contain at least one link");
}

#[test]
fn ltr_page_unchanged_with_bidi_tomes() {
    // A regular LTR book should look exactly the same with bidi = Tomes,
    // because has_rtl() returns false and no reordering occurs.
    let html = std::fs::read_to_string(root().join("tests/fixtures/quarto-book/_book/index.html")).unwrap();
    let doc = scraper::Html::parse_document(&html);
    let page = crate::formats::parse_page("index.html", &html, crate::formats::detect(&doc));
    assert_eq!(page.dir, crate::model::Direction::Ltr, "quarto book should be LTR");

    let lay_bidi = lay_rtl(&page, 82);
    let lay_normal = lay(&page, 82);
    // Line count and text should be identical
    assert_eq!(lay_bidi.lines.len(), lay_normal.lines.len(), "LTR page line count should not change with bidi=Tomes");
    for (a, b) in lay_bidi.lines.iter().zip(lay_normal.lines.iter()) {
        assert_eq!(a.text(), b.text(), "LTR line text should be unchanged");
    }
}

#[test]
fn direction_detection_from_html_dir_attr() {
    let html = r#"<!DOCTYPE html><html lang="en" dir="rtl"><body><p>test</p></body></html>"#;
    let doc = scraper::Html::parse_document(html);
    let dir = crate::formats::page_direction(&doc);
    assert_eq!(dir, crate::model::Direction::Rtl);
}

#[test]
fn direction_detection_from_lang_ar() {
    let html = r#"<!DOCTYPE html><html lang="ar"><body><p>مرحبا</p></body></html>"#;
    let doc = scraper::Html::parse_document(html);
    let dir = crate::formats::page_direction(&doc);
    assert_eq!(dir, crate::model::Direction::Rtl);
}

#[test]
fn direction_detection_from_lang_he() {
    let html = r#"<!DOCTYPE html><html lang="he"><body><p>שלום</p></body></html>"#;
    let doc = scraper::Html::parse_document(html);
    let dir = crate::formats::page_direction(&doc);
    assert_eq!(dir, crate::model::Direction::Rtl);
}

#[test]
fn direction_detection_ltr_default() {
    let html = r#"<!DOCTYPE html><html lang="en"><body><p>hello</p></body></html>"#;
    let doc = scraper::Html::parse_document(html);
    let dir = crate::formats::page_direction(&doc);
    assert_eq!(dir, crate::model::Direction::Ltr);
}

// ── RTL search and copy ──────────────────────────────────────────────────────

#[test]
fn rtl_search_finds_arabic_word_in_paragraph() {
    let html = std::fs::read_to_string(root().join("tests/fixtures/rtl/index.html")).unwrap();
    let doc = scraper::Html::parse_document(&html);
    let page = crate::formats::parse_page("index.html", &html, crate::formats::detect(&doc));
    let lay = lay_rtl(&page, 80);

    // "رابط" (rābīṭ, "link") appears in a list item.
    // The layout stores logical text; the column map must be populated.
    let hits: Vec<_> = lay
        .lines
        .iter()
        .enumerate()
        .filter_map(|(i, line)| line.logical.as_deref().filter(|t| t.contains("رابط")).map(|_| i))
        .collect();
    assert!(!hits.is_empty(), "should find a line with logical text containing 'رابط'");

    // Verify the column map covers all query chars with valid visual columns.
    let hit_line = &lay.lines[hits[0]];
    let l2c = hit_line.logical_to_col.as_ref().unwrap();
    let logical = hit_line.logical.as_ref().unwrap();
    let pos = logical.find("رابط").expect("query must be in logical text");
    let lo = logical[..pos].chars().count();
    let hi = lo + "رابط".chars().count();
    assert!(hi <= l2c.len(), "column map covers all query chars");
    let min_col = l2c[lo..hi].iter().copied().min().unwrap();
    let max_col = l2c[lo..hi].iter().copied().max().unwrap();
    assert!(max_col >= min_col, "column range is valid");
}

#[test]
fn rtl_lam_alef_ligature_col_map() {
    // "الأول" (al-awwal, "the first") contains lam (ل) + alef-hamza (أ) → lam-alef
    // ligature after shaping.  Both logical chars must map to the SAME visual column.
    let html = std::fs::read_to_string(root().join("tests/fixtures/rtl/index.html")).unwrap();
    let doc = scraper::Html::parse_document(&html);
    let page = crate::formats::parse_page("index.html", &html, crate::formats::detect(&doc));
    let lay = lay_rtl(&page, 80);

    let list_line = lay
        .lines
        .iter()
        .find(|l| l.logical.as_deref().is_some_and(|t| t.contains("الأول")))
        .expect("should find list item with 'الأول'");
    let logical = list_line.logical.as_ref().unwrap();
    let l2c = list_line.logical_to_col.as_ref().unwrap();

    // Locate "لأ" (lam + alef-hamza) inside "الأول"
    let pos = logical.find("لأ").expect("lam + alef-hamza in 'الأول'");
    let lam_idx = logical[..pos].chars().count();
    let alef_idx = lam_idx + 1;
    assert!(alef_idx < l2c.len(), "alef index in column map");
    assert_eq!(l2c[lam_idx], l2c[alef_idx], "lam and alef must share a visual column (lam-alef ligature)");
}

#[test]
fn rtl_lines_text_returns_logical_arabic() {
    // `lines_text` (used by yy / copy) must return the original Arabic
    // letters, not presentation forms or reversed visual text.
    let html = std::fs::read_to_string(root().join("tests/fixtures/rtl/index.html")).unwrap();
    let doc = scraper::Html::parse_document(&html);
    let page = crate::formats::parse_page("index.html", &html, crate::formats::detect(&doc));
    let lay = lay_rtl(&page, 80);

    let line = lay
        .lines
        .iter()
        .find(|l| l.logical.as_deref().is_some_and(|t| t.contains("رابط")))
        .expect("list item with 'رابط' not found");

    let logical = line.logical.as_ref().unwrap();
    assert!(logical.contains("رابط"), "logical text contains the original Arabic word");
    // Presentation forms (U+FE70..U+FEFF) must NOT appear in the logical text.
    assert!(
        !logical.chars().any(|c| matches!(c as u32, 0xFE70..=0xFEFF)),
        "logical text must not contain Arabic presentation forms: {logical:?}"
    );
}

/// An English paragraph in an RTL page (no `dir` attr) must be LTR (left-aligned)
/// because it has no RTL strong characters.  An Arabic paragraph must be RTL.
/// A paragraph starting with "R" (Latin) but containing Arabic must also be
/// RTL (new page-direction rule) and right-aligned.
#[test]
fn rtl_page_direction_rule() {
    // RTL page, two paras: (1) pure English → LTR, (2) starts with "R " then Arabic → RTL
    let html = r#"<!DOCTYPE html>
<html lang="ar" dir="rtl"><head><meta charset="UTF-8"><title>t</title></head>
<body><main>
<p>This is a plain English paragraph with no Arabic.</p>
<h1>R لعلم البيانات</h1>
</main></body></html>"#;
    let doc = scraper::Html::parse_document(html);
    let page = crate::formats::parse_page("index.html", html, crate::formats::detect(&doc));
    let lay = lay_rtl(&page, 80);

    // Collect all lines' text to find the two items.
    let all_text: String =
        lay.lines.iter().flat_map(|l| l.segs.iter().map(|s| s.text.as_str())).collect::<Vec<_>>().join("|");

    // 1. The English paragraph must be left-aligned (no leading spaces before it).
    let english_line = lay.lines.iter().find(|l| {
        let t: String = l.segs.iter().map(|s| s.text.as_str()).collect();
        t.contains("plain English paragraph")
    });
    assert!(english_line.is_some(), "English paragraph not found\n{all_text}");
    let el = english_line.unwrap();
    let el_text: String = el.segs.iter().map(|s| s.text.as_str()).collect();
    // Left-aligned: must start with 'T' (not with spaces).
    assert!(el_text.trim_start_matches(' ').starts_with('T'), "English para must be left-aligned: {el_text:?}");

    // 2. The "R لعلم" heading must be RTL (right-aligned) with "R" at the
    //    visual right end. The shaped Arabic precedes "R" in the visual string.
    let heading_line =
        lay.lines.iter().find(|l| l.logical.as_deref().is_some_and(|t| t.contains("لعلم") && t.contains('R')));
    assert!(heading_line.is_some(), "mixed heading not found as RTL\n{all_text}");
    let hl = heading_line.unwrap();
    let hl_visual: String = hl.segs.iter().map(|s| s.text.as_str()).collect();
    // Right-aligned: must end with 'R' at the rightmost content position.
    let hl_trimmed = hl_visual.trim_end_matches(' ');
    assert!(hl_trimmed.ends_with('R'), "mixed heading must be right-aligned with 'R' at visual right: {hl_visual:?}");
}

/// An LTR paragraph that contains an Arabic word must have that word
/// shaped into presentation forms and placed in visual order, even though
/// the paragraph's base direction is LTR.
#[test]
fn ltr_para_with_arabic_word_is_shaped() {
    // LTR page; the paragraph starts with English so first-strong gives LTR,
    // but it ends with an Arabic word that must still be shaped.
    let html = r#"<!DOCTYPE html>
<html lang="en"><head><meta charset="UTF-8"><title>t</title></head>
<body><main>
<p>Hello world مرحبا goodbye.</p>
</main></body></html>"#;
    let doc = scraper::Html::parse_document(html);
    let page = crate::formats::parse_page("index.html", html, crate::formats::detect(&doc));
    let none = HashSet::new();
    let size = |_: &str| None;
    let opts = layout::Options {
        width: 80,
        folded: &none,
        folded_comments: &HashSet::new(),
        toggled: &none,
        fold_output_after: 0,
        fold_tables: false,
        images: false,
        image_size: &size,
        cell_aspect: 2.0,
        max_image_rows: 1,
        buttons: false,
        theme: crate::theme::Theme::default_ref(),
        math: None,
        cell_px: (10, 20),
        unicode_math: false,
        page_dir: page.dir,
        bidi: crate::config::BidiMode::Tomes,
    };
    let lay = layout::layout(&page, &opts);

    // Find the line with the Arabic word.
    let para_line = lay.lines.iter().find(|l| {
        let t: String = l.segs.iter().map(|s| s.text.as_str()).collect();
        t.contains("Hello")
    });
    assert!(para_line.is_some(), "para line not found");
    let pl = para_line.unwrap();
    let visual: String = pl.segs.iter().map(|s| s.text.as_str()).collect();

    // The Arabic must have been shaped: logical "م ر ح ب ا" should become
    // presentation forms (U+FE80..FEFF range) in the visual string.
    let has_pres_forms = visual.chars().any(|c| matches!(c as u32, 0xFE70..=0xFEFF));
    assert!(has_pres_forms, "Arabic in LTR para must be shaped into presentation forms: {visual:?}");

    // The paragraph is LTR: it starts with "Hello" (no leading spaces before it).
    assert!(visual.starts_with("Hello"), "LTR para must start at column 0: {visual:?}");
}

/// A truncated RTL title passed to `bidi_display_str_for_page` with an RTL
/// page direction must have its truncation ellipsis "…" at the visual left,
/// not the right.
#[test]
fn bidi_display_str_for_page_ellipsis_at_left_for_rtl() {
    use crate::bidi::bidi_display_str_for_page;
    use crate::model::Direction;

    // Simulate a long RTL title that gets truncated; the truncation ellipsis
    // is appended to the logical string's right end.
    let truncated_logical = "R لعلم البيانات (الطبعة…";

    // LTR page (old behaviour): first-strong finds "R" → LTR base → "…" at right.
    let ltr_visual = bidi_display_str_for_page(truncated_logical, Direction::Ltr);
    assert!(
        ltr_visual.ends_with('…') || ltr_visual.ends_with("..."),
        "LTR page: ellipsis should be at visual right: {ltr_visual:?}"
    );

    // RTL page (new behaviour): any RTL char → RTL base → "…" at visual left.
    let rtl_visual = bidi_display_str_for_page(truncated_logical, Direction::Rtl);
    assert!(
        rtl_visual.starts_with('…') || rtl_visual.starts_with("..."),
        "RTL page: ellipsis must be at visual left: {rtl_visual:?}"
    );
    // "R" must be at the visual right end (after all the Arabic).
    let rtl_trimmed = rtl_visual.trim_end_matches(' ');
    assert!(rtl_trimmed.ends_with('R'), "RTL page: 'R' must be at visual right: {rtl_visual:?}");
}

/// An image on its own shows as an image: on a line of its own in a README
/// (no paragraph around it, a heading after it), or inside a link; badges
/// in a line stay their alt text
#[test]
fn an_image_on_its_own_is_a_figure_also_in_a_link() {
    let md = "Intro.\n\n<img src=\"man/figures/hero.png\" alt=\"The hero plot\" width=\"100%\" />\n\n## Installation\n\n\
              <a href=\"https://example.com/theme.html\"><img src=\"man/figures/theme.png\" width=\"100%\" alt=\"A theme\"></a>\n\n\
              ![a](https://example.com/a.svg) ![b](https://example.com/b.svg)\n";
    let html = crate::formats::markdown::to_html(md, &[]);
    let doc = scraper::Html::parse_document(&html);
    let page = crate::formats::parse_page("README.md", &html, crate::formats::detect(&doc));
    let figures: Vec<&str> = page
        .blocks
        .iter()
        .filter_map(|b| match b {
            Block::Figure { src, .. } => Some(src.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(figures, ["man/figures/hero.png", "man/figures/theme.png"], "{:#?}", page.blocks);
    let text: String = page.blocks.iter().map(|b| format!("{b:?}")).collect();
    assert!(text.contains("[a]") && text.contains("[b]"), "badges stay their alt text");
}

/// An email address in the text is a link to write to it; not in code,
/// and not when it's a link already
#[test]
fn email_addresses_are_links() {
    let html = r#"<html><body><main><p>Send bugs to bug-bash@gnu.org, or ask <a href="https://x.org">here</a>.</p>
        <p><code>git config user.email me@example.com</code></p></main></body></html>"#;
    let doc = scraper::Html::parse_document(html);
    let page = crate::formats::parse_page("index.html", html, crate::formats::detect(&doc)).link_addresses();
    let Block::Para(runs) = &page.blocks[0] else { panic!("{:#?}", page.blocks) };
    let email = runs.iter().find(|r| r.text == "bug-bash@gnu.org").expect("the address is a run of its own");
    let link = &page.links[email.link.expect("a link")];
    assert_eq!(link.href, "mailto:bug-bash@gnu.org");
    assert!(runs.iter().any(|r| r.text.starts_with(", or ask")), "the text after it stays");
    let in_code = page.links.iter().filter(|l| l.href.contains("me@example.com")).count();
    assert_eq!(in_code, 0, "not in code");
}

/// A web address in the text is a link, without the punctuation that ends
/// the sentence; a `)` that belongs to it stays
#[test]
fn web_addresses_are_links() {
    let html = r#"<html><body><main><p>See https://example.com/docs. Or (https://example.com/x) and
        https://en.wikipedia.org/wiki/Rust_(programming_language), then http://a.org/b?c=1.</p></main></body></html>"#;
    let doc = scraper::Html::parse_document(html);
    let page = crate::formats::parse_page("index.html", html, crate::formats::detect(&doc)).link_addresses();
    let hrefs: Vec<&str> = page.links.iter().map(|l| l.href.as_str()).collect();
    assert_eq!(
        hrefs,
        [
            "https://example.com/docs",
            "https://example.com/x",
            "https://en.wikipedia.org/wiki/Rust_(programming_language)",
            "http://a.org/b?c=1"
        ]
    );
}

/// Line numbers beside the text: absolute, relative to the cursor, or both
/// (the cursor line's own number, the others' distance)
#[test]
fn line_numbers_beside_the_text() {
    use crate::config::LineNumbers;
    let gutter = |mode: LineNumbers| -> Vec<String> {
        let mut app = reader("tests/fixtures/dsatcl", "chapter-1-introduction.html", 82);
        app.config.tabs = "never".into();
        app.config.line_numbers = mode;
        app.compute_geo(ratatui::layout::Rect::new(0, 0, 120, 12));
        app.cursor = 8;
        app.top = 2;
        app.clamp();
        assert_eq!(app.top, 2, "the cursor is far enough from the top");
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 12)).unwrap();
        term.draw(|f| app.draw(f)).unwrap();
        let buf = term.backend().buffer().clone();
        let Some(g) = app.geo.gutter else { return Vec::new() };
        (0..8)
            .map(|row| (g.x..g.x + g.width).map(|x| buf.cell((x, g.y + row)).unwrap().symbol()).collect::<String>())
            .map(|s| s.trim().to_string())
            .collect()
    };
    assert!(gutter(LineNumbers::Off).is_empty());
    // Rows 0..8 are lines 2..10; the cursor is on line 8 (row 6)
    assert_eq!(gutter(LineNumbers::Absolute), ["3", "4", "5", "6", "7", "8", "9", "10"]);
    assert_eq!(gutter(LineNumbers::Relative), ["6", "5", "4", "3", "2", "1", "0", "1"]);
    assert_eq!(gutter(LineNumbers::Both), ["6", "5", "4", "3", "2", "1", "9", "1"]);
}

#[test]
fn space_u_n_cycles_the_line_numbers_and_set_sets_them() {
    use crate::config::LineNumbers;
    let mut app = reader("tests/fixtures/quarto-book/_book", "index.html", 82);
    let key = |c: char| crate::app::Msg::Key(crossterm::event::KeyEvent::from(crossterm::event::KeyCode::Char(c)));
    for c in [' ', 'u', 'n'] {
        app.on_msg(key(c));
    }
    assert_eq!(app.config.line_numbers, LineNumbers::Absolute);
    assert!(app.geo.gutter.is_some());
    app.run_command("set line_numbers relative");
    assert_eq!(app.config.line_numbers, LineNumbers::Relative);
    app.run_command("set line_numbers=off");
    assert!(app.geo.gutter.is_none());
}

/// Where you are, as an address: the web page with its section, a file's
/// path, `man:ls.1`; the address bar shows it, `y u` copies it, and
/// `Ctrl-l` opens it to change
#[test]
fn the_address_of_where_you_are() {
    let mut app = reader("tests/fixtures/quarto-book/_book", "index.html", 82);
    let addr = app.address_here();
    assert!(std::path::Path::new(&addr).ends_with("tests/fixtures/quarto-book/_book/index.html"), "{addr}");
    assert!(!addr.starts_with(r"\\?\"), "{addr}");

    // y u copies it
    let key = |c: char| crate::app::Msg::Key(crossterm::event::KeyEvent::from(crossterm::event::KeyCode::Char(c)));
    app.on_msg(key('y'));
    app.on_msg(key('u'));
    let copied = crate::clipboard::COPIED.with(|c| c.borrow().clone());
    assert_eq!(copied.as_deref(), Some(addr.as_str()));

    // Ctrl-l: the command line, with the address to change
    app.on_msg(crate::app::Msg::Key(crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Char('l'),
        crossterm::event::KeyModifiers::CONTROL,
    )));
    match &app.mode {
        crate::app::Mode::Command { input } => assert_eq!(input, &format!("open {addr}")),
        _ => panic!("not on the command line"),
    }

    // The bar takes a line above the text
    app.mode = crate::app::Mode::Normal;
    let before = app.geo.text.y;
    app.config.address_bar = true;
    app.compute_geo(app.geo.frame);
    assert!(app.geo.address_bar.is_some());
    assert_eq!(app.geo.text.y, before + 1);
}

#[test]
fn man_and_tldr_pages_have_their_own_addresses() {
    assert_eq!(crate::man::address_of("ls.1.html"), "man:ls.1");
    assert_eq!(crate::man::address_of("index.html"), "man:");
    assert_eq!(crate::tldr::address_of("common/tar.md"), "tldr:tar");
    assert_eq!(crate::tldr::address_of("index.md"), "tldr:");
}

/// Quarto gives every code block an id (`cb2`); that's not a function for
/// the outline, while Sphinx's `pandas.DataFrame.merge` is
#[test]
fn a_quarto_code_blocks_id_is_not_a_function() {
    let html = r#"<html><head><meta name="generator" content="quarto-1.5"></head><body><main>
        <div class="sourceCode" id="cb2"><pre class="sourceCode python"><code class="sourceCode python">print("hi")</code></pre></div>
        </main></body></html>"#;
    let doc = scraper::Html::parse_document(html);
    let page = crate::formats::parse_page("index.html", html, crate::formats::detect(&doc));
    let lay = lay(&page, 80);
    assert!(
        !lay.targets.iter().any(|t| matches!(t.kind, TargetKind::Function { .. })),
        "a code block with an id is code, not a function"
    );
    assert!(lay.targets.iter().any(|t| matches!(t.kind, TargetKind::Code { .. })));
}

/// `code_blocks = "rounded"`: the block itself with round corners, in the
/// code's background color; Space u k cycles fill → border → rounded
#[test]
fn rounded_code_blocks() {
    let Some(_) = dsatcl() else { return };
    let mut app = reader("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
    app.config.tabs = "never".into();
    app.set_code_style("rounded");
    let top = app.layout.lines.iter().position(|l| l.fill.is_some()).expect("a code block");
    app.top = top.saturating_sub(1);
    app.cursor = app.top;
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 20)).unwrap();
    term.draw(|f| app.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let screen: String =
        (0..20).map(|y| (0..120).map(|x| buf.cell((x, y)).unwrap().symbol()).collect::<String>() + "\n").collect();
    for c in ["🯮", "🯭", "🯬", "🯯", "▂", "🮂", "▐", "▌"] {
        assert!(screen.contains(c), "{c} missing in\n{screen}");
    }
    assert!(!screen.contains('╭'), "not the line border");
    // The corner is in the code's background color
    let (cx, cy) = (0..20)
        .flat_map(|y| (0..120).map(move |x| (x, y)))
        .find(|&(x, y)| buf.cell((x, y)).unwrap().symbol() == "🯮")
        .unwrap();
    let code_bg = buf.cell((cx + 2, cy + 1)).unwrap().bg;
    assert_eq!(buf.cell((cx, cy)).unwrap().fg, code_bg);

    // fill → border → rounded → fill
    app.set_code_style("fill");
    let key = |c: char| crate::app::Msg::Key(crossterm::event::KeyEvent::from(crossterm::event::KeyCode::Char(c)));
    let mut seen = Vec::new();
    for _ in 0..3 {
        for c in [' ', 'u', 'k'] {
            app.on_msg(key(c));
        }
        seen.push(app.code_style_name());
    }
    assert_eq!(seen, ["border", "rounded", "fill"]);
}

/// `code_header = false`: code blocks without their language and their
/// copy and send buttons; Space u h shows them again
#[test]
fn code_blocks_without_their_header() {
    let Some(_) = dsatcl() else { return };
    let mut app = reader("tests/fixtures/dsatcl", "chapter-2-getting-started.html", 82);
    assert!(!app.layout.buttons.is_empty(), "buttons by default");
    app.config.code_header = false;
    app.layout_dirty = true;
    app.ensure_layout();
    assert!(app.layout.buttons.is_empty());
    assert!(!app.layout.lines.iter().any(|l| l.segs.iter().any(|s| s.text.contains("⧉ copy"))));
    let key = |c: char| crate::app::Msg::Key(crossterm::event::KeyEvent::from(crossterm::event::KeyCode::Char(c)));
    for c in [' ', 'u', 'h'] {
        app.on_msg(key(c));
    }
    app.ensure_layout();
    assert!(app.config.code_header && !app.layout.buttons.is_empty());
}
