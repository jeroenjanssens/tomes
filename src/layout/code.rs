//! Code-block and terminal-block layout.

use unicode_width::UnicodeWidthStr;

use crate::model::TermBlock;
use crate::model::TermLineKind;
use crate::style::Element;

use super::{Builder, Button, ButtonAction, Ctx, Edge, LineOpts, Role, Seg, TargetKind};

impl<'a> Builder<'a> {
    pub(super) fn add_buttons(&mut self, line: usize, target: usize, ctx: &Ctx, label: Option<&str>, send: bool) {
        if !self.opts.buttons {
            return;
        }
        let avail = ctx.avail();
        let mut items: Vec<(&str, ButtonAction)> = vec![(" ⧉ copy ", ButtonAction::Copy)];
        if send {
            items.push((" ▶ send ", ButtonAction::Send));
        }
        let total: usize = items.iter().map(|(t, _)| t.width()).sum();
        if avail < total + 5 {
            return;
        }
        let prefix_w = self.out.lines[line].prefix_w;
        let mut segs = Vec::new();
        let mut used = 0;
        if let Some(l) = label {
            let l = format!(" {l}");
            used += l.width();
            segs.push(Seg::new(l, Role::Dim));
        }
        // Leave the last cell for the rounded corner
        let pad = avail - total - used - 1;
        segs.push(Seg::new(" ".repeat(pad), Role::Text));
        let mut col = prefix_w + used + pad;
        for (t, a) in items {
            self.out.buttons.push(Button { line, col, width: t.width(), target, action: a });
            col += t.width();
            segs.push(Seg::new(t, Role::Button));
        }
        self.out.lines[line].segs.extend(segs);
    }

    pub(super) fn term(&mut self, tb: &TermBlock, ctx: &mut Ctx, unit: u32) {
        let limit = self.opts.fold_output_after;
        let longest_run = {
            let mut best = 0;
            let mut cur = 0;
            for l in &tb.lines {
                if l.kind == TermLineKind::Output {
                    cur += 1;
                    best = best.max(cur);
                } else {
                    cur = 0;
                }
            }
            best
        };
        let foldable = limit > 0 && longest_run > limit;
        let expanded = !foldable || self.opts.toggled.contains(&unit);
        let start = self.out.lines.len();
        let t = self.add_target(
            TargetKind::Term { commands: tb.commands(), output: tb.output(), transcript: tb.transcript(), foldable },
            start,
        );
        self.cur_target = Some(t);
        let fill = LineOpts { fill: Some(Role::TermBg), nowrap: true, ..Default::default() };
        let has_commands = tb.lines.iter().any(|l| matches!(l.kind, TermLineKind::Command { .. }));
        let top = self.emit(ctx, Vec::new(), LineOpts { edge: Some(Edge::Top), ..fill });
        if has_commands {
            self.add_buttons(top, t, ctx, None, true);
        }
        let keep = (limit * 2 / 3).max(3);
        let mut run = 0;
        let mut i = 0;
        while i < tb.lines.len() {
            let l = &tb.lines[i];
            if l.kind == TermLineKind::Output {
                run += 1;
                if !expanded && run > keep {
                    // Count the rest of this run of output
                    let mut j = i;
                    while j < tb.lines.len() && tb.lines[j].kind == TermLineKind::Output {
                        j += 1;
                    }
                    let hidden = j - i;
                    if run == keep + 1 && hidden > 0 {
                        let line = self.emit(
                            ctx,
                            vec![Seg::new(
                                format!(
                                    " {} {hidden} more lines (za to show)",
                                    self.props(Element::CodeBlockHidden).mark.unwrap_or_else(|| "…".into())
                                ),
                                Role::Hidden,
                            )],
                            fill,
                        );
                        self.out.buttons.push(Button {
                            line,
                            col: self.out.lines[line].prefix_w,
                            width: 30,
                            target: t,
                            action: ButtonAction::Toggle,
                        });
                    }
                    i = j;
                    run = 0;
                    continue;
                }
            } else {
                run = 0;
            }
            let mut segs = vec![Seg::new(" ", Role::Text)];
            if !l.prompt.is_empty() {
                segs.push(Seg::new(l.prompt.clone(), Role::Prompt));
            }
            segs.extend(l.runs.iter().map(|r| Seg {
                text: r.text.replace('\t', "    "),
                style: r.style,
                role: Role::Text,
                link: r.link,
            }));
            if let Some(c) = &l.callout {
                segs.push(Seg::new(format!(" {c}"), Role::Marker));
            }
            self.emit(ctx, segs, fill);
            i += 1;
        }
        self.emit(ctx, Vec::new(), LineOpts { edge: Some(Edge::Bottom), ..fill });
        self.close_target(t);
    }
}
