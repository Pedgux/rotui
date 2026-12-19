use unicode_width::UnicodeWidthChar;

use crate::{Cell, Color, cell::CONTINUATION, helper::in_bounds};

pub struct Buffer {
    pub width: u16,
    pub height: u16,
    pub(crate) content: Vec<Cell>,
    pub(crate) dirty_rows: Vec<bool>, // hodls dirty row indexes.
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

    // this is now replaced by the helper in_bounds() in helper.rs
    /*
    #[inline]
    fn in_bounds(&self, x: u16, y: u16) -> bool {
        x < self.width && y < self.height
    }
    */

    #[inline]
    fn index_of(&self, x: u16, y: u16) -> usize {
        (y as usize) * (self.width as usize) + (x as usize)
    }

    /// Clamp a cell for the given column and buffer width.
    /// Replaces the symbol with ' ' if it's a control char, zero-width,
    /// or too wide to fit. Returns the column advance.
    #[inline]
    fn clamp_cell(cell: &mut Cell, x: u16, buf_width: u16) -> u16 {
        let w = cell.symbol.width().unwrap_or(1);
        if w == 0 || cell.symbol.is_control() || (x as u32 + w as u32) > buf_width as u32 {
            cell.symbol = ' ';
            1
        } else {
            w as u16
        }
    }

    pub fn set(&mut self, x: u16, y: u16, mut cell: Cell) {
        if in_bounds(x, y, self.width, self.height) {
            let cw = Self::clamp_cell(&mut cell, x, self.width);

            if cell.symbol == ' ' {
                cell.fg = Color::Reset;
            }
            self.dirty_rows[y as usize] = true;
            let idx = self.index_of(x, y);

            // if the previous occupant was a wide char, clear its continuation
            let prev_w = self.content[idx].symbol.width().unwrap_or(1);
            if prev_w > 1 {
                for i in 1..prev_w {
                    if in_bounds(x + i as u16, y, self.width, self.height) {
                        self.dirty_rows[y as usize] = true;
                        self.content[idx + i] = Cell::default();
                    }
                }
            }

            self.content[idx] = cell;

            if cw > 1 {
                for i in 1..cw {
                    self.content[idx + i as usize] = Cell {
                        symbol: CONTINUATION,
                        fg: cell.fg,
                        bg: cell.bg,
                    };
                }
            }
        }
    }

    pub fn set_char(&mut self, symbol: char, x: u16, y: u16, fg: Color, bg: Color) {
        self.set(x, y, Cell { symbol, fg, bg });
    }

    pub fn set_str(&mut self, string: &str, x: u16, y: u16, fg: Color, bg: Color) {
        let mut cursor_x = x;
        for symbol in string.chars() {
            if !in_bounds(cursor_x, y, self.width, self.height) {
                break;
            }
            let mut cell = Cell { symbol, fg, bg };
            let advance = Self::clamp_cell(&mut cell, cursor_x, self.width);
            self.set(cursor_x, y, cell);
            cursor_x += advance;
        }
    }

    pub fn set_rect(&mut self, cell: &Cell, x: u16, y: u16, w: u16, h: u16, fill: bool) {
        // let's not underflow on the next .in_bounds() call hahaaa...
        if w == 0 || h == 0 {
            return;
        }
        // quick check to throwaway bad calls. Checks the left-top & right-bottom corners.
        if !in_bounds(x, y, self.width, self.height)
            || !in_bounds(x + w - 1, y + h - 1, self.width, self.height)
        {
            return;
        }

        let sym_w = cell.symbol.width().unwrap_or(1).max(1) as u16;
        let line: String = std::iter::repeat(cell.symbol)
            .take((w / sym_w) as usize)
            .collect();

        for pos_y in y..y + h {
            // left n right
            self.set(x, pos_y, *cell);
            self.set(x + w - 1, pos_y, *cell);

            if pos_y == y || pos_y == y + h - 1 {
                // top n bottom
                self.set_str(&line, x, pos_y, cell.fg, cell.bg);
            } else if fill == true {
                // the rest
                self.set_str(&line, x, pos_y, cell.fg, cell.bg);
            }
        }
    }

    #[inline]
    pub fn get(&self, x: u16, y: u16) -> Option<&Cell> {
        if in_bounds(x, y, self.width, self.height) {
            let idx = self.index_of(x, y);
            Some(&self.content[idx])
        } else {
            None
        }
    }

    #[inline]
    pub fn get_mut(&mut self, x: u16, y: u16) -> Option<&mut Cell> {
        if in_bounds(x, y, self.width, self.height) {
            // mark the row as dirty
            self.dirty_rows[y as usize] = true;
            // return the cell
            let idx = self.index_of(x, y);
            Some(&mut self.content[idx])
        } else {
            None
        }
    }

    pub fn clear(&mut self) {
        self.content.fill(Cell::default())
    }
}
