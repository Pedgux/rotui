#[allow(unused_imports)]
use crossterm::{
    cursor::{self, MoveRight, MoveTo},
    event::{self, Event, KeyCode},
    queue,
    style::{Color as Clr, Print, SetBackgroundColor, SetForegroundColor},
    terminal,
};
#[allow(unused_imports)]
use std::io::{self, BufWriter, Write};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    Reset,
    Rgb(u8, u8, u8), // Truecolor (24-bit)
}

impl Default for Color {
    fn default() -> Self {
        Color::Reset
    }
}

fn to_ct(c: Color) -> Clr {
    match c {
        Color::Reset => Clr::Reset,
        Color::Rgb(r, g, b) => Clr::Rgb { r, g, b },
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cell {
    pub symbol: char, // ASCII byte (1 byte)
    pub fg: Color,    // Foreground color
    pub bg: Color,    // Background color
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            symbol: ' ',
            fg: Color::Reset,
            bg: Color::Reset,
        }
    }
}

pub struct Buffer {
    pub width: u16,
    pub height: u16,
    content: Vec<Cell>,
    dirty_rows: Vec<bool>, // hodls dirty row indexes.
}

impl Buffer {
    pub fn new(width: u16, height: u16) -> Self {
        let size = (width as usize) * (height as usize);
        Self {
            width,
            height,
            content: vec![Cell::default(); size],
            dirty_rows: vec![false; height as usize],
        }
    }

    #[inline]
    fn in_bounds(&self, x: u16, y: u16) -> bool {
        x < self.width && y < self.height
    }

    #[inline]
    fn index_of(&self, x: u16, y: u16) -> usize {
        (y as usize) * (self.width as usize) + (x as usize)
    }

    #[inline]
    pub fn set(&mut self, x: u16, y: u16, mut cell: Cell) {
        if self.in_bounds(x, y) {
            // ' '(space) doesn't have a foreground, so
            // we can standardize to ease comparisons
            if cell.symbol == ' ' {
                cell.fg = Color::Reset;
            }
            // mark the row as dirty
            self.dirty_rows[y as usize] = true;
            // set the cell
            let idx = self.index_of(x, y);
            self.content[idx] = cell;
        }
    }

    #[inline]
    pub fn set_str(&mut self, string: &str, x: u16, y: u16, fg: Color, bg: Color) {
        let mut cursor_x = x;
        for symbol in string.chars() {
            if !self.in_bounds(cursor_x, y) {
                break;
            }
            self.set(cursor_x, y, Cell { symbol, fg, bg });
            cursor_x += 1;
        }
    }

    #[inline]
    pub fn get(&self, x: u16, y: u16) -> Option<&Cell> {
        if self.in_bounds(x, y) {
            let idx = self.index_of(x, y);
            Some(&self.content[idx])
        } else {
            None
        }
    }

    #[inline]
    pub fn get_mut(&mut self, x: u16, y: u16) -> Option<&mut Cell> {
        if self.in_bounds(x, y) {
            // mark the row as dirty
            self.dirty_rows[y as usize] = true;
            // return the cell
            let idx = self.index_of(x, y);
            Some(&mut self.content[idx])
        } else {
            None
        }
    }
}

pub struct TerminalScreen {
    pub front: Buffer,
    pub back: Buffer,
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
                        queue!(writer, SetForegroundColor(to_ct(new.fg)))?;
                        fg = Some(new.fg);
                    }
                }

                // is the bg not right?
                if bg != Some(new.bg) {
                    queue!(writer, SetBackgroundColor(to_ct(new.bg)))?;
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

// Cleans up on drop.
pub struct TermGuard;
impl Drop for TermGuard {
    fn drop(&mut self) {
        let _ = crossterm::execute!(
            io::stdout(),
            crossterm::style::ResetColor,
            crossterm::cursor::Show,
            terminal::LeaveAlternateScreen,
            cursor::Show,
        );
        let _ = terminal::disable_raw_mode();
    }
}
