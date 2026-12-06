//! Mouse handling for the library page.

use std::time::Instant;

use super::{HeaderChip, Library, LibraryFocus, Outcome, View};

impl Library {
    pub fn mouse(&mut self, m: crossterm::event::MouseEvent) -> Outcome {
        use crossterm::event::{MouseButton, MouseEventKind};
        match m.kind {
            MouseEventKind::ScrollDown => {
                // Scroll whichever column the mouse is over
                if !self.narrow && m.column < self.list_x0.saturating_sub(1) {
                    // Over the sidebar
                    self.sidebar_move(1);
                } else {
                    self.move_by(self.cols as isize);
                }
            }
            MouseEventKind::ScrollUp => {
                if !self.narrow && m.column < self.list_x0.saturating_sub(1) {
                    self.sidebar_move(-1);
                } else {
                    self.move_by(-(self.cols as isize));
                }
            }
            MouseEventKind::Down(MouseButton::Left) => {
                if self.chooser.is_some() {
                    self.chooser = None;
                    return Outcome::Stay;
                }
                // Click on a header chip (offline / sort)
                if m.row == self.header_y {
                    for &(chip, x0, x1) in &self.header_chips.clone() {
                        if m.column >= x0 && m.column < x1 {
                            match chip {
                                HeaderChip::Offline => {
                                    self.offline_only = !self.offline_only;
                                    self.selected = 0;
                                    self.scroll = 0;
                                }
                                HeaderChip::Sort => {
                                    self.sort = match self.sort {
                                        super::SortBy::Recent => super::SortBy::Title,
                                        super::SortBy::Title => super::SortBy::Progress,
                                        super::SortBy::Progress => super::SortBy::Recent,
                                    };
                                    self.selected = 0;
                                    self.scroll = 0;
                                }
                            }
                            return Outcome::Stay;
                        }
                    }
                    return Outcome::Stay;
                }
                // Narrow mode: clicking in the sidebar overlay area
                if self.narrow && self.sidebar_overlay {
                    // Click anywhere outside sidebar hides it
                    if m.column > self.sidebar_x0 + self.sidebar_w {
                        self.sidebar_overlay = false;
                        self.focus = LibraryFocus::List;
                        return Outcome::Stay;
                    }
                }
                // Click on a sidebar section row
                for &(section, row_y) in &self.sidebar_section_rows.clone() {
                    if m.row == row_y {
                        if section != self.section {
                            self.section = section;
                            self.selected = 0;
                            self.scroll = 0;
                        }
                        self.focus = LibraryFocus::Sidebar;
                        return Outcome::Stay;
                    }
                }
                // Click in the list column
                if m.row < self.list_top {
                    return Outcome::Stay;
                }
                let list_x_ok = if self.narrow && !self.sidebar_overlay {
                    true // whole width is the list in narrow mode
                } else {
                    m.column >= self.list_x0
                };
                if !list_x_ok {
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
                self.focus = LibraryFocus::List;
                if self.narrow {
                    self.sidebar_overlay = false;
                }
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
