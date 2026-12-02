use crate::Buffer;
use crate::Color;
use crossterm::{
    cursor::{MoveRight, MoveTo},
    queue,
    style::{Print, SetBackgroundColor, SetForegroundColor},
};
use std::io::{self, Write};

pub(crate) struct TerminalScreen {
    pub(crate) front: Buffer,
    pub(crate) back: Buffer,
}

impl TerminalScreen {
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            front: Buffer::new(width, height),
            back: Buffer::new(width, height),
        }
    }

    pub fn render<W: Write>(&mut self, writer: &mut W) -> io::Result<()> {
        let w = self.back.width as usize;
        let mut cursor: Option<(u16, u16)> = None; // where the terminal cursor is now
        let mut fg: Option<Color> = None; // last fg emitted
        let mut bg: Option<Color> = None; // last bg emitted

        for y in 0..self.back.height {
            if !self.back.dirty_rows[y as usize] {
                continue;
            }
            let row_start = y as usize * w;
            let back_row = &self.back.content[row_start..row_start + w];
            let front_row = &mut self.front.content[row_start..row_start + w];
            for (x, (new, old)) in back_row.iter().zip(front_row.iter_mut()).enumerate() {
                let x = x as u16;
                if new == old {
                    continue; // skip, no changes needed
                }

                // are we not in the spot?
                match cursor {
                    Some((cx, cy)) if cx == x && cy == y => {} // already there, emit nothing
                    Some((cx, cy)) if cy == y => {
                        // same row: the diff walks left to right, so x > cx always
                        queue!(writer, MoveRight(x - cx))?;
                    }
                    _ => {
                        // unknown position or different row
                        queue!(writer, MoveTo(x, y))?;
                    }
                }
                if new.symbol != ' ' {
                    // is the fg not right?
                    if fg != Some(new.fg) {
                        queue!(writer, SetForegroundColor(new.fg.to_ct()))?;
                        fg = Some(new.fg);
                    }
                }

                // is the bg not right?
                if bg != Some(new.bg) {
                    queue!(writer, SetBackgroundColor(new.bg.to_ct()))?;
                    bg = Some(new.bg);
                }

                queue!(writer, Print(new.symbol))?;
                cursor = if x + 1 >= w as u16 {
                    None // Force MoveTo on next iteration if line wrapped
                } else {
                    Some((x + 1, y))
                };
                *old = *new;
            }
        }
        self.back.dirty_rows.fill(false);
        Ok(())
    }
}
