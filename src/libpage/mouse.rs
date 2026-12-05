//! Mouse handling for the library page.

use std::time::Instant;

use super::{Library, Outcome, View};

impl Library {
    pub fn mouse(&mut self, m: crossterm::event::MouseEvent) -> Outcome {
        use crossterm::event::{MouseButton, MouseEventKind};
        match m.kind {
            MouseEventKind::ScrollDown => self.move_by(self.cols as isize),
            MouseEventKind::ScrollUp => self.move_by(-(self.cols as isize)),
            MouseEventKind::Down(MouseButton::Left) => {
                if self.chooser.is_some() {
                    self.chooser = None;
                    return Outcome::Stay;
                }
                // Click on the tab row: switch sections
                if m.row == self.header_y {
                    for &(s, x0, x1) in &self.tab_positions {
                        if m.column >= x0 && m.column < x1 {
                            self.section = s;
                            self.selected = 0;
                            self.scroll = 0;
                            return Outcome::Stay;
                        }
                    }
                    return Outcome::Stay;
                }
                if m.row < self.list_top {
                    return Outcome::Stay;
                }
                let row = if self.cols > 1 || self.view == View::Grid && self.cell.0 > 1 {
                    let (cw, ch) = self.cell;
                    if m.column < self.grid_x || (m.column - self.grid_x) / cw >= self.cols as u16 {
                        return Outcome::Stay;
                    }
                    let (c, r) = ((m.column - self.grid_x) / cw, (m.row - self.list_top) / ch);
                    (self.scroll + r as usize) * self.cols + c as usize
                } else {
                    if (m.row - self.list_top) as usize / 2 >= self.fits {
                        return Outcome::Stay;
                    }
                    self.scroll + ((m.row - self.list_top) / 2) as usize
                };
                if row >= self.visible().len() {
                    return Outcome::Stay;
                }
                let double = self.last_click.is_some_and(|(t, r)| r == row && t.elapsed().as_millis() < 400);
                self.selected = row;
                self.last_click = Some((Instant::now(), row));
                if double {
                    return self.open_selected();
                }
            }
            _ => {}
        }
        Outcome::Stay
    }
}
