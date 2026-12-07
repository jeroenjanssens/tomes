//! The Help page (`tomes:help`): every key by group, the commands,
//! and a link to the user guide.
//!
//! Built as the model directly (like the welcome page), so links,
//! search, and the outline work. The outline lists the groups, so
//! you can jump to "Moving" or "Searching" directly.
//!
//! The quick `?` popup is kept as is; this page is the full reference.

pub const KEY: &str = "tomes:help";

use crate::config::enabled;
use crate::keys::{action_service, groups, Keymap};
use crate::model::build::{dim, linked, PageBuilder};
use crate::model::{Align, Block, Cell, Run, Style, Table};
use crate::source::Source;

// ───────────────────────────────────────────── key-row builder

fn key_cell(text: impl Into<String>) -> Cell {
    Cell {
        runs: vec![Run::styled(text, Style { code: true, ..Style::default() })],
        align: Align::Left,
        colspan: 1,
        header: false,
    }
}

fn desc_cell(text: impl Into<String>) -> Cell {
    Cell { runs: vec![Run::plain(text)], align: Align::Left, colspan: 1, header: false }
}

fn key_table(rows: Vec<[Cell; 2]>) -> Block {
    let rows = rows.into_iter().map(|[k, v]| vec![k, v]).collect();
    Block::Table(Table { caption: Vec::new(), header_rows: 0, rows, collapsed: false })
}

// ───────────────────────────────────────────── source

/// The key table for a group: (keys string, description)
struct KeyRow {
    keys: String,
    desc: &'static str,
}

/// Pre-compute the key rows from the keymap at construction time, so the
/// source doesn't need to hold a reference to the keymap.
fn collect_key_rows(keymap: &Keymap) -> Vec<(&'static str, Vec<KeyRow>)> {
    groups()
        .iter()
        .filter_map(|(title, actions)| {
            let rows: Vec<KeyRow> = actions
                .iter()
                .filter_map(|a| {
                    if let Some(svc) = action_service(*a) {
                        if !enabled(svc) {
                            return None;
                        }
                    }
                    let keys = keymap.keys_for(*a);
                    if keys.is_empty() {
                        return None;
                    }
                    Some(KeyRow { keys: keys.join(", "), desc: a.help() })
                })
                .collect();
            if rows.is_empty() {
                None
            } else {
                Some((*title, rows))
            }
        })
        .collect()
}

pub struct HelpSource {
    /// Pre-built key rows for each group.
    key_rows: Vec<(&'static str, Vec<KeyRow>)>,
}

impl HelpSource {
    pub fn new(keymap: &Keymap) -> Self {
        HelpSource { key_rows: collect_key_rows(keymap) }
    }

    pub(crate) fn build_page(&self) -> crate::model::Page {
        let mut b = PageBuilder::new("index.html");
        b = b.h(1, "Keys");

        // ── Key groups ────────────────────────────────────────────────────────
        for (title, rows) in &self.key_rows {
            let table_rows: Vec<[Cell; 2]> = rows.iter().map(|r| [key_cell(&r.keys), desc_cell(r.desc)]).collect();
            b = b.h(2, *title);
            b = b.push(key_table(table_rows));
        }

        // ── Outline ───────────────────────────────────────────────────────────
        b = b.h(2, "Outline");
        let outline_rows: &[(&str, &str)] = &[
            ("Space E", "Move to the outline (or back to the text)"),
            ("Space e", "Show or hide the outline"),
            ("Ctrl-w h", "Move to the outline"),
            ("j / k", "Move down or up"),
            ("Enter", "Open the selected chapter"),
            ("l", "Open a group or navigate to a leaf"),
            ("h", "Collapse a group or go to its parent"),
            ("za", "Fold or unfold a section"),
            ("zM / zR", "Fold or unfold all sections"),
            ("/", "Filter outline items as you type · Esc clears"),
            ("Esc / Tab / q", "Back to the text"),
        ];
        b = b.push(key_table(outline_rows.iter().map(|(k, v)| [key_cell(*k), desc_cell(*v)]).collect()));

        // ── Mouse ─────────────────────────────────────────────────────────────
        b = b.h(2, "Mouse");
        let mouse_rows: &[(&str, &str)] = &[
            ("Wheel", "Scroll the text, the outline, or the terminal"),
            ("Click in outline", "Give the outline focus (then j/k/Enter to navigate)"),
            ("Click in text", "Follow a link, fold a heading, open a figure, use ⧉ copy and ▶ send"),
            ("Drag", "Select lines and copy them; resize the outline and the terminal"),
            ("Right click", "Copy the commands of a block"),
            ("Shift-drag", "Let the terminal select text (or turn the mouse off)"),
        ];
        b = b.push(key_table(mouse_rows.iter().map(|(k, v)| [key_cell(*k), desc_cell(*v)]).collect()));

        // ── Commands ──────────────────────────────────────────────────────────
        b = b.h(2, "Commands (:)");
        let cmd_rows: &[(&str, &str)] = &[
            (":5  :chapter scrubbing", "Open a chapter by number or name"),
            (":tool jq", "Look up a tool"),
            (":open https://r4ds.hadley.nz/", "Open another book (a URL or a path)"),
            (":find text", "Search the whole book"),
            (":colors book|terminal  :light  :dark", "Colors"),
            (":code border|fill", "Code blocks with a border or a background"),
            (":target tmux|terminal|clipboard", "Where commands go"),
            (":run docker|local", "What the terminal runs"),
            (":width 100  :set fold=20  :set mouse=off", "Settings"),
            (":fold  :unfold  :bookmarks  :web  :q", ""),
        ];
        b = b.push(key_table(cmd_rows.iter().map(|(k, v)| [key_cell(*k), desc_cell(*v)]).collect()));

        // ── Terminal ──────────────────────────────────────────────────────────
        b = b.h(2, "Terminal");
        let term_rows: &[(&str, &str)] = &[
            ("Ctrl-w w", "Switch between the book and the terminal"),
            ("Ctrl-w .", "Send Ctrl-w to the terminal"),
            ("Ctrl-w c", "Close the terminal"),
            ("Shift-PageUp", "Scroll back"),
        ];
        b = b.push(key_table(term_rows.iter().map(|(k, v)| [key_cell(*k), desc_cell(*v)]).collect()));

        // ── User guide ────────────────────────────────────────────────────────
        b = b.rule();
        let idx = b.external("https://tomes.jeroenjanssens.com");
        b = b.para(vec![dim("User guide: "), linked("tomes.jeroenjanssens.com", idx)]);

        b.build()
    }
}

impl Source for HelpSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        (path == "index.html").then(|| {
            b"<html><head><title>Keys</title></head>\
              <body><main><h1>Keys</h1></main></body></html>"
                .to_vec()
        })
    }

    fn key(&self) -> String {
        KEY.to_string()
    }

    fn page(&self, path: &str) -> Option<crate::model::Page> {
        (path == "index.html").then(|| self.build_page())
    }
}

// ───────────────────────────────────────────── unit tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Keymap;
    use std::collections::HashMap;

    fn default_keymap() -> Keymap {
        Keymap::new("vim", &HashMap::new()).0
    }

    fn page_headings(page: &crate::model::Page) -> Vec<String> {
        page.blocks
            .iter()
            .filter_map(|b| match b {
                Block::Heading { runs, .. } => Some(runs.iter().map(|r| r.text.clone()).collect::<String>()),
                _ => None,
            })
            .collect()
    }

    fn page_text(page: &crate::model::Page) -> String {
        let mut out = String::new();
        for b in &page.blocks {
            match b {
                Block::Heading { runs, .. } | Block::Para(runs) => {
                    for r in runs {
                        out.push_str(&r.text);
                    }
                    out.push(' ');
                }
                Block::Table(t) => {
                    for row in &t.rows {
                        for cell in row {
                            for r in &cell.runs {
                                out.push_str(&r.text);
                                out.push(' ');
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        out
    }

    #[test]
    fn help_page_has_groups_as_headings() {
        crate::config::with_test_home(|_| {
            let km = default_keymap();
            let src = HelpSource::new(&km);
            let page = src.build_page();
            let headings = page_headings(&page);
            assert!(headings.iter().any(|h| h == "Moving"), "Moving group missing; got: {headings:?}");
            assert!(headings.iter().any(|h| h == "Searching"), "Searching group missing");
            assert!(headings.iter().any(|h| h == "Links and references"), "Links group missing");
        });
    }

    #[test]
    fn help_page_outline_lists_groups() {
        crate::config::with_test_home(|_| {
            let km = default_keymap();
            let src = HelpSource::new(&km);
            let page = src.build_page();
            let headings = page_headings(&page);
            // The outline would list these h2 headings
            assert!(headings.iter().any(|h| h == "Outline"), "Outline section missing");
            assert!(headings.iter().any(|h| h == "Commands (:)"), "Commands section missing");
        });
    }

    #[test]
    fn help_page_has_user_guide_link() {
        crate::config::with_test_home(|_| {
            let km = default_keymap();
            let src = HelpSource::new(&km);
            let page = src.build_page();
            let has_link = page.links.iter().any(|l| l.href.contains("tomes.jeroenjanssens.com"));
            assert!(has_link, "user guide link missing");
        });
    }

    #[test]
    fn remapped_key_shows_in_help_page() {
        crate::config::with_test_home(|_| {
            use crate::keys::KeyValue;
            let extra: HashMap<String, KeyValue> =
                [("back".to_string(), KeyValue::Many(vec!["ctrl-b".to_string()]))].into_iter().collect();
            let km = Keymap::new("vim", &extra).0;
            let src = HelpSource::new(&km);
            let page = src.build_page();
            let text = page_text(&page);
            assert!(
                text.contains("Ctrl-b"),
                "remapped back key not in help page; text snippet: {}",
                &text[..200.min(text.len())]
            );
        });
    }

    #[test]
    fn help_source_key_is_correct() {
        crate::config::with_test_home(|_| {
            let km = default_keymap();
            let src = HelpSource::new(&km);
            assert_eq!(src.key(), KEY);
        });
    }
}
