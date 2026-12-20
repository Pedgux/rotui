use crate::Buffer;
use crate::Color;
use crossterm::terminal::BeginSynchronizedUpdate;
use crossterm::terminal::EndSynchronizedUpdate;
use crossterm::{
    cursor::{MoveRight, MoveTo},
    queue,
    style::{Print, SetBackgroundColor, SetForegroundColor},
};
use std::io::{self, Write};
use unicode_width::UnicodeWidthChar;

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

        let mut began = false; // lazy flag for DEC 2026 sync

        for y in 0..self.back.height {
            if !self.back.dirty_rows[y as usize] {
                continue;
            }

            let row_start = y as usize * w;
            let back_row = &self.back.content[row_start..row_start + w];
            let front_row = &mut self.front.content[row_start..row_start + w];

            for (x, (new, old)) in back_row.iter().zip(front_row.iter_mut()).enumerate() {
                if new == old {
                    continue; // skip, no changes needed
                }

                let x = x as u16;
                // fancy char width from the "unicode-width" crate.
                let cell_width = new.symbol.width().unwrap_or(0) as u16;

                if cell_width == 0 {
                    *old = *new;
                    continue;
                }

                // Begin the DEC 2026 sync lazily which mitigates screen tearing
                // It's really important that is is after those skip checks above
                if !began {
                    began = true;
                    queue!(writer, BeginSynchronizedUpdate)?;
                }

                // are we not in the spot?
                match cursor {
                    Some((cx, cy)) if cx == x && cy == y => {} // already there, emit nothing
                    Some((cx, cy)) if cy == y && x >= cx => {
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
                // this used to be if x + 1, changed with addition of cell_width
                cursor = if x + cell_width >= w as u16 {
                    None // Force MoveTo on next iteration if line wrapped
                } else {
                    // this too
                    Some((x + cell_width, y))
                };
                *old = *new;
            }
        }
        // End the DEC 2026 sync. Now we can flush (elsewhere).
        if began {
            queue!(writer, EndSynchronizedUpdate)?;
        }
        self.back.dirty_rows.fill(false);
        Ok(())
    }

    // resizes & clears the buffers.
    pub fn resize(&mut self, width: u16, height: u16) {
        self.front = Buffer::new(width, height);
        self.back = Buffer::new(width, height);
        self.back.clear();
    }
}
