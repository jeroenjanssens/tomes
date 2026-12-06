//! Table layout.

use unicode_width::UnicodeWidthStr;

use crate::model::{runs_text, Align, Table};
use crate::style::{Border, Element};
use crate::theme::Role;

use super::{Builder, Ctx, LineOpts, Seg, TargetKind};

impl<'a> Builder<'a> {
    pub(super) fn table(&mut self, table: &Table, ctx: &mut Ctx, unit: u32) {
        let start = self.out.lines.len();
        let foldable = self.opts.fold_tables;
        let folded = foldable && (table.collapsed ^ self.opts.toggled.contains(&unit));
        let t = self.add_target(
            TargetKind::Table {
                tsv: table.to_tsv(),
                caption: runs_text(&table.caption),
                foldable,
                default_folded: table.collapsed,
            },
            start,
        );
        self.cur_target = Some(t);
        if folded {
            // Folded: show a one-line summary
            let n_rows = table.rows.len().saturating_sub(table.header_rows);
            let n_cols = table.columns();
            let label = if !table.caption.is_empty() {
                runs_text(&table.caption)
            } else if let Some(first_row) = table.rows.first() {
                // Use header cell text, or first row cells if no headers
                first_row
                    .iter()
                    .take(4)
                    .map(|c| runs_text(&c.runs))
                    .filter(|s| !s.trim().is_empty())
                    .collect::<Vec<_>>()
                    .join(" · ")
            } else {
                String::new()
            };
            // One line (a caption can have line breaks)
            let label = label.split_whitespace().collect::<Vec<_>>().join(" ");
            let summary = if label.is_empty() {
                format!("▸ Table  · {} rows × {} cols", n_rows, n_cols)
            } else {
                format!("▸ Table: {}  · {} rows × {} cols", label, n_rows, n_cols)
            };
            self.emit(ctx, vec![Seg::new(summary, Role::Placeholder)], LineOpts::default());
            self.close_target(t);
            return;
        }
        if !table.caption.is_empty() {
            self.para(&table.caption, ctx, Role::TableCaption, Element::TableCaption);
        }
        let n = table.columns();
        if n == 0 {
            self.close_target(t);
            return;
        }
        let avail = ctx.avail();
        // Natural and minimal width per column (cells that span columns
        // are spread over them)
        let mut natural = vec![1usize; n];
        let mut minimal = vec![1usize; n];
        for row in &table.rows {
            let mut c = 0;
            for cell in row {
                let span = cell.colspan.max(1).min(n - c.min(n - 1));
                let text = runs_text(&cell.runs);
                let nat = text.split('\n').map(|l| l.width()).max().unwrap_or(0);
                let min = text.split_whitespace().map(|w| w.width()).max().unwrap_or(0).min(24);
                if span == 1 && c < n {
                    natural[c] = natural[c].max(nat);
                    minimal[c] = minimal[c].max(min);
                }
                c += span;
            }
        }
        let overhead = 3 * n + 1;
        let budget = avail.saturating_sub(overhead);
        let nat_total: usize = natural.iter().sum();
        let min_total: usize = minimal.iter().sum();
        let widths: Vec<usize> = if nat_total <= budget {
            natural.clone()
        } else if min_total <= budget {
            let extra = budget - min_total;
            let want: usize = natural.iter().zip(&minimal).map(|(a, b)| a - b).sum();
            let mut w: Vec<usize> = minimal
                .iter()
                .zip(&natural)
                .map(|(mi, na)| mi + ((na - mi) * extra).checked_div(want).unwrap_or(0))
                .collect();
            // Hand out what rounding left over
            let mut left = budget - w.iter().sum::<usize>();
            for (i, wi) in w.iter_mut().enumerate() {
                if left == 0 {
                    break;
                }
                if *wi < natural[i] {
                    *wi += 1;
                    left -= 1;
                }
            }
            w
        } else {
            minimal.clone()
        };
        // Make room for cells that span columns
        let mut widths = widths;
        for row in &table.rows {
            let mut c = 0;
            for cell in row {
                let span = cell.colspan.max(1).min(n.saturating_sub(c));
                if span > 1 {
                    let need = runs_text(&cell.runs).split('\n').map(|l| l.width()).max().unwrap_or(0).min(40);
                    let have: usize = widths[c..c + span].iter().sum::<usize>() + 3 * (span - 1);
                    if need > have {
                        widths[c + span - 1] += need - have;
                    }
                }
                c += span;
            }
        }
        let nowrap = widths.iter().sum::<usize>() + overhead > avail;
        let o = LineOpts { nowrap, ..Default::default() };
        // Where each row has cell edges (between column i-1 and i)
        let edges: Vec<Vec<bool>> = table
            .rows
            .iter()
            .map(|row| {
                let mut e = vec![false; n + 1];
                let mut c = 0;
                for cell in row {
                    e[c.min(n)] = true;
                    c += cell.colspan.max(1);
                }
                e[c.min(n)] = true;
                for x in e.iter_mut().skip(c.min(n)) {
                    *x = true;
                }
                e
            })
            .collect();
        let none = vec![false; n + 1];
        let tp = self.props(Element::Table);
        let kind = tp.border.unwrap_or(Border::Square);
        let tc = table_chars(kind);
        let hc = rule_chars(kind, tp.header_rule.unwrap_or(Border::Double));
        let stripes = matches!(tp.stripes, Some(Some(_)));
        // A horizontal line: (line, left, right, cross, up, down)
        let border = |above: &[bool], below: &[bool], c: &RuleChars| -> Vec<Seg> {
            let mut s = String::from(c.left);
            for (i, w) in widths.iter().enumerate() {
                s.push_str(&c.line.repeat(w + 2));
                if i + 1 == widths.len() {
                    s.push_str(c.right);
                } else {
                    let (u, d) = (above[i + 1], below[i + 1]);
                    s.push_str(match (u, d) {
                        (true, true) => c.cross,
                        (true, false) => c.up,
                        (false, true) => c.down,
                        (false, false) => c.line,
                    });
                }
            }
            vec![Seg::new(s, Role::TableBorder)]
        };
        let first_edges = edges.first().cloned().unwrap_or(none.clone());
        if tc.outer {
            self.emit(ctx, border(&none, &first_edges, &tc.top), o);
        }
        let multiline = table.rows.iter().any(|r| {
            let mut c = 0;
            r.iter().any(|cell| {
                if c >= n {
                    return false;
                }
                let span = cell.colspan.max(1).min(n - c);
                let w: usize = widths[c..c + span].iter().sum::<usize>() + 3 * (span - 1);
                c += span;
                self.wrap(&cell.runs, w.max(1)).len() > 1
            })
        });
        for (ri, row) in table.rows.iter().enumerate() {
            // Wrap every cell
            let mut cells: Vec<(usize, Vec<Vec<Seg>>, Align, bool)> = Vec::new();
            let mut c = 0;
            for cell in row {
                if c >= n {
                    break;
                }
                let span = cell.colspan.max(1).min(n - c);
                let w: usize = widths[c..c + span].iter().sum::<usize>() + 3 * (span - 1);
                let header = cell.header || ri < table.header_rows;
                let mut lines = self.wrap(&cell.runs, w.max(1));
                if header {
                    for l in &mut lines {
                        for s in l.iter_mut() {
                            s.role = Role::TableHeader;
                        }
                    }
                }
                cells.push((w, lines, cell.align, header));
                c += span;
            }
            while c < n {
                cells.push((widths[c], Vec::new(), Align::Left, false));
                c += 1;
            }
            let height = cells.iter().map(|c| c.1.len()).max().unwrap_or(1).max(1);
            // Every other row of the body
            let striped = stripes && ri >= table.header_rows && (ri - table.header_rows) % 2 == 1;
            for li in 0..height {
                let mut segs = vec![Seg::new(tc.v, Role::TableBorder)];
                for (w, lines, align, _) in &cells {
                    let mut content = lines.get(li).cloned().unwrap_or_default();
                    let cw: usize = content.iter().map(|s| s.width()).sum();
                    let pad = w.saturating_sub(cw);
                    let (lp, rp) = match align {
                        Align::Left => (0, pad),
                        Align::Right => (pad, 0),
                        Align::Center => (pad / 2, pad - pad / 2),
                    };
                    let space = |n: usize| {
                        let mut s = Seg::new(" ".repeat(n), Role::Text);
                        s.style.stripe = striped;
                        s
                    };
                    segs.push(space(lp + 1));
                    if striped {
                        for s in &mut content {
                            s.style.stripe = true;
                        }
                    }
                    segs.extend(content);
                    segs.push(space(rp + 1));
                    segs.push(Seg::new(tc.v, Role::TableBorder));
                }
                self.emit(ctx, segs, o);
            }
            let last = ri + 1 == table.rows.len();
            if !last {
                let (a, b) = (&edges[ri], &edges[ri + 1]);
                if table.header_rows > 0 && ri + 1 == table.header_rows {
                    if let Some(hc) = &hc {
                        self.emit(ctx, border(a, b, hc), o);
                    }
                } else if multiline && tc.outer {
                    self.emit(ctx, border(a, b, &tc.mid), o);
                }
            }
        }
        let last_edges = edges.last().cloned().unwrap_or(none.clone());
        if tc.outer {
            self.emit(ctx, border(&last_edges, &none, &tc.bottom), o);
        }
        self.close_target(t);
    }
}

struct RuleChars {
    line: &'static str,
    left: &'static str,
    right: &'static str,
    cross: &'static str,
    up: &'static str,
    down: &'static str,
}

struct TableChars {
    top: RuleChars,
    mid: RuleChars,
    bottom: RuleChars,
    v: &'static str,
    /// Lines around the table (not for `minimal` and `none`)
    outer: bool,
}

fn table_chars(b: Border) -> TableChars {
    let r = |line, left, right, cross, up, down| RuleChars { line, left, right, cross, up, down };
    match b {
        Border::Heavy => TableChars {
            top: r("━", "┏", "┓", "╋", "┻", "┳"),
            mid: r("━", "┣", "┫", "╋", "┻", "┳"),
            bottom: r("━", "┗", "┛", "╋", "┻", "┳"),
            v: "┃",
            outer: true,
        },
        Border::Double => TableChars {
            top: r("═", "╔", "╗", "╬", "╩", "╦"),
            mid: r("═", "╠", "╣", "╬", "╩", "╦"),
            bottom: r("═", "╚", "╝", "╬", "╩", "╦"),
            v: "║",
            outer: true,
        },
        Border::Ascii => TableChars {
            top: r("-", "+", "+", "+", "+", "+"),
            mid: r("-", "+", "+", "+", "+", "+"),
            bottom: r("-", "+", "+", "+", "+", "+"),
            v: "|",
            outer: true,
        },
        Border::Minimal | Border::None => TableChars {
            top: r(" ", " ", " ", " ", " ", " "),
            mid: r(" ", " ", " ", " ", " ", " "),
            bottom: r(" ", " ", " ", " ", " ", " "),
            v: " ",
            outer: false,
        },
        Border::Rounded => TableChars {
            top: r("─", "╭", "╮", "┼", "┴", "┬"),
            mid: r("─", "├", "┤", "┼", "┴", "┬"),
            bottom: r("─", "╰", "╯", "┼", "┴", "┬"),
            v: "│",
            outer: true,
        },
        Border::Square => TableChars {
            top: r("─", "┌", "┐", "┼", "┴", "┬"),
            mid: r("─", "├", "┤", "┼", "┴", "┬"),
            bottom: r("─", "└", "┘", "┼", "┴", "┬"),
            v: "│",
            outer: true,
        },
    }
}

/// The line under a table's header (`none`: no line)
fn rule_chars(table: Border, header: Border) -> Option<RuleChars> {
    let r = |line, left, right, cross, up, down| Some(RuleChars { line, left, right, cross, up, down });
    let plain = matches!(table, Border::Minimal | Border::None);
    match header {
        Border::None => None,
        _ if plain => {
            let line = match header {
                Border::Double => "═",
                Border::Heavy => "━",
                Border::Ascii => "-",
                _ => "─",
            };
            r(line, line, line, line, line, line)
        }
        Border::Double => match table {
            Border::Double => r("═", "╠", "╣", "╬", "╩", "╦"),
            Border::Ascii => r("=", "+", "+", "+", "+", "+"),
            _ => r("═", "╞", "╡", "╪", "╧", "╤"),
        },
        Border::Heavy => r("━", "┝", "┥", "┿", "┷", "┯"),
        Border::Ascii => r("-", "+", "+", "+", "+", "+"),
        _ => match table {
            Border::Heavy => r("━", "┣", "┫", "╋", "┻", "┳"),
            Border::Double => r("═", "╠", "╣", "╬", "╩", "╦"),
            Border::Ascii => r("-", "+", "+", "+", "+", "+"),
            _ => r("─", "├", "┤", "┼", "┴", "┬"),
        },
    }
}
